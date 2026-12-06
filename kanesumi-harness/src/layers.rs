// layers — 合成图层（G3-b）：App 侧的图层命令与事件。参 Ether docs/GPU_COMPOSITION_PLAN.md G3。
//
// DirectComposition 式分工：App 把一块内容（一张 Scene）交给外壳，外壳把它光栅进一个独立子表面
// **只画一次**；位移 / 不透明度动画交给合成器（`ether_composition_v1`）按自己的时钟推进，
// 动画期间 App 与外壳都不重画、不提交。
//
// 用法：App 持一个 `LayerQueue`，在 update / 事件处理里推命令；外壳每帧经 `App::take_layer_commands`
// 取走执行；合成器回报的完成 / 打断经 `App::on_layer_event` 送回。本模块跨平台（纯数据），
// 平台实现见 `platform/layers.rs`。
//
// 语义约定：
// - 图层是**纯视觉**的：不接收输入（外壳给子表面设空输入区域），命中仍由 App 按布局判定
//   （参 COMPOSITION 契约 12）。
// - 图层矩形是相对父表面的逻辑坐标；层叠按创建顺序，后建的在上，全部在父表面内容之上。
// - 合成器不支持 `ether_composition_v1` 时：Animate 直接跳到终值并立即回报 Done，
//   SetOpacity 被忽略（`LayerEvent::Unsupported` 只发一次），功能不缺、只是没有动画。
// - 合成器只有 v1（无裁剪）：SetClip 被忽略，AnimateClip 立即回报 Done —— 图层完整可见、没有推开动画。

use kanesumi_canvas::Scene;
use kanesumi_core::Rect;

/// 图层标识（App 自选，进程内唯一）。
///
/// 字段不公开（tp-x2）：外壳按 id 记账，应用自造一个同值 id 就能碰到别人的图层。
/// 构造用 [`LayerId::new`]，读数值用 [`LayerId::get`]。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LayerId(u32);

impl LayerId {
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

/// 图层挂在哪个表面上。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LayerParent {
    /// 主表面（窗口 / layer-shell 主表面）。
    Main,
    /// 第 i 个浮层（`App::floating_*` 的索引）。
    Floating(usize),
}

/// 背板挂载目标；坐标与该表面的逻辑坐标相同。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BackdropTarget {
    Main,
    Floating(usize),
    Layer(LayerId),
}

/// 背板取样源（协议 `ether_backdrop_v1.set_source`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum BackdropSource {
    /// 会话壁纸（缺省；锁屏与 Dock 这类静态背板用）。
    #[default]
    Wallpaper,
    /// 合成器里本表面之下**此刻已合成的一切**（壁纸 + 桌面 + 窗口 + 下层图层）。
    Behind,
}

/// 背板材质。独立锁屏壁纸仍由应用回退绘制，参 Ether backdrop_m3/PROTOCOL.md。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct BackdropMaterial {
    pub blur: f32,
    pub tint_rgb: u32,
    pub tint_opacity: f32,
    pub region: Option<Rect>,
    /// 取样源；缺省壁纸，保持 Dock / 锁屏现状。
    pub source: BackdropSource,
}

impl BackdropMaterial {
    /// 壁纸源材质构造（`#[non_exhaustive]` 后外部不能再写字面量）。
    pub fn new(blur: f32, tint_rgb: u32, tint_opacity: f32, region: Option<Rect>) -> Self {
        Self {
            blur,
            tint_rgb,
            tint_opacity,
            region,
            source: BackdropSource::Wallpaper,
        }
    }

    /// 换取样源（`Behind` = 窗口背后实时合成内容）。
    pub fn with_source(mut self, source: BackdropSource) -> Self {
        self.source = source;
        self
    }
}

/// cubic-bezier 缓动曲线 (x1, y1, x2, y2)。
pub type Curve = [f32; 4];

/// UWP 开曲线（弹层 / 面板展开、入场）。参 Kanesumi docs/UWP_PRIMARY_SOURCES.md。
pub const CURVE_UWP_OPEN: Curve = [0.1, 0.9, 0.2, 1.0];
/// UWP 关曲线（收起、离场）。
pub const CURVE_UWP_CLOSE: Curve = [0.7, 0.0, 1.0, 0.5];

/// 一次合成器动画：从当前呈现值过渡到 `to_*`。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct LayerAnim {
    /// App 自选序号，完成 / 打断事件原样带回。
    pub serial: u32,
    pub duration_ms: u32,
    pub delay_ms: u32,
    pub curve: Curve,
    /// 终点视觉偏移（逻辑像素，叠加在图层矩形位置上）。
    pub to_x: f32,
    pub to_y: f32,
    /// 终点不透明度 0..1。
    pub to_opacity: f32,
}

