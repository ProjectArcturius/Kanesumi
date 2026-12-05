// 背板代理生命周期与能力汇总。参 Ether docs/research/backdrop_m3/PROTOCOL.md。
//
// 两条实现路径共用一份材质状态：
//   Ether 合成器：每表面一个 `ether_backdrop_v1`，模糊 / 着色都由合成器画；
//   KWin 系：`ext_background_effect_v1` 只负责模糊表面背后内容，客户端自己画 tint / 颗粒。
// 材质取样源仍是 `BackdropSource`（Wallpaper / Behind）；背后模糊只管 Behind —— 壁纸模糊
// 仍走应用回退，不在这里造第二条壁纸管线。参 ac-1 §二、§三-2、ac-1k。
//
// `ext_background_effect_v1` 的 capabilities 是事件：绑定后可能晚到，未到之前按不可用处理；
// 到达 / 撤销时重新汇总并回报能力（`set_bg_capabilities`）。
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_region::WlRegion;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Dispatch, Proxy, QueueHandle};

use super::layers::proto::ether_backdrop_v1::{self, EtherBackdropV1};
use super::layers::EtherCompositionManagerV1;
use super::layers::ExtBackgroundEffectSurfaceV1;
use super::layers::bg_manager::{self, ExtBackgroundEffectManagerV1};
use crate::layers::{BackdropMaterial, BackdropSource, BackdropTarget, LayerEvent};

struct SurfaceBackdrop {
    surface: WlSurface,
    /// Ether 背板代理；背后模糊路径为 None。
    ether: Option<EtherBackdropV1>,
    /// `ext_background_effect_surface_v1`；Ether 路径 / 能力未到为 None。
    effect: Option<ExtBackgroundEffectSurfaceV1>,
    available: Option<bool>,
    overlay: Option<kanesumi_core::Color>,
}

impl SurfaceBackdrop {
    /// 销毁本表面的效果对象（能力撤销时用）：协议规定 destroy 后效果区域在下次提交时移除。
    fn drop_effect(&mut self) {
        if let Some(effect) = self.effect.take() {
            effect.destroy();
        }
        self.available = Some(false);
    }

    /// 撤销本表面的全部背板对象（材质撤销 / 表面销毁）。不影响应用侧材质状态。
    fn release(&mut self) {
        self.drop_effect();
        if let Some(proxy) = self.ether.take() {
            proxy.destroy();
        }
    }
}

struct TargetBackdrop {
    target: BackdropTarget,
    material: BackdropMaterial,
    /// 表面逻辑尺寸（整表面区域换算用；随 resize 刷新）。
    size: Option<(f32, f32)>,
    surfaces: Vec<SurfaceBackdrop>,
}

/// 合成器侧背后模糊（`ext_background_effect_v1`）。全局不在 → `Backdrops::bg` 为 None。
struct BgEffect {
    manager: ExtBackgroundEffectManagerV1,
    compositor: WlCompositor,
    /// capabilities 里的 blur 位；None = 事件还没到（按不可用处理）。
    blur: Option<bool>,
}

#[derive(Default)]
pub(crate) struct Backdrops {
    targets: Vec<TargetBackdrop>,
    bg: Option<BgEffect>,
}

