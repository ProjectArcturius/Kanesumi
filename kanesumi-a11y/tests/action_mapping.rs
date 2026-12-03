// action_mapping —— 读屏动作 → 元素树动作的纯映射验收（tp-g1）。
//
// 这一层不碰外壳：`map_action` 只吃「读屏看到的那份树 + 同帧快照」，所以在任何平台都能
// 把动作表钉死。执行侧（合成点击 / 聚焦）由 harness 的 `handle_a11y_action` 验收。
// 参 kanesumi-a11y/src/lib.rs 的 `map_action`、docs/third_party/tasks/tp-g1-a11y-actions.md。

use accesskit::{Action, ActionData, ActionRequest, NodeId, TreeId};
use kanesumi_a11y::{A11yAction, map_action, node_id, update_for_tree};
use kanesumi_canvas::Scene;
use kanesumi_core::{Point, Rect, Size};
use kanesumi_element::testing::TestHarness;
use kanesumi_element::{
    AccessInfo, AccessItem, AccessRole, MeasureCtx, PaintCtx, Widget, WidgetId,
};

/// 可配置的无障碍探针：角色 / 名字 / 可聚焦 / 合成行数。
struct Probe {
    role: AccessRole,
    name: &'static str,
    focusable: bool,
    rows: usize,
}

impl Probe {
    fn new(role: AccessRole, name: &'static str) -> Self {
        Self {
            role,
            name,
            focusable: true,
            rows: 0,
        }
    }

    fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }
}

impl Widget for Probe {
    fn measure(&mut self, _ctx: &mut MeasureCtx, _available: Size) -> Size {
        Size::new(120.0, 32.0)
    }
    fn paint(&mut self, _ctx: &mut PaintCtx, _scene: &mut Scene) {}
    fn focusable(&self) -> bool {
        self.focusable
    }
    fn accessibility(&self) -> Option<AccessInfo> {
        Some(AccessInfo::new(self.role, self.name, None, None))
    }
    fn access_items(&self, rect: Rect, _theme: &kanesumi_core::MetroTheme) -> Vec<AccessItem> {
        (0..self.rows)
            .map(|i| {
                AccessItem::new(
                    AccessRole::MenuItem,
                    format!("项{i}"),
                    Rect::new(
                        rect.origin.x,
                        rect.origin.y + i as f32 * 16.0,
                        rect.size.width,
                        16.0,
                    ),
                )
            })
            .collect()
    }
}

/// 单节点夹具：返回（测试壳、节点 id、快照、树更新）。
fn fixture(
    probe: Probe,
) -> (
    TestHarness,
    WidgetId,
    kanesumi_element::AccessNode,
    accesskit::TreeUpdate,
) {
    let mut h = TestHarness::new(200.0, 120.0);
    let id = h.tree.insert(h.root(), probe);
    h.frame();
    let snap = h.tree.access_snapshot();
    let update = update_for_tree(&h.tree);
    (h, id, snap, update)
}

fn request(action: Action, target: NodeId, data: Option<ActionData>) -> ActionRequest {
    ActionRequest {
        action,
        target_tree: TreeId::ROOT,
        target_node: target,
        data,
    }
}

#[test]
fn click_on_button_maps_to_bounds_center() {
    let (_h, id, snap, update) = fixture(Probe::new(AccessRole::Button, "确定"));
    let req = request(Action::Click, node_id(id), None);
    let mapped = map_action(&req, &update, &snap).expect("按钮声明了 Click，必须映射出来");
    let b = snap.find(id).unwrap().bounds;
    assert_eq!(
        mapped,
        A11yAction::Click {
            at: Point::new(
                b.origin.x + b.size.width / 2.0,
                b.origin.y + b.size.height / 2.0
            )
        },
        "点击点 = 快照矩形的中心（内容坐标，不叠外框内缩）"
    );
}

