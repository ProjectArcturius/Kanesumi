// behavior_input.rs —— dg-3a 报告 §四「待重写」的输入类行为，在新外壳上重跑。
//
// 每页一个控件（dg-3a 迁移结果），测试从元素树里按类型找控件、用 `TestHarness` 投输入，
// 断言控件自身状态与动作队列——与旧 `app.rs` 测试同一批行为。

mod support;

use kanesumi_controls::{
    CheckState, CopyRequested, MetroAutoSuggestBox, MetroCheckBox, MetroNumberBox,
    MetroPasswordBox, MetroSelectableText, MetroSlider, MetroSwitch, MetroTextBox, MetroTextEditor,
    TextChanged,
};
use kanesumi_core::Point;
use kanesumi_gallery::frame::PageId;
use kanesumi_harness::element::{ClipboardWrite, ImeContentHint, Key, Modifiers, PointerButton};
use kanesumi_harness::{CursorKind, TreeApp};

fn ctrl() -> Modifiers {
    Modifiers {
        ctrl: true,
        ..Modifiers::NONE
    }
}

#[test]
fn switch_toggles_on_click() {
    let (_app, mut h) = support::gallery(PageId::Control("toggle-switch"));
    let id = support::find::<MetroSwitch>(&h);
    assert!(!h.tree.get::<MetroSwitch>(id).unwrap().checked);
    // 开关宿主含 Header；点 track 的实际矩形中心（与控件单测一致）。
    let theme = *h.tree.theme();
    let track = {
        let sw = h.tree.get::<MetroSwitch>(id).unwrap();
        sw.track_rect(h.rect(id), &theme)
    };
    h.click_at(track.center());
    assert!(h.tree.get::<MetroSwitch>(id).unwrap().checked, "点击开关应切换");
    let track = h.tree.get::<MetroSwitch>(id).unwrap().track_rect(h.rect(id), &theme);
    h.click_at(track.center());
    assert!(!h.tree.get::<MetroSwitch>(id).unwrap().checked);
}

#[test]
fn checkbox_toggles() {
    let (_app, mut h) = support::gallery(PageId::Control("check-box"));
    let id = support::find::<MetroCheckBox>(&h);
    assert_eq!(h.tree.get::<MetroCheckBox>(id).unwrap().state, CheckState::Unchecked);
    h.click(id);
    assert_eq!(h.tree.get::<MetroCheckBox>(id).unwrap().state, CheckState::Checked);
}

#[test]
fn textbox_focus_and_type_via_keyboard() {
    let (_app, mut h) = support::gallery(PageId::Control("text-box"));
    let id = support::find::<MetroTextBox>(&h);
    h.click(id);
    assert!(h.tree.get::<MetroTextBox>(id).unwrap().focused, "点击文本框应聚焦");
    h.key(Key::Char('X'));
    h.key(Key::Char('Y'));
    let text = h.tree.get::<MetroTextBox>(id).unwrap().field.text();
    assert!(text.ends_with("XY"), "输入应生效：{text:?}");
}

#[test]
fn textbox_ctrl_shortcuts_work() {
    let (_app, mut h) = support::gallery(PageId::Control("text-box"));
    let id = support::find::<MetroTextBox>(&h);
    h.click(id);
    let original = h.tree.get::<MetroTextBox>(id).unwrap().field.text();
    h.key_with(Key::Char('a'), ctrl());
    let sel = h.tree.get::<MetroTextBox>(id).unwrap().field.selection();
    assert_eq!(sel, Some((0, original.len())), "Ctrl+A 应全选");
    h.key_with(Key::Char('c'), ctrl());
    let copied = support::action_value::<ClipboardWrite>(&support::drain_actions(&mut h));
    assert_eq!(copied.map(|c| c.0), Some(original.clone()), "Ctrl+C 应复制全部文本");
    // 光标移到中间 → 粘贴插入 → 撤销回原长度。
    h.tree.edit::<MetroTextBox, _>(id, |tb, _| {
        tb.field.move_left(false);
        tb.field.move_left(false);
    });
    h.tree.set_clipboard_text(original.clone());
    h.key_with(Key::Char('v'), ctrl());
    let pasted = h.tree.get::<MetroTextBox>(id).unwrap().field.text();
    assert!(pasted.len() > original.len(), "Ctrl+V 应插入");
    h.key_with(Key::Char('z'), ctrl());
    assert_eq!(
        h.tree.get::<MetroTextBox>(id).unwrap().field.text().len(),
        original.len(),
        "Ctrl+Z 应撤销粘贴"
    );
}

