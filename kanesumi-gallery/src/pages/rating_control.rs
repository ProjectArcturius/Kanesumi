// rating_control.rs —— RatingControl 页（dg-5a）。参 CONTROL_SPEC §24。
//
// 四个示例取规范里的取值形态：整星、小数（半星裁剪）、只读展示、十星制。
// 选项栏的「只读」「允许清除」改第一个示例的 `is_read_only` / `is_clear_enabled`。
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    CheckState, CheckToggled, MetroCheckBox, MetroRatingControl, RatingValueChanged,
};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::WidgetId;
use kanesumi_harness::element::widgets::Label;

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct RatingControlDemo {
    /// 第一个示例的评分控件（两个选项都改它）。
    pub rating: Option<WidgetId>,
    pub readonly: Option<WidgetId>,
    pub clear: Option<WidgetId>,
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<RatingControlDemo>>;

// [example:rating-control-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut rating = MetroRatingControl::new();
    rating.value = 3.0;
    ex.content(rating)
}
// [/example]

// [example:rating-control-half]
fn half_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut rating = MetroRatingControl::new();
    rating.value = 3.5;
    ex.content(rating)
}
// [/example]

// [example:rating-control-readonly]
fn readonly_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut rating = MetroRatingControl::new();
    rating.value = 4.2;
    rating.is_read_only = true;
    ex.content_stack(|tree, col| {
        tree.insert(col, rating);
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("rating-control-caption-average"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
    })
}
// [/example]

// [example:rating-control-max]
fn max_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let mut rating = MetroRatingControl::new();
    rating.max_rating = 10;
    rating.value = 8.0;
    ex.content(rating)
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 评分值的展示串：整数不带小数点（3 而不是 3.0），小数保留一位。
fn value_text(value: f64) -> String {
    if (value.fract()).abs() < f64::EPSILON {
        format!("{}", value as i64)
    } else {
        format!("{value:.1}")
    }
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-rating-control", "control-rating-control-summary");

    let d = demo.clone();
    p.example(
        "rating-control-basic",
        "rating-control-example-basic",
        |ex| {
            let id = basic_example(ex);
            d.borrow_mut().rating = Some(id);
            let output = ex.output("rating-control-output-value");
            d.borrow_mut().output = Some(output);
            ex.options(|o| {
                let ro = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                    "rating-control-option-readonly",
                )));
                let clear = o.add(MetroCheckBox::new(kanesumi_i18n::tr(
                    "rating-control-option-clear",
                )));
                d.borrow_mut().readonly = Some(ro);
                d.borrow_mut().clear = Some(clear);
            });
            ex.source(snippet(
                include_str!("rating_control.rs"),
                "rating-control-basic",
            ));
        },
    );

    p.example("rating-control-half", "rating-control-example-half", |ex| {
        let _ = half_example(ex);
        ex.source(snippet(
            include_str!("rating_control.rs"),
            "rating-control-half",
        ));
    });

    p.example(
        "rating-control-readonly",
        "rating-control-example-readonly",
        |ex| {
            let _ = readonly_example(ex);
            ex.source(snippet(
                include_str!("rating_control.rs"),
                "rating-control-readonly",
            ));
        },
    );

    p.example("rating-control-max", "rating-control-example-max", |ex| {
        let _ = max_example(ex);
        ex.source(snippet(
            include_str!("rating_control.rs"),
            "rating-control-max",
        ));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow_mut();
        if let Some(toggled) = action.downcast_ref::<CheckToggled>() {
            let checked = toggled.0 == CheckState::Checked;
            if Some(from) == state.readonly {
                if let Some(rating) = state.rating {
                    tree.edit::<MetroRatingControl, _>(rating, |rating, ctx| {
                        rating.is_read_only = checked;
                        rating.hover_value = None;
                        ctx.invalidate_paint();
                    });
                }
            } else if Some(from) == state.clear
                && let Some(rating) = state.rating
            {
                tree.edit::<MetroRatingControl, _>(rating, |rating, ctx| {
                    rating.is_clear_enabled = checked;
                    ctx.invalidate_paint();
                });
            }
        } else if let Some(RatingValueChanged(value)) = action.downcast_ref::<RatingValueChanged>()
            && Some(from) == state.rating
        {
            let mut args = kanesumi_i18n::FluentArgs::new();
            args.set("value", value_text(*value));
            set_output(
                tree,
                state.output,
                kanesumi_i18n::tr_args("rating-control-output-value", &args),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroRatingControl;
    use kanesumi_core::Point;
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

    /// 第 k 颗星的中心（1 基），按控件自己的星格几何取。
    fn star_center(h: &TestHarness, id: WidgetId, k: usize) -> Point {
        h.tree
            .get::<MetroRatingControl>(id)
            .expect("rating")
            .star_rect(h.rect(id), k)
            .center()
    }

    fn value(h: &TestHarness, id: WidgetId) -> f64 {
        h.tree.get::<MetroRatingControl>(id).unwrap().value
    }

    #[test]
    fn readonly_and_clear_options_change_rating_behavior() {
        let (mut h, demo, shared) = harness();
        let (rating, readonly, clear, output) = {
            let d = demo.borrow();
            (
                d.rating.unwrap(),
                d.readonly.unwrap(),
                d.clear.unwrap(),
                d.output.unwrap(),
            )
        };
        assert_eq!(value(&h, rating), 3.0);

        // 只读：点第 5 星无效。
        h.click_at(h.rect(readonly).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(
            h.tree
                .get::<MetroRatingControl>(rating)
                .unwrap()
                .is_read_only
        );
        let point = star_center(&h, rating, 5);
        h.click_at(point);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(value(&h, rating), 3.0, "只读时点击不应改值");

        // 取消只读：点第 4 星 → 4，输出行显形。
        h.click_at(h.rect(readonly).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(
            !h.tree
                .get::<MetroRatingControl>(rating)
                .unwrap()
                .is_read_only
        );
        let point = star_center(&h, rating, 4);
        h.click_at(point);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(value(&h, rating), 4.0);
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "当前评分：4");

        // 允许清除：再点第 4 星（当前值）→ 0。
        h.click_at(h.rect(clear).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert!(
            h.tree
                .get::<MetroRatingControl>(rating)
                .unwrap()
                .is_clear_enabled
        );
        let point = star_center(&h, rating, 4);
        h.click_at(point);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(value(&h, rating), 0.0, "可清除时点当前值星清零");
        assert_eq!(h.tree.get::<Label>(output).unwrap().text, "当前评分：0");
    }
}
