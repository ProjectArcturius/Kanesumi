//! 层级（投影）规格 —— 弹层与浮出容器的**唯一**深度来源。
//!
//! 出处：2026-11-30 用户要求对齐 GTK/Qt/Kirigami Gallery 的观感并参考 WinUI 投影。
//! 旧正典「无阴影」（`KANESUMI_DESIGN.md` §Ⅲ.1 铁律 6）只适用于平面控件；
//! 弹层 / 对话框若也只有纯色底，暗色下 surface 与 background 只差一档，层次会塌。
//!
//! 为什么不用模糊贴图：投影按圆角矩形的有符号距离直接求覆盖率 —— 与缩放无关、
//! 不占中间纹理、CPU 与 GPU 同公式（`shaders.wgsl.rs` 的 kind 7 与 `cpu_raster` 一致）。
//!
//! 三档规格取自 WinUI 2 的 `ThemeShadow` 与 GTK4 的 popover `box-shadow`：
//! 卡片最浅、浮出居中、对话框最深；`offset_y` 表示光源在上方，投影略向下落。

use kanesumi_core::accent::ColorScheme;
use kanesumi_core::color::Color;
use kanesumi_core::geometry::{CornerRadius, Rect};

use crate::scene::Scene;

/// 一档投影：`blur` 为边缘过渡总宽（逻辑 px），`offset_y` 为下沉距离，
/// 两档 alpha 分别用于深 / 浅主题（暗色底上黑色要更重才看得出层次）。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Elevation {
    pub blur: f32,
    pub offset_y: f32,
    pub alpha_dark: f32,
    pub alpha_light: f32,
}

impl Elevation {
    /// 卡片 / 分组容器：贴地，只在边缘给一点分离感。
    pub const CARD: Self = Self::new(6.0, 2.0, 0.34, 0.10);
    /// 浮出层：下拉、菜单、自动补全、提示。
    pub const FLYOUT: Self = Self::new(12.0, 4.0, 0.46, 0.16);
    /// 对话框：模态、层级最高。
    pub const DIALOG: Self = Self::new(24.0, 8.0, 0.58, 0.22);

    pub const fn new(blur: f32, offset_y: f32, alpha_dark: f32, alpha_light: f32) -> Self {
        Self {
            blur,
            offset_y,
            alpha_dark,
            alpha_light,
        }
    }

    /// 投影体矩形：按光源方向下沉。横向不扩，扩散由 `blur` 的边缘衰减承担。
    pub fn cast_rect(&self, rect: Rect) -> Rect {
        Rect::new(
            rect.origin.x,
            rect.origin.y + self.offset_y,
            rect.size.width,
            rect.size.height,
        )
    }

    /// 当前方案下的投影色（永远是黑，浅色主题降低不透明度）。
    pub fn color(&self, scheme: ColorScheme) -> Color {
        let alpha = match scheme {
            ColorScheme::Dark => self.alpha_dark,
            ColorScheme::Light => self.alpha_light,
        };
        Color::BLACK.with_alpha(alpha)
    }

    /// 画到 `rect` 之下（调用方先画投影、再画表面）。
    pub fn paint(&self, scene: &mut Scene, scheme: ColorScheme, rect: Rect, corner: CornerRadius) {
        scene.shadow(self.color(scheme), self.cast_rect(rect), corner, self.blur);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cast_rect_only_moves_down() {
        let r = Rect::new(10.0, 20.0, 100.0, 50.0);
        let s = Elevation::FLYOUT.cast_rect(r);
        assert_eq!(s.origin.x, r.origin.x);
        assert_eq!(s.origin.y, r.origin.y + Elevation::FLYOUT.offset_y);
        assert_eq!(s.size, r.size);
    }

    #[test]
    fn dark_shadow_is_stronger_than_light() {
        for e in [Elevation::CARD, Elevation::FLYOUT, Elevation::DIALOG] {
            assert!(e.color(ColorScheme::Dark).a > e.color(ColorScheme::Light).a);
        }
    }

    #[test]
    fn paint_emits_one_shadow_command() {
        let mut scene = Scene::default();
        Elevation::DIALOG.paint(
            &mut scene,
            ColorScheme::Dark,
            Rect::new(0.0, 0.0, 320.0, 200.0),
            CornerRadius::Square,
        );
        assert_eq!(scene.commands.len(), 1);
        assert!(matches!(
            scene.commands[0],
            crate::scene::SceneCommand::Shadow { blur, .. } if blur == Elevation::DIALOG.blur
        ));
    }
}
