// menu_flyout.rs —— MenuFlyout 页（dg-5c）。参 CONTROL_SPEC §8（MenuFlyout 一段）与 §39。
//
// 三个示例取规范里的主要变体：基本菜单（快捷键 + 分隔线）、子菜单与勾选项（级联 / 勾选列）、
// 禁用项（§8「禁用项」一段）。菜单由页动作 `Tree::open_popup` 打开 —— 页动作没有 `EventCtx`，
// 这正是外壳建内容对话框用的公开路径。选项栏禁用「删除」项，下一次打开即生效。
//
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    ButtonClicked, CheckState, CheckToggled, MenuFlyout, MenuInvoked, MenuItem, MetroButton,
    MetroCheckBox, Symbol,
};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::widgets::Label;
use kanesumi_harness::element::{PopupSpec, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct MenuFlyoutDemo {
    /// 第一例的触发按钮（打开菜单并充当 `MenuInvoked.owner`）。
    pub trigger: Option<WidgetId>,
    /// 第二例（子菜单与勾选）的触发按钮。
    pub submenu_trigger: Option<WidgetId>,
    /// 第三例（禁用项）的触发按钮。
    pub disabled_trigger: Option<WidgetId>,
    /// 「禁用『删除』项」选项。
    pub disable_delete: Option<WidgetId>,
    /// 第一例的输出行。
    pub output: Option<WidgetId>,
    /// 选项当前是否禁用「删除」。
    pub delete_disabled: bool,
}

pub type SharedDemo = Rc<RefCell<MenuFlyoutDemo>>;

/// 基本菜单项：快捷键 + 删除前分隔线。
fn basic_items(delete_disabled: bool) -> Vec<MenuItem> {
    vec![
        MenuItem::new("重命名").with_shortcut("F2"),
        MenuItem::new("复制链接").with_shortcut("Ctrl+C"),
        MenuItem::new("移动到…").separator(),
        if delete_disabled {
            MenuItem::new("删除").with_shortcut("Del").disabled()
        } else {
            MenuItem::new("删除").with_shortcut("Del")
        },
    ]
}

/// 子菜单 + 单选组 + 勾选项（§39）。
fn sort_items() -> Vec<MenuItem> {
    let mut by_name = MenuItem::new("按名称").radio("sort");
    by_name.checked = true;
    let mut hidden = MenuItem::new("显示隐藏文件").with_shortcut("Ctrl+H");
    hidden.checked = true;
    vec![
        MenuItem::new("排序方式").with_submenu(vec![
            by_name,
            MenuItem::new("按修改时间").radio("sort"),
            MenuItem::new("按大小").radio("sort"),
        ]),
        hidden.separator(),
        MenuItem::new("刷新").with_shortcut("F5"),
    ]
}

/// 禁用项：没有选区时剪切 / 粘贴不可用（§8 禁用项语义）。
fn editing_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new("剪切").with_shortcut("Ctrl+X").disabled(),
        MenuItem::new("复制").with_shortcut("Ctrl+C"),
        MenuItem::new("粘贴").with_shortcut("Ctrl+V").disabled(),
        MenuItem::new("全选").with_shortcut("Ctrl+A"),
    ]
}

/// 一行说明 + 触发按钮。
fn trigger_with_caption(
    tree: &mut kanesumi_harness::element::Tree,
    column: WidgetId,
    theme: &kanesumi_core::MetroTheme,
    button: MetroButton,
    caption_key: &str,
) -> WidgetId {
    let trigger = tree.insert(column, button);
    tree.insert(
        column,
        Label::new(kanesumi_i18n::tr(caption_key))
            .style(theme.typography.body_small)
            .color(ThemeColor::OnSurfaceVariant),
    );
    trigger
}

// [example:menu-flyout-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut trigger = None;
    ex.content_stack(|tree, col| {
        trigger = Some(trigger_with_caption(
            tree,
            col,
            &theme,
            MetroButton::with_symbol(Symbol::More, "更多操作"),
            "menu-flyout-caption-basic",
        ));
    });
    trigger.expect("content_stack 里插入了按钮")
}
// [/example]

// [example:menu-flyout-submenu]
fn submenu_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut trigger = None;
    ex.content_stack(|tree, col| {
        trigger = Some(trigger_with_caption(
            tree,
            col,
            &theme,
            MetroButton::with_symbol(Symbol::More, "排序与显示"),
            "menu-flyout-caption-submenu",
        ));
    });
    trigger.expect("content_stack 里插入了按钮")
}
// [/example]

