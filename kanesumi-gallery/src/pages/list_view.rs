// list_view.rs —— ListView 页（dg-5b）。参 CONTROL_SPEC §7（含 de-a5「元素树 ListView / GridView」）。
//
// 三个示例取规范里的主要变体：单行文件列表、两行项（标题 + 副标题）、多选联系人。
// 选项栏的「只显示 3 项」改第一个示例的数据条数，验证 `set_count` 后虚拟化窗口随之重建；
// 「选中模式」经 `set_selection_mode` 现场切换无 / 单选 / 多选，验证 V35 的运行时入口。
// 示例保留控件默认 Entrance（V34 修复后不再需要 `with_entrance(false)`）：在线合成器
// 播放入场，离屏快照由 `snapshot::render_png` 的合成器替身等动画走完再取稳态。
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, ListItemInvoked, ListView, MetroCheckBox, MetroRadioButtons,
    RadioSelectionChanged, SelectionMode, Symbol, SymbolIcon,
};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::widgets::{Label, Stack};
use kanesumi_harness::element::{LayoutProps, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 基本示例：最近使用的文件。
const FILES: [(&str, Symbol); 6] = [
    ("季度预算.xlsx", Symbol::Document),
    ("会议纪要 11-28.docx", Symbol::Document),
    ("产品路线图.pdf", Symbol::Document),
    ("客户名单.csv", Symbol::Document),
    ("设计评审记录.md", Symbol::Document),
    ("发布检查表.txt", Symbol::Document),
];

/// 两行项：标题 + 修改时间 / 大小。
const RECENT: [(&str, &str); 5] = [
    ("项目周报 2026-11-30.md", "今天 14:26 · 12 KB"),
    ("客户反馈汇总.xlsx", "昨天 09:12 · 48 KB"),
    ("首页改版稿.fig", "11 月 25 日 · 6.2 MB"),
    ("接口说明.pdf", "11 月 21 日 · 1.8 MB"),
    ("测试报告.docx", "11 月 18 日 · 320 KB"),
];

/// 多选示例：联系人。
const CONTACTS: [(&str, &str); 4] = [
    ("陈静", "chenjing@example.com"),
    ("李明远", "limingyuan@example.com"),
    ("王雪", "wangxue@example.com"),
    ("周航", "zhouhang@example.com"),
];

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct ListViewDemo {
    /// 第一个示例的列表（选项改它）。
    pub list: Option<WidgetId>,
    /// 「只显示 3 项」选项。
    pub short: Option<WidgetId>,
    /// 「选中模式」单选组（运行时切换 `set_selection_mode`）。
    pub mode: Option<WidgetId>,
    /// 第一个示例的输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<ListViewDemo>>;

/// 单行文件列表：Symbol 图标 + 文件名。
// [example:list-view-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let list = ListView::new(FILES.len(), |b, i| {
        let (name, symbol) = FILES[i];
        let body = b.theme().typography.body;
        b.push(
            SymbolIcon::new(symbol)
                .with_size(16.0)
                .with_color(ThemeColor::Primary),
        );
        b.push(Label::new(name).style(body));
    });
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(520.0))
            .with_height(Some(240.0)),
        list,
    )
}
// [/example]

/// 两行项：行高 56，标题 + 次级说明。
// [example:list-view-two-line]
fn two_line_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let list = ListView::new(RECENT.len(), |b, i| {
        let (title, meta) = RECENT[i];
        let (body, small) = (b.theme().typography.body, b.theme().typography.body_small);
        b.push(
            SymbolIcon::new(Symbol::Document)
                .with_size(16.0)
                .with_color(ThemeColor::OnSurfaceVariant),
        );
        let col = b.push(Stack::column().with_spacing(2.0));
        b.push_into(col, Label::new(title).style(body));
        b.push_into(
            col,
            Label::new(meta)
                .style(small)
                .color(ThemeColor::OnSurfaceVariant),
        );
    })
    .with_item_height(56.0);
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(520.0))
            .with_height(Some(280.0)),
        list,
    )
}
// [/example]

