// menu_bar.rs —— MenuBar 页（dg-5c）。参 CONTROL_SPEC「MenuBar 标题宽度与自然量测」与 §8。
//
// 三个示例取规范里的主要变体：基本菜单栏（文件 / 编辑 / 查看）、子菜单与勾选项、
// 禁用项。选项栏禁用「新建」，下一次打开文件菜单即生效（点禁用项不关菜单）。
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, MenuBarItem, MenuInvoked, MenuItem, MetroCheckBox, MetroMenuBar,
};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::WidgetId;
use kanesumi_harness::element::widgets::Label;

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct MenuBarDemo {
    /// 第一例的菜单栏（选项与选中动作都认它）。
    pub bar: Option<WidgetId>,
    /// 「禁用『新建』项」选项。
    pub disable_new: Option<WidgetId>,
    /// 第一例的输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<MenuBarDemo>>;

/// 文件菜单（`disable_new` 控制「新建」是否可用）。
fn file_items(disable_new: bool) -> Vec<MenuItem> {
    let new = MenuItem::new("新建").with_shortcut("Ctrl+N");
    vec![
        if disable_new { new.disabled() } else { new },
        MenuItem::new("打开…").with_shortcut("Ctrl+O").separator(),
        MenuItem::new("保存").with_shortcut("Ctrl+S"),
        MenuItem::new("另存为…"),
        MenuItem::new("退出").with_shortcut("Alt+F4"),
    ]
}

/// 编辑菜单（`disabled` = 撤销 / 重做不可用）。
fn edit_items(disabled: bool) -> Vec<MenuItem> {
    let undo = MenuItem::new("撤销").with_shortcut("Ctrl+Z");
    let redo = MenuItem::new("重做").with_shortcut("Ctrl+Y");
    vec![
        if disabled { undo.disabled() } else { undo }.separator(),
        if disabled { redo.disabled() } else { redo }.separator(),
        MenuItem::new("剪切").with_shortcut("Ctrl+X"),
        MenuItem::new("复制").with_shortcut("Ctrl+C"),
        MenuItem::new("粘贴").with_shortcut("Ctrl+V"),
        MenuItem::new("全选").with_shortcut("Ctrl+A"),
    ]
}

/// 查看菜单：子菜单 + 单选组 + 勾选项（§39）。
fn view_items() -> Vec<MenuItem> {
    let mut light = MenuItem::new("浅色").radio("theme");
    light.checked = true;
    let mut status = MenuItem::new("显示状态栏").with_shortcut("Ctrl+Shift+S");
    status.checked = true;
    vec![
        MenuItem::new("主题").with_submenu(vec![
            light,
            MenuItem::new("深色").radio("theme"),
            MenuItem::new("跟随系统").radio("theme"),
        ]),
        status,
        MenuItem::new("全屏").with_shortcut("F11"),
    ]
}

// [example:menu-bar-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroMenuBar::new(vec![
        MenuBarItem::new("文件", file_items(false)),
        MenuBarItem::new("编辑", edit_items(false)),
        MenuBarItem::new("查看", view_items()),
    ]))
}
// [/example]

// [example:menu-bar-submenu]
fn submenu_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut bar = None;
    ex.content_stack(|tree, col| {
        bar = Some(tree.insert(
            col,
            MetroMenuBar::new(vec![
                MenuBarItem::new("查看", view_items()),
                MenuBarItem::new(
                    "帮助",
                    vec![
                        MenuItem::new("快捷键参考").with_shortcut("Ctrl+/"),
                        MenuItem::new("关于 Kanesumi"),
                    ],
                ),
            ]),
        ));
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("menu-bar-caption-submenu"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
    });
    bar.expect("content_stack 里插入了菜单栏")
}
// [/example]

