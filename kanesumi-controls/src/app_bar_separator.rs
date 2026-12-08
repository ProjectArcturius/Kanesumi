// MetroAppBarSeparator —— 命令栏竖线分隔。参 CONTROL_SPEC §67。
//
// 数据源：`microsoft-ui-xaml/dev/CommonStyles/AppBarSeparator_themeresources_v1.xaml`：
// - `AppBarSeparatorWidth = 1`（线宽），`AppBarSeparatorMargin = 16,12,15,12`
//   （左 16 / 上 12 / 右 15 / 下 12）；
// - 前景 `AppBarSeparatorForeground` → `SystemControlForegroundBaseMediumLowBrush`：
//   暗 `#66FFFFFF`、亮 `#66000000`（BaseMediumLow 40%，参 UWP_PRIMARY_SOURCES §3.1）；
// - 竖线在 `FullSize` 拉伸、在 `Compact` 取高 `AppBarThemeCompactHeight`（40）顶对齐。
//
// Kanesumi 取 `FullSize` 语义：固有高 40，纵向 `Stretch` 撑满命令行；线上下各让 12。
// 它不是可交互控件（v1 `IsTabStop=False`），无焦点、无动作、不进无障碍树。

use kanesumi_canvas::Scene;
use kanesumi_core::{Color, MetroTheme, Rect, Size};
use kanesumi_element::Align;

use crate::state::{ControlState, control_state};

/// 线宽（`AppBarSeparatorWidth = 1`）。
pub(crate) const APP_BAR_SEPARATOR_LINE: f32 = kanesumi_core::sizes::app_bar::SEPARATOR_LINE;
/// 左边距（`AppBarSeparatorMargin` 左 16）。
pub(crate) const APP_BAR_SEPARATOR_LEFT: f32 = kanesumi_core::sizes::app_bar::SEPARATOR_LEFT;
/// 右边距（`AppBarSeparatorMargin` 右 15）。
pub(crate) const APP_BAR_SEPARATOR_RIGHT: f32 = kanesumi_core::sizes::app_bar::SEPARATOR_RIGHT;
/// 上下边距（`AppBarSeparatorMargin` 上 / 下 12）。
pub(crate) const APP_BAR_SEPARATOR_VERTICAL: f32 = kanesumi_core::sizes::app_bar::SEPARATOR_VERTICAL;
/// 固有高（`AppBarThemeCompactHeight` 40；FullSize 下由宿主拉伸）。
pub(crate) const APP_BAR_SEPARATOR_HEIGHT: f32 = kanesumi_core::sizes::app_bar::SEPARATOR_HEIGHT;

/// MetroAppBarSeparator —— 命令栏竖线分隔。参 CONTROL_SPEC §67。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct MetroAppBarSeparator {
    /// 禁用时线条随前景降透明度；分隔线本身不接受输入。
    pub state: ControlState,
}

impl Default for MetroAppBarSeparator {
    fn default() -> Self {
        Self {
            state: ControlState::Normal,
        }
    }
}

impl MetroAppBarSeparator {
    pub fn new() -> Self {
        Self::default()
    }

    /// 固有尺寸：1 + 16 + 15 = 32 宽、40 高。
    pub fn measure(&self) -> Size {
        Size::new(
            APP_BAR_SEPARATOR_LEFT + APP_BAR_SEPARATOR_LINE + APP_BAR_SEPARATOR_RIGHT,
            APP_BAR_SEPARATOR_HEIGHT,
        )
    }

    /// 线条矩形：左右按 v1 边距，上下各让 12；宿主拉高时线随之变长。
    pub fn line_rect(&self, rect: Rect) -> Rect {
        Rect::new(
            rect.origin.x + APP_BAR_SEPARATOR_LEFT,
            rect.origin.y + APP_BAR_SEPARATOR_VERTICAL,
            APP_BAR_SEPARATOR_LINE,
            (rect.size.height - APP_BAR_SEPARATOR_VERTICAL * 2.0).max(0.0),
        )
    }

    /// 渲染：一枚 1 px 竖线。
    pub fn render(&self, theme: &MetroTheme, rect: Rect, scene: &mut Scene) {
        let line = self.line_rect(rect);
        if line.size.height <= 0.0 {
            return;
        }
        scene.fill_rect(self.foreground(theme), line);
    }