#[test]
fn clipboard_paste_and_copy_requests() {
    let (_app, mut h) = support::gallery(PageId::Control("text-editor"));
    let id = support::find::<MetroTextEditor>(&h);
    h.click(id);
    h.tree.set_clipboard_text("系统文本");
    h.key_with(Key::Char('v'), ctrl());
    assert_eq!(
        h.tree.get::<MetroTextEditor>(id).unwrap().text(),
        "系统文本",
        "Ctrl+V 应粘贴系统剪贴板"
    );
    h.key_with(Key::Char('a'), ctrl());
    h.key_with(Key::Char('c'), ctrl());
    let copied = support::action_value::<ClipboardWrite>(&support::drain_actions(&mut h));
    assert_eq!(copied.map(|c| c.0).as_deref(), Some("系统文本"));
}

#[test]
fn password_typing_masks() {
    let (_app, mut h) = support::gallery(PageId::Control("password-box"));
    let id = support::find::<MetroPasswordBox>(&h);
    h.click(id);
    assert!(h.tree.get::<MetroPasswordBox>(id).unwrap().focused());
    h.key(Key::Char('a'));
    h.key(Key::Char('b'));
    let p = h.tree.get::<MetroPasswordBox>(id).unwrap();
    assert_eq!(p.password(), "ab");
    assert_eq!(p.boxed.field.display_text(), "●●", "渲染必须掩码");
}

#[test]
fn number_step_up_down() {
    let (_app, mut h) = support::gallery(PageId::Control("number-box"));
    let id = support::find::<MetroNumberBox>(&h);
    let theme = *h.tree.theme();
    assert_eq!(h.tree.get::<MetroNumberBox>(id).unwrap().value(), Some(50.0));
    let up = h.tree.get::<MetroNumberBox>(id).unwrap().up_button_rect(&theme, h.rect(id));
    h.click_at(up.center());
    assert_eq!(h.tree.get::<MetroNumberBox>(id).unwrap().value(), Some(55.0), "步进 5");
    let down = h.tree.get::<MetroNumberBox>(id).unwrap().down_button_rect(&theme, h.rect(id));
    h.click_at(down.center());
    h.click_at(down.center());
    assert_eq!(h.tree.get::<MetroNumberBox>(id).unwrap().value(), Some(45.0), "两次步退");
}

#[test]
fn suggest_filters_on_typing() {
    let (_app, mut h) = support::gallery(PageId::Control("auto-suggest-box"));
    // 外壳也有一个搜索框（dg-4 的侧栏 PaneSearch），按页面占位文案取页面里的那个。
    let placeholder = kanesumi_i18n::tr("control-auto-suggest-box");
    let id = support::find_where::<MetroAutoSuggestBox>(&h, |box_| box_.placeholder == placeholder);
    h.click(id);
    assert!(h.tree.get::<MetroAutoSuggestBox>(id).unwrap().focused);
    h.key(Key::Char('苹'));
    assert_eq!(h.tree.get::<MetroAutoSuggestBox>(id).unwrap().field.text(), "苹");
    let popup = h.tree.popups().next().expect("输入应打开建议弹层");
    h.frame();
    assert!(support::popup_text(&h, popup, "苹果"), "弹层应只剩匹配项");
    assert!(!support::popup_text(&h, popup, "香蕉"), "不匹配项应被过滤");
}

