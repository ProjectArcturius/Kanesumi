// command_bar_flyout.rs —— CommandBarFlyout 页（dg-5c）。参 CONTROL_SPEC §40。
//
// 三个示例取规范里的形态：基本命令条（TextCommandBarFlyout 四命令）、选区上方居中
//（§40 默认位置）、自定义命令（`CommandButton::new` + `CommandBarAction::Custom`）。
// 选项栏把基本命令条在「文本四命令 / 格式三命令」之间切换，下一次打开即生效。
//
// 命令条由页动作 `Tree::open_popup` 打开（页动作没有 `EventCtx`；`open_below` 内部同一条路径），
// 打开前 `anim.open()` 置入场态。示例代码用 `// [example:<id>]` 标记。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    ButtonClicked, CheckState, CheckToggled, CommandBarAction, CommandButton, CommandInvoked,
    MetroButton, MetroCheckBox, MetroCommandBarFlyout, MetroSelectableText, SelectionChanged,
    Symbol,
};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::widgets::Label;
use kanesumi_harness::element::{Align, PopupSide, PopupSpec, Tree, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct CommandBarDemo {
    /// 第一例的触发按钮。
    pub trigger: Option<WidgetId>,
    /// 第三例（自定义命令）的触发按钮。
    pub custom_trigger: Option<WidgetId>,
    /// 第二例的可选文字（有选区才弹命令条）。
    pub text: Option<WidgetId>,
    /// 「改用格式命令」选项。
    pub option_custom: Option<WidgetId>,
    /// 第一例的输出行。
    pub output: Option<WidgetId>,
    /// 第二例的输出行。
    pub output_selection: Option<WidgetId>,
    /// 第三例（自定义命令）的输出行。
    pub output_custom: Option<WidgetId>,
    /// 选项状态。
    pub use_custom: bool,
    /// 当前弹层里各按钮的名字（点中时按下标取）。
    pub open_names: Vec<String>,
    /// 当前弹层的结果写到哪一行。
    pub open_output: Option<WidgetId>,
    /// 选区弹层 id（选区清空时关闭）。
    pub selection_popup: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<CommandBarDemo>>;

/// 自定义格式命令（图标用 ASCII 字母，思源黑体必有字形）。
fn format_commands() -> Vec<CommandButton> {
    vec![
        CommandButton::new("B", "加粗", CommandBarAction::Custom(0)),
        CommandButton::new("I", "斜体", CommandBarAction::Custom(1)),
        CommandButton::new("U", "下划线", CommandBarAction::Custom(2)),
    ]
}

/// 打开命令条：锚在 `owner`，`above` 决定贴上方还是下方（§40 默认上方居中）。
fn open_bar(
    tree: &mut Tree,
    owner: WidgetId,
    commands: Vec<CommandButton>,
    above: bool,
) -> (WidgetId, Vec<String>) {
    let names = commands.iter().map(|c| c.name.clone()).collect();
    let mut bar = MetroCommandBarFlyout::new(commands);
    bar.anim.open();
    let id = tree.open_popup(
        bar,
        PopupSpec::default()
            .with_anchor(owner)
            .with_side(if above {
                PopupSide::Top
            } else {
                PopupSide::Bottom
            })
            .with_align(Align::Center)
            .with_gap(4.0),
    );
    (id, names)
}

// [example:command-bar-flyout-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut trigger = None;
    ex.content_stack(|tree, col| {
        trigger = Some(tree.insert(col, MetroButton::with_symbol(Symbol::More, "显示命令条")));
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("command-bar-caption-basic"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
    });
    trigger.expect("content_stack 里插入了按钮")
}
// [/example]

// [example:command-bar-flyout-selection]
fn selection_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut text = None;
    ex.content_stack(|tree, col| {
        text = Some(
            tree.insert(
                col,
                MetroSelectableText::new("选中这段文字，命令条会出现在选区上方。")
                    .with_style(theme.typography.body),
            ),
        );
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("command-bar-caption-selection"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
    });
    text.expect("content_stack 里插入了可选文字")
}
// [/example]

// [example:command-bar-flyout-custom]
fn custom_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut trigger = None;
    ex.content_stack(|tree, col| {
        trigger = Some(tree.insert(col, MetroButton::new("格式")));
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("command-bar-caption-custom"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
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
    p.header(
        "control-command-bar-flyout",
        "control-command-bar-flyout-summary",
    );

    let d = demo.clone();
    p.example(
        "command-bar-flyout-basic",
        "command-bar-example-basic",
        |ex| {
            let trigger = basic_example(ex);
            d.borrow_mut().trigger = Some(trigger);
            d.borrow_mut().output = Some(ex.output("command-bar-output-done"));
            ex.options(|o| {
                let custom = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                    "command-bar-option-custom",
                )));
                d.borrow_mut().option_custom = Some(custom);
            });
            ex.source(snippet(
                include_str!("command_bar_flyout.rs"),
                "command-bar-flyout-basic",
            ));
        },
    );

    p.example(
        "command-bar-flyout-selection",
        "command-bar-example-selection",
        |ex| {
            let text = selection_example(ex);
            d.borrow_mut().text = Some(text);
            d.borrow_mut().output_selection = Some(ex.output("command-bar-output-done"));
            ex.source(snippet(
                include_str!("command_bar_flyout.rs"),
                "command-bar-flyout-selection",
            ));
        },
    );

    p.example(
        "command-bar-flyout-custom",
        "command-bar-example-custom",
        |ex| {
            let trigger = custom_example(ex);
            d.borrow_mut().custom_trigger = Some(trigger);
            d.borrow_mut().output_custom = Some(ex.output("command-bar-output-done"));
            ex.source(snippet(
                include_str!("command_bar_flyout.rs"),
                "command-bar-flyout-custom",
            ));
        },
    );

    let d = demo;
    p.on_action(move |tree, from, action| {
        let mut state = d.borrow_mut();
        if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.option_custom
        {
            state.use_custom = toggled.0 == CheckState::Checked;
        } else if action.downcast_ref::<ButtonClicked>().is_some() {
            if Some(from) == state.trigger {
                let commands = if state.use_custom {
                    format_commands()
                } else {
                    CommandButton::text_command_bar()
                };
                let (_, names) = open_bar(tree, from, commands, false);
                state.open_names = names;
                state.open_output = state.output;
            } else if Some(from) == state.custom_trigger {
                let (_, names) = open_bar(tree, from, format_commands(), false);
                state.open_names = names;
                state.open_output = state.output_custom;
            }
        } else if let Some(selection) = action.downcast_ref::<SelectionChanged>()
            && Some(from) == state.text
        {
            if selection.0.is_some() {
                let (popup, names) = open_bar(tree, from, CommandButton::text_command_bar(), true);
                state.selection_popup = Some(popup);
                state.open_names = names;
                state.open_output = state.output_selection;
            } else if let Some(popup) = state.selection_popup.take()
                && tree.contains(popup)
            {
                tree.close_popup(popup);
            }
        } else if let Some(invoked) = action.downcast_ref::<CommandInvoked>() {
            let name = state.open_names.get(invoked.index).cloned();
            if let Some(name) = name {
                let mut args = kanesumi_i18n::FluentArgs::new();
                args.set("name", name);
                set_output(
                    tree,
                    state.open_output,
                    kanesumi_i18n::tr_args("command-bar-output-done", &args),
                );
            }
            state.open_names.clear();
            state.selection_popup = None;
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroCommandBarFlyout;
    use kanesumi_core::Point;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Label;
    use kanesumi_harness::element::{Key, Modifiers};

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

    fn ctrl() -> Modifiers {
        Modifiers {
            ctrl: true,
            ..Modifiers::NONE
        }
    }

    /// 选项切换命令集：4 命令 → 3 命令，面板变窄；点首键回填结果。
    #[test]
    fn option_switches_command_set_and_click_reports() {
        let (mut h, demo, shared) = harness();
        let (trigger, option, output) = {
            let d = demo.borrow();
            (
                d.trigger.unwrap(),
                d.option_custom.unwrap(),
                d.output.unwrap(),
            )
        };

        h.click_at(h.rect(trigger).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let popup = h.tree.popups().next().expect("应打开命令条");
        assert!(
            h.tree.get::<MetroCommandBarFlyout>(popup).is_some(),
            "弹层应是命令条"
        );
        assert_eq!(h.rect(popup).size.width, 162.0, "4 命令 = 4×40 + 2 边框");
        h.key(Key::Escape);

        h.click_at(h.rect(option).center());
        test_support::dispatch(&mut h, &shared);
        h.click_at(h.rect(trigger).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let popup = h.tree.popups().next().expect("应再次打开命令条");
        assert_eq!(h.rect(popup).size.width, 122.0, "3 命令 = 3×40 + 2 边框");

        let pr = h.rect(popup);
        h.click_at(Point::new(pr.origin.x + 21.0, pr.origin.y + 21.0));
        test_support::dispatch(&mut h, &shared);
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "已执行：加粗");
        assert_eq!(h.tree.popups().count(), 0, "点命令后命令条关闭");
    }

    /// 选区触发：单纯聚焦不弹；Ctrl+A 有选区 → 贴在选区上方；点命令写结果。
    #[test]
    fn selection_opens_above_and_command_reports() {
        let (mut h, demo, shared) = harness();
        let (text, output) = {
            let d = demo.borrow();
            (d.text.unwrap(), d.output_selection.unwrap())
        };

        h.click_at(h.rect(text).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(h.tree.popups().count(), 0, "单纯聚焦不应弹命令条");

        h.key_with(Key::Char('a'), ctrl());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let popup = h.tree.popups().next().expect("有选区应弹命令条");
        let pr = h.rect(popup);
        let text_rect = h.rect(text);
        assert!(
            pr.bottom() <= text_rect.origin.y,
            "命令条应在选区上方：{pr:?} vs {text_rect:?}"
        );

        h.click_at(Point::new(pr.origin.x + 21.0, pr.origin.y + 21.0));
        test_support::dispatch(&mut h, &shared);
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "已执行：复制");
    }
}
