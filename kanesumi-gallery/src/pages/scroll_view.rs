// scroll_view.rs —— ScrollViewer 页（dg-7）。参 CONTROL_SPEC §42。
//
// 一例照 XCG 1.1.1.0 `ScrollViewerPage.xaml`「ScrollViewer 里的内容」：420×240 视口里放
// 12 个高 48 的列表项（内容高 664，超出视口 424）。选项即时改滚动条可见性与平滑滚动；
// 滚轮 / 触控板 / PageDown 都可滚，滚动偏移经 `ScrollOffsetChanged` 回填输出行。
//
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, MetroCheckBox, MetroRadioButtons, MetroScrollView,
    RadioSelectionChanged, ScrollBarVisibility, ScrollOffsetChanged,
};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{Align, Insets, LayoutProps, WidgetId};

use kanesumi_i18n::{FluentArgs, tr, tr_args};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 视口尺寸（与 XCG 示例的固定视口同量级）。
const VIEW_W: f32 = 420.0;
const VIEW_H: f32 = 240.0;
/// 列表项高与间距：12 项 → 内容高 664，可滚 424。
const ITEM_H: f32 = 48.0;
const ITEM_GAP: f32 = 8.0;
const ITEMS: usize = 12;

fn content_height() -> f32 {
    ITEMS as f32 * ITEM_H + (ITEMS.saturating_sub(1)) as f32 * ITEM_GAP
}

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct ScrollViewDemo {
    /// 示例里的滚动容器。
    pub scroll: Option<WidgetId>,
    /// 滚动条可见性单选组。
    pub visibility_radio: Option<WidgetId>,
    /// 平滑滚动勾选。
    pub smooth_check: Option<WidgetId>,
    /// 偏移输出行。
    pub output: Option<WidgetId>,
    /// 最近一次偏移（选项变化时重写输出用）。
    pub offset: f32,
}

pub type SharedDemo = Rc<RefCell<ScrollViewDemo>>;

// [example:scroll-view-content]
fn content_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut scroll = None;
    ex.content_container(
        LayoutProps::default()
            .with_width(Some(VIEW_W))
            .with_height(Some(VIEW_H))
            .with_h_align(Align::Start)
            .with_v_align(Align::Start),
        MetroScrollView::default(),
        |tree, id| {
            scroll = Some(id);
            let col = tree.insert(id, Stack::column().with_spacing(ITEM_GAP));
            for i in 0..ITEMS {
                let background = if i % 2 == 0 {
                    theme.colors.surface
                } else {
                    theme.colors.surface_variant
                };
                let row = tree.insert_with(
                    col,
                    Border::new()
                        .background(background)
                        .stroke(theme.colors.divider, 1.0)
                        .padding(Insets::all(12.0)),
                    LayoutProps::default().with_height(Some(ITEM_H)),
                );
                let mut args = FluentArgs::new();
                args.set("index", (i + 1) as i64);
                let text = tr_args("scroll-view-item", &args);
                tree.insert(row, Label::new(text).color(ThemeColor::OnSurface));
            }
        },
    );
    scroll.expect("内容示例插入了滚动容器")
}
// [/example]

/// 滚动条可见性索引 → 枚举（0 Auto / 1 Visible / 2 Hidden）。
fn visibility_of(index: usize) -> ScrollBarVisibility {
    match index {
        1 => ScrollBarVisibility::Visible,
        2 => ScrollBarVisibility::Hidden,
        _ => ScrollBarVisibility::Auto,
    }
}

