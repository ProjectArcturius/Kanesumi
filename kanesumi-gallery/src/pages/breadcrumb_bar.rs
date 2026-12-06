// breadcrumb_bar.rs —— BreadcrumbBar 页（dg-5b）。参 CONTROL_SPEC §18。
//
// 三个示例取规范里的主要变体：四级路径、超宽前缀折叠（长路径）、只有当前层级的短路径。
// 选项栏的「窄容器（180 px）」改第一个示例的宽度，折叠布局随之出现「…」。
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    BreadcrumbClicked, CheckState, CheckToggled, MetroBreadcrumbBar, MetroCheckBox,
};
use kanesumi_harness::element::{LayoutProps, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 基本示例的路径。
const DOC_PATH: [&str; 4] = ["文档", "项目", "Kanesumi", "设计稿"];
/// 长路径（用于强制折叠）。
const LONG_PATH: [&str; 10] = [
    "根目录",
    "项目",
    "Arcadia",
    "设计",
    "界面",
    "控件",
    "Gallery",
    "截图",
    "2026-12",
    "归档",
];

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct BreadcrumbBarDemo {
    /// 第一个示例的面包屑（「窄容器」选项改它）。
    pub bar: Option<WidgetId>,
    /// 「窄容器」选项。
    pub narrow: Option<WidgetId>,
    /// 第一个示例的输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<BreadcrumbBarDemo>>;

fn bar(items: &[&str]) -> MetroBreadcrumbBar {
    MetroBreadcrumbBar::new(items.iter().map(|s| (*s).to_string()).collect())
}

/// 基本示例：四级路径。
// [example:breadcrumb-bar-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_with(
        LayoutProps::default().with_width(Some(520.0)),
        bar(&DOC_PATH),
    )
}
// [/example]

/// 长路径：420 px 容器放不下十级，前缀折进「…」。
// [example:breadcrumb-bar-long]
fn long_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_with(
        LayoutProps::default().with_width(Some(420.0)),
        bar(&LONG_PATH),
    )
}
// [/example]

/// 只有当前层级的两级路径。
// [example:breadcrumb-bar-current]
fn current_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_with(
        LayoutProps::default().with_width(Some(260.0)),
        bar(&["设置", "外观"]),
    )
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-breadcrumb-bar", "control-breadcrumb-bar-summary");

    let d = demo.clone();
    p.example(
        "breadcrumb-bar-basic",
        "breadcrumb-bar-example-basic",
        |ex| {
            let bar = basic_example(ex);
            d.borrow_mut().bar = Some(bar);
            let output = ex.output("breadcrumb-bar-output-clicked");
            d.borrow_mut().output = Some(output);
            ex.options(|o| {
                let cb = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                    "breadcrumb-bar-option-narrow",
                )));
                d.borrow_mut().narrow = Some(cb);
            });
            ex.source(snippet(
                include_str!("breadcrumb_bar.rs"),
                "breadcrumb-bar-basic",
            ));
        },
    );

    p.example("breadcrumb-bar-long", "breadcrumb-bar-example-long", |ex| {
        let _ = long_example(ex);
        ex.source(snippet(
            include_str!("breadcrumb_bar.rs"),
            "breadcrumb-bar-long",
        ));
    });

    p.example(
        "breadcrumb-bar-current",
        "breadcrumb-bar-example-current",
        |ex| {
            let _ = current_example(ex);
            ex.source(snippet(
                include_str!("breadcrumb_bar.rs"),
                "breadcrumb-bar-current",
            ));
        },
    );

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.narrow
            && let Some(bar) = state.bar
        {
            let narrow = toggled.0 == CheckState::Checked;
            tree.update_props(bar, |props| {
                props.width = Some(if narrow { 180.0 } else { 520.0 });
            });
        } else if let Some(clicked) = action.downcast_ref::<BreadcrumbClicked>()
            && Some(from) == state.bar
            && let Some(name) = DOC_PATH.get(clicked.index)
        {
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("name", *name);
            args.set("level", (clicked.index + 1) as i64);
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("breadcrumb-bar-output-clicked", &args),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroBreadcrumbBar;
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

    /// 窄容器选项 → 控件宽度与折叠布局变化；点首项返回索引。
    #[test]
    fn narrow_option_folds_path_and_click_reports() {
        let (mut h, demo, shared) = harness();
        let (bar, narrow, output) = {
            let d = demo.borrow();
            (d.bar.unwrap(), d.narrow.unwrap(), d.output.unwrap())
        };
        let rect = h.rect(bar);
        assert!(
            !h.tree
                .get::<MetroBreadcrumbBar>(bar)
                .unwrap()
                .layout(&h.engine, rect)
                .ellipsis,
            "520 px 下四级路径应完整显示"
        );

        // 点第一级「文档」。
        h.click_at(Point::new(rect.origin.x + 8.0, rect.center().y));
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "已返回：文档（第 1 级）"
        );

        // 选项：窄容器 → 宽度 180、出现省略号。
        h.click_at(h.rect(narrow).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let rect = h.rect(bar);
        assert!(
            (rect.size.width - 180.0).abs() <= 1.0,
            "窄容器宽应约 180：{rect:?}"
        );
        assert!(
            h.tree
                .get::<MetroBreadcrumbBar>(bar)
                .unwrap()
                .layout(&h.engine, rect)
                .ellipsis,
            "180 px 下应折叠前缀"
        );
    }

    /// 源码块与示例函数绑定。
    #[test]
    fn all_examples_have_source_markers() {
        let src = include_str!("breadcrumb_bar.rs");
        for id in [
            "breadcrumb-bar-basic",
            "breadcrumb-bar-long",
            "breadcrumb-bar-current",
        ] {
            let text = snippet(src, id);
            assert_ne!(text, crate::source::MISSING, "{id} 缺源码标记");
            assert!(text.contains("content_with"), "{id} 截取不完整");
        }
    }
}
