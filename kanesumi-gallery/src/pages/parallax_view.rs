// parallax_view.rs —— ParallaxView 页（dg-5d）。参 CONTROL_SPEC §30。
//
// 三个示例取规范里的主要变体：基本视差（偏移 × 系数）、两种系数对照、夹紧上限。
// 选项栏改滚动偏移与视差系数，改了立即重排并更新输出；`viewport` 由控件 arrange 时
// 从自身矩形同步（V44），页面不再手写。示例代码用 `// [example:<id>]` 标记，页面
// 「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{MetroParallaxView, MetroRadioButtons, RadioSelectionChanged};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{Insets, LayoutProps, Tree, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct ParallaxDemo {
    /// 第一个示例的视差容器。
    pub view: Option<WidgetId>,
    /// 第一个示例的内容行（测试断言平移量）。
    pub content: Option<WidgetId>,
    /// 「滚动偏移」单选组。
    pub offset: Option<WidgetId>,
    /// 「视差系数」单选组。
    pub ratio: Option<WidgetId>,
    /// 输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<ParallaxDemo>>;

/// 视差容器里的横向内容：三块有名字的景物条（不是灰块占位）。
///
/// 元素树把子节点矩形夹到父槽位（`resolve_axis` 的 `.min(slot)`），所以内容与视口同宽；
/// 平移后露出的是外层背景条，不是空白。
fn strip(tree: &mut Tree, view: WidgetId, width: f32, height: f32, titles: [&str; 3]) -> WidgetId {
    let row = tree.insert_with(
        view,
        Stack::row().with_spacing(0.0),
        LayoutProps::default()
            .with_width(Some(width))
            .with_height(Some(height)),
    );
    let backgrounds = [
        ThemeColor::SurfaceVariant,
        ThemeColor::Surface,
        ThemeColor::Surface,
    ];
    for (title, bg) in titles.into_iter().zip(backgrounds) {
        let panel = tree.insert_with(
            row,
            Border::new().background(bg).padding(Insets::all(12.0)),
            LayoutProps::default()
                .with_width(Some(width / 3.0))
                .with_height(Some(height)),
        );
        tree.insert(
            panel,
            Label::new(title)
                .style(kanesumi_core::MetroTypography::metro().subtitle)
                .color(ThemeColor::OnSurface),
        );
    }
    row
}

/// 视差容器（`viewport` 由控件在 arrange 时从自身矩形同步，V44；页面不再手写）。
fn viewport(offset: f32, ratio: f32) -> MetroParallaxView {
    let mut view = MetroParallaxView::new();
    view.ratio = ratio;
    view.set_scroll_offset(offset);
    view
}

fn sized(width: f32, height: f32) -> LayoutProps {
    LayoutProps::default()
        .with_width(Some(width))
        .with_height(Some(height))
}

/// 背景条 + 视差容器 + 内容行。背景让平移后的空隙有底色（不是白洞）。
fn band(
    tree: &mut Tree,
    parent: WidgetId,
    width: f32,
    height: f32,
    offset: f32,
    ratio: f32,
    titles: [&str; 3],
) -> (WidgetId, WidgetId) {
    let border = tree.insert_with(
        parent,
        Border::new().background(ThemeColor::Background),
        sized(width, height),
    );
    let view = tree.insert_with(border, viewport(offset, ratio), sized(width, height));
    let content = strip(tree, view, width, height, titles);
    (view, content)
}

// [example:parallax-view-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> (WidgetId, WidgetId) {
    let mut ids = (None, None);
    ex.content_container(
        sized(520.0, 140.0),
        Border::new().background(ThemeColor::Background),
        |tree, border| {
            let view = tree.insert_with(border, viewport(120.0, 0.5), sized(520.0, 140.0));
            let content = strip(tree, view, 520.0, 140.0, ["远山", "湖面", "小舟"]);
            ids = (Some(view), Some(content));
        },
    );
    (ids.0.expect("视差容器"), ids.1.expect("视差内容行"))
}
// [/example]

// [example:parallax-view-ratios]
fn ratios_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(8.0));
        for (ratio, title) in [(0.25, "系数 0.25"), (0.75, "系数 0.75")] {
            let cell = tree.insert(row, Stack::column().with_spacing(4.0));
            band(tree, cell, 240.0, 120.0, 120.0, ratio, ["山", "水", "舟"]);
            tree.insert(cell, Label::new(title).color(ThemeColor::OnSurfaceVariant));
        }
    })
}
// [/example]

