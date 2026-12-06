// radio_buttons.rs —— RadioButtons 页（dg-5a）。参 CONTROL_SPEC §21。
//
// 三个示例取规范里列出的主要变体：基本单选组、带分组标题、多列网格（MaxColumns）。
// 选项栏的「两列布局」直接改第一个示例的 MaxColumns，用来演示列数变化后的重排。
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, MetroCheckBox, MetroRadioButtons, RadioSelectionChanged,
};
use kanesumi_harness::element::WidgetId;

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct RadioButtonsDemo {
    /// 第一个示例的单选组（「两列布局」选项改它）。
    pub group: Option<WidgetId>,
    /// 「两列布局」选项。
    pub option: Option<WidgetId>,
    /// 第一个示例的输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<RadioButtonsDemo>>;

/// 一组互斥选项（选中项由调用方给）。
fn group(items: &[&str], selected: usize) -> MetroRadioButtons {
    let mut group = MetroRadioButtons::new(items.iter().map(|s| (*s).to_string()).collect());
    group.select(selected);
    group
}

// [example:radio-buttons-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(group(&["按名称", "按修改时间", "按大小"], 0))
}
// [/example]

// [example:radio-buttons-header]
fn header_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut group = group(&["实时同步", "每小时", "每天", "仅手动"], 1);
    group.header = "同步频率".to_string();
    ex.content(group)
}
// [/example]

// [example:radio-buttons-grid]
fn grid_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut group = group(&["PDF", "DOCX", "Markdown", "HTML", "纯文本", "EPUB"], 0);
    group.header = "导出格式".to_string();
    group.max_columns = 3;
    ex.content(group)
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-radio-buttons", "control-radio-buttons-summary");

    let d = demo.clone();
    p.example("radio-buttons-basic", "radio-buttons-example-basic", |ex| {
        let id = basic_example(ex);
        d.borrow_mut().group = Some(id);
        let output = ex.output("radio-buttons-output-selected");
        d.borrow_mut().output = Some(output);
        ex.options(|o| {
            let cb = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "radio-buttons-option-two-columns",
            )));
            d.borrow_mut().option = Some(cb);
        });
        ex.source(snippet(
            include_str!("radio_buttons.rs"),
            "radio-buttons-basic",
        ));
    });

    p.example(
        "radio-buttons-header",
        "radio-buttons-example-header",
        |ex| {
            let _ = header_example(ex);
            ex.source(snippet(
                include_str!("radio_buttons.rs"),
                "radio-buttons-header",
            ));
        },
    );

    p.example("radio-buttons-grid", "radio-buttons-example-grid", |ex| {
        let _ = grid_example(ex);
        ex.source(snippet(
            include_str!("radio_buttons.rs"),
            "radio-buttons-grid",
        ));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.option
        {
            let two_columns = toggled.0 == CheckState::Checked;
            if let Some(group) = state.group {
                tree.edit::<MetroRadioButtons, _>(group, |group, ctx| {
                    group.max_columns = if two_columns { 2 } else { 1 };
                    ctx.invalidate_measure();
                });
            }
        } else if let Some(RadioSelectionChanged(i)) =
            action.downcast_ref::<RadioSelectionChanged>()
            && Some(from) == state.group
        {
            let label = tree
                .get::<MetroRadioButtons>(from)
                .and_then(|group| group.items.get(*i).cloned())
                .unwrap_or_default();
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("item", label);
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("radio-buttons-output-selected", &args),
            );
        }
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
        let (h, shared) = test_support::build(900.0, 2400.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    #[test]
    fn two_column_option_reflows_group_and_selection_reports() {
        let (mut h, demo, shared) = harness();
        let (group, option, output) = {
            let d = demo.borrow();
            (d.group.unwrap(), d.option.unwrap(), d.output.unwrap())
        };

        assert_eq!(
            h.tree.get::<MetroRadioButtons>(group).unwrap().max_columns,
            1,
            "默认单列（§21 MaxColumns 默认 1）"
        );
        // 单列时三项各占一行：第 2 项 y 大于第 1 项。
        let rows_before = {
            let r = h.rect(group);
            let rects = h
                .tree
                .get::<MetroRadioButtons>(group)
                .unwrap()
                .layout(&h.engine, r)
                .1;
            (rects[0].origin.y, rects[1].origin.y, rects[2].origin.y)
        };
        assert!(rows_before.1 > rows_before.0);

        // 选项：两列布局 → 控件改列数，公开布局里第 2 项换到第一行。
        h.click_at(h.rect(option).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            h.tree.get::<MetroRadioButtons>(group).unwrap().max_columns,
            2
        );
        let rects_after = {
            let r = h.rect(group);
            h.tree
                .get::<MetroRadioButtons>(group)
                .unwrap()
                .layout(&h.engine, r)
                .1
        };
        assert!(
            (rects_after[1].origin.y - rects_after[0].origin.y).abs() < 0.5,
            "两列时第 2 项应与第 1 项同一行：{rects_after:?}"
        );
        assert!(
            rects_after[2].origin.y > rects_after[0].origin.y,
            "第 3 项应换到第二行：{rects_after:?}"
        );

        // 重排后第二项（按修改时间）仍可命中，输出跟着变。
        let second = {
            let r = h.rect(group);
            h.tree
                .get::<MetroRadioButtons>(group)
                .unwrap()
                .layout(&h.engine, r)
                .1[1]
                .center()
        };
        h.click_at(second);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree
                .get::<MetroRadioButtons>(group)
                .unwrap()
                .selected_index,
            Some(1)
        );
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "当前选择：按修改时间"
        );
    }
}
