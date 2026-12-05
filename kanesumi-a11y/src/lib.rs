// kanesumi-a11y —— 无障碍平台桥：元素树快照 → AccessKit 树。
//
// 分工（参 docs/ELEMENT_TREE.md §Ⅸ）：
//
//   kanesumi-element  Tree::access_snapshot()   ← 纯数据快照（E6 地基，已有多轮验收）
//          ↓  本 crate：快照 → accesskit::TreeUpdate（纯数据 → 纯数据）
//   accesskit_unix（AT-SPI）/ accesskit_windows（UIA）  ← 平台适配器，把树交给读屏
//
// 为什么把「映射」单独成 crate 而不是塞进 element：
// 1. 依赖方向。element 是控件平台的地基，不该为了无障碍拖进一个跨平台协议库；
//    反过来把映射放在最上层，任何外壳（harness / gallery / 未来的 kanesumi-shell）都按需接。
// 2. **可验性**。映射是纯函数（快照 → 树），在任何平台都能单测；平台适配器只能在目标
//    平台验。两者拆开后，Windows 上就能把「角色 / 名字 / 子节点 / 焦点 / 合成项」全部钉死，
//    Linux 上只剩「把这份树接上 D-Bus」这一小步。
//
// 两条通路，方向相反：
// 1. **发布**（UI 线程 → 读屏）：快照 → `TreeUpdate`，本 crate 的纯函数，任意平台可测。
// 2. **回灌**（读屏 → UI 线程）：`ActionRequest` → [`A11yAction`] → 外壳执行（tp-g1）。
//    适配器回调在别的线程，故经 [`ActionQueue`] 过一手，UI 线程每帧取走。
//
// 回灌只声明**树真能做到**的动作（[`map_action`] 与发布时声明用同一张表）：`Click` 走与
// 真实指针相同的命中路由，`Focus` 走 `Tree::focus`。元素树的事件表没有「展开 / 收起」
// 事件，`Commit` 也只是「在光标处插入」而非「替换整个值」，故 `Expand` / `Collapse` /
// `SetValue` 不声明、不映射 —— 声明了却做不到，比不声明更糟（读屏会显示按了没反应的按钮）。

use accesskit::{Action, ActionRequest, Node, NodeId, Role, Toggled, TreeInfo, TreeUpdate};
use kanesumi_core::Point as KPoint;
use kanesumi_core::Rect as KRect;
use kanesumi_element::{AccessItem, AccessNode, AccessRole, Tree as ElementTree, WidgetId};

/// 重导出树更新类型与角色表：调用方（外壳 / 测试）不必自己再声明一次 `accesskit` 依赖，
/// 也就不会出现「两个 crate 的 `TreeUpdate` 类型对不上」这种只能靠链接期发现的问题。
pub use accesskit::{
    Action as A11yActionKind, ActionRequest as A11yActionRequest, Node as A11yNode,
    NodeId as A11yNodeId, Role as A11yRole, TreeId as A11yTreeId, TreeUpdate as A11yUpdate,
};

/// Linux 读屏（AT-SPI）适配器。**默认关**：feature `at-spi` 同时用于「接线」与「编译
/// 验证」—— 在任意平台跑 `cargo check -p kanesumi-a11y --features at-spi` 都能把这份
/// 代码编一遍（`accesskit_unix` 本身是纯 Rust），于是 Linux 适配器不必等 Linux 机器才能
/// 确认类型与 API 没用错。运行时它只在 Linux 上真的连得上 AT-SPI。
#[cfg(feature = "at-spi")]
pub mod atspi;

/// 工具名（AccessKit 用来向读屏自我介绍）。
pub const TOOLKIT_NAME: &str = "Kanesumi";

/// 读屏动作 → 元素树能执行的一步。纯数据，由外壳在 UI 线程执行（参 [`map_action`]）。
///
/// 只有「树真能做到」的动作才会出现：`Click` 走与真实指针相同的命中路由，`Focus` 走
/// `Tree::focus`。展开 / 收起 / 整值替换不在表里（元素树事件表表达不了，见文件头注）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum A11yAction {
    /// 在目标节点矩形中心合成一次左键点击。
    ///
    /// 坐标是**元素树内容坐标**：树的外壳输入本来就吃这套坐标。a2d 之后主表面是整窗，
    /// 内容原点只用来把 bounds 报给读屏，**不进命中路径** —— 执行方不得再叠
    /// `ChromeInsets` / `content_origin`（tp-g1 §3）。
    Click { at: KPoint },
    /// 程序化聚焦。`keyboard = false`：读屏聚焦与指针聚焦同属「非键盘」，不画键盘焦点框。
    Focus { target: WidgetId },
}

