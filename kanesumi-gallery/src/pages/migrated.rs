// migrated.rs —— dg-3a：旧 8 页示例迁成的单控件页（每页 1 个示例）。
//
// 每页一个 `// [example:<id>]` 代码块；页面结构由 dg-2 的 `PageBuilder` 统一给出。

use kanesumi_canvas::TextRun;
use kanesumi_controls::{
    ItemFactory, ItemLayout, ItemsRepeater, MenuItem, MetroAutoSuggestBox, MetroCheckBox,
    MetroContextMenu, MetroDialog, MetroDropDownButton, MetroIconButton, MetroList, MetroNumberBox,
    MetroPasswordBox, MetroProgressBar, MetroProgressRing, MetroRichTextBlock, MetroSelectorFlyout,
    MetroSlider, MetroSplitView, MetroStatusBar, MetroSwitch, MetroTab, MetroTabRow, MetroTextBox,
    MetroTextEditor, MetroTile, MetroTitleBar, SplitOrientation, StatusItem, TileSize,
};
use kanesumi_core::{Accent, ColorScheme, MetroTheme, ThemeColor};
use kanesumi_harness::element::widgets::{Label, Stack};
use kanesumi_harness::element::WidgetId;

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
pub fn progress_ring(p: &mut PageBuilder<'_>) {
    simple(p, "progress-ring", "control-progress-ring", "control-progress-ring-summary", progress_ring_example);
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
    ex.content(MetroSwitch::with_label(kanesumi_i18n::tr("control-toggle-switch")))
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
    ex.content(MetroList::new(vec![
        format!("{} 1", kanesumi_i18n::tr("control-list")),
        format!("{} 2", kanesumi_i18n::tr("control-list")),
        format!("{} 3", kanesumi_i18n::tr("control-list")),
    ]))
}
// [/example]
pub fn list(p: &mut PageBuilder<'_>) {
    simple(p, "list", "control-list", "control-list-summary", list_example);
}

// [example:drop-down-button]
fn drop_down_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroDropDownButton::new(
        kanesumi_i18n::tr("control-drop-down-button"),
        vec![MenuItem::new("Item 1"), MenuItem::new("Item 2")],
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
fn content_dialog_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroDialog::new(
        kanesumi_i18n::tr("control-content-dialog"),
        kanesumi_i18n::tr("control-content-dialog-summary"),
    ))
}
// [/example]
pub fn content_dialog(p: &mut PageBuilder<'_>) {
    simple(p, "content-dialog", "control-content-dialog", "control-content-dialog-summary", content_dialog_example);
}

// [example:text-box]
fn text_box_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroTextBox::with_placeholder(kanesumi_i18n::tr("control-text-box")))
}
// [/example]
pub fn text_box(p: &mut PageBuilder<'_>) {
    simple(p, "text-box", "control-text-box", "control-text-box-summary", text_box_example);
}

// [example:password-box]
fn password_box_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroPasswordBox::with_placeholder(kanesumi_i18n::tr("control-password-box")))
}
// [/example]
pub fn password_box(p: &mut PageBuilder<'_>) {
    simple(p, "password-box", "control-password-box", "control-password-box-summary", password_box_example);
}

// [example:number-box]
fn number_box_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut n = MetroNumberBox::new();
    n.set_value(1024.0);
    ex.content(n)
}
// [/example]
pub fn number_box(p: &mut PageBuilder<'_>) {
    simple(p, "number-box", "control-number-box", "control-number-box-summary", number_box_example);
}

// [example:auto-suggest-box]
fn auto_suggest_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroAutoSuggestBox::with_placeholder(kanesumi_i18n::tr("control-auto-suggest-box")))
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
    ex.content(ItemsRepeater::new(
        ItemLayout::stack(40.0),
        Rows,
    ))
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
    ex.content(MetroSlider::new())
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
fn window_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroTitleBar::new())
}
// [/example]
pub fn window(p: &mut PageBuilder<'_>) {
    simple(p, "window", "control-window", "control-window-summary", window_example);
}

// [example:text-editor]
fn text_editor_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroTextEditor::new().with_placeholder(kanesumi_i18n::tr("control-text-editor")))
}
// [/example]
pub fn text_editor(p: &mut PageBuilder<'_>) {
    p.header("control-text-editor", "control-text-editor-summary");
    let src = snippet(include_str!("migrated.rs"), "text-editor");
    let mut id = None;
    p.example("text-editor", "example-heading", |ex| {
        id = Some(ex.content(
            MetroTextEditor::new().with_placeholder(kanesumi_i18n::tr("control-text-editor")),
        ));
        ex.source(src);
    });
    if let Some(id) = id {
        p.set_focus(id);
    }
}

// [example:selectable-text]
fn selectable_text_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(kanesumi_controls::MetroSelectableText::new(
        "只读文本：可拖动选中、Ctrl+A 全选、Ctrl+C 复制。",
    ))
}
// [/example]
pub fn selectable_text(p: &mut PageBuilder<'_>) {
    simple(p, "selectable-text", "control-selectable-text", "control-selectable-text-summary", selectable_text_example);
}