#[test]
fn focus_on_focusable_maps_to_the_same_widget() {
    let (_h, id, snap, update) = fixture(Probe::new(AccessRole::Button, "确定"));
    let req = request(Action::Focus, node_id(id), None);
    assert_eq!(
        map_action(&req, &update, &snap),
        Some(A11yAction::Focus { target: id }),
        "焦点动作落到同一个框架节点"
    );
}

/// 不可聚焦的静态文本不声明任何动作：读屏「聚焦一个 Label」应当无事发生。
#[test]
fn focus_on_non_focusable_label_is_rejected() {
    let mut probe = Probe::new(AccessRole::Label, "说明");
    probe.focusable = false;
    let (_h, id, snap, update) = fixture(probe);
    let req = request(Action::Focus, node_id(id), None);
    assert_eq!(map_action(&req, &update, &snap), None);
}

/// 禁用节点连声明都不给：读屏侧应当表现为「按不动」，而不是「按了没反应」。
#[test]
fn disabled_button_declares_and_accepts_nothing() {
    let (mut h, id, _snap, _update) = fixture(Probe::new(AccessRole::Button, "确定"));
    h.tree.set_enabled(id, false);
    h.frame();
    let snap = h.tree.access_snapshot();
    let update = update_for_tree(&h.tree);
    let node = update
        .nodes
        .iter()
        .find(|(n, _)| *n == node_id(id))
        .map(|(_, n)| n)
        .unwrap();
    assert!(
        !node.supports_action(Action::Click),
        "禁用节点不得声明 Click"
    );
    assert!(
        !node.supports_action(Action::Focus),
        "禁用节点不得声明 Focus"
    );
    assert_eq!(
        map_action(&request(Action::Click, node_id(id), None), &update, &snap),
        None
    );
}

/// 展开 / 收起：元素树事件表没有对应事件，故不声明、不映射（不 panic、不硬造语义）。
#[test]
fn expand_and_collapse_are_not_declared_on_tree_item() {
    let (_h, id, snap, update) = fixture(Probe::new(AccessRole::TreeItem, "节点"));
    let node = update
        .nodes
        .iter()
        .find(|(n, _)| *n == node_id(id))
        .map(|(_, n)| n)
        .unwrap();
    assert!(!node.supports_action(Action::Expand), "树节点未声明 Expand");
    assert!(
        !node.supports_action(Action::Collapse),
        "树节点未声明 Collapse"
    );
    for action in [Action::Expand, Action::Collapse] {
        assert_eq!(
            map_action(&request(action, node_id(id), None), &update, &snap),
            None,
            "{action:?} 不映射（事件表表达不了）"
        );
    }
}

/// SetValue：树的 `Commit` 是「光标处插入」，不是「替换整个值」，故同样不声明。
#[test]
fn set_value_is_not_declared_on_text_input() {
    let (_h, id, snap, update) = fixture(Probe::new(AccessRole::TextInput, "输入"));
    let node = update
        .nodes
        .iter()
        .find(|(n, _)| *n == node_id(id))
        .map(|(_, n)| n)
        .unwrap();
    assert!(!node.supports_action(Action::SetValue));
    assert!(node.supports_action(Action::Focus), "输入框仍可聚焦");
    let req = request(
        Action::SetValue,
        node_id(id),
        Some(ActionData::Value("新值".into())),
    );
    assert_eq!(map_action(&req, &update, &snap), None);
}

/// 陈旧 NodeId（树更新后读屏还拿着旧 id）：一律拒绝，不猜目标。
#[test]
fn stale_node_id_is_rejected() {
    let (_h, _id, snap, update) = fixture(Probe::new(AccessRole::Button, "确定"));
    let stale = NodeId(u64::MAX - 7);
    for action in [Action::Click, Action::Focus] {
        assert_eq!(
            map_action(&request(action, stale, None), &update, &snap),
            None
        );
    }
}

