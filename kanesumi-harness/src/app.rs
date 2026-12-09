use kanesumi_canvas::Scene;
use kanesumi_canvas::text::TextEngine;
use kanesumi_core::{AppearancePack, MetroTheme, Point, Rect, Size};

use crate::appmenu::{AppMenuHandle, MenuTree};
use crate::role::EtherRole;

/// IME 上下文 / 内容提示 —— 定义于元素树（依赖方向 core ← element ← controls ← harness）。
pub use kanesumi_element::{ImeContentHint, ImeContext};

/// 浮层表面（layer-shell）层别。App 层枚举，外壳映射到 wlr-layer-shell。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LayerKind {
    /// 顶部层（TopBar 同级；浮层面板位于 TopBar 之下/覆盖窗口）。
    Top,
    /// 覆盖层（Launcher 同级；最高，覆盖一切）。
    Overlay,
}

/// 浮层表面（layer-shell）锚点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnchorKind {
    /// 顶部右对齐（TopBar 控制面板）。
    TopRight,
    /// 顶部左对齐。
    TopLeft,
    /// 底部居中（Dock 上方浮层）。
    BottomCenter,
    /// 全屏铺满（Launcher overlay）。四边锚定，尺寸 0 = 自适应铺满。
    Fullscreen,
    /// 仅底部锚定（水平居中，不横向拉伸）—— Dock 右键菜单等固定宽度浮层。
    Bottom,
}

/// 浮层表面 —— 与主表面解耦的独立 layer-shell surface。
///
/// 透明底（`transparent=true` 渲染器），控件（面板/菜单）浮在上方 —— 参 Ether 合成器
/// `collect_layer_draws` 按 layer 渲染外部 layer surface。App 关闭面板时渲染空 Scene
/// （透明不可见），或置 `visible=false` 跳过创建。
///
/// 布局：不占排他区域（Neutral），不参与工作区计算 —— 面板是临时浮层，覆盖窗口即可。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FloatingLayer {
    /// layer-shell namespace（app_id）。合成器可按此辨识。
    pub app_id: &'static str,
    pub layer: LayerKind,
    pub anchor: AnchorKind,
    /// 逻辑尺寸（宽高）。宽 0 = 随输出自适应（Top 锚定时通常保留）。
    pub width: f32,
    pub height: f32,
    /// 上边距（逻辑像素）。用于让 Top 锚定浮层贴 TopBar 下边（不盖住 bar）。
    pub top_margin: f32,
}

impl FloatingLayer {
    pub const fn new(
        app_id: &'static str,
        layer: LayerKind,
        anchor: AnchorKind,
        width: f32,
        height: f32,
    ) -> Self {
        Self {
            app_id,
            layer,
            anchor,
            width,
            height,
            top_margin: 0.0,
        }
    }

    /// 设置上边距（贴 TopBar 下边：传入 BAR_H）。参 settings kanesumi_topbar。
    pub const fn with_top_margin(mut self, margin: f32) -> Self {
        self.top_margin = margin;
        self
    }
}

/// 应用配置 —— 身份 + 启动尺寸。app_id 命名空间 `org.ether.*`（ENCS §XI）。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct AppConfig {
    pub app_id: &'static str,
    pub title: &'static str,
    pub role: EtherRole,
    pub width: f32,
    pub height: f32,
    pub min_width: f32,
    pub min_height: f32,
    /// 单实例（tp-b5）：以 `app_id` 占会话总线名，后续实例转参数后退出。
    pub single_instance: bool,
    /// 内容延伸进标题栏（tb-1，对应 WinUI `ExtendViewIntoTitleBar`）。
    ///
    /// 只在客户端装饰（CSD）路径生效：外框仍在，但内容从外框内缘顶边开始，三枚标题
    /// 按钮叠在内容之上；服务端装饰下不延伸（有意的降级，参 `docs/elegance/reports/tb-1.md`）。
    pub extends_content_into_titlebar: bool,
}

impl AppConfig {
    pub const fn new(
        app_id: &'static str,
        title: &'static str,
        role: EtherRole,
        width: f32,
        height: f32,
    ) -> Self {
        Self {
            app_id,
            title,
            role,
            width,
            height,
            min_width: width,
            min_height: height,
            single_instance: false,
            extends_content_into_titlebar: false,
        }
    }

    /// 声明 xdg-shell 最小逻辑尺寸。未调用时保持启动尺寸，避免旧应用被压到布局下限以下。
    pub const fn with_min_size(mut self, width: f32, height: f32) -> Self {
        self.min_width = width;
        self.min_height = height;
        self
    }

    /// 开启单实例（tp-b5）。缺省关 —— Ether 现有应用行为不变。
    pub const fn with_single_instance(mut self) -> Self {
        self.single_instance = true;
        self
    }

    /// 让内容延伸进标题栏（tb-1）。
    ///
    /// 声明意图后仍需外壳判定装饰模式：CSD 下才真的延伸（`TitleBarInsets.extended`
    /// 回报结果）；SSD 下内容照常从标题栏下方开始，应用标成标题栏的那行当普通行显示。
    /// 配合 [`crate::tree_host::TreeApp::title_bar`] 指定拖动区。
    pub const fn with_extends_content_into_titlebar(mut self) -> Self {
        self.extends_content_into_titlebar = true;
        self
    }
}

/// 系统标题栏覆盖区（tb-1，对应 WinUI `CoreApplicationViewTitleBar`）。
///
/// 外壳在窗口尺寸 / 外观包 / 最大化状态变化时经
/// [`crate::tree_host::TreeApp::on_title_bar_insets`] 重新回报。
/// 延伸时应用据此给自绘标题栏行留位（`left` / `right` 是系统占去的左右两端）。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct TitleBarInsets {
    /// 左侧系统覆盖宽（外框边线；未延伸时为 0）。
    pub left: f32,
    /// 右侧系统覆盖宽 = 三个标题按钮总宽（Win10 包 3 × 44；未延伸 / 全屏时为 0）。
    pub right: f32,
    /// 标题栏高（Win10 28 / Win11 32；SSD 下取外观包值，可能为 0）。
    pub height: f32,
    /// 本次是否真的延伸（SSD / 全屏按钮隐藏时 `right` 归零，但仍可为 true）。
    pub extended: bool,
}

impl TitleBarInsets {
    /// 未延伸、无覆盖：外壳未接入或没有标题栏时的缺省。
    pub const NONE: Self = Self {
        left: 0.0,
        right: 0.0,
        height: 0.0,
        extended: false,
    };

    /// 服务端装饰 / 未请求延伸：内容照常从标题栏下方开始，左右覆盖为 0。
    ///
    /// `height` 取外观包的标题栏高（应用若想在自绘行里对齐系统行，可参考它）；
    /// 委托装饰包（Adwaita / Breeze）没有几何数据时为 0。
    pub(crate) const fn not_extended(height: f32) -> Self {
        Self {
            left: 0.0,
            right: 0.0,
            height,
            extended: false,
        }
    }
}

/// 指针按钮 / 逻辑键 / 修饰键 —— 定义于元素树（`kanesumi-element`），此处重导出，
/// 保证外壳、旧 App 与元素树只有**一套**键定义（参 docs/ELEMENT_TREE.md §Ⅵ）。
/// 可打印字符（含 shift 符号 / 小键盘）→ `Key::Char`；控制键 → 具名变体；未分类 → `Unknown`。
pub use kanesumi_element::{Key, Modifiers, PointerButton, ScrollInput, ScrollPhase, ScrollSource};

impl InputEvent {
    /// 事件种类（诊断用；**不分配**）。结构化错误日志的 `event` 字段取它。
    pub fn kind(&self) -> &'static str {
        match self {
            InputEvent::PointerMoved { .. } => "pointer_moved",
            InputEvent::PointerPressed { .. } => "pointer_pressed",
            InputEvent::PointerReleased { .. } => "pointer_released",
            InputEvent::DoubleClick { .. } => "double_click",
            InputEvent::Scroll { .. } => "scroll",
            InputEvent::ScrollInput(_) => "scroll_input",
            InputEvent::KeyPressed { .. } => "key_pressed",
            InputEvent::TouchDown { .. } => "touch_down",
            InputEvent::TouchMove { .. } => "touch_move",
            InputEvent::TouchUp { .. } => "touch_up",
            InputEvent::TouchCancel { .. } => "touch_cancel",
            InputEvent::PointerLeft => "pointer_left",
            InputEvent::Preedit { .. } => "preedit",
            InputEvent::Commit { .. } => "commit",
            InputEvent::DeleteSurrounding { .. } => "delete_surrounding",
        }
    }

    /// 指针类事件的表面坐标（其余事件 / 无坐标 → `None`）。同样不分配。
    pub fn position(&self) -> Option<(f32, f32)> {
        match self {
            InputEvent::PointerMoved { x, y }
            | InputEvent::PointerPressed { x, y, .. }
            | InputEvent::PointerReleased { x, y, .. }
            | InputEvent::DoubleClick { x, y, .. }
            | InputEvent::TouchDown { x, y, .. }
            | InputEvent::TouchMove { x, y, .. }
            | InputEvent::TouchUp { x, y, .. }
            | InputEvent::Scroll { x, y, .. } => Some((*x, *y)),
            _ => None,
        }
    }
}

