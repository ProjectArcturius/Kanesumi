// teaching_tip.rs —— TeachingTip 页（dg-5c）。参 CONTROL_SPEC §26。
//
// 气泡的公开打开入口是 `MetroTeachingTip::show(ctx, target)` —— 需要一个 `EventCtx`，
// 而页动作拿不到它（`PageBuilder::on_action` 只给 `&mut Tree`）。故本页带一个极小的
// 触发按钮 `TipLauncher`：外观复用 `MetroButton`，点按时以自身为锚点调 `show`。
// 这是元素树应用的正常写法（任何宿主都要在自己的 Widget 里开弹层），不是绕过控件。
//
// 三个示例：基本气泡（标题 / 副标题 / 正文 / 操作键）、无关闭键（轻触关闭）、长正文。
// 选项改「可关闭」「显示操作按钮」，对下一次打开生效。
//
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_canvas::Scene;
use kanesumi_controls::{
    CheckState, CheckToggled, MetroButton, MetroCheckBox, MetroTeachingTip, TeachingTipAction,
    TeachingTipClosed,
};
use kanesumi_core::{MetroTheme, Rect, Size, ThemeColor};
use kanesumi_harness::element::widgets::Label;
use kanesumi_harness::element::{
    AccessInfo, Align, ArrangeCtx, Event, EventCtx, Key, MeasureCtx, PaintCtx, Widget, WidgetId,
};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct TeachingTipDemo {
    /// 第一例的触发按钮（两个选项都改它的气泡定义）。
    pub launcher: Option<WidgetId>,
    /// 「可关闭」选项。
    pub closable: Option<WidgetId>,
    /// 「显示操作按钮」选项。
    pub action: Option<WidgetId>,
    /// 第一例的输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<TeachingTipDemo>>;

/// 触发按钮：外观复用 `MetroButton`，点按时以自身为锚点打开气泡。
struct TipLauncher {
    button: MetroButton,
    tip: MetroTeachingTip,
}

impl TipLauncher {
    fn new(label: impl Into<String>, tip: MetroTeachingTip) -> Self {
        Self {
            button: MetroButton::new(label),
            tip,
        }
    }
}

impl Widget for TipLauncher {
    fn default_align(&self) -> (Align, Align) {
        (Align::Start, Align::Center)
    }

    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
        Widget::measure(&mut self.button, ctx, available)
    }

    fn arrange(&mut self, ctx: &mut ArrangeCtx, rect: Rect) {
        Widget::arrange(&mut self.button, ctx, rect);
    }

    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        Widget::paint(&mut self.button, ctx, scene);
    }

    fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
        let open = matches!(
            event,
            Event::Click
                | Event::KeyDown {
                    key: Key::Enter | Key::Char(' ') | Key::Space,
                    repeat: false,
                    ..
                }
        );
        if open {
            // `show` 复制一份定义进弹层并置入场态：同一按钮可反复打开。
            let tip = self.tip.clone();
            tip.show(ctx, ctx.id());
            ctx.set_handled();
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    fn has_visual_states(&self) -> bool {
        true
    }

    fn accessibility(&self) -> Option<AccessInfo> {
        Widget::accessibility(&self.button)
    }
}

/// 基本气泡：标题 / 副标题 / 正文 / 操作键。
fn welcome_tip() -> MetroTeachingTip {
    let mut tip = MetroTeachingTip::new();
    tip.title = "欢迎使用 Kanesumi".to_string();
    tip.subtitle = "元素树 Gallery".to_string();
    tip.body = "用 TreeApp + 控件库就能搭出这样的页面。".to_string();
    tip.action_label = Some("查看新功能".to_string());
    tip
}

/// 一句说明（Body small / 次级色）。
fn caption(
    tree: &mut kanesumi_harness::element::Tree,
    column: WidgetId,
    theme: &MetroTheme,
    key: &str,
) {
    tree.insert(
        column,
        Label::new(kanesumi_i18n::tr(key))
            .style(theme.typography.body_small)
            .color(ThemeColor::OnSurfaceVariant),
    );
}

// [example:teaching-tip-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut launcher = None;
    ex.content_stack(|tree, col| {
        launcher = Some(tree.insert(col, TipLauncher::new("打开教学提示", welcome_tip())));
        caption(tree, col, &theme, "teaching-tip-caption-basic");
    });
    launcher.expect("content_stack 里插入了触发按钮")
}
// [/example]

// [example:teaching-tip-light-dismiss]
fn light_dismiss_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut tip = welcome_tip();
    // 没有关闭键 → 框架允许点外部关闭（light dismiss，§26 交互）。
    tip.closable = false;
    let mut launcher = None;
    ex.content_stack(|tree, col| {
        launcher = Some(tree.insert(col, TipLauncher::new("无关闭键", tip)));
        caption(tree, col, &theme, "teaching-tip-caption-light-dismiss");
    });
    launcher.expect("content_stack 里插入了触发按钮")
}
// [/example]

