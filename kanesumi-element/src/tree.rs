// tree.rs —— 保留元素树本体。参 ELEMENT_TREE §Ⅲ~§Ⅵ。
//
// 一帧的顺序（`frame`）：动画 tick → 布局（只算脏子树，量测带缓存）→ 绘制（只重画脏节点，
// 逐节点命令缓存）→ 拼接 Scene + 产出损伤。输入在帧与帧之间到达，命中用的是**上一帧**
// 的布局产物 —— 正是用户眼睛看到的那一帧（画在哪就点在哪）。

use std::any::Any;
use std::time::Instant;

use kanesumi_anim::Animation;
use kanesumi_canvas::decode::{DecodeKey, Job};
use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, SceneCommand};
use kanesumi_core::{MetroTheme, Point, Rect, Size};

use crate::action::{ActionId, ActionRegistry};
use crate::scene_identity::{self, Phase, SceneCommandKey};
use crate::diagnostics;
use crate::event::{Event, Key, Modifiers, PointerButton, ScrollInput};
use crate::id::WidgetId;
use crate::interaction::{DismissCause, LONG_PRESS_MS, moved_beyond_tolerance};
use crate::layer::{
    LayerAnimSpec, LayerClipSpec, LayerInsets, LayerOp, LayerState, ScrollerRequest, ScrollerState,
};
use crate::ime::ImeContext;
use crate::transitions::{
    ActiveTransition, Edge, GatedAnim, GatedStart, PendingStart, Transition, TransitionParams,
    VisualAnim, visual_at_ms,
};
use crate::props::{Align, FocusGroupAxis, FocusGroupSpec, LayoutProps};
use crate::widget::{
    ArrangeCtx, ControlStates, EventCtx, MeasureCtx, PaintCtx, RealizeCtx, UpdateCtx, Widget,
};
use crate::widgets::{TOOLTIP_GAP, Tooltip};

/// 控件发给 App 的动作（控件自定义类型，App downcast）。
pub type Action = Box<dyn Any>;

/// 框架动作：弹层被轻触关闭（点外部 / Esc）。来源 id = 该弹层。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PopupDismissed;

/// 弹层相对锚点的方位（XAML `FlyoutPlacementMode` 的主方位）。放不下时翻到对侧。
///
/// 定义搬到 [`crate::placement`]（定位的唯一实现在这里消费它），树内外继续用
/// `kanesumi_element::PopupSide` 这个路径 —— 类型身份没变，只是搬了个家。
pub use crate::placement::PopupSide;

/// 弹层表面动画策略。参 `docs/FEEL_PLAN.md` §Ⅰ-2 / §Ⅰ-4、`transitions.rs`。
///
/// 动画施加在**弹层自己的表面**上（分离模式下 = 一个 xdg_popup），位移 / 不透明度交给合成器的
/// `ether_visual_v1` 按 vsync 推进：弹层内容一帧都不重画、不重新量测（参 ELEMENT_TREE「图层」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum PopupMotion {
    /// 入场 `PopIn` / 退场 `PopOut`：时长 / 位移 / 曲线取 `TransitionParams::POP_IN` / `POP_OUT`
    /// （UWP Flyout 一手源 300 ms / 150 ms，不得在此另立数值）。
    #[default]
    Default,
    /// 不动画：打开即到终值、关闭立即销毁。工具提示（`passthrough`）缺省用它 ——
    /// 提示是「跟随指针的即时反馈」，加动画只会拖后腿（参 INTERACTION_CANON §Ⅲ）。
    None,
}

/// 弹层表面动画计划（外壳每帧对每个打开的弹层取一次）。
///
/// 分工：元素树决定「播什么」（方位 → `Edge`、时长 / 曲线、中断接续的起点），外壳负责
/// 「怎么播」（把视觉量翻译成 `ether_visual_v1` 请求并发给合成器）。合成器不支持图层动画时
/// 外壳直接到终值并回调 [`Tree::on_popup_motion_done`]。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct PopupMotionPlan {
    /// 入场动画：首帧内容提交后起跑**一次**（外壳自己记「已起跑」，重复读不会重播）。
    /// 退场中为 `None`。
    pub enter: Option<VisualAnim>,
    /// 退场动画：`Some` = 该弹层正在退场，播完（或超时）后才真正移除节点。
    pub exit: Option<VisualAnim>,
    /// 退场已过毫秒（退场中才有意义；中断接续与诊断用）。
    pub exit_ms: f64,
}

impl PopupMotionPlan {
    /// 是否正在退场（外壳据此停投输入、起跑退场动画）。
    pub fn closing(&self) -> bool {
        self.exit.is_some()
    }
}

/// 只当容器用的控件类型名：锚点是它们时「锚点角色」没有信息量（`弹层:Border` 帮不了排障），
/// 改用面板自身类型名。参 `Tree::popup_motion_name`。
const GENERIC_CONTAINERS: [&str; 6] = ["Border", "Stack", "Row", "Column", "Scroll", "Overlay"];

/// 弹层动画 Done 丢失时的兜底余量（毫秒）：动画时长之外再多等这么久才强制收尾。
///
/// 存在的理由：合成器不支持 `ether_visual_v1`、或外壳漏回报 `Done` 时，弹层不能永久留在
/// 树上（会挡住点击）、外壳也不能永远以为「动画在跑」。
///
/// 为什么是 1 s（而不是几十毫秒）：这里是**帧 dt 时钟**，而外壳的 dt 取「预测呈现时刻」之差，
/// 无头后端实测可比墙钟快 2~3 倍（2026-10-22：150 ms 的退场在 dt 上已走完 450 ms，墙钟才
/// 180 ms，合成器的 Done 还在路上 → 提前移除，退场动画被吞）。兜底只需「最终一定收尾」，
/// 不在乎晚；真机 60 Hz 上 Done 总在动画结束那一帧到达，走不到这里。
pub const POPUP_EXIT_GRACE_MS: f64 = 1000.0;


/// 弹层转场的方位：`PopupSide` 是「面板在锚点的哪一侧」，入场方向相反（面板在下方 →
/// 从上方滑下来 = `Edge::Top`）。点锚定（右键菜单）无方位可言，缺省自上向下。
fn popup_edge(spec: &PopupSpec) -> Option<Edge> {
    if spec.at.is_some() {
        // 右键菜单：面板左上角落在指针点，从上方滑出（UWP 上下文菜单同款）。
        return Some(Edge::Top);
    }
    match spec.side {
        PopupSide::Bottom => Some(Edge::Top),
        PopupSide::Top => Some(Edge::Bottom),
        PopupSide::Left => Some(Edge::Right),
        PopupSide::Right => Some(Edge::Left),
        // 居中弹层（对话框）没有方位可依据：只淡入淡出，不做方向性位移。
        PopupSide::Center => None,
    }
}

/// 弹层入场 / 退场的视觉量。`edge = None` → 纯淡入淡出（位移归零）。
fn popup_visual(enter: bool, edge: Option<Edge>) -> VisualAnim {
    let (t, p) = if enter {
        (
            Transition::PopIn {
                edge: edge.unwrap_or(Edge::Top),
            },
            TransitionParams::POP_IN,
        )
    } else {
        (
            Transition::PopOut {
                edge: edge.unwrap_or(Edge::Top),
            },
            TransitionParams::POP_OUT,
        )
    };
    let mut v = t.visual(p, Point::ORIGIN);
    if edge.is_none() {
        v.from_x = 0.0;
        v.from_y = 0.0;
        v.to_x = 0.0;
        v.to_y = 0.0;
    }
    v
}

/// 弹层表面动画的树内状态。
#[derive(Debug, Clone, Copy)]
struct PopupMotionState {
    /// 入场动画（外壳起跑后不再用；退场开始时清掉）。
    enter: Option<VisualAnim>,
    /// 入场起跑时刻（**墙钟**：合成器按 vsync 推进，帧 dt 时钟可能快慢不一）。
    enter_started: Instant,
    /// 退场动画（`Some` = 正在退场）。
    exit: Option<VisualAnim>,
    /// 退场起跑时刻（同上；中断接续取「当前呈现值」也用它）。
    exit_started: Instant,
}

impl PopupMotionState {
    fn elapsed_ms(started: Instant) -> f64 {
        started.elapsed().as_secs_f64() * 1000.0
    }
}

/// 弹层规格。参 ELEMENT_TREE §Ⅴ.2。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct PopupSpec {
    /// 锚点元素：面板贴其下缘放置，下方放不下则上翻；`None` 且无 `at` = 表面居中（对话框）。
    /// 锚点同时决定「谁收 `PopupClosed`、焦点交还给谁」。
    pub anchor: Option<WidgetId>,
    /// 点锚定（右键菜单）：面板左上角落在该点，右侧放不下翻左、下方放不下翻上。
    /// 设置后优先于 `anchor` 的下缘放置（`anchor` 仍用于关闭通知与焦点交还）。
    pub at: Option<Point>,
    /// 相对锚点的方位（仅 `anchor` 生效且未设 `at` 时使用）。
    pub side: PopupSide,
    /// 沿锚点边的对齐：`Start`（默认，左 / 上缘对齐）/ `Center` / `End`；`Stretch` 视同 `Start`。
    /// 例：命令条在选区上方居中 = `side: Top, align: Center`。
    pub align: crate::props::Align,
    /// 与锚点的间距。
    pub gap: f32,
    /// 模态：点外部不关闭、吞掉点击；Tab 限制在弹层内（焦点陷阱）。
    pub modal: bool,
    /// 点外部 / Esc 关闭（LightDismiss）。模态弹层忽略「点外部」。
    pub light_dismiss: bool,
    /// 在弹层之下、内容之上铺一层遮罩（主题 `overlay_color`）：对话框 / 需要压暗背景的面板。
    pub scrim: bool,
    /// 输入穿透（工具提示）：框架不把它当作「顶层弹层」参与轻触关闭 / Esc / 焦点陷阱，
    /// 落在它上面的点击继续投给下层内容。参见 `Tree::top_popup`。
    pub passthrough: bool,
    /// 表面动画策略（缺省 PopIn / PopOut；工具提示 / IME 类瞬时弹层用 `None`）。
    pub motion: PopupMotion,
}

impl Default for PopupSpec {
    fn default() -> Self {
        Self {
            anchor: None,
            at: None,
            side: PopupSide::Bottom,
            align: crate::props::Align::Start,
            gap: 0.0,
            modal: false,
            light_dismiss: true,
            scrim: false,
            passthrough: false,
            motion: PopupMotion::Default,
        }
    }
}

impl PopupSpec {
    // ── 链式构造（`#[non_exhaustive]` 后外部不能再写字面量，统一走 `default()` + 这些方法） ──

    /// 锚点元素。
    pub fn with_anchor(mut self, anchor: impl Into<Option<WidgetId>>) -> Self {
        self.anchor = anchor.into();
        self
    }

    /// 点锚定（右键菜单）。
    pub fn with_at(mut self, at: impl Into<Option<Point>>) -> Self {
        self.at = at.into();
        self
    }

    /// 相对锚点的方位。
    pub fn with_side(mut self, side: PopupSide) -> Self {
        self.side = side;
        self
    }

    /// 沿锚点边的对齐。
    pub fn with_align(mut self, align: crate::props::Align) -> Self {
        self.align = align;
        self
    }

    /// 与锚点的间距。
    pub fn with_gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// 模态。
    pub fn with_modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// 轻触关闭。
    pub fn with_light_dismiss(mut self, light_dismiss: bool) -> Self {
        self.light_dismiss = light_dismiss;
        self
    }

    /// 遮罩。
    pub fn with_scrim(mut self, scrim: bool) -> Self {
        self.scrim = scrim;
        self
    }

    /// 输入穿透。
    pub fn with_passthrough(mut self, passthrough: bool) -> Self {
        self.passthrough = passthrough;
        self
    }

    /// 表面动画策略。
    pub fn with_motion(mut self, motion: PopupMotion) -> Self {
        self.motion = motion;
        self
    }
}

/// 一帧产物。
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct FrameOutput {
    /// 本帧场景。`frame_into`（复用缓冲）路径下**恒为空** —— 场景写在调用方给的缓冲里，
    /// 由 [`FrameOutput::reused`] 说明那份缓冲是否仍是上一帧内容。
    pub scene: Scene,
    /// 本帧是否**没有重组**场景（稳态帧）：`true` 时调用方的 Scene 缓冲原样未动。
    ///
    /// 只可能出现在 `frame_into` 路径；`Tree::frame` 每次都返回真实场景（`reused == false`）。
    /// 参 BEHAVIOR_CORPUS §一-3「稳态帧零分配」。
    pub reused: bool,
    /// 本帧变化区域；`None` = 全量重绘（首帧 / 尺寸变化 / 主题变化）**或本帧什么都没变** —— 二者用 `full` 区分。
    pub damage: Option<Rect>,
    /// 本帧是否整幅重绘。`!full && damage == None` = 什么都没变（外壳可跳过光栅与提交）。
    pub full: bool,
    /// 是否仍有动画在跑（外壳据此继续请求帧）。
    pub animating: bool,
    /// 本帧产生了非空绘制产物的节点。外壳**提交**本帧后应把本表交给
    /// [`Tree::report_content_committed`]（内容就绪门控的就绪信号）。
    /// 参 `docs/ELEMENT_TREE.md`「内容就绪与动画门控」。
    pub painted: Vec<WidgetId>,
    /// 本帧分段耗时（毫秒）。未开 `Tree::set_phase_timing` 时全 0 —— 全 0 表示
    /// **没有量**，不是「耗时为零」。
    pub phases: FramePhases,
}

/// 一帧分段耗时（毫秒）：量测 / 排布 / 绘制 / 拼接，另附实现钩子与动画推进，
/// 以及**外壳侧**（`Tree::frame_with_layout` 之外）的几段。
///
/// 为什么要有它：真机 Dock 冷启首帧 `scene_ms` 达 39~83 ms，外壳只有一个整段，分不出
/// 是量测、排布、绘制还是拼接 —— 热点只能靠猜。分段在各段边界取时，由
/// [`Tree::frame_with_layout`] 填进 [`FrameOutput::phases`]。
///
/// `host_*` 不由本树填：K1 实测元素树六段合计仅 0.22 ms，而外壳的 `render_ms` 有 68 ms，
/// 差额不在本树的分段里 —— 它要么是 `frame_with_layout` 内 realize/animate 与拼接后尾段的
/// 零头，要么落在 `TreeHost::render_into` 的段边界之间。后者只有外壳看得见，故由外壳在
/// `render_into` / `render_floating` 的段边界取时后**并进同一个结构**，日志才能一张表对账。
/// 字段语义见各字段注释；开关关闭时它们与树内六段一样恒 0（**没有量**，不是零耗时）。
///
/// **只在被读时才计时**：外壳显式调 [`Tree::set_phase_timing`]`(true)` 才开；关闭时
/// 热路径一次 `Instant::now()` 都不取（见该方法的实现）。缺省关闭。
/// 参 docs/ELEMENT_TREE.md §Ⅴ-bis。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[non_exhaustive]
pub struct FramePhases {
    /// 量测（measure）累计毫秒。
    pub measure_ms: f32,
    /// 排布（arrange）累计毫秒 —— 含布局后的 `after_layout` 视觉同步。
    pub arrange_ms: f32,
    /// 绘制（paint）累计毫秒（只含待绘集合里的节点）。
    pub paint_ms: f32,
    /// 拼接（compose）累计毫秒 —— 含遮罩、图层内容同步与转场起播。
    pub compose_ms: f32,
    /// 实现钩子（realize）累计毫秒。
    pub realize_ms: f32,
    /// 动画推进（`update` tick）累计毫秒。
    pub animate_ms: f32,
    /// 外壳侧：出帧前准备（外壳取走本帧 `dt` 等）累计毫秒。
    /// 开关关闭时恒 0 —— **没有量**。
    pub host_prep_ms: f32,
    /// 外壳侧：弹层动画帧节拍记账（`note_popup_motion_frames`）累计毫秒。
    /// 开关关闭时恒 0。
    pub host_popup_motion_ms: f32,
    /// 外壳侧：外层出帧调用全程（`TreeHost::frame_main`，含树内六段与树的帧外工作）。
    /// 与四段之和的差含 realize/animate 与拼接后尾段（`sync_layers` / IME 上下文 / 记账），
    /// 故它是「树内还没拆开的部分」的上界，不是树内段外的精确值。
    pub host_frame_ms: f32,
    /// 外壳侧：内容就绪汇报（`report_content_committed`）累计毫秒。
    pub host_commit_ms: f32,
    /// 外壳侧：无障碍快照发布 + AT-SPI flush 累计毫秒。
    /// 未编译进 `a11y` feature 时恒 0（这段不存在，不是量到零）。
    pub host_a11y_ms: f32,
    /// 外壳侧：弹层分离记账（判定本帧哪些弹层参与重画）累计毫秒。
    pub host_popup_book_ms: f32,
    /// 外壳侧：损伤合并与 Scene 交付（`*out = frame.scene`）累计毫秒。
    pub host_deliver_ms: f32,
}

impl FramePhases {
    /// 四段之和（量测 + 排布 + 绘制 + 拼接），用来与外壳的 `scene_ms` 对账：
    /// 它必然 ≤ 整帧（帧内还有 tick、焦点校验、IME 上下文等段外工作）。
    pub fn scene_sum_ms(&self) -> f32 {
        self.measure_ms + self.arrange_ms + self.paint_ms + self.compose_ms
    }

    /// 全 0 = 未采样（开关关闭或尚未出帧）。四段真的都取到 0.000 ms 的概率不足为凭。
    pub fn is_sampled(&self) -> bool {
        *self != Self::default()
    }

    /// 外壳侧各段之和（准备 + 弹层节拍 + 出帧 + 汇报 + 无障碍 + 弹层记账 + 交付）。
    ///
    /// 它与 `host_frame_ms` 不是「总和 = 整帧」的关系：`host_frame_ms` 已含树内六段，
    /// 两者相加才是外壳 `render_into` 的耗时（另有未分段的 `note_once` 等零头）。
    pub fn host_sum_ms(&self) -> f32 {
        self.host_prep_ms
            + self.host_popup_motion_ms
            + self.host_frame_ms
            + self.host_commit_ms
            + self.host_a11y_ms
            + self.host_popup_book_ms
            + self.host_deliver_ms
    }
}

/// 分段取时器：第一次取时在 `frame_with_layout` 入口，之后每过一个段边界结一次账。
///
/// 只在开关打开时存在（`Tree::phase_timing.then(PhaseClock::start)`），关闭时没有实例，
/// 也就没有取时 —— 这是「关闭时热路径零开销」的实现形态。
struct PhaseClock {
    last: Instant,
    phases: FramePhases,
}

impl PhaseClock {
    /// 起表（入口那一次取时也算进「段外」，不计入任何段）。
    fn start() -> Self {
        Self {
            last: Instant::now(),
            phases: FramePhases::default(),
        }
    }

    /// 结算自上次 `mark` 以来的墙钟到 `stage`，并重开表。
    fn mark(&mut self, stage: Stage) {
        let now = Instant::now();
        let ms = now.duration_since(self.last).as_secs_f32() * 1000.0;
        self.last = now;
        let p = &mut self.phases;
        let slot = match stage {
            Stage::Animate => &mut p.animate_ms,
            Stage::Realize => &mut p.realize_ms,
            Stage::Measure => &mut p.measure_ms,
            Stage::Arrange => &mut p.arrange_ms,
            Stage::Paint => &mut p.paint_ms,
            Stage::Compose => &mut p.compose_ms,
        };
        *slot += ms;
    }
}

/// 分段边界名（`PhaseClock::mark` 的段）。量测 / 排布各要两次边界（主表面与覆盖层
/// 交替量测排布），故用累加而非赋值。
#[derive(Clone, Copy)]
enum Stage {
    Animate,
    Realize,
    Measure,
    Arrange,
    Paint,
    Compose,
}

/// 一帧里「内容入场行」的重画统计（按弹层聚合）。
///
/// 面板是单一自绘控件，逐项入场由面板在绘制命令上加位移 / 透明完成（不是行节点图层），
/// 因此代价只能从 `paint_node` 的墙钟量。`rows` = 本帧参与入场的行数（>0 才记）。
/// 参 docs/research/tb_content/README.md。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[non_exhaustive]
pub struct ContentFrameStats {
    pub content_ms: f32,
    pub rows: u32,
}

thread_local! {
    /// 最近一帧各弹层的内容重画统计（宿主线程读取；弹层表面重画在 `Tree::frame` 之后）。
    static POPUP_CONTENT_STATS: std::cell::RefCell<
        std::collections::BTreeMap<u64, ContentFrameStats>,
    > = const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}

/// 读最近一帧某弹层（`WidgetId::to_u64()`）的内容重画统计。无入场 / 未重画 → None。
///
/// 由 harness 在弹层表面渲染时取走，写进 `ether-harness-spike.log` 的 `content_ms` / `rows`。
pub fn popup_content_stats(key: u64) -> Option<ContentFrameStats> {
    POPUP_CONTENT_STATS.with(|m| m.borrow().get(&key).copied())
}

#[derive(Debug, Clone, Copy, Default)]
struct Flags {
    needs_measure: bool,
    needs_arrange: bool,
    needs_paint: bool,
    /// 已在待绘集合里排队（去重；`invalidate_paint` 不重复入队）。参 `Tree::paint_queue`。
    paint_queued: bool,
    /// 下一帧 measure 之前需要调用 `Widget::realize`（虚拟化容器增删子节点）。
    needs_realize: bool,
    disabled: bool,
    /// 首个内容提交已合成（自身或子树任一节点）。内容就绪门控判据，单调置位。
    /// 参 `docs/ELEMENT_TREE.md`「内容就绪与动画门控」。
    content_ready: bool,
}

struct Node {
    widget: Option<Box<dyn Widget>>,
    parent: Option<WidgetId>,
    children: Vec<WidgetId>,
    props: LayoutProps,
    flags: Flags,
    /// 量测缓存：期望尺寸（含 margin）与当时的可用约束。
    desired: Size,
    last_available: Option<Size>,
    rect: Rect,
    paint: Vec<SceneCommand>,
    /// `Widget::paint_after` 的命令缓存（子树之后输出）。
    paint_after: Vec<SceneCommand>,
    /// 上次绘制覆盖范围（空 = 从未绘制 / 已清除）。compose 剔除用，须罩住子树，偏大。
    painted_bounds: Option<Rect>,
    /// 上次绘制**实际改动**的像素范围：本节点命令外接框 ∪ 当时显示的焦点框。只用于记损伤。
    /// 与 `painted_bounds` 分开：宿主型控件（NavigationView 整窗大、只在侧栏画项）若按
    /// 节点矩形记损伤，悬停一次就整窗重画（2026-12-08 KWin 真机悬停 dmg 90~100%）。
    damage_bounds: Option<Rect>,
    /// 控件在上一帧通过 `PaintCtx::damage` 声明的重画范围（未声明 = `None`）。
    ///
    /// 与 `damage_bounds`（命令外接框）分开记：声明了的节点按「上一帧声明 ∪ 本帧声明」
    /// 计损伤，没声明的仍按绘制范围。侧栏 / 列表这类一节点画多行的控件靠它把
    /// 行内悬停的损伤从「整块」收到「那一行」。
    paint_damage: Option<Rect>,
    state: ControlStates,
    /// 挂在本节点上的工具提示文字（`Tree::set_tooltip`）。空 / `None` = 无提示。
    tooltip: Option<String>,
    /// 焦点组声明（`Tree::set_focus_group`）。`Some` = 本节点是方向键组的组容器。
    focus_group: Option<FocusGroupSpec>,
    /// 本组（仅组容器上有意义）最近一次键盘焦点落在的子项：Tab 进组与组间折叠的入口。
    group_last_focus: Option<WidgetId>,
}

impl Node {
    fn new(widget: Box<dyn Widget>, parent: Option<WidgetId>, props: LayoutProps) -> Self {
        Self {
            widget: Some(widget),
            parent,
            children: Vec::new(),
            props,
            flags: Flags {
                needs_measure: true,
                needs_arrange: true,
                needs_paint: true,
                paint_queued: false,
                needs_realize: true,
                disabled: false,
                content_ready: false,
            },
            desired: Size::ZERO,
            last_available: None,
            rect: Rect::new(0.0, 0.0, 0.0, 0.0),
            paint: Vec::new(),
            paint_after: Vec::new(),
            painted_bounds: None,
            damage_bounds: None,
            paint_damage: None,
            state: ControlStates::default(),
            tooltip: None,
            focus_group: None,
            group_last_focus: None,
        }
    }
}

/// 编辑上下文：`Tree::edit` 闭包里声明本次修改的影响面。未声明 → 按量测失效（宁多算不漏画）。
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct EditCtx {
    measure: bool,
    arrange: bool,
    paint: bool,
}

impl EditCtx {
    pub fn invalidate_measure(&mut self) {
        self.measure = true;
    }
    pub fn invalidate_arrange(&mut self) {
        self.arrange = true;
    }
    pub fn invalidate_paint(&mut self) {
        self.paint = true;
    }
}

/// 一个进行中的触摸点。多指按 `id` 分记，互不覆盖（tp-b5）。
///
/// 只记框架派生手势所需的事实：命中目标、按下态目标、起点、累计按住时长与
/// 「已派生长按 / 拖动」标记。触点身份由 Wayland 分配，抬起后即可复用。
#[derive(Debug, Clone, Copy)]
struct TouchPoint {
    id: u32,
    /// 按下时命中的元素（后续 Move / Up / Cancel 都投给它）。
    target: WidgetId,
    /// 按下时找到的交互祖先（按下态视觉），与指针路径同一判据。
    press_target: Option<WidgetId>,
    start: Point,
    last: Point,
    /// 按住时长（秒），由 `touch_tick` 按真实经过时间累计。
    age: f64,
    /// 长按已派发（每指只发一次）。
    long_press: bool,
    /// 拖动已派发（每指只发一次）。
    dragged: bool,
}

