// app_bar_toggle_button.rs —— AppBarToggleButton 页（dn-1a）。参 CONTROL_SPEC §65。
//
// 基准 `winui2_gallery.tsv` 的 AppBarToggleButton 是 4 个示例，照
// `microsoft/WinUI-Gallery@820a8e9` 的 `AppBarToggleButtonPage.xaml`：
// 符号图标 / 位图图标 / 字体图标 / 三态路径图标。第 4 例 `IsThreeState=True`，
// 点击按「未选 → 选中 → 不确定」循环，输出行显示当前态。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{AppBarIcon, AppBarToggleChanged, MetroAppBarToggleButton, Symbol};
use kanesumi_harness::element::WidgetId;

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::pages::app_bar_button::PATH_ICON_SVG;
use crate::source::snippet;

#[derive(Default)]
pub struct AppBarToggleDemo {
    pub symbol: Option<WidgetId>,
    pub symbol_output: Option<WidgetId>,
    pub bitmap: Option<WidgetId>,
    pub bitmap_output: Option<WidgetId>,
    pub font: Option<WidgetId>,
    pub font_output: Option<WidgetId>,
    pub three_state: Option<WidgetId>,
    pub three_state_output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<AppBarToggleDemo>>;

// [example:app-bar-toggle-button-symbol]
fn symbol_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroAppBarToggleButton::new(Symbol::Shuffle, "SymbolIcon"))
}
// [/example]

// [example:app-bar-toggle-button-bitmap]
fn bitmap_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let icon = kanesumi_canvas::icon::rasterize_svg_bytes(
        include_bytes!("../../assets/icons/share.svg"),
        32,
    )
    .expect("share.svg 应可光栅化");
    ex.content(MetroAppBarToggleButton::with_icon(
        AppBarIcon::Bitmap(icon),
        "BitmapIcon",
    ))
}
// [/example]

// [example:app-bar-toggle-button-font]
fn font_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroAppBarToggleButton::with_icon(
        AppBarIcon::Glyph('Σ'),
        "FontIcon",
    ))
}
// [/example]

// [example:app-bar-toggle-button-three-state]
fn three_state_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let icon = kanesumi_canvas::icon::rasterize_svg_bytes(PATH_ICON_SVG, 32)
        .expect("PathIcon 的内联 SVG 应可光栅化");
    ex.content(
        MetroAppBarToggleButton::with_icon(AppBarIcon::Bitmap(icon), "PathIcon")
            .with_three_state(true),
    )
}
// [/example]

pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header(
        "control-app-bar-toggle-button",
        "control-app-bar-toggle-button-summary",
    );

    let d = demo.clone();
    p.example(
        "app-bar-toggle-button-symbol",
        "app-bar-toggle-button-example-symbol",
        |ex| {
            let button = symbol_example(ex);
            d.borrow_mut().symbol = Some(button);
            let output = ex.output("app-bar-toggle-button-output-symbol");
            d.borrow_mut().symbol_output = Some(output);
            ex.source(snippet(
                include_str!("app_bar_toggle_button.rs"),
                "app-bar-toggle-button-symbol",
            ));
        },
    );

    let d = demo.clone();
    p.example(
        "app-bar-toggle-button-bitmap",
        "app-bar-toggle-button-example-bitmap",
        |ex| {
            let button = bitmap_example(ex);
            d.borrow_mut().bitmap = Some(button);
            let output = ex.output("app-bar-toggle-button-output-bitmap");
            d.borrow_mut().bitmap_output = Some(output);
            ex.source(snippet(
                include_str!("app_bar_toggle_button.rs"),
                "app-bar-toggle-button-bitmap",
            ));
        },
    );

    let d = demo.clone();
    p.example(
        "app-bar-toggle-button-font",
        "app-bar-toggle-button-example-font",
        |ex| {
            let button = font_example(ex);
            d.borrow_mut().font = Some(button);
            let output = ex.output("app-bar-toggle-button-output-font");
            d.borrow_mut().font_output = Some(output);
            ex.source(snippet(
                include_str!("app_bar_toggle_button.rs"),
                "app-bar-toggle-button-font",
            ));
        },
    );

    let d = demo.clone();
    p.example(
        "app-bar-toggle-button-three-state",
        "app-bar-toggle-button-example-three-state",
        |ex| {
            let button = three_state_example(ex);
            d.borrow_mut().three_state = Some(button);
            let output = ex.output("app-bar-toggle-button-output-three-state");
            d.borrow_mut().three_state_output = Some(output);
            ex.source(snippet(
                include_str!("app_bar_toggle_button.rs"),
                "app-bar-toggle-button-three-state",
            ));
        },
    );

    p.on_action(move |tree, from, action| {
        let Some(changed) = action.downcast_ref::<AppBarToggleChanged>() else {
            return;
        };
        let state = demo.borrow();
        let (button, output) = if Some(from) == state.symbol {
            (state.symbol, state.symbol_output)
        } else if Some(from) == state.bitmap {
            (state.bitmap, state.bitmap_output)
        } else if Some(from) == state.font {
            (state.font, state.font_output)
        } else if Some(from) == state.three_state {
            (state.three_state, state.three_state_output)
        } else {
            return;
        };
        if button != Some(from) {
            return;
        }
        let key = match changed.checked {
            Some(true) => "app-bar-toggle-button-state-checked",
            Some(false) => "app-bar-toggle-button-state-unchecked",
            None => "app-bar-toggle-button-state-indeterminate",
        };
        set_output(tree, output, kanesumi_i18n::tr(key));
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroExpander;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Label;
    use kanesumi_harness::element::{Tree, WidgetId};

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(1000.0, 2200.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    fn count_expanders(tree: &Tree, id: WidgetId) -> usize {
        let mut n = usize::from(tree.get::<MetroExpander>(id).is_some());
        for child in tree.children(id) {
            n += count_expanders(tree, *child);
        }
        n
    }

    fn output_text(h: &TestHarness, id: Option<WidgetId>) -> String {
        h.tree
            .get::<Label>(id.expect("输出行"))
            .unwrap()
            .text
            .clone()
    }

    #[test]
    fn page_has_four_examples() {
        let (h, _demo, _shared) = harness();
        assert_eq!(count_expanders(&h.tree, h.root()), 4);
    }

    #[test]
    fn click_reports_checked_and_unchecked() {
        let (mut h, demo, shared) = harness();
        let (button, output) = {
            let d = demo.borrow();
            (d.symbol.unwrap(), d.symbol_output)
        };
        h.click(button);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(output_text(&h, output), "已选中");
        h.click(button);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(output_text(&h, output), "未选中");
    }

    #[test]
    fn three_state_cycles_through_indeterminate() {
        let (mut h, demo, shared) = harness();
        let (button, output) = {
            let d = demo.borrow();
            (d.three_state.unwrap(), d.three_state_output)
        };
        h.click(button);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(output_text(&h, output), "已选中");
        h.click(button);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(output_text(&h, output), "不确定");
        h.click(button);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(output_text(&h, output), "已选中");
    }
}
