// tree_view.rs —— TreeView 页（dg-5b）。参 CONTROL_SPEC §27。
//
// 三个示例取规范里的主要变体：默认折叠的文件夹树、预展开到第二层的项目树、带选中项的个人目录。
// 选项栏的「全部展开」调用 V38 的 `expand_all` / `collapse_all`，可见行数随之变化。
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, MetroCheckBox, MetroTreeView, TreeItemInvoked, TreeViewNode,
};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::widgets::Label;
use kanesumi_harness::element::{LayoutProps, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct TreeViewDemo {
    /// 第一个示例的树（「全部展开」选项改它）。
    pub tree: Option<WidgetId>,
    /// 「全部展开」选项。
    pub expand_all: Option<WidgetId>,
    /// 第一个示例的输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<TreeViewDemo>>;

/// 有子项的文件夹节点（`expanded` 决定初始是否展开）。
fn folder(label: &str, children: Vec<TreeViewNode>, expanded: bool) -> TreeViewNode {
    let mut node = TreeViewNode::with_children(label, children);
    node.expanded = expanded;
    node
}

/// 基本示例：默认只展开「工作」，其余折叠（可见 5 行）。
// [example:tree-view-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let root = TreeViewNode::with_children(
        "",
        vec![
            folder(
                "工作",
                vec![
                    TreeViewNode::with_children(
                        "项目 Kanesumi",
                        vec![TreeViewNode::new("设计稿"), TreeViewNode::new("源码")],
                    ),
                    TreeViewNode::with_children(
                        "项目 Ether",
                        vec![TreeViewNode::new("会议纪要"), TreeViewNode::new("发布计划")],
                    ),
                ],
                true,
            ),
            folder(
                "个人",
                vec![TreeViewNode::new("照片"), TreeViewNode::new("简历")],
                false,
            ),
            folder("归档", vec![TreeViewNode::new("2025 年度总结")], false),
        ],
    );
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(520.0))
            .with_height(Some(160.0)),
        MetroTreeView::new(root),
    )
}
// [/example]

/// 项目树：预展开到第二层，选中「设计稿」。
// [example:tree-view-project]
fn project_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let root = TreeViewNode::with_children(
        "",
        vec![folder(
            "项目 Kanesumi",
            vec![
                folder(
                    "设计稿",
                    vec![TreeViewNode::new("首页.png"), TreeViewNode::new("图标.svg")],
                    true,
                ),
                TreeViewNode::with_children(
                    "源码",
                    vec![TreeViewNode::new("main.rs"), TreeViewNode::new("theme.rs")],
                ),
                TreeViewNode::new("需求.md"),
            ],
            true,
        )],
    );
    let mut tree = MetroTreeView::new(root);
    tree.selected = Some(vec![0, 0]);
    let theme = *ex.theme();
    ex.content_stack(|tree_host, col| {
        tree_host.insert_with(
            col,
            tree,
            LayoutProps::default()
                .with_width(Some(520.0))
                .with_height(Some(200.0)),
        );
        tree_host.insert(
            col,
            Label::new(kanesumi_i18n::tr("tree-view-caption-project"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
    })
}
// [/example]

/// 带选中项的个人目录。
// [example:tree-view-selected]
fn selected_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let root = TreeViewNode::with_children(
        "",
        vec![folder(
            "个人",
            vec![
                TreeViewNode::new("照片"),
                TreeViewNode::new("简历"),
                TreeViewNode::new("阅读清单"),
            ],
            true,
        )],
    );
    let mut tree = MetroTreeView::new(root);
    tree.selected = Some(vec![0, 1]);
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(520.0))
            .with_height(Some(140.0)),
        tree,
    )
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-tree-view", "control-tree-view-summary");

    let d = demo.clone();
    p.example("tree-view-basic", "tree-view-example-basic", |ex| {
        let tree = basic_example(ex);
        d.borrow_mut().tree = Some(tree);
        let output = ex.output("tree-view-output-selected");
        d.borrow_mut().output = Some(output);
        ex.options(|o| {
            let cb = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "tree-view-option-expand-all",
            )));
            d.borrow_mut().expand_all = Some(cb);
        });
        ex.source(snippet(include_str!("tree_view.rs"), "tree-view-basic"));
    });

    p.example("tree-view-project", "tree-view-example-project", |ex| {
        let _ = project_example(ex);
        ex.source(snippet(include_str!("tree_view.rs"), "tree-view-project"));
    });

    p.example("tree-view-selected", "tree-view-example-selected", |ex| {
        let _ = selected_example(ex);
        ex.source(snippet(include_str!("tree_view.rs"), "tree-view-selected"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.expand_all
            && let Some(tree_id) = state.tree
        {
            let expand = toggled.0 == CheckState::Checked;
            tree.edit::<MetroTreeView, _>(tree_id, |view, ctx| {
                if expand {
                    view.expand_all();
                } else {
                    view.collapse_all();
                }
                ctx.invalidate_measure();
                ctx.invalidate_paint();
            });
        } else if let Some(TreeItemInvoked(path)) = action.downcast_ref::<TreeItemInvoked>()
            && Some(from) == state.tree
        {
            let label = tree
                .get::<MetroTreeView>(from)
                .and_then(|view| {
                    view.compute_visible_rows()
                        .into_iter()
                        .find(|row| &row.path == path)
                        .map(|row| row.label)
                })
                .unwrap_or_default();
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("name", label);
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("tree-view-output-selected", &args),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_core::Point;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Label;

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(900.0, 2600.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    /// 选项把全部节点展开 → 可见行数增加；点行选中并输出标签。
    #[test]
    fn expand_all_option_changes_visible_rows_and_click_reports() {
        let (mut h, demo, shared) = harness();
        let (tree, option, output) = {
            let d = demo.borrow();
            (d.tree.unwrap(), d.expand_all.unwrap(), d.output.unwrap())
        };
        assert_eq!(
            h.tree
                .get::<MetroTreeView>(tree)
                .unwrap()
                .compute_visible_rows()
                .len(),
            5,
            "默认只展开「工作」：工作 + 两个项目 + 个人 + 归档"
        );

        // 点第 3 行（项目 Ether）→ 选中 + 输出。
        let rect = h.rect(tree);
        h.click_at(Point::new(
            rect.origin.x + 80.0,
            rect.origin.y + 2.0 * 28.0 + 14.0,
        ));
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree.get::<MetroTreeView>(tree).unwrap().selected,
            Some(vec![0, 1])
        );
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "已选择：项目 Ether"
        );

        // 选项：全部展开 → 12 个节点全部可见。
        h.click_at(h.rect(option).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            h.tree
                .get::<MetroTreeView>(tree)
                .unwrap()
                .compute_visible_rows()
                .len(),
            12,
            "全部展开后所有节点可见"
        );

        // 再点一次：全部收起 → 只剩三个顶级文件夹。
        h.click_at(h.rect(option).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            h.tree
                .get::<MetroTreeView>(tree)
                .unwrap()
                .compute_visible_rows()
                .len(),
            3,
            "全部收起后只剩顶级行"
        );
    }

    /// 源码块与示例函数绑定。
    #[test]
    fn all_examples_have_source_markers() {
        let src = include_str!("tree_view.rs");
        for id in ["tree-view-basic", "tree-view-project", "tree-view-selected"] {
            let text = snippet(src, id);
            assert_ne!(text, crate::source::MISSING, "{id} 缺源码标记");
            assert!(text.contains("MetroTreeView::new"), "{id} 截取不完整");
        }
    }
}
