// interaction.rs —— 交互正典的数值单一来源（Ether `docs/INTERACTION_CANON.md`，2026-10-02）。
//
// 正典 §Ⅰ：交互数值集中为本模块的具名常量与 `InteractionSettings`；控件、harness、应用
// **只引用**，不得各写各的。用户可调项（双击时长 / 滚轮行数 / 提示延迟）由 harness 从
// `~/.config/ether/input.toml` 覆盖，见 [`InteractionSettings`]。
//
// 所有长度为逻辑像素（2× 屏由渲染层翻倍，参 `DECISIONS` §J）。

use crate::accent::ColorScheme;
use crate::color::Color;

// ── Ⅱ 指针 ──────────────────────────────────────────────────────────────────

/// 双击时长：两次按下间隔 ≤ 500 ms（正典 §Ⅱ，Windows `GetDoubleClickTime` 系统实测）。
pub const DOUBLE_CLICK_MS: u32 = 500;
/// 双击容差框 4 × 4 px 的半边长（±2 px；正典 §Ⅱ，`SM_CXDOUBLECLK`）。
pub const DOUBLE_CLICK_TOLERANCE_PX: f32 = 2.0;
/// 拖拽起始阈值：按下后移动超过 4 px 才进入拖拽（正典 §Ⅱ，`SM_CXDRAG`）。
pub const DRAG_THRESHOLD_PX: f32 = 4.0;
/// 触控拖拽阈值 10 px（正典 §Ⅱ，标注「待核」，登记于 `docs/CANON_VS_TEMPORARY.md`）。
pub const DRAG_THRESHOLD_TOUCH_PX: f32 = 10.0;

// ── Ⅲ 悬停与提示 ────────────────────────────────────────────────────────────

/// 悬停触发的**行为**延迟 400 ms，容差 4 × 4 px（正典 §Ⅲ，`SPI_GETMOUSEHOVERTIME`）。
/// 注意：悬停**视觉**立即显示（0 ms），此值只用于「指针静止满时长才触发」的行为。
pub const HOVER_TRIGGER_MS: u32 = 400;
/// 悬停容差框半边长（±2 px；正典 §Ⅲ）。
pub const HOVER_TOLERANCE_PX: f32 = 2.0;
/// 工具提示初始延迟 500 ms（正典 §Ⅲ）。
pub const TOOLTIP_DELAY_MS: u64 = 500;
/// 工具提示再现延迟 100 ms（已有提示时移到相邻目标；正典 §Ⅲ）。
pub const TOOLTIP_RESHOW_MS: u64 = 100;
/// 工具提示消失 5 s（正典 §Ⅲ，`SPI_GETMESSAGEDURATION`）。
pub const TOOLTIP_HIDE_MS: u64 = 5000;
/// 子菜单悬停展开延迟 400 ms（正典 §Ⅲ，`SPI_GETMENUSHOWDELAY`）。
pub const SUBMENU_DELAY_MS: u64 = 400;
/// 子菜单关闭宽限 400 ms（指针朝子菜单方向移动时不关闭；正典 §Ⅲ）。
pub const SUBMENU_GRACE_MS: u64 = 400;

// ── Ⅳ 键盘与焦点 ────────────────────────────────────────────────────────────

/// 按键重复延迟 500 ms、速率约 30 次/秒（正典 §Ⅳ，系统实测）。
pub const KEY_REPEAT_DELAY_MS: u32 = 500;
/// 按键重复速率（次/秒；正典 §Ⅳ）。
pub const KEY_REPEAT_RATE_HZ: u32 = 30;
/// 文本光标闪烁周期 530 ms（正典 §Ⅳ，系统实测）。
pub const CARET_BLINK_PERIOD_MS: u32 = 530;
/// 文本光标宽度 1 px（正典 §Ⅳ；2× 下为 2 物理像素）。
pub const CARET_WIDTH_PX: f32 = 1.0;
/// 焦点框外圈 2 px（正典 §Ⅳ，`SPI_GETFOCUSBORDERWIDTH`；框架统一绘制）。
pub const FOCUS_OUTER_PX: f32 = 2.0;
/// 焦点框内圈 1 px 对比色（正典 §Ⅳ，UWP 双层焦点视觉；取值登记为临时项 T23）。
pub const FOCUS_INNER_PX: f32 = 1.0;

// ── Ⅴ 滚动 ──────────────────────────────────────────────────────────────────

