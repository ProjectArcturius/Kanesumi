// widget.rs —— 控件契约与各阶段上下文。参 ELEMENT_TREE §Ⅲ.2。
//
// 控件不持有子控件、不自知位置：子节点经 `ctx.children()` 访问，位置由框架 arrange 决定。
// 回调期间控件实例被框架从 arena 暂时取出，上下文持有树的可变借用 —— 这是 Rust 里
// 表达「父控件在量测时递归量测子控件」而不互借的方式（masonry 同款思路，arena 实现）。

use std::any::Any;

use kanesumi_anim::Animation;
use kanesumi_canvas::Scene;
use kanesumi_canvas::text::TextEngine;
use kanesumi_core::{MetroTheme, Point, Rect, Size};

use crate::action::ActionRegistry;
use crate::event::Event;
use crate::id::WidgetId;
use crate::ime::ImeContext;
use crate::props::{Align, Insets, LayoutProps};
use crate::transitions::{Transition, TransitionHandle, TransitionParams};
use crate::tree::{PopupSpec, Tree};

/// 框架维护的交互状态（对应 XAML 的 PointerOver / Pressed / Focused / Disabled 视觉状态）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ControlStates {
    pub hovered: bool,
    pub pressed: bool,
    pub focused: bool,
    /// 焦点由键盘获得（Tab 等）—— 只有此时才画焦点视觉（XAML `FocusState::Keyboard`）。
    pub keyboard_focused: bool,
    /// 自身或任一祖先被禁用。
    pub disabled: bool,
}

impl ControlStates {
    /// 链式置悬停（`#[non_exhaustive]` 后外部不能再写字面量）。
    pub fn with_hovered(mut self, on: bool) -> Self {
        self.hovered = on;
        self
    }

    /// 链式置按下。
    pub fn with_pressed(mut self, on: bool) -> Self {
        self.pressed = on;
        self
    }

    /// 链式置焦点。
    pub fn with_focused(mut self, on: bool) -> Self {
        self.focused = on;
        self
    }

    /// 链式置「焦点由键盘获得」。
    pub fn with_keyboard_focused(mut self, on: bool) -> Self {
        self.keyboard_focused = on;
        self
    }

    /// 链式置禁用。
    pub fn with_disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
}

/// 无障碍角色（第一期只定接口，参 ELEMENT_TREE §Ⅸ）。
///
/// 角色词表只收录**已有控件在用**的项。缺角色时宁可加一项并写明消费者，也不要把菜单
/// 塞进 `Group` / `List`：AT 读出的控件类型会直接说谎，而类型是读屏播报的第一句。
/// `Menu` = UIA `ControlType.Menu` / AT-SPI `menu`（菜单面板）；
/// `MenuItem` = UIA `ControlType.MenuItem` / AT-SPI `menu item`（菜单里的一条命令）；
/// `TreeItem` = UIA `ControlType.TreeItem` / AT-SPI `tree item`（树的一个节点）；
/// `TabItem` = UIA `ControlType.TabItem` / AT-SPI `page tab`（页签条上的一页）。
///
/// `#[non_exhaustive]`：角色表会随控件移植继续增长（已从 5 个长到 12 个）。不加的话，
/// 下游一个 exhaustive match 在下次加角色时就会编译失败 —— 接口稳定性优先，参
/// `docs/API_STABILITY.md` §三。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AccessRole {
    Button,
    CheckBox,
    Switch,
    TextInput,
    Label,
    List,
    ListItem,
    TreeItem,
    TabItem,
    Menu,
    MenuItem,
    Group,
    /// 页面（`Frame` 的页根 / 文档页）。
    Page,
    Other,
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AccessInfo {
    pub role: AccessRole,
    pub name: String,
    pub value: Option<String>,
    /// 勾选 / 开关态（不适用为 None）。
    pub checked: Option<bool>,
}

impl AccessInfo {
    /// 构造一个节点的无障碍描述。
    ///
    /// 标 `#[non_exhaustive]` 后外部不能再写字面量，构造统一走这里；将来加字段
    /// （如 `description` / 快捷键）只改本函数与默认值，不打断调用方。参 `API_STABILITY` §三。
    pub fn new(
        role: AccessRole,
        name: impl Into<String>,
        value: Option<String>,
        checked: Option<bool>,
    ) -> Self {
        Self {
            role,
            name: name.into(),
            value,
            checked,
        }
    }
}

/// **合成无障碍项**：控件自己报告的一行 AT 子元素（对应 UIA 的「项 Peer」）。
///
/// 为什么需要这一层：菜单、列表这类控件把几十行内容画在**一个**框架节点里，
/// 它们不是树的子节点 —— 但读屏必须能逐条枚举、逐条读角色与勾选态。WinUI 的做法也是
/// 给虚拟化项合成 AutomationPeer，而不是给每一行建一个框架元素。
///
/// 与真节点的区别（也是约束）：合成项**不参与命中、焦点与布局**，几何由控件自己算并原样
/// 上报；框架只校验它落在控件矩形 ⊕ `paint_overflow` 之内（否则读屏点到的地方点不出东西）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AccessItem {
    pub role: AccessRole,
    pub name: String,
    pub value: Option<String>,
    pub checked: Option<bool>,
    /// 选中态（列表行这类；不适用为 None）。
    pub selected: Option<bool>,
    /// 展开态（树节点 / 可折叠项；不适用为 None）。
    pub expanded: Option<bool>,
    /// 键盘 / 指针的**当前项**（对话框按钮、工具栏这类自绘项用；读屏靠它播报「当前在哪个按钮」）。
    pub focused: bool,
    /// 控件坐标系里的矩形（与被报告节点的 bounds 同一坐标系）。
    pub bounds: Rect,
    pub disabled: bool,
    /// 子项（子菜单的条目挂在父项之下，不摊平到同一层）。
    pub children: Vec<AccessItem>,
}