impl Backdrops {
    /// 外壳绑定完成后构造：全局可能为 None（非 KWin 系合成器），此时行为与改动前相同。
    pub(crate) fn new(
        bg: Option<ExtBackgroundEffectManagerV1>,
        compositor: WlCompositor,
    ) -> Self {
        Self {
            targets: Vec::new(),
            bg: bg.map(|manager| BgEffect {
                manager,
                compositor,
                blur: None,
            }),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.targets.is_empty()
    }

    /// capabilities 事件是否还没到（启动探测时据此多等一次派发）。
    pub(crate) fn bg_pending(&self) -> bool {
        self.bg.as_ref().is_some_and(|b| b.blur.is_none())
    }

    pub(crate) fn available_for_surface(&self, surface: &WlSurface) -> bool {
        self.targets
            .iter()
            .flat_map(|t| &t.surfaces)
            .any(|s| s.surface == *surface && s.available == Some(true))
    }

    pub(crate) fn pending(&self, target: BackdropTarget) -> bool {
        self.targets
            .iter()
            .find(|t| t.target == target)
            .is_some_and(|t| t.surfaces.iter().any(|s| s.available.is_none()))
    }

    pub(crate) fn probe<D>(
        &mut self,
        manager: Option<&EtherCompositionManagerV1>,
        surface: WlSurface,
        qh: &QueueHandle<D>,
    ) -> Option<LayerEvent>
    where
        D: Dispatch<EtherBackdropV1, BackdropTarget>
            + Dispatch<ExtBackgroundEffectSurfaceV1, ()>
            + Dispatch<WlRegion, ()>
            + 'static,
    {
        let target = BackdropTarget::Main;
        if let Some(entry) = self.targets.iter().find(|t| t.target == target) {
            return aggregate(entry).map(|a| event(target, a));
        }
        // 没有 `ether_backdrop_v1`：能力出口改由合成器侧模糊全局充当。这里只是粗粒度探测
        // （应用拿到 true 后会切 Compositor 画法并下发 Behind 材质），材质是否真的走模糊
        // 在 `set` 里按 source 再定；Wallpaper 材质在那里回 false，回退仍由应用画。
        // capabilities 未到 → false；到达后由事件重新回报 true。
        if manager.filter(|m| m.version() >= 5).is_none() {
            return Some(event(
                target,
                bg_backdrop_available(self.bg.as_ref().and_then(|b| b.blur)),
            ));
        }
        // 零区域只查询能力，不显示材质；真正的底板几何随后复用本对象设置。
        self.set(
            manager,
            target,
            Some(BackdropMaterial {
                blur: 0.0,
                tint_rgb: 0,
                tint_opacity: 0.0,
                region: Some(kanesumi_core::Rect::new(0.0, 0.0, 0.0, 0.0)),
                source: BackdropSource::Wallpaper,
            }),
            None,
            vec![surface],
            qh,
        )
    }

    pub(crate) fn contains(&self, target: BackdropTarget) -> bool {
        self.targets.iter().any(|t| t.target == target)
    }

    pub(crate) fn remove(&mut self, target: BackdropTarget) {
        if let Some(i) = self.targets.iter().position(|t| t.target == target) {
            let entry = self.targets.remove(i);
            for mut s in entry.surfaces {
                s.release();
            }
        }
    }

    pub(crate) fn set<D>(
        &mut self,
        manager: Option<&EtherCompositionManagerV1>,
        target: BackdropTarget,
        material: Option<BackdropMaterial>,
        size: Option<(f32, f32)>,
        surfaces: Vec<WlSurface>,
        qh: &QueueHandle<D>,
    ) -> Option<LayerEvent>
    where
        D: Dispatch<EtherBackdropV1, BackdropTarget>
            + Dispatch<ExtBackgroundEffectSurfaceV1, ()>
            + Dispatch<WlRegion, ()>
            + 'static,
    {
        let Some(material) = material else {
            self.remove(target);
            return Some(event(target, false));
        };
        let Some(manager) = manager.filter(|m| m.version() >= 5) else {
            // 合成器侧模糊只模糊表面背后内容，没有壁纸取样源，故仅 `Behind` 材质成立；
            // `Wallpaper` 交给应用回退绘制（现状不变）。
            let blur = self.bg.as_ref().and_then(|b| b.blur);
            // 整表面（region: None）需要尺寸才能造覆盖表面的区域；都没有就按不可用回报。
            let can_region = material.region.is_some() || size.is_some();
            if can_region && bg_material_available(blur, material.source) {
                self.set_bg(target, material, size, surfaces, qh);
                return Some(event(target, true));
            }
            self.remove(target);
            return Some(event(target, false));
        };
        let index = match self.targets.iter().position(|t| t.target == target) {
            Some(i) => i,
            None => {
                self.targets.push(TargetBackdrop {
                    target,
                    material,
                    size,
                    surfaces: Vec::new(),
                });
                self.targets.len() - 1
            }
        };
        let entry = &mut self.targets[index];
        let was_available = aggregate(entry) == Some(true);
        entry.material = material;
        entry.size = size;
        // 热插拔或目标重建先销毁旧代理，禁止排队旧事件污染新对象。
        entry.surfaces.retain_mut(|s| {
            if surfaces.contains(&s.surface) {
                true
            } else {
                s.release();
                false
            }
        });
        for surface in surfaces {
            if !entry.surfaces.iter().any(|s| s.surface == surface) {
                let proxy = manager.get_backdrop(&surface, qh, target);
                entry.surfaces.push(SurfaceBackdrop {
                    surface,
                    ether: Some(proxy),
                    effect: None,
                    available: None,
                    overlay: None,
                });
            }
        }
        for s in &entry.surfaces {
            let Some(proxy) = &s.ether else { continue };
            proxy.set_source(match material.source {
                BackdropSource::Wallpaper => ether_backdrop_v1::Source::Wallpaper,
                BackdropSource::Behind => ether_backdrop_v1::Source::Behind,
            });
            proxy.set_material(
                material.blur as f64,
                material.tint_rgb,
                material.tint_opacity as f64,
            );
            if let Some(r) = material.region {
                proxy.set_region(
                    r.origin.x.round() as i32,
                    r.origin.y.round() as i32,
                    r.size.width.round() as i32,
                    r.size.height.round() as i32,
                );
            } else {
                proxy.unset_region();
            }
            s.surface.commit();
        }
        aggregate(entry)
            .or_else(|| was_available.then_some(false))
            .map(|available| event(target, available))
    }

    /// 背后模糊路径：为每个表面 `get_background_effect`，把材质区域按表面局部逻辑坐标
    /// 转成 `wl_region` 后 `set_blur_region`，再提交表面让它生效。
    ///
    /// `region: None` 是「整个表面」：协议里 null 是**撤销效果**，不是整表面，所以必须用
    /// 表面尺寸造一块覆盖表面的区域（尺寸随 resize 由 `refresh_regions` 重算）。
    /// 合成器只模糊，不着色：tint / 颗粒由应用按 Compositor 画法自绘（ac-1 §二）。
    fn set_bg<D>(
        &mut self,
        target: BackdropTarget,
        material: BackdropMaterial,
        size: Option<(f32, f32)>,
        surfaces: Vec<WlSurface>,
        qh: &QueueHandle<D>,
    ) where
        D: Dispatch<ExtBackgroundEffectSurfaceV1, ()> + Dispatch<WlRegion, ()> + 'static,
    {
        let Some(bg) = self.bg.as_ref() else { return };
        if bg.blur != Some(true) {
            return;
        }
        let (manager, compositor) = (bg.manager.clone(), bg.compositor.clone());
        let index = match self.targets.iter().position(|t| t.target == target) {
            Some(i) => i,
            None => {
                self.targets.push(TargetBackdrop {
                    target,
                    material,
                    size,
                    surfaces: Vec::new(),
                });
                self.targets.len() - 1
            }
        };
        let entry = &mut self.targets[index];
        entry.material = material;
        entry.size = size;
        entry.surfaces.retain_mut(|s| {
            if surfaces.contains(&s.surface) {
                true
            } else {
                s.release();
                false
            }
        });
        for surface in surfaces {
            if entry.surfaces.iter().any(|s| s.surface == surface) {
                continue;
            }
            entry.surfaces.push(SurfaceBackdrop {
                surface,
                ether: None,
                effect: None,
                available: None,
                overlay: None,
            });
        }
        for s in &mut entry.surfaces {
            if s.effect.is_none() {
                s.effect = Some(manager.get_background_effect(&s.surface, qh, ()));
            }
        }
        for s in &mut entry.surfaces {
            let Some(effect) = &s.effect else { continue };
            apply_blur_region(&compositor, qh, effect, material.region, size);
            // 合成器没有 per-surface 可用性事件；对象建好且 blur 位在即视为生效
            // （KWin 的模糊特效开关客户端探测不到，见报告「未验证项」）。
            s.available = Some(true);
            s.surface.commit();
        }
    }

    /// capabilities 事件到达 / 变化：重新汇总并返回需要广播给应用的能力事件。
    pub(crate) fn set_bg_capabilities<D>(
        &mut self,
        flags: u32,
        qh: &QueueHandle<D>,
    ) -> Vec<LayerEvent>
    where
        D: Dispatch<ExtBackgroundEffectSurfaceV1, ()> + Dispatch<WlRegion, ()> + 'static,
    {
        let blur = bg_blur_capable(flags);
        let Some(current) = self.bg.as_ref().map(|b| b.blur) else {
            return Vec::new();
        };
        if current == Some(blur) {
            return Vec::new();
        }
        if let Some(bg) = self.bg.as_mut() {
            bg.blur = Some(blur);
        }
        if !blur {
            // 能力撤销：合成器已不再应用效果；销毁对象并回报不可用，材质留在 targets
            // 里等待能力恢复（恢复时重建对象，应用不必重发材质）。
            for t in &mut self.targets {
                for s in &mut t.surfaces {
                    s.drop_effect();
                }
            }
            let mut events: Vec<_> = self
                .targets
                .iter()
                .map(|t| event(t.target, false))
                .collect();
            if events.is_empty() {
                events.push(event(BackdropTarget::Main, false));
            }
            return events;
        }
        // 能力恢复：为既有 Behind 材质重建对象；没有目标时通知 Main 让应用重试。
        let restore: Vec<_> = self
            .targets
            .iter()
            .filter(|t| t.material.source == BackdropSource::Behind)
            .map(|t| {
                (
                    t.target,
                    t.material,
                    t.size,
                    t.surfaces.iter().map(|s| s.surface.clone()).collect::<Vec<_>>(),
                )
            })
            .collect();
        if restore.is_empty() {
            return vec![event(BackdropTarget::Main, true)];
        }
        for (target, material, size, surfaces) in restore {
            self.set_bg(target, material, size, surfaces, qh);
        }
        self.targets.iter().map(|t| event(t.target, true)).collect()
    }

    /// 表面尺寸变化后重算「整个表面」的模糊区域（显式区域与尺寸无关，不动）。
    pub(crate) fn refresh_regions<D>(
        &mut self,
        sizes: &[(BackdropTarget, (f32, f32))],
        qh: &QueueHandle<D>,
    ) where
        D: Dispatch<ExtBackgroundEffectSurfaceV1, ()> + Dispatch<WlRegion, ()> + 'static,
    {
        let Some(bg) = self.bg.as_ref() else { return };
        if bg.blur != Some(true) {
            return;
        }
        let compositor = bg.compositor.clone();
        for (target, size) in sizes {
            let Some(entry) = self.targets.iter_mut().find(|t| t.target == *target) else {
                continue;
            };
            if entry.size == Some(*size) {
                continue;
            }
            entry.size = Some(*size);
            if entry.material.region.is_some() {
                continue;
            }
            for s in &entry.surfaces {
                let Some(effect) = &s.effect else { continue };
                apply_blur_region(&compositor, qh, effect, None, Some(*size));
                s.surface.commit();
            }
        }
    }

    pub(crate) fn sync<D>(
        &mut self,
        manager: Option<&EtherCompositionManagerV1>,
        target: BackdropTarget,
        surfaces: Vec<WlSurface>,
        qh: &QueueHandle<D>,
    ) -> Option<LayerEvent>
    where
        D: Dispatch<EtherBackdropV1, BackdropTarget>
            + Dispatch<ExtBackgroundEffectSurfaceV1, ()>
            + Dispatch<WlRegion, ()>
            + 'static,
    {
        let entry = self.targets.iter().find(|t| t.target == target)?;
        if entry.surfaces.len() == surfaces.len()
            && entry.surfaces.iter().all(|s| surfaces.contains(&s.surface))
        {
            return None;
        }
        self.set(manager, target, Some(entry.material), entry.size, surfaces, qh)
    }

    pub(crate) fn availability(
        &mut self,
        proxy: &EtherBackdropV1,
        target: BackdropTarget,
        state: wayland_client::WEnum<ether_backdrop_v1::Availability>,
    ) -> Option<LayerEvent> {
        let entry = self.targets.iter_mut().find(|t| t.target == target)?;
        let surface = entry
            .surfaces
            .iter_mut()
            .find(|s| s.ether.as_ref() == Some(proxy))?;
        surface.available = Some(matches!(
            state,
            wayland_client::WEnum::Value(ether_backdrop_v1::Availability::Available)
        ));
        aggregate(entry).map(|available| event(target, available))
    }

    /// 只委托整表面的单色半透明 wash；应用 Scene 与回退保持原样，避免编码值混合使锁屏变暗。
    pub(crate) fn prepare_scene<'a>(
        &mut self,
        manager: Option<&EtherCompositionManagerV1>,
        surface: &WlSurface,
        scene: &'a kanesumi_canvas::Scene,
        size: kanesumi_core::Size,
    ) -> std::borrow::Cow<'a, kanesumi_canvas::Scene> {
        use std::borrow::Cow;
        let Some(manager) = manager.filter(|m| m.version() >= 5) else {
            return Cow::Borrowed(scene);
        };
        let Some(entry) = self
            .targets
            .iter_mut()
            .find(|t| t.surfaces.iter().any(|s| s.surface == *surface))
        else {
            return Cow::Borrowed(scene);
        };
        let candidate = if entry.material.region.is_none() {
            uniform_overlay(scene, size)
        } else {
            None
        };
        let slot = entry
            .surfaces
            .iter_mut()
            .find(|s| s.surface == *surface)
            .unwrap();
        let overlay = (slot.available == Some(true)).then_some(candidate).flatten();
        if slot.overlay != overlay {
            let (rgb, a) = overlay
                .map(|c| {
                    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
                    ((q(c.r) << 16) | (q(c.g) << 8) | q(c.b), c.a as f64)
                })
                .unwrap_or((0, 0.0));
            if let Some(proxy) = &slot.ether {
                manager.set_backdrop_linear_overlay(proxy, rgb, a);
            }
            slot.overlay = overlay;
        }
        if overlay.is_some() {
            Cow::Owned(kanesumi_canvas::Scene::default())
        } else {
            Cow::Borrowed(scene)
        }
    }
}

