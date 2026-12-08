// MetroAppBarToggleButton —— 命令栏可切换按钮。参 CONTROL_SPEC §66。
//
// 数据源：`microsoft-ui-xaml/dev/CommonStyles/AppBarToggleButton_themeresources_v1.xaml`
//（v1 字典；非 v1 是 Win11 一代）：
// - 尺寸 / 标签 / 图标与 `AppBarButton` 同型（宽 68、图标 16、标签 12 pt）；
// - 未选底透明；悬停 `HighLightOverlayPointerOver`（ListLow 10%）、按下 ListMedium 20%；
// - 选中底 `BackgroundChecked` = **强调色**，选中悬停 / 按下底仍是 Accent，另叠
//   `HighLightOverlayCheckedPointerOver` / `…CheckedPressed` 两层中性高光；
// - 选中前景 `ForegroundChecked` = `SystemControlHighlightAltBaseHighBrush`：**不是白**，
//   是 BaseHigh（暗白 / 亮黑）—— 与 `MetroToggleButton` 的「选中恒白」不同，照 v1 取值；
// - 边框四态全透明（视觉无描边）；禁用前景 × `disabled_opacity`。
//
// 模板里的 `OverflowCheckGlyph` 只在溢出菜单中使用；本控件是主命令区形态，
// 不画勾（选中由强调色底表达）。dn-1b 的 CommandBar 溢出区若要勾，需另接线。

use kanesumi_canvas::Scene;
use kanesumi_canvas::text::TextEngine;
use kanesumi_core::{Color, CornerRadius, MetroTheme, Rect, Size};
use kanesumi_element::Align;

use crate::app_bar_button::{
    AppBarIcon, AppBarLabelPosition, AppBarShortcut, measure_app_bar, render_app_bar_content,
};
use crate::state::{ControlState, control_state};
use crate::symbol::Symbol;

/// 元素树动作：选中态变化。`None` = 不确定态（仅三态按钮会出现）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppBarToggleChanged {
    pub checked: Option<bool>,
}

/// MetroAppBarToggleButton —— 命令栏可切换按钮。参 CONTROL_SPEC §66。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MetroAppBarToggleButton {
    pub icon: AppBarIcon,
    pub label: String,
    pub label_position: AppBarLabelPosition,
    /// `IsChecked`：`Some(true/false)` = 选中 / 未选；`None` = 不确定态。
    pub checked: Option<bool>,
    /// `IsThreeState`：点击循环是否经过不确定态（UWP 缺省 false）。
    pub is_three_state: bool,
    /// 可选键盘加速键（只在控件持有焦点时匹配）。
    pub shortcut: Option<AppBarShortcut>,
    /// 可选 `AppBarToggleButtonRevealStyle`（默认关，参 R0 §9.2）。
    pub reveal: bool,
    pub state: ControlState,
}

impl MetroAppBarToggleButton {
    /// 按 `Symbol` 构建（UWP `Icon="Shuffle"` 的等价写法）。
    pub fn new(symbol: Symbol, label: impl Into<String>) -> Self {
        Self::with_icon(AppBarIcon::Symbol(symbol), label)
    }

