// grid_view.rs —— GridView 页（dg-5b）。参 CONTROL_SPEC §7（含 de-a5「元素树 ListView / GridView」）。
//
// 三个示例取规范里的主要变体：应用磁贴（单选取）、多选照片墙（item margin 4 + spacing 8）、
// 大磁贴（cell 160×112）。选项栏的「只显示 4 项」改第一个示例的数据条数，「选中模式」经
// `set_selection_mode` 现场切换无 / 单选 / 多选（V35）。
// 示例保留控件默认 Entrance（V34 修复后不再需要 `with_entrance(false)`）：在线合成器
// 播放入场，离屏快照由 `snapshot::render_png` 的合成器替身等动画走完再取稳态。
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, GridView, ListItemInvoked, MetroCheckBox, MetroRadioButtons,
    RadioSelectionChanged, SelectionMode, Symbol, SymbolIcon,
};
use kanesumi_core::{Size, ThemeColor};
use kanesumi_harness::element::widgets::Label;
use kanesumi_harness::element::{LayoutProps, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 基本示例：常用应用。
const APPS: [(&str, Symbol); 6] = [
    ("文件", Symbol::Folder),
    ("邮件", Symbol::Mail),
    ("日历", Symbol::Calendar),
    ("照片", Symbol::Pictures),
    ("音乐", Symbol::MusicInfo),
    ("设置", Symbol::Setting),
];

/// 多选示例：相册照片。
const PHOTOS: [(&str, Symbol); 8] = [
    ("海边日落.jpg", Symbol::Pictures),
    ("山顶云海.jpg", Symbol::Pictures),
    ("城市夜景.jpg", Symbol::Pictures),
    ("周末早餐.jpg", Symbol::Pictures),
    ("猫咪午睡.jpg", Symbol::Pictures),
    ("旧城街角.jpg", Symbol::Pictures),
    ("展览海报.jpg", Symbol::Pictures),
    ("湖边倒影.jpg", Symbol::Pictures),
];

/// 大磁贴示例：文档模板。
const TEMPLATES: [(&str, Symbol); 4] = [
    ("周报模板", Symbol::Document),
    ("会议纪要", Symbol::Document),
    ("项目计划", Symbol::Calendar),
    ("预算表", Symbol::Calculator),
];

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct GridViewDemo {
    /// 第一个示例的网格（选项改它）。
    pub grid: Option<WidgetId>,
    /// 「只显示 4 项」选项。
    pub short: Option<WidgetId>,
    /// 「选中模式」单选组（运行时切换 `set_selection_mode`）。
    pub mode: Option<WidgetId>,
    /// 第一个示例的输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<GridViewDemo>>;

/// 一格 120×88 的应用磁贴。
// [example:grid-view-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let grid = GridView::new(APPS.len(), Size::new(120.0, 88.0), |b, i| {
        let (name, symbol) = APPS[i];
        let body = b.theme().typography.body;
        b.push(
            SymbolIcon::new(symbol)
                .with_size(28.0)
                .with_color(ThemeColor::Primary),
        );
        b.push(Label::new(name).style(body));
    });
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(520.0))
            .with_height(Some(184.0)),
        grid,
    )
}
// [/example]

/// 多选照片墙：cell 112×96、spacing 8。
// [example:grid-view-multiple]
fn multiple_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let grid = GridView::new(PHOTOS.len(), Size::new(112.0, 96.0), |b, i| {
        let (name, symbol) = PHOTOS[i];
        let small = b.theme().typography.body_small;
        b.push(
            SymbolIcon::new(symbol)
                .with_size(28.0)
                .with_color(ThemeColor::OnSurfaceVariant),
        );
        b.push(Label::new(name).style(small));
    })
    .with_spacing(8.0)
    .with_selection_mode(SelectionMode::Multiple);
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(520.0))
            .with_height(Some(208.0)),
        grid,
    )
}
// [/example]

