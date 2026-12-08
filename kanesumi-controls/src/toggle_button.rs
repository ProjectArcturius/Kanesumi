// MetroToggleButton —— 可切换按钮（两态 / 三态）。参 CONTROL_SPEC §60。
//
// 数据源：`microsoft-ui-xaml/dev/CommonStyles/ToggleButton_themeresources_v1.xaml`
// （WinUI 2 `winui2/main`，2026-12-07 取）：
// - 底 `ToggleButtonBackground` = BaseLow（本库 `control_fill`）；悬停 = BaseHigh 10%；
//   按下 = BaseMediumLow 40%；四态硬切换（`DiscreteObjectKeyFrame KeyTime="0"`）。
// - 选中底 `ToggleButtonBackgroundChecked` = 强调色；选中悬停 = `SystemAccentColorDark1`
//   （暗）/ `Light1`（亮）；选中按下 = BaseMediumLow；选中前景
//   `ToggleButtonForegroundChecked` = `SystemControlHighlightAltChromeWhiteBrush`（白）。
// - 边框 `ToggleButtonBorderBrush` 全为透明（Thickness 1）—— 视觉上无描边。
//
// Kanesumi 适配：选中前景恒白（任务书 §一），不取 `on_primary` 的按对比度取黑/白；
// 高对比按甲族（未选）/ 乙族选中（选中）取色，沿用 `hc` 的族表。

use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::typography::{TextStyle, TextVAlign};
use kanesumi_core::{Color, MetroTheme, Point, Rect, Size};
use kanesumi_element::Align;

use crate::button::PAD_X;
use crate::state::{ControlState, control_state};

/// 元素树动作：选中态变化。`None` = 不确定态（仅三态按钮会出现）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToggleChanged {
    pub checked: Option<bool>,
}

/// MetroToggleButton —— 可切换按钮。参 CONTROL_SPEC §60。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MetroToggleButton {
    pub label: String,
    /// 交互状态（Hovered / Pressed / Disabled）；Focused 由框架统一绘制焦点环。
    pub state: ControlState,
    /// `IsChecked`：`Some(true/false)` = 选中 / 未选；`None` = 不确定态。
    pub checked: Option<bool>,
    /// `IsThreeState`：点击循环是否经过不确定态（UWP 缺省 false）。
    pub is_three_state: bool,
    /// 可选 Reveal 样式（R0 §9.2 `ToggleButtonRevealStyle`，默认关）。
    pub reveal: bool,
}

impl Default for MetroToggleButton {
    fn default() -> Self {
        Self {
            label: String::new(),
            state: ControlState::Normal,
            checked: Some(false),
            is_three_state: false,
            reveal: false,
        }
    }
}

impl MetroToggleButton {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    /// builder：初始选中态。
    pub fn with_checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// builder：允许三态循环。
    pub fn with_three_state(mut self, three_state: bool) -> Self {
        self.is_three_state = three_state;
        self
    }

    /// 可选 Reveal 样式（R0 §9.2 `ToggleButtonRevealStyle`，默认关）。
    ///
    /// 未选三态同 Button；选中 / 选中悬停底 Accent，选中按下底 Accent 而回退
    /// BaseMediumLow（`HighlightBaseMediumLowRevealAccent`）。
    pub fn with_reveal(mut self, on: bool) -> Self {
        self.reveal = on;
        self
    }

    /// 编程式设置选中态（`None` = 不确定态）。
    pub fn set_checked(&mut self, checked: Option<bool>) {
        self.checked = checked;
    }

    /// `IsChecked` 的布尔视图（不确定态按未选处理）。
    pub fn is_checked(&self) -> bool {
        self.checked == Some(true)
    }

    /// UWP `Toggle()` 语义：未选 → 选中；选中 → 三态进不确定、两态回未选；
    /// 不确定 → 选中。返回新值。
    pub fn toggle(&mut self) -> Option<bool> {
        self.checked = match (self.checked, self.is_three_state) {
            (Some(true), true) => None,
            (Some(true), false) => Some(false),
            _ => Some(true),
        };
        self.checked
    }

    /// 固有尺寸：文本 + 左右 8，单行高 32（de-a2 统一高度）。
    pub fn measure(&self, engine: &TextEngine, style: TextStyle) -> Size {
        let text = engine.measure_with_spacing_weighted(
            &self.label,
            style.size,
            style.letter_spacing_em,
            style.weight,
        );
        let height = kanesumi_core::sizes::CONTROL_HEIGHT.max(style.line_height + 10.0);
        Size::new(text + PAD_X * 2.0, height)
    }

    /// 命中：整块矩形。
    pub fn hit_test(&self, rect: Rect, pos: Point) -> bool {
        rect.contains(pos)
    }