    /// 任意图标来源。
    pub fn with_icon(icon: AppBarIcon, label: impl Into<String>) -> Self {
        Self {
            icon,
            label: label.into(),
            label_position: AppBarLabelPosition::Bottom,
            checked: Some(false),
            is_three_state: false,
            shortcut: None,
            reveal: false,
            state: ControlState::Normal,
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

    /// builder：标签位置（默认 Bottom）。
    pub fn with_label_position(mut self, position: AppBarLabelPosition) -> Self {
        self.label_position = position;
        self
    }

    /// builder：键盘加速键。
    pub fn with_shortcut(mut self, shortcut: AppBarShortcut) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    /// 可选 Reveal 样式（R0 §9.2 `AppBarToggleButtonRevealStyle`，默认关）。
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

    /// 固有尺寸：与 AppBarButton 同（68 宽；带标签 56、折叠 40）。
    pub fn measure(&self, engine: &TextEngine) -> Size {
        measure_app_bar(engine, &self.label, self.label_position)
    }

    /// 命中：整块矩形。
    pub fn hit_test(&self, rect: Rect, pos: kanesumi_core::Point) -> bool {
        rect.contains(pos)
    }

    /// 渲染：底 / Reveal → 图标 →（标签）。
    pub fn render(&self, theme: &MetroTheme, engine: &TextEngine, rect: Rect, scene: &mut Scene) {
        self.render_chrome(theme, rect, scene);
        let fg = self.foreground(theme);
        render_app_bar_content(
            scene,
            engine,
            &self.icon,
            &self.label,
            self.label_position,
            rect,
            fg,
        );
    }

    /// 只画底：未选透明 + 高光；选中强调色（及高光）；可选 Reveal；高对比走乙族。
    pub fn render_chrome(&self, theme: &MetroTheme, rect: Rect, scene: &mut Scene) {
        let palette = theme.high_contrast_palette();
        let hc = palette.map(|p| crate::hc::item(p, self.state, self.is_checked()));
        let reveal = self.reveal && hc.is_none() && self.state != ControlState::Disabled;
        if reveal {
            use crate::reveal_style::{RevealBrush, border, fill};
            if self.is_checked() {
                // 选中底三态恒 Accent；Reveal 只叠 `HighLightOverlay*` 高光层。
                scene.fill_rect(theme.colors.primary, rect);
            }
            let brush = match self.state {
                ControlState::Pressed => RevealBrush::ListMediumListLow,
                ControlState::Hovered => RevealBrush::ListLow,
                _ => RevealBrush::Transparent,
            };
            fill(scene, rect, CornerRadius::Square, theme, brush);
            if matches!(self.state, ControlState::Hovered | ControlState::Pressed) {
                // 表里是 `HighlightTransparentRevealBorder`（底透明）；本库边框刷只有统一
                // 光色，取 Transparent 档近似，差异记 dn-1a 报告。
                border(
                    scene,
                    rect,
                    CornerRadius::Square,
                    1.0,
                    theme,
                    RevealBrush::Transparent,
                );
            }
        } else if let Some(c) = hc {
            if c.background.a > 0.0 {
                scene.fill_rect(c.background, rect);
            }
        } else if self.is_checked() {
            let bg = if self.state == ControlState::Disabled {
                let base = theme.colors.primary;
                base.with_alpha(base.a * theme.indication.disabled_opacity)
            } else {
                theme.colors.primary
            };
            scene.fill_rect(bg, rect);
            match self.state {
                ControlState::Hovered => scene.fill_rect(theme.indication.hover_tint, rect),
                ControlState::Pressed => scene.fill_rect(theme.indication.press_tint, rect),
                _ => {}
            }
        } else {
            match self.state {
                ControlState::Hovered => scene.fill_rect(theme.indication.hover_tint, rect),
                ControlState::Pressed => scene.fill_rect(theme.indication.press_tint, rect),
                _ => {}
            }
        }
    }

    /// 前景：BaseHigh（选中同 BaseHigh，照 v1）；禁用 × `disabled_opacity`。
    pub fn foreground(&self, theme: &MetroTheme) -> Color {
        if let Some(p) = theme.high_contrast_palette() {
            return crate::hc::item(p, self.state, self.is_checked()).foreground;
        }
        let base = theme.colors.on_surface;
        if self.state == ControlState::Disabled {
            base.with_alpha(base.a * theme.indication.disabled_opacity)
        } else {
            base
        }
    }

    fn accessible_name(&self) -> String {
        if !self.label.is_empty() {
            return self.label.clone();
        }
        match &self.icon {
            AppBarIcon::Symbol(symbol) => symbol.name().to_string(),
            AppBarIcon::Glyph(ch) => ch.to_string(),
            AppBarIcon::Bitmap(_) => String::new(),
        }
    }
}

impl kanesumi_element::Widget for MetroAppBarToggleButton {
    /// v1 默认样式：Left / Top。
    fn default_align(&self) -> (Align, Align) {
        (Align::Start, Align::Start)
    }

    fn measure(&mut self, ctx: &mut kanesumi_element::MeasureCtx, _available: Size) -> Size {
        MetroAppBarToggleButton::measure(self, ctx.engine())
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
        let activate = match event {
            Event::Click => true,
            Event::KeyDown {
                key: Key::Enter | Key::Char(' '),
                repeat: false,
                ..
            } => true,
            Event::KeyDown {
                key: Key::Char(ch),
                modifiers,
                repeat: false,
                ..
            } => self
                .shortcut
                .is_some_and(|shortcut| shortcut.matches(*ch, *modifiers)),
            _ => false,
        };
        if activate {
            self.toggle();
            ctx.emit(AppBarToggleChanged {
                checked: self.checked,
            });
            ctx.invalidate_paint();
            ctx.set_handled();
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        Some(kanesumi_element::AccessInfo::new(
            kanesumi_element::AccessRole::Button,
            self.accessible_name(),
            None,
            self.checked,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_canvas::SceneCommand;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{LayoutProps, Widget, WidgetId};

    fn harness(button: MetroAppBarToggleButton) -> (TestHarness, WidgetId) {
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
        let (mut h, id) = harness(MetroAppBarToggleButton::new(Symbol::Shuffle, "随机"));
        h.click(id);
        let acts = h.take::<AppBarToggleChanged>();
        assert_eq!(acts[0].1.checked, Some(true));
        assert!(
            h.tree
                .get::<MetroAppBarToggleButton>(id)
                .unwrap()
                .is_checked()
        );

        h.click(id);
        assert_eq!(h.take::<AppBarToggleChanged>()[0].1.checked, Some(false));
        assert!(
            !h.tree
                .get::<MetroAppBarToggleButton>(id)
                .unwrap()
                .is_checked()
        );
    }

    #[test]
    fn three_state_cycle_reaches_indeterminate() {
        let (mut h, id) = harness(
            MetroAppBarToggleButton::new(Symbol::Shuffle, "三态")
                .with_checked(true)
                .with_three_state(true),
        );
        h.click(id);
        assert_eq!(h.take::<AppBarToggleChanged>()[0].1.checked, None);
        h.click(id);
        assert_eq!(h.take::<AppBarToggleChanged>()[0].1.checked, Some(true));
        h.click(id);
        assert_eq!(h.take::<AppBarToggleChanged>()[0].1.checked, None);
    }

    #[test]
    fn checked_paints_accent_with_base_high_foreground() {
        let theme = MetroTheme::ether_dark();
        let engine = kanesumi_element::testing::test_engine();
        let button =
            MetroAppBarToggleButton::with_icon(AppBarIcon::Glyph('A'), "选中").with_checked(true);
        let mut scene = Scene::default();
        button.render(&theme, &engine, Rect::new(0.0, 0.0, 68.0, 56.0), &mut scene);

        let fill = scene.commands.iter().find_map(|c| match c {
            SceneCommand::FillRect { color, .. } => Some(*color),
            _ => None,
        });
        assert_eq!(fill, Some(theme.colors.primary), "选中底 = 强调色");
        let text = scene.commands.iter().find_map(|c| match c {
            SceneCommand::Text { color, .. } => Some(*color),
            _ => None,
        });
        assert_eq!(
            text,
            Some(theme.colors.on_surface),
            "v1 选中前景是 BaseHigh，不是白"
        );
    }

    #[test]
    fn unchecked_paints_no_accent() {
        let theme = MetroTheme::ether_dark();
        let engine = kanesumi_element::testing::test_engine();
        let button = MetroAppBarToggleButton::with_icon(AppBarIcon::Glyph('A'), "未选");
        let mut scene = Scene::default();
        button.render(&theme, &engine, Rect::new(0.0, 0.0, 68.0, 56.0), &mut scene);
        assert!(
            !scene
                .commands
                .iter()
                .any(|c| matches!(c, SceneCommand::FillRect { color, .. } if *color == theme.colors.primary)),
            "未选不该有强调色底"
        );
    }

    #[test]
    fn sizes_match_app_bar_button() {
        let (h, id) = harness(MetroAppBarToggleButton::new(Symbol::Shuffle, "随机"));
        assert_eq!(h.rect(id).size, Size::new(68.0, 56.0));
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, kanesumi_element::Insets::ZERO);

        let (h, id) = harness(
            MetroAppBarToggleButton::new(Symbol::Shuffle, "随机")
                .with_label_position(AppBarLabelPosition::Collapsed),
        );
        assert_eq!(h.rect(id).size, Size::new(68.0, 40.0));
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, kanesumi_element::Insets::ZERO);
    }

    #[test]
    fn disabled_ignores_activation() {
        let (mut h, id) = harness(MetroAppBarToggleButton::new(Symbol::Shuffle, "随机"));
        h.tree.set_enabled(id, false);
        h.frame();
        h.click(id);
        assert!(h.take::<AppBarToggleChanged>().is_empty());
    }

    #[test]
    fn accessibility_reports_checked_state() {
        let button = MetroAppBarToggleButton::new(Symbol::Shuffle, "静音").with_checked(true);
        let info = button.accessibility().expect("可访问节点");
        assert_eq!(info.role, kanesumi_element::AccessRole::Button);
        assert_eq!(info.name, "静音");
        assert_eq!(info.checked, Some(true));
    }

    #[test]
    fn reveal_keeps_accent_and_emits_light() {
        let theme = MetroTheme::ether_dark();
        let engine = kanesumi_element::testing::test_engine();
        let mut button = MetroAppBarToggleButton::new(Symbol::Shuffle, "随机")
            .with_checked(true)
            .with_reveal(true);
        button.state = ControlState::Hovered;
        let mut scene = Scene::default();
        button.render(&theme, &engine, Rect::new(0.0, 0.0, 68.0, 56.0), &mut scene);
        assert!(
            scene
                .commands
                .iter()
                .any(|c| matches!(c, SceneCommand::FillRect { color, .. } if *color == theme.colors.primary)),
            "选中底仍是强调色"
        );
        assert!(
            scene
                .commands
                .iter()
                .any(|c| matches!(c, SceneCommand::RevealFill { .. })),
            "Reveal 高光层"
        );
    }
}
