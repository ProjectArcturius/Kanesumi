// transitions.rs —— 元素树主题转场库。参 ANIMATION_SPEC §Ⅱ / §Ⅳ / §Ⅴ、ELEMENT_TREE「转场」。
//
// 把 UWP 的主题转场（Entrance / Content / DrillIn·Out / Reposition / PopIn·Out）落成**图层命令**：
// 给节点 `set_layer`，放初值（`Offset` / `Opacity`），再 `animate_layer` 到终值；动画由合成器
// 按自己的时钟推进，**动画期间树不重画、不量测**（参 layer.rs）。容器传播（stagger）对直接子项
// 依次发，顺序 = children 顺序（ANIMATION_SPEC §Ⅱ 的实测提醒）。
//
// 中断：同一节点再次 `play_transition` 时，从**当前呈现值**接续 —— 用 `kanesumi_anim::bezier_y`
// 反解已过时间的缓动进度估算当前视觉值（同 Arch Settings `set-m1-motion` 的 `bezier_y`）。
//
// 生命周期：外壳回报 `Done` / `Cancelled`（经 harness `TreeApp::on_layer_event` 转达）后，
// `keep_layer == false` 的图层被撤销（参 `LayerOutcome`）。

use std::time::Instant;

use kanesumi_anim::{CURVE_EASE_OUT_CUBIC, CURVE_UWP_CLOSE, CURVE_UWP_OPEN, bezier_y};
use kanesumi_core::Point;

use crate::id::WidgetId;
use crate::layer::{LayerAnimSpec, LayerClipSpec};
use crate::tree::Tree;

/// 容器传播的错位上限：第 `stagger` 个之后的子项与第 `STAGGER_MAX_ITEMS` 个同时。
pub const STAGGER_MAX_ITEMS: usize = 10;

/// 内容入场（`Transition::Content` 的逐行排期）相邻行错位毫秒数。
/// 一手源：Win10 `ContentThemeTransition` 容器 stagger 20 ms（参 ANIMATION_SPEC §Ⅱ）。
pub const CONTENT_STAGGER_MS: u32 = 20;

/// 内容入场最多错位的行数：第 10 行（下标 9）之后的全部行与它同拍。
/// 上限的意义是「不得无限拖延」—— 通知很多时最后一条也不能比第 10 行晚。
pub const CONTENT_STAGGER_MAX_ITEMS: usize = 10;

/// 内容入场期间面板要重画的总时长（末行 300 ms 动画 + 9×20 ms 错位）。
pub const CONTENT_TOTAL_MS: f64 =
    (TransitionParams::CONTENT.duration_ms + CONTENT_STAGGER_MS * (CONTENT_STAGGER_MAX_ITEMS as u32 - 1))
        as f64;

/// 第 `index` 行内容入场的起始延迟（毫秒）。第 10 行及之后同拍。
pub fn content_row_delay(index: usize) -> u32 {
    index.min(CONTENT_STAGGER_MAX_ITEMS - 1) as u32 * CONTENT_STAGGER_MS
}

/// 第 `index` 行内容入场在 `elapsed_ms` 时的视觉值 `(上移偏移, 不透明度)`。
///
/// 面板是单一自绘控件（不是由行节点组成的容器），所以逐项入场在**弹层表面内**
/// 给每行的绘制命令加位移 / 透明，而不是给行建元素树图层。时间与曲线仍走
/// `Transition::Content` 的缺省值，保证与其它入口动画同源。
pub fn content_row_visual(index: usize, elapsed_ms: f64) -> (Point, f32) {
    let p = TransitionParams {
        delay_ms: content_row_delay(index),
        ..TransitionParams::CONTENT
    };
    visual_at_ms(&Transition::Content.visual(p, Point::ORIGIN), elapsed_ms)
}

/// 弹层进出的锚点方位（从哪一侧滑入 / 滑出）。参 `PopupSide`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

impl Edge {
    /// 沿该方位的外部 → 元素方向的偏移单位向量（初值方向）。
    fn unit(self) -> (f32, f32) {
        match self {
            Edge::Top => (0.0, -1.0),
            Edge::Bottom => (0.0, 1.0),
            Edge::Left => (-1.0, 0.0),
            Edge::Right => (1.0, 0.0),
        }
    }
}

/// 一次转场的词汇。参 ANIMATION_SPEC §Ⅱ 的场景列。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Transition {
    /// 内容**首次**出现：下移 + 透明 → 原位不透明。`stagger` 为真时对 `id` 的直接子项
    /// 依次错位（`delay = i × stagger_ms`，上限 `STAGGER_MAX_ITEMS`）；无子项时退回对 `id` 自身。
    Entrance { stagger: bool },
    /// 内容**变化**（非首次）：同 Entrance，位移更小、无 stagger。
    Content,
    /// 层级前进：新内容从略缩小 + 透明放大到位（图层无缩放，用位移 + 透明近似）。
    DrillIn,
    /// 层级后退：当前内容反向离场（透明 + 位移）。
    DrillOut,
    /// 元素被移到新位置：从旧位置平移到新位置（导航选中条、列表重排）。
    Reposition { from: Point },
    /// 弹层出现：从锚点方位滑入 + 淡入。
    PopIn { edge: Edge },
    /// 弹层关闭：向锚点方位滑出 + 淡出。
    PopOut { edge: Edge },
}

/// 转场参数。每种转场有 `const` 缺省（见 `TransitionParams::for_transition`），
/// 缺省取值来源逐条见 ANIMATION_SPEC §Ⅴ「转场缺省值」。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct TransitionParams {
    pub duration_ms: u32,
    pub delay_ms: u32,
    /// 容器传播的相邻子项错位步长。
    pub stagger_ms: u32,
    /// 位移幅度（逻辑像素，方向由转场类型决定）。
    pub offset: f32,
    /// cubic-bezier (x1, y1, x2, y2)。
    pub curve: [f32; 4],
    /// 终值后是否保留图层。`false`（默认）= 收到 `Done` / `Cancelled` 后撤图层。
    pub keep_layer: bool,
    /// 起始 / 终止缩放（1 = 不缩放）。只有 `DrillIn` / `DrillOut` 用非 1 值；
    /// 布局与命中不受影响（参 COMPOSITION 契约 12）。
    pub from_scale: f32,
    pub to_scale: f32,
}

/// 转场句柄：本次转场的身份与起始时刻。`start` 供调用方估算当前视觉值（中断接续）。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct TransitionHandle {
    pub id: WidgetId,
    pub serial: u32,
    pub start: Instant,
    pub keep_layer: bool,
}

/// 图层动画的终态回报（元素侧镜像，避免元素树依赖 harness）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LayerOutcome {
    Done,
    Cancelled,
}

/// 树内一条进行中的转场（中断 / 估算用）。
#[derive(Debug, Clone, Copy)]
pub(crate) struct ActiveTransition {
    pub(crate) serial: u32,
    pub(crate) start: Instant,
    pub(crate) delay_ms: f64,
    pub(crate) duration_ms: f64,
    pub(crate) curve: [f32; 4],
    pub(crate) from_offset: Point,
    pub(crate) from_opacity: f32,
    pub(crate) to_offset: Point,
    pub(crate) to_opacity: f32,
    /// 起始 / 终止缩放（只有钻取转场非 1；合成图层路径不吃，客户端主画面路径吃）。
    pub(crate) from_scale: f32,
    pub(crate) to_scale: f32,
    pub(crate) keep_layer: bool,
}

/// 无合成图层时在**主画面**里播的转场（KWin / Mutter / sway 等没有 `ether_composition_v1`）。
///
/// 为什么不再直接跳终值（pf-2 原做法）：独立窗口里所有主题转场（切页、列表错位入场、
/// PopIn）因此全部硬切（2026-12-08 用户在 KWin 上反馈「没有动画」）。也不走 CPU 光栅
/// 图层（pf-2 消掉的原缺陷：每次导航 16 MB 上传、首帧 31 ms）。这里让子树照常留在主场景，
/// compose 时整体平移 + 乘透明度（`SceneCommand::offset_fade`），由 GPU 主画面每帧重画
/// 子树范围。曲线 / 时长 / 初终值与图层路径同一份（`Transition::resolve`）。
#[derive(Debug, Clone, Copy)]
pub(crate) struct InlineTransition {
    pub(crate) anim: ActiveTransition,
    /// 已推进的毫秒数；`None` = 还没被任何一帧推进（下一帧 t = 0）。
    ///
    /// 按帧 dt 累计而不是墙钟：起跑帧固定 t = 0，**不吃**起跑帧的 dt。12-08 的客户端滑动
    /// 就是把空闲后第一帧的 dt（≈ 400 ms）算了进去，300 ms 的滑动一帧走完，等于硬切。
    pub(crate) elapsed_ms: Option<f64>,
    /// 本帧呈现值（偏移, 不透明度, 缩放）。
    pub(crate) visual: (Point, f32, f32),
}

impl InlineTransition {
    /// 推进 `dt` 秒并更新呈现值；返回是否已走完。
    pub(crate) fn advance(&mut self, dt: f64) -> bool {
        let e = match self.elapsed_ms {
            None => 0.0,
            Some(e) => e + dt.max(0.0) * 1000.0,
        };
        self.elapsed_ms = Some(e);
        let a = &self.anim;
        self.visual = lerp_values(
            a.curve,
            a.duration_ms,
            a.delay_ms,
            a.from_offset,
            a.from_opacity,
            a.from_scale,
            a.to_offset,
            a.to_opacity,
            a.to_scale,
            e,
        );
        e >= a.delay_ms + a.duration_ms
    }
}