    /// 前景：BaseMediumLow 40%；高对比取 ButtonText / GrayText；禁用再乘 `disabled_opacity`。
    pub fn foreground(&self, theme: &MetroTheme) -> Color {
        if let Some(p) = theme.high_contrast_palette() {
            return if self.state == ControlState::Disabled {
                p.gray_text
            } else {
                p.button_text
            };
        }
        // `on_surface` 是 BaseHigh（100%），× BaseMediumLow（40%）即一手源的 `SystemBaseMediumLowColor`。
        let base = theme.colors.on_surface.with_alpha(theme.indication.base_medium_low);
        if self.state == ControlState::Disabled {
            base.with_alpha(base.a * theme.indication.disabled_opacity)
        } else {
            base
        }
    }
}

impl kanesumi_element::Widget for MetroAppBarSeparator {
    /// v1 `FullSize`：横向按自身 32 宽，纵向拉伸撑满命令行。
    fn default_align(&self) -> (Align, Align) {
        (Align::Start, Align::Stretch)
    }

    fn measure(&mut self, _ctx: &mut kanesumi_element::MeasureCtx, _available: Size) -> Size {
        MetroAppBarSeparator::measure(self)
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        let saved = self.state;
        self.state = control_state(ctx.state());
        let theme = *ctx.theme();
        self.render(&theme, ctx.rect(), scene);
        self.state = saved;
    }

    /// 装饰件：不占 Tab 位、不进无障碍树（v1 `IsTabStop=False`）。
    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_canvas::SceneCommand;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{LayoutProps, Widget};

    #[test]
    fn measures_32_by_40_from_v1_margins() {
        let separator = MetroAppBarSeparator::new();
        assert_eq!(separator.measure(), Size::new(32.0, 40.0));
    }

    #[test]
    fn line_is_one_px_with_16_12_insets() {
        let theme = MetroTheme::ether_dark();
        let separator = MetroAppBarSeparator::new();
        let mut scene = Scene::default();
        separator.render(&theme, Rect::new(10.0, 20.0, 32.0, 56.0), &mut scene);
        let line = scene.commands.iter().find_map(|c| match c {
            SceneCommand::FillRect { rect, color, .. } => Some((*rect, *color)),
            _ => None,
        });
        let (rect, color) = line.expect("应有一条竖线");
        assert_eq!(rect, Rect::new(26.0, 32.0, 1.0, 32.0));
        assert_eq!(color, theme.colors.on_surface.with_alpha(0.4));
    }

    #[test]
    fn disabled_line_fades_by_disabled_opacity() {
        let theme = MetroTheme::ether_dark();
        let mut separator = MetroAppBarSeparator::new();
        separator.state = ControlState::Disabled;
        let color = separator.foreground(&theme);
        assert!((color.a - 0.4 * theme.indication.disabled_opacity).abs() < 1e-6);
    }

    #[test]
    fn high_contrast_uses_button_text() {
        let theme = MetroTheme::high_contrast(kanesumi_core::HighContrastPalette::HC_BLACK);
        let separator = MetroAppBarSeparator::new();
        assert_eq!(
            separator.foreground(&theme),
            kanesumi_core::HighContrastPalette::HC_BLACK.button_text
        );
    }

    #[test]
    fn separator_is_decorative_and_stretches_vertically() {
        let mut h = TestHarness::new(200.0, 120.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroAppBarSeparator::new(),
            LayoutProps::default().with_h_align(Align::Start),
        );
        h.frame();
        assert_eq!(h.rect(id).size.width, 32.0);
        assert_eq!(h.rect(id).size.height, 120.0, "纵向撑满命令行");
        assert!(!h.tree.get::<MetroAppBarSeparator>(id).unwrap().focusable());
        assert!(
            h.tree
                .get::<MetroAppBarSeparator>(id)
                .unwrap()
                .accessibility()
                .is_none(),
            "装饰件不进无障碍树"
        );
        h.tab();
        assert_ne!(h.tree.focused(), Some(id));
        h.assert_contained();
        h.assert_paint_within(id, kanesumi_element::Insets::ZERO);
    }
}