    /// 渲染：底 → 交互 tint →（高对比描边 / 焦点环）→ 标签。
    pub fn render(&self, theme: &MetroTheme, _engine: &TextEngine, rect: Rect, scene: &mut Scene) {
        self.render_chrome(theme, rect, scene);
        let fg = self.foreground(theme);
        let label_rect = Rect::new(
            rect.origin.x + PAD_X,
            rect.origin.y,
            (rect.size.width - PAD_X * 2.0).max(0.0),
            rect.size.height,
        );
        scene.label(
            self.label.clone(),
            label_rect,
            fg,
            theme.typography.body.with_v_align(TextVAlign::Center),
            TextAlign::Center,
        );
    }

    /// 只画按钮本体（底 / 交互 tint / 高对比描边 / 焦点环）。
    pub fn render_chrome(&self, theme: &MetroTheme, rect: Rect, scene: &mut Scene) {
        let indication = &theme.indication;
        let palette = theme.high_contrast_palette();
        let hc = palette.map(|p| self.hc_colors(p));

        // 可选 `ToggleButtonRevealStyle`（R0 §9.2）：未选三态同 Button；选中 / 选中悬停
        // 底 Accent，选中按下底 Accent（回退 BaseMediumLow）；不确定态按未选处理。
        let reveal = self.reveal && hc.is_none() && self.state != ControlState::Disabled;
        if reveal {
            use crate::reveal_style::{RevealBrush, border, fill};
            let corner = theme.tokens.corner_radius;
            let (fill_brush, border_brush) = match (self.checked, self.state) {
                (Some(true), ControlState::Pressed) => {
                    (RevealBrush::BaseMediumLowAccent, RevealBrush::Transparent)
                }
                (Some(true), _) => (RevealBrush::Accent, RevealBrush::Transparent),
                (_, ControlState::Pressed) => {
                    (RevealBrush::BaseMediumLowBaseLow, RevealBrush::Transparent)
                }
                (_, ControlState::Hovered) => {
                    (RevealBrush::BaseLow, RevealBrush::BaseMediumLowBaseLow)
                }
                _ => (RevealBrush::BaseLow, RevealBrush::Transparent),
            };
            fill(scene, rect, corner, theme, fill_brush);
            // 与 Button 同族厚度（`ButtonRevealBorderThemeThickness = 2`）。
            border(scene, rect, corner, 2.0, theme, border_brush);
        } else {
            let bg = hc.map_or_else(|| self.background(theme), |c| c.background);
            let bg = if self.state == ControlState::Disabled {
                bg.with_alpha(bg.a * indication.disabled_opacity)
            } else {
                bg
            };
            scene.fill_rounded_rect(bg, rect, theme.tokens.corner_radius);

            // 非高对比：未选悬停 / 按下叠 tint；选中悬停已是 accent 派生档、按下走
            // BaseMediumLow（底取 `control_fill` 再叠 press_tint），与一手状态表一致。
            if hc.is_none() {
                match (self.checked, self.state) {
                    (Some(true), ControlState::Pressed) => {
                        scene.fill_rect(indication.press_tint, rect);
                    }
                    (Some(true), _) => {}
                    (_, ControlState::Hovered) => scene.fill_rect(indication.hover_tint, rect),
                    (_, ControlState::Pressed) => scene.fill_rect(indication.press_tint, rect),
                    _ => {}
                }
            }
        }

        if let Some(c) = hc {
            scene.stroke_rounded_rect(c.border, rect, 2.0, theme.tokens.corner_radius);
        }

        if self.state == ControlState::Focused {
            match palette {
                Some(p) => crate::focus::draw_focus_ring_colors(
                    scene,
                    p.button_text,
                    p.button_face,
                    rect,
                    theme.tokens.corner_radius,
                ),
                None => crate::focus::draw_focus_ring(
                    scene,
                    indication.focus_stroke,
                    theme.scheme,
                    rect,
                    theme.tokens.corner_radius,
                ),
            }
        }
    }

    /// 按钮底色（按选中态与交互态取）。
    pub fn background(&self, theme: &MetroTheme) -> kanesumi_core::Color {
        if let Some(p) = theme.high_contrast_palette() {
            return self.hc_colors(p).background;
        }
        match (self.checked, self.state) {
            (Some(true), ControlState::Hovered) => theme.colors.primary_hover,
            (Some(true), ControlState::Pressed | ControlState::Disabled) => {
                theme.colors.control_fill
            }
            (Some(true), _) => theme.colors.primary,
            _ => theme.colors.control_fill,
        }
    }

    /// 前景色：选中恒白（一手源 `SystemControlHighlightAltChromeWhiteBrush`）。
    pub fn foreground(&self, theme: &MetroTheme) -> kanesumi_core::Color {
        if let Some(p) = theme.high_contrast_palette() {
            return self.hc_colors(p).foreground;
        }
        let base = if self.checked == Some(true) {
            Color::WHITE
        } else {
            theme.colors.on_surface
        };
        if self.state == ControlState::Disabled {
            base.with_alpha(base.a * theme.indication.disabled_opacity)
        } else {
            base
        }
    }

    fn hc_colors(&self, palette: kanesumi_core::HighContrastPalette) -> crate::hc::HcColors {
        if self.checked == Some(true) {
            crate::hc::item(palette, self.state, true)
        } else {
            crate::hc::surface(palette, self.state)
        }
    }
}