/// 图层尚未 Create 时暂存的起始命令；`sync_layers` 建层后由 `flush_pending_starts` 发出。
#[derive(Debug, Clone, Copy)]
pub(crate) struct PendingStart {
    pub(crate) offset: Point,
    pub(crate) opacity: f32,
    pub(crate) animate: LayerAnimSpec,
}

/// 内容就绪门控：被挂起的动画（目标子树尚未提交首个内容）。参
/// `docs/ELEMENT_TREE.md`「内容就绪与动画门控」。
///
/// `Transition` 在解挂时把 `active.start` 补记为解挂时刻（t=0），转场从起始位置起跑；
/// `Layer` 是 `animate_layer` 的直接请求，解挂时原样发出；`Clip` 同理（`animate_layer_clip`，
/// 挂在独立的 `gated_clips` 队列里 —— 裁剪与位移是两路，同一图层可各挂一条）。
#[derive(Debug, Clone, Copy)]
pub(crate) enum GatedAnim {
    Transition {
        pending: PendingStart,
        active: ActiveTransition,
    },
    Layer(LayerAnimSpec),
    Clip(LayerClipSpec),
}

/// 一条挂起动画 + 其等待时长（秒）。`frame` 按真实 dt 推进 `age`，达超时解挂。
///
/// `gate` = 就绪判据所依据的节点（缺省 = 动画目标自身；`play_transition_gated_on` /
/// `animate_layer_gated_on` 可另指）。
#[derive(Debug, Clone, Copy)]
pub(crate) struct GatedStart {
    pub(crate) anim: GatedAnim,
    pub(crate) gate: WidgetId,
    pub(crate) age: f64,
}

impl TransitionParams {
    /// Entrance 缺省：300ms / stagger 30ms / 下移 40px / UWP 开曲线。
    /// 对齐 Arch Settings `set-m1-motion` 手写值（入场 300ms、stagger 30ms、下移 40px）。
    pub const ENTRANCE: Self = Self {
        duration_ms: 300,
        delay_ms: 0,
        stagger_ms: 30,
        offset: 40.0,
        curve: CURVE_UWP_OPEN,
        keep_layer: false,
        from_scale: 1.0,
        to_scale: 1.0,
    };

    /// Content 缺省：同 Entrance 时长，位移更小（16px）、stagger 归零。
    pub const CONTENT: Self = Self {
        duration_ms: 300,
        delay_ms: 0,
        stagger_ms: 0,
        offset: 16.0,
        curve: CURVE_UWP_OPEN,
        keep_layer: false,
        from_scale: 1.0,
        to_scale: 1.0,
    };

    /// DrillIn 缺省：300ms / 纯缩放 0.8→1.0 / UWP 开曲线。
    ///
    /// 一手源：微软 `page-transitions` 文档的 drill 示例动画（`drill.gif`，1152×648 @ 20ms/帧）
    /// 逐帧量到页面内容约 0.79 → 1.00（2026-12-09 实测 `docs/ANIMATION_SPEC.md` §Ⅴ）。
    pub const DRILL_IN: Self = Self {
        duration_ms: 300,
        delay_ms: 0,
        stagger_ms: 0,
        offset: 0.0,
        curve: CURVE_UWP_OPEN,
        keep_layer: false,
        from_scale: 0.8,
        to_scale: 1.0,
    };

    /// DrillOut 缺省：200ms / 缩放 1.2→1.0（返回时父页从放大态收回）/ UWP 关曲线。
    ///
    /// 一手源：同一份 `drill.gif` 的返回段量到入场页 1.20 → 1.00（2026-12-09）。
    pub const DRILL_OUT: Self = Self {
        duration_ms: 200,
        delay_ms: 0,
        stagger_ms: 0,
        offset: 0.0,
        curve: CURVE_UWP_CLOSE,
        keep_layer: false,
        from_scale: 1.2,
        to_scale: 1.0,
    };

    /// Reposition 缺省：150ms / 立方缓出。一手源：UWP `RepositionThemeAnimation` 0.15s（参 CONTROL_SPEC §10）。
    pub const REPOSITION: Self = Self {
        duration_ms: 150,
        delay_ms: 0,
        stagger_ms: 0,
        offset: 0.0,
        curve: CURVE_EASE_OUT_CUBIC,
        keep_layer: false,
        from_scale: 1.0,
        to_scale: 1.0,
    };

    /// PopIn 缺省：300ms / 位移 24px / UWP 开曲线。一手源：UWP CommandBarFlyout OpeningStoryboard 300ms。
    pub const POP_IN: Self = Self {
        duration_ms: 300,
        delay_ms: 0,
        stagger_ms: 0,
        offset: 24.0,
        curve: CURVE_UWP_OPEN,
        keep_layer: false,
        from_scale: 1.0,
        to_scale: 1.0,
    };

    /// PopOut 缺省：150ms / 位移 24px / UWP 关曲线。一手源：同源 150ms（参 presets DURATION_SHEET_DISMISS）。
    pub const POP_OUT: Self = Self {
        duration_ms: 150,
        delay_ms: 0,
        stagger_ms: 0,
        offset: 24.0,
        curve: CURVE_UWP_CLOSE,
        keep_layer: false,
        from_scale: 1.0,
        to_scale: 1.0,
    };

    /// 改起始延迟（毫秒）。容器逐项入场用它叠加错位，避免逐个手写整份参数。
    pub const fn with_delay(mut self, delay_ms: u32) -> Self {
        self.delay_ms = delay_ms;
        self
    }

    /// 按转场词汇取缺省参数。
    pub const fn for_transition(t: Transition) -> Self {
        match t {
            Transition::Entrance { .. } => Self::ENTRANCE,
            Transition::Content => Self::CONTENT,
            Transition::DrillIn => Self::DRILL_IN,
            Transition::DrillOut => Self::DRILL_OUT,
            Transition::Reposition { .. } => Self::REPOSITION,
            Transition::PopIn { .. } => Self::POP_IN,
            Transition::PopOut { .. } => Self::POP_OUT,
        }
    }
}

impl Transition {
    fn propagates_to_children(self) -> bool {
        matches!(self, Transition::Entrance { stagger: true })
    }

    /// 解析本次转场的初值 / 终值（偏移 + 不透明度）。`rect_origin` = 节点当前布局原点
    /// （`Reposition` 由 `from - rect_origin` 求旧位偏移）。
    fn resolve(self, p: TransitionParams, rect_origin: Point) -> Resolved {
        let d = p.offset;
        let (from_scale, to_scale) = (p.from_scale, p.to_scale);
        match self {
            Transition::Entrance { .. } | Transition::Content => Resolved {
                from_offset: Point::new(0.0, d),
                from_opacity: 0.0,
                to_offset: Point::ORIGIN,
                to_opacity: 1.0,
                from_scale,
                to_scale,
            },
            // 图层 API 无缩放：用「下方偏移 + 透明」近似「略缩小放大到位」。
            // 钻取 = 纯缩放：起始略小 / 略大，放大到原位，不位移。
            Transition::DrillIn => Resolved {
                from_offset: Point::ORIGIN,
                from_opacity: 0.0,
                to_offset: Point::ORIGIN,
                to_opacity: 1.0,
                from_scale,
                to_scale,
            },
            Transition::DrillOut => Resolved {
                from_offset: Point::ORIGIN,
                from_opacity: 0.0,
                to_offset: Point::ORIGIN,
                to_opacity: 1.0,
                from_scale,
                to_scale,
            },
            Transition::Reposition { from } => Resolved {
                from_offset: Point::new(
                    from.x - rect_origin.x,
                    from.y - rect_origin.y,
                ),
                from_opacity: 1.0,
                to_offset: Point::ORIGIN,
                to_opacity: 1.0,
                from_scale,
                to_scale,
            },
            Transition::PopIn { edge } => {
                let (ux, uy) = edge.unit();
                Resolved {
                    from_offset: Point::new(ux * d, uy * d),
                    from_opacity: 0.0,
                    to_offset: Point::ORIGIN,
                    to_opacity: 1.0,
                    from_scale,
                    to_scale,
                }
            }
            Transition::PopOut { edge } => {
                let (ux, uy) = edge.unit();
                Resolved {
                    from_offset: Point::ORIGIN,
                    from_opacity: 1.0,
                    to_offset: Point::new(ux * d, uy * d),
                    to_opacity: 0.0,
                    from_scale,
                    to_scale,
                }
            }
        }
    }
}

/// 转场解析后的初值 / 终值。
#[derive(Debug, Clone, Copy)]
struct Resolved {
    from_offset: Point,
    from_opacity: f32,
    to_offset: Point,
    to_opacity: f32,
    from_scale: f32,
    to_scale: f32,
}

/// 一次转场的**视觉量**：初值 / 终值 + 时长 / 曲线。由 [`Transition::visual`] 解析。
///
/// 与 `LayerAnimSpec` 的分工：图层动画（`set_layer` + `animate_layer`）把节点内容搬进一个
/// 独立子表面，由外壳光栅一次；**表面级**动画不搬内容 —— 弹层整体就是一个 xdg_popup 表面，
/// 位移 / 不透明度直接交给合成器的 `ether_visual_v1` 推进，客户端一帧都不重画。
/// 故这里只有视觉值与曲线，没有序号 / 图层身份。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct VisualAnim {
    pub duration_ms: u32,
    pub delay_ms: u32,
    /// cubic-bezier (x1, y1, x2, y2)。
    pub curve: [f32; 4],
    pub from_x: f32,
    pub from_y: f32,
    pub from_opacity: f32,
    pub to_x: f32,
    pub to_y: f32,
    pub to_opacity: f32,
}

