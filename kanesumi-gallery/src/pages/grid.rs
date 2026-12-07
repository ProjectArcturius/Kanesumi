// grid.rs —— Grid 页（dg-8）。参 CONTROL_SPEC §33。
//
// 一个示例覆盖行列定义与跨行跨列：页头 / 页脚跨 3 列，侧栏跨 2 行，内容跨 2 列；
// 列定义里固定列、1* 与 2* 各一，行定义里固定行与 Star 行各一。
// 选项栏改单元格间距与侧栏跨度，改了立即重排。
//
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{CheckState, CheckToggled, MetroCheckBox};
use kanesumi_core::{MetroTheme, ThemeColor};
use kanesumi_harness::element::layout::{GridChild, GridLength};
use kanesumi_harness::element::widgets::{Border, Grid, Label};
use kanesumi_harness::element::{Insets, LayoutProps, Tree, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct GridDemo {
    /// 示例网格。
    pub grid: Option<WidgetId>,
    /// 跨两行的侧栏（跨度选项改它）。
    pub sidebar: Option<WidgetId>,
    /// 「单元格间距」选项。
    pub gap: Option<WidgetId>,
    /// 「侧栏跨两行」选项。
    pub span: Option<WidgetId>,
    /// 输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<GridDemo>>;

/// 网格里的一块：底色 + 内边距 8 + 一行说明。
fn pane(
    tree: &mut Tree,
    grid: WidgetId,
    theme: &MetroTheme,
    key: &str,
    background: ThemeColor,
    cell: GridChild,
) -> WidgetId {
    let border = tree.insert_with(
        grid,
        Border::new()
            .background(background)
            .padding(Insets::all(8.0)),
        LayoutProps::default().with_grid_cell(cell),
    );
    tree.insert(
        border,
        Label::new(kanesumi_i18n::tr(key))
            .style(theme.typography.body_small)
            .color(ThemeColor::OnSurface),
    );
    border
}

// [example:grid-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> (WidgetId, WidgetId) {
    let theme = *ex.theme();
    let grid = Grid::new(
        vec![
            GridLength::Fixed(40.0),
            GridLength::star(),
            GridLength::Fixed(40.0),
        ],
        vec![
            GridLength::Fixed(120.0),
            GridLength::star(),
            GridLength::Star(2.0),
        ],
    )
    .with_gap(8.0, 8.0);
    let mut sidebar = None;
    let id = ex.content_container(
        LayoutProps::default().with_height(Some(200.0)),
        grid,
        |tree, id| {
            pane(
                tree,
                id,
                &theme,
                "grid-pane-header",
                ThemeColor::SurfaceVariant,
                GridChild::at(0, 0).with_span(1, 3),
            );
            let side = pane(
                tree,
                id,
                &theme,
                "grid-pane-sidebar",
                ThemeColor::ControlFill,
                GridChild::at(1, 0).with_span(2, 1),
            );
            sidebar = Some(side);
            pane(
                tree,
                id,
                &theme,
                "grid-pane-content",
                ThemeColor::Background,
                GridChild::at(1, 1).with_span(1, 2),
            );
            pane(
                tree,
                id,
                &theme,
                "grid-pane-footer",
                ThemeColor::SurfaceVariant,
                GridChild::at(2, 0).with_span(1, 3),
            );
        },
    );
    (id, sidebar.expect("示例里插入了侧栏"))
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-grid", "control-grid-summary");

    let d = demo.clone();
    p.example("grid-basic", "grid-example-basic", |ex| {
        let (grid, sidebar) = basic_example(ex);
        d.borrow_mut().grid = Some(grid);
        d.borrow_mut().sidebar = Some(sidebar);
        let output = ex.output("grid-output");
        d.borrow_mut().output = Some(output);
        ex.options(|o| {
            let gap =
                o.add(MetroCheckBox::new(kanesumi_i18n::tr("grid-option-gap")).with_checked(true));
            let span =
                o.add(MetroCheckBox::new(kanesumi_i18n::tr("grid-option-span")).with_checked(true));
            d.borrow_mut().gap = Some(gap);
            d.borrow_mut().span = Some(span);
        });
        ex.content(
            Label::new(kanesumi_i18n::tr("grid-note"))
                .style(ex.theme().typography.body_small)
                .color(ThemeColor::OnSurfaceVariant)
                .wrap(Some(3)),
        );
        ex.source(snippet(include_str!("grid.rs"), "grid-basic"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow();
        let (Some(grid), Some(sidebar)) = (state.grid, state.sidebar) else {
            return;
        };
        let Some(toggled) = action.downcast_ref::<CheckToggled>() else {
            return;
        };
        if Some(from) == state.gap {
            let gap = if toggled.0 == CheckState::Checked {
                8.0
            } else {
                0.0
            };
            tree.edit::<Grid, _>(grid, |grid, ctx| {
                grid.grid.gap = (gap, gap);
                ctx.invalidate_measure();
            });
        } else if Some(from) == state.span {
            let rows = if toggled.0 == CheckState::Checked {
                2
            } else {
                1
            };
            tree.update_props(sidebar, |props| {
                props.grid_cell = LayoutProps::in_cell(1, 0).spanning(rows, 1).grid_cell;
            });
        } else {
            return;
        }
        let gap = tree
            .get::<Grid>(grid)
            .map(|grid| grid.grid.gap.0)
            .unwrap_or(8.0);
        let rows = tree
            .props(sidebar)
            .map(|props| props.grid_cell.row_span)
            .unwrap_or(2);
        let mut args = kanesumi_i18n::FluentArgs::new();
        args.set("gap", gap as i64);
        args.set("rows", rows as i64);
        set_output(
            tree,
            state.output,
            kanesumi_i18n::tr_args("grid-output", &args),
        );
    });
}

#[cfg(test)]
mod tests {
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

    /// 初始几何：页头吃满三列，侧栏跨两行，内容从固定列 96 + 间距 8 之后起。
    #[test]
    fn spans_and_star_columns_layout() {
        let (h, demo, _shared) = harness();
        let grid = demo.borrow().grid.unwrap();
        let sidebar = demo.borrow().sidebar.unwrap();
        let (header, content) = {
            let kids = h.tree.children(grid);
            (kids[0], kids[2])
        };
        let g = h.rect(grid);
        assert_eq!(h.rect(header).size.width, g.size.width, "页头跨 3 列");
        assert_eq!(h.rect(header).origin.x, g.origin.x);
        assert_eq!(h.rect(content).origin.x, g.origin.x + 120.0 + 8.0);
        assert_eq!(h.rect(sidebar).origin.y, g.origin.y + 40.0 + 8.0);
        assert_eq!(h.rect(sidebar).bottom(), g.bottom(), "侧栏跨到页脚行底");
    }

    /// 关掉间距：内容左移 8；关掉跨度：侧栏只剩中间一行高。
    #[test]
    fn options_change_gap_and_span() {
        let (mut h, demo, shared) = harness();
        let (grid, sidebar, gap, span) = {
            let d = demo.borrow();
            (
                d.grid.unwrap(),
                d.sidebar.unwrap(),
                d.gap.unwrap(),
                d.span.unwrap(),
            )
        };
        let content = h.tree.children(grid)[2];
        let x_with_gap = h.rect(content).origin.x;
        let tall = h.rect(sidebar).size.height;

        h.click_at(h.rect(gap).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(h.rect(content).origin.x, x_with_gap - 8.0, "间距归零");
        assert_eq!(h.tree.get::<Grid>(grid).unwrap().grid.gap, (0.0, 0.0));

        h.click_at(h.rect(span).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(
            h.rect(sidebar).size.height < tall,
            "取消跨行后侧栏变矮：{} vs {tall}",
            h.rect(sidebar).size.height
        );
        assert_eq!(h.tree.props(sidebar).unwrap().grid_cell.row_span, 1);
        assert_eq!(
            h.tree
                .get::<Label>(demo.borrow().output.unwrap())
                .unwrap()
                .text,
            kanesumi_i18n::tr_args("grid-output", &{
                let mut args = kanesumi_i18n::FluentArgs::new();
                args.set("gap", 0i64);
                args.set("rows", 1i64);
                args
            })
        );
    }
}
