// variable_sized_wrap_grid.rs —— VariableSizedWrapGrid 页（dg-8）。
//
// 一个示例：七块宽高不等的瓷砖按可用宽从左到右排，放不下就换行。
// 选项栏改宽瓷砖的宽度与块间距，改了立即重排。
//
// 元素树现有容器没有 wrap 语义（Stack / Grid 不换行，AdaptiveGrid 单元格等宽且不可跨格），
// 故本页用 Gallery 内的 `crate::wrap::Wrap` 兜底 —— 它不是库控件，理由见 wrap.rs 文件头与
// dg-8 报告 §三。框架级缺口登记在 VISUAL_ISSUES V47。
//
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{CheckState, CheckToggled, MetroCheckBox};
use kanesumi_core::{MetroTheme, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Label};
use kanesumi_harness::element::{Insets, LayoutProps, Tree, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;
use crate::wrap::Wrap;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct WrapGridDemo {
    /// 换行容器（间距选项改它）。
    pub wrap: Option<WidgetId>,
    /// 可加宽的「设置」瓷砖。
    pub wide_tile: Option<WidgetId>,
    /// 「宽瓷砖」选项。
    pub wide: Option<WidgetId>,
    /// 「间距 16」选项。
    pub spacing: Option<WidgetId>,
    /// 输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<WrapGridDemo>>;

/// 一块瓷砖：底色 + 内边距 8 + 说明文字，宽高由调用方给（不等尺寸的来源）。
fn tile(
    tree: &mut Tree,
    parent: WidgetId,
    theme: &MetroTheme,
    key: &str,
    width: f32,
    height: f32,
) -> WidgetId {
    let border = tree.insert_with(
        parent,
        Border::new()
            .background(ThemeColor::ControlFill)
            .padding(Insets::all(8.0)),
        LayoutProps::default()
            .with_width(Some(width))
            .with_height(Some(height)),
    );
    tree.insert(
        border,
        Label::new(kanesumi_i18n::tr(key))
            .style(theme.typography.body)
            .color(ThemeColor::OnSurface)
            .wrap(Some(2)),
    );
    border
}

// [example:variable-sized-wrap-grid-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> (WidgetId, WidgetId) {
    let theme = *ex.theme();
    let mut wide = None;
    let id = ex.content_container(
        LayoutProps::default(),
        Wrap::new().with_gaps(8.0, 8.0),
        |tree, id| {
            for (key, width, height) in [
                ("variable-sized-wrap-grid-tile-gallery", 96.0, 64.0),
                ("variable-sized-wrap-grid-tile-calendar", 144.0, 64.0),
                ("variable-sized-wrap-grid-tile-mail", 96.0, 96.0),
                ("variable-sized-wrap-grid-tile-weather", 120.0, 64.0),
                ("variable-sized-wrap-grid-tile-music", 96.0, 64.0),
                ("variable-sized-wrap-grid-tile-settings", 168.0, 96.0),
                ("variable-sized-wrap-grid-tile-camera", 96.0, 64.0),
            ] {
                let tile_id = tile(tree, id, &theme, key, width, height);
                if key == "variable-sized-wrap-grid-tile-settings" {
                    wide = Some(tile_id);
                }
            }
        },
    );
    (id, wide.expect("示例里插入了宽瓷砖"))
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header(
        "control-variable-sized-wrap-grid",
        "control-variable-sized-wrap-grid-summary",
    );

    let d = demo.clone();
    p.example(
        "variable-sized-wrap-grid-basic",
        "variable-sized-wrap-grid-example-basic",
        |ex| {
            let (wrap, wide_tile) = basic_example(ex);
            d.borrow_mut().wrap = Some(wrap);
            d.borrow_mut().wide_tile = Some(wide_tile);
            let output = ex.output("variable-sized-wrap-grid-output");
            d.borrow_mut().output = Some(output);
            ex.options(|o| {
                let wide = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                    "variable-sized-wrap-grid-option-wide",
                )));
                let spacing = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                    "variable-sized-wrap-grid-option-spacing",
                )));
                d.borrow_mut().wide = Some(wide);
                d.borrow_mut().spacing = Some(spacing);
            });
            ex.content(
                Label::new(kanesumi_i18n::tr("variable-sized-wrap-grid-note"))
                    .style(ex.theme().typography.body_small)
                    .color(ThemeColor::OnSurfaceVariant)
                    .wrap(Some(3)),
            );
            ex.source(snippet(
                include_str!("variable_sized_wrap_grid.rs"),
                "variable-sized-wrap-grid-basic",
            ));
        },
    );

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow();
        let (Some(wrap), Some(wide_tile)) = (state.wrap, state.wide_tile) else {
            return;
        };
        let Some(toggled) = action.downcast_ref::<CheckToggled>() else {
            return;
        };
        if Some(from) == state.wide {
            let width = if toggled.0 == CheckState::Checked {
                240.0
            } else {
                168.0
            };
            tree.update_props(wide_tile, |props| props.width = Some(width));
        } else if Some(from) == state.spacing {
            let gap = if toggled.0 == CheckState::Checked {
                16.0
            } else {
                8.0
            };
            tree.edit::<Wrap, _>(wrap, |wrap, ctx| {
                wrap.set_gaps(gap, gap);
                ctx.invalidate_measure();
            });
        } else {
            return;
        }
        let gap = tree
            .get::<Wrap>(wrap)
            .map(|wrap| wrap.gaps().0)
            .unwrap_or(8.0);
        let count = tree.children(wrap).len();
        let mut args = kanesumi_i18n::FluentArgs::new();
        args.set("count", count as i64);
        args.set("gap", gap as i64);
        set_output(
            tree,
            state.output,
            kanesumi_i18n::tr_args("variable-sized-wrap-grid-output", &args),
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

    /// 七块不等宽：第六块（设置）换到第二行；宽瓷砖选项把它加宽，间距选项改 Wrap 间距。
    #[test]
    fn uneven_tiles_wrap_and_options_reflow() {
        let (mut h, demo, shared) = harness();
        let (wrap, wide_tile, wide, spacing) = {
            let d = demo.borrow();
            (
                d.wrap.unwrap(),
                d.wide_tile.unwrap(),
                d.wide.unwrap(),
                d.spacing.unwrap(),
            )
        };
        let tiles: Vec<WidgetId> = h.tree.children(wrap).to_vec();
        assert_eq!(tiles.len(), 7);
        assert_ne!(
            h.rect(tiles[0]).size.width,
            h.rect(tiles[1]).size.width,
            "瓷砖宽度不等"
        );
        assert_ne!(
            h.rect(tiles[2]).size.height,
            h.rect(tiles[0]).size.height,
            "瓷砖高度不等"
        );
        assert!(
            h.rect(tiles[5]).origin.y > h.rect(tiles[0]).origin.y,
            "放不下的瓷砖应换行：{:?} vs {:?}",
            h.rect(tiles[5]),
            h.rect(tiles[0])
        );
        assert_eq!(h.rect(wide_tile).size.width, 168.0);

        h.click_at(h.rect(wide).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(h.rect(wide_tile).size.width, 240.0, "宽瓷砖 240");

        h.click_at(h.rect(spacing).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(h.tree.get::<Wrap>(wrap).unwrap().gaps(), (16.0, 16.0));
        assert_eq!(
            h.tree
                .get::<Label>(demo.borrow().output.unwrap())
                .unwrap()
                .text,
            kanesumi_i18n::tr_args("variable-sized-wrap-grid-output", &{
                let mut args = kanesumi_i18n::FluentArgs::new();
                args.set("count", 7i64);
                args.set("gap", 16i64);
                args
            })
        );
    }
}
