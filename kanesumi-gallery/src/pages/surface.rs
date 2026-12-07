// surface.rs —— Surface 页（dg-7）。参 CONTROL_SPEC §50。
//
// 两例：面板 / 卡片并排（`panel` vs `elevated(CARD)`）；投影档、1 px 描边与强调色 tint
// 都可在选项栏即时改。面板是容器：内容由子节点铺满（XAML ContentControl 语义）。
//
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_canvas::Elevation;
use kanesumi_controls::{
    CheckState, CheckToggled, MetroCheckBox, MetroRadioButtons, MetroSurface, RadioSelectionChanged,
};
use kanesumi_core::{MetroTheme, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{Align, Insets, LayoutProps, Tree, WidgetId};

use kanesumi_i18n::{FluentArgs, tr, tr_args};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 并排两块的尺寸。
const PANEL_W: f32 = 260.0;
const PANEL_H: f32 = 140.0;
/// 「投影档位」示例的尺寸。
const DEMO_W: f32 = 360.0;
const DEMO_H: f32 = 180.0;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct SurfaceDemo {
    /// 「投影档位」示例的面板。
    pub surface: Option<WidgetId>,
    /// 投影单选组。
    pub elevation_radio: Option<WidgetId>,
    /// 描边勾选。
    pub border_check: Option<WidgetId>,
    /// tint 勾选。
    pub tint_check: Option<WidgetId>,
    /// 输出行。
    pub output: Option<WidgetId>,
    /// 当前投影索引（0 无 / 1 CARD / 2 FLYOUT / 3 DIALOG）。
    pub elevation: usize,
    /// 当前是否描边。
    pub border: bool,
    /// 当前是否 tint。
    pub tint: bool,
}

pub type SharedDemo = Rc<RefCell<SurfaceDemo>>;

fn fixed(width: f32, height: f32) -> LayoutProps {
    LayoutProps::default()
        .with_width(Some(width))
        .with_height(Some(height))
        .with_h_align(Align::Start)
        .with_v_align(Align::Start)
}

/// 往面板里放标题 + 说明（面板本身不提供内边距）。
fn fill(tree: &mut Tree, surface: WidgetId, theme: MetroTheme, title: &str, body: &str) {
    let inner = tree.insert(surface, Border::new().padding(Insets::all(16.0)));
    let col = tree.insert(inner, Stack::column().with_spacing(6.0));
    tree.insert(
        col,
        Label::new(title.to_string())
            .style(theme.typography.subtitle)
            .color(ThemeColor::OnSurface),
    );
    tree.insert(
        col,
        Label::new(body.to_string())
            .style(theme.typography.body)
            .color(ThemeColor::OnSurfaceVariant)
            .wrap(None),
    );
}

// [example:surface-panel]
fn panel_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(16.0));
        let mut flat = MetroSurface::panel(theme);
        // 示例卡底就是 `surface`，平铺面板必须换背景色才看得出边界（面板仍用 1 px 分隔描边）。
        flat.shape.background = theme.colors.background;
        flat.border = Some(theme.colors.divider);
        let flat_id = tree.insert_with(row, flat, fixed(PANEL_W, PANEL_H));
        fill(
            tree,
            flat_id,
            theme,
            &tr("surface-panel-title"),
            &tr("surface-panel-body"),
        );
        let card = MetroSurface::elevated(theme, Elevation::CARD);
        let card_id = tree.insert_with(row, card, fixed(PANEL_W, PANEL_H));
        fill(
            tree,
            card_id,
            theme,
            &tr("surface-card-title"),
            &tr("surface-card-body"),
        );
    })
}
// [/example]

// [example:surface-elevation]
fn elevation_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut surface = MetroSurface::panel(theme);
    // 与示例 1 同理：卡底是 `surface`，面板换 `background` 才有对比；投影画在它之下。
    surface.shape.background = theme.colors.background;
    surface.border = Some(theme.colors.divider);
    surface.elevation = Some(Elevation::CARD);
    let mut id = None;
    ex.content_container(fixed(DEMO_W, DEMO_H), surface, |tree, surface| {
        fill(
            tree,
            surface,
            theme,
            &tr("surface-elevation-title"),
            &tr("surface-elevation-body"),
        );
        id = Some(surface);
    });
    id.expect("投影示例插入了面板")
}
// [/example]

/// 投影索引 → `Elevation`（0 = 无投影）。
fn elevation_of(index: usize) -> Option<Elevation> {
    match index {
        1 => Some(Elevation::CARD),
        2 => Some(Elevation::FLYOUT),
        3 => Some(Elevation::DIALOG),
        _ => None,
    }
}

fn elevation_key(index: usize) -> &'static str {
    match index {
        1 => "surface-elevation-card",
        2 => "surface-elevation-flyout",
        3 => "surface-elevation-dialog",
        _ => "surface-elevation-none",
    }
}

