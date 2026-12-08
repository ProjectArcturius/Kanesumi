// MetroAppBarButton —— 命令栏主按钮（图标 + 标签）。参 CONTROL_SPEC §65。
//
// 数据源：`microsoft-ui-xaml/dev/CommonStyles/AppBarButton_themeresources_v1.xaml`
//（winui2 的 v1 字典；非 v1 是 Win11 一代，不取）：
// - 宽 **68**（L112）；MinHeight `AppBarThemeMinHeight` = 56（值不在本文件，见 §65 / T93）；
// - 底透明；悬停 `HighlightListLow`（10%）、按下 `HighlightListMedium`（20%）；
// - 图标 16（`AppBarButtonContentHeight`），上 12、下 4；标签 12 pt，左右 2、下 8；
// - `LabelPosition=Collapsed` 时隐藏标签，高取 `AppBarThemeCompactHeight` = 40；
// - 圆角 `Square`（铁律 6）。
//
// 图标三种来源照 UWP `IconElement`：`SymbolIcon` / `FontIcon` / `BitmapIcon`。
// PathIcon 由调用方先光栅化成 `Icon`（与 BitmapIcon 同路径）—— 控件不解码 SVG，
// 与 `MetroIconButton` / `MetroIconSlot` 同口径，解码归调用方。

use kanesumi_canvas::icon::Icon;
use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::typography::TextStyle;
use kanesumi_core::{Color, CornerRadius, MetroTheme, Rect, Size};
use kanesumi_element::Align;

use crate::state::{ControlState, control_state};
use crate::symbol::Symbol;

/// AppBarButton 宽（v1 `Width=68`，L112）。
pub(crate) const APP_BAR_WIDTH: f32 = kanesumi_core::sizes::app_bar::WIDTH;
/// 带标签时的最小高（`AppBarThemeMinHeight`，v1 时代值 56）。
pub(crate) const APP_BAR_MIN_HEIGHT: f32 = kanesumi_core::sizes::app_bar::MIN_HEIGHT;
/// 标签折叠时的高（`AppBarThemeCompactHeight`，v1 时代值 40）。
pub(crate) const APP_BAR_COMPACT_HEIGHT: f32 = kanesumi_core::sizes::app_bar::COMPACT_HEIGHT;
/// 图标边长（`AppBarButtonContentHeight` = 16）。
pub(crate) const APP_BAR_ICON: f32 = kanesumi_core::sizes::app_bar::ICON;
/// 图标上边距（`AppBarButtonContentViewboxCollapsedMargin` 0,12,0,4 的上边）。
pub(crate) const APP_BAR_ICON_TOP: f32 = kanesumi_core::sizes::app_bar::ICON_TOP;
/// 图标与标签间的下边距（同上资源的下边 4）。
pub(crate) const APP_BAR_LABEL_GAP: f32 = kanesumi_core::sizes::app_bar::LABEL_GAP;
/// 标签左右内边距（`AppBarButtonTextLabelMargin` 2,0,2,8 的左右 2）。
pub(crate) const APP_BAR_LABEL_PAD: f32 = kanesumi_core::sizes::app_bar::LABEL_PAD;
/// 标签下边距（同上资源的下边 8）。
pub(crate) const APP_BAR_LABEL_BOTTOM: f32 = kanesumi_core::sizes::app_bar::LABEL_BOTTOM;

/// 图标来源（UWP `IconElement` 的三种可用形态）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum AppBarIcon {
    /// `SymbolIcon`：本库画稿；缺图时退回 Segoe MDL2 码位字形。
    Symbol(Symbol),
    /// `FontIcon`：字体字形。字体由渲染层按正文字体选，不单独带 FontFamily。
    Glyph(char),
    /// `BitmapIcon` / `PathIcon`：调用方已光栅化的位图，按前景染色。
    Bitmap(Icon),
}