impl AccessItem {
    pub fn new(role: AccessRole, name: impl Into<String>, bounds: Rect) -> Self {
        Self {
            role,
            name: name.into(),
            value: None,
            checked: None,
            selected: None,
            expanded: None,
            focused: false,
            bounds,
            disabled: false,
            children: Vec::new(),
        }
    }
}

/// 控件契约。
pub trait Widget: Any {
    /// 量测：返回期望尺寸（内容 + 内边距；**不含** margin，margin 由框架加）。
    /// `available` 已扣 margin 并被固定尺寸 / max 收窄；可为无穷（该轴无界）。
    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size;

    /// 控件默认样式给出的对齐（横, 竖）= XAML 默认样式里的 `HorizontalAlignment` /
    /// `VerticalAlignment`。框架只在子节点的 [`LayoutProps::h_align`] / `v_align` 为
    /// [`Align::Auto`]（应用没设本地值）时取它；应用显式设了本地值就覆盖本方法。
    ///
    /// 返回值**不得含 `Auto`**：控件必须给具体值（缺省 = 旧行为 `Stretch`）。参
    /// `docs/DEFAULT_ELEGANCE_PLAN.md` §二（WinUI 2 `generic.xaml` 真值）与 §三-1。
    fn default_align(&self) -> (Align, Align) {
        (Align::Stretch, Align::Stretch)
    }

    /// 排列：容器对每个子节点调用 `ctx.arrange_child`。
    /// 默认把每个子节点铺满自身矩形（XAML `ContentControl` 语义）—— 带内容的控件
    /// （按钮里的标签）不写 arrange 也不会让子节点静默落在零矩形上。叶子无子节点，零开销。
    fn arrange(&mut self, ctx: &mut ArrangeCtx, rect: Rect) {
        for c in ctx.children() {
            ctx.arrange_child(c, rect);
        }
    }