/// 保留元素树。
#[non_exhaustive]
pub struct Tree {
    nodes: Vec<Option<Node>>,
    gens: Vec<u32>,
    free: Vec<usize>,
    root: WidgetId,
    overlay: WidgetId,
    theme: MetroTheme,
    size: Size,
    focus: Option<WidgetId>,
    focus_keyboard: bool,
    hover_chain: Vec<WidgetId>,
    captured: Option<WidgetId>,
    press_target: Option<WidgetId>,
    context_target: Option<WidgetId>,
    /// 进行中的触摸点（按 id 分记；与指针捕获互不干扰）。参 tp-b5。
    touches: Vec<TouchPoint>,
    popups: Vec<(WidgetId, PopupSpec)>,
    /// 弹层表面动画状态（与 `popups` 同 key 的子集：只有开了动画的弹层在这里有一项）。
    popup_motions: Vec<(WidgetId, PopupMotionState)>,
    actions: Vec<(WidgetId, Action)>,
    /// 应用内动作注册表（tp-b3）：快捷键 / Alt 助记符与菜单共用同一份真相。
    action_registry: ActionRegistry,
    /// 助记符下划线是否可见（Alt 按下发布；只影响视觉，不动布局）。
    mnemonics_visible: bool,
    /// 待交给应用的动作触发（快捷键 / 助记符命中）。
    pending_commands: Vec<ActionId>,
    /// 待绘节点集合（去重）。`invalidate_paint` / 新建 / 排列改矩形时入队，
    /// `frame` 只处理这些节点，不再每帧递归整棵树找 `needs_paint`（参 ELEMENT_TREE）。
    paint_queue: Vec<WidgetId>,
    anim: Vec<WidgetId>,
    /// 定时器：(节点, 剩余秒)。到期把节点放进动画 tick（调用其 `update`）。
    timers: Vec<(WidgetId, f64)>,
    /// 因不可见而暂停的动画节点：不 tick、不占帧；重新可见时恢复。
    parked: Vec<WidgetId>,
    damage: Option<Rect>,
    /// 正在绘制的节点通过 `PaintCtx::damage` 声明的本帧重画范围（绘制前清空）。
    pub(crate) own_paint_damage: Option<Rect>,
    full_repaint: bool,
    dirty: bool,
    /// 本帧的真实经过时间（秒，**未限幅**）—— `animate` 用它推进动画，故掉帧不会拉长总时长。
    /// 由外壳经 `frame` 注入（参 ELEMENT_TREE §帧调度）。
    frame_dt: f64,
    /// 失效代数：每次 `mark_dirty` 自增。`frame` 记录起始值，帧末若已变化说明帧内产生了新失效
    /// （布局 / 绘制 / 动画推进中），`dirty` 必须留给下一帧，不得被清掉（参 ELEMENT_TREE §帧调度）。
    invalidate_epoch: u64,
    /// 最近一次指针位置（`Click` 等不带坐标的事件里，控件经 `EventCtx::pointer` 取用）。
    pointer: Option<Point>,
    /// 最近一次命中的元素（诊断用：App 回调 panic 时外壳据此写 `tree_path`）。
    /// 只记 id 不记字符串 —— 格式化留到真出事那一刻，稳态帧零分配。
    last_hit: Option<WidgetId>,
    /// 焦点控件本帧的 IME 上下文（`frame` 末尾计算，外壳查询时直接返回）。
    ime: Option<ImeContext>,
    /// 上一帧的排版引擎（`TextEngine` clone 为零拷贝）。事件处理里的文本命中
    /// （点击定位光标）要用它 —— 外壳的输入回调不带引擎。
    engine: Option<TextEngine>,
    /// 弹层放置区（树坐标）。None = 表面本身。外壳可放大到整个输出：
    /// 30px 高的 TopBar 上，菜单要能落到表面之外（由外壳另开 xdg_popup 承载）。
    popup_bounds: Option<Rect>,
    /// 弹层分离：主表面 Scene 不含覆盖层（及遮罩），每个弹层经 `popup_scene` 单独取，
    /// 由外壳画进各自的 xdg_popup 表面。参 ELEMENT_TREE §弹层分离。
    detached_popups: bool,
    /// 按本帧 damage 剔除拼接（只拼与 damage 相交的节点）。**仅当消费方只重绘 damage 区**
    ///（CPU 局部光栅）才可开；整幅重画的消费方（wgpu 直出、快照）开了会丢内容。默认关。
    damage_cull: bool,
    /// 合成图层能力（首帧前由外壳告知）：`false` 时本树不建任何图层 / 滚动器，
    /// 转场直接到终值。参 docs/elegance/reports/perf-1206.md §三-1。
    layers_supported: bool,
    /// 图层（G3-c）：被标为图层的节点及其提交状态；BTreeMap 保证产出顺序稳定。参 layer.rs。
    layers: std::collections::BTreeMap<WidgetId, LayerState>,
    /// 滚动器图层（fp4b）：节点 → 跟踪状态。参 layer.rs「合成滚动」。
    scrollers: std::collections::BTreeMap<WidgetId, ScrollerState>,
    /// 待外壳取走的图层操作。
    layer_ops: Vec<LayerOp>,
    /// 进行中的主题转场（中断 / 估算 / 生命周期）。参 transitions.rs。
    pub(crate) transitions: std::collections::BTreeMap<WidgetId, ActiveTransition>,
    /// 图层尚未 Create 的转场起始命令（建层后发出）。
    pub(crate) pending_starts: std::collections::BTreeMap<WidgetId, PendingStart>,
    /// 无合成图层时在主画面里播的转场（compose 时整体平移 + 乘透明度）。参 transitions.rs。
    pub(crate) inline_transitions: std::collections::BTreeMap<WidgetId, crate::transitions::InlineTransition>,
    /// 等待内容就绪的动画（门控挂起队列）。就绪事件 / 超时后解挂。参 transitions.rs。
    pub(crate) gated_starts: std::collections::BTreeMap<WidgetId, GatedStart>,
    /// 等待内容就绪的裁剪动画（与 `gated_starts` 分开：同一图层的位移与裁剪可各挂一条）。
    pub(crate) gated_clips: std::collections::BTreeMap<WidgetId, GatedStart>,
    /// 本帧绘制产物进入提交的节点（`paint_node` 收集，`FrameOutput::painted` 交给外壳汇报）。
    frame_painted: Vec<WidgetId>,
    /// 内容入场中的弹层根 → 本帧参与入场的行数。由 App 每帧登记（`set_content_motion`），
    /// `paint_node` 据此把该节点的重画墙钟记进 `frame_content`。参 `ContentFrameStats`。
    content_motion_nodes: std::collections::BTreeMap<WidgetId, u32>,
    /// 本帧各弹层的内容重画毫秒 / 行数；帧末发布到线程局部表供外壳读。
    frame_content: std::collections::BTreeMap<WidgetId, ContentFrameStats>,
    /// 一帧分段计时开关（`Tree::set_phase_timing`）。关闭时 `frame` 不取任何时钟。
    /// 参 docs/ELEMENT_TREE.md §Ⅴ-bis。
    phase_timing: bool,
    /// 逐节点布局计时栈（`KANESUMI_LAYOUT_TRACE=1`；关闭时恒空）。
    ///
    /// 每层记「已被子节点消耗的量测 / 排布时间」，`self_ms = 总耗时 − 子节点耗时`，
    /// 否则根节点总是最大项、看不出谁在花时间（参 pf-4 §做什么-1）。
    layout_probe: Vec<LayoutProbe>,
    /// 最近一帧的分段耗时（未开计时 / 尚未出帧 → 全 0）。参 `FramePhases`。
    frame_phases: FramePhases,
    /// 最近一次真正重组时写进调用方缓冲的命令条数与矩形指纹。
    ///
    /// 用途只有一个：判断「调用方的缓冲还是不是我上次写的那个」—— 外壳会在 `render_into`
    /// 返回后往同一份 Scene 上叠右键菜单，那种帧不得复用（否则菜单会残留）。指纹只覆盖
    /// 各命令的矩形（O(n)、零分配）；同长度且矩形全同却被换掉的缓冲属于不会出现的用法，
    /// 真的发生时代价是**多重组一帧**而不是画错。
    composed_len: usize,
    composed_fingerprint: u64,
    // 身份旁表仅供新 GPU 消费入口使用；旧调用不收集，参 docs/SCENE_IDENTITY.md。
    scene_key_owner: u64,
    scene_keys: Vec<SceneCommandKey>,
    scene_keys_valid: bool,
    collect_scene_keys: bool,
    /// 转场动画序号（外壳按此回报 Done / Cancelled）。
    pub(crate) next_layer_serial: u32,
    /// compose 时允许进入的图层根：拼某图层内容时 = 该图层；拼主场景时 = None（跳过所有图层子树）。
    compose_layer: std::cell::Cell<Option<WidgetId>>,

    // ── 工具提示（`Tree::set_tooltip`；计时与挂载由框架负责）──────────────────
    /// 已武装但尚未到期的提示目标（悬停 / 键盘焦点持有时累计延迟）。
    tooltip_pending: Option<WidgetId>,
    /// 距显示的剩余秒数（`tooltip_pending` 有效时）。
    tooltip_delay: Option<f64>,
    /// 正在显示的提示所锚定的元素（无提示显示时 None）。
    tooltip_anchor: Option<WidgetId>,
    /// 正在显示的提示弹层节点 id。
    tooltip_popup: Option<WidgetId>,
    /// 正在显示的提示距自动消失（5 s）的剩余秒数。
    tooltip_hide: Option<f64>,
    /// 提示计时器的「静止参考点」：指针在容差框内（4×4 px，正典 §Ⅲ）移动不算重新计时。
    /// `None` = 没有待显示的提示。
    tooltip_still: Option<Point>,
    /// 轻量关闭（点弹层外部）吞掉的那次释放。按下已在 `pointer_down` 里消费，
    /// 释放若照常投给下层，菜单项这类「释放时激活」的控件会被误触 —— 正典 §Ⅵ 要求
    /// 这次点击**不传给下层**。
    swallow_up: Option<PointerButton>,
    /// 等待解码完成的节点登记表（键 → 节点 id 列表，一对多）。参 SMOOTHNESS_PLAN §Ⅲ-3、裁定 §122。
    decode_waiters: std::collections::HashMap<DecodeKey, Vec<WidgetId>>,
    /// 最近一次系统剪贴板文本（由宿主经 `set_clipboard_text` 注入；控件经 EventCtx 读）。
    clipboard_text: Option<String>,
    /// 最近一次主选区文本（Linux 中键粘贴；由宿主经 `set_primary_text` 注入）。
    primary_text: Option<String>,

    // ── 拖放（tp-b2）──
    /// 左键按下点：拖动阈值以此计算（松开即清）。
    press_pos: Option<Point>,
    /// 按下命中链上可拖出的控件（按下时定一次，避免移动中命中漂移）。
    drag_candidate: Option<WidgetId>,
    /// 本次按下是否已尝试启动拖动（阈值后只试一次，避免每次 move 重复投递）。
    drag_attempted: bool,
    /// 控件在 `DragStarting` 里填的数据包（框架与控件之间的临时槽）。
    drag_build: Option<crate::drag::DragData>,
    /// 控件在 `DragStarting` 里提供的跟手小图（tp-b2b）。
    drag_icon_build: Option<crate::drag::DragIcon>,
    /// 已生成、等宿主取走的拖出请求。
    drag_start: Option<crate::drag::DragStart>,
    /// 本次按下是否真的启动了拖动（松开时抑制 Click）。
    drag_started: bool,
    /// 当前接收拖入的控件与它回答的动作 / 要读的 MIME。
    drop_target: Option<WidgetId>,
    drop_actions: crate::drag::DndActions,
    drop_request: Option<String>,
}

/// Alt 自身按键的原始 keysym（Alt_L / Alt_R）。
///
/// 为什么按键路由需要它：`wl_keyboard.modifiers` 与按键事件是两条事件，修饰状态可能
/// 晚一拍到达；此时 Alt 按下会以 `Key::Unknown(0xffe9)` + `alt = false` 出现，若不认
/// keysym，助记符下划线就要等到下一次按键才出现。参 tp-b3 §做什么 3。
fn is_alt_keysym(key: Key) -> bool {
    matches!(key, Key::Unknown(0xffe9 | 0xffea))
}

impl Tree {
    pub fn new(theme: MetroTheme) -> Self {
        let mut tree = Self {
            nodes: Vec::new(),
            gens: Vec::new(),
            free: Vec::new(),
            root: WidgetId::new(0, 0),
            overlay: WidgetId::new(0, 0),
            theme,
            size: Size::ZERO,
            focus: None,
            focus_keyboard: false,
            hover_chain: Vec::new(),
            captured: None,
            press_target: None,
            context_target: None,
            touches: Vec::new(),
            popups: Vec::new(),
            popup_motions: Vec::new(),
            actions: Vec::new(),
            action_registry: ActionRegistry::new(),
            mnemonics_visible: false,
            pending_commands: Vec::new(),
            paint_queue: Vec::new(),
            anim: Vec::new(),
            timers: Vec::new(),
            parked: Vec::new(),
            damage: None,
            own_paint_damage: None,
            damage_cull: false,
            layers_supported: true,
            layers: std::collections::BTreeMap::new(),
            scrollers: std::collections::BTreeMap::new(),
            layer_ops: Vec::new(),
            transitions: std::collections::BTreeMap::new(),
            pending_starts: std::collections::BTreeMap::new(),
            inline_transitions: std::collections::BTreeMap::new(),
            gated_starts: std::collections::BTreeMap::new(),
            gated_clips: std::collections::BTreeMap::new(),
            frame_painted: Vec::new(),
            content_motion_nodes: std::collections::BTreeMap::new(),
            frame_content: std::collections::BTreeMap::new(),
            phase_timing: false,
            layout_probe: Vec::new(),
            frame_phases: FramePhases::default(),
            composed_len: 0,
            composed_fingerprint: 0,
            scene_key_owner: scene_identity::next_owner(),
            scene_keys: Vec::new(),
            scene_keys_valid: false,
            collect_scene_keys: false,
            next_layer_serial: 1,
            compose_layer: std::cell::Cell::new(None),
            full_repaint: true,
            dirty: true,
            frame_dt: 0.0,
            invalidate_epoch: 0,
            ime: None,
            engine: None,
            pointer: None,
            last_hit: None,
            popup_bounds: None,
            detached_popups: false,
            tooltip_pending: None,
            tooltip_delay: None,
            tooltip_anchor: None,
            tooltip_popup: None,
            tooltip_hide: None,
            tooltip_still: None,
            swallow_up: None,
            decode_waiters: std::collections::HashMap::new(),
            clipboard_text: None,
            primary_text: None,
            press_pos: None,
            drag_candidate: None,
            drag_attempted: false,
            drag_build: None,
            drag_icon_build: None,
            drag_start: None,
            drag_started: false,
            drop_target: None,
            drop_actions: crate::drag::DndActions::NONE,
            drop_request: None,
        };
        tree.root = tree.alloc(Box::new(ZStack), None, LayoutProps::default());
        tree.overlay = tree.alloc(Box::new(OverlayRoot), None, LayoutProps::default());
        tree
    }

    // ── 结构 ────────────────────────────────────────────────────────────────

    /// 内容根：App 把页面挂在它下面。根的每个子节点都铺满整个表面（Z 叠放）。
    /// 开 / 关按 damage 剔除拼接（见字段注释）。外壳确认本表面走局部光栅后才开。
    pub fn set_damage_cull(&mut self, on: bool) {
        self.damage_cull = on;
    }

    /// 下一帧整幅重画（外壳的缓冲失效：表面重新显示 / 尺寸变化 / 光栅器新建）。
    pub fn request_full_repaint(&mut self) {
        self.full_repaint = true;
        self.mark_dirty();
    }

    /// 宿主注入最近一次系统剪贴板文本；控件在事件里经 `EventCtx::clipboard_text` 读。
    pub fn set_clipboard_text(&mut self, text: impl Into<String>) {
        self.clipboard_text = Some(text.into());
    }

    /// 最近一次系统剪贴板文本。
    pub fn clipboard_text(&self) -> Option<&str> {
        self.clipboard_text.as_deref()
    }

    /// 宿主注入最近一次主选区文本；控件在事件里经 `EventCtx::primary_text` 读。
    pub fn set_primary_text(&mut self, text: impl Into<String>) {
        self.primary_text = Some(text.into());
    }

    /// 最近一次主选区文本（Linux 中键粘贴）。
    pub fn primary_text(&self) -> Option<&str> {
        self.primary_text.as_deref()
    }

    // ── 拖放（tp-b2） ───────────────────────────────────────────────────

    pub(crate) fn begin_drag(&mut self, actions: crate::drag::DndActions) {
        self.drag_build = Some(crate::drag::DragData::new(actions));
        self.drag_icon_build = None;
    }

    /// `DragStarting` 里提供跟手小图（tp-b2b）；不提供则外壳用缺省样式。
    pub(crate) fn set_drag_icon(&mut self, icon: crate::drag::DragIcon) {
        self.drag_icon_build = Some(icon);
    }

    pub(crate) fn set_drag_data(&mut self, mime: impl Into<String>, bytes: impl Into<Vec<u8>>) {
        let actions = self
            .drag_build
            .as_ref()
            .map(|d| d.actions)
            .unwrap_or(crate::drag::DndActions::NONE);
        let mut data = self
            .drag_build
            .take()
            .unwrap_or_else(|| crate::drag::DragData::new(actions));
        data.set(mime, bytes);
        self.drag_build = Some(data);
    }

    pub(crate) fn accept_drop(&mut self, actions: crate::drag::DndActions) {
        self.drop_actions = actions;
    }

    pub(crate) fn request_drop(&mut self, mime: impl Into<String>) {
        self.drop_request = Some(mime.into());
    }

    /// 宿主每帧取走一次拖出请求（已取走即清）。
    pub fn take_drag_start(&mut self) -> Option<crate::drag::DragStart> {
        self.drag_start.take()
    }

    /// 命中链上最近的「可接收拖入」控件。
    fn drop_target_at(&self, pos: Point) -> Option<WidgetId> {
        let hit = self.hit(pos)?;
        self.ancestors_inclusive(hit).into_iter().find(|id| {
            self.node(*id)
                .and_then(|n| n.widget.as_ref())
                .is_some_and(|w| w.allow_drop())
        })
    }

    /// 拖动进入：找到接收控件并投递 `DragEnter`；返回控件接受的动作。
    pub fn drag_enter(
        &mut self,
        pos: Point,
        mimes: Vec<String>,
        actions: crate::drag::DndActions,
    ) -> crate::drag::DndActions {
        self.drag_leave();
        self.drop_actions = crate::drag::DndActions::NONE;
        self.drop_request = None;
        let Some(target) = self.drop_target_at(pos) else {
            return crate::drag::DndActions::NONE;
        };
        self.drop_target = Some(target);
        self.deliver(
            target,
            &Event::DragEnter {
                pos,
                mimes,
                actions,
            },
        );
        self.drop_actions
    }

    /// 拖动移动：目标不变时投 `DragOver`，变了则先离开再进入。
    pub fn drag_over(
        &mut self,
        pos: Point,
        mimes: Vec<String>,
        actions: crate::drag::DndActions,
    ) -> crate::drag::DndActions {
        let target = self.drop_target_at(pos);
        if target != self.drop_target {
            return self.drag_enter(pos, mimes, actions);
        }
        let Some(target) = target else {
            return crate::drag::DndActions::NONE;
        };
        self.drop_actions = crate::drag::DndActions::NONE;
        self.deliver(target, &Event::DragOver { pos, actions });
        self.drop_actions
    }

    /// 拖动离开 / 取消。清空接收目标。
    pub fn drag_leave(&mut self) {
        if let Some(target) = self.drop_target.take() {
            self.deliver(target, &Event::DragLeave);
        }
        self.drop_actions = crate::drag::DndActions::NONE;
        self.drop_request = None;
    }

    /// 放下：向接收控件投 `Drop`；返回控件要读的 MIME（交给宿主异步读）。
    pub fn drag_drop(&mut self, pos: Point, mimes: Vec<String>) -> Option<String> {
        self.drag_drop_with_action(pos, mimes, crate::drag::DndActions::NONE)
    }

    /// 放下（带最终动作，tp-b2b）：Ask 协商完成后，源 / 合成器选定的动作随 `Drop` 一起
    /// 交给控件。旧调用方仍走 [`Self::drag_drop`]（动作 = `NONE`）。
    pub fn drag_drop_with_action(
        &mut self,
        pos: Point,
        mimes: Vec<String>,
        action: crate::drag::DndActions,
    ) -> Option<String> {
        // Drop 只投给当前接收目标：没有 enter/motion 就没有 drop（协议语义）。
        let target = self.drop_target?;
        self.drop_request = None;
        self.deliver(target, &Event::Drop { pos, mimes, action });
        self.drop_request.take()
    }

    /// 宿主读回拖入数据：送到收到 `Drop` 的同一控件，然后结束本次拖入。
    pub fn drag_data(&mut self, mime: String, bytes: Vec<u8>) {
        if let Some(target) = self.drop_target.take() {
            self.deliver(target, &Event::DropData { mime, bytes });
        }
    }

    /// 开关一帧分段计时（量测 / 排布 / 绘制 / 拼接）。缺省关。
    ///
    /// **关闭时 `frame` 热路径不新增一次取时**：分段取时器按本开关建在 `Option` 里，
    /// 关闭时它根本不实例化（见 `frame_with_layout` 的 `PhaseClock::start`）。诊断口，
    /// 只应由外壳在显式开启诊断（`KANESUMI_FRAME_PHASES=1`）时打开。
    /// 参 docs/ELEMENT_TREE.md §Ⅴ-bis。
    pub fn set_phase_timing(&mut self, on: bool) {
        self.phase_timing = on;
        if !on {
            // 关掉即清账：残留上一帧的毫秒数会让外壳把「没量」误读成「量到了」。
            self.frame_phases = FramePhases::default();
        }
    }

    /// 最近一帧的分段耗时（未开计时 / 尚未出帧 → 全 0）。与 `FrameOutput::phases` 同值。
    pub fn frame_phases(&self) -> FramePhases {
        self.frame_phases
    }

    /// 树级预热：把解码请求提交给 Kanesumi 统一解码服务（界面显现前调用，命中即忽略）。
    ///
    /// 单节点的便捷封装是 `widgets::Image::prefetch`；本口给「一次预热一批」（Launcher
    /// 升起前预热全部磁贴图标）与非 `Image` 控件（如自有图标缓存的列表）用。
    /// 参 docs/CANVAS_PLAN.md §Ⅳ C3。
    pub fn prefetch(&mut self, key: DecodeKey, job: Job) {
        kanesumi_canvas::decode::global().request(key, job);
    }

    pub fn root(&self) -> WidgetId {
        self.root
    }

    fn alloc(
        &mut self,
        widget: Box<dyn Widget>,
        parent: Option<WidgetId>,
        props: LayoutProps,
    ) -> WidgetId {
        let node = Node::new(widget, parent, props);
        let id = if let Some(slot) = self.free.pop() {
            self.nodes[slot] = Some(node);
            WidgetId::new(slot, self.gens[slot])
        } else {
            self.nodes.push(Some(node));
            self.gens.push(0);
            WidgetId::new(self.nodes.len() - 1, 0)
        };
        // 新节点初始 `needs_paint = true`：直接进待绘集合，避免首帧整树递归。
        if let Some(n) = self.node_mut(id) {
            n.flags.paint_queued = true;
        }
        self.paint_queue.push(id);
        id
    }

    /// 把需要绘制的节点入待绘集合（去重）。
    fn queue_paint(&mut self, id: WidgetId) {
        let Some(n) = self.node_mut(id) else { return };
        if n.flags.needs_paint && !n.flags.paint_queued {
            n.flags.paint_queued = true;
            self.paint_queue.push(id);
        }
    }

    fn node(&self, id: WidgetId) -> Option<&Node> {
        if self.gens.get(id.slot()) != Some(&id.generation) {
            return None;
        }
        self.nodes.get(id.slot())?.as_ref()
    }

    fn node_mut(&mut self, id: WidgetId) -> Option<&mut Node> {
        if self.gens.get(id.slot()) != Some(&id.generation) {
            return None;
        }
        self.nodes.get_mut(id.slot())?.as_mut()
    }

    pub fn contains(&self, id: WidgetId) -> bool {
        self.node(id).is_some()
    }

    /// 追加子节点（默认布局属性）。父不存在时挂到内容根并记错误日志。
    pub fn insert(&mut self, parent: WidgetId, widget: impl Widget) -> WidgetId {
        self.insert_with(parent, widget, LayoutProps::default())
    }

    pub fn insert_with(
        &mut self,
        parent: WidgetId,
        widget: impl Widget,
        props: LayoutProps,
    ) -> WidgetId {
        self.insert_boxed_with(parent, Box::new(widget), props)
    }

    /// 装箱版 `insert_with`（元素工厂 `ItemFactory::build` 返回 `Box<dyn Widget>` 时用）。
    pub fn insert_boxed_with(
        &mut self,
        parent: WidgetId,
        widget: Box<dyn Widget>,
        props: LayoutProps,
    ) -> WidgetId {
        let parent = if self.contains(parent) {
            parent
        } else {
            log::error!("kanesumi-element: insert 的父节点不存在，改挂内容根");
            self.root
        };
        // 插树时控件已带未稳态动画（构造后 set_target / set_checked 等）→ 登记续帧；
        // 不登记则 `update` 永远不被调，动画卡在初值（k-switch-init：开关 knob 停左侧）。
        let wants_anim = widget.wants_anim();
        let id = self.alloc(widget, Some(parent), props);
        if let Some(p) = self.node_mut(parent) {
            p.children.push(id);
        }
        if wants_anim {
            self.request_anim(id);
        }
        self.invalidate_measure(parent);
        // 父节点的**画法**也可能取决于子节点集合（带内容槽的控件：有子节点就把正文让给
        // 子节点）。只失效量测的话，若新子节点没改变父节点的尺寸，父节点不会重画 ——
        // 症状是「插进去的子节点已排布好，父控件却还画着上一帧的正文」。
        self.invalidate_paint(parent);
        id
    }

    /// 删除节点及其子树。其绘制范围计入损伤；焦点 / 捕获 / 悬停引用一并清除。
    pub fn remove(&mut self, id: WidgetId) {
        if id == self.root || id == self.overlay || !self.contains(id) {
            return;
        }
        let parent = self.node(id).and_then(|n| n.parent);
        let mut stack = vec![id];
        let mut doomed = Vec::new();
        while let Some(cur) = stack.pop() {
            if let Some(n) = self.node(cur) {
                stack.extend(n.children.iter().copied());
                doomed.push(cur);
            }
        }
        for cur in &doomed {
            if let Some(b) = self.node(*cur).and_then(|n| n.painted_bounds) {
                self.add_damage(b);
            }
        }
        for cur in &doomed {
            if self.focus == Some(*cur) {
                self.focus = None;
            }
            if self.captured == Some(*cur) {
                self.captured = None;
            }
            if self.press_target == Some(*cur) {
                self.press_target = None;
            }
            if self.context_target == Some(*cur) {
                self.context_target = None;
            }
            // 触摸目标被删：该指整段作废（不再投递），按下态目标删掉则只清视觉引用。
            self.touches.retain_mut(|t| {
                if t.target == *cur {
                    return false;
                }
                if t.press_target == Some(*cur) {
                    t.press_target = None;
                }
                true
            });
            self.hover_chain.retain(|h| h != cur);
            self.anim.retain(|a| a != cur);
            self.timers.retain(|(t, _)| t != cur);
            self.parked.retain(|p| p != cur);
            self.popups.retain(|(p, _)| p != cur);
            self.popup_motions.retain(|(p, _)| p != cur);
            self.drop_transition_state(*cur);
            let slot = cur.slot();
            self.nodes[slot] = None;
            self.gens[slot] = self.gens[slot].wrapping_add(1);
            self.free.push(slot);
        }
        // 提示目标 / 弹层随节点删除而失效：清状态并按需收起存活的提示弹层。
        if self.tooltip_pending.is_some_and(|t| !self.contains(t)) {
            self.tooltip_pending = None;
            self.tooltip_delay = None;
            self.tooltip_still = None;
        }
        if self.tooltip_popup.is_some_and(|p| !self.contains(p)) {
            self.tooltip_popup = None;
            self.tooltip_anchor = None;
            self.tooltip_hide = None;
        } else if self.tooltip_anchor.is_some_and(|a| !self.contains(a)) {
            // 锚点已删而弹层尚在：收起弹层。
            if let Some(p) = self.tooltip_popup.take() {
                self.close_popup(p);
            }
        }
        if let Some(p) = parent {
            if let Some(pn) = self.node_mut(p) {
                pn.children.retain(|c| *c != id);
            }
            self.invalidate_measure(p);
            // 与 `insert_boxed_with` 同理：子节点集合变了，父节点的画法就可能变。
            self.invalidate_paint(p);
        }
        self.mark_dirty();
    }