impl LayerAnim {
    /// 图层动画的完整构造（`#[non_exhaustive]` 后外部不能再写字面量）。
    pub const fn new(
        serial: u32,
        duration_ms: u32,
        delay_ms: u32,
        curve: Curve,
        to_x: f32,
        to_y: f32,
        to_opacity: f32,
    ) -> Self {
        Self {
            serial,
            duration_ms,
            delay_ms,
            curve,
            to_x,
            to_y,
            to_opacity,
        }
    }
}

/// 裁剪内缩（逻辑像素，自图层四边向内量；全 0 = 不裁）。协议 `ether_visual_v1.set_clip`（v2）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LayerInsets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

/// 一次合成器裁剪动画：从当前呈现内缩过渡到 `to`（v2；与 `LayerAnim` 两路独立，互不取消）。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct LayerClipAnim {
    /// App 自选序号；与 `LayerAnim` 共用完成 / 打断事件，两路序号须互不重复。
    pub serial: u32,
    pub duration_ms: u32,
    pub delay_ms: u32,
    pub curve: Curve,
    pub to: LayerInsets,
}

impl LayerClipAnim {
    /// 裁剪动画的完整构造（`#[non_exhaustive]` 后外部不能再写字面量）。
    pub const fn new(
        serial: u32,
        duration_ms: u32,
        delay_ms: u32,
        curve: Curve,
        to: LayerInsets,
    ) -> Self {
        Self {
            serial,
            duration_ms,
            delay_ms,
            curve,
            to,
        }
    }
}

/// App → 外壳的图层命令。
///
/// 加 `#[non_exhaustive]`：合成器能力只增不减，命令族会继续长新变体，
/// 外壳侧穷举须留通配（参 reports/tp-d4-final.md F6）。
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum LayerCommand {
    /// None 撤销材质；能力由 BackdropAvailability 异步回报，不能先假定可用。
    SetBackdrop { target: BackdropTarget, material: Option<BackdropMaterial> },
    /// 主表面不透明区域声明（对应 `wl_surface.set_opaque_region`）。
    ///
    /// 坐标是**内容坐标**（外壳加外框内缩后换算到表面坐标）；`None` = 撤销声明，合成器
    /// 按「整表面可能透明」处理。它只是给合成器的提示、**不改像素**：声明小于实际不透明
    /// 区只是少省一点合成，声明大于实际会把半透明处当不透明画（露下层）。
    ///
    /// 用途：只有侧栏要透出背景模糊时，把其余内容区声明成不透明，合成器才能跳过其后的
    /// 采样 / 混合（pf-3）。区域没变不要重发 —— 外壳按值比较，只重建一次 `wl_region`。
    SetOpaqueRegion { region: Option<Rect> },
    Create { id: LayerId, parent: LayerParent, rect: Rect },
    /// 设置内容并光栅一次（尺寸 = 图层矩形）。只在内容真的变了时发。
    SetContent { id: LayerId, scene: Scene },
    /// 改位置 / 尺寸（尺寸变化后需重新 SetContent）。
    SetRect { id: LayerId, rect: Rect },
    /// 立即设视觉偏移（取消进行中的动画）。
    SetOffset { id: LayerId, x: f32, y: f32 },
    /// 立即设不透明度（取消进行中的动画）。
    SetOpacity { id: LayerId, opacity: f32 },
    Animate { id: LayerId, anim: LayerAnim },
    /// 立即设裁剪内缩（取消进行中的裁剪动画，不碰位移动画）。合成器不支持 v2 时忽略。
    SetClip { id: LayerId, insets: LayerInsets },
    /// 裁剪动画。合成器不支持 v2 时立即回报 Done（不裁，内容直接完整可见）。
    AnimateClip { id: LayerId, anim: LayerClipAnim },
    Destroy { id: LayerId },
    // ── 合成滚动（fp4b）。参 Ether fp4-compositor-scroll.md §Ⅲ / §Ⅴ ──
    /// 建滚动器：内容子表面 + visual + scroller（manager < v3 时不建，回发 `Unsupported`）。
    /// `viewport` 为父表面逻辑坐标（同时是输入区）；`background` 0xAARRGGBB（未覆盖区填色）。
    CreateScroller {
        id: LayerId,
        parent: LayerParent,
        viewport: Rect,
        extent: (f32, f32),
        background: u32,
    },
    /// 视口 / 内容全长 / 背景色变化（双缓冲，随内容表面 commit）。
    SetScrollerGeometry { id: LayerId, viewport: Rect, extent: (f32, f32), background: u32 },
    /// 提交实现窗口的内容（resize + 光栅 + `set_realized` + commit，一次原子生效）。
    RealizeScroller { id: LayerId, realized: Rect, scene: Scene },
    /// 客户端主动滚动（立即生效，不经 commit）。
    ScrollerScrollBy { id: LayerId, serial: u32, dy: f32 },
    ScrollerScrollTo { id: LayerId, serial: u32, y: f32, animate: bool },
}

