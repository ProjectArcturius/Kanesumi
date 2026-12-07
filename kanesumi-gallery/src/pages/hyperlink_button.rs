// hyperlink_button.rs —— HyperlinkButton 页（dn-2）。参 CONTROL_SPEC §61。
//
// 基准 `winui2_gallery.tsv` 的 HyperlinkButton 是 2 个示例：无 URI 的基本链接，
// 以及带 URI 的链接。控件只上报 `HyperlinkInvoked`，页面只把结果写进输出行；
// **不打开浏览器、不启动外部程序**。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{HyperlinkInvoked, MetroHyperlinkButton};
use kanesumi_harness::element::WidgetId;

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

#[derive(Default)]
pub struct HyperlinkButtonDemo {
    pub basic: Option<WidgetId>,
    pub uri: Option<WidgetId>,
    pub basic_output: Option<WidgetId>,
    pub uri_output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<HyperlinkButtonDemo>>;

// [example:hyperlink-button-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroHyperlinkButton::new(kanesumi_i18n::tr(
        "hyperlink-button-demo-basic",
    )))
}
// [/example]

// [example:hyperlink-button-uri]
fn uri_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(
        MetroHyperlinkButton::new(kanesumi_i18n::tr("hyperlink-button-demo-uri"))
            .with_uri("https://example.org/kanesumi"),
    )
}
// [/example]

pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header(
        "control-hyperlink-button",
        "control-hyperlink-button-summary",
    );

    let d = demo.clone();
    p.example(
        "hyperlink-button-basic",
        "hyperlink-button-example-basic",
        |ex| {
            let link = basic_example(ex);
            d.borrow_mut().basic = Some(link);
            let output = ex.output("hyperlink-button-output-basic");
            d.borrow_mut().basic_output = Some(output);
            ex.source(snippet(
                include_str!("hyperlink_button.rs"),
                "hyperlink-button-basic",
            ));
        },
    );

    let d = demo.clone();
    p.example(
        "hyperlink-button-uri",
        "hyperlink-button-example-uri",
        |ex| {
            let link = uri_example(ex);
            d.borrow_mut().uri = Some(link);
            let output = ex.output("hyperlink-button-output-uri");
            d.borrow_mut().uri_output = Some(output);
            ex.source(snippet(
                include_str!("hyperlink_button.rs"),
                "hyperlink-button-uri",
            ));
        },
    );

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow();
        if let Some(invoked) = action.downcast_ref::<HyperlinkInvoked>() {
            if Some(from) == state.basic {
                set_output(
                    tree,
                    state.basic_output,
                    kanesumi_i18n::tr("hyperlink-button-output-basic"),
                );
            } else if Some(from) == state.uri {
                let mut args = kanesumi_i18n::FluentArgs::new();
                args.set(
                    "uri",
                    invoked.uri.clone().unwrap_or_else(|| "(none)".to_string()),
                );
                set_output(
                    tree,
                    state.uri_output,
                    kanesumi_i18n::tr_args("hyperlink-button-output-uri", &args),
                );
            }
        }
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
        let (h, shared) = test_support::build(900.0, 2200.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    #[test]
    fn both_examples_report_into_their_output_rows() {
        let (mut h, demo, shared) = harness();
        let (basic, uri, basic_out, uri_out) = {
            let d = demo.borrow();
            (
                d.basic.unwrap(),
                d.uri.unwrap(),
                d.basic_output.unwrap(),
                d.uri_output.unwrap(),
            )
        };
        h.click(basic);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree.get::<Label>(basic_out).unwrap().text,
            "已触发链接（无 URI）"
        );

        h.click(uri);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree.get::<Label>(uri_out).unwrap().text,
            "已触发链接：https://example.org/kanesumi"
        );
    }

    #[test]
    fn both_examples_have_source_markers() {
        let src = include_str!("hyperlink_button.rs");
        for id in ["hyperlink-button-basic", "hyperlink-button-uri"] {
            let text = snippet(src, id);
            assert_ne!(text, crate::source::MISSING, "{id} 缺源码标记");
            assert!(text.contains("MetroHyperlinkButton::new"));
        }
    }
}