    /// 删除某节点的全部子节点（页面切换用）。
    pub fn clear_children(&mut self, id: WidgetId) {
        for c in self.children(id).to_vec() {
            self.remove(c);
        }
    }

    pub fn children(&self, id: WidgetId) -> &[WidgetId] {
        self.node(id).map(|n| n.children.as_slice()).unwrap_or(&[])
    }

    /// 元素路径（诊断用）：`/ZStack[0]/Stack[1]/Label[2]`，从根往下按子索引。
    ///
    /// 为什么要带类型名：只给 id 的日志在几百个节点的页面上等于没写；只给类型名又分不清
    /// 兄弟。索引 + 类型名能让人直接在 `pages/xxx.rs` 里数到那一行。
    /// 只在出错 / panic 路径调用（会分配字符串），不进稳态帧。
    pub fn path_of(&self, id: WidgetId) -> String {
        let mut segs: Vec<String> = Vec::new();
        let mut cur = Some(id);
        // 深度上限防环（父子链由框架维护，正常不会成环；这里只是不让诊断本身挂死）。
        for _ in 0..256 {
            let Some(c) = cur else { break };
            let Some(n) = self.node(c) else { break };
            let name = n
                .widget
                .as_ref()
                .map(|w| w.type_name().rsplit("::").next().unwrap_or("?"))
                .unwrap_or("?");
            match n.parent.and_then(|p| self.node(p)) {
                Some(p) => {
                    let idx = p.children.iter().position(|x| *x == c).unwrap_or(0);
                    segs.push(format!("{name}[{idx}]"));
                }
                None => segs.push(name.to_string()),
            }
            cur = n.parent;
        }
        segs.reverse();
        format!("/{}", segs.join("/"))
    }

    /// 最近一次命中的元素（诊断用；尚未有过指针事件 → `None`）。
    pub fn last_hit(&self) -> Option<WidgetId> {
        self.last_hit
    }

    /// 命中表是否为空 —— 除两个根容器外，没有任何可见且占面积的节点。
    ///
    /// 用来抓「界面根本没建起来，指针事件照样打进来」：这种树里所有点击都会命中根容器，
    /// 表现为「点了没反应」，从日志上看不出异常。参 BEHAVIOR_CORPUS §一-2。
    /// 只在严格模式调用（O(节点数)）。
    pub fn hit_table_is_empty(&self) -> bool {
        self.nodes.iter().flatten().all(|n| {
            let is_root = n.parent.is_none();
            if is_root {
                return true;
            }
            !(n.props.visible
                && n.rect.size.width > 0.0
                && n.rect.size.height > 0.0)
        })
    }

    /// 严格模式下的「空命中表 + 指针事件」检查（每个指针入口调一次）。
    fn diagnose_empty_hit_table(&self, what: &str) {
        if !diagnostics::strict() {
            return;
        }
        diagnostics::require(!self.hit_table_is_empty(), || {
            format!(
                "{what} 收到指针事件，但命中表为空（除根容器外没有可见且占面积的节点）—— 界面没建起来？"
            )
        });
    }

    pub fn parent(&self, id: WidgetId) -> Option<WidgetId> {
        self.node(id)?.parent
    }

    pub fn props(&self, id: WidgetId) -> Option<LayoutProps> {
        self.node(id).map(|n| n.props)
    }

    /// 修改布局属性。隐藏节点时立即把其子树绘制范围计入损伤。
    pub fn update_props(&mut self, id: WidgetId, f: impl FnOnce(&mut LayoutProps)) {
        let Some(n) = self.node_mut(id) else { return };
        let before = n.props;
        f(&mut n.props);
        let after = n.props;
        if before == after {
            return;
        }
        if before.visible && !after.visible {
            self.flush_subtree_paint(id);
        }
        if !before.visible && after.visible {
            // 重新可见：恢复该子树里被暂停的动画（不确定进度环等）。
            let resume: Vec<WidgetId> = self
                .parked
                .iter()
                .copied()
                .filter(|p| self.is_ancestor_or_self(id, *p))
                .collect();
            self.parked.retain(|p| !resume.contains(p));
            for r in resume {
                self.request_anim(r);
            }
            // 重新可见：确保该节点重画（隐藏期间 needs_paint 被保留但未入队）。
            self.invalidate_paint(id);
        }
        self.invalidate_measure(id);
        if let Some(p) = self.parent(id) {
            self.invalidate_measure(p);
        }
    }

    /// 布局产物（上一帧）。
    pub fn rect(&self, id: WidgetId) -> Option<Rect> {
        self.node(id).map(|n| n.rect)
    }

    pub fn theme(&self) -> &MetroTheme {
        &self.theme
    }

    /// 更换主题（Chorus 推送）：全树重量测重画（字号梯度可能随主题变化）。
    pub fn set_theme(&mut self, theme: MetroTheme) {
        self.theme = theme;
        for n in self.nodes.iter_mut().flatten() {
            n.flags.needs_measure = true;
            n.flags.needs_arrange = true;
            n.flags.needs_paint = true;
            n.flags.paint_queued = true;
            n.flags.needs_realize = true;
        }
        self.paint_queue = self.all_ids();
        self.full_repaint = true;
        self.mark_dirty();
    }

    /// 以具体类型读取控件。
    pub fn get<T: Widget>(&self, id: WidgetId) -> Option<&T> {
        let w: &dyn Widget = self.node(id)?.widget.as_deref()?;
        let any: &dyn Any = w;
        any.downcast_ref::<T>()
    }

    fn get_mut<T: Widget>(&mut self, id: WidgetId) -> Option<&mut T> {
        let w: &mut dyn Widget = self.node_mut(id)?.widget.as_deref_mut()?;
        let any: &mut dyn Any = w;
        any.downcast_mut::<T>()
    }

    /// 布局期写入绘制数据，本帧绘制即消费。
    pub(crate) fn edit_paint_in_layout<T: Widget>(&mut self, id: WidgetId, edit: impl FnOnce(&mut T) -> bool) {
        if self.get_mut::<T>(id).is_some_and(edit) {
            self.invalidate_paint_quiet(id);
        }
    }

    /// App 修改控件的唯一入口。闭包内经 `EditCtx` 声明影响面；未声明按量测失效。
    pub fn edit<T: Widget, R>(
        &mut self,
        id: WidgetId,
        f: impl FnOnce(&mut T, &mut EditCtx) -> R,
    ) -> Option<R> {
        let mut ctx = EditCtx::default();
        let r = f(self.get_mut::<T>(id)?, &mut ctx);
        if ctx.measure || !(ctx.arrange || ctx.paint) {
            self.invalidate_measure(id);
        } else if ctx.arrange {
            self.invalidate_arrange(id);
        }
        // 内容变化必然要重画自身（量测 / 排列失效只保证矩形变化时重画）。
        self.invalidate_paint(id);
        // 闭包把动画目标改了（如 `set_checked`）→ 控件未稳态，登记续帧，
        // 否则 edit 路径的动画同样卡在初值（k-switch-init，与插树同因）。
        let wants_anim = self
            .node(id)
            .and_then(|n| n.widget.as_deref())
            .map(|w| w.wants_anim())
            .unwrap_or(false);
        if wants_anim {
            self.request_anim(id);
        }
        Some(r)
    }

    pub fn set_enabled(&mut self, id: WidgetId, enabled: bool) {
        let Some(n) = self.node_mut(id) else { return };
        if n.flags.disabled != enabled {
            return;
        }
        n.flags.disabled = !enabled;
        // 禁用影响整棵子树的外观。
        let mut stack = vec![id];
        while let Some(cur) = stack.pop() {
            stack.extend(self.children(cur).iter().copied());
            self.invalidate_paint(cur);
        }
        if !enabled && self.focus.is_some_and(|f| self.is_ancestor_or_self(id, f)) {
            self.set_focus(None, false);
        }
    }

    pub fn is_enabled(&self, id: WidgetId) -> bool {
        !self.effectively_disabled(id)
    }

    fn effectively_disabled(&self, id: WidgetId) -> bool {
        let mut cur = Some(id);
        while let Some(c) = cur {
            let Some(n) = self.node(c) else { return true };
            if n.flags.disabled {
                return true;
            }
            cur = n.parent;
        }
        false
    }

    fn effectively_visible(&self, id: WidgetId) -> bool {
        let mut cur = Some(id);
        while let Some(c) = cur {
            let Some(n) = self.node(c) else { return false };
            if !n.props.visible {
                return false;
            }
            cur = n.parent;
        }
        true
    }

    /// `ancestor` 是否为 `id` 自身或其祖先。
    pub fn is_ancestor_or_self(&self, ancestor: WidgetId, id: WidgetId) -> bool {
        let mut cur = Some(id);
        while let Some(c) = cur {
            if c == ancestor {
                return true;
            }
            cur = self.parent(c);
        }
        false
    }

    /// 自身到根的链（含自身，叶 → 根）。
    fn ancestors_inclusive(&self, id: WidgetId) -> Vec<WidgetId> {
        let mut out = Vec::new();
        let mut cur = Some(id);
        while let Some(c) = cur {
            if !self.contains(c) {
                break;
            }
            out.push(c);
            cur = self.parent(c);
        }
        out
    }

    /// 框架维护的交互状态（hover / pressed / focused / disabled）。
    pub fn states_of(&self, id: WidgetId) -> ControlStates {
        self.states(id)
    }

    pub(crate) fn states(&self, id: WidgetId) -> ControlStates {
        let mut s = self.node(id).map(|n| n.state).unwrap_or_default();
        s.disabled = self.effectively_disabled(id);
        s
    }

    // ── 失效 ────────────────────────────────────────────────────────────────

    /// 置脏并推进失效代数。所有「下一帧必须再出帧」的来源都应经此，而非直接写 `dirty`，
    /// 以便 `frame` 分辨「帧内新产生的失效」（参 `invalidate_epoch`）。
    fn mark_dirty(&mut self) {
        self.dirty = true;
        self.invalidate_epoch = self.invalidate_epoch.wrapping_add(1);
    }

    pub fn invalidate_measure(&mut self, id: WidgetId) {
        let mut cur = Some(id);
        while let Some(c) = cur {
            let Some(n) = self.node_mut(c) else { break };
            n.flags.needs_measure = true;
            n.flags.needs_arrange = true;
            // 量测失效的源头是「子树 / 数据变了」—— 需要 realize 的容器（虚拟化列表）
            // 沿祖先链一并标记，下一帧按新视口重新实现（参 ELEMENT_TREE §Ⅳ-bis）。
            n.flags.needs_realize = true;
            cur = n.parent;
        }
        self.mark_dirty();
    }

    /// 只标记本节点需要 realize（滚动偏移变化 / 数据变化这类不动量测缓存的来源）。
    pub fn invalidate_realize(&mut self, id: WidgetId) {
        if let Some(n) = self.node_mut(id) {
            n.flags.needs_realize = true;
            self.mark_dirty();
        }
    }

    pub fn invalidate_arrange(&mut self, id: WidgetId) {
        let mut cur = Some(id);
        while let Some(c) = cur {
            let Some(n) = self.node_mut(c) else { break };
            n.flags.needs_arrange = true;
            cur = n.parent;
        }
        self.mark_dirty();
    }

    pub fn invalidate_paint(&mut self, id: WidgetId) {
        if let Some(n) = self.node_mut(id) {
            n.flags.needs_paint = true;
            self.mark_dirty();
        }
        self.queue_paint(id);
    }

    /// 登记一个节点等待解码就绪（参 SMOOTHNESS_PLAN §Ⅲ-3、裁定 §122）。
    pub fn wait_for_decode(&mut self, id: WidgetId, key: DecodeKey) {
        let waiters = self.decode_waiters.entry(key).or_default();
        if !waiters.contains(&id) {
            waiters.push(id);
        }
    }

    /// 解码就绪批量通知：仅让等待这些键的节点 `invalidate_paint`。
    pub fn on_decode_ready(&mut self, keys: &[DecodeKey]) {
        if keys.is_empty() {
            return;
        }
        for key in keys {
            if let Some(waiters) = self.decode_waiters.remove(key) {
                for id in waiters {
                    if self.contains(id) {
                        self.invalidate_paint(id);
                    }
                }
            }
        }
    }

    /// 只标记 arrange 失效、不置脏。帧内强制重排（弹层位置跟随锚点）用：结果被本帧
    /// arrange 消费，不应触发额外帧。参 `frame` 第 3 步。
    fn invalidate_arrange_quiet(&mut self, id: WidgetId) {
        let mut cur = Some(id);
        while let Some(c) = cur {
            let Some(n) = self.node_mut(c) else { break };
            n.flags.needs_arrange = true;
            cur = n.parent;
        }
    }

    /// 只标记量测失效、不置脏。帧内框架自身产生且会被本帧 measure 消费的失效用
    /// （尺寸变化 / 重排时改矩形的重画），不应触发额外帧。
    fn invalidate_measure_quiet(&mut self, id: WidgetId) {
        let mut cur = Some(id);
        while let Some(c) = cur {
            let Some(n) = self.node_mut(c) else { break };
            n.flags.needs_measure = true;
            n.flags.needs_arrange = true;
            n.flags.needs_realize = true;
            cur = n.parent;
        }
    }

    /// 只要求重画、不置脏。帧内框架自身改矩形后的重画用（本帧 paint 步会消费）。
    fn invalidate_paint_quiet(&mut self, id: WidgetId) {
        if let Some(n) = self.node_mut(id) {
            n.flags.needs_paint = true;
        }
        self.queue_paint(id);
    }

    /// 框架统一动画推进入口（`UpdateCtx::animate` / `PaintCtx::animate` 的底层）：
    /// 按本帧真实经过时间推进 `anim`，未到稳态自动登记动画帧（控件无需再手动请求）。
    pub(crate) fn animate<A: Animation>(&mut self, id: WidgetId, anim: &mut A) -> f64 {
        anim.advance(self.frame_dt);
        if !anim.is_steady() {
            self.request_anim(id);
        }
        anim.value()
    }

    pub(crate) fn request_anim(&mut self, id: WidgetId) {
        if !self.anim.contains(&id) {
            self.anim.push(id);
        }
        self.mark_dirty();
    }

    /// 请求 `secs` 秒后调用该节点的 `update`（光标闪烁、延时提示这类低频唤醒）。
    /// 同一节点只保留最早的一个。与 `request_anim_frame` 不同：等待期间不占帧。
    pub(crate) fn request_timer(&mut self, id: WidgetId, secs: f64) {
        let secs = secs.max(0.0);
        match self.timers.iter_mut().find(|(t, _)| *t == id) {
            Some((_, left)) => *left = left.min(secs),
            None => self.timers.push((id, secs)),
        }
    }

    /// 推进定时器（外壳每次循环调用，含空闲兜底唤醒）。到期者转入动画 tick 并置脏。
    /// 工具提示计时也在此推进（等待期不占帧，靠 `next_timer` 唤醒）。
    pub fn tick_timers(&mut self, dt: f64) {
        self.tick_tooltip(dt);
        // 弹层动画计时：外壳传的是**真实经过时间**（定时器口径，可与帧时钟不同步），
        // 正好是「这段动画该结束了吗」该用的钟。不产生绘制，也不需要逐帧出帧。
        self.tick_popup_motions(dt);
        if self.timers.is_empty() {
            return;
        }
        let mut due = Vec::new();
        self.timers.retain_mut(|(id, left)| {
            *left -= dt;
            if *left <= 0.0 {
                due.push(*id);
                false
            } else {
                true
            }
        });
        for id in due {
            self.request_anim(id);
        }
    }

