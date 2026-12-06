// expander.rs —— Expander 页（dg-5c）。参 CONTROL_SPEC §13。
//
// 三个示例取规范里的主要变体：基本折叠组、向上展开（Header 在底部、内容在上方）、
// 多个扩展器并列。选项栏改展开态与展开方向，改了立即生效。示例代码用
// `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, ExpandDirection, ExpanderToggled, MetroCheckBox, MetroExpander,
};
use kanesumi_core::{MetroTheme, ThemeColor};
use kanesumi_harness::element::Tree;
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{Insets, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct ExpanderDemo {
    /// 第一个示例的扩展器（两个选项与折叠动作都认它）。
    pub expander: Option<WidgetId>,
    /// 「默认展开」选项。
    pub expand: Option<WidgetId>,
    /// 「向上展开」选项。
    pub up: Option<WidgetId>,
    /// 第一个示例的输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<ExpanderDemo>>;

/// 内容区：Padding 16 + 若干行正文（§13 Content Padding 16）。
fn content(tree: &mut Tree, expander: WidgetId, theme: &MetroTheme, rows: &[&str]) {
    let padding = tree.insert(expander, Border::new().padding(Insets::all(16.0)));
    let column = tree.insert(padding, Stack::column().with_spacing(8.0));
    for row in rows {
        tree.insert(
            column,
            Label::new(*row)
                .style(theme.typography.body)
                .color(ThemeColor::OnSurface),
        );
    }
}

// [example:expander-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut expander = None;
    ex.content_stack(|tree, col| {
        let id = tree.insert(col, MetroExpander::new("高级设置"));
        content(
            tree,
            id,
            &theme,
            &["启动时恢复上次会话", "自动检查更新", "发送匿名使用统计"],
        );
        expander = Some(id);
    });
    expander.expect("content_stack 里插入了扩展器")
}
// [/example]

// [example:expander-up]
fn up_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut expander = None;
    ex.content_stack(|tree, col| {
        // Up 模式：Header 在底部，内容向上展开（§13 边框 1,1,1,0）。
        let mut view = MetroExpander::new("版本说明").with_expanded(true);
        view.direction = ExpandDirection::Up;
        let id = tree.insert(col, view);
        content(
            tree,
            id,
            &theme,
            &["0.2.0 · 元素树控件页补齐", "0.1.0 · Gallery 重建在元素树上"],
        );
        expander = Some(id);
    });
    expander.expect("content_stack 里插入了扩展器")
}
// [/example]

// [example:expander-multiple]
fn multiple_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut first = None;
    ex.content_stack(|tree, col| {
        let appearance = tree.insert(col, MetroExpander::new("外观").with_expanded(true));
        content(
            tree,
            appearance,
            &theme,
            &["主题：深色", "强调色：系统默认"],
        );
        let network = tree.insert(col, MetroExpander::new("网络"));
        content(tree, network, &theme, &["代理：仅系统代理", "超时：30 秒"]);
        first = Some(appearance);
    });
    first.expect("content_stack 里插入了扩展器")
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-expander", "control-expander-summary");

    let d = demo.clone();
    p.example("expander-basic", "expander-example-basic", |ex| {
        let expander = basic_example(ex);
        d.borrow_mut().expander = Some(expander);
        d.borrow_mut().output = Some(ex.output("expander-output-state"));
        ex.options(|o| {
            let expand = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "expander-option-expand",
            )));
            let up = o.add(MetroCheckBox::new(kanesumi_i18n::tr("expander-option-up")));
            d.borrow_mut().expand = Some(expand);
            d.borrow_mut().up = Some(up);
        });
        ex.source(snippet(include_str!("expander.rs"), "expander-basic"));
    });

    p.example("expander-up", "expander-example-up", |ex| {
        let _ = up_example(ex);
        ex.source(snippet(include_str!("expander.rs"), "expander-up"));
    });

    p.example("expander-multiple", "expander-example-multiple", |ex| {
        let _ = multiple_example(ex);
        ex.source(snippet(include_str!("expander.rs"), "expander-multiple"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        if let Some(toggled) = action.downcast_ref::<CheckToggled>() {
            if Some(from) == state.expand {
                let expanded = toggled.0 == CheckState::Checked;
                if let Some(id) = state.expander {
                    tree.edit::<MetroExpander, _>(id, |view, ctx| {
                        view.set_expanded(expanded);
                        ctx.invalidate_measure();
                    });
                }
            } else if Some(from) == state.up {
                let up = toggled.0 == CheckState::Checked;
                if let Some(id) = state.expander {
                    tree.edit::<MetroExpander, _>(id, |view, ctx| {
                        view.direction = if up {
                            ExpandDirection::Up
                        } else {
                            ExpandDirection::Down
                        };
                        ctx.invalidate_measure();
                    });
                }
            }
        } else if let Some(ExpanderToggled(expanded)) = action.downcast_ref::<ExpanderToggled>()
            && Some(from) == state.expander
        {
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr(if *expanded {
                    "expander-output-expanded"
                } else {
                    "expander-output-collapsed"
                }),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroExpander;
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

    fn ids(demo: &SharedDemo) -> (WidgetId, WidgetId, WidgetId, WidgetId) {
        let d = demo.borrow();
        (
            d.expander.unwrap(),
            d.expand.unwrap(),
            d.up.unwrap(),
            d.output.unwrap(),
        )
    }

    /// 选项改展开态 → 控件状态与高度都变；点标题 → 折叠并写输出。
    #[test]
    fn expand_option_and_header_click_change_state() {
        let (mut h, demo, shared) = harness();
        let (expander, expand, _up, output) = ids(&demo);
        assert!(!h.tree.get::<MetroExpander>(expander).unwrap().expanded);
        assert!(
            (h.rect(expander).size.height - 48.0).abs() <= 1.0,
            "收起高 48"
        );

        h.click_at(h.rect(expand).center());
        test_support::dispatch(&mut h, &shared);
        h.settle();
        assert!(h.tree.get::<MetroExpander>(expander).unwrap().expanded);
        assert!(
            h.rect(expander).size.height > 100.0,
            "展开后应撑到内容高：{:?}",
            h.rect(expander)
        );

        // 点标题折叠：动作回传新的展开态，页面写输出行。
        let header = h
            .tree
            .get::<MetroExpander>(expander)
            .unwrap()
            .header_rect(h.rect(expander))
            .center();
        h.click_at(header);
        test_support::dispatch(&mut h, &shared);
        h.settle();
        assert!(!h.tree.get::<MetroExpander>(expander).unwrap().expanded);
        assert!((h.rect(expander).size.height - 48.0).abs() <= 1.0);
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "已收起：高级设置"
        );
    }

    /// 选项改展开方向 → Header 从顶部移到底部。
    #[test]
    fn up_option_moves_header_to_bottom() {
        let (mut h, demo, shared) = harness();
        let (expander, _expand, up, _output) = ids(&demo);

        h.click_at(h.rect(up).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let view = h.tree.get::<MetroExpander>(expander).unwrap();
        assert_eq!(view.direction, ExpandDirection::Up);
        let rect = h.rect(expander);
        let header = view.header_rect(rect);
        assert!(
            (header.bottom() - rect.bottom()).abs() <= 1.0,
            "Up 模式 Header 应贴底：header={header:?} rect={rect:?}"
        );

        h.click_at(h.rect(up).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let view = h.tree.get::<MetroExpander>(expander).unwrap();
        assert_eq!(view.direction, ExpandDirection::Down);
        assert!(
            (view.header_rect(h.rect(expander)).origin.y - h.rect(expander).origin.y).abs() <= 1.0
        );
    }
}
