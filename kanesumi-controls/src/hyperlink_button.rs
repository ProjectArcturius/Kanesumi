// MetroHyperlinkButton —— 链接文字按钮。参 CONTROL_SPEC §61。
//
// 一手源能查到的只有几何：`HyperlinkButtonBorderThemeThickness = 0`、
// `HyperlinkButtonPadding = 0,6,0,7`（`docs/research/2026-09-22_uwp_constants.md` §3.17，
// 原 `themeresources.xaml` L154 / L2880 / L4069 / L5896）。
// Win10 的 `HyperlinkButtonForeground*` 笔刷在 `UWP_PRIMARY_SOURCES.md` 的 OS 字典表里
// 没有条目，WinUI 2 仓内也只有非 v1（Win11 一代）字典；故前景按 Button v1 的状态逻辑
// 取 accent 派生档，并登记 `CANON_VS_TEMPORARY` T85。
//
// 关键约束：控件**不打开 URI、不启动外部程序**。`HyperlinkInvoked` 只把可选 URI 交给宿主。

use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::typography::{TextStyle, TextVAlign};
use kanesumi_core::{MetroTheme, Point, Rect, Size};
use kanesumi_element::Align;

use crate::state::{ControlState, control_state};

/// 元素树动作：链接被激活。`uri` 原样带回，打开与否由宿主决定。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HyperlinkInvoked {
    pub uri: Option<String>,
}

/// MetroHyperlinkButton —— 无底无框的链接文字。参 CONTROL_SPEC §61。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MetroHyperlinkButton {
    pub label: String,
    /// 可选目标 URI；控件只上报，不解析、不打开。
    pub uri: Option<String>,
    /// 交互状态（Hovered / Pressed / Disabled）。
    pub state: ControlState,
}

impl Default for MetroHyperlinkButton {
    fn default() -> Self {
        Self {
            label: String::new(),
            uri: None,
            state: ControlState::Normal,
        }
    }
}

impl MetroHyperlinkButton {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    /// builder：附带目标 URI（宿主收到 `HyperlinkInvoked` 后自行打开）。
    pub fn with_uri(mut self, uri: impl Into<String>) -> Self {
        self.uri = Some(uri.into());
        self
    }

    /// 固有尺寸：文本宽（水平 Padding 0）+ 单行高 32（de-a2 统一高度）。
    ///
    /// UWP `HyperlinkButtonPadding` 是 `0,6,0,7`（高 35）；de-a2 裁定所有单行控件统一 32，
    /// 故纵向改为居中，不保留 6/7 的上下内边距。
    pub fn measure(&self, engine: &TextEngine, style: TextStyle) -> Size {
        let text = engine.measure_with_spacing_weighted(
            &self.label,
            style.size,
            style.letter_spacing_em,
            style.weight,
        );
        let height = kanesumi_core::sizes::CONTROL_HEIGHT.max(style.line_height + 10.0);
        Size::new(text, height)
    }

    pub fn hit_test(&self, rect: Rect, pos: Point) -> bool {
        rect.contains(pos)
    }

    /// 渲染：只有文字，不画底、不画框。
    pub fn render(&self, theme: &MetroTheme, _engine: &TextEngine, rect: Rect, scene: &mut Scene) {
        scene.label(
            self.label.clone(),
            rect,
            self.foreground(theme),
            theme.typography.body.with_v_align(TextVAlign::Center),
            TextAlign::Left,
        );
    }

    /// 前景色：常态 accent、悬停 / 按下取 accent 派生档（T85），禁用降透明度。
    pub fn foreground(&self, theme: &MetroTheme) -> kanesumi_core::Color {
        if let Some(p) = theme.high_contrast_palette() {
            return crate::hc::item(p, self.state, false).foreground;
        }
        let base = match self.state {
            ControlState::Hovered => theme.colors.primary_hover,
            ControlState::Pressed => theme.colors.primary_pressed,
            ControlState::Disabled => theme.colors.on_surface,
            _ => theme.colors.primary,
        };
        if self.state == ControlState::Disabled {
            base.with_alpha(base.a * theme.indication.disabled_opacity)
        } else {
            base
        }
    }
}