impl kanesumi_element::Widget for MetroToggleButton {
    fn default_align(&self) -> (Align, Align) {
        (Align::Start, Align::Center)
    }

    fn measure(&mut self, ctx: &mut kanesumi_element::MeasureCtx, _available: Size) -> Size {
        MetroToggleButton::measure(self, ctx.engine(), ctx.theme().typography.body)
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        let saved = self.state;
        self.state = control_state(ctx.state());
        let theme = *ctx.theme();
        self.render(&theme, ctx.engine(), ctx.rect(), scene);
        self.state = saved;
    }

    fn event(&mut self, ctx: &mut kanesumi_element::EventCtx, event: &kanesumi_element::Event) {
        use kanesumi_element::{Event, Key};
        match event {
            Event::Click => {
                self.toggle();
                ctx.emit(ToggleChanged {
                    checked: self.checked,
                });
                ctx.invalidate_paint();
                ctx.set_handled();
            }
            // 按 k-key-repeat §设计 4：按钮族忽略按住连发，只认首次按下。
            Event::KeyDown {
                key: Key::Enter | Key::Char(' '),
                repeat: false,
                ..
            } => {
                self.toggle();
                ctx.emit(ToggleChanged {
                    checked: self.checked,
                });
                ctx.invalidate_paint();
                ctx.set_handled();
            }
            _ => {}
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        Some(kanesumi_element::AccessInfo::new(
            kanesumi_element::AccessRole::Button,
            self.label.clone(),
            None,
            self.checked,
        ))
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Key, LayoutProps, Widget, WidgetId};

    fn harness(button: MetroToggleButton) -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(320.0, 200.0);
        let id = h.tree.insert_with(
            h.root(),
            button,
            LayoutProps::default()
                .with_h_align(Align::Start)
                .with_v_align(Align::Start),
        );
        h.frame();
        (h, id)
    }

    #[test]
    fn click_cycles_two_state_and_emits() {
        let (mut h, id) = harness(MetroToggleButton::new("加粗"));
        h.click(id);
        let acts = h.take::<ToggleChanged>();
        assert_eq!(acts.len(), 1);
        assert_eq!(acts[0].0, id);
        assert_eq!(acts[0].1.checked, Some(true));
        assert!(h.tree.get::<MetroToggleButton>(id).unwrap().is_checked());

        h.click(id);
        assert_eq!(h.take::<ToggleChanged>()[0].1.checked, Some(false));
        assert!(!h.tree.get::<MetroToggleButton>(id).unwrap().is_checked());
    }

    #[test]
    fn three_state_cycle_reaches_indeterminate() {
        let (mut h, id) = harness(
            MetroToggleButton::new("三态")
                .with_checked(true)
                .with_three_state(true),
        );
        h.click(id);
        assert_eq!(h.take::<ToggleChanged>()[0].1.checked, None);
        h.click(id);
        assert_eq!(h.take::<ToggleChanged>()[0].1.checked, Some(true));
        h.click(id);
        assert_eq!(h.take::<ToggleChanged>()[0].1.checked, None);
    }

    #[test]
    fn space_toggles_once() {
        let (mut h, _id) = harness(MetroToggleButton::new("斜体"));
        h.tab();
        h.key(Key::Char(' '));
        let acts = h.take::<ToggleChanged>();
        assert_eq!(acts.len(), 1);
        assert_eq!(acts[0].1.checked, Some(true));
    }

    #[test]
    fn checked_paints_accent_and_white() {
        use kanesumi_canvas::SceneCommand;
        let (h, _id) = harness(MetroToggleButton::new("选中").with_checked(true));
        let theme = MetroTheme::ether_dark();
        let mut scene = kanesumi_canvas::Scene::default();
        let button = MetroToggleButton::new("选中").with_checked(true);
        button.render(
            &theme,
            &h.engine,
            Rect::new(0.0, 0.0, 80.0, 32.0),
            &mut scene,
        );

        let fill = scene.commands.iter().find_map(|c| match c {
            SceneCommand::FillRect { color, .. } => Some(*color),
            _ => None,
        });
        assert_eq!(fill, Some(theme.colors.primary), "选中底 = 强调色");
        let text = scene.commands.iter().find_map(|c| match c {
            SceneCommand::Text { color, .. } => Some(*color),
            _ => None,
        });
        assert_eq!(text, Some(Color::WHITE), "选中前景 = 白");
    }

    #[test]
    fn single_line_height_is_32() {
        let (h, _id) = harness(MetroToggleButton::new("高度"));
        let button = MetroToggleButton::new("高度");
        let size = button.measure(&h.engine, MetroTheme::ether_dark().typography.body);
        assert_eq!(size.height, 32.0);
    }

    #[test]
    fn accessibility_reports_checked_state() {
        let button = MetroToggleButton::new("静音").with_checked(true);
        let info = button.accessibility().expect("可访问节点");
        assert_eq!(info.role, kanesumi_element::AccessRole::Button);
        assert_eq!(info.name, "静音");
        assert_eq!(info.checked, Some(true));
    }
}