fn write_output(tree: &mut kanesumi_harness::element::Tree, output: Option<WidgetId>, offset: f32) {
    let mut args = FluentArgs::new();
    args.set("offset", offset.round() as i64);
    args.set("max", (content_height() - VIEW_H).round() as i64);
    set_output(tree, output, tr_args("scroll-view-output-offset", &args));
}

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-scroll-view", "control-scroll-view-summary");

    let d = demo.clone();
    p.example("scroll-view-content", "scroll-view-example-content", |ex| {
        let scroll = content_example(ex);
        let output = ex.output("scroll-view-output");
        let mut group = MetroRadioButtons::new(vec![
            tr("scroll-view-visible-auto"),
            tr("scroll-view-visible-visible"),
            tr("scroll-view-visible-hidden"),
        ]);
        group.header = tr("scroll-view-option-visibility");
        group.select(0);
        let mut radio = None;
        let mut smooth = None;
        ex.options(|o| {
            radio = Some(o.add(group));
            smooth =
                Some(o.add(MetroCheckBox::new(tr("scroll-view-option-smooth")).with_checked(true)));
        });
        let theme = *ex.theme();
        ex.content_stack(|tree, col| {
            tree.insert(
                col,
                Label::new(tr("scroll-view-caption"))
                    .style(theme.typography.body_small)
                    .color(ThemeColor::OnSurfaceVariant)
                    .wrap(None),
            );
        });
        {
            let mut state = d.borrow_mut();
            state.scroll = Some(scroll);
            state.visibility_radio = radio;
            state.smooth_check = smooth;
            state.output = Some(output);
        }
        ex.source(snippet(
            include_str!("scroll_view.rs"),
            "scroll-view-content",
        ));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let (scroll, radio, smooth, output) = {
            let state = d.borrow();
            (
                state.scroll,
                state.visibility_radio,
                state.smooth_check,
                state.output,
            )
        };
        if let Some(changed) = action.downcast_ref::<RadioSelectionChanged>()
            && Some(from) == radio
            && let Some(scroll) = scroll
        {
            tree.edit::<MetroScrollView, _>(scroll, |view, ctx| {
                view.scrollbar_visibility = visibility_of(changed.0);
                ctx.invalidate_measure();
                ctx.invalidate_paint();
            });
            return;
        }
        if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == smooth
            && let Some(scroll) = scroll
        {
            let on = toggled.0 == CheckState::Checked;
            tree.edit::<MetroScrollView, _>(scroll, |view, _| view.smooth_scroll = on);
            return;
        }
        if let Some(changed) = action.downcast_ref::<ScrollOffsetChanged>()
            && Some(from) == scroll
        {
            d.borrow_mut().offset = changed.0;
            write_output(tree, output, changed.0);
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroExpander;
    use kanesumi_harness::element::Modifiers;
    use kanesumi_harness::element::testing::TestHarness;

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

    /// 一例一张卡；视口 420×240，内容高 664（可滚 424）。
    #[test]
    fn content_exceeds_viewport() {
        let (h, demo, _shared) = harness();
        let scroll = demo.borrow().scroll.unwrap();
        let rect = h.rect(scroll);
        assert_eq!((rect.size.width, rect.size.height), (VIEW_W, VIEW_H));
        let view = h.tree.get::<MetroScrollView>(scroll).unwrap();
        assert_eq!(view.content_size.height, content_height());
        assert_eq!(view.max_offset(), content_height() - VIEW_H);
    }

    /// 示例卡只有一张（一个源码折叠块）。
    #[test]
    fn page_has_one_example() {
        let (h, _demo, _shared) = harness();
        let mut n = 0;
        let mut stack = vec![h.tree.root()];
        while let Some(id) = stack.pop() {
            if h.tree.get::<MetroExpander>(id).is_some() {
                n += 1;
            }
            stack.extend(h.tree.children(id).iter().copied());
        }
        assert_eq!(n, 1);
    }

    /// 关平滑后滚轮即时改 offset，`ScrollOffsetChanged` 回填输出。
    #[test]
    fn wheel_scroll_updates_offset_and_output() {
        let (mut h, demo, shared) = harness();
        let (scroll, smooth, output) = {
            let state = demo.borrow();
            (
                state.scroll.unwrap(),
                state.smooth_check.unwrap(),
                state.output.unwrap(),
            )
        };
        h.click_at(h.rect(smooth).center());
        test_support::dispatch(&mut h, &shared);
        assert!(!h.tree.get::<MetroScrollView>(scroll).unwrap().smooth_scroll);

        h.tree
            .scroll(h.rect(scroll).center(), 0.0, 60.0, Modifiers::NONE);
        h.frame();
        test_support::dispatch(&mut h, &shared);
        let offset = h.tree.get::<MetroScrollView>(scroll).unwrap().offset;
        assert!(offset > 0.0, "应滚出偏移：{offset}");
        let text = h.tree.get::<Label>(output).unwrap().text.clone();
        assert!(text.contains("偏移"), "输出应显示偏移：{text:?}");
        assert!(text.contains("424"), "输出应显示可滚上限：{text:?}");
    }

    /// 滚动条可见性单选即时改控件字段。
    #[test]
    fn visibility_option_switches_scrollbar() {
        let (mut h, demo, shared) = harness();
        let (scroll, radio) = {
            let state = demo.borrow();
            (state.scroll.unwrap(), state.visibility_radio.unwrap())
        };
        let items = h
            .tree
            .get::<MetroRadioButtons>(radio)
            .unwrap()
            .layout(&h.engine, h.rect(radio))
            .1;
        h.click_at(items[2].center());
        test_support::dispatch(&mut h, &shared);
        let view = h.tree.get::<MetroScrollView>(scroll).unwrap();
        assert_eq!(view.scrollbar_visibility, ScrollBarVisibility::Hidden);
        assert!(!view.scrollbar_visible());
    }
}
