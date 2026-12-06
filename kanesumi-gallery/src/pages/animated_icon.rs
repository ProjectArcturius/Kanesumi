// animated_icon.rs —— AnimatedIcon 页（dg-5d）。参 CONTROL_SPEC §31。
//
// 三个示例取规范里的主要变体：状态切换（Down → Up 的 0.1s 插值）、四个静态方向、
// 三档尺寸。选项栏改状态与方向对，改了立即生效。示例代码用 `// [example:<id>]` 标记，
// 页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, IconDirection, MetroAnimatedIcon, MetroCheckBox,
};
use kanesumi_harness::element::widgets::{Label, Stack};
use kanesumi_harness::element::{LayoutProps, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct AnimatedIconDemo {
    /// 第一个示例的图标（两个选项都改它）。
    pub icon: Option<WidgetId>,
    /// 「状态：开」选项。
    pub state: Option<WidgetId>,
    /// 「方向对：左 ↔ 右」选项。
    pub horizontal: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<AnimatedIconDemo>>;

/// 图标构造（`MetroAnimatedIcon` 是 `#[non_exhaustive]`，跨 crate 不能用结构体字面量）。
fn icon(off: IconDirection, on: IconDirection) -> MetroAnimatedIcon {
    let mut icon = MetroAnimatedIcon::new();
    icon.dir_off = off;
    icon.dir_on = on;
    icon
}

// [example:animated-icon-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    // 默认方向对 Down → Up；点选项或宿主调 `set_state` 触发 0.1s 插值。
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(32.0))
            .with_height(Some(32.0)),
        icon(IconDirection::Down, IconDirection::Up),
    )
}
// [/example]

// [example:animated-icon-directions]
fn directions_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(24.0));
        for (dir, name) in [
            (IconDirection::Down, "向下"),
            (IconDirection::Up, "向上"),
            (IconDirection::Left, "向左"),
            (IconDirection::Right, "向右"),
        ] {
            let cell = tree.insert(row, Stack::column().with_spacing(4.0));
            tree.insert_with(
                cell,
                icon(dir, dir),
                LayoutProps::default()
                    .with_width(Some(24.0))
                    .with_height(Some(24.0)),
            );
            tree.insert(
                cell,
                Label::new(name).color(kanesumi_core::ThemeColor::OnSurfaceVariant),
            );
        }
    })
}
// [/example]

// [example:animated-icon-sizes]
fn sizes_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(16.0));
        for side in [16.0, 24.0, 32.0] {
            tree.insert_with(
                row,
                icon(IconDirection::Down, IconDirection::Up),
                LayoutProps::default()
                    .with_width(Some(side))
                    .with_height(Some(side)),
            );
        }
    })
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-animated-icon", "control-animated-icon-summary");

    let d = demo.clone();
    p.example("animated-icon-basic", "animated-icon-example-basic", |ex| {
        let icon = basic_example(ex);
        d.borrow_mut().icon = Some(icon);
        ex.options(|o| {
            let state = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "animated-icon-option-state",
            )));
            let horizontal = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "animated-icon-option-horizontal",
            )));
            d.borrow_mut().state = Some(state);
            d.borrow_mut().horizontal = Some(horizontal);
        });
        ex.source(snippet(
            include_str!("animated_icon.rs"),
            "animated-icon-basic",
        ));
    });

    p.example(
        "animated-icon-directions",
        "animated-icon-example-directions",
        |ex| {
            let _ = directions_example(ex);
            ex.source(snippet(
                include_str!("animated_icon.rs"),
                "animated-icon-directions",
            ));
        },
    );

    p.example("animated-icon-sizes", "animated-icon-example-sizes", |ex| {
        let _ = sizes_example(ex);
        ex.source(snippet(
            include_str!("animated_icon.rs"),
            "animated-icon-sizes",
        ));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow();
        let Some(toggled) = action.downcast_ref::<CheckToggled>() else {
            return;
        };
        let Some(id) = state.icon else { return };
        if Some(from) == state.state {
            let on = toggled.0 == CheckState::Checked;
            tree.edit::<MetroAnimatedIcon, _>(id, |view, ctx| {
                view.set_state(on);
                ctx.invalidate_paint();
            });
        } else if Some(from) == state.horizontal {
            let checked = toggled.0 == CheckState::Checked;
            tree.edit::<MetroAnimatedIcon, _>(id, |view, ctx| {
                (view.dir_off, view.dir_on) = if checked {
                    (IconDirection::Left, IconDirection::Right)
                } else {
                    (IconDirection::Down, IconDirection::Up)
                };
                ctx.invalidate_paint();
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::{IconDirection, MetroAnimatedIcon};
    use kanesumi_harness::element::testing::TestHarness;

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(900.0, 1200.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    /// 「状态：开」触发 0.1s 插值，稳态后进度为 1；再关回落到 0。
    #[test]
    fn state_option_animates_and_settles() {
        let (mut h, demo, shared) = harness();
        let (id, state, _) = {
            let d = demo.borrow();
            (d.icon.unwrap(), d.state.unwrap(), d.horizontal.unwrap())
        };
        assert!(!h.tree.get::<MetroAnimatedIcon>(id).unwrap().state_on);

        h.click_at(h.rect(state).center());
        test_support::dispatch(&mut h, &shared);
        let view = h.tree.get::<MetroAnimatedIcon>(id).unwrap();
        assert!(view.state_on);
        assert!(view.is_animating(), "换状态后动画在跑");
        h.settle();
        assert_eq!(h.tree.get::<MetroAnimatedIcon>(id).unwrap().progress(), 1.0);

        h.click_at(h.rect(state).center());
        test_support::dispatch(&mut h, &shared);
        h.settle();
        let view = h.tree.get::<MetroAnimatedIcon>(id).unwrap();
        assert!(!view.state_on);
        assert_eq!(view.progress(), 1.0);
    }

    /// 方向对选项把 Down/Up 换成 Left/Right（正交对，§31）。
    #[test]
    fn horizontal_option_swaps_direction_pair() {
        let (mut h, demo, shared) = harness();
        let (id, _, horizontal) = {
            let d = demo.borrow();
            (d.icon.unwrap(), d.state.unwrap(), d.horizontal.unwrap())
        };
        h.click_at(h.rect(horizontal).center());
        test_support::dispatch(&mut h, &shared);
        let view = h.tree.get::<MetroAnimatedIcon>(id).unwrap();
        assert_eq!(view.dir_off, IconDirection::Left);
        assert_eq!(view.dir_on, IconDirection::Right);

        h.click_at(h.rect(horizontal).center());
        test_support::dispatch(&mut h, &shared);
        let view = h.tree.get::<MetroAnimatedIcon>(id).unwrap();
        assert_eq!(view.dir_off, IconDirection::Down);
        assert_eq!(view.dir_on, IconDirection::Up);
    }
}