fn uniform_overlay(
    scene: &kanesumi_canvas::Scene,
    size: kanesumi_core::Size,
) -> Option<kanesumi_core::Color> {
    let [kanesumi_canvas::SceneCommand::FillRect {
        color,
        rect,
        corner_radius,
    }] = scene.commands.as_slice()
    else {
        return None;
    };
    (*corner_radius == 0.0
        && color.a > 0.0
        && color.a < 1.0
        && rect.origin.x <= 0.0
        && rect.origin.y <= 0.0
        && rect.right() >= size.width
        && rect.bottom() >= size.height)
        .then_some(*color)
}

/// capabilities bitfield 里是否置了 blur 位（未知位不影响判断）。
fn bg_blur_capable(flags: u32) -> bool {
    flags & bg_manager::Capability::Blur.bits() != 0
}

/// 能力出口：合成器侧模糊全局在且 blur 位已置（capabilities 未到 = false）。
fn bg_backdrop_available(blur: Option<bool>) -> bool {
    blur == Some(true)
}

/// 材质阶段：背后模糊没有壁纸取样源，故仅 `Behind` 材质成立。
fn bg_material_available(blur: Option<bool>, source: BackdropSource) -> bool {
    bg_backdrop_available(blur) && source == BackdropSource::Behind
}

