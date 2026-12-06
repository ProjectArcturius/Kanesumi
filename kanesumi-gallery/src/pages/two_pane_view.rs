// two_pane_view.rs —— TwoPaneView 页（dg-5d）。参 CONTROL_SPEC §22。
//
// 三个示例覆盖规范的三条模式判据：窄容器 SinglePane、宽容器 Wide（LeftRight / RightLeft）、
// 高容器 Tall（TopBottom）。选项栏在对应示例上改单面板优先与宽屏方向，改了立即重排。
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, MetroCheckBox, MetroTwoPaneView, TwoPanePriority, TwoPaneWideConfig,
};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{Insets, LayoutProps, Tree, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct TwoPaneDemo {
    /// 单面板示例的容器。
    pub single: Option<WidgetId>,
    /// 宽屏示例的容器。
    pub wide: Option<WidgetId>,
    /// 「单面板优先：右侧」选项。
    pub priority: Option<WidgetId>,
    /// 「宽屏右左分栏」选项。
    pub right_left: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<TwoPaneDemo>>;

/// 面板内容：底色 + 标题 + 一句说明（纯布局容器不自绘，内容由宿主给）。
fn pane(tree: &mut Tree, view: WidgetId, title: &str, note: &str, bg: ThemeColor) {
    let border = tree.insert(
        view,
        Border::new().background(bg).padding(Insets::all(12.0)),
    );
    let column = tree.insert(border, Stack::column().with_spacing(4.0));
    tree.insert(
        column,
        Label::new(title)
            .style(kanesumi_core::MetroTypography::metro().subtitle)
            .color(ThemeColor::OnSurface),
    );
    tree.insert(column, Label::new(note).color(ThemeColor::OnSurfaceVariant));
}

/// 固定尺寸容器：示例区给 520 × 220 这类明确视口，模式判定才不受页宽影响。
fn sized(width: f32, height: f32) -> LayoutProps {
    LayoutProps::default()
        .with_width(Some(width))
        .with_height(Some(height))
}

// [example:two-pane-view-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    // 520×260 低于默认阈值 641，判为 SinglePane（§22 UpdateMode）。
    ex.content_container(
        sized(520.0, 260.0),
        MetroTwoPaneView::new(),
        |tree, view| {
            pane(
                tree,
                view,
                "邮件列表",
                "12 封未读",
                ThemeColor::SurfaceVariant,
            );
            pane(
                tree,
                view,
                "阅读窗格",
                "选中邮件后在这里阅读",
                ThemeColor::Background,
            );
        },
    )
}
// [/example]

// [example:two-pane-view-wide]
fn wide_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    // 示例区只有 520 宽：把宽屏阈值降到 300，才能在本页看到 Wide 分栏。
    let mut view = MetroTwoPaneView::new();
    view.min_wide_width = 300.0;
    ex.content_container(sized(520.0, 220.0), view, |tree, view| {
        pane(
            tree,
            view,
            "收件箱",
            "按日期分组",
            ThemeColor::SurfaceVariant,
        );
        pane(
            tree,
            view,
            "预览",
            "宽屏并排 · 左右",
            ThemeColor::Background,
        );
    })
}
// [/example]

