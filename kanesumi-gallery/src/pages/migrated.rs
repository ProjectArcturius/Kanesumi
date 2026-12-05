// migrated.rs —— dg-3a：旧 8 页示例迁成的单控件页（每页 1 个示例）。
//
// 每页一个 `// [example:<id>]` 代码块；页面结构由 dg-2 的 `PageBuilder` 统一给出。

use kanesumi_canvas::TextRun;
use kanesumi_controls::{
    CommandInvoked, ItemFactory, ItemLayout, ItemsRepeater, MenuItem, MetroAutoSuggestBox,
    MetroButton, MetroCheckBox, MetroCommandBarFlyout, MetroContextMenu,
    MetroDropDownButton, MetroIconButton, MetroList, MetroNumberBox, MetroPasswordBox,
    MetroProgressBar, MetroProgressRing, MetroRichTextBlock, MetroSelectableText,
    MetroSelectorFlyout, MetroSlider, MetroSplitView, MetroStatusBar, MetroSwitch, MetroTab,
    MetroTabRow, MetroTextBox, MetroTextEditor, MetroTile, MetroTitleBar, SelectionChanged,
    SplitOrientation, StatusItem, TileSize,
};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{LayoutProps, WidgetId};

/// 页内动作：打开内容对话框演示（外壳负责建弹层）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShowDialogDemo;

/// 窗口页按钮演示的请求种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowDemoKind {
    Minimize,
    Maximize,
    Restore,
}

/// 页内动作：窗口页按钮按下（外壳转成 `WindowStateRequest` / 最小化）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowDemoRequest(pub WindowDemoKind);

use crate::page::{ExampleBuilder, PageBuilder};
use crate::source::snippet;

fn simple(
    p: &mut PageBuilder<'_>,
    id: &'static str,
    title_key: &'static str,
    summary_key: &'static str,
    make: fn(&mut ExampleBuilder<'_>) -> WidgetId,
) {
    p.header(title_key, summary_key);
    let src = snippet(include_str!("migrated.rs"), id);
    p.example(id, "example-heading", |ex| {
        make(ex);
        ex.source(src);
    });
}

// [example:color]
fn color_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    ex.content_stack(|tree, col| {
        for (name, color) in [
            ("background", theme.colors.background),
            ("surface", theme.colors.surface),
            ("surface_variant", theme.colors.surface_variant),
            ("divider", theme.colors.divider),
            ("primary", theme.colors.primary),
            ("on_surface", theme.colors.on_surface),
        ] {
            let hex = format!(
                "#{:02X}{:02X}{:02X}",
                (color.r * 255.0).round() as u8,
                (color.g * 255.0).round() as u8,
                (color.b * 255.0).round() as u8
            );
            tree.insert(
                col,
                Label::new(format!("{name}  {hex}")).color(ThemeColor::OnSurface),
            );
        }
    })
}
// [/example]
pub fn color(p: &mut PageBuilder<'_>) {
    simple(p, "color", "control-color", "control-color-summary", color_example);
}

// [example:typography]
fn typography_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let t = ex.theme().typography;
    ex.content_stack(|tree, col| {
        for (name, style) in [
            ("header", t.header),
            ("subheader", t.subheader),
            ("title", t.title),
            ("subtitle", t.subtitle),
            ("body", t.body),
            ("body_small", t.body_small),
            ("caption", t.caption),
            ("label", t.label),
        ] {
            tree.insert(
                col,
                Label::new(format!("{name}  {} / {}", style.size, style.line_height))
                    .style(style)
                    .color(ThemeColor::OnSurface),
            );
        }
    })
}
// [/example]
pub fn typography(p: &mut PageBuilder<'_>) {
    simple(p, "typography", "control-typography", "control-typography-summary", typography_example);
}

// [example:progress-bar]
fn progress_bar_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut bar = MetroProgressBar::new();
    bar.set_value(0.4);
    ex.content(bar)
}
// [/example]
pub fn progress_bar(p: &mut PageBuilder<'_>) {
    simple(p, "progress-bar", "control-progress-bar", "control-progress-bar-summary", progress_bar_example);
}

