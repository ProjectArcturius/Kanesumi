// 代表控件的单行文字走光学中线（de-a2）：Text 命令 v_align = Center，
// 且行矩形高度 = 控件对应内容矩形高度。

use kanesumi_controls::{
    MetroButton, MetroCheckBox, MetroList, MetroNavigationView, MetroStatusBar, MetroTab,
    MetroTabRow, NavigationViewItem, StatusItem, TabIndicator,
};
use kanesumi_element::testing::TestHarness;
use kanesumi_element::{LayoutProps, WidgetId};
use kanesumi_core::{Rect, TextStyle, TextVAlign};

fn insert_fixed<W: kanesumi_element::Widget + 'static>(
    h: &mut TestHarness,
    widget: W,
    w: f32,
    height: f32,
) -> WidgetId {
    h.tree.insert_with(
        h.root(),
        widget,
        LayoutProps::default().with_width(Some(w)).with_height(Some(height)),
    )
}

fn text_rect(h: &TestHarness, content: &str) -> (Rect, TextStyle) {
    h.last
        .scene
        .commands
        .iter()
        .find_map(|c| match c {
            kanesumi_canvas::SceneCommand::Text {
                content: c0,
                rect,
                style,
                ..
            } if c0 == content => Some((*rect, *style)),
            _ => None,
        })
        .unwrap_or_else(|| panic!("找不到文本 {content}"))
}

fn assert_center(h: &TestHarness, content: &str, expect_h: f32) {
    let (rect, style) = text_rect(h, content);
    assert_eq!(style.v_align, TextVAlign::Center, "{content} 应走光学中线");
    assert!(
        (rect.size.height - expect_h).abs() < 0.01,
        "{content} 行矩形高 {} 应为 {expect_h}",
        rect.size.height
    );
}

#[test]
fn representative_controls_use_optical_center() {
    let mut h = TestHarness::new(600.0, 600.0);
    let b = insert_fixed(&mut h, MetroButton::new("BTN"), 200.0, 32.0);
    let c = insert_fixed(&mut h, MetroCheckBox::new("CHK"), 200.0, 32.0);
    let list_widget = MetroList::new(vec!["ROW0".into()]);
    let row_h = list_widget.row_height(&kanesumi_core::MetroTheme::ether_dark());
    let list = insert_fixed(&mut h, list_widget, 400.0, 200.0);
    let tabs = insert_fixed(&mut h, MetroTabRow::new(vec![MetroTab::new("TAB")]).with_app_tabs(TabIndicator::None), 400.0, 48.0);
    // 本测试只验纵向光学中线；默认 Auto 在 320 宽解析为 LeftMinimal（收起、无 label），
    // 故夹具显式钉 Left。断言未改。
    let nav = insert_fixed(
        &mut h,
        MetroNavigationView::new(vec![NavigationViewItem::new("NAV")])
            .with_mode(kanesumi_controls::NavigationPaneMode::Left),
        320.0,
        400.0,
    );
    let bar = insert_fixed(&mut h, MetroStatusBar::new("ST").with_items(vec![StatusItem::new("IT")]), 400.0, 32.0);
    h.frame();
    assert_center(&h, "BTN", h.rect(b).size.height);
    assert_center(&h, "CHK", h.rect(c).size.height);
    assert_center(&h, "ROW0", row_h);
    assert_center(&h, "TAB", h.rect(tabs).size.height);
    assert_center(&h, "NAV", 40.0);
    assert_center(&h, "ST", h.rect(bar).size.height);
    assert_center(&h, "IT", h.rect(bar).size.height);
    let _ = list;
    let _ = nav;
}
