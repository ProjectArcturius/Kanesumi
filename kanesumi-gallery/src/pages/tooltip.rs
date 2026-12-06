// tooltip.rs —— ToolTip 页（dg-5c）。参 CONTROL_SPEC §48。
//
// 工具提示是**框架行为**：应用只经 `Tree::set_tooltip` 挂文字，显隐 / 计时 / 弹层全由框架负责。
// 三个示例覆盖：基本悬停、气泡本体（最大宽 320）、键盘焦点触发。选项栏把第三颗按钮的提示
// 换成超宽长文本，用于验证 320 换行。示例代码用 `// [example:<id>]` 标记，
// 页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{CheckState, CheckToggled, MetroButton, MetroCheckBox, MetroToolTip};
use kanesumi_core::{MetroTheme, ThemeColor};
use kanesumi_harness::element::Tree;
use kanesumi_harness::element::widgets::{Label, Stack};
use kanesumi_harness::element::{LayoutProps, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct TooltipDemo {
    /// 第一例的三颗按钮（悬停断言与长文本选项都认它们）。
    pub buttons: Vec<WidgetId>,
    /// 第二例的按钮（键盘焦点断言用）。
    pub keyboard_button: Option<WidgetId>,
    /// 「长文本提示」选项。
    pub long: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<TooltipDemo>>;

/// 超宽提示文本：宽度远超最大宽 320，必须按字换行。
const LONG_TIP: &str = "导出当前页面的全部示例源码、截图与逻辑像素表到 \
                        ~/.local/state/kanesumi/export/2026-12-06（含亮 / 暗两套主题）。";
const SHORT_TIP: &str = "关闭标签页 (Ctrl+W)";

/// 一句说明（Body small / 次级色）。
fn caption(tree: &mut Tree, column: WidgetId, theme: &MetroTheme, key: &str) {
    tree.insert(
        column,
        Label::new(kanesumi_i18n::tr(key))
            .style(theme.typography.body_small)
            .color(ThemeColor::OnSurfaceVariant),
    );
}

// [example:tooltip-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> Vec<WidgetId> {
    let theme = *ex.theme();
    let mut buttons = Vec::new();
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(8.0));
        for (label, tip) in [
            ("全屏", "全屏 (F11)"),
            ("固定到窗口", "固定到窗口"),
            ("关闭标签页", SHORT_TIP),
        ] {
            let id = tree.insert(row, MetroButton::new(label));
            // 框架行为：应用只挂文字，显隐与弹层由 Tree 负责。
            tree.set_tooltip(id, tip);
            buttons.push(id);
        }
        caption(tree, col, &theme, "tooltip-caption-basic");
    });
    buttons
}
// [/example]

// [example:tooltip-keyboard]
fn keyboard_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut button = None;
    ex.content_stack(|tree, col| {
        let id = tree.insert(col, MetroButton::new("键盘聚焦我"));
        tree.set_tooltip(id, "Tab 聚焦停留 500 ms 后出现");
        button = Some(id);
        caption(tree, col, &theme, "tooltip-caption-keyboard");
    });
    button.expect("content_stack 里插入了按钮")
}
// [/example]

// [example:tooltip-body]
fn body_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut bubble = None;
    ex.content_stack(|tree, col| {
        // 气泡本体可由宿主直接构造（控件库以 `MetroToolTip` 暴露框架 chrome）。
        bubble = Some(tree.insert_with(
            col,
            MetroToolTip::new(LONG_TIP),
            LayoutProps::default().with_width(Some(320.0)),
        ));
        caption(tree, col, &theme, "tooltip-caption-body");
    });
    bubble.expect("content_stack 里插入了气泡")
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-tooltip", "control-tooltip-summary");

    let d = demo.clone();
    p.example("tooltip-basic", "tooltip-example-basic", |ex| {
        let buttons = basic_example(ex);
        d.borrow_mut().buttons = buttons;
        ex.options(|o| {
            let long = o.add(MetroCheckBox::new(kanesumi_i18n::tr("tooltip-option-long")));
            d.borrow_mut().long = Some(long);
        });
        ex.source(snippet(include_str!("tooltip.rs"), "tooltip-basic"));
    });

    // 气泡本体排在第二例：960×630 首屏能看到 320 最大宽的实物（键盘例无静态视觉，放末位）。
    p.example("tooltip-body", "tooltip-example-body", |ex| {
        let _ = body_example(ex);
        ex.source(snippet(include_str!("tooltip.rs"), "tooltip-body"));
    });

    p.example("tooltip-keyboard", "tooltip-example-keyboard", |ex| {
        let button = keyboard_example(ex);
        d.borrow_mut().keyboard_button = Some(button);
        ex.source(snippet(include_str!("tooltip.rs"), "tooltip-keyboard"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        let Some(toggled) = action.downcast_ref::<CheckToggled>() else {
            return;
        };
        if Some(from) != state.long {
            return;
        }
        let Some(button) = state.buttons.get(2).copied() else {
            return;
        };
        let text = if toggled.0 == CheckState::Checked {
            LONG_TIP
        } else {
            SHORT_TIP
        };
        tree.set_tooltip(button, text);
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_core::Point;
    use kanesumi_harness::element::testing::TestHarness;

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(900.0, 1800.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    /// 悬停 500 ms → 气泡出现且文字正确；移开即消失。
    fn hover_text(h: &mut TestHarness, id: WidgetId) -> String {
        h.move_to(h.rect(id).center());
        h.idle(0.6);
        let popup = h.tree.tooltip_popup().expect("悬停 500 ms 后应显示提示");
        h.tree
            .get::<MetroToolTip>(popup)
            .unwrap()
            .text()
            .to_string()
    }

    #[test]
    fn hover_shows_tooltip_and_option_switches_to_wrapped_text() {
        let (mut h, demo, shared) = harness();
        let (buttons, long) = {
            let d = demo.borrow();
            (d.buttons.clone(), d.long.unwrap())
        };
        assert_eq!(hover_text(&mut h, buttons[0]), "全屏 (F11)");

        h.move_to(Point::new(2.0, 2.0));
        h.idle(0.1);
        assert!(h.tree.tooltip_popup().is_none(), "移开后提示应消失");

        // 选项 → 第三颗按钮挂超宽长文本。
        h.click_at(h.rect(long).center());
        test_support::dispatch(&mut h, &shared);
        h.move_to(Point::new(2.0, 2.0));
        h.idle(0.1);
        let text = hover_text(&mut h, buttons[2]);
        assert_eq!(text, LONG_TIP, "选项应改写提示文字");
        let popup = h.tree.tooltip_popup().unwrap();
        assert!(
            h.rect(popup).size.width <= 320.5,
            "气泡宽应封顶 320：{:?}",
            h.rect(popup)
        );
    }

    /// 键盘焦点停留也触发提示（§48 触发条件第二行）。
    #[test]
    fn keyboard_focus_shows_tooltip() {
        let (mut h, demo, _shared) = harness();
        let button = demo.borrow().keyboard_button.unwrap();
        assert!(h.tree.focus(button, true), "按钮应可聚焦");
        h.idle(0.6);
        let popup = h
            .tree
            .tooltip_popup()
            .expect("键盘聚焦 500 ms 后应显示提示");
        assert_eq!(
            h.tree.get::<MetroToolTip>(popup).unwrap().text(),
            "Tab 聚焦停留 500 ms 后出现"
        );
    }
}