    /// 自绘（只画自己；子节点由框架随后按树序绘制）。
    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene);

    /// 子节点之后的自绘（叠在内容之上：滚动条、覆盖描边）。与 `paint` 同一次失效重画，
    /// 画在子树裁剪之外、仍受祖先裁剪约束。
    fn paint_after(&mut self, _ctx: &mut PaintCtx, _scene: &mut Scene) {}

    /// 路由事件。`ctx.set_handled()` 截停冒泡。
    fn event(&mut self, _ctx: &mut EventCtx, _event: &Event) {}

    /// 动画 tick —— 在 `request_anim_frame` 或 `UpdateCtx::animate` 登记后被调用。
    /// 用 `ctx.animate(&mut anim)` 推进动画：按真实时钟求值、未稳态自动续帧（参 ELEMENT_TREE §Ⅴ-bis）。
    /// 结构保证「动画只动视觉」：`UpdateCtx` 只提供 `invalidate_paint` / `invalidate_arrange`，
    /// 不提供量测失效。
    fn update(&mut self, _ctx: &mut UpdateCtx, _dt: f64) {}

    /// 插树 / `edit` 后是否有「未稳态动画」需要框架登记续帧。
    ///
    /// 背景（k-switch-init）：`frame()` 只对 `anim` 集合里的节点调 `update`，而
    /// 「构造后 `set_target` / `set_checked` 再插树」的控件不在集合里，动画永远
    /// 停在初值（开关 knob 停左侧实证：ime3/07 截图）。框架在 `insert*` 与 `edit`
    /// 之后查本方法，为 true 则 `request_anim` 一次，之后由 `update` 的
    /// `ctx.animate` 自动续帧。默认 false —— 无动画控件零开销；
    /// 带 `MetroAnim` / 循环相位的控件按自身稳态返回。参 docs/ELEMENT_TREE.md §Ⅴ-bis。
    fn wants_anim(&self) -> bool {
        false
    }

    /// 布局前的子节点实现钩子（虚拟化容器用）。默认不做事。
    ///
    /// 调用时机：`Tree::frame` 在 measure 之前，对本节点被标记 `needs_realize` 且
    /// `wants_realize()` 为真时调用一次，调用后标记清除。容器在这里按**上一帧**的 `rect`
    /// 视口增删子节点（`RealizeCtx::insert_child` / `remove_child`）—— 被移除的子节点会走
    /// 框架的回收清理（焦点 / 捕获 / 悬停 / 弹层引用一并断开）。参 docs/ELEMENT_TREE.md §Ⅳ-bis。
    fn realize(&mut self, _ctx: &mut RealizeCtx) {}

    /// 是否需要 `realize`（避免框架每帧对所有节点做可实现性判断）。
    /// 返回 true 的容器必须能从**任意帧**的 `realize` 幂等收敛（重复调用不改变结果）。
    fn wants_realize(&self) -> bool {
        false
    }

    /// 占 Tab 位、可被点击聚焦。
    fn focusable(&self) -> bool {
        false
    }

    /// 是否有随 hover / pressed / focused 变化的外观。`true` 时框架在状态变化后自动重画本节点；
    /// 且本节点是指针按下时的「交互目标」（Click 投给它）。默认同 `focusable`。
    fn has_visual_states(&self) -> bool {
        self.focusable()
    }

    /// 键盘焦点时是否由框架画焦点视觉（直角描边，`focus_stroke`）。自绘焦点的控件返回 false。
    fn focus_visual(&self) -> bool {
        true
    }

    /// 命中测试。默认矩形内即命中。无背景的容器应返回 false（空白处穿透，COMPOSITION 契约 12）。
    fn hit_test(&self, rect: Rect, pos: Point) -> bool {
        rect.contains(pos)
    }

    /// 可拖出（tp-b2）。默认 false —— 不参与拖动阈值的任何额外开销。
    fn can_drag(&self) -> bool {
        false
    }

    /// 可接收拖入（tp-b2）。默认 false。
    fn allow_drop(&self) -> bool {
        false
    }

    /// 悬停区域默认与点击相同。级联菜单可让面板间隙保持悬停。
    fn hover_hit_test(&self, rect: Rect, pos: Point) -> bool {
        self.hit_test(rect, pos)
    }

    /// 子树绘制与命中是否裁到自身矩形（容器裁剪，参 §Ⅳ.3）。
    fn clips_children(&self) -> bool {
        true
    }

    /// 子节点按滚动偏移排在自身矩形之外（ScrollViewer）。框架的「子矩形 ⊆ 父矩形」
    /// 调试断言对这类节点的直接子节点豁免（可见性由裁剪保证）。
    fn scrolls_children(&self) -> bool {
        false
    }

    /// 键盘焦点落到后代 `target`（表面坐标）时调用：滚动容器应把它滚进视口并返回 true
    /// （XAML `BringIntoView`）。默认不处理。
    fn bring_into_view(&mut self, _ctx: &mut EventCtx, _target: Rect) -> bool {
        false
    }

    // ── 合成滚动（fp4b）：仅滚动器图层的控件实现。参 layer.rs「合成滚动」──────────

    /// 每帧由 `Tree::sync_scrollers` 调用：取滚动几何快照与挂起的主动滚动请求。
    /// 返回 `None` = 不是滚动容器（默认）。
    fn take_scroller_snapshot(&mut self) -> Option<crate::layer::ScrollerSnapshot> {
        None
    }

    /// 合成器回报的滚动偏移（每输出帧至多一次；x 恒 0，y = 纵向位置）。
    /// 控件更新自身偏移并失效排布（命中换算）——**不**触发内容缓冲重提交（框架保证）。
    fn on_scroller_offset(&mut self, _ctx: &mut EventCtx, _x: f32, _y: f32, _present_ns: u64) {}

    /// 合成器回报的相位变化（0=idle 1=interacting 2=inertia 3=animating）。
    /// `scroll_by` / `scroll_to` 完成时 `serial` 带其序号（否则 0）。
    fn on_scroller_state(&mut self, _ctx: &mut EventCtx, _phase: u32, _serial: u32) {}

    /// 框架判定的实现窗口变更（内容坐标矩形）：虚拟化列表据此把实现范围扩到窗口
    /// （视口前后各一屏），下一帧随新窗口内容一起原子提交。
    fn on_scroller_realized(&mut self, _realized: Rect) {}

    /// 合成滚动被撤下（合成器不支持 v3 / 预算超限）：控件复位 composed、回自绘路径。
    fn on_scroller_disabled(&mut self) {}

    /// 画出自身矩形的显式许可（徽标外溢、描边外扩）。框架据此扩展损伤；仍受祖先裁剪。
    fn paint_overflow(&self) -> Insets {
        Insets::ZERO
    }

    /// 聚焦时的 IME 上下文（周边文本 + 光标矩形）。`Some` → 外壳开 text-input。
    /// 框架在每帧绘制后对焦点控件调用一次并缓存（此时布局与排版都是本帧的）。
    fn ime(&self, _rect: Rect, _theme: &MetroTheme, _engine: &TextEngine) -> Option<ImeContext> {
        None
    }

    fn accessibility(&self) -> Option<AccessInfo> {
        None
    }

    /// **合成无障碍项**：本控件内部的 AT 子元素（菜单条目、列表行这类画在一个节点里的内容）。
    ///
    /// `rect` = 本节点 arrange 后的矩形；`theme` 供算行高这类依赖主题的几何；返回的项用自己的 `bounds` 上报位置。
    /// 默认空 —— 普通控件只实现 [`Self::accessibility`]。参 [`AccessItem`] 的「与真节点的区别」。
    fn access_items(&self, _rect: Rect, _theme: &MetroTheme) -> Vec<AccessItem> {
        Vec::new()
    }

    /// 诊断用类型名。
    fn type_name(&self) -> &'static str {
        std::any::type_name::<Self>()
    }
}