/// 输入事件 —— 纯数据、跨平台。`x/y` 为表面本地逻辑坐标（指针进入表面后有效）。
/// 非 Copy（IME 变体含 `String`）；App 消费时按值 move。
///
/// 加 `#[non_exhaustive]`：App 是应用侧契约，输入事件会随新协议长出新变体，
/// 下游穷举必须留通配分支（参 reports/tp-d4-final.md F6）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum InputEvent {
    /// 指针移动。
    PointerMoved { x: f32, y: f32 },
    /// 按下。
    PointerPressed {
        x: f32,
        y: f32,
        button: PointerButton,
        modifiers: Modifiers,
    },
    /// 释放。
    PointerReleased {
        x: f32,
        y: f32,
        button: PointerButton,
        modifiers: Modifiers,
    },
    /// 双击 —— 与第二次 `PointerPressed` **同时**下发（后者照常投递，App 的单击
    /// 语义不丢）。外壳按 [`ClickTracker`] 判定：同按钮、间隔 ≤ 双击时长、位移在
    /// 4 × 4 px 框内（正典参 Ether docs/INTERACTION_CANON.md §Ⅱ）。
    /// App 需「单击选中 / 双击打开」类语义时匹配本变体（不可见双击 = 新单击序列）。
    DoubleClick {
        x: f32,
        y: f32,
        button: PointerButton,
        modifiers: Modifiers,
    },
    /// 滚轮 / 触摸板滚动。`dx`/`dy` 为逻辑像素增量；**正方向 = 表面坐标 +y（下）**，
    /// 即向下滚为正。外壳把 Wayland Axis 的 `discrete`（整格 3 行 = 48px，正典 §Ⅴ）
    /// 或 `absolute`（触摸板连续）转换为像素增量。
    Scroll {
        x: f32,
        y: f32,
        modifiers: Modifiers,
    },
    /// 带来源 / 阶段的滚动（元素树 `Tree::scroll_ex`）。旧 [`InputEvent::Scroll`] 只表
    /// 滚轮离散增量、无「手指离开」，无法驱动触控板跟手后的惯性；本变体由平台层从
    /// `wl_pointer.axis_source` / `axis_stop` 汇成 [`ScrollInput`] 后投递，元素树据此分流。
    /// 传统 App（只匹配 [`InputEvent::Scroll`]）忽略本变体即可，滚轮行为不变；
    /// 触控板跟手需改用元素树 `TreeApp`（harness 平台层已接线，参 `platform.rs`）。
    ScrollInput(kanesumi_element::ScrollInput),
    /// 键按下（表面持有键盘焦点时）。释放事件不推（App 一般只关心按下）。
    /// `repeat` = 本条是否由客户端重复调度产生（参 `key_repeat` 与任务 k-key-repeat）：
    /// 需要区分「按住连发」的控件（按钮族忽略 `repeat=true` 的激活）读它；文本输入照常消费。
    KeyPressed {
        key: Key,
        modifiers: Modifiers,
        repeat: bool,
    },
    /// 触点按下（`wl_touch.down`；主表面整窗坐标已扣 `ChromeInsets` → 内容坐标）。
    /// `id` 为 Wayland 触点身份，多指各自独立（tp-b5）。
    TouchDown { id: u32, x: f32, y: f32 },
    /// 触点移动（`wl_touch.motion`）。
    TouchMove { id: u32, x: f32, y: f32 },
    /// 触点抬起（`wl_touch.up`）。
    TouchUp { id: u32, x: f32, y: f32 },
    /// 触点被合成器取消（`wl_touch.cancel`）。
    TouchCancel { id: u32 },
    /// 指针离开表面。
    PointerLeft,
    /// IME 组合态更新。`cursor_byte` 为组合态内光标字节偏移（None = 光标在尾部，
    /// 对应协议 cursor_begin/end = -1 的隐藏光标）。文本为空 = 清除组合态。
    Preedit {
        text: String,
        cursor_byte: Option<usize>,
    },
    /// IME 提交 —— 以提交文本替换光标处组合态（原子编辑）。
    Commit { text: String },
    /// IME 周边删除 —— 删光标前/后字节数（UTF-8，控件层外扩夹紧）。
    DeleteSurrounding { before_bytes: u32, after_bytes: u32 },
}

/// 锁屏外壳（`crate::session_lock`）→ 应用的事件。参 docs/LOCKSCREEN_DESIGN.md §Ⅱ。
///
/// 锁屏客户端经 `ETHER_ROLE=lock` 走 session_lock 外壳，不建 xdg/layer 主表面；
/// 应用据此知道锁是否确认、输出如何变化。
///
/// 加 `#[non_exhaustive]`：锁屏协议后续会增加状态回报，下游穷举须留通配
///（参 reports/tp-d4-final.md F6）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum LockEvent {
    /// 合成器确认锁定（收到协议 `locked`）——自此才允许画锁屏表面。
    /// `lock_confirm_ms` = 外壳发起 `lock()` 到收到 `locked` 的毫秒数（自证日志用）。
    Locked {
        /// `lock()` → `locked` 的耗时（毫秒）。
        lock_confirm_ms: u64,
    },
    /// 首个锁屏表面缓冲已提交。`first_frame_ms` = 进程启动到首帧的毫秒数。
    FirstFrame {
        /// 启动 → 首帧的耗时（毫秒）。
        first_frame_ms: u64,
    },
    /// 合成器拒绝锁定 / 强制解锁（协议 `finished`）。应用应准备退出，**不得**解锁。
    Finished,
    /// 某输出可用于建锁屏表面。
    OutputAdded {
        /// 输出序号（0 = 主输出）。
        index: u32,
        /// 输出名（如 `main`）。
        name: String,
        /// 逻辑尺寸。
        logical: (i32, i32),
        /// 输出缩放（整数）。
        scale: i32,
        /// 是否主输出。
        primary: bool,
    },
    /// 输出移除，锁屏表面已销毁。
    OutputRemoved {
        /// 原输出序号。
        index: u32,
    },
}

/// 指针形状（平台无关）。`Kanesumi` 应用只声明语义，外壳负责落到
/// `wp-cursor-shape-v1`，协议缺失时回退系统光标主题。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum CursorKind {
    #[default]
    Default,
    /// 文本输入（I 形光标）。
    Text,
    /// 可点击（手形）。
    Hand,
    /// 垂直缩放（上下边）。
    ResizeVertical,
    /// 水平缩放（左右边）。
    ResizeHorizontal,
    /// 左上 / 右下斜向缩放。
    ResizeNwSe,
    /// 右上 / 左下斜向缩放。
    ResizeNeSw,
    Wait,
    Help,
}

/// 应用请求的窗口状态（xdg-toplevel 语义）。`Normal` 显式请求还原；
/// `None`（不返回本枚举）= 不请求、保持现状。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum WindowStateRequest {
    /// 普通（还原最大化 / 全屏）。
    #[default]
    Normal,
    /// 最大化。
    Maximized,
    /// 全屏。
    Fullscreen,
}

/// 窗口尺寸约束。`None` 表示该方向无约束；应用返回 `None`（整个结构）表示不改。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct WindowSizeLimits {
    pub min: Option<Size>,
    pub max: Option<Size>,
}

/// 合成器回报的窗口状态（**以合成器为准**，不以应用请求为准 —— 请求可能被拒）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[non_exhaustive]
pub struct WindowState {
    pub maximized: bool,
    pub fullscreen: bool,
    pub activated: bool,
    pub tiled: bool,
    /// 内容区逻辑尺寸（不含服务端 / 自绘外框）。
    pub width: f32,
    pub height: f32,
}

/// Kanesumi 应用入口 trait —— 把 Kanesumi 变成应用 SDK 的契约。
///
/// 状态驱动渲染（参 PLAN.md §4-1 / AnimationRules.md §III）：
/// `state → progress → resolved spatial state → render`。
/// App 只产出 `Scene` 绘制命令，GPU 光栅化由 harness 外壳承担——保持纯逻辑、跨平台可测。
/// 子弹层申报（`App::popups`）：外壳为每一项开一个 xdg_popup 表面。参 Ether docs/POPUP_PLAN.md。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PopupRequest {
    /// 稳定身份（元素树弹层 = `WidgetId::to_u64`）。
    pub key: u64,
    /// 弹层矩形（主表面局部坐标，可在表面之外）。
    pub rect: Rect,
    /// 点外部由合成器关闭（`xdg_popup.grab`；关闭后回调 `popup_dismissed`）。
    pub grab: bool,
    /// 正在退场：弹层表面仍要画（合成器在放退场动画），但**不再接收输入**。
    /// 外壳在动画结束（或合成器不支图层动画时立刻）回调 [`App::popup_motion_done`]。
    pub closing: bool,
    /// 入场表面动画（首次内容提交后起跑一次；`None` = 不动画）。
    pub enter: Option<kanesumi_element::VisualAnim>,
    /// 退场表面动画（`closing` 时才有；播完才销毁表面）。
    pub exit: Option<kanesumi_element::VisualAnim>,
    /// 帧节拍日志名（`弹层:<锚点角色>`），入场 / 退场各追加「入场」「退场」后缀。
    pub motion_name: String,
}