// [example:two-pane-view-tall]
fn tall_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut view = MetroTwoPaneView::new();
    view.min_wide_width = 9999.0;
    view.min_tall_height = 200.0;
    ex.content_container(sized(300.0, 300.0), view, |tree, view| {
        pane(
            tree,
            view,
            "上方窗格",
            "高屏堆叠 · 上下",
            ThemeColor::SurfaceVariant,
        );
        pane(
            tree,
            view,
            "下方窗格",
            "窄而高的容器",
            ThemeColor::Background,
        );
    })
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-two-pane-view", "control-two-pane-view-summary");

    let d = demo.clone();
    p.example("two-pane-view-basic", "two-pane-view-example-basic", |ex| {
        let view = basic_example(ex);
        d.borrow_mut().single = Some(view);
        ex.options(|o| {
            let priority = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "two-pane-view-option-priority",
            )));
            d.borrow_mut().priority = Some(priority);
        });
        ex.source(snippet(
            include_str!("two_pane_view.rs"),
            "two-pane-view-basic",
        ));
    });

    p.example("two-pane-view-wide", "two-pane-view-example-wide", |ex| {
        let view = wide_example(ex);
        d.borrow_mut().wide = Some(view);
        ex.options(|o| {
            let right_left = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "two-pane-view-option-right-left",
            )));
            d.borrow_mut().right_left = Some(right_left);
        });
        ex.source(snippet(
            include_str!("two_pane_view.rs"),
            "two-pane-view-wide",
        ));
    });

    p.example("two-pane-view-tall", "two-pane-view-example-tall", |ex| {
        let _ = tall_example(ex);
        ex.source(snippet(
            include_str!("two_pane_view.rs"),
            "two-pane-view-tall",
        ));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow();
        let Some(toggled) = action.downcast_ref::<CheckToggled>() else {
            return;
        };
        if Some(from) == state.priority
            && let Some(id) = state.single
        {
            let checked = toggled.0 == CheckState::Checked;
            tree.edit::<MetroTwoPaneView, _>(id, |view, ctx| {
                view.pane_priority = if checked {
                    TwoPanePriority::Pane2
                } else {
                    TwoPanePriority::Pane1
                };
                ctx.invalidate_arrange();
            });
        } else if Some(from) == state.right_left
            && let Some(id) = state.wide
        {
            let checked = toggled.0 == CheckState::Checked;
            tree.edit::<MetroTwoPaneView, _>(id, |view, ctx| {
                view.wide_config = if checked {
                    TwoPaneWideConfig::RightLeft
                } else {
                    TwoPaneWideConfig::LeftRight
                };
                ctx.invalidate_arrange();
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::{MetroTwoPaneView, TwoPaneMode, TwoPaneWideConfig};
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

    /// 窄容器是 SinglePane；优先面板选项把 Pane1 换成 Pane2，实际子节点矩形随之交换。
    #[test]
    fn priority_option_switches_single_pane() {
        let (mut h, demo, shared) = harness();
        let (single, _wide, priority, _rl) = {
            let d = demo.borrow();
            (
                d.single.unwrap(),
                d.wide.unwrap(),
                d.priority.unwrap(),
                d.right_left.unwrap(),
            )
        };
        let rect = h.rect(single);
        let first_child = h.tree.children(single)[0];
        let view = h.tree.get::<MetroTwoPaneView>(single).unwrap();
        assert_eq!(view.current_mode(), TwoPaneMode::SinglePane);
        assert_eq!(
            h.rect(first_child).size.width,
            rect.size.width,
            "Pane1 占满"
        );

        h.click_at(h.rect(priority).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let view = h.tree.get::<MetroTwoPaneView>(single).unwrap();
        let (p1, p2) = view.pane_rects(h.rect(single));
        assert_eq!(p1.size.width, 0.0, "Pane1 让位");
        assert_eq!(p2.size.width, rect.size.width, "Pane2 占满");
        assert_eq!(
            h.rect(first_child).size.width,
            0.0,
            "实际子节点也排进零宽槽"
        );
    }

    /// 宽屏示例的 RightLeft 选项把两面板左右互换。
    #[test]
    fn right_left_option_swaps_wide_panes() {
        let (mut h, demo, shared) = harness();
        let (wide, right_left) = {
            let d = demo.borrow();
            (d.wide.unwrap(), d.right_left.unwrap())
        };
        let view = h.tree.get::<MetroTwoPaneView>(wide).unwrap();
        assert_eq!(view.current_mode(), TwoPaneMode::Wide);
        let (a, b) = view.pane_rects(h.rect(wide));
        assert!(a.origin.x < b.origin.x, "默认 LeftRight");
        let first_child = h.tree.children(wide)[0];
        assert_eq!(h.rect(first_child).origin.x, a.origin.x);

        h.click_at(h.rect(right_left).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let view = h.tree.get::<MetroTwoPaneView>(wide).unwrap();
        assert_eq!(view.wide_config, TwoPaneWideConfig::RightLeft);
        let (a, b) = view.pane_rects(h.rect(wide));
        assert!(a.origin.x > b.origin.x, "RightLeft：Pane1 在右");
        assert_eq!(h.rect(first_child).origin.x, a.origin.x, "实际子节点跟随");
    }
}
