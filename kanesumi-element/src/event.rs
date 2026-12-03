// event.rs —— 元素级路由事件。参 ELEMENT_TREE §Ⅵ。
//
// 外壳事件（harness `InputEvent`）由 `TreeHost` 翻译成本枚举，再由树路由：
// 指针类按命中目标冒泡，键盘 / 文本类按焦点冒泡。控件只看到「与自己有关的」事件，
// 不再自己做命中测试。
//
// `Key` / `Modifiers` / `PointerButton` 在此定义（本 crate 不依赖 harness）；
// harness 侧以 `pub use` 重导出同一类型，避免两套键定义（E2 接线时收敛）。

use kanesumi_core::Point;
use kanesumi_core::interaction::WHEEL_STEP_PX;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PointerButton {
    Left,
    Right,
    Middle,
    /// 浏览器后退侧键（Linux BTN_SIDE / BTN_BACK）。
    Back,
    /// 浏览器前进侧键（Linux BTN_EXTRA / BTN_FORWARD）。
    Forward,
    /// 保留其它按钮身份，禁止把未识别按钮当成左键激活控件。
    Other(u32),
}

impl PointerButton {
    /// Wayland 使用 Linux evdev 按钮码；在无平台依赖层保留其完整身份。
    pub fn from_evdev(button: u32) -> Self {
        match button {
            0x110 => Self::Left,
            0x111 => Self::Right,
            0x112 => Self::Middle,
            0x113 | 0x116 => Self::Back,
            0x114 | 0x115 => Self::Forward,
            other => Self::Other(other),
        }
    }
}

/// 逻辑键。可打印字符 → `Char`；控制键 → 具名变体；未分类 → `Unknown`（原始 keysym）。
///
/// 具名变体是应用与控件的稳定语义面：应用不应再比 X11 keysym 原始码
/// （参 `Librarian` 的 F2 重命名 / F5 刷新 / Space 快速查看）。可打印空格仍走
/// `Char(' ')`（外壳需保留文本输入语义，TextBox 与所有「Space 激活」控件都按
/// `Char(' ')` 识别，参 `docs/ELEMENT_MIGRATION.md` §3）；`Space` 供合成事件或
/// 无 IME 组字时的语义化按键使用。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Key {
    Char(char),
    Enter,
    Backspace,
    Escape,
    Tab,
    /// 语义化空格。外壳对可打印空格仍投 `Char(' ')`，本变体供合成 / 特殊场景。
    Space,
    /// Insert（X11 `0xff63`）。
    Insert,
    Delete,
    Home,
    End,
    PageUp,
    PageDown,
    Left,
    Right,
    Up,
    Down,
    /// 功能键 F1..F12；更高级 F13+ 落 `Unknown`。
    F(u8),
    Unknown(u32),
}

/// 修饰键状态（事件发生瞬间）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub super_key: bool,
}

impl Modifiers {
    pub const NONE: Modifiers = Modifiers {
        ctrl: false,
        alt: false,
        shift: false,
        super_key: false,
    };

    /// 链式置 Ctrl（`#[non_exhaustive]` 后外部不能再写字面量）。
    pub const fn with_ctrl(mut self, on: bool) -> Self {
        self.ctrl = on;
        self
    }

    /// 链式置 Alt。
    pub const fn with_alt(mut self, on: bool) -> Self {
        self.alt = on;
        self
    }

    /// 链式置 Shift。
    pub const fn with_shift(mut self, on: bool) -> Self {
        self.shift = on;
        self
    }

    /// 链式置 Super（Meta）。
    pub const fn with_super(mut self, on: bool) -> Self {
        self.super_key = on;
        self
    }
}

/// 滚动来源。参 `INTERACTION_CANON.md` §Ⅴ（滚轮离散 / 触控板连续 / 高精度连续）。
///
/// 区分来源是「跟手 + 松手惯性」的前提：滚轮走离散平滑追踪，触控板走像素精确直跟，
/// 并在 `End` 后按估出的速度启动惯性（参 `docs/ELEMENT_TREE.md` 事件一节）。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum ScrollSource {
    /// 鼠标滚轮 / 高精度滚轮：`steps` 以「格」计（正 = 向下 / 向右）。
    /// 像素增量仍以 `dx`/`dy` 携带（Wheel 来源时 = `steps × WHEEL_STEP_PX`）。
    Wheel { steps: f32 },
    /// 触控板 / 触摸屏手指拖动：像素精确、连续、跟手。
    Finger,
    /// 其它连续源（合成器上报 `axis_source = continuous`）。
    Continuous,
}

/// 滚动阶段。`End` = 手指离开（Wayland `wl_pointer.axis_stop`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScrollPhase {
    /// 滚动进行中（位置增量）。
    Update,
    /// 手指离开 / 连续滚动结束 —— 宿主据此决定是否续惯性。
    End,
}