/// 合成项（菜单行）没有框架 id，但有点击矩形：点击按矩形中心走真实命中。
#[test]
fn synthetic_item_click_maps_to_item_center_but_focus_is_rejected() {
    let (_h, id, snap, update) = fixture(Probe::new(AccessRole::Menu, "菜单").rows(2));
    // 合成项 id 从 u64::MAX 往下分配（先序），见 src/lib.rs 的 SYNTHETIC_ID_BASE。
    let first = NodeId(u64::MAX);
    let node = update
        .nodes
        .iter()
        .find(|(n, _)| *n == first)
        .map(|(_, n)| n)
        .unwrap();
    assert!(node.supports_action(Action::Click), "菜单行声明 Click");
    assert!(!node.supports_action(Action::Focus), "菜单行不声明 Focus");
    let item = snap.find_item("项0").expect("快照里有合成项");
    assert_eq!(
        map_action(&request(Action::Click, first, None), &update, &snap),
        Some(A11yAction::Click {
            at: Point::new(
                item.bounds.origin.x + item.bounds.size.width / 2.0,
                item.bounds.origin.y + item.bounds.size.height / 2.0
            )
        })
    );
    assert_eq!(
        map_action(&request(Action::Focus, first, None), &update, &snap),
        None
    );
    // 宿主菜单本身不是可点角色：不声明 Click。
    assert_eq!(
        map_action(&request(Action::Click, node_id(id), None), &update, &snap),
        None
    );
}

/// 未知 / 不支持的动作：全部动作 × 真 id / 陈旧 id / 合成 id 都不 panic，
/// 且只有 Click / Focus 可能被映射出来。
#[test]
fn every_action_on_any_target_is_safe() {
    let (_h, id, snap, update) = fixture(Probe::new(AccessRole::Button, "确定").rows(1));
    let all = [
        Action::Click,
        Action::Focus,
        Action::Blur,
        Action::Collapse,
        Action::Expand,
        Action::CustomAction,
        Action::Decrement,
        Action::Increment,
        Action::HideTooltip,
        Action::ShowTooltip,
        Action::ReplaceSelectedText,
        Action::ScrollDown,
        Action::ScrollLeft,
        Action::ScrollRight,
        Action::ScrollUp,
        Action::ScrollIntoView,
        Action::ScrollToPoint,
        Action::SetScrollOffset,
        Action::SetTextSelection,
        Action::SetSequentialFocusNavigationStartingPoint,
        Action::SetValue,
        Action::ShowContextMenu,
    ];
    let targets = [
        node_id(id),
        NodeId(0),
        NodeId(u64::MAX),
        NodeId(u64::MAX - 1),
    ];
    for action in all {
        for target in targets {
            let mapped = map_action(&request(action, target, None), &update, &snap);
            assert!(
                matches!(
                    mapped,
                    None | Some(A11yAction::Click { .. }) | Some(A11yAction::Focus { .. })
                ),
                "{action:?} 在 {target:?} 上映射出了不可执行的意图：{mapped:?}"
            );
        }
    }
}

/// 发布侧与映射侧同一张表：按钮声明 Click + Focus，Label 一个都不声明。
#[test]
fn published_actions_match_the_mapping_table() {
    let mut h = TestHarness::new(200.0, 120.0);
    let button = h
        .tree
        .insert(h.root(), Probe::new(AccessRole::Button, "确定"));
    let mut label = Probe::new(AccessRole::Label, "说明");
    label.focusable = false;
    let text = h.tree.insert(h.root(), label);
    h.frame();
    let update = update_for_tree(&h.tree);
    let node = |id: WidgetId| {
        update
            .nodes
            .iter()
            .find(|(n, _)| *n == node_id(id))
            .map(|(_, n)| n)
            .unwrap()
    };
    assert!(node(button).supports_action(Action::Click));
    assert!(node(button).supports_action(Action::Focus));
    assert!(!node(text).supports_action(Action::Click));
    assert!(!node(text).supports_action(Action::Focus));
}
