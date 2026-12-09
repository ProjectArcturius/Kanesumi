// tree_host.rs —— 元素树 App 的外壳适配器。参 docs/ELEMENT_TREE.md §Ⅷ。
//
// `TreeHost<A>` 实现现有 `App` trait，因此**外壳主循环零改动**，新（元素树）旧（手写几何）
// App 可以并存、逐个迁移。App 作者只写 `TreeApp`：启动时建树、响应控件动作；
// 命中、焦点、hover、损伤、IME 上下文全部由树负责，`TreeHost` 把它们接到 `App` 钩子上：
//
// | App 钩子            | 元素树                                              |
// |---------------------|-----------------------------------------------------|
// | handle_input        | 指针 / 键盘 / IME 路由（翻译 InputEvent → 树方法）  |
// | focus_move          | Tab 先投给焦点控件，未消费再走树序焦点遍历          |
// | needs_redraw        | `Tree::needs_frame`（失效 / 动画 / 状态变化）       |
// | hover_signature     | 恒定值：悬停变化由树自行失效，外壳不必每次 Move 都重画 |
// | render_into         | `Tree::frame`（动画 → 布局 → 绘制 → 拼接）          |
// | damage_hint         | 本帧重画节点的新旧绘制范围之并（外壳在 render 后取）|
// | ime_focus           | 焦点控件经 `Widget::ime` 产出的上下文               |
// | focus_changed(false)| 关闭可轻触关闭的弹层                                |
// | enable_popups 等    | 弹层分离：覆盖层弹层各由外壳开 xdg_popup 承载（POPUP_PLAN）|

use kanesumi_canvas::Scene;
use kanesumi_canvas::scene::SceneCommand;
use kanesumi_canvas::text::TextEngine;
use kanesumi_controls::{MenuItem, MetroContextMenu};
use kanesumi_core::sizes::WidthClass;
use kanesumi_core::{AppearancePack, MetroTheme, Point, Rect, Size};
use kanesumi_element::{
    Action, ActionId, Key, Modifiers, PopupSpec, Tree, WidgetId,
};
#[cfg(feature = "a11y")]
use kanesumi_element::PointerButton;

use crate::app::{
    App, AppConfig, CursorKind, FloatingLayer, ImeContext, InputEvent, LockEvent, PopupRequest,
    TitleBarInsets, TreeChromeBridge, WindowSizeLimits, WindowState, WindowStateRequest,
};
use crate::appmenu::{AppMenuHandle, MenuTree};

/// 元素树应用。
pub trait TreeApp {
    /// 首帧前取得 Main 背板能力，避免先生成随即丢弃的壁纸；默认不探测。
    fn initial_backdrop_probe(&self) -> bool { false }

    /// 首帧前一次性预热（后台任务的汇合点）。外壳在首帧渲染前调用一次，**耗时不进帧计时**：
    /// 应用可在这里等自建的预热线程（图标查找 / 字形光栅这类一次性成本），把它们从
    /// 「首帧 total」挪到启动阶段。默认空实现。
    ///
    /// 为什么需要专门的钩子：`update` / `render` 都在帧计时里，在那里 join 只是把同一笔
    /// 成本记到 `tick` 段，首帧依旧超标。
    fn prewarm(&mut self) {}
    fn config(&self) -> &AppConfig;

    /// 启动时一次：外壳汇总的 Wayland 能力（架构 §2）。默认空实现。
    fn on_capabilities(&mut self, _caps: &crate::capabilities::Capabilities) {}

    /// 启动时建树（把页面挂到 `tree.root()` 下）。
    fn build(&mut self, tree: &mut Tree);

    /// 内容区逻辑宽跨过 WinUI 2 断点（641 / 1008）时调用；首帧也调用一次。
    ///
    /// 同一档内改窗口大小不调用。应用在这里按 `WidthStates` 一次性 `tree.edit` 应用
    /// 每档的边距 / 列数 / 面板模式。参 dv-1 / `kanesumi_core::sizes::WidthClass`。
    fn on_width_class(&mut self, _tree: &mut Tree, _class: WidthClass) {}

    /// 控件动作回调（按钮点击、勾选切换、文本变化……）。`action` 按具体类型 downcast。
    fn on_action(&mut self, tree: &mut Tree, from: WidgetId, action: Action);

    /// 每帧 tick：非控件状态（时钟、后台任务结果）在这里写回树。
    fn tick(&mut self, _tree: &mut Tree, _dt: f64) {}

    /// 空闲轮询间隔（参 `App::idle_poll`）。缺省 `Some(50ms)` 保持既有行为；
    /// 不轮询非 Wayland 通道的应用返回 `None`，静置时主循环可一直阻塞到事件。
    fn idle_poll(&self) -> Option<std::time::Duration> {
        Some(crate::idle::IDLE_MAX)
    }

    /// 本帧布局后、绘制前同步依赖几何的视觉属性；不得重建或失效量测、执行 I/O。
    /// 参 ELEMENT_TREE §Ⅰ「当前帧布局后的视觉同步」。
    fn after_layout(&mut self, _tree: &mut Tree) {}

    /// 应用级快捷键（XAML `KeyboardAccelerator`）：**没有任何控件处理**的按键才会到这里
    /// （无焦点时的数字键、Ctrl+Q 等）。返回 true = 已消费。
    fn on_key(&mut self, _tree: &mut Tree, _key: Key, _modifiers: Modifiers) -> bool {
        false
    }

    /// 注册表动作被触发（tp-b3）：快捷键 / Alt 助记符命中后按 `ActionId` 分派。
    ///
    /// 与无障碍动作共用 `TreeHost::dispatch_action` 之后的派发路径 —— 应用只需在这里
    /// 实现一次命令，菜单、快捷键、读屏拿到的是同一份行为。
    fn on_command(&mut self, _tree: &mut Tree, _id: &ActionId) {}

    /// 初始主题（默认 Ether 深色）。之后外壳推送的系统主题由 `TreeHost` 直接交给树。
    fn theme(&self) -> MetroTheme {
        MetroTheme::ether_dark()
    }

    /// 窗口外观包（装饰 / 标题栏 / 材质）。默认按宿主优先级检测
    /// （`KANESUMI_APPEARANCE` > 桌面环境 > Win10）；应用可覆盖。
    ///
    /// 外壳据此派生 `SsdChromeMetrics` 与 CSD / SSD 决策。参 docs/APPEARANCE.md §三。
    fn appearance(&self) -> AppearancePack {
        kanesumi_platform::appearance::current()
    }

    /// 标成标题栏的元素（WinUI 2 `Window.SetTitleBar`，tb-1）：它的矩形就是拖动区。
    ///
    /// 只在客户端装饰 + [`AppConfig::with_extends_content_into_titlebar`] 时生效。
    /// 矩形内的**交互子元素**（返回键、搜索框）照常收输入、不算拖动区 —— WinUI 2 同：
    /// 交互控件盖住拖动；空白处由外壳发起 `xdg_toplevel.move`，双击切最大化。未声明时
    /// 外壳退回「顶部条整幅可拖」，否则窗口挪不动。
    fn title_bar(&self) -> Option<WidgetId> {
        None
    }

    /// 系统标题栏覆盖区回报（tb-1）：窗口尺寸 / 外观包 / 最大化状态变化时调用。
    ///
    /// `insets.extended == false` = 本次没有延伸（服务端装饰，或应用未声明意图），内容
    /// 照常从标题栏下方开始，应用把标题栏那行当普通行。延伸时 `insets.right` 是右侧三枚
    /// 按钮占去的宽，应用据此在自绘标题栏里留出空位。
    fn on_title_bar_insets(&mut self, _tree: &mut Tree, _insets: TitleBarInsets) {}

    /// 外壳要推系统主题时先问 App：返回值才是真正装进树的主题。
    ///
    /// 缺省 = 原样跟随系统。App 自己有「浅色 / 深色 / 跟随系统」选择时在这里裁决——
    /// 否则外壳会绕过 App 把树切到系统主题，而 App 自持的颜色仍按旧主题，
    /// 真机上成了一半浅一半深（2026-12-07 Gallery 真机实测；离屏只有一个主题来源，看不出）。
    fn resolve_theme(&mut self, system: MetroTheme) -> MetroTheme {
        system
    }

    /// 系统主题变更通知（树已自行重排重画；App 只在自持颜色时需要处理）。
    /// 收到的是 [`TreeApp::resolve_theme`] 裁决后的主题。
    fn on_theme(&mut self, _theme: MetroTheme) {}

    /// 系统背板参数变更；应用按需更新既有节点，不必重建整棵树。
    fn on_backdrop(&mut self, _backdrop: crate::system_theme::Backdrop) {}

    fn font_path(&self) -> Option<std::path::PathBuf> {
        None
    }

    /// 最近一次系统剪贴板文本。
    fn clipboard_text(&self) -> Option<String> {
        None
    }

    /// 系统剪贴板新文本。
    fn on_clipboard_text(&mut self, _text: String) {}

    /// 请求复制到系统剪贴板。
    fn take_clipboard_copy(&mut self) -> Option<String> {
        None
    }

    /// 最近一次主选区文本（Linux 中键粘贴）。
    fn primary_text(&self) -> Option<String> {
        None
    }

    /// 主选区新文本。
    fn on_primary_text(&mut self, _text: String) {}

    /// 请求写入主选区。
    fn take_primary_copy(&mut self) -> Option<String> {
        None
    }

    /// 请求写入的多格式剪贴板数据（图片等，tp-b1b）；与 `take_clipboard_copy` 同时返回时
    /// 本方法优先。读取经 `Platform::read_selection`，`SelectionData` 事件由
    /// `TreeApp::on_platform_event` 交付。
    fn take_clipboard_data(&mut self) -> Option<crate::clipboard::ClipboardData> {
        None
    }

    /// 请求写入主选区的多格式数据（tp-b1b）。
    fn take_primary_data(&mut self) -> Option<crate::clipboard::ClipboardData> {
        None
    }

    /// 另一个进程请求激活（tp-b5）。
    fn on_activate(
        &mut self,
        _platform_data: kanesumi_platform::app::lifecycle::PlatformData,
    ) {
    }

    /// 请求打开一组 URI（tp-b5）。
    fn on_open(
        &mut self,
        _uris: Vec<String>,
        _platform_data: kanesumi_platform::app::lifecycle::PlatformData,
    ) {
    }

    /// 应用是否正在等一个激活令牌（tp-b5b）。
    fn wants_activation_token(&mut self) -> bool {
        false
    }

    /// 令牌已生成（tp-b5b）。
    fn on_activation_token(&mut self, _token: String) {}

    /// 另一个进程调用 `ActivateAction`（tp-b5b）。
    fn on_activate_action(
        &mut self,
        _name: String,
        _params: Vec<kanesumi_platform::app::lifecycle::ActionParam>,
        _platform_data: kanesumi_platform::app::lifecycle::PlatformData,
    ) -> bool {
        false
    }

    /// 指针在内容区的语义形状（默认箭头）。
    fn cursor_kind(&self, _pos: Point) -> CursorKind {
        CursorKind::Default
    }

    /// 运行时窗口标题（`None` = 沿用 `AppConfig::title`）。
    fn window_title(&self) -> Option<String> {
        None
    }

    /// 窗口尺寸约束（`None` = 不改）。
    fn window_size_limits(&self) -> Option<WindowSizeLimits> {
        None
    }

    /// 请求的窗口状态（`None` = 不请求）。
    fn window_state_request(&self) -> Option<WindowStateRequest> {
        None
    }

    /// 单向最小化请求。
    fn take_minimize_request(&mut self) -> bool {
        false
    }

    /// 合成器回报的窗口状态。
    fn on_window_state(&mut self, _tree: &mut Tree, _state: WindowState) {}

    fn preferred_height(&self) -> Option<f32> {
        None
    }

    fn should_close(&self) -> bool {
        false
    }

    fn app_menu(&self) -> Option<MenuTree> {
        None
    }

    fn on_menu_command(&mut self, _tree: &mut Tree, _id: i32) {}

    fn set_appmenu_handle(&mut self, _handle: AppMenuHandle) {}

    /// 安装平台服务句柄（外壳推送，沿用 [`Self::set_appmenu_handle`] 模式）：App 存下后
    /// 经它发请求；结果与订阅事件经 [`Self::on_platform_event`] 回来，App 不自己 poll。
    fn set_platform(&mut self, _platform: kanesumi_platform::Platform) {}

    /// 平台服务事件（请求结果 / 订阅推送）：外壳每轮 poll 后按到达顺序交付。
    fn on_platform_event(&mut self, _tree: &mut Tree, _event: kanesumi_platform::PlatformEvent) {}

    /// 合成图层（G3-b）：外壳每帧取走图层命令。参 `crate::layers`。
    fn take_layer_commands(&mut self) -> Vec<crate::layers::LayerCommand> {
        Vec::new()
    }

    /// 声明元素树图层的壁纸材质；外壳负责把节点映射为 LayerId，参数改变时才下发。
    /// 返回 None 撤销材质；能力事件经 on_layer_event 回到同一节点与所在树。
    fn layer_backdrop(
        &self,
        _parent: crate::layers::LayerParent,
        _widget: WidgetId,
    ) -> Option<crate::layers::BackdropMaterial> {
        None
    }

    /// 合成器回报图层动画完成 / 打断（或不支持合成图层）。`tree` 为该图层所在的树
    /// （主表面或浮层），`widget` = 树图层的节点（`Tree::set_layer` 标记的那个）；App 自建图层为 None。
    fn on_layer_event(
        &mut self,
        _tree: &mut Tree,
        _widget: Option<WidgetId>,
        _event: crate::layers::LayerEvent,
    ) {
    }

    // ── 浮层表面（Launcher 全屏层、面板…）：每个浮层一棵独立的元素树 ─────────

    /// 浮层表面声明（启动时读一次，外壳据此建 layer 表面）。
    fn floating_layers(&self) -> Vec<FloatingLayer> {
        Vec::new()
    }

    /// 启动时为第 `index` 个浮层建树。
    fn build_floating(&mut self, _index: usize, _tree: &mut Tree) {}

    /// 浮层当前是否显示（隐藏时不渲染、不收输入）。
    fn floating_visible(&self, _index: usize) -> bool {
        true
    }

    /// 浮层请求高度（非全屏浮层；0 = 收起）。
    fn floating_height(&self, _index: usize) -> f32 {
        0.0
    }

    /// 浮层树上的控件动作。`main` 是主表面树（一个动作可以同时改两边，如 Launcher 里点应用后关层）。
    fn on_floating_action(
        &mut self,
        _index: usize,
        _tree: &mut Tree,
        _main: &mut Tree,
        _from: WidgetId,
        _action: Action,
    ) {
    }

    /// 浮层树的每帧 tick（与 `tick` 对应）。
    fn tick_floating(&mut self, _index: usize, _tree: &mut Tree, _dt: f64) {}

    /// 浮层对应的布局后视觉同步入口，约束与 `after_layout` 相同。
    fn after_layout_floating(&mut self, _index: usize, _tree: &mut Tree) {}

    // ── 输入预拦截（阶段机）。参 K4「应用模型统一」（archive/k-app-model.md）──────

    /// 树之前的输入总入口：返回 `true` = 事件不再投给树（App 已消费）。
    ///
    /// 供「阶段机」应用在前端拦事件（如锁屏第一层：任意键 / 点击 / 滚轮 → 进入第二层，
    /// 事件不再进树）。默认 `false` —— 事件照常投给树；未处理的按键再走 [`TreeApp::on_key`]。
    fn on_input(&mut self, _tree: &mut Tree, _event: &InputEvent) -> bool {
        false
    }

    // ── harness 右键路由（E4 菜单族入树，n1104-e4 步骤 3；参 CONTEXT_MENU_SPEC §Ⅵ）──
    //
    // 外壳在右键**释放**时来取内容（正典 §Ⅱ/§Ⅵ `WM_CONTEXTMENU`）；`Some` = 外壳开
    // 树弹层（[`TreeHost` 经 `App::open_context_popup`]），选中经 [`Self::on_context_command`]
    // 回来；`None`（默认）= 右键照常进树，应用自己处理 `ContextRequested`。
    // 与旧 [`App::context_menu`] / [`App::on_context_command`] 同形 —— 旧 App 迁 TreeApp
    // 时回调签名不变，只多出 `tree` 参数。

    /// 右键菜单内容（harness 路由接管用）。`(x, y)` = 右键释放点（表面本地逻辑坐标）。
    fn context_menu(&mut self, _tree: &mut Tree, _x: f32, _y: f32) -> Option<Vec<MenuItem>> {
        None
    }

    /// 右键菜单项点击回调。`path`：顶层 = `[i]`；级联 = `[parent, child]`。
    fn on_context_command(&mut self, _tree: &mut Tree, _path: &[usize]) {}

    // ── IME 引擎宿主（zwp_input_method_v2）。参 CEYBOARD_SPEC §Ⅴ ─────────────

    /// 是否作为 IME 引擎宿主。`true` 时外壳绑定 `input-method-v2` / 虚拟键盘，
    /// 并把按键经 [`TreeApp::ime_engine_key`] 投给本应用。
    ///
    /// 宿主应用的界面画在**候选窗 popup 表面**（[`TreeApp::ime_engine_popup_size`] 定尺寸，
    /// 内容 = 本应用的树整幅出帧）；主表面恒透明（`TreeHost` 不为它出帧）。
    fn ime_engine_host(&self) -> bool {
        false
    }

    /// 引擎按键（按下）。返回 `true` = 引擎消费（不重放给焦点应用）。
    fn ime_engine_key(&mut self, _tree: &mut Tree, _key: Key, _modifiers: Modifiers) -> bool {
        false
    }

    /// 引擎按键（松开）。默认空实现。
    fn ime_engine_key_release(&mut self, _tree: &mut Tree, _key: Key, _modifiers: Modifiers) -> bool {
        false
    }

    /// 当前组合态（preedit, 光标字节偏移）。空串 = 无组合态。
    fn ime_engine_preedit(&self) -> (String, Option<usize>) {
        (String::new(), None)
    }

    /// 取走待上屏文本（选词 / 空格 / 回车后引擎产出的 commit）。
    fn ime_engine_take_commit(&mut self) -> Option<String> {
        None
    }

    /// 取走待删除的周边字节数 `(before, after)`。
    fn ime_engine_take_delete(&mut self) -> (u32, u32) {
        (0, 0)
    }

    /// 候选窗 popup 表面逻辑尺寸（0×0 = 不显示）。
    fn ime_engine_popup_size(&self) -> (f32, f32) {
        (0.0, 0.0)
    }

    /// 下一次需要唤醒的时刻（秒，自现在起）—— 主循环据此安排事件循环超时。
    ///
    /// 与旧 [`App::next_wake_hint`] 同义，供「无控件定时器但要按墙钟推进状态」的应用
    /// （如 Ceyboard 的中英切换提示到点隐藏）。`TreeHost` 取它与树中最近定时器的较小者。
    fn next_wake_hint(&self) -> Option<f64> {
        None
    }

    // ── 锁屏（session_lock 外壳）。参 docs/LOCKSCREEN_DESIGN.md §Ⅳ ──────────

    /// 锁屏表面出帧前的输出分派：`primary=false` 的副输出只画背板，App 应隐藏
    /// 只属于主输出的界面节点（多输出各一个锁屏表面的分派逻辑保留）。
    fn lock_output(&mut self, _tree: &mut Tree, _size: Size, _primary: bool) {}

    /// 锁屏表面树帧后的装配钩子（图层宿主用）。
    ///
    /// `scene` = 本输出的树整幅帧；`full` / `damage` = 该帧的损伤语义。默认原样返回。
    /// 需要「主表面与图层内容分离装配」的锁屏应用（`ether-lock`：幕布 / 时钟 / 认证
    /// 内容走合成器图层，主表面只留背板）在此改写 `scene` 并填充自己的图层队列 ——
    /// 单一树帧表达不了「主表面 ≠ 树全幅」的装配，这是 K4 迁移保留 10-17 图层时序的
    /// 最小接口（参 tools/dispatch/tasks/n1028/README.md §三-1）。
    fn lock_compose(
        &mut self,
        _tree: &mut Tree,
        _size: Size,
        _primary: bool,
        _full: bool,
        _damage: Option<Rect>,
        _scene: &mut Scene,
    ) {
    }

    /// 锁屏外壳事件（锁确认 / 拒绝 / 输出增删）。
    fn on_lock_event(&mut self, _tree: &mut Tree, _event: crate::app::LockEvent) {}

    /// 应用请求解锁（认证成功）。**安全不变量：认证成功前恒 `false`**。
    fn lock_unlock_requested(&self) -> bool {
        false
    }

    /// 大写锁定状态变化（锁屏状态行提示用）。
    fn lock_caps_lock_changed(&mut self, _tree: &mut Tree, _caps: bool) {}
}

/// 一个浮层表面的树与输入状态。
struct FloatingTree {
    tree: Tree,
    pending_dt: f64,
    /// 真实经过时间的定时器累计（`advance_clock` 加、`update` 取；墙钟语义）。
    timer_dt: f64,
    pointer: Point,
    /// 上一次 `render_floating` 的帧损伤（`None` = 整幅）。
    damage: Option<Rect>,
    /// 最近一帧的分段耗时（未开分段计时 → 全 0）。外壳出帧后取走填 `FrameTiming`。
    phases: kanesumi_element::FramePhases,
}

/// 外壳侧分段边界（`HostClock::mark` 的段）。与元素树内的 `Stage` 分开：这里量的是
/// `render_into` 里 `Tree::frame_with_layout` **之外**的那些段。K1 实测树内六段只占
/// 0.22 ms 而整段 68 ms，差额要么是树内未拆的尾段、要么就在这几段之间 —— 本表负责
/// 把后半边钉死或排除。参 docs/ELEMENT_TREE.md §Ⅴ-bis。
#[derive(Clone, Copy)]
enum HostStage {
    /// 出帧前准备（取走本帧 `dt`）。
    Prep,
    /// 弹层动画帧节拍记账。
    PopupMotion,
    /// 外层出帧调用全程（`frame_main` / `frame_with_layout`）。
    Frame,
    /// 内容就绪汇报。
    Commit,
    /// 无障碍快照发布（仅 `a11y` feature；未编译进时这条边界不存在，`host_a11y_ms` 恒 0）。
    #[cfg(feature = "a11y")]
    A11y,
    /// 弹层分离记账。
    PopupBook,
    /// 损伤合并与 Scene 交付。
    Deliver,
}

