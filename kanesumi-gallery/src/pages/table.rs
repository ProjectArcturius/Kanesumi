// table.rs —— 表格行页（dg-5d）。参 CONTROL_SPEC §51。
//
// 三个示例取规范里的主要变体：基本列定义与行状态、展开行（三角 + 缩进子项）、排序表头。
// 选项栏改选中 / 禁用 / 排序，改了立即生效。示例代码用 `// [example:<id>]` 标记，
// 页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_canvas::icon::{self, Icon};
use kanesumi_controls::{
    CheckState, CheckToggled, Column, ColumnAlign, ColumnSet, ColumnWidth, MetroCheckBox,
    MetroTableHeader, MetroTableRow, SortRequested, TableRowActivated, TableRowClicked,
    TableRowToggled,
};
use kanesumi_harness::element::widgets::Stack;
use kanesumi_harness::element::{Tree, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, hide_output, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct TableDemo {
    /// 基本示例的行（索引与 `names` 对应）。
    pub rows: Vec<WidgetId>,
    pub names: Vec<String>,
    /// 基本示例输出。
    pub output: Option<WidgetId>,
    /// 展开示例的目录行与两个子项。
    pub folder: Option<WidgetId>,
    pub children: Vec<WidgetId>,
    /// 「选中『设计稿.fig』」选项。
    pub selected: Option<WidgetId>,
    /// 「禁用『季度报告.pdf』」选项。
    pub disabled: Option<WidgetId>,
    /// 「按大小降序」选项。
    pub sort: Option<WidgetId>,
    /// 排序示例的表头。
    pub header: Option<WidgetId>,
    /// 排序示例输出。
    pub sort_output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<TableDemo>>;

/// 列定义：名称吃余量，时间 / 大小定宽（§51 `ColumnSet` 行与表头共享一份）。
fn columns() -> ColumnSet {
    ColumnSet::new([
        Column::new("名称", ColumnWidth::Star),
        Column::new("修改时间", ColumnWidth::Px(150.0)),
        Column::new("大小", ColumnWidth::Px(80.0)).align(ColumnAlign::End),
    ])
}

/// 行首图标（表头 API 收位图，不收 `Symbol`；用 Gallery 自带 SVG，不是灰块占位）。
fn glyph(name: &str) -> Option<Icon> {
    icon::rasterize_svg(
        concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icons/").to_owned() + name + ".svg",
        16,
    )
}

fn row(
    tree: &mut Tree,
    parent: WidgetId,
    index: usize,
    columns: &ColumnSet,
    cells: [&str; 3],
    icon: Option<&str>,
) -> WidgetId {
    let mut view = MetroTableRow::new(index, columns.clone(), cells);
    if let Some(glyph) = icon.and_then(glyph) {
        view = view.with_icon(glyph);
    }
    tree.insert(parent, view)
}

/// 表体：间距 0 的纵向栈（行与行紧贴，8px 间距会把表格拆散）。
fn body(tree: &mut Tree, parent: WidgetId) -> WidgetId {
    tree.insert(parent, Stack::column().with_spacing(0.0))
}

// [example:table-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> (Vec<WidgetId>, Vec<String>) {
    let columns = columns();
    let mut rows = Vec::new();
    let mut names = Vec::new();
    ex.content_stack(|tree, col| {
        let table = body(tree, col);
        tree.insert(table, MetroTableHeader::new(columns.clone()));
        for (i, (name, time, size, icon)) in [
            ("设计稿.fig", "2026-12-04 09:20", "2.4 MB", "file"),
            ("季度报告.pdf", "2026-12-03 18:05", "1.2 MB", "file"),
            ("会议记录.md", "2026-12-02 14:40", "12 KB", "file"),
            ("合同.pdf", "2026-11-28 11:10", "860 KB", "file"),
        ]
        .into_iter()
        .enumerate()
        {
            let id = row(tree, table, i, &columns, [name, time, size], Some(icon));
            rows.push(id);
            names.push(name.to_string());
        }
        // 选项「选中『设计稿.fig』」默认勾选，行状态与之一致。
        if let Some(id) = rows.get(1).copied() {
            tree.edit::<MetroTableRow, _>(id, |row, ctx| {
                row.set_selected(true);
                ctx.invalidate_paint();
            });
        }
    });
    (rows, names)
}
// [/example]

// [example:table-tree]
fn tree_example(ex: &mut ExampleBuilder<'_>) -> (WidgetId, Vec<WidgetId>) {
    let columns = columns();
    let mut folder = None;
    let mut children = Vec::new();
    ex.content_stack(|tree, col| {
        let table = body(tree, col);
        tree.insert(table, MetroTableHeader::new(columns.clone()));
        let mut head = MetroTableRow::new(0, columns.clone(), ["文档", "2026-12-04 09:20", "—"])
            .with_expandable(true);
        if let Some(glyph) = glyph("folder") {
            head = head.with_icon(glyph);
        }
        folder = Some(tree.insert(table, head));
        for (i, (name, time, size)) in [
            ("合同.pdf", "2026-12-04 09:20", "860 KB"),
            ("预算表.xlsx", "2026-11-30 16:00", "44 KB"),
        ]
        .into_iter()
        .enumerate()
        {
            let mut child =
                MetroTableRow::new(i + 1, columns.clone(), [name, time, size]).with_indent(1);
            if let Some(glyph) = glyph("file") {
                child = child.with_icon(glyph);
            }
            children.push(tree.insert(table, child));
        }
    });
    (folder.expect("目录行"), children)
}
// [/example]

// [example:table-sort]
fn sort_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let columns = columns();
    let mut header = None;
    ex.content_stack(|tree, col| {
        let table = body(tree, col);
        header = Some(tree.insert(
            table,
            MetroTableHeader::new(columns.clone()).with_sort(0, true),
        ));
        for (i, (name, time, size)) in [
            ("设计稿.fig", "2026-12-04 09:20", "2.4 MB"),
            ("季度报告.pdf", "2026-12-03 18:05", "1.2 MB"),
            ("会议记录.md", "2026-12-02 14:40", "12 KB"),
        ]
        .into_iter()
        .enumerate()
        {
            row(tree, table, i, &columns, [name, time, size], Some("file"));
        }
    });
    header.expect("表头")
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-table", "control-table-summary");

    let d = demo.clone();
    p.example("table-basic", "table-example-basic", |ex| {
        let (rows, names) = basic_example(ex);
        {
            let mut state = d.borrow_mut();
            state.rows = rows;
            state.names = names;
            state.output = Some(ex.output("table-output-selected"));
        }
        ex.options(|o| {
            let selected = o.add(
                MetroCheckBox::new(kanesumi_i18n::tr("table-option-selected")).with_checked(true),
            );
            let disabled = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "table-option-disabled",
            )));
            let mut state = d.borrow_mut();
            state.selected = Some(selected);
            state.disabled = Some(disabled);
        });
        ex.source(snippet(include_str!("table.rs"), "table-basic"));
    });

    p.example("table-tree", "table-example-tree", |ex| {
        let (folder, children) = tree_example(ex);
        {
            let mut state = d.borrow_mut();
            state.folder = Some(folder);
            state.children = children;
        }
        ex.source(snippet(include_str!("table.rs"), "table-tree"));
    });

    p.example("table-sort", "table-example-sort", |ex| {
        let header = sort_example(ex);
        {
            let mut state = d.borrow_mut();
            state.header = Some(header);
            state.sort_output = Some(ex.output("table-output-sorted"));
        }
        ex.options(|o| {
            let sort = o.add(MetroCheckBox::new(kanesumi_i18n::tr("table-option-sort")));
            d.borrow_mut().sort = Some(sort);
        });
        ex.source(snippet(include_str!("table.rs"), "table-sort"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow();
        if let Some(toggled) = action.downcast_ref::<CheckToggled>() {
            let checked = toggled.0 == CheckState::Checked;
            if Some(from) == state.selected {
                if let Some(id) = state.rows.get(1).copied() {
                    tree.edit::<MetroTableRow, _>(id, |row, ctx| {
                        row.set_selected(checked);
                        ctx.invalidate_paint();
                    });
                    if checked {
                        set_output(
                            tree,
                            state.output,
                            kanesumi_i18n::tr_args(
                                "table-output-selected",
                                &args(&[
                                    ("name", state.names[1].clone()),
                                    ("row", "2".into()),
                                    ("col", "1".into()),
                                ]),
                            ),
                        );
                    } else {
                        hide_output(tree, state.output);
                    }
                }
            } else if Some(from) == state.disabled {
                if let Some(id) = state.rows.get(2).copied() {
                    tree.set_enabled(id, !checked);
                }
            } else if Some(from) == state.sort
                && let Some(id) = state.header
            {
                let (column, ascending) = if checked { (2, false) } else { (0, true) };
                tree.edit::<MetroTableHeader, _>(id, |header, ctx| {
                    header.set_sort(column, ascending);
                    ctx.invalidate_paint();
                });
                set_output(
                    tree,
                    state.sort_output,
                    kanesumi_i18n::tr_args(
                        "table-output-sorted",
                        &args(&[
                            ("name", "大小".into()),
                            (
                                "dir",
                                if ascending {
                                    "升序".into()
                                } else {
                                    "降序".into()
                                },
                            ),
                        ]),
                    ),
                );
            }
        } else if let Some(clicked) = action.downcast_ref::<TableRowClicked>() {
            if state.rows.contains(&from) {
                let name = state.names.get(clicked.index).cloned().unwrap_or_default();
                set_output(
                    tree,
                    state.output,
                    kanesumi_i18n::tr_args(
                        "table-output-selected",
                        &args(&[
                            ("name", name),
                            ("row", (clicked.index + 1).to_string()),
                            ("col", (clicked.column + 1).to_string()),
                        ]),
                    ),
                );
            }
        } else if let Some(TableRowActivated(index)) = action.downcast_ref::<TableRowActivated>() {
            if state.rows.contains(&from) {
                let name = state.names.get(*index).cloned().unwrap_or_default();
                set_output(
                    tree,
                    state.output,
                    kanesumi_i18n::tr_args("table-output-opened", &args(&[("name", name)])),
                );
            }
        } else if let Some(TableRowToggled(_)) = action.downcast_ref::<TableRowToggled>() {
            if Some(from) == state.folder {
                let expanded = !state
                    .children
                    .first()
                    .and_then(|id| tree.props(*id))
                    .map(|p| p.visible)
                    .unwrap_or(true);
                tree.edit::<MetroTableRow, _>(from, |row, ctx| {
                    row.set_expanded(expanded);
                    ctx.invalidate_paint();
                });
                for child in state.children.clone() {
                    tree.update_props(child, |p| p.visible = expanded);
                }
            }
        } else if let Some(sort) = action.downcast_ref::<SortRequested>()
            && Some(from) == state.header
        {
            let (column, ascending) = (sort.column, sort.ascending);
            tree.edit::<MetroTableHeader, _>(from, |header, ctx| {
                header.set_sort(column, ascending);
                ctx.invalidate_paint();
            });
            let name = ["名称", "修改时间", "大小"]
                .get(column)
                .copied()
                .unwrap_or("名称");
            set_output(
                tree,
                state.sort_output,
                kanesumi_i18n::tr_args(
                    "table-output-sorted",
                    &args(&[
                        ("name", name.into()),
                        (
                            "dir",
                            if ascending {
                                "升序".into()
                            } else {
                                "降序".into()
                            },
                        ),
                    ]),
                ),
            );
        }
    });
}

/// Fluent 参数打包（页面里多处用两条参数）。
fn args(pairs: &[(&'static str, String)]) -> kanesumi_i18n::FluentArgs<'static> {
    let mut args = kanesumi_i18n::FluentArgs::new();
    for (k, v) in pairs {
        args.set(*k, v.clone());
    }
    args
}

#[cfg(test)]
mod tests {
    use kanesumi_canvas::SceneCommand;
    use kanesumi_core::{Color, MetroTheme, ThemeColor};
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Label;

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

    fn has_fill(h: &TestHarness, color: Color) -> bool {
        h.last.scene.commands.iter().any(
            |command| matches!(command, SceneCommand::FillRect { color: c, .. } if *c == color),
        )
    }

    /// 选中选项改行状态：默认选中（场景有 SelectionTint 底），取消后消失，再勾选回来。
    #[test]
    fn selection_option_changes_row_scene() {
        let (mut h, demo, shared) = harness();
        let selected = demo.borrow().selected.unwrap();
        let tint = ThemeColor::SelectionTint.resolve(&MetroTheme::ether_dark());
        assert!(has_fill(&h, tint), "默认选中行应画选中底");

        h.click_at(h.rect(selected).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(!has_fill(&h, tint), "取消勾选后不再画选中底");

        h.click_at(h.rect(selected).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(has_fill(&h, tint), "重新勾选后恢复选中底");
    }

    /// 禁用选项：被禁用的行点击不再投动作，输出保持空。
    #[test]
    fn disabled_option_blocks_row_click() {
        let (mut h, demo, shared) = harness();
        let (disabled, rows, output) = {
            let d = demo.borrow();
            (d.disabled.unwrap(), d.rows.clone(), d.output.unwrap())
        };
        h.click_at(h.rect(disabled).center());
        test_support::dispatch(&mut h, &shared);

        h.click_at(h.rect(rows[2]).center());
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "",
            "禁用行不发动作"
        );
    }

    /// 排序表头：点「大小」列头 → SortRequested(column=2) 写输出并切箭头。
    #[test]
    fn clicking_header_reports_sort() {
        let (mut h, demo, shared) = harness();
        let header = demo.borrow().header.unwrap();
        // 末列「大小」宽 80、右内缩 12：右缘内 40px 处必落在该列。
        let rect = h.rect(header);
        h.click_at(kanesumi_core::Point::new(
            rect.right() - 40.0,
            rect.center().y,
        ));
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree
                .get::<Label>(demo.borrow().sort_output.unwrap())
                .unwrap()
                .text,
            "已按「大小」升序排序"
        );
    }

    /// 展开三角：点目录行三角 → 子项隐藏；再点 → 恢复。
    #[test]
    fn folder_triangle_toggles_children() {
        let (mut h, demo, shared) = harness();
        let (folder, children) = {
            let d = demo.borrow();
            (d.folder.unwrap(), d.children.clone())
        };
        let rect = h.rect(folder);
        let tri = kanesumi_core::Point::new(rect.origin.x + 18.0, rect.center().y);
        h.click_at(tri);
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(
            children.iter().all(|c| !h.tree.props(*c).unwrap().visible),
            "展开三角收起后子项隐藏"
        );

        let rect = h.rect(folder);
        h.click_at(kanesumi_core::Point::new(
            rect.origin.x + 18.0,
            rect.center().y,
        ));
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(
            children.iter().all(|c| h.tree.props(*c).unwrap().visible),
            "再点展开后子项恢复"
        );
    }
}
