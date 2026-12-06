// tab_view.rs —— TabView 页（dg-5b）。参 CONTROL_SPEC §25。
//
// 三个示例取规范里的主要变体：可关闭的文档页签、页签超宽溢出、只读（无关闭 / 无新增）。
// 选项栏的「允许关闭」「显示新增按钮」直接改控件的 `closable` / `add_enabled`；
// 关闭与新增由页面处理，控件只发请求（`TabCloseRequested` / `TabAddRequested`）。
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, MetroCheckBox, MetroTabView, TabAddRequested, TabCloseRequested,
    TabSelected,
};
use kanesumi_harness::element::{LayoutProps, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct TabViewDemo {
    /// 第一个示例的页签条（两个选项都改它）。
    pub tabs: Option<WidgetId>,
    pub closable: Option<WidgetId>,
    pub addable: Option<WidgetId>,
    /// 第一个示例的输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<TabViewDemo>>;

fn tab_bar(tabs: &[&str], selected: usize) -> MetroTabView {
    let mut view = MetroTabView::new(tabs.iter().map(|s| (*s).to_string()).collect());
    view.selected_index = selected;
    view
}

/// 基本示例：三个可关闭的文档页签。
// [example:tab-view-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(520.0))
            .with_height(Some(40.0)),
        tab_bar(&["会议纪要.md", "路线图.md", "预算.xlsx"], 0),
    )
}
// [/example]

/// 页签溢出：8 个页签超过可用宽，滚轮横向滚动。
// [example:tab-view-overflow]
fn overflow_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(520.0))
            .with_height(Some(40.0)),
        tab_bar(
            &[
                "需求.md",
                "设计.md",
                "接口.md",
                "数据库.md",
                "测试.md",
                "发布.md",
                "复盘.md",
                "附录.md",
            ],
            3,
        ),
    )
}
// [/example]

