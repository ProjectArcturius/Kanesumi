// pips_pager.rs —— PipsPager 页（dg-5b）。参 CONTROL_SPEC §15。
//
// 三个示例取规范里的主要变体：6 页横排（常显翻页按钮）、12 页窗口（MaxVisiblePips = 5）、
// 纵向排列。选项栏的「常显翻页按钮」改第一个示例的 `show_nav`，按钮在 hover 显示与常显间切换。
// 横排示例按自然宽排版（V37 起 measure 含两侧按钮），不再手写 160 宽绕开自裁剪切。
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, MetroCheckBox, MetroPipsPager, PipsOrientation, PipsPageChanged,
};
use kanesumi_harness::element::{Align, LayoutProps, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct PipsPagerDemo {
    /// 第一个示例的圆点分页器（选项改它）。
    pub pips: Option<WidgetId>,
    /// 「常显翻页按钮」选项。
    pub nav: Option<WidgetId>,
    /// 第一个示例的输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<PipsPagerDemo>>;

/// 横排：6 页、选中第 3 页、两侧翻页按钮常显（自然宽由 measure 计入按钮让位）。
fn pager(pages: usize, selected: usize, max_visible: usize, nav: bool) -> MetroPipsPager {
    let mut pips = MetroPipsPager::new();
    pips.number_of_pages = pages;
    pips.selected_index = selected;
    pips.max_visible_pips = max_visible;
    pips.show_nav = nav;
    pips
}

/// 基本示例：6 页横排，按自然宽排版。
// [example:pips-pager-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_with(
        LayoutProps::default()
            .with_height(Some(24.0))
            .with_h_align(Align::Start),
        pager(6, 2, 0, true),
    )
}
// [/example]

/// 多页窗口：12 页只显示 5 个圆点，选中页居中。
// [example:pips-pager-many]
fn many_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_with(
        LayoutProps::default()
            .with_height(Some(24.0))
            .with_h_align(Align::Start),
        pager(12, 6, 5, true),
    )
}
// [/example]

/// 纵向排列：8 页、最多 5 个圆点。
// [example:pips-pager-vertical]
fn vertical_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut pips = pager(8, 3, 5, true);
    pips.orientation = PipsOrientation::Vertical;
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(60.0))
            .with_height(Some(160.0)),
        pips,
    )
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-pips-pager", "control-pips-pager-summary");

    let d = demo.clone();
    p.example("pips-pager-basic", "pips-pager-example-basic", |ex| {
        let pips = basic_example(ex);
        d.borrow_mut().pips = Some(pips);
        let output = ex.output("pips-pager-output-page");
        d.borrow_mut().output = Some(output);
        ex.options(|o| {
            let cb = o.add(
                MetroCheckBox::new(kanesumi_i18n::tr("pips-pager-option-nav")).with_checked(true),
            );
            d.borrow_mut().nav = Some(cb);
        });
        ex.source(snippet(include_str!("pips_pager.rs"), "pips-pager-basic"));
    });

    p.example("pips-pager-many", "pips-pager-example-many", |ex| {
        let _ = many_example(ex);
        ex.source(snippet(include_str!("pips_pager.rs"), "pips-pager-many"));
    });

    p.example("pips-pager-vertical", "pips-pager-example-vertical", |ex| {
        let _ = vertical_example(ex);
        ex.source(snippet(
            include_str!("pips_pager.rs"),
            "pips-pager-vertical",
        ));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.nav
            && let Some(pips) = state.pips
        {
            let show = toggled.0 == CheckState::Checked;
            tree.edit::<MetroPipsPager, _>(pips, |pips, ctx| {
                pips.show_nav = show;
                ctx.invalidate_paint();
            });
        } else if let Some(PipsPageChanged(page)) = action.downcast_ref::<PipsPageChanged>()
            && Some(from) == state.pips
        {
            let total = tree
                .get::<MetroPipsPager>(from)
                .map(|pips| pips.number_of_pages)
                .unwrap_or(0);
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("page", (page + 1) as i64);
            args.set("total", total as i64);
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("pips-pager-output-page", &args),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroPipsPager;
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

    /// 选项关掉常显 → 翻页按钮不再命中；点第 5 个圆点报出新页。
    #[test]
    fn nav_option_changes_visibility_and_pip_click_reports() {
        let (mut h, demo, shared) = harness();
        let (pips, option, output) = {
            let d = demo.borrow();
            (d.pips.unwrap(), d.nav.unwrap(), d.output.unwrap())
        };
        assert!(
            h.tree.get::<MetroPipsPager>(pips).unwrap().show_nav,
            "默认常显"
        );
        assert!(
            h.tree
                .get::<MetroPipsPager>(pips)
                .unwrap()
                .prev_rect(h.rect(pips))
                .is_some(),
            "选中中间页时 Previous 应可见"
        );

        // 点第 5 个圆点（索引 4）。
        let target = {
            let view = h.tree.get::<MetroPipsPager>(pips).unwrap();
            view.pip_rects(h.rect(pips))
                .find(|(i, _)| *i == 4)
                .map(|(_, r)| r.center())
                .expect("第 5 个圆点应可见")
        };
        h.click_at(target);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree.get::<MetroPipsPager>(pips).unwrap().selected_index,
            4
        );
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "第 5 页 / 共 6 页"
        );

        // 选项：取消常显 → 指针不在控件上时翻页按钮隐藏。
        h.click_at(h.rect(option).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let view = h.tree.get::<MetroPipsPager>(pips).unwrap();
        assert!(!view.show_nav);
        assert!(
            view.prev_rect(h.rect(pips)).is_none(),
            "不再常显且未 hover，Previous 应隐藏"
        );
    }

    /// 源码块与示例函数绑定。
    #[test]
    fn all_examples_have_source_markers() {
        let src = include_str!("pips_pager.rs");
        for id in ["pips-pager-basic", "pips-pager-many", "pips-pager-vertical"] {
            let text = snippet(src, id);
            assert_ne!(text, crate::source::MISSING, "{id} 缺源码标记");
            assert!(text.contains("content_with"), "{id} 截取不完整");
        }
    }
}