    /// 最近一个定时器还剩多久（外壳可据此安排唤醒；无定时器为 None）。
    pub fn next_timer(&self) -> Option<f64> {
        let widget = self.timers.iter().map(|(_, l)| *l).reduce(f64::min);
        let tooltip = [self.tooltip_delay, self.tooltip_hide]
            .into_iter()
            .flatten()
            .reduce(f64::min);
        // 弹层动画的兜底截止时刻：到点要醒来收尾（空闲时外壳按它安排唤醒，不必逐帧出帧）。
        let popup = self
            .popup_motions
            .iter()
            .map(|(_, st)| {
                let enter = st.enter.map(|e| {
                    e.duration_ms as f64 + e.delay_ms as f64 + POPUP_EXIT_GRACE_MS
                        - PopupMotionState::elapsed_ms(st.enter_started)
                });
                let exit = st.exit.map(|e| {
                    e.duration_ms as f64 + e.delay_ms as f64 + POPUP_EXIT_GRACE_MS
                        - PopupMotionState::elapsed_ms(st.exit_started)
                });
                match (enter, exit) {
                    (Some(a), Some(b)) => a.min(b),
                    (a, b) => a.or(b).unwrap_or(f64::INFINITY),
                }
            })
            .reduce(f64::min)
            .map(|ms| (ms.max(0.0)) / 1000.0);
        match (widget, tooltip, popup) {
            (a, b, Some(c)) => [a, b].into_iter().flatten().reduce(f64::min).map_or(Some(c), |m| Some(m.min(c))),
            (a, b, None) => match (a, b) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            },
        }
    }

    pub(crate) fn push_action(&mut self, from: WidgetId, action: Action) {
        self.actions.push((from, action));
    }

    /// 由框架 / 控件库代码在事件之外发动作（如 `MetroFrame::navigate` 的导航完成）。
    /// App 侧与控件动作同一队列、同一处理路径。
    pub fn emit_action(&mut self, from: WidgetId, action: Action) {
        self.push_action(from, action);
    }

    /// 取走本批控件动作（App 在输入处理后调用）。
    pub fn take_actions(&mut self) -> Vec<(WidgetId, Action)> {
        std::mem::take(&mut self.actions)
    }

    // ── 应用内动作注册表（tp-b3）────────────────────────────────────────────

    /// 动作注册表（菜单 / 命令条在 measure / paint 里读显示名与快捷键文本）。
    pub fn actions(&self) -> &ActionRegistry {
        &self.action_registry
    }

    /// 动作注册表（应用在 `TreeApp::build` 里注册 / 改绑）。
    pub fn actions_mut(&mut self) -> &mut ActionRegistry {
        &mut self.action_registry
    }

    /// 助记符下划线是否可见（Alt 按下时由键盘路由发布）。
    pub fn mnemonics_visible(&self) -> bool {
        self.mnemonics_visible
    }

    /// 发布助记符下划线状态。状态变化时整幅重画：菜单可能在弹层表面里，
    /// 逐节点失效拿不到它们的 id，而 Alt 的按下 / 收起是低频动作，整幅的代价可接受。
    pub fn set_mnemonics_visible(&mut self, visible: bool) {
        if self.mnemonics_visible == visible {
            return;
        }
        self.mnemonics_visible = visible;
        self.request_full_repaint();
    }

    /// 触发一个注册表动作：入队 [`Self::take_commands`]，由外壳交给应用。
    ///
    /// 返回是否接受（动作存在且可用）。读屏动作与快捷键共用这条队列 ——
    /// 两条来源最后都落到外壳的同一次派发里（参 tp-b3 §做什么 4）。
    pub fn invoke_action(&mut self, id: &ActionId) -> bool {
        if !self.action_registry.get(id).is_some_and(|e| e.enabled) {
            return false;
        }
        self.pending_commands.push(id.clone());
        true
    }

    /// 取走待派发的动作标识（外壳在输入处理后调用）。
    pub fn take_commands(&mut self) -> Vec<ActionId> {
        std::mem::take(&mut self.pending_commands)
    }

    /// 是否需要出新帧（有失效 / 动画 / 状态变化）。
    pub fn needs_frame(&self) -> bool {
        // 有挂起动画时须持续出帧以推进超时（空表判断，非遍历）。
        self.dirty
            || !self.anim.is_empty()
            || !self.inline_transitions.is_empty()
            || !self.gated_starts.is_empty()
            || !self.gated_clips.is_empty()

    }

    /// 节点是否标记为待绘（paint dirty）。
    pub fn is_paint_dirty(&self, id: WidgetId) -> bool {
        self.node(id).is_some_and(|n| n.flags.needs_paint)
    }

    fn add_damage(&mut self, r: Rect) {
        if r.size.width <= 0.0 || r.size.height <= 0.0 {
            return;
        }
        self.damage = Some(match self.damage {
            Some(d) => union(d, r),
            None => r,
        });
    }

    fn flush_subtree_paint(&mut self, id: WidgetId) {
        let mut stack = vec![id];
        while let Some(cur) = stack.pop() {
            stack.extend(self.children(cur).iter().copied());
            let old = self.node_mut(cur).and_then(|n| {
                n.paint.clear();
                n.paint_after.clear();
                n.flags.needs_paint = true;
                n.painted_bounds.take()
            });
            self.queue_paint(cur);
            if let Some(b) = old {
                self.add_damage(b);
            }
        }
        self.mark_dirty();
    }

    // ── 实现钩子（参 §Ⅳ-bis）───────────────────────────────────────────────

    /// 对「`wants_realize()` 且被标记 `needs_realize`」的可见节点调用 `Widget::realize`。
    /// 先序执行；回调里插入的新子节点若自身需要 realize，将在下一帧处理（本帧 measure 仍会量测它）。
    fn realize_dirty(&mut self, engine: &TextEngine) {
        let mut ids = Vec::new();
        for r in [self.root, self.overlay] {
            self.collect_realize(r, &mut ids);
        }
        if ids.is_empty() {
            return;
        }
        for id in ids {
            let Some(mut w) = self.node_mut(id).and_then(|n| n.widget.take()) else {
                continue;
            };
            {
                let mut ctx = RealizeCtx {
                    tree: self,
                    id,
                    engine,
                };
                w.realize(&mut ctx);
            }
            if let Some(n) = self.node_mut(id) {
                n.widget = Some(w);
                // 回调里 insert / remove / invalidate_measure 会再次标记本节点；本帧已实现，
                // 视为已消费 —— 连续重复 realize 会与「避免每帧调用」的初衷相悖。
                n.flags.needs_realize = false;
            }
        }
    }

    // ── 主画面转场（无合成图层）。参 transitions.rs `InlineTransition` ──────────

    /// 发起主画面转场后保证有下一帧（树可能正静止）。
    pub(crate) fn request_inline_frame(&mut self) {
        self.mark_dirty();
    }

    /// 节点当前的主画面转场呈现值（偏移已对齐物理像素）；没有或已是中性值时为 `None`。
    pub(crate) fn inline_visual(&self, id: WidgetId) -> Option<(Point, f32, f32)> {
        let t = self.inline_transitions.get(&id)?;
        let (off, op, scale) = t.visual;
        // 偏移对齐物理像素：文字按整像素落位，滑动中不发虚、不抖（图层路径由合成器采样，
        // 这里是客户端重画，必须自己对齐）。
        let s = kanesumi_canvas::surface_scale().max(1.0);
        let off = Point::new((off.x * s).round() / s, (off.y * s).round() / s);
        // 缩放中性值留 1e-4 余量：缓动尾巴上的 0.9999 不值得多一层命令。
        if off.x == 0.0 && off.y == 0.0 && op >= 1.0 && (scale - 1.0).abs() < 1e-4 {
            return None;
        }
        Some((off, op, scale))
    }

    /// 子树实际绘制范围（各节点 `damage_bounds` 之并；裁剪子项的节点收进自身矩形）。
    fn inline_extent(&self, id: WidgetId) -> Option<Rect> {
        let n = self.node(id)?;
        let clips = n.widget.as_ref().is_none_or(|w| w.clips_children());
        let mut kids: Option<Rect> = None;
        let mut stack: Vec<WidgetId> = n.children.clone();
        while let Some(cur) = stack.pop() {
            let Some(c) = self.node(cur) else { continue };
            if !c.props.visible {
                continue;
            }
            if let Some(b) = c.damage_bounds {
                kids = Some(kids.map_or(b, |k| union(k, b)));
            }
            stack.extend(c.children.iter().copied());
        }
        if clips {
            kids = kids.and_then(|k| k.intersect(n.rect));
        }
        match (n.damage_bounds, kids) {
            (Some(a), Some(b)) => Some(union(a, b)),
            (a, b) => a.or(b),
        }
    }

    /// 推进全部主画面转场：首帧起跑（t=0 = 第一次合成，不是发起时刻 —— 建页本身可能
    /// 花掉十几毫秒，按发起时刻计会吞掉开头几帧；之后按帧 dt 累计），每帧把新旧呈现位置都记成损伤，
    /// 走完即移除（终值 = 原位、不透明，与图层路径终态一致）。
    pub(crate) fn tick_inline_transitions(&mut self, dt: f64) {
        if self.inline_transitions.is_empty() {
            return;
        }
        let ids: Vec<WidgetId> = self.inline_transitions.keys().copied().collect();
        for id in ids {
            if !self.contains(id) {
                self.inline_transitions.remove(&id);
                continue;
            }
            let prev = self.inline_visual(id);
            let Some(t) = self.inline_transitions.get_mut(&id) else { continue };
            let done = t.advance(dt);
            if done {
                self.inline_transitions.remove(&id);
            }
            let next = self.inline_visual(id);
            if prev == next && !done {
                continue;
            }
            if let Some(ext) = self.inline_extent(id) {
                // 缩放 ≤ 1（钻取入场 0.8→1.0）时未缩放外接框是超集，按它记损伤只会多报；
                // 放大态（返回 1.2→1.0）按最大缩放把框向外扩，避免边缘漏画。
                for v in [prev, next] {
                    let (off, _, scale) = v.unwrap_or((Point::ORIGIN, 1.0, 1.0));
                    let k = scale.max(1.0);
                    let cx = ext.origin.x + ext.size.width * 0.5;
                    let cy = ext.origin.y + ext.size.height * 0.5;
                    let w = ext.size.width * k;
                    let h = ext.size.height * k;
                    self.add_damage(Rect::new(
                        cx - w * 0.5 + off.x,
                        cy - h * 0.5 + off.y,
                        w,
                        h,
                    ));
                }
            }
            self.mark_dirty();
        }
    }

    /// 是否有待实现的节点（判据与 `collect_realize` 相同，找到一个即返回）。
    fn realize_pending(&self) -> bool {
        let mut ids = Vec::new();
        for r in [self.root, self.overlay] {
            self.collect_realize(r, &mut ids);
            if !ids.is_empty() {
                return true;
            }
        }
        false
    }

    fn collect_realize(&self, id: WidgetId, out: &mut Vec<WidgetId>) {
        let Some(n) = self.node(id) else { return };
        if !n.props.visible {
            return;
        }
        if n.flags.needs_realize
            && n.widget.as_ref().is_some_and(|w| w.wants_realize())
        {
            out.push(id);
        }
        for &c in &n.children {
            self.collect_realize(c, out);
        }
    }

    // ── 帧 ──────────────────────────────────────────────────────────────────

    /// 出一帧：动画 tick → 布局 → 绘制 → 拼接 + 损伤。
    ///
    /// `dt` 为**真实经过时间**（秒，外壳未限幅）—— 动画据此按墙钟推进，掉帧不拉长总时长。
    /// 帧末只清「帧开始前就存在」的 `dirty`；帧内新产生的失效（布局 / 绘制 / 动画推进中）
    /// 经 `invalidate_epoch` 识别并留到下一帧（参 ELEMENT_TREE §帧调度）。
    pub fn frame(&mut self, engine: &TextEngine, size: Size, dt: f64) -> FrameOutput {
        self.frame_with_layout(engine, size, dt, |_| {})
    }

    /// 当前帧布局完成后、绘制及图层同步前同步依赖几何的视觉属性。
    /// 回调不得重建树、失效量测或执行 I/O。参 ELEMENT_TREE §Ⅰ「当前帧布局后的视觉同步」。
    ///
    /// 返回的场景归调用方所有（每次新建 `Scene`，会分配）；外壳请用 [`Tree::frame_into`]
    /// 复用缓冲 —— 稳态帧在那条路上是**零分配**的（参 BEHAVIOR_CORPUS §一-3）。
    pub fn frame_with_layout(
        &mut self,
        engine: &TextEngine,
        size: Size,
        dt: f64,
        after_layout: impl FnOnce(&mut Self),
    ) -> FrameOutput {
        let mut scene = Scene::default();
        let mut out = self.frame_with_layout_into(engine, size, dt, after_layout, &mut scene);
        out.scene = scene;
        // 调用方拿到的是这一帧的真实场景：即便内部判定「内容没变」没有重组，
        // 交出去的也必须是完整的一份（`out` 里的旧内容已经被搬过来了）。
        out.reused = false;
        out
    }

    /// 完整主表面 Scene 与稳定命令身份同步导出。旧 Scene 结构与出帧接口不变。
    /// 身份由同一 compose 遍历产生；局部 damage 不得裁掉 GPU 需要保留的其他节点。
    pub fn frame_keyed_into(&mut self, engine: &TextEngine, size: Size, dt: f64, out: &mut Scene) -> FrameOutput {
        let collect = self.collect_scene_keys;
        let damage_cull = self.damage_cull;
        self.collect_scene_keys = true;
        self.damage_cull = false;
        let frame = self.frame_into(engine, size, dt, out);
        self.collect_scene_keys = collect;
        self.damage_cull = damage_cull;
        frame
    }

    /// 最近一次 keyed 主表面的命令键，与该次 out.commands 按位置一一对应。
    /// 旧入口若重组了场景则此表失效并返回空；弹层/独立图层不混进主表面身份。
    pub fn scene_command_keys(&self) -> &[SceneCommandKey] {
        if self.scene_keys_valid { &self.scene_keys } else { &[] }
    }

    /// 出帧到调用方自持的 `Scene` 缓冲（外壳复用同一份缓冲，稳态帧零分配）。
    ///
    /// 约定：`out` 应当是**上一次本树写出的同一份缓冲**。稳态（无失效 / 无损伤 / 尺寸不变 /
    /// 动画空）时本函数**不碰** `out`，并在返回值里用 [`FrameOutput::reused`] 说明这一点；
    /// 否则 `out` 被清空重写（保留容量）。缓冲被别人追加过（外壳叠右键菜单）时指纹对不上，
    /// 会退化成正常重组 —— 宁可多算一帧，不能把菜单残留画到下一帧。
    pub fn frame_into(
        &mut self,
        engine: &TextEngine,
        size: Size,
        dt: f64,
        out: &mut Scene,
    ) -> FrameOutput {
        self.frame_with_layout_into(engine, size, dt, |_| {}, out)
    }

    /// [`Tree::frame_into`] + 布局后视觉同步回调。
    pub fn frame_with_layout_into(
        &mut self,
        engine: &TextEngine,
        size: Size,
        dt: f64,
        after_layout: impl FnOnce(&mut Self),
        out: &mut Scene,
    ) -> FrameOutput {
        let epoch0 = self.invalidate_epoch;
        // 分段计时器：开关关闭时为 `None`，下面的每个 `if let` 都不取时钟（热路径零开销）。
        // 参 docs/ELEMENT_TREE.md §Ⅴ-bis。
        let mut clock = self.phase_timing.then(PhaseClock::start);
        self.frame_dt = dt;
        self.frame_painted.clear();
        self.frame_content.clear();
        // 内容就绪门控：推进挂起动画的等待时长，超时者解挂放行（早于 sync_layers，
        // 解挂产生的 pending_starts 本帧即被 flush）。
        self.tick_gated();
        if self.engine.is_none() {
            self.engine = Some(engine.clone());
        }
        let size = size.normalized();
        if size != self.size {
            self.size = size;
            // 本帧即重排重画，quiet 版避免多出一帧（参 ELEMENT_TREE §帧调度）。
            self.invalidate_measure_quiet(self.root);
            self.invalidate_measure_quiet(self.overlay);
            self.full_repaint = true;
        }

        // 1. 动画：只允许动视觉（UpdateCtx 不提供量测失效）。
        for id in std::mem::take(&mut self.anim) {
            // 不可见节点的动画暂停：不 tick、不让外壳逐帧重画（隐藏的不确定进度环曾无限请求帧）。
            if !self.effectively_visible(id) {
                if self.contains(id) && !self.parked.contains(&id) {
                    self.parked.push(id);
                }
                continue;
            }
            let Some(mut w) = self.node_mut(id).and_then(|n| n.widget.take()) else {
                continue;
            };
            let mut ctx = UpdateCtx { tree: self, id };
            w.update(&mut ctx, dt);
            if let Some(n) = self.node_mut(id) {
                n.widget = Some(w);
            }
        }
        if let Some(c) = clock.as_mut() {
            c.mark(Stage::Animate);
        }

        // 2. 实现钩子：虚拟化容器在 measure 之前按上一帧视口增删子节点（参 §Ⅳ-bis）。
        self.realize_dirty(engine);
        if let Some(c) = clock.as_mut() {
            c.mark(Stage::Realize);
        }

        // 3. 布局。弹层位置依赖锚点矩形 —— 有弹层时每帧重排覆盖层（弹层子树本身有缓存，代价只是重算槽位）。
        // 用 quiet 版：结果在本帧 arrange 中被消费，不应计为「帧内新失效」而多出一帧。
        if !self.popups.is_empty() {
            self.invalidate_arrange_quiet(self.overlay);
        }
        let full = Rect::new(0.0, 0.0, size.width, size.height);
        self.measure_node(self.root, size, engine);
        if let Some(c) = clock.as_mut() {
            c.mark(Stage::Measure);
        }
        self.arrange_node(self.root, full, engine);
        if let Some(c) = clock.as_mut() {
            c.mark(Stage::Arrange);
        }
        let bounds = self.popup_bounds();
        self.measure_node(self.overlay, bounds.size, engine);
        if let Some(c) = clock.as_mut() {
            c.mark(Stage::Measure);
        }
        self.arrange_node(self.overlay, bounds, engine);
        if let Some(c) = clock.as_mut() {
            c.mark(Stage::Arrange);
        }
        // 3b. 同帧二次实现：首次出现的虚拟化容器在第 2 步还没有矩形，只能拿表面尺寸猜视口；
        // 布局得到真实宽度后列数一变就再次请求实现。旧做法留到下一帧 —— 下一帧把整页卡片
        // 删掉重建、重画一遍（2026-12-08 KWin 真机：每次切页第二帧卡片区整块重画、节点建两遍）。
        // 这里当帧补一次实现 + 布局：第一轮建出的节点还没画过，删掉不记损伤，整页只画一次。
        // 只补一轮，避免容器之间互相请求成环。
        if self.realize_pending() {
            self.realize_dirty(engine);
            self.measure_node(self.root, size, engine);
            self.arrange_node(self.root, full, engine);
            let bounds = self.popup_bounds();
            self.measure_node(self.overlay, bounds.size, engine);
            self.arrange_node(self.overlay, bounds, engine);
            if let Some(c) = clock.as_mut() {
                c.mark(Stage::Realize);
            }
        }
        self.validate_focus();
        after_layout(self);
        if cfg!(debug_assertions) {
            self.check_containment();
        }
        // 布局尾（焦点校验 + `after_layout` 视觉同步）计入排布：它同样是「布局后才有的」工作。
        if let Some(c) = clock.as_mut() {
            c.mark(Stage::Arrange);
        }

        // 4. 绘制脏节点：只处理待绘集合（不再每帧递归整棵树找 needs_paint）。
        // 集合里的悬垂 id（已删除）与不可见节点在 paint_node 内跳过。
        for id in std::mem::take(&mut self.paint_queue) {
            self.paint_node(id, engine);
        }
        // 4b. 主画面转场（无合成图层）：按真实时钟推进呈现值，记新旧位置的损伤。放在绘制
        // 之后：新页首帧刚画出来，子树范围此时才有，平移后的位置才能记进损伤。
        self.tick_inline_transitions(dt);
        if let Some(c) = clock.as_mut() {
            c.mark(Stage::Paint);
        }

        // 5. 拼接。剔除条件 = 表面 ∩ 本帧 damage（局部帧只拼与 damage 相交的节点；
        // 全量帧退化为表面）。与 damage 不相交的命令光栅器本就裁掉 / 不画，跳过安全。
        // 参 ELEMENT_TREE「compose 剔除」。
        let frame_damage = if self.full_repaint { None } else { self.damage };
        let surface = Rect::new(0.0, 0.0, size.width, size.height);
        let cull = match frame_damage {
            Some(d) if self.damage_cull => d.intersect(surface),
            _ => Some(surface),
        };
        // 稳态判定在布局之后：布局 / 绘制里若又产生了失效，这里必须重组。
        let reused = self.can_reuse_scene(out, epoch0);
        if !reused {
            out.commands.clear();
            let mut keys = self.collect_scene_keys.then(|| std::mem::take(&mut self.scene_keys));
            if let Some(keys) = keys.as_mut() { keys.clear(); }
            self.compose(self.root, out, cull, keys.as_mut());
            // 遮罩：任一打开的弹层要求时，在覆盖层之前整面压暗（弹层自身画在遮罩之上）。
            // 分离模式下弹层在别的表面上，主表面不压暗也不画覆盖层。
            if !self.detached_popups && self.popups.iter().any(|(_, s)| s.scrim) {
                out.fill_rect(
                    self.theme.overlay_color,
                    Rect::new(0.0, 0.0, size.width, size.height),
                );
                scene_identity::mark(keys.as_mut(), self.scene_key_owner, self.overlay, Phase::Scrim, 1);
            }
            if !self.detached_popups {
                self.compose(self.overlay, out, cull, keys.as_mut());
            }
            if let Some(keys) = keys {
                debug_assert_eq!(keys.len(), out.commands.len());
                self.scene_keys = keys;
            }
            self.scene_keys_valid = self.collect_scene_keys;
            self.composed_len = out.commands.len();
            self.composed_fingerprint = rect_fingerprint(out);
        }

        // 5b. 图层：逐个拼子树内容，变了才产出 Content（内容只在真变化时重新提交）。
        self.sync_layers();
        // 5c. 转场：图层建好后发出暂存的初值 + Animate（Create → 初值 → Animate）。
        self.flush_pending_starts();
        // 拼接段到此为止：其后的 IME 上下文与帧记账属于「段外」，不计入任何一段。
        if let Some(c) = clock.as_mut() {
            c.mark(Stage::Compose);
        }

        // 6. 焦点控件的 IME 上下文（用本帧布局与排版）。
        self.ime = self.focus.and_then(|f| {
            let n = self.node(f)?;
            n.widget.as_ref()?.ime(n.rect, &self.theme, engine)
        });

        let full = self.full_repaint;
        self.full_repaint = false;
        self.damage = None;
        // 帧内产生过失效（布局改矩形 / 实现钩子增删 / 绘制期登记动画等）→ 留给下一帧；
        // 否则本帧工作已消费干净，可以进入空闲。
        self.dirty = self.invalidate_epoch != epoch0;
        self.publish_content_stats();
        self.frame_phases = clock.map_or(FramePhases::default(), |c| c.phases);
        FrameOutput {
            // 场景在调用方缓冲里（`frame_with_layout` 会把 `out` 搬进来并清掉 reused）。
            scene: Scene::default(),
            reused,
            damage: frame_damage,
            full,
            animating: !self.anim.is_empty() || !self.inline_transitions.is_empty(),
            painted: std::mem::take(&mut self.frame_painted),
            phases: self.frame_phases,
        }
    }

    /// 稳态帧判定：本帧一个失效都没有，且调用方缓冲还是本树上次写出的那份。
    ///
    /// 判据宁可**偏保守**（少复用一帧），也不能把旧内容当新内容交出去 —— 复用的代价是
    /// 一次错误的整屏重绘，不复用的代价只是这一帧多分配几百字节。
    fn can_reuse_scene(&self, out: &Scene, epoch0: u64) -> bool {
        (!self.collect_scene_keys || self.scene_keys_valid)
            && !self.dirty
            && !self.full_repaint
            && self.damage.is_none()
            && self.paint_queue.is_empty()
            && self.anim.is_empty()
            && self.inline_transitions.is_empty()
            && self.invalidate_epoch == epoch0
            && self.composed_len == out.commands.len()
            && self.composed_fingerprint == rect_fingerprint(out)
    }

    pub(crate) fn measure_node(
        &mut self,
        id: WidgetId,
        available: Size,
        engine: &TextEngine,
    ) -> Size {
        if !layout_trace_enabled() {
            return self.measure_node_inner(id, available, engine);
        }
        let t0 = Instant::now();
        self.layout_probe.push(LayoutProbe::default());
        let out = self.measure_node_inner(id, available, engine);
        self.finish_layout_probe(LayoutStage::Measure, id, t0);
        out
    }

    /// 结算一层布局计时：总耗时记到父层，自身耗时到门限就落一行。
    fn finish_layout_probe(&mut self, stage: LayoutStage, id: WidgetId, t0: Instant) {
        let probe = self.layout_probe.pop().unwrap_or_default();
        let total = t0.elapsed().as_secs_f32() * 1000.0;
        let self_ms = (total - probe.child_measure_ms - probe.child_arrange_ms).max(0.0);
        if let Some(parent) = self.layout_probe.last_mut() {
            match stage {
                LayoutStage::Measure => parent.child_measure_ms += total,
                LayoutStage::Arrange => parent.child_arrange_ms += total,
            }
        }
        if self_ms < layout_trace_threshold() {
            return;
        }
        let name = self
            .node(id)
            .and_then(|n| n.widget.as_ref())
            .map_or("?", |w| w.type_name());
        let rect = self.rect(id).unwrap_or(Rect::new(0.0, 0.0, 0.0, 0.0));
        log::info!(
            "layout_trace t={} stage={} id={} type={name} rect={:.0},{:.0} {:.0}x{:.0} ms={self_ms:.2} total={total:.2} child_measure={:.2} child_arrange={:.2}",
            trace_now_ms(),
            stage.name(),
            id.to_u64(),
            rect.origin.x,
            rect.origin.y,
            rect.size.width,
            rect.size.height,
            probe.child_measure_ms,
            probe.child_arrange_ms,
        );
    }

    fn measure_node_inner(&mut self, id: WidgetId, available: Size, engine: &TextEngine) -> Size {
        let available = sanitize(available);
        let Some(n) = self.node(id) else {
            return Size::ZERO;
        };
        if !n.props.visible {
            return Size::ZERO;
        }
        if !n.flags.needs_measure && n.last_available == Some(available) {
            return n.desired;
        }
        let props = n.props;
        let inner = props.inner_available(available);
        // 先清 needs_measure（并记录约束）：measure 期内控件若再 `invalidate_measure`，
        // 标记会保留到下一帧，不会被本帧末尾清掉（参 ELEMENT_TREE §帧调度）。
        if let Some(n) = self.node_mut(id) {
            n.flags.needs_measure = false;
            n.last_available = Some(available);
        }
        let Some(mut w) = self.node_mut(id).and_then(|n| n.widget.take()) else {
            return Size::ZERO;
        };
        let mut ctx = MeasureCtx {
            tree: self,
            id,
            engine,
        };
        let content = sanitize(w.measure(&mut ctx, inner));
        let content = props.clamp_size(content);
        let mut desired = props.margin.grow(content);
        // 期望尺寸不超出可用约束（无界轴除外）。
        if available.width.is_finite() {
            desired.width = desired.width.min(available.width);
        }
        if available.height.is_finite() {
            desired.height = desired.height.min(available.height);
        }
        if let Some(n) = self.node_mut(id) {
            n.widget = Some(w);
            n.desired = desired;
        }
        desired
    }

    pub(crate) fn arrange_node(&mut self, id: WidgetId, slot: Rect, engine: &TextEngine) {
        if !layout_trace_enabled() {
            return self.arrange_node_inner(id, slot, engine);
        }
        let t0 = Instant::now();
        self.layout_probe.push(LayoutProbe::default());
        self.arrange_node_inner(id, slot, engine);
        self.finish_layout_probe(LayoutStage::Arrange, id, t0);
    }

    fn arrange_node_inner(&mut self, id: WidgetId, slot: Rect, engine: &TextEngine) {
        let slot = slot.normalized();
        let Some(n) = self.node(id) else { return };
        if !n.props.visible {
            return;
        }
        let props = n.props;
        let desired = n.desired;
        // 默认样式层（参 DEFAULT_ELEGANCE_PLAN §三-1）：`Auto` = 应用没设本地值，
        // 取控件默认样式的对齐（XAML「未设本地值时取 Style setter」）。
        // 从未量测过的节点（父容器没在 measure 步问过它，例如收起态 Expander 的子节点）
        // 没有可信的自然尺寸：`Auto` 按旧行为 `Stretch` 兜底 —— 与「拿不到 widget 默认样式
        // 时按 Stretch」同一规则，否则 `Start` / `Center` 会把零期望尺寸排成零矩形。
        let (default_h, default_v) = if n.last_available.is_some() {
            n.widget
                .as_ref()
                .map(|w| w.default_align())
                .unwrap_or((Align::Stretch, Align::Stretch))
        } else {
            (Align::Stretch, Align::Stretch)
        };
        let inner_slot = props.margin.deflate(slot);
        let content_desired = props.margin.shrink(desired);
        let (x, w) = resolve_axis(
            inner_slot.origin.x,
            inner_slot.size.width,
            content_desired.width,
            props.width,
            props.min.width,
            props.max.width,
            resolve_default_align(props.h_align, default_h),
        );
        let (y, h) = resolve_axis(
            inner_slot.origin.y,
            inner_slot.size.height,
            content_desired.height,
            props.height,
            props.min.height,
            props.max.height,
            resolve_default_align(props.v_align, default_v),
        );
        let rect = Rect::new(x, y, w, h);
        // 几何不变量（参 BEHAVIOR_CORPUS §一-4）：debug 构建下任何 LayoutProps 产出的矩形
        // 都不得为负尺寸 / 含 NaN。默认只打印元素路径；`KANESUMI_STRICT=1` 下 panic。
        if cfg!(debug_assertions) {
            diagnostics::check_rect("arrange", rect, || self.path_of(id));
        }
        let (rect_changed, arrange_pending) = {
            let Some(n) = self.node_mut(id) else { return };
            (n.rect != rect, n.flags.needs_arrange)
        };
        if !rect_changed && !arrange_pending {
            return;
        }
        if let Some(n) = self.node_mut(id) {
            n.rect = rect;
            n.flags.needs_arrange = false;
        }
        // 矩形变化 → 内容位置变，需重画。quiet：本帧 paint 步会消费，不应多出一帧。
        if rect_changed {
            self.invalidate_paint_quiet(id);
        }
        let Some(mut wdg) = self.node_mut(id).and_then(|n| n.widget.take()) else {
            return;
        };
        let mut ctx = ArrangeCtx {
            tree: self,
            id,
            engine,
        };
        wdg.arrange(&mut ctx, rect);
        if let Some(n) = self.node_mut(id) {
            n.widget = Some(wdg);
        }
    }

    /// 绘制单个脏节点（不再递归：待绘集合已由 `invalidate_paint` 等维护）。
    fn paint_node(&mut self, id: WidgetId, engine: &TextEngine) {
        let Some(n) = self.node(id) else { return };
        if !n.flags.needs_paint {
            return;
        }
        // 不可见（自身或祖先）不画：保留 needs_paint，释放队列位，待重新可见时再入队。
        if !self.effectively_visible(id) {
            if let Some(n) = self.node_mut(id) {
                n.flags.paint_queued = false;
            }
            return;
        }
        let rect = n.rect;
        let state = self.states(id);
        // 先清 needs_paint / 去重位：绘制期内控件若再 `invalidate_paint`（如动画推进），
        // 会重新入队并留到下一帧，不会被本帧末尾吞掉（参 ELEMENT_TREE §帧调度）。
        if let Some(n) = self.node_mut(id) {
            n.flags.needs_paint = false;
            n.flags.paint_queued = false;
        }
        let Some(mut w) = self.node_mut(id).and_then(|n| n.widget.take()) else {
            // 控件正被回调持有（理论上不会出现在此）：留下次再画。
            return;
        };
        // 内容入场计时：只量登记过的弹层根（面板自绘行），不含布局 / 表面提交。
        let content_rows = self.content_motion_nodes.get(&id).copied();
        let paint_t0 = Instant::now();
        // 上一帧的声明与绘制范围先取出来：绘制期 `ctx` 独占 `Tree`，出帧后才能再读。
        let declared_prev = self.node(id).and_then(|n| n.paint_damage);
        self.own_paint_damage = None;
        let mut scene = Scene::default();
        let mut ctx = PaintCtx {
            tree: self,
            id,
            engine,
            rect,
            state,
        };
        w.paint(&mut ctx, &mut scene);
        let mut after = Scene::default();
        w.paint_after(&mut ctx, &mut after);
        let paint_ms = paint_t0.elapsed().as_secs_f32() * 1000.0;
        // pf-3：冷启动首帧 190 ms 全落在 paint 段，只有一个整段分不出是文本塑形、图标还是
        // 容器。`KANESUMI_PAINT_TRACE=1` 时把单节点 ≥ 1 ms 的绘制逐条写出（缺省关，热路径
        // 只多一次 OnceLock 读）。字段与 `Widget::type_name` 同源，便于回填报告。
        if paint_ms >= 1.0 && paint_trace_enabled() {
            log::info!(
                "paint_trace t={} id={} type={} path={} rect={:.0},{:.0} {:.0}x{:.0} ms={paint_ms:.2} cmds={}",
                trace_now_ms(),
                id.to_u64(),
                w.type_name(),
                self.path_of(id),
                rect.origin.x,
                rect.origin.y,
                rect.size.width,
                rect.size.height,
                scene.commands.len() + after.commands.len(),
            );
        }
        // 焦点视觉画在节点外一圈，一并计入绘制范围。
        let mut bounds = w.paint_overflow().inflate(rect);
        if w.focusable() && w.focus_visual() {
            bounds = crate::props::Insets::all(FOCUS_VISUAL_THICKNESS).inflate(bounds);
        }
        // 图层 / 滚动器子树的内容不进主场景（compose 剔除），重画只更新其内容缓冲，
        // 不得记入主表面损伤——否则滚动期间每帧虚报半幅，主表面无谓整段重传（fp4b）。
        // 例外：滚动器根**自身**的 paint / paint_after 留在主表面（视口装饰，即滚动条），
        // 它的移动必须记损伤；否则外壳跳过主表面光栅，内容已滚到底而拇指停在原处
        // （2026-12-04 Settings 截图：offset 96、拇指纹丝不动）。
        let own_on_main = match self.enclosing_composited_root(id) {
            None => true,
            Some(root) => {
                root == id && self.scrollers.contains_key(&id) && !self.layers.contains_key(&id)
            }
        };
        let in_layer_subtree = !own_on_main;
        // 纯容器（自己一笔不画、上一帧也没画）不算损伤来源：覆盖层 / 根容器覆盖整表面，
        // 只要它被重画就把整表面记成损伤 —— 弹层一开就退化成全量帧。2026-11-12 实测：
        // 420×320 表面 + 120×40 弹层 ⇒ damage 整表面。子节点各自的绘制范围仍照记。
        let own_empty = scene.commands.is_empty() && after.commands.is_empty();
        let prev_empty = self
            .node(id)
            .is_none_or(|n| n.paint.is_empty() && n.paint_after.is_empty());
        // 本帧实际改动范围：命令外接框 ∪ 焦点框（焦点框由 compose 按当前焦点画在节点外一圈）。
        let ring = (self.focus == Some(id) && self.focus_keyboard && w.focusable() && w.focus_visual())
            .then(|| crate::props::Insets::all(FOCUS_VISUAL_THICKNESS).inflate(rect));
        let drawn = match (
            kanesumi_canvas::commands_bounds(scene.commands.iter().chain(after.commands.iter())),
            ring,
        ) {
            (Some(a), Some(b)) => Some(union(a, b)),
            (a, b) => a.or(b),
        };
        // 控件声明的本帧重画范围（`PaintCtx::damage`）。声明过就按「上一帧声明 ∪ 本帧
        // 声明」计损伤：一个节点画多行的控件（侧栏 / 列表）靠它把行内悬停的损伤从整块
        // 收到那一行。从声明退回未声明的帧按整块绘制范围算，宁可多报也不漏。
        let declared = self.own_paint_damage.take();
        if !(in_layer_subtree || (own_empty && prev_empty)) {
            let old = self.node(id).and_then(|n| n.damage_bounds);
            if declared_prev.is_some() || declared.is_some() {
                if let Some(r) = declared_prev {
                    self.add_damage(r);
                }
                if let Some(r) = declared {
                    self.add_damage(r);
                } else if let Some(d) = drawn {
                    // 本帧不再声明：按整块绘制范围重画，避免上一帧声明漏掉的变化留在屏上。
                    self.add_damage(d);
                }
            } else {
                if let Some(o) = old {
                    self.add_damage(o);
                }
                if let Some(d) = drawn {
                    self.add_damage(d);
                }
            }
        }
        // 非空绘制 = 本帧有内容进入提交缓冲。交给外壳提交后经 `report_content_committed` 汇报。
        if !scene.commands.is_empty() || !after.commands.is_empty() {
            self.frame_painted.push(id);
        }
        if let Some(n) = self.node_mut(id) {
            n.widget = Some(w);
            n.paint = scene.commands;
            n.paint_after = after.commands;
            n.painted_bounds = Some(bounds);
            n.damage_bounds = drawn;
            n.paint_damage = declared;
            // 不在此清 needs_paint / paint_queued —— 绘制期新产生的失效已在上面入队。
        }
        if let Some(rows) = content_rows
            && let Some(popup) = self.enclosing_popup(id)
        {
            let e = self.frame_content.entry(popup).or_default();
            e.content_ms += paint_ms;
            e.rows = e.rows.max(rows);
        }
    }

    /// `id` 所属的（最近的）打开弹层根；不在任何弹层里 → None。
    fn enclosing_popup(&self, mut id: WidgetId) -> Option<WidgetId> {
        loop {
            if self.popups.iter().any(|(p, _)| *p == id) {
                return Some(id);
            }
            id = self.parent(id)?;
        }
    }

    /// 帧末发布内容重画统计：本帧没有重画的弹层写 0（清掉上一帧的旧值）。
    fn publish_content_stats(&self) {
        let mut next = std::collections::BTreeMap::new();
        for (pid, _) in &self.popups {
            if let Some(s) = self.frame_content.get(pid)
                && s.rows > 0
            {
                next.insert(pid.to_u64(), *s);
            }
        }
        POPUP_CONTENT_STATS.with(|m| *m.borrow_mut() = next);
    }

    /// 拼接 `id` 子树到 Scene。`cull` = 有效裁剪矩形（`None` = 不剔除，弹层独立 Surface 用）；
    /// 节点绘制范围（`painted_bounds`，含 overflow）与 `cull` 不相交 → **整棵子树跳过**
    /// （含 `paint_after` 与焦点视觉）。进入裁剪子容器时与容器矩形求交，随深度收窄。
    /// 参 ELEMENT_TREE「compose 剔除」。
    fn compose(&self, id: WidgetId, scene: &mut Scene, cull: Option<Rect>, keys: Option<&mut Vec<SceneCommandKey>>) {
        // 主画面转场：子树照常拼，再把本段命令整体平移 + 乘透明度。子树内另有转场的
        // 已在递归里先变换过，这里再叠一层（位移相加、透明度相乘）。平移后的子树不再按
        // 原位置剔除（cull 传 None）。
        if let Some((off, op, scale)) = self.inline_visual(id) {
            let start = scene.commands.len();
            // 缩放绕节点布局中心（不含转场偏移 —— 偏移随后由 `offset_fade` 统一叠加）。
            let pivot = self.node(id).map_or(Point::ORIGIN, |n| {
                Point::new(
                    n.rect.origin.x + n.rect.size.width * 0.5,
                    n.rect.origin.y + n.rect.size.height * 0.5,
                )
            });
            if (scale - 1.0).abs() > 1e-4 {
                scene.commands.push(SceneCommand::PushScale { scale, origin: pivot });
            }
            self.compose_inner(id, scene, None, keys);
            if (scale - 1.0).abs() > 1e-4 {
                scene.commands.push(SceneCommand::PopScale);
            }
            for c in &mut scene.commands[start..] {
                c.offset_fade(off.x, off.y, op);
            }
            return;
        }
        self.compose_inner(id, scene, cull, keys);
    }

    fn compose_inner(&self, id: WidgetId, scene: &mut Scene, cull: Option<Rect>, mut keys: Option<&mut Vec<SceneCommandKey>>) {
        let Some(n) = self.node(id) else { return };
        if !n.props.visible {
            return;
        }
        // 严格模式：命令里的浮点必须有限（NaN 会让光栅器静默丢图元）。只在这一支付代价。
        if diagnostics::strict() {
            for c in n.paint.iter().chain(n.paint_after.iter()) {
                diagnostics::check_command(c, || self.path_of(id));
            }
        }
        // 图层 / 滚动器子树由合成器子表面承载，不进入外层场景（拼该图层自身内容时除外）。参 layer.rs。
        if self.layers.contains_key(&id) && self.compose_layer.get() != Some(id) {
            return;
        }
        // 滚动器根：内容子树在滚动器子表面，但**视口装饰**（自身 paint_after——滚动条等，
        // 随 offset 变化）留在主表面：进了内容缓冲的话每次滑动都会被误判为内容变化
        // 而重提交（fp4b）。
        if self.scrollers.contains_key(&id) && self.compose_layer.get() != Some(id) {
            let bounds = n.painted_bounds.unwrap_or(n.rect);
            if let Some(c) = cull
                && bounds.intersect(c).is_none()
            {
                return;
            }
            scene_identity::append(scene, keys.as_deref_mut(), self.scene_key_owner, id, Phase::Paint, &n.paint);
            scene_identity::append(scene, keys.as_deref_mut(), self.scene_key_owner, id, Phase::After, &n.paint_after);
            return;
        }
        // 自身绘制范围；从未绘制过的节点退化为其矩形（容器）以避免误裁子树。
        let bounds = n.painted_bounds.unwrap_or(n.rect);
        if let Some(c) = cull
            && bounds.intersect(c).is_none()
        {
            return;
        }
        scene_identity::append(scene, keys.as_deref_mut(), self.scene_key_owner, id, Phase::Paint, &n.paint);
        if !n.children.is_empty() {
            // 滚动器图层的根节点不裁剪：视口裁剪由合成器做（scroller viewport），
            // 若把根矩形 clip 带进内容 Scene，其表面坐标不随滚动平移相消，滑动会被
            // 误判为内容变化而重提交（fp4b）。
            let is_scroller_root =
                self.compose_layer.get() == Some(id) && self.scrollers.contains_key(&id);
            let clip = !is_scroller_root && n.widget.as_ref().is_none_or(|w| w.clips_children());
            if clip {
                scene.push_clip(n.rect);
                scene_identity::mark(keys.as_deref_mut(), self.scene_key_owner, id, Phase::ClipStart, 1);
            }
            // 裁剪子容器收窄剔除；非裁剪容器沿用当前裁剪（绘制仍受祖先约束）。
            let child_cull = if clip {
                match cull {
                    Some(c) => c.intersect(n.rect),
                    None => None,
                }
            } else {
                cull
            };
            for &c in &n.children {
                self.compose(c, scene, child_cull, keys.as_deref_mut());
            }
            if clip {
                scene.pop_clip();
                scene_identity::mark(keys.as_deref_mut(), self.scene_key_owner, id, Phase::ClipEnd, 1);
            }
        }
        scene_identity::append(scene, keys.as_deref_mut(), self.scene_key_owner, id, Phase::After, &n.paint_after);
        // 键盘焦点视觉：框架统一绘制（外 2px 焦点色 + 内 1px 对比色，正典 §Ⅳ），
        // 画在子树之上。只在键盘交互后显示（指针点击不画，`focus_keyboard`）。
        if self.focus == Some(id)
            && self.focus_keyboard
            && n.widget.as_ref().is_some_and(|w| w.focus_visual())
        {
            scene.stroke_rect(
                self.theme.colors.focus_stroke,
                n.rect,
                kanesumi_core::interaction::FOCUS_OUTER_PX,
            );
            let inner = n.rect.inset(
                kanesumi_core::interaction::FOCUS_OUTER_PX,
                kanesumi_core::interaction::FOCUS_OUTER_PX,
                kanesumi_core::interaction::FOCUS_OUTER_PX,
                kanesumi_core::interaction::FOCUS_OUTER_PX,
            );
            scene.stroke_rect(
                kanesumi_core::interaction::focus_inner_color(self.theme.scheme),
                inner,
                kanesumi_core::interaction::FOCUS_INNER_PX,
            );
            scene_identity::mark(keys, self.scene_key_owner, id, Phase::Focus, 2);
        }
    }

    /// 调试断言：可见节点矩形必须落在父矩形内、非 NaN。违反只记错误日志（不 panic）。
    fn check_containment(&self) {
        for (slot, n) in self.nodes.iter().enumerate() {
            let Some(n) = n else { continue };
            let r = n.rect;
            let finite = [r.origin.x, r.origin.y, r.size.width, r.size.height]
                .iter()
                .all(|v| v.is_finite());
            if !finite {
                log::error!("kanesumi-element: 节点 {slot} 矩形非有限 {r:?}");
                continue;
            }
            let Some(p) = n.parent.and_then(|p| self.node(p)) else {
                continue;
            };
            if p.widget.as_ref().is_some_and(|w| w.scrolls_children()) {
                continue;
            }
            if n.props.visible && p.props.visible && !rect_within(r, p.rect) {
                log::error!(
                    "kanesumi-element: 节点 {slot} 越出父矩形 {r:?} ⊄ {:?}",
                    p.rect
                );
            }
        }
    }

    // ── 命中与输入 ──────────────────────────────────────────────────────────

    /// 命中测试：覆盖层优先，其次内容；后画者优先；沿祖先裁剪链。
    pub fn hit(&self, pos: Point) -> Option<WidgetId> {
        self.hit_at(pos, false)
    }

    /// 该点是否落在可交互元素上（可聚焦 / 有视觉状态 / 可拖）。
    ///
    /// 外壳的标题栏拖动区（tb-1）用它区分「空白 → 拖动窗口」与「控件 → 交给应用」：
    /// 命中链上任意一环可交互就算应用的地盘 —— 按钮、搜索框盖住拖动区（WinUI 2 同），
    /// 纯文字与布局容器不算。用 `hit` 的同一套覆盖层 / 裁剪 / 可见性判定，不另造命中规则。
    pub fn interactive_at(&self, pos: Point) -> bool {
        let Some(hit) = self.hit(pos) else { return false };
        self.ancestors_inclusive(hit).into_iter().any(|id| {
            self.node(id)
                .and_then(|n| n.widget.as_ref())
                .is_some_and(|w| w.focusable() || w.has_visual_states() || w.can_drag())
        })
    }

    fn hit_at(&self, pos: Point, for_hover: bool) -> Option<WidgetId> {
        self.hit_rec(self.overlay, pos, None, for_hover)
            .or_else(|| self.hit_rec(self.root, pos, None, for_hover))
    }

    fn hit_rec(
        &self,
        id: WidgetId,
        pos: Point,
        clip: Option<Rect>,
        for_hover: bool,
    ) -> Option<WidgetId> {
        // 退场中的弹层不参与命中：它在视觉上正在消失，不能再接点击（参 FEEL_PLAN §Ⅰ-4）。
        // 外层判断避免命中热路径为空表时也走一次线性查找。
        if !self.popup_motions.is_empty() && self.popup_closing(id) {
            return None;
        }
        let n = self.node(id)?;
        if !n.props.visible {
            return None;
        }
        if let Some(c) = clip
            && !c.contains(pos)
        {
            return None;
        }
        let w = n.widget.as_ref()?;
        let child_clip = if w.clips_children() {
            match clip {
                Some(c) => Some(c.intersect(n.rect)?),
                None => Some(n.rect),
            }
        } else {
            clip
        };
        for &c in n.children.iter().rev() {
            if let Some(h) = self.hit_rec(c, pos, child_clip, for_hover) {
                return Some(h);
            }
        }
        let hit = if for_hover {
            w.hover_hit_test(n.rect, pos)
        } else {
            w.hit_test(n.rect, pos)
        };
        hit.then_some(id)
    }

    /// 投递事件（冒泡事件沿祖先链，禁用节点跳过）。返回是否被处理。
    fn deliver(&mut self, target: WidgetId, event: &Event) -> bool {
        let path = if event.bubbles() {
            self.ancestors_inclusive(target)
        } else {
            vec![target]
        };
        for id in path {
            if self.effectively_disabled(id) {
                continue;
            }
            let Some(mut w) = self.node_mut(id).and_then(|n| n.widget.take()) else {
                continue;
            };
            let mut ctx = EventCtx {
                tree: self,
                id,
                handled: false,
            };
            w.event(&mut ctx, event);
            let handled = ctx.handled;
            if let Some(n) = self.node_mut(id) {
                n.widget = Some(w);
            }
            if handled {
                return true;
            }
        }
        false
    }

    fn set_state(&mut self, id: WidgetId, f: impl FnOnce(&mut ControlStates)) {
        let Some(n) = self.node_mut(id) else { return };
        let before = n.state;
        f(&mut n.state);
        if n.state != before && n.widget.as_ref().is_some_and(|w| w.has_visual_states()) {
            self.invalidate_paint(id);
        }
    }

    /// 指针下的交互目标：自命中节点向上第一个有视觉状态的节点。
    fn interactive_ancestor(&self, id: WidgetId) -> Option<WidgetId> {
        self.ancestors_inclusive(id).into_iter().find(|a| {
            self.node(*a)
                .and_then(|n| n.widget.as_ref())
                .is_some_and(|w| w.has_visual_states())
        })
    }

    /// 更新悬停链并刷新提示目标。`beyond` = 指针已移出 4×4 px 静止容差框（正典 §Ⅲ）；
    /// 容差内的抖动不重置提示计时，超出则视为「动了」。
    fn update_hover(&mut self, pos: Option<Point>, beyond: bool) {
        let mut chain = pos
            .and_then(|p| self.hit_at(p, true))
            .map(|t| self.ancestors_inclusive(t))
            .unwrap_or_default();
        chain.reverse(); // 根 → 叶
        let old = std::mem::take(&mut self.hover_chain);
        for id in old.iter().rev() {
            if !chain.contains(id) {
                self.set_state(*id, |s| s.hovered = false);
                self.deliver(*id, &Event::PointerLeave);
            }
        }
        for id in &chain {
            if !old.contains(id) {
                self.set_state(*id, |s| s.hovered = true);
                self.deliver(*id, &Event::PointerEnter);
            }
        }
        self.hover_chain = chain;
        self.refresh_tooltip(beyond);
    }

    /// 最近一次指针位置（首次指针事件前为 None）。
    pub fn pointer(&self) -> Option<Point> {
        self.pointer
    }

    pub fn pointer_move(&mut self, pos: Point) {
        self.diagnose_empty_hit_table("pointer_move");
        // 静止容差以「提示计时起点」为参照，不是上一次事件：连续 1 px 抖动累计超过
        // 2 px 也应视为动了（否则慢慢漂移永远不重置）。
        let beyond = self
            .tooltip_still
            .or(self.pointer)
            .is_some_and(|from| moved_beyond_tolerance(from, pos));
        self.pointer = Some(pos);
        self.update_hover(Some(pos), beyond);
        // 按下期间，「按下」外观跟随指针是否仍在交互目标上（UWP Button 移出即恢复）。
        if let Some(p) = self.press_target {
            let inside = self
                .hit(pos)
                .is_some_and(|h| self.is_ancestor_or_self(p, h));
            self.set_state(p, |s| s.pressed = inside);
        }
        // 拖动阈值：超过 4 px（正典 `DRAG_THRESHOLD_PX`）才问控件要不要拖出。
        if let (Some(start), Some(candidate)) = (self.press_pos, self.drag_candidate)
            && !self.drag_attempted
            && (pos.x - start.x).hypot(pos.y - start.y)
                >= kanesumi_core::interaction::DRAG_THRESHOLD_PX
        {
            self.drag_attempted = true;
            self.drag_build = None;
            self.drag_icon_build = None;
            self.deliver(candidate, &Event::DragStarting { pos });
            if let Some(mut data) = self.drag_build.take()
                && !data.is_empty()
            {
                if data.actions.is_empty() {
                    data.set_actions(crate::drag::DndActions::COPY);
                }
                self.drag_start = Some(crate::drag::DragStart {
                    data,
                    icon: self.drag_icon_build.take(),
                });
                self.drag_started = true;
            }
        }
        if let Some(t) = self.captured.or_else(|| self.hit(pos)) {
            self.last_hit = Some(t);
            self.deliver(t, &Event::PointerMove { pos });
        }
    }

    pub fn pointer_down(&mut self, pos: Point, button: PointerButton, modifiers: Modifiers) {
        self.diagnose_empty_hit_table("pointer_down");
        self.pointer = Some(pos);
        // 指针按下即收起助记符下划线（Alt 状态已不再有意义）。
        self.set_mnemonics_visible(false);
        // 上一次外点若留下未配对的释放（例如在表面外松手），不能吞掉这一次。
        self.swallow_up = None;
        // 按下即消失：提示在指针按下时立刻收起（正典 §Ⅲ，UWP 行为）。
        self.hide_tooltip();
        // 覆盖层有弹层时：点在所有弹层之外 → LightDismiss（模态则只吞不关）。
        // 提示层是 passthrough 弹层，不参与顶层判定（否则会把点击吞掉）。
        if self.top_popup().is_some() {
            let inside = self.hit_rec(self.overlay, pos, None, false).is_some();
            if !inside {
                self.dismiss_top_popup(DismissCause::OutsideClick);
                // 外点整次点击（按下 + 释放）都不传给下层：菜单项在释放时激活，
                // 只吞按下会把动作漏给底下的控件（正典 §Ⅵ「防误触」）。
                self.swallow_up = Some(button);
                self.mark_dirty();
                return;
            }
        }
        let Some(target) = self.hit(pos) else { return };
        self.last_hit = Some(target);
        self.captured = Some(target);
        // 拖出候选在按下时定一次（拖动阈值只在左键 + can_drag 的命中链上生效）。
        self.drag_start = None;
        self.press_pos = (button == PointerButton::Left).then_some(pos);
        self.drag_attempted = false;
        self.drag_started = false;
        self.drag_candidate = (button == PointerButton::Left).then(|| {
            self.ancestors_inclusive(target).into_iter().find(|id| {
                self.node(*id)
                    .and_then(|n| n.widget.as_ref())
                    .is_some_and(|w| w.can_drag())
            })
        }).flatten();
        if let Some(f) = self
            .ancestors_inclusive(target)
            .into_iter()
            .find(|a| self.is_focusable(*a))
        {
            self.set_focus(Some(f), false);
        }
        if button == PointerButton::Left
            && let Some(p) = self.interactive_ancestor(target)
            && !self.effectively_disabled(p)
        {
            self.press_target = Some(p);
            self.set_state(p, |s| s.pressed = true);
        }
        if button == PointerButton::Right {
            self.context_target = Some(target);
        }
        self.deliver(
            target,
            &Event::PointerDown {
                pos,
                button,
                modifiers,
            },
        );
    }

    /// 双击：外壳在第二次按下之后调用。投给按下时的命中目标（捕获者）或当前命中。
    pub fn pointer_double(&mut self, pos: Point, button: PointerButton) {
        if let Some(t) = self.captured.or_else(|| self.hit(pos)) {
            self.deliver(t, &Event::DoubleTapped { pos, button });
        }
    }

    pub fn pointer_up(&mut self, pos: Point, button: PointerButton, modifiers: Modifiers) {
        self.diagnose_empty_hit_table("pointer_up");
        self.pointer = Some(pos);
        let was_drag = self.drag_started;
        self.press_pos = None;
        self.drag_candidate = None;
        self.drag_attempted = false;
        self.drag_started = false;
        // 轻量关闭吞掉的那次释放：不投递、不合成 Click，只更新悬停。
        if self.swallow_up == Some(button) {
            self.swallow_up = None;
            self.update_hover(Some(pos), false);
            return;
        }
        if let Some(t) = self.captured.take().or_else(|| self.hit(pos)) {
            // 右键菜单在**释放**时弹出（INTERACTION_CANON §Ⅱ/§Ⅵ，Win32 `WM_CONTEXTMENU`）：
            // 目标 = 按下瞬间命中的元素（按下即捕获），位置 = 松开点。
            // 次序在 `PointerUp` **之前** —— librarian 桌面格子的「按下登记意图、
            // 释放弹菜单」既有流程（`ContextRequested` 登记 → `PointerUp` 发菜单动作）
            // 依赖这一先后，不能照抄 Win32 的 Up-先-Context-后。
            if button == PointerButton::Right {
                self.deliver(t, &Event::ContextRequested { pos });
            }
            self.deliver(
                t,
                &Event::PointerUp {
                    pos,
                    button,
                    modifiers,
                },
            );
        }
        if button == PointerButton::Left
            && let Some(p) = self.press_target.take()
        {
            self.set_state(p, |s| s.pressed = false);
            let inside = self
                .hit(pos)
                .is_some_and(|h| self.is_ancestor_or_self(p, h));
            if inside && self.contains(p) && !was_drag {
                self.deliver(p, &Event::Click);
            }
        }
        self.update_hover(Some(pos), false);
    }

    pub fn pointer_leave(&mut self) {
        if self.captured.is_none() {
            self.update_hover(None, false);
        }
    }

    // ── 触摸（tp-b5）────────────────────────────────────────────────────────
    //
    // 与指针路径共用命中测试、焦点路由与交互祖先的按下态；**不**共用悬停链与捕获：
    // 触摸不产生悬停（手指按住时没有「悬停」语义），多指各自持目标，互不覆盖。
    // 高层语义（点按 / 长按 / 拖动）由框架派生，控件只需实现自己关心的一档。

    fn touch_index(&self, id: u32) -> Option<usize> {
        self.touches.iter().position(|t| t.id == id)
    }

    /// 触点落下。`id` 为 Wayland 触点身份，同一 id 重复落下先按取消结算旧状态。
    pub fn touch_down(&mut self, id: u32, pos: Point) {
        self.diagnose_empty_hit_table("touch_down");
        // 漏收 up / cancel 时同 id 再次落下：旧状态不能带进新手势（多指不串账）。
        if self.touch_index(id).is_some() {
            self.touch_cancel(id);
        }
        self.hide_tooltip();
        // 弹层外触摸：轻量关闭并吞掉整次手势（与指针外点同语义，防误触下层）。
        if self.top_popup().is_some() {
            let inside = self.hit_rec(self.overlay, pos, None, false).is_some();
            if !inside {
                self.dismiss_top_popup(DismissCause::OutsideClick);
                self.mark_dirty();
                return;
            }
        }
        let Some(target) = self.hit(pos) else { return };
        self.last_hit = Some(target);
        // 焦点路由与指针按下一致：取命中链上第一个可聚焦祖先，指针焦点不画焦点框。
        if let Some(f) = self
            .ancestors_inclusive(target)
            .into_iter()
            .find(|a| self.is_focusable(*a))
        {
            self.set_focus(Some(f), false);
        }
        let press_target = self
            .interactive_ancestor(target)
            .filter(|p| !self.effectively_disabled(*p));
        if let Some(p) = press_target {
            self.set_state(p, |s| s.pressed = true);
        }
        self.touches.push(TouchPoint {
            id,
            target,
            press_target,
            start: pos,
            last: pos,
            age: 0.0,
            long_press: false,
            dragged: false,
        });
        self.deliver(target, &Event::TouchDown { id, pos });
    }

    /// 触点移动。超过触控拖动阈值（`DRAG_THRESHOLD_TOUCH_PX`）派发一次 `TouchDragStart`。
    pub fn touch_move(&mut self, id: u32, pos: Point) {
        let Some(i) = self.touch_index(id) else {
            return;
        };
        let target = self.touches[i].target;
        let start = self.touches[i].start;
        let press_target = self.touches[i].press_target;
        self.touches[i].last = pos;
        // 「按下」外观跟随触点是否仍在交互目标上（UWP Button 移出即恢复）。
        if let Some(p) = press_target {
            let inside = self
                .hit(pos)
                .is_some_and(|h| self.is_ancestor_or_self(p, h));
            self.set_state(p, |s| s.pressed = inside);
        }
        if !self.touches[i].dragged
            && (pos.x - start.x).hypot(pos.y - start.y)
                >= kanesumi_core::interaction::DRAG_THRESHOLD_TOUCH_PX
        {
            self.touches[i].dragged = true;
            self.deliver(target, &Event::TouchDragStart { id, pos });
        }
        self.deliver(target, &Event::TouchMove { id, pos });
    }

    /// 触点抬起。未超长按时长、未拖动、且仍落在原目标上 → 追加一次 `TouchTap`。
    pub fn touch_up(&mut self, id: u32, pos: Point) {
        let Some(i) = self.touch_index(id) else {
            return;
        };
        let st = self.touches.remove(i);
        if let Some(p) = st.press_target {
            self.set_state(p, |s| s.pressed = false);
        }
        // 先 Up 后 Tap：与指针「先 PointerUp 后 Click」的相对次序一致。
        self.deliver(st.target, &Event::TouchUp { id, pos });
        if !st.long_press && !st.dragged {
            // 与指针 Click 同一判据：抬起点落在交互祖先（按钮）内即可，不要求还在最深的子节点上。
            let anchor = st.press_target.unwrap_or(st.target);
            let inside = self
                .hit(pos)
                .is_some_and(|h| self.is_ancestor_or_self(anchor, h));
            if inside && self.contains(st.target) {
                let handled = self.deliver(st.target, &Event::TouchTap { id, pos });
                // 兼容既有控件：无人接管 TouchTap 时补一次指针等价的 Click。
                // 接管了 TouchTap 的控件自行处理，不再收到 Click（避免一次点按触发两次）。
                if !handled
                    && let Some(p) = st.press_target
                    && self.contains(p)
                {
                    self.deliver(p, &Event::Click);
                }
            }
        }
    }

    /// 合成器取消该触点：清掉全部状态，不派生点按 / 长按 / 拖动。
    pub fn touch_cancel(&mut self, id: u32) {
        let Some(i) = self.touch_index(id) else {
            return;
        };
        let st = self.touches.remove(i);
        if let Some(p) = st.press_target {
            self.set_state(p, |s| s.pressed = false);
        }
        self.deliver(st.target, &Event::TouchCancel { id });
    }

    /// 取消全部触点（`wl_touch.cancel` 的整段语义）。
    pub fn touch_cancel_all(&mut self) {
        let ids: Vec<u32> = self.touches.iter().map(|t| t.id).collect();
        for id in ids {
            self.touch_cancel(id);
        }
    }

    /// 推进按住时长（秒）并派发到期长按。由宿主每轮按真实经过时间调用。
    ///
    /// 不放进 `frame`：空闲时没有帧回调，长按必须靠宿主定时唤醒才能到点。
    pub fn touch_tick(&mut self, dt: f64) {
        if dt <= 0.0 || self.touches.is_empty() {
            return;
        }
        let threshold = LONG_PRESS_MS as f64 / 1000.0;
        let mut fired: Vec<(WidgetId, u32, Point)> = Vec::new();
        for t in &mut self.touches {
            t.age += dt;
            // 已拖动的手指不再有长按语义（拖动优先，避免两种手势同时成立）。
            if !t.long_press && !t.dragged && t.age >= threshold {
                t.long_press = true;
                fired.push((t.target, t.id, t.last));
            }
        }
        for (target, id, pos) in fired {
            self.deliver(target, &Event::TouchLongPress { id, pos });
            self.mark_dirty();
        }
    }

    /// 距最近一次长按派发还有多久（秒）；无待触发触点 → None。宿主据此安排空闲唤醒。
    pub fn touch_next_wake(&self) -> Option<f64> {
        let threshold = LONG_PRESS_MS as f64 / 1000.0;
        self.touches
            .iter()
            .filter(|t| !t.long_press && !t.dragged)
            .map(|t| (threshold - t.age).max(0.0))
            .reduce(f64::min)
    }

    /// 滚动（旧签名）。等价于 `scroll_ex` 的 `Wheel` / `Update` 默认（像素增量）。
    pub fn scroll(&mut self, pos: Point, dx: f32, dy: f32, modifiers: Modifiers) {
        self.scroll_ex(pos, ScrollInput::wheel(dx, dy, modifiers));
    }

    /// 带来源 / 阶段的滚动输入（触控板跟手 + 松手惯性、高精度滚轮）。命中目标后路由。
    /// 派发路径与旧 `scroll` 完全一致（命中 → 冒泡 → 首个处理者截停）。
    pub fn scroll_ex(&mut self, pos: Point, input: ScrollInput) {
        self.diagnose_empty_hit_table("scroll");
        if let Some(t) = self.hit(pos) {
            self.last_hit = Some(t);
            self.deliver(
                t,
                &Event::Scroll {
                    dx: input.dx,
                    dy: input.dy,
                    source: input.source,
                    phase: input.phase,
                    modifiers: input.modifiers,
                },
            );
        }
    }

    /// 键按下。返回是否被消费（未消费的键外壳可另作他用）。
    pub fn key_down(&mut self, key: Key, modifiers: Modifiers) -> bool {
        self.key_down_ex(key, modifiers, false)
    }

    /// 键按下（带重复标记）。`repeat=true` 表示由客户端重复调度产生；控件可据此忽略
    /// 「按住连发」的激活（按钮族），文本输入照常消费。参任务 k-key-repeat §设计 4。
    pub fn key_down_ex(&mut self, key: Key, modifiers: Modifiers, repeat: bool) -> bool {
        // 键盘输入即收起提示（UWP：键盘交互优先于提示）。
        self.hide_tooltip();
        // Alt 按住期间助记符出下划线；松开 Alt 后的第一个普通键收起（只视觉）。
        // 修饰键事件可能晚于 Alt 自身的按键到达，故同时认 Alt_L / Alt_R 的原始 keysym。
        self.set_mnemonics_visible(modifiers.alt || is_alt_keysym(key));
        // 应用内快捷键先于焦点控件（tp-b3）：命中即消费，未命中按原路径投递。
        // 按住连发只派发一次，但必须吞掉重复键 —— 否则 Ctrl+S 按住会在文本框里灌入 s。
        if let Some(id) = self
            .action_registry
            .lookup_shortcut(key, modifiers)
            .map(|e| e.id.clone())
        {
            if !repeat {
                self.invoke_action(&id);
            }
            return true;
        }
        // Alt+助记符（Ctrl / Super 组合不受理，避免抢系统级 Alt 组合）。
        if !repeat && modifiers.alt && !modifiers.ctrl && !modifiers.super_key
            && let Key::Char(c) = key
            && let Some(id) = self
                .action_registry
                .lookup_mnemonic(c)
                .map(|e| e.id.clone())
        {
            self.invoke_action(&id);
            return true;
        }
        let handled = match self.focus {
            Some(f) => self.deliver(f, &Event::KeyDown { key, modifiers, repeat }),
            None => false,
        };
        if handled {
            return true;
        }
        match key {
            Key::Tab => self.focus_next(modifiers.shift),
            Key::Left | Key::Right | Key::Up | Key::Down | Key::Home | Key::End => {
                self.focus_group_move(key)
            }
            Key::Escape => self.dismiss_top_popup(DismissCause::Escape),
            _ => false,
        }
    }

    /// 轻量关闭的单一入口（Esc / 弹层外按下）。返回「这次输入是否被吞掉」。
    ///
    /// 优先级：焦点控件先处理 Esc（逐层回退，`key_down_ex` 先投递）→ 本方法 → 应用。
    /// 外点**总是**吞掉（无论弹层是否真的关闭）：模态弹层只吞不关；正典 §Ⅵ 要求
    /// 关闭用的那次点击不落到底下的控件。Esc 只在真的关掉弹层时算消费。
    pub(crate) fn dismiss_top_popup(&mut self, cause: DismissCause) -> bool {
        let Some((top, spec)) = self.top_popup() else {
            return false;
        };
        match cause {
            DismissCause::Escape => {
                if !spec.light_dismiss {
                    return false;
                }
                self.dismiss_popup(top);
                true
            }
            DismissCause::OutsideClick => {
                if spec.light_dismiss && !spec.modal {
                    self.dismiss_popup(top);
                }
                true
            }
        }
    }

    pub fn preedit(&mut self, text: String, cursor_byte: Option<usize>) -> bool {
        self.deliver_focus(Event::Preedit { text, cursor_byte })
    }

    pub fn commit(&mut self, text: String) -> bool {
        self.deliver_focus(Event::Commit { text })
    }

    pub fn delete_surrounding(&mut self, before_bytes: u32, after_bytes: u32) -> bool {
        self.deliver_focus(Event::DeleteSurrounding {
            before_bytes,
            after_bytes,
        })
    }

    fn deliver_focus(&mut self, e: Event) -> bool {
        match self.focus {
            Some(f) => self.deliver(f, &e),
            None => false,
        }
    }

    /// 表面矩形（逻辑坐标，原点 0,0）。
    pub fn surface(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.width, self.size.height)
    }

    /// 弹层放置区（树坐标）：弹层定位、级联子菜单翻转、对话框居中都以它为界。
    /// 默认 = 表面；外壳经 `set_popup_bounds` 放大（如整个输出）。
    pub fn popup_bounds(&self) -> Rect {
        self.popup_bounds.unwrap_or_else(|| self.surface())
    }

    /// 设置弹层放置区。`None` 恢复为表面。
    pub fn set_popup_bounds(&mut self, bounds: Option<Rect>) {
        if self.popup_bounds != bounds {
            self.popup_bounds = bounds;
            self.invalidate_measure(self.overlay);
            self.full_repaint = true;
            self.mark_dirty();
        }
    }

    /// 弹层分离开关（见字段说明）。
    pub fn set_detached_popups(&mut self, on: bool) {
        if self.detached_popups != on {
            self.detached_popups = on;
            self.full_repaint = true;
            self.mark_dirty();
        }
    }

    pub fn detached_popups(&self) -> bool {
        self.detached_popups
    }

    /// 登记 / 注销某弹层的内容入场（`rows` = 本帧参与入场的行数；0 = 结束）。
    ///
    /// 只影响 `content_ms` / `rows` 计时：面板在 `paint` 里按行加位移 / 透明，
    /// `paint_node` 用本表判断该节点的重画是否算内容段。由 App 在每帧 `tick` 末尾登记，
    /// 动画结束后清 0。参 `ContentFrameStats`。
    pub fn set_content_motion(&mut self, popup: WidgetId, rows: u32) {
        if rows == 0 {
            self.content_motion_nodes.remove(&popup);
        } else {
            self.content_motion_nodes.insert(popup, rows);
        }
    }

    /// 某弹层当前是否登记了内容入场（诊断 / 测试）。
    pub fn content_motion_rows(&self, popup: WidgetId) -> Option<u32> {
        self.content_motion_nodes.get(&popup).copied()
    }

    /// 弹层规格（外壳据 `light_dismiss` 决定是否 `xdg_popup.grab`）。
    pub fn popup_spec(&self, id: WidgetId) -> Option<PopupSpec> {
        self.popups.iter().find(|(p, _)| *p == id).map(|(_, s)| *s)
    }

    /// 弹层子树的绘制范围（树坐标）：节点矩形 ∪ 子树全部 `painted_bounds`。
    /// 级联子菜单画在弹层节点之外，承载表面要按这个范围开。首帧前为节点矩形。
    pub fn popup_extent(&self, id: WidgetId) -> Option<Rect> {
        let mut r = self.rect(id)?;
        let mut stack = vec![id];
        while let Some(n) = stack.pop() {
            let Some(node) = self.node(n) else { continue };
            if !node.props.visible {
                continue;
            }
            if let Some(b) = node.painted_bounds {
                r = union(r, b);
            }
            stack.extend(node.children.iter().copied());
        }
        Some(r)
    }

    /// 单个弹层的 Scene，平移到以 `popup_extent` 左上为原点（外壳直接画进弹层表面）。
    pub fn popup_scene(&self, id: WidgetId) -> Option<Scene> {
        let extent = self.popup_extent(id)?;
        let mut scene = Scene::default();
        // 弹层独立表面：不按 damage 剔除（整幅都要画）。
        self.compose(id, &mut scene, None, None);
        scene.translate(Point::new(-extent.origin.x, -extent.origin.y));
        Some(scene)
    }

    /// 上一帧的排版引擎（首帧之前为 None）。
    pub fn engine(&self) -> Option<&TextEngine> {
        self.engine.as_ref()
    }

    /// 右键按下时的命中元素（上下文菜单只能作用于它）。
    pub fn context_target(&self) -> Option<WidgetId> {
        self.context_target
    }

    // ── 焦点 ────────────────────────────────────────────────────────────────

    fn is_focusable(&self, id: WidgetId) -> bool {
        self.node(id)
            .and_then(|n| n.widget.as_ref())
            .is_some_and(|w| w.focusable())
            && self.effectively_visible(id)
            && !self.effectively_disabled(id)
    }

    pub fn focused(&self) -> Option<WidgetId> {
        self.focus
    }

    /// 当前焦点是否为键盘焦点（外壳换视图后据此决定是否落回停靠位）。
    pub fn focus_is_keyboard(&self) -> bool {
        self.focus_keyboard
    }

    /// 程序化聚焦。不可聚焦 → 忽略并返回 false。
    pub fn focus(&mut self, id: WidgetId, keyboard: bool) -> bool {
        if !self.is_focusable(id) {
            return false;
        }
        self.set_focus(Some(id), keyboard);
        true
    }

    fn set_focus(&mut self, new: Option<WidgetId>, keyboard: bool) {
        let old = self.focus;
        if old == new {
            if self.focus_keyboard != keyboard {
                self.focus_keyboard = keyboard;
                if let Some(id) = new {
                    self.set_state(id, |s| s.keyboard_focused = keyboard);
                    self.invalidate_paint(id);
                }
                self.refresh_tooltip(false);
            }
            return;
        }
        if let Some(o) = old {
            self.set_state(o, |s| {
                s.focused = false;
                s.keyboard_focused = false;
            });
            self.invalidate_paint(o);
            self.deliver(o, &Event::FocusOut);
        }
        self.focus = new;
        self.focus_keyboard = keyboard;
        if let Some(n) = new {
            self.set_state(n, |s| {
                s.focused = true;
                s.keyboard_focused = keyboard;
            });
            self.invalidate_paint(n);
            self.deliver(n, &Event::FocusIn { keyboard });
            if keyboard {
                self.bring_into_view(n);
            }
            // 记进所属焦点组（最近组）的入口记忆：Tab 进组与组间折叠都落回这里。
            if let Some(g) = self.enclosing_focus_group(n)
                && let Some(gn) = self.node_mut(g)
            {
                gn.group_last_focus = Some(n);
            }
        }
        // 焦点变化会改变提示目标：指针悬停优先，其次键盘焦点（正典 §Ⅲ，UWP 行为）。
        self.refresh_tooltip(false);
    }

    /// 请祖先滚动容器把 `id` 滚进视口（由近及远，嵌套滚动逐层处理）。
    pub fn bring_into_view(&mut self, id: WidgetId) {
        let Some(target) = self.rect(id) else { return };
        for anc in self.ancestors_inclusive(id).into_iter().skip(1) {
            let Some(mut w) = self.node_mut(anc).and_then(|n| n.widget.take()) else {
                continue;
            };
            let mut ctx = EventCtx {
                tree: self,
                id: anc,
                handled: false,
            };
            w.bring_into_view(&mut ctx, target);
            if let Some(n) = self.node_mut(anc) {
                n.widget = Some(w);
            }
        }
    }

    /// 某节点是否按滚动偏移排布子节点（`Widget::scrolls_children`）。
    pub fn scrolls_children(&self, id: WidgetId) -> bool {
        self.node(id)
            .and_then(|n| n.widget.as_ref())
            .is_some_and(|w| w.scrolls_children())
    }

    /// Tab 顺序：树先序中可聚焦的节点。顶层弹层为模态时限定在该弹层内（焦点陷阱）。
    pub fn focus_order(&self) -> Vec<WidgetId> {
        let scope = match self.top_popup() {
            Some((top, spec)) if spec.modal => vec![top],
            Some((top, _)) => vec![top, self.root],
            None => vec![self.root],
        };
        let mut out = Vec::new();
        for s in scope {
            self.collect_focusable(s, &mut out);
        }
        out
    }

    fn collect_focusable(&self, id: WidgetId, out: &mut Vec<WidgetId>) {
        let Some(n) = self.node(id) else { return };
        if !n.props.visible || n.flags.disabled {
            return;
        }
        if n.widget.as_ref().is_some_and(|w| w.focusable()) {
            out.push(id);
        }
        for &c in &n.children {
            self.collect_focusable(c, out);
        }
    }

    /// Tab 停靠点：`focus_order` 的焦点组折叠版 —— 每个焦点组整体占一个停靠位，
    /// 组内子项不再单独出现。弹层作用域与 `focus_order` 相同（模态陷阱）。
    fn tab_stops(&self) -> Vec<WidgetId> {
        let scope = match self.top_popup() {
            Some((top, spec)) if spec.modal => vec![top],
            Some((top, _)) => vec![top, self.root],
            None => vec![self.root],
        };
        let mut out = Vec::new();
        for s in scope {
            self.collect_tab_stops(s, &mut out);
        }
        out
    }

    fn collect_tab_stops(&self, id: WidgetId, out: &mut Vec<WidgetId>) {
        let Some(n) = self.node(id) else { return };
        if !n.props.visible || n.flags.disabled {
            return;
        }
        if n.focus_group.is_some() {
            out.push(id);
            return;
        }
        if n.widget.as_ref().is_some_and(|w| w.focusable()) {
            out.push(id);
        }
        for &c in &n.children {
            self.collect_tab_stops(c, out);
        }
    }

    /// 把容器声明为方向键焦点组（`spec = None` 撤销并清入口记忆）。
    /// 语义参 `FocusGroupSpec` 与正典 §Ⅳ。
    pub fn set_focus_group(&mut self, id: WidgetId, spec: Option<FocusGroupSpec>) {
        if let Some(n) = self.node_mut(id)
            && n.focus_group != spec
        {
            n.focus_group = spec;
            n.group_last_focus = None;
        }
    }

    /// 某节点自身的焦点组规格（无则 `None`）。
    ///
    /// 与 `set_focus_group` 成对：列数会随布局重算（网格列数 = 可用宽的函数），
    /// 调用方需要能读回当前值以判断是否要改（并让回归测试钉住同步）。
    pub fn focus_group(&self, id: WidgetId) -> Option<FocusGroupSpec> {
        self.node(id).and_then(|n| n.focus_group)
    }

    /// 某节点所在（或自身即）的最近焦点组。
    fn enclosing_focus_group(&self, id: WidgetId) -> Option<WidgetId> {
        let mut cur = Some(id);
        while let Some(c) = cur {
            let n = self.node(c)?;
            if n.focus_group.is_some() {
                return Some(c);
            }
            cur = n.parent;
        }
        None
    }

    /// `id` 是否仍在组 `g` 的直接管辖范围（`g` 子树内，且不穿过更深的焦点组）。
    fn within_group_scope(&self, id: WidgetId, g: WidgetId) -> bool {
        let mut cur = Some(id);
        while let Some(c) = cur {
            if c == g {
                return true;
            }
            let Some(n) = self.node(c) else { return false };
            if c != id && n.focus_group.is_some() {
                return false;
            }
            cur = n.parent;
        }
        false
    }

    /// 组的入口项：上次键盘焦点仍在其管辖范围内且可聚焦 → 它；否则组内第一个可聚焦项。
    fn group_entry(&self, g: WidgetId) -> Option<WidgetId> {
        if let Some(last) = self.node(g).and_then(|n| n.group_last_focus) {
            if self.is_focusable(last) && self.within_group_scope(last, g) {
                return Some(last);
            }
        }
        self.group_nav_items(g).into_iter().next()
    }

    /// 组 `g` 的导航序列：子树先序中可聚焦项；嵌套焦点组折叠为其入口项（不再下钻）。
    fn group_nav_items(&self, g: WidgetId) -> Vec<WidgetId> {
        let mut out = Vec::new();
        self.collect_group_items(g, g, &mut out);
        out
    }

    fn collect_group_items(&self, id: WidgetId, g: WidgetId, out: &mut Vec<WidgetId>) {
        let Some(n) = self.node(id) else { return };
        if !n.props.visible || n.flags.disabled {
            return;
        }
        if id != g && n.focus_group.is_some() {
            if let Some(entry) = self.group_entry(id) {
                out.push(entry);
            }
            return;
        }
        if self.is_focusable(id) {
            out.push(id);
        }
        for &c in &n.children {
            self.collect_group_items(c, g, out);
        }
    }

    /// 方向键 / Home / End 的焦点组移动（正典 §Ⅳ + 任务 k-keyboard-nav §设计 1）。
    ///
    /// Home / End 作用于最近组；方向键从最近组**向外**找第一个轴匹配的组
    /// （嵌套组跨层：横向缩略图行内按 Down 落到行下方项）。到端不循环但**消费**
    /// 该键（UWP 行为）；无组 / 焦点不可聚焦 / 组为空 → 不消费，交回外壳。
    fn focus_group_move(&mut self, key: Key) -> bool {
        let Some(f) = self.focus else { return false };
        if !self.is_focusable(f) {
            return false;
        }
        let Some(g0) = self.enclosing_focus_group(f) else { return false };
        if matches!(key, Key::Home | Key::End) {
            return self.move_in_group(g0, f, key);
        }
        let mut g = g0;
        loop {
            let Some(spec) = self.node(g).and_then(|n| n.focus_group) else { return false };
            let axis_hit = matches!(
                (spec.axis, key),
                (FocusGroupAxis::Vertical, Key::Up | Key::Down)
                    | (FocusGroupAxis::Horizontal, Key::Left | Key::Right)
                    | (FocusGroupAxis::Grid, Key::Up | Key::Down | Key::Left | Key::Right)
            );
            if axis_hit {
                return self.move_in_group(g, f, key);
            }
            let Some(up) = self
                .node(g)
                .and_then(|n| n.parent)
                .and_then(|p| self.enclosing_focus_group(p))
            else {
                return false;
            };
            g = up;
        }
    }

    fn move_in_group(&mut self, g: WidgetId, f: WidgetId, key: Key) -> bool {
        let Some(spec) = self.node(g).and_then(|n| n.focus_group) else { return false };
        let items = self.group_nav_items(g);
        if items.is_empty() {
            return false;
        }
        if matches!(key, Key::Home | Key::End) {
            let t = if key == Key::Home { items[0] } else { items[items.len() - 1] };
            self.set_focus(Some(t), true);
            return true;
        }
        // 焦点自身的序号；嵌套组的成员按该组折叠成的入口项计。
        let Some(pos) = items
            .iter()
            .position(|i| *i == f)
            .or_else(|| self.collapsed_pos(f, g, &items))
        else {
            return false;
        };
        let last = items.len() - 1;
        let next = match (spec.axis, key) {
            (FocusGroupAxis::Vertical, Key::Up) | (FocusGroupAxis::Horizontal, Key::Left) => {
                pos.checked_sub(1)
            }
            (FocusGroupAxis::Vertical, Key::Down) | (FocusGroupAxis::Horizontal, Key::Right) => {
                (pos < last).then_some(pos + 1)
            }
            (FocusGroupAxis::Grid, Key::Left) if pos % spec.columns > 0 => Some(pos - 1),
            (FocusGroupAxis::Grid, Key::Right)
                if pos % spec.columns + 1 < spec.columns && pos < last =>
            {
                Some(pos + 1)
            }
            (FocusGroupAxis::Grid, Key::Up) => pos.checked_sub(spec.columns),
            (FocusGroupAxis::Grid, Key::Down) if pos + spec.columns <= last => {
                Some(pos + spec.columns)
            }
            _ => None, // 已在端（到端不循环）或组合不发生（轴不匹配已被外层拦截）
        };
        let Some(i) = next else {
            return true;
        };
        self.set_focus(Some(items[i]), true);
        true
    }

    /// 焦点不在导航序列里（在嵌套组内）时，按该嵌套组折叠成的入口项求序号。
    fn collapsed_pos(&self, f: WidgetId, g: WidgetId, items: &[WidgetId]) -> Option<usize> {
        let mut cur = self.node(f).and_then(|n| n.parent);
        while let Some(c) = cur {
            if c == g {
                return None;
            }
            if let Some(i) = items.iter().position(|i| self.is_ancestor_or_self(c, *i)) {
                return Some(i);
            }
            cur = self.node(c).and_then(|n| n.parent);
        }
        None
    }

    /// Tab / Shift+Tab。返回是否有节点获得焦点。
    ///
    /// 焦点组整体占一个停靠位（`tab_stops`）；进组落组内入口项（上次键盘焦点，
    /// 首次为组内首个可聚焦项，正典 §Ⅳ + 任务 k-keyboard-nav §设计 1）。
    pub fn focus_next(&mut self, backward: bool) -> bool {
        let stops = self.tab_stops();
        if stops.is_empty() {
            self.set_focus(None, false);
            return false;
        }
        let n = stops.len();
        // 当前停靠位：焦点自身，或向上第一个占据停靠位的祖先（嵌套组折叠语义）。
        let cur = self.focus.and_then(|f| {
            let mut c = Some(f);
            while let Some(x) = c {
                if let Some(i) = stops.iter().position(|s| *s == x) {
                    return Some(i);
                }
                c = self.node(x).and_then(|nd| nd.parent);
            }
            None
        });
        let mut idx = match cur {
            Some(i) if backward => (i + n - 1) % n,
            Some(i) => (i + 1) % n,
            None if backward => n - 1,
            None => 0,
        };
        // 组停靠位解析为入口项；组空（无可聚焦项）则跳往下一个停靠位。
        for _ in 0..n {
            let stop = stops[idx];
            let target = if self.node(stop).and_then(|nd| nd.focus_group).is_some() {
                self.group_entry(stop)
            } else {
                Some(stop)
            };
            match target {
                Some(t) => {
                    self.set_focus(Some(t), true);
                    return true;
                }
                None => idx = if backward { (idx + n - 1) % n } else { (idx + 1) % n },
            }
        }
        false
    }

    /// 焦点节点被隐藏 / 禁用 / 删除后清除焦点。
    fn validate_focus(&mut self) {
        if let Some(f) = self.focus
            && !self.is_focusable(f)
        {
            self.set_focus(None, false);
        }
    }

    /// 焦点控件的 IME 上下文（上一帧计算）。`None` = 无文本输入焦点。
    pub fn ime_context(&self) -> Option<&ImeContext> {
        self.ime.as_ref()
    }

    // ── 覆盖层 ──────────────────────────────────────────────────────────────

    /// 打开弹层：挂到覆盖层根。返回弹层节点 id。
    ///
    /// 分离模式（外壳另开 xdg_popup 承载）且 `motion` 为缺省时，同时登记入场动画计划 ——
    /// 外壳在弹层表面首帧内容提交后起跑一次（参 `popup_motion`）。退场中重开同一弹层
    /// （同锚点 / 同点位）时，新弹层从**当前呈现值**接续，不跳回起点（参 `continuation`）。
    pub fn open_popup(&mut self, widget: impl Widget, spec: PopupSpec) -> WidgetId {
        if spec.scrim {
            self.full_repaint = true;
        }
        let id = self.insert(self.overlay, widget);
        if self.popup_motion_enabled(&spec) {
            let mut enter = popup_visual(true, popup_edge(&spec));
            if let Some((off, op)) = self.close_old_exiting_popup(&spec) {
                // 退场中重开：起点 = 被打断那一帧的呈现值（库已支持打断接续）。
                enter = enter.continue_from(off, op);
            }
            self.popup_motions.push((
                id,
                PopupMotionState {
                    enter: Some(enter),
                    enter_started: Instant::now(),
                    exit: None,
                    exit_started: Instant::now(),
                },
            ));
        }
        self.popups.push((id, spec));
        id
    }

    /// 该弹层是否走表面动画：只有**分离模式**的弹层有自己的表面可动；
    /// `motion: None`、工具提示（passthrough）不动。
    fn popup_motion_enabled(&self, spec: &PopupSpec) -> bool {
        self.detached_popups && spec.motion == PopupMotion::Default && !spec.passthrough
    }

    /// 弹层表面动画计划（外壳每帧取一次）。`None` = 该弹层不动画。
    pub fn popup_motion(&self, id: WidgetId) -> Option<PopupMotionPlan> {
        let st = self.popup_motion_state(id)?;
        let closing = st.exit.is_some();
        Some(PopupMotionPlan {
            enter: if closing { None } else { st.enter },
            exit: st.exit,
            exit_ms: PopupMotionState::elapsed_ms(st.exit_started),
        })
    }

    fn popup_motion_state(&self, id: WidgetId) -> Option<&PopupMotionState> {
        self.popup_motions
            .iter()
            .find(|(p, _)| *p == id)
            .map(|(_, s)| s)
    }

    /// 该弹层是否正在退场（外壳据此不把输入投给它）。
    pub fn popup_closing(&self, id: WidgetId) -> bool {
        self.popup_motion_state(id).is_some_and(|s| s.exit.is_some())
    }

    /// 帧节拍日志名：`弹层:<锚点角色>`。
    ///
    /// 角色取锚点控件的类型名末段（`ClockButton` / `AvatarButton` 等）——元素树不依赖应用的
    /// 字符串表，类型名是唯一现成的稳定身份。锚点是零宽布局占位（TopBar 的贴边锚点就是
    /// 一个空 `Border`）时改用**面板自身**的类型名：那才是用户看到的那个东西。
    pub fn popup_motion_name(&self, id: WidgetId) -> Option<String> {
        let spec = self.popup_spec(id)?;
        let short = |w: WidgetId| {
            self.type_name(w)
                .rsplit("::")
                .next()
                .unwrap_or("弹层")
                .to_string()
        };
        let role = spec
            .anchor
            .filter(|a| self.contains(*a))
            .map(short)
            .filter(|n| !GENERIC_CONTAINERS.contains(&n.as_str()))
            .unwrap_or_else(|| short(id));
        Some(format!("弹层:{role}"))
    }

    /// 关闭弹层。锚点收到 `Event::PopupClosed`；若焦点原在弹层内，交还锚点
    /// （XAML Flyout 关闭后焦点回到触发器，键盘用户不会「掉焦点」）。
    ///
    /// 开了表面动画的弹层：焦点交还与 `PopupClosed` **立即**发生（应用状态不该等动画），
    /// 节点保留到退场结束（[`Tree::on_popup_motion_done`] / 兜底超时）才移除 —— 期间
    /// `popups()` 仍列出它（外壳还要画），但它不参与输入（`top_popup` 跳过退场者）。
    pub fn close_popup(&mut self, id: WidgetId) {
        // 提示弹层被任意路径关闭：同步清掉提示状态，防止悬垂 id。
        if self.tooltip_popup == Some(id) {
            self.tooltip_popup = None;
            self.tooltip_anchor = None;
            self.tooltip_hide = None;
        }
        let Some(pos) = self.popups.iter().position(|(p, _)| *p == id) else {
            return;
        };
        // 已在退场：不重复发 `PopupClosed`（那会让应用重跑一遍关闭逻辑）。
        if self.popup_closing(id) {
            return;
        }
        let spec = self.popups[pos].1;
        if spec.scrim {
            self.full_repaint = true;
        }
        let focus_inside = self.focus.is_some_and(|f| self.is_ancestor_or_self(id, f));
        let keyboard = self.focus_keyboard;
        let exiting = self.popup_motion_enabled(&spec);
        if exiting {
            // 退场：起跑 PopOut，节点留到 Done。焦点 / 关闭通知同帧结算。
            let exit = popup_visual(false, popup_edge(&spec));
            if let Some((_, st)) = self.popup_motions.iter_mut().find(|(p, _)| *p == id) {
                st.enter = None;
                st.exit = Some(exit);
                st.exit_started = Instant::now();
            } else {
                self.popup_motions.push((
                    id,
                    PopupMotionState {
                        enter: None,
                        enter_started: Instant::now(),
                        exit: Some(exit),
                        exit_started: Instant::now(),
                    },
                ));
            }
            log::debug!(
                "弹层 {id:?} 开始退场（{} ms）：节点留到动画结束",
                self.popup_motion_state(id).and_then(|s| s.exit).map_or(0, |e| e.duration_ms)
            );
            // 分离模式：弹层在自己的表面上，主表面不必因此重画（重画等于白烧一帧）。
            if !self.detached_popups {
                self.mark_dirty();
            }
        } else {
            log::debug!("弹层 {id:?} 立即关闭（motion: None / 非分离模式 / passthrough）");
            self.remove(id);
        }
        if let Some(anchor) = spec.anchor.filter(|a| self.contains(*a)) {
            if focus_inside && !self.focus(anchor, keyboard) {
                // 锚点不可聚焦（Dock 条这类非聚焦容器上的菜单同款）：退到最近的
                // **可聚焦祖先**；没有则显式清空 —— 焦点不得悬在刚移除的弹层节点上
                // 等 `validate_focus` 兜底（「关菜单后焦点不回」缺陷）。
                let fallback = self
                    .ancestors_inclusive(anchor)
                    .into_iter()
                    .filter(|a| *a != anchor)
                    .find(|a| self.is_focusable(*a));
                match fallback {
                    Some(f) => {
                        self.focus(f, keyboard);
                    }
                    None => self.set_focus(None, keyboard),
                }
            }
            self.deliver(anchor, &Event::PopupClosed { popup: id });
        }
    }

    /// 弹层表面动画结束（外壳回报 Done / 被打断，或兜底超时）。
    ///
    /// 退场结束 → 真正移除弹层节点；入场结束 → 摘掉计划（该弹层此后不再需要外壳逐帧推进）。
    pub fn on_popup_motion_done(&mut self, id: WidgetId) {
        if self.popup_closing(id) {
            self.finish_popup_exit(id);
            return;
        }
        self.popup_motions.retain(|(p, _)| *p != id);
    }

    /// 退场结算：摘掉动画状态并移除节点（`popups` 随之少一项，外壳下一帧销毁表面）。
    fn finish_popup_exit(&mut self, id: WidgetId) {
        log::debug!("弹层 {id:?} 退场结束，移除节点");
        self.popup_motions.retain(|(p, _)| *p != id);
        if self.popups.iter().any(|(p, _)| *p == id) {
            self.remove(id);
        }
    }

    /// 检查弹层动画是否该兜底收尾（Done 丢失 / 合成器不支持动画且外壳没回报）。
    ///
    /// 用**墙钟**判到期：弹层动画由合成器按 vsync 推进，而元素树的帧 dt 是「预测呈现时刻」
    /// 之差（无头实测可比墙钟快 2~3 倍）—— 用 dt 判到期会在动画还没放完时就把弹层拆掉
    /// （2026-10-22 实测：150 ms 的退场只呈现了 5 帧就被销毁）。`dt` 只用来做「无事可做」的快路径。
    fn tick_popup_motions(&mut self, _dt: f64) {
        if self.popup_motions.is_empty() {
            return;
        }
        let mut expired: Vec<(WidgetId, bool)> = Vec::new();
        for (id, st) in &self.popup_motions {
            if let Some(enter) = st.enter {
                let done_at = enter.duration_ms as f64 + enter.delay_ms as f64 + POPUP_EXIT_GRACE_MS;
                if PopupMotionState::elapsed_ms(st.enter_started) >= done_at {
                    expired.push((*id, false));
                    continue;
                }
            }
            if let Some(exit) = st.exit {
                let done_at = exit.duration_ms as f64 + exit.delay_ms as f64 + POPUP_EXIT_GRACE_MS;
                if PopupMotionState::elapsed_ms(st.exit_started) >= done_at {
                    expired.push((*id, true));
                }
            }
        }
        for (id, closing) in expired {
            if closing {
                log::warn!("弹层 {id:?} 退场动画未回报 Done，按超时移除（外壳 / 合成器事件丢失）");
                self.finish_popup_exit(id);
            } else {
                log::warn!("弹层 {id:?} 入场动画未回报 Done，摘掉计划");
                self.popup_motions.retain(|(p, _)| *p != id);
            }
        }
    }

    /// 退场中重开同一弹层：把仍在退场的旧弹层按「当前呈现值」结算掉，返回那一刻的视觉值。
    ///
    /// 判据 = 同点位（`at`）或同锚点（`anchor` 相同且都没点位）；`side` 也须一致，
    /// 否则是另一块面板（例如同一个按钮开了不同方向的面板），不该互相打断。
    fn close_old_exiting_popup(&mut self, spec: &PopupSpec) -> Option<(Point, f32)> {
        let old = self
            .popup_motions
            .iter()
            .filter(|(_, st)| st.exit.is_some())
            .map(|(p, st)| (*p, *st))
            .find(|(p, st)| {
                let Some(os) = self.popup_spec(*p) else {
                    return false;
                };
                os.side == spec.side
                    && match (os.at, spec.at) {
                        (Some(a), Some(b)) => a == b,
                        (None, None) => os.anchor == spec.anchor,
                        _ => false,
                    }
                    && st.exit.is_some()
            })?;
        let exit = old.1.exit?;
        let visual = visual_at_ms(&exit, PopupMotionState::elapsed_ms(old.1.exit_started));
        self.finish_popup_exit(old.0);
        Some(visual)
    }

    fn dismiss_popup(&mut self, id: WidgetId) {
        self.push_action(id, Box::new(PopupDismissed));
        self.close_popup(id);
    }

    /// 关闭全部可轻触关闭的弹层（表面失去键盘焦点时，避免「失焦残留」，
    /// 参 CONTEXT_MENU_SPEC §Ⅵ）。模态弹层保留。
    pub fn dismiss_popups(&mut self) {
        // 表面失焦：提示一并收起（不随其他弹层的 light_dismiss 规则）。
        self.hide_tooltip();
        let doomed: Vec<WidgetId> = self
            .popups
            .iter()
            .filter(|(_, s)| s.light_dismiss && !s.modal)
            .map(|(p, _)| *p)
            .collect();
        for p in doomed.into_iter().rev() {
            self.dismiss_popup(p);
        }
    }

    pub fn popups(&self) -> impl Iterator<Item = WidgetId> + '_ {
        self.popups.iter().map(|(p, _)| *p)
    }

    /// 最上层的**参与输入**的弹层（跳过提示这类 `passthrough` 弹层）。轻触关闭 / Esc /
    /// 焦点陷阱 / Tab 范围都以它为准，提示因此不会吃掉点击或抢焦点。
    fn top_popup(&self) -> Option<(WidgetId, PopupSpec)> {
        self.popups
            .iter()
            .rev()
            .find(|(p, s)| !s.passthrough && !self.popup_closing(*p))
            .map(|(p, s)| (*p, *s))
    }

    // ── 工具提示（`set_tooltip`；计时 / 挂载由框架负责）──────────────────────

    /// 给任意元素挂提示文字（空串 = 清除）。指针静止 / 键盘焦点停留满
    /// `TOOLTIP_DELAY_MS` 后由框架在锚点下方（空间不足时上方）显示，再现延迟
    /// `TOOLTIP_RESHOW_MS`、`TOOLTIP_HIDE_MS` 后自动消失，指针离开 / 按下即收起。
    /// 提示不抢焦点、不吃输入（`PopupSpec::passthrough`）。参 INTERACTION_CANON §Ⅲ。
    pub fn set_tooltip(&mut self, id: WidgetId, text: impl Into<String>) {
        let text = text.into();
        if let Some(n) = self.node_mut(id) {
            if text.is_empty() {
                n.tooltip = None;
            } else {
                n.tooltip = Some(text);
            }
        }
        // 目标可能正在显示旧提示：立即按新文字刷新（重开弹层代价可接受，提示低频率）。
        if self.tooltip_anchor == Some(id) {
            self.hide_tooltip();
        }
        self.refresh_tooltip(false);
    }

    /// 清除某元素的提示文字。
    pub fn clear_tooltip(&mut self, id: WidgetId) {
        self.set_tooltip(id, String::new());
    }

    /// 某元素的提示文字。
    pub fn tooltip_text(&self, id: WidgetId) -> Option<&str> {
        self.node(id)?.tooltip.as_deref()
    }

    /// 正在显示的提示弹层节点 id（测试 / 外壳查询用）。
    pub fn tooltip_popup(&self) -> Option<WidgetId> {
        self.tooltip_popup
    }

    /// 提示文字非空且节点可见、未禁用 → 返回其文字。
    fn has_tooltip(&self, id: WidgetId) -> bool {
        self.node(id)
            .and_then(|n| n.tooltip.as_deref())
            .is_some_and(|t| !t.is_empty())
            && self.effectively_visible(id)
            && !self.effectively_disabled(id)
    }

    /// 当前提示目标：指针悬停链最深处有提示的节点优先，其次键盘焦点链（含自身）。
    /// 模态弹层打开时不提示（提示画在覆盖层会盖住模态面板）。
    fn tooltip_candidate(&self) -> Option<WidgetId> {
        if self.popups.iter().any(|(_, s)| s.modal) {
            return None;
        }
        if let Some(t) = self
            .hover_chain
            .iter()
            .rev()
            .find(|id| self.has_tooltip(**id))
        {
            return Some(*t);
        }
        let f = self.focus?;
        self.ancestors_inclusive(f)
            .into_iter()
            .find(|id| self.has_tooltip(*id))
    }

    fn tooltip_delay_ms(reshow: bool) -> f64 {
        let ms = if reshow {
            kanesumi_core::interaction::TOOLTIP_RESHOW_MS
        } else {
            kanesumi_core::interaction::TOOLTIP_DELAY_MS
        };
        ms as f64 / 1000.0
    }

    fn arm_tooltip(&mut self, target: WidgetId, reshow: bool) {
        self.tooltip_pending = Some(target);
        self.tooltip_delay = Some(Self::tooltip_delay_ms(reshow));
        self.tooltip_still = self.pointer;
    }

    /// 悬停 / 焦点变化后重算提示目标与计时。`beyond` = 指针移出了 4×4 px 静止容差框
    /// （正典 §Ⅲ）：容差内的抖动继续走原计时，超出则撤回提示（显示中的收起后重新计时）。
    fn refresh_tooltip(&mut self, beyond: bool) {
        // 指针按下期间不开始新提示（捕获中），避免「按下又冒出来」。
        if self.captured.is_some() {
            return;
        }
        let target = self.tooltip_candidate();
        match (self.tooltip_anchor, target) {
            // 同一目标：只有真的动了才处理 —— 显示中的提示被移动撤回，等待中的重新计时。
            (Some(a), Some(t)) if a == t => {
                if beyond {
                    self.hide_tooltip();
                    self.arm_tooltip(t, false);
                }
            }
            // 已在显示、目标改变：收起旧提示，对相邻目标用再现延迟（100 ms）。
            (Some(_), Some(t)) => {
                self.hide_tooltip();
                self.arm_tooltip(t, true);
            }
            (Some(_), None) => self.hide_tooltip(),
            (None, Some(t)) => {
                if self.tooltip_pending == Some(t) {
                    if beyond {
                        // 指针又动了 —— 静止计时从头来（正典 §Ⅲ）。
                        self.tooltip_delay = Some(Self::tooltip_delay_ms(false));
                        self.tooltip_still = self.pointer;
                    }
                } else {
                    self.arm_tooltip(t, false);
                }
            }
            (None, None) => {
                self.tooltip_pending = None;
                self.tooltip_delay = None;
                self.tooltip_still = None;
            }
        }
    }

    /// 显示当前 `tooltip_pending` 的提示。计时到期时由 `tick_timers` 调用。
    fn show_tooltip(&mut self) {
        let Some(target) = self.tooltip_pending else {
            return;
        };
        self.tooltip_pending = None;
        self.tooltip_delay = None;
        if !self.has_tooltip(target) {
            return;
        }
        let text = self
            .node(target)
            .and_then(|n| n.tooltip.clone())
            .unwrap_or_default();
        // 顶栏 / Dock 等矮表面：外壳放大 `popup_bounds` 并开 xdg_popup，放置自动适用。
        let spec = PopupSpec {
            anchor: Some(target),
            side: PopupSide::Bottom,
            gap: TOOLTIP_GAP,
            light_dismiss: false,
            modal: false,
            scrim: false,
            passthrough: true,
            // 提示是即时反馈：不做表面动画（入场动画会让人等 300 ms 才看到提示）。
            motion: PopupMotion::None,
            ..PopupSpec::default()
        };
        let id = self.open_popup(Tooltip::new(text), spec);
        self.tooltip_anchor = Some(target);
        self.tooltip_popup = Some(id);
        self.tooltip_hide = Some(kanesumi_core::interaction::TOOLTIP_HIDE_MS as f64 / 1000.0);
        self.tooltip_still = self.pointer;
    }

    /// 立即收起提示（不影响其他弹层）。
    fn hide_tooltip(&mut self) {
        self.tooltip_pending = None;
        self.tooltip_delay = None;
        self.tooltip_hide = None;
        self.tooltip_anchor = None;
        self.tooltip_still = None;
        if let Some(p) = self.tooltip_popup.take()
            && self.contains(p)
        {
            self.close_popup(p);
        }
    }

    /// 推进提示计时（与控件定时器一同在 `tick_timers` 里走，等待期不占帧）。
    fn tick_tooltip(&mut self, dt: f64) {
        if let Some(d) = self.tooltip_delay.as_mut() {
            *d -= dt;
            if *d <= 0.0 {
                self.show_tooltip();
            }
            return;
        }
        if let Some(h) = self.tooltip_hide.as_mut() {
            *h -= dt;
            if *h <= 0.0 {
                self.hide_tooltip();
            }
        }
    }

    /// 弹层槽位 = [`crate::placement::place`] 的结果（框架内**唯一**的定位实现）。
    ///
    /// 树这边只做「翻译」：`PopupSpec` 的锚点 / 点锚定 / 方位 / 对齐 / 间隙 → 定位请求，
    /// `bounds` = 外壳给的放置区（矮表面由外壳放大到整个输出，参 `popup_bounds`）。
    /// 翻边 / 滑移 / 夹紧的判据全在 `placement` 里，工具提示、菜单、右键菜单因此共用一套规则。
    pub(crate) fn popup_slot(&self, popup: WidgetId, desired: Size, bounds: Rect) -> Rect {
        let spec = self
            .popups
            .iter()
            .find(|(p, _)| *p == popup)
            .map(|(_, s)| *s)
            .unwrap_or_default();
        let anchor = spec.anchor.and_then(|a| self.rect(a));
        // 没有锚点、也不是点锚定：居中（对话框缺省形态）。
        let side = match (spec.at, anchor, spec.side) {
            (None, None, _) | (_, _, PopupSide::Center) => PopupSide::Center,
            (Some(_), _, _) => PopupSide::Bottom,
            (None, Some(_), s) => s,
        };
        let anchor = match (spec.at, anchor) {
            // 右键菜单 / 指针锚定：零尺寸矩形，落到指针点（CONTEXT_MENU_SPEC §Ⅲ）。
            (Some(p), _) => Rect::new(p.x, p.y, 0.0, 0.0),
            (None, Some(a)) => a,
            (None, None) => Rect::new(bounds.center().x, bounds.center().y, 0.0, 0.0),
        };
        crate::placement::place(crate::placement::PlacementRequest {
            anchor,
            size: desired,
            bounds,
            margin: 0.0,
            // 点锚定不带间隙：面板左上角就落在指针上（CONTEXT_MENU_SPEC §Ⅲ 的旧口径，
            // 命令条 / 右键菜单都靠它；带 4pt 会让菜单离指针一格，点哪儿都不准）。
            gap: if spec.at.is_some() { 0.0 } else { spec.gap },
            side,
            align: spec.align,
        })
        .rect
    }

    // ── 测试 / 诊断 ─────────────────────────────────────────────────────────

    /// 全部存活节点 id（先序，内容根在前、覆盖层在后）。
    pub fn all_ids(&self) -> Vec<WidgetId> {
        let mut out = Vec::new();
        for r in [self.root, self.overlay] {
            let mut stack = vec![r];
            while let Some(c) = stack.pop() {
                out.push(c);
                let mut ch = self.children(c).to_vec();
                ch.reverse();
                stack.extend(ch);
            }
        }
        out
    }

    // ── 图层（G3-c）。参 layer.rs ─────────────────────────────────────────────

    /// 告知本树合成器是否支持 `ether_composition_v1`（外壳在首帧前一次调用）。
    ///
    /// `false` 时整个进程没有合成图层的落点：进行中的转场按 [`Tree::on_layer_unsupported`]
    /// 的终态撤层（节点回主场景自然位置、保持可见），已标记图层与滚动器全部撤下；
    /// 此后 `set_layer` / `set_scroller` 不再建层，`sync_layers` 也不再产出
    /// `Create` / `ScrollerCreate`。参 docs/elegance/reports/perf-1206.md §三-1。
    pub fn set_layers_supported(&mut self, supported: bool) {
        if self.layers_supported == supported {
            return;
        }
        self.layers_supported = supported;
        if supported {
            return;
        }
        self.on_layer_unsupported();
        // on_layer_unsupported 只清转场 id；手工图层可能还挂着起始命令，一并作废。
        self.pending_starts.clear();
        // 无转场的手工图层也撤：没有管理器时它们只能退化成 CPU 整页光栅。
        let ids: Vec<WidgetId> = self.layers.keys().copied().collect();
        for id in ids {
            self.set_layer(id, false);
        }
        self.disable_all_scrollers();
    }

    /// 本树是否有合成图层可用（外壳首帧前告知的能力）。
    pub fn layers_supported(&self) -> bool {
        self.layers_supported
    }

    /// 把节点标为 / 取消图层。图层子树改由独立的合成器子表面承载，主场景整幅重拼一次。
    pub fn set_layer(&mut self, id: WidgetId, on: bool) {
        if on && !self.layers_supported {
            return;
        }
        // 状态没变就什么都不做：非 Ether 上每次转场都会走 `set_layer(id, false)`（transitions
        // 的无图层分支），旧写法无条件整幅重画 —— KWin 上每次切页都多一帧整窗重画
        // （2026-12-08 真机：切页首帧 inc=0、dmg 100%）。
        if on == self.layers.contains_key(&id) {
            return;
        }
        if on {
            self.layers.entry(id).or_default();
        } else {
            // 取消图层：等待中的门控动画作废（目标已不再是图层）。
            self.gated_starts.remove(&id);
            self.gated_clips.remove(&id);
            if let Some(st) = self.layers.remove(&id)
                && st.created
            {
                self.layer_ops.push(LayerOp::Remove { id });
            }
        }
        self.full_repaint = true;
        self.invalidate_paint(id);
    }

    pub fn is_layer(&self, id: WidgetId) -> bool {
        self.layers.contains_key(&id)
    }

    // ── 合成滚动（fp4b）。参 layer.rs「合成滚动」、Ether fp4-compositor-scroll.md §Ⅴ ──

    /// 把节点标为滚动器图层：其子树画进滚动器内容子表面，跟手 / 惯性 / 滚轮动画全部
    /// 由合成器跟踪器完成，本树只按 `offset` 事件换算排布与命中。
    /// 全局开关关着（`set_composed_scroll_enabled(false)`，如 `KANESUMI_NO_SCROLLER=1`）
    /// 时**不标记并返回 false** —— 调用方据此把控件留在自绘路径。
    pub fn set_scroller(&mut self, id: WidgetId, on: bool) -> bool {
        if !on {
            // 本来就不是滚动器：不动（理由同 `set_layer`）。
            let Some(st) = self.scrollers.remove(&id) else {
                return false;
            };
            if st.created {
                self.layer_ops.push(LayerOp::Remove { id });
            }
            self.full_repaint = true;
            self.invalidate_paint(id);
            return false;
        }
        if !self.layers_supported || !composed_scroll_enabled() {
            return false;
        }
        if self.scrollers.contains_key(&id) {
            return true;
        }
        self.scrollers.entry(id).or_default();
        self.full_repaint = true;
        self.invalidate_paint(id);
        true
    }

    pub fn is_scroller(&self, id: WidgetId) -> bool {
        self.scrollers.contains_key(&id)
    }

    /// 自 `id`（含自身）向上的合成子表面根（普通图层或滚动器图层）；不在其子树 → None。
    pub(crate) fn enclosing_composited_root(&self, id: WidgetId) -> Option<WidgetId> {
        self.ancestors_inclusive(id)
            .into_iter()
            .find(|a| self.layers.contains_key(a) || self.scrollers.contains_key(a))
    }

    /// 自 `id`（含自身）向上最近的滚动器图层节点。
    pub(crate) fn enclosing_scroller(&self, id: WidgetId) -> Option<WidgetId> {
        self.ancestors_inclusive(id).into_iter().find(|a| self.scrollers.contains_key(a))
    }

    /// EventCtx 键盘路径：给滚动器节点推一条主动滚动请求（分配 serial）。
    pub(crate) fn push_scroller_request(&mut self, id: WidgetId, request: ScrollerRequest) -> u32 {
        let serial = self.next_layer_serial;
        self.next_layer_serial = self.next_layer_serial.wrapping_add(1).max(1);
        self.layer_ops.push(LayerOp::ScrollerScroll { id, serial, request });
        serial
    }

    /// 合成器回报的滚动偏移（每输出帧至多一次）：交给控件的
    /// `Widget::on_scroller_offset`（更新偏移与失效，不触发内容缓冲重提交）。
    pub fn deliver_scroller_offset(&mut self, id: WidgetId, x: f32, y: f32, present_ns: u64) {
        let Some(mut w) = self.node_mut(id).and_then(|n| n.widget.take()) else {
            return;
        };
        let mut ctx = EventCtx { tree: self, id, handled: false };
        w.on_scroller_offset(&mut ctx, x, y, present_ns);
        if let Some(n) = self.node_mut(id) {
            n.widget = Some(w);
        }
    }

    /// 合成器回报的相位变化（含 `scroll_by` / `scroll_to` 完成时的 serial）。
    pub fn deliver_scroller_state(&mut self, id: WidgetId, phase: u32, serial: u32) {
        let Some(mut w) = self.node_mut(id).and_then(|n| n.widget.take()) else {
            return;
        };
        let mut ctx = EventCtx { tree: self, id, handled: false };
        w.on_scroller_state(&mut ctx, phase, serial);
        if let Some(n) = self.node_mut(id) {
            n.widget = Some(w);
        }
    }

    /// 撤下全部滚动器图层（外壳回报「合成器不支持合成滚动」时）：内容回主表面，
    /// 逐个通知控件复位 composed（回自绘路径），整幅重拼一次。
    pub fn disable_all_scrollers(&mut self) {
        if self.scrollers.is_empty() {
            return;
        }
        let ids: Vec<WidgetId> = self.scrollers.keys().copied().collect();
        for id in ids {
            if self.scrollers.remove(&id).is_some_and(|st| st.created) {
                self.layer_ops.push(LayerOp::Remove { id });
            }
            if let Some(mut w) = self.node_mut(id).and_then(|n| n.widget.take()) {
                w.on_scroller_disabled();
                if let Some(n) = self.node_mut(id) {
                    n.widget = Some(w);
                }
            }
            self.invalidate_paint(id);
        }
        self.full_repaint = true;
    }

    /// 图层是否已向外壳发过 Create（转场起始命令要等建层后才能发）。参 transitions.rs。
    pub(crate) fn layer_created(&self, id: WidgetId) -> bool {
        self.layers.get(&id).is_some_and(|st| st.created)
    }

    // ── 内容就绪门控。参 transitions.rs / docs/ELEMENT_TREE.md「内容就绪与动画门控」──

    /// 节点（含其子树）是否已提交过首个内容。
    pub(crate) fn node_content_ready(&self, id: WidgetId) -> bool {
        self.node(id).is_some_and(|n| n.flags.content_ready)
    }

    /// 置位节点就绪；已经就绪或节点不存在时返回 false。
    pub(crate) fn mark_node_content_ready(&mut self, id: WidgetId) -> bool {
        match self.node_mut(id) {
            Some(n) if !n.flags.content_ready => {
                n.flags.content_ready = true;
                true
            }
            _ => false,
        }
    }

    /// 本帧该节点是否产出了非空绘制（就绪汇报的过滤条件）。
    pub(crate) fn node_has_paint(&self, id: WidgetId) -> bool {
        self.node(id)
            .is_some_and(|n| !n.paint.is_empty() || !n.paint_after.is_empty())
    }

    /// 本帧真实经过时间（秒）。门控等待时长据此推进。
    pub(crate) fn frame_dt(&self) -> f64 {
        self.frame_dt
    }

    /// 请求合成器动画（位移 / 不透明度）。动画期间树不重画、不量测；完成经外壳回报。
    ///
    /// **内容就绪门控**：目标子树尚未提交首个内容时挂起（排队，不丢弃），就绪 / 超时后
    /// 从当前呈现时刻起跑。参 `docs/ELEMENT_TREE.md`「内容就绪与动画门控」。
    pub fn animate_layer(&mut self, id: WidgetId, spec: LayerAnimSpec) {
        self.animate_layer_gated_on(id, id, spec);
    }

    /// 内容就绪门控的显式门版本：`id` 的动画以**另一节点** `gate` 的内容就绪为前置
    /// （参 `play_transition_gated_on`）。
    pub fn animate_layer_gated_on(&mut self, id: WidgetId, gate: WidgetId, spec: LayerAnimSpec) {
        if !self.layers.contains_key(&id) {
            return;
        }
        if !self.node_content_ready(gate) {
            self.gated_starts.insert(
                id,
                GatedStart {
                    anim: GatedAnim::Layer(spec),
                    gate,
                    age: 0.0,
                },
            );
            return;
        }
        self.push_animate(id, spec);
    }

    /// 原样发出图层动画（不做就绪检查）。框架内部在门控已通过后使用。
    pub(crate) fn push_animate(&mut self, id: WidgetId, spec: LayerAnimSpec) {
        if self.layers.contains_key(&id) {
            self.layer_ops.push(LayerOp::Animate { id, spec });
        }
    }

    /// 请求合成器裁剪动画（协议 v2）：裁剪内缩从当前呈现值过渡到 `spec.to`。与位移 / 不透明度
    /// 动画是两路，互不取消。门控同 `animate_layer`（目标子树首个内容提交后才起跑）。
    ///
    /// 典型用法：背板「上沿推开、内容钉在屏幕上」—— 先 `set_layer_clip(top = 高度)` 藏起，
    /// 再 `animate_layer_clip(top → 0)`；图层偏移保持 0，模糊内容不随板子移动。
    pub fn animate_layer_clip(&mut self, id: WidgetId, spec: LayerClipSpec) {
        self.animate_layer_clip_gated_on(id, id, spec);
    }

    /// 显式门版本（参 `animate_layer_gated_on`）。
    pub fn animate_layer_clip_gated_on(&mut self, id: WidgetId, gate: WidgetId, spec: LayerClipSpec) {
        if !self.layers.contains_key(&id) {
            return;
        }
        if !self.node_content_ready(gate) {
            self.gated_clips.insert(id, GatedStart { anim: GatedAnim::Clip(spec), gate, age: 0.0 });
            return;
        }
        self.push_animate_clip(id, spec);
    }

    /// 原样发出裁剪动画（不做就绪检查）。
    pub(crate) fn push_animate_clip(&mut self, id: WidgetId, spec: LayerClipSpec) {
        if self.layers.contains_key(&id) {
            self.layer_ops.push(LayerOp::AnimateClip { id, spec });
        }
    }

    /// 立即设图层裁剪内缩（取消进行中 / 挂起的裁剪动画，不碰位移动画）。
    pub fn set_layer_clip(&mut self, id: WidgetId, insets: LayerInsets) {
        if self.layers.contains_key(&id) {
            self.gated_clips.remove(&id);
            self.layer_ops.push(LayerOp::Clip { id, insets });
        }
    }

    /// 立即设图层视觉偏移（取消进行中的动画）。
    pub fn set_layer_offset(&mut self, id: WidgetId, x: f32, y: f32) {
        if self.layers.contains_key(&id) {
            self.layer_ops.push(LayerOp::Offset { id, x, y });
        }
    }

    /// 立即设图层不透明度（取消进行中的动画）。
    pub fn set_layer_opacity(&mut self, id: WidgetId, opacity: f32) {
        if self.layers.contains_key(&id) {
            self.layer_ops.push(LayerOp::Opacity { id, opacity });
        }
    }

    /// 外壳取走本帧（及帧间）累积的图层操作，保持产生顺序。
    pub fn take_layer_ops(&mut self) -> Vec<LayerOp> {
        std::mem::take(&mut self.layer_ops)
    }

    /// 同步全部图层：存在性、矩形、内容。每帧拼接之后调用。
    fn sync_layers(&mut self) {
        // 能力已明确为「无」：不再建层，也不再有内容需要提交。`set_layers_supported(false)`
        // 已把既有标记撤干净；这里的早退是对「任何路径误标图层」的兜底。
        if !self.layers_supported {
            return;
        }
        if !self.layers.is_empty() {
            self.sync_layers_inner();
        }
        self.sync_scrollers();
    }

    fn sync_layers_inner(&mut self) {
        let ids: Vec<WidgetId> = self.layers.keys().copied().collect();
        for id in ids {
            let alive = self.contains(id);
            if !alive || !self.effectively_visible(id) {
                if let Some(st) = self.layers.get_mut(&id)
                    && st.created
                {
                    *st = LayerState::default();
                    self.layer_ops.push(LayerOp::Remove { id });
                }
                if !alive {
                    self.layers.remove(&id);
                }
                continue;
            }
            let Some(rect) = self.node(id).map(|n| n.rect) else { continue };
            self.compose_layer.set(Some(id));
            let mut scene = Scene::default();
            self.compose(id, &mut scene, None, None);
            self.compose_layer.set(None);
            scene.translate(Point::new(-rect.origin.x, -rect.origin.y));
            let Some(st) = self.layers.get_mut(&id) else { continue };
            if !st.created {
                st.created = true;
                st.rect = Some(rect);
                st.scene = None;
                self.layer_ops.push(LayerOp::Create { id, rect });
            } else if st.rect != Some(rect) {
                if st.rect.map(|r| r.size) != Some(rect.size) {
                    // 尺寸变了：缓冲要按新尺寸重画。
                    st.scene = None;
                }
                st.rect = Some(rect);
                self.layer_ops.push(LayerOp::Rect { id, rect });
            }
            if st.scene.as_ref() != Some(&scene) {
                st.scene = Some(scene.clone());
                self.layer_ops.push(LayerOp::Content { id, scene });
            }
        }
    }

    /// 同步全部滚动器图层：存在性、视口 / extent、实现窗口与内容缓冲。
    /// 每帧拼接之后调用（`sync_layers` 内）。offset 只换排布（命中），**不重提交内容**：
    /// 缓冲坐标系与 offset 无关（子节点表面坐标与平移量相抵），Scene 比对相同即零提交，
    /// 内容只在窗口重实现（进入边缘 0.5 屏）或内容真变时重新提交。参 layer.rs。
    fn sync_scrollers(&mut self) {
        if self.scrollers.is_empty() {
            return;
        }
        // 视口底色 = 应用背景（`colors.background`），不是面板表面（`surface`）。
        // 视口底下本来就是页面背景：暗色下 background=#000、surface=#171717，填 surface
        // 会让合成档多出一整块面板色（2026-10-25 三页像素比对抓到）。
        let background = theme_background_argb(&self.theme);
        let ids: Vec<WidgetId> = self.scrollers.keys().copied().collect();
        for id in ids {
            let alive = self.contains(id);
            if !alive || !self.effectively_visible(id) {
                if let Some(st) = self.scrollers.get_mut(&id)
                    && st.created
                {
                    *st = ScrollerState::default();
                    self.layer_ops.push(LayerOp::Remove { id });
                }
                if !alive {
                    self.scrollers.remove(&id);
                }
                continue;
            }
            // 快照（含挂起的键盘滚动请求）；取不出控件（正被编辑等）就跳过本帧。
            let Some(mut w) = self.node_mut(id).and_then(|n| n.widget.take()) else {
                continue;
            };
            let snap = w.take_scroller_snapshot();
            if let Some(n) = self.node_mut(id) {
                n.widget = Some(w);
            }
            let Some(snap) = snap else { continue };
            let Some(rect) = self.node(id).map(|n| n.rect) else { continue };
            if rect.size.width <= 0.0 || snap.viewport.height <= 0.0 {
                continue;
            }
            // 实现窗口：贴住当前 offset；旧窗口仍罩得住（边缘 ≥ 0.5 屏）且 extent 没变就沿用。
            let extent_changed = self
                .scrollers
                .get(&id)
                .is_none_or(|st| st.extent != Some(snap.extent));
            let keep = |st: &ScrollerState| match st.realized {
                Some(r)
                    if !extent_changed
                        && !crate::layer::scroller_needs_realize(
                            snap.offset,
                            snap.viewport.height,
                            (r.origin.y, r.size.height),
                            snap.extent.height,
                        ) =>
                {
                    (r.origin.y, r.size.height)
                }
                _ => crate::layer::scroller_realized_window(
                    snap.offset,
                    snap.viewport.height,
                    snap.extent.height,
                ),
            };
            let (win_y, win_h) = self.scrollers.get(&id).map(keep).unwrap_or((
                0.0,
                0.0,
            ));
            // 拼子树内容 → 缓冲坐标（原点 = realized 左上角）。只拼子节点：滚动器根自身的
            // paint_after（滚动条等视口装饰）留在主表面。子节点排在表面坐标
            // `rect.y − offset + item_y`，平移 `−(rect.y − offset + win_y)` 后恰好是
            // `item_y − win_y` —— 与 offset 无关，滑动不产生新 Scene。
            self.compose_layer.set(Some(id));
            let mut scene = Scene::default();
            if let Some(children) = self.node(id).map(|n| n.children.clone()) {
                for c in children {
                    self.compose(c, &mut scene, None, None);
                }
            }
            self.compose_layer.set(None);
            let shift_y = rect.origin.y - snap.offset + win_y;
            scene.translate(Point::new(-rect.origin.x, -shift_y));
            let Some(st) = self.scrollers.get_mut(&id) else { continue };
            let mut realize = None;
            if !st.created {
                st.created = true;
                st.viewport = Some(rect);
                st.extent = Some(snap.extent);
                self.layer_ops.push(LayerOp::ScrollerCreate { id, rect });
                self.layer_ops.push(LayerOp::ScrollerGeometry {
                    id,
                    viewport: rect,
                    extent: snap.extent,
                    background,
                });
                realize = Some(Rect::new(0.0, win_y, rect.size.width, win_h));
            } else {
                if st.viewport != Some(rect) || st.extent != Some(snap.extent) {
                    st.viewport = Some(rect);
                    st.extent = Some(snap.extent);
                    self.layer_ops.push(LayerOp::ScrollerGeometry {
                        id,
                        viewport: rect,
                        extent: snap.extent,
                        background,
                    });
                }
                if st.realized != Some(Rect::new(0.0, win_y, rect.size.width, win_h)) {
                    realize = Some(Rect::new(0.0, win_y, rect.size.width, win_h));
                }
            }
            if let Some(r) = realize {
                // 只登记新窗口并通告控件（虚拟化列表按窗口定实现范围），**本帧不提交**：
                // 行还没建，先提交会露一拍背景。下一帧 realize 建好行后由 scene 比对分支
                // （st.scene 已清 None → 必发）带新窗口原子提交。
                st.realized = Some(r);
                st.scene = None;
                if let Some(mut w) = self.node_mut(id).and_then(|n| n.widget.take()) {
                    w.on_scroller_realized(r);
                    if let Some(n) = self.node_mut(id) {
                        n.widget = Some(w);
                    }
                }
                self.invalidate_realize(id);
            } else if st.scene.as_ref() != Some(&scene) {
                let realized = st.realized.unwrap_or(Rect::new(0.0, win_y, rect.size.width, win_h));
                st.scene = Some(scene.clone());
                self.layer_ops.push(LayerOp::ScrollerRealize { id, realized, scene });
            }
            // 挂起的主动滚动（键盘 / bring_into_view）。
            if let Some(request) = snap.request {
                let serial = self.next_layer_serial;
                self.next_layer_serial = self.next_layer_serial.wrapping_add(1).max(1);
                self.layer_ops.push(LayerOp::ScrollerScroll { id, serial, request });
            }
        }
    }

    /// 节点绘制缓存（测试断言用）。
    pub fn painted(&self, id: WidgetId) -> &[SceneCommand] {
        self.node(id).map(|n| n.paint.as_slice()).unwrap_or(&[])
    }

    pub fn is_visible(&self, id: WidgetId) -> bool {
        self.effectively_visible(id)
    }

    pub fn type_name(&self, id: WidgetId) -> &'static str {
        self.node(id)
            .and_then(|n| n.widget.as_ref())
            .map(|w| w.type_name())
            .unwrap_or("<none>")
    }
}