// ── 上下文 ─────────────────────────────────────────────────────────────────────

#[non_exhaustive]
pub struct MeasureCtx<'a> {
    pub(crate) tree: &'a mut Tree,
    pub(crate) id: WidgetId,
    pub(crate) engine: &'a TextEngine,
}

impl MeasureCtx<'_> {
    pub fn id(&self) -> WidgetId {
        self.id
    }
    pub fn engine(&self) -> &TextEngine {
        self.engine
    }
    pub fn theme(&self) -> &MetroTheme {
        self.tree.theme()
    }
    /// 元素树动作注册表（菜单 / 命令条取显示名与快捷键文本的唯一来源，tp-b3）。
    pub fn actions(&self) -> &ActionRegistry {
        self.tree.actions()
    }
    pub fn children(&self) -> Vec<WidgetId> {
        self.tree.children(self.id).to_vec()
    }
    pub fn child_props(&self, child: WidgetId) -> LayoutProps {
        self.tree.props(child).unwrap_or_default()
    }
    /// 量测子节点，返回其期望尺寸（**含** margin）。约束不变且未失效时命中缓存。
    pub fn measure_child(&mut self, child: WidgetId, available: Size) -> Size {
        self.tree.measure_node(child, available, self.engine)
    }
    /// measure 期内再次失效量测：标记保留到下一帧（本帧末尾不清，参 ELEMENT_TREE §帧调度）。
    pub fn invalidate_measure(&mut self) {
        self.tree.invalidate_measure(self.id);
    }
    pub fn invalidate_arrange(&mut self) {
        self.tree.invalidate_arrange(self.id);
    }
    pub fn invalidate_paint(&mut self) {
        self.tree.invalidate_paint(self.id);
    }
    pub fn invalidate_realize(&mut self) {
        self.tree.invalidate_realize(self.id);
    }
}

#[non_exhaustive]
pub struct ArrangeCtx<'a> {
    pub(crate) tree: &'a mut Tree,
    pub(crate) id: WidgetId,
    pub(crate) engine: &'a TextEngine,
}

impl ArrangeCtx<'_> {
    pub fn id(&self) -> WidgetId {
        self.id
    }
    pub fn engine(&self) -> &TextEngine {
        self.engine
    }
    pub fn children(&self) -> Vec<WidgetId> {
        self.tree.children(self.id).to_vec()
    }
    pub fn child_props(&self, child: WidgetId) -> LayoutProps {
        self.tree.props(child).unwrap_or_default()
    }
    /// 量测子节点（arrange 中重量测同约束会命中缓存）。
    pub fn measure_child(&mut self, child: WidgetId, available: Size) -> Size {
        self.tree.measure_node(child, available, self.engine)
    }
    /// 把子节点排进 `slot`。框架按子节点的 margin / 对齐 / min / max 解析最终矩形，
    /// 且**结果一律夹紧进 slot**（保险机制 §Ⅳ.3-1）。
    pub fn arrange_child(&mut self, child: WidgetId, slot: Rect) {
        self.tree.arrange_node(child, slot, self.engine);
    }
    /// 将本轮布局的绘制数据交给直接子节点。闭包返回是否变化，仅影响本帧绘制。
    pub fn edit_child_paint<T: Widget>(&mut self, child: WidgetId, edit: impl FnOnce(&mut T) -> bool) {
        if self.tree.parent(child) == Some(self.id) {
            self.tree.edit_paint_in_layout(child, edit);
        }
    }

    /// 覆盖层专用：按弹层规格与锚点求槽位。
    pub(crate) fn popup_slot(&self, child: WidgetId, desired: Size, bounds: Rect) -> Rect {
        self.tree.popup_slot(child, desired, bounds)
    }
    /// 视口 / 可用尺寸变化后要求本节点重新 `realize`（下一帧 measure 之前）。
    pub fn invalidate_realize(&mut self) {
        self.tree.invalidate_realize(self.id);
    }
    /// arrange 期内再失效：标记保留到下一帧。
    pub fn invalidate_measure(&mut self) {
        self.tree.invalidate_measure(self.id);
    }
    pub fn invalidate_arrange(&mut self) {
        self.tree.invalidate_arrange(self.id);
    }
    pub fn invalidate_paint(&mut self) {
        self.tree.invalidate_paint(self.id);
    }
    /// 请求本节点下一帧 `update`（arrange 内启动动画时用，与 `UpdateCtx` 同名同义）。
    pub fn request_anim_frame(&mut self) {
        self.tree.request_anim(self.id);
    }
}

#[non_exhaustive]
pub struct PaintCtx<'a> {
    pub(crate) tree: &'a mut Tree,
    pub(crate) id: WidgetId,
    pub(crate) engine: &'a TextEngine,
    pub(crate) rect: Rect,
    pub(crate) state: ControlStates,
}

