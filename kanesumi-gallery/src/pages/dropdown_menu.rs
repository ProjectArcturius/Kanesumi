// dropdown_menu.rs —— DropdownMenu（菜单面板本体）页（dg-7）。
//
// 两例演示面板本体与级联：长菜单超过面板上限 504 px 后内部滚动；子菜单、单选组、
// 勾选项与禁用项共用同一套面板逻辑。面板由 `MenuFlyout` 挂在触发按钮下方打开 ——
// 这是 `MetroDropdownMenu` 在元素树里的公开宿主（DropDownButton / MenuBar / 右键菜单同源）。
//
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    ButtonClicked, CheckState, CheckToggled, MenuFlyout, MenuInvoked, MenuItem, MetroButton,
    MetroCheckBox,
};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::widgets::Label;
use kanesumi_harness::element::{PopupSpec, WidgetId};

use kanesumi_i18n::{FluentArgs, tr, tr_args};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 长菜单项数：20 × 32 > 504，面板封顶后内部滚动。
const LONG_ITEMS: usize = 20;
/// 选项「只放 5 项」时的项数。
const FEW_ITEMS: usize = 5;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct DropdownMenuDemo {
    /// 长菜单触发按钮。
    pub long_trigger: Option<WidgetId>,
    /// 级联菜单触发按钮。
    pub submenu_trigger: Option<WidgetId>,
    /// 「只放 5 项」勾选。
    pub few_check: Option<WidgetId>,
    /// 长菜单输出行。
    pub long_output: Option<WidgetId>,
    /// 级联菜单输出行。
    pub submenu_output: Option<WidgetId>,
    /// 长菜单当前项数。
    pub long_count: usize,
}

pub type SharedDemo = Rc<RefCell<DropdownMenuDemo>>;

/// 长菜单：生成 `count` 个「菜单项 N」。
fn long_items(count: usize) -> Vec<MenuItem> {
    (1..=count)
        .map(|i| {
            let mut args = FluentArgs::new();
            args.set("index", i as i64);
            MenuItem::new(tr_args("dropdown-menu-item", &args))
        })
        .collect()
}

/// 级联菜单：排序子菜单（单选组）+ 勾选项 + 分隔线 + 刷新。
fn submenu_items() -> Vec<MenuItem> {
    let mut by_name = MenuItem::new(tr("dropdown-menu-sort-name")).radio("sort");
    by_name.checked = true;
    let mut hidden = MenuItem::new(tr("dropdown-menu-show-hidden")).with_shortcut("Ctrl+H");
    hidden.checked = true;
    vec![
        MenuItem::new(tr("dropdown-menu-sort")).with_submenu(vec![
            by_name,
            MenuItem::new(tr("dropdown-menu-sort-time")).radio("sort"),
            MenuItem::new(tr("dropdown-menu-sort-size")).radio("sort"),
        ]),
        hidden.separator(),
        MenuItem::new(tr("dropdown-menu-refresh")).with_shortcut("F5"),
    ]
}

fn caption(theme: kanesumi_core::MetroTheme, key: &str) -> Label {
    Label::new(tr(key))
        .style(theme.typography.body_small)
        .color(ThemeColor::OnSurfaceVariant)
        .wrap(None)
}

// [example:dropdown-menu-long]
fn long_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut trigger = None;
    ex.content_stack(|tree, col| {
        trigger = Some(tree.insert(col, MetroButton::new(tr("dropdown-menu-open-long"))));
        tree.insert(col, caption(theme, "dropdown-menu-caption-long"));
    });
    trigger.expect("长菜单示例插入了触发按钮")
}
// [/example]