// ── 合成滚动全局开关（fp4b）。外壳启动时读 `KANESUMI_NO_SCROLLER` 后设置 ─────────

static COMPOSED_SCROLL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// 合成滚动总开关：关时 `Tree::set_scroller(_, true)` 不标记并返回 false（控件留自绘）。
pub fn set_composed_scroll_enabled(on: bool) {
    COMPOSED_SCROLL.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn composed_scroll_enabled() -> bool {
    COMPOSED_SCROLL.load(std::sync::atomic::Ordering::Relaxed)
}

/// 主题**背景**色 → 0xAARRGGBB（滚动器视口未覆盖区填充，不露黑）。
/// 必须与页面自身的底色一致：`surface` 是导航栏 / 控件面板色，不是页面背景。
fn theme_background_argb(theme: &MetroTheme) -> u32 {
    let c = theme.colors.background;
    let to8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    (to8(c.a) << 24) | (to8(c.r) << 16) | (to8(c.g) << 8) | to8(c.b)
}

/// 焦点视觉绘制范围外扩量（描边内绘，此处为抗锯齿外溢留余量；正典 §Ⅳ 外圈 2px）。
const FOCUS_VISUAL_THICKNESS: f32 = kanesumi_core::interaction::FOCUS_OUTER_PX;

/// 单节点绘制耗时诊断开关（`KANESUMI_PAINT_TRACE=1`）。只在排查首帧 / 交互尖峰时开，
/// 关着时每节点多一次 `OnceLock` 读，不取时钟之外的系统调用。
fn paint_trace_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("KANESUMI_PAINT_TRACE").as_deref() == Ok("1"))
}

