// pager_control.rs —— PagerControl 页（dg-5b）。参 CONTROL_SPEC §20（NumberPanel 模式）。
//
// 三个示例取规范里的主要变体：12 页中段（首末 + 省略号窗口）、少页数（全部数字）、末页
// （Next / Last 隐藏）。选项栏的「总是显示首末页」改数字窗口（9 项 ↔ 3 项）。
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, MetroCheckBox, MetroPagerControl, PagerPageChanged,
};
use kanesumi_harness::element::{LayoutProps, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct PagerControlDemo {
    /// 第一个示例的分页器（选项改它）。
    pub pager: Option<WidgetId>,
    /// 「总是显示首末页」选项。
    pub first_last: Option<WidgetId>,
    /// 第一个示例的输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<PagerControlDemo>>;

fn pager(pages: usize, selected: usize) -> MetroPagerControl {
    let mut pager = MetroPagerControl::new();
    pager.number_of_pages = pages;
    pager.selected_index = selected;
    pager
}

/// 基本示例：12 页、选中第 6 页（中段窗口）。
// [example:pager-control-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(520.0))
            .with_height(Some(40.0)),
        pager(12, 5),
    )
}
// [/example]

/// 少页数：5 页全部显示数字，无省略号。
// [example:pager-control-short]
fn short_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(420.0))
            .with_height(Some(40.0)),
        pager(5, 0),
    )
}
// [/example]

/// 末页：Next / Last 隐藏，数字窗口靠后。
// [example:pager-control-edge]
fn edge_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(520.0))
            .with_height(Some(40.0)),
        pager(20, 19),
    )
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-pager-control", "control-pager-control-summary");

    let d = demo.clone();
    p.example("pager-control-basic", "pager-control-example-basic", |ex| {
        let pager = basic_example(ex);
        d.borrow_mut().pager = Some(pager);
        let output = ex.output("pager-control-output-page");
        d.borrow_mut().output = Some(output);
        ex.options(|o| {
            let cb = o.add(
                MetroCheckBox::new(kanesumi_i18n::tr("pager-control-option-first-last"))
                    .with_checked(true),
            );
            d.borrow_mut().first_last = Some(cb);
        });
        ex.source(snippet(
            include_str!("pager_control.rs"),
            "pager-control-basic",
        ));
    });

    p.example("pager-control-short", "pager-control-example-short", |ex| {
        let _ = short_example(ex);
        ex.source(snippet(
            include_str!("pager_control.rs"),
            "pager-control-short",
        ));
    });

    p.example("pager-control-edge", "pager-control-example-edge", |ex| {
        let _ = edge_example(ex);
        ex.source(snippet(
            include_str!("pager_control.rs"),
            "pager-control-edge",
        ));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.first_last
            && let Some(pager) = state.pager
        {
            let show = toggled.0 == CheckState::Checked;
            tree.edit::<MetroPagerControl, _>(pager, |pager, ctx| {
                pager.always_show_first_last = show;
                pager.clamp_selection();
                ctx.invalidate_measure();
                ctx.invalidate_paint();
            });
        } else if let Some(PagerPageChanged(page)) = action.downcast_ref::<PagerPageChanged>()
            && Some(from) == state.pager
        {
            let total = tree
                .get::<MetroPagerControl>(from)
                .map(|pager| pager.number_of_pages)
                .unwrap_or(0);
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("page", (page + 1) as i64);
            args.set("total", total as i64);
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("pager-control-output-page", &args),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::{MetroPagerControl, PagerAction};
    use kanesumi_core::Point;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Label;

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(900.0, 2200.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    /// 选项改数字窗口（9 ↔ 3）；点 Next 换页并输出页码。
    #[test]
    fn first_last_option_changes_window_and_next_reports() {
        let (mut h, demo, shared) = harness();
        let (pager, option, output) = {
            let d = demo.borrow();
            (d.pager.unwrap(), d.first_last.unwrap(), d.output.unwrap())
        };
        assert_eq!(
            h.tree
                .get::<MetroPagerControl>(pager)
                .unwrap()
                .panel_items()
                .len(),
            7,
            "12 页中段默认含首末与两个省略号"
        );

        // 在控件矩形内扫出「下一页」按钮的命中点（几何由控件自己的 hit 给出）。
        let next = {
            let rect = h.rect(pager);
            let view = h.tree.get::<MetroPagerControl>(pager).unwrap();
            let mut found = None;
            let mut x = rect.origin.x + 1.0;
            while x < rect.right() - 1.0 {
                let point = Point::new(x, rect.center().y);
                if view.hit(&h.engine, rect, point) == PagerAction::Next {
                    found = Some(point);
                    break;
                }
                x += 2.0;
            }
            found.expect("中段应命中 Next")
        };
        h.click_at(next);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree
                .get::<MetroPagerControl>(pager)
                .unwrap()
                .selected_index,
            6
        );
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "第 7 页 / 共 12 页"
        );

        // 选项：不显示首末页 → 中段只剩 5 6 7。
        h.click_at(h.rect(option).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            h.tree
                .get::<MetroPagerControl>(pager)
                .unwrap()
                .panel_items()
                .len(),
            3
        );
    }

    /// 源码块与示例函数绑定。
    #[test]
    fn all_examples_have_source_markers() {
        let src = include_str!("pager_control.rs");
        for id in [
            "pager-control-basic",
            "pager-control-short",
            "pager-control-edge",
        ] {
            let text = snippet(src, id);
            assert_ne!(text, crate::source::MISSING, "{id} 缺源码标记");
            assert!(text.contains("content_with"), "{id} 截取不完整");
        }
    }
}
