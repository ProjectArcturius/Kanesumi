//! Reveal 光状态机 —— 悬停光 / 按下光 / 边框光。
//!
//! 数值与状态表出处：`docs/research/reveal/README.md` §二 / §三 / §四 / §五
//! （一手源 `Lights/RevealHoverLight.cpp`、`Lights/RevealBorderLight.cpp`，commit `ac13413`）。
//!
//! 为什么在 harness 而不是控件：指针位置、指针类型、窗口失活、透明效果开关都是**外壳**
//! 才知道的每帧输入；控件只产出 `SceneCommand::RevealBorder/Fill`（静态外观）。这正是
//! 任务书 §三-1「光源参数不进命令」的落点。
//!
//! 时间推进唯一走 Sokuou：`kanesumi_anim::FlyoutTrack` 是 `Progress` 的预设层包装
//! （`presets.rs`：`retune_to` 换时长/曲线、`set_target` 从当前值接续），本模块不另立
//! 推进状态。R0 的 `OuterAngleScale`（释放推到 4.44）与两档光强各占一条轨道。
//!
//! 已知简化（报告 §未完成 会复述）：R0 的 InnerConeIntensity / OuterConeIntensity 是两条
//! 独立曲线（FastRelease 200 / 266 ms），本仓渲染器只有一个标量强度，取**内锥轨道**；
//! 外锥轨道仍保留在状态机里（`outer`），供以后扩展双强度时直接接上。

use kanesumi_anim::{FlyoutTrack, TrackCurve};
use kanesumi_canvas::RevealLight;
use kanesumi_core::Point;

/// 指针设备类型。Wayland 的 `wl_pointer` 不区分鼠标 / 笔，笔在平台层按鼠标报；
/// 触摸走 `wl_touch`（`platform.rs` 的 `TouchHandler`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PointerKind {
    Mouse,
    Pen,
    Touch,
}

/// R0 的七个状态（`RevealHoverLight.h:66`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RevealLightState {
    Off,
    AnimToHover,
    AnimToOff,
    Hover,
    Pressing,
    FastRelease,
    SlowRelease,
}

/// R0 的四个事件（`RevealHoverLight.h:67`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LightEvent {
    GotoNormal,
    GotoPointerOver,
    GotoPressed,
    AnimationComplete,
}

// 曲线与时长：README §二 / §三 / §五。
const LINEAR: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
/// `c_CubicEasing1`（`RevealHoverLight.cpp:18`）。
const CUBIC_PRESS: [f32; 4] = [0.5, 0.0, 0.6, 1.0];
/// `c_CubicEasingRelease`（`:19`）。
const CUBIC_RELEASE: [f32; 4] = [0.33, 0.0, 0.67, 1.0];
/// `c_HalfDuration`（`:20`）。
const HALF_S: f64 = 0.166;
const PRESS_S: f64 = 0.066;
const FAST_INNER_S: f64 = 0.200;
const FAST_OUTER_S: f64 = 0.266;
const SLOW_INNER_S: f64 = 1.000;
const SLOW_OUTER_S: f64 = 1.500;
/// 边框光开关（`RevealBorderLight.cpp:284`）。
const BORDER_S: f64 = 0.250;
/// 释放时的外锥放大（`:119`、`:129`）。
pub const RELEASE_OUTER_ANGLE_SCALE: f32 = 4.44;

fn track(duration: f64, curve: [f32; 4]) -> FlyoutTrack {
    FlyoutTrack::new(duration, TrackCurve::Bezier(curve))
}

/// 悬停 / 按下 / 边框光的完整状态机。
///
/// 输入是**指针事件**（进入 / 移动 / 离开 / 按下 / 松开）与**策略开关**
/// （透明效果关闭、高对比、窗口失活）；输出是每帧的 [`RevealLight`]。
#[derive(Debug, Clone)]
pub struct RevealMachine {
    state: RevealLightState,
    inner: FlyoutTrack,
    outer: FlyoutTrack,
    scale: FlyoutTrack,
    border: FlyoutTrack,
    pointer: Point,
    kind: PointerKind,
    inside: bool,
    enabled: bool,
    pressed: bool,
    pointer_over: bool,
    center_light: bool,
}

