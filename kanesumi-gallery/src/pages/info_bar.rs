// info_bar.rs —— InfoBar 页（dg-5c）。参 CONTROL_SPEC §12。
//
// 三个示例取规范里的主要变体：基本横幅（标题 + 消息 + 操作键）、四种严重级别、
// 窄容器纵排（§12 横排/纵排判据）。选项栏改严重级别与可关闭性，改了立即生效。
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, InfoBarAction, InfoBarClosed, InfoBarSeverity, MetroCheckBox,
    MetroInfoBar, MetroRadioButtons, RadioSelectionChanged,
};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::widgets::Label;
use kanesumi_harness::element::{LayoutProps, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct InfoBarDemo {
    /// 第一个示例的横幅（选项与关闭动作都认它）。
    pub bar: Option<WidgetId>,
    /// 严重级别单选组。
    pub severity: Option<WidgetId>,
    /// 「可关闭」选项。
    pub closable: Option<WidgetId>,
    /// 第一个示例的输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<InfoBarDemo>>;

// [example:info-bar-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut bar = MetroInfoBar::new();
    bar.title = "有新版本可用".to_string();
    bar.message = "Kanesumi 0.2.0 已发布，包含 8 个新控件页。".to_string();
    bar.action_label = Some("查看更新".to_string());
    ex.content(bar)
}
// [/example]

// [example:info-bar-severities]
fn severities_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut first = None;
    ex.content_stack(|tree, col| {
        for (title, message, severity) in [
            ("提示", "草稿已自动保存。", InfoBarSeverity::Informational),
            ("成功", "12 个文件已同步到云端。", InfoBarSeverity::Success),
            ("警告", "存储空间即将用尽。", InfoBarSeverity::Warning),
            ("错误", "无法连接到服务器。", InfoBarSeverity::Error),
        ] {
            let mut bar = MetroInfoBar::new();
            bar.title = title.to_string();
            bar.message = message.to_string();
            bar.severity = severity;
            bar.closable = false;
            let id = tree.insert(col, bar);
            if first.is_none() {
                first = Some(id);
            }
        }
    });
    first.expect("content_stack 里插入了信息栏")
}
// [/example]