impl VisualAnim {
    /// 以 `now` 的呈现值为新起点（中断接续）：初值改成当前值，终值不变。
    pub fn continue_from(mut self, offset: Point, opacity: f32) -> Self {
        self.from_x = offset.x;
        self.from_y = offset.y;
        self.from_opacity = opacity;
        self
    }
}

impl Transition {
    /// 解析成本次转场的视觉量（`rect_origin` = 节点当前布局原点，仅 `Reposition` 用到）。
    pub fn visual(self, p: TransitionParams, rect_origin: Point) -> VisualAnim {
        let r = self.resolve(p, rect_origin);
        VisualAnim {
            duration_ms: p.duration_ms,
            delay_ms: p.delay_ms,
            curve: p.curve,
            from_x: r.from_offset.x,
            from_y: r.from_offset.y,
            from_opacity: r.from_opacity,
            to_x: r.to_offset.x,
            to_y: r.to_offset.y,
            to_opacity: r.to_opacity,
        }
    }
}

/// 视觉动画在「已过 `elapsed_ms`」时的呈现值 `(偏移, 不透明度)`。
///
/// 与 `estimate` 同一套贝塞尔反解，差别只在时钟来源：这里由调用方给累计毫秒（元素树的
/// 弹层退场按帧 dt 累计，测试因此能精确复现；`Instant` 版本测不了毫秒级中间值）。
pub fn visual_at_ms(a: &VisualAnim, elapsed_ms: f64) -> (Point, f32) {
    lerp_visual(
        a.curve,
        a.duration_ms.max(1) as f64,
        a.delay_ms as f64,
        Point::new(a.from_x, a.from_y),
        a.from_opacity,
        Point::new(a.to_x, a.to_y),
        a.to_opacity,
        elapsed_ms,
    )
}

/// 视觉值插值的唯一实现（`estimate` 与 `visual_at_ms` 共用，防止两处缓动分叉）。
///
/// 带缩放的三元组版本：主画面转场（无合成图层）需要「偏移 + 不透明度 + 缩放」。
#[allow(clippy::too_many_arguments)]
fn lerp_values(
    curve: [f32; 4],
    duration_ms: f64,
    delay_ms: f64,
    from_offset: Point,
    from_opacity: f32,
    from_scale: f32,
    to_offset: Point,
    to_opacity: f32,
    to_scale: f32,
    elapsed_ms: f64,
) -> (Point, f32, f32) {
    let e = elapsed_ms - delay_ms;
    if e <= 0.0 {
        return (from_offset, from_opacity, from_scale);
    }
    let t = (e / duration_ms.max(1.0)).clamp(0.0, 1.0) as f32;
    let k = bezier_y(curve, t);
    let lerp = |from: f32, to: f32| from + (to - from) * k;
    (
        Point::new(
            lerp(from_offset.x, to_offset.x),
            lerp(from_offset.y, to_offset.y),
        ),
        lerp(from_opacity, to_opacity),
        lerp(from_scale, to_scale),
    )
}

/// 只有偏移 / 不透明度的调用方（弹层、图层路径）用这一版。
#[allow(clippy::too_many_arguments)]
fn lerp_visual(
    curve: [f32; 4],
    duration_ms: f64,
    delay_ms: f64,
    from_offset: Point,
    from_opacity: f32,
    to_offset: Point,
    to_opacity: f32,
    elapsed_ms: f64,
) -> (Point, f32) {
    let (o, op, _) = lerp_values(
        curve, duration_ms, delay_ms, from_offset, from_opacity, 1.0, to_offset, to_opacity, 1.0,
        elapsed_ms,
    );
    (o, op)
}

impl Tree {
    /// 给节点（`Entrance { stagger: true }` 时改为其直接子项）发转场：自动 `set_layer`、
    /// 放初值、`animate_layer` 到终值。返回本次转场句柄。
    ///
    /// stagger 的上限为 `STAGGER_MAX_ITEMS`（超出的与第 N 个同时）；顺序 = children 顺序。
    /// 内容就绪门控的目标 = 各动画目标自身（参 `play_transition_gated_on`）。
    pub fn play_transition(
        &mut self,
        id: WidgetId,
        t: Transition,
        p: TransitionParams,
    ) -> TransitionHandle {
        self.play_transition_at_gated_on(id, None, t, p, Instant::now())
    }

    /// 内容就绪门控的显式门版本：动画目标 `id` 的发起以**另一节点** `gate` 的内容就绪为前置。
    ///
    /// 用于「启动遮罩收起等外部内容首帧」这类目标子树自身已就绪、但要等别的节点备好的场景
    /// （参 `docs/ELEMENT_TREE.md`「内容就绪与动画门控」）。
    pub fn play_transition_gated_on(
        &mut self,
        id: WidgetId,
        gate: WidgetId,
        t: Transition,
        p: TransitionParams,
    ) -> TransitionHandle {
        self.play_transition_at_gated_on(id, Some(gate), t, p, Instant::now())
    }

    /// `play_transition` 的可注入时钟版本（测试用确定性时刻；外壳走 `Instant::now()`）。
    #[cfg(test)]
    pub(crate) fn play_transition_at(
        &mut self,
        id: WidgetId,
        t: Transition,
        p: TransitionParams,
        now: Instant,
    ) -> TransitionHandle {
        self.play_transition_at_gated_on(id, None, t, p, now)
    }

    /// 转场发起的共同实现：`gate = None` 时各目标门控自身；`Some(g)` 时统一门控 `g`。
    pub(crate) fn play_transition_at_gated_on(
        &mut self,
        id: WidgetId,
        gate: Option<WidgetId>,
        t: Transition,
        p: TransitionParams,
        now: Instant,
    ) -> TransitionHandle {
        if !self.contains(id) {
            return TransitionHandle {
                id,
                serial: 0,
                start: now,
                keep_layer: p.keep_layer,
            };
        }
        if t.propagates_to_children() && !self.children(id).is_empty() {
            let kids: Vec<WidgetId> = self.children(id).to_vec();
            let mut first = TransitionHandle {
                id,
                serial: 0,
                start: now,
                keep_layer: p.keep_layer,
            };
            for (i, k) in kids.into_iter().enumerate() {
                let step = i.min(STAGGER_MAX_ITEMS);
                let pk = TransitionParams {
                    delay_ms: p.delay_ms + (step as u32) * p.stagger_ms,
                    ..p
                };
                let h = self.play_one(k, gate, t, pk, now);
                if i == 0 {
                    first.serial = h.serial;
                    first.start = h.start;
                }
            }
            first
        } else {
            self.play_one(id, gate, t, p, now)
        }
    }

    /// 单节点转场（stagger 传播后的每个目标各走一次）。`gate = None` → 门控自身。
    fn play_one(
        &mut self,
        id: WidgetId,
        gate: Option<WidgetId>,
        t: Transition,
        p: TransitionParams,
        now: Instant,
    ) -> TransitionHandle {
        if !self.layers_supported() {
            // 合成器没有 `ether_composition_v1`：不建图层（pf-2：不 CPU 光栅整页），改在主画面
            // 里播（见 `InlineTransition`）。serial = 0：没有外壳回报的图层事件，走完自行移除。
            let rect_origin = self.rect(id).map_or(Point::ORIGIN, |r| r.origin);
            let mut r = t.resolve(p, rect_origin);
            // 中断：从当前呈现值接续（不跳变），与图层路径同一语义。
            if let Some(cur) = self.inline_transitions.get(&id) {
                r.from_offset = cur.visual.0;
                r.from_opacity = cur.visual.1;
                r.from_scale = cur.visual.2;
            }
            let anim = ActiveTransition {
                serial: 0,
                start: now,
                delay_ms: p.delay_ms as f64,
                duration_ms: p.duration_ms.max(1) as f64,
                curve: p.curve,
                from_offset: r.from_offset,
                from_opacity: r.from_opacity,
                to_offset: r.to_offset,
                to_opacity: r.to_opacity,
                from_scale: r.from_scale,
                to_scale: r.to_scale,
                keep_layer: p.keep_layer,
            };
            self.inline_transitions.insert(
                id,
                InlineTransition {
                    anim,
                    elapsed_ms: None,
                    visual: (r.from_offset, r.from_opacity, r.from_scale),
                },
            );
            self.request_inline_frame();
            return TransitionHandle {
                id,
                serial: 0,
                start: now,
                keep_layer: p.keep_layer,
            };
        }
        let rect_origin = self.rect(id).map_or(Point::ORIGIN, |r| r.origin);
        let mut r = t.resolve(p, rect_origin);
        // 中断：已有进行中的转场且图层已建 → 从当前呈现值接续（不跳变、不叠加）。
        if self.layer_created(id)
            && let Some(active) = self.transitions.get(&id)
        {
            let (off, op) = estimate(active, now);
            r.from_offset = off;
            r.from_opacity = op;
        }
        self.set_layer(id, true);
        let serial = self.next_layer_serial.max(1);
        self.next_layer_serial = self.next_layer_serial.wrapping_add(1).max(1);
        let spec = LayerAnimSpec {
            serial,
            duration_ms: p.duration_ms,
            delay_ms: p.delay_ms,
            curve: p.curve,
            to_x: r.to_offset.x,
            to_y: r.to_offset.y,
            to_opacity: r.to_opacity,
        };
        let active = ActiveTransition {
            serial,
            start: now,
            delay_ms: p.delay_ms as f64,
            duration_ms: p.duration_ms.max(1) as f64,
            curve: p.curve,
            from_offset: r.from_offset,
            from_opacity: r.from_opacity,
            to_offset: r.to_offset,
            to_opacity: r.to_opacity,
            from_scale: r.from_scale,
            to_scale: r.to_scale,
            keep_layer: p.keep_layer,
        };
        let pending = PendingStart {
            offset: r.from_offset,
            opacity: r.from_opacity,
            animate: spec,
        };
        // 门控目标：显式门优先，否则 = 本次动画目标自身。
        let gate = gate.unwrap_or(id);
        if self.node_content_ready(gate) {
            // 内容已就绪：照常立即起跑（图层建好后补发起始命令）。
            self.transitions.insert(id, active);
            self.emit_pending_start(id, pending);
        } else {
            // 内容未就绪：挂起（不丢弃）。就绪事件 / 超时到达后从 t=0 起跑。
            self.gated_starts.insert(
                id,
                GatedStart {
                    anim: GatedAnim::Transition { pending, active },
                    gate,
                    age: 0.0,
                },
            );
        }
        TransitionHandle {
            id,
            serial,
            start: now,
            keep_layer: p.keep_layer,
        }
    }