/// 材质区域 → `wl_region` 矩形（表面局部逻辑坐标，四舍五入到整像素）。
/// `region: None` 用表面尺寸换算成整表面；两者都拿不到时返回 None（撤销效果，不画错）。
fn blur_region_rect(
    region: Option<kanesumi_core::Rect>,
    size: Option<(f32, f32)>,
) -> Option<(i32, i32, i32, i32)> {
    if let Some(r) = region {
        let (w, h) = (r.size.width.round() as i32, r.size.height.round() as i32);
        return (w > 0 && h > 0).then(|| {
            (
                r.origin.x.round() as i32,
                r.origin.y.round() as i32,
                w,
                h,
            )
        });
    }
    let (w, h) = size?;
    let (w, h) = (w.round() as i32, h.round() as i32);
    (w > 0 && h > 0).then_some((0, 0, w, h))
}

/// 把材质区域交给合成器。协议里 null 表示撤销效果，所以「整表面」也必须给具体区域；
/// 区域是双缓冲状态，调用方随后提交表面使其生效。
fn apply_blur_region<D>(
    compositor: &WlCompositor,
    qh: &QueueHandle<D>,
    effect: &ExtBackgroundEffectSurfaceV1,
    region: Option<kanesumi_core::Rect>,
    size: Option<(f32, f32)>,
) where
    D: Dispatch<WlRegion, ()> + 'static,
{
    match blur_region_rect(region, size) {
        Some((x, y, w, h)) => {
            let wl_region = compositor.create_region(qh, ());
            wl_region.add(x, y, w, h);
            effect.set_blur_region(Some(&wl_region));
            // 协议是拷贝语义：设置后可以立刻销毁客户端区域对象。
            wl_region.destroy();
        }
        None => {
            // 没有可表达的区域 → 撤销效果，宁可无模糊也不要画错。
            effect.set_blur_region(None);
        }
    }
}