/// 外壳 ↔ 树宿主的内部桥（tb-1，`#[doc(hidden)]` —— **不是应用 API**）。
///
/// 为什么需要它：外壳只持有 `&mut dyn App`，具体类型 `TreeHost<A>` 在 `run` 入口已被
/// 擦除，外壳无法直接调 [`crate::tree_host::TreeApp::title_bar`] / `on_title_bar_insets`。
/// 而标题栏延伸的命中（空白处拖动 vs 交互子元素）必须在**同一次指针事件**里问清，
/// 不能等一帧，所以这条桥是同步的。
///
/// 应用作者不该实现本 trait：`TreeApp::title_bar` / `on_title_bar_insets` 是唯一入口。
/// 旧 `App` 实现者的缺省桥为 `None`，行为与 tb-1 之前完全一致。
#[doc(hidden)]
pub trait TreeChromeBridge {
    /// 标题栏元素（`TreeApp::title_bar`）在**内容坐标**的矩形；未声明为 `None`。
    fn title_bar_rect(&self) -> Option<Rect>;

    /// 内容坐标点是否命中元素树上的交互元素（可聚焦 / 可点 / 可拖）。参
    /// `kanesumi_element::Tree::interactive_at`。
    fn interactive_at(&self, pos: Point) -> bool;

    /// 外壳回报系统标题栏覆盖区。
    fn set_title_bar_insets(&mut self, insets: TitleBarInsets);
}

/// Kanesumi 应用入口 trait —— 把 Kanesumi 变成应用 SDK 的契约。
///
/// **已弃用（K4 应用模型统一，参 docs/PIPELINE_PLAN.md §Ⅳ-K4）**：新代码用
/// [`crate::tree_host::TreeApp`]（元素树）。图层、进度绑定、合成器滚动、统一画布等
/// 新机制只在元素树一侧实现，旧模型表面永远享受不到。本 trait 只留给外壳
/// （`TreeHost` 实现它）与测试宿主，仓内其余实现者应为零。
#[deprecated(note = "新代码用 TreeApp；参 PIPELINE_PLAN §Ⅳ-K4")]
pub trait App {
    /// 是否在首帧前探测 Main 背板能力；默认不探测，避免未使用材质的应用增加往返。
    fn initial_backdrop_probe(&self) -> bool { false }

    /// 首帧前一次性预热（后台任务的汇合点；耗时不进帧计时）。默认空实现。
    /// 参 [`crate::tree_host::TreeApp::prewarm`]。
    fn prewarm(&mut self) {}
    fn config(&self) -> &AppConfig;

    /// 启动时一次：外壳汇总的 Wayland 能力（架构 §2）。默认空实现。
    fn on_capabilities(&mut self, _caps: &crate::capabilities::Capabilities) {}

    /// 应用主题（默认 Ether 深色空间桌面）。
    ///
    /// **想跟随系统主题（Chorus 的 accent / scheme）的应用不要在这里写死**：
    /// 外壳会在启动时与配置变更时调用 [`App::set_theme`] 把系统主题推给应用，
    /// 应用存下来、在此返回即可。返回 `MetroTheme::ether_dark()` 等于「不支持跟随」。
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

    /// 外壳注入系统主题（Chorus `theme.toml` 的 accent / scheme）。
    ///
    /// 调用时机：外壳启动后一次、以及检测到 `theme.toml` mtime 变化时。
    /// 默认空实现 —— 不实现则行为与旧版一致（固定 `ether_dark`），不会破坏既有应用。
    /// 实现者应保存该主题并在 [`App::theme`] 中返回，且置脏重绘。
    fn set_theme(&mut self, _theme: MetroTheme) {}

    /// 壁纸与亚克力参数独立于配色，不能由 MetroTheme 是否相等决定是否通知。
    fn set_backdrop(&mut self, _backdrop: crate::system_theme::Backdrop) {}

    /// 字体路径。外壳据此加载 `TextEngine` 注入 `render`（排版唯一真源，SD §IX 禁止静默回退）。
    /// 默认 `None` → 外壳按 KANESUMI_TEST_FONT → 系统字体顺序查找。
    fn font_path(&self) -> Option<std::path::PathBuf> {
        None
    }

    /// 最近一次系统剪贴板文本（外壳在 selection 事件后异步读取并缓存）。
    fn clipboard_text(&self) -> Option<String> {
        None
    }

    /// 系统剪贴板出现新文本（selection 变化）。异步到达，可能在任意帧。
    fn on_clipboard_text(&mut self, _text: String) {}

    /// 应用请求把文本放进系统剪贴板；外壳取走一次后清空。
    fn take_clipboard_copy(&mut self) -> Option<String> {
        None
    }

    /// 最近一次主选区文本（Linux 中键粘贴；外壳在 selection 事件后异步读取并缓存）。
    fn primary_text(&self) -> Option<String> {
        None
    }

    /// 主选区出现新文本（Linux 中键粘贴）。异步到达，可能在任意帧。
    fn on_primary_text(&mut self, _text: String) {}

    /// 应用请求把文本放进主选区；外壳取走一次后清空。
    fn take_primary_copy(&mut self) -> Option<String> {
        None
    }

    /// 应用的**多格式**剪贴板数据（图片等，tp-b1b）；外壳取走一次后清空。
    ///
    /// 文本仍可继续用 [`App::take_clipboard_copy`]；两者同时返回时本方法优先
    /// （数据包可以同时含文本，`ClipboardData::text` 即五种文本 MIME）。
    fn take_clipboard_data(&mut self) -> Option<crate::clipboard::ClipboardData> {
        None
    }

    /// 应用要写入主选区的多格式数据（tp-b1b）；语义同 [`App::take_clipboard_data`]。
    fn take_primary_data(&mut self) -> Option<crate::clipboard::ClipboardData> {
        None
    }

    /// 选择区（剪贴板 / 主选区）的可用 MIME 列表变了（tp-b1b，订阅推送）。
    ///
    /// 应用据此决定能否粘贴、走哪种格式；具体字节按 MIME 发
    /// `Platform::read_selection` 请求，结果走 [`App::on_selection_data`]。
    fn on_selection_changed(
        &mut self,
        _selection: kanesumi_platform::SelectionKind,
        _mimes: Vec<String>,
    ) {
    }

    /// 按 MIME 读回的选择区原始字节（tp-b1b）。`result` 失败带原因文本。
    ///
    /// `text/uri-list` 用 [`crate::parse_uri_list`] 解析；图片不解码。
    fn on_selection_data(
        &mut self,
        _id: kanesumi_platform::RequestId,
        _selection: kanesumi_platform::SelectionKind,
        _mime: String,
        _result: Result<Vec<u8>, String>,
    ) {
    }

    /// 应用请求启动一次拖出（tp-b2）；外壳取走一次后清空。
    fn take_drag_start(&mut self) -> Option<kanesumi_element::DragStart> {
        None
    }

    /// 拖动进入（tp-b2）：返回本应用接受的动作；`NONE` = 不接收。
    fn dnd_enter(
        &mut self,
        _pos: kanesumi_core::Point,
        _mimes: Vec<String>,
        _actions: kanesumi_element::DndActions,
    ) -> kanesumi_element::DndActions {
        kanesumi_element::DndActions::NONE
    }

    /// 拖动移动：返回接受的动作。
    fn dnd_over(
        &mut self,
        _pos: kanesumi_core::Point,
        _mimes: Vec<String>,
        _actions: kanesumi_element::DndActions,
    ) -> kanesumi_element::DndActions {
        kanesumi_element::DndActions::NONE
    }

    /// 拖动离开。
    fn dnd_leave(&mut self) {}

    /// 放下：返回要异步读取的 MIME（`None` = 不读）。
    fn dnd_drop(&mut self, _pos: kanesumi_core::Point, _mimes: Vec<String>) -> Option<String> {
        None
    }

    /// 放下（带最终动作，tp-b2b）：Ask 协商结束后，源 / 合成器选定的动作在这里到达；
    /// 缺省转给 [`Self::dnd_drop`]，旧实现者不用改。
    fn dnd_drop_with_action(
        &mut self,
        pos: kanesumi_core::Point,
        mimes: Vec<String>,
        _action: kanesumi_element::DndActions,
    ) -> Option<String> {
        self.dnd_drop(pos, mimes)
    }

    /// 拖入数据已读回（在 `dnd_drop` 选中的 MIME）。
    fn dnd_data(&mut self, _mime: String, _bytes: Vec<u8>) {}

    /// 源端收到 `ask`（tp-b2b）：目标选中了 Ask，源应用在这里决定最终动作。
    /// 缺省在允许集合里优先 Copy，其次 Move；都不允许则 NONE（合成器按取消处理）。
    fn dnd_ask_action(
        &mut self,
        allowed: kanesumi_element::DndActions,
    ) -> kanesumi_element::DndActions {
        use kanesumi_element::DndActions;
        if allowed.contains(DndActions::COPY) {
            DndActions::COPY
        } else if allowed.contains(DndActions::MOVE) {
            DndActions::MOVE
        } else {
            DndActions::NONE
        }
    }

    // ── 浮层表面的拖入（tp-b2b）：与主表面同一套语义，`index` 对应 `floating_layers` ──