/// 外壳侧取时器。只在分段开关打开时实例化（`phases_on.then(HostClock::start)`）；
/// 关闭时没有实例，热路径一次 `Instant::now()` 都不取 —— 与元素树 `PhaseClock` 同形。
struct HostClock {
    last: std::time::Instant,
    phases: kanesumi_element::FramePhases,
}

impl HostClock {
    fn start() -> Self {
        Self {
            last: std::time::Instant::now(),
            phases: kanesumi_element::FramePhases::default(),
        }
    }

    /// 结算自上次 `mark` 以来的墙钟到 `stage`，并重开表。
    fn mark(&mut self, stage: HostStage) {
        let now = std::time::Instant::now();
        let ms = now.duration_since(self.last).as_secs_f32() * 1000.0;
        self.last = now;
        let p = &mut self.phases;
        let slot = match stage {
            HostStage::Prep => &mut p.host_prep_ms,
            HostStage::PopupMotion => &mut p.host_popup_motion_ms,
            HostStage::Frame => &mut p.host_frame_ms,
            HostStage::Commit => &mut p.host_commit_ms,
            #[cfg(feature = "a11y")]
            HostStage::A11y => &mut p.host_a11y_ms,
            HostStage::PopupBook => &mut p.host_popup_book_ms,
            HostStage::Deliver => &mut p.host_deliver_ms,
        };
        *slot += ms;
    }
}

/// 把外壳侧各段并进一帧的分段表（树内六段原样保留）。
fn merge_host_phases(
    dst: &mut kanesumi_element::FramePhases,
    src: &kanesumi_element::FramePhases,
) {
    dst.host_prep_ms = src.host_prep_ms;
    dst.host_popup_motion_ms = src.host_popup_motion_ms;
    dst.host_frame_ms = src.host_frame_ms;
    dst.host_commit_ms = src.host_commit_ms;
    dst.host_a11y_ms = src.host_a11y_ms;
    dst.host_popup_book_ms = src.host_popup_book_ms;
    dst.host_deliver_ms = src.host_deliver_ms;
}

/// 外壳输入 → 树方法（主表面 / 浮层共用）。返回没有控件处理的按键（交给 App 加速键）。
fn feed(t: &mut Tree, pointer: &mut Point, event: InputEvent) -> Option<(Key, Modifiers)> {
    match event {
        InputEvent::PointerMoved { x, y } => {
            *pointer = Point::new(x, y);
            t.pointer_move(*pointer);
        }
        InputEvent::PointerPressed { x, y, button, modifiers } => {
            *pointer = Point::new(x, y);
            t.pointer_down(*pointer, button, modifiers);
        }
        InputEvent::PointerReleased { x, y, button, modifiers } => {
            *pointer = Point::new(x, y);
            t.pointer_up(*pointer, button, modifiers);
        }
        InputEvent::DoubleClick { x, y, button, .. } => {
            t.pointer_double(Point::new(x, y), button);
        }
        InputEvent::Scroll { x, y, modifiers } => {
            t.scroll(*pointer, x, y, modifiers);
        }
        InputEvent::ScrollInput(input) => {
            t.scroll_ex(*pointer, input);
        }
        InputEvent::KeyPressed { key, modifiers, repeat } => {
            // 树内先查动作注册表（tp-b3）：命中即消费；未命中走原来的焦点 / 树序路径。
            if !t.key_down_ex(key, modifiers, repeat) {
                return Some((key, modifiers));
            }
        }
        InputEvent::PointerLeft => t.pointer_leave(),
        InputEvent::TouchDown { id, x, y } => t.touch_down(id, Point::new(x, y)),
        InputEvent::TouchMove { id, x, y } => t.touch_move(id, Point::new(x, y)),
        InputEvent::TouchUp { id, x, y } => t.touch_up(id, Point::new(x, y)),
        InputEvent::TouchCancel { id } => t.touch_cancel(id),
        InputEvent::Preedit { text, cursor_byte } => {
            t.preedit(text, cursor_byte);
        }
        InputEvent::Commit { text } => {
            t.commit(text);
        }
        InputEvent::DeleteSurrounding { before_bytes, after_bytes } => {
            t.delete_surrounding(before_bytes, after_bytes);
        }
    }
    None
}

/// 统一动作派发的来源（tp-b3）。
///
/// 应用内注册表命中的快捷键 / Alt 助记符，与读屏送来的 `ActionRequest`，都从
/// [`TreeHost::dispatch_action`] 进；两条来源最后都落到 `drain_actions` 的同一次派发，
/// 避免「菜单能点、快捷键走另一套」的分叉。
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum HostAction {
    /// 注册表动作（快捷键 / Alt 助记符命中）。
    Registry(ActionId),
    /// 读屏 `ActionRequest`（tp-g1；`a11y` feature）。
    #[cfg(feature = "a11y")]
    A11y(kanesumi_a11y::A11yActionRequest),
}

/// 把 `TreeApp` 接成外壳可运行的 `App`。
#[non_exhaustive]
pub struct TreeHost<A: TreeApp> {
    app: A,
    tree: Tree,
    /// 外壳 `update(dt)` 给的时间步，下一次 `render_into` 交给 `Tree::frame`。
    pending_dt: f64,
    /// 真实经过时间的定时器累计（`advance_clock` 加、`update` 取）。
    /// 定时器是墙钟语义（「多久之后」），挂起恢复后的长间隔按真实时长扣；
    /// 与动画的 `pending_dt` 分开记，方便 `update` 里只取走定时器份额。
    timer_dt: f64,
    /// 触摸手势计时（`advance_clock` 加、`update` 取）。与 `timer_dt` 分开：
    /// 首个触点落下时清零，避免把按下之前的空闲时长算进长按。
    gesture_dt: f64,
    /// 上一帧的损伤（外壳在 render 之后经 `damage_hint` 取走）。
    damage: Option<Rect>,
    /// 上一帧是否整幅（元素树 `full=true`）。`damage == None` 同时表示「整幅」与「尚未出帧」，
    /// 桥接层（如锁屏外壳）要把树损伤转给旧 `App::damage_hint` 时必须能区分这两者。
    damage_full: bool,
    /// 最近指针位置（滚轮事件不带坐标，命中要用）。
    pointer: Point,
    /// 最近一次上报给 App 的窗口宽度档（`None` = 尚未出过帧）。参 dv-1。
    width_class: Option<WidthClass>,
    /// 最近一次系统剪贴板文本（宿主缓存；控件经 `EventCtx::clipboard_text` 读）。
    clipboard_text: Option<String>,
    /// 控件发出的待写入剪贴板文本；外壳 `take_clipboard_copy` 取走。
    pending_clipboard: Option<String>,
    /// 最近一次主选区文本（Linux 中键粘贴；控件经 `EventCtx::primary_text` 读）。
    primary_text: Option<String>,
    /// 控件发出的待写入主选区文本；外壳 `take_primary_copy` 取走。
    pending_primary: Option<String>,
    /// 弹层分离模式下需重画的弹层（key = `WidgetId::to_u64`）。
    popup_dirty: std::collections::HashSet<u64>,
    /// 各弹层上一帧的 Scene —— 逐条比对得出本帧真正变了的区域（参 `scene_damage`）。
    popup_scene: std::collections::HashMap<u64, Scene>,
    /// 各弹层表面本帧的损伤（key 在场 = 已算出；值 `None` = 整幅，`Some` = 局部）。
    /// `render_popup` 写入，外壳随后经 `popup_damage` 取走。
    popup_damage: std::collections::HashMap<u64, Option<Rect>>,
    /// 浮层表面的树（与 `TreeApp::floating_layers` 一一对应）。
    floating: Vec<FloatingTree>,
    /// harness 右键路由的树弹层（`App::open_context_popup` 开出的菜单弹层）。
    /// `Some` = 选中动作在 [`Self::drain_actions`] 里拦给 [`TreeApp::on_context_command`]；
    /// 弹层被移除（任何原因）后清空。旧路径（`App::context_menu` 未实现树弹层）不涉及。
    context_popup: Option<WidgetId>,
    /// 元素树图层（G3-c）↔ 外壳图层 id。key = (表面序号：0 主表面 / i+1 第 i 浮层, 节点)。
    layer_ids: std::collections::HashMap<(usize, WidgetId), crate::layers::LayerId>,
    layer_rev: std::collections::HashMap<crate::layers::LayerId, (usize, WidgetId)>,
    layer_backdrops: std::collections::HashMap<crate::layers::LayerId, crate::layers::BackdropMaterial>,
    next_layer: u32,
    /// dk3-perf：最近一次 `update` 里主树 tick 的墙钟（毫秒）。
    last_tick_ms: f32,
    /// dk3-perf：最近一次 `update` 里各浮层 tick 的墙钟（毫秒，与 `floating` 同序）。
    last_floating_tick_ms: Vec<f32>,
    /// 一帧分段计时的开关（外壳按 `KANESUMI_FRAME_PHASES=1` 打开）。关闭时不取时。
    phases_on: bool,
    /// 主表面最近一帧的分段耗时（`phases_on` 为假时不写）。
    main_phases: kanesumi_element::FramePhases,
    /// 最近一帧主表面的命令摘要（诊断用：panic 日志的 `last_cmds`）。
    ///
    /// 只存条数与首/末命令的矩形：存整条命令要 clone 文本（每帧一次分配），而这条信息
    /// 只在真出事时才有用。矩形用 `[f32; 4]` 存，格式化留到 [`App::panic_context`]。
    last_cmd_count: usize,
    last_cmd_first: Option<[f32; 4]>,
    last_cmd_last: Option<[f32; 4]>,
    /// 无障碍快照槽（feature `a11y`）。`Some` = 每帧把元素树快照发布进去。
    ///
    /// 为什么不直接持有 `AtspiBridge`：发布（快照 → `TreeUpdate`）是跨平台且可单测的一步，
    /// 而 AT-SPI 适配器只在 Linux 上有意义。拆成「槽」+「适配器」后，发布路径在任意平台
    /// 都有测试，适配器那边只剩「把槽里的树转出去」。
    #[cfg(feature = "a11y")]
    a11y_slot: Option<kanesumi_a11y::SnapshotSlot>,
    /// 读屏动作队列（feature `a11y`，tp-g1）。适配器在 D-Bus 线程入队，本宿主每帧取走。
    ///
    /// `None` = 没装无障碍；装了但平台没有适配器（非 Linux）时也留一个空队列，便于
    /// 测试与将来的 UIA 后端用同一入口投递。
    #[cfg(feature = "a11y")]
    a11y_actions: Option<kanesumi_a11y::ActionQueue>,
    /// 内容坐标 → 主表面坐标的偏移（CSD 外框内缩的原点）。
    ///
    /// 元素树按内容尺寸排版，无障碍快照里的 bounds 也因此是内容坐标；读屏要的是窗口里的
    /// 实际位置，故发布时补这个偏移（tp-a2d §设计 3）。服务端装饰 / 浮层表面恒为 (0,0)。
    #[cfg(feature = "a11y")]
    content_origin: Point,
    /// AT-SPI 适配器（feature `a11y` 且 Linux）。`None` = 没接读屏。
    ///
    /// 为什么不在 `new()` 里默认装：装上它就把一条 D-Bus 线程与一套 AT-SPI 对象树拉进
    /// 进程，不接读屏的客户端不该为此付代价（同 KANESUMI_NO_SCROLLER 的思路）。
    #[cfg(all(feature = "a11y", target_os = "linux"))]
    a11y_bridge: Option<kanesumi_a11y::atspi::AtspiBridge>,
    /// 平台服务句柄（外壳经 [`Self::set_platform`] 安装）。`None` = 未接平台服务，
    /// 一切照旧；接了则每轮 `update` 开头 poll 事件交给 `TreeApp::on_platform_event`。
    platform: Option<kanesumi_platform::Platform>,
    /// 外壳汇总的能力里「是否在 Ether 上」：决定读不读 `theme.toml`。
    caps_ether: bool,
    /// 最近一次**全量**读到的门户外观值（`None` = 还没读到过）。
    /// 只有 `AppearanceChanged` 会覆盖它；`AppearanceInvalidated` 只触发重读。
    portal_appearance: kanesumi_platform::settings::AppearanceValues,
}

/// 树图层的外壳 id 从高位段分配，避免与 App 自建图层（`TreeApp::take_layer_commands`）冲突。
const TREE_LAYER_BASE: u32 = 0x8000_0000;

impl<A: TreeApp> TreeHost<A> {
    pub fn new(mut app: A) -> Self {
        // 合成滚动总开关：KANESUMI_NO_SCROLLER=1 强制全部滚动容器走应用线程自绘
        //（回退验收 / 手感对照用；参 fp4b 任务书）。锁屏外壳等非树宿主不读——它们没有树。
        if std::env::var("KANESUMI_NO_SCROLLER").is_ok_and(|v| v == "1") {
            kanesumi_element::set_composed_scroll_enabled(false);
        }
        let mut tree = Tree::new(app.theme());
        if let Some(text) = app.clipboard_text() {
            tree.set_clipboard_text(text);
        }
        app.build(&mut tree);
        let floating = (0..app.floating_layers().len())
            .map(|i| {
                let mut t = Tree::new(app.theme());
                app.build_floating(i, &mut t);
                // 浮层光栅器按 `choose_renderer` 选 GPU / CPU（一张画布缺省开 → GPU；
                // `KANESUMI_ONE_CANVAS=0` / GPU 不可用才 CPU），两条路径都按 `floating_damage`
                // 只重画损伤区。参 renderer_policy、CANVAS_PLAN §Ⅳ C2。
                t.set_damage_cull(true);
                FloatingTree { tree: t, pending_dt: 0.0, timer_dt: 0.0, pointer: Point::new(0.0, 0.0), damage: None, phases: Default::default() }
            })
            .collect();
        Self {
            app,
            tree,
            pending_dt: 0.0,
            timer_dt: 0.0,
            gesture_dt: 0.0,
            damage: None,
            damage_full: true,
            pointer: Point::new(0.0, 0.0),
            width_class: None,
            clipboard_text: None,
            pending_clipboard: None,
            primary_text: None,
            pending_primary: None,
            popup_dirty: std::collections::HashSet::new(),
            popup_scene: std::collections::HashMap::new(),
            popup_damage: std::collections::HashMap::new(),
            floating,
            context_popup: None,
            layer_ids: std::collections::HashMap::new(),
            layer_rev: std::collections::HashMap::new(),
            layer_backdrops: std::collections::HashMap::new(),
            next_layer: TREE_LAYER_BASE,
            last_tick_ms: 0.0,
            last_floating_tick_ms: Vec::new(),
            phases_on: false,
            main_phases: Default::default(),
            last_cmd_count: 0,
            last_cmd_first: None,
            last_cmd_last: None,
            #[cfg(feature = "a11y")]
            a11y_slot: None,
            #[cfg(feature = "a11y")]
            a11y_actions: None,
            #[cfg(feature = "a11y")]
            content_origin: Point::new(0.0, 0.0),
            #[cfg(all(feature = "a11y", target_os = "linux"))]
            a11y_bridge: None,
            platform: None,
            caps_ether: false,
            portal_appearance: kanesumi_platform::settings::AppearanceValues::NONE,
        }
    }

    /// 安装平台服务句柄：外壳在 UI 线程建好 `Platform`（waker 传 `wake::request`）后调用。
    /// TreeHost 留一份每轮 poll；另一份经 `TreeApp::set_platform` 交给 App 发请求。
    /// 形态沿用 `set_appmenu_handle` 的推送模式（App 存下后自行封装取句柄的助手）。
    pub fn set_platform(&mut self, platform: kanesumi_platform::Platform) {
        self.app.set_platform(platform.clone());
        self.platform = Some(platform);
    }

    /// 建平台服务并接上（tp-a4 的宿主装载点）：浏览器 / 桌面应用在 `TreeHost::new` 之后
    /// 调一次即可跟进系统外观与后续平台服务。
    ///
    /// **为什么是显式调用而不是 `new` 里自动建**：平台服务会连会话总线、起后台线程；
    /// 测试与无头快照一次进程里会造几十个 `TreeHost`，自动建会把单测变成「隐式连总线」。
    /// 所以只在真外壳的启动路径上调（`ETHER_ROLE` 分派处 / 第三方应用 `main`）。
    pub fn enable_platform(&mut self) {
        let platform = kanesumi_platform::Platform::new(std::sync::Arc::new(crate::wake::request));
        // 先读一次（结果经 `AppearanceChanged` 回来），再订阅后续变化。
        platform.read_appearance();
        platform.watch_appearance();
        self.set_platform(platform);
    }

    /// 应用一次**全量**外观读值：重算主题、推给树与 App，并同步「减少动效」开关。
    ///
    /// 幂等：值没变时 `set_theme` 内部判等直接返回，不产生多余重绘。
    pub fn apply_appearance(&mut self, values: kanesumi_platform::settings::AppearanceValues) {
        self.portal_appearance = values;
        let resolved = crate::system_theme::appearance_with(Some(values), self.caps_ether);
        kanesumi_anim::motion::set_reduced_motion(resolved.reduced_motion.value.unwrap_or(false));
        let theme = crate::system_theme::pinned()
            .unwrap_or_else(|| crate::system_theme::theme_from(&resolved));
        self.set_theme(theme);
    }

    /// 取走各棵树的图层操作，翻译成外壳图层命令（G3-c）。参 kanesumi-element layer.rs。
    fn drain_tree_layers(&mut self, out: &mut Vec<crate::layers::LayerCommand>) {
        use crate::layers::{LayerAnim, LayerClipAnim, LayerCommand, LayerInsets, LayerParent};
        use kanesumi_element::LayerOp;
        let mut batches = vec![(0usize, self.tree.take_layer_ops())];
        for (i, f) in self.floating.iter_mut().enumerate() {
            batches.push((i + 1, f.tree.take_layer_ops()));
        }
        for (surf, ops) in batches {
            let parent = if surf == 0 { LayerParent::Main } else { LayerParent::Floating(surf - 1) };
            for op in ops {
                match op {
                    LayerOp::Create { id, rect } => {
                        let lid = crate::layers::LayerId::new(self.next_layer);
                        self.next_layer = self.next_layer.wrapping_add(1).max(TREE_LAYER_BASE);
                        self.layer_ids.insert((surf, id), lid);
                        self.layer_rev.insert(lid, (surf, id));
                        out.push(LayerCommand::Create { id: lid, parent, rect });
                    }
                    LayerOp::ScrollerCreate { id, rect } => {
                        let lid = crate::layers::LayerId::new(self.next_layer);
                        self.next_layer = self.next_layer.wrapping_add(1).max(TREE_LAYER_BASE);
                        self.layer_ids.insert((surf, id), lid);
                        self.layer_rev.insert(lid, (surf, id));
                        out.push(LayerCommand::CreateScroller {
                            id: lid,
                            parent,
                            viewport: rect,
                            // 首帧几何随建层一起发；树侧随后每帧按需发 SetScrollerGeometry。
                            extent: (rect.size.width, rect.size.height),
                            background: 0,
                        });
                    }
                    LayerOp::Remove { id } => {
                        if let Some(lid) = self.layer_ids.remove(&(surf, id)) {
                            self.layer_rev.remove(&lid);
                            self.layer_backdrops.remove(&lid);
                            out.push(LayerCommand::Destroy { id: lid });
                        }
                    }
                    other => {
                        let wid = match &other {
                            LayerOp::Content { id, .. }
                            | LayerOp::Rect { id, .. }
                            | LayerOp::Offset { id, .. }
                            | LayerOp::Opacity { id, .. }
                            | LayerOp::Animate { id, .. }
                            | LayerOp::Clip { id, .. }
                            | LayerOp::AnimateClip { id, .. }
                            | LayerOp::ScrollerGeometry { id, .. }
                            | LayerOp::ScrollerRealize { id, .. }
                            | LayerOp::ScrollerScroll { id, .. } => *id,
                            LayerOp::Create { .. }
                            | LayerOp::Remove { .. }
                            | LayerOp::ScrollerCreate { .. } => unreachable!(),
                            // 未知操作没有元素 Id，跳过（行为不变；新操作必须在上面补分支）。
                            _ => continue,
                        };
                        let Some(&lid) = self.layer_ids.get(&(surf, wid)) else { continue };
                        out.push(match other {
                            LayerOp::Content { scene, .. } => LayerCommand::SetContent { id: lid, scene },
                            LayerOp::Rect { rect, .. } => LayerCommand::SetRect { id: lid, rect },
                            LayerOp::Offset { x, y, .. } => LayerCommand::SetOffset { id: lid, x, y },
                            LayerOp::Opacity { opacity, .. } => LayerCommand::SetOpacity { id: lid, opacity },
                            LayerOp::Animate { spec, .. } => LayerCommand::Animate {
                                id: lid,
                                anim: LayerAnim {
                                    serial: spec.serial,
                                    duration_ms: spec.duration_ms,
                                    delay_ms: spec.delay_ms,
                                    curve: spec.curve,
                                    to_x: spec.to_x,
                                    to_y: spec.to_y,
                                    to_opacity: spec.to_opacity,
                                },
                            },
                            LayerOp::Clip { insets: i, .. } => LayerCommand::SetClip {
                                id: lid,
                                insets: LayerInsets { top: i.top, right: i.right, bottom: i.bottom, left: i.left },
                            },
                            LayerOp::AnimateClip { spec, .. } => LayerCommand::AnimateClip {
                                id: lid,
                                anim: LayerClipAnim {
                                    serial: spec.serial,
                                    duration_ms: spec.duration_ms,
                                    delay_ms: spec.delay_ms,
                                    curve: spec.curve,
                                    to: LayerInsets {
                                        top: spec.to.top,
                                        right: spec.to.right,
                                        bottom: spec.to.bottom,
                                        left: spec.to.left,
                                    },
                                },
                            },
                            // ── 合成滚动（fp4b）──
                            LayerOp::ScrollerGeometry { viewport, extent, background, .. } => {
                                LayerCommand::SetScrollerGeometry {
                                    id: lid,
                                    viewport,
                                    extent: (extent.width, extent.height),
                                    background,
                                }
                            }
                            LayerOp::ScrollerRealize { realized, scene, .. } => {
                                LayerCommand::RealizeScroller { id: lid, realized, scene }
                            }
                            LayerOp::ScrollerScroll { serial, request, .. } => match request {
                                kanesumi_element::layer::ScrollerRequest::ScrollBy { delta } => {
                                    LayerCommand::ScrollerScrollBy { id: lid, serial, dy: delta }
                                }
                                kanesumi_element::layer::ScrollerRequest::ScrollTo { target, animate } => {
                                    LayerCommand::ScrollerScrollTo {
                                        id: lid,
                                        serial,
                                        y: target,
                                        animate,
                                    }
                                }
                                // 未知滚动请求忽略（行为不变）。
                                _ => continue,
                            },
                            LayerOp::Create { .. }
                            | LayerOp::Remove { .. }
                            | LayerOp::ScrollerCreate { .. } => unreachable!(),
                            // 未知操作跳过（行为不变；新操作必须在上面的映射里补分支）。
                            _ => continue,
                        });
                    }
                }
            }
        }
    }

