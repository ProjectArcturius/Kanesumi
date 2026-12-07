// toggle_split_button.rs —— ToggleSplitButton 页（dn-2）。参 CONTROL_SPEC §63。
//
// 基准 `winui2_gallery.tsv` 的 ToggleSplitButton 是 1 个示例：主区切换「自动保存」，
// 次区弹出保存间隔菜单。主区切换与次区弹出互不干扰（各自更新同一输出行）。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{MenuInvoked, MenuItem, MetroToggleSplitButton, ToggleSplitButtonToggled};
use kanesumi_harness::element::WidgetId;

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

#[derive(Default)]
pub struct ToggleSplitButtonDemo {
    pub button: Option<WidgetId>,
    pub output: Option<WidgetId>,
    pub checked: bool,
}

pub type SharedDemo = Rc<RefCell<ToggleSplitButtonDemo>>;

// [example:toggle-split-button-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroToggleSplitButton::new(
        kanesumi_i18n::tr("toggle-split-button-demo-label"),
        vec![
            MenuItem::new(kanesumi_i18n::tr("toggle-split-button-menu-5")),
            MenuItem::new(kanesumi_i18n::tr("toggle-split-button-menu-15")),
        ],
    ))
}
// [/example]

pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header(
        "control-toggle-split-button",
        "control-toggle-split-button-summary",
    );

    let d = demo.clone();
    p.example(
        "toggle-split-button-basic",
        "toggle-split-button-example-basic",
        |ex| {
            let button = basic_example(ex);
            d.borrow_mut().button = Some(button);
            let output = ex.output("toggle-split-button-output-state");
            d.borrow_mut().output = Some(output);
            ex.source(snippet(
                include_str!("toggle_split_button.rs"),
                "toggle-split-button-basic",
            ));
        },
    );

    let d = demo;
    p.on_action(move |tree, from, action| {
        let mut state = d.borrow_mut();
        if let Some(toggled) = action.downcast_ref::<ToggleSplitButtonToggled>()
            && Some(from) == state.button
        {
            state.checked = toggled.checked;
            let key = if toggled.checked {
                "toggle-split-button-state-on"
            } else {
                "toggle-split-button-state-off"
            };
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("state", kanesumi_i18n::tr(key));
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("toggle-split-button-output-state", &args),
            );
        } else if let Some(invoked) = action.downcast_ref::<MenuInvoked>()
            && Some(invoked.owner) == state.button
        {
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("label", invoked.label.clone());
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("toggle-split-button-output-menu", &args),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_core::Point;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Label;

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(900.0, 2400.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    fn primary_point(h: &TestHarness, id: WidgetId) -> Point {
        h.tree
            .get::<MetroToggleSplitButton>(id)
            .expect("toggle split button")
            .primary_rect(h.rect(id))
            .center()
    }

    fn secondary_point(h: &TestHarness, id: WidgetId) -> Point {
        h.tree
            .get::<MetroToggleSplitButton>(id)
            .expect("toggle split button")
            .secondary_rect(h.rect(id))
            .center()
    }

    #[test]
    fn primary_toggle_and_secondary_menu_do_not_interfere() {
        let (mut h, demo, shared) = harness();
        let (button, output) = {
            let d = demo.borrow();
            (d.button.unwrap(), d.output.unwrap())
        };

        h.click_at(primary_point(&h, button));
        test_support::dispatch(&mut h, &shared);
        assert!(demo.borrow().checked);
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "自动保存：开");

        h.click_at(secondary_point(&h, button));
        let popup = h.tree.popups().next().expect("次区开菜单");
        let pr = h.rect(popup);
        h.click_at(Point::new(pr.origin.x + 20.0, pr.origin.y + 16.0));
        test_support::dispatch(&mut h, &shared);
        assert!(demo.borrow().checked, "选菜单项不改主区选中态");
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "已选择：每 5 分钟"
        );

        h.click_at(primary_point(&h, button));
        test_support::dispatch(&mut h, &shared);
        assert!(!demo.borrow().checked);
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "自动保存：关");
    }

    #[test]
    fn example_has_source_marker() {
        let text = snippet(
            include_str!("toggle_split_button.rs"),
            "toggle-split-button-basic",
        );
        assert_ne!(text, crate::source::MISSING);
        assert!(text.contains("MetroToggleSplitButton::new"));
    }
}