/// 多选：Ctrl / Shift 点选由控件处理，模板只管一行内容。
// [example:list-view-multiple]
fn multiple_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let list = ListView::new(CONTACTS.len(), |b, i| {
        let (name, mail) = CONTACTS[i];
        let (body, small) = (b.theme().typography.body, b.theme().typography.body_small);
        b.push(
            SymbolIcon::new(Symbol::Contact)
                .with_size(16.0)
                .with_color(ThemeColor::OnSurfaceVariant),
        );
        let col = b.push(Stack::column().with_spacing(2.0));
        b.push_into(col, Label::new(name).style(body));
        b.push_into(
            col,
            Label::new(mail)
                .style(small)
                .color(ThemeColor::OnSurfaceVariant),
        );
    })
    .with_item_height(56.0)
    .with_selection_mode(SelectionMode::Multiple);
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(520.0))
            .with_height(Some(224.0)),
        list,
    )
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-list-view", "control-list-view-summary");

    let d = demo.clone();
    p.example("list-view-basic", "list-view-example-basic", |ex| {
        let list = basic_example(ex);
        d.borrow_mut().list = Some(list);
        let output = ex.output("list-view-output-opened");
        d.borrow_mut().output = Some(output);
        ex.options(|o| {
            let cb = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "list-view-option-short",
            )));
            d.borrow_mut().short = Some(cb);
            let mut modes = MetroRadioButtons::new(vec![
                kanesumi_i18n::tr("selection-mode-none"),
                kanesumi_i18n::tr("selection-mode-single"),
                kanesumi_i18n::tr("selection-mode-multiple"),
            ]);
            modes.header = kanesumi_i18n::tr("selection-mode");
            modes.select(1);
            let mode = o.add(modes);
            d.borrow_mut().mode = Some(mode);
        });
        ex.source(snippet(include_str!("list_view.rs"), "list-view-basic"));
    });

    p.example("list-view-two-line", "list-view-example-two-line", |ex| {
        let _ = two_line_example(ex);
        ex.source(snippet(include_str!("list_view.rs"), "list-view-two-line"));
    });

    p.example("list-view-multiple", "list-view-example-multiple", |ex| {
        let _ = multiple_example(ex);
        ex.source(snippet(include_str!("list_view.rs"), "list-view-multiple"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        if let Some(RadioSelectionChanged(index)) = action.downcast_ref::<RadioSelectionChanged>()
            && Some(from) == state.mode
            && let Some(list) = state.list
        {
            let mode = [
                SelectionMode::None,
                SelectionMode::Single,
                SelectionMode::Multiple,
            ][(*index).min(2)];
            tree.edit::<ListView, _>(list, |list, ctx| {
                list.set_selection_mode(mode);
                ctx.invalidate_measure();
            });
        } else if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.short
        {
            let short = toggled.0 == CheckState::Checked;
            if let Some(list) = state.list {
                tree.edit::<ListView, _>(list, |list, ctx| {
                    list.set_count(if short { 3 } else { FILES.len() });
                    ctx.invalidate_measure();
                });
            }
        } else if let Some(ListItemInvoked(index)) = action.downcast_ref::<ListItemInvoked>()
            && Some(from) == state.list
            && let Some((name, _)) = FILES.get(*index)
        {
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("name", *name);
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("list-view-output-opened", &args),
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

    /// 选项改数据条数 → 控件 `item_count` 与已实现项随之变化；点首行报出文件名。
    #[test]
    fn short_option_recounts_and_click_reports() {
        let (mut h, demo, shared) = harness();
        let (list, short, output) = {
            let d = demo.borrow();
            (d.list.unwrap(), d.short.unwrap(), d.output.unwrap())
        };
        assert_eq!(
            h.tree.get::<ListView>(list).unwrap().item_count(),
            FILES.len()
        );

        // 点第一行（行高 40，y + 20 落在行内）。
        let rect = h.rect(list);
        h.click_at(Point::new(rect.origin.x + 60.0, rect.origin.y + 20.0));
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree.get::<ListView>(list).unwrap().selected_indices(),
            &[0],
            "单击应选中首行"
        );
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "已打开：季度预算.xlsx"
        );

        // 选项：只显示 3 项。
        h.click_at(h.rect(short).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            h.tree.get::<ListView>(list).unwrap().item_count(),
            3,
            "set_count 后数据条数应变 3"
        );
        assert_eq!(
            h.tree.get::<ListView>(list).unwrap().selected_indices(),
            &[0],
            "缩短数据后原选中项仍在范围内"
        );
    }

    /// V35：选项栏的「选中模式」现场切换 —— 无 / 单选 / 多选三档即时生效。
    #[test]
    fn selection_mode_option_switches_live() {
        let (mut h, demo, shared) = harness();
        let (list, mode) = {
            let d = demo.borrow();
            (d.list.unwrap(), d.mode.unwrap())
        };
        let radio_center = |h: &TestHarness, index: usize| {
            h.tree
                .get::<MetroRadioButtons>(mode)
                .unwrap()
                .layout(&h.engine, h.rect(mode))
                .1[index]
                .center()
        };
        let rect = h.rect(list);
        let row =
            |i: usize| Point::new(rect.origin.x + 60.0, rect.origin.y + i as f32 * 40.0 + 20.0);

        // 默认单选：点首行。
        h.click_at(row(0));
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            h.tree.get::<ListView>(list).unwrap().selected_indices(),
            &[0]
        );

        // 切多选后再点第 3 行 → 两行同时选中。
        h.click_at(radio_center(&h, 2));
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            h.tree.get::<ListView>(list).unwrap().selection_mode(),
            SelectionMode::Multiple
        );
        h.click_at(row(2));
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            h.tree.get::<ListView>(list).unwrap().selected_indices(),
            &[0, 2],
            "多选下第二行加入选中"
        );

        // 切单选 → 收窄到焦点行。
        h.click_at(radio_center(&h, 1));
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            h.tree.get::<ListView>(list).unwrap().selected_indices(),
            &[2],
            "单选收窄到焦点行"
        );

        // 切无 → 清空选中。
        h.click_at(radio_center(&h, 0));
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(
            h.tree
                .get::<ListView>(list)
                .unwrap()
                .selected_indices()
                .is_empty(),
            "无选中模式应清空"
        );
    }

    /// 源码块与示例函数绑定：标记缺失时页面会显示占位提示而不是 panic。
    #[test]
    fn all_examples_have_source_markers() {
        let src = include_str!("list_view.rs");
        for id in [
            "list-view-basic",
            "list-view-two-line",
            "list-view-multiple",
        ] {
            let text = snippet(src, id);
            assert_ne!(text, crate::source::MISSING, "{id} 缺源码标记");
            assert!(text.contains("ListView::new"), "{id} 截取不完整");
        }
    }
}
