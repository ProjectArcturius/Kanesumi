// split_button.rs —— SplitButton 页（dg-5a）。参 CONTROL_SPEC §19。
//
// 两个示例：基本用法（主命令 + 两项菜单，选项栏可禁用整个按钮）与级联菜单项
//（MenuFlyoutSubItem 语义，参 §8）。示例代码用 `// [example:<id>]` 标记，页面「源代码」
// 块由 `source::snippet` + `include_str!` 截取 —— 展示的代码就是这里跑的代码。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, MenuInvoked, MenuItem, MetroCheckBox, MetroSplitButton,
    SplitButtonInvoked,
};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::WidgetId;
use kanesumi_harness::element::widgets::Label;

use crate::page::{ExampleBuilder, PageBuilder, hide_output, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct SplitButtonDemo {
    /// 第一个示例的按钮（禁用选项 / 主命令动作认它）。
    pub primary: Option<WidgetId>,
    /// 「禁用按钮」选项。
    pub disable: Option<WidgetId>,
    /// 第一个示例的输出行。
    pub output: Option<WidgetId>,
    /// 主命令已被激活的次数。
    pub saved: u32,
}

pub type SharedDemo = Rc<RefCell<SplitButtonDemo>>;

// [example:split-button-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroSplitButton::new(
        "保存",
        vec![
            MenuItem::new("另存为…"),
            MenuItem::new("导出为 PDF…").with_shortcut("Ctrl+Shift+E"),
        ],
    ))
}
// [/example]

// [example:split-button-submenu]
fn submenu_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut button = None;
    ex.content_stack(|tree, col| {
        button = Some(tree.insert(
            col,
            MetroSplitButton::new(
                "发布",
                vec![
                    MenuItem::new("发布到测试环境"),
                    MenuItem::new("发布到生产环境").with_submenu(vec![
                        MenuItem::new("全量发布"),
                        MenuItem::new("灰度 10%"),
                    ]),
                ],
            ),
        ));
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("split-button-submenu-hint"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
    });
    button.expect("content_stack 里插入了按钮")
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-split-button", "control-split-button-summary");

    let d = demo.clone();
    p.example("split-button-basic", "split-button-example-basic", |ex| {
        let button = basic_example(ex);
        d.borrow_mut().primary = Some(button);
        let output = ex.output("split-button-output-saved");
        d.borrow_mut().output = Some(output);
        ex.options(|o| {
            let cb = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "split-button-option-disable",
            )));
            d.borrow_mut().disable = Some(cb);
        });
        ex.source(snippet(
            include_str!("split_button.rs"),
            "split-button-basic",
        ));
    });

    p.example(
        "split-button-submenu",
        "split-button-example-submenu",
        |ex| {
            let _ = submenu_example(ex);
            ex.source(snippet(
                include_str!("split_button.rs"),
                "split-button-submenu",
            ));
        },
    );

    let d = demo;
    p.on_action(move |tree, from, action| {
        let mut state = d.borrow_mut();
        if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.disable
        {
            let disabled = toggled.0 == CheckState::Checked;
            if let Some(button) = state.primary {
                tree.set_enabled(button, !disabled);
            }
            if disabled {
                set_output(
                    tree,
                    state.output,
                    kanesumi_i18n::tr("split-button-output-disabled"),
                );
            } else {
                hide_output(tree, state.output);
            }
        } else if action.downcast_ref::<SplitButtonInvoked>().is_some()
            && Some(from) == state.primary
        {
            state.saved += 1;
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("count", i64::from(state.saved));
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("split-button-output-saved", &args),
            );
        } else if let Some(invoked) = action.downcast_ref::<MenuInvoked>()
            && Some(invoked.owner) == state.primary
        {
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("label", invoked.label.clone());
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("split-button-output-menu", &args),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroSplitButton;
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

    /// 主命令区的中心（控件中心可能落在分隔线上，必须用控件自己的命中几何）。
    fn primary_point(h: &TestHarness, id: WidgetId) -> Point {
        h.tree
            .get::<MetroSplitButton>(id)
            .expect("split button")
            .primary_rect(h.rect(id))
            .center()
    }

    #[test]
    fn disable_option_gates_primary_command() {
        let (mut h, demo, shared) = harness();
        let (button, checkbox, output) = {
            let d = demo.borrow();
            (d.primary.unwrap(), d.disable.unwrap(), d.output.unwrap())
        };

        // 初始可用：点主命令 → 计数 1，输出行显形。
        let point = primary_point(&h, button);
        h.click_at(point);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(demo.borrow().saved, 1, "主命令应计数");
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "已保存 1 次");

        // 勾选禁用 → 控件禁用、输出提示，再点主命令不再发动作。
        h.click_at(h.rect(checkbox).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(!h.tree.is_enabled(button), "勾选后按钮应禁用");
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "按钮已禁用：主命令与下拉都不响应。"
        );
        let point = primary_point(&h, button);
        h.click_at(point);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(demo.borrow().saved, 1, "禁用后主命令不应再触发");

        // 取消勾选 → 恢复可用。
        h.click_at(h.rect(checkbox).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(h.tree.is_enabled(button), "取消勾选后恢复");
        let point = primary_point(&h, button);
        h.click_at(point);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(demo.borrow().saved, 2);
    }

    /// 下拉项选中 → `MenuInvoked` 带 owner，页面把它写进输出行。
    #[test]
    fn menu_selection_reports_into_output() {
        let (mut h, demo, shared) = harness();
        let (button, output) = {
            let d = demo.borrow();
            (d.primary.unwrap(), d.output.unwrap())
        };

        // 点 chevron 区打开下拉，再点第一项（菜单项几何按弹层左上角递推）。
        let secondary = {
            let split = h.tree.get::<MetroSplitButton>(button).unwrap();
            split.secondary_rect(h.rect(button)).center()
        };
        h.click_at(secondary);
        let popup = h.tree.popups().next().expect("chevron 区应打开下拉");
        let pr = h.rect(popup);
        h.click_at(Point::new(pr.origin.x + 20.0, pr.origin.y + 16.0));
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "已执行：另存为…"
        );
        assert_eq!(demo.borrow().saved, 0, "选菜单项不算主命令");
    }

    /// 源码块与示例函数绑定：标记缺失时页面会显示占位提示而不是 panic。
    #[test]
    fn both_examples_have_source_markers() {
        let src = include_str!("split_button.rs");
        for id in ["split-button-basic", "split-button-submenu"] {
            let text = snippet(src, id);
            assert_ne!(text, crate::source::MISSING, "{id} 缺源码标记");
            assert!(text.contains("MetroSplitButton::new"), "{id} 截取不完整");
        }
    }
}
