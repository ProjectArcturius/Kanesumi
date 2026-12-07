// repeat_button.rs —— RepeatButton 页（dn-2）。参 CONTROL_SPEC §62。
//
// 基准 `winui2_gallery.tsv` 的 RepeatButton 是 1 个示例：按住按钮持续连发，
// 输出行累计次数。定时器由元素树驱动（`EventCtx::request_timer` / `UpdateCtx::emit`），
// 页面与测试都不使用 `sleep`。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{MetroRepeatButton, RepeatClick};
use kanesumi_harness::element::WidgetId;

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

#[derive(Default)]
pub struct RepeatButtonDemo {
    pub button: Option<WidgetId>,
    pub output: Option<WidgetId>,
    pub count: u32,
}

pub type SharedDemo = Rc<RefCell<RepeatButtonDemo>>;

// [example:repeat-button-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroRepeatButton::new(kanesumi_i18n::tr(
        "repeat-button-demo-label",
    )))
}
// [/example]

pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-repeat-button", "control-repeat-button-summary");

    let d = demo.clone();
    p.example("repeat-button-basic", "repeat-button-example-basic", |ex| {
        let button = basic_example(ex);
        d.borrow_mut().button = Some(button);
        let output = ex.output("repeat-button-output-clicks");
        d.borrow_mut().output = Some(output);
        ex.source(snippet(
            include_str!("repeat_button.rs"),
            "repeat-button-basic",
        ));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let mut state = d.borrow_mut();
        if action.downcast_ref::<RepeatClick>().is_some() && Some(from) == state.button {
            state.count += 1;
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("count", i64::from(state.count));
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("repeat-button-output-clicks", &args),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_harness::element::PointerButton;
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
    fn holding_counts_initial_click_and_one_repeat() {
        let (mut h, demo, shared) = harness();
        let (button, output) = {
            let d = demo.borrow();
            (d.button.unwrap(), d.output.unwrap())
        };
        let center = h.center(button);
        h.press_at(center, PointerButton::Left);
        h.idle(0.30);
        test_support::dispatch(&mut h, &shared);
        h.release_at(center, PointerButton::Left);
        assert_eq!(demo.borrow().count, 2, "按下 1 次 + 越过 250ms 再 1 次");
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "已连发 2 次");
    }

    #[test]
    fn example_has_source_marker() {
        let text = snippet(include_str!("repeat_button.rs"), "repeat-button-basic");
        assert_ne!(text, crate::source::MISSING);
        assert!(text.contains("MetroRepeatButton::new"));
    }
}