    fn sync_layer_backdrops(&mut self, out: &mut Vec<crate::layers::LayerCommand>) {
        use crate::layers::{BackdropTarget, LayerCommand, LayerParent};
        for (&(surf, widget), &id) in &self.layer_ids {
            let parent = if surf == 0 { LayerParent::Main } else { LayerParent::Floating(surf - 1) };
            let material = self.app.layer_backdrop(parent, widget);
            if self.layer_backdrops.get(&id).copied() == material {
                continue;
            }
            if let Some(m) = material {
                self.layer_backdrops.insert(id, m);
            } else {
                self.layer_backdrops.remove(&id);
            }
            out.push(LayerCommand::SetBackdrop { target: BackdropTarget::Layer(id), material });
        }
    }

    fn report_backdrop_ready(&mut self, event: &crate::layers::LayerEvent) {
        use crate::layers::{BackdropTarget, LayerEvent};
        let LayerEvent::BackdropAvailability { target: BackdropTarget::Layer(id), available: true } = event else { return };
        if !self.layer_backdrops.contains_key(id) { return; }
        let Some(&(surface, widget)) = self.layer_rev.get(id) else { return };
        let tree = if surface == 0 {
            &mut self.tree
        } else if let Some(f) = self.floating.get_mut(surface - 1) {
            &mut f.tree
        } else {
            return;
        };
        // 材质就是该层的可见内容；空客户端 Scene 也必须解挂内容门控动画。
        tree.report_compositor_content_committed(widget);
    }

    /// 第 `index` 个浮层的树（测试 / 外部驱动用）。
    pub fn floating_tree(&self, index: usize) -> Option<&Tree> {
        self.floating.get(index).map(|f| &f.tree)
    }

    /// 弹层 key → 元素 id（只认当前打开的弹层）。
    fn popup_id(&self, key: u64) -> Option<WidgetId> {
        self.tree.popups().find(|id| id.to_u64() == key)
    }

    /// 弹层表面局部坐标 → 树坐标（平移弹层绘制范围原点）。
    fn popup_to_tree(&self, key: u64, event: InputEvent) -> Option<InputEvent> {
        let id = self.popup_id(key)?;
        let o = self.tree.popup_extent(id)?.origin;
        Some(match event {
            InputEvent::PointerMoved { x, y } => InputEvent::PointerMoved { x: x + o.x, y: y + o.y },
            InputEvent::PointerPressed { x, y, button, modifiers } => {
                InputEvent::PointerPressed { x: x + o.x, y: y + o.y, button, modifiers }
            }
            InputEvent::PointerReleased { x, y, button, modifiers } => {
                InputEvent::PointerReleased { x: x + o.x, y: y + o.y, button, modifiers }
            }
            InputEvent::DoubleClick { x, y, button, modifiers } => {
                InputEvent::DoubleClick { x: x + o.x, y: y + o.y, button, modifiers }
            }
            other => other,
        })
    }

    pub fn app(&self) -> &A {
        &self.app
    }

    pub fn tree(&self) -> &Tree {
        &self.tree
    }

    /// 同时借出 App 与树（测试 / 外部驱动用）。
    pub fn parts_mut(&mut self) -> (&mut A, &mut Tree) {
        (&mut self.app, &mut self.tree)
    }

    /// 把本批控件动作交给 App。动作处理中 App 可能再改树、再产生动作 —— 排到空为止
    /// （上限防止两个控件互相触发的死循环）。
    fn drain_actions(&mut self) {
        for _ in 0..16 {
            let mut any = false;
            // 注册表命令先于控件动作：命令处理里可能再改树 / 再产生动作，排到空为止。
            for id in self.tree.take_commands() {
                any = true;
                self.app.on_command(&mut self.tree, &id);
            }
            let actions = self.tree.take_actions();
            any |= !actions.is_empty();
            // harness 右键菜单的树弹层已不在树上（任何原因关闭）→ 清跟踪 id，
            // 防止 WidgetId 复用后被误认为还是那份菜单。
            if self.context_popup.is_some_and(|p| !self.tree.contains(p)) {
                self.context_popup = None;
            }
            for (from, action) in actions {
                let mut slot = Some(action);
                if self.take_clipboard_command(&mut slot) {
                    continue;
                }
                if self.take_context_command(from, &mut slot) {
                    continue;
                }
                let action = slot.expect("未拦截时动作必须在场");
                self.app.on_action(&mut self.tree, from, action);
            }
            for i in 0..self.floating.len() {
                let actions = self.floating[i].tree.take_actions();
                any |= !actions.is_empty();
                for (from, action) in actions {
                    let mut slot = Some(action);
                    if Self::take_clipboard_action_into(
                        &mut self.pending_clipboard,
                        &mut self.pending_primary,
                        &mut slot,
                    ) {
                        continue;
                    }
                    let action = slot.expect("未拦截时动作必须在场");
                    self.app
                        .on_floating_action(i, &mut self.floating[i].tree, &mut self.tree, from, action);
                }
            }
            if !any {
                return;
            }
        }
        log::error!("TreeHost: 动作链 16 轮仍未收敛，疑似控件间循环触发");
    }

    /// 控件剪贴板动作：写入交给外壳（`take_clipboard_copy` / `take_primary_copy` 取走），
    /// 不再投给 App。
    fn take_clipboard_command(&mut self, action: &mut Option<Action>) -> bool {
        Self::take_clipboard_action_into(
            &mut self.pending_clipboard,
            &mut self.pending_primary,
            action,
        )
    }

    fn take_clipboard_action_into(
        pending: &mut Option<String>,
        pending_primary: &mut Option<String>,
        action: &mut Option<Action>,
    ) -> bool {
        let Some(slot) = action.as_ref() else { return false };
        if let Some(write) = slot.downcast_ref::<kanesumi_element::ClipboardWrite>() {
            *pending = Some(write.0.clone());
            *action = None;
            return true;
        }
        if let Some(write) = slot.downcast_ref::<kanesumi_element::PrimarySelectionWrite>() {
            *pending_primary = Some(write.0.clone());
            *action = None;
            return true;
        }
        // 旧的只读文字控件自己的复制动作（避免每个 App 都手写一遍落剪贴板）。
        if let Some(copy) = slot.downcast_ref::<kanesumi_controls::CopyRequested>() {
            *pending = Some(copy.0.clone());
            *action = None;
            return true;
        }
        false
    }

    /// harness 右键路由的选中动作：本弹层的 `MenuInvoked` → [`TreeApp::on_context_command`]。
    /// 返回 `true` = 已拦截（不再投给 [`TreeApp::on_action`]）。
    fn take_context_command(&mut self, from: WidgetId, action: &mut Option<Action>) -> bool {
        if self.context_popup != Some(from) {
            return false;
        }
        self.context_popup = None;
        // 先验类型再取走：非 MenuInvoked 的动作原样留给通用分派（slot 保持在场）。
        if !action.as_ref().is_some_and(|a| a.is::<kanesumi_controls::MenuInvoked>()) {
            return false;
        }
        let Some(action) = action.take() else {
            return false;
        };
        let Ok(invoked) = action.downcast::<kanesumi_controls::MenuInvoked>() else {
            return false;
        };
        let path = match invoked.path.parent {
            None => vec![invoked.path.index],
            Some(p) => vec![p, invoked.path.index],
        };
        self.app.on_context_command(&mut self.tree, &path);
        true
    }

    /// 上一帧树帧是否整幅（`full=true`）。桥接层把树损伤转给旧 `App::damage_hint`
    /// 时，`damage == None` 的两种含义（整幅 / 尚未出帧）必须分开，否则会把整幅当局部。
    pub fn last_frame_full(&self) -> bool {
        self.damage_full
    }

    fn frame_main(&mut self, engine: &TextEngine, size: Size, dt: f64) -> kanesumi_element::FrameOutput {
        let app = &mut self.app;
        self.tree.frame_with_layout(engine, size, dt, |tree| app.after_layout(tree))
    }

    /// 同 [`Self::frame_main`]，但场景写进调用方缓冲（主表面路径用，稳态帧零分配）。
    fn frame_main_into(
        &mut self,
        engine: &TextEngine,
        size: Size,
        dt: f64,
        out: &mut Scene,
    ) -> kanesumi_element::FrameOutput {
        let app = &mut self.app;
        self.tree
            .frame_with_layout_into(engine, size, dt, |tree| app.after_layout(tree), out)
    }

    /// 开 / 关分段计时：主树与各浮层树同步（浮层的 `scene_ms` 与主表面同口径）。
    ///
    /// 关闭时 `Tree` 内部不建取时器，因此热路径不多一次 `Instant::now()`
    /// （参 docs/ELEMENT_TREE.md §Ⅴ-bis）。
    fn set_phase_timing(&mut self, on: bool) {
        self.phases_on = on;
        self.tree.set_phase_timing(on);
        for f in &mut self.floating {
            f.tree.set_phase_timing(on);
        }
    }

    /// 装上无障碍（feature `a11y`）。外壳启动时调一次；此后每帧自动把元素树快照发布出去，
    /// Linux 上同时转交给 AT-SPI（读屏没在跑时这一步只是一次内存覆盖）。
    ///
    /// 为什么由外壳显式打开而不是 `new()` 默认装：接上 AT-SPI 会把一条 D-Bus 线程与一套
    /// AT-SPI 对象树拉进进程，不接读屏的客户端不该为此付代价。
    #[cfg(feature = "a11y")]
    pub fn enable_a11y(&mut self) {
        if self.a11y_slot.is_none() {
            self.a11y_slot = Some(kanesumi_a11y::SnapshotSlot::new());
        }
        #[cfg(target_os = "linux")]
        if self.a11y_bridge.is_none() {
            let slot = self.a11y_slot.clone().expect("刚建好");
            let bridge = kanesumi_a11y::atspi::AtspiBridge::with_slot(slot);
            self.a11y_actions = Some(bridge.actions());
            self.a11y_bridge = Some(bridge);
        }
        // 非 Linux 没有 AT-SPI 适配器：仍留一个队列，动作入口与测试路径保持一致。
        #[cfg(not(target_os = "linux"))]
        if self.a11y_actions.is_none() {
            self.a11y_actions = Some(kanesumi_a11y::ActionQueue::new());
        }
    }

    /// 发布已经完成的表面树；多输出锁屏由调用方选择主输出。参 A11Y_SURFACES.md。
    #[cfg(feature = "a11y")]
    fn publish_a11y(&mut self, visible: bool) {
        if let Some(slot) = self.a11y_slot.as_ref() {
            let mut update =
                kanesumi_a11y::update_for_tree_offset(&self.tree, self.content_origin);
            if !visible {
                // 整个候选表面已隐藏，只撤下 AT 视图；不改应用保留树与输入状态。
                let root = self.tree.root().to_u64();
                update.nodes.retain(|(id, _)| id.0 == root);
                for (_, node) in &mut update.nodes {
                    node.set_children(Vec::new());
                }
                update.focus = kanesumi_a11y::A11yNodeId(root);
            }
            slot.publish(update);
        }
        #[cfg(all(feature = "a11y", target_os = "linux"))]
        if let Some(bridge) = self.a11y_bridge.as_mut() {
            bridge.flush();
        }
    }

    /// 无障碍是否已装上。
    #[cfg(feature = "a11y")]
    pub fn a11y_enabled(&self) -> bool {
        self.a11y_slot.is_some()
    }

    /// 最近一帧发布出去的无障碍树（诊断 / 测试用；未装或还没出帧 → `None`）。
    #[cfg(feature = "a11y")]
    pub fn a11y_update(&self) -> Option<kanesumi_a11y::A11yUpdate> {
        self.a11y_slot.as_ref().and_then(|s| s.current())
    }

    /// 统一动作入口（tp-b3）：应用内注册表动作与读屏 `ActionRequest` 都从这里派发。
    ///
    /// 注册表动作经 [`Tree::invoke_action`] 入队，再由 `drain_actions` 交给
    /// `TreeApp::on_command`；读屏动作沿用 tp-g1 的映射与真实输入路由。返回值 =
    /// 是否真的执行了一步。
    pub fn dispatch_action(&mut self, action: HostAction) -> bool {
        match action {
            HostAction::Registry(id) => {
                let accepted = self.tree.invoke_action(&id);
                self.drain_actions();
                accepted
            }
            #[cfg(feature = "a11y")]
            HostAction::A11y(request) => {
                let snapshot = self.tree.access_snapshot();
                // 按**内容坐标**（offset 0）生成映射用的树：发布给读屏的那份带外框偏移，只用于
                // 「读屏看到的位置」，不能拿来当命中坐标。
                let update = kanesumi_a11y::update(&snapshot, self.tree.focused());
                let Some(action) = kanesumi_a11y::map_action(&request, &update, &snapshot) else {
                    return false;
                };
                match action {
                    kanesumi_a11y::A11yAction::Click { at } => {
                        self.pointer = at;
                        self.tree.pointer_move(at);
                        self.tree.pointer_down(at, PointerButton::Left, Modifiers::NONE);
                        self.tree.pointer_up(at, PointerButton::Left, Modifiers::NONE);
                    }
                    kanesumi_a11y::A11yAction::Focus { target } => {
                        if !self.tree.focus(target, false) {
                            return false;
                        }
                    }
                    // `#[non_exhaustive]`：将来新增意图而这里没接分支时，宁可报「没做」。
                    _ => return false,
                }
                self.drain_actions();
                true
            }
        }
    }

    /// 读屏动作入口（tp-g1）：`ActionRequest` → 元素树动作，走与真实输入相同的路由。
    ///
    /// 返回是否真的执行了一步。映射不成立（陈旧 NodeId / 未声明 / 禁用 / 不支持的动
    /// 作）时返回 `false` 且不改树 —— 读屏发来的东西一律当不可信输入。
    ///
    /// 与注册表快捷键共用 [`Self::dispatch_action`]（tp-b3），不另开一条派发路径。
    #[cfg(feature = "a11y")]
    pub fn handle_a11y_action(&mut self, request: kanesumi_a11y::A11yActionRequest) -> bool {
        self.dispatch_action(HostAction::A11y(request))
    }

    /// 取走适配器线程攒下的动作并逐个执行（每帧 `update` 开头调用）。
    #[cfg(feature = "a11y")]
    fn poll_a11y_actions(&mut self) {
        let Some(queue) = self.a11y_actions.as_ref() else {
            return;
        };
        let requests = queue.drain();
        for request in requests {
            self.handle_a11y_action(request);
        }
    }

    /// 窗口焦点变化（外壳在 focus in/out 时调）。AT 用它决定要不要播报。
    #[cfg(all(feature = "a11y", target_os = "linux"))]
    pub fn set_a11y_window_focused(&mut self, focused: bool) {
        if let Some(b) = self.a11y_bridge.as_mut() {
            b.set_window_focused(focused);
        }
    }

    /// 给进行中的弹层表面动画记一帧（帧节拍日志）。参 `Tree::popup_motion`。
    ///
    /// 弹层动画由合成器按 vsync 推进，客户端**不提交弹层帧**：本函数只记「客户端在动画
    /// 窗口内自己出过的帧」，因此条数天然接近零 —— 呈现帧数的判据在合成器侧
    /// （`ether-frame-pacing.log` 的 `surface:NN` 段，vblank 对齐）。参 tools/perf/popup_motion.sh。
    fn note_popup_motion_frames(&self) {
        let now = std::time::Instant::now();
        for id in self.tree.popups().collect::<Vec<_>>() {
            let Some(plan) = self.tree.popup_motion(id) else {
                continue;
            };
            let Some(base) = self.tree.popup_motion_name(id) else {
                continue;
            };
            let phase = if plan.closing() { "退场" } else { "入场" };
            crate::perf::pacing_present_named(&format!("{base} {phase}"), now, None);
        }
    }
}

/// tb-1：外壳 ↔ 树宿主的标题栏桥。
///
/// `App` 在 `run` 入口已类型擦除成 `&mut dyn App`，外壳无法直接调 `TreeApp::title_bar` /
/// `on_title_bar_insets`；这条桥让具体 `TreeHost<A>` 回答「标题栏元素在哪」「这点是不是
/// 交互元素」「覆盖区是多少」。`title_bar_rect` 返回**内容坐标**（树的坐标系），外壳负责
/// 按 `ChromeInsets` 换到主表面空间。
impl<A: TreeApp> TreeChromeBridge for TreeHost<A> {
    fn title_bar_rect(&self) -> Option<Rect> {
        self.app.title_bar().and_then(|id| self.tree.rect(id))
    }

    fn interactive_at(&self, pos: Point) -> bool {
        self.tree.interactive_at(pos)
    }

    fn set_title_bar_insets(&mut self, insets: TitleBarInsets) {
        self.app.on_title_bar_insets(&mut self.tree, insets);
    }
}

impl<A: TreeApp> App for TreeHost<A> {
    fn config(&self) -> &AppConfig {
        self.app.config()
    }

    /// tb-1：标题栏延伸的内部桥（外壳用；应用不要实现）。
    fn tree_chrome_bridge(&mut self) -> Option<&mut dyn TreeChromeBridge> {
        Some(self)
    }

    /// 外壳告知外框内缩：无障碍快照的 bounds 从内容坐标补到主表面坐标。
    fn set_content_origin(&mut self, origin: Point) {
        #[cfg(feature = "a11y")]
        {
            self.content_origin = origin;
        }
        #[cfg(not(feature = "a11y"))]
        {
            let _ = origin;
        }
    }

    fn on_capabilities(&mut self, caps: &crate::capabilities::Capabilities) {
        self.caps_ether = caps.ether;
        // 合成图层能力在首帧前落到每棵树：无管理器 → 转场直接到终值、滚动容器留自绘，
        // 树此后不产出 Create / ScrollerCreate（参 perf-1206 §做什么-1）。
        self.tree.set_layers_supported(caps.composition_layers);
        for f in self.floating.iter_mut() {
            f.tree.set_layers_supported(caps.composition_layers);
        }
        self.app.on_capabilities(caps);
    }

    /// panic 上下文：最近命中的元素路径 + 最近一帧的命令摘要。
    ///
    /// 这里会分配字符串 —— 它只在错误边界捕获 panic 后被调一次，稳态帧零成本。
    /// `tree_path` 取元素树记下的 `last_hit`（Dock / 空界面还没点过 → `-`）。
    fn panic_context(&self) -> crate::errors::PanicContext {
        let tree_path = self.tree.last_hit().map(|id| self.tree.path_of(id));
        let mut last_cmds = Vec::new();
        if self.last_cmd_count > 0 {
            last_cmds.push(format!("{} 条", self.last_cmd_count));
            if let Some(r) = self.last_cmd_first {
                last_cmds.push(format!("首 {}", fmt_rect4(r)));
            }
            if let Some(r) = self.last_cmd_last {
                last_cmds.push(format!("末 {}", fmt_rect4(r)));
            }
        }
        crate::errors::PanicContext { tree_path, last_cmds }
    }

    fn initial_backdrop_probe(&self) -> bool { self.app.initial_backdrop_probe() }

    fn prewarm(&mut self) { self.app.prewarm() }

    fn theme(&self) -> MetroTheme {
        *self.tree.theme()
    }

    /// F3：外壳只认 `App`，外观包必须从 `TreeApp` 转发过来。
    fn appearance(&self) -> AppearancePack {
        self.app.appearance()
    }

    fn set_theme(&mut self, theme: MetroTheme) {
        let theme = self.app.resolve_theme(theme);
        if *self.tree.theme() != theme {
            self.tree.set_theme(theme);
            for f in &mut self.floating {
                f.tree.set_theme(theme);
            }
            self.app.on_theme(theme);
        }
    }

    fn set_backdrop(&mut self, backdrop: crate::system_theme::Backdrop) {
        self.app.on_backdrop(backdrop);
    }

    fn font_path(&self) -> Option<std::path::PathBuf> {
        self.app.font_path()
    }

    fn preferred_height(&self) -> Option<f32> {
        self.app.preferred_height()
    }

    fn clipboard_text(&self) -> Option<String> {
        self.clipboard_text
            .clone()
            .or_else(|| self.app.clipboard_text())
    }