// [example:progress-ring]
fn progress_ring_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut ring = MetroProgressRing::new();
    ring.set_value(0.6);
    ex.content(ring)
}
// [/example]
// [example:progress-ring-indeterminate]
fn progress_ring_indeterminate_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroProgressRing::indeterminate())
}
// [/example]
pub fn progress_ring(p: &mut PageBuilder<'_>) {
    p.header("control-progress-ring", "control-progress-ring-summary");
    let src = snippet(include_str!("migrated.rs"), "progress-ring");
    p.example("progress-ring", "example-heading", |ex| {
        progress_ring_example(ex);
        ex.source(src);
    });
    let src = snippet(include_str!("migrated.rs"), "progress-ring-indeterminate");
    p.example("progress-ring-indeterminate", "progress-ring-indeterminate", |ex| {
        progress_ring_indeterminate_example(ex);
        ex.source(src);
    });
}

// [example:easing]
fn easing_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_stack(|tree, col| {
        tree.insert(
            col,
            Label::new("UWP EasingFunctionBase：Quadratic / Cubic / Quartic / Quintic / Sine / Expo / Circ / Back / Bounce / Elastic")
                .color(ThemeColor::OnSurfaceVariant),
        );
        let mut bar = MetroProgressBar::new();
        bar.set_value(0.5);
        tree.insert(col, bar);
    })
}
// [/example]
pub fn easing(p: &mut PageBuilder<'_>) {
    simple(p, "easing", "control-easing", "control-easing-summary", easing_example);
}

// [example:rich-text-block]
fn rich_text_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    ex.content(MetroRichTextBlock::new(vec![
        TextRun::new("RichTextBlock ", theme.typography.body, theme.colors.on_surface),
        TextRun::new("runs", theme.typography.body, theme.colors.primary).with_underline(true),
        TextRun::new(" 可以混排样式与链接。", theme.typography.body, theme.colors.on_surface_variant),
    ]))
}
// [/example]
pub fn rich_text_block(p: &mut PageBuilder<'_>) {
    simple(p, "rich-text-block", "control-rich-text-block", "control-rich-text-block-summary", rich_text_example);
}

// [example:toggle-switch]
fn toggle_switch_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    // 状态文字与页内其他文案同源（gallery 域）：common 域的译文完整度不同，
    // zh-TW 系统上会出现「简体页面 + 繁体關閉」同屏混排。
    ex.content(
        MetroSwitch::with_header(kanesumi_i18n::tr("control-toggle-switch")).with_state_text(
            kanesumi_i18n::tr("switch-state-on"),
            kanesumi_i18n::tr("switch-state-off"),
        ),
    )
}
// [/example]
pub fn toggle_switch(p: &mut PageBuilder<'_>) {
    simple(p, "toggle-switch", "control-toggle-switch", "control-toggle-switch-summary", toggle_switch_example);
}

// [example:app-bar-button]
fn app_bar_button_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroIconButton::new("…"))
}
// [/example]
pub fn app_bar_button(p: &mut PageBuilder<'_>) {
    simple(p, "app-bar-button", "control-app-bar-button", "control-app-bar-button-summary", app_bar_button_example);
}

// [example:pivot]
fn pivot_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroTabRow::new(vec![
        MetroTab::new(kanesumi_i18n::tr("control-pivot")),
        MetroTab::new("Tab 2"),
    ]))
}
// [/example]
pub fn pivot(p: &mut PageBuilder<'_>) {
    simple(p, "pivot", "control-pivot", "control-pivot-summary", pivot_example);
}

// [example:list]
fn list_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let rows = (1..=10)
        .map(|i| format!("{} {i}", kanesumi_i18n::tr("control-list")))
        .collect();
    ex.content_stack(|tree, col| {
        tree.insert_with(
            col,
            MetroList::new(rows),
            LayoutProps::default().with_height(Some(200.0)),
        );
    })
}
// [/example]
pub fn list(p: &mut PageBuilder<'_>) {
    simple(p, "list", "control-list", "control-list-summary", list_example);
}