/// 读屏线程 → UI 线程的动作队列（与 [`SnapshotSlot`] 方向相反的另一条交接点）。
///
/// 适配器的 `do_action` 在 D-Bus 线程上被调；元素树只活在 UI 线程且不是 `Sync`，所以
/// 回调里只能入队。UI 线程每帧取走、按快照映射成 [`A11yAction`] 后走真实输入路由。
#[derive(Debug, Clone, Default)]
pub struct ActionQueue(std::sync::Arc<std::sync::Mutex<Vec<ActionRequest>>>);

impl ActionQueue {
    pub fn new() -> Self {
        Self::default()
    }

    /// 入队（读屏线程调用）。
    pub fn push(&self, request: ActionRequest) {
        self.0.lock().expect("无障碍动作队列锁中毒").push(request);
    }

    /// 取走当前全部请求（UI 线程每帧调用）。顺序 = 到达顺序。
    pub fn drain(&self) -> Vec<ActionRequest> {
        std::mem::take(&mut *self.0.lock().expect("无障碍动作队列锁中毒"))
    }
}

/// 可点激活的角色（读屏「点击」= 指针点在它身上）。
fn clickable(role: Option<AccessRole>) -> bool {
    matches!(
        role,
        Some(AccessRole::Button)
            | Some(AccessRole::CheckBox)
            | Some(AccessRole::Switch)
            | Some(AccessRole::ListItem)
            | Some(AccessRole::TreeItem)
            | Some(AccessRole::TabItem)
            | Some(AccessRole::MenuItem)
    )
}

/// 快照节点要声明的动作（发布时写进 `Node`，映射时按同一张表校验）。
///
/// 禁用节点不声明任何动作：读屏点一个禁用按钮应当是「按不动」，而不是「按了没反应」。
fn actions_for_node(node: &AccessNode) -> Vec<Action> {
    let mut actions = Vec::new();
    if node.disabled {
        return actions;
    }
    if clickable(node.role) {
        actions.push(Action::Click);
    }
    // 合成项不在此列：它们没有框架节点 id，`Tree::focus` 寻不到目标。
    if node.focusable {
        actions.push(Action::Focus);
    }
    actions
}

/// 合成项（菜单条目 / 列表行）要声明的动作：只有点击，且由真实命中路由到宿主控件。
fn actions_for_item(item: &AccessItem) -> Vec<Action> {
    if item.disabled || !clickable(Some(item.role)) {
        return Vec::new();
    }
    vec![Action::Click]
}

/// 动作请求 → 元素树动作。**纯函数**：不支持 / 未声明 / 陈旧 / 禁用一律 `None`。
///
/// `update` 是读屏看到的那份树（声明与矩形都以它为准）；`snapshot` 用来把 AccessKit
/// 节点 id 换回框架 `WidgetId`（焦点动作需要）。两棵同源、同帧生成。
///
/// 为什么不在请求里信任目标 id：读屏可能在树更新后还持有旧 id（陈旧 NodeId），而旧矩形
/// 上的点击仍应走**真实命中**——用户看到的就是旧位置。映射只负责「点哪儿 / 聚焦谁」，
/// 命中与控件语义一概不碰。
pub fn map_action(
    request: &ActionRequest,
    update: &TreeUpdate,
    snapshot: &AccessNode,
) -> Option<A11yAction> {
    let (_, node) = update
        .nodes
        .iter()
        .find(|(id, _)| *id == request.target_node)?;
    if node.is_disabled() || !node.supports_action(request.action) {
        return None;
    }
    match request.action {
        Action::Click => {
            let b = node.bounds()?;
            let (w, h) = (b.x1 - b.x0, b.y1 - b.y0);
            // 零面积节点没有可点的中心：报「做不到」比点 (0,0) 更诚实。
            if !(w > 0.0 && h > 0.0) {
                return None;
            }
            Some(A11yAction::Click {
                at: KPoint::new(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32),
            })
        }
        Action::Focus => Some(A11yAction::Focus {
            target: find_widget(snapshot, request.target_node)?,
        }),
        // 未声明的动作走不到这里；将来若给某角色加了动作而忘了执行分支，这里返回 None
        // 而不是 panic（读屏发来的东西一律当不可信输入）。
        _ => None,
    }
}