    fn on_clipboard_text(&mut self, text: String) {
        // 先注入树（控件下一帧就能读到），再交给 App 做自己的处理。
        self.clipboard_text = Some(text.clone());
        self.tree.set_clipboard_text(text.clone());
        for floating in &mut self.floating {
            floating.tree.set_clipboard_text(text.clone());
        }
        self.app.on_clipboard_text(text);
    }

    fn take_clipboard_copy(&mut self) -> Option<String> {
        // 控件动作优先；App 自己的请求（旧路径）在后。
        self.pending_clipboard
            .take()
            .or_else(|| self.app.take_clipboard_copy())
    }

    fn primary_text(&self) -> Option<String> {
        self.primary_text
            .clone()
            .or_else(|| self.app.primary_text())
    }

    fn on_primary_text(&mut self, text: String) {
        // 与剪贴板同款：先注入树，再交给 App 处理。
        self.primary_text = Some(text.clone());
        self.tree.set_primary_text(text.clone());
        for floating in &mut self.floating {
            floating.tree.set_primary_text(text.clone());
        }
        self.app.on_primary_text(text);
    }

    fn take_primary_copy(&mut self) -> Option<String> {
        self.pending_primary
            .take()
            .or_else(|| self.app.take_primary_copy())
    }

    fn take_clipboard_data(&mut self) -> Option<crate::clipboard::ClipboardData> {
        // 多格式数据只可能来自 App；控件剪贴板动作仍只产出文本（pending_clipboard）。
        self.app.take_clipboard_data()
    }

    fn take_primary_data(&mut self) -> Option<crate::clipboard::ClipboardData> {
        self.app.take_primary_data()
    }

    /// 选择事件进平台队列（tp-b1b）：应用只认 `on_platform_event` 一条来源。
    /// 没有平台句柄（纯元素树用例）时无法转成事件，记一行 debug 后丢弃。
    fn on_selection_changed(
        &mut self,
        selection: kanesumi_platform::SelectionKind,
        mimes: Vec<String>,
    ) {
        match self.platform.as_ref() {
            Some(platform) => {
                platform.publish(kanesumi_platform::PlatformEvent::SelectionChanged {
                    selection,
                    mimes,
                });
            }
            None => log::debug!("选择区 MIME 变化（无平台句柄，未投递）：{selection:?} {mimes:?}"),
        }
    }

    fn on_selection_data(
        &mut self,
        id: kanesumi_platform::RequestId,
        selection: kanesumi_platform::SelectionKind,
        mime: String,
        result: Result<Vec<u8>, String>,
    ) {
        let result = result.map_err(|message| kanesumi_platform::PlatformError::Failed { message });
        match self.platform.as_ref() {
            Some(platform) => {
                platform.publish(kanesumi_platform::PlatformEvent::SelectionData {
                    id,
                    selection,
                    mime,
                    result,
                });
            }
            None => log::debug!("选择区读取结果（无平台句柄，未投递）：{selection:?} {mime} {result:?}"),
        }
    }

    fn take_drag_start(&mut self) -> Option<kanesumi_element::DragStart> {
        self.tree.take_drag_start()
    }

    fn dnd_enter(
        &mut self,
        pos: Point,
        mimes: Vec<String>,
        actions: kanesumi_element::DndActions,
    ) -> kanesumi_element::DndActions {
        self.tree.drag_enter(pos, mimes, actions)
    }

    fn dnd_over(
        &mut self,
        pos: Point,
        mimes: Vec<String>,
        actions: kanesumi_element::DndActions,
    ) -> kanesumi_element::DndActions {
        self.tree.drag_over(pos, mimes, actions)
    }

    fn dnd_leave(&mut self) {
        self.tree.drag_leave();
    }

    fn dnd_drop(&mut self, pos: Point, mimes: Vec<String>) -> Option<String> {
        self.tree.drag_drop(pos, mimes)
    }

    fn dnd_drop_with_action(
        &mut self,
        pos: Point,
        mimes: Vec<String>,
        action: kanesumi_element::DndActions,
    ) -> Option<String> {
        self.tree.drag_drop_with_action(pos, mimes, action)
    }

    fn dnd_data(&mut self, mime: String, bytes: Vec<u8>) {
        self.tree.drag_data(mime, bytes);
    }

    fn floating_dnd_enter(
        &mut self,
        index: usize,
        pos: Point,
        mimes: Vec<String>,
        actions: kanesumi_element::DndActions,
    ) -> kanesumi_element::DndActions {
        self.floating
            .get_mut(index)
            .map(|f| f.tree.drag_enter(pos, mimes, actions))
            .unwrap_or(kanesumi_element::DndActions::NONE)
    }

    fn floating_dnd_over(
        &mut self,
        index: usize,
        pos: Point,
        mimes: Vec<String>,
        actions: kanesumi_element::DndActions,
    ) -> kanesumi_element::DndActions {
        self.floating
            .get_mut(index)
            .map(|f| f.tree.drag_over(pos, mimes, actions))
            .unwrap_or(kanesumi_element::DndActions::NONE)
    }

    fn floating_dnd_leave(&mut self, index: usize) {
        if let Some(f) = self.floating.get_mut(index) {
            f.tree.drag_leave();
        }
    }

    fn floating_dnd_drop_with_action(
        &mut self,
        index: usize,
        pos: Point,
        mimes: Vec<String>,
        action: kanesumi_element::DndActions,
    ) -> Option<String> {
        self.floating
            .get_mut(index)
            .and_then(|f| f.tree.drag_drop_with_action(pos, mimes, action))
    }

    fn floating_dnd_data(&mut self, index: usize, mime: String, bytes: Vec<u8>) {
        if let Some(f) = self.floating.get_mut(index) {
            f.tree.drag_data(mime, bytes);
        }
    }

    fn on_activate(
        &mut self,
        platform_data: kanesumi_platform::app::lifecycle::PlatformData,
    ) {
        self.app.on_activate(platform_data);
    }

    fn on_open(
        &mut self,
        uris: Vec<String>,
        platform_data: kanesumi_platform::app::lifecycle::PlatformData,
    ) {
        self.app.on_open(uris, platform_data);
    }

    fn wants_activation_token(&mut self) -> bool {
        self.app.wants_activation_token()
    }

    fn on_activation_token(&mut self, token: String) {
        self.app.on_activation_token(token);
    }

    fn on_activate_action(
        &mut self,
        name: String,
        params: Vec<kanesumi_platform::app::lifecycle::ActionParam>,
        platform_data: kanesumi_platform::app::lifecycle::PlatformData,
    ) -> bool {
        self.app.on_activate_action(name, params, platform_data)
    }

    fn cursor_kind(&self, pos: Point) -> CursorKind {
        self.app.cursor_kind(pos)
    }

    fn window_title(&self) -> Option<String> {
        self.app.window_title()
    }

    fn window_size_limits(&self) -> Option<WindowSizeLimits> {
        self.app.window_size_limits()
    }

    fn window_state_request(&self) -> Option<WindowStateRequest> {
        self.app.window_state_request()
    }

    fn take_minimize_request(&mut self) -> bool {
        self.app.take_minimize_request()
    }

    fn on_window_state(&mut self, state: WindowState) {
        self.app.on_window_state(&mut self.tree, state);
    }

    fn floating_layers(&self) -> Vec<FloatingLayer> {
        self.app.floating_layers()
    }

    fn floating_visible(&self, index: usize) -> bool {
        self.app.floating_visible(index)
    }

    fn floating_height(&self, index: usize) -> f32 {
        self.app.floating_height(index)
    }

    fn floating_needs_redraw(&self, index: usize) -> bool {
        self.floating.get(index).is_some_and(|f| f.tree.needs_frame())
    }

    fn render_floating(&mut self, engine: &TextEngine, index: usize, size: Size) -> Scene {
        // 先读开关再借浮层，避免与 `self.floating.get_mut` 的可变借用打架。
        let phases_on = self.phases_on;
        let Some(f) = self.floating.get_mut(index) else {
            return Scene::default();
        };
        let mut clock = phases_on.then(HostClock::start);
        let dt = std::mem::take(&mut f.pending_dt);
        if let Some(c) = clock.as_mut() {
            c.mark(HostStage::Prep);
        }
        let app = &mut self.app;
        let out = f.tree.frame_with_layout(engine, size, dt, |tree| app.after_layout_floating(index, tree));
        if let Some(c) = clock.as_mut() {
            c.mark(HostStage::Frame);
        }
        // 本帧产物即将提交：把进入提交的节点汇报给树（内容就绪门控就绪信号）。
        f.tree.report_content_committed(&out.painted);
        if let Some(c) = clock.as_mut() {
            c.mark(HostStage::Commit);
        }
        f.damage = frame_damage(&out);
        f.phases = out.phases;
        if let Some(c) = clock.as_mut() {
            c.mark(HostStage::Deliver);
        }
        if let Some(c) = clock {
            merge_host_phases(&mut f.phases, &c.phases);
        }
        out.scene
    }

    fn floating_damage(&mut self, index: usize) -> Option<Rect> {
        self.floating.get(index).and_then(|f| f.damage)
    }

    fn floating_full_repaint(&mut self, index: usize) {
        if let Some(f) = self.floating.get_mut(index) {
            f.tree.request_full_repaint();
        }
    }

    fn floating_input(&mut self, index: usize, event: InputEvent) {
        if let Some(f) = self.floating.get_mut(index) {
            // 浮层没有加速键：未处理的按键丢弃（加速键属于主表面 / 应用级）。
            let _ = feed(&mut f.tree, &mut f.pointer, event);
        }
        self.drain_actions();
    }

    fn enable_popups(&mut self, bounds: Rect) -> bool {
        self.tree.set_popup_bounds(Some(bounds));
        self.tree.set_detached_popups(true);
        true
    }

    fn popups(&self) -> Vec<PopupRequest> {
        if !self.tree.detached_popups() {
            return Vec::new();
        }
        self.tree
            .popups()
            .filter_map(|id| {
                let rect = self.tree.popup_extent(id)?;
                if rect.size.width < 1.0 || rect.size.height < 1.0 {
                    return None; // 尚未排版（打开当帧）
                }
                let spec = self.tree.popup_spec(id)?;
                let plan = self.tree.popup_motion(id);
                Some(PopupRequest {
                    key: id.to_u64(),
                    rect,
                    // 模态弹层不抓取：点外部不能关闭它（合成器抓取语义就是「点外部 popup_done」）。
                    grab: spec.light_dismiss && !spec.modal,
                    // 退场中仍申报（表面要接着画），但外壳据此停投输入。
                    closing: plan.as_ref().is_some_and(|p| p.closing()),
                    enter: plan.as_ref().and_then(|p| p.enter),
                    exit: plan.as_ref().and_then(|p| p.exit),
                    motion_name: self
                        .tree
                        .popup_motion_name(id)
                        .unwrap_or_else(|| "弹层".to_string()),
                })
            })
            .collect()
    }

    fn popup_needs_redraw(&self, key: u64) -> bool {
        self.popup_dirty.contains(&key)
    }

    fn popup_damage(&mut self, key: u64) -> Option<Rect> {
        // 外壳在 `render_popup` **之后**调用（顺序见 platform/popups.rs）：损伤由本帧 Scene
        // 与上一帧的差异算出（参 `scene_damage`）。
        match self.popup_damage.remove(&key) {
            // `Some(None)` = 整幅；`Some(Some(d))` = 局部。
            Some(d) => d,
            // 没有记录 = 本帧没画这个弹层 → 零面积（外壳跳过光栅与提交）。
            None => Some(Rect::new(0.0, 0.0, 0.0, 0.0)),
        }
    }

    fn render_popup(&mut self, _engine: &TextEngine, key: u64, _size: Size) -> Scene {
        self.popup_dirty.remove(&key);
        let Some(id) = self.popup_id(key) else {
            return Scene::default();
        };
        let Some(scene) = self.tree.popup_scene(id) else {
            return Scene::default();
        };
        // 上一帧的 Scene 留着做下一帧的差异基准；clone 只复制命令与 `Arc`，不复制像素。
        let prev = self.popup_scene.insert(key, scene.clone());
        // 没有上一帧（首帧 / 表面重建）= 整幅；其余按差异。
        let damage = scene_damage(prev.as_ref(), &scene);
        self.popup_damage.insert(key, damage);
        scene
    }

    fn popup_input(&mut self, key: u64, event: InputEvent) {
        // 退场期间不接收输入：合成器抓取还没撤，指针事件仍会投进来 —— 一律丢弃，
        // 不能让用户「点到正在消失的面板」（参 FEEL_PLAN §Ⅰ-4）。
        if self
            .popup_id(key)
            .is_some_and(|id| self.tree.popup_closing(id))
        {
            return;
        }
        if let Some(ev) = self.popup_to_tree(key, event) {
            self.handle_input(ev);
        }
    }

    fn popup_dismissed(&mut self, key: u64) {
        log::debug!("合成器 popup_done：弹层 key={key}");
        if let Some(id) = self.popup_id(key) {
            // 已在退场 → `close_popup` 不重复发 `PopupClosed`（内部早退）。
            self.tree.close_popup(id);
            // 这条路径上表面已被合成器销毁（xdg-shell：popup_done 之后客户端必须销毁弹层），
            // 没有表面可放动画 → 立刻结算，否则会拖到兜底超时、期间 `popups()` 还会把它重建出来。
            self.tree.on_popup_motion_done(id);
            self.drain_actions();
        }
    }

    fn popup_motion_done(&mut self, key: u64) {
        log::debug!("弹层动画结束回调 key={key}");
        if let Some(id) = self.popup_id(key) {
            // 退场播完：此刻才真正摘掉元素树弹层，下一轮 `popups()` 比对销毁表面。
            self.tree.on_popup_motion_done(id);
            self.drain_actions();
        }
    }

    /// 真实（未限幅）经过时间 → 各树的动画时钟。`frame` 据此推进动画，掉帧不拉长总时长。
    /// 同时累计定时器份额：定时器是墙钟语义（STATE 2026-10-02 §Ⅲ #8——
    /// 「1.5 s 后隐藏」在空闲大间隔唤醒下不再被限幅拉长），到期的定时器由
    /// `tick_timers` 的 `retain_mut` 语义保证只触发一次。
    fn advance_clock(&mut self, dt: f64) {
        self.pending_dt += dt;
        self.timer_dt += dt;
        self.gesture_dt += dt;
        for f in &mut self.floating {
            f.pending_dt += dt;
            f.timer_dt += dt;
        }
    }

    fn update(&mut self, dt: f64) {
        crate::timeline::note_once("app_update_start");
        // 平台服务事件（请求结果 / 订阅推送）：每轮 tick 前取走，按到达顺序交给 App。
        // App 发新请求走 set_platform 存下的句柄；这里只负责交付。
        let platform_events = self
            .platform
            .as_ref()
            .map(|p| p.poll_events())
            .unwrap_or_default();
        for event in platform_events {
            // 外观事件由宿主自己消费（重算主题 / 减少动效），随后照旧交给 App。
            match &event {
                kanesumi_platform::PlatformEvent::AppearanceChanged { values } => {
                    self.apply_appearance(*values);
                }
                // 门户只报「变了」：发一次全量读，结果经 `AppearanceChanged` 回来覆盖。
                kanesumi_platform::PlatformEvent::AppearanceInvalidated => {
                    if let Some(p) = self.platform.as_ref() {
                        p.read_appearance();
                    }
                }
                _ => {}
            }
            self.app.on_platform_event(&mut self.tree, event);
        }
        // 读屏动作（tp-g1）：在 tick 之前执行，本帧 tick / 出帧就能看到结果。
        #[cfg(feature = "a11y")]
        self.poll_a11y_actions();
        // 定时器（含工具提示计时）按真实经过时间推进，取走累计份额；挂起恢复的
        // 大步长在这里是期望行为（一次结算），不会重复触发。
        let timers = std::mem::take(&mut self.timer_dt);
        self.tree.tick_timers(timers);
        // 触摸长按按真实经过时间推进（tp-b5）：与控件定时器分开，语义是框架手势。
        let gesture = std::mem::take(&mut self.gesture_dt);
        self.tree.touch_tick(gesture);
        // 每步积分类逻辑（App tick / 控件 hover 过渡）仍用限幅 dt 防跳变。
        let logic = dt.min(0.05);
        // dk3-perf：tick 是同一主线程上的工作，Dock 的下一帧会被它推迟；分表面记下来。
        let t_main = std::time::Instant::now();
        self.app.tick(&mut self.tree, logic);
        self.last_tick_ms = t_main.elapsed().as_secs_f32() * 1000.0;
        self.last_floating_tick_ms.clear();
        for (i, f) in self.floating.iter_mut().enumerate() {
            let ft = std::mem::take(&mut f.timer_dt);
            f.tree.tick_timers(ft);
            let t = std::time::Instant::now();
            self.app.tick_floating(i, &mut f.tree, logic);
            let ms = t.elapsed().as_secs_f32() * 1000.0;
            self.last_floating_tick_ms.push(ms);
        }
        self.drain_actions();
        crate::timeline::note_once("app_update_done");
    }

    /// dk3-perf：最近一次 update 的主树 tick 墙钟（毫秒）。
    fn last_tick_ms(&self) -> f32 {
        self.last_tick_ms
    }

    /// dk3-perf：最近一次 update 某浮层的 tick 墙钟（毫秒）。
    fn last_floating_tick_ms(&self, index: usize) -> f32 {
        self.last_floating_tick_ms.get(index).copied().unwrap_or(0.0)
    }

    fn needs_redraw(&self) -> bool {
        // 引擎宿主的主表面恒透明（界面在候选窗 popup 表面，由按键驱动 `im_popup_dirty`）：
        // 不为它请求帧 —— 否则外壳每迭代都会光栅 + 提交整幅全屏透明表面（60 fps 白烧）。
        if self.app.ime_engine_host() {
            return false;
        }
        self.tree.needs_frame()
    }

    fn take_layer_commands(&mut self) -> Vec<crate::layers::LayerCommand> {
        let mut out = self.app.take_layer_commands();
        self.drain_tree_layers(&mut out);
        self.sync_layer_backdrops(&mut out);
        out
    }

    fn on_layer_event(&mut self, event: crate::layers::LayerEvent) {
        use crate::layers::LayerEvent;
        self.report_backdrop_ready(&event);
        // 树图层的事件交给所在那棵树、并带上节点 id；App 自建图层的事件 widget = None。
        let owner = match &event {
            LayerEvent::Done { id, .. }
            | LayerEvent::Cancelled { id, .. }
            | LayerEvent::ScrollerOffset { id, .. }
            | LayerEvent::ScrollerState { id, .. } => self.layer_rev.get(id).copied(),
            LayerEvent::BackdropAvailability { target: crate::layers::BackdropTarget::Layer(id), .. } => self.layer_rev.get(id).copied(),
            LayerEvent::Unsupported | LayerEvent::BackdropAvailability { .. } => None,
        };
        // 滚动器事件先驱动对应控件（更新偏移 / 相位），再交给 App（默认空实现）。
        if let Some((surf, wid)) = owner {
            let tree = match surf {
                0 => &mut self.tree,
                s => match self.floating.get_mut(s - 1) {
                    Some(f) => &mut f.tree,
                    None => return,
                },
            };
            match &event {
                LayerEvent::ScrollerOffset { x, y, present_ns, .. } => {
                    tree.deliver_scroller_offset(wid, *x, *y, *present_ns);
                }
                LayerEvent::ScrollerState { phase, serial, .. } => {
                    tree.deliver_scroller_state(wid, *phase, *serial);
                }
                // 转场图层的完成 / 打断必须回到树：`Tree::on_layer_event` 负责撤层并整幅重拼，
                // 不转则节点永远留在合成图层里、主场景不再绘制它（V34：离屏快照 20 帧后卡片空白）。
                LayerEvent::Done { serial, .. } => {
                    tree.on_layer_event(wid, *serial, kanesumi_element::LayerOutcome::Done);
                }
                LayerEvent::Cancelled { serial, .. } => {
                    tree.on_layer_event(wid, *serial, kanesumi_element::LayerOutcome::Cancelled);
                }
                _ => {}
            }
        }
        match owner {
            Some((0, wid)) => self.app.on_layer_event(&mut self.tree, Some(wid), event),
            Some((s, wid)) => {
                if let Some(f) = self.floating.get_mut(s - 1) {
                    self.app.on_layer_event(&mut f.tree, Some(wid), event);
                }
            }
            None => {
                // 「合成器不支持合成滚动」→ 撤下全部滚动器标记，控件回自绘（fp4b 回退路径）。
                if matches!(event, LayerEvent::Unsupported) {
                    self.tree.disable_all_scrollers();
                    for f in self.floating.iter_mut() {
                        f.tree.disable_all_scrollers();
                    }
                }
                self.app.on_layer_event(&mut self.tree, None, event);
            }
        }
    }

    /// 主表面与各浮层树中最近的定时器（元素树 `next_timer`）—— 空闲唤醒用。
    /// 与 `TreeApp::next_wake_hint`（无控件定时器的墙钟状态，如 Ceyboard 提示方块）取较小者。
    fn next_wake_hint(&self) -> Option<f64> {
        let mut next = self.tree.next_timer();
        // 触摸长按要在阈值到点时唤醒（无帧回调的空闲状态也要派发）。
        if let Some(t) = self.tree.touch_next_wake() {
            next = Some(next.map_or(t, |c| c.min(t)));
        }
        for f in &self.floating {
            if let Some(t) = f.tree.next_timer() {
                next = Some(next.map_or(t, |c| c.min(t)));
            }
        }
        if let Some(t) = self.app.next_wake_hint() {
            next = Some(next.map_or(t, |c| c.min(t)));
        }
        next
    }

    /// 空闲轮询：委托给应用（`TreeApp::idle_poll` 有缺省实现，既有消费方行为不变）。
    fn idle_poll(&self) -> Option<std::time::Duration> {
        self.app.idle_poll()
    }

    fn focus_move(&mut self, backward: bool) -> bool {
        log::debug!("focus_move backward={backward} focus_before={:?}", self.tree.focused());
        let modifiers = Modifiers::NONE.with_shift(backward);
        let consumed = self.tree.key_down(Key::Tab, modifiers);
        self.drain_actions();
        consumed
    }