    /// 拖动进入浮层：返回浮层树接受的动作；`NONE` = 不接收。
    fn floating_dnd_enter(
        &mut self,
        _index: usize,
        _pos: kanesumi_core::Point,
        _mimes: Vec<String>,
        _actions: kanesumi_element::DndActions,
    ) -> kanesumi_element::DndActions {
        kanesumi_element::DndActions::NONE
    }

    /// 拖动在浮层上移动：返回接受的动作。
    fn floating_dnd_over(
        &mut self,
        _index: usize,
        _pos: kanesumi_core::Point,
        _mimes: Vec<String>,
        _actions: kanesumi_element::DndActions,
    ) -> kanesumi_element::DndActions {
        kanesumi_element::DndActions::NONE
    }

    /// 拖动离开浮层。
    fn floating_dnd_leave(&mut self, _index: usize) {}

    /// 在浮层上放下：返回要异步读取的 MIME。
    fn floating_dnd_drop_with_action(
        &mut self,
        _index: usize,
        _pos: kanesumi_core::Point,
        _mimes: Vec<String>,
        _action: kanesumi_element::DndActions,
    ) -> Option<String> {
        None
    }

    /// 浮层的拖入数据已读回。
    fn floating_dnd_data(&mut self, _index: usize, _mime: String, _bytes: Vec<u8>) {}

    /// 另一个进程请求激活本应用（tp-b5）。`platform_data` 可能带激活令牌。
    fn on_activate(
        &mut self,
        _platform_data: kanesumi_platform::app::lifecycle::PlatformData,
    ) {
    }

    /// 请求打开一组 URI（tp-b5）：后续实例的 `Open` 与首启文件参数走同一入口。
    fn on_open(
        &mut self,
        _uris: Vec<String>,
        _platform_data: kanesumi_platform::app::lifecycle::PlatformData,
    ) {
    }

    /// 应用是否正在等一个激活令牌（tp-b5b）。外壳每帧检查，有输入 serial 时发请求。
    fn wants_activation_token(&mut self) -> bool {
        false
    }

    /// 令牌已生成（tp-b5b）：应用拿它经 `XDG_ACTIVATION_TOKEN` / 门户交给被拉起方。
    fn on_activation_token(&mut self, _token: String) {}

    /// 另一个进程调用 `ActivateAction`（tp-b5b）：返回是否已处理。
    /// 未处理的由外壳写一行日志并丢弃，不做隐式兜底。
    fn on_activate_action(
        &mut self,
        _name: String,
        _params: Vec<kanesumi_platform::app::lifecycle::ActionParam>,
        _platform_data: kanesumi_platform::app::lifecycle::PlatformData,
    ) -> bool {
        false
    }


    /// 指针在内容区的语义形状（默认箭头）。外壳只在变化时下发。
    fn cursor_kind(&self, _pos: Point) -> CursorKind {
        CursorKind::Default
    }

    /// 运行时窗口标题。`None` = 沿用 [`AppConfig::title`]。
    fn window_title(&self) -> Option<String> {
        None
    }

    /// 窗口尺寸约束。`None` = 不改（启动时的 `AppConfig` 约束保留）。
    fn window_size_limits(&self) -> Option<WindowSizeLimits> {
        None
    }

    /// 请求的窗口状态。返回 `Some(..)` 且与上次不同才会下发一次；`None` = 不请求。
    fn window_state_request(&self) -> Option<WindowStateRequest> {
        None
    }

    /// 单向最小化请求（xdg 没有「取消最小化」）。返回 true 时外壳下发一次并清空。
    fn take_minimize_request(&mut self) -> bool {
        false
    }

    /// 合成器 configure 后的窗口状态回报（已去重：同一状态只回调一次）。
    fn on_window_state(&mut self, _state: WindowState) {}

    /// 请求的动态高度（layer-shell 角色）。返回 `Some(h)` 表示 App 希望表面变为
    /// 该高度（如 TopBar 展开面板）；`None` = 固定 `AppConfig.height`。
    /// 外壳每帧比对后经 wlr-layer-shell `set_size` 提交并**立即生效**（不等 configure
    /// 往返，参旧 topbar.rs `set_height` 模式）；合成器按 cached_state.size.h 扩大命中
    /// 与渲染区域（参 Ether compositor input/pointer.rs `topbar_height`）。
    fn preferred_height(&self) -> Option<f32> {
        None
    }

    /// dk3-perf：最近一次 `update` 里主树 tick 的墙钟（毫秒）。
    ///
    /// 只用于分段计时：tick 与出帧在同一主线程，Dock 的下一帧会被它推迟，
    /// 尖峰必须能把这段算进去。不实现 = 0（旧行为）。
    fn last_tick_ms(&self) -> f32 {
        0.0
    }

    /// dk3-perf：最近一次 `update` 里第 `index` 个浮层 tick 的墙钟（毫秒）。
    fn last_floating_tick_ms(&self, _index: usize) -> f32 {
        0.0
    }

    /// 浮层表面列表（与主表面解耦的独立 layer-shell surface）。
    /// 外壳启动时为每个浮层创建 surface + 渲染器（透明底），每帧按 `render_floating`
    /// 产出 Scene。面板关闭时 App 应渲染空 Scene（透明不可见）。
    fn floating_layers(&self) -> Vec<FloatingLayer> {
        Vec::new()
    }

    /// 浮层 `index` 是否可见。false → 外壳不渲染该浮层（表面空闲，不请求 frame）。
    /// 默认 true（面板常驻渲染）；Launcher 用此控制开/合（配合 floating_height）。
    fn floating_visible(&self, _index: usize) -> bool {
        true
    }

    /// 浮层 `index` 是否仍需重绘（有动画 / 内容脏）。
    ///
    /// 返回 `false` 时外壳停止请求该浮层的 frame callback（表面空闲，零 CPU）。
    /// 浮层动画由主表面 `update` 推进，动画跑完即可停（对称主表面 `needs_redraw`）。
    /// 默认 `true`（保守：每帧重绘，行为同旧版）。
    fn floating_needs_redraw(&self, _index: usize) -> bool {
        true
    }

    /// 渲染第 `index` 个浮层表面。`size` 为该表面逻辑尺寸（configure 后有效）。
    fn render_floating(&mut self, _engine: &TextEngine, _index: usize, _size: Size) -> Scene {
        Scene::default()
    }

    /// 浮层表面输入事件（指针坐标 = 该表面本地逻辑坐标）。外壳按指针所在表面路由。
    fn floating_input(&mut self, _index: usize, _event: InputEvent) {}

    /// 第 `index` 个浮层上一次 `render_floating` 的损伤（`None` = 整幅）。外壳据此局部光栅。
    /// 默认 `None`：旧 App 每帧整幅，行为不变。
    fn floating_damage(&mut self, _index: usize) -> Option<Rect> {
        None
    }

    /// 外壳通知：第 `index` 个浮层下一帧须整幅（重新显示 / 尺寸变化 / 光栅器新建）。
    fn floating_full_repaint(&mut self, _index: usize) {}

    /// 浮层请求高度（动态显示/收起）。返回 0 = 收起（表面高度 0，无命中无渲染）。
    /// 外壳每帧比对后经 `set_size` 立即生效（参主表面 `preferred_height` 同款机制）。
    fn floating_height(&self, _index: usize) -> f32 {
        0.0
    }

    // ── 子弹层（xdg_popup）。参 Ether docs/POPUP_PLAN.md ─────────────────────

    /// 外壳告知子弹层可用，`bounds` = 弹层放置区（主表面局部坐标，通常为整个输出）。
    /// 返回 true = App 之后经 [`App::popups`] 申报弹层；默认 false（弹层留在主表面内）。
    /// 放置区变化时会再次调用。
    fn enable_popups(&mut self, _bounds: Rect) -> bool {
        false
    }

    /// 当前应显示的子弹层（自底向上）。外壳每迭代比对，增删表面。
    fn popups(&self) -> Vec<PopupRequest> {
        Vec::new()
    }

    /// 该弹层内容是否变了（外壳据此重画其表面）。
    fn popup_needs_redraw(&self, _key: u64) -> bool {
        false
    }

    /// 弹层表面本帧的损伤（逻辑像素，相对弹层原点）。与主表面 `damage_hint` 同语义：
    /// `None` = 整幅（首帧 / 尺寸变化 / App 不做局部渲染）；零面积 = 本帧什么都没变
    ///（外壳跳过光栅与提交）。
    ///
    /// **调用时机：外壳先调 [`App::render_popup`]，再调本方法** —— 这样 App 可以拿本帧
    /// Scene 与上一帧的差异回答「变了哪一块」（元素树外壳的 `scene_damage` 即如此；
    /// 整块自绘的弹层根不这样算，就只能退回整幅）。缺省 `None` 保住既有整幅语义。
    /// 参 docs/research/tb_card_perf/README.md。
    fn popup_damage(&mut self, _key: u64) -> Option<Rect> {
        None
    }

    /// 画弹层（Scene 以弹层左上为原点，`size` = 弹层尺寸）。
    fn render_popup(&mut self, _engine: &TextEngine, _key: u64, _size: Size) -> Scene {
        Scene::default()
    }

    /// 弹层表面上的输入（坐标为弹层局部）。
    fn popup_input(&mut self, _key: u64, _event: InputEvent) {}

    /// 合成器关闭了弹层（点外部 / 抓取被夺）。
    fn popup_dismissed(&mut self, _key: u64) {}

