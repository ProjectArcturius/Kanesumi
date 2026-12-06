// calendar_view.rs —— CalendarView 页（dg-5d）。参 CONTROL_SPEC §45。
//
// 三个示例取规范里的主要变体：月视图（今天 / 选中 / 点击）、年与十年视图、周起始日。
// 选项栏改周起始日、显示模式与今天高亮，改了立即生效。示例代码用
// `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CalendarDisplayMode, CheckState, CheckToggled, Date, DateSelected, MetroCalendarView,
    MetroCheckBox, MetroRadioButtons, RadioSelectionChanged,
};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::widgets::{Label, Stack};
use kanesumi_harness::element::{LayoutProps, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 「今天」固定为页面示例日期（控件不读系统时钟，§45 Kanesumi 适配）。
pub const TODAY: Date = Date::new(2026, 12, 4);

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct CalendarViewDemo {
    /// 第一个示例的日历。
    pub view: Option<WidgetId>,
    /// 「周起始日」单选组。
    pub week_start: Option<WidgetId>,
    /// 「显示模式」单选组。
    pub mode: Option<WidgetId>,
    /// 「高亮今天」选项。
    pub today: Option<WidgetId>,
    /// 输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<CalendarViewDemo>>;

/// 日历固定 280×318（§45 视图固有尺寸）；不钉宽会被默认 Stretch 拉成整行。
fn sized() -> LayoutProps {
    LayoutProps::default()
        .with_width(Some(280.0))
        .with_height(Some(318.0))
}

fn calendar(selected: Date) -> MetroCalendarView {
    MetroCalendarView::new(TODAY).with_selected(selected)
}

fn cn(date: Date) -> String {
    format!("{}年{}月{}日", date.year, date.month, date.day)
}

// [example:calendar-view-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_with(sized(), calendar(Date::new(2026, 12, 18)))
}
// [/example]

// [example:calendar-view-modes]
fn modes_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(8.0));
        for (mode, title) in [
            (CalendarDisplayMode::Year, "年视图（12 个月）"),
            (CalendarDisplayMode::Decade, "十年视图（12 年）"),
        ] {
            let cell = tree.insert(row, Stack::column().with_spacing(4.0));
            let mut view = calendar(Date::new(2026, 12, 18));
            view.display_mode = mode;
            tree.insert_with(cell, view, sized());
            tree.insert(cell, Label::new(title).color(ThemeColor::OnSurfaceVariant));
        }
    })
}
// [/example]