// [example:drop-down-button]
fn drop_down_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroDropDownButton::new(
        kanesumi_i18n::tr("control-drop-down-button"),
        vec![
            MenuItem::new("Item 1"),
            MenuItem::new("Item 2"),
            MenuItem::new("缩放").with_submenu(vec![
                MenuItem::new("放大"),
                MenuItem::new("缩小"),
                MenuItem::new("重置"),
            ]),
        ],
    ))
}
// [/example]
pub fn drop_down_button(p: &mut PageBuilder<'_>) {
    simple(p, "drop-down-button", "control-drop-down-button", "control-drop-down-button-summary", drop_down_example);
}

// [example:combo-box]
fn combo_box_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroSelectorFlyout::new(vec!["Item 1".into(), "Item 2".into()]))
}
// [/example]
pub fn combo_box(p: &mut PageBuilder<'_>) {
    simple(p, "combo-box", "control-combo-box", "control-combo-box-summary", combo_box_example);
}

// [example:context-menu]
fn context_menu_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_stack(|tree, col| {
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("control-context-menu")).color(ThemeColor::OnSurface),
        );
        tree.insert(col, MetroContextMenu::new());
    })
}
// [/example]
pub fn context_menu(p: &mut PageBuilder<'_>) {
    simple(p, "context-menu", "control-context-menu", "control-context-menu-summary", context_menu_example);
}

// [example:content-dialog]
fn content_dialog_demo(tree: &mut kanesumi_harness::element::Tree, col: WidgetId) {
    tree.insert(col, MetroButton::new(kanesumi_i18n::tr("dialog-open")));
}
// [/example]
pub fn content_dialog(p: &mut PageBuilder<'_>) {
    p.header("control-content-dialog", "control-content-dialog-summary");
    let src = snippet(include_str!("migrated.rs"), "content-dialog");
    p.example("content-dialog", "example-heading", |ex| {
        ex.content_stack(content_dialog_demo);
        ex.source(src);
    });
    // 打开/关闭由外壳建真弹层（页动作没有 EventCtx，`Tree::open_popup` 足够）。
    p.on_action(|tree, _from, action| {
        if action.downcast_ref::<kanesumi_controls::ButtonClicked>().is_some() {
            tree.emit_action(tree.root(), Box::new(ShowDialogDemo));
        }
    });
}

// [example:text-box]
fn text_box_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.text_input(
        MetroTextBox::with_placeholder(kanesumi_i18n::tr("control-text-box"))
            .with_text("Kanesumi"),
    )
}
// [/example]
pub fn text_box(p: &mut PageBuilder<'_>) {
    simple(p, "text-box", "control-text-box", "control-text-box-summary", text_box_example);
}

// [example:password-box]
fn password_box_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.text_input(MetroPasswordBox::with_placeholder(kanesumi_i18n::tr("control-password-box")))
}
// [/example]
pub fn password_box(p: &mut PageBuilder<'_>) {
    simple(p, "password-box", "control-password-box", "control-password-box-summary", password_box_example);
}

// [example:number-box]
fn number_box_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut n = MetroNumberBox::new()
        .with_min(0.0)
        .with_max(100.0)
        .with_step(5.0);
    n.set_value(50.0);
    ex.text_input(n)
}
// [/example]
pub fn number_box(p: &mut PageBuilder<'_>) {
    simple(p, "number-box", "control-number-box", "control-number-box-summary", number_box_example);
}

// [example:auto-suggest-box]
fn auto_suggest_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.text_input(
        MetroAutoSuggestBox::with_placeholder(kanesumi_i18n::tr("control-auto-suggest-box"))
            .with_suggestions(
                ["苹果", "香蕉", "菠萝", "橙子", "西瓜", "火龙果", "百香果", "芒果"]
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
            ),
    )
}
// [/example]
pub fn auto_suggest_box(p: &mut PageBuilder<'_>) {
    simple(p, "auto-suggest-box", "control-auto-suggest-box", "control-auto-suggest-box-summary", auto_suggest_example);
}

struct Rows;
impl ItemFactory for Rows {
    fn len(&self) -> usize {
        40
    }
    fn key(&self, index: usize) -> u64 {
        index as u64
    }
    fn build(&mut self, index: usize) -> Box<dyn kanesumi_harness::element::Widget> {
        Box::new(Label::new(format!("Row {}", index + 1)))
    }
    fn bind(&mut self, _index: usize, _ctx: &mut kanesumi_harness::element::RealizeCtx, _node: WidgetId) {}
}