    /// 发出一次起始（初值 + Animate）：图层已建则直接发，否则暂存待建层。
    pub(crate) fn emit_pending_start(&mut self, id: WidgetId, pending: PendingStart) {
        if self.layer_created(id) {
            self.set_layer_offset(id, pending.offset.x, pending.offset.y);
            self.set_layer_opacity(id, pending.opacity);
            self.push_animate(id, pending.animate);
        } else {
            self.pending_starts.insert(id, pending);
        }
    }

    /// 节点当前呈现的图层视觉 `(偏移, 不透明度)`。无进行中转场时返回中性值 `((0,0), 1)`。
    ///
    /// `now` 与转场起始时刻之差换算成缓动进度；用于中断接续时估算起点。
    pub fn current_layer_visual(&self, id: WidgetId, now: Instant) -> (Point, f32) {
        match self.transitions.get(&id) {
            Some(a) => estimate(a, now),
            None => self
                .inline_transitions
                .get(&id)
                .map_or((Point::ORIGIN, 1.0), |t| (t.visual.0, t.visual.1)),
        }
    }

    /// 是否仍有进行中的转场（诊断 / 测试）。
    pub fn has_active_transition(&self, id: WidgetId) -> bool {
        self.transitions.contains_key(&id) || self.inline_transitions.contains_key(&id)
    }

    /// 外壳回报图层动画完成 / 被打断（harness `TreeApp::on_layer_event` 转达）。
    /// `keep_layer == false` 的转场在终态撤销图层；`serial` 不匹配（已被新转场替换）忽略。
    pub fn on_layer_event(&mut self, id: WidgetId, serial: u32, outcome: LayerOutcome) {
        match self.transitions.get(&id) {
            Some(a) if a.serial == serial => {}
            _ => return,
        }
        let keep = self.transitions.get(&id).is_some_and(|a| a.keep_layer);
        self.transitions.remove(&id);
        self.pending_starts.remove(&id);
        self.gated_starts.remove(&id);
        if !keep {
            self.set_layer(id, false);
        }
        let _ = outcome; // Done 与 Cancelled 目前同处置：终态撤层。
    }

    /// 合成器不支持图层动画（harness `LayerEvent::Unsupported`）：直接到终值 —— 撤掉图层后
    /// 节点回到主场景的自然位置（视觉终值），保持可见。
    pub fn on_layer_unsupported(&mut self) {
        let ids: Vec<WidgetId> = self.transitions.keys().copied().collect();
        for id in ids {
            let keep = self.transitions.get(&id).is_some_and(|a| a.keep_layer);
            self.transitions.remove(&id);
            self.pending_starts.remove(&id);
            if !keep {
                self.set_layer(id, false);
            }
        }
        // 挂起的动画一并作废：合成器不支持图层动画，等也没意义。
        for (id, _) in std::mem::take(&mut self.gated_starts) {
            self.set_layer(id, false);
        }
        self.gated_clips.clear();
    }

    /// 图层建好后发出暂存的起始命令（`Create` → 初值 → `Animate`）。每帧 `sync_layers` 之后调用。
    pub(crate) fn flush_pending_starts(&mut self) {
        if self.pending_starts.is_empty() {
            return;
        }
        let ids: Vec<WidgetId> = self.pending_starts.keys().copied().collect();
        for id in ids {
            if !self.layer_created(id) {
                continue;
            }
            let Some(p) = self.pending_starts.remove(&id) else {
                continue;
            };
            self.set_layer_offset(id, p.offset.x, p.offset.y);
            self.set_layer_opacity(id, p.opacity);
            self.push_animate(id, p.animate);
        }
    }
}

/// 估算一条进行中转场在 `now` 的视觉值。
fn estimate(a: &ActiveTransition, now: Instant) -> (Point, f32) {
    let elapsed = now.saturating_duration_since(a.start).as_secs_f64() * 1000.0;
    lerp_visual(
        a.curve,
        a.duration_ms,
        a.delay_ms,
        a.from_offset,
        a.from_opacity,
        a.to_offset,
        a.to_opacity,
        elapsed,
    )
}

/// 供 `tree.rs` 在节点移除时清理其转场状态（避免残留）。
impl Tree {
    pub(crate) fn drop_transition_state(&mut self, id: WidgetId) {
        self.inline_transitions.remove(&id);
        self.transitions.remove(&id);
        self.pending_starts.remove(&id);
        self.gated_starts.remove(&id);
        self.gated_clips.remove(&id);
    }
}

/// 内容就绪门控（参 `docs/ELEMENT_TREE.md`「内容就绪与动画门控」）。
///
/// 就绪信号来自外壳：每次**提交**一帧后把「本帧绘制产物进入提交缓冲的节点」经
/// [`Tree::report_content_committed`] 汇报。首个内容提交的节点置位 `content_ready` 并
/// **上溯祖先**（子树就绪语义）—— 容器自身常无绘制，靠子内容置位。就绪到达后解挂
/// 等待中的动画，从当前呈现时刻起跑（`t = 0`，首帧即在起始位置）。
impl Tree {
    /// 节点（含其子树）是否已提交过首个内容。门控判据。
    pub fn content_ready(&self, id: WidgetId) -> bool {
        self.node_content_ready(id)
    }

    /// 外壳提交一帧后汇报：`painted` = 本帧绘制产物进入提交缓冲的节点（`FrameOutput::painted`）。
    ///
    /// 首次出现者置位 `content_ready`（并上溯祖先），解挂其挂起的动画。返回本次新就绪的
    /// 节点（`ContentReady` 内部事件，发现顺序）。就绪是单调的：置位后不再复位。
    pub fn report_content_committed(&mut self, painted: &[WidgetId]) -> Vec<WidgetId> {
        self.report_content_ready(painted, true)
    }

    /// 合成器已确认提供本图层内容；客户端空场景无需伪造绘制来解挂动画。
    /// 仅接受已声明图层，普通节点仍须沿用非空绘制的提交契约。
    pub fn report_compositor_content_committed(&mut self, id: WidgetId) -> Vec<WidgetId> {
        if !self.is_layer(id) { return Vec::new(); }
        self.report_content_ready(&[id], false)
    }

    fn report_content_ready(&mut self, painted: &[WidgetId], require_paint: bool) -> Vec<WidgetId> {
        let mut newly = Vec::new();
        for &id in painted {
            if self.node_content_ready(id) || (require_paint && !self.node_has_paint(id)) {
                continue;
            }
            // 上溯：子树任一节点首次提交内容 → 祖先（含自身）就绪，直达根或已就绪者。
            let mut cur = Some(id);
            while let Some(c) = cur {
                if self.node_content_ready(c) || !self.mark_node_content_ready(c) {
                    break;
                }
                newly.push(c);
                cur = self.parent(c);
            }
        }
        if !newly.is_empty() {
            // 解挂：就绪判据（`gate`）落在本次新就绪集合里的挂起动画。
            // 挂起队列通常极小，线性扫描即可（非每帧全树遍历）。
            let ready: std::collections::BTreeSet<WidgetId> = newly.iter().copied().collect();
            let to_release: Vec<WidgetId> = self
                .gated_starts
                .iter()
                .filter(|(_, g)| ready.contains(&g.gate))
                .map(|(id, _)| *id)
                .collect();
            let clips_to_release: Vec<WidgetId> = self
                .gated_clips
                .iter()
                .filter(|(_, g)| ready.contains(&g.gate))
                .map(|(id, _)| *id)
                .collect();
            let now = Instant::now();
            for id in to_release {
                self.release_gated(id, now);
            }
            for id in clips_to_release {
                self.release_gated_clip(id);
            }
        }
        newly
    }

    /// 推进挂起动画的等待时长；达 `CONTENT_READY_TIMEOUT_SECS` 解挂并记 WARN。
    /// 每帧调用（`tree.rs::frame`）。无挂起时为一次空表判断，无遍历。
    pub(crate) fn tick_gated(&mut self) {
        if self.gated_starts.is_empty() && self.gated_clips.is_empty() {
            return;
        }
        let timeout = kanesumi_core::interaction::CONTENT_READY_TIMEOUT_SECS;
        let dt = self.frame_dt();
        let mut expired = Vec::new();
        for (id, g) in self.gated_starts.iter_mut() {
            g.age += dt;
            if g.age >= timeout {
                expired.push(*id);
            }
        }
        let mut expired_clips = Vec::new();
        for (id, g) in self.gated_clips.iter_mut() {
            g.age += dt;
            if g.age >= timeout {
                expired_clips.push(*id);
            }
        }
        for id in expired_clips {
            log::warn!("内容就绪超时（{timeout}s）未到，节点 {id:?} 裁剪动画解挂放行");
            self.release_gated_clip(id);
        }
        let now = Instant::now();
        for id in expired {
            log::warn!(
                "内容就绪超时（{timeout}s）未到，节点 {id:?} 动画解挂放行（解码失败 / 死图不得冻结界面）"
            );
            self.release_gated(id, now);
        }
    }