    /// 弹层表面动画结束（`PopupRequest::exit` 播完 / 被打断 / 合成器不支持图层动画而直接到终值）。
    ///
    /// 收到后弹层表面的使命就结束了：树可以摘掉该弹层，外壳下一轮 `popups()` 比对时销毁表面。
    fn popup_motion_done(&mut self, _key: u64) {}

    /// 每帧 tick。`dt` 单位为秒（外壳从 frame callback 计算，参 PLAN.md §4.2 合成器时钟）。
    ///
    /// `dt` 已由外壳**限幅**（≤50ms，防挂起恢复后的巨大步长打爆非动画逻辑）。需要按真实
    /// 墙钟推进动画的实现应改用 [`App::advance_clock`]（元素树 `TreeHost` 即如此）。
    fn update(&mut self, _dt: f64) {}

    /// 把本迭代**真实经过时间**（秒，**未限幅**）交给动画时钟（参 ELEMENT_TREE §帧调度）。
    ///
    /// 外壳在 `update` 之前调用。元素树实现用它累积 `Tree::frame` 的动画 dt —— 动画按
    /// `(now - start) / duration` 求值，一次卡顿 120ms 也会一次走完，不被 50ms 限幅拖长。
    /// 非动画逻辑仍走 `update` 的限幅 dt。默认空实现（旧 App 行为不变）。
    fn advance_clock(&mut self, _dt: f64) {}

    /// 下一次需要唤醒的时刻（秒，自现在起）—— 主循环据此安排事件循环超时（参 [`crate::idle`]）。
    ///
    /// 返回 `Some(secs)`：`secs` 秒后必须再跑一次 `step`（定时器 / 光标闪烁等低频唤醒）。
    /// 默认 `None` = 无定时唤醒，空闲可阻塞到下一个输入 / frame 回调（动画仍由
    /// `needs_redraw()` 走 16ms 帧兜底）。元素树实现（`TreeHost`）取树中最近的定时器。
    fn next_wake_hint(&self) -> Option<f64> {
        None
    }

    /// 空闲轮询间隔：App 是否依赖「定期跑一次 `update`」来排干它自己轮询的通道。
    ///
    /// 缺省 `Some(IDLE_MAX = 50ms)`：保持所有既有消费方的行为一字不变 —— 应用在
    /// `update` 里用 `try_recv` 轮询非 Wayland 通道（后台线程队列、套接字、系统状态）时，
    /// 没有事件唤醒也能在 50ms 内被排干。
    ///
    /// 返回 `None` = **声明本应用不需要空闲轮询**：主循环可以一直阻塞到下一个 Wayland
    /// 事件 / 定时器 / [`crate::wake::request`]。外部线程真有事要说时先入队再调
    /// `wake::request()` 即可（全局应用菜单的点击命令已按这条走）。
    /// 静置 CPU 从「每秒 20 次轻量 step」降到 0（参 docs/elegance/tasks/pf-7）。
    fn idle_poll(&self) -> Option<std::time::Duration> {
        Some(crate::idle::IDLE_MAX)
    }

    /// 本帧是否有需要呈现的状态变化（「内容脏了吗」；TOPBAR_RENDER_REFACTOR §4.6 I-3）。
    ///
    /// 契约变更（2026-08-16）：语义从「恒 true / 每帧画」改为**脏标记消费前查询**：
    /// - App 在 `update()` / `handle_input()` 中置位自身脏标记（时钟变化 / hover /
    ///   press / 面板开合 / 菜单打开 / 动画推进中等）；
    /// - **App 在 `render()` 末尾清除脏标记**（render 与 commit 一一对应）；
    /// - 返回 true → 外壳置主表面 dirty → 渲染 + commit（静止时零提交）；
    /// - 动画推进中（Progress/SpringAnim 未稳态）应返回 true，外壳以 frame 回调
    ///   作 vsync 提示逐帧渲染（回调丢失有 16ms 超时兜底，绝不冻结）。
    ///
    /// 默认 `false`（S3 按需重绘：静止时零提交）。App 应在 update/handle_input
    /// 置位自身脏标记（动画推进 / 交互），并在 `render()` 末尾清除。
    fn needs_redraw(&self) -> bool {
        false
    }

    /// 合成图层（G3-b）：外壳每帧取走 App 积累的图层命令并执行。默认无图层。
    /// 参 `crate::layers` 与 Ether docs/GPU_COMPOSITION_PLAN.md G3。
    fn take_layer_commands(&mut self) -> Vec<crate::layers::LayerCommand> {
        Vec::new()
    }

    /// 合成器回报图层动画完成 / 打断，或声明不支持合成图层。
    fn on_layer_event(&mut self, _event: crate::layers::LayerEvent) {}

    /// Tab / Shift+Tab 焦点推进（框架统一路由）。
    ///
    /// 外壳在 Tab 按下、且 IME 未接管键盘时先调用本方法：
    /// 返回 `true` = 已消费（不再投递 `KeyPressed`）；返回 `false`（默认）= 保持旧行为，
    /// 照常投递 `KeyPressed { key: Tab }`。
    ///
    /// 典型实现：转发给 [`kanesumi_controls::focus::FocusRing::focus_next`] 并置脏重绘。
    /// 这是「纯键盘不可用」与「两个控件同时亮焦点环」的系统性解法 —— 焦点环是全局唯一真源。
    fn focus_move(&mut self, _backward: bool) -> bool {
        false
    }

    /// 本表面「运动语义」签名（S1 输入门控）。
    ///
    /// 返回 `Some(sig)`：外壳在「指针纯 Move + 无按键」事件路由前后比对该签名；
    /// 签名未变 → 不置脏（不再每次 move 都触发整帧重绘 —— 菜单/普通悬停即刻性）。
    /// 签名应涵盖本 App 内所有「悬停会改变视觉」的状态（悬停目标、菜单悬停项、
    /// 列表悬停行、页签 hover 等），**不得包含指针坐标本身**（否则永远变化）。
    /// 返回 `None`（默认）：保持旧行为（每次 Move 都置脏），简单应用无需实现。
    fn hover_signature(&self) -> Option<u64> {
        None
    }

    /// 本帧发生了**局部**变化的矩形（S4 CpuRenderer 损坏区域重绘）。
    ///
    /// 返回 `Some(rect)`：外壳经 CPU 光栅化时只清/绘该区域（其余像素保留上帧）；
    /// 返回 `None`：全量重绘。**契约：rect 必须覆盖本帧全部变化**（含旧位置
    /// + 新位置），存在位置外变化时返回 `None`（保守兜底）。静止/未知 → None。
    ///
    /// 建议在 `handle_input` 置位、随脏标记一并清除（App 无法感知外壳消费时机，
    /// 可靠性要求：仅在「本帧仅此一处变化」时提供）。
    fn damage_hint(&mut self) -> Option<Rect> {
        None
    }

    /// 外壳通知：主表面走 CPU 局部光栅（只重画 damage 区），App 可按 damage 剔除绘制。
    /// wgpu 直出等整幅消费方不调用（默认关）。参 kanesumi-element `Tree::set_damage_cull`。
    fn set_damage_cull(&mut self, _on: bool) {}

    /// 表面键盘焦点变化回调。`focused=false` 时 App 应关闭弹层（右键菜单/对话框等），
    /// 避免「失焦残留」（参 CONTEXT_MENU_SPEC §Ⅵ LightDismiss 之外的应用侧关闭路径）。
    /// 外壳在 wl_keyboard enter/leave 时调用。
    fn focus_changed(&mut self, _focused: bool) {}

    /// 是否请求关闭表面（窗口/进程退出）。App 置 true（如文件选择器点选完成交付结果后），
    /// 外壳每帧轮询 → 置 running=false → 主循环退出（进程正常收尾）。
    fn should_close(&self) -> bool {
        false
    }

    /// 输入事件（指针位置为表面本地逻辑坐标）。控件命中测试由 App 负责（参 HANDOVER §2 输入层）。
    fn handle_input(&mut self, _event: InputEvent) {}

    /// 外壳告知「主表面坐标 ↔ 内容坐标」的偏移（CSD 外框内缩的原点）。
    ///
    /// 外壳的指针 / IME / 弹层 / 拖放换算都在 `client_chrome` 一处完成；App 自己申报
    /// 坐标的通道（目前是无障碍快照的 bounds）要自己补这个偏移。服务端装饰与浮层表面
    /// 偏移恒为 (0,0)，默认实现即空操作（tp-a2d §设计 3–4）。
    fn set_content_origin(&mut self, _origin: Point) {}

    /// 外壳内部：树宿主的标题栏桥（tb-1）。**不是应用 API**，应用不要实现。
    ///
    /// 缺省 `None` = 不参与标题栏延伸（旧 `App` 行为不变）。参 [`TreeChromeBridge`]。
    #[doc(hidden)]
    fn tree_chrome_bridge(&mut self) -> Option<&mut dyn TreeChromeBridge> {
        None
    }

    /// IME 焦点上下文。返回 `Some(ImeContext)` = 当前有文本输入焦点（TextBox/PasswordBox 等），
    /// 外壳据此 enable text-input 并灌周边文本/光标矩形；`None` = 无 IME（默认）。
    fn ime_focus(&self) -> Option<ImeContext> {
        None
    }