// [example:items-repeater]
fn items_repeater_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_stack(|tree, col| {
        tree.insert_with(
            col,
            ItemsRepeater::new(ItemLayout::stack(40.0), Rows),
            LayoutProps::default().with_height(Some(240.0)),
        );
    })
}
// [/example]
pub fn items_repeater(p: &mut PageBuilder<'_>) {
    simple(p, "items-repeater", "control-items-repeater", "control-items-repeater-summary", items_repeater_example);
}

// [example:check-box]
fn check_box_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroCheckBox::new(kanesumi_i18n::tr("control-check-box")))
}
// [/example]
pub fn check_box(p: &mut PageBuilder<'_>) {
    simple(p, "check-box", "control-check-box", "control-check-box-summary", check_box_example);
}

// [example:slider]
fn slider_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut slider = MetroSlider::new()
        .with_header(kanesumi_i18n::tr("control-slider"))
        .with_range(0.0, 100.0)
        .with_step(5.0);
    slider.set_value(50.0);
    ex.content(slider)
}
// [/example]
pub fn slider(p: &mut PageBuilder<'_>) {
    simple(p, "slider", "control-slider", "control-slider-summary", slider_example);
}

// [example:split-view]
fn split_view_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroSplitView::new(SplitOrientation::Horizontal))
}
// [/example]
pub fn split_view(p: &mut PageBuilder<'_>) {
    simple(p, "split-view", "control-split-view", "control-split-view-summary", split_view_example);
}

// [example:status-bar]
fn status_bar_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(
        MetroStatusBar::new(kanesumi_i18n::tr("control-status-bar"))
            .with_items(vec![StatusItem::new("A"), StatusItem::new("B")]),
    )
}
// [/example]
pub fn status_bar(p: &mut PageBuilder<'_>) {
    simple(p, "status-bar", "control-status-bar", "control-status-bar-summary", status_bar_example);
}

// [example:tile]
fn tile_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    ex.content(MetroTile::new(
        kanesumi_i18n::tr("control-tile"),
        TileSize::Standard,
        theme.colors.primary,
    ))
}
// [/example]
pub fn tile(p: &mut PageBuilder<'_>) {
    simple(p, "tile", "control-tile", "control-tile-summary", tile_example);
}

// [example:window]
fn window_demo(
    tree: &mut kanesumi_harness::element::Tree,
    col: WidgetId,
    buttons: &mut Vec<(WidgetId, WindowDemoKind)>,
) {
    let mut title_bar = MetroTitleBar::new();
    title_bar.title = kanesumi_i18n::tr("control-window");
    tree.insert(col, title_bar);
    let row = tree.insert(
        col,
        kanesumi_harness::element::widgets::Stack::row().with_spacing(8.0),
    );
    for (label, kind) in [
        ("window-restore", WindowDemoKind::Restore),
        ("window-maximize", WindowDemoKind::Maximize),
        ("window-minimize", WindowDemoKind::Minimize),
    ] {
        let b = tree.insert(row, MetroButton::new(kanesumi_i18n::tr(label)));
        buttons.push((b, kind));
    }
}
// [/example]
pub fn window(p: &mut PageBuilder<'_>) {
    p.header("control-window", "control-window-summary");
    let src = snippet(include_str!("migrated.rs"), "window");
    let mut buttons: Vec<(WidgetId, WindowDemoKind)> = Vec::new();
    p.example("window", "example-heading", |ex| {
        ex.content_stack(|tree, col| window_demo(tree, col, &mut buttons));
        ex.source(src);
    });
    p.on_action(move |tree, from, action| {
        if action.downcast_ref::<kanesumi_controls::ButtonClicked>().is_some()
            && let Some((_, kind)) = buttons.iter().find(|(id, _)| *id == from)
        {
            tree.emit_action(from, Box::new(WindowDemoRequest(*kind)));
        }
    });
}