/// 逐节点布局耗时诊断开关（`KANESUMI_LAYOUT_TRACE=1`）。
///
/// 与 [`paint_trace_enabled`] 同款：只在排查时开，关着时每节点多一次 `OnceLock` 读。
/// 为什么需要：一帧的量测 / 排布总量分不出「整树重排」与「新页子树首排」，
/// 单节点**自身**耗时才能对上「新页首帧为什么要 7 ms」（参 pf-4 §做什么-1）。
fn layout_trace_enabled() -> bool {
    layout_trace_threshold() >= 0.0
}

/// `KANESUMI_LAYOUT_TRACE` 的门限（毫秒）：`1` → 1 ms，`0.2` → 0.2 ms，未设 / 非数 → 关。
///
/// 为什么门限可调：新页首帧的排布成本是**弥散**的（单节点 1 ms 以下、上百个节点叠起来
/// 才是 7 ms），按 1 ms 截断会一条都看不到（pf-4 实测：arrange 7.36 ms、≥1 ms 的节点 0 个）。
fn layout_trace_threshold() -> f32 {
    static THRESHOLD: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *THRESHOLD.get_or_init(|| {
        std::env::var("KANESUMI_LAYOUT_TRACE")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|v| *v >= 0.0)
            .unwrap_or(-1.0)
    })
}

