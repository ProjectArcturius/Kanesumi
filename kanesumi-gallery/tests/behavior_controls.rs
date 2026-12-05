// behavior_controls.rs —— dg-3a §四「待重写」的列表 / 菜单 / 动画 / 窗口 / 对话框行为。

mod support;

use kanesumi_controls::{
    DialogButton, DialogResult, ItemsRepeater, MenuInvoked, MetroButton, MetroCommandBarFlyout,
    MetroDialogButton, MetroDropDownButton, MetroList, MetroProgressRing, MetroSelectableText,
    MetroSelectorFlyout, MetroTabRow, SelectorSelectionChanged, TabSelectionChanged,
    COMMANDBAR_BORDER,
};
use kanesumi_core::Point;
use kanesumi_gallery::frame::PageId;
use kanesumi_harness::element::testing::TestHarness;
use kanesumi_harness::element::{Key, Modifiers, WidgetId};
use kanesumi_harness::layers::{BackdropTarget, LayerCommand, LayerEvent};
use kanesumi_harness::TreeApp;

fn row_center(h: &TestHarness, id: WidgetId, i: usize) -> Point {
    let list = h.tree.get::<MetroList>(id).unwrap();
    let row_h = list.row_height(h.tree.theme());
    let r = h.rect(id);
    Point::new(
        r.origin.x + 20.0,
        r.origin.y - list.scroll + i as f32 * row_h + row_h / 2.0,
    )
}

#[test]
fn tabs_select_on_click() {
    let (_app, mut h) = support::gallery(PageId::Control("pivot"));
    let id = support::find::<MetroTabRow>(&h);
    assert_eq!(h.tree.get::<MetroTabRow>(id).unwrap().selected, 0);
    // 用控件的公开命中测试找一个落在第二页签上的点（页签宽度按内容，不能按等分算）。
    let r = h.rect(id);
    let mut hit = None;
    let mut x = r.origin.x + 1.0;
    while x < r.right() {
        let p = Point::new(x, r.origin.y + r.size.height / 2.0);
        if h.tree.get::<MetroTabRow>(id).unwrap().tab_at(&h.engine, r, p) == Some(1) {
            hit = Some(p);
            break;
        }
        x += 4.0;
    }
    let p = hit.expect("第二页签应有可点区域");
    h.click_at(p);
    assert_eq!(h.tree.get::<MetroTabRow>(id).unwrap().selected, 1);
    assert!(
        support::has_action::<TabSelectionChanged>(&support::drain_actions(&mut h)),
        "选中变化应发 TabSelectionChanged"
    );
}

#[test]
fn list_selects_on_click() {
    let (_app, mut h) = support::gallery(PageId::Control("list"));
    let id = support::find::<MetroList>(&h);
    h.click_at(row_center(&h, id, 2));
    assert_eq!(h.tree.get::<MetroList>(id).unwrap().selected, Some(2));
}

#[test]
fn list_hover_tracks_row() {
    let (_app, mut h) = support::gallery(PageId::Control("list"));
    let id = support::find::<MetroList>(&h);
    h.move_to(row_center(&h, id, 1));
    h.frame();
    assert_eq!(h.tree.get::<MetroList>(id).unwrap().hovered, Some(1), "悬停应命中第 2 行");
    h.move_to(Point::new(5.0, 5.0));
    h.frame();
    assert_eq!(h.tree.get::<MetroList>(id).unwrap().hovered, None, "离开列表应清除悬停");
}

#[test]
fn scroll_over_list_scrolls_it() {
    let (_app, mut h) = support::gallery(PageId::Control("list"));
    let id = support::find::<MetroList>(&h);
    let before = h.tree.get::<MetroList>(id).unwrap().scroll;
    let center = h.rect(id).center();
    h.tree.scroll(center, 0.0, 100.0, Modifiers::NONE);
    h.frame();
    assert!(
        h.tree.get::<MetroList>(id).unwrap().scroll > before,
        "滚轮应滚动列表"
    );
}

#[test]
fn scroll_outside_list_is_ignored() {
    let (_app, mut h) = support::gallery(PageId::Control("list"));
    let id = support::find::<MetroList>(&h);
    h.tree.scroll(Point::new(5.0, 5.0), 0.0, 100.0, Modifiers::NONE);
    h.frame();
    assert_eq!(h.tree.get::<MetroList>(id).unwrap().scroll, 0.0, "指针不在列表上时滚动无效");
}