/// 元素树滚动输入（来源 + 阶段 + 像素增量）。`Tree::scroll_ex` 的入参。
///
/// 旧 `Tree::scroll(pos, dx, dy, modifiers)` 等价于
/// `Tree::scroll_ex(pos, ScrollInput::wheel(dx, dy, modifiers))`（`Wheel` / `Update`）。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct ScrollInput {
    /// 水平像素增量（正 = 向右）。
    pub dx: f32,
    /// 垂直像素增量（正 = 向下）。
    pub dy: f32,
    /// 来源。
    pub source: ScrollSource,
    /// 阶段。
    pub phase: ScrollPhase,
    /// 修饰键。
    pub modifiers: Modifiers,
}

impl ScrollInput {
    /// 完整构造。
    pub fn new(
        dx: f32,
        dy: f32,
        source: ScrollSource,
        phase: ScrollPhase,
        modifiers: Modifiers,
    ) -> Self {
        Self {
            dx,
            dy,
            source,
            phase,
            modifiers,
        }
    }

    /// 滚轮离散：由像素增量反推格数（主轴优先取 `dy`，横向取 `dx`）。
    pub fn wheel(dx: f32, dy: f32, modifiers: Modifiers) -> Self {
        let px = if dy != 0.0 { dy } else { dx };
        Self::new(
            dx,
            dy,
            ScrollSource::Wheel {
                steps: px / WHEEL_STEP_PX,
            },
            ScrollPhase::Update,
            modifiers,
        )
    }

    /// 触控板 / 连续源的 `End`（手指离开），无位置增量。
    pub fn end(source: ScrollSource, modifiers: Modifiers) -> Self {
        Self::new(0.0, 0.0, source, ScrollPhase::End, modifiers)
    }
}

/// 路由事件。坐标一律为表面本地逻辑坐标（控件用自身 `ctx.rect()` 换算局部坐标）。
///
/// 枚举级 `#[non_exhaustive]`：本枚举仍在长（tp-b2b 给 `Drop` 加过字段），
/// 下游不得无通配分支地穷举，否则新增变体即破坏编译（参 reports/tp-d4-final.md F5）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Event {
    /// 指针按下。按下即被框架捕获给命中目标，直到释放（参 §Ⅵ「按下即捕获」）。
    PointerDown {
        pos: Point,
        button: PointerButton,
        modifiers: Modifiers,
    },
    /// 双击（XAML `DoubleTapped`）：外壳判定同按钮、短间隔的第二次按下后，在该次
    /// `PointerDown` **之后**追加投递（单击语义不丢）。投给命中目标并冒泡。
    DoubleTapped { pos: Point, button: PointerButton },
    PointerUp {
        pos: Point,
        button: PointerButton,
        modifiers: Modifiers,
    },
    /// 指针移动（捕获期间投给捕获者，否则投给命中目标）。
    PointerMove { pos: Point },
    /// 指针进入 / 离开本元素（框架比对前后悬停链合成；不冒泡）。
    PointerEnter,
    PointerLeave,

    // ── 触摸（tp-b5；`id` = Wayland `wl_touch` 触点身份，多指各自独立）──────────
    /// 触点落下。目标 = 命中元素，并沿用指针路径的焦点路由。
    TouchDown { id: u32, pos: Point },
    /// 触点移动。投给按下时捕获的目标；不产生悬停。
    TouchMove { id: u32, pos: Point },
    /// 触点抬起（框架派生点按见 [`Event::TouchTap`]）。
    TouchUp { id: u32, pos: Point },
    /// 触点被合成器取消（手势接管 / 表面销毁）。框架清掉该指的全部状态。
    TouchCancel { id: u32 },
    /// 派生语义：点按 —— 按下与抬起在同一目标上、未超长按时长、未越过拖动阈值。
    /// 在 `TouchUp` 之后追加投递（与指针 `Click` 的相对次序一致）。
    TouchTap { id: u32, pos: Point },
    /// 派生语义：长按 —— 按住超过长按时长且未拖动。只投一次，不转右键菜单。
    TouchLongPress { id: u32, pos: Point },
    /// 派生语义：拖动开始 —— 位移超过触控拖动阈值（`DRAG_THRESHOLD_TOUCH_PX`）。
    /// 只投一次，后续位移继续以 `TouchMove` 投给同一目标。
    TouchDragStart { id: u32, pos: Point },
    /// 框架合成的点击：同一交互元素上 左键按下 → 在其范围内释放。
    Click,
    /// 右键请求上下文菜单。目标 = 按下瞬间的命中元素（`ContextTarget` 一等语义，ROADMAP M3-4）。
    ContextRequested { pos: Point },
    /// 滚动（逻辑像素，正 = 向下 / 向右）。首个处理者截停。
    ///
    /// `source` 区分滚轮 / 触控板 / 连续源，`phase` 区分进行中与结束（手指离开）。
    /// `dx`/`dy` 保留原语义（Wheel 来源时 = `steps × WHEEL_STEP_PX`）。
    Scroll {
        dx: f32,
        dy: f32,
        source: ScrollSource,
        phase: ScrollPhase,
        modifiers: Modifiers,
    },
    /// 键按下（焦点冒泡）。`repeat` = 按住连发产生的重复（按钮族忽略其激活）。
    KeyDown {
        key: Key,
        modifiers: Modifiers,
        repeat: bool,
    },
    /// IME 组合态（焦点）。空串 = 清除。
    Preedit { text: String, cursor_byte: Option<usize> },
    /// IME 提交 / 普通文本输入（焦点）。
    Commit { text: String },
    /// IME 周边删除（焦点）。
    DeleteSurrounding { before_bytes: u32, after_bytes: u32 },
    /// 本控件打开的弹层已关闭（被选中项关闭、点外部、Esc、失焦 —— 任何原因）。
    /// 投给弹层的锚点，不冒泡。控件据此复位「展开中」外观。
    PopupClosed { popup: crate::id::WidgetId },
    /// 获得 / 失去焦点（不冒泡）。`keyboard` = 由 Tab 等键盘操作获得（决定是否画焦点视觉）。
    FocusIn { keyboard: bool },
    FocusOut,

    // ── 拖放（tp-b2；均不冒泡，由框架命中到具体控件） ──────────────────────
    /// 按住后移动超过拖动阈值：控件往数据包里填 MIME 与动作；不填即取消。
    DragStarting { pos: Point },
    /// 外部拖动进入可接收区域。`actions` 为源允许的动作。
    DragEnter { pos: Point, mimes: Vec<String>, actions: crate::drag::DndActions },
    /// 拖动在区域内移动。
    DragOver { pos: Point, actions: crate::drag::DndActions },
    /// 拖动离开（未放下）。
    DragLeave,
    /// 在本控件上放下；控件可经 `EventCtx::request_drop` 选择要读的 MIME。
    /// `action` = 源 / 合成器最终选定的动作（Ask 协商后才有 Copy / Move，未协商时可能是
    /// `ASK` 或 `NONE`）；字段按任务书要求保持可扩展。
    #[non_exhaustive]
    Drop {
        pos: Point,
        mimes: Vec<String>,
        action: crate::drag::DndActions,
    },
    /// 宿主异步读回的拖入数据（送到收到 `Drop` 的同一控件）。
    DropData { mime: String, bytes: Vec<u8> },
}