impl PaintCtx<'_> {
    pub fn id(&self) -> WidgetId {
        self.id
    }
    pub fn engine(&self) -> &TextEngine {
        self.engine
    }
    pub fn theme(&self) -> &MetroTheme {
        self.tree.theme()
    }
    /// 元素树动作注册表（菜单 / 命令条取显示名与快捷键文本的唯一来源，tp-b3）。
    pub fn actions(&self) -> &ActionRegistry {
        self.tree.actions()
    }
    /// 助记符下划线是否可见（Alt 按住期间；只影响视觉，tp-b3）。
    pub fn mnemonics_visible(&self) -> bool {
        self.tree.mnemonics_visible()
    }
    /// 本节点 arrange 后的矩形 —— 绘制的唯一依据。
    pub fn rect(&self) -> Rect {
        self.rect
    }
    /// 弹层放置区（画级联子菜单等越出自身的弹层内容时用）。默认 = 表面，外壳可放大到整个输出。
    pub fn surface(&self) -> Rect {
        self.tree.popup_bounds()
    }
    pub fn state(&self) -> ControlStates {
        self.state
    }
    /// 本节点的子节点（含被回收池隐藏的）。
    ///
    /// 绘制期需要它的理由：带**内容槽**的控件（按钮里放图标 + 文字，XAML
    /// `Button.Content`）要据此决定「画自己的标签」还是「把画面让给内容」。
    /// 只读 —— 控件不得在绘制期改树。
    pub fn children(&self) -> Vec<WidgetId> {
        self.tree.children(self.id).to_vec()
    }
    pub fn child_props(&self, child: WidgetId) -> LayoutProps {
        self.tree.props(child).unwrap_or_default()
    }
    /// 声明本帧实际重画的范围（逻辑坐标）。
    ///
    /// 缺省损伤 = 本节点这一帧画出的全部命令的外接框。对「一个节点画很多行」的控件
    /// （侧栏导航项、列表行）这不成立：行内悬停只改一行，却把整块算成损伤 —— 真机实测
    /// 侧栏一块 = 整窗 20.56%，切页期间更是把整窗撑成 100%。声明之后按「上一帧声明 ∪
    /// 本帧声明」计损伤，局部重绘只碰声明区。
    ///
    /// 契约：声明必须**覆盖本帧所有变化**，且声明区在重绘时会先被清成背景色再重画 ——
    /// 声明比实际变化小会留下残影，故宁可多报。拿不准就整块声明（与不声明同义）。
    /// 未调用本方法的控件行为一字不变。
    pub fn damage(&mut self, rect: Rect) {
        self.tree.own_paint_damage = Some(match self.tree.own_paint_damage {
            Some(p) => crate::tree::union(p, rect),
            None => rect,
        });
    }

    /// 请求下一帧 `update`（视觉状态过渡 / 动画未到稳态）。
    pub fn request_anim_frame(&mut self) {
        self.tree.request_anim(self.id);
    }
    /// `secs` 秒后调用本节点 `update`（等待期间不占帧）。
    pub fn request_timer(&mut self, secs: f64) {
        self.tree.request_timer(self.id, secs);
    }
    /// 按本帧真实经过时间推进动画，未到稳态自动登记下一帧（无需再手动请求）。
    /// 返回动画当前值；调用方仍需 `invalidate_paint()` 以触发重画。
    pub fn animate<A: Animation>(&mut self, anim: &mut A) -> f64 {
        self.tree.animate(self.id, anim)
    }
    /// 绘制期内再失效（重画自己）：标记保留到下一帧。
    pub fn invalidate_paint(&mut self) {
        self.tree.invalidate_paint(self.id);
    }
    pub fn invalidate_realize(&mut self) {
        self.tree.invalidate_realize(self.id);
    }
}

#[non_exhaustive]
pub struct EventCtx<'a> {
    pub(crate) tree: &'a mut Tree,
    pub(crate) id: WidgetId,
    pub(crate) handled: bool,
}