impl LayerCommand {
    /// 是否需要 `ether_composition_v1`（合成图层管理器）才能执行。
    ///
    /// 没有管理器时，`Create` / `CreateScroller` 只会退成 wl_subsurface + CPU 整页光栅，
    /// `SetContent` / `RealizeScroller` 就是那笔光栅本身 —— 外壳必须丢弃，不能建表面、
    /// 不能光栅。`SetBackdrop` 走 `ext_background_effect`，与合成图层无关，不在此列。
    /// 参 docs/elegance/reports/perf-1206.md §做什么-2。
    pub(crate) fn needs_composition_layer(&self) -> bool {
        matches!(
            self,
            Self::Create { .. }
                | Self::CreateScroller { .. }
                | Self::SetContent { .. }
                | Self::RealizeScroller { .. }
        )
    }
}

/// 外壳 → App 的图层事件。
///
/// 加 `#[non_exhaustive]`：协议回报会随合成器版本增加，App 侧穷举须留通配
///（参 reports/tp-d4-final.md F6）。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum LayerEvent {
    BackdropAvailability { target: BackdropTarget, available: bool },
    Done { id: LayerId, serial: u32 },
    Cancelled { id: LayerId, serial: u32 },
    /// 合成器不支持 `ether_composition_v1`（只发一次）：动画会被直接跳到终值。
    Unsupported,
    /// 滚动器每输出帧至多一次的采样位置（将要显示的值）与该帧目标呈现时刻
    /// （CLOCK_MONOTONIC ns）。
    ScrollerOffset { id: LayerId, x: f32, y: f32, present_ns: u64 },
    /// 滚动器相位变化（0=idle 1=interacting 2=inertia 3=animating）；
    /// `scroll_by` / `scroll_to` 完成时 `serial` 带其序号（否则 0）。
    ScrollerState { id: LayerId, phase: u32, serial: u32 },
}

/// App 侧命令队列：推命令，外壳每帧 `take`。
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct LayerQueue {
    commands: Vec<LayerCommand>,
}

impl LayerQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, c: LayerCommand) {
        self.commands.push(c);
    }

    pub fn create(&mut self, id: LayerId, parent: LayerParent, rect: Rect) {
        self.push(LayerCommand::Create { id, parent, rect });
    }

    pub fn set_content(&mut self, id: LayerId, scene: Scene) {
        self.push(LayerCommand::SetContent { id, scene });
    }

    pub fn animate(&mut self, id: LayerId, anim: LayerAnim) {
        self.push(LayerCommand::Animate { id, anim });
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    /// 外壳取走全部命令（保持推入顺序）。
    pub fn take(&mut self) -> Vec<LayerCommand> {
        std::mem::take(&mut self.commands)
    }
}

/// 回落语义（合成器无 `ether_composition_v1`）：一条 Animate 立即完成。
/// 返回应立即回报的事件。平台实现与单测共用。
pub fn fallback_events(id: LayerId, anim: &LayerAnim) -> [LayerEvent; 1] {
    [LayerEvent::Done { id, serial: anim.serial }]
}

/// 回落语义（合成器无 v2 裁剪）：一条 AnimateClip 立即完成。
pub fn fallback_clip_events(id: LayerId, anim: &LayerClipAnim) -> [LayerEvent; 1] {
    [LayerEvent::Done { id, serial: anim.serial }]
}

/// 协议 v2（裁剪）起始版本：visual 代理版本 ≥ 此值才发 set_clip / animate_clip。
pub const CLIP_SINCE_VERSION: u32 = 2;

/// 协议 v3（父表面矩形裁剪）起始版本：visual 代理版本 ≥ 此值才发 set_clip_rect / unset_clip。
/// 与 v2 内缩是两条独立通道，main 的 v2 行为不变；< 3 时矩形裁剪回退为不裁。
pub const CLIP_RECT_SINCE_VERSION: u32 = 3;

