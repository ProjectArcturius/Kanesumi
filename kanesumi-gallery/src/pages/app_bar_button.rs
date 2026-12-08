// app_bar_button.rs —— AppBarButton 页（dn-1a）。参 CONTROL_SPEC §65。
//
// 基准 `winui2_gallery.tsv` 的 AppBarButton 是 5 个示例，照
// `microsoft/WinUI-Gallery@820a8e9` 的 `AppBarButtonPage.xaml`：
// 符号图标 / 位图图标 / 字体图标 / 路径图标 / 键盘加速键。
// PathIcon 在 UWP 里是矢量路径；本库控件只吃已光栅化的 `Icon`，页面把路径
// 写成内联 SVG 再光栅化，走与 BitmapIcon 同一条管线（不新增依赖、不引入文件）。
// 每个示例只把 `AppBarButtonClicked` 写进输出行，不启动外部程序。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    AppBarButtonClicked, AppBarIcon, AppBarShortcut, MetroAppBarButton, Symbol,
};
use kanesumi_harness::element::WidgetId;
use kanesumi_harness::element::widgets::Label;

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// `PathIcon Data="F1 M 20,20L 24,10L 24,24L 5,24"` 的等价内联 SVG。
/// Toggle 页的三态示例复用同一份（两页展示的是同一个 UWP 路径图标）。
pub(crate) const PATH_ICON_SVG: &[u8] =
    br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">
<path d="M20 20 L24 10 L24 24 L5 24" fill="none" stroke="#000000" stroke-width="2"/>
</svg>"##;

#[derive(Default)]
pub struct AppBarButtonDemo {
    pub symbol: Option<WidgetId>,
    pub symbol_output: Option<WidgetId>,
    pub bitmap: Option<WidgetId>,
    pub bitmap_output: Option<WidgetId>,
    pub font: Option<WidgetId>,
    pub font_output: Option<WidgetId>,
    pub path: Option<WidgetId>,
    pub path_output: Option<WidgetId>,
    pub shortcut: Option<WidgetId>,
    pub shortcut_output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<AppBarButtonDemo>>;

// [example:app-bar-button-symbol]
fn symbol_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroAppBarButton::new(Symbol::Like, "SymbolIcon"))
}
// [/example]

// [example:app-bar-button-bitmap]
fn bitmap_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let icon = kanesumi_canvas::icon::rasterize_svg_bytes(
        include_bytes!("../../assets/icons/share.svg"),
        32,
    )
    .expect("share.svg 应可光栅化");
    ex.content(MetroAppBarButton::with_icon(
        AppBarIcon::Bitmap(icon),
        "BitmapIcon",
    ))
}
// [/example]

// [example:app-bar-button-font]
fn font_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(MetroAppBarButton::with_icon(
        AppBarIcon::Glyph('Σ'),
        "FontIcon",
    ))
}
// [/example]

// [example:app-bar-button-path]
fn path_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let icon = kanesumi_canvas::icon::rasterize_svg_bytes(PATH_ICON_SVG, 32)
        .expect("PathIcon 的内联 SVG 应可光栅化");
    ex.content(MetroAppBarButton::with_icon(
        AppBarIcon::Bitmap(icon),
        "PathIcon",
    ))
}
// [/example]

// [example:app-bar-button-shortcut]
fn shortcut_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(
        MetroAppBarButton::new(Symbol::Save, "Save").with_shortcut(AppBarShortcut::ctrl('s')),
    )
}
// [/example]

pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-app-bar-button", "control-app-bar-button-summary");

    let d = demo.clone();
    p.example(
        "app-bar-button-symbol",
        "app-bar-button-example-symbol",
        |ex| {
            let button = symbol_example(ex);
            d.borrow_mut().symbol = Some(button);
            let output = ex.output("app-bar-button-output-symbol");
            d.borrow_mut().symbol_output = Some(output);
            ex.source(snippet(
                include_str!("app_bar_button.rs"),
                "app-bar-button-symbol",
            ));
        },
    );

    let d = demo.clone();
    p.example(
        "app-bar-button-bitmap",
        "app-bar-button-example-bitmap",
        |ex| {
            let button = bitmap_example(ex);
            d.borrow_mut().bitmap = Some(button);
            let output = ex.output("app-bar-button-output-bitmap");
            d.borrow_mut().bitmap_output = Some(output);
            ex.source(snippet(
                include_str!("app_bar_button.rs"),
                "app-bar-button-bitmap",
            ));
        },
    );

    let d = demo.clone();
    p.example("app-bar-button-font", "app-bar-button-example-font", |ex| {
        let button = font_example(ex);
        d.borrow_mut().font = Some(button);
        let output = ex.output("app-bar-button-output-font");
        d.borrow_mut().font_output = Some(output);
        ex.source(snippet(
            include_str!("app_bar_button.rs"),
            "app-bar-button-font",
        ));
    });

    let d = demo.clone();
    p.example("app-bar-button-path", "app-bar-button-example-path", |ex| {
        let button = path_example(ex);
        d.borrow_mut().path = Some(button);
        let output = ex.output("app-bar-button-output-path");
        d.borrow_mut().path_output = Some(output);
        ex.source(snippet(
            include_str!("app_bar_button.rs"),
            "app-bar-button-path",
        ));
    });

    let d = demo.clone();
    p.example(
        "app-bar-button-shortcut",
        "app-bar-button-example-shortcut",
        |ex| {
            let button = shortcut_example(ex);
            d.borrow_mut().shortcut = Some(button);
            let output = ex.output("app-bar-button-output-shortcut");
            d.borrow_mut().shortcut_output = Some(output);
            let note_style = ex.theme().typography.body_small;
            ex.options(|o| {
                o.add(
                    Label::new(kanesumi_i18n::tr("app-bar-button-shortcut-hint"))
                        .style(note_style)
                        .color(kanesumi_core::ThemeColor::OnSurfaceVariant),
                );
            });
            ex.source(snippet(
                include_str!("app_bar_button.rs"),
                "app-bar-button-shortcut",
            ));
        },
    );

    p.on_action(move |tree, from, action| {
        if action.downcast_ref::<AppBarButtonClicked>().is_none() {
            return;
        }
        let state = demo.borrow();
        let (button, output, key) = if Some(from) == state.symbol {
            (
                state.symbol,
                state.symbol_output,
                "app-bar-button-output-symbol",
            )
        } else if Some(from) == state.bitmap {
            (
                state.bitmap,
                state.bitmap_output,
                "app-bar-button-output-bitmap",
            )
        } else if Some(from) == state.font {
            (state.font, state.font_output, "app-bar-button-output-font")
        } else if Some(from) == state.path {
            (state.path, state.path_output, "app-bar-button-output-path")
        } else if Some(from) == state.shortcut {
            (
                state.shortcut,
                state.shortcut_output,
                "app-bar-button-output-shortcut",
            )
        } else {
            return;
        };
        if button == Some(from) {
            set_output(tree, output, kanesumi_i18n::tr(key));
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroExpander;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Label;
    use kanesumi_harness::element::{Key, Modifiers, Tree, WidgetId};

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    const CTRL_S: Modifiers = Modifiers {
        ctrl: true,
        alt: false,
        shift: false,
        super_key: false,
    };

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(1000.0, 2600.0, {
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
    fn page_has_five_examples() {
        let (h, _demo, _shared) = harness();
        assert_eq!(count_expanders(&h.tree, h.root()), 5);
    }

    #[test]
    fn every_icon_example_reports_its_click() {
        let (mut h, demo, shared) = harness();
        let ids = {
            let d = demo.borrow();
            [
                (d.symbol.unwrap(), d.symbol_output),
                (d.bitmap.unwrap(), d.bitmap_output),
                (d.font.unwrap(), d.font_output),
                (d.path.unwrap(), d.path_output),
            ]
        };
        for (button, output) in ids {
            h.click(button);
            test_support::dispatch(&mut h, &shared);
            assert!(!output_text(&h, output).is_empty());
        }
    }

    #[test]
    fn shortcut_example_needs_ctrl_s() {
        let (mut h, demo, shared) = harness();
        let (button, output) = {
            let d = demo.borrow();
            (d.shortcut.unwrap(), d.shortcut_output)
        };
        assert!(h.tree.focus(button, true));
        assert!(!h.key_with(Key::Char('s'), Modifiers::NONE));
        assert!(h.key_with(Key::Char('s'), CTRL_S));
        test_support::dispatch(&mut h, &shared);
        assert_eq!(output_text(&h, output), "已保存（Ctrl+S）");
    }
}
