// stack_panel.rs —— StackPanel 页（dg-8）。
//
// 一个示例同时展示横排 / 竖排与间距：首行横排三块，下面竖排三块。
// 选项栏把首行改成竖排、把间距从 8 改到 16，改了立即重排。
//
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{CheckState, CheckToggled, MetroCheckBox};
use kanesumi_core::{MetroTheme, ThemeColor};
use kanesumi_harness::element::widgets::{Axis, Border, Label, Stack};
use kanesumi_harness::element::{Insets, LayoutProps, Tree, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct StackPanelDemo {
    /// 首行容器（两个选项都改它）。
    pub first: Option<WidgetId>,
    /// 「首行改为竖排」选项。
    pub axis: Option<WidgetId>,
    /// 「间距 16」选项。
    pub spacing: Option<WidgetId>,
    /// 输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<StackPanelDemo>>;

/// 一块示例：底色 + 内边距 8 + 说明文字；宽高由调用方按方向给。
fn tile(
    tree: &mut Tree,
    parent: WidgetId,
    theme: &MetroTheme,
    key: &str,
    width: Option<f32>,
    height: f32,
) -> WidgetId {
    let mut props = LayoutProps::default().with_height(Some(height));
    if let Some(width) = width {
        props = props.with_width(Some(width));
    }
    let border = tree.insert_with(
        parent,
        Border::new()
            .background(ThemeColor::ControlFill)
            .padding(Insets::all(8.0)),
        props,
    );
    tree.insert(
        border,
        Label::new(kanesumi_i18n::tr(key))
            .style(theme.typography.body)
            .color(ThemeColor::OnSurface),
    );
    border
}

/// 一小节：小标题 + 容器。
fn section(tree: &mut Tree, column: WidgetId, theme: &MetroTheme, heading: &str) {
    tree.insert(
        column,
        Label::new(kanesumi_i18n::tr(heading))
            .style(theme.typography.body_small)
            .color(ThemeColor::OnSurfaceVariant),
    );
}

// [example:stack-panel-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut first = None;
    ex.content_stack(|tree, col| {
        section(tree, col, &theme, "stack-panel-heading-horizontal");
        let row = tree.insert(col, Stack::row().with_spacing(8.0));
        for key in [
            "stack-panel-item-one",
            "stack-panel-item-two",
            "stack-panel-item-three",
        ] {
            tile(tree, row, &theme, key, Some(72.0), 48.0);
        }
        first = Some(row);

        section(tree, col, &theme, "stack-panel-heading-vertical");
        let column = tree.insert(col, Stack::column().with_spacing(8.0));
        for key in [
            "stack-panel-item-one",
            "stack-panel-item-two",
            "stack-panel-item-three",
        ] {
            tile(tree, column, &theme, key, None, 36.0);
        }
    });
    first.expect("示例里插入了横排")
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-stack-panel", "control-stack-panel-summary");

    let d = demo.clone();
    p.example("stack-panel-basic", "stack-panel-example-basic", |ex| {
        let first = basic_example(ex);
        d.borrow_mut().first = Some(first);
        let output = ex.output("stack-panel-output");
        d.borrow_mut().output = Some(output);
        ex.options(|o| {
            let axis = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "stack-panel-option-axis",
            )));
            let spacing = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "stack-panel-option-spacing",
            )));
            d.borrow_mut().axis = Some(axis);
            d.borrow_mut().spacing = Some(spacing);
        });
        ex.source(snippet(include_str!("stack_panel.rs"), "stack-panel-basic"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow();
        let Some(first) = state.first else {
            return;
        };
        let Some(toggled) = action.downcast_ref::<CheckToggled>() else {
            return;
        };
        if Some(from) == state.axis {
            let vertical = toggled.0 == CheckState::Checked;
            tree.edit::<Stack, _>(first, |stack, ctx| {
                stack.axis = if vertical { Axis::Column } else { Axis::Row };
                ctx.invalidate_measure();
            });
        } else if Some(from) == state.spacing {
            let spacing = if toggled.0 == CheckState::Checked {
                16.0
            } else {
                8.0
            };
            tree.edit::<Stack, _>(first, |stack, ctx| {
                stack.spacing = spacing;
                ctx.invalidate_measure();
            });
        } else {
            return;
        }
        let stack = tree.get::<Stack>(first);
        let vertical = stack.is_some_and(|stack| stack.axis == Axis::Column);
        let spacing = stack.map(|stack| stack.spacing).unwrap_or(8.0);
        let mut args = kanesumi_i18n::FluentArgs::new();
        args.set("spacing", spacing as i64);
        let key = if vertical {
            "stack-panel-output-column"
        } else {
            "stack-panel-output-row"
        };
        set_output(tree, state.output, kanesumi_i18n::tr_args(key, &args));
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Label;

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(900.0, 1600.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    /// 首行默认横排；切竖排后三块同列；间距选项把 8 改成 16。
    #[test]
    fn options_switch_axis_and_spacing() {
        let (mut h, demo, shared) = harness();
        let (first, axis, spacing) = {
            let d = demo.borrow();
            (d.first.unwrap(), d.axis.unwrap(), d.spacing.unwrap())
        };
        let tiles: Vec<WidgetId> = h.tree.children(first).to_vec();
        assert_eq!(tiles.len(), 3);
        assert_eq!(
            h.rect(tiles[0]).origin.y,
            h.rect(tiles[1]).origin.y,
            "默认横排同高"
        );
        assert!(h.rect(tiles[1]).origin.x > h.rect(tiles[0]).origin.x);

        h.click_at(h.rect(axis).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(h.tree.get::<Stack>(first).unwrap().axis, Axis::Column);
        assert_eq!(
            h.rect(tiles[0]).origin.x,
            h.rect(tiles[1]).origin.x,
            "竖排同列"
        );
        assert!(h.rect(tiles[1]).origin.y > h.rect(tiles[0]).origin.y);

        h.click_at(h.rect(spacing).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(h.tree.get::<Stack>(first).unwrap().spacing, 16.0);
        assert_eq!(
            h.rect(tiles[1]).origin.y - h.rect(tiles[0]).bottom(),
            16.0,
            "竖排时行间距 = 16"
        );
        assert_eq!(
            h.tree
                .get::<Label>(demo.borrow().output.unwrap())
                .unwrap()
                .text,
            kanesumi_i18n::tr_args("stack-panel-output-column", &{
                let mut args = kanesumi_i18n::FluentArgs::new();
                args.set("spacing", 16i64);
                args
            })
        );
    }
}
