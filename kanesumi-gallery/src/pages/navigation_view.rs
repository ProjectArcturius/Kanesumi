// navigation_view.rs —— NavigationView 页（dg-5b）。参 CONTROL_SPEC §28。
//
// 三个示例取规范里的主要变体：页内 560×360 小号实例（Left / LeftCompact / Top 三档切换）、
// 两级子项（展开父项）、返回键 + 页脚项。选项栏的单选组直接改 `mode` 并收起 / 展开 pane。
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    MetroNavigationView, MetroRadioButtons, NavigationBackRequested, NavigationItemInvoked,
    NavigationPaneMode, NavigationSettingsInvoked, NavigationViewItem, RadioSelectionChanged,
    Symbol,
};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::widgets::Label;
use kanesumi_harness::element::{LayoutProps, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 基本示例的导航项（索引与 `NavigationItemInvoked` 一致）。
const NAV_ITEMS: [(&str, Symbol); 4] = [
    ("首页", Symbol::Home),
    ("库", Symbol::Library),
    ("收藏", Symbol::Favorite),
    ("账户", Symbol::Account),
];

/// 小号实例尺寸（页内嵌，不铺满窗口）。
const NAV_W: f32 = 560.0;
const NAV_H: f32 = 360.0;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct NavigationViewDemo {
    /// 第一个示例的导航视图（选项与动作都认它）。
    pub nav: Option<WidgetId>,
    /// 显示模式单选组。
    pub mode: Option<WidgetId>,
    /// 第一个示例的输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<NavigationViewDemo>>;

fn items() -> Vec<NavigationViewItem> {
    NAV_ITEMS
        .iter()
        .map(|(label, symbol)| NavigationViewItem::with_symbol(*label, *symbol))
        .collect()
}

fn nav() -> MetroNavigationView {
    let mut view = MetroNavigationView::new(items()).with_mode(NavigationPaneMode::Left);
    view.header = "Kanesumi".to_string();
    view.selected = Some(vec![0]);
    view
}

/// 基本示例：560×360 小号实例 + 一句说明。
// [example:navigation-view-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut nav_id = None;
    ex.content_stack(|tree, col| {
        nav_id = Some(
            tree.insert_with(
                col,
                nav(),
                LayoutProps::default()
                    .with_width(Some(NAV_W))
                    .with_height(Some(NAV_H)),
            ),
        );
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("navigation-view-caption-small"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
    });
    nav_id.expect("content_stack 里插入了导航视图")
}
// [/example]

/// 两级子项：父项展开，子项缩进 31 px。
// [example:navigation-view-hierarchy]
fn hierarchy_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let project = NavigationViewItem::with_symbol("项目 Kanesumi", Symbol::Folder)
        .with_children(vec![
            NavigationViewItem::with_symbol("设计稿", Symbol::Edit),
            NavigationViewItem::with_symbol("源码", Symbol::Document),
        ])
        .with_expanded(true);
    let archive =
        NavigationViewItem::with_symbol("项目 Ether", Symbol::Folder).with_children(vec![
            NavigationViewItem::with_symbol("会议纪要", Symbol::Memo),
            NavigationViewItem::with_symbol("发布计划", Symbol::Calendar),
        ]);
    let mut view = MetroNavigationView::new(vec![
        project,
        archive,
        NavigationViewItem::with_symbol("归档", Symbol::Library),
    ])
    .with_mode(NavigationPaneMode::Left);
    view.header = "项目".to_string();
    view.selected = Some(vec![0, 0]);
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(NAV_W))
            .with_height(Some(NAV_H)),
        view,
    )
}
// [/example]