impl EventCtx<'_> {
    pub fn id(&self) -> WidgetId {
        self.id
    }
    pub fn rect(&self) -> Rect {
        self.tree
            .rect(self.id)
            .unwrap_or(Rect::new(0.0, 0.0, 0.0, 0.0))
    }
    pub fn state(&self) -> ControlStates {
        self.tree.states(self.id)
    }

    /// 最近一次系统剪贴板文本（宿主每帧注入；没有内容时为 `None`）。
    pub fn clipboard_text(&self) -> Option<String> {
        self.tree.clipboard_text().map(str::to_string)
    }
    /// 最近一次主选区文本（Linux 中键粘贴；宿主每帧注入）。
    pub fn primary_text(&self) -> Option<String> {
        self.tree.primary_text().map(str::to_string)
    }

    /// `DragStarting` 里开始填数据包：设置允许的动作，并清空上一次残留。
    pub fn begin_drag(&mut self, actions: crate::drag::DndActions) {
        self.tree.begin_drag(actions);
    }

    /// `DragStarting` 里追加一条 MIME 数据。至少一条才会启动拖动。
    pub fn set_drag_data(&mut self, mime: impl Into<String>, bytes: impl Into<Vec<u8>>) {
        self.tree.set_drag_data(mime, bytes);
    }

    /// `DragStarting` 里提供跟手小图（tp-b2b）；不提供则外壳用缺省样式
    /// （强调色描边 + 首个文本项前若干字）。
    pub fn set_drag_icon(&mut self, icon: crate::drag::DragIcon) {
        self.tree.set_drag_icon(icon);
    }

    /// `DragEnter` / `DragOver`：接受源允许动作中的某一项（不在允许集合内会被宿主拒绝）。
    pub fn accept_drop(&mut self, actions: crate::drag::DndActions) {
        self.tree.accept_drop(actions);
    }

    /// `Drop`：选择要异步读取的 MIME；宿主读回后以 `DropData` 送到同一控件。
    pub fn request_drop(&mut self, mime: impl Into<String>) {
        self.tree.request_drop(mime);
    }
    pub fn theme(&self) -> &MetroTheme {
        self.tree.theme()
    }
    /// 弹层放置区（弹层放置 / 子菜单翻转用）。默认 = 表面，外壳可放大到整个输出。
    pub fn surface(&self) -> Rect {
        self.tree.popup_bounds()
    }
    /// 最近一次指针位置。`Event::Click` 不带坐标 —— 多区域控件（分体按钮、面包屑）据此判区。
    pub fn pointer(&self) -> Option<Point> {
        self.tree.pointer()
    }
    /// 聚焦任意节点（打开弹层后把焦点移进去）。不可聚焦 → false。
    pub fn focus_widget(&mut self, id: WidgetId, keyboard: bool) -> bool {
        self.tree.focus(id, keyboard)
    }
    /// 排版引擎（首帧之前为 None）。点击定位光标等文本命中用。
    pub fn engine(&self) -> Option<&TextEngine> {
        self.tree.engine()
    }
    /// 截停冒泡。
    pub fn set_handled(&mut self) {
        self.handled = true;
    }
    /// 向 App 发出动作（App 在 `take_actions` 中按来源 id 与类型 downcast 处理）。
    pub fn emit<A: Any>(&mut self, action: A) {
        self.tree.push_action(self.id, Box::new(action));
    }
    pub fn invalidate_measure(&mut self) {
        self.tree.invalidate_measure(self.id);
    }
    pub fn invalidate_arrange(&mut self) {
        self.tree.invalidate_arrange(self.id);
    }
    pub fn invalidate_paint(&mut self) {
        self.tree.invalidate_paint(self.id);
    }
    /// 要求本节点下一帧 measure 之前重新 `realize`（虚拟化容器：滚动偏移 / 数据变化后）。
    pub fn invalidate_realize(&mut self) {
        self.tree.invalidate_realize(self.id);
    }
    pub fn request_anim_frame(&mut self) {
        self.tree.request_anim(self.id);
    }
    /// `secs` 秒后调用本节点 `update`（等待期间不占帧）。
    pub fn request_timer(&mut self, secs: f64) {
        self.tree.request_timer(self.id, secs);
    }
    /// 程序化聚焦自身（`keyboard` = 是否显示焦点视觉）。
    pub fn request_focus(&mut self, keyboard: bool) {
        self.tree.focus(self.id, keyboard);
    }
    /// 打开弹层（挂到覆盖层）。锚点缺省为本节点。
    pub fn open_popup(&mut self, widget: impl Widget, mut spec: PopupSpec) -> WidgetId {
        if spec.anchor.is_none() {
            spec.anchor = Some(self.id);
        }
        self.tree.open_popup(widget, spec)
    }
    pub fn close_popup(&mut self, popup: WidgetId) {
        self.tree.close_popup(popup);
    }

    /// 替换同级弹层时立即完成退场，避免新弹层挂到旧表面上。
    pub fn close_popup_immediately(&mut self, popup: WidgetId) {
        self.tree.close_popup(popup);
        if self.tree.popup_closing(popup) {
            self.tree.on_popup_motion_done(popup);
        }
    }

    /// 在**任意节点**下挂子节点（典型：刚 `open_popup` 打开的对话框里塞内容）。
    ///
    /// 有了它，「打开弹层 + 填内容」可以一次写完，不必回到外壳层去拿可变引用 ——
    /// 应用侧不该为了放一个输入框而先 `host.parts_mut()`。
    pub fn insert_child(&mut self, parent: WidgetId, widget: impl Widget) -> WidgetId {
        self.tree.insert(parent, widget)
    }

    /// 同上，带框架布局属性。
    pub fn insert_child_with(
        &mut self,
        parent: WidgetId,
        widget: impl Widget,
        props: LayoutProps,
    ) -> WidgetId {
        self.tree.insert_with(parent, widget, props)
    }
    /// 修改**另一个**节点（典型：输入框在键入时更新它打开的建议弹层）。语义同 `Tree::edit`。
    /// 目标是自身（回调期间已被取出）或不存在 / 类型不符时返回 None。
    pub fn edit<T: Widget, R>(
        &mut self,
        id: WidgetId,
        f: impl FnOnce(&mut T, &mut crate::tree::EditCtx) -> R,
    ) -> Option<R> {
        self.tree.edit(id, f)
    }

    // ── 树查询（只读）──────────────────────────────────────────────────────
    //
    // 事件上下文此前只能「写」（失效 / 聚焦 / 增删子节点），不能「读」结构 —— 于是
    // 组合型控件（对话框按角色分区排布子节点、在命令区里挪焦点）在事件期拿不到自己要
    // 处理的子节点清单，只能把状态另存一份，与框架焦点形成两套真相。以下四项补齐读的一侧，
    // 与 `MeasureCtx` / `ArrangeCtx` / `PaintCtx` 的同名方法是同一份语义。

    /// 本节点的直接子节点（树序 = 声明序）。
    pub fn children(&self) -> Vec<WidgetId> {
        self.tree.children(self.id).to_vec()
    }

    /// 某子节点的框架布局属性（附着属性：布局角色 / 网格格位 / 对齐）。
    pub fn child_props(&self, child: WidgetId) -> LayoutProps {
        self.tree.props(child).unwrap_or_default()
    }

    /// 父节点（根节点返回 `None`）。子节点要关闭「包住自己的弹层」时用它取父 id。
    pub fn parent(&self) -> Option<WidgetId> {
        self.tree.parent(self.id)
    }

    /// 当前持有键盘焦点的节点（无焦点为 `None`）。
    ///
    /// 组合型控件据此判断「焦点在我这个子节点上吗」——判断依据只有框架焦点一处，
    /// 不再另存一份「当前项」字段。
    pub fn focus_id(&self) -> Option<WidgetId> {
        self.tree.focused()
    }

    /// 请求最近的滚动器图层做增量 / 绝对滚动（合成模式的键盘路径：Page 键、Home/End、
    /// `bring_into_view`）。滚动由合成器跟踪器动画完成，控件本地不动。
    /// 本节点不在任何滚动器图层内时返回 false（调用方走自绘路径）。
    pub fn scroller_scroll_by(&mut self, delta: f32) -> bool {
        self.scroller_scroll(crate::layer::ScrollerRequest::ScrollBy { delta })
    }

    pub fn scroller_scroll_to(&mut self, target: f32, animate: bool) -> bool {
        self.scroller_scroll(crate::layer::ScrollerRequest::ScrollTo { target, animate })
    }

    fn scroller_scroll(&mut self, request: crate::layer::ScrollerRequest) -> bool {
        let Some(id) = self.tree.enclosing_scroller(self.id) else {
            return false;
        };
        self.tree.push_scroller_request(id, request);
        true
    }
}