// [example:teaching-tip-long]
fn long_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut tip = MetroTeachingTip::new();
    tip.title = "批注与协作".to_string();
    tip.body = "正文较长时按 320 宽换行，面板高度由内容驱动并夹在 40..520 之间。\
                选中示例卡里的文字即可看到命令条；批注会随文档一起保存。"
        .to_string();
    let mut launcher = None;
    ex.content_stack(|tree, col| {
        launcher = Some(tree.insert(col, TipLauncher::new("长正文", tip)));
        caption(tree, col, &theme, "teaching-tip-caption-long");
    });
    launcher.expect("content_stack 里插入了触发按钮")
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-teaching-tip", "control-teaching-tip-summary");

    let d = demo.clone();
    p.example("teaching-tip-basic", "teaching-tip-example-basic", |ex| {
        let launcher = basic_example(ex);
        d.borrow_mut().launcher = Some(launcher);
        d.borrow_mut().output = Some(ex.output("teaching-tip-output-closed"));
        ex.options(|o| {
            let closable = o.add(
                MetroCheckBox::new(kanesumi_i18n::tr("teaching-tip-option-closable"))
                    .with_checked(true),
            );
            let action = o.add(
                MetroCheckBox::new(kanesumi_i18n::tr("teaching-tip-option-action"))
                    .with_checked(true),
            );
            d.borrow_mut().closable = Some(closable);
            d.borrow_mut().action = Some(action);
        });
        ex.source(snippet(
            include_str!("teaching_tip.rs"),
            "teaching-tip-basic",
        ));
    });

    p.example(
        "teaching-tip-light-dismiss",
        "teaching-tip-example-light-dismiss",
        |ex| {
            let _ = light_dismiss_example(ex);
            ex.source(snippet(
                include_str!("teaching_tip.rs"),
                "teaching-tip-light-dismiss",
            ));
        },
    );

    p.example("teaching-tip-long", "teaching-tip-example-long", |ex| {
        let _ = long_example(ex);
        ex.source(snippet(
            include_str!("teaching_tip.rs"),
            "teaching-tip-long",
        ));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        let Some(launcher) = state.launcher else {
            return;
        };
        if let Some(toggled) = action.downcast_ref::<CheckToggled>() {
            if Some(from) == state.closable {
                let closable = toggled.0 == CheckState::Checked;
                tree.edit::<TipLauncher, _>(launcher, |view, ctx| {
                    view.tip.closable = closable;
                    ctx.invalidate_paint();
                });
            } else if Some(from) == state.action {
                let show = toggled.0 == CheckState::Checked;
                tree.edit::<TipLauncher, _>(launcher, |view, ctx| {
                    view.tip.action_label = show.then(|| "查看新功能".to_string());
                    ctx.invalidate_paint();
                });
            }
        } else if action.downcast_ref::<TeachingTipAction>().is_some() {
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr("teaching-tip-output-action"),
            );
        } else if action.downcast_ref::<TeachingTipClosed>().is_some() {
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr("teaching-tip-output-closed"),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroTeachingTip;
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

    /// 点触发按钮 → 气泡带标题 / 操作键 / 关闭键；点 × → 关闭并写输出。
    #[test]
    fn tip_opens_with_content_and_close_reports() {
        let (mut h, demo, shared) = harness();
        let (launcher, output) = {
            let d = demo.borrow();
            (d.launcher.unwrap(), d.output.unwrap())
        };

        h.click_at(h.rect(launcher).center());
        let popup = h.tree.popups().next().expect("点按钮应打开气泡");
        let close = {
            let tip = h.tree.get::<MetroTeachingTip>(popup).unwrap();
            assert_eq!(tip.title, "欢迎使用 Kanesumi");
            assert_eq!(tip.action_label.as_deref(), Some("查看新功能"));
            tip.close_rect().expect("默认可关闭")
        };

        h.click_at(close.center());
        test_support::dispatch(&mut h, &shared);
        h.settle();
        assert_eq!(h.tree.popups().count(), 0, "点 × 后气泡应关闭");
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "已关闭教学提示。"
        );
    }

    /// 操作键回传动作；两个选项作用于下一次打开（无 × / 无操作键），无 × 时可轻触关闭。
    #[test]
    fn action_reports_and_options_apply_to_next_tip() {
        let (mut h, demo, shared) = harness();
        let (launcher, closable, action_option, output) = {
            let d = demo.borrow();
            (
                d.launcher.unwrap(),
                d.closable.unwrap(),
                d.action.unwrap(),
                d.output.unwrap(),
            )
        };

        h.click_at(h.rect(launcher).center());
        let popup = h.tree.popups().next().expect("应打开气泡");
        let action_rect = h
            .tree
            .get::<MetroTeachingTip>(popup)
            .unwrap()
            .action_rect()
            .expect("默认显示操作键");
        h.click_at(action_rect.center());
        test_support::dispatch(&mut h, &shared);
        h.settle();
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "已执行：查看新功能"
        );
        assert_eq!(h.tree.popups().count(), 0);

        // 关掉两个选项 → 下一次打开既无 × 也无操作键。
        h.click_at(h.rect(closable).center());
        test_support::dispatch(&mut h, &shared);
        h.click_at(h.rect(action_option).center());
        test_support::dispatch(&mut h, &shared);

        h.click_at(h.rect(launcher).center());
        let popup = h.tree.popups().next().expect("应再次打开气泡");
        {
            let tip = h.tree.get::<MetroTeachingTip>(popup).unwrap();
            assert!(!tip.closable);
            assert!(tip.close_rect().is_none(), "关掉选项后不应有 ×");
            assert!(tip.action_rect().is_none(), "关掉选项后不应有操作键");
        }

        // 没有关闭键 → 框架允许点外部关闭。
        h.click_at(Point::new(5.0, 5.0));
        h.settle();
        assert_eq!(h.tree.popups().count(), 0, "无 × 时点外部应关闭");
    }
}