impl Event {
    /// 该事件是否沿祖先链冒泡。
    pub fn bubbles(&self) -> bool {
        !matches!(
            self,
            Event::PointerEnter
                | Event::PointerLeave
                | Event::FocusIn { .. }
                | Event::FocusOut
                | Event::PopupClosed { .. }
                | Event::DragStarting { .. }
                | Event::DragEnter { .. }
                | Event::DragOver { .. }
                | Event::DragLeave
                | Event::Drop { .. }
                | Event::DropData { .. }
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 滚轮像素增量反推格数：48px = 1 格（正典 §Ⅴ「滚轮一格 48px」）。
    #[test]
    fn wheel_scroll_input_counts_steps() {
        let w = ScrollInput::wheel(0.0, 96.0, Modifiers::NONE);
        assert_eq!(w.source, ScrollSource::Wheel { steps: 2.0 });
        assert_eq!(w.phase, ScrollPhase::Update);
        assert_eq!(w.dy, 96.0);
        // 纵向为 0 时按横向 dx 反推。
        let h = ScrollInput::wheel(48.0, 0.0, Modifiers::NONE);
        assert_eq!(h.source, ScrollSource::Wheel { steps: 1.0 });
    }

    /// `End` 无位置增量，阶段为结束（Wayland `axis_stop` / 手指离开）。
    #[test]
    fn end_has_no_delta_and_end_phase() {
        let e = ScrollInput::end(ScrollSource::Finger, Modifiers::NONE);
        assert_eq!(e.phase, ScrollPhase::End);
        assert_eq!((e.dx, e.dy), (0.0, 0.0));
        assert_eq!(e.source, ScrollSource::Finger);
    }
}

#[cfg(test)]
mod pointer_button_tests {
    use super::PointerButton;

    #[test]
    fn evdev_buttons_preserve_navigation_and_unknown_identity() {
        for (code, expected) in [
            (0x110, PointerButton::Left),
            (0x111, PointerButton::Right),
            (0x112, PointerButton::Middle),
            (0x113, PointerButton::Back),
            (0x116, PointerButton::Back),
            (0x114, PointerButton::Forward),
            (0x115, PointerButton::Forward),
            (0x117, PointerButton::Other(0x117)),
            (0xffff, PointerButton::Other(0xffff)),
        ] {
            assert_eq!(PointerButton::from_evdev(code), expected);
        }
    }
}