    /// 是否作为 IME 引擎宿主（`zwp_input_method_v2` 引擎侧）。`true` 时外壳绑定
    /// `zwp_input_method_manager_v2` + `grab_keyboard`，把合成器转发的按键经
    /// `ime_engine_key` 投递给本 App，并把 `ime_engine_preedit`/`ime_engine_commit`
    /// 回传上屏。仅 Ceyboard（Candidate 角色）返回 true。
    fn ime_engine_host(&self) -> bool {
        false
    }

    /// 引擎宿主：处理一个按键（来自 `zwp_input_method_keyboard_grab_v2` 的 key 事件，
    /// 已由外壳经 xkbcommon 语义化为 [`Key`] + 修饰键）。引擎内部更新组合态。
    /// `modifiers` 供引擎宿主处理组合键（如 Ctrl+Space 切中英）。
    /// **返回 `true` = 引擎消费了该键**（不重放）；`false` = 未消费，外壳经
    /// `zwp_virtual_keyboard_v1` 重放给焦点客户端（fcitx5 同款透传策略，
    /// arrow/backspace/Home 等导航键须透传，否则焦点应用收不到）。参 CEYBOARD_SPEC §Ⅴ。
    fn ime_engine_key(&mut self, _key: Key, _modifiers: Modifiers) -> bool {
        false
    }

    /// 引擎宿主：处理一个按键**松开**（来自 `zwp_input_method_keyboard_grab_v2` 的 key
    /// release 事件，已语义化）。默认空实现。仅「Shift 点按在松开时判定」需要它
    /// （按住期间无其它键、且按住 < 300 ms 才切中英，参 docs/IME_PLAN.md §Ⅱ-2）。
    /// 返回值当前被外壳忽略；默认 `false` = 未消费。松开事件一律不重放。
    fn ime_engine_key_release(&mut self, _key: Key, _modifiers: Modifiers) -> bool {
        false
    }

    /// 引擎宿主：抓取键盘下发重复参数（`zwp_input_method_keyboard_grab_v2.repeat_info` 的
    /// rate/delay，单位次每秒 / 毫秒；rate 0 = 关闭）。消费键的客户端重复据此调度。
    /// 仅 Ceyboard 关心，默认空实现。
    fn ime_engine_repeat_info(&mut self, _rate: u32, _delay: u32) {}

    /// 引擎宿主：当前组合态 preedit（拼音串）及光标字节偏移。
    /// 返回 `(preedit, cursor_byte)`；空串 = 无组合态。
    fn ime_engine_preedit(&self) -> (String, Option<usize>) {
        (String::new(), None)
    }

    /// 引擎宿主：取走待提交文本（选词/空格/回车后引擎产出的 commit）。
    /// 返回 `Some(text)` = 上屏；`None` = 无待提交。
    fn ime_engine_take_commit(&mut self) -> Option<String> {
        None
    }

    /// 引擎宿主：取走待删除的周边字节数（退格等）。返回 `(before, after)`。
    fn ime_engine_take_delete(&mut self) -> (u32, u32) {
        (0, 0)
    }

    /// 引擎宿主：候选窗 popup surface 的 Scene（画在 `zwp_input_popup_surface_v2` 上，
    /// 合成器渲染到 Layer 6 Overlay 并跟随光标）。空 Scene = 不显示候选窗。
    fn ime_engine_popup_scene(&mut self, engine: &TextEngine) -> kanesumi_canvas::Scene {
        let _ = engine;
        kanesumi_canvas::Scene::default()
    }

    /// 引擎宿主：候选窗 popup surface 尺寸（逻辑像素，0×0 = 不显示）。
    /// 合成器据 popup 内容渲染；本值供外壳创建/调整 surface。
    fn ime_engine_popup_size(&self) -> (f32, f32) {
        (0.0, 0.0)
    }

    /// 既有平台释放候选窗表面后的维护通知。默认无动作，旧 App 实现保持兼容。
    /// TreeHost 用于撤下无障碍候选；不改动引擎状态。参 A11Y_SURFACES.md。
    fn ime_engine_popup_hidden(&mut self) {}

    /// 全局应用菜单声明。返回 `Some(tree)` = 启用 AppMenu —— 外壳（Linux）自动完成
    /// com.canonical.dbusmenu 服务 + org_kde_kwin_appmenu Wayland 绑定 +
    /// com.canonical.AppMenu.Registrar 兜底注册（参 appmenu 模块）；`None` = 无全局菜单。
    /// 点击事件经 `on_menu_command(id)` 路由回应用。
    fn app_menu(&self) -> Option<MenuTree> {
        None
    }

    /// 全局菜单点击回调。`id` = MenuItem::id。外壳在主线程每帧排干命令通道后调用。
    fn on_menu_command(&mut self, _id: i32) {}

    /// 全局菜单句柄注入（外壳安装 AppMenu 后调用一次）。App 保存句柄用于运行时
    /// 更新菜单勾选 / 结构（`AppMenuHandle::set_check` / `update_tree`，主题切换等）。
    fn set_appmenu_handle(&mut self, _handle: AppMenuHandle) {}

    /// 解码完成通知（参 SMOOTHNESS_PLAN §Ⅲ-3、裁定 §122）。元素树实现（`TreeHost`）将键转交树。
    fn on_decode_ready(&mut self, _keys: &[kanesumi_canvas::decode::DecodeKey]) {}

    /// 右键菜单内容。`(x, y)` 为表面本地逻辑坐标（右键**释放**点，正典 §Ⅱ/§Ⅵ：
    /// `WM_CONTEXTMENU` —— harness 在右键释放时来取，按下照常投递 `handle_input`）。
    /// 返回 `Some(items)` = harness 接管右键路由，在指针位置弹出右键菜单（该右键
    /// 事件不再投递 `handle_input`）；`None` = 无右键菜单，事件照常投递（默认）。
    /// `&mut self`：App 可在返回菜单前更新目标状态（如文件浏览器右键先选中命中项）。
    /// 参 CONTEXT_MENU_SPEC §Ⅵ。
    fn context_menu(&mut self, _x: f32, _y: f32) -> Option<Vec<kanesumi_controls::MenuItem>> {
        None
    }

    /// 右键菜单项点击回调。`path` 为命令路径：顶层 = `[i]`；级联 = `[parent, child]`。
    /// App 据此执行对应命令。参 CONTEXT_MENU_SPEC §Ⅵ。
    fn on_context_command(&mut self, _path: &[usize]) {}

    /// 右键菜单改由**树弹层**承载（E4 菜单族入树，n1104-e4 步骤 3）。返回 `true` =
    /// App 已把菜单开进自己的元素树覆盖层（弹层表面由外壳承载，矮表面不再被裁剪）；
    /// `false`（默认）= App 没有树，外壳退回旧叠加渲染路径（`ContextMenuState`，
    /// E5 前保留）。`TreeHost` 实现本钩子；应用调用面不变。
    fn open_context_popup(
        &mut self,
        _items: Vec<kanesumi_controls::MenuItem>,
        _x: f32,
        _y: f32,
    ) -> bool {
        false
    }

    /// 渲染一帧：把当前状态解析为绘制命令。
    /// `engine` 为外壳注入的 TextEngine（排版唯一真源），App 用它量测文本、外壳用它光栅化。
    fn render(&mut self, engine: &TextEngine, size: Size) -> Scene;

    /// 渲染到复用缓冲（egui PaintList 思路）：App 覆写可每帧 `out.commands.clear()`
    /// 复用 Vec 容量（避免每帧重分配），并可省去 Scene 的克隆（memo 直接就地重建）。
    /// 默认委托 `render`（按值返回，行为不变）；外壳优先调用本方法。
    /// 参 egui `ShapeList`/iced `Cache` 的帧缓冲复用模式。
    fn render_into(&mut self, engine: &TextEngine, size: Size, out: &mut Scene) {
        *out = self.render(engine, size);
    }

    // ── 一帧分段计时（诊断口，缺省关） ─────────────────────────────────────────

    /// 开关元素树的一帧分段计时（量测 / 排布 / 绘制 / 拼接）。
    ///
    /// 缺省关：关闭时元素树热路径不新增一次取时（参 docs/ELEMENT_TREE.md §Ⅴ-bis）。
    /// 有元素树的外壳（`TreeHost`）覆写本钩子；旧式 `App` 无树，保持空实现。
    fn set_frame_phases(&mut self, _on: bool) {}

    /// 取走主表面最近一帧的分段耗时。未开计时 / 无树 → `None`。
    fn take_frame_phases(&mut self) -> Option<kanesumi_element::FramePhases> {
        None
    }

    /// 取走第 `index` 个浮层最近一帧的分段耗时。未开计时 / 无此浮层 → `None`。
    fn take_floating_frame_phases(&mut self, _index: usize) -> Option<kanesumi_element::FramePhases> {
        None
    }

    // ── panic 上下文（诊断口，只在出错后取一次） ───────────────────────────────

    /// 错误边界捕获 panic 后要写进结构化日志的上下文：最近一次命中的元素路径 + 最近
    /// 一帧的命令摘要。参 BEHAVIOR_CORPUS §一-1。
    ///
    /// **只在 panic 之后调用**，所以实现里可以自由分配字符串；稳态帧一次都不走。
    /// 默认空（旧式 `App` 没有元素树）。
    fn panic_context(&self) -> crate::errors::PanicContext {
        crate::errors::PanicContext::default()
    }