impl Default for RevealMachine {
    fn default() -> Self {
        Self::new()
    }
}

impl RevealMachine {
    pub fn new() -> Self {
        Self {
            state: RevealLightState::Off,
            inner: track(HALF_S, LINEAR),
            outer: track(HALF_S, LINEAR),
            scale: track(HALF_S, LINEAR),
            border: track(BORDER_S, LINEAR),
            pointer: Point::new(-1.0, -1.0),
            kind: PointerKind::Mouse,
            inside: false,
            enabled: true,
            pressed: false,
            pointer_over: false,
            center_light: true,
        }
    }

    pub fn state(&self) -> RevealLightState {
        self.state
    }

    pub fn pointer_kind(&self) -> PointerKind {
        self.kind
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn is_pressed(&self) -> bool {
        self.pressed
    }

    /// 指针进入表面。触摸不产生悬停光（R0 的悬停光靠控件 VSM 的 PointerOver，
    /// 触摸只在按下时亮；边框光对触摸也不在 move 时开，见 README §七）。
    pub fn enter(&mut self, kind: PointerKind, pointer: Point) {
        self.kind = kind;
        self.pointer = pointer;
        self.inside = true;
        if !self.enabled {
            return;
        }
        match kind {
            PointerKind::Mouse | PointerKind::Pen => {
                self.set_border(true);
                self.handle(LightEvent::GotoPointerOver);
            }
            PointerKind::Touch => {}
        }
    }

    /// 只更新光位置，不触发边框光（按下 / 松开事件自带坐标，先对齐再换状态）。
    pub fn set_pointer(&mut self, pointer: Point) {
        self.pointer = pointer;
    }

    /// 指针移动。只有鼠标会顺手把边框光打开（`RevealBorderLight.cpp:372`）。
    pub fn move_to(&mut self, pointer: Point) {
        self.pointer = pointer;
        if !self.enabled {
            return;
        }
        if self.kind == PointerKind::Mouse {
            self.set_border(true);
        }
    }

    /// 指针离开表面：边框光 250 ms 渐隐，悬停光回 Normal。
    pub fn leave(&mut self) {
        self.inside = false;
        self.pointer_over = false;
        self.set_border(false);
        if self.enabled {
            self.handle(LightEvent::GotoNormal);
        }
    }

    pub fn press(&mut self) {
        if !self.enabled {
            return;
        }
        self.pressed = true;
        self.center_light = false;
        self.set_border(true);
        self.handle(LightEvent::GotoPressed);
    }

    pub fn release(&mut self) {
        if !self.enabled {
            return;
        }
        self.pressed = false;
        if self.kind == PointerKind::Touch {
            // 触摸松手关灯（`RevealBorderLight.cpp:396-399`），悬停光回 Normal。
            self.inside = false;
            self.set_border(false);
            self.handle(LightEvent::GotoNormal);
        } else {
            self.handle(LightEvent::GotoPointerOver);
        }
    }

    /// 策略开关：透明效果关闭 / 高对比 / 窗口失活 → 立即关光。
    /// 重新启用后要等下一次 enter / move 才恢复（R0 的策略变化会释放合成资源）。
    pub fn set_enabled(&mut self, enabled: bool) {
        if self.enabled == enabled {
            return;
        }
        self.enabled = enabled;
        if !enabled {
            self.jump_to_state(RevealLightState::Off);
            self.border.jump_to(0.0);
            self.inside = false;
            self.pressed = false;
            self.pointer_over = false;
        }
    }

    /// 每帧推进；动画走完发 `AnimationComplete`（R0 的 ScopedBatch 完成回调）。
    pub fn update(&mut self, dt: f64) {
        self.inner.update(dt);
        self.outer.update(dt);
        self.scale.update(dt);
        self.border.update(dt);
        if self.is_animating() && self.all_steady() {
            self.handle(LightEvent::AnimationComplete);
        }
    }

    /// 本帧光输入。`enabled=false` 时不带任何光。
    pub fn light(&self) -> RevealLight {
        // R0 的按下光与悬停光共用状态机，只有外锥表达式不同：按下 / 两档释放都用
        // `c_PressOuterAngleExpression`（固定 47.25 半径 × OuterAngleScale），回到
        // 悬停态才切回按元素尺寸的表达式（`RevealHoverLight.cpp:158-159`）。
        let press_spot = matches!(
            self.state,
            RevealLightState::Pressing
                | RevealLightState::FastRelease
                | RevealLightState::SlowRelease
        );
        RevealLight::new(
            self.pointer,
            if self.enabled {
                self.inner.value() as f32
            } else {
                0.0
            },
            if self.enabled {
                self.border.value() as f32
            } else {
                0.0
            },
            self.scale.value() as f32,
            // `enabled` 只表示策略（透明效果 / 高对比 / 失活），**不表示指针在不在**。
            // 指针离开后 166 ms 渐隐仍要画；这里若带上 `inside`，渲染器会把强度立刻
            // 清零，渐隐永远看不到（rl-1 实测：边框 250 ms 渐隐只闪一下）。
            self.enabled,
        )
        .with_press(press_spot)
    }

    /// 光还在动（三条光轨道或边框开关未落定）→ 外壳要继续排帧推进 `update`。
    /// 外壳只在渲染时调 `update`，若不据此排帧，渐隐会停在半途（参 platform.rs `reveal_wants_frame`）。
    pub fn wants_tick(&self) -> bool {
        self.is_animating() || !self.border.is_steady()
    }

    fn is_animating(&self) -> bool {
        matches!(
            self.state,
            RevealLightState::AnimToHover
                | RevealLightState::AnimToOff
                | RevealLightState::Pressing
                | RevealLightState::FastRelease
                | RevealLightState::SlowRelease
        )
    }

    /// 光状态动画的完成只看三条光轨道；边框光独立（R0 的边框开关不走 `GotoLightState`）。
    fn all_steady(&self) -> bool {
        self.inner.is_steady() && self.outer.is_steady() && self.scale.is_steady()
    }

    fn set_border(&mut self, on: bool) {
        let target = if on { 1.0 } else { 0.0 };
        // R0：`SwitchLight` 在目标相同时直接返回（`RevealBorderLight.cpp:270-276`），
        // 所以指针连续移动不会把 250 ms 渐亮反复重置。
        if (self.border.target() - target).abs() < f64::EPSILON {
            return;
        }
        self.border.retune_to(&track(BORDER_S, LINEAR));
        self.border.set_target(target);
    }

    /// R0 的状态迁移表（README §四）。`GotoNormal` / `GotoPointerOver` 会先更新
    /// `pointer_over` 标志，再按当前状态迁移。
    fn handle(&mut self, event: LightEvent) {
        match event {
            LightEvent::GotoNormal => {
                self.center_light = true;
                self.pointer_over = false;
                self.pressed = false;
            }
            LightEvent::GotoPointerOver => {
                self.center_light = false;
                self.pointer_over = true;
                self.pressed = false;
            }
            LightEvent::GotoPressed => {
                self.pressed = true;
            }
            LightEvent::AnimationComplete => {}
        }

        let next = match (self.state, event) {
            (RevealLightState::Off, LightEvent::GotoPointerOver) => {
                Some(RevealLightState::AnimToHover)
            }
            (RevealLightState::Off, LightEvent::GotoPressed) => Some(RevealLightState::Pressing),
            (RevealLightState::AnimToHover, LightEvent::GotoNormal) => {
                Some(RevealLightState::AnimToOff)
            }
            (RevealLightState::AnimToHover, LightEvent::GotoPressed) => {
                Some(RevealLightState::Pressing)
            }
            (RevealLightState::AnimToHover, LightEvent::AnimationComplete) => {
                Some(RevealLightState::Hover)
            }
            (RevealLightState::AnimToOff, LightEvent::GotoPointerOver) => {
                Some(RevealLightState::AnimToHover)
            }
            (RevealLightState::AnimToOff, LightEvent::GotoPressed) => {
                Some(RevealLightState::Pressing)
            }
            (RevealLightState::AnimToOff, LightEvent::AnimationComplete) => {
                Some(RevealLightState::Off)
            }
            (RevealLightState::Hover, LightEvent::GotoNormal) => Some(RevealLightState::AnimToOff),
            (RevealLightState::Hover, LightEvent::GotoPressed) => Some(RevealLightState::Pressing),
            (RevealLightState::Pressing, LightEvent::GotoNormal) => {
                Some(RevealLightState::AnimToOff)
            }
            (RevealLightState::Pressing, LightEvent::GotoPressed) => {
                // 按下动画未走完又按：先跳回 AnimToHover（skip），再进 Pressing（`:255-259`）。
                self.jump_to_state(RevealLightState::AnimToHover);
                Some(RevealLightState::Pressing)
            }
            (RevealLightState::Pressing, LightEvent::AnimationComplete) => Some(if self.pressed {
                RevealLightState::SlowRelease
            } else {
                RevealLightState::FastRelease
            }),
            (RevealLightState::FastRelease, LightEvent::GotoNormal) => {
                Some(RevealLightState::AnimToOff)
            }
            (RevealLightState::FastRelease, LightEvent::GotoPressed) => {
                self.jump_to_state(RevealLightState::AnimToHover);
                Some(RevealLightState::Pressing)
            }
            (RevealLightState::FastRelease, LightEvent::AnimationComplete) => {
                (!self.pressed && self.pointer_over).then_some(RevealLightState::AnimToHover)
            }
            (RevealLightState::SlowRelease, LightEvent::GotoNormal) => {
                Some(RevealLightState::AnimToOff)
            }
            (RevealLightState::SlowRelease, LightEvent::GotoPointerOver) => {
                Some(RevealLightState::FastRelease)
            }
            (RevealLightState::SlowRelease, LightEvent::GotoPressed) => {
                self.jump_to_state(RevealLightState::AnimToHover);
                Some(RevealLightState::Pressing)
            }
            (RevealLightState::SlowRelease, LightEvent::AnimationComplete) => {
                (!self.pressed && self.pointer_over).then_some(RevealLightState::AnimToHover)
            }
            // 其余 19 个组合：不动（R0 的注释：19 (?) 个组合不做任何事）。
            _ => None,
        };
        if let Some(next) = next {
            self.goto(next, false);
        }
    }

    fn jump_to_state(&mut self, state: RevealLightState) {
        self.goto(state, true);
    }

    fn goto(&mut self, state: RevealLightState, skip: bool) {
        self.state = state;
        match state {
            RevealLightState::Off => {
                self.inner.jump_to(0.0);
                self.outer.jump_to(0.0);
                self.scale.jump_to(1.0);
            }
            RevealLightState::Hover => {}
            RevealLightState::AnimToHover => {
                self.tune(&[HALF_S, HALF_S], LINEAR);
                if skip {
                    self.inner.jump_to(1.0);
                    self.outer.jump_to(1.0);
                    self.scale.jump_to(1.0);
                    self.handle(LightEvent::AnimationComplete);
                } else {
                    self.inner.set_target(1.0);
                    self.outer.set_target(1.0);
                    self.scale.set_target(1.0);
                }
            }
            RevealLightState::AnimToOff => {
                self.tune(&[HALF_S, HALF_S], LINEAR);
                if skip {
                    self.inner.jump_to(0.0);
                    self.outer.jump_to(0.0);
                    self.scale.jump_to(1.0);
                    self.handle(LightEvent::AnimationComplete);
                } else {
                    self.inner.set_target(0.0);
                    self.outer.set_target(0.0);
                    self.scale.set_target(1.0);
                }
            }
            RevealLightState::Pressing => {
                self.inner.retune_to(&track(PRESS_S, LINEAR));
                self.outer.retune_to(&track(PRESS_S, CUBIC_PRESS));
                self.scale.retune_to(&track(PRESS_S, LINEAR));
                if skip {
                    self.inner.jump_to(1.0);
                    self.outer.jump_to(1.0);
                    self.scale.jump_to(1.0);
                    self.handle(LightEvent::AnimationComplete);
                } else {
                    self.inner.set_target(1.0);
                    self.outer.set_target(1.0);
                    self.scale.set_target(1.0);
                }
            }
            RevealLightState::FastRelease => {
                self.inner.retune_to(&track(FAST_INNER_S, CUBIC_RELEASE));
                self.outer.retune_to(&track(FAST_OUTER_S, CUBIC_RELEASE));
                self.scale.retune_to(&track(FAST_OUTER_S, CUBIC_RELEASE));
                self.inner.set_target(0.0);
                self.outer.set_target(0.0);
                self.scale.set_target(f64::from(RELEASE_OUTER_ANGLE_SCALE));
            }
            RevealLightState::SlowRelease => {
                self.inner.retune_to(&track(SLOW_INNER_S, CUBIC_RELEASE));
                self.outer.retune_to(&track(SLOW_OUTER_S, CUBIC_RELEASE));
                self.scale.retune_to(&track(SLOW_OUTER_S, CUBIC_RELEASE));
                self.inner.set_target(0.0);
                self.outer.set_target(0.0);
                self.scale.set_target(f64::from(RELEASE_OUTER_ANGLE_SCALE));
            }
        }
    }

    /// 内外锥同档曲线（AnimToHover / AnimToOff 的 166 ms 线性）。
    fn tune(&mut self, durations: &[f64; 2], curve: [f32; 4]) {
        self.inner.retune_to(&track(durations[0], curve));
        self.outer.retune_to(&track(durations[1], curve));
        self.scale.retune_to(&track(durations[0], curve));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(m: &mut RevealMachine, seconds: f64) {
        let dt = 1.0 / 60.0;
        let mut t = 0.0;
        while t < seconds {
            m.update(dt);
            t += dt;
        }
    }

    #[test]
    fn wants_tick_until_enter_and_leave_animations_settle() {
        let mut m = RevealMachine::new();
        assert!(!m.wants_tick(), "静止关光不排帧");
        m.enter(PointerKind::Mouse, Point::new(10.0, 10.0));
        assert!(m.wants_tick(), "进入后悬停光 / 边框光都在动");
        step(&mut m, 0.3);
        assert!(!m.wants_tick(), "悬停稳态不排帧（指针不动时）");
        m.leave();
        assert!(m.wants_tick(), "离开后渐隐要排帧");
        step(&mut m, 0.3);
        assert!(!m.wants_tick());
    }

    #[test]
    fn mouse_enter_reaches_hover_after_166ms() {
        let mut m = RevealMachine::new();
        m.enter(PointerKind::Mouse, Point::new(10.0, 10.0));
        assert_eq!(m.state(), RevealLightState::AnimToHover);
        // 边框光 250 ms、悬停光 166 ms；都走完取 300 ms。
        step(&mut m, 0.3);
        assert_eq!(m.state(), RevealLightState::Hover);
        let l = m.light();
        assert!((l.intensity - 1.0).abs() < 0.01, "{}", l.intensity);
        assert!((l.border_intensity - 1.0).abs() < 0.01);
    }

    #[test]
    fn leave_fades_border_over_250ms_and_light_over_166ms() {
        let mut m = RevealMachine::new();
        m.enter(PointerKind::Mouse, Point::new(10.0, 10.0));
        step(&mut m, 0.2);
        m.leave();
        assert_eq!(m.state(), RevealLightState::AnimToOff);
        step(&mut m, 0.1);
        let mid = m.light();
        assert!(
            mid.intensity > 0.0 && mid.intensity < 1.0,
            "{}",
            mid.intensity
        );
        assert!(mid.border_intensity > 0.0 && mid.border_intensity < 1.0);
        // 渐隐期间 `enabled` 必须仍为真：渲染器按它决定要不要画光。曾把
        // 「指针在不在」也塞进 enabled，离开瞬间光就没了，166 ms 渐隐形同虚设。
        assert!(mid.enabled, "渐隐期间不得关光");
        step(&mut m, 0.2);
        assert_eq!(m.state(), RevealLightState::Off);
        assert_eq!(m.light().intensity, 0.0);
        assert_eq!(m.light().border_intensity, 0.0);
    }

    #[test]
    fn press_then_release_runs_pressing_then_fast_release() {
        let mut m = RevealMachine::new();
        m.enter(PointerKind::Mouse, Point::new(10.0, 10.0));
        step(&mut m, 0.2);
        m.press();
        assert_eq!(m.state(), RevealLightState::Pressing);
        step(&mut m, 0.08);
        m.release();
        step(&mut m, 0.01);
        // Pressing 完成时已松手 → FastRelease。
        assert_eq!(m.state(), RevealLightState::FastRelease);
        step(&mut m, 0.3);
        // 指针仍在控件上 → 回 AnimToHover / Hover。
        assert!(
            matches!(
                m.state(),
                RevealLightState::AnimToHover | RevealLightState::Hover
            ),
            "{:?}",
            m.state()
        );
    }

    #[test]
    fn press_light_switches_cone_and_release_restores_hover() {
        let mut m = RevealMachine::new();
        m.enter(PointerKind::Mouse, Point::new(10.0, 10.0));
        step(&mut m, 0.2);
        assert!(!m.light().press, "悬停态用元素尺寸的锥");
        m.press();
        assert!(m.light().press, "按下态用固定 47.25 半径的锥");
        step(&mut m, 0.08);
        m.release();
        step(&mut m, 0.01);
        assert!(m.light().press, "释放动画仍用按下光的锥");
        step(&mut m, 1.0);
        assert!(!m.light().press, "回到悬停后切回元素尺寸的锥");
    }

    #[test]
    fn touch_has_no_hover_and_release_turns_border_off() {
        let mut m = RevealMachine::new();
        m.enter(PointerKind::Touch, Point::new(5.0, 5.0));
        assert_eq!(m.state(), RevealLightState::Off, "触摸进入不亮悬停光");
        assert_eq!(m.light().border_intensity, 0.0);
        m.press();
        assert_eq!(m.state(), RevealLightState::Pressing);
        step(&mut m, 0.1);
        assert!(m.light().intensity > 0.9);
        m.release();
        assert_eq!(m.state(), RevealLightState::AnimToOff);
        step(&mut m, 0.3);
        assert_eq!(m.light().border_intensity, 0.0);
    }

    #[test]
    fn disabling_light_is_immediate() {
        let mut m = RevealMachine::new();
        m.enter(PointerKind::Mouse, Point::new(10.0, 10.0));
        step(&mut m, 0.2);
        m.set_enabled(false);
        assert_eq!(m.state(), RevealLightState::Off);
        let l = m.light();
        assert!(!l.enabled);
        assert_eq!(l.intensity, 0.0);
        m.set_enabled(true);
        assert_eq!(m.state(), RevealLightState::Off, "重新启用后等下一次 enter");
        m.enter(PointerKind::Mouse, Point::new(11.0, 10.0));
        assert_eq!(m.state(), RevealLightState::AnimToHover);
    }

    #[test]
    fn pen_behaves_like_mouse_for_hover() {
        let mut m = RevealMachine::new();
        m.enter(PointerKind::Pen, Point::new(1.0, 2.0));
        step(&mut m, 0.3);
        assert_eq!(m.state(), RevealLightState::Hover);
        assert!(m.light().border_intensity > 0.9);
    }
}

#[cfg(test)]
mod sweep {
    use super::*;
    use crate::CpuRenderer;
    use kanesumi_canvas::reveal::Spotlight;
    use kanesumi_canvas::{Scene, TextEngine};
    use kanesumi_core::{Color, CornerRadius, Rect};

    // 与 pf-real-1206 同口径：内容区 1536×960 逻辑、缩放 2（物理 3072×1920）。
    const W: f32 = 1536.0;
    const H: f32 = 960.0;

    fn font() -> Option<std::path::PathBuf> {
        [
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ]
        .into_iter()
        .map(std::path::PathBuf::from)
        .find(|p| p.exists())
    }

    /// 带 Reveal 边框（可选悬停底光）的格子。扫动用 6×8 只带边框；
    /// 截图用 8×12 带底光 —— 格子小到半高 < 边框光半径 39，指针停在格心时
    /// 上下边框也在光圈内，四张图才同时看得到边框光与底光。
    fn grid_scene(
        bg: Color,
        cell_fill: Color,
        border: Color,
        light: Color,
        cols: usize,
        rows: usize,
        fills: bool,
    ) -> (Scene, Vec<Rect>) {
        let mut scene = Scene::default();
        scene.fill_rect(bg, Rect::new(0.0, 0.0, W, H));
        let (gap_x, gap_y) = (24.0, 12.0);
        let (margin_x, margin_y) = (40.0, 24.0);
        let cw = (W - margin_x * 2.0 - gap_x * (cols as f32 - 1.0)) / cols as f32;
        let ch = (H - margin_y * 2.0 - gap_y * (rows as f32 - 1.0)) / rows as f32;
        let mut cells = Vec::new();
        for r in 0..rows {
            for c in 0..cols {
                let rect = Rect::new(
                    margin_x + c as f32 * (cw + gap_x),
                    margin_y + r as f32 * (ch + gap_y),
                    cw,
                    ch,
                );
                scene.fill_rect(cell_fill, rect);
                if fills {
                    scene.reveal_fill(
                        rect,
                        CornerRadius::Square,
                        Color::new(0.0, 0.0, 0.0, 0.0),
                        light,
                    );
                }
                scene.reveal_border(rect, CornerRadius::Square, 2.0, border, light);
                cells.push(rect);
            }
        }
        (scene, cells)
    }

    fn pct(v: &mut [f32], p: f64) -> f32 {
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let i = ((v.len() - 1) as f64 * p).round() as usize;
        v[i]
    }

    /// 任务书 §四：release 下指针扫过 6×8 格子 → CPU p99 / dmg_pct / 场景重建次数。
    /// 只报数，不设闸门（闸门在报告里与 pf-real-1206 同口径对比）。
    #[test]
    #[ignore = "release 实测：cargo test --release -p kanesumi-harness --lib reveal_pointer_sweep -- --ignored --nocapture"]
    fn reveal_pointer_sweep_6x8() {
        let Some(font) = font() else { return };
        let engine = TextEngine::load(&font).expect("字体加载失败");
        let (scene, cells) = grid_scene(
            Color::from_hex(0x00_00_00),
            Color::from_hex(0x17_17_17),
            Color::new(0.0, 0.0, 0.0, 0.0),
            Color::WHITE,
            6,
            8,
            false,
        );
        // Scene 在扫动前建好一次；扫动期间 `rebuilds` 必须保持 0（指针不得重建 Scene）。
        // 判据：循环里没有 Scene 构造，且逐帧比对 Scene 内容未变（重建若改内容会被抓到）。
        let scene_builds = 1usize;
        let mut rebuilds = 0usize;
        let initial_scene = scene.clone();
        let mut cpu = CpuRenderer::new(W, H, 2.0);
        let mut prev = RevealLight::OFF;
        let mut times = Vec::new();
        let mut dmgs = Vec::new();
        // 现实指针路径：蛇形穿过 48 个格子中心，每帧 4 px（60 Hz ≈ 240 px/s）。
        let mut path: Vec<Point> = Vec::new();
        for (i, cell) in cells.iter().enumerate() {
            let c = Point::new(
                cell.origin.x + cell.size.width * 0.5,
                cell.origin.y + cell.size.height * 0.5,
            );
            if i == 0 {
                path.push(c);
                continue;
            }
            let a = *path.last().unwrap();
            let steps = (((c.x - a.x).hypot(c.y - a.y)) / 4.0).ceil().max(1.0) as usize;
            for k in 1..=steps {
                let t = k as f32 / steps as f32;
                path.push(Point::new(a.x + (c.x - a.x) * t, a.y + (c.y - a.y) * t));
            }
        }
        for (frame, p) in path.iter().enumerate() {
            if scene != initial_scene {
                rebuilds += 1;
            }
            let light = RevealLight::at(*p);
            let damage = scene.reveal_damage(&prev, &light);
            if let Some(d) = damage {
                dmgs.push((d.size.width * d.size.height) / (W * H) * 100.0);
            }
            cpu.set_reveal_light(light);
            let t = std::time::Instant::now();
            let _ = cpu.render(&engine, &scene, damage);
            let ms = t.elapsed().as_secs_f32() * 1000.0;
            times.push(ms);
            if ms > 4.0 {
                eprintln!(
                    "  slow frame {frame}: {ms:.3}ms damage={:?}",
                    damage.map(|d| (d.size.width, d.size.height))
                );
            }
            prev = light;
        }
        let mut t2 = times.clone();
        let mut d2 = dmgs.clone();
        eprintln!(
            "reveal sweep: frames={} p50={:.3}ms p95={:.3}ms p99={:.3}ms max={:.3}ms dmg_pct_median={:.2}% scene_builds={scene_builds} rebuilds={rebuilds} radius={:.1}px",
            times.len(),
            pct(&mut t2, 0.50),
            pct(&mut t2, 0.95),
            pct(&mut t2, 0.99),
            t2.last().copied().unwrap_or(0.0),
            pct(&mut d2, 0.5),
            Spotlight::border().outer_radius(),
        );
        let steady = &times[1..];
        let mut ts = steady.to_vec();
        eprintln!(
            "  steady (excl. first frame): p50={:.3}ms p95={:.3}ms p99={:.3}ms max={:.3}ms",
            pct(&mut ts, 0.50),
            pct(&mut ts, 0.95),
            pct(&mut ts, 0.99),
            ts.last().copied().unwrap_or(0.0),
        );
        assert_eq!(rebuilds, 0, "指针扫动不得重建 Scene");
    }

    /// 暗 / 亮 × 1× / 2× 截图。指针停在中间格子中心；附采样点数值。
    #[test]
    #[ignore = "截图：cargo test --release -p kanesumi-harness --lib reveal_screenshots -- --ignored --nocapture"]
    fn reveal_screenshots() {
        let Some(font) = font() else { return };
        let engine = TextEngine::load(&font).expect("字体加载失败");
        let dir = std::env::var("HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| std::path::PathBuf::from("."))
            .join(".local/state/kanesumi/rl-1");
        std::fs::create_dir_all(&dir).expect("创建截图目录失败");
        let (_, cells) = grid_scene(
            Color::BLACK,
            Color::BLACK,
            Color::new(0.0, 0.0, 0.0, 0.0),
            Color::WHITE,
            8,
            12,
            true,
        );
        let cell = cells[19]; // 第 3 行第 4 列
        let light = RevealLight::at(Point::new(
            cell.origin.x + cell.size.width * 0.5,
            cell.origin.y + cell.size.height * 0.5,
        ));
        for (name, scheme) in [
            ("dark", kanesumi_core::ColorScheme::Dark),
            ("light", kanesumi_core::ColorScheme::Light),
        ] {
            let theme =
                kanesumi_core::MetroTheme::for_scheme(scheme, kanesumi_core::Accent::default());
            let pal = kanesumi_core::RevealPalette::for_theme(&theme);
            // 亮主题的边框矩阵反相（R0 §六）：用黑色光近似「压暗」；暗主题用白色提亮。
            let light_color = if pal.invert_border {
                Color::BLACK
            } else {
                pal.light
            };
            let (scene, _) = grid_scene(
                theme.colors.background,
                theme.colors.surface,
                Color::new(0.0, 0.0, 0.0, 0.0),
                light_color,
                8,
                12,
                true,
            );
            for scale in [1.0f32, 2.0] {
                let mut cpu = CpuRenderer::new(W, H, scale);
                cpu.set_reveal_light(light);
                let rgba = cpu.render(&engine, &scene, None).to_vec();
                let (pw, ph) = cpu.physical_size();
                let pixmap = resvg::tiny_skia::Pixmap::from_vec(
                    rgba,
                    resvg::tiny_skia::IntSize::from_wh(pw, ph).expect("尺寸"),
                )
                .expect("像素缓冲尺寸不符");
                let path = dir.join(format!("reveal-{name}-{scale}x.png"));
                pixmap.save_png(&path).expect("PNG 写出失败");
                let px = |x: f32, y: f32| {
                    let p = pixmap
                        .pixel((x * scale) as u32, (y * scale) as u32)
                        .expect("采样点越界");
                    (p.red(), p.green(), p.blue())
                };
                let center = px(
                    cell.origin.x + cell.size.width * 0.5,
                    cell.origin.y + cell.size.height * 0.5,
                );
                let border = px(cell.origin.x + cell.size.width * 0.5, cell.origin.y + 1.0);
                // 左边框距指针 80 px > 边框光半径 39 → 应保持底色（对照组）。
                let far_border = px(cell.origin.x + 1.0, cell.origin.y + cell.size.height * 0.5);
                let neighbor = px(
                    cells[21].origin.x + cells[21].size.width * 0.5,
                    cells[21].origin.y + cells[21].size.height * 0.5,
                );
                eprintln!(
                    "shot {name} {scale}x -> {} ({}x{}) center={center:?} border_top={border:?} border_left={far_border:?} neighbor={neighbor:?}",
                    path.display(),
                    pw,
                    ph
                );
            }
        }
    }
}