#[test]
fn dropdown_toggles_and_selects() {
    let (_app, mut h) = support::gallery(PageId::Control("drop-down-button"));
    let id = support::find::<MetroDropDownButton>(&h);
    h.click(id);
    let popup = h.tree.popups().next().expect("点击触发器应展开菜单");
    let pr = h.rect(popup);
    // 菜单面板：首项中心在 y+32+16（与控件单测同一布局）。
    h.click_at(Point::new(pr.origin.x + 20.0, pr.origin.y + 32.0 + 16.0));
    let invoked = support::action_value::<MenuInvoked>(&support::drain_actions(&mut h));
    assert_eq!(invoked.map(|i| i.label).as_deref(), Some("Item 2"));
    assert!(h.tree.popups().next().is_none(), "点选菜单项应关闭");
}

#[test]
fn selector_selects_item() {
    let (_app, mut h) = support::gallery(PageId::Control("combo-box"));
    let id = support::find::<MetroSelectorFlyout>(&h);
    h.click(id);
    let popup = h.tree.popups().next().expect("点击打开选项面板");
    let pr = h.rect(popup);
    h.click_at(Point::new(pr.origin.x + 20.0, pr.origin.y + 32.0 + 16.0));
    let changed = support::action_value::<SelectorSelectionChanged>(&support::drain_actions(&mut h));
    assert_eq!(changed.map(|c| c.0), Some(1), "点第二项应选中 1");
    assert_eq!(h.tree.get::<MetroSelectorFlyout>(id).unwrap().selected, Some(1));
    assert!(h.tree.popups().next().is_none());
}

#[test]
fn dropdown_cascade_opens_submenu_on_hover() {
    let (_app, mut h) = support::gallery(PageId::Control("drop-down-button"));
    let id = support::find::<MetroDropDownButton>(&h);
    h.click(id);
    let popup = h.tree.popups().next().expect("展开菜单");
    let pr = h.rect(popup);
    // 「缩放」是第三项（含子菜单）。逐点悬停，命中即展开子菜单。
    let mut opened = false;
    let mut y = pr.origin.y + 8.0;
    while y < pr.bottom() - 4.0 {
        h.move_to(Point::new(pr.origin.x + 20.0, y));
        h.frame();
        if support::popup_text(&h, popup, "放大") {
            opened = true;
            break;
        }
        y += 8.0;
    }
    assert!(opened, "悬停嵌套项应展开子菜单");
}

#[test]
fn virtual_list_scrolls_and_selects() {
    // ItemsRepeater 是非选中控件（WinUI 语义）；「选中」由 MetroList 页覆盖，
    // 本用例覆盖虚拟化滚动 + 在线条目数。
    let (_app, mut h) = support::gallery(PageId::Control("items-repeater"));
    let id = support::find::<ItemsRepeater>(&h);
    let before = h.tree.get::<ItemsRepeater>(id).unwrap().offset();
    let center = h.rect(id).center();
    h.tree.scroll(center, 0.0, 100.0, Modifiers::NONE);
    h.frame();
    let rep = h.tree.get::<ItemsRepeater>(id).unwrap();
    assert!(rep.offset() > before, "虚拟列表应滚动");
    assert!(rep.realized_count() > 0, "应有在线行");
    assert!(rep.realized_count() < 40, "40 项不应全部实化");
}

#[test]
fn virtual_list_render_clips_to_viewport() {
    let (_app, h) = support::gallery(PageId::Control("items-repeater"));
    let text_nodes = h
        .tree
        .all_ids()
        .into_iter()
        .filter(|id| support::popup_text(&h, *id, "Row "))
        .count();
    assert!(
        text_nodes > 0 && text_nodes < 20,
        "虚拟化只渲染可见行，实际 {text_nodes}（应 ~5-10）"
    );
}

#[test]
fn animation_page_keeps_requesting_frames() {
    let (_app, mut h) = support::gallery_unsettled(PageId::Control("progress-ring"));
    let ring = support::find_where::<MetroProgressRing>(&h, |r| r.indeterminate);
    assert!(h.tree.get::<MetroProgressRing>(ring).unwrap().indeterminate);
    h.frame();
    assert!(
        h.last.animating || h.tree.needs_frame(),
        "不确定进度环应持续请求重绘"
    );
}

#[test]
fn static_page_settles() {
    let (_app, h) = support::gallery(PageId::Control("progress-bar"));
    assert!(!h.tree.needs_frame(), "确定进度条页不应空转重绘");
}

#[test]
fn accent_button_opens_dialog() {
    let (mut app, mut h) = support::gallery(PageId::Control("content-dialog"));
    let button = support::find::<MetroButton>(&h);
    h.click(button);
    support::pump(&mut app, &mut h);
    assert!(h.tree.popups().next().is_some(), "点击按钮应打开模态对话框");
    h.key(Key::Escape);
    support::pump(&mut app, &mut h);
    assert!(h.tree.popups().next().is_none(), "Esc 应关闭对话框");
}