/// 协议 v3（合成器驱动滚动）起始版本：manager 版本 ≥ 此值才发 get_scroller。
/// < 3 时回退为客户端自己滚动（没有合成器跟随 / 惯性）。
pub const SCROLLER_SINCE_VERSION: u32 = 3;

/// 合成器是否支持 v3 的矩形裁剪 / 滚动器。绑 `set_clip_rect` / `unset_clip` / `get_scroller`
/// 前先探；返回 false 时调用方走「不裁 / 客户端自己滚」的回退，不报错。
pub fn supports_v3(proxy_version: u32) -> bool {
    proxy_version >= SCROLLER_SINCE_VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_preserves_order_and_drains() {
        let mut q = LayerQueue::new();
        let id = LayerId::new(7);
        q.create(id, LayerParent::Floating(0), Rect::new(0.0, 0.0, 10.0, 10.0));
        q.set_content(id, Scene::default());
        q.animate(
            id,
            LayerAnim { serial: 3, duration_ms: 350, delay_ms: 25, curve: CURVE_UWP_OPEN, to_x: 0.0, to_y: 0.0, to_opacity: 1.0 },
        );
        let cmds = q.take();
        assert_eq!(cmds.len(), 3);
        assert!(matches!(cmds[0], LayerCommand::Create { .. }));
        assert!(matches!(cmds[2], LayerCommand::Animate { anim: LayerAnim { serial: 3, .. }, .. }));
        assert!(q.is_empty(), "take 后清空");
    }

    #[test]
    fn fallback_completes_immediately() {
        let anim = LayerAnim { serial: 9, duration_ms: 200, delay_ms: 0, curve: CURVE_UWP_CLOSE, to_x: 0.0, to_y: 40.0, to_opacity: 0.0 };
        assert_eq!(fallback_events(LayerId::new(1), &anim), [LayerEvent::Done { id: LayerId::new(1), serial: 9 }]);
    }

    /// v3 门：< 3 一律回退（不裁 / 客户端自己滚），≥ 3 才允许绑新请求。
    #[test]
    fn v3_gate_requires_version_three() {
        assert_eq!((CLIP_SINCE_VERSION, CLIP_RECT_SINCE_VERSION, SCROLLER_SINCE_VERSION), (2, 3, 3));
        assert!(!supports_v3(0));
        assert!(!supports_v3(2), "v2 只保证内缩裁剪，矩形裁剪与滚动器须 >= 3");
        assert!(supports_v3(3));
        assert!(supports_v3(4));
    }

    #[test]
    fn backdrop_material_defaults_to_wallpaper_and_allows_behind() {
        let m = BackdropMaterial::new(24.0, 0x1C1C1C, 0.8, None);
        assert_eq!(m.source, BackdropSource::Wallpaper, "缺省保持 Dock / 锁屏现状");
        let m = m.with_source(BackdropSource::Behind);
        assert_eq!(m.source, BackdropSource::Behind);
        assert_eq!((m.blur, m.tint_rgb, m.tint_opacity), (24.0, 0x1C1C1C, 0.8));
    }

    /// 无管理器时只有「建层 / 提交内容 / 实现滚动器」四类命令必须丢；
    /// 背板命令走 ext_background_effect，必须保留（perf-1206 §做什么-2）。
    #[test]
    fn only_composition_layer_payloads_require_manager() {
        let id = LayerId::new(1);
        let rect = Rect::new(0.0, 0.0, 10.0, 10.0);
        let payloads = [
            LayerCommand::Create { id, parent: LayerParent::Main, rect },
            LayerCommand::CreateScroller {
                id,
                parent: LayerParent::Main,
                viewport: rect,
                extent: (10.0, 10.0),
                background: 0,
            },
            LayerCommand::SetContent { id, scene: Scene::default() },
            LayerCommand::RealizeScroller { id, realized: rect, scene: Scene::default() },
        ];
        for c in payloads {
            assert!(c.needs_composition_layer(), "必须丢弃：{c:?}");
        }
        let backdrop = LayerCommand::SetBackdrop {
            target: BackdropTarget::Main,
            material: None,
        };
        assert!(!backdrop.needs_composition_layer(), "背板不受影响，必须执行");
        let opaque = LayerCommand::SetOpaqueRegion { region: Some(rect) };
        assert!(!opaque.needs_composition_layer(), "不透明区域是表面属性，与合成图层无关");
        let other = LayerCommand::SetRect { id, rect };
        assert!(!other.needs_composition_layer(), "无图层时会自然空转，不在此列");
    }
}