    // ── 锁屏表面（session_lock 外壳；非锁屏应用用默认实现，行为不变） ──────────

    /// 渲染锁屏表面。`primary=false` 的输出只需画背板（其余输出不画完整界面）。
    /// 默认委托 [`App::render`]（非锁屏应用无影响）。参 docs/LOCKSCREEN_DESIGN.md §Ⅳ。
    fn render_lock(&mut self, engine: &TextEngine, size: Size, _primary: bool) -> Scene {
        self.render(engine, size)
    }

    /// 锁屏外壳事件（锁确认 / 拒绝 / 输出增删）。
    fn on_lock_event(&mut self, _event: LockEvent) {}

    /// 应用请求解锁（认证成功）。锁屏外壳据此发 `unlock_and_destroy` → roundtrip → 退出。
    /// **认证成功前必须返回 false**（安全不变量：绝不提前解锁）。默认 false。
    fn lock_unlock_requested(&self) -> bool {
        false
    }

    /// 大写锁定状态变化（锁屏状态行提示用）。默认忽略。
    fn lock_caps_lock_changed(&mut self, _caps: bool) {}
}

/// harness `Key` → 控件层 `TextInputKey` 转换（TextBox 等文本控件路由用）。
///
/// **契约：仅做键身份（identity）映射，不处理修饰键。** 修饰键状态由宿主在调用处
/// 自行维护并组合，`key_to_text_input` 完全不感知 Shift/Ctrl/Alt/Super。典型模式：
///
/// - **Shift + 方向 = 选区扩展**：宿主检测 Shift 按下，把
///   `TextField::move_left/right/…` 的 `select=true` 传下去。
/// - **Ctrl + A / Ctrl + C / Ctrl + Z / Ctrl + V**：宿主检测 Ctrl，不走本函数，
///   直接调 `TextField::select_all` / `copy` / `undo` / `insert`。
/// - **Ctrl + Home/End = 跳到首/尾字符**：同上，由宿主组合。
///
/// 键身份来自 wl_keyboard 经 xkbcommon 语义化后的 keysym，已考虑键盘布局
/// （Dvorak / QWERTY / IME latin），不受物理 scancode 影响。
///
/// `Unknown` / 无法映射的键 → `None`（宿主可不消费）。
pub fn key_to_text_input(key: Key) -> Option<kanesumi_controls::TextInputKey> {
    use kanesumi_controls::TextInputKey as K;
    match key {
        Key::Char(c) => Some(K::Char(c)),
        Key::Space => Some(K::Char(' ')),
        Key::Enter => Some(K::Enter),
        Key::Backspace => Some(K::Backspace),
        Key::Escape => Some(K::Escape),
        Key::Tab => Some(K::Tab),
        Key::Left => Some(K::Left),
        Key::Right => Some(K::Right),
        Key::Up => Some(K::Up),
        Key::Down => Some(K::Down),
        Key::Home => Some(K::Home),
        Key::End => Some(K::End),
        Key::Delete => Some(K::Delete),
        Key::Insert | Key::PageUp | Key::PageDown | Key::F(_) => None,
        Key::Unknown(_) => None,
        // 未知键不映射为编辑命令（行为不变）。
        _ => None,
    }
}

/// IME 使能动作 —— `compute_ime_action` 的产物（幂等 reconcile 的决策核心，
/// 参 IME_WIRING_PLAN 阶段 D）。纯逻辑，无 Wayland 依赖，跨平台可测。
///
/// 加 `#[non_exhaustive]`：IME 状态机可能新增「保持 / 重灌上下文」类动作，
/// 下游穷举须留通配（参 reports/tp-d4-final.md F6）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImeAction {
    /// 表面持键盘焦点 + App 有文本输入焦点 → enable + 灌上下文。
    Enable,
    /// 任一焦点缺失 → disable。
    Disable,
}

/// 幂等决策：根据当前期望（`focus_surface && focus_control`）与已发送状态比较，
/// 返回需要执行的动作。**只在状态翻转时返回动作**（不翻转 = None，无协议流量）。
pub fn compute_ime_action(
    focus_surface: bool,
    focus_control: bool,
    currently_enabled: bool,
) -> Option<ImeAction> {
    let want = focus_surface && focus_control;
    if want == currently_enabled {
        None
    } else if want {
        Some(ImeAction::Enable)
    } else {
        Some(ImeAction::Disable)
    }
}

/// 一帧待应用 IME 事件批 —— done 事件到达前累积的 pending 状态。
/// 协议批次 = 一帧内 Preedit/Commit/DeleteSurrounding 的积压，`done` 触发应用。
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct PendingImeBatch {
    pub preedit: Option<String>,
    pub cursor_begin: i32,
    pub cursor_end: i32,
    pub commit: Option<String>,
    pub delete_before: u32,
    pub delete_after: u32,
}

impl PendingImeBatch {
    /// 按协议 done 序列展开为 InputEvent 流：`DeleteSurrounding → Commit → Preedit`
    /// （参 text-input-unstable-v3 done 事件说明）。空字段不产生事件；
    /// 空 preedit 产生 `Preedit { text: "", … }`（= 清除组合态）。
    pub fn apply(&self) -> Vec<InputEvent> {
        let mut out = Vec::new();
        if self.delete_before > 0 || self.delete_after > 0 {
            out.push(InputEvent::DeleteSurrounding {
                before_bytes: self.delete_before,
                after_bytes: self.delete_after,
            });
        }
        if let Some(text) = &self.commit
            && !text.is_empty()
        {
            out.push(InputEvent::Commit { text: text.clone() });
        }
        if let Some(text) = &self.preedit {
            // cursor_begin = -1（隐藏光标）→ None；否则取 begin 字节。
            let cursor_byte = if self.cursor_begin >= 0 {
                Some(self.cursor_begin as usize)
            } else {
                None
            };
            out.push(InputEvent::Preedit {
                text: text.clone(),
                cursor_byte,
            });
        }
        out
    }

    /// done 应用：**一律**展开事件流（stale 也照常应用，参 text-input-v3 与
    /// `docs/STATE_2026-10-13.md` §Ⅳ），并标明 serial 是否匹配；只有匹配才可回灌 IME 上下文。
    pub fn apply_done(&self, serial: u32, current_serial: u32) -> ImeDoneOutcome {
        ImeDoneOutcome {
            events: self.apply(),
            serial_matched: serial == current_serial,
        }
    }
}

/// `PendingImeBatch::apply_done` 的结果。
///
/// text-input-v3 规定：serial 不等的 done **仍须照常应用**变更，只是不改 current state
/// （GTK `gtk_im_context_wayland` / Qt `zwp_text_input_v3_done` 均如此实现）。旧实现把 stale
/// 整批丢弃，是 2026-10-13 四组对照实测的 IME 英文档丢字主因（`docs/STATE_2026-10-13.md` §Ⅳ）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ImeDoneOutcome {
    /// 协议 done 展开的输入事件，stale 同样照常展开。
    pub events: Vec<InputEvent>,
    /// `serial == current_serial`；false = stale，不得回灌 IME 上下文。
    pub serial_matched: bool,
}

/// IME 上下文回灌门 —— stale done 后延后回灌，下一次匹配 done 后补做。
///
/// 为什么 stale 后不能立刻回灌：回灌 = `push_ime_context` + `commit`，会把本地 serial 抢进，
/// 让同一队列中仍在途的重复 commit 被对端判 stale，反而放大丢字（2026-10-13 四组对照）。
/// enable / disable 翻转由 `compute_ime_action` 独立决定，不经此门（任务书补充 2026-10-13 设计 2）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ImeReconcileGate {
    pending: bool,
}

impl ImeReconcileGate {
    /// done 到达后的决策：返回是否应立刻回灌上下文；stale → 记待回灌标志并返回 false。
    pub fn after_done(&mut self, serial_matched: bool) -> bool {
        self.pending = !serial_matched;
        serial_matched
    }

    /// 是否有 stale done 留下的待回灌（下一次匹配 done 会清掉）。
    pub fn pending(&self) -> bool {
        self.pending
    }

    /// 使能翻转先解除旧批次的等待；普通更新须等匹配的 done。
    pub fn allows_context_update(&mut self, action: Option<ImeAction>) -> bool {
        if action.is_some() {
            self.pending = false;
        }
        !self.pending
    }
}

