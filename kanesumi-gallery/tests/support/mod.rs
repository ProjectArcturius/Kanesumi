// support —— 新外壳（`GalleryV2`）行为测试的公共夹具。
//
// 旧 `app.rs` 的交互测试直接调 `GalleryApp`；新外壳是元素树应用，测试必须驱动同一棵树
// （`TestHarness`）并把动作回灌给 `TreeApp`，与 `TreeHost` 主循环一致：
// `tick` → 出帧（含 `after_layout`） → 取动作交给 `on_action`，直到队列收敛。

#![allow(dead_code)]

use kanesumi_gallery::frame::PageId;
use kanesumi_gallery::GalleryV2;
use kanesumi_harness::element::testing::TestHarness;
use kanesumi_harness::element::{Action, Widget, WidgetId};
use kanesumi_harness::TreeApp;

const DT: f64 = 1.0 / 60.0;

/// 建一个 960×720 的 Gallery，停在指定页并出到稳态。
pub fn gallery(page: PageId) -> (GalleryV2, TestHarness) {
    let mut app = GalleryV2::new(page, "dark");
    let mut h = TestHarness::with_theme(960.0, 720.0, app.theme());
    app.build(&mut h.tree);
    settle(&mut app, &mut h);
    (app, h)
}

/// 同一棵树但不出到稳态（常驻动画页会一直 `animating`，`settle` 会超时 panic）。
pub fn gallery_unsettled(page: PageId) -> (GalleryV2, TestHarness) {
    let mut app = GalleryV2::new(page, "dark");
    let mut h = TestHarness::with_theme(960.0, 720.0, app.theme());
    app.build(&mut h.tree);
    frame(&mut app, &mut h);
    frame(&mut app, &mut h);
    (app, h)
}

/// 一帧：与 `TreeHost` 同序（tick → frame → after_layout）。
pub fn frame(app: &mut GalleryV2, h: &mut TestHarness) {
    app.tick(&mut h.tree, DT);
    h.frame_with_layout(|tree| app.after_layout(tree));
}

/// 出帧到动画 / 重绘停止（最多 10 秒模拟时间）。
pub fn settle(app: &mut GalleryV2, h: &mut TestHarness) {
    frame(app, h);
    for _ in 0..600 {
        if !h.last.animating && !h.tree.needs_frame() {
            return;
        }
        frame(app, h);
    }
    panic!("动画 10 秒内未到稳态");
}

/// 与 `TreeHost` 相同的动作回灌：动作可能再产生动作（页动作 → 外壳），最多 16 轮。
pub fn pump(app: &mut GalleryV2, h: &mut TestHarness) {
    for _ in 0..16 {
        let actions = h.tree.take_actions();
        if actions.is_empty() {
            break;
        }
        for (from, action) in actions {
            app.on_action(&mut h.tree, from, action);
        }
        frame(app, h);
    }
    settle(app, h);
}

/// 在整棵树里按类型找唯一控件。
pub fn find<T: Widget + 'static>(h: &TestHarness) -> WidgetId {
    h.tree
        .all_ids()
        .into_iter()
        .find(|id| h.tree.get::<T>(*id).is_some())
        .unwrap_or_else(|| panic!("树上没有 {}", std::any::type_name::<T>()))
}

/// 全部同类控件（按树序）。
pub fn find_all<T: Widget + 'static>(h: &TestHarness) -> Vec<WidgetId> {
    h.tree
        .all_ids()
        .into_iter()
        .filter(|id| h.tree.get::<T>(*id).is_some())
        .collect()
}

/// 按谓词找唯一控件。
pub fn find_where<T: Widget + 'static>(
    h: &TestHarness,
    f: impl Fn(&T) -> bool,
) -> WidgetId {
    h.tree
        .all_ids()
        .into_iter()
        .find(|id| h.tree.get::<T>(*id).is_some_and(&f))
        .unwrap_or_else(|| panic!("树上没有满足条件的 {}", std::any::type_name::<T>()))
}

/// 取走全部动作（测试自己检查；`Tree` 没有公开的「回队列」入口）。
pub fn drain_actions(h: &mut TestHarness) -> Vec<(WidgetId, Action)> {
    h.tree.take_actions()
}

/// 动作队列里是否有 `A`（用于剪贴板请求这类不改变控件状态的断言）。
pub fn has_action<A: 'static>(actions: &[(WidgetId, Action)]) -> bool {
    actions
        .iter()
        .any(|(_, action)| action.downcast_ref::<A>().is_some())
}

/// 动作队列里 `A` 的载荷。
pub fn action_value<A: Clone + 'static>(actions: &[(WidgetId, Action)]) -> Option<A> {
    actions
        .iter()
        .find_map(|(_, action)| action.downcast_ref::<A>().cloned())
}

/// 弹层里出现的文本（子菜单 / 建议 / 菜单项这些合成自绘项只进命令流）。
pub fn popup_text(h: &TestHarness, popup: WidgetId, needle: &str) -> bool {
    h.tree.painted(popup).iter().any(|cmd| match cmd {
        kanesumi_canvas::scene::SceneCommand::Text { content, .. } => content.contains(needle),
        kanesumi_canvas::scene::SceneCommand::RichText { runs, .. } => {
            runs.iter().any(|r| r.text.contains(needle))
        }
        _ => false,
    })
}