// [example:calendar-view-week-start]
fn week_start_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(8.0));
        for (start, title) in [(0, "周一开头"), (6, "周日开头")] {
            let cell = tree.insert(row, Stack::column().with_spacing(4.0));
            tree.insert_with(
                cell,
                calendar(Date::new(2026, 12, 6)).with_week_start(start),
                sized(),
            );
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
    p.header("control-calendar-view", "control-calendar-view-summary");

    let d = demo.clone();
    p.example("calendar-view-basic", "calendar-view-example-basic", |ex| {
        let view = basic_example(ex);
        d.borrow_mut().view = Some(view);
        d.borrow_mut().output = Some(ex.output("calendar-view-output-selected"));
        ex.options(|o| {
            let mut week_start = MetroRadioButtons::new(vec![
                kanesumi_i18n::tr("calendar-view-monday"),
                kanesumi_i18n::tr("calendar-view-sunday"),
            ]);
            week_start.header = kanesumi_i18n::tr("calendar-view-week-start");
            week_start.selected_index = Some(0);
            let week = o.add(week_start);
            let mut mode = MetroRadioButtons::new(vec![
                kanesumi_i18n::tr("calendar-view-month"),
                kanesumi_i18n::tr("calendar-view-year"),
                kanesumi_i18n::tr("calendar-view-decade"),
            ]);
            mode.header = kanesumi_i18n::tr("calendar-view-display-mode");
            mode.selected_index = Some(0);
            let mode = o.add(mode);
            let today = o.add(
                MetroCheckBox::new(kanesumi_i18n::tr("calendar-view-option-today"))
                    .with_checked(true),
            );
            let mut state = d.borrow_mut();
            state.week_start = Some(week);
            state.mode = Some(mode);
            state.today = Some(today);
        });
        ex.source(snippet(
            include_str!("calendar_view.rs"),
            "calendar-view-basic",
        ));
    });

    p.example("calendar-view-modes", "calendar-view-example-modes", |ex| {
        let _ = modes_example(ex);
        ex.source(snippet(
            include_str!("calendar_view.rs"),
            "calendar-view-modes",
        ));
    });

    p.example(
        "calendar-view-week-start",
        "calendar-view-example-week-start",
        |ex| {
            let _ = week_start_example(ex);
            ex.source(snippet(
                include_str!("calendar_view.rs"),
                "calendar-view-week-start",
            ));
        },
    );

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow();
        let Some(id) = state.view else { return };
        if let Some(changed) = action.downcast_ref::<RadioSelectionChanged>() {
            if Some(from) == state.week_start {
                let start = [0, 6][changed.0.min(1)];
                tree.edit::<MetroCalendarView, _>(id, |view, ctx| {
                    view.week_start = start;
                    ctx.invalidate_paint();
                });
            } else if Some(from) == state.mode {
                let mode = [
                    CalendarDisplayMode::Month,
                    CalendarDisplayMode::Year,
                    CalendarDisplayMode::Decade,
                ][changed.0.min(2)];
                tree.edit::<MetroCalendarView, _>(id, |view, ctx| {
                    view.display_mode = mode;
                    ctx.invalidate_paint();
                });
            }
        } else if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.today
        {
            let checked = toggled.0 == CheckState::Checked;
            tree.edit::<MetroCalendarView, _>(id, |view, ctx| {
                view.today = if checked { Some(TODAY) } else { None };
                ctx.invalidate_paint();
            });
        } else if let Some(DateSelected(date)) = action.downcast_ref::<DateSelected>()
            && from == id
        {
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("calendar-view-output-selected", &{
                    let mut args = kanesumi_i18n::FluentArgs::new();
                    args.set("date", cn(*date));
                    args
                }),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::{CalendarDisplayMode, MetroCalendarView, MetroRadioButtons};
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Label;

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(900.0, 2200.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    fn click_radio(h: &mut TestHarness, id: WidgetId, index: usize) {
        let rects = {
            let radio = h.tree.get::<MetroRadioButtons>(id).unwrap();
            let (_, rects) = radio.layout(&h.engine, h.rect(id));
            rects
        };
        h.click_at(rects[index].center());
    }

    /// 周起始日：周日开头把周日从第 7 列移到第 1 列；显示模式切到年视图。
    #[test]
    fn week_start_and_mode_options_change_view() {
        let (mut h, demo, shared) = harness();
        let (view, week, mode) = {
            let d = demo.borrow();
            (d.view.unwrap(), d.week_start.unwrap(), d.mode.unwrap())
        };
        let sunday = Date::new(2026, 12, 6);
        let before = h
            .tree
            .get::<MetroCalendarView>(view)
            .unwrap()
            .day_rect(h.rect(view), sunday)
            .expect("周日在月视图内");
        assert_eq!(h.tree.get::<MetroCalendarView>(view).unwrap().week_start, 0);

        click_radio(&mut h, week, 1);
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let after = h
            .tree
            .get::<MetroCalendarView>(view)
            .unwrap()
            .day_rect(h.rect(view), sunday)
            .expect("周日在月视图内");
        assert_eq!(h.tree.get::<MetroCalendarView>(view).unwrap().week_start, 6);
        assert!(
            (before.origin.x - after.origin.x - 6.0 * 40.0).abs() <= 0.5,
            "周日从第 7 列移到第 1 列：{before:?} → {after:?}"
        );

        click_radio(&mut h, mode, 1);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree.get::<MetroCalendarView>(view).unwrap().display_mode,
            CalendarDisplayMode::Year
        );
    }

    /// 点日格 → DateSelected 写输出；今天高亮可关。
    #[test]
    fn day_click_and_today_option() {
        let (mut h, demo, shared) = harness();
        let (view, today, output) = {
            let d = demo.borrow();
            (d.view.unwrap(), d.today.unwrap(), d.output.unwrap())
        };
        let date = Date::new(2026, 12, 18);
        let cell = h
            .tree
            .get::<MetroCalendarView>(view)
            .unwrap()
            .day_rect(h.rect(view), date)
            .expect("日格在月视图内")
            .center();
        h.click_at(cell);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "已选择：2026年12月18日"
        );
        assert_eq!(
            h.tree.get::<MetroCalendarView>(view).unwrap().selected,
            Some(date)
        );

        h.click_at(h.rect(today).center());
        test_support::dispatch(&mut h, &shared);
        assert_eq!(h.tree.get::<MetroCalendarView>(view).unwrap().today, None);
    }
}