// [example:menu-flyout-disabled]
fn disabled_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut trigger = None;
    ex.content_stack(|tree, col| {
        trigger = Some(trigger_with_caption(
            tree,
            col,
            &theme,
            MetroButton::new("编辑（无选区）"),
            "menu-flyout-caption-disabled",
        ));
    });
    trigger.expect("content_stack 里插入了按钮")
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-menu-flyout", "control-menu-flyout-summary");

    let d = demo.clone();
    p.example("menu-flyout-basic", "menu-flyout-example-basic", |ex| {
        let trigger = basic_example(ex);
        d.borrow_mut().trigger = Some(trigger);
        d.borrow_mut().output = Some(ex.output("menu-flyout-output-selected"));
        ex.options(|o| {
            let disable = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "menu-flyout-option-disable-delete",
            )));
            d.borrow_mut().disable_delete = Some(disable);
        });
        ex.source(snippet(include_str!("menu_flyout.rs"), "menu-flyout-basic"));
    });

    p.example("menu-flyout-submenu", "menu-flyout-example-submenu", |ex| {
        let trigger = submenu_example(ex);
        d.borrow_mut().submenu_trigger = Some(trigger);
        ex.source(snippet(
            include_str!("menu_flyout.rs"),
            "menu-flyout-submenu",
        ));
    });

    p.example(
        "menu-flyout-disabled",
        "menu-flyout-example-disabled",
        |ex| {
            let trigger = disabled_example(ex);
            d.borrow_mut().disabled_trigger = Some(trigger);
            ex.source(snippet(
                include_str!("menu_flyout.rs"),
                "menu-flyout-disabled",
            ));
        },
    );

    let d = demo;
    p.on_action(move |tree, from, action| {
        let mut state = d.borrow_mut();
        if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.disable_delete
        {
            state.delete_disabled = toggled.0 == CheckState::Checked;
            return;
        }
        if action.downcast_ref::<ButtonClicked>().is_some() {
            let items = if Some(from) == state.trigger {
                basic_items(state.delete_disabled)
            } else if Some(from) == state.submenu_trigger {
                sort_items()
            } else if Some(from) == state.disabled_trigger {
                editing_items()
            } else {
                return;
            };
            tree.open_popup(
                MenuFlyout::new(from, items),
                PopupSpec::default().with_anchor(from).with_gap(0.0),
            );
        } else if let Some(invoked) = action.downcast_ref::<MenuInvoked>()
            && Some(invoked.owner) == state.trigger
        {
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("label", invoked.label.clone());
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("menu-flyout-output-selected", &args),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MenuFlyout;
    use kanesumi_core::Point;
    use kanesumi_harness::element::Key;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Label;

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(900.0, 2000.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    /// 点触发按钮 → 菜单弹层出现；点首项 → `MenuInvoked` 回填输出并关闭。
    #[test]
    fn menu_opens_and_selection_reports() {
        let (mut h, demo, shared) = harness();
        let (trigger, output) = {
            let d = demo.borrow();
            (d.trigger.unwrap(), d.output.unwrap())
        };

        h.click_at(h.rect(trigger).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let popup = h.tree.popups().next().expect("点按钮应打开菜单");
        assert!(
            h.tree.get::<MenuFlyout>(popup).is_some(),
            "弹层应是 MenuFlyout"
        );

        let pr = h.rect(popup);
        h.click_at(Point::new(pr.origin.x + 20.0, pr.origin.y + 16.0));
        test_support::dispatch(&mut h, &shared);
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "已选择：重命名");
        assert_eq!(h.tree.popups().count(), 0, "选中后菜单应关闭");
    }

    /// 选项禁用「删除」→ 点末项无动作、菜单不关；Esc 关闭。
    #[test]
    fn disabled_delete_option_blocks_item_and_keeps_menu_open() {
        let (mut h, demo, shared) = harness();
        let (trigger, option, output) = {
            let d = demo.borrow();
            (
                d.trigger.unwrap(),
                d.disable_delete.unwrap(),
                d.output.unwrap(),
            )
        };

        h.click_at(h.rect(option).center());
        test_support::dispatch(&mut h, &shared);

        h.click_at(h.rect(trigger).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let popup = h.tree.popups().next().expect("应打开菜单");
        let pr = h.rect(popup);
        // 末项 = 「删除」：面板底部一条。
        h.click_at(Point::new(pr.origin.x + 20.0, pr.bottom() - 16.0));
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(h.tree.popups().count(), 1, "禁用项点击不应关闭菜单");
        assert!(
            h.tree.get::<Label>(output).unwrap().text.is_empty(),
            "禁用项不应发 MenuInvoked"
        );

        h.key(Key::Escape);
        assert_eq!(h.tree.popups().count(), 0, "Esc 应关闭菜单");
    }
}
