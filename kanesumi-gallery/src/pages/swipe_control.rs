// swipe_control.rs —— SwipeControl 页（dg-5d）。参 CONTROL_SPEC §32。
//
// 三个示例取规范里的主要变体：左侧操作项（收藏 / 删除）、右侧操作项（更多 / 未读）、
// Execute 模式（拖出即触发）。控件只画操作项、内容由宿主给（§32 结构图），故每例用
// Grid 在同一格叠一行文件内容 + 滑动面；选项栏切 Reveal / Execute，改了立即生效。
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, MetroCheckBox, MetroSwipeControl, SwipeInvoked, SwipeItem,
    SwipeItemAction, SwipeMode,
};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::layout::GridLength;
use kanesumi_harness::element::widgets::{Border, Grid, Label, Stack};
use kanesumi_harness::element::{Insets, LayoutProps, Tree, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct SwipeDemo {
    /// 第一个示例的滑动面。
    pub swipe: Option<WidgetId>,
    /// 「Execute 模式」选项。
    pub execute: Option<WidgetId>,
    /// 第一个示例的输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<SwipeDemo>>;

/// 内容行：Grid 同一格里放背景行（宿主内容）与滑动面（§32：内容由宿主画）。
fn row(
    tree: &mut Tree,
    parent: WidgetId,
    title: &str,
    meta: &str,
    swipe: MetroSwipeControl,
) -> WidgetId {
    let grid = tree.insert_with(
        parent,
        Grid::new(vec![GridLength::auto()], vec![GridLength::star()]),
        LayoutProps::default()
            .with_width(Some(520.0))
            .with_height(Some(48.0)),
    );
    let background = tree.insert(
        grid,
        Border::new()
            .background(ThemeColor::SurfaceVariant)
            .padding(Insets::new(16.0, 0.0, 16.0, 0.0)),
    );
    let line = tree.insert(background, Stack::row().with_spacing(12.0));
    tree.insert(
        line,
        Label::new(title)
            .style(kanesumi_core::MetroTypography::metro().body)
            .color(ThemeColor::OnSurface),
    );
    tree.insert(line, Label::new(meta).color(ThemeColor::OnSurfaceVariant));
    // 后插入 = 覆盖在上层（Grid 同格），命中倒序也先到滑动面。
    tree.insert(grid, swipe)
}

fn left_items() -> Vec<SwipeItem> {
    vec![
        SwipeItem::with_action("收藏", SwipeItemAction::Accent),
        SwipeItem::with_action("删除", SwipeItemAction::Danger),
    ]
}

// [example:swipe-control-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut swipe = MetroSwipeControl::new();
    swipe.left_items = left_items();
    swipe.right_items = vec![SwipeItem::new("更多")];
    let mut id = None;
    ex.content_stack(|tree, col| {
        id = Some(row(tree, col, "季度报告.pdf", "2.4 MB · 昨天", swipe));
    });
    id.expect("滑动行")
}
// [/example]

// [example:swipe-control-right]
fn right_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut swipe = MetroSwipeControl::new();
    swipe.right_items = vec![
        SwipeItem::new("更多"),
        SwipeItem::with_action("未读", SwipeItemAction::Accent),
    ];
    let mut id = None;
    ex.content_stack(|tree, col| {
        id = Some(row(
            tree,
            col,
            "设计稿评审记录.docx",
            "共 8 页 · 周一",
            swipe,
        ));
    });
    id.expect("滑动行")
}
// [/example]