#[test]
fn editor_page_types_and_wraps() {
    let (_app, mut h) = support::gallery(PageId::Control("text-editor"));
    let id = support::find::<MetroTextEditor>(&h);
    h.click(id);
    assert!(h.tree.get::<MetroTextEditor>(id).unwrap().focused, "点击应聚焦");
    for c in "abc".chars() {
        h.key(Key::Char(c));
    }
    h.key(Key::Enter);
    h.key(Key::Char('d'));
    let text = h.tree.get::<MetroTextEditor>(id).unwrap().text();
    assert_eq!(text, "abc\nd");
    assert_eq!(text.lines().count(), 2, "回车应切出第二行");
}

#[test]
fn selectable_text_select_all_and_copy() {
    let (_app, mut h) = support::gallery(PageId::Control("selectable-text"));
    let id = support::find::<MetroSelectableText>(&h);
    h.click(id);
    assert!(h.tree.get::<MetroSelectableText>(id).unwrap().focused, "点击应聚焦只读文字");
    h.key_with(Key::Char('a'), ctrl());
    h.key_with(Key::Char('c'), ctrl());
    let req = support::action_value::<CopyRequested>(&support::drain_actions(&mut h));
    assert_eq!(
        req.map(|r| r.0).as_deref(),
        Some("只读文本：可拖动选中、Ctrl+A 全选、Ctrl+C 复制。")
    );
}

#[test]
fn cursor_is_text_over_input_areas() {
    let (app, h) = support::gallery(PageId::Control("text-box"));
    let id = support::find::<MetroTextBox>(&h);
    assert_eq!(app.cursor_kind(h.rect(id).center()), CursorKind::Text);
    assert_eq!(app.cursor_kind(Point::new(2.0, 2.0)), CursorKind::Default);

    let (app, h) = support::gallery(PageId::Control("text-editor"));
    let id = support::find::<MetroTextEditor>(&h);
    assert_eq!(app.cursor_kind(h.rect(id).center()), CursorKind::Text);
}

#[test]
fn ime_preedit_commit_flow_updates_textbox() {
    let (_app, mut h) = support::gallery(PageId::Control("text-box"));
    let id = support::find::<MetroTextBox>(&h);
    h.click(id);
    assert_eq!(h.tree.get::<MetroTextBox>(id).unwrap().field.text(), "Kanesumi");
    h.tree.edit::<MetroTextBox, _>(id, |tb, _| tb.field.select_all());
    assert!(h.tree.preedit("nǐ".into(), Some(2)), "聚焦控件应接收组合态");
    {
        let tb = h.tree.get::<MetroTextBox>(id).unwrap();
        assert_eq!(tb.field.text(), "Kanesumi", "preedit 不改文本");
        assert!(tb.field.has_preedit());
        assert_eq!(tb.field.preedit(), "nǐ");
    }
    h.tree.commit("你好".into());
    {
        let tb = h.tree.get::<MetroTextBox>(id).unwrap();
        assert_eq!(tb.field.text(), "你好", "提交替换选区");
        assert!(!tb.field.has_preedit(), "提交清组合态");
    }
    h.tree.preedit("x".into(), None);
    assert!(h.tree.get::<MetroTextBox>(id).unwrap().field.has_preedit());
    h.tree.preedit(String::new(), None);
    assert!(!h.tree.get::<MetroTextBox>(id).unwrap().field.has_preedit());
}

#[test]
fn ime_events_route_to_focused_control_only() {
    let (_app, mut h) = support::gallery(PageId::Control("password-box"));
    let id = support::find::<MetroPasswordBox>(&h);
    h.click(id);
    assert!(h.tree.get::<MetroPasswordBox>(id).unwrap().focused());
    assert!(h.tree.preedit("pass".into(), None));
    assert!(h.tree.get::<MetroPasswordBox>(id).unwrap().field().has_preedit());
    h.tree.commit("hunter2".into());
    assert_eq!(h.tree.get::<MetroPasswordBox>(id).unwrap().password(), "hunter2");
    // 焦点离开后 IME 事件不再落到密码框。
    h.tab();
    assert_ne!(h.tree.focused(), Some(id), "Tab 应移走焦点");
    assert!(!h.tree.preedit("zzz".into(), None), "无焦点控件不收组合态");
    assert_eq!(h.tree.get::<MetroPasswordBox>(id).unwrap().field().preedit(), "");
}