#[test]
fn dialog_button_press_records_result() {
    let (mut app, mut h) = support::gallery(PageId::Control("content-dialog"));
    let button = support::find::<MetroButton>(&h);
    h.click(button);
    support::pump(&mut app, &mut h);
    assert!(h.tree.popups().next().is_some());

    let close = support::find_where::<MetroDialogButton>(&h, |b| b.slot == DialogButton::Close);
    h.click(close);
    let result = support::action_value::<DialogResult>(&support::drain_actions(&mut h));
    assert_eq!(result.map(|r| r.0), Some(DialogButton::Close), "点击 Close 应记录身份");
    support::pump(&mut app, &mut h);
    assert!(h.tree.popups().next().is_none(), "按钮点击后对话框关闭");
}

#[test]
fn window_page_buttons_set_requests() {
    let (mut app, mut h) = support::gallery(PageId::Control("window"));
    let buttons = support::find_all::<MetroButton>(&h);
    assert_eq!(buttons.len(), 3, "窗口页应有还原 / 最大化 / 最小化三键");

    h.click(buttons[1]);
    support::pump(&mut app, &mut h);
    assert_eq!(
        app.window_state_request(),
        Some(kanesumi_harness::WindowStateRequest::Maximized)
    );

    h.click(buttons[2]);
    support::pump(&mut app, &mut h);
    assert!(app.take_minimize_request(), "最小化是一次性动作");
    assert!(!app.take_minimize_request(), "取走后清空");

    h.click(buttons[0]);
    support::pump(&mut app, &mut h);
    assert_eq!(
        app.window_state_request(),
        Some(kanesumi_harness::WindowStateRequest::Normal)
    );
}

fn ctrl() -> Modifiers {
    Modifiers {
        ctrl: true,
        ..Modifiers::NONE
    }
}

fn command_bar_text(h: &TestHarness) -> WidgetId {
    support::find_where::<MetroSelectableText>(h, |t| t.text.contains("选中这段"))
}

#[test]
fn command_bar_opens_only_on_selection_and_routes() {
    let (mut app, mut h) = support::gallery(PageId::Control("command-bar-flyout"));
    let text = command_bar_text(&h);
    h.click(text);
    support::pump(&mut app, &mut h);
    assert!(
        support::find_all::<MetroCommandBarFlyout>(&h).is_empty(),
        "单纯聚焦不应弹命令条"
    );
    h.key_with(Key::Char('a'), ctrl());
    support::pump(&mut app, &mut h);
    let bar = support::find::<MetroCommandBarFlyout>(&h);
    let br = h.rect(bar);
    h.click_at(Point::new(
        br.origin.x + COMMANDBAR_BORDER + 20.0,
        br.origin.y + COMMANDBAR_BORDER + 20.0,
    ));
    support::pump(&mut app, &mut h);
    assert_eq!(app.command_result(), Some("command-bar-copied"), "点 Copy 应记录动作");
    assert!(
        support::find_all::<MetroCommandBarFlyout>(&h).is_empty(),
        "点命令按钮后关闭命令条"
    );
}

#[test]
fn command_bar_closes_when_selection_clears() {
    let (mut app, mut h) = support::gallery(PageId::Control("command-bar-flyout"));
    let text = command_bar_text(&h);
    h.click(text);
    h.key_with(Key::Char('a'), ctrl());
    support::pump(&mut app, &mut h);
    assert!(
        !support::find_all::<MetroCommandBarFlyout>(&h).is_empty(),
        "有选区应弹命令条"
    );
    h.click(text);
    support::pump(&mut app, &mut h);
    assert!(
        support::find_all::<MetroCommandBarFlyout>(&h).is_empty(),
        "选区清空应关闭命令条"
    );
}

#[test]
fn acrylic_declares_behind_source_and_draws_tint_client_side() {
    let (mut app, mut h) = support::gallery(PageId::Home);
    app.on_layer_event(
        &mut h.tree,
        None,
        LayerEvent::BackdropAvailability {
            target: BackdropTarget::Main,
            available: true,
        },
    );
    let cmds = app.take_layer_commands();
    let Some(LayerCommand::SetBackdrop {
        target,
        material: Some(material),
    }) = cmds.first()
    else {
        panic!("能力可用后应下发背板材质：{cmds:?}");
    };
    assert_eq!(*target, BackdropTarget::Main);
    assert_eq!(
        material.source,
        kanesumi_harness::layers::BackdropSource::Behind,
        "侧栏必须取窗口背后，不是壁纸"
    );
    assert_eq!(material.tint_opacity, 0.0, "tint 由客户端画，避免两条路重复着色");
}