fn write_output(
    tree: &mut Tree,
    output: Option<WidgetId>,
    elevation: usize,
    border: bool,
    tint: bool,
) {
    let mut args = FluentArgs::new();
    args.set("elevation", tr(elevation_key(elevation)));
    args.set(
        "border",
        tr(if border { "surface-on" } else { "surface-off" }),
    );
    args.set("tint", tr(if tint { "surface-on" } else { "surface-off" }));
    set_output(tree, output, tr_args("surface-output", &args));
}

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-surface", "control-surface-summary");

    p.example("surface-panel", "surface-example-panel", |ex| {
        let _ = panel_example(ex);
        let theme = *ex.theme();
        ex.content_stack(|tree, col| {
            tree.insert(
                col,
                Label::new(tr("surface-caption"))
                    .style(theme.typography.body_small)
                    .color(ThemeColor::OnSurfaceVariant)
                    .wrap(None),
            );
        });
        ex.source(snippet(include_str!("surface.rs"), "surface-panel"));
    });

    let d = demo.clone();
    p.example("surface-elevation", "surface-example-elevation", |ex| {
        let surface = elevation_example(ex);
        let output = ex.output("surface-output");
        let mut group = MetroRadioButtons::new(vec![
            tr("surface-elevation-none"),
            tr("surface-elevation-card"),
            tr("surface-elevation-flyout"),
            tr("surface-elevation-dialog"),
        ]);
        group.header = tr("surface-option-elevation");
        group.select(1);
        let mut radio = None;
        let mut border = None;
        let mut tint = None;
        ex.options(|o| {
            radio = Some(o.add(group));
            border =
                Some(o.add(MetroCheckBox::new(tr("surface-option-border")).with_checked(true)));
            tint = Some(o.add(MetroCheckBox::new(tr("surface-option-tint"))));
        });
        {
            let mut state = d.borrow_mut();
            state.surface = Some(surface);
            state.elevation_radio = radio;
            state.border_check = border;
            state.tint_check = tint;
            state.output = Some(output);
            state.elevation = 1;
            state.border = true;
            state.tint = false;
        }
        ex.source(snippet(include_str!("surface.rs"), "surface-elevation"));
    });

    let theme = *p.theme();
    let d = demo;
    p.on_action(move |tree, from, action| {
        let (surface, radio, border_check, tint_check, output) = {
            let state = d.borrow();
            (
                state.surface,
                state.elevation_radio,
                state.border_check,
                state.tint_check,
                state.output,
            )
        };
        let Some(surface) = surface else { return };
        if let Some(changed) = action.downcast_ref::<RadioSelectionChanged>()
            && Some(from) == radio
        {
            let elevation = elevation_of(changed.0);
            tree.edit::<MetroSurface, _>(surface, |panel, ctx| {
                panel.elevation = elevation;
                ctx.invalidate_paint();
            });
            let (border, tint) = {
                let mut state = d.borrow_mut();
                state.elevation = changed.0;
                (state.border, state.tint)
            };
            write_output(tree, output, changed.0, border, tint);
            return;
        }
        if let Some(toggled) = action.downcast_ref::<CheckToggled>() {
            let checked = toggled.0 == CheckState::Checked;
            if Some(from) == border_check {
                tree.edit::<MetroSurface, _>(surface, |panel, ctx| {
                    panel.border = checked.then_some(theme.colors.divider);
                    ctx.invalidate_paint();
                });
                d.borrow_mut().border = checked;
            } else if Some(from) == tint_check {
                tree.edit::<MetroSurface, _>(surface, |panel, ctx| {
                    panel.tint = checked.then_some(theme.colors.primary.with_alpha(0.08));
                    ctx.invalidate_paint();
                });
                d.borrow_mut().tint = checked;
            } else {
                return;
            }
            let (elevation, border, tint) = {
                let state = d.borrow();
                (state.elevation, state.border, state.tint)
            };
            write_output(tree, output, elevation, border, tint);
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroExpander;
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

    /// 两例各一张卡。
    #[test]
    fn page_has_two_examples() {
        let (h, _demo, _shared) = harness();
        let mut n = 0;
        let mut stack = vec![h.tree.root()];
        while let Some(id) = stack.pop() {
            if h.tree.get::<MetroExpander>(id).is_some() {
                n += 1;
            }
            stack.extend(h.tree.children(id).iter().copied());
        }
        assert_eq!(n, 2);
    }

    /// 投影档单选即时改 `MetroSurface::elevation`；描边 / tint 勾选改对应字段。
    #[test]
    fn elevation_border_and_tint_options_apply() {
        let (mut h, demo, shared) = harness();
        let (surface, radio, border, tint) = {
            let state = demo.borrow();
            (
                state.surface.unwrap(),
                state.elevation_radio.unwrap(),
                state.border_check.unwrap(),
                state.tint_check.unwrap(),
            )
        };
        assert_eq!(
            h.tree.get::<MetroSurface>(surface).unwrap().elevation,
            Some(Elevation::CARD)
        );
        let items = h
            .tree
            .get::<MetroRadioButtons>(radio)
            .unwrap()
            .layout(&h.engine, h.rect(radio))
            .1;
        h.click_at(items[2].center());
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree.get::<MetroSurface>(surface).unwrap().elevation,
            Some(Elevation::FLYOUT)
        );

        h.click_at(h.rect(border).center());
        test_support::dispatch(&mut h, &shared);
        assert!(
            h.tree
                .get::<MetroSurface>(surface)
                .unwrap()
                .border
                .is_none()
        );

        h.click_at(h.rect(tint).center());
        test_support::dispatch(&mut h, &shared);
        assert!(h.tree.get::<MetroSurface>(surface).unwrap().tint.is_some());
    }
}
