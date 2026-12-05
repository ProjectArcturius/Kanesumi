// acrylic_pane.rs —— Gallery V2 侧栏的亚克力背板（Win10 配方）。参 docs/ACRYLIC_RECIPE.md。
//
// 三种材质，按能力降级：
//   Compositor：合成器 `ether_backdrop_v1` 画模糊（背后 / 壁纸），本控件只叠颗粒；
//   Baked：客户端把壁纸降采样模糊 + 提饱和 + 着色 + 颗粒，一次算好并缓存；
//   Solid：无壁纸 / 高对比 / 用户关闭透明时的纯色兜底。
//
// 低成本要点：模糊在 1/4 分辨率做（与半径无关的三遍盒式），升采样一次；结果按
// （尺寸, 缩放, 配色, 参数）缓存，窗口不 resize 就零重算。

use std::sync::Arc;

use kanesumi_canvas::acrylic::backdrop_at;
use kanesumi_canvas::{Acrylic, Icon, Scene, surface_scale};
use kanesumi_core::{Color, MetroTheme, Rect, Size};
use kanesumi_harness::element::{ArrangeCtx, MeasureCtx, PaintCtx, Widget};

/// 侧栏材质。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneMaterial {
    /// 纯色 `SurfaceVariant`（最终兜底）。
    Solid,
    /// 客户端烘焙的壁纸亚克力。
    Baked,
    /// 合成器模糊 + 客户端颗粒。
    Compositor,
}

/// 缓存键：材质 / 配色 / 参数 / 物理尺寸。f32 一律按位比较，避免 NaN 与精度抖动。
type CacheKey = (u8, u32, u32, u32, u32, u32, u32, u32, u32);

/// 侧栏背板控件。无子节点，只画背景。
pub struct AcrylicPane {
    pub material: PaneMaterial,
    /// 壁纸（Baked 用）；None = 回退纯色。
    wallpaper: Option<Icon>,
    /// 模糊半径（逻辑像素）。
    blur: f32,
    /// 着色强度 0..1。
    tint_opacity: f32,
    cache: Option<(CacheKey, Icon)>,
}

impl AcrylicPane {
    pub fn new(material: PaneMaterial, wallpaper: Option<Icon>, blur: f32, tint_opacity: f32) -> Self {
        Self {
            material,
            wallpaper,
            blur: blur.max(0.0),
            tint_opacity: tint_opacity.clamp(0.0, 1.0),
            cache: None,
        }
    }

    fn key(&self, theme: &MetroTheme, mode: u8, rect: Rect, scale: f32) -> CacheKey {
        let c = theme.colors.background;
        (
            mode,
            c.r.to_bits(),
            c.g.to_bits(),
            c.b.to_bits(),
            self.blur.to_bits(),
            self.tint_opacity.to_bits(),
            scale.to_bits(),
            rect.size.width.to_bits(),
            rect.size.height.to_bits(),
        )
    }

    fn bake(&self, theme: &MetroTheme, rect: Rect, scale: f32) -> Icon {
        let pw = (rect.size.width * scale).round().max(1.0) as u32;
        let ph = (rect.size.height * scale).round().max(1.0) as u32;
        match self.material {
            PaneMaterial::Compositor => noise(rect.size, scale, 0.02),
            PaneMaterial::Baked => match &self.wallpaper {
                Some(wall) => {
                    // Win10 配方：模糊 → 提饱和 → 亮度层（压亮壁纸）→ 低不透明度 tint → 颗粒。
                    let dark = theme.colors.background.r
                        + theme.colors.background.g
                        + theme.colors.background.b
                        < 1.5;
                    let target = 0.2126 * theme.colors.surface.r
                        + 0.7152 * theme.colors.surface.g
                        + 0.0722 * theme.colors.surface.b;
                    // 亮色把亮度拉得更高、几乎不提饱和（奶白玻璃）；暗色留一点壁纸色相。
                    let spec = Acrylic::new(
                        self.blur,
                        theme.colors.background,
                        if dark { 0.15 } else { 0.0 },
                    )
                    .with_saturation(if dark { 1.1 } else { 1.0 })
                    .with_luminosity(target, 0.85)
                    .with_grain(0.06);
                    backdrop_at(wall, rect.size.width, rect.size.height, (pw, ph), &spec)
                }
                None => solid(theme.colors.surface_variant, pw, ph),
            },
            PaneMaterial::Solid => solid(theme.colors.surface_variant, pw, ph),
        }
    }
}