#[non_exhaustive]
pub struct UpdateCtx<'a> {
    pub(crate) tree: &'a mut Tree,
    pub(crate) id: WidgetId,
}

impl UpdateCtx<'_> {
    pub fn id(&self) -> WidgetId {
        self.id
    }
    pub fn invalidate_paint(&mut self) {
        self.tree.invalidate_paint(self.id);
    }
    /// 重排子节点位置 —— **只用于平移类动画**（平滑滚动）。不提供量测失效：
    /// 动画不得改变任何节点的尺寸（参 ELEMENT_TREE §Ⅴ.1「动画只动视觉」）。
    pub fn invalidate_arrange(&mut self) {
        self.tree.invalidate_arrange(self.id);
    }
    /// 要求本节点下一帧 measure 之前重新 `realize`（虚拟化容器：平滑滚动推进后）。
    pub fn invalidate_realize(&mut self) {
        self.tree.invalidate_realize(self.id);
    }
    pub fn request_anim_frame(&mut self) {
        self.tree.request_anim(self.id);
    }
    /// `secs` 秒后再调用本节点 `update`（等待期间不占帧）。
    pub fn request_timer(&mut self, secs: f64) {
        self.tree.request_timer(self.id, secs);
    }
    /// 定时器 / 动画到期时向 App 发动作；与 [`EventCtx::emit`] 共用同一动作队列。
    ///
    /// 为什么需要：`RepeatButton` 的连发由 `update` 里的定时器驱动，而 `update` 原先
    /// 没有发动作的通道 —— 控件只能改自己的字段，App 收不到「又点了一次」。
    pub fn emit<A: Any>(&mut self, action: A) {
        self.tree.push_action(self.id, Box::new(action));
    }
    /// 排版引擎（本帧的，与 measure / paint 同源；树尚未挂引擎时为 `None`）。
    ///
    /// 供「动画在 `update` 里才起」的控件（导航选中指示条：应用经 `edit` 直接写选中，
    /// 控件要到下一帧才知道该从哪一行接到哪一行）。
    pub fn engine(&self) -> Option<&TextEngine> {
        self.tree.engine()
    }
    /// 上一帧布局矩形（本节点）。`update` 发生在 measure 之前，拿的是上一帧产物。
    pub fn rect(&self) -> Rect {
        self.tree.rect(self.id).unwrap_or(Rect::new(0.0, 0.0, 0.0, 0.0))
    }
    /// 按本帧真实经过时间推进动画，未到稳态自动登记下一帧（无需再手动请求）。
    /// 返回动画当前值；调用方仍需 `invalidate_paint()` 以触发重画。
    pub fn animate<A: Animation>(&mut self, anim: &mut A) -> f64 {
        self.tree.animate(self.id, anim)
    }
}