/// 按 AccessKit 节点 id 在快照里找框架节点（合成项没有框架 id → `None`）。
fn find_widget(node: &AccessNode, id: NodeId) -> Option<WidgetId> {
    if node_id(node.id) == id {
        return Some(node.id);
    }
    node.children.iter().find_map(|c| find_widget(c, id))
}

/// 最近一帧的树更新 —— 无障碍适配器在**别的线程**上要树，而元素树只活在 UI 线程。
///
/// 这是两边唯一的交接点：UI 线程每帧 `publish`，适配器线程 `current` 取一份克隆。
/// 为什么不让适配器直接读元素树：`Tree` 不是 `Sync`（控件以 `&mut` 调用），跨线程读它
/// 要么拿锁把整棵树锁住（每帧与读屏抢锁），要么把快照改成 `Arc` 结构 —— 后者等于在本就
/// 纯数据的快照上再包一层。存一份**已经生成好的** `TreeUpdate` 最省事，也最不容易错。
#[derive(Debug, Clone, Default)]
pub struct SnapshotSlot(std::sync::Arc<std::sync::Mutex<Option<TreeUpdate>>>);

impl SnapshotSlot {
    pub fn new() -> Self {
        Self::default()
    }

    /// 换成本帧的树（覆盖旧的）。
    pub fn publish(&self, update: TreeUpdate) {
        *self.0.lock().expect("无障碍快照锁中毒") = Some(update);
    }

    /// 取最近一帧的树（无则 `None` —— 适配器自身会撑过「首帧还没来」的窗口）。
    pub fn current(&self) -> Option<TreeUpdate> {
        self.0.lock().expect("无障碍快照锁中毒").clone()
    }

    /// 是否已有可用的树。
    pub fn is_ready(&self) -> bool {
        self.0.lock().expect("无障碍快照锁中毒").is_some()
    }
}

/// 合成项（菜单条目 / 列表行）的节点 id 从这里**往下**分配。
///
/// 为什么不用 `WidgetId::to_u64()` 之外的另一段空间：那个编码是 `gen << 32 | index`，
/// 真实 id 远小于 `u64::MAX`。合成项不是框架节点、没有 `WidgetId`，从最大值往下取可以保证
/// 与真节点不撞号，同时保持「同一结构 → 同一 id」（确定性分配，AT 侧的对象身份才稳定）。
const SYNTHETIC_ID_BASE: u64 = u64::MAX;

/// 框架节点 id → AccessKit 节点 id（同一份 id 空间，事件与命中都靠它对上）。
pub fn node_id(id: WidgetId) -> NodeId {
    NodeId(id.to_u64())
}

/// 元素的坐标 → AccessKit 的矩形（同一种坐标系：都是逻辑像素、y 向下、绝对位置）。
///
/// `offset` 把元素树的内容坐标补到主表面坐标（CSD 外框内缩；服务端装饰为 0）。
/// 读屏拿到的是窗口里的实际位置，必须与用户看到的一致（参 tp-a2d §设计 3）。
fn rect(r: KRect, offset: (f32, f32)) -> accesskit::Rect {
    accesskit::Rect {
        x0: (r.origin.x + offset.0) as f64,
        y0: (r.origin.y + offset.1) as f64,
        x1: (r.origin.x + offset.0 + r.size.width) as f64,
        y1: (r.origin.y + offset.1 + r.size.height) as f64,
    }
}

/// 控件角色 → AccessKit 角色。
///
/// `AccessRole` 是 `#[non_exhaustive]`（角色表还在长）：未知角色给 `GenericContainer`，
/// 而不是 `Unknown` —— `Unknown` 会让读屏报「未知控件」，而未知角色其实是「我们新加了一种
/// 控件、读屏这边暂时当作容器」；`GenericContainer` 至少能继续读出它的子元素。
fn role_of(role: Option<AccessRole>) -> Role {
    match role {
        Some(AccessRole::Button) => Role::Button,
        Some(AccessRole::CheckBox) => Role::CheckBox,
        Some(AccessRole::Switch) => Role::Switch,
        Some(AccessRole::TextInput) => Role::TextInput,
        Some(AccessRole::Label) => Role::Label,
        Some(AccessRole::List) => Role::List,
        Some(AccessRole::ListItem) => Role::ListItem,
        Some(AccessRole::TreeItem) => Role::TreeItem,
        Some(AccessRole::TabItem) => Role::Tab,
        Some(AccessRole::Menu) => Role::Menu,
        Some(AccessRole::MenuItem) => Role::MenuItem,
        Some(AccessRole::Group) => Role::Group,
        Some(AccessRole::Page) => Role::Region,
        Some(AccessRole::Other) => Role::GenericContainer,
        None => Role::GenericContainer,
        _ => Role::GenericContainer,
    }
}