// [example:dropdown-menu-submenu]
fn submenu_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut trigger = None;
    ex.content_stack(|tree, col| {
        trigger = Some(tree.insert(col, MetroButton::new(tr("dropdown-menu-open-submenu"))));
        tree.insert(col, caption(theme, "dropdown-menu-caption-submenu"));
    });
    trigger.expect("级联菜单示例插入了触发按钮")
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-dropdown-menu", "control-dropdown-menu-summary");

    let d = demo.clone();
    p.example("dropdown-menu-long", "dropdown-menu-example-long", |ex| {
        let trigger = long_example(ex);
        let output = ex.output("dropdown-menu-output-selected");
        let mut few = None;
        ex.options(|o| {
            few = Some(o.add(MetroCheckBox::new(tr("dropdown-menu-option-few"))));
        });
        {
            let mut state = d.borrow_mut();
            state.long_trigger = Some(trigger);
            state.few_check = few;
            state.long_output = Some(output);
            state.long_count = LONG_ITEMS;
        }
        ex.source(snippet(
            include_str!("dropdown_menu.rs"),
            "dropdown-menu-long",
        ));
    });

    let d = demo.clone();
    p.example(
        "dropdown-menu-submenu",
        "dropdown-menu-example-submenu",
        |ex| {
            let trigger = submenu_example(ex);
            let output = ex.output("dropdown-menu-output-selected");
            {
                let mut state = d.borrow_mut();
                state.submenu_trigger = Some(trigger);
                state.submenu_output = Some(output);
            }
            ex.source(snippet(
                include_str!("dropdown_menu.rs"),
                "dropdown-menu-submenu",
            ));
        },
    );

    let d = demo;
    p.on_action(move |tree, from, action| {
        let (long_trigger, submenu_trigger, few_check, long_output, submenu_output) = {
            let state = d.borrow();
            (
                state.long_trigger,
                state.submenu_trigger,
                state.few_check,
                state.long_output,
                state.submenu_output,
            )
        };
        if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == few_check
        {
            d.borrow_mut().long_count = if toggled.0 == CheckState::Checked {
                FEW_ITEMS
            } else {
                LONG_ITEMS
            };
            return;
        }
        if action.downcast_ref::<ButtonClicked>().is_some() {
            let items = if Some(from) == long_trigger {
                long_items(d.borrow().long_count)
            } else if Some(from) == submenu_trigger {
                submenu_items()
            } else {
                return;
            };
            tree.open_popup(
                MenuFlyout::new(from, items),
                PopupSpec::default().with_anchor(from).with_gap(0.0),
            );
            return;
        }
        if let Some(invoked) = action.downcast_ref::<MenuInvoked>() {
            let output = if Some(invoked.owner) == long_trigger {
                long_output
            } else if Some(invoked.owner) == submenu_trigger {
                submenu_output
            } else {
                return;
            };
            let mut args = FluentArgs::new();
            args.set("label", invoked.label.clone());
            set_output(
                tree,
                output,
                tr_args("dropdown-menu-output-selected", &args),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroExpander;
    use kanesumi_harness::element::testing::TestHarness;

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

    fn open(h: &mut TestHarness, shared: &SharedPage, trigger: WidgetId) -> WidgetId {
        h.click_at(h.rect(trigger).center());
        test_support::dispatch(h, shared);
        h.frame();
        h.tree.popups().next().expect("应打开菜单弹层")
    }

    /// 两例各一张卡。
    #[test]
    fn page_has_two_examples() {
        let (h, _demo, _shared) = harness();
        let mut n = 0;
        let mut stack = vec![h.tree.root()];
        while let Some(id) = stack.pop() {
            if h.tree.get::<MetroExpander>(id).is_some() {
                n += 1;
            }
            stack.extend(h.tree.children(id).iter().copied());
        }
        assert_eq!(n, 2);
    }

    /// 长菜单 20 项时面板封顶 504；选项改成 5 项后变矮。
    #[test]
    fn long_menu_caps_and_option_shrinks() {
        let (mut h, demo, shared) = harness();
        let (trigger, few) = {
            let state = demo.borrow();
            (state.long_trigger.unwrap(), state.few_check.unwrap())
        };
        let popup = open(&mut h, &shared, trigger);
        let tall = h.rect(popup).size.height;
        assert!(tall > 400.0, "20 项应接近面板上限：{tall}");
        h.key(kanesumi_harness::element::Key::Escape);
        assert_eq!(h.tree.popups().count(), 0);

        h.click_at(h.rect(few).center());
        test_support::dispatch(&mut h, &shared);
        let popup = open(&mut h, &shared, trigger);
        let short = h.rect(popup).size.height;
        assert!(short < tall, "5 项应矮于 20 项：{short} vs {tall}");
    }

    /// 选中长菜单首项 → 输出行回填标签，菜单关闭。
    #[test]
    fn selecting_item_reports_label() {
        let (mut h, demo, shared) = harness();
        let (trigger, output) = {
            let state = demo.borrow();
            (state.long_trigger.unwrap(), state.long_output.unwrap())
        };
        let popup = open(&mut h, &shared, trigger);
        let rect = h.rect(popup);
        h.click_at(kanesumi_core::Point::new(
            rect.origin.x + 20.0,
            rect.origin.y + 16.0,
        ));
        test_support::dispatch(&mut h, &shared);
        assert_eq!(h.tree.popups().count(), 0, "选中后菜单关闭");
        let text = h.tree.get::<Label>(output).unwrap().text.clone();
        assert!(text.contains("菜单项 1"), "输出：{text:?}");
    }

    /// 级联菜单能打开；点末项「刷新」回填输出。
    #[test]
    fn submenu_opens_and_selects() {
        let (mut h, demo, shared) = harness();
        let (trigger, output) = {
            let state = demo.borrow();
            (
                state.submenu_trigger.unwrap(),
                state.submenu_output.unwrap(),
            )
        };
        let popup = open(&mut h, &shared, trigger);
        let rect = h.rect(popup);
        h.click_at(kanesumi_core::Point::new(
            rect.origin.x + 20.0,
            rect.bottom() - 16.0,
        ));
        test_support::dispatch(&mut h, &shared);
        let text = h
            .tree
            .get::<Label>(output)
            .map(|l| l.text.clone())
            .unwrap_or_default();
        assert!(text.contains("刷新"), "输出：{text:?}");
    }
}
