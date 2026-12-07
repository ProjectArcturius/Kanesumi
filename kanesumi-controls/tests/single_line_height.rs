// 单行控件统一高度 32（de-a2 / Ether DECISIONS_2026-12-04 §6）。

use kanesumi_controls::{
    Date, MetroButton, MetroCalendarDatePicker, MetroDropDownButton, MetroHyperlinkButton,
    MetroNumberBox, MetroPasswordBox, MetroRepeatButton, MetroToggleSplitButton, MetroSplitButton, MetroTextBox, MetroToggleButton,
};
use kanesumi_element::testing::TestHarness;
use kanesumi_element::widgets::Stack;

#[test]
fn single_line_controls_share_height() {
    let mut h = TestHarness::new(600.0, 800.0);
    let col = h.tree.insert(h.root(), Stack::column());
    let controls: Vec<(&str, kanesumi_element::WidgetId)> = vec![
        ("button", h.tree.insert(col, MetroButton::new("按钮"))),
        (
            "dropdown",
            h.tree
                .insert(col, MetroDropDownButton::new("下拉", Vec::new())),
        ),
        (
            "split",
            h.tree
                .insert(col, MetroSplitButton::new("拆分", Vec::new())),
        ),
        ("toggle", h.tree.insert(col, MetroToggleButton::new("开关"))),
        (
            "hyperlink",
            h.tree.insert(col, MetroHyperlinkButton::new("链接")),
        ),
        ("repeat", h.tree.insert(col, MetroRepeatButton::new("重复"))),
        (
            "toggle-split",
            h.tree.insert(col, MetroToggleSplitButton::new("切换拆分", Vec::new())),
        ),
        ("textbox", h.tree.insert(col, MetroTextBox::new())),
        ("password", h.tree.insert(col, MetroPasswordBox::new())),
        ("number", h.tree.insert(col, MetroNumberBox::new())),
        (
            "datepicker",
            h.tree
                .insert(col, MetroCalendarDatePicker::new(Date::default())),
        ),
    ];
    h.frame();
    for (name, id) in controls {
        assert_eq!(
            h.rect(id).size.height,
            32.0,
            "{name} 应与其他单行控件同为 32 高"
        );
    }
}