/// 逐节点诊断行的时间戳（Unix 毫秒）。
///
/// 为什么不用 `tracing` 自带时间：`paint_trace` / `layout_trace` / `icon_trace` 三路日志
/// 要与 `ether-harness-frames.log` 的 `t=` 对齐才能算出「这一帧是哪一页的首帧」，
/// 而默认日志前缀只到秒级（首帧间隔 300~400 ms，秒级会串页）。
fn trace_now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
}

/// 布局计时的两段（与 `FramePhases` 的字段同名）。
#[derive(Clone, Copy)]
enum LayoutStage {
    Measure,
    Arrange,
}

impl LayoutStage {
    fn name(self) -> &'static str {
        match self {
            LayoutStage::Measure => "measure",
            LayoutStage::Arrange => "arrange",
        }
    }
}

/// 布局计时栈的一层：本节点已消耗在子节点上的量测 / 排布时间（毫秒）。
#[derive(Clone, Copy, Default)]
struct LayoutProbe {
    child_measure_ms: f32,
    child_arrange_ms: f32,
}

/// 单轴解析：在槽位内按固定尺寸 / min / max / 对齐求位置与长度，**结果夹进槽位**。
fn resolve_axis(
    origin: f32,
    slot: f32,
    desired: f32,
    fixed: Option<f32>,
    min: f32,
    max: f32,
    align: Align,
) -> (f32, f32) {
    let natural = match (fixed, align) {
        (Some(f), _) => f,
        // 手头没有 widget 可问默认样式（`PopupSpec::align` 这类调用方）：`Auto` 按旧行为
        // `Stretch` 处理，不得当成 `Start`。arrange 正常路径已在调用前解析掉 `Auto`。
        (None, Align::Stretch | Align::Auto) => slot,
        (None, _) => desired,
    };
    let len = natural.min(max).max(min).min(slot).max(0.0);
    let offset = match align {
        // 同上：`Auto` 兜底按 `Stretch`（长度已取满槽位，位置贴起始边）。
        Align::Start | Align::Stretch | Align::Auto => 0.0,
        Align::Center => (slot - len) / 2.0,
        Align::End => slot - len,
    };
    (origin + offset.max(0.0), len)
}