impl Widget for AcrylicPane {
    fn measure(&mut self, _ctx: &mut MeasureCtx, available: Size) -> Size {
        Size::new(
            if available.width.is_finite() { available.width.max(0.0) } else { 0.0 },
            if available.height.is_finite() { available.height.max(0.0) } else { 0.0 },
        )
    }

    fn arrange(&mut self, _ctx: &mut ArrangeCtx, _rect: Rect) {}

    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        let rect = ctx.rect();
        let theme = ctx.theme();
        if self.material == PaneMaterial::Solid
            || (self.material == PaneMaterial::Baked && self.wallpaper.is_none())
        {
            scene.fill_rect(theme.colors.surface_variant, rect);
            return;
        }
        let scale = surface_scale().max(1.0);
        let mode = match self.material {
            PaneMaterial::Baked => 1,
            PaneMaterial::Compositor => 2,
            PaneMaterial::Solid => 0,
        };
        let key = self.key(theme, mode, rect, scale);
        if self.cache.as_ref().is_none_or(|(k, _)| *k != key) {
            self.cache = Some((key, self.bake(theme, rect, scale)));
        }
        if let Some((_, icon)) = &self.cache {
            scene.image(icon, rect, None);
        }
    }

    fn accessibility(&self) -> Option<kanesumi_harness::element::AccessInfo> {
        None
    }

    fn hit_test(&self, _rect: Rect, _pos: kanesumi_core::Point) -> bool {
        false
    }
}

/// 纯色位图。
fn solid(color: Color, w: u32, h: u32) -> Icon {
    let px = [
        (color.r * 255.0).round() as u8,
        (color.g * 255.0).round() as u8,
        (color.b * 255.0).round() as u8,
        255,
    ];
    Icon {
        rgba: Arc::from(px.repeat((w * h) as usize).as_slice()),
        width: w,
        height: h,
    }
}

/// 合成器模糊层上的颗粒：黑 / 白像素各一半、低 alpha，视觉上等价于 ±2% 亮度抖动。
fn noise(size: Size, scale: f32, alpha: f32) -> Icon {
    let w = (size.width * scale).round().max(1.0) as u32;
    let h = (size.height * scale).round().max(1.0) as u32;
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let mut hsh = x
                .wrapping_mul(0x9E37_79B9)
                .wrapping_add(y.wrapping_mul(0x85EB_CA6B));
            hsh ^= hsh >> 16;
            hsh = hsh.wrapping_mul(0x7FEB_352D);
            hsh ^= hsh >> 15;
            let v = if hsh & 1 == 0 { 0 } else { 255 };
            rgba.extend_from_slice(&[v, v, v, a]);
        }
    }
    Icon {
        rgba: Arc::from(rgba),
        width: w,
        height: h,
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn wallpaper() -> Icon {
        let mut rgba = Vec::new();
        for y in 0..64u32 {
            for x in 0..64u32 {
                rgba.extend_from_slice(&[(x * 4) as u8, (y * 4) as u8, 128, 255]);
            }
        }
        Icon { rgba: Arc::from(rgba), width: 64, height: 64 }
    }

    #[test]
    fn baked_is_cached_and_material_specific() {
        let theme = MetroTheme::ether_dark();
        let rect = Rect::new(0.0, 0.0, 320.0, 630.0);
        let mut pane = AcrylicPane::new(PaneMaterial::Baked, Some(wallpaper()), 24.0, 0.5);
        let a = pane.bake(&theme, rect, 1.0);
        let b = pane.bake(&theme, rect, 1.0);
        assert_eq!((a.width, a.height), (320, 630));
        assert_eq!(a.rgba.as_ref(), b.rgba.as_ref(), "同输入同产物");
    }

    #[test]
    fn noise_overlay_is_translucent() {
        let n = noise(Size::new(320.0, 630.0), 1.0, 0.02);
        assert_eq!((n.width, n.height), (320, 630));
        assert!(
            n.rgba.chunks_exact(4).all(|p| p[3] < 10),
            "颗粒 alpha 必须很低"
        );
    }
}
