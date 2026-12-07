// border.rs —— Border 页（dg-8）。
//
// 一个示例对照三种组合：仅内边距 / 背景 + 描边 / 强调描边 + 大内边距。
// 选项栏改第二块的描边粗细与内边距，改了立即生效。
// 圆角（UWP `Border.CornerRadius`）元素树 `Border` 尚未提供，登记 VISUAL_ISSUES V46；
// 页面用说明行如实标注，不伪造圆角效果。
//
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{CheckState, CheckToggled, MetroCheckBox};
use kanesumi_core::{MetroTheme, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{Insets, LayoutProps, Tree, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct BorderDemo {
    /// 第二个示例块（两个选项都改它）。
    pub stroke_box: Option<WidgetId>,
    /// 「描边加粗」选项。
    pub thick: Option<WidgetId>,
    /// 「内边距加倍」选项。
    pub pad: Option<WidgetId>,
    /// 输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<BorderDemo>>;

/// 一块示例：定宽定高的容器 + 标题 + 内容，背景 / 描边 / 内边距由调用方给。
fn sample(
    tree: &mut Tree,
    parent: WidgetId,
    theme: &MetroTheme,
    key: &str,
    background: Option<ThemeColor>,
    stroke: Option<(ThemeColor, f32)>,
    padding: f32,
) -> WidgetId {
    let mut border = Border::new().padding(Insets::all(padding));
    if let Some(bg) = background {
        border = border.background(bg);
    }
    if let Some((color, thickness)) = stroke {
        border = border.stroke(color, thickness);
    }
    let id = tree.insert_with(
        parent,
        border,
        LayoutProps::default()
            .with_width(Some(180.0))
            .with_height(Some(120.0)),
    );
    let column = tree.insert(id, Stack::column().with_spacing(4.0));
    tree.insert(
        column,
        Label::new(kanesumi_i18n::tr(key))
            .style(theme.typography.body)
            .color(ThemeColor::OnSurface),
    );
    tree.insert(
        column,
        Label::new(kanesumi_i18n::tr("border-sample-content"))
            .style(theme.typography.body_small)
            .color(ThemeColor::OnSurfaceVariant),
    );
    id
}

// [example:border-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut stroke_box = None;
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(12.0));
        sample(tree, row, &theme, "border-sample-plain", None, None, 12.0);
        let second = sample(
            tree,
            row,
            &theme,
            "border-sample-stroke",
            Some(ThemeColor::ControlFill),
            Some((ThemeColor::Divider, 1.0)),
            12.0,
        );
        stroke_box = Some(second);
        sample(
            tree,
            row,
            &theme,
            "border-sample-accent",
            Some(ThemeColor::SelectionTint),
            Some((ThemeColor::Primary, 2.0)),
            16.0,
        );
        // 圆角缺失的如实说明（不是占位数据）。
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("border-note"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant)
                .wrap(Some(3)),
        );
    });
    stroke_box.expect("示例里插入了第二块")
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-border", "control-border-summary");

    let d = demo.clone();
    p.example("border-basic", "border-example-basic", |ex| {
        let stroke_box = basic_example(ex);
        d.borrow_mut().stroke_box = Some(stroke_box);
        let output = ex.output("border-output");
        d.borrow_mut().output = Some(output);
        ex.options(|o| {
            let thick = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "border-option-stroke",
            )));
            let pad = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                "border-option-padding",
            )));
            d.borrow_mut().thick = Some(thick);
            d.borrow_mut().pad = Some(pad);
        });
        ex.source(snippet(include_str!("border.rs"), "border-basic"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow();
        let Some(stroke_box) = state.stroke_box else {
            return;
        };
        let Some(toggled) = action.downcast_ref::<CheckToggled>() else {
            return;
        };
        if Some(from) == state.thick {
            let thickness = if toggled.0 == CheckState::Checked {
                3.0
            } else {
                1.0
            };
            tree.edit::<Border, _>(stroke_box, |border, ctx| {
                border.stroke = Some((ThemeColor::Divider.into(), thickness));
                ctx.invalidate_measure();
            });
        } else if Some(from) == state.pad {
            let padding = if toggled.0 == CheckState::Checked {
                24.0
            } else {
                12.0
            };
            tree.edit::<Border, _>(stroke_box, |border, ctx| {
                border.padding = Insets::all(padding);
                ctx.invalidate_measure();
            });
        } else {
            return;
        }
        let border = tree.get::<Border>(stroke_box);
        let thickness = border.and_then(|b| b.stroke.map(|(_, t)| t)).unwrap_or(1.0);
        let padding = border.map(|b| b.padding.left).unwrap_or(12.0);
        let mut args = kanesumi_i18n::FluentArgs::new();
        args.set("stroke", thickness as i64);
        args.set("padding", padding as i64);
        set_output(
            tree,
            state.output,
            kanesumi_i18n::tr_args("border-output", &args),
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

    /// 三块示例同排；两个选项分别改描边与内边距，输出行报当前值。
    #[test]
    fn options_change_stroke_and_padding() {
        let (mut h, demo, shared) = harness();
        let (stroke_box, thick, pad, output) = {
            let d = demo.borrow();
            (
                d.stroke_box.unwrap(),
                d.thick.unwrap(),
                d.pad.unwrap(),
                d.output.unwrap(),
            )
        };
        assert_eq!(
            h.tree.get::<Border>(stroke_box).unwrap().padding,
            Insets::all(12.0)
        );
        assert_eq!(
            h.tree.get::<Border>(stroke_box).unwrap().stroke,
            Some((ThemeColor::Divider.into(), 1.0))
        );

        h.click_at(h.rect(thick).center());
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree.get::<Border>(stroke_box).unwrap().stroke,
            Some((ThemeColor::Divider.into(), 3.0)),
            "勾选后描边 3 px"
        );
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            kanesumi_i18n::tr_args("border-output", &{
                let mut args = kanesumi_i18n::FluentArgs::new();
                args.set("stroke", 3i64);
                args.set("padding", 12i64);
                args
            })
        );

        h.click_at(h.rect(pad).center());
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree.get::<Border>(stroke_box).unwrap().padding,
            Insets::all(24.0),
            "勾选后内边距 24 px"
        );
    }

    /// 三块在同一行（横排容器）；第二块的内容列随内边距移动。
    #[test]
    fn samples_sit_in_one_row() {
        let (mut h, demo, _shared) = harness();
        let stroke_box = demo.borrow().stroke_box.unwrap();
        let inner = h.tree.children(stroke_box)[0];
        let before = h.rect(inner);
        assert_eq!(
            before.origin.x - h.rect(stroke_box).origin.x,
            12.0,
            "内容列从内边距 12 起"
        );
        h.tree.edit::<Border, _>(stroke_box, |border, ctx| {
            border.padding = Insets::all(24.0);
            ctx.invalidate_measure();
        });
        h.frame();
        assert_eq!(
            h.rect(inner).origin.x - h.rect(stroke_box).origin.x,
            24.0,
            "内边距 24 后内容列右移"
        );
    }
}