/// 双击检测器 —— 定义在元素树（`kanesumi_element::interaction::ClickTracker`）。
///
/// 双击窗口（500 ms / 4×4 px）是交互正典的数值，框架与应用不能各写一份；本仓只重导出，
/// 既有 `App` / `ClickTracker` 调用点不变（参 INTERACTION_CANON §Ⅱ）。
pub use kanesumi_element::interaction::ClickTracker;

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_core::InteractionSettings;

    #[test]
    fn key_maps_to_text_input() {
        assert_eq!(
            key_to_text_input(Key::Char('a')),
            Some(kanesumi_controls::TextInputKey::Char('a'))
        );
        assert_eq!(
            key_to_text_input(Key::Backspace),
            Some(kanesumi_controls::TextInputKey::Backspace)
        );
        assert_eq!(
            key_to_text_input(Key::Up),
            Some(kanesumi_controls::TextInputKey::Up)
        );
        assert_eq!(key_to_text_input(Key::Unknown(0x00ff)), None);
    }

    #[test]
    fn compute_ime_action_only_flips_on_change() {
        // 期望 = focus_surface && focus_control
        assert_eq!(
            compute_ime_action(true, true, false),
            Some(ImeAction::Enable),
            "两焦点齐 → enable"
        );
        assert_eq!(
            compute_ime_action(true, true, true),
            None,
            "已 enable 且仍期望 → 幂等无动作"
        );
        assert_eq!(
            compute_ime_action(true, false, true),
            Some(ImeAction::Disable),
            "控件失焦 → disable"
        );
        assert_eq!(
            compute_ime_action(false, true, true),
            Some(ImeAction::Disable),
            "表面离开 → disable"
        );
        assert_eq!(
            compute_ime_action(false, false, false),
            None,
            "已 disable → 幂等无动作"
        );
    }

    #[test]
    fn pending_batch_applies_in_protocol_order() {
        let b = PendingImeBatch {
            preedit: Some("nǐ".into()),
            cursor_begin: 3,
            cursor_end: 3,
            commit: Some("你好".into()),
            delete_before: 3,
            delete_after: 6,
        };
        let events = b.apply_done(0, 1).events;
        assert!(matches!(
            events[0],
            InputEvent::DeleteSurrounding {
                before_bytes: 3,
                after_bytes: 6
            }
        ));
        assert!(matches!(&events[1], InputEvent::Commit { text } if text == "你好"));
        assert!(
            matches!(&events[2], InputEvent::Preedit { text, cursor_byte } if text == "nǐ" && *cursor_byte == Some(3))
        );
    }

    #[test]
    fn pending_batch_stale_serial_is_applied_without_state_match() {
        let b = PendingImeBatch {
            commit: Some("x".into()),
            ..Default::default()
        };
        let matched = b.apply_done(1, 1);
        assert!(matched.serial_matched);
        assert_eq!(matched.events.len(), 1, "匹配 serial 生效");
        let stale = b.apply_done(0, 1);
        assert!(!stale.serial_matched);
        assert_eq!(stale.events, matched.events, "stale 仍应用同一批文字");
        assert!(matches!(&stale.events[0], InputEvent::Commit { text } if text == "x"));
    }

    #[test]
    fn stale_done_defers_context_until_matching_done() {
        let mut gate = ImeReconcileGate::default();
        let mut sent_context = "old";
        assert!(!gate.after_done(false));
        assert!(gate.pending());
        for desired in ["x", "xy"] {
            if gate.allows_context_update(compute_ime_action(true, true, true)) {
                sent_context = desired;
            }
        }
        assert_eq!(sent_context, "old", "stale 后不回灌，也不提前更新已发送缓存");
        assert!(gate.after_done(true));
        if gate.allows_context_update(compute_ime_action(true, true, true)) {
            sent_context = "xy";
        }
        assert_eq!(sent_context, "xy", "下一匹配 done 补发最新上下文");
        assert!(!gate.pending());
    }

    #[test]
    fn ime_enable_and_disable_bypass_stale_context_gate() {
        let mut gate = ImeReconcileGate::default();
        for action in [compute_ime_action(true, true, false), compute_ime_action(false, true, true)] {
            assert!(!gate.after_done(false));
            assert!(gate.allows_context_update(action));
            assert!(!gate.pending(), "使能翻转清掉上一轮 stale 等待");
        }
    }

    #[test]
    fn pending_batch_empty_fields_produce_no_events() {
        let b = PendingImeBatch::default();
        assert!(b.apply().is_empty());
    }

    #[test]
    fn pending_batch_cursor_neg_one_is_hidden() {
        let b = PendingImeBatch {
            preedit: Some("ab".into()),
            cursor_begin: -1,
            cursor_end: -1,
            ..Default::default()
        };
        let events = b.apply();
        assert!(matches!(
            &events[0],
            InputEvent::Preedit {
                cursor_byte: None,
                ..
            }
        ));
    }

    #[test]
    fn pending_batch_empty_preedit_clears() {
        let b = PendingImeBatch {
            preedit: Some(String::new()),
            ..Default::default()
        };
        let events = b.apply();
        assert!(matches!(&events[0], InputEvent::Preedit { text, .. } if text.is_empty()));
    }

    #[test]
    fn modifiers_default_none() {
        let none = Modifiers::default();
        assert_eq!(none, Modifiers::NONE);
        assert!(!none.ctrl && !none.shift && !none.alt && !none.super_key);
    }

    #[test]
    fn modifiers_in_events() {
        let ctrl_shift = Modifiers {
            ctrl: true,
            shift: true,
            ..Modifiers::NONE
        };
        let ev = InputEvent::KeyPressed {
            key: Key::Char('c'),
            modifiers: ctrl_shift,
            repeat: false,
        };
        match ev {
            InputEvent::KeyPressed { key, modifiers, .. } => {
                assert_eq!(key, Key::Char('c'));
                assert!(modifiers.ctrl && modifiers.shift);
            }
            _ => panic!("类型不符"),
        }
    }

    // ── ClickTracker（双击检测） ────────────────────────────────────────────

    #[test]
    fn click_tracker_second_quick_press_is_double() {
        let mut t = ClickTracker::default();
        assert!(!t.record(PointerButton::Left, 10.0, 10.0, 1000));
        assert!(t.record(PointerButton::Left, 10.0, 10.0, 1100), "500ms 内同点同按钮 = 双击");
        // 常速双击（约 350ms）也必须成立。
        let mut t2 = ClickTracker::default();
        assert!(!t2.record(PointerButton::Left, 10.0, 10.0, 1000));
        assert!(t2.record(PointerButton::Left, 10.0, 10.0, 1350), "常速双击 350ms = 双击");
        // 复位后第三次快速点击重新计数（新单击）。
        assert!(!t.record(PointerButton::Left, 10.0, 10.0, 1200), "双击后复位，第三次为新单击");
    }

    #[test]
    fn click_tracker_slow_second_press_is_single() {
        let mut t = ClickTracker::default();
        assert!(!t.record(PointerButton::Left, 10.0, 10.0, 1000));
        assert!(!t.record(PointerButton::Left, 10.0, 10.0, 1600), ">500ms 不算双击");
    }

    #[test]
    fn click_tracker_move_resets_interval() {
        let mut t = ClickTracker::default();
        assert!(!t.record(PointerButton::Left, 10.0, 10.0, 1000));
        assert!(!t.record(PointerButton::Left, 30.0, 10.0, 1100), "位移 >4px 框不算双击");
    }

    /// 正典边界（参 INTERACTION_CANON §Ⅱ）：间隔 500 ms 内 / 外、位移 ±2 px 内 / 外。
    #[test]
    fn click_tracker_double_click_boundaries() {
        // 恰好 500 ms = 双击；501 ms = 单击。
        let mut t = ClickTracker::default();
        assert!(!t.record(PointerButton::Left, 10.0, 10.0, 1000));
        assert!(t.record(PointerButton::Left, 10.0, 10.0, 1500), "500ms 边界内");
        let mut t = ClickTracker::default();
        assert!(!t.record(PointerButton::Left, 10.0, 10.0, 1000));
        assert!(!t.record(PointerButton::Left, 10.0, 10.0, 1501), "500ms 边界外");

        // 恰好 ±2 px = 双击；2.5 px = 单击。
        let mut t = ClickTracker::default();
        assert!(!t.record(PointerButton::Left, 10.0, 10.0, 1000));
        assert!(t.record(PointerButton::Left, 12.0, 12.0, 1100), "±2px 边界内");
        let mut t = ClickTracker::default();
        assert!(!t.record(PointerButton::Left, 10.0, 10.0, 1000));
        assert!(!t.record(PointerButton::Left, 12.5, 10.0, 1100), "±2px 边界外");
    }

    /// `input.toml` 覆盖双击时长后，旧边界随之改变。
    #[test]
    fn click_tracker_honours_settings_override() {
        let mut t = ClickTracker::default();
        t.set_settings(InteractionSettings::default().with_double_click_ms(300));
        assert!(!t.record(PointerButton::Left, 10.0, 10.0, 1000));
        assert!(!t.record(PointerButton::Left, 10.0, 10.0, 1400), "400ms > 覆盖的 300ms");
        let mut t = ClickTracker::default();
        t.set_settings(InteractionSettings::default().with_double_click_ms(300));
        assert!(!t.record(PointerButton::Left, 10.0, 10.0, 1000));
        assert!(t.record(PointerButton::Left, 10.0, 10.0, 1300), "300ms 边界内");
    }

    #[test]
    fn click_tracker_different_button_is_single() {
        let mut t = ClickTracker::default();
        assert!(!t.record(PointerButton::Left, 10.0, 10.0, 1000));
        assert!(!t.record(PointerButton::Right, 10.0, 10.0, 1100), "不同按钮不算双击");
    }

    #[test]
    fn click_tracker_reset_clears() {
        let mut t = ClickTracker::default();
        assert!(!t.record(PointerButton::Left, 10.0, 10.0, 1000));
        t.reset();
        assert!(!t.record(PointerButton::Left, 10.0, 10.0, 1100), "离开表面后复位");
    }
}
