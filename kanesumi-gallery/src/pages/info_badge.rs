// info_badge.rs —— InfoBadge 页（dg-5c）。参 CONTROL_SPEC §14。
//
// 三个示例取规范里的三种显示形态（Value / Dot / Icon）与四种语义底色。选项栏把第一个
// 徽标在「数值 8 / 99+ / 圆点」之间切换，改了立即生效。示例代码用
// `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{CheckState, CheckToggled, InfoBadgeKind, MetroCheckBox, MetroInfoBadge};
use kanesumi_core::{MetroTheme, ThemeColor};
use kanesumi_harness::element::widgets::{Label, Stack};
use kanesumi_harness::element::{Align, LayoutProps, Tree, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct InfoBadgeDemo {
    /// 第一个示例的徽标（两个选项都改它）。
    pub badge: Option<WidgetId>,
    /// 「数值 120」选项。
    pub large: Option<WidgetId>,
    /// 「圆点形态」选项。
    pub dot: Option<WidgetId>,
    /// 两个选项的当前状态（同时勾选时圆点优先）。
    pub large_on: bool,
    pub dot_on: bool,
}

pub type SharedDemo = Rc<RefCell<InfoBadgeDemo>>;

/// 一行「文字 + 徽标」；徽标按内容尺寸靠左、纵向居中（不随行高拉伸）。
fn row_with_badge(
    tree: &mut Tree,
    column: WidgetId,
    theme: &MetroTheme,
    label: &str,
    badge: MetroInfoBadge,
) -> WidgetId {
    let row = tree.insert(column, Stack::row().with_spacing(12.0));
    tree.insert(
        row,
        Label::new(label.to_string())
            .style(theme.typography.body)
            .color(ThemeColor::OnSurface),
    );
    tree.insert_with(
        row,
        badge,
        LayoutProps::default()
            .with_h_align(Align::Start)
            .with_v_align(Align::Center),
    )
}

// [example:info-badge-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut badge = None;
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(12.0));
        tree.insert(
            row,
            Label::new("收件箱")
                .style(theme.typography.body)
                .color(ThemeColor::OnSurface),
        );
        let id = tree.insert_with(
            row,
            MetroInfoBadge::value(8),
            LayoutProps::default()
                .with_h_align(Align::Start)
                .with_v_align(Align::Center),
        );
        badge = Some(id);
    });
    badge.expect("content_stack 里插入了徽标")
}
// [/example]

// [example:info-badge-dot]
fn dot_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut first = None;
    ex.content_stack(|tree, col| {
        first = Some(row_with_badge(
            tree,
            col,
            &theme,
            "更新可用",
            MetroInfoBadge::dot(),
        ));
        // Icon 态：Value < 0 且给了字形（§14 显示形态表）。
        let mut icon = MetroInfoBadge::icon("★");
        icon.kind = InfoBadgeKind::Attention;
        row_with_badge(tree, col, &theme, "已加星标", icon);
    });
    first.expect("content_stack 里插入了徽标")
}
// [/example]

// [example:info-badge-kinds]
fn kinds_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut first = None;
    ex.content_stack(|tree, col| {
        for (label, value, kind) in [
            ("需要注意", 3, InfoBadgeKind::Attention),
            ("已完成", 12, InfoBadgeKind::Success),
            ("存储将满", 1, InfoBadgeKind::Caution),
            ("连接失败", 120, InfoBadgeKind::Critical),
        ] {
            let mut badge = MetroInfoBadge::value(value);
            badge.kind = kind;
            let row = row_with_badge(tree, col, &theme, label, badge);
            if first.is_none() {
                first = Some(row);
            }
        }
    });
    first.expect("content_stack 里插入了徽标")
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-info-badge", "control-info-badge-summary");

    let d = demo.clone();
    p.example("info-badge-basic", "info-badge-example-basic", |ex| {
        let badge = basic_example(ex);
        d.borrow_mut().badge = Some(badge);
        ex.options(|o| {
            let large = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "info-badge-option-large",
            )));
            let dot = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "info-badge-option-dot",
            )));
            d.borrow_mut().large = Some(large);
            d.borrow_mut().dot = Some(dot);
        });
        ex.source(snippet(include_str!("info_badge.rs"), "info-badge-basic"));
    });

    p.example("info-badge-dot", "info-badge-example-dot", |ex| {
        let _ = dot_example(ex);
        ex.source(snippet(include_str!("info_badge.rs"), "info-badge-dot"));
    });

    p.example("info-badge-kinds", "info-badge-example-kinds", |ex| {
        let _ = kinds_example(ex);
        ex.source(snippet(include_str!("info_badge.rs"), "info-badge-kinds"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let mut state = d.borrow_mut();
        let Some(toggled) = action.downcast_ref::<CheckToggled>() else {
            return;
        };
        let Some(badge) = state.badge else { return };
        let checked = toggled.0 == CheckState::Checked;
        if Some(from) == state.large {
            state.large_on = checked;
        } else if Some(from) == state.dot {
            state.dot_on = checked;
        } else {
            return;
        }
        // 两个选项叠加：圆点优先，其次 99+，否则 8。避免「先勾 99+ 再取消圆点」回落到 8。
        let value = if state.dot_on {
            -1
        } else if state.large_on {
            120
        } else {
            8
        };
        tree.edit::<MetroInfoBadge, _>(badge, |view, ctx| {
            view.value = value;
            view.icon = None;
            ctx.invalidate_measure();
        });
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroInfoBadge;
    use kanesumi_core::Size;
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

    /// 数值选项 → 8 变 99+ 且更宽；圆点选项 → 4×4 方形。
    #[test]
    fn options_change_value_and_shape() {
        let (mut h, demo, shared) = harness();
        let (badge, large, dot) = {
            let d = demo.borrow();
            (d.badge.unwrap(), d.large.unwrap(), d.dot.unwrap())
        };
        let small = h.rect(badge).size;
        assert_eq!(
            h.tree
                .get::<MetroInfoBadge>(badge)
                .unwrap()
                .display_text()
                .as_deref(),
            Some("8")
        );

        h.click_at(h.rect(large).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            h.tree
                .get::<MetroInfoBadge>(badge)
                .unwrap()
                .display_text()
                .as_deref(),
            Some("99+"),
            "120 应显示为 99+"
        );
        assert!(
            h.rect(badge).size.width > small.width,
            "99+ 应比 8 宽：{:?} vs {small:?}",
            h.rect(badge)
        );

        h.click_at(h.rect(dot).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(h.tree.get::<MetroInfoBadge>(badge).unwrap().is_dot());
        assert_eq!(h.rect(badge).size, Size::new(4.0, 4.0), "圆点应取 4×4");
    }
}