/// 把一棵元素树的无障碍快照转成 AccessKit 的一帧更新（读屏侧唯一输入）。
///
/// 焦点取 `tree.focused()`：AccessKit 要求每次更新都给出焦点节点（没有焦点时给根）。
pub fn update_for_tree(tree: &ElementTree) -> TreeUpdate {
    update(&tree.access_snapshot(), tree.focused())
}

/// 同 [`update_for_tree`]，但把 bounds 从内容坐标平移 `origin`（CSD 外框内缩的原点）。
///
/// 元素树按内容尺寸排版；主表面是整窗时二者差一个标题栏 + 边线。外壳在 configure 后
/// 把偏移推给 TreeHost，发布快照时用它补到主表面坐标（tp-a2d §设计 3）。
pub fn update_for_tree_offset(tree: &ElementTree, origin: kanesumi_core::Point) -> TreeUpdate {
    update_with_offset(&tree.access_snapshot(), tree.focused(), (origin.x, origin.y))
}

/// 快照 → 一帧 AccessKit 更新（纯函数：同一快照必得同一份更新，便于测试与重放）。
///
/// 直接产出**全量**节点表：AccessKit 允许增量，但增量需要「哪块变了」的差分，而元素树手里
/// 最便宜且最准确的那份信息就是快照本身。等真机量出瓶颈再谈增量（届时本函数签名不变，
/// 只多一个 `&mut AccessKitSession` 之类的入参，属新增）。
pub fn update(snapshot: &AccessNode, focus: Option<WidgetId>) -> TreeUpdate {
    update_with_offset(snapshot, focus, (0.0, 0.0))
}

/// 带坐标偏移的版本：bounds 在内容坐标上各加 `offset`（主表面坐标）。
pub fn update_with_offset(
    snapshot: &AccessNode,
    focus: Option<WidgetId>,
    offset: (f32, f32),
) -> TreeUpdate {
    let mut builder = Builder {
        nodes: Vec::new(),
        next_synthetic: SYNTHETIC_ID_BASE,
        offset,
    };
    let root = builder.push_tree(snapshot);
    let focus = focus
        .map(node_id)
        .filter(|id| builder.nodes.iter().any(|(n, _)| n == id))
        .unwrap_or(root);
    let mut tree = TreeInfo::new(root);
    tree.toolkit_name = Some(TOOLKIT_NAME.to_string());
    tree.toolkit_version = Some(env!("CARGO_PKG_VERSION").to_string());
    TreeUpdate {
        nodes: builder.nodes,
        tree: Some(tree),
        tree_id: accesskit::TreeId::ROOT,
        focus,
    }
}

/// 深优先展平：先建子节点（拿到 id），再建自己（children 要写 id）。
struct Builder {
    nodes: Vec<(NodeId, Node)>,
    next_synthetic: u64,
    /// 内容坐标 → 主表面坐标的平移（CSD 外框内缩；默认 0）。
    offset: (f32, f32),
}