impl kanesumi_element::Widget for MetroHyperlinkButton {
    fn default_align(&self) -> (Align, Align) {
        (Align::Start, Align::Center)
    }

    fn measure(&mut self, ctx: &mut kanesumi_element::MeasureCtx, _available: Size) -> Size {
        MetroHyperlinkButton::measure(self, ctx.engine(), ctx.theme().typography.body)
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
                ctx.emit(HyperlinkInvoked {
                    uri: self.uri.clone(),
                });
                ctx.set_handled();
            }
            Event::KeyDown {
                key: Key::Enter | Key::Char(' '),
                repeat: false,
                ..
            } => {
                ctx.emit(HyperlinkInvoked {
                    uri: self.uri.clone(),
                });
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
            self.uri.clone(),
            None,
        ))
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Key, LayoutProps, Widget, WidgetId};

    fn harness(button: MetroHyperlinkButton) -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(360.0, 200.0);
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
    fn click_reports_uri_without_opening_it() {
        let (mut h, id) =
            harness(MetroHyperlinkButton::new("项目主页").with_uri("https://example.org"));
        h.click(id);
        let acts = h.take::<HyperlinkInvoked>();
        assert_eq!(acts.len(), 1);
        assert_eq!(acts[0].0, id);
        assert_eq!(acts[0].1.uri.as_deref(), Some("https://example.org"));
    }

    #[test]
    fn keyboard_enter_reports_uri() {
        let (mut h, _id) = harness(MetroHyperlinkButton::new("文档").with_uri("docs://start"));
        h.tab();
        h.key(Key::Enter);
        let acts = h.take::<HyperlinkInvoked>();
        assert_eq!(acts.len(), 1);
        assert_eq!(acts[0].1.uri.as_deref(), Some("docs://start"));
    }

    #[test]
    fn paints_text_only_without_background_or_border() {
        use kanesumi_canvas::SceneCommand;
        let (h, _id) = harness(MetroHyperlinkButton::new("链接"));
        let theme = MetroTheme::ether_dark();
        let button = MetroHyperlinkButton::new("链接");
        let mut scene = kanesumi_canvas::Scene::default();
        button.render(
            &theme,
            &h.engine,
            Rect::new(0.0, 0.0, 80.0, 32.0),
            &mut scene,
        );
        assert_eq!(scene.commands.len(), 1, "链接只有一行文字");
        assert!(matches!(scene.commands[0], SceneCommand::Text { .. }));
    }

    #[test]
    fn foreground_changes_by_state() {
        let theme = MetroTheme::ether_dark();
        let mut button = MetroHyperlinkButton::new("链接");
        assert_eq!(button.foreground(&theme), theme.colors.primary);
        button.state = ControlState::Hovered;
        assert_eq!(button.foreground(&theme), theme.colors.primary_hover);
        button.state = ControlState::Pressed;
        assert_eq!(button.foreground(&theme), theme.colors.primary_pressed);
    }

    #[test]
    fn single_line_height_is_32() {
        let (h, _id) = harness(MetroHyperlinkButton::new("高度"));
        let button = MetroHyperlinkButton::new("高度");
        let size = button.measure(&h.engine, MetroTheme::ether_dark().typography.body);
        assert_eq!(size.height, 32.0);
    }

    #[test]
    fn accessibility_value_is_uri() {
        let button = MetroHyperlinkButton::new("帮助").with_uri("https://example.org/help");
        let info = button.accessibility().expect("可访问节点");
        assert_eq!(info.name, "帮助");
        assert_eq!(info.value.as_deref(), Some("https://example.org/help"));
    }
}