/// 解析「默认样式层」：`Auto` 取控件 `default_align()` 的对应轴（XAML 未设本地值 → Style setter）。
///
/// 控件违约返回 `Auto` 时退回 `Stretch`（旧行为）——`Widget::default_align` 的契约禁止
/// `Auto`，这里防御的是第三方控件的错误实现，不让未解析值流进 [`resolve_axis`]。
fn resolve_default_align(local: Align, default: Align) -> Align {
    match local {
        Align::Auto => match default {
            Align::Auto => Align::Stretch,
            other => other,
        },
        other => other,
    }
}

fn sanitize(s: Size) -> Size {
    let f = |v: f32| if v.is_nan() { 0.0 } else { v.max(0.0) };
    Size::new(f(s.width), f(s.height))
}

pub(crate) fn union(a: Rect, b: Rect) -> Rect {
    let x0 = a.origin.x.min(b.origin.x);
    let y0 = a.origin.y.min(b.origin.y);
    let x1 = a.right().max(b.right());
    let y1 = a.bottom().max(b.bottom());
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

/// 场景缓冲的矩形指纹（FNV-1a over 每条的变体标签 + 矩形）。
///
/// 只用来回答「这份缓冲还是不是我上次写的那份」，所以只需覆盖外壳会动的部分（条数已被
/// 单独比较）与命令的几何；不碰文本内容与位图字节 —— 那是 O(内容) 的活，且与本判定无关。
fn rect_fingerprint(scene: &Scene) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x1000_0000_01b3);
    };
    for c in &scene.commands {
        let (tag, rect) = match c {
            SceneCommand::PushClip { rect } => (1u64, *rect),
            SceneCommand::PopClip => (2, Rect::new(0.0, 0.0, 0.0, 0.0)),
            SceneCommand::FillRect { rect, .. } => (3, *rect),
            SceneCommand::StrokeRect { rect, .. } => (4, *rect),
            SceneCommand::Text { rect, .. } => (5, *rect),
            SceneCommand::RichText { rect, .. } => (9, *rect),
            SceneCommand::Image { rect, .. } => (6, *rect),
            SceneCommand::Arc { center, .. } => (7, Rect::new(center.x, center.y, 0.0, 0.0)),
            SceneCommand::Triangle { p0, p1, p2, .. } => (
                8,
                Rect::new(
                    p0.x.min(p1.x).min(p2.x),
                    p0.y.min(p1.y).min(p2.y),
                    0.0,
                    0.0,
                ),
            ),
            // 画布新增图元时这里跟不上的代价 = 少一层指纹保护（长度比较仍在）。
            _ => (0, Rect::new(0.0, 0.0, 0.0, 0.0)),
        };
        mix(tag);
        mix(rect.origin.x.to_bits() as u64);
        mix(rect.origin.y.to_bits() as u64);
        mix(rect.size.width.to_bits() as u64);
        mix(rect.size.height.to_bits() as u64);
    }
    h
}

fn rect_within(inner: Rect, outer: Rect) -> bool {
    const EPS: f32 = 0.01;
    inner.origin.x >= outer.origin.x - EPS
        && inner.origin.y >= outer.origin.y - EPS
        && inner.right() <= outer.right() + EPS
        && inner.bottom() <= outer.bottom() + EPS
}

// ── 两个内部根 ─────────────────────────────────────────────────────────────

/// 内容根：每个子节点都铺满整个表面（Z 叠放）；自身透明、不命中。
struct ZStack;

impl Widget for ZStack {
    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
        let mut s = Size::ZERO;
        for c in ctx.children() {
            let d = ctx.measure_child(c, available);
            s = Size::new(s.width.max(d.width), s.height.max(d.height));
        }
        s
    }
    fn arrange(&mut self, ctx: &mut ArrangeCtx, rect: Rect) {
        for c in ctx.children() {
            ctx.arrange_child(c, rect);
        }
    }
    fn paint(&mut self, _ctx: &mut PaintCtx, _scene: &mut Scene) {}
    fn hit_test(&self, _rect: Rect, _pos: Point) -> bool {
        false
    }
}

/// 覆盖层根（XAML PopupRoot）：按弹层规格与锚点放置每个子节点；自身透明、不命中、不裁剪。
struct OverlayRoot;

impl Widget for OverlayRoot {
    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
        for c in ctx.children() {
            // 弹层按内容量测（无界），放置时再夹进表面。
            ctx.measure_child(c, Size::new(available.width, available.height));
        }
        available
    }
    fn arrange(&mut self, ctx: &mut ArrangeCtx, rect: Rect) {
        for c in ctx.children() {
            let desired = ctx.measure_child(c, rect.size);
            let slot = ctx.popup_slot(c, desired, rect);
            ctx.arrange_child(c, slot);
        }
    }
    fn paint(&mut self, _ctx: &mut PaintCtx, _scene: &mut Scene) {}
    fn hit_test(&self, _rect: Rect, _pos: Point) -> bool {
        false
    }
    fn clips_children(&self) -> bool {
        false
    }
}

// ── 无障碍快照（E6 地基：access.rs 的树侧入口。本段为对 tree.rs 的追加，参卡面 n1104-e3-controls）──

impl Tree {
    /// 无障碍快照：内容树（`root()` 子树）的纯数据镜像（节点结构与契约检查见 `access.rs`）。
    ///
    /// 隐藏节点（含其子树）不出现；先序即树序，同一棵树两次快照逐字段相等。
    /// **覆盖层上打开的弹层**（菜单 / 对话框 / 提示）按打开顺序追加为根节点的后续子节点；
    /// 它们与前序内容节点之间不是视觉包含关系，只是「顶层元素」的对等表达。
    /// 文本序列化用 `AccessNode::to_text`；契约检查见 `access::check_access_contract`。
    /// 参 docs/ELEMENT_TREE.md §Ⅸ、卡面 n1104-e3-controls。
    pub fn access_snapshot(&self) -> crate::access::AccessNode {
        crate::access::snapshot_root(self, self.root)
    }

    /// 节点控件的 trait 引用（无障碍快照 / 契约检查专用；`pub(crate)` —— 外部一律走 `edit`）。
    pub(crate) fn access_widget(&self, id: WidgetId) -> Option<&dyn Widget> {
        self.node(id)
            .and_then(|n| n.widget.as_ref())
            .map(|w| &**w)
    }
}

#[cfg(test)]
mod tooltip_tests {
    use super::*;
    use crate::testing::TestHarness;

    /// 可命中的最小目标（元素树测试不依赖 controls）。
    struct HitBox;
    impl Widget for HitBox {
        fn measure(&mut self, _: &mut MeasureCtx, _: Size) -> Size {
            Size::new(80.0, 24.0)
        }
        fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
            scene.fill_rect(kanesumi_core::Color::WHITE, ctx.rect());
        }
        fn focusable(&self) -> bool {
            true
        }
    }

    fn harness() -> (TestHarness, WidgetId, WidgetId) {
        let mut h = TestHarness::new(400.0, 300.0);
        let start = LayoutProps {
            h_align: Align::Start,
            v_align: Align::Start,
            margin: crate::props::Insets::new(20.0, 20.0, 0.0, 0.0),
            ..LayoutProps::default()
        };
        let a = h.tree.insert_with(h.root(), HitBox, start);
        let b = h.tree.insert_with(
            h.root(),
            HitBox,
            LayoutProps {
                margin: crate::props::Insets::new(20.0, 80.0, 0.0, 0.0),
                ..start
            },
        );
        h.tree.set_tooltip(a, "第一个提示");
        h.tree.set_tooltip(b, "第二个提示");
        h.frame();
        (h, a, b)
    }

    #[test]
    fn shows_after_delay_and_hides_after_five_seconds() {
        let (mut h, a, _) = harness();
        h.move_to(h.center(a));
        assert!(h.tree.tooltip_popup().is_none(), "延迟未满不显示");
        h.idle(0.3);
        assert!(h.tree.tooltip_popup().is_none(), "0.3s 仍不显示");
        h.idle(0.3);
        let popup = h.tree.tooltip_popup().expect("满 500ms 应显示提示");
        assert!(h.rect(popup).size.width > 0.0, "提示弹层已排版");
        h.idle(6.0);
        assert!(h.tree.tooltip_popup().is_none(), "5s 后自动消失");
    }

    #[test]
    fn reshow_between_targets_uses_100ms() {
        let (mut h, a, b) = harness();
        h.move_to(h.center(a));
        h.idle(0.6);
        let first = h.tree.tooltip_popup().expect("首提示显示");
        h.move_to(h.center(b));
        assert!(h.tree.tooltip_popup().is_none(), "移动即收起旧提示");
        h.idle(0.05);
        assert!(h.tree.tooltip_popup().is_none(), "再现延迟未满不显示");
        h.idle(0.1);
        let second = h.tree.tooltip_popup().expect("再现延迟 100ms 后显示");
        assert_ne!(first, second, "新的提示弹层");
    }

    #[test]
    fn pointer_down_hides_immediately() {
        let (mut h, a, _) = harness();
        h.move_to(h.center(a));
        h.idle(0.6);
        assert!(h.tree.tooltip_popup().is_some());
        h.press_at(h.center(a), PointerButton::Left);
        assert!(h.tree.tooltip_popup().is_none(), "按下即消失");
    }

    #[test]
    fn keyboard_focus_triggers_tooltip() {
        let (mut h, a, _) = harness();
        h.key(Key::Tab);
        assert_eq!(h.tree.focused(), Some(a), "Tab 落到首个可聚焦目标");
        assert!(h.tree.tooltip_popup().is_none());
        h.idle(0.6);
        assert!(h.tree.tooltip_popup().is_some(), "键盘焦点停留满延迟也显示");
    }

    /// 工具提示走统一 `placement::place`（k-popup-placement）：锚点贴下缘 → 上翻；
    /// 气泡宽于剩余横向空间 → 左滑；两者都只为「不越出放置区」。
    #[test]
    fn tooltip_flips_up_and_slides_to_stay_inside() {
        let mut h = TestHarness::new(400.0, 300.0);
        let near = h.tree.insert_with(
            h.root(),
            HitBox,
            LayoutProps {
                h_align: Align::Start,
                v_align: Align::Start,
                margin: crate::props::Insets::new(300.0, 270.0, 0.0, 0.0),
                ..LayoutProps::default()
            },
        );
        h.tree.set_tooltip(near, "靠下靠右的提示文字，足够长以撑宽气泡触发右缘滑移");
        h.frame();
        h.move_to(h.center(near));
        h.idle(0.6);
        let popup = h.tree.tooltip_popup().expect("提示显示");
        let r = h.rect(popup);
        let anchor = h.rect(near);
        assert!(
            r.bottom() <= anchor.origin.y + 0.01,
            "下方放不下 → 上翻：气泡 {r:?} / 锚点 {anchor:?}"
        );
        let bounds = h.tree.popup_bounds();
        assert!(
            r.origin.x >= bounds.origin.x - 0.01 && r.right() <= bounds.right() + 0.01,
            "气泡不越出放置区：{r:?} / {bounds:?}"
        );
    }

    #[test]
    fn tooltip_paints_bubble_and_text() {
        let (mut h, a, _) = harness();
        h.move_to(h.center(a));
        h.idle(0.6);
        let popup = h.tree.tooltip_popup().unwrap();
        let cmds = h.tree.painted(popup);
        assert!(
            cmds.iter()
                .any(|c| matches!(c, SceneCommand::FillRect { .. })),
            "气泡底"
        );
        assert!(
            cmds.iter().any(|c| matches!(c, SceneCommand::Text { .. })),
            "提示文字"
        );
    }

    #[test]
    fn tooltip_passthrough_does_not_steal_focus_or_hit() {
        let (mut h, a, _) = harness();
        h.move_to(h.center(a));
        h.idle(0.6);
        let popup = h.tree.tooltip_popup().unwrap();
        let spec = h.tree.popup_spec(popup).unwrap();
        assert!(spec.passthrough, "提示弹层声明输入穿透");
        assert!(!spec.light_dismiss, "提示不参与轻触关闭");
        assert_eq!(h.tree.focused(), None, "提示不抢焦点");
        // 提示显示中，命中仍落在锚点内容上而非提示弹层。
        assert_eq!(h.tree.hit(h.center(a)), Some(a));
    }
}