// [example:info-bar-narrow]
fn narrow_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut bar = MetroInfoBar::error("同步失败", "请检查网络后重试。");
    bar.action_label = Some("重试".to_string());
    let mut first = None;
    ex.content_stack(|tree, col| {
        let id = tree.insert_with(col, bar, LayoutProps::default().with_width(Some(260.0)));
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("info-bar-caption-narrow"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
        first = Some(id);
    });
    first.expect("content_stack 里插入了信息栏")
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-info-bar", "control-info-bar-summary");

    let d = demo.clone();
    p.example("info-bar-basic", "info-bar-example-basic", |ex| {
        let bar = basic_example(ex);
        d.borrow_mut().bar = Some(bar);
        d.borrow_mut().output = Some(ex.output("info-bar-output-closed"));
        ex.options(|o| {
            let mut severity = MetroRadioButtons::new(vec![
                kanesumi_i18n::tr("info-bar-option-informational"),
                kanesumi_i18n::tr("info-bar-option-success"),
                kanesumi_i18n::tr("info-bar-option-warning"),
                kanesumi_i18n::tr("info-bar-option-error"),
            ]);
            severity.header = kanesumi_i18n::tr("info-bar-option-severity");
            severity.selected_index = Some(0);
            // 两列：选项栏矮一半，960×630 首屏能同时看到基本横幅与「四种严重级别」。
            severity.max_columns = 2;
            d.borrow_mut().severity = Some(o.add(severity));
            let closable = o.add(
                MetroCheckBox::new(kanesumi_i18n::tr("info-bar-option-closable"))
                    .with_checked(true),
            );
            d.borrow_mut().closable = Some(closable);
        });
        ex.source(snippet(include_str!("info_bar.rs"), "info-bar-basic"));
    });

    p.example("info-bar-severities", "info-bar-example-severities", |ex| {
        let _ = severities_example(ex);
        ex.source(snippet(include_str!("info_bar.rs"), "info-bar-severities"));
    });

    p.example("info-bar-narrow", "info-bar-example-narrow", |ex| {
        let _ = narrow_example(ex);
        ex.source(snippet(include_str!("info_bar.rs"), "info-bar-narrow"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        let Some(bar) = state.bar else { return };
        if let Some(RadioSelectionChanged(index)) = action.downcast_ref::<RadioSelectionChanged>()
            && Some(from) == state.severity
        {
            let severity = match index {
                0 => InfoBarSeverity::Informational,
                1 => InfoBarSeverity::Success,
                2 => InfoBarSeverity::Warning,
                _ => InfoBarSeverity::Error,
            };
            tree.edit::<MetroInfoBar, _>(bar, |view, ctx| {
                view.severity = severity;
                // 自定义字形会盖住 severity 默认图标；换级时清掉，图标跟随新级别。
                view.icon_glyph = None;
                ctx.invalidate_measure();
            });
        } else if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.closable
        {
            let closable = toggled.0 == CheckState::Checked;
            tree.edit::<MetroInfoBar, _>(bar, |view, ctx| {
                view.closable = closable;
                ctx.invalidate_measure();
            });
        } else if action.downcast_ref::<InfoBarClosed>().is_some() && from == bar {
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr("info-bar-output-closed"),
            );
        } else if action.downcast_ref::<InfoBarAction>().is_some() && from == bar {
            // V41：操作键此前在元素树路径没有动作；这里把它接到同页状态行，点击即可见。
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr("info-bar-output-action"),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::{MetroInfoBar, MetroRadioButtons};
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

    fn ids(demo: &SharedDemo) -> (WidgetId, WidgetId, WidgetId, WidgetId) {
        let d = demo.borrow();
        (
            d.bar.unwrap(),
            d.severity.unwrap(),
            d.closable.unwrap(),
            d.output.unwrap(),
        )
    }

    fn item_center(h: &TestHarness, radio: WidgetId, index: usize) -> Point {
        let rect = h.rect(radio);
        h.tree
            .get::<MetroRadioButtons>(radio)
            .unwrap()
            .layout(&h.engine, rect)
            .1[index]
            .center()
    }

    /// 严重级别单选 → 控件级别变；可关闭选项 → 关闭键失效 / 恢复后点 × 关闭。
    #[test]
    fn severity_and_closable_options_change_bar_state() {
        let (mut h, demo, shared) = harness();
        let (bar, severity, closable, output) = ids(&demo);
        assert_eq!(
            h.tree.get::<MetroInfoBar>(bar).unwrap().severity,
            InfoBarSeverity::Informational
        );

        h.click_at(item_center(&h, severity, 3));
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            h.tree.get::<MetroInfoBar>(bar).unwrap().severity,
            InfoBarSeverity::Error,
            "选「错误」后级别应切换"
        );

        // 取消可关闭 → 点关闭键位置不关闭。
        h.click_at(h.rect(closable).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(!h.tree.get::<MetroInfoBar>(bar).unwrap().closable);
        h.click_at(MetroInfoBar::close_rect(h.rect(bar)).center());
        test_support::dispatch(&mut h, &shared);
        assert!(
            h.tree.get::<MetroInfoBar>(bar).unwrap().open,
            "closable=false 时点 × 不应关闭"
        );

        // 恢复可关闭 → 点 × 关闭，自身塌缩，输出行更新。
        h.click_at(h.rect(closable).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(h.tree.get::<MetroInfoBar>(bar).unwrap().closable);
        h.click_at(MetroInfoBar::close_rect(h.rect(bar)).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(!h.tree.get::<MetroInfoBar>(bar).unwrap().open);
        assert_eq!(h.rect(bar).size.height, 0.0, "关闭后不占空间");
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "已关闭提示条。");
    }

    /// V41 回归：点操作键 → 同页状态行出现「已执行」且横幅不关；再点关闭 → 只走关闭路径。
    #[test]
    fn action_click_reports_and_close_still_closes() {
        let (mut h, demo, shared) = harness();
        let (bar, _severity, _closable, output) = ids(&demo);
        let action = h
            .tree
            .get::<MetroInfoBar>(bar)
            .unwrap()
            .action_rect(&h.engine, h.rect(bar))
            .expect("基本示例带操作键");
        h.click_at(action.center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "已执行：查看更新。",
            "操作键点击应在状态行可见"
        );
        assert!(
            h.tree.get::<MetroInfoBar>(bar).unwrap().open,
            "操作键不得关闭横幅"
        );

        h.click_at(MetroInfoBar::close_rect(h.rect(bar)).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(!h.tree.get::<MetroInfoBar>(bar).unwrap().open);
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "已关闭提示条。",
            "关闭键只发关闭动作"
        );
    }
}