/// 大磁贴：cell 160×112，模板名 + 图标。
// [example:grid-view-large]
fn large_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let grid = GridView::new(TEMPLATES.len(), Size::new(160.0, 112.0), |b, i| {
        let (name, symbol) = TEMPLATES[i];
        let body = b.theme().typography.body;
        b.push(
            SymbolIcon::new(symbol)
                .with_size(32.0)
                .with_color(ThemeColor::Primary),
        );
        b.push(Label::new(name).style(body));
    });
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(520.0))
            .with_height(Some(232.0)),
        grid,
    )
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-grid-view", "control-grid-view-summary");

    let d = demo.clone();
    p.example("grid-view-basic", "grid-view-example-basic", |ex| {
        let grid = basic_example(ex);
        d.borrow_mut().grid = Some(grid);
        let output = ex.output("grid-view-output-opened");
        d.borrow_mut().output = Some(output);
        ex.options(|o| {
            let cb = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "grid-view-option-short",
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
        ex.source(snippet(include_str!("grid_view.rs"), "grid-view-basic"));
    });

    p.example("grid-view-multiple", "grid-view-example-multiple", |ex| {
        let _ = multiple_example(ex);
        ex.source(snippet(include_str!("grid_view.rs"), "grid-view-multiple"));
    });

    p.example("grid-view-large", "grid-view-example-large", |ex| {
        let _ = large_example(ex);
        ex.source(snippet(include_str!("grid_view.rs"), "grid-view-large"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        if let Some(RadioSelectionChanged(index)) = action.downcast_ref::<RadioSelectionChanged>()
            && Some(from) == state.mode
            && let Some(grid) = state.grid
        {
            let mode = [
                SelectionMode::None,
                SelectionMode::Single,
                SelectionMode::Multiple,
            ][(*index).min(2)];
            tree.edit::<GridView, _>(grid, |grid, ctx| {
                grid.set_selection_mode(mode);
                ctx.invalidate_measure();
            });
        } else if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.short
        {
            let short = toggled.0 == CheckState::Checked;
            if let Some(grid) = state.grid {
                tree.edit::<GridView, _>(grid, |grid, ctx| {
                    grid.set_count(if short { 4 } else { APPS.len() });
                    ctx.invalidate_measure();
                });
            }
        } else if let Some(ListItemInvoked(index)) = action.downcast_ref::<ListItemInvoked>()
            && Some(from) == state.grid
            && let Some((name, _)) = APPS.get(*index)
        {
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("name", *name);
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("grid-view-output-opened", &args),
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

    /// 选项改数据条数 → 控件 `item_count` 变化；点首个磁贴报出应用名。
    #[test]
    fn short_option_recounts_and_click_reports() {
        let (mut h, demo, shared) = harness();
        let (grid, short, output) = {
            let d = demo.borrow();
            (d.grid.unwrap(), d.short.unwrap(), d.output.unwrap())
        };
        assert_eq!(
            h.tree.get::<GridView>(grid).unwrap().item_count(),
            APPS.len()
        );

        // 第一个磁贴 120×88，中心在原点 + (60, 44)。
        let rect = h.rect(grid);
        h.click_at(Point::new(rect.origin.x + 60.0, rect.origin.y + 44.0));
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree.get::<GridView>(grid).unwrap().selected_indices(),
            &[0]
        );
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "已打开：文件");

        h.click_at(h.rect(short).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(h.tree.get::<GridView>(grid).unwrap().item_count(), 4);
    }

    /// V35：选项栏的「选中模式」现场切换 —— 多选加选、单选收窄。
    #[test]
    fn selection_mode_option_switches_live() {
        let (mut h, demo, shared) = harness();
        let (grid, mode) = {
            let d = demo.borrow();
            (d.grid.unwrap(), d.mode.unwrap())
        };
        let radio_center = |h: &TestHarness, index: usize| {
            h.tree
                .get::<MetroRadioButtons>(mode)
                .unwrap()
                .layout(&h.engine, h.rect(mode))
                .1[index]
                .center()
        };
        let rect = h.rect(grid);
        let cell = |col: usize| {
            Point::new(
                rect.origin.x + col as f32 * 124.0 + 60.0,
                rect.origin.y + 44.0,
            )
        };

        // 默认单选：点第 1 格。
        h.click_at(cell(0));
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            h.tree.get::<GridView>(grid).unwrap().selected_indices(),
            &[0]
        );

        // 切多选后点第 3 格 → 两格同时选中。
        h.click_at(radio_center(&h, 2));
        test_support::dispatch(&mut h, &shared);
        h.frame();
        h.click_at(cell(2));
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            h.tree.get::<GridView>(grid).unwrap().selected_indices(),
            &[0, 2]
        );

        // 切单选 → 收窄到焦点格。
        h.click_at(radio_center(&h, 1));
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            h.tree.get::<GridView>(grid).unwrap().selected_indices(),
            &[2]
        );
    }

    /// 源码块与示例函数绑定。
    #[test]
    fn all_examples_have_source_markers() {
        let src = include_str!("grid_view.rs");
        for id in ["grid-view-basic", "grid-view-multiple", "grid-view-large"] {
            let text = snippet(src, id);
            assert_ne!(text, crate::source::MISSING, "{id} 缺源码标记");
            assert!(text.contains("GridView::new"), "{id} 截取不完整");
        }
    }
}