impl Builder {
    /// 递归展平一个快照节点，返回它的 AccessKit id。
    fn push_tree(&mut self, snapshot: &AccessNode) -> NodeId {
        let id = node_id(snapshot.id);
        let mut children = Vec::with_capacity(snapshot.children.len() + snapshot.items.len());
        for child in &snapshot.children {
            children.push(self.push_tree(child));
        }
        // 合成项（菜单条目 / 列表行）：控件自己画在同一个节点里的行。它们在 AT 侧必须是
        // **该节点的子元素**，否则读屏无法逐条枚举（参 docs/ELEMENT_TREE.md §Ⅸ-2）。
        for item in &snapshot.items {
            children.push(self.push_item(item));
        }

        let role = role_of(snapshot.role);
        let mut node = Node::new(role);
        // 名字为空串时不写：AccessKit 会把空 label 当成「有名字且为空」，而读屏对
        // 「有名字但空」和「没名字」的处理不同（后者会去翻子元素猜名字）。
        //
        // `Role::Label` 是**唯一例外**：AccessKit 明确约定静态文本的内容走 `value` 而不是
        // `label`（见 accesskit `Node::label` 的文档）。放错位置的表现是读屏拿到一个
        // 「名字为空」的静态文本 —— Linux 真机 AT-SPI 验收时就是这么发现的（kanesumi-a11y 第一版）。
        let name = snapshot
            .name
            .as_ref()
            .filter(|n| !n.trim().is_empty())
            .cloned();
        if role == Role::Label {
            if let Some(text) = name {
                node.set_value(text);
            }
        } else if let Some(text) = name {
            node.set_label(text);
        }
        // 普通节点的 value 是「控件当前值」（输入框内容 / 列表选中项），与 label 互不替代。
        if role != Role::Label
            && let Some(value) = &snapshot.value
        {
            node.set_value(value.clone());
        }
        if snapshot.disabled {
            node.set_disabled();
        }
        // selected / xpanded 在 AccessKit 里是**三态**（Option<bool>）：None = 该概念
        // 不适用，Some(false) = 明确未选中 / 已折叠。两者必须分开传，读屏才不会把
        // 「不适用」读成「未选中」。
        if let Some(selected) = snapshot.selected {
            node.set_selected(selected);
        }
        if let Some(expanded) = snapshot.expanded {
            node.set_expanded(expanded);
        }
        if let Some(checked) = snapshot.checked {
            node.set_toggled(Toggled::from(checked));
        }
        // 声明读屏能触发的动作：与 `map_action` 的可执行范围同一张表（tp-g1）。
        for action in actions_for_node(snapshot) {
            node.add_action(action);
        }
        node.set_bounds(rect(snapshot.bounds, self.offset));
        node.set_children(children);
        self.nodes.push((id, node));
        id
    }

    /// 合成项 → 子节点。id 由括号里递增分配（确定性：同一位置永远同一个 id）。
    fn push_item(&mut self, item: &kanesumi_element::AccessItem) -> NodeId {
        let id = NodeId(self.next_synthetic);
        self.next_synthetic -= 1;
        let mut children = Vec::with_capacity(item.children.len());
        for child in &item.children {
            children.push(self.push_item(child));
        }
        let mut node = Node::new(role_of(Some(item.role)));
        if !item.name.trim().is_empty() {
            node.set_label(item.name.clone());
        }
        if let Some(value) = &item.value {
            node.set_value(value.clone());
        }
        if item.disabled {
            node.set_disabled();
        }
        if let Some(selected) = item.selected {
            node.set_selected(selected);
        }
        if let Some(expanded) = item.expanded {
            node.set_expanded(expanded);
        }
        if let Some(checked) = item.checked {
            node.set_toggled(Toggled::from(checked));
        }
        for action in actions_for_item(item) {
            node.add_action(action);
        }
        node.set_bounds(rect(item.bounds, self.offset));
        node.set_children(children);
        self.nodes.push((id, node));
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::widgets::Border;

    /// 外框内缩：快照 bounds 整体平移，读屏看到的是窗口里的实际位置（tp-a2d §设计 3）。
    #[test]
    fn offset_shifts_every_bound_by_the_content_origin() {
        let mut h = TestHarness::new(320.0, 240.0);
        let child = h.tree.insert(h.root(), Border::new());
        h.frame();
        let base = update_for_tree(&h.tree);
        let shifted = update_for_tree_offset(&h.tree, kanesumi_core::Point::new(1.0, 28.0));
        let bounds = |u: &TreeUpdate, id: NodeId| {
            u.nodes
                .iter()
                .find(|(i, _)| *i == id)
                .and_then(|(_, n)| n.bounds())
                .expect("节点必须带矩形")
        };
        let b0 = bounds(&base, node_id(child));
        let b1 = bounds(&shifted, node_id(child));
        assert!((b1.x0 - b0.x0 - 1.0).abs() < 1e-6, "x 整体右移边线宽");
        assert!((b1.y0 - b0.y0 - 28.0).abs() < 1e-6, "y 整体下移标题栏高");
        assert!((b1.x1 - b1.x0) - (b0.x1 - b0.x0) < 1e-6, "宽度不变");
    }
}