// [example:parallax-view-clamped]
fn clamped_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(8.0));
        for (clamped, title) in [(true, "夹紧（上限 60）"), (false, "不夹紧（180）")] {
            let cell = tree.insert(row, Stack::column().with_spacing(4.0));
            let mut view = viewport(180.0, 1.0);
            view.clamped = clamped;
            view.max_shift_ratio = 0.25;
            let border = tree.insert_with(
                cell,
                Border::new().background(ThemeColor::Background),
                sized(240.0, 120.0),
            );
            let id = tree.insert_with(border, view, sized(240.0, 120.0));
            strip(tree, id, 240.0, 120.0, ["左", "中", "右"]);
            tree.insert(cell, Label::new(title).color(ThemeColor::OnSurfaceVariant));
        }
    })
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-parallax-view", "control-parallax-view-summary");

    let d = demo.clone();
    p.example("parallax-view-basic", "parallax-view-example-basic", |ex| {
        let (view, content) = basic_example(ex);
        d.borrow_mut().view = Some(view);
        d.borrow_mut().content = Some(content);
        d.borrow_mut().output = Some(ex.output("parallax-view-output-shift"));
        ex.options(|o| {
            let mut offsets = MetroRadioButtons::new(vec!["0".into(), "120".into(), "240".into()]);
            offsets.header = kanesumi_i18n::tr("parallax-view-offset");
            offsets.selected_index = Some(1);
            let offset = o.add(offsets);
            let mut ratios =
                MetroRadioButtons::new(vec!["0.25".into(), "0.5".into(), "1.0".into()]);
            ratios.header = kanesumi_i18n::tr("parallax-view-ratio");
            ratios.selected_index = Some(1);
            let ratio = o.add(ratios);
            d.borrow_mut().offset = Some(offset);
            d.borrow_mut().ratio = Some(ratio);
        });
        ex.source(snippet(
            include_str!("parallax_view.rs"),
            "parallax-view-basic",
        ));
    });

    p.example(
        "parallax-view-ratios",
        "parallax-view-example-ratios",
        |ex| {
            let _ = ratios_example(ex);
            ex.source(snippet(
                include_str!("parallax_view.rs"),
                "parallax-view-ratios",
            ));
        },
    );

    p.example(
        "parallax-view-clamped",
        "parallax-view-example-clamped",
        |ex| {
            let _ = clamped_example(ex);
            ex.source(snippet(
                include_str!("parallax_view.rs"),
                "parallax-view-clamped",
            ));
        },
    );

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow();
        let Some(changed) = action.downcast_ref::<RadioSelectionChanged>() else {
            return;
        };
        let Some(id) = state.view else { return };
        if Some(from) == state.offset {
            let offset = [0.0, 120.0, 240.0][changed.0.min(2)];
            tree.edit::<MetroParallaxView, _>(id, |view, ctx| {
                view.set_scroll_offset(offset);
                ctx.invalidate_arrange();
            });
        } else if Some(from) == state.ratio {
            let ratio = [0.25, 0.5, 1.0][changed.0.min(2)];
            tree.edit::<MetroParallaxView, _>(id, |view, ctx| {
                view.ratio = ratio;
                ctx.invalidate_arrange();
            });
        } else {
            return;
        }
        let shift = tree
            .get::<MetroParallaxView>(id)
            .map(|view| view.shift(view.scroll_offset()))
            .unwrap_or(0.0);
        let mut args = kanesumi_i18n::FluentArgs::new();
        args.set("shift", shift.round() as i64);
        set_output(
            tree,
            state.output,
            kanesumi_i18n::tr_args("parallax-view-output-shift", &args),
        );
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::{MetroParallaxView, MetroRadioButtons};
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Label;

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(900.0, 2000.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    /// 点单选组的第 `index` 项。
    fn click_radio(h: &mut TestHarness, id: WidgetId, index: usize) {
        let rects = {
            let radio = h.tree.get::<MetroRadioButtons>(id).unwrap();
            let (_, rects) = radio.layout(&h.engine, h.rect(id));
            rects
        };
        h.click_at(rects[index].center());
    }

    /// 偏移 120 × 系数 0.5 = 60；改成 240 × 1.0 后内容平移 240，输出同步。
    #[test]
    fn offset_and_ratio_options_change_shift() {
        let (mut h, demo, shared) = harness();
        let (view, content, offset, ratio, output) = {
            let d = demo.borrow();
            (
                d.view.unwrap(),
                d.content.unwrap(),
                d.offset.unwrap(),
                d.ratio.unwrap(),
                d.output.unwrap(),
            )
        };
        let base = h.rect(view).origin.x;
        {
            let view_state = h.tree.get::<MetroParallaxView>(view).unwrap();
            assert_eq!(
                view_state.viewport,
                h.rect(view).size.width,
                "V44：页面不再手写 viewport，arrange 从自身矩形同步"
            );
            assert_eq!(view_state.max_shift(), 520.0);
        }
        assert!(
            (h.rect(content).origin.x - base - 60.0).abs() <= 0.5,
            "默认位移 60：{:?}",
            h.rect(content)
        );

        click_radio(&mut h, offset, 2);
        test_support::dispatch(&mut h, &shared);
        click_radio(&mut h, ratio, 2);
        test_support::dispatch(&mut h, &shared);
        h.frame();

        assert_eq!(h.tree.get::<MetroParallaxView>(view).unwrap().ratio, 1.0);
        assert_eq!(
            h.tree
                .get::<MetroParallaxView>(view)
                .unwrap()
                .scroll_offset(),
            240.0
        );
        assert!(
            (h.rect(content).origin.x - base - 240.0).abs() <= 0.5,
            "240 × 1.0 = 240：{:?}",
            h.rect(content)
        );
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "位移 240 px",
            "输出行随选项更新"
        );
    }
}