// [example:swipe-control-execute]
fn execute_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut swipe = MetroSwipeControl::new();
    swipe.left_items = left_items();
    swipe.mode = SwipeMode::Execute;
    let mut id = None;
    ex.content_stack(|tree, col| {
        id = Some(row(tree, col, "旅行照片.zip", "128 张 · 3.1 GB", swipe));
    });
    id.expect("滑动行")
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-swipe-control", "control-swipe-control-summary");

    let d = demo.clone();
    p.example("swipe-control-basic", "swipe-control-example-basic", |ex| {
        let swipe = basic_example(ex);
        d.borrow_mut().swipe = Some(swipe);
        d.borrow_mut().output = Some(ex.output("swipe-control-output-invoked"));
        ex.options(|o| {
            let execute = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "swipe-control-option-execute",
            )));
            d.borrow_mut().execute = Some(execute);
        });
        ex.source(snippet(
            include_str!("swipe_control.rs"),
            "swipe-control-basic",
        ));
    });

    p.example("swipe-control-right", "swipe-control-example-right", |ex| {
        let _ = right_example(ex);
        ex.source(snippet(
            include_str!("swipe_control.rs"),
            "swipe-control-right",
        ));
    });

    p.example(
        "swipe-control-execute",
        "swipe-control-example-execute",
        |ex| {
            let _ = execute_example(ex);
            ex.source(snippet(
                include_str!("swipe_control.rs"),
                "swipe-control-execute",
            ));
        },
    );

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow();
        if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.execute
            && let Some(id) = state.swipe
        {
            let execute = toggled.0 == CheckState::Checked;
            tree.edit::<MetroSwipeControl, _>(id, |view, ctx| {
                view.mode = if execute {
                    SwipeMode::Execute
                } else {
                    SwipeMode::Reveal
                };
                ctx.invalidate_paint();
            });
        } else if let Some(invoked) = action.downcast_ref::<SwipeInvoked>()
            && Some(from) == state.swipe
        {
            let label = if invoked.left {
                tree.get::<MetroSwipeControl>(from)
                    .and_then(|view| view.left_items.get(invoked.index))
                    .map(|item| item.label.clone())
            } else {
                tree.get::<MetroSwipeControl>(from)
                    .and_then(|view| view.right_items.get(invoked.index))
                    .map(|item| item.label.clone())
            };
            if let Some(label) = label {
                let mut args = kanesumi_i18n::FluentArgs::new();
                args.set("name", label);
                set_output(
                    tree,
                    state.output,
                    kanesumi_i18n::tr_args("swipe-control-output-invoked", &args),
                );
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::{MetroSwipeControl, SwipeMode};
    use kanesumi_harness::element::PointerButton;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Label;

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

    /// 向右拖过阈值 → 吸合露出两个左侧项；点第一项 → 发动作并写输出。
    #[test]
    fn reveal_left_then_tap_reports_item() {
        let (mut h, demo, shared) = harness();
        let (swipe, _execute, output) = {
            let d = demo.borrow();
            (d.swipe.unwrap(), d.execute.unwrap(), d.output.unwrap())
        };
        let rect = h.rect(swipe);
        let start = kanesumi_core::Point::new(rect.origin.x + 40.0, rect.center().y);
        h.press_at(start, PointerButton::Left);
        h.move_to(kanesumi_core::Point::new(start.x + 200.0, start.y));
        h.release_at(
            kanesumi_core::Point::new(start.x + 200.0, start.y),
            PointerButton::Left,
        );
        h.frame();
        let view = h.tree.get::<MetroSwipeControl>(swipe).unwrap();
        assert_eq!(view.offset, 128.0, "越过阈值吸合到左项区全宽");
        assert!(h.take::<SwipeInvoked>().is_empty(), "展开不等于触发");

        h.click_at(kanesumi_core::Point::new(
            rect.origin.x + 32.0,
            rect.center().y,
        ));
        test_support::dispatch(&mut h, &shared);
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "已执行：收藏");
        assert_eq!(h.tree.get::<MetroSwipeControl>(swipe).unwrap().offset, 0.0);
    }

    /// Execute 选项切换模式；拖出即触发首项并复位，输出写明项名。
    #[test]
    fn execute_option_triggers_on_drag() {
        let (mut h, demo, shared) = harness();
        let (swipe, execute, output) = {
            let d = demo.borrow();
            (d.swipe.unwrap(), d.execute.unwrap(), d.output.unwrap())
        };
        h.click_at(h.rect(execute).center());
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree.get::<MetroSwipeControl>(swipe).unwrap().mode,
            SwipeMode::Execute
        );

        let rect = h.rect(swipe);
        let start = kanesumi_core::Point::new(rect.origin.x + 40.0, rect.center().y);
        h.press_at(start, PointerButton::Left);
        h.move_to(kanesumi_core::Point::new(start.x + 200.0, start.y));
        h.release_at(
            kanesumi_core::Point::new(start.x + 200.0, start.y),
            PointerButton::Left,
        );
        test_support::dispatch(&mut h, &shared);
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "已执行：收藏");
        assert_eq!(h.tree.get::<MetroSwipeControl>(swipe).unwrap().offset, 0.0);
    }
}
