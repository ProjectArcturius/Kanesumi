// title_bar.rs —— TitleBar 页（dg-7）。参 CONTROL_SPEC §23。
//
// 两例：Compact 基本标题栏；返回键 / Expanded / 激活态与标题文本都可在选项栏即时改。
// Back 按钮点击发 `TitleBarAction(Back)`，输出行回填；窗口按钮归宿主，本页只演示标题栏本体。
//
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, MetroCheckBox, MetroTextBox, MetroTitleBar, TextChanged,
    TitleBarAction, TitleBarClick,
};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::widgets::{Border, Label};
use kanesumi_harness::element::{Align, Insets, LayoutProps, WidgetId};

use kanesumi_i18n::{FluentArgs, tr, tr_args};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 演示标题栏宽度（与页面其它固定尺寸示例同量级）。
const BAR_W: f32 = 520.0;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct TitleBarDemo {
    /// 「返回键与展开态」示例的标题栏。
    pub title_bar: Option<WidgetId>,
    /// 返回键勾选。
    pub back_check: Option<WidgetId>,
    /// Expanded 勾选。
    pub expanded_check: Option<WidgetId>,
    /// 激活态勾选。
    pub active_check: Option<WidgetId>,
    /// 标题输入框。
    pub title_input: Option<WidgetId>,
    /// 输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<TitleBarDemo>>;

fn bar_props() -> LayoutProps {
    LayoutProps::default()
        .with_width(Some(BAR_W))
        .with_h_align(Align::Start)
        .with_v_align(Align::Start)
}

fn caption(theme: kanesumi_core::MetroTheme, text: &str) -> Label {
    Label::new(text.to_string())
        .style(theme.typography.body_small)
        .color(ThemeColor::OnSurfaceVariant)
        .wrap(None)
}

// [example:title-bar-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut bar = MetroTitleBar::new();
    bar.title = tr("title-bar-title");
    let mut id = None;
    ex.content_stack(|tree, col| {
        // 标题栏只画 Back / 标题、不画底；垫一层 `background` 模拟窗口标题区。
        let host = tree.insert(
            col,
            Border::new()
                .background(theme.colors.background)
                .padding(Insets::all(8.0)),
        );
        id = Some(tree.insert_with(host, bar, bar_props()));
    });
    id.expect("基本示例插入了标题栏")
}
// [/example]

// [example:title-bar-options]
fn options_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut bar = MetroTitleBar::new();
    bar.title = tr("title-bar-title");
    bar.back_enabled = true;
    let mut id = None;
    ex.content_stack(|tree, col| {
        let host = tree.insert(
            col,
            Border::new()
                .background(theme.colors.background)
                .padding(Insets::all(8.0)),
        );
        id = Some(tree.insert_with(host, bar, bar_props()));
    });
    id.expect("选项示例插入了标题栏")
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-title-bar", "control-title-bar-summary");

    p.example("title-bar-basic", "title-bar-example-basic", |ex| {
        let _ = basic_example(ex);
        let theme = *ex.theme();
        ex.content_stack(|tree, col| {
            tree.insert(col, caption(theme, &tr("title-bar-caption-basic")));
        });
        ex.source(snippet(include_str!("title_bar.rs"), "title-bar-basic"));
    });

    let d = demo.clone();
    p.example("title-bar-options", "title-bar-example-options", |ex| {
        let bar = options_example(ex);
        let output = ex.output("title-bar-output-back");
        let mut input = None;
        let mut back = None;
        let mut expanded = None;
        let mut active = None;
        ex.options(|o| {
            input = Some(
                o.add(
                    MetroTextBox::with_header(tr("title-bar-option-title"))
                        .with_text(tr("title-bar-title")),
                ),
            );
            back = Some(o.add(MetroCheckBox::new(tr("title-bar-option-back")).with_checked(true)));
            expanded = Some(o.add(MetroCheckBox::new(tr("title-bar-option-expanded"))));
            active =
                Some(o.add(MetroCheckBox::new(tr("title-bar-option-active")).with_checked(true)));
        });
        {
            let mut state = d.borrow_mut();
            state.title_bar = Some(bar);
            state.back_check = back;
            state.expanded_check = expanded;
            state.active_check = active;
            state.title_input = input;
            state.output = Some(output);
        }
        let theme = *ex.theme();
        ex.content_stack(|tree, col| {
            tree.insert(col, caption(theme, &tr("title-bar-caption-options")));
        });
        ex.source(snippet(include_str!("title_bar.rs"), "title-bar-options"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let (bar, back, expanded, active, input, output) = {
            let state = d.borrow();
            (
                state.title_bar,
                state.back_check,
                state.expanded_check,
                state.active_check,
                state.title_input,
                state.output,
            )
        };
        let Some(bar) = bar else { return };
        if let Some(changed) = action.downcast_ref::<TextChanged>()
            && Some(from) == input
        {
            tree.edit::<MetroTitleBar, _>(bar, |bar, ctx| {
                bar.title = changed.0.clone();
                ctx.invalidate_paint();
            });
            return;
        }
        if let Some(toggled) = action.downcast_ref::<CheckToggled>() {
            let checked = toggled.0 == CheckState::Checked;
            tree.edit::<MetroTitleBar, _>(bar, |bar, ctx| {
                if Some(from) == back {
                    bar.back_enabled = checked;
                    ctx.invalidate_measure();
                } else if Some(from) == expanded {
                    bar.expanded = checked;
                    ctx.invalidate_measure();
                } else if Some(from) == active {
                    bar.activated = checked;
                    ctx.invalidate_paint();
                }
            });
            return;
        }
        if let Some(action) = action.downcast_ref::<TitleBarAction>()
            && action.0 == TitleBarClick::Back
        {
            let mut args = FluentArgs::new();
            args.set("name", tr("title-bar-title"));
            set_output(tree, output, tr_args("title-bar-output-back", &args));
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
        let (h, shared) = test_support::build(900.0, 1600.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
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

    /// 点 Back 发 `TitleBarAction(Back)`，输出行回填。
    #[test]
    fn back_button_reports_action() {
        let (mut h, demo, shared) = harness();
        let (bar, output) = {
            let state = demo.borrow();
            (state.title_bar.unwrap(), state.output.unwrap())
        };
        let back = h
            .tree
            .get::<MetroTitleBar>(bar)
            .unwrap()
            .back_rect(h.rect(bar))
            .expect("Back 按钮可见")
            .center();
        h.click_at(back);
        test_support::dispatch(&mut h, &shared);
        let text = h.tree.get::<Label>(output).unwrap().text.clone();
        assert!(text.contains("返回"), "输出：{text:?}");
    }

    /// Expanded 勾选后标题栏高 48（Compact 32）。
    #[test]
    fn expanded_option_changes_height() {
        let (mut h, demo, shared) = harness();
        let (bar, expanded) = {
            let state = demo.borrow();
            (state.title_bar.unwrap(), state.expanded_check.unwrap())
        };
        assert_eq!(h.rect(bar).size.height, 32.0);
        h.click_at(h.rect(expanded).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(h.tree.get::<MetroTitleBar>(bar).unwrap().expanded);
        assert_eq!(h.rect(bar).size.height, 48.0);
    }
}
