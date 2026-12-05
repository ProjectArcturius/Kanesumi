// button.rs —— Button 页样板（dg-2）：三个示例对照 WinUI 2 Gallery。
//
// 标记 `// [example:<id>]` … `// [/example]` 之间的代码会原样出现在页面的「源代码」块里
//（`source::snippet` + `include_str!`）。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    ButtonClicked, CheckState, CheckToggled, MetroButton, MetroCheckBox,
};
use kanesumi_harness::element::widgets::Label;
use kanesumi_harness::element::WidgetId;

use crate::page::{ExampleBuilder, PageBuilder};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct ButtonDemo {
    pub button: Option<WidgetId>,
    pub checkbox: Option<WidgetId>,
    pub output: Option<WidgetId>,
    /// 第一个示例的源代码 Expander（测试断言默认收起）。
    pub expander: Option<WidgetId>,
    pub count: u32,
}

pub type SharedDemo = Rc<RefCell<ButtonDemo>>;

// [example:button-text]
fn text_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroButton::new(kanesumi_i18n::tr("button-demo-label")))
}
// [/example]

// [example:button-accent]
fn accent_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroButton::accent(kanesumi_i18n::tr("button-demo-label")))
}
// [/example]

// [example:button-icon]
fn icon_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroButton::with_symbol(
        kanesumi_controls::symbol::Symbol::Play,
        kanesumi_i18n::tr("button-demo-label"),
    ))
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-button", "control-button-summary");

    let d = demo.clone();
    p.example("button-text", "button-example-text", |ex| {
        let button = text_example(ex);
        d.borrow_mut().button = Some(button);
        let output = ex.output("button-output-clicks");
        d.borrow_mut().output = Some(output);
        ex.options(|o| {
            let cb = o.add(MetroCheckBox::new(kanesumi_i18n::tr("button-option-disable")));
            d.borrow_mut().checkbox = Some(cb);
        });
        let expander = ex.source(snippet(include_str!("button.rs"), "button-text"));
        d.borrow_mut().expander = Some(expander);
    });

    p.example("button-accent", "button-example-accent", |ex| {
        let _ = accent_example(ex);
        ex.source(snippet(include_str!("button.rs"), "button-accent"));
    });

    p.example("button-icon", "button-example-icon", |ex| {
        let _ = icon_example(ex);
        ex.source(snippet(include_str!("button.rs"), "button-icon"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let mut state = d.borrow_mut();
        if let Some(CheckToggled(new_state)) = action.downcast_ref::<CheckToggled>() {
            if Some(from) == state.checkbox {
                if let Some(button) = state.button {
                    tree.set_enabled(button, *new_state != CheckState::Checked);
                }
            }
        } else if action.downcast_ref::<ButtonClicked>().is_some() && Some(from) == state.button {
            state.count += 1;
            if let Some(output) = state.output {
                let mut args = kanesumi_i18n::FluentArgs::new();
                args.set("count", i64::from(state.count));
                let text = kanesumi_i18n::tr_args("button-output-clicks", &args);
                tree.update_props(output, |p| p.visible = true);
                tree.edit::<Label, _>(output, |label, ctx| {
                    label.text = text.clone();
                    ctx.invalidate_measure();
                });
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroExpander;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Border;

    use super::*;
    use crate::page::SharedPage;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        kanesumi_i18n::register(crate::GALLERY);
        let mut h = TestHarness::new(900.0, 2000.0);
        let host = h.tree.insert(h.root(), Border::new());
        let demo = SharedDemo::default();
        let shared = SharedPage::default();
        let theme = kanesumi_core::MetroTheme::ether_dark();
        let mut page = PageBuilder::new(&mut h.tree, host, theme, shared.clone());
        install(&mut page, demo.clone());
        h.frame();
        (h, demo, shared)
    }

    /// 模拟外壳的 `on_action` 转发（TestHarness 只收集动作，不调 App）。
    fn dispatch(h: &mut TestHarness, shared: &SharedPage) {
        // 必须一次取走全部动作：`take::<T>()` 会清空队列并丢弃其它类型。
        let actions = h.tree.take_actions();
        let mut slot = shared.borrow_mut();
        let Some(handler) = slot.action.as_mut() else {
            return;
        };
        for (from, action) in actions {
            handler(&mut h.tree, from, &action);
        }
    }


    #[test]
    fn button_page_disable_option() {
        let (mut h, demo, shared) = harness();
        let (button, checkbox, output) = {
            let d = demo.borrow();
            (d.button.unwrap(), d.checkbox.unwrap(), d.output.unwrap())
        };

        h.click_at(h.rect(checkbox).center());
        dispatch(&mut h, &shared);
        assert!(!h.tree.is_enabled(button), "勾选后按钮应禁用");
        h.click_at(h.rect(button).center());
        dispatch(&mut h, &shared);
        assert_eq!(demo.borrow().count, 0, "禁用按钮不计数");
        h.click_at(h.rect(checkbox).center());
        dispatch(&mut h, &shared);
        h.frame();
        assert!(h.tree.is_enabled(button), "取消勾选后恢复");
        h.click_at(h.rect(button).center());
        dispatch(&mut h, &shared);
        assert_eq!(demo.borrow().count, 1);
        let text = &h.tree.get::<Label>(output).unwrap().text;
        assert!(text.contains('1'), "输出应更新为已点击 1 次：{text}");
        assert!(!text.contains("{$count}"), "Fluent 参数应已展开：{text}");
    }

    #[test]
    fn source_expander_collapsed_by_default() {
        let (h, demo, _) = harness();
        let expander = demo.borrow().expander.unwrap();
        assert!(
            !h.tree.get::<MetroExpander>(expander).unwrap().expanded,
            "源代码块默认收起"
        );
    }
}