/// 标签位置（v1 `AppBarButton.LabelPosition` 的两个可用档）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum AppBarLabelPosition {
    /// 默认：图标在上、标签在下（`FullSize`）。
    #[default]
    Bottom,
    /// 折叠：只留图标（`LabelCollapsed`，高取紧凑档 40）。
    Collapsed,
}

/// 键盘加速键（UWP `KeyboardAccelerator` 的最小可用子集）。
///
/// 元素树没有全局快捷键路由（`KeyDown` 只投给焦点节点），故本控件只在
/// **自己持有键盘焦点**时匹配；宿主若需全局加速键，要在 App 层另行分发。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct AppBarShortcut {
    pub key: char,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub super_key: bool,
}

impl AppBarShortcut {
    /// Ctrl + 字母（WinUI Gallery 的 Ctrl+S 示例）。
    pub fn ctrl(key: char) -> Self {
        Self {
            key,
            ctrl: true,
            alt: false,
            shift: false,
            super_key: false,
        }
    }

    pub(crate) fn matches(self, key: char, m: kanesumi_element::Modifiers) -> bool {
        self.key.eq_ignore_ascii_case(&key)
            && self.ctrl == m.ctrl
            && self.alt == m.alt
            && self.shift == m.shift
            && self.super_key == m.super_key
    }
}

/// 元素树动作：命令按钮被激活（点击 / Enter / Space / 匹配的加速键）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppBarButtonClicked;

/// MetroAppBarButton —— 命令栏主按钮。参 CONTROL_SPEC §65。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MetroAppBarButton {
    /// 图标（Symbol / 字体字形 / 位图）。
    pub icon: AppBarIcon,
    /// 标签；Collapsed 时不绘制，但仍作无障碍名字。
    pub label: String,
    /// 标签位置（默认图标上、标签下）。
    pub label_position: AppBarLabelPosition,
    /// 可选键盘加速键（默认无）。
    pub shortcut: Option<AppBarShortcut>,
    /// 可选 `AppBarButtonRevealStyle`（默认关，参 R0 §9.2）。
    pub reveal: bool,
    /// 交互状态（Hovered / Pressed / Disabled）；Focused 由框架统一绘制焦点环。
    pub state: ControlState,
}

impl MetroAppBarButton {
    /// 按 `Symbol` 构建（UWP `Icon="Like"` 的等价写法）。
    pub fn new(symbol: Symbol, label: impl Into<String>) -> Self {
        Self::with_icon(AppBarIcon::Symbol(symbol), label)
    }

    /// 任意图标来源。
    pub fn with_icon(icon: AppBarIcon, label: impl Into<String>) -> Self {
        Self {
            icon,
            label: label.into(),
            label_position: AppBarLabelPosition::Bottom,
            shortcut: None,
            reveal: false,
            state: ControlState::Normal,
        }
    }

    /// builder：标签位置（默认 Bottom）。
    pub fn with_label_position(mut self, position: AppBarLabelPosition) -> Self {
        self.label_position = position;
        self
    }

    /// builder：键盘加速键（只在控件持有焦点时匹配）。
    pub fn with_shortcut(mut self, shortcut: AppBarShortcut) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    /// 可选 Reveal 样式（R0 §9.2 `AppBarButtonRevealStyle`，默认关）。
    pub fn with_reveal(mut self, on: bool) -> Self {
        self.reveal = on;
        self
    }

    /// 固有尺寸：宽 68；带标签时按标签换行行数长高（最小 56），折叠时高 40。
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