/// 实现钩子上下文（参 `Widget::realize` / docs/ELEMENT_TREE.md §Ⅳ-bis）。
///
/// 回调期间控件实例已被框架从 arena 取出，因此本上下文**不能编辑自身**（`edit(self.id, ..)`
/// 会因目标不存在而返回 None）；只能访问主题 / 引擎 / `children()`，并在自身下增删子节点。
#[non_exhaustive]
pub struct RealizeCtx<'a> {
    pub(crate) tree: &'a mut Tree,
    pub(crate) id: WidgetId,
    pub(crate) engine: &'a TextEngine,
}

impl RealizeCtx<'_> {
    pub fn id(&self) -> WidgetId {
        self.id
    }

    /// 排版引擎（本帧的，与 measure / paint 同源）。
    pub fn engine(&self) -> &TextEngine {
        self.engine
    }

    pub fn theme(&self) -> &MetroTheme {
        self.tree.theme()
    }

    /// 本节点**上一帧**的矩形（首帧未排列时为零矩形）。虚拟化容器据此取视口。
    pub fn rect(&self) -> Rect {
        self.tree
            .rect(self.id)
            .unwrap_or_else(|| Rect::new(0.0, 0.0, 0.0, 0.0))
    }

    /// 表面矩形（首帧视口未知时的兜底 —— 根下的容器首帧即可用）。
    pub fn surface(&self) -> Rect {
        self.tree.surface()
    }

    /// 本节点当前全部子节点（含被回收池隐藏的）。
    pub fn children(&self) -> Vec<WidgetId> {
        self.tree.children(self.id).to_vec()
    }

    pub fn child_props(&self, child: WidgetId) -> LayoutProps {
        self.tree.props(child).unwrap_or_default()
    }

    /// 在自身之下追加子节点（由框架回收）。
    pub fn insert_child(&mut self, widget: impl Widget) -> WidgetId {
        self.tree.insert(self.id, widget)
    }

    /// 在自身之下追加子节点（带框架布局属性）。
    pub fn insert_child_with(&mut self, widget: impl Widget, props: LayoutProps) -> WidgetId {
        self.tree.insert_with(self.id, widget, props)
    }

    /// 在自身之下追加**装箱**子节点（`ItemFactory::build` 的产物）。
    pub fn insert_child_boxed(&mut self, widget: Box<dyn Widget>) -> WidgetId {
        self.tree.insert_boxed_with(self.id, widget, LayoutProps::default())
    }

    /// 在**任意节点**下追加子节点（不限于自身）。
    ///
    /// 给「模板在 realize 期铺进项容器」用：容器的子节点是项壳，模板内容要落到
    /// 项壳里面；`RealizeCtx` 只能看到自身，所以必须能指定父节点。非容器控件不要
    /// 用它绕过自己的布局 —— 子节点仍归父节点量测 / 排列。
    pub fn insert_child_at(&mut self, parent: WidgetId, widget: impl Widget) -> WidgetId {
        self.tree.insert(parent, widget)
    }

    /// 同 [`Self::insert_child_at`]，带框架布局属性。
    pub fn insert_child_at_with(
        &mut self,
        parent: WidgetId,
        widget: impl Widget,
        props: LayoutProps,
    ) -> WidgetId {
        self.tree.insert_with(parent, widget, props)
    }

    /// 删除一个**直接子节点**（及其子树）。非直接子节点忽略。
    pub fn remove_child(&mut self, child: WidgetId) {
        if self.tree.parent(child) == Some(self.id) {
            self.tree.remove(child);
        }
    }

    /// 编辑子节点（语义同 `Tree::edit`）。目标为自身或不存在时返回 None。
    pub fn edit<T: Widget, R>(
        &mut self,
        child: WidgetId,
        f: impl FnOnce(&mut T, &mut crate::tree::EditCtx) -> R,
    ) -> Option<R> {
        self.tree.edit(child, f)
    }

    pub fn set_child_visible(&mut self, child: WidgetId, visible: bool) {
        self.tree
            .update_props(child, |p| p.visible = visible);
    }

    pub fn child_visible(&self, child: WidgetId) -> bool {
        self.tree
            .props(child)
            .is_some_and(|p| p.visible)
    }

    /// `node` 是否为焦点节点的祖先或自身（焦点节点不回收，参 docs/ELEMENT_TREE.md §Ⅳ-bis）。
    pub fn is_focus_related(&self, node: WidgetId) -> bool {
        self.tree
            .focused()
            .is_some_and(|f| self.tree.is_ancestor_or_self(node, f))
    }

    /// 子节点变化 / 视口变化后置本节点量测失效（下一帧重排）。
    pub fn invalidate_measure(&mut self) {
        self.tree.invalidate_measure(self.id);
    }

    /// 要求本节点下一个 realize 周期再实现一次（数据变化时用）。
    pub fn invalidate_realize(&mut self) {
        self.tree.invalidate_realize(self.id);
    }

    /// 给任意节点起一次转场（图层动画）。虚拟化容器在 realize 期给新项壳播入场时用。
    /// 语义同 [`Tree::play_transition`]；门控 / 中断由转场库负责。
    pub fn play_transition(
        &mut self,
        id: WidgetId,
        t: Transition,
        p: TransitionParams,
    ) -> TransitionHandle {
        self.tree.play_transition(id, t, p)
    }
}