/// 返回键 + 页脚项。
// [example:navigation-view-back]
fn back_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut view = MetroNavigationView::new(items()).with_mode(NavigationPaneMode::Left);
    view.header = "设置".to_string();
    view.back_visible = true;
    view.back_enabled = true;
    view.footer_items = vec![NavigationViewItem::with_symbol("帮助", Symbol::Help)];
    view.selected = Some(vec![1]);
    ex.content_with(
        LayoutProps::default()
            .with_width(Some(NAV_W))
            .with_height(Some(NAV_H)),
        view,
    )
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-navigation-view", "control-navigation-view-summary");

    let d = demo.clone();
    p.example(
        "navigation-view-basic",
        "navigation-view-example-basic",
        |ex| {
            let nav = basic_example(ex);
            d.borrow_mut().nav = Some(nav);
            let output = ex.output("navigation-view-output-opened");
            d.borrow_mut().output = Some(output);
            ex.options(|o| {
                let mut group = MetroRadioButtons::new(vec![
                    kanesumi_i18n::tr("navigation-view-option-left"),
                    kanesumi_i18n::tr("navigation-view-option-compact"),
                    kanesumi_i18n::tr("navigation-view-option-top"),
                ]);
                group.header = kanesumi_i18n::tr("navigation-view-option-mode");
                group.select(0);
                let radio = o.add(group);
                d.borrow_mut().mode = Some(radio);
            });
            ex.source(snippet(
                include_str!("navigation_view.rs"),
                "navigation-view-basic",
            ));
        },
    );

    p.example(
        "navigation-view-hierarchy",
        "navigation-view-example-hierarchy",
        |ex| {
            let _ = hierarchy_example(ex);
            ex.source(snippet(
                include_str!("navigation_view.rs"),
                "navigation-view-hierarchy",
            ));
        },
    );

    p.example(
        "navigation-view-back",
        "navigation-view-example-back",
        |ex| {
            let _ = back_example(ex);
            ex.source(snippet(
                include_str!("navigation_view.rs"),
                "navigation-view-back",
            ));
        },
    );

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        if let Some(RadioSelectionChanged(index)) = action.downcast_ref::<RadioSelectionChanged>()
            && Some(from) == state.mode
            && let Some(nav) = state.nav
        {
            let mode = match index {
                0 => NavigationPaneMode::Left,
                1 => NavigationPaneMode::LeftCompact,
                _ => NavigationPaneMode::Top,
            };
            tree.edit::<MetroNavigationView, _>(nav, |view, ctx| {
                view.mode = mode;
                // 控件没有 set_mode：换档时同步 pane 展开态，否则从 Expanded 切到
                // Compact 仍留着 320 宽的展开 pane（覆盖内容，见报告控件问题表）。
                view.set_pane_expanded(mode == NavigationPaneMode::Left);
                ctx.invalidate_measure();
                ctx.invalidate_paint();
            });
        } else if let Some(NavigationItemInvoked(index)) =
            action.downcast_ref::<NavigationItemInvoked>()
            && Some(from) == state.nav
            && let Some((name, _)) = NAV_ITEMS.get(*index)
        {
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("name", *name);
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("navigation-view-output-opened", &args),
            );
        } else if action.downcast_ref::<NavigationSettingsInvoked>().is_some()
            && Some(from) == state.nav
        {
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("name", "设置");
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("navigation-view-output-opened", &args),
            );
        } else if action.downcast_ref::<NavigationBackRequested>().is_some()
            && Some(from) == state.nav
        {
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr("navigation-view-output-back"),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::{MetroNavigationView, NavigationPaneMode};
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

    fn mode_of(h: &TestHarness, nav: WidgetId) -> NavigationPaneMode {
        h.tree
            .get::<MetroNavigationView>(nav)
            .unwrap()
            .display_mode()
    }

    /// 选项切 Left / LeftCompact / Top → `display_mode` 跟着变；设置项回写输出。
    #[test]
    fn mode_option_switches_display_mode_and_settings_reports() {
        let (mut h, demo, shared) = harness();
        let (nav, radio, output) = {
            let d = demo.borrow();
            (d.nav.unwrap(), d.mode.unwrap(), d.output.unwrap())
        };
        assert_eq!(mode_of(&h, nav), NavigationPaneMode::Left);

        let item_center = |h: &TestHarness, index: usize| {
            let rect = h.rect(radio);
            h.tree
                .get::<MetroRadioButtons>(radio)
                .unwrap()
                .layout(&h.engine, rect)
                .1[index]
                .center()
        };

        h.click_at(item_center(&h, 1));
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            mode_of(&h, nav),
            NavigationPaneMode::LeftCompact,
            "选「图标栏」后应切到 LeftCompact"
        );

        h.click_at(item_center(&h, 2));
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(mode_of(&h, nav), NavigationPaneMode::Top);

        // 回到 Left，等 pane 展开动画结束，再点设置项。
        h.click_at(item_center(&h, 0));
        test_support::dispatch(&mut h, &shared);
        h.idle(0.4);
        assert_eq!(mode_of(&h, nav), NavigationPaneMode::Left);
        let settings = h
            .tree
            .get::<MetroNavigationView>(nav)
            .unwrap()
            .settings_rect(h.rect(nav))
            .expect("Left 展开态应有设置项");
        h.click_at(settings.center());
        test_support::dispatch(&mut h, &shared);
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "已打开：设置");
    }

    /// 源码块与示例函数绑定。
    #[test]
    fn all_examples_have_source_markers() {
        let src = include_str!("navigation_view.rs");
        for id in [
            "navigation-view-basic",
            "navigation-view-hierarchy",
            "navigation-view-back",
        ] {
            let text = snippet(src, id);
            assert_ne!(text, crate::source::MISSING, "{id} 缺源码标记");
            assert!(text.contains("content_"), "{id} 截取不完整");
        }
    }
}