/// 滚轮一格 = 3 行（正典 §Ⅴ，`SPI_GETWHEELSCROLLLINES` = 3）。
pub const WHEEL_LINES: u32 = 3;
/// 逻辑行高（正典 §Ⅴ：48 px / 3 行）。
pub const WHEEL_LINE_HEIGHT_PX: f32 = 16.0;
/// 滚轮一格像素步长 = 3 行 × 16 = 48 px（正典 §Ⅴ）。
pub const WHEEL_STEP_PX: f32 = 48.0;
/// 横向滚轮 / Shift+滚轮一格 = 3 字符宽 = 48 px（正典 §Ⅴ，`SPI_GETWHEELSCROLLCHARS`）。
pub const WHEEL_STEP_X_PX: f32 = 48.0;

/// 滚轮一格平滑过渡时长 150 ms（正典 §Ⅴ「每格约 150 ms 缓出、可中断、可累加」）。
///
/// 出处比照：`w-comp-ref` §⑤ 推荐「精确位移 + 长尾缓出」（指数衰减 τ ≈ 0.132 s，
/// 5τ ≈ 0.66 s），与正典 150 ms 同量级；此处取时长驱动的 UWP 缓出实现。
pub const WHEEL_SMOOTH_MS: u32 = 150;

/// 触摸板松手惯性衰减率 0.95（每秒保留的速度比例）。
///
/// 出处：`w-comp-ref` §⑤ 引 WinUI `ScrollPresenter.cpp:31`
/// `c_scrollPresenterDefaultInertiaDecayRate = 0.95f`；时间常数
/// `τ = −1/ln(1−d)`（`w-comp-ref` §① 实测五档一致）。
pub const INERTIA_DECAY_RATE: f32 = 0.95;

/// 惯性衰减时间常数 τ（秒）= `−1/ln(1 − 0.95)` ≈ 0.3338（`w-comp-ref` §① 拟合）。
///
/// 数值写死为常量，避免在 `const` 上下文调用浮点 `ln`；与 [`INERTIA_DECAY_RATE`] 同源。
pub const INERTIA_TAU_S: f32 = 0.3338;

/// 惯性停止速度阈值 30 px/s。出处：`w-comp-ref` §① 实测 `v_stop ≈ 30.0`（五档一致）；
/// WinUI `ScrollPresenter.cpp:6503` `s_minimumVelocity = 30.0f`。
pub const INERTIA_STOP_VELOCITY: f32 = 30.0;

/// 触发惯性的最小「松手」速度 50 px/s。正典 §Ⅴ 任务书取 50；低于此速度视为有意停住，
/// 不启动惯性（`w-comp-ref` §⑤ 只给停止阈值 30，此为起甩门限，标估值）。
///
/// 临时值 T27：用访问器而不是 `pub const` 对外（F15），定稿改值不影响下游。
pub(crate) const INERTIA_MIN_START_VELOCITY: f32 = 50.0;

/// 触发惯性的最小「松手」速度（px/s）。见 [`INERTIA_MIN_START_VELOCITY`]。
pub const fn inertia_min_start_velocity() -> f32 {
    INERTIA_MIN_START_VELOCITY
}

/// 触摸板速度估计窗口 100 ms（正典 §Ⅴ「最近 ~100 ms 的 delta / 时间估速度」）。
pub const FINGER_VELOCITY_WINDOW_MS: u32 = 100;

/// 越界上限 M = 135.59 px（Lumia `tracks.csv` 的 drag/inertia 最大越界量，下界方向；
/// 上界方向为 118.32）。手指越界位移按 `M·(1 − e^{−x/M})` 饱和。
/// 出处：`docs/research/w_scroll_tracker/README.md` §二（A3），取代设计初值 120。
pub const SCROLL_OVERSCROLL_MAX_PX: f64 = 135.59;

/// 越界减速时间常数 τ_over = 44.9 ms（Lumia 越界段速度对数回归中位；参
/// `docs/research/w_scroll_tracker/README.md` §二 A2a）。
pub const SCROLL_OVERSCROLL_TAU_S: f64 = 0.0449;

/// 回程（越界后单调回贴边界）时长 T = 280.4 ms（Lumia 回程段三次贝塞尔拟合，总 RMSE 最小；
/// 参 `docs/research/w_scroll_tracker/README.md` §二 A2b）。
pub const SCROLL_RETURN_DURATION_S: f64 = 0.2804;

/// 回程三次贝塞尔控制点 `(x1, y1, x2, y2)`（Lumia 回程拟合；同上 §二 A2b）。
pub const SCROLL_RETURN_BEZIER: [f64; 4] = [0.1913, 0.5439, 0.5005, 1.0];

