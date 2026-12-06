// color_picker.rs —— ColorPicker 页（dg-5a）。参 CONTROL_SPEC §29。
//
// 三个示例：基本用法（含色板，选项栏可收起色板）、仅滑轨（Spectrum 隐藏时预览块 44 高）、
// 半透明颜色（A 通道）。示例代码用 `// [example:<id>]` 标记，页面「源代码」块由
// `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{CheckState, CheckToggled, ColorChanged, MetroCheckBox, MetroColorPicker};
use kanesumi_core::{Color, ThemeColor};
use kanesumi_harness::element::widgets::Label;
use kanesumi_harness::element::{LayoutProps, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct ColorPickerDemo {
    /// 第一个示例的选择器（「显示色板」选项与颜色输出都认它）。
    pub picker: Option<WidgetId>,
    pub option: Option<WidgetId>,
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<ColorPickerDemo>>;

/// 品牌蓝：与主题强调色同源，示例不另写一份色值。
fn brand(theme: &kanesumi_core::MetroTheme) -> Color {
    theme.colors.primary
}

/// §29 垂直朝向宽 312。控件自身不约束最大宽（Auto → Stretch，参报告「控件问题」），
/// 示例按规范给出宽度，否则会被示例区的列 Stack 拉到整槽宽。
fn picker_props() -> LayoutProps {
    LayoutProps::default().with_width(Some(312.0))
}

// [example:color-picker-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_with(picker_props(), MetroColorPicker::new())
}
// [/example]

// [example:color-picker-sliders]
fn sliders_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut picker = MetroColorPicker::new();
    picker.show_spectrum = false;
    picker.color = brand(ex.theme());
    ex.content_with(picker_props(), picker)
}
// [/example]

// [example:color-picker-alpha]
fn alpha_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut picker = MetroColorPicker::new();
    picker.show_spectrum = false;
    picker.color = brand(&theme).with_alpha(0.6);
    ex.content_stack(|tree, col| {
        tree.insert_with(col, picker, picker_props());
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("color-picker-caption-alpha"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
    })
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-color-picker", "control-color-picker-summary");

    let d = demo.clone();
    p.example("color-picker-basic", "color-picker-example-basic", |ex| {
        let id = basic_example(ex);
        d.borrow_mut().picker = Some(id);
        let output = ex.output("color-picker-output-hex");
        d.borrow_mut().output = Some(output);
        ex.options(|o| {
            let cb = o.add(
                MetroCheckBox::new(kanesumi_i18n::tr("color-picker-option-spectrum"))
                    .with_checked(true),
            );
            d.borrow_mut().option = Some(cb);
        });
        ex.source(snippet(
            include_str!("color_picker.rs"),
            "color-picker-basic",
        ));
    });

    p.example(
        "color-picker-sliders",
        "color-picker-example-sliders",
        |ex| {
            let _ = sliders_example(ex);
            ex.source(snippet(
                include_str!("color_picker.rs"),
                "color-picker-sliders",
            ));
        },
    );

    p.example("color-picker-alpha", "color-picker-example-alpha", |ex| {
        let _ = alpha_example(ex);
        ex.source(snippet(
            include_str!("color_picker.rs"),
            "color-picker-alpha",
        ));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.option
        {
            let show = toggled.0 == CheckState::Checked;
            if let Some(picker) = state.picker {
                tree.edit::<MetroColorPicker, _>(picker, |picker, ctx| {
                    picker.show_spectrum = show;
                    ctx.invalidate_measure();
                });
            }
        } else if action.downcast_ref::<ColorChanged>().is_some() && Some(from) == state.picker {
            let hex = tree
                .get::<MetroColorPicker>(from)
                .map(MetroColorPicker::hex)
                .unwrap_or_default();
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("hex", hex);
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("color-picker-output-hex", &args),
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
    fn spectrum_option_changes_height_and_state() {
        let (mut h, demo, shared) = harness();
        let (picker, option, _output) = {
            let d = demo.borrow();
            (d.picker.unwrap(), d.option.unwrap(), d.output.unwrap())
        };

        assert!(
            h.tree
                .get::<MetroColorPicker>(picker)
                .unwrap()
                .show_spectrum,
            "选项初值 = 勾选（含色板）"
        );
        // §29 垂直朝向宽 312：页面显式定宽（控件自身 Auto → Stretch，参报告「控件问题」）。
        assert_eq!(h.rect(picker).size.width, 312.0, "示例按 §29 定宽 312");
        let with_spectrum = h.rect(picker).size.height;

        // 取消「显示色板」→ show_spectrum 关闭、量测高度少一块色板。
        h.click_at(h.rect(option).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(
            !h.tree
                .get::<MetroColorPicker>(picker)
                .unwrap()
                .show_spectrum
        );
        let without_spectrum = h.rect(picker).size.height;
        assert!(
            without_spectrum < with_spectrum,
            "收起色板后应更矮：{with_spectrum} → {without_spectrum}"
        );
        assert!(
            (with_spectrum - without_spectrum - 200.0).abs() < 0.5,
            "色板是 200 见方（§29）：差值 {}",
            with_spectrum - without_spectrum
        );

        // 勾回 → 恢复色板与高度。
        h.click_at(h.rect(option).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(
            h.tree
                .get::<MetroColorPicker>(picker)
                .unwrap()
                .show_spectrum
        );
        assert!((h.rect(picker).size.height - with_spectrum).abs() < 0.5);
    }

    /// 拖滑轨（公开 `ColorChanged`）→ 页面输出行显示新 hex。
    #[test]
    fn dragging_a_slider_reports_hex() {
        let (mut h, demo, shared) = harness();
        let (picker, output) = {
            let d = demo.borrow();
            (d.picker.unwrap(), d.output.unwrap())
        };
        let before = h.tree.get::<MetroColorPicker>(picker).unwrap().hex();
        let rect = h.rect(picker);
        // 滑轨区（公开 `slider_rect`）：左侧 28 px 是通道标签，轨道从 +28 到右缘。
        let slider = h
            .tree
            .get::<MetroColorPicker>(picker)
            .unwrap()
            .slider_rect(rect, 0);
        let track_x = slider.origin.x + 28.0;
        let track_w = (slider.right() - track_x).max(1.0);
        // 轨道 80% 处：红色通道必然不同于默认强调色。
        let x = track_x + track_w * 0.8;
        h.click_at(kanesumi_core::Point::new(x, slider.center().y));
        test_support::dispatch(&mut h, &shared);
        let after = h.tree.get::<MetroColorPicker>(picker).unwrap().hex();
        assert_ne!(before, after, "拖 R 滑轨应改颜色");
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            format!("当前颜色：{after}")
        );
    }
}
