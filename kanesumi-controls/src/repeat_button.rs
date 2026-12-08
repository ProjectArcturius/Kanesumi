// MetroRepeatButton —— 按住连发的按钮。参 CONTROL_SPEC §62。
//
// 行为一手源（UWP `RepeatButton` 类文档，learn.microsoft.com，2026-12-07 取）：
// 「raises Click events repeatedly from the time it is pressed until it is released」；
// `Delay` = 按下后等待多久开始重复，默认 **250 ms**；
// `Interval` = 每次重复之间的间隔，默认 **250 ms**。
// 同族笔刷取 `RepeatButton_themeresources_v1.xaml`：底 BaseLow、悬停 BaseHigh 10%、
// 按下 BaseMediumLow 40%，与 `MetroButton` 的标准按钮状态一致，故绘制直接复用
// `MetroButton`，不另写一套颜色。
//
// 时钟：按下时 `EventCtx::request_timer`，到期由 `Widget::update` 发下一次并重新登记；
// 不使用 `sleep`，等待期间不占帧（参 docs/ELEMENT_TREE.md §Ⅴ-bis）。
//
// 键盘说明：元素树目前没有 `KeyUp`（`Event` 只有带 `repeat` 的 `KeyDown`），因此键盘
// 不走 Delay / Interval 定时器，而是把 OS 的按键连发（`repeat=true`）逐次翻译成
// `RepeatClick`；松开后 OS 停止发重复键，连发自然停止。指针路径仍是完整的
// Delay / Interval。该差异记入 CONTROL_SPEC §62 与 dn-2 报告。

use kanesumi_canvas::Scene;
use kanesumi_canvas::text::TextEngine;
use kanesumi_core::typography::TextStyle;
use kanesumi_core::{MetroTheme, Point, Rect, Size};
use kanesumi_element::Align;

use crate::button::MetroButton;
use crate::state::{ControlState, control_state};

/// `Delay` 缺省值（UWP 文档：默认 250 ms）。
pub const DEFAULT_DELAY_MS: u32 = 250;
/// `Interval` 缺省值（UWP 文档：默认 250 ms）。
pub const DEFAULT_INTERVAL_MS: u32 = 250;

/// 元素树动作：一次重复点击（按下那一次也发）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RepeatClick;

/// MetroRepeatButton —— 按住连发的按钮。参 CONTROL_SPEC §62。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MetroRepeatButton {
    pub label: String,
    pub state: ControlState,
    /// 按下后到第一次重复的等待（毫秒）。
    pub delay_ms: u32,
    /// 重复之间的间隔（毫秒）。
    pub interval_ms: u32,
    /// 指针按住中；`false` 时定时器到期不发声。
    held: bool,
    /// 可选 Reveal 样式（R0 §9.2 `RepeatButtonRevealStyle`，默认关；四态同 Button）。
    pub reveal: bool,
}

impl Default for MetroRepeatButton {
    fn default() -> Self {
        Self {
            label: String::new(),
            state: ControlState::Normal,
            delay_ms: DEFAULT_DELAY_MS,
            interval_ms: DEFAULT_INTERVAL_MS,
            held: false,
            reveal: false,
        }
    }
}

impl MetroRepeatButton {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    pub fn with_delay(mut self, delay_ms: u32) -> Self {
        self.delay_ms = delay_ms;
        self
    }

    pub fn with_interval(mut self, interval_ms: u32) -> Self {
        self.interval_ms = interval_ms;
        self
    }

    /// 可选 Reveal 样式（R0 §9.2 `RepeatButtonRevealStyle`，默认关）。
    pub fn with_reveal(mut self, on: bool) -> Self {
        self.reveal = on;
        self
    }

    /// 固有尺寸与标准按钮同源（文本 + 16，单行高 32）。
    pub fn measure(&self, engine: &TextEngine, style: TextStyle) -> Size {
        self.as_button().measure(engine, style)
    }

    pub fn hit_test(&self, rect: Rect, pos: Point) -> bool {
        rect.contains(pos)
    }

    /// 渲染与标准按钮同源。
    pub fn render(&self, theme: &MetroTheme, engine: &TextEngine, rect: Rect, scene: &mut Scene) {
        self.as_button().render(theme, engine, rect, scene);
    }

    pub fn background(&self, theme: &MetroTheme) -> kanesumi_core::Color {
        self.as_button().background(theme)
    }

    pub fn foreground(&self, theme: &MetroTheme) -> kanesumi_core::Color {
        self.as_button().foreground(theme)
    }

    /// 是否处于指针按住状态（测试与宿主诊断用）。
    pub fn is_held(&self) -> bool {
        self.held
    }

    fn as_button(&self) -> MetroButton {
        let mut button = MetroButton::new(self.label.clone());
        button.state = self.state;
        button.reveal = self.reveal;
        button
    }

    fn delay_secs(&self) -> f64 {
        f64::from(self.delay_ms) / 1000.0
    }

    fn interval_secs(&self) -> f64 {
        f64::from(self.interval_ms) / 1000.0
    }

    fn begin(&mut self, ctx: &mut kanesumi_element::EventCtx) {
        if self.held || ctx.state().disabled {
            return;
        }
        self.held = true;
        // UWP：按下即算第一次 click；Delay 之后才开始重复。
        ctx.emit(RepeatClick);
        ctx.request_timer(self.delay_secs());
        ctx.invalidate_paint();
    }