/// `scroll_by` 每像素所需速度 7.600855902349023（≈ `−ln(1 − 0.9995)`，使惯性总位移恰为目标）。
/// 出处：WinUI `ScrollView.cpp:2399` `s_velocityNeededPerPixel`（`w_comp_ref` §②）。
pub const SCROLL_BY_VELOCITY_PER_PX: f64 = 7.600855902349023;

/// `scroll_by` 惯性衰减率 0.9995（键盘专用，非默认 0.95）。出处：WinUI `ScrollView.cpp:2393`。
pub const SCROLL_BY_DECAY_RATE: f64 = 0.9995;

/// `scroll_by` 基准速度 30 px/s。出处：WinUI `ScrollView.cpp:2404` `baselineVelocity = minVelocity * scrollDir`。
pub const SCROLL_BY_BASELINE_VELOCITY: f64 = 30.0;

// ── Ⅵ 内容就绪与动画门控 ────────────────────────────────────────────────────

/// 内容就绪门控超时 1 s。参 `docs/ELEMENT_TREE.md`「内容就绪与动画门控」。
///
/// 动画在目标子树首个内容提交前挂起（等待图片 / 文本异步填充）；就绪迟迟不来
/// （解码失败 / 死图 / 空内容）时，超过本时长即解挂放行并记 WARN —— 失败不能把界面冻死。
/// **来源为估值**（无一手源）：比最慢的常见解码（几十至几百 ms）宽裕一个量级，
/// 又不至于让用户感到卡顿。后续可按 pf1 起跑延迟实测校准。
pub const CONTENT_READY_TIMEOUT_SECS: f64 = 1.0;

/// 焦点框内圈对比色：深色主题用黑、浅色主题用白（正典 §Ⅳ 双层焦点视觉）。
///
/// ⚠ 正典未给一手源，取值登记为临时项 T23（`docs/CANON_VS_TEMPORARY.md`）。备选方案是
/// 取 `on_accent` 的反色；先随主题翻转，等真机核对再定。
pub fn focus_inner_color(scheme: ColorScheme) -> Color {
    match scheme {
        ColorScheme::Dark => Color::BLACK,
        ColorScheme::Light => Color::WHITE,
    }
}

// ── Ⅶ 手势 ──────────────────────────────────────────────────────────────────
//
// 三指上滑拉起 Launcher 的进度源参数（`docs/GESTURE_PLAN.md` §Ⅳ，裁定 §129）。
// 时间一律单调秒；`snap_tracker` 用 f64，故此处手势常量亦为 f64。

/// 手势距离归一 D = 300（libinput 手势增量单位；GNOME `TOUCHPAD_BASE_HEIGHT = 300`，待真机校准）。
pub const GESTURE_DISTANCE: f64 = 300.0;
/// 松手速度估计窗口 150 ms（GNOME `EVENT_HISTORY_THRESHOLD_MS = 150`）。
pub const GESTURE_VELOCITY_WINDOW_MS: u32 = 150;
/// 触发投影的最小速度 2.0 /s（GNOME `VELOCITY_THRESHOLD_TOUCHPAD = 0.6 px/ms ÷ D`）。
pub const GESTURE_MIN_VELOCITY: f64 = 2.0;
/// 开方向临界阻尼角频率 18.97 /s（GESTURE_PLAN §Ⅳ 推导：静止 0→0.99 ≈ 350 ms，与现行开曲线同时长）。
pub const SNAP_OMEGA_OPEN: f64 = 18.97;
/// 关方向临界阻尼角频率 33.2 /s（GESTURE_PLAN §Ⅳ 推导：≈ 200 ms）。
pub const SNAP_OMEGA_CLOSE: f64 = 33.2;
/// 落定位置阈值 0.005（GNOME `EPSILON = 0.005`）。
pub const SNAP_EPSILON: f64 = 0.005;

/// 交互数值的用户可调覆盖（正典 §Ⅰ.2）。`Default` = 正典值。
///
/// 由 harness 读取 `~/.config/ether/input.toml` 覆盖；控件层消费默认值。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct InteractionSettings {
    /// 双击时长（ms）。
    pub double_click_ms: u32,
    /// 滚轮一格行数。
    pub wheel_lines: u32,
    /// 工具提示初始延迟（ms）。
    pub tooltip_delay_ms: u64,
}

impl Default for InteractionSettings {
    fn default() -> Self {
        Self {
            double_click_ms: DOUBLE_CLICK_MS,
            wheel_lines: WHEEL_LINES,
            tooltip_delay_ms: TOOLTIP_DELAY_MS,
        }
    }
}

