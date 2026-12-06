// calendar_date_picker.rs —— CalendarDatePicker 页（dg-5d）。参 CONTROL_SPEC §46。
//
// 三个示例取规范里的主要变体：已选日期（打开弹层拾取）、未选占位、禁用态。
// 选项栏把基本示例改成占位 / 禁用，改了立即生效（宽度与可交互性都变）。示例代码用
// `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, Date, DatePicked, MetroCalendarDatePicker, MetroCheckBox,
};
use kanesumi_harness::element::WidgetId;

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 「今天」固定为页面示例日期（§46：控件不读系统时钟）。
pub const TODAY: Date = Date::new(2026, 12, 4);

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct CalendarPickerDemo {
    /// 第一个示例的选择器。
    pub picker: Option<WidgetId>,
    /// 「未选」选项。
    pub empty: Option<WidgetId>,
    /// 「禁用」选项。
    pub disabled: Option<WidgetId>,
    /// 输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<CalendarPickerDemo>>;

fn cn(date: Date) -> String {
    format!("{}年{}月{}日", date.year, date.month, date.day)
}

// [example:calendar-date-picker-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroCalendarDatePicker::new(TODAY).with_selected(Date::new(2026, 12, 18)))
}
// [/example]

// [example:calendar-date-picker-placeholder]
fn placeholder_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroCalendarDatePicker::new(TODAY))
}
// [/example]

// [example:calendar-date-picker-disabled]
fn disabled_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroCalendarDatePicker::new(TODAY).with_selected(Date::new(2026, 12, 18)))
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header(
        "control-calendar-date-picker",
        "control-calendar-date-picker-summary",
    );

    let d = demo.clone();
    p.example(
        "calendar-date-picker-basic",
        "calendar-date-picker-example-basic",
        |ex| {
            let picker = basic_example(ex);
            d.borrow_mut().picker = Some(picker);
            d.borrow_mut().output = Some(ex.output("calendar-date-picker-output-picked"));
            ex.options(|o| {
                let empty = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                    "calendar-date-picker-option-empty",
                )));
                let disabled = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                    "calendar-date-picker-option-disabled",
                )));
                let mut state = d.borrow_mut();
                state.empty = Some(empty);
                state.disabled = Some(disabled);
            });
            ex.source(snippet(
                include_str!("calendar_date_picker.rs"),
                "calendar-date-picker-basic",
            ));
        },
    );

    p.example(
        "calendar-date-picker-placeholder",
        "calendar-date-picker-example-placeholder",
        |ex| {
            let _ = placeholder_example(ex);
            ex.source(snippet(
                include_str!("calendar_date_picker.rs"),
                "calendar-date-picker-placeholder",
            ));
        },
    );

    let mut disabled_picker = None;
    p.example(
        "calendar-date-picker-disabled",
        "calendar-date-picker-example-disabled",
        |ex| {
            disabled_picker = Some(disabled_example(ex));
            ex.source(snippet(
                include_str!("calendar_date_picker.rs"),
                "calendar-date-picker-disabled",
            ));
        },
    );
    if let Some(id) = disabled_picker {
        p.tree().set_enabled(id, false);
    }

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow();
        let Some(picker) = state.picker else { return };
        if let Some(toggled) = action.downcast_ref::<CheckToggled>() {
            let checked = toggled.0 == CheckState::Checked;
            if Some(from) == state.empty {
                tree.edit::<MetroCalendarDatePicker, _>(picker, |view, ctx| {
                    view.selected = if checked {
                        None
                    } else {
                        Some(Date::new(2026, 12, 18))
                    };
                    ctx.invalidate_measure();
                });
            } else if Some(from) == state.disabled {
                tree.set_enabled(picker, !checked);
            }
        } else if let Some(picked) = action.downcast_ref::<DatePicked>()
            && picked.owner == picker
        {
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("calendar-date-picker-output-picked", &{
                    let mut args = kanesumi_i18n::FluentArgs::new();
                    args.set("date", cn(picked.date));
                    args
                }),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::{MetroCalendarDatePicker, MetroCalendarView};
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

    /// 未选选项：文本变占位、宽度收缩、`selected` 清空；再点恢复。
    #[test]
    fn empty_option_changes_text_and_width() {
        let (mut h, demo, shared) = harness();
        let (picker, empty) = {
            let d = demo.borrow();
            (d.picker.unwrap(), d.empty.unwrap())
        };
        let wide = h.rect(picker).size.width;
        assert_eq!(
            h.tree
                .get::<MetroCalendarDatePicker>(picker)
                .unwrap()
                .display_text(),
            "2026年12月18日"
        );

        h.click_at(h.rect(empty).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let view = h.tree.get::<MetroCalendarDatePicker>(picker).unwrap();
        assert_eq!(view.selected, None);
        assert_eq!(view.display_text(), "选择日期");
        assert!(
            h.rect(picker).size.width < wide,
            "占位文本更短，触发器应变窄"
        );

        h.click_at(h.rect(empty).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(
            h.tree
                .get::<MetroCalendarDatePicker>(picker)
                .unwrap()
                .display_text(),
            "2026年12月18日"
        );
    }

    /// 点触发器开弹层；点日格 → DatePicked 写输出并关闭弹层。
    #[test]
    fn popup_pick_reports_and_closes() {
        let (mut h, demo, shared) = harness();
        let (picker, output) = {
            let d = demo.borrow();
            (d.picker.unwrap(), d.output.unwrap())
        };
        h.click(picker);
        h.frame();
        let popup = h.tree.popups().next().expect("点击打开日历弹层");
        let target = Date::new(2026, 12, 20);
        // 复用同月同日历的纯几何：面板里就是 `MetroCalendarView`（§46）。
        let geom = MetroCalendarView::new(TODAY).with_selected(Date::new(2026, 12, 18));
        let cell = geom
            .day_rect(h.rect(popup), target)
            .expect("日格在面板内")
            .center();
        h.click_at(cell);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "已选择：2026年12月20日"
        );
        assert!(h.tree.popups().next().is_none(), "选中后弹层关闭");
    }

    /// 禁用选项：触发器不再打开弹层。
    #[test]
    fn disabled_option_blocks_popup() {
        let (mut h, demo, shared) = harness();
        let (picker, disabled) = {
            let d = demo.borrow();
            (d.picker.unwrap(), d.disabled.unwrap())
        };
        h.click_at(h.rect(disabled).center());
        test_support::dispatch(&mut h, &shared);
        h.click(picker);
        assert!(h.tree.popups().next().is_none(), "禁用后不打开弹层");
    }
}
