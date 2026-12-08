// app_bar_separator.rs —— AppBarSeparator 页（dn-1a）。参 CONTROL_SPEC §66。
//
// 基准 `winui2_gallery.tsv` 的 AppBarSeparator 是 1 个示例，照
// `microsoft/WinUI-Gallery@820a8e9` 的 `AppBarSeparatorPage.xaml`：
// 「AppBarButtons separated by AppBarSeparators」。
// **偏离**：WinUI 页把按钮放进 `CommandBar.PrimaryCommands`；CommandBar 属 dn-1b，
// 本卡不实现，故把同样顺序的按钮 / 分隔线放进一条横向 Stack，几何等价（相邻命令 + 1 px 竖线）。
// 等 dn-1b 的 CommandBar 落地后，此例可改为真正的 CommandBar 容器。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{AppBarButtonClicked, MetroAppBarButton, MetroAppBarSeparator, Symbol};
use kanesumi_harness::element::WidgetId;
use kanesumi_harness::element::widgets::Stack;

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

#[derive(Default)]
pub struct AppBarSeparatorDemo {
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<AppBarSeparatorDemo>>;

// [example:app-bar-separator-buttons]
fn separated_buttons_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(0.0));
        tree.insert(
            row,
            MetroAppBarButton::new(
                Symbol::AttachCamera,
                kanesumi_i18n::tr("app-bar-separator-label-camera"),
            ),
        );
        tree.insert(row, MetroAppBarSeparator::new());
        tree.insert(
            row,
            MetroAppBarButton::new(
                Symbol::Like,
                kanesumi_i18n::tr("app-bar-separator-label-like"),
            ),
        );
        tree.insert(
            row,
            MetroAppBarButton::new(
                Symbol::Dislike,
                kanesumi_i18n::tr("app-bar-separator-label-dislike"),
            ),
        );
        tree.insert(row, MetroAppBarSeparator::new());
        tree.insert(
            row,
            MetroAppBarButton::new(
                Symbol::Orientation,
                kanesumi_i18n::tr("app-bar-separator-label-orientation"),
            ),
        );
    })
}
// [/example]

pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header(
        "control-app-bar-separator",
        "control-app-bar-separator-summary",
    );

    p.example(
        "app-bar-separator-buttons",
        "app-bar-separator-example-buttons",
        |ex| {
            separated_buttons_example(ex);
            let output = ex.output("app-bar-separator-output");
            demo.borrow_mut().output = Some(output);
            ex.source(snippet(
                include_str!("app_bar_separator.rs"),
                "app-bar-separator-buttons",
            ));
        },
    );

    p.on_action(move |tree, from, action| {
        if action.downcast_ref::<AppBarButtonClicked>().is_none() {
            return;
        }
        let label = tree
            .get::<MetroAppBarButton>(from)
            .map(|button| button.label.clone())
            .unwrap_or_default();
        if label.is_empty() {
            return;
        }
        let mut args = kanesumi_i18n::FluentArgs::new();
        args.set("label", label);
        set_output(
            tree,
            demo.borrow().output,
            kanesumi_i18n::tr_args("app-bar-separator-output", &args),
        );
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::{MetroAppBarSeparator, MetroExpander};
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Label;
    use kanesumi_harness::element::{Tree, Widget, WidgetId};

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(1000.0, 900.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    fn collect<W: Widget>(tree: &Tree, id: WidgetId, out: &mut Vec<WidgetId>) {
        if tree.get::<W>(id).is_some() {
            out.push(id);
        }
        for child in tree.children(id) {
            collect::<W>(tree, *child, out);
        }
    }

    #[test]
    fn page_has_one_example_with_four_buttons_and_two_separators() {
        let (h, _demo, _shared) = harness();
        let mut expanders = Vec::new();
        collect::<MetroExpander>(&h.tree, h.root(), &mut expanders);
        assert_eq!(expanders.len(), 1, "基准是 1 个示例");

        let mut buttons = Vec::new();
        collect::<MetroAppBarButton>(&h.tree, h.root(), &mut buttons);
        assert_eq!(
            buttons.len(),
            4,
            "AttachCamera / Like / Dislike / Orientation"
        );
        let mut separators = Vec::new();
        collect::<MetroAppBarSeparator>(&h.tree, h.root(), &mut separators);
        assert_eq!(separators.len(), 2);
    }

    #[test]
    fn clicking_a_command_writes_the_output() {
        let (mut h, demo, shared) = harness();
        let mut buttons = Vec::new();
        collect::<MetroAppBarButton>(&h.tree, h.root(), &mut buttons);
        let like = buttons
            .iter()
            .copied()
            .find(|id| h.tree.get::<MetroAppBarButton>(*id).unwrap().label == "赞")
            .expect("Like 按钮");
        h.click(like);
        test_support::dispatch(&mut h, &shared);
        let text = h
            .tree
            .get::<Label>(demo.borrow().output.expect("输出行"))
            .unwrap()
            .text
            .clone();
        assert_eq!(text, "已激活：赞");
    }
}