impl Drop for Backdrops {
    fn drop(&mut self) {
        for entry in &mut self.targets {
            for s in &mut entry.surfaces {
                s.release();
            }
        }
    }
}

fn aggregate(entry: &TargetBackdrop) -> Option<bool> {
    availability_state(entry.surfaces.iter().map(|s| s.available))
}

fn availability_state(states: impl Iterator<Item = Option<bool>>) -> Option<bool> {
    let mut any = false;
    let mut pending = false;
    for state in states {
        any = true;
        match state {
            Some(false) => return Some(false),
            None => pending = true,
            Some(true) => {}
        }
    }
    if !any {
        Some(false)
    } else if pending {
        None
    } else {
        Some(true)
    }
}

fn event(target: BackdropTarget, available: bool) -> LayerEvent {
    LayerEvent::BackdropAvailability { target, available }
}

#[cfg(test)]
mod tests {
    use super::{
        availability_state, bg_backdrop_available, bg_blur_capable, bg_material_available,
        blur_region_rect,
    };
    use crate::layers::BackdropSource;
    use kanesumi_core::Rect;

    #[test]
    fn bg_capability_requires_the_blur_bit() {
        assert!(!bg_blur_capable(0), "没有能力位 → 回退");
        assert!(bg_blur_capable(1), "Capability::Blur = 1");
        assert!(bg_blur_capable(0b101), "未知位不能带走 blur 位");
        assert!(!bg_blur_capable(0b10), "只有未知位 → 仍不可用");
    }