/// 只读页签：关闭与新增都关掉（IsClosable / AddButtonEnabled = false）。
// [example:tab-view-readonly]
fn readonly_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut view = tab_bar(&["只读说明.md", "变更记录.md"], 0);
    view.closable = false;
    view.add_enabled = false;
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(520.0))
            .with_height(Some(40.0)),
        view,
    )
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-tab-view", "control-tab-view-summary");

    let d = demo.clone();
    p.example("tab-view-basic", "tab-view-example-basic", |ex| {
        let tabs = basic_example(ex);
        d.borrow_mut().tabs = Some(tabs);
        let output = ex.output("tab-view-output-selected");
        d.borrow_mut().output = Some(output);
        ex.options(|o| {
            let closable = o.add(
                MetroCheckBox::new(kanesumi_i18n::tr("tab-view-option-closable"))
                    .with_checked(true),
            );
            let addable = o.add(
                MetroCheckBox::new(kanesumi_i18n::tr("tab-view-option-add")).with_checked(true),
            );
            d.borrow_mut().closable = Some(closable);
            d.borrow_mut().addable = Some(addable);
        });
        ex.source(snippet(include_str!("tab_view.rs"), "tab-view-basic"));
    });

    p.example("tab-view-overflow", "tab-view-example-overflow", |ex| {
        let _ = overflow_example(ex);
        ex.source(snippet(include_str!("tab_view.rs"), "tab-view-overflow"));
    });

    p.example("tab-view-readonly", "tab-view-example-readonly", |ex| {
        let _ = readonly_example(ex);
        ex.source(snippet(include_str!("tab_view.rs"), "tab-view-readonly"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        if let Some(toggled) = action.downcast_ref::<CheckToggled>() {
            let checked = toggled.0 == CheckState::Checked;
            if Some(from) == state.closable {
                if let Some(tabs) = state.tabs {
                    tree.edit::<MetroTabView, _>(tabs, |view, ctx| {
                        view.closable = checked;
                        if !checked {
                            view.hovered = None;
                        }
                        ctx.invalidate_paint();
                    });
                }
            } else if Some(from) == state.addable
                && let Some(tabs) = state.tabs
            {
                tree.edit::<MetroTabView, _>(tabs, |view, ctx| {
                    view.add_enabled = checked;
                    ctx.invalidate_paint();
                });
            }
        } else if let Some(TabSelected(index)) = action.downcast_ref::<TabSelected>()
            && Some(from) == state.tabs
        {
            let name = tree
                .get::<MetroTabView>(from)
                .and_then(|view| view.tabs.get(*index).cloned())
                .unwrap_or_default();
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("name", name);
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("tab-view-output-selected", &args),
            );
        } else if let Some(TabCloseRequested(index)) = action.downcast_ref::<TabCloseRequested>()
            && Some(from) == state.tabs
        {
            let name = tree
                .get::<MetroTabView>(from)
                .and_then(|view| view.tabs.get(*index).cloned())
                .unwrap_or_default();
            tree.edit::<MetroTabView, _>(from, |view, ctx| {
                if *index < view.tabs.len() {
                    view.tabs.remove(*index);
                    view.clamp_selection();
                }
                ctx.invalidate_measure();
                ctx.invalidate_paint();
            });
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("name", name);
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("tab-view-output-closed", &args),
            );
        } else if action.downcast_ref::<TabAddRequested>().is_some() && Some(from) == state.tabs {
            let name = tree
                .get::<MetroTabView>(from)
                .map(|view| format!("新文档 {}", view.tabs.len() + 1))
                .unwrap_or_default();
            tree.edit::<MetroTabView, _>(from, |view, ctx| {
                view.tabs.push(name.clone());
                view.selected_index = view.tabs.len() - 1;
                view.clamp_selection();
                ctx.invalidate_measure();
                ctx.invalidate_paint();
            });
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("name", name);
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("tab-view-output-added", &args),
            );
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

    fn tab_strip(h: &TestHarness, id: WidgetId) -> MetroTabView {
        h.tree.get::<MetroTabView>(id).unwrap().clone()
    }

    /// 选项改 `closable` 后关闭按钮消失；页签选择 / 关闭 / 新增都回写输出行。
    #[test]
    fn closable_option_and_tab_actions() {
        let (mut h, demo, shared) = harness();
        let (tabs, closable, output) = {
            let d = demo.borrow();
            (d.tabs.unwrap(), d.closable.unwrap(), d.output.unwrap())
        };
        let rect = h.rect(tabs);

        // 点第二个页签 → 选中并输出。
        let second = tab_strip(&h, tabs).tab_rect(rect, 1).center();
        h.click_at(second);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(tab_strip(&h, tabs).selected_index, 1);
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "已切换到：路线图.md"
        );

        // 关闭按钮位置先记下，再关掉「允许关闭」。
        let close_first = tab_strip(&h, tabs)
            .close_rect(rect, 0)
            .expect("默认可关闭")
            .center();
        h.click_at(h.rect(closable).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(!tab_strip(&h, tabs).closable);
        assert!(
            tab_strip(&h, tabs).close_rect(h.rect(tabs), 0).is_none(),
            "关闭选项关掉后不应再有 Close 命中区"
        );

        // 旧关闭位置不再关页签。
        h.click_at(close_first);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(tab_strip(&h, tabs).tabs.len(), 3);

        // 恢复可关闭，再点关闭 → 页面移除首个页签。
        h.click_at(h.rect(closable).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let close_first = tab_strip(&h, tabs)
            .close_rect(h.rect(tabs), 0)
            .expect("恢复后可关闭")
            .center();
        h.click_at(close_first);
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(tab_strip(&h, tabs).tabs.len(), 2);
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "已关闭：会议纪要.md"
        );

        // ＋ 新增 → 追加「新文档 3」并选中。
        let add = tab_strip(&h, tabs)
            .add_rect(h.rect(tabs))
            .expect("新增按钮可见")
            .center();
        h.click_at(add);
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let view = tab_strip(&h, tabs);
        assert_eq!(view.tabs.len(), 3);
        assert_eq!(view.tabs[2], "新文档 3");
        assert_eq!(view.selected_index, 2);
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "已新增：新文档 3"
        );
    }

    /// 源码块与示例函数绑定。
    #[test]
    fn all_examples_have_source_markers() {
        let src = include_str!("tab_view.rs");
        for id in ["tab-view-basic", "tab-view-overflow", "tab-view-readonly"] {
            let text = snippet(src, id);
            assert_ne!(text, crate::source::MISSING, "{id} 缺源码标记");
            assert!(text.contains("content_with"), "{id} 截取不完整");
        }
    }
}