    fn hover_signature(&self) -> Option<u64> {
        Some(0)
    }

    fn damage_hint(&mut self) -> Option<Rect> {
        // 引擎宿主：主表面无内容 → 报零面积损伤，外壳据此跳过光栅与提交（省一整幅
        // 全屏透明光栅 + 一次无用提交）。参 `render_into` 同名分支。
        if self.app.ime_engine_host() {
            return Some(Rect::new(0.0, 0.0, 0.0, 0.0));
        }
        self.damage.take()
    }

    fn set_damage_cull(&mut self, on: bool) {
        self.tree.set_damage_cull(on);
    }

    fn focus_changed(&mut self, focused: bool) {
        if !focused {
            self.tree.dismiss_popups();
            for f in &mut self.floating {
                f.tree.dismiss_popups();
            }
            self.drain_actions();
            // tp-b8 接入点：失焦即落盘应用设置（写入是原子的，幂等便宜）。
            kanesumi_platform::settings_store::sync_all();
        }
    }

    fn context_menu(&mut self, x: f32, y: f32) -> Option<Vec<MenuItem>> {
        self.app.context_menu(&mut self.tree, x, y)
    }

    /// harness 右键路由的树弹层承载：菜单开进本树覆盖层，锚点 = 右键按下命中的
    /// 元素（`PopupClosed` / 焦点交还对象），位置 = 释放点（框架 `popup_slot` 点锚定
    /// 翻折，放置区由外壳 `enable_popups` 放大到整个输出 —— 矮表面（Dock / TopBar）
    /// 的菜单不再被条面裁剪）。空菜单不开（与旧 `ContextMenuState::open` 同语义）。
    fn open_context_popup(&mut self, items: Vec<MenuItem>, x: f32, y: f32) -> bool {
        if items.is_empty() {
            return false;
        }
        let anchor = self.tree.context_target().unwrap_or_else(|| self.tree.root());
        let id = self.tree.open_popup(
            MetroContextMenu::for_tree(anchor, items),
            PopupSpec::default().with_anchor(Some(anchor)).with_at(Some(Point::new(x, y))),
        );
        // 与 `MenuFlyout::open_at` 同款：指针路径焦点入弹层（键盘导航可达）。
        self.tree.focus(id, false);
        self.context_popup = Some(id);
        true
    }

    fn should_close(&self) -> bool {
        let closing = self.app.should_close();
        if closing {
            // tp-b8 接入点：外壳确认退出前最后一次落盘应用设置（与 Drop 的兜底重复无害）。
            kanesumi_platform::settings_store::sync_all();
        }
        closing
    }

    fn handle_input(&mut self, event: InputEvent) {
        // 输入轨迹（RUST_LOG=kanesumi_harness::tree_host=debug）：排查「谁动了焦点 / 谁改了文本」。
        if !matches!(event, InputEvent::PointerMoved { .. }) {
            log::debug!("input {event:?} focus_before={:?}", self.tree.focused());
        }
        // 首个触点落下：手势计时从此刻起算，不把按下之前的空闲时长算进长按。
        if matches!(&event, InputEvent::TouchDown { .. }) && self.tree.touch_next_wake().is_none() {
            self.gesture_dt = 0.0;
        }
        // 阶段机预拦截：消费的事件不再进树（锁屏第一层任意输入 → 进第二层）。
        if self.app.on_input(&mut self.tree, &event) {
            self.drain_actions();
            return;
        }
        if let Some((key, modifiers)) = feed(&mut self.tree, &mut self.pointer, event) {
            self.app.on_key(&mut self.tree, key, modifiers);
        }
        self.drain_actions();
    }

    // ── IME 引擎宿主（zwp_input_method_v2）：转发给 TreeApp。参 CEYBOARD_SPEC §Ⅴ ──

    fn ime_engine_host(&self) -> bool {
        self.app.ime_engine_host()
    }

    fn ime_engine_key(&mut self, key: Key, modifiers: Modifiers) -> bool {
        let consumed = self.app.ime_engine_key(&mut self.tree, key, modifiers);
        self.drain_actions();
        consumed
    }

    fn ime_engine_key_release(&mut self, key: Key, modifiers: Modifiers) -> bool {
        let consumed = self.app.ime_engine_key_release(&mut self.tree, key, modifiers);
        self.drain_actions();
        consumed
    }

    fn ime_engine_preedit(&self) -> (String, Option<usize>) {
        self.app.ime_engine_preedit()
    }

    fn ime_engine_take_commit(&mut self) -> Option<String> {
        self.app.ime_engine_take_commit()
    }

    fn ime_engine_take_delete(&mut self) -> (u32, u32) {
        self.app.ime_engine_take_delete()
    }

    fn ime_engine_popup_size(&self) -> (f32, f32) {
        self.app.ime_engine_popup_size()
    }

    /// 候选窗内容 = 本应用的树按 popup 逻辑尺寸整幅出帧。
    /// 整幅（`request_full_repaint`）：popup 表面每次都是新缓冲 / 无损伤历史，
    /// 局部帧会丢掉未变化节点（参 ELEMENT_TREE「compose 剔除」）。
    fn ime_engine_popup_scene(&mut self, engine: &TextEngine) -> Scene {
        let (w, h) = self.app.ime_engine_popup_size();
        if w <= 0.0 || h <= 0.0 {
            #[cfg(feature = "a11y")]
            self.publish_a11y(false);
            return Scene::default();
        }
        self.tree.request_full_repaint();
        let dt = std::mem::take(&mut self.pending_dt);
        let frame = self.frame_main(engine, Size::new(w, h), dt);
        self.tree.report_content_committed(&frame.painted);
        #[cfg(feature = "a11y")]
        self.publish_a11y(true);
        frame.scene
    }

    fn ime_engine_popup_hidden(&mut self) {
        #[cfg(feature = "a11y")]
        self.publish_a11y(false);
    }

    // ── 锁屏（session_lock 外壳）：转发给 TreeApp。参 LOCKSCREEN_DESIGN §Ⅳ ──────

    /// 锁屏表面：先让 App 按输出分派（副输出隐藏主输出界面节点），树整幅出帧后再交
    /// [`TreeApp::lock_compose`] 装配（图层宿主在此改写主表面并填图层队列）。
    fn render_lock(&mut self, engine: &TextEngine, size: Size, primary: bool) -> Scene {
        self.app.lock_output(&mut self.tree, size, primary);
        // 每个输出各出一帧整幅：同一次渲染里 primary / 副输出交替，局部帧会互相剔除。
        self.tree.request_full_repaint();
        let dt = std::mem::take(&mut self.pending_dt);
        let frame = self.frame_main(engine, size, dt);
        self.tree.report_content_committed(&frame.painted);
        // 锁屏外壳不消费局部损伤（每输出整幅提交），损伤只随帧交给装配钩子记日志。
        self.damage = None;
        let mut scene = frame.scene;
        self.app
            .lock_compose(&mut self.tree, size, primary, frame.full, frame.damage, &mut scene);
        #[cfg(feature = "a11y")]
        if primary {
            self.publish_a11y(true);
        }
        scene
    }

    fn on_lock_event(&mut self, event: LockEvent) {
        self.app.on_lock_event(&mut self.tree, event);
        self.drain_actions();
    }

    fn lock_unlock_requested(&self) -> bool {
        self.app.lock_unlock_requested()
    }

    fn lock_caps_lock_changed(&mut self, caps: bool) {
        self.app.lock_caps_lock_changed(&mut self.tree, caps);
    }

    fn ime_focus(&self) -> Option<ImeContext> {
        self.tree.ime_context().cloned()
    }

    fn app_menu(&self) -> Option<MenuTree> {
        self.app.app_menu()
    }

    fn on_menu_command(&mut self, id: i32) {
        self.app.on_menu_command(&mut self.tree, id);
        self.drain_actions();
    }

    fn set_appmenu_handle(&mut self, handle: AppMenuHandle) {
        self.app.set_appmenu_handle(handle);
    }

    // 平台服务不走 App trait：安装经固有的 `TreeHost::set_platform`（外壳持具体类型），
    // 事件交付在 `update` 开头 poll 后调 `TreeApp::on_platform_event`。

    fn on_decode_ready(&mut self, keys: &[kanesumi_canvas::decode::DecodeKey]) {
        self.tree.on_decode_ready(keys);
        for f in &mut self.floating {
            f.tree.on_decode_ready(keys);
        }
    }

    fn render(&mut self, engine: &TextEngine, size: Size) -> Scene {
        let mut out = Scene::default();
        self.render_into(engine, size, &mut out);
        out
    }

    fn set_frame_phases(&mut self, on: bool) {
        self.set_phase_timing(on);
    }

    fn take_frame_phases(&mut self) -> Option<kanesumi_element::FramePhases> {
        // 开关关着时不留残账：外壳只看 `Some` 就是「本帧真的量过」。
        self.phases_on.then(|| std::mem::take(&mut self.main_phases))
    }

    fn take_floating_frame_phases(&mut self, index: usize) -> Option<kanesumi_element::FramePhases> {
        if !self.phases_on {
            return None;
        }
        self.floating
            .get_mut(index)
            .map(|f| std::mem::take(&mut f.phases))
    }

    fn render_into(&mut self, engine: &TextEngine, size: Size, out: &mut Scene) {
        // 引擎宿主：界面在候选窗 popup 表面（`ime_engine_popup_scene`），主表面恒透明。
        if self.app.ime_engine_host() {
            out.commands.clear();
            return;
        }
        crate::timeline::note_once("render_into_start");
        // 外壳侧分段计时：开关关闭时 `clock` 为 `None`，下面每个 `if let` 都不取时钟。
        // 量的是 K1 没覆盖到的部分（树内六段由 `Tree::frame_with_layout` 自己量）。
        let mut clock = self.phases_on.then(HostClock::start);
        // 弹层表面动画的帧节拍：动画由合成器按 vsync 推进，客户端**不提交弹层帧**，
        // 所以只能按「主表面真实出帧」记（外壳每渲染一帧调一次本函数，渲染又受帧节流
        // 约束）。段名与 `platform/popups.rs` 的起 / 收一致，同一进程同一线程共享计数器。
        self.note_popup_motion_frames();
        if let Some(c) = clock.as_mut() {
            c.mark(HostStage::PopupMotion);
        }
        let dt = std::mem::take(&mut self.pending_dt);
        if let Some(c) = clock.as_mut() {
            c.mark(HostStage::Prep);
        }
        // dv-1：内容区逻辑宽跨档时通知 App（首帧也通知一次）；同一档内改大小不调用。
        let class = WidthClass::from_width(size.width);
        if self.width_class != Some(class) {
            self.width_class = Some(class);
            self.app.on_width_class(&mut self.tree, class);
        }
        // 出帧进调用方缓冲：稳态帧（内容没变）不重组、不分配（参 BEHAVIOR_CORPUS §一-3）。
        // 缓冲若被外壳叠过命令（右键菜单），树内的指纹会对不上并自动退化为重组。
        let frame = self.frame_main_into(engine, size, dt, out);
        if let Some(c) = clock.as_mut() {
            c.mark(HostStage::Frame);
        }
        self.last_cmd_count = out.commands.len();
        self.last_cmd_first = out.commands.first().and_then(cmd_rect4);
        self.last_cmd_last = out.commands.last().and_then(cmd_rect4);
        // 分段耗时随帧返回：外壳出帧后经 `App::take_frame_phases` 取走填 `FrameTiming`。
        self.main_phases = frame.phases;
        self.damage_full = frame.full;
        // 本帧产物即将由外壳提交：汇报进入提交的节点（内容就绪门控就绪信号）。
        // 平台提交点紧随本调用（platform.rs 主循环），故就绪与解挂同帧生效。
        self.tree.report_content_committed(&frame.painted);
        if let Some(c) = clock.as_mut() {
            c.mark(HostStage::Commit);
        }
        // 无障碍：把本帧的元素树快照交给读屏。**必须在出帧之后**——布局与命中都已是本帧
        // 的结果，读屏拿到的矩形与用户看到的、鼠标点得到的完全一致（快照契约 2）。
        // 未装时只多一次 `is_none` 判断。
        #[cfg(feature = "a11y")]
        self.publish_a11y(true);
        // 未编译进 a11y 时不取这一段：字段恒 0 表示「这段不存在」。
        #[cfg(feature = "a11y")]
        if let Some(c) = clock.as_mut() {
            c.mark(HostStage::A11y);
        }
        // 弹层分离：判定本帧哪些弹层**参与**重画；画什么由 `render_popup` 的 Scene 差异定
        //（参 `scene_damage`）。弹层节点与主表面同树，但画在**自己的表面**上：主表面为什么
        // 重画，不代表弹层内容变了。旧实现把 `frame.damage == None` 当整幅（它同时表示
        // 「什么都没变」），且任意与弹层矩形相交的主表面损伤都整块重画弹层 —— 面板开着不动
        // 时每帧整幅光栅 + 整块上传（真机 `surface=popup` 的 `dmg_pct` 恒 100.00，2026-10-23）。
        // 参 docs/research/tb_card_perf/README.md §根因。
        if self.tree.detached_popups() {
            let ids = self.tree.popups().collect::<Vec<_>>();
            // 已关弹层的残留记账清掉（key = WidgetId 的 index+generation，可被复用）。
            let live = |k: &u64| ids.iter().any(|id| id.to_u64() == *k);
            self.popup_damage.retain(|k, _| live(k));
            self.popup_scene.retain(|k, _| live(k));
            for id in ids {
                let Some(extent) = self.tree.popup_extent(id) else {
                    continue;
                };
                let key = id.to_u64();
                if popup_damage_hits(frame.full, frame.damage, extent) {
                    self.popup_dirty.insert(key);
                }
            }
        }
        if let Some(c) = clock.as_mut() {
            c.mark(HostStage::PopupBook);
        }
        // 外壳契约：None = 全量；零面积 = 本帧没变（外壳跳过光栅与提交）。多帧未被取走时并入（保守）。
        self.damage = match (self.damage.take(), frame_damage(&frame)) {
            (_, None) => None,
            (None, Some(d)) => Some(d),
            (Some(a), Some(b)) => Some(union(a, b)),
        };
        if let Some(c) = clock.as_mut() {
            c.mark(HostStage::Deliver);
        }
        // 树内六段随帧返回，外壳侧七段在这里并进去：一张表即可分辨差额落在树内还是外壳侧。
        if let Some(c) = clock {
            merge_host_phases(&mut self.main_phases, &c.phases);
        }
    }
}

/// 取命令的包围矩形（`[x, y, w, h]`）。无几何的命令（`PopClip`）→ `None`。
fn cmd_rect4(cmd: &SceneCommand) -> Option<[f32; 4]> {
    use SceneCommand as C;
    let r = match cmd {
        C::PushClip { rect } => *rect,
        C::PopClip => return None,
        C::FillRect { rect, .. }
        | C::StrokeRect { rect, .. }
        | C::Text { rect, .. }
        | C::RichText { rect, .. }
        | C::Image { rect, .. } => *rect,
        C::Arc { center, radius, .. } => {
            Rect::new(center.x - radius, center.y - radius, radius * 2.0, radius * 2.0)
        }
        C::Triangle { p0, p1, p2, .. } => {
            let x0 = p0.x.min(p1.x).min(p2.x);
            let y0 = p0.y.min(p1.y).min(p2.y);
            let x1 = p0.x.max(p1.x).max(p2.x);
            let y1 = p0.y.max(p1.y).max(p2.y);
            Rect::new(x0, y0, x1 - x0, y1 - y0)
        }
        _ => return None,
    };
    Some([r.origin.x, r.origin.y, r.size.width, r.size.height])
}

/// 命令矩形的人类可读形式（只在写错误日志时调）。
fn fmt_rect4(r: [f32; 4]) -> String {
    format!("({:.1},{:.1} {:.1}x{:.1})", r[0], r[1], r[2], r[3])
}

/// 本帧主表面损伤是否碰到该弹层 —— 只决定「参与不参与判定」。
///
/// 两个易错点：
/// 1. `damage == None` 且 `full == false` 表示「本帧没变」，**不是**整幅（旧实现按整幅处理，
///    面板开着不动时每帧重画弹层）；
/// 2. 与弹层**相交不到**的主表面损伤（例如条上状态图标的重画）不得唤醒弹层。
fn popup_damage_hits(full: bool, damage: Option<Rect>, extent: Rect) -> bool {
    if full {
        return true;
    }
    match damage {
        Some(d) if d.size.width > 0.0 && d.size.height > 0.0 => d.intersect(extent).is_some(),
        _ => false,
    }
}

/// 两帧弹层 Scene 的差异 → 本帧要画的局部损伤（`None` = 整幅）。
///
/// 为什么要在外壳比对 Scene：弹层根通常是一个**整块自绘**的自定义控件（网络卡 / 音量卡…），
/// 元素树对它的重画只能记「整块绘制范围」→ 每帧整块光栅 + 整块上传（真机 `dmg_pct=100`）。
/// Scene 是最终绘制指令，比对「哪些命令变了」就能得出真正变了的区域，且对任何 App 成立，
/// 不要求控件自己维护损伤账本（漏记一次就是残影）。
///
/// 按**内容**匹配而不是按位置：悬停高亮常在某个位置插入 / 移除一条 `FillRect`，按位置比对
/// 会让其后所有命令都「变了」→ 退化成整幅。这里做多重集匹配（同一条命令可出现多次），
/// 只把「新增 / 消失」的命令矩形算进损伤；匹配后的相对顺序必须单调，否则说明命令跨越了
/// 彼此的绘制顺序（叠放关系变了，像素可能变而命令值不变）→ 整幅。
///
/// 保守规则（宁可多画，绝不漏画）：
/// - 没有上一帧（首帧）→ `None`；
/// - `PushClip` / `PopClip` 新增 / 消失 / 改值 → `None`（裁剪变了，其后命令的可见区域都变）；
/// - 匹配顺序出现倒置（重排 / 跨裁剪移动）→ `None`；
/// - 其余取新增 ∪ 消失命令的矩形之并，并外扩 1 pt 吸收抗锯齿边缘。
fn scene_damage(prev: Option<&Scene>, next: &Scene) -> Option<Rect> {
    let prev = prev?;
    let mut used = vec![false; prev.commands.len()];
    let mut order: Vec<usize> = Vec::with_capacity(next.commands.len());
    let mut damage: Option<Rect> = None;
    for b in &next.commands {
        // 预筛：变体 + 绘制矩形一致的才做逐字段比较（文本内容 / 颜色等）。
        let hit = prev.commands.iter().enumerate().find(|(i, a)| {
            !used[*i] && command_rect(a) == command_rect(b) && same_command(a, b)
        });
        match hit.map(|(i, _)| i) {
            Some(i) => {
                used[i] = true;
                order.push(i);
            }
            None => {
                if is_clip(b) {
                    return None;
                }
                // 新增命令：它盖住的区域要重画（底下的旧像素被覆盖 / 新像素要出现）。
                damage = union_opt(damage, command_rect(b));
            }
        }
    }
    for (i, a) in prev.commands.iter().enumerate() {
        if used[i] {
            continue;
        }
        if is_clip(a) {
            return None;
        }
        // 消失命令：它原来盖住的区域要露出底下的内容。
        damage = union_opt(damage, command_rect(a));
    }
    // 匹配顺序必须单调：倒置 = 绘制顺序变了（叠放关系影响像素），保守整幅。
    if order.windows(2).any(|w| w[0] >= w[1]) {
        return None;
    }
    Some(match damage {
        Some(d) => Rect::new(
            d.origin.x - DAMAGE_BLEED,
            d.origin.y - DAMAGE_BLEED,
            d.size.width + DAMAGE_BLEED * 2.0,
            d.size.height + DAMAGE_BLEED * 2.0,
        ),
        None => Rect::new(0.0, 0.0, 0.0, 0.0),
    })
}

fn is_clip(c: &SceneCommand) -> bool {
    matches!(c, SceneCommand::PushClip { .. } | SceneCommand::PopClip)
}

fn union_opt(acc: Option<Rect>, r: Option<Rect>) -> Option<Rect> {
    match (acc, r) {
        (Some(a), Some(b)) => Some(union(a, b)),
        (None, Some(b)) => Some(b),
        (a, None) => a,
    }
}

/// 抗锯齿 / 亚像素字形的边缘可能越过命令矩形 1 px 以内：损伤外扩吸收，
/// 否则局部重画会在边缘留下上一帧的残色。
const DAMAGE_BLEED: f32 = 1.0;

/// 命令的绘制范围（逻辑像素）。`PopClip` 自身不画东西。
fn command_rect(c: &SceneCommand) -> Option<Rect> {
    use SceneCommand::*;
    match c {
        FillRect { rect, .. } | Text { rect, .. } | Image { rect, .. } => Some(*rect),
        // 描边以矩形边线为中心，向外扩 thickness/2。
        StrokeRect { rect, thickness, .. } => Some(Rect::new(
            rect.origin.x - thickness * 0.5,
            rect.origin.y - thickness * 0.5,
            rect.size.width + thickness,
            rect.size.height + thickness,
        )),
        Arc {
            center,
            radius,
            thickness,
            ..
        } => {
            let r = *radius + thickness * 0.5;
            Some(Rect::new(center.x - r, center.y - r, r * 2.0, r * 2.0))
        }
        Triangle { p0, p1, p2, .. } => {
            let (x0, x1) = (p0.x.min(p1.x).min(p2.x), p0.x.max(p1.x).max(p2.x));
            let (y0, y1) = (p0.y.min(p1.y).min(p2.y), p0.y.max(p1.y).max(p2.y));
            Some(Rect::new(x0, y0, x1 - x0, y1 - y0))
        }
        // Reveal 光只画在命令矩形内（边框带在矩形边、底色在矩形内）。
        RevealBorder { rect, .. } | RevealFill { rect, .. } => Some(*rect),
        // 投影按「形状 + 过渡半宽」的外框记账（与 `EncodedScene` 的实例外框同一口径）。
        Shadow { rect, blur, .. } => {
            let pad = blur * 0.5 + 1.0;
            Some(Rect::new(
                rect.origin.x - pad,
                rect.origin.y - pad,
                rect.size.width + pad * 2.0,
                rect.size.height + pad * 2.0,
            ))
        }
        PushClip { rect } => Some(*rect),
        PopClip => None,
        // `SceneCommand` 是 `#[non_exhaustive]`：未知图元按「无范围」处理 —— 宁可少算
        // 一块损伤（下一帧全量重绘兜底），也不要瞎猜一个矩形把损伤算成假的精确。
        _ => None,
    }
}