    #[test]
    fn bg_blur_is_the_backdrop_outlet_only_for_behind() {
        assert!(
            !bg_backdrop_available(None),
            "capabilities 未到之前按不可用处理"
        );
        assert!(!bg_backdrop_available(Some(false)));
        assert!(bg_backdrop_available(Some(true)));
        assert!(bg_material_available(Some(true), BackdropSource::Behind));
        assert!(
            !bg_material_available(Some(true), BackdropSource::Wallpaper),
            "壁纸源保持现状：不做合成器模糊，走应用回退"
        );
        assert!(!bg_material_available(None, BackdropSource::Behind));
    }

    #[test]
    fn blur_region_rounds_to_whole_pixels_and_uses_size_for_whole_surface() {
        assert_eq!(
            blur_region_rect(None, Some((320.4, 629.6))),
            Some((0, 0, 320, 630)),
            "region: None = 整个表面，用表面逻辑尺寸换算"
        );
        assert_eq!(
            blur_region_rect(Some(Rect::new(10.4, 20.6, 300.5, 80.49)), None),
            Some((10, 21, 301, 80))
        );
        assert_eq!(
            blur_region_rect(Some(Rect::new(0.0, 0.0, 10.0, 10.0)), Some((320.0, 630.0))),
            Some((0, 0, 10, 10)),
            "显式区域优先于整表面"
        );
        assert_eq!(blur_region_rect(None, None), None);
        assert_eq!(blur_region_rect(Some(Rect::new(0.0, 0.0, 0.0, 120.0)), None), None);
        assert_eq!(blur_region_rect(None, Some((0.0, 630.0))), None);
    }

    #[test]
    fn uniform_overlay_delegates_only_a_complete_translucent_wash() {
        use kanesumi_canvas::Scene;
        use kanesumi_core::{MetroTheme, Size, ThemeColor};
        let size = Size::new(100.0, 60.0);
        let color = ThemeColor::Overlay.alpha(0.5).resolve(&MetroTheme::ether_dark());
        let mut scene = Scene::default();
        scene.fill_rect(color, Rect::new(0.0, 0.0, 100.0, 60.0));
        assert_eq!(super::uniform_overlay(&scene, size), Some(color));
        scene.fill_rect(color, Rect::new(0.0, 0.0, 10.0, 10.0));
        assert_eq!(super::uniform_overlay(&scene, size), None, "混合前景必须保留原绘制");
        scene.commands.clear();
        scene.fill_rect(color, Rect::new(0.0, 0.0, 99.0, 60.0));
        assert_eq!(
            super::uniform_overlay(&scene, size),
            None,
            "局部矩形不得扩成全屏 wash"
        );
        scene.commands.clear();
        scene.fill_rect(color.with_alpha(1.0), Rect::new(0.0, 0.0, 100.0, 60.0));
        assert_eq!(super::uniform_overlay(&scene, size), None);
    }

    #[test]
    fn primary_available_must_wait_for_secondary() {
        assert_eq!(availability_state([Some(true), None].into_iter()), None);
        assert_eq!(
            availability_state([Some(true), Some(true)].into_iter()),
            Some(true)
        );
    }

    #[test]
    fn any_failed_output_requires_client_fallback() {
        assert_eq!(
            availability_state([Some(true), Some(false)].into_iter()),
            Some(false)
        );
        assert_eq!(
            availability_state([None, Some(false)].into_iter()),
            Some(false)
        );
        assert_eq!(availability_state([].into_iter()), Some(false));
    }
}
