// toggle_button.rs —— ToggleButton 页（dn-2）。参 CONTROL_SPEC §60。
//
// 基准 `winui2_gallery.tsv` 的 ToggleButton 是 1 个示例；选项栏给「三态」开关，
// 演示 `IsThreeState` 的 Indeterminate 循环。示例代码用 `// [example:<id>]` 标记，
// 页面「源代码」块由 `source::snippet` + `include_str!` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, MetroCheckBox, MetroToggleButton, ToggleChanged,
};
use kanesumi_harness::element::WidgetId;

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

#[derive(Default)]
pub struct ToggleButtonDemo {
    pub button: Option<WidgetId>,
    pub three_state: Option<WidgetId>,
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<ToggleButtonDemo>>;

// [example:toggle-button-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroToggleButton::new(kanesumi_i18n::tr(
        "toggle-button-demo-label",
    )))
}
// [/example]

pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-toggle-button", "control-toggle-button-summary");

    let d = demo.clone();
    p.example("toggle-button-basic", "toggle-button-example-basic", |ex| {
        let button = basic_example(ex);
        d.borrow_mut().button = Some(button);
        let output = ex.output("toggle-button-output-state");
        d.borrow_mut().output = Some(output);
        ex.options(|o| {
            let cb = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "toggle-button-option-three-state",
            )));
            d.borrow_mut().three_state = Some(cb);
        });
        ex.source(snippet(
            include_str!("toggle_button.rs"),
            "toggle-button-basic",
        ));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        if let Some(changed) = action.downcast_ref::<ToggleChanged>()
            && Some(from) == state.button
        {
            let key = match changed.checked {
                Some(true) => "toggle-button-state-checked",
                Some(false) => "toggle-button-state-unchecked",
                None => "toggle-button-state-indeterminate",
            };
            set_output(tree, state.output, kanesumi_i18n::tr(key));
        } else if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.three_state
            && let Some(button) = state.button
        {
            let three_state = toggled.0 == CheckState::Checked;
            tree.edit::<MetroToggleButton, _>(button, |button, ctx| {
                button.is_three_state = three_state;
                ctx.invalidate_paint();
            });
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
    fn toggle_updates_output_across_three_states() {
        let (mut h, demo, shared) = harness();
        let (button, checkbox, output) = {
            let d = demo.borrow();
            (d.button.unwrap(), d.three_state.unwrap(), d.output.unwrap())
        };
        h.click(button);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "已选中");

        h.click(button);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "未选中");

        h.click(checkbox);
        test_support::dispatch(&mut h, &shared);
        h.click(button);
        test_support::dispatch(&mut h, &shared);
        h.click(button);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "不确定");
    }

    #[test]
    fn example_has_source_marker() {
        let text = snippet(include_str!("toggle_button.rs"), "toggle-button-basic");
        assert_ne!(text, crate::source::MISSING);
        assert!(text.contains("MetroToggleButton::new"));
    }
}