/// 两条命令是否画出**完全相同**的像素。位图用 `Arc::ptr_eq`：同一份缓冲零拷贝复用，
/// 内容必然相同；直接比内容会在每帧对整张图标做一次逐字节比较。
fn same_command(a: &SceneCommand, b: &SceneCommand) -> bool {
    use SceneCommand::*;
    match (a, b) {
        (
            FillRect {
                color: c1,
                rect: r1,
                corner_radius: k1,
            },
            FillRect {
                color: c2,
                rect: r2,
                corner_radius: k2,
            },
        ) => c1 == c2 && r1 == r2 && k1 == k2,
        (
            StrokeRect {
                color: c1,
                rect: r1,
                thickness: t1,
                corner_radius: k1,
            },
            StrokeRect {
                color: c2,
                rect: r2,
                thickness: t2,
                corner_radius: k2,
            },
        ) => c1 == c2 && r1 == r2 && t1 == t2 && k1 == k2,
        (
            Text {
                content: s1,
                rect: r1,
                color: c1,
                style: y1,
                align: a1,
                wrap: w1,
                max_lines: m1,
                overflow: o1,
            },
            Text {
                content: s2,
                rect: r2,
                color: c2,
                style: y2,
                align: a2,
                wrap: w2,
                max_lines: m2,
                overflow: o2,
            },
        ) => s1 == s2 && r1 == r2 && c1 == c2 && y1 == y2 && a1 == a2 && w1 == w2 && m1 == m2 && o1 == o2,
        (
            Arc {
                center: p1,
                radius: r1,
                thickness: t1,
                color: c1,
                start_deg: s1,
                end_deg: e1,
            },
            Arc {
                center: p2,
                radius: r2,
                thickness: t2,
                color: c2,
                start_deg: s2,
                end_deg: e2,
            },
        ) => p1 == p2 && r1 == r2 && t1 == t2 && c1 == c2 && s1 == s2 && e1 == e2,
        (
            Shadow { rect: r1, corner_radius: c1, blur: b1, color: k1 },
            Shadow { rect: r2, corner_radius: c2, blur: b2, color: k2 },
        ) => r1 == r2 && c1 == c2 && b1 == b2 && k1 == k2,
        (
            RevealBorder {
                rect: r1,
                corner_radius: c1,
                thickness: t1,
                base_color: b1,
                light_color: l1,
            },
            RevealBorder {
                rect: r2,
                corner_radius: c2,
                thickness: t2,
                base_color: b2,
                light_color: l2,
            },
        ) => r1 == r2 && c1 == c2 && t1 == t2 && b1 == b2 && l1 == l2,
        (
            RevealFill {
                rect: r1,
                corner_radius: c1,
                base_color: b1,
                light_color: l1,
            },
            RevealFill {
                rect: r2,
                corner_radius: c2,
                base_color: b2,
                light_color: l2,
            },
        ) => r1 == r2 && c1 == c2 && b1 == b2 && l1 == l2,
        (PushClip { rect: r1 }, PushClip { rect: r2 }) => r1 == r2,
        (PopClip, PopClip) => true,
        (
            Image {
                rgba: g1,
                width: w1,
                height: h1,
                rect: r1,
                tint: t1,
                opacity: o1,
            },
            Image {
                rgba: g2,
                width: w2,
                height: h2,
                rect: r2,
                tint: t2,
                opacity: o2,
            },
        ) => {
            std::sync::Arc::ptr_eq(g1, g2)
                && w1 == w2
                && h1 == h2
                && r1 == r2
                && t1 == t2
                && o1 == o2
        }
        (
            Triangle {
                p0: a0,
                p1: a1,
                p2: a2,
                color: c1,
            },
            Triangle {
                p0: b0,
                p1: b1,
                p2: b2,
                color: c2,
            },
        ) => a0 == b0 && a1 == b1 && a2 == b2 && c1 == c2,
        _ => false,
    }
}

/// 元素树帧 → 外壳损伤：整幅 → `None`；没变 → 零面积矩形（外壳据此跳过光栅与提交）；局部 → 该矩形。
/// 元素树的 `damage == None` 同时表示「整幅」与「没变」，必须用 `full` 区分，否则「没变」被当整幅光栅
///（Launcher 浮层每次指针移动整屏重光栅 40 ms，2026-10-01 实测）。
fn frame_damage(out: &kanesumi_element::FrameOutput) -> Option<Rect> {
    if out.full {
        None
    } else {
        Some(out.damage.unwrap_or(Rect::new(0.0, 0.0, 0.0, 0.0)))
    }
}