// [example:text-editor]
fn text_editor_widget() -> MetroTextEditor {
    MetroTextEditor::new().with_placeholder(kanesumi_i18n::tr("control-text-editor"))
}
// [/example]
pub fn text_editor(p: &mut PageBuilder<'_>) {
    p.header("control-text-editor", "control-text-editor-summary");
    let src = snippet(include_str!("migrated.rs"), "text-editor");
    let mut id = None;
    p.example("text-editor", "example-heading", |ex| {
        id = Some(ex.text_input(text_editor_widget()));
        ex.source(src);
    });
    if let Some(id) = id {
        p.set_focus(id);
    }
}

// [example:selectable-text]
fn selectable_text_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.text_input(kanesumi_controls::MetroSelectableText::new(
        "只读文本：可拖动选中、Ctrl+A 全选、Ctrl+C 复制。",
    ))
}
// [/example]
// [example:acrylic]
fn acrylic_demo(tree: &mut kanesumi_harness::element::Tree, col: WidgetId, theme: &kanesumi_core::MetroTheme) {
    let brush = theme.host_backdrop_brush();
    let row = tree.insert(col, Stack::row().with_spacing(12.0));
    for (key, color) in [
        ("acrylic-fallback", brush.fallback),
        ("acrylic-tint", brush.tint.with_alpha(brush.tint_opacity)),
    ] {
        let swatch = tree.insert_with(
            row,
            Border::new().background(color),
            LayoutProps::default()
                .with_width(Some(180.0))
                .with_height(Some(96.0)),
        );
        tree.insert(
            swatch,
            Label::new(kanesumi_i18n::tr(key)).color(ThemeColor::OnSurface),
        );
    }
    tree.insert(
        col,
        Label::new(kanesumi_i18n::tr("acrylic-note"))
            .color(ThemeColor::OnSurfaceVariant),
    );
}
// [/example]
pub fn acrylic(p: &mut PageBuilder<'_>) {
    p.header("control-acrylic", "control-acrylic-summary");
    let src = snippet(include_str!("migrated.rs"), "acrylic");
    let theme = *p.theme();
    p.example("acrylic", "example-heading", |ex| {
        ex.content_stack(|tree, col| acrylic_demo(tree, col, &theme));
        ex.source(src);
    });
}

// [example:command-bar-flyout]
fn command_bar_text(tree: &mut kanesumi_harness::element::Tree, col: WidgetId) -> WidgetId {
    tree.insert(col, MetroSelectableText::new(kanesumi_i18n::tr("command-bar-text")))
}
// [/example]
pub fn command_bar(p: &mut PageBuilder<'_>) {
    p.header("control-command-bar-flyout", "control-command-bar-flyout-summary");
    let src = snippet(include_str!("migrated.rs"), "command-bar-flyout");
    let mut text = None;
    let mut slot = None;
    p.example("command-bar-flyout", "example-heading", |ex| {
        ex.content_stack(|tree, col| {
            text = Some(command_bar_text(tree, col));
            tree.insert(
                col,
                Label::new(kanesumi_i18n::tr("command-bar-hint"))
                    .color(ThemeColor::OnSurfaceVariant),
            );
            slot = Some(tree.insert(col, Stack::column()));
        });
        ex.source(src);
    });
    let text = text.expect("命令条示例的只读文本");
    let slot = slot.expect("命令条槽位");
    let mut bar: Option<WidgetId> = None;
    p.on_action(move |tree, from, action| {
        // 只响应示例文本自己的选区（源代码块也是可选文字，不能触发）。
        if from == text
            && let Some(ev) = action.downcast_ref::<SelectionChanged>()
        {
            match (ev.0.is_some(), bar) {
                (true, None) => {
                    let mut b = MetroCommandBarFlyout::text_commands();
                    b.anim.open();
                    bar = Some(tree.insert(slot, b));
                }
                (false, Some(id)) => {
                    if tree.contains(id) {
                        tree.remove(id);
                    }
                    bar = None;
                }
                _ => {}
            }
        }
        if action.downcast_ref::<CommandInvoked>().is_some()
            && let Some(id) = bar.take()
            && tree.contains(id)
        {
            tree.remove(id);
        }
    });
}

pub fn selectable_text(p: &mut PageBuilder<'_>) {
    simple(p, "selectable-text", "control-selectable-text", "control-selectable-text-summary", selectable_text_example);
}