// [example:menu-bar-disabled]
fn disabled_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut bar = None;
    ex.content_stack(|tree, col| {
        bar = Some(tree.insert(
            col,
            MetroMenuBar::new(vec![MenuBarItem::new("编辑", edit_items(true))]),
        ));
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("menu-bar-caption-disabled"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
    });
    bar.expect("content_stack 里插入了菜单栏")
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-menu-bar", "control-menu-bar-summary");

    let d = demo.clone();
    p.example("menu-bar-basic", "menu-bar-example-basic", |ex| {
        let bar = basic_example(ex);
        d.borrow_mut().bar = Some(bar);
        d.borrow_mut().output = Some(ex.output("menu-bar-output-selected"));
        ex.options(|o| {
            let disable = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "menu-bar-option-disable-new",
            )));
            d.borrow_mut().disable_new = Some(disable);
        });
        ex.source(snippet(include_str!("menu_bar.rs"), "menu-bar-basic"));
    });

    p.example("menu-bar-submenu", "menu-bar-example-submenu", |ex| {
        let _ = submenu_example(ex);
        ex.source(snippet(include_str!("menu_bar.rs"), "menu-bar-submenu"));
    });

    p.example("menu-bar-disabled", "menu-bar-example-disabled", |ex| {
        let _ = disabled_example(ex);
        ex.source(snippet(include_str!("menu_bar.rs"), "menu-bar-disabled"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.disable_new
            && let Some(bar) = state.bar
        {
            let disabled = toggled.0 == CheckState::Checked;
            tree.edit::<MetroMenuBar, _>(bar, |view, ctx| {
                if let Some(file) = view.items.get_mut(0) {
                    file.items = file_items(disabled);
                }
                ctx.invalidate_measure();
            });
        } else if let Some(invoked) = action.downcast_ref::<MenuInvoked>()
            && Some(invoked.owner) == state.bar
        {
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("label", invoked.label.clone());
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("menu-bar-output-selected", &args),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroMenuBar;
    use kanesumi_core::Point;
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

    fn header_center(h: &TestHarness, bar: WidgetId, index: usize) -> Point {
        let rect = h.rect(bar);
        h.tree
            .get::<MetroMenuBar>(bar)
            .unwrap()
            .header_rects(&h.engine, rect)[index]
            .center()
    }

    /// 点「文件」标题 → 菜单弹层；点首项 → 输出行回填并关闭。
    #[test]
    fn menu_bar_opens_and_selection_reports() {
        let (mut h, demo, shared) = harness();
        let (bar, output) = {
            let d = demo.borrow();
            (d.bar.unwrap(), d.output.unwrap())
        };

        h.click_at(header_center(&h, bar, 0));
        h.frame();
        let popup = h.tree.popups().next().expect("点标题应打开菜单");
        let pr = h.rect(popup);
        h.click_at(Point::new(pr.origin.x + 20.0, pr.origin.y + 16.0));
        test_support::dispatch(&mut h, &shared);
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "已选择：新建");
        assert_eq!(h.tree.popups().count(), 0, "选中后菜单应关闭");
    }

    /// 选项禁用「新建」→ 菜单项变灰；点它不发动作、菜单不关。
    #[test]
    fn disable_new_option_gates_item() {
        let (mut h, demo, shared) = harness();
        let (bar, option, output) = {
            let d = demo.borrow();
            (d.bar.unwrap(), d.disable_new.unwrap(), d.output.unwrap())
        };

        h.click_at(h.rect(option).center());
        test_support::dispatch(&mut h, &shared);
        assert!(
            !h.tree.get::<MetroMenuBar>(bar).unwrap().items[0].items[0].enabled,
            "「新建」应被禁用"
        );

        h.click_at(header_center(&h, bar, 0));
        h.frame();
        let popup = h.tree.popups().next().expect("应打开菜单");
        let pr = h.rect(popup);
        h.click_at(Point::new(pr.origin.x + 20.0, pr.origin.y + 16.0));
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(h.tree.popups().count(), 1, "禁用项点击不应关闭菜单");
        assert!(
            h.tree.get::<Label>(output).unwrap().text.is_empty(),
            "禁用项不应发 MenuInvoked"
        );
    }
}
