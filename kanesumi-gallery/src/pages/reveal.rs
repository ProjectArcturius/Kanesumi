// reveal.rs —— Reveal 样式页（rl-2）。参 `docs/research/reveal/README.md` §九 / §十一。
//
// 示例照参考仓 `dev/Materials/Reveal/TestUI/` 五页里适用于桌面的部分：
// Basic（默认样式 vs 可选 RevealStyle）→ Color（刷层色板）→ Fallback（回退纯色）
// → List（列表 / 网格）→ Markup（默认就带 Reveal 的控件）。RevealFocus 不在本页
// （R0 §十：桌面默认非 Reveal 焦点，本卡不做）。
//
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use kanesumi_controls::{
    GridView, ListView, MetroButton, MetroNavigationView, MetroRepeatButton, MetroToggleButton,
    MetroTreeView, NavigationPaneMode, NavigationViewItem, Symbol, TreeViewNode,
};
use kanesumi_core::reveal::RevealPalette;
use kanesumi_core::{Size, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{Insets, LayoutProps, Tree, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder};
use crate::source::snippet;

/// 一块色卡 + 说明（纵向）。
fn swatch(
    tree: &mut Tree,
    row: WidgetId,
    title: &str,
    color: kanesumi_core::Color,
    width: f32,
) -> WidgetId {
    let col = tree.insert(row, Stack::column().with_spacing(4.0));
    tree.insert_with(
        col,
        Border::new().background(color).padding(Insets::all(1.0)),
        LayoutProps::default()
            .with_width(Some(width))
            .with_height(Some(36.0)),
    );
    tree.insert(
        col,
        Label::new(title.to_string())
            .style(kanesumi_core::MetroTypography::metro().caption)
            .color(ThemeColor::OnSurfaceVariant),
    );
    col
}

fn sized(width: f32, height: f32) -> LayoutProps {
    LayoutProps::default()
        .with_width(Some(width))
        .with_height(Some(height))
}

// [example:reveal-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_stack(|tree, col| {
        let left = tree.insert(col, Stack::row().with_spacing(8.0));
        tree.insert(
            left,
            Label::new(kanesumi_i18n::tr("reveal-basic-default"))
                .color(ThemeColor::OnSurfaceVariant),
        );
        tree.insert(left, MetroButton::new("Button"));
        tree.insert(left, MetroToggleButton::new("Toggle"));
        tree.insert(left, MetroRepeatButton::new("Repeat"));

        let right = tree.insert(col, Stack::row().with_spacing(8.0));
        tree.insert(
            right,
            Label::new(kanesumi_i18n::tr("reveal-basic-reveal"))
                .color(ThemeColor::OnSurfaceVariant),
        );
        tree.insert(right, MetroButton::new("Button").with_reveal(true));
        tree.insert(
            right,
            MetroToggleButton::new("Toggle").with_reveal(true),
        );
        tree.insert(
            right,
            MetroRepeatButton::new("Repeat").with_reveal(true),
        );
    })
}
// [/example]

// [example:reveal-color]
fn color_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let p = RevealPalette::for_theme(&theme);
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(8.0));
        for (key, color) in [
            ("reveal-layer-list-low", p.overlay_list_low),
            ("reveal-layer-list-medium", p.overlay_list_medium),
            ("reveal-layer-base-low", p.overlay_base_low),
            (
                "reveal-layer-base-medium-low",
                p.overlay_base_medium_low,
            ),
            ("reveal-layer-light", p.light),
        ] {
            swatch(tree, row, &kanesumi_i18n::tr(key), color, 84.0);
        }
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("reveal-color-note"))
                .color(ThemeColor::OnSurfaceVariant),
        );
    })
}
// [/example]

// [example:reveal-fallback]
fn fallback_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let p = RevealPalette::for_theme(&theme);
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(8.0));
        for (key, color) in [
            ("reveal-layer-list-low", p.fallback_list_low),
            ("reveal-layer-list-medium", p.fallback_list_medium),
            ("reveal-layer-base-low", p.fallback_base_low),
            (
                "reveal-layer-base-medium-low",
                p.fallback_base_medium_low,
            ),
        ] {
            swatch(tree, row, &kanesumi_i18n::tr(key), color, 84.0);
        }
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("reveal-fallback-note"))
                .color(ThemeColor::OnSurfaceVariant),
        );
    })
}
// [/example]

// [example:reveal-list]
fn list_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    ex.content_stack(|tree, col| {
        let list = ListView::new(4, |b, i| {
            b.push(Label::new(format!("列表行 {i}")));
        })
        .with_reveal(true);
        tree.insert_with(col, list, sized(320.0, 160.0));
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("reveal-list-list"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
        let grid = GridView::new(4, Size::new(96.0, 72.0), |b, i| {
            b.push(Label::new(format!("格 {i}")));
        });
        tree.insert_with(col, grid, sized(320.0, 160.0));
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("reveal-list-grid"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
    })
}
// [/example]

// [example:reveal-markup]
fn markup_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    ex.content_stack(|tree, col| {
        let nav = MetroNavigationView::new(vec![
            NavigationViewItem::with_symbol("首页", Symbol::Home),
            NavigationViewItem::with_symbol("库", Symbol::Library),
        ])
        .with_mode(NavigationPaneMode::Left);
        tree.insert_with(col, nav, sized(420.0, 240.0));
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("reveal-markup-nav"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
        let mut root = TreeViewNode::with_children(
            "项目",
            vec![TreeViewNode::new("设计稿"), TreeViewNode::new("源码")],
        );
        root.expanded = true;
        tree.insert_with(
            col,
            MetroTreeView::new(root),
            sized(300.0, 180.0),
        );
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("reveal-markup-tree"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
    })
}
// [/example]

pub fn page(p: &mut PageBuilder<'_>) {
    p.header("control-reveal", "control-reveal-summary");
    p.example("reveal-basic", "reveal-example-basic", |ex| {
        let _ = basic_example(ex);
        ex.source(snippet(include_str!("reveal.rs"), "reveal-basic"));
    });
    p.example("reveal-color", "reveal-example-color", |ex| {
        let _ = color_example(ex);
        ex.source(snippet(include_str!("reveal.rs"), "reveal-color"));
    });
    p.example("reveal-fallback", "reveal-example-fallback", |ex| {
        let _ = fallback_example(ex);
        ex.source(snippet(include_str!("reveal.rs"), "reveal-fallback"));
    });
    p.example("reveal-list", "reveal-example-list", |ex| {
        let _ = list_example(ex);
        ex.source(snippet(include_str!("reveal.rs"), "reveal-list"));
    });
    p.example("reveal-markup", "reveal-example-markup", |ex| {
        let _ = markup_example(ex);
        ex.source(snippet(include_str!("reveal.rs"), "reveal-markup"));
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_harness::element::testing::TestHarness;

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedPage) {
        test_support::build(900.0, 2600.0, |p, _| page(p))
    }

    #[test]
    fn page_builds_with_five_examples() {
        let (h, _) = harness();
        assert!(!h.tree.children(h.root()).is_empty());
    }

    #[test]
    fn every_example_has_source_marker() {
        for id in [
            "reveal-basic",
            "reveal-color",
            "reveal-fallback",
            "reveal-list",
            "reveal-markup",
        ] {
            let text = snippet(include_str!("reveal.rs"), id);
            assert_ne!(text, crate::source::MISSING, "{id} 缺源码标记");
        }
    }
}