    /// 只画底：透明底 + 悬停 / 按下 tint；可选 Reveal；高对比走乙族。
    pub fn render_chrome(&self, theme: &MetroTheme, rect: Rect, scene: &mut Scene) {
        let palette = theme.high_contrast_palette();
        let hc = palette.map(|p| crate::hc::item(p, self.state, false));
        let reveal = self.reveal && hc.is_none() && self.state != ControlState::Disabled;
        if reveal {
            use crate::reveal_style::{RevealBrush, border, fill};
            let brush = match self.state {
                ControlState::Pressed => RevealBrush::ListMediumListLow,
                ControlState::Hovered => RevealBrush::ListLow,
                _ => RevealBrush::Transparent,
            };
            fill(scene, rect, CornerRadius::Square, theme, brush);
            if matches!(self.state, ControlState::Hovered | ControlState::Pressed) {
                // v1 表里 Over / Pressed 的边框是 `TransparentRevealListLowBorder`（底透明、
                // 光色 ListLow）。本库边框刷只有统一光色，取 Transparent 档近似；
                // 差异写在 dn-1a 报告「未完成 / 不确定」。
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
        } else {
            match self.state {
                ControlState::Hovered => scene.fill_rect(theme.indication.hover_tint, rect),
                ControlState::Pressed => scene.fill_rect(theme.indication.press_tint, rect),
                _ => {}
            }
        }
    }

    /// 前景：`Foreground` → BaseHigh（`on_surface`）；禁用 × `disabled_opacity`。
    pub fn foreground(&self, theme: &MetroTheme) -> Color {
        if let Some(p) = theme.high_contrast_palette() {
            return crate::hc::item(p, self.state, false).foreground;
        }
        let base = theme.colors.on_surface;
        if self.state == ControlState::Disabled {
            base.with_alpha(base.a * theme.indication.disabled_opacity)
        } else {
            base
        }
    }

    /// 无障碍名字：有标签用标签，否则用图标名（Symbol 名 / 字形 / 空）。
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

/// 量测共用：宽 68；带标签按换行行数长高（最小 56），折叠 40。
pub(crate) fn measure_app_bar(
    engine: &TextEngine,
    label: &str,
    position: AppBarLabelPosition,
) -> Size {
    let height = match position {
        AppBarLabelPosition::Collapsed => APP_BAR_COMPACT_HEIGHT,
        AppBarLabelPosition::Bottom => {
            let line = kanesumi_core::MetroTypography::metro()
                .body_small
                .line_height;
            let lines = label_lines(engine, label) as f32;
            (APP_BAR_ICON_TOP
                + APP_BAR_ICON
                + APP_BAR_LABEL_GAP
                + lines * line
                + APP_BAR_LABEL_BOTTOM)
                .max(APP_BAR_MIN_HEIGHT)
        }
    };
    Size::new(APP_BAR_WIDTH, height)
}

/// 标签换行行数（宽度 = 68 − 左右各 2 = 64，与 v1 `TextWrapping=Wrap` 同口径）。
pub(crate) fn label_lines(engine: &TextEngine, label: &str) -> usize {
    if label.is_empty() {
        return 1;
    }
    let style = kanesumi_core::MetroTypography::metro().body_small;
    engine
        .layout(label, style.size, APP_BAR_WIDTH - APP_BAR_LABEL_PAD * 2.0)
        .len()
        .max(1)
}

/// 画图标 + 标签（两个 AppBar 控件共用）。
pub(crate) fn render_app_bar_content(
    scene: &mut Scene,
    engine: &TextEngine,
    icon: &AppBarIcon,
    label: &str,
    position: AppBarLabelPosition,
    rect: Rect,
    fg: Color,
) {
    let top = match position {
        AppBarLabelPosition::Bottom => APP_BAR_ICON_TOP,
        AppBarLabelPosition::Collapsed => (rect.size.height - APP_BAR_ICON) / 2.0,
    };
    let icon_rect = Rect::new(
        rect.origin.x + (rect.size.width - APP_BAR_ICON) / 2.0,
        rect.origin.y + top.max(0.0),
        APP_BAR_ICON,
        APP_BAR_ICON,
    );
    draw_app_bar_icon(scene, icon, icon_rect, fg);
    if position == AppBarLabelPosition::Bottom && !label.is_empty() {
        let style = kanesumi_core::MetroTypography::metro().body_small;
        let lines = label_lines(engine, label) as f32;
        let label_rect = Rect::new(
            rect.origin.x + APP_BAR_LABEL_PAD,
            rect.origin.y + APP_BAR_ICON_TOP + APP_BAR_ICON + APP_BAR_LABEL_GAP,
            rect.size.width - APP_BAR_LABEL_PAD * 2.0,
            lines * style.line_height,
        );
        scene.paragraph(label.to_string(), label_rect, fg, style, TextAlign::Center);
    }
}

/// 画一枚图标：Symbol 画稿 → 字体字形；Bitmap 按前景染色。
fn draw_app_bar_icon(scene: &mut Scene, icon: &AppBarIcon, rect: Rect, fg: Color) {
    match icon {
        AppBarIcon::Symbol(symbol) => {
            if !crate::symbol::draw_symbol(scene, *symbol, rect, fg, APP_BAR_ICON) {
                // 与 `MetroIconButton` 同口径：缺画稿时退回 Segoe MDL2 码位字形。
                scene.text(
                    symbol.mdl2().to_string(),
                    rect,
                    fg,
                    icon_style(),
                    TextAlign::Center,
                );
            }
        }
        AppBarIcon::Glyph(ch) => {
            scene.text(ch.to_string(), rect, fg, icon_style(), TextAlign::Center);
        }
        AppBarIcon::Bitmap(icon) => scene.image(icon, rect, Some(fg)),
    }
}

/// 图标字形样式：16 px（v1 `AppBarButtonContentHeight`）。
fn icon_style() -> TextStyle {
    TextStyle::new(
        APP_BAR_ICON,
        APP_BAR_ICON,
        kanesumi_core::FontWeight::Normal,
    )
}

impl kanesumi_element::Widget for MetroAppBarButton {
    /// v1 默认样式：`HorizontalAlignment=Left` / `VerticalAlignment=Top`。
    fn default_align(&self) -> (Align, Align) {
        (Align::Start, Align::Start)
    }

    fn measure(&mut self, ctx: &mut kanesumi_element::MeasureCtx, _available: Size) -> Size {
        MetroAppBarButton::measure(self, ctx.engine())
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
            // 按住连发只认首次按下（k-key-repeat §设计 4）。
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
            ctx.emit(AppBarButtonClicked);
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
            None,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_canvas::SceneCommand;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Key, LayoutProps, Modifiers, Widget, WidgetId};

    fn harness(button: MetroAppBarButton) -> (TestHarness, WidgetId) {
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

    fn texts(scene: &Scene) -> Vec<(String, Rect)> {
        scene
            .commands
            .iter()
            .filter_map(|c| match c {
                SceneCommand::Text { content, rect, .. } => Some((content.clone(), *rect)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn click_and_keyboard_activate() {
        let (mut h, id) = harness(MetroAppBarButton::new(Symbol::Like, "赞"));
        h.click(id);
        h.tab();
        h.key(Key::Enter);
        h.key(Key::Char(' '));
        assert_eq!(h.take::<AppBarButtonClicked>().len(), 3);
    }

    #[test]
    fn sizes_follow_v1_metrics() {
        let (h, id) = harness(MetroAppBarButton::new(Symbol::Like, "赞"));
        assert_eq!(h.rect(id).size, Size::new(68.0, 56.0));
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, kanesumi_element::Insets::ZERO);

        let (h, id) = harness(
            MetroAppBarButton::new(Symbol::Like, "赞")
                .with_label_position(AppBarLabelPosition::Collapsed),
        );
        assert_eq!(h.rect(id).size, Size::new(68.0, 40.0));
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, kanesumi_element::Insets::ZERO);
    }

    #[test]
    fn label_sits_below_icon() {
        let theme = MetroTheme::ether_dark();
        let engine = kanesumi_element::testing::test_engine();
        let button = MetroAppBarButton::with_icon(AppBarIcon::Glyph('A'), "标签");
        let mut scene = Scene::default();
        button.render(&theme, &engine, Rect::new(0.0, 0.0, 68.0, 56.0), &mut scene);
        let text = texts(&scene);
        assert_eq!(text.len(), 2, "图标字形 + 标签各一条");
        assert_eq!(text[0].0, "A");
        assert_eq!(text[1].0, "标签");
        assert!(text[1].1.origin.y >= 32.0, "标签应排在图标下（12+16+4）");
    }

    #[test]
    fn collapsed_draws_icon_only() {
        let theme = MetroTheme::ether_dark();
        let engine = kanesumi_element::testing::test_engine();
        let button = MetroAppBarButton::with_icon(AppBarIcon::Glyph('A'), "标签")
            .with_label_position(AppBarLabelPosition::Collapsed);
        let mut scene = Scene::default();
        button.render(&theme, &engine, Rect::new(0.0, 0.0, 68.0, 40.0), &mut scene);
        let text = texts(&scene);
        assert_eq!(text.len(), 1, "折叠态只画图标");
        assert_eq!(text[0].0, "A");
    }

    #[test]
    fn disabled_ignores_activation() {
        let (mut h, id) = harness(MetroAppBarButton::new(Symbol::Like, "赞"));
        h.tree.set_enabled(id, false);
        h.frame();
        h.click(id);
        assert!(h.take::<AppBarButtonClicked>().is_empty());
    }

    #[test]
    fn shortcut_only_matches_exact_modifiers() {
        let (mut h, _id) = harness(
            MetroAppBarButton::new(Symbol::Save, "保存").with_shortcut(AppBarShortcut::ctrl('s')),
        );
        h.tab();
        assert!(
            !h.key_with(Key::Char('s'), Modifiers::NONE),
            "无 Ctrl 不匹配"
        );
        assert!(h.key_with(
            Key::Char('s'),
            Modifiers {
                ctrl: true,
                ..Modifiers::NONE
            }
        ));
        assert!(
            !h.key_with(
                Key::Char('S'),
                Modifiers {
                    ctrl: true,
                    shift: true,
                    ..Modifiers::NONE
                }
            ),
            "Shift 不同不匹配"
        );
        let actions = h.take::<AppBarButtonClicked>();
        assert_eq!(actions.len(), 1);
    }

    #[test]
    fn reveal_emits_fill_and_border_commands() {
        let theme = MetroTheme::ether_dark();
        let engine = kanesumi_element::testing::test_engine();
        let mut button = MetroAppBarButton::new(Symbol::Like, "赞").with_reveal(true);
        button.state = ControlState::Hovered;
        let mut scene = Scene::default();
        button.render(&theme, &engine, Rect::new(0.0, 0.0, 68.0, 56.0), &mut scene);
        assert!(
            scene
                .commands
                .iter()
                .any(|c| matches!(c, SceneCommand::RevealFill { .. })),
            "悬停应发 RevealFill"
        );
        assert!(
            scene
                .commands
                .iter()
                .any(|c| matches!(c, SceneCommand::RevealBorder { .. })),
            "悬停应发 RevealBorder"
        );

        let plain = MetroAppBarButton::new(Symbol::Like, "赞");
        let mut scene = Scene::default();
        plain.render(&theme, &engine, Rect::new(0.0, 0.0, 68.0, 56.0), &mut scene);
        assert!(
            !scene
                .commands
                .iter()
                .any(|c| matches!(c, SceneCommand::RevealFill { .. })),
            "默认关 Reveal"
        );
    }

    #[test]
    fn accessibility_uses_label_then_symbol_name() {
        let button = MetroAppBarButton::new(Symbol::Like, "赞");
        let info = button.accessibility().expect("可访问节点");
        assert_eq!(info.role, kanesumi_element::AccessRole::Button);
        assert_eq!(info.name, "赞");

        let icon_only = MetroAppBarButton::new(Symbol::Like, "");
        let info = icon_only.accessibility().expect("可访问节点");
        assert_eq!(info.name, "Like");
    }
}