impl InteractionSettings {
    /// 覆盖双击时长（`#[non_exhaustive]` 后外部不能再写字面量）。
    pub fn with_double_click_ms(mut self, ms: u32) -> Self {
        self.double_click_ms = ms;
        self
    }

    /// 覆盖滚轮一格行数。
    pub fn with_wheel_lines(mut self, lines: u32) -> Self {
        self.wheel_lines = lines;
        self
    }

    /// 覆盖工具提示延迟。
    pub fn with_tooltip_delay_ms(mut self, ms: u64) -> Self {
        self.tooltip_delay_ms = ms;
        self
    }

    /// 滚轮一格像素步长 = 行数 × 行高（正典 §Ⅴ；默认 3 × 16 = 48）。
    pub fn wheel_step_px(&self) -> f32 {
        self.wheel_lines as f32 * WHEEL_LINE_HEIGHT_PX
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_canon() {
        let s = InteractionSettings::default();
        assert_eq!(s.double_click_ms, 500);
        assert_eq!(s.wheel_lines, 3);
        assert_eq!(s.tooltip_delay_ms, 500);
        assert_eq!(s.wheel_step_px(), 48.0);
    }

    /// 常量与正典逐项一致：防止有人只改其中一处。
    #[test]
    fn canon_values_are_pinned() {
        assert_eq!(DOUBLE_CLICK_MS, 500);
        assert_eq!(DOUBLE_CLICK_TOLERANCE_PX, 2.0, "4×4 框 = ±2");
        assert_eq!(DRAG_THRESHOLD_PX, 4.0);
        assert_eq!(HOVER_TRIGGER_MS, 400);
        assert_eq!(HOVER_TOLERANCE_PX, 2.0);
        assert_eq!(TOOLTIP_DELAY_MS, 500);
        assert_eq!(TOOLTIP_RESHOW_MS, 100);
        assert_eq!(TOOLTIP_HIDE_MS, 5000);
        assert_eq!(SUBMENU_DELAY_MS, 400);
        assert_eq!(CARET_BLINK_PERIOD_MS, 530);
        assert_eq!(CARET_WIDTH_PX, 1.0);
        assert_eq!(FOCUS_OUTER_PX, 2.0);
        assert_eq!(FOCUS_INNER_PX, 1.0);
        assert_eq!(WHEEL_STEP_PX, WHEEL_LINES as f32 * WHEEL_LINE_HEIGHT_PX);
        assert_eq!(WHEEL_SMOOTH_MS, 150);
        assert_eq!(INERTIA_DECAY_RATE, 0.95);
        assert_eq!(INERTIA_STOP_VELOCITY, 30.0);
        assert_eq!(inertia_min_start_velocity(), 50.0);
        assert_eq!(FINGER_VELOCITY_WINDOW_MS, 100);
        // 滚动跟踪器 A 节拟合值 + WinUI 键盘黄金常数（`w_scroll_tracker/README.md` §二、§三）。
        assert_eq!(SCROLL_OVERSCROLL_MAX_PX, 135.59);
        assert_eq!(SCROLL_OVERSCROLL_TAU_S, 0.0449);
        assert_eq!(SCROLL_RETURN_DURATION_S, 0.2804);
        assert_eq!(SCROLL_RETURN_BEZIER, [0.1913, 0.5439, 0.5005, 1.0]);
        assert_eq!(SCROLL_BY_VELOCITY_PER_PX, 7.600855902349023);
        assert_eq!(SCROLL_BY_DECAY_RATE, 0.9995);
        assert_eq!(SCROLL_BY_BASELINE_VELOCITY, 30.0);
    }

    /// τ 与衰减率同源：`τ = −1/ln(1−d)`（`w-comp-ref` §① 律式，误差 < 1%）。
    #[test]
    fn inertia_tau_matches_decay_rate() {
        let tau = -1.0_f32 / (1.0 - INERTIA_DECAY_RATE).ln();
        assert!(
            (tau - INERTIA_TAU_S).abs() < 0.001,
            "τ 律式 {tau} vs 常量 {}",
            INERTIA_TAU_S
        );
    }

    #[test]
    fn wheel_step_follows_lines_override() {
        let s = InteractionSettings {
            wheel_lines: 5,
            ..Default::default()
        };
        assert_eq!(s.wheel_step_px(), 80.0);
    }

    #[test]
    fn focus_inner_color_flips_with_scheme() {
        assert_eq!(focus_inner_color(ColorScheme::Dark), Color::BLACK);
        assert_eq!(focus_inner_color(ColorScheme::Light), Color::WHITE);
    }
}