fn union(a: Rect, b: Rect) -> Rect {
    // 零面积 = 「没变」，是并集的单位元（否则原点处的空矩形会把包围盒拉到左上角）。
    if a.size.width <= 0.0 || a.size.height <= 0.0 {
        return b;
    }
    if b.size.width <= 0.0 || b.size.height <= 0.0 {
        return a;
    }
    let x0 = a.origin.x.min(b.origin.x);
    let y0 = a.origin.y.min(b.origin.y);
    let x1 = a.right().max(b.right());
    let y1 = a.bottom().max(b.bottom());
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::role::EtherRole;
    use kanesumi_controls::{ButtonClicked, MetroButton, MetroTextBox, TextChanged};
    use kanesumi_element::testing::test_engine;
    use kanesumi_element::widgets::Stack;
    use kanesumi_element::{
        Align, LayoutProps, MeasureCtx, PaintCtx, PointerButton, UpdateCtx, Widget,
    };

    /// 用统一入口驱动的动画控件：`update` 推进，未稳态自动续帧；`paint` 仅在启动帧登记一次。
    struct TreeAnim {
        anim: kanesumi_anim::Progress,
        kicked: bool,
    }

    impl Widget for TreeAnim {
        fn measure(&mut self, _: &mut MeasureCtx, _: Size) -> Size {
            Size::new(40.0, 20.0)
        }
        fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut kanesumi_canvas::Scene) {
            if !self.kicked && !self.anim.is_steady() {
                self.kicked = true;
                ctx.request_anim_frame();
            }
            scene.fill_rect(
                kanesumi_core::Color::rgb(self.anim.value() as f32, 0.0, 0.0),
                ctx.rect(),
            );
        }
        fn update(&mut self, ctx: &mut UpdateCtx, _dt: f64) {
            if self.anim.is_steady() {
                return;
            }
            ctx.animate(&mut self.anim);
            ctx.invalidate_paint();
        }
    }

    /// 只有一个动画控件的 App。
    struct AnimApp {
        config: AppConfig,
        id: Option<WidgetId>,
    }

    impl TreeApp for AnimApp {
        fn config(&self) -> &AppConfig {
            &self.config
        }
        fn build(&mut self, tree: &mut Tree) {
            let mut anim = kanesumi_anim::Progress::new(0.1);
            anim.set_target(1.0);
            self.id = Some(tree.insert(tree.root(), TreeAnim { anim, kicked: false }));
        }
        fn on_action(&mut self, _: &mut Tree, _: WidgetId, _: Action) {}
    }

    /// dv-1：记录宽度档回调的应用。
    struct WidthApp {
        config: AppConfig,
        seen: Vec<WidthClass>,
    }

    impl TreeApp for WidthApp {
        fn config(&self) -> &AppConfig {
            &self.config
        }
        fn build(&mut self, _tree: &mut Tree) {}
        fn on_action(&mut self, _: &mut Tree, _: WidgetId, _: Action) {}
        fn on_width_class(&mut self, _tree: &mut Tree, class: WidthClass) {
            self.seen.push(class);
        }
    }

    /// F3：覆盖外观包的 TreeApp。
    struct AppearanceApp {
        config: AppConfig,
        appearance: AppearancePack,
    }

    impl TreeApp for AppearanceApp {
        fn config(&self) -> &AppConfig {
            &self.config
        }
        fn build(&mut self, _tree: &mut Tree) {}
        fn on_action(&mut self, _: &mut Tree, _: WidgetId, _: Action) {}
        fn appearance(&self) -> AppearancePack {
            self.appearance
        }
    }

    /// F3：`TreeApp::appearance` 经 `TreeHost` 转发给只认 `App` 的外壳。
    #[test]
    fn tree_host_forwards_appearance() {
        let host = TreeHost::new(AppearanceApp {
            config: AppConfig::new("org.ether.test", "appearance", EtherRole::Browser, 400.0, 300.0),
            appearance: AppearancePack::win11(),
        });
        assert_eq!(App::appearance(&host), AppearancePack::win11());
    }

    /// dv-1：首帧回调一次，之后只在跨 641 / 1008 时回调。
    #[test]
    fn tree_host_reports_width_class_only_on_crossing() {
        let mut host = TreeHost::new(WidthApp {
            config: AppConfig::new("org.ether.test", "width", EtherRole::Browser, 400.0, 300.0),
            seen: Vec::new(),
        });
        let e = test_engine();
        for w in [500.0, 600.0, 700.0, 900.0, 1100.0, 1000.0] {
            host.advance_clock(1.0 / 60.0);
            host.update(1.0 / 60.0);
            let mut s = Scene::default();
            host.render_into(&e, Size::new(w, 300.0), &mut s);
        }
        assert_eq!(
            host.app().seen,
            vec![
                WidthClass::Minimal,
                WidthClass::Compact,
                WidthClass::Expanded,
                WidthClass::Compact
            ],
            "首帧 + 三次跨档，共四次"
        );
    }

    /// 控件剪贴板动作被宿主拦截，不投给 App；`take_clipboard_copy` 取走。
    #[test]
    fn clipboard_write_action_is_taken_by_host() {
        let app = AnimApp {
            config: AppConfig::new("test", "t", EtherRole::Browser, 200.0, 100.0),
            id: None,
        };
        let mut host = TreeHost::new(app);
        let mut slot: Option<Action> = Some(Box::new(kanesumi_element::ClipboardWrite("剪贴".into())));
        assert!(TreeHost::<AnimApp>::take_clipboard_action_into(
            &mut host.pending_clipboard,
            &mut host.pending_primary,
            &mut slot
        ));
        assert!(slot.is_none(), "拦截后动作不得再投给 App");
        assert_eq!(
            crate::app::App::take_clipboard_copy(&mut host),
            Some("剪贴".into())
        );
    }

    /// 控件主选区动作被宿主拦截；`take_primary_copy` 取走，不投给 App。
    #[test]
    fn primary_write_action_is_taken_by_host() {
        let app = AnimApp {
            config: AppConfig::new("test", "t", EtherRole::Browser, 200.0, 100.0),
            id: None,
        };
        let mut host = TreeHost::new(app);
        let mut slot: Option<Action> = Some(Box::new(
            kanesumi_element::PrimarySelectionWrite("主选区".into()),
        ));
        assert!(TreeHost::<AnimApp>::take_clipboard_action_into(
            &mut host.pending_clipboard,
            &mut host.pending_primary,
            &mut slot
        ));
        assert!(slot.is_none(), "拦截后动作不得再投给 App");
        assert_eq!(
            crate::app::App::take_primary_copy(&mut host),
            Some("主选区".into())
        );
    }

    struct ClipApp {
        config: AppConfig,
        id: Option<WidgetId>,
    }

    impl TreeApp for ClipApp {
        fn config(&self) -> &AppConfig {
            &self.config
        }
        fn build(&mut self, tree: &mut Tree) {
            self.id = Some(tree.insert(tree.root(), kanesumi_controls::MetroTextBox::new()));
        }
        fn on_action(&mut self, _: &mut Tree, _: WidgetId, _: Action) {}
    }

    /// 端到端（无外壳）：TextBox 键入 → Ctrl+A/C 被宿主拦成剪贴板写入；注入后 Ctrl+V 粘贴。
    #[test]
    fn text_box_copy_paste_through_host() {
        use kanesumi_element::{Key, Modifiers};
        let mut host = TreeHost::new(ClipApp {
            config: AppConfig::new("test", "t", EtherRole::Browser, 300.0, 100.0),
            id: None,
        });
        let id = host.app().id.expect("TextBox 已建");
        {
            let (_, tree) = host.parts_mut();
            tree.key_down(Key::Tab, Modifiers::NONE);
            tree.key_down(Key::Char('a'), Modifiers::NONE);
            tree.key_down(Key::Char('b'), Modifiers::NONE);
            tree.key_down(Key::Char('a'), Modifiers { ctrl: true, ..Modifiers::NONE });
            tree.key_down(Key::Char('c'), Modifiers { ctrl: true, ..Modifiers::NONE });
        }
        host.drain_actions();
        assert_eq!(
            crate::app::App::take_clipboard_copy(&mut host),
            Some("ab".into())
        );

        crate::app::App::on_clipboard_text(&mut host, "粘贴".into());
        {
            let (_, tree) = host.parts_mut();
            tree.key_down(Key::Char('v'), Modifiers { ctrl: true, ..Modifiers::NONE });
        }
        host.drain_actions();
        assert_eq!(
            host.tree()
                .get::<kanesumi_controls::MetroTextBox>(id)
                .unwrap()
                .field
                .text(),
            "粘贴"
        );
    }

    /// 注册表动作从外壳统一入口派发（tp-b3）：快捷键、Alt 助记符、
    /// `dispatch_action(HostAction::Registry)` 三条路落到同一个 `on_command`。
    struct CommandApp {
        config: AppConfig,
        hits: Vec<ActionId>,
    }

    impl TreeApp for CommandApp {
        fn config(&self) -> &AppConfig {
            &self.config
        }
        fn build(&mut self, tree: &mut Tree) {
            tree.actions_mut()
                .register(
                    kanesumi_element::ActionEntry::new("save", "保存")
                        .with_shortcut("Ctrl+S")
                        .unwrap()
                        .with_mnemonic('s'),
                )
                .unwrap();
        }
        fn on_action(&mut self, _: &mut Tree, _: WidgetId, _: Action) {}
        fn on_command(&mut self, _: &mut Tree, id: &ActionId) {
            self.hits.push(id.clone());
        }
    }

    #[test]
    fn registry_actions_dispatch_through_host_entry() {
        let mut host = TreeHost::new(CommandApp {
            config: AppConfig::new("org.ether.test", "test", EtherRole::Browser, 400.0, 300.0),
            hits: Vec::new(),
        });
        // Ctrl+S（Shift+s 的产物，事件带 shift）命中注册表并先于控件处理。
        host.handle_input(InputEvent::KeyPressed {
            key: Key::Char('S'),
            modifiers: Modifiers { ctrl: true, shift: true, ..Modifiers::NONE },
            repeat: false,
        });
        assert_eq!(host.app().hits, vec![ActionId::new("save")]);

        // Alt 发布下划线状态；Alt+s 走助记符。
        host.handle_input(InputEvent::KeyPressed {
            key: Key::Unknown(0xffe9),
            modifiers: Modifiers { alt: true, ..Modifiers::NONE },
            repeat: false,
        });
        assert!(host.tree().mnemonics_visible());
        host.handle_input(InputEvent::KeyPressed {
            key: Key::Char('s'),
            modifiers: Modifiers { alt: true, ..Modifiers::NONE },
            repeat: false,
        });
        assert_eq!(host.app().hits.len(), 2);

        // 与无障碍动作共用的统一入口。
        assert!(host.dispatch_action(HostAction::Registry(ActionId::new("save"))));
        assert_eq!(host.app().hits.len(), 3);
        assert!(!host.dispatch_action(HostAction::Registry(ActionId::new("missing"))));
        assert_eq!(host.app().hits.len(), 3, "未知动作不得派发");
    }

    /// 外壳注入剪贴板后，树与 App 侧都能读到。
    #[test]
    fn clipboard_text_reaches_tree_and_host() {
        let app = AnimApp {
            config: AppConfig::new("test", "t", EtherRole::Browser, 200.0, 100.0),
            id: None,
        };
        let mut host = TreeHost::new(app);
        crate::app::App::on_clipboard_text(&mut host, "系统文本".into());
        assert_eq!(host.tree().clipboard_text(), Some("系统文本"));
        assert_eq!(
            crate::app::App::clipboard_text(&host),
            Some("系统文本".into())
        );
    }

    struct LayoutProbe {
        config: AppConfig,
        main: Option<WidgetId>,
        overlay: Option<WidgetId>,
        seen: [f32; 2],
    }

    impl LayoutProbe {
        fn node(tree: &mut Tree) -> WidgetId {
            tree.insert_with(tree.root(), kanesumi_element::widgets::Border::new(), LayoutProps::default()
                .with_width(Some(40.0))
                .with_height(Some(24.0))
                .with_h_align(Align::Start)
                .with_v_align(Align::Start)
                .with_margin(kanesumi_element::Insets::new(0.0, 20.0, 0.0, 0.0)))
        }
    }

    impl TreeApp for LayoutProbe {
        fn config(&self) -> &AppConfig { &self.config }
        fn build(&mut self, tree: &mut Tree) { self.main = Some(Self::node(tree)); }
        fn on_action(&mut self, _: &mut Tree, _: WidgetId, _: Action) {}
        fn after_layout(&mut self, tree: &mut Tree) {
            self.seen[0] = tree.rect(self.main.unwrap()).unwrap().origin.y;
        }
        fn floating_layers(&self) -> Vec<FloatingLayer> {
            vec![FloatingLayer::new("probe", crate::app::LayerKind::Overlay,
                crate::app::AnchorKind::Fullscreen, 0.0, 0.0)]
        }
        fn build_floating(&mut self, _: usize, tree: &mut Tree) {
            self.overlay = Some(Self::node(tree));
        }
        fn after_layout_floating(&mut self, index: usize, tree: &mut Tree) {
            assert_eq!(index, 0);
            self.seen[1] = tree.rect(self.overlay.unwrap()).unwrap().origin.y;
        }
    }

    /// tp-a4：外观全量读值到达后，主题与「减少动效」都要跟着走，且重复值不重复通知。
    struct ThemeProbe {
        config: AppConfig,
        themes: Vec<kanesumi_core::MetroTheme>,
    }

    impl TreeApp for ThemeProbe {
        fn config(&self) -> &AppConfig { &self.config }
        fn build(&mut self, _: &mut Tree) {}
        fn on_action(&mut self, _: &mut Tree, _: WidgetId, _: Action) {}
        fn on_theme(&mut self, theme: kanesumi_core::MetroTheme) {
            self.themes.push(theme);
        }
    }

    #[test]
    fn appearance_values_drive_theme_and_reduced_motion() {
        use kanesumi_platform::settings::{AccentColor, AppearanceValues, ColorSchemePreference};
        let mut h = TreeHost::new(ThemeProbe {
            config: AppConfig::new("org.ether.test", "theme", EtherRole::Browser, 200.0, 100.0),
            themes: Vec::new(),
        });
        // 门户给深色 + 蓝色强调色。
        let dark = AppearanceValues::NONE
            .with_color_scheme(ColorSchemePreference::Dark)
            .with_accent(AccentColor::from_srgb(0.2, 0.4, 0.8));
        h.apply_appearance(dark);
        assert_eq!(h.tree.theme().scheme, kanesumi_core::ColorScheme::Dark);
        assert_eq!(h.app.themes.len(), 1, "主题变化通知 App 一次");
        assert!(!kanesumi_anim::motion::reduced_motion());

        // 同值再来一次：不重复通知（`set_theme` 判等）。
        h.apply_appearance(dark);
        assert_eq!(h.app.themes.len(), 1, "同值不得重复通知");

        // 减少动效打开 → 进程级开关跟随；关掉后恢复。
        h.apply_appearance(dark.with_reduced_motion(true));
        assert!(kanesumi_anim::motion::reduced_motion(), "减少动效开关应跟随系统");
        h.apply_appearance(dark.with_reduced_motion(false));
        assert!(!kanesumi_anim::motion::reduced_motion());
    }

    /// 外壳必须在主表面与浮层的当前帧排布完成后调用应用，不能漏接或提前一帧。
    #[test]
    fn layout_hooks_receive_current_main_and_floating_geometry() {
        let mut h = TreeHost::new(LayoutProbe {
            config: AppConfig::new("org.ether.test", "layout", EtherRole::Browser, 400.0, 300.0),
            main: None, overlay: None, seen: [-1.0; 2],
        });
        let e = test_engine();
        frame(&mut h, &e);
        h.render_floating(&e, 0, Size::new(400.0, 300.0));
        assert_eq!(h.app.seen, [20.0, 20.0]);
        h.tree.update_props(h.app.main.unwrap(), |p| p.margin.top = 75.0);
        h.floating[0].tree.update_props(h.app.overlay.unwrap(), |p| p.margin.top = 90.0);
        frame(&mut h, &e);
        h.render_floating(&e, 0, Size::new(400.0, 300.0));
        assert_eq!(h.app.seen, [75.0, 90.0]);
    }

    /// tb-1：`title_bar()` / `on_title_bar_insets` 经宿主桥往返 —— 外壳只拿
    /// `&mut dyn App`，拖动区矩形与覆盖区回报都必须过这条桥。
    struct TitleBarProbe {
        config: AppConfig,
        bar: Option<WidgetId>,
        button: Option<WidgetId>,
        spacer: Option<WidgetId>,
        seen: Vec<TitleBarInsets>,
    }

    impl TreeApp for TitleBarProbe {
        fn config(&self) -> &AppConfig {
            &self.config
        }
        fn build(&mut self, tree: &mut Tree) {
            let bar = tree.insert_with(
                tree.root(),
                Stack::row(),
                LayoutProps::default()
                    .with_height(Some(40.0))
                    .with_h_align(Align::Stretch)
                    .with_v_align(Align::Start),
            );
            self.button = Some(tree.insert_with(
                bar,
                MetroButton::new("返回"),
                LayoutProps::default().with_h_align(Align::Start),
            ));
            self.spacer = Some(tree.insert_with(
                bar,
                kanesumi_element::widgets::Border::new(),
                LayoutProps::default()
                    .with_h_align(Align::End)
                    .with_v_align(Align::Stretch),
            ));
            self.bar = Some(bar);
        }
        fn on_action(&mut self, _: &mut Tree, _: WidgetId, _: Action) {}
        fn title_bar(&self) -> Option<WidgetId> {
            self.bar
        }
        fn on_title_bar_insets(&mut self, tree: &mut Tree, insets: TitleBarInsets) {
            self.seen.push(insets);
            if let Some(id) = self.spacer {
                tree.update_props(id, |p| p.width = Some(insets.right));
            }
        }
    }

    #[test]
    fn title_bar_bridge_round_trips_rect_and_insets() {
        let mut h = TreeHost::new(TitleBarProbe {
            config: AppConfig::new("org.ether.test", "bar", EtherRole::Browser, 400.0, 300.0),
            bar: None,
            button: None,
            spacer: None,
            seen: Vec::new(),
        });
        let e = test_engine();
        frame(&mut h, &e);
        let bar = h.app.bar.unwrap();
        let button = h.app.button.unwrap();
        let bar_rect = h.tree.rect(bar).unwrap();
        let btn_rect = h.tree.rect(button).unwrap();
        assert_eq!(bar_rect.origin.y, 0.0, "标题栏行贴顶（内容坐标）");
        assert_eq!(bar_rect.size.height, 40.0);
        assert!(bar_rect.size.width > 300.0, "拉伸到内容宽：{bar_rect:?}");

        let insets = TitleBarInsets {
            left: 1.0,
            right: 132.0,
            height: 28.0,
            extended: true,
        };
        let blank = Point::new(bar_rect.right() - 2.0, bar_rect.origin.y + 20.0);
        {
            let bridge = crate::app::App::tree_chrome_bridge(&mut h).expect("树宿主必须提供桥");
            assert_eq!(bridge.title_bar_rect(), Some(bar_rect));
            assert!(
                bridge.interactive_at(Point::new(btn_rect.origin.x + 2.0, btn_rect.origin.y + 2.0)),
                "返回键是交互元素"
            );
            assert!(!bridge.interactive_at(blank), "行内空白不是交互元素");
            bridge.set_title_bar_insets(insets);
        }
        assert_eq!(h.app.seen, vec![insets]);
        assert_eq!(
            h.tree.props(h.app.spacer.unwrap()).unwrap().width,
            Some(132.0),
            "应用据 right 给按钮群留位"
        );
    }

    /// 外壳侧分段（K1 续）：关着开关时没有取时（取不到分段，字段只能是 0）；打开后
    /// `host_frame` 覆盖整段出帧、必然不小于树内六段之和 —— 68 ms 的差额靠这张表对账。
    #[test]
    fn host_phases_are_only_measured_when_enabled() {
        let (mut h, e) = host();
        frame(&mut h, &e);
        assert!(h.take_frame_phases().is_none(), "开关关着不得返回分段");

        h.set_phase_timing(true);
        // 开关打开后的首帧：只要求量到东西，不钉绝对值（随机器与档位浮动）。
        frame(&mut h, &e);
        let p = h.take_frame_phases().expect("开着开关必须取到本帧分段");
        assert!(p.host_frame_ms > 0.0, "出帧段没量到：{p:?}");
        assert!(
            p.host_frame_ms >= p.scene_sum_ms(),
            "host_frame 含树内六段，不得小于它们的和：{p:?}"
        );
        assert!(p.is_sampled(), "外壳侧量到了，分段表不得仍报未采样");
    }

    struct Demo {
        config: AppConfig,
        button: Option<WidgetId>,
        clicks: u32,
        last_text: String,
        accelerators: u32,
    }

    impl TreeApp for Demo {
        fn config(&self) -> &AppConfig {
            &self.config
        }
        fn build(&mut self, tree: &mut Tree) {
            let col = tree.insert(tree.root(), Stack::column().with_spacing(8.0));
            let start = LayoutProps::default().with_h_align(Align::Start);
            self.button = Some(tree.insert_with(col, MetroButton::new("确定"), start));
            tree.insert_with(col, MetroTextBox::with_placeholder("输入"), start);
        }
        fn on_key(&mut self, _tree: &mut Tree, key: Key, _m: Modifiers) -> bool {
            if key == Key::Char('q') {
                self.accelerators += 1;
                return true;
            }
            false
        }
        fn on_action(&mut self, _tree: &mut Tree, _from: WidgetId, action: Action) {
            if action.is::<ButtonClicked>() {
                self.clicks += 1;
            } else if let Ok(t) = action.downcast::<TextChanged>() {
                self.last_text = t.0;
            }
        }
    }

    fn host() -> (TreeHost<Demo>, TextEngine) {
        let host = TreeHost::new(Demo {
            config: AppConfig::new("org.ether.test", "test", EtherRole::Browser, 400.0, 300.0),
            button: None,
            clicks: 0,
            last_text: String::new(),
            accelerators: 0,
        });
        (host, test_engine())
    }

    /// 无障碍：外壳出帧后必须把**这一帧**的元素树发布出去（读屏拿到的矩形就是本帧布局）。
    ///
    /// 只测发布路径（快照 → 槽），不测 AT-SPI 适配器：适配器只在 Linux 连得上总线，
    /// 而发布这一步是跨平台的，正好在 Windows 上钉死。
    #[cfg(feature = "a11y")]
    #[test]
    fn frame_publishes_a11y_tree() {
        let (mut host, engine) = host();
        assert!(!host.a11y_enabled(), "默认不接无障碍");
        assert!(host.a11y_update().is_none());

        host.enable_a11y();
        assert!(host.a11y_enabled());
        assert!(host.a11y_update().is_none(), "还没出帧就没有树");

        frame(&mut host, &engine);

        let update = host.a11y_update().expect("出帧后必须有树");
        let tree = update.tree.as_ref().expect("首帧带树信息");
        assert_eq!(tree.toolkit_name.as_deref(), Some("Kanesumi"));

        // 按钮与输入框都以**本帧的真实矩形**报出去（不是零矩形）。
        let button = update
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some("确定"))
            .map(|(_, n)| n)
            .expect("按钮在无障碍树里");
        assert_eq!(button.role(), kanesumi_a11y::A11yRole::Button);
        let b = button.bounds().expect("按钮必须有矩形");
        assert!(b.x1 > b.x0 && b.y1 > b.y0, "矩形非退化：{b:?}");
        assert!(
            update.nodes.iter().any(|(_, n)| n.role() == kanesumi_a11y::A11yRole::TextInput),
            "输入框也在树里"
        );
        // 焦点恒有值（AccessKit 强制）：本帧没有焦点控件时落到根。
        assert_eq!(update.focus.0, host.tree().root().to_u64());
    }

    #[cfg(feature = "a11y")]
    fn action_request(
        action: kanesumi_a11y::A11yActionKind,
        target: kanesumi_a11y::A11yNodeId,
    ) -> kanesumi_a11y::A11yActionRequest {
        kanesumi_a11y::A11yActionRequest {
            action,
            target_tree: kanesumi_a11y::A11yTreeId::ROOT,
            target_node: target,
            data: None,
        }
    }

    /// tp-g1 §3：动作路径用**元素树内容坐标**，不得再叠外框内缩。
    ///
    /// 反证：读屏看到的矩形确实整体下移 28（外框标题栏），若合成点击也补这 28，就会
    /// 落到按钮下方的输入框上 —— 按钮的点击计数保持 0。
    #[cfg(feature = "a11y")]
    #[test]
    fn a11y_click_uses_tree_coordinates_not_window_coordinates() {
        use kanesumi_a11y::A11yActionKind;
        let (mut host, engine) = host();
        host.enable_a11y();
        frame(&mut host, &engine);
        // a2d：主表面整窗，内容原点 = 外框内缩（这里取标题栏 28 + 边线 1）。
        crate::app::App::set_content_origin(&mut host, Point::new(1.0, 28.0));
        frame(&mut host, &engine);

        let button = host.app.button.expect("按钮已建");
        let rect = host.tree().rect(button).expect("按钮已排版");
        let update = host.a11y_update().expect("已发布");
        let bounds = update
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some("确定"))
            .and_then(|(_, n)| n.bounds())
            .expect("按钮在无障碍树里且带矩形");
        assert!(
            (bounds.y0 - (rect.origin.y as f64 + 28.0)).abs() < 1e-3,
            "读屏矩形含外框内缩：{bounds:?} vs 内容坐标 {rect:?}"
        );

        let req = action_request(A11yActionKind::Click, kanesumi_a11y::node_id(button));
        assert!(host.handle_a11y_action(req), "声明过 Click 的按钮必须能执行");
        assert_eq!(host.app.clicks, 1, "点击必须落在按钮上（误叠 28px 会打到输入框）");
    }

    /// 触摸点按走与指针同一命中与焦点路由：既有按钮靠补发的 `Click` 激活一次；
    /// 长按派发 `TouchLongPress` 但不激活按钮（不转右键菜单）。
    #[test]
    fn touch_tap_activates_button_once_but_long_press_does_not() {
        let (mut host, engine) = host();
        frame(&mut host, &engine);
        let button = host.app.button.expect("按钮已建");
        let c = host.tree().rect(button).expect("按钮已排版").center();
        host.handle_input(InputEvent::TouchDown { id: 1, x: c.x, y: c.y });
        host.handle_input(InputEvent::TouchUp { id: 1, x: c.x, y: c.y });
        assert_eq!(host.app.clicks, 1, "触摸点按激活按钮一次");

        host.handle_input(InputEvent::TouchDown { id: 2, x: c.x, y: c.y });
        host.advance_clock(0.51);
        crate::app::App::update(&mut host, 0.0);
        host.handle_input(InputEvent::TouchUp { id: 2, x: c.x, y: c.y });
        assert_eq!(host.app.clicks, 1, "长按不激活按钮，也不弹右键菜单");
    }

    /// 适配器线程入队 → UI 线程 `update` 取走执行：跨线程交接的整条链。
    #[cfg(feature = "a11y")]
    #[test]
    fn a11y_actions_drain_on_update() {
        use kanesumi_a11y::A11yActionKind;
        let (mut host, engine) = host();
        host.enable_a11y();
        frame(&mut host, &engine);
        let button = host.app.button.expect("按钮已建");
        let queue = host.a11y_actions.clone().expect("装了无障碍就有动作队列");
        queue.push(action_request(
            A11yActionKind::Click,
            kanesumi_a11y::node_id(button),
        ));
        assert_eq!(host.app.clicks, 0, "还没到下一帧，不得提前执行");
        crate::app::App::update(&mut host, 1.0 / 60.0);
        assert_eq!(host.app.clicks, 1, "update 开头取走并执行");
        crate::app::App::update(&mut host, 1.0 / 60.0);
        assert_eq!(host.app.clicks, 1, "队列已空，不得重复执行");
    }

    /// Focus 动作走 `Tree::focus`：焦点落到目标，且不画键盘焦点框（`keyboard = false`）。
    #[cfg(feature = "a11y")]
    #[test]
    fn a11y_focus_moves_tree_focus() {
        use kanesumi_a11y::A11yActionKind;
        let (mut host, engine) = host();
        host.enable_a11y();
        frame(&mut host, &engine);
        let button = host.app.button.expect("按钮已建");
        assert_ne!(host.tree().focused(), Some(button));
        let req = action_request(A11yActionKind::Focus, kanesumi_a11y::node_id(button));
        assert!(host.handle_a11y_action(req));
        assert_eq!(host.tree().focused(), Some(button));
        assert!(!host.tree().focus_is_keyboard(), "读屏聚焦不是键盘焦点");
    }

    /// 陈旧 / 未声明的请求：返回 false，树不动，不 panic。
    #[cfg(feature = "a11y")]
    #[test]
    fn a11y_stale_or_unsupported_requests_do_nothing() {
        use kanesumi_a11y::{A11yActionKind, A11yNodeId};
        let (mut host, engine) = host();
        host.enable_a11y();
        frame(&mut host, &engine);
        let button = host.app.button.expect("按钮已建");
        let focus_before = host.tree().focused();
        for (action, target) in [
            // 陈旧 NodeId。
            (A11yActionKind::Click, A11yNodeId(u64::MAX - 7)),
            // 未声明的动作（展开 / 整值替换）。
            (A11yActionKind::Expand, kanesumi_a11y::node_id(button)),
            (A11yActionKind::SetValue, kanesumi_a11y::node_id(button)),
        ] {
            assert!(!host.handle_a11y_action(action_request(action, target)));
        }
        assert_eq!(host.app.clicks, 0);
        assert_eq!(host.tree().focused(), focus_before);
    }

    struct BackdropDemo {
        config: AppConfig,
        id: Option<WidgetId>,
        material: Option<crate::layers::BackdropMaterial>,
    }

    impl TreeApp for BackdropDemo {
        fn config(&self) -> &AppConfig { &self.config }
        fn build(&mut self, tree: &mut Tree) {
            let id = tree.insert(tree.root(), kanesumi_element::widgets::Border::new());
            tree.set_layer(id, true);
            self.id = Some(id);
        }
        fn layer_backdrop(&self, parent: crate::layers::LayerParent, widget: WidgetId) -> Option<crate::layers::BackdropMaterial> {
            (parent == crate::layers::LayerParent::Main && Some(widget) == self.id).then_some(self.material).flatten()
        }
        fn on_action(&mut self, _: &mut Tree, _: WidgetId, _: Action) {}
    }

    fn backdrop_host() -> TreeHost<BackdropDemo> {
        TreeHost::new(BackdropDemo {
            config: AppConfig::new("org.ether.test", "backdrop", EtherRole::Browser, 400.0, 300.0),
            id: None,
            material: Some(crate::layers::BackdropMaterial::new(24.0, 0, 0.5, None)),
        })
    }

    #[test]
    fn tree_backdrop_follows_layer_creation_and_sends_only_changes() {
        use crate::layers::{BackdropTarget, LayerCommand};
        let mut h = backdrop_host();
        frame(&mut h, &test_engine());
        let mut commands = Vec::new();
        h.drain_tree_layers(&mut commands);
        h.sync_layer_backdrops(&mut commands);
        let create = commands.iter().position(|c| matches!(c, LayerCommand::Create { .. })).unwrap();
        let backdrop = commands.iter().position(|c| matches!(c, LayerCommand::SetBackdrop { .. })).unwrap();
        assert!(create < backdrop, "声明必须位于真实子表面 Create 之后");
        let LayerCommand::Create { id, .. } = commands[create] else { unreachable!() };
        assert!(matches!(commands[backdrop], LayerCommand::SetBackdrop { target: BackdropTarget::Layer(t), material: Some(_) } if t == id));
        commands.clear();
        h.sync_layer_backdrops(&mut commands);
        assert!(commands.is_empty(), "参数不变不能每帧提交材质");
        h.app.material.as_mut().unwrap().blur = 30.0;
        h.sync_layer_backdrops(&mut commands);
        assert_eq!(commands.len(), 1);
        assert!(matches!(commands[0], LayerCommand::SetBackdrop { material: Some(m), .. } if m.blur == 30.0));
    }

    #[test]
    fn tree_backdrop_removal_and_recreation_do_not_reuse_old_layer() {
        use crate::layers::{BackdropTarget, LayerCommand};
        let mut h = backdrop_host();
        let e = test_engine();
        frame(&mut h, &e);
        let mut commands = Vec::new();
        h.drain_tree_layers(&mut commands);
        h.sync_layer_backdrops(&mut commands);
        let old = *h.layer_ids.values().next().unwrap();
        h.app.material = None;
        commands.clear();
        h.sync_layer_backdrops(&mut commands);
        assert!(matches!(commands.as_slice(), [LayerCommand::SetBackdrop { target: BackdropTarget::Layer(t), material: None }] if *t == old));
        let node = h.app.id.unwrap();
        h.tree.set_layer(node, false);
        commands.clear();
        h.drain_tree_layers(&mut commands);
        assert!(matches!(commands.as_slice(), [LayerCommand::Destroy { id }] if *id == old));
        assert!(h.layer_backdrops.is_empty());
        h.app.material = Some(crate::layers::BackdropMaterial::new(24.0, 0, 0.5, None));
        h.tree.set_layer(node, true);
        frame(&mut h, &e);
        commands.clear();
        h.drain_tree_layers(&mut commands);
        h.sync_layer_backdrops(&mut commands);
        assert!(commands.iter().any(|c| matches!(c, LayerCommand::SetBackdrop { target: BackdropTarget::Layer(t), material: Some(_) } if *t != old)));
    }

    #[test]
    fn compositor_backdrop_makes_empty_client_content_ready() {
        use crate::layers::{BackdropTarget, LayerEvent};
        let mut h = backdrop_host();
        frame(&mut h, &test_engine());
        let mut commands = Vec::new();
        h.drain_tree_layers(&mut commands);
        h.sync_layer_backdrops(&mut commands);
        let node = h.app.id.unwrap();
        let id = *h.layer_ids.values().next().unwrap();
        assert!(!h.tree.content_ready(node), "空客户端场景尚未提供内容");
        h.report_backdrop_ready(&LayerEvent::BackdropAvailability { target: BackdropTarget::Layer(id), available: false });
        assert!(!h.tree.content_ready(node), "不可用时仍等 CPU 内容");
        h.report_backdrop_ready(&LayerEvent::BackdropAvailability { target: BackdropTarget::Layer(id), available: true });
        assert!(h.tree.content_ready(node), "合成器材质是可见内容，应放行门控动画");
    }

    /// 结构化错误日志的上下文：最近命中的元素路径 + 最近一帧命令摘要。
    ///
    /// 这两个字段是「真机上点了没反应」唯一能落进日志的线索，必须真的取得到；
    /// 取不到时日志写 `-`，等同于回到立件前的状态。
    #[test]
    fn panic_context_carries_hit_path_and_command_summary() {
        let mut h = TreeHost::new(AnimApp {
            config: AppConfig::new("org.ether.test", "panic-ctx", EtherRole::Browser, 400.0, 300.0),
            id: None,
        });
        let e = test_engine();
        let _ = frame(&mut h, &e);
        // 还没点过 → 没有路径，但有命令摘要（首帧已出）。
        let before = App::panic_context(&h);
        assert!(before.tree_path.is_none(), "未命中时不得编造路径");

        h.tree.pointer_move(Point::new(10.0, 10.0));
        let ctx = App::panic_context(&h);
        let path = ctx.tree_path.expect("命中后必须有元素路径");
        assert!(path.starts_with('/'), "路径必须从根开始：{path}");
        assert!(path.contains("TreeAnim"), "路径必须带控件类型名：{path}");
        assert!(!ctx.last_cmds.is_empty(), "最近一帧的命令摘要不能为空");
        assert!(
            ctx.last_cmds[0].ends_with("条"),
            "摘要首项应为命令条数：{:?}",
            ctx.last_cmds
        );
    }

    fn frame<A: TreeApp>(h: &mut TreeHost<A>, e: &TextEngine) -> Scene {
        h.advance_clock(1.0 / 60.0);
        h.update(1.0 / 60.0);
        let mut s = Scene::default();
        h.render_into(e, Size::new(400.0, 300.0), &mut s);
        s
    }

    /// 带一个浮层的应用：浮层里一个按钮，点它 → 主表面状态标签改写（跨树动作）。
    struct WithOverlay {
        config: AppConfig,
        status: Option<WidgetId>,
        overlay_button: Option<WidgetId>,
        open: bool,
    }

    impl TreeApp for WithOverlay {
        fn config(&self) -> &AppConfig {
            &self.config
        }
        fn build(&mut self, tree: &mut Tree) {
            self.status = Some(tree.insert(tree.root(), kanesumi_element::widgets::Label::new("idle")));
        }
        fn on_action(&mut self, _tree: &mut Tree, _from: WidgetId, _action: Action) {}
        fn floating_layers(&self) -> Vec<FloatingLayer> {
            vec![FloatingLayer::new(
                "test-overlay",
                crate::app::LayerKind::Overlay,
                crate::app::AnchorKind::Fullscreen,
                0.0,
                0.0,
            )]
        }
        fn build_floating(&mut self, _i: usize, tree: &mut Tree) {
            let start = LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start);
            self.overlay_button = Some(tree.insert_with(tree.root(), MetroButton::new("关闭"), start));
        }
        fn floating_visible(&self, _i: usize) -> bool {
            self.open
        }
        fn on_floating_action(&mut self, _i: usize, _tree: &mut Tree, main: &mut Tree, from: WidgetId, action: Action) {
            if Some(from) == self.overlay_button && action.downcast_ref::<ButtonClicked>().is_some() {
                self.open = false;
                if let Some(id) = self.status {
                    main.edit::<kanesumi_element::widgets::Label, _>(id, |l, _| l.text = "closed".into());
                }
            }
        }
    }

    #[test]
    fn floating_surface_has_its_own_tree_and_cross_tree_actions() {
        let mut h = TreeHost::new(WithOverlay {
            config: AppConfig::new("org.ether.test", "t", EtherRole::Browser, 400.0, 300.0),
            status: None,
            overlay_button: None,
            open: true,
        });
        let e = test_engine();
        assert_eq!(h.floating_layers().len(), 1);
        assert!(h.floating_visible(0));
        h.update(1.0 / 60.0);
        let _ = h.render_floating(&e, 0, Size::new(800.0, 600.0));
        let b = h.app().overlay_button.unwrap();
        let c = h.floating_tree(0).unwrap().rect(b).unwrap().center();
        // 浮层坐标系里的点击只进浮层树。
        h.floating_input(0, InputEvent::PointerMoved { x: c.x, y: c.y });
        h.floating_input(0, InputEvent::PointerPressed { x: c.x, y: c.y, button: PointerButton::Left, modifiers: Modifiers::NONE });
        h.floating_input(0, InputEvent::PointerReleased { x: c.x, y: c.y, button: PointerButton::Left, modifiers: Modifiers::NONE });
        assert!(!h.floating_visible(0), "浮层动作关掉了浮层");
        let status = h.app().status.unwrap();
        assert_eq!(h.tree().get::<kanesumi_element::widgets::Label>(status).unwrap().text, "closed", "跨树改主表面");
        // 主题推送到所有树。
        let light = MetroTheme::light(kanesumi_core::Accent::default());
        h.set_theme(light);
        assert_eq!(*h.floating_tree(0).unwrap().theme(), light);
    }

    #[test]
    fn app_trait_round_trip_click_tab_type_and_ime() {
        let (mut h, e) = host();
        let scene = frame(&mut h, &e);
        assert!(!scene.is_empty());
        assert_eq!(h.damage_hint(), None, "首帧全量");

        let btn = h.app().button.unwrap();
        let c = h.tree().rect(btn).unwrap().center();
        let press = |b| InputEvent::PointerPressed {
            x: c.x,
            y: c.y,
            button: b,
            modifiers: Modifiers::NONE,
        };
        h.handle_input(InputEvent::PointerMoved { x: c.x, y: c.y });
        h.handle_input(press(PointerButton::Left));
        h.handle_input(InputEvent::PointerReleased {
            x: c.x,
            y: c.y,
            button: PointerButton::Left,
            modifiers: Modifiers::NONE,
        });
        assert_eq!(h.app().clicks, 1);
        assert!(h.needs_redraw());
        frame(&mut h, &e);
        let d = h.damage_hint().expect("点击后应为局部损伤");
        assert!(d.size.width < 400.0);

        // 按钮已被点击聚焦；Tab 进输入框，键入 + IME 提交。
        assert!(h.focus_move(false));
        frame(&mut h, &e);
        assert!(h.ime_focus().is_some(), "输入框聚焦后外壳应拿到 IME 上下文");
        h.handle_input(InputEvent::KeyPressed {
            key: Key::Char('w'),
            modifiers: Modifiers::NONE,
            repeat: false,
        });
        h.handle_input(InputEvent::Commit { text: "无线".into() });
        assert_eq!(h.app().last_text, "w无线");
    }

    #[test]
    fn unhandled_keys_reach_app_accelerators_but_focused_text_box_wins() {
        let (mut h, e) = host();
        frame(&mut h, &e);
        let q = InputEvent::KeyPressed {
            key: Key::Char('q'),
            modifiers: Modifiers::NONE,
            repeat: false,
        };
        h.handle_input(q.clone()); // 无焦点 → 应用级快捷键
        assert_eq!(h.app().accelerators, 1);
        h.focus_move(false); // 按钮
        h.focus_move(false); // 输入框
        frame(&mut h, &e);
        h.handle_input(q);
        assert_eq!(h.app().accelerators, 1, "输入框消费了 q，不再触发快捷键");
        assert_eq!(h.app().last_text, "q");
    }

    #[test]
    fn idle_tree_requests_no_frames() {
        let (mut h, e) = host();
        frame(&mut h, &e);
        assert!(!h.needs_redraw(), "静止零重绘");
        h.handle_input(InputEvent::PointerMoved { x: 390.0, y: 290.0 });
        assert!(!h.needs_redraw(), "空白处移动不触发重画");
    }

    /// 工具提示：悬停满延迟后由框架开 passthrough 弹层，并经 `render_png` 真正光栅进像素。
    /// 复刻 `snapshot::render_png` 的逐帧累积路径（含「0 面积 damage 跳过」守卫）。
    #[test]
    fn tooltip_popup_is_composed_and_rasterized() {
        struct TipApp {
            config: AppConfig,
            id: Option<WidgetId>,
        }
        impl TreeApp for TipApp {
            fn config(&self) -> &AppConfig {
                &self.config
            }
            fn build(&mut self, tree: &mut Tree) {
                let page = tree.insert(
                    tree.root(),
                    kanesumi_element::widgets::Border::new()
                        .background(kanesumi_core::ThemeColor::Background)
                        .padding(kanesumi_element::Insets::all(24.0)),
                );
                let col = tree.insert(
                    page,
                    kanesumi_element::widgets::Stack::column().with_spacing(12.0),
                );
                tree.insert(col, kanesumi_element::widgets::Label::new("工具提示"));
                let btn = tree.insert(col, MetroButton::new("应用"));
                tree.set_tooltip(
                    btn,
                    "应用设置并打开确认对话框：这段文字较长，用来演示最大宽度 320 与自动换行。",
                );
                self.id = Some(btn);
            }
            fn on_action(&mut self, _: &mut Tree, _: WidgetId, _: Action) {}
        }
        let mut h = TreeHost::new(TipApp {
            config: AppConfig::new("org.ether.test", "tip", EtherRole::Browser, 360.0, 200.0),
            id: None,
        });
        let e = test_engine();
        let size = Size::new(360.0, 200.0);
        {
            let mut scene = Scene::default();
            h.advance_clock(1.0 / 60.0);
            h.update(1.0 / 60.0);
            h.render_into(&e, size, &mut scene);
        }
        let c = h.tree().rect(h.app().id.unwrap()).unwrap().center();
        h.handle_input(InputEvent::PointerMoved { x: c.x, y: c.y });
        // pid 限定唯一目录：快照产物不与共享 /tmp 下其他 uid 的固定名相撞；用毕清理。
        let out_dir = std::env::temp_dir()
            .join(format!("kanesumi-tooltip-snapshot-{}", std::process::id()));
        std::fs::create_dir_all(&out_dir).unwrap();
        let out = out_dir.join("kanesumi_tooltip_raster.png");
        crate::snapshot::render_png(&mut h, &e, size, 1.0, 60, &out).expect("快照失败");
        let popup = h.tree().tooltip_popup().expect("延迟满应显示提示");
        let r = h.tree().rect(popup).unwrap();
        let pixmap = resvg::tiny_skia::Pixmap::decode_png(&std::fs::read(&out).unwrap()).unwrap();
        let p = pixmap
            .pixel(r.center().x.floor() as u32, r.center().y.floor() as u32)
            .expect("像素在界内");
        assert_ne!(
            [p.red(), p.green(), p.blue()],
            [0x1A, 0x1A, 0x1A],
            "提示气泡区不应还是背景色（说明未光栅化）"
        );
        let _ = std::fs::remove_dir_all(&out_dir);
    }

    /// 动画期间 `needs_redraw()` 恒真（外壳据此不进入 50ms 空闲档），跑完转假。
    #[test]
    fn animation_keeps_host_busy_until_complete() {
        let mut h = TreeHost::new(AnimApp {
            config: AppConfig::new("org.ether.test", "anim", EtherRole::Browser, 200.0, 100.0),
            id: None,
        });
        let e = test_engine();
        frame(&mut h, &e);
        assert!(h.needs_redraw(), "动画启动后外壳应保持 busy");
        for _ in 0..600 {
            if !h.needs_redraw() {
                break;
            }
            frame(&mut h, &e);
        }
        assert!(!h.needs_redraw(), "动画完成后外壳转空闲");
    }

    // ── 弹层局部损伤（tb-card-perf）────────────────────────────────────────────
    //
    // 弹层根常是整块自绘的自定义控件（网络卡 / 音量卡），元素树只能给它整块绘制范围。
    // 外壳按 Scene 差异算损伤 —— 下面钉住「只重画变化那块」与几条保守回退规则。

    /// 一张 360×340 的卡：整块底色 + 一行（可选高亮），全部在一层裁剪里。
    fn card_scene(row_hl: bool) -> Scene {
        let mut s = Scene::default();
        s.fill_rect(
            kanesumi_core::Color::rgb(0.10, 0.10, 0.10),
            Rect::new(0.0, 0.0, 360.0, 340.0),
        );
        s.push_clip(Rect::new(0.0, 0.0, 360.0, 340.0));
        let c = if row_hl {
            kanesumi_core::Color::rgb(0.20, 0.20, 0.20)
        } else {
            kanesumi_core::Color::rgb(0.15, 0.15, 0.15)
        };
        s.fill_rect(c, Rect::new(16.0, 56.0, 328.0, 56.0));
        s.pop_clip();
        s
    }

    /// 只换一行的底色 → 损伤 = 那一行（外扩 1 pt 吸收抗锯齿），不是整块。
    #[test]
    fn popup_scene_diff_is_local_for_a_row_change() {
        let (a, b) = (card_scene(false), card_scene(true));
        let d = scene_damage(Some(&a), &b).expect("应得局部损伤");
        assert!(
            (d.origin.x - 15.0).abs() < 0.01
                && (d.origin.y - 55.0).abs() < 0.01
                && (d.size.width - 330.0).abs() < 0.01
                && (d.size.height - 58.0).abs() < 0.01,
            "损伤应恰为那一行外扩 1 pt：{d:?}"
        );
        assert!(
            d.size.width * d.size.height < 360.0 * 340.0 * 0.4,
            "局部损伤必须远小于整卡（门 < 40%）：{d:?}"
        );
    }

    /// 两帧一模一样 → 零面积（外壳据此跳过光栅与提交，不产生新帧）。
    #[test]
    fn popup_scene_diff_of_identical_frames_is_empty() {
        let a = card_scene(false);
        let d = scene_damage(Some(&a), &a.clone()).expect("应得零面积");
        assert_eq!((d.size.width, d.size.height), (0.0, 0.0), "无变化 = 零面积");
    }

    /// 首帧（没有上一帧）必须整幅；裁剪命令消失也整幅 —— 宁可多画。
    #[test]
    fn popup_scene_diff_falls_back_to_full() {
        let a = card_scene(false);
        assert!(scene_damage(None, &a).is_none(), "首帧整幅");

        let mut clipped = a.clone();
        clipped.commands[1] = SceneCommand::PushClip {
            rect: Rect::new(0.0, 0.0, 360.0, 300.0),
        };
        assert!(scene_damage(Some(&a), &clipped).is_none(), "裁剪变化整幅");
    }

    /// 悬停高亮这类「插入一条命令」只该重画那条命令的范围，不能退化成整幅。
    #[test]
    fn popup_scene_diff_handles_inserted_command() {
        let a = card_scene(false);
        let mut b = a.clone();
        // 第 2 条（裁剪之后）插入一行悬停底：其后命令整体后移一位。
        b.commands.insert(
            2,
            SceneCommand::FillRect {
                color: kanesumi_core::Color::rgb(0.25, 0.25, 0.25),
                rect: Rect::new(16.0, 120.0, 328.0, 56.0),
                corner_radius: 0.0,
            },
        );
        let d = scene_damage(Some(&a), &b).expect("插入命令应得局部损伤");
        assert!(
            (d.origin.y - 119.0).abs() < 0.01 && (d.size.height - 58.0).abs() < 0.01,
            "只该重画插入的那一行：{d:?}"
        );
    }

    /// 两条命令互换了绘制顺序（叠放关系变了，像素可能变而命令值不变）→ 整幅。
    #[test]
    fn popup_scene_diff_reorder_is_full() {
        let mut a = card_scene(false);
        a.commands.swap(0, 2);
        assert!(scene_damage(Some(&card_scene(false)), &a).is_none(), "重排整幅");
    }

    /// 主表面损伤是否唤醒弹层：没变（`None` + 非整幅）不唤醒，碰不到弹层的损伤也不唤醒。
    #[test]
    fn popup_wakeup_requires_intersecting_damage() {
        let extent = Rect::new(100.0, 30.0, 360.0, 340.0);
        assert!(!popup_damage_hits(false, None, extent), "没变不得唤醒弹层");
        assert!(
            !popup_damage_hits(false, Some(Rect::new(0.0, 0.0, 30.0, 30.0)), extent),
            "条上图标的损伤不得唤醒弹层"
        );
        assert!(popup_damage_hits(false, Some(Rect::new(120.0, 60.0, 10.0, 10.0)), extent));
        assert!(popup_damage_hits(true, None, extent), "主表面整幅 → 全部参与判定");
    }

    // ── harness 右键路由的树弹层承载（n1104-e4 步骤 3；参 CONTEXT_MENU_SPEC §Ⅵ）────

    use kanesumi_controls::MenuInvoked;

    /// 实现右键钩子的 TreeApp：记录释放点、菜单内容与命令回环。
    struct CtxApp {
        config: AppConfig,
        /// `App::context_menu` 收到的 (x, y)（应为释放点）。
        asked: Option<(f32, f32)>,
        /// `TreeApp::on_context_command` 收到的命令路径。
        commands: Vec<Vec<usize>>,
        /// 关闭应用右键弹层时经 `TreeApp::on_action` 收到的 MenuInvoked 次数
        /// （应为 0 —— 被外壳拦给 on_context_command，不再走通用分派）。
        leaked_invoked: u32,
    }

    impl TreeApp for CtxApp {
        fn config(&self) -> &AppConfig {
            &self.config
        }
        fn build(&mut self, tree: &mut Tree) {
            tree.insert(tree.root(), kanesumi_element::widgets::Border::new());
        }
        fn context_menu(&mut self, _tree: &mut Tree, x: f32, y: f32) -> Option<Vec<MenuItem>> {
            self.asked = Some((x, y));
            Some(vec![MenuItem::new("新建"), MenuItem::new("打开").separator()])
        }
        fn on_context_command(&mut self, _tree: &mut Tree, path: &[usize]) {
            self.commands.push(path.to_vec());
        }
        fn on_action(&mut self, _tree: &mut Tree, _from: WidgetId, action: Action) {
            if action.is::<MenuInvoked>() {
                self.leaked_invoked += 1;
            }
        }
    }

    /// 右键**释放** → 树弹层承载（`popups()` 申报弹层表面，尺寸 = 内容量测值）；
    /// 点选 → `on_context_command` 收命令路径，选中动作不进通用分派；焦点回锚点。
    #[test]
    fn context_menu_routed_through_tree_popup() {
        let mut host = TreeHost::new(CtxApp {
            config: AppConfig::new("org.ether.test", "ctx", EtherRole::Browser, 400.0, 300.0),
            asked: None,
            commands: Vec::new(),
            leaked_invoked: 0,
        });
        // 模拟外壳 `sync_popups`：放置区告知 App + 分离弹层（Dock / TopBar 同款契约）。
        assert!(host.enable_popups(Rect::new(0.0, 0.0, 400.0, 300.0)));
        let e = test_engine();
        frame(&mut host, &e);

        // 右键按下：照常投树（外壳不取内容、不开菜单；正典 §Ⅱ 释放才弹）。
        // 树记下按下命中目标（`context_target`），作为弹层锚点。
        host.handle_input(InputEvent::PointerPressed {
            x: 50.0,
            y: 40.0,
            button: PointerButton::Right,
            modifiers: Modifiers::NONE,
        });
        let app = host.app();
        assert!(app.asked.is_none(), "按下不得取菜单内容");
        assert!(host.tree.popups().next().is_none(), "按下不开菜单");

        // 释放：模拟外壳 `Shell::emit_input` 的释放分支 —— 先取内容，再树弹层承载
        //（`App::open_context_popup` 由 TreeHost 实现），外壳据 `popups()` 开弹层表面。
        let items = host.context_menu(60.0, 50.0);
        assert_eq!(host.app().asked, Some((60.0, 50.0)), "释放点取内容");
        let items = items.expect("App 提供了菜单内容");
        assert!(host.open_context_popup(items, 60.0, 50.0), "树弹层承载");
        frame(&mut host, &e);
        let popup = host.tree.popups().next().expect("右键菜单应开进树");
        let extent = host.tree.popup_extent(popup).expect("弹层有范围");
        assert_eq!(
            (extent.origin.x, extent.origin.y),
            (60.0, 50.0),
            "面板左上角 = 释放点"
        );
        assert!(extent.size.width > 0.0 && extent.size.height > 0.0);
        let reqs = host.popups();
        assert_eq!(reqs.len(), 1, "外壳应收到一份弹层申报");
        assert!(reqs[0].grab, "右键菜单抓取（点外合成器关闭）");
        assert_eq!(host.tree.focused(), Some(popup), "焦点入弹层");

        // 点选第一项（面板内 20,16）→ 拦给 on_context_command（路径 [0]）。
        let (x0, y0) = (extent.origin.x + 20.0, extent.origin.y + 16.0);
        host.handle_input(InputEvent::PointerPressed {
            x: x0,
            y: y0,
            button: PointerButton::Left,
            modifiers: Modifiers::NONE,
        });
        host.handle_input(InputEvent::PointerReleased {
            x: x0,
            y: y0,
            button: PointerButton::Left,
            modifiers: Modifiers::NONE,
        });
        frame(&mut host, &e);
        let app = host.app();
        assert_eq!(app.commands, vec![vec![0]], "命令路径 [0]");
        assert_eq!(app.leaked_invoked, 0, "选中动作拦给 on_context_command");
        // 分离模式退场：选中当帧起跑 PopOut，节点留到 Done（同 `popup_motion_done`）。
        let exiting = host.tree.popups().collect::<Vec<_>>();
        for id in exiting {
            assert!(host.tree.popup_closing(id), "选中后应处于退场");
            host.tree.on_popup_motion_done(id);
        }
        assert!(host.tree.popups().next().is_none(), "点选后关闭");
        assert!(host.context_popup.is_none());
    }

    /// Esc / 点外关闭：`App::on_context_command` 不回调（未选中任何项）。
    #[test]
    fn context_menu_dismiss_does_not_invoke_command() {
        let mut host = TreeHost::new(CtxApp {
            config: AppConfig::new("org.ether.test", "ctx", EtherRole::Browser, 400.0, 300.0),
            asked: None,
            commands: Vec::new(),
            leaked_invoked: 0,
        });
        assert!(host.enable_popups(Rect::new(0.0, 0.0, 400.0, 300.0)));
        let e = test_engine();
        frame(&mut host, &e);
        let items = host.context_menu(60.0, 50.0).expect("菜单内容");
        assert!(host.open_context_popup(items, 60.0, 50.0));
        frame(&mut host, &e);
        assert!(host.tree.popups().next().is_some());
        host.handle_input(InputEvent::KeyPressed {
            key: Key::Escape,
            modifiers: Modifiers::NONE,
            repeat: false,
        });
        frame(&mut host, &e);
        // 分离模式的退场动画节点留到合成器 Done 才摘（外壳 `popup_motion_done`）——
        // 测试里直接结算（与 `TreeHost::popup_motion_done` 同一条树入口）。
        let exiting = host.tree.popups().collect::<Vec<_>>();
        for id in exiting {
            assert!(host.tree.popup_closing(id), "Esc 后应处于退场");
            host.tree.on_popup_motion_done(id);
        }
        assert!(host.tree.popups().next().is_none(), "Esc 关闭");
        let app = host.app();
        assert!(app.commands.is_empty(), "Esc 不得回调命令");
        assert!(host.context_popup.is_none(), "关闭后清跟踪");
    }

    /// 启动后手动播 Entrance 的单块（验证图层完成回报的转发）。
    struct LayerTransitionApp {
        config: AppConfig,
        id: Option<WidgetId>,
    }

    impl TreeApp for LayerTransitionApp {
        fn config(&self) -> &AppConfig {
            &self.config
        }
        fn build(&mut self, tree: &mut Tree) {
            self.id = Some(
                tree.insert_with(
                    tree.root(),
                    kanesumi_element::widgets::Border::new()
                        .background(kanesumi_core::ThemeColor::Primary),
                    LayoutProps::default()
                        .with_width(Some(80.0))
                        .with_height(Some(40.0)),
                ),
            );
        }
        fn on_action(&mut self, _: &mut Tree, _: WidgetId, _: Action) {}
    }

    /// V34：合成器的 `Done` 必须回到树，撤层并整幅重拼；只转发给 App 会让节点永远留在
    /// 图层里，主 Scene 不再绘制它（离屏快照因此空白）。
    #[test]
    fn compositor_done_releases_transition_layer() {
        use crate::layers::{LayerCommand, LayerEvent};
        use kanesumi_canvas::SceneCommand;
        use kanesumi_element::{Transition, TransitionParams};

        let mut host = TreeHost::new(LayerTransitionApp {
            config: AppConfig::new(
                "org.ether.test",
                "layer-done",
                EtherRole::Browser,
                200.0,
                120.0,
            ),
            id: None,
        });
        let engine = test_engine();
        let border_rect = |scene: &Scene| {
            scene.commands.iter().any(|c| {
                matches!(c, SceneCommand::FillRect { rect, .. }
                    if rect.size == Size::new(80.0, 40.0))
            })
        };

        let scene = frame(&mut host, &engine);
        assert!(border_rect(&scene), "首帧主 Scene 应画单块");
        let node = host.app.id.expect("单块已建");
        host.parts_mut().1.play_transition(
            node,
            Transition::Entrance { stagger: false },
            TransitionParams::ENTRANCE,
        );
        let scene = frame(&mut host, &engine);
        let mut commands = Vec::new();
        host.drain_tree_layers(&mut commands);
        let (layer, serial) = commands
            .iter()
            .find_map(|c| match c {
                LayerCommand::Animate { id, anim } => Some((*id, anim.serial)),
                _ => None,
            })
            .expect("应发出图层动画");
        assert!(host.tree().is_layer(node), "转场应把单块标成图层");
        assert!(
            !border_rect(&scene),
            "图层子树不进主 Scene —— 不转发 Done 就会永久空白"
        );

        App::on_layer_event(&mut host, LayerEvent::Done { id: layer, serial });
        assert!(!host.tree().is_layer(node), "Done 必须撤层");
        let scene = frame(&mut host, &engine);
        assert!(
            border_rect(&scene),
            "撤层后的整幅重拼应让单块回到主 Scene"
        );
    }
}