    fn stop(&mut self, ctx: &mut kanesumi_element::EventCtx) {
        if self.held {
            self.held = false;
            ctx.invalidate_paint();
        }
    }
}

impl kanesumi_element::Widget for MetroRepeatButton {
    fn default_align(&self) -> (Align, Align) {
        (Align::Start, Align::Center)
    }

    fn measure(&mut self, ctx: &mut kanesumi_element::MeasureCtx, _available: Size) -> Size {
        MetroRepeatButton::measure(self, ctx.engine(), ctx.theme().typography.body)
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        let saved = self.state;
        self.state = control_state(ctx.state());
        let theme = *ctx.theme();
        self.render(&theme, ctx.engine(), ctx.rect(), scene);
        self.state = saved;
    }

    fn event(&mut self, ctx: &mut kanesumi_element::EventCtx, event: &kanesumi_element::Event) {
        use kanesumi_element::{Event, Key, PointerButton};
        match event {
            Event::PointerDown {
                button: PointerButton::Left,
                ..
            } => {
                self.begin(ctx);
                ctx.set_handled();
            }
            Event::PointerUp {
                button: PointerButton::Left,
                ..
            }
            | Event::PointerLeave
            | Event::FocusOut => {
                self.stop(ctx);
                ctx.set_handled();
            }
            // 按键连发由 OS 的 repeat 标记逐次翻译；没有 KeyUp 可用（见文件头说明）。
            Event::KeyDown {
                key: Key::Enter | Key::Char(' '),
                ..
            } => {
                if ctx.state().disabled {
                    return;
                }
                ctx.emit(RepeatClick);
                ctx.set_handled();
            }
            _ => {}
        }
    }

    /// 定时器到期：按住中则再发一次，并按 `Interval` 重新登记。
    fn update(&mut self, ctx: &mut kanesumi_element::UpdateCtx, _dt: f64) {
        if !self.held {
            return;
        }
        ctx.emit(RepeatClick);
        ctx.request_timer(self.interval_secs());
        ctx.invalidate_paint();
    }

    fn focusable(&self) -> bool {
        true
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        Some(kanesumi_element::AccessInfo::new(
            kanesumi_element::AccessRole::Button,
            self.label.clone(),
            None,
            None,
        ))
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Key, LayoutProps, Modifiers, PointerButton, Widget, WidgetId};

    fn harness(button: MetroRepeatButton) -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(360.0, 200.0);
        let id = h.tree.insert_with(
            h.root(),
            button,
            LayoutProps::default()
                .with_h_align(Align::Start)
                .with_v_align(Align::Start),
        );
        h.frame();
        (h, id)
    }

    #[test]
    fn press_clicks_immediately_then_repeats_after_delay() {
        let (mut h, id) = harness(MetroRepeatButton::new("加一"));
        let center = h.center(id);
        h.press_at(center, PointerButton::Left);
        assert_eq!(h.take::<RepeatClick>().len(), 1, "按下即第一次");
        assert!(h.tree.get::<MetroRepeatButton>(id).unwrap().is_held());

        h.idle(0.20);
        assert_eq!(h.take::<RepeatClick>().len(), 0, "Delay 250ms 内不重复");

        h.idle(0.06);
        assert_eq!(h.take::<RepeatClick>().len(), 1, "越过 Delay 后第一次重复");

        h.idle(0.25);
        assert_eq!(h.take::<RepeatClick>().len(), 1, "按 Interval 继续");

        h.release_at(center, PointerButton::Left);
        h.idle(0.60);
        assert_eq!(h.take::<RepeatClick>().len(), 0, "松开后停止");
        assert!(!h.tree.get::<MetroRepeatButton>(id).unwrap().is_held());
    }

    #[test]
    fn pointer_leave_stops_repeating() {
        let (mut h, id) = harness(MetroRepeatButton::new("滚动"));
        let center = h.center(id);
        h.press_at(center, PointerButton::Left);
        h.take::<RepeatClick>();
        h.move_to(kanesumi_core::Point::new(340.0, 180.0));
        h.idle(0.60);
        assert_eq!(h.take::<RepeatClick>().len(), 0, "移出后不再连发");
    }

    #[test]
    fn keyboard_repeats_follow_os_repeat_flag() {
        let (mut h, _id) = harness(MetroRepeatButton::new("键盘"));
        h.tab();
        h.tree.key_down(Key::Char(' '), Modifiers::NONE);
        assert_eq!(h.take::<RepeatClick>().len(), 1, "空格首次");
        h.tree.key_down_ex(Key::Char(' '), Modifiers::NONE, true);
        assert_eq!(h.take::<RepeatClick>().len(), 1, "OS 连发逐次翻译");
    }

    #[test]
    fn single_line_height_is_32() {
        let (h, _id) = harness(MetroRepeatButton::new("高度"));
        let button = MetroRepeatButton::new("高度");
        let size = button.measure(&h.engine, MetroTheme::ether_dark().typography.body);
        assert_eq!(size.height, 32.0);
    }

    #[test]
    fn accessibility_is_a_button() {
        let button = MetroRepeatButton::new("重复");
        let info = button.accessibility().expect("可访问节点");
        assert_eq!(info.role, kanesumi_element::AccessRole::Button);
        assert_eq!(info.name, "重复");
    }

    #[test]
    fn default_delay_and_interval_match_uwp() {
        let button = MetroRepeatButton::new("默认");
        assert_eq!(button.delay_ms, 250);
        assert_eq!(button.interval_ms, 250);
    }
}