#[test]
fn ime_delete_surrounding_removes_bytes() {
    let (_app, mut h) = support::gallery(PageId::Control("text-box"));
    let id = support::find::<MetroTextBox>(&h);
    h.click(id);
    h.tree.edit::<MetroTextBox, _>(id, |tb, _| tb.field.set_cursor(2));
    h.tree.delete_surrounding(1, 1);
    assert_eq!(
        h.tree.get::<MetroTextBox>(id).unwrap().field.text(),
        "Kesumi",
        "光标前后各删 1 字符"
    );
}

#[test]
fn ime_focus_exposes_surrounding_and_caret() {
    let (_app, mut h) = support::gallery(PageId::Control("text-box"));
    let id = support::find::<MetroTextBox>(&h);
    assert!(h.tree.ime_context().is_none(), "无聚焦输入控件时无 IME 上下文");
    h.click(id);
    let ctx = h.tree.ime_context().expect("TextBox 聚焦应返回上下文");
    assert_eq!(ctx.surrounding_before, "Kanesumi");
    assert!(ctx.caret_rect.size.width > 0.0);
    assert_eq!(ctx.content_hint, ImeContentHint::Normal);

    let (_app, mut h) = support::gallery(PageId::Control("password-box"));
    let id = support::find::<MetroPasswordBox>(&h);
    h.click(id);
    let ctx = h.tree.ime_context().expect("PasswordBox 聚焦应返回上下文");
    assert_eq!(ctx.content_hint, ImeContentHint::Password);
    assert!(ctx.surrounding_before.is_empty(), "密码不外发周边文本");
}

#[test]
fn slider_click_drag_and_outside_hit() {
    let (_app, mut h) = support::gallery(PageId::Control("slider"));
    let id = support::find::<MetroSlider>(&h);
    let r = h.rect(id);
    let left = Point::new(r.origin.x + 20.0, r.bottom() - 16.0);
    let right = Point::new(r.right() - 20.0, r.bottom() - 16.0);

    // 点轨道中点 → 约 50（吸附到 5 的倍数）。
    h.click_at(Point::new(r.center().x, r.bottom() - 16.0));
    let v = h.tree.get::<MetroSlider>(id).unwrap().value;
    assert!((v - 50.0).abs() <= 5.0, "中点 → 约 50，got {v}");

    // 拖动：左按下 → 右侧 → 释放后不再跟随。
    h.press_at(left, PointerButton::Left);
    let v0 = h.tree.get::<MetroSlider>(id).unwrap().value;
    assert!(v0 < 20.0, "左侧按下 → 低值，got {v0}");
    h.move_to(right);
    h.frame();
    assert!(
        h.tree.get::<MetroSlider>(id).unwrap().value > 70.0,
        "拖动到右侧 → 高值"
    );
    h.release_at(right, PointerButton::Left);
    let settled = h.tree.get::<MetroSlider>(id).unwrap().value;
    h.move_to(left);
    h.frame();
    assert_eq!(h.tree.get::<MetroSlider>(id).unwrap().value, settled, "释放后拖动不再影响值");

    // 命中区外点击不改值。
    let before = h.tree.get::<MetroSlider>(id).unwrap().value;
    h.click_at(Point::new(r.origin.x + 40.0, r.bottom() + 6.0));
    assert_eq!(h.tree.get::<MetroSlider>(id).unwrap().value, before, "命中区外点击不应改变值");
}

#[test]
fn textbox_reports_changed_action() {
    // 旧 `textbox_focus_and_type_via_keyboard` 只断言文本；这里补一条控件契约：
    // 输入必须发 `TextChanged`（外壳靠它做回显 / 命令条等）。
    let (_app, mut h) = support::gallery(PageId::Control("text-box"));
    let id = support::find::<MetroTextBox>(&h);
    h.click(id);
    h.key(Key::Char('z'));
    assert!(
        support::has_action::<TextChanged>(&support::drain_actions(&mut h)),
        "键入应发 TextChanged"
    );
}