    /// 解挂一条动画：转场补记起始时刻（`t = 0` = 现在）后按常规路径发起；直接图层动画原样发出。
    fn release_gated(&mut self, id: WidgetId, now: Instant) {
        let Some(g) = self.gated_starts.remove(&id) else {
            return;
        };
        match g.anim {
            GatedAnim::Transition {
                pending,
                mut active,
            } => {
                active.start = now;
                self.transitions.insert(id, active);
                self.emit_pending_start(id, pending);
            }
            GatedAnim::Layer(spec) => self.push_animate(id, spec),
            GatedAnim::Clip(spec) => self.push_animate_clip(id, spec),
        }
    }

    /// 解挂一条裁剪动画（独立队列 `gated_clips`）。
    fn release_gated_clip(&mut self, id: WidgetId) {
        if let Some(g) = self.gated_clips.remove(&id)
            && let GatedAnim::Clip(spec) = g.anim
        {
            self.push_animate_clip(id, spec);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use kanesumi_core::ThemeColor;

    use super::*;
    use crate::layer::{LayerAnimSpec, LayerOp};
    use crate::props::{Align, Insets, LayoutProps};
    use crate::testing::TestHarness;
    use crate::widgets::{Border, Stack};

    /// 单节点：400×300 表面里一个 120×40 的实心 Border。
    fn setup_single() -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(400.0, 300.0);
        let props = LayoutProps {
            width: Some(120.0),
            height: Some(40.0),
            h_align: Align::Start,
            v_align: Align::Start,
            margin: Insets::new(20.0, 20.0, 0.0, 0.0),
            ..LayoutProps::default()
        };
        let node = h
            .tree
            .insert_with(h.root(), Border::new().background(ThemeColor::Background), props);
        h.frame();
        (h, node)
    }

    /// 容器 + `n` 个子项（列）。
    fn setup_children(n: usize) -> (TestHarness, WidgetId, Vec<WidgetId>) {
        let mut h = TestHarness::new(400.0, 300.0);
        let container = h.tree.insert(h.root(), Stack::column().with_spacing(8.0));
        let mut kids = Vec::new();
        for _ in 0..n {
            let props = LayoutProps {
                width: Some(120.0),
                height: Some(24.0),
                h_align: Align::Start,
                ..LayoutProps::default()
            };
            kids.push(h.tree.insert_with(
                container,
                Border::new().background(ThemeColor::Background),
                props,
            ));
        }
        h.frame();
        (h, container, kids)
    }

    fn animate_spec(op: &LayerOp) -> Option<LayerAnimSpec> {
        match op {
            LayerOp::Animate { spec, .. } => Some(*spec),
            _ => None,
        }
    }

    fn offset_of(op: &LayerOp) -> Option<(f32, f32)> {
        match op {
            LayerOp::Offset { x, y, .. } => Some((*x, *y)),
            _ => None,
        }
    }

    fn opacity_of(op: &LayerOp) -> Option<f32> {
        match op {
            LayerOp::Opacity { opacity, .. } => Some(*opacity),
            _ => None,
        }
    }

    #[test]
    fn entrance_emits_create_initial_then_animate() {
        let (mut h, node) = setup_single();
        h.tree
            .play_transition(node, Transition::Entrance { stagger: false }, TransitionParams::ENTRANCE);
        // 图层未 Create 前不产生任何命令；建层帧一次性补上 Create → 初值 → Animate。
        assert!(h.tree.take_layer_ops().is_empty(), "建层前无图层命令");
        h.frame();
        let ops = h.tree.take_layer_ops();
        assert!(matches!(ops.first(), Some(LayerOp::Create { id, .. }) if *id == node));
        assert_eq!(ops.iter().find_map(offset_of), Some((0.0, 40.0)), "初值：下移 40");
        assert_eq!(ops.iter().find_map(opacity_of), Some(0.0), "初值：透明");
        let spec = ops.iter().find_map(animate_spec).expect("含 Animate");
        // 起始命令顺序：初值（Offset / Opacity）先于 Animate。
        let io = ops.iter().position(|o| offset_of(o).is_some()).unwrap();
        let ia = ops.iter().position(|o| animate_spec(o).is_some()).unwrap();
        assert!(io < ia, "先设初值再 Animate");
        assert_eq!(spec.duration_ms, 300);
        assert_eq!(spec.delay_ms, 0);
        assert_eq!(spec.curve, CURVE_UWP_OPEN);
        assert_eq!((spec.to_x, spec.to_y), (0.0, 0.0), "终值：原位");
        assert_eq!(spec.to_opacity, 1.0);
    }

    #[test]
    fn stagger_delays_children_in_order_and_caps() {
        let (mut h, container, kids) = setup_children(13);
        h.tree.play_transition(
            container,
            Transition::Entrance { stagger: true },
            TransitionParams::ENTRANCE,
        );
        h.frame();
        let ops = h.tree.take_layer_ops();
        assert!(!h.tree.is_layer(container), "stagger 只动子项，容器自身不建层");
        for k in &kids {
            assert!(h.tree.is_layer(*k), "每个直接子项各建一层");
        }
        let delays: Vec<u32> = ops.iter().filter_map(animate_spec).map(|s| s.delay_ms).collect();
        assert_eq!(delays.len(), kids.len());
        let expect = |i: usize| (i.min(STAGGER_MAX_ITEMS) as u32) * 30;
        for (i, d) in delays.iter().enumerate() {
            assert_eq!(*d, expect(i), "第 {i} 个子项 delay");
        }
    }

    #[test]
    fn stagger_falls_back_to_self_without_children() {
        let (mut h, node) = setup_single();
        h.tree.play_transition(
            node,
            Transition::Entrance { stagger: true },
            TransitionParams::ENTRANCE,
        );
        h.frame();
        assert!(h.tree.is_layer(node), "无子项时退回对自身建层");
    }

    #[test]
    fn interruption_continues_from_estimated_current_value() {
        let (mut h, node) = setup_single();
        let t0 = Instant::now();
        let h1 = h
            .tree
            .play_transition_at(node, Transition::Content, TransitionParams::CONTENT, t0);
        h.frame();
        h.tree.take_layer_ops();
        assert!(h.tree.is_layer(node));

        // 进行到 150ms（时长 300ms 的一半）：估值应等于贝塞尔解析值。
        let mid = t0 + Duration::from_millis(150);
        let (est, est_op) = h.tree.current_layer_visual(node, mid);
        let k = bezier_y(CURVE_UWP_OPEN, 0.5);
        let expect_y = 16.0 + (0.0 - 16.0) * k;
        let expect_op = 0.0 + (1.0 - 0.0) * k;
        assert!(
            (est.y - expect_y).abs() < 0.5,
            "估值 {est:?} 与贝塞尔解析值 {expect_y} 误差应 < 0.5px"
        );
        assert!((est_op - expect_op).abs() < 0.02);

        // 中断：新转场的起点 = 当前呈现值，不跳变。
        let h2 = h
            .tree
            .play_transition_at(node, Transition::PopIn { edge: Edge::Top }, TransitionParams::POP_IN, mid);
        let ops = h.tree.take_layer_ops();
        let start = ops.iter().find_map(offset_of).expect("新转场先设初值");
        assert!(
            (start.0 - est.x).abs() < 0.5 && (start.1 - est.y).abs() < 0.5,
            "中断起点 {start:?} 应接续当前值 {est:?}"
        );
        assert!(h.tree.has_active_transition(node));
        assert_eq!(h2.serial, h1.serial + 1, "序号递增，旧句柄失效");
    }

    #[test]
    fn transition_does_not_repaint_subtree() {
        let (mut h, node) = setup_single();
        h.frame();
        h.tree
            .play_transition(node, Transition::Entrance { stagger: false }, TransitionParams::ENTRANCE);
        h.frame(); // 建层帧：一次重画把内容搬进图层
        let painted = h.tree.painted(node).to_vec();
        for _ in 0..8 {
            h.frame();
        }
        assert_eq!(h.tree.painted(node), painted.as_slice(), "转场期间内容不变不得重画");
        assert!(!h.tree.needs_frame(), "转场由合成器推进，树不必续帧");
    }

    #[test]
    fn keep_layer_false_removes_after_done_true_keeps() {
        let (mut h, node) = setup_single();
        let hd = h.tree.play_transition(
            node,
            Transition::Content,
            TransitionParams { keep_layer: false, ..TransitionParams::CONTENT },
        );
        h.frame();
        h.tree.take_layer_ops();
        assert!(h.tree.is_layer(node));
        h.tree.on_layer_event(node, hd.serial, LayerOutcome::Done);
        let ops = h.tree.take_layer_ops();
        assert!(ops.iter().any(|o| matches!(o, LayerOp::Remove { .. })), "Done 后撤图层");
        assert!(!h.tree.is_layer(node));

        // keep_layer: true 则保留。
        let hk = h.tree.play_transition(
            node,
            Transition::Content,
            TransitionParams { keep_layer: true, ..TransitionParams::CONTENT },
        );
        h.frame();
        h.tree.take_layer_ops();
        h.tree.on_layer_event(node, hk.serial, LayerOutcome::Done);
        assert!(h.tree.is_layer(node), "keep_layer 保留图层");
        assert!(!h.tree.has_active_transition(node));
    }

    #[test]
    fn stale_event_serial_is_ignored() {
        let (mut h, node) = setup_single();
        let h1 = h.tree.play_transition_at(
            node,
            Transition::Content,
            TransitionParams::CONTENT,
            Instant::now(),
        );
        h.frame();
        h.tree.take_layer_ops();
        // 中断产生新序号。
        let h2 = h.tree.play_transition_at(
            node,
            Transition::PopIn { edge: Edge::Bottom },
            TransitionParams::POP_IN,
            Instant::now(),
        );
        assert_ne!(h1.serial, h2.serial);
        // 旧序号的迟到 Done 不得撤掉新转场的图层。
        h.tree.on_layer_event(node, h1.serial, LayerOutcome::Done);
        assert!(h.tree.is_layer(node), "旧序号忽略");
        assert!(h.tree.has_active_transition(node));
    }

    #[test]
    fn unsupported_jumps_to_terminal_and_keeps_node_visible() {
        let (mut h, node) = setup_single();
        h.tree
            .play_transition(node, Transition::Entrance { stagger: false }, TransitionParams::ENTRANCE);
        h.frame();
        h.tree.take_layer_ops();
        assert!(h.tree.is_layer(node));
        h.tree.on_layer_unsupported();
        assert!(!h.tree.is_layer(node), "不支持时撤层，节点回主场景");
        assert!(h.tree.is_visible(node));
        assert!(!h.tree.has_active_transition(node));
        h.frame();
        assert!(!h.tree.painted(node).is_empty(), "节点照常绘制（可见）");
    }

    #[test]
    fn unsupported_layers_navigation_never_creates_layer() {
        let (mut h, node) = setup_single();
        let rect = h.tree.rect(node).expect("节点已布局");
        h.tree.set_layers_supported(false);
        assert!(!h.tree.layers_supported());
        let handle = h.tree.play_transition(
            node,
            Transition::Entrance { stagger: false },
            TransitionParams::ENTRANCE,
        );
        assert_eq!(handle.serial, 0, "无合成图层：没有可回报的动画序号");
        // 12-08 起改为主画面转场（用户：KWin 上要有动画）：动画由树自己推进，不等外壳事件。
        assert!(h.tree.has_active_transition(node), "无图层时在主画面里播");
        // 本帧及之后的每一帧都不得产出建层命令（原缺陷：Unsupported 之后照建 CPU 光栅层）。
        for frame in 0..3 {
            h.frame();
            let ops = h.tree.take_layer_ops();
            assert!(
                !ops.iter().any(|o| matches!(o, LayerOp::Create { .. } | LayerOp::ScrollerCreate { .. })),
                "第 {frame} 帧仍产出建层命令：{ops:?}"
            );
        }
        assert!(!h.tree.is_layer(node), "节点留在主场景，不是图层");
        assert!(h.tree.is_visible(node), "节点保持可见");
        assert_eq!(h.tree.rect(node), Some(rect), "布局终值 = 自然位置，不被转场改动");
        h.settle();
        assert!(!h.tree.has_active_transition(node), "主画面转场自行走完");
        assert!(
            !h.tree.take_layer_ops().iter().any(|o| matches!(o, LayerOp::Create { .. } | LayerOp::ScrollerCreate { .. })),
            "走完全程也不建层"
        );
        assert_eq!(
            h.tree.current_layer_visual(node, Instant::now()),
            (Point::ORIGIN, 1.0),
            "终值 = 原位、完全不透明"
        );
        assert!(!h.tree.painted(node).is_empty(), "节点照常绘制");
    }

    #[test]
    fn unsupported_layers_two_navigations_both_skip_create() {
        let (mut h, node) = setup_single();
        let rect = h.tree.rect(node).expect("节点已布局");
        h.tree.set_layers_supported(false);
        // 原缺陷：第一次导航被回报 Unsupported 后，第二次导航仍会再建一次整页 CPU 光栅层。
        for nav in 0..2 {
            h.tree.play_transition(
                node,
                Transition::Content,
                TransitionParams::CONTENT,
            );
            h.frame();
            let ops = h.tree.take_layer_ops();
            assert!(
                !ops.iter().any(|o| matches!(o, LayerOp::Create { .. } | LayerOp::ScrollerCreate { .. })),
                "第 {nav} 次导航仍建层：{ops:?}"
            );
            assert!(!h.tree.is_layer(node), "第 {nav} 次导航后仍不得成为图层");
            assert_eq!(h.tree.rect(node), Some(rect));
            assert!(h.tree.is_visible(node));
            h.settle();
            assert!(!h.tree.has_active_transition(node), "第 {nav} 次导航的主画面转场走完");
            assert!(
                !h.tree.take_layer_ops().iter().any(|o| matches!(o, LayerOp::Create { .. } | LayerOp::ScrollerCreate { .. })),
                "第 {nav} 次导航走完全程也不建层"
            );
        }
    }

    /// 本帧场景里 `node` 背景（唯一一条整节点宽的 FillRect）的 (y, alpha)。
    fn bg_of(out: &crate::tree::FrameOutput, width: f32) -> Option<(f32, f32)> {
        out.scene.commands.iter().find_map(|c| match c {
            kanesumi_canvas::SceneCommand::FillRect { rect, color, .. }
                if (rect.size.width - width).abs() < 0.01 =>
            {
                Some((rect.origin.y, color.a))
            }
            _ => None,
        })
    }

    #[test]
    fn inline_entrance_slides_and_fades_in_main_scene() {
        // 无合成图层（KWin 独立窗口）：Entrance 在主画面里播 —— 首帧下移 40、全透明，
        // 中途在两者之间，走完回原位、不透明。用户 12-08 反馈「KDE 上没有动画」的回归门。
        let (mut h, node) = setup_single();
        h.tree.set_layers_supported(false);
        let rest_y = h.tree.rect(node).unwrap().origin.y;
        h.tree.play_transition(node, Transition::Entrance { stagger: false }, TransitionParams::ENTRANCE);
        let (y0, a0) = bg_of(h.frame(), 120.0).expect("首帧场景里有节点背景");
        assert_eq!(y0, rest_y + 40.0, "起跑帧 = 初值（下移 40），不吃起跑帧的 dt");
        assert_eq!(a0, 0.0, "起跑帧全透明");
        for _ in 0..6 {
            h.frame();
        }
        let (y1, a1) = bg_of(h.frame(), 120.0).unwrap();
        assert!(y1 > rest_y && y1 < rest_y + 40.0, "中途位移在初终值之间：{y1}");
        assert!(a1 > 0.0 && a1 < 1.0, "中途半透明：{a1}");
        h.settle();
        let out = h.frame();
        let (y2, a2) = bg_of(out, 120.0).unwrap();
        assert_eq!((y2, a2), (rest_y, 1.0), "走完回原位、不透明");
        assert!(!h.tree.needs_frame(), "走完后树静止（不空转出帧）");
    }

    #[test]
    fn inline_transition_damage_covers_old_and_new_position() {
        // 主画面转场每帧都要把子树的旧位置与新位置记进损伤，否则增量重画会留残影。
        let (mut h, node) = setup_single();
        h.tree.set_layers_supported(false);
        let r = h.tree.rect(node).unwrap();
        h.tree.play_transition(node, Transition::Entrance { stagger: false }, TransitionParams::ENTRANCE);
        h.frame();
        for _ in 0..3 {
            let before = h.tree.current_layer_visual(node, Instant::now()).0.y.round();
            let out = h.frame();
            let d = out.damage.expect("动画帧必有损伤");
            assert!(!out.full, "动画帧走局部重画，不退成整幅");
            let after = h.tree.current_layer_visual(node, Instant::now()).0.y.round();
            assert!(after < before, "本帧确有位移：{before} → {after}");
            // 旧位置（before）与新位置（after）都在损伤里。
            assert!(d.origin.y <= r.origin.y + after, "损伤覆盖新位置上缘：{d:?}");
            assert!(d.bottom() >= r.bottom() + before, "损伤覆盖旧位置下缘：{d:?}");
            assert!(d.size.width < 400.0, "损伤只是子树范围，不是整表面：{d:?}");
        }
    }

    #[test]
    fn inline_stagger_children_progress_in_order() {
        let (mut h, container, kids) = setup_children(3);
        h.tree.set_layers_supported(false);
        h.tree.play_transition(container, Transition::Entrance { stagger: true }, TransitionParams::ENTRANCE);
        h.frame();
        h.frame();
        h.frame();
        let off: Vec<f32> = kids
            .iter()
            .map(|k| h.tree.current_layer_visual(*k, Instant::now()).0.y)
            .collect();
        assert!(off[0] < off[1] && off[1] <= off[2], "先发的子项走得更远：{off:?}");
        h.settle();
        for k in &kids {
            assert_eq!(h.tree.current_layer_visual(*k, Instant::now()), (Point::ORIGIN, 1.0));
        }
    }

    #[test]
    fn inline_retrigger_continues_from_current_visual() {
        // 快速连点切页：第二次起播从当前呈现值接续，不跳回 40 px 起点。
        let (mut h, node) = setup_single();
        h.tree.set_layers_supported(false);
        h.tree.play_transition(node, Transition::Entrance { stagger: false }, TransitionParams::ENTRANCE);
        for _ in 0..8 {
            h.frame();
        }
        let (mid, _) = h.tree.current_layer_visual(node, Instant::now());
        assert!(mid.y > 0.0 && mid.y < 40.0);
        h.tree.play_transition(node, Transition::Entrance { stagger: false }, TransitionParams::ENTRANCE);
        h.frame();
        let (again, _) = h.tree.current_layer_visual(node, Instant::now());
        assert!((again.y - mid.y).abs() < 0.01, "接续当前值 {mid:?}，实际 {again:?}");
    }

    #[test]
    fn supported_layers_navigation_still_creates_layer() {
        // 能力为正时的既有路径不变（与上面两条构成对照，防「一律不建层」的假修复）。
        let (mut h, node) = setup_single();
        h.tree.set_layers_supported(true);
        h.tree.play_transition(
            node,
            Transition::Entrance { stagger: false },
            TransitionParams::ENTRANCE,
        );
        h.frame();
        let ops = h.tree.take_layer_ops();
        assert!(
            ops.iter().any(|o| matches!(o, LayerOp::Create { id, .. } if *id == node)),
            "有管理器时照常建层：{ops:?}"
        );
    }

    #[test]
    fn pop_and_drill_directions_and_targets() {
        let p_in = TransitionParams::POP_IN;
        let r = Transition::PopIn { edge: Edge::Top }.resolve(p_in, Point::ORIGIN);
        assert_eq!((r.from_offset.x, r.from_offset.y), (0.0, -24.0));
        assert_eq!((r.to_offset.x, r.to_offset.y), (0.0, 0.0));
        assert_eq!(r.to_opacity, 1.0);

        let p_out = TransitionParams::POP_OUT;
        let r = Transition::PopOut { edge: Edge::Right }.resolve(p_out, Point::ORIGIN);
        assert_eq!((r.from_offset.x, r.from_offset.y), (0.0, 0.0));
        assert_eq!((r.to_offset.x, r.to_offset.y), (24.0, 0.0));
        assert_eq!(r.to_opacity, 0.0);

        // 钻取 = 纯缩放（2026-12-09 用户裁定，一手源 `drill.gif` 逐帧量值）。
        let r = Transition::DrillIn.resolve(TransitionParams::DRILL_IN, Point::ORIGIN);
        assert_eq!((r.from_scale, r.to_scale), (0.8, 1.0), "入场从略小放大到原位");
        assert_eq!((r.from_offset.x, r.from_offset.y), (0.0, 0.0), "钻取不位移");
        assert_eq!((r.from_opacity, r.to_opacity), (0.0, 1.0));

        let r = Transition::DrillOut.resolve(TransitionParams::DRILL_OUT, Point::ORIGIN);
        assert_eq!((r.from_scale, r.to_scale), (1.2, 1.0), "返回从放大态收回");
        assert_eq!((r.from_offset.x, r.from_offset.y), (0.0, 0.0), "钻出不位移");
        assert_eq!((r.from_opacity, r.to_opacity), (0.0, 1.0));
    }

    #[test]
    fn reposition_offsets_from_old_position() {        let (mut h, node) = setup_single();
        let origin = h.tree.rect(node).unwrap().origin;
        let old = Point::new(origin.x + 50.0, origin.y + 30.0);
        h.tree
            .play_transition(node, Transition::Reposition { from: old }, TransitionParams::REPOSITION);
        h.frame();
        let ops = h.tree.take_layer_ops();
        assert_eq!(ops.iter().find_map(offset_of), Some((50.0, 30.0)), "初值 = 旧位偏移");
        let spec = ops.iter().find_map(animate_spec).unwrap();
        assert_eq!((spec.to_x, spec.to_y), (0.0, 0.0), "终值 = 新位");
        assert_eq!(spec.duration_ms, 150);
    }

    // ── 内容就绪门控（fp5）──────────────────────────────────────────────────

    fn fixed_props(x: f32, y: f32, w: f32, h: f32) -> LayoutProps {
        LayoutProps {
            width: Some(w),
            height: Some(h),
            h_align: Align::Start,
            v_align: Align::Start,
            margin: Insets::new(x, y, 0.0, 0.0),
            ..LayoutProps::default()
        }
    }

    /// 空容器（自身与子树都不绘制）= 未就绪。
    fn empty_container(h: &mut TestHarness) -> WidgetId {
        h.tree
            .insert_with(h.root(), Stack::column(), fixed_props(20.0, 20.0, 120.0, 40.0))
    }

    /// 未就绪的转场不发图层动画；首个内容提交后从 t=0 起始位置起跑（首帧不跳变）。
    #[test]
    fn gated_transition_waits_for_content_then_starts_at_origin() {
        let mut h = TestHarness::new(400.0, 300.0);
        let container = empty_container(&mut h);
        h.frame();
        assert!(!h.tree.content_ready(container), "空容器不得就绪");

        h.tree.play_transition(
            container,
            Transition::Entrance { stagger: false },
            TransitionParams::ENTRANCE,
        );
        h.frame();
        assert!(
            h.tree
                .take_layer_ops()
                .iter()
                .all(|o| !matches!(o, LayerOp::Animate { .. })),
            "未就绪不得发图层动画（挂起排队，不丢弃）"
        );

        // 内容到达：插入会自绘的子项 → 子树首个内容提交。
        h.tree.insert_with(
            container,
            Border::new().background(ThemeColor::Background),
            fixed_props(0.0, 0.0, 120.0, 40.0),
        );
        h.frame();
        assert!(h.tree.content_ready(container), "子内容提交后容器子树就绪");
        let ops = h.tree.take_layer_ops();
        let spec = ops.iter().find_map(animate_spec).expect("就绪后应发动画");
        // 起点 = Entrance 起始位置：下移 40、透明；终值原位。
        assert_eq!(
            ops.iter().find_map(offset_of),
            Some((0.0, 40.0)),
            "首帧在起始位置"
        );
        assert_eq!(ops.iter().find_map(opacity_of), Some(0.0), "首帧透明");
        assert_eq!((spec.to_x, spec.to_y), (0.0, 0.0));
        assert_eq!(spec.to_opacity, 1.0);
    }

    /// 就绪迟迟不来（死图 / 空内容）→ 超时 1 s 后放行，界面不冻死。
    #[test]
    fn gated_transition_releases_after_timeout() {
        let mut h = TestHarness::new(400.0, 300.0);
        let container = empty_container(&mut h);
        h.frame();
        h.tree.play_transition(
            container,
            Transition::Entrance { stagger: false },
            TransitionParams::ENTRANCE,
        );
        // 60 Hz 下 59 帧 = 0.983 s < 1 s，不放行。
        for _ in 0..59 {
            h.frame();
        }
        assert!(
            h.tree
                .take_layer_ops()
                .iter()
                .all(|o| !matches!(o, LayerOp::Animate { .. })),
            "未满 1 s 不放行"
        );
        // 第 60 帧累计满 1 s → 解挂（并记 WARN）。
        h.frame();
        assert!(
            h.tree
                .take_layer_ops()
                .iter()
                .any(|o| matches!(o, LayerOp::Animate { .. })),
            "超时后放行动画"
        );
        assert!(!h.tree.needs_frame(), "解挂后无挂起，不再强制续帧");
    }

    /// `animate_layer` 直接请求同样受门控：目标未就绪则挂起，就绪后发出。
    #[test]
    fn animate_layer_is_gated_until_content() {
        let mut h = TestHarness::new(400.0, 300.0);
        let node = empty_container(&mut h);
        h.tree.set_layer(node, true);
        h.frame();
        h.tree.take_layer_ops();

        let spec = LayerAnimSpec {
            serial: 7,
            duration_ms: 100,
            delay_ms: 0,
            curve: CURVE_UWP_OPEN,
            to_x: 0.0,
            to_y: 0.0,
            to_opacity: 1.0,
        };
        h.tree.animate_layer(node, spec);
        assert!(h.tree.take_layer_ops().is_empty(), "未就绪不发动画");

        h.tree.insert_with(
            node,
            Border::new().background(ThemeColor::Background),
            fixed_props(0.0, 0.0, 120.0, 40.0),
        );
        h.frame();
        let ops = h.tree.take_layer_ops();
        assert!(
            ops.iter().any(|o| matches!(o, LayerOp::Animate { .. })),
            "就绪后发出挂起的动画：{ops:?}"
        );
    }

    /// 裁剪动画（协议 v2）：同样等内容就绪才发；与同一图层挂起的位移动画各占一格、都能放行。
    #[test]
    fn clip_and_offset_anims_gate_independently() {
        use crate::layer::{LayerClipSpec, LayerInsets};
        let mut h = TestHarness::new(400.0, 300.0);
        let node = empty_container(&mut h);
        h.tree.set_layer(node, true);
        h.frame();
        h.tree.take_layer_ops();

        let spec = LayerAnimSpec {
            serial: 7,
            duration_ms: 100,
            delay_ms: 0,
            curve: CURVE_UWP_OPEN,
            to_x: 0.0,
            to_y: 0.0,
            to_opacity: 1.0,
        };
        let clip = LayerClipSpec {
            serial: 8,
            duration_ms: 300,
            delay_ms: 0,
            curve: CURVE_UWP_OPEN,
            to: LayerInsets::default(),
        };
        h.tree.animate_layer(node, spec);
        h.tree.animate_layer_clip(node, clip);
        assert!(h.tree.take_layer_ops().is_empty(), "未就绪两路都不发");

        h.tree.insert_with(
            node,
            Border::new().background(ThemeColor::Background),
            fixed_props(0.0, 0.0, 120.0, 40.0),
        );
        h.frame();
        let ops = h.tree.take_layer_ops();
        assert!(ops.iter().any(|o| matches!(o, LayerOp::Animate { spec, .. } if spec.serial == 7)), "{ops:?}");
        assert!(ops.iter().any(|o| matches!(o, LayerOp::AnimateClip { spec, .. } if spec.serial == 8)), "{ops:?}");
    }

    /// set_layer_clip 立即发出，并作废挂起的裁剪动画（不再在就绪后反把裁剪推回去）。
    #[test]
    fn set_layer_clip_cancels_pending_clip_anim() {
        use crate::layer::{LayerClipSpec, LayerInsets};
        let mut h = TestHarness::new(400.0, 300.0);
        let node = empty_container(&mut h);
        h.tree.set_layer(node, true);
        h.frame();
        h.tree.take_layer_ops();
        let hidden = LayerInsets { top: 300.0, ..LayerInsets::default() };
        h.tree.animate_layer_clip(
            node,
            LayerClipSpec { serial: 3, duration_ms: 300, delay_ms: 0, curve: CURVE_UWP_OPEN, to: LayerInsets::default() },
        );
        h.tree.set_layer_clip(node, hidden);
        let ops = h.tree.take_layer_ops();
        assert!(matches!(ops[..], [LayerOp::Clip { insets, .. }] if insets == hidden), "{ops:?}");
        h.tree.insert_with(
            node,
            Border::new().background(ThemeColor::Background),
            fixed_props(0.0, 0.0, 120.0, 40.0),
        );
        h.frame();
        let ops = h.tree.take_layer_ops();
        assert!(!ops.iter().any(|o| matches!(o, LayerOp::AnimateClip { .. })), "{ops:?}");
    }

    /// 内容已就绪的节点立即起跑（其余调用方行为不变）。
    #[test]
    fn ready_node_transition_starts_immediately() {
        let (mut h, node) = setup_single();
        assert!(h.tree.content_ready(node), "已绘制节点应就绪");
        h.tree.play_transition(
            node,
            Transition::Entrance { stagger: false },
            TransitionParams::ENTRANCE,
        );
        h.frame();
        let ops = h.tree.take_layer_ops();
        assert!(
            ops.iter().any(|o| animate_spec(o).is_some()),
            "已就绪时同帧起跑：{ops:?}"
        );
    }

    /// 显式门（启动遮罩模式）：动画目标自身已就绪，但要等**另一节点**首帧内容才起跑。
    #[test]
    fn explicit_gate_waits_for_other_node_content() {
        let mut h = TestHarness::new(400.0, 300.0);
        // 遮罩：会自绘，自身就绪。
        let mask = h.tree.insert_with(
            h.root(),
            Border::new().background(ThemeColor::Background),
            fixed_props(0.0, 0.0, 400.0, 300.0),
        );
        // 应用内容：空容器，未就绪。
        let content = empty_container(&mut h);
        h.frame();
        assert!(h.tree.content_ready(mask), "遮罩自身已就绪");
        assert!(!h.tree.content_ready(content), "内容尚未就绪");

        h.tree.play_transition_gated_on(
            mask,
            content,
            Transition::Entrance { stagger: false },
            TransitionParams::ENTRANCE,
        );
        h.frame();
        assert!(
            h.tree
                .take_layer_ops()
                .iter()
                .all(|o| !matches!(o, LayerOp::Animate { .. })),
            "内容未就绪，遮罩收起不得起跑"
        );

        h.tree.insert_with(
            content,
            Border::new().background(ThemeColor::Background),
            fixed_props(0.0, 0.0, 120.0, 40.0),
        );
        h.frame();
        assert!(
            h.tree
                .take_layer_ops()
                .iter()
                .any(|o| matches!(o, LayerOp::Animate { .. })),
            "内容首帧后遮罩起跑"
        );
    }

    // ── 表面级视觉量（弹层整体动画用；内容不搬进图层）──────────────────────

    /// `Transition::visual` 与 `LayerAnimSpec` 的取值必须同源：同一转场、同一参数，
    /// 图层动画与表面动画的时长 / 曲线 / 起终值不得分叉（两处缓动不一致会「弹层抖动」）。
    #[test]
    fn visual_matches_layer_animation_values() {
        let (mut h, node) = setup_single();
        h.tree.play_transition(
            node,
            Transition::PopIn { edge: Edge::Top },
            TransitionParams::POP_IN,
        );
        h.frame();
        let ops = h.tree.take_layer_ops();
        let spec = ops.iter().find_map(animate_spec).expect("图层动画");
        let start = ops.iter().find_map(offset_of).expect("初值");
        let start_op = ops.iter().find_map(opacity_of).expect("初值");

        let v = Transition::PopIn { edge: Edge::Top }.visual(TransitionParams::POP_IN, Point::ORIGIN);
        assert_eq!((v.from_x, v.from_y), start, "起跑偏移同源");
        assert_eq!(v.from_opacity, start_op, "起跑不透明度同源");
        assert_eq!(
            (v.to_x, v.to_y, v.to_opacity),
            (spec.to_x, spec.to_y, spec.to_opacity),
            "终值同源"
        );
        assert_eq!((v.duration_ms, v.delay_ms), (spec.duration_ms, spec.delay_ms));
        assert_eq!(v.curve, spec.curve);
    }

    /// 四个方向的起跑偏移：由 `Edge` 的单位向量 × 位移幅度 24。
    #[test]
    fn visual_directions_match_edges() {
        let p = TransitionParams::POP_IN;
        let at = |e| Transition::PopIn { edge: e }.visual(p, Point::ORIGIN);
        assert_eq!((at(Edge::Top).from_x, at(Edge::Top).from_y), (0.0, -24.0));
        assert_eq!((at(Edge::Bottom).from_x, at(Edge::Bottom).from_y), (0.0, 24.0));
        assert_eq!((at(Edge::Left).from_x, at(Edge::Left).from_y), (-24.0, 0.0));
        assert_eq!((at(Edge::Right).from_x, at(Edge::Right).from_y), (24.0, 0.0));
        // 退场同理，方向相反（离场向锚点）。
        let out = Transition::PopOut { edge: Edge::Top }.visual(TransitionParams::POP_OUT, Point::ORIGIN);
        assert_eq!((out.to_x, out.to_y, out.to_opacity), (0.0, -24.0, 0.0));
    }

    /// `visual_at_ms` = 贝塞尔反解：0 ms 在起点、中点 = 曲线在 0.5 处的值、终点在终值。
    #[test]
    fn visual_at_ms_follows_curve_and_endpoints() {
        let v = Transition::PopIn { edge: Edge::Top }.visual(TransitionParams::POP_IN, Point::ORIGIN);
        assert_eq!(visual_at_ms(&v, 0.0).0, Point::new(0.0, -24.0), "0 ms 在起点");
        assert_eq!(
            visual_at_ms(&v, v.duration_ms as f64),
            (Point::ORIGIN, 1.0),
            "时长到点即终值"
        );
        assert_eq!(
            visual_at_ms(&v, 10_000.0),
            (Point::ORIGIN, 1.0),
            "超时不得越界"
        );
        let (mid, mid_op) = visual_at_ms(&v, v.duration_ms as f64 / 2.0);
        let k = bezier_y(CURVE_UWP_OPEN, 0.5);
        assert!((mid.y - (-24.0 + 24.0 * k)).abs() < 0.01, "中点 {mid:?}");
        assert!((mid_op - k).abs() < 0.01);
    }

    // ── Content 逐行排期（面板内容入场）──────────────────────────────────────

    /// 相邻行错位 20 ms；第 10 行之后的全部与第 10 行同拍（不无限拖延）。
    #[test]
    fn content_rows_stagger_by_20ms_and_cap_at_ten() {
        let delays: Vec<u32> = (0..14).map(content_row_delay).collect();
        assert_eq!(
            &delays[..10],
            &[0, 20, 40, 60, 80, 100, 120, 140, 160, 180],
            "前 10 行按 20 ms 递增"
        );
        assert!(
            delays[9..].iter().all(|d| *d == 180),
            "第 10 行之后同拍：{delays:?}"
        );
    }

    /// 末行在 300 + 9×20 = 480 ms 内到位（含第 10 行同拍的迟到行）。
    #[test]
    fn content_row_reaches_target_by_480ms() {
        let (off, op) = content_row_visual(0, 0.0);
        assert_eq!(off, Point::new(0.0, 16.0), "起点：下移 16（视觉上向上入场）");
        assert_eq!(op, 0.0, "起点透明");
        for i in [0usize, 9, 13] {
            if i >= 9 {
                let (before, before_op) = content_row_visual(i, 479.0);
                assert!(
                    before.y > 0.0 && before_op < 1.0,
                    "第 {i} 行 479 ms 尚未到位：{before:?} {before_op}"
                );
            } else {
                let (mid, mid_op) = content_row_visual(i, 299.0);
                assert!(mid.y > 0.0 && mid_op < 1.0, "第 {i} 行 299 ms 尚未到位");
            }
            assert_eq!(
                content_row_visual(i, CONTENT_TOTAL_MS),
                (Point::ORIGIN, 1.0),
                "第 {i} 行 480 ms 必须到位"
            );
            assert_eq!(
                content_row_visual(i, 10_000.0),
                (Point::ORIGIN, 1.0),
                "超时不得越界"
            );
        }
    }

    /// 中断接续：`continue_from` 只改起点，时长 / 曲线 / 终值不变。
    #[test]
    fn continue_from_keeps_target_and_curve() {
        let v = Transition::PopIn { edge: Edge::Top }
            .visual(TransitionParams::POP_IN, Point::ORIGIN)
            .continue_from(Point::new(0.0, -8.0), 0.4);
        assert_eq!((v.from_x, v.from_y, v.from_opacity), (0.0, -8.0, 0.4));
        assert_eq!((v.to_x, v.to_y, v.to_opacity), (0.0, 0.0, 1.0));
        assert_eq!(v.duration_ms, TransitionParams::POP_IN.duration_ms);
        assert_eq!(v.curve, TransitionParams::POP_IN.curve);
        assert_eq!(
            visual_at_ms(&v, 0.0),
            (Point::new(0.0, -8.0), 0.4),
            "接续后从当前呈现值起跑"
        );
    }
}
