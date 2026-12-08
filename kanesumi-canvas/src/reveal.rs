//! Reveal 光的**几何**原语：光源参数、锥形衰减、指针光输入。
//!
//! 数值出处：`docs/research/reveal/README.md` §一 / §五（一手源
//! `Lights/RevealHoverLight.cpp`、`Lights/RevealBorderLight.cpp`，commit `ac13413`）。
//!
//! 为什么光源参数不进 `SceneCommand`：指针位置与光状态是**每帧**输入，控件只在
//! 建树时产出命令。把光放进命令会让指针移动触发 Scene 重建（任务书 §三-1 / §三-4
//! 明令禁止）。因此命令只带「静态外观」（矩形、厚度、底色、光色），`RevealLight`
//! 由外壳每帧交给渲染器。
//!
//! 衰减公式为何要归一化：Composition 公开语义是
//! `1/(constant + linear·d + quadratic·d²)`，但一手源只给系数、不给 `d` 的单位。
//! 直接拿逻辑像素代进去，边框光（linear=3、高度 128）会得到 `1/(1+3·128)≈0.0026`，
//! 光不可见。本仓按「横向半径 / 外锥半径」归一化（0 = 光心，1 = 外锥边），
//! 登记在 `docs/CANON_VS_TEMPORARY.md` T89；Windows 真机采样后按 T89 复核。
//! 锥间强度按**角度线性**插值（同一登记项：曲线形状未在源中）。

use kanesumi_core::geometry::{Point, Rect, Size};

// ── 一手源常量（README §一 / §五）────────────────────────────────────────

/// 悬停光高度（`RevealHoverLight.cpp:146` / `:156`）。
pub const HOVER_HEIGHT: f32 = 256.0;
/// 悬停光常量衰减（`RevealHoverLight.cpp:147` / `:154`）。
pub const HOVER_CONSTANT_ATTENUATION: f32 = 2.0;
/// 悬停光线性衰减（`RevealHoverLight.cpp:148` / `:155`）。
pub const HOVER_LINEAR_ATTENUATION: f32 = 0.5;
/// 悬停光尺寸下限（`RevealHoverLight.cpp:140`）。
pub const HOVER_MIN_SIZE: f32 = 16.0;
/// 悬停光尺寸上限（`RevealHoverLight.cpp:141`）。
pub const HOVER_MAX_SIZE: f32 = 512.0;
/// 悬停光尺寸调整（`RevealHoverLight.cpp:142`）。
pub const HOVER_SIZE_ADJUSTMENT: f32 = 12.0;
/// 按下光外径（`RevealHoverLight.cpp:143`）。
pub const PRESS_OUTER_SIZE: f32 = 47.25;

/// 边框光高度（`RevealBorderLight.cpp:27`）。
pub const BORDER_HEIGHT: f32 = 128.0;
/// 边框光外锥角（度，`RevealBorderLight.cpp:25`）。
pub const BORDER_OUTER_CONE_DEG: f32 = 16.94532;
/// 边框光线性衰减（`RevealBorderLight.cpp:22`）。
pub const BORDER_LINEAR_ATTENUATION: f32 = 3.0;
/// 宽边框光高度（`RevealBorderLight.cpp:40`）。
pub const BORDER_WIDE_HEIGHT: f32 = 256.0;
/// 宽边框光外锥角（度，`RevealBorderLight.cpp:38`）。
pub const BORDER_WIDE_OUTER_CONE_DEG: f32 = 16.7403;
/// 宽边框光线性衰减（`RevealBorderLight.cpp:35`）。
pub const BORDER_WIDE_LINEAR_ATTENUATION: f32 = 0.5;

/// 一盏聚光灯的静态参数（高度 / 内外锥 / 衰减系数）。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Spotlight {
    pub height: f32,
    pub inner_cone_deg: f32,
    pub outer_cone_deg: f32,
    pub constant_attenuation: f32,
    pub linear_attenuation: f32,
    pub quadratic_attenuation: f32,
}

impl Spotlight {
    /// 常规边框光（`RevealBorderLight.cpp:18-29`）：h=128、外锥 16.94532°、1 / 3 / 0。
    pub const fn border() -> Self {
        Self {
            height: BORDER_HEIGHT,
            inner_cone_deg: 0.0,
            outer_cone_deg: BORDER_OUTER_CONE_DEG,
            constant_attenuation: 1.0,
            linear_attenuation: BORDER_LINEAR_ATTENUATION,
            quadratic_attenuation: 0.0,
        }
    }

    /// 宽边框光（`:31-42`）：h=256、外锥 16.7403°、1 / 0.5 / 0。
    pub const fn border_wide() -> Self {
        Self {
            height: BORDER_WIDE_HEIGHT,
            inner_cone_deg: 0.0,
            outer_cone_deg: BORDER_WIDE_OUTER_CONE_DEG,
            constant_attenuation: 1.0,
            linear_attenuation: BORDER_WIDE_LINEAR_ATTENUATION,
            quadratic_attenuation: 0.0,
        }
    }

    /// 悬停光：外锥按元素尺寸与 `OuterAngleScale` 现算（`RevealHoverLight.cpp:158`）：
    /// `atan((clamp(max(w,h) + 12, 16, 512) * scale) / 256)`。
    pub fn hover_for_size(size: Size, outer_angle_scale: f32) -> Self {
        let longest = size.width.max(size.height) + HOVER_SIZE_ADJUSTMENT;
        let radius = longest.clamp(HOVER_MIN_SIZE, HOVER_MAX_SIZE) * outer_angle_scale.max(0.0);
        Self {
            height: HOVER_HEIGHT,
            inner_cone_deg: 0.0,
            outer_cone_deg: radius.atan2(HOVER_HEIGHT).to_degrees(),
            constant_attenuation: HOVER_CONSTANT_ATTENUATION,
            linear_attenuation: HOVER_LINEAR_ATTENUATION,
            quadratic_attenuation: 0.0,
        }
    }

    /// 按下光：外锥固定 `47.25` 半径（`:159`）：
    /// `atan((47.25 * scale) / 256)`。
    pub fn press(outer_angle_scale: f32) -> Self {
        let radius = PRESS_OUTER_SIZE * outer_angle_scale.max(0.0);
        Self {
            height: HOVER_HEIGHT,
            inner_cone_deg: 0.0,
            outer_cone_deg: radius.atan2(HOVER_HEIGHT).to_degrees(),
            constant_attenuation: HOVER_CONSTANT_ATTENUATION,
            linear_attenuation: HOVER_LINEAR_ATTENUATION,
            quadratic_attenuation: 0.0,
        }
    }

    /// 底光（悬停 / 按下）按当前 `press` 取锥：按下光固定 47.25 半径，悬停光按元素尺寸。
    pub fn fill(size: Size, outer_angle_scale: f32, press: bool) -> Self {
        if press {
            Self::press(outer_angle_scale)
        } else {
            Self::hover_for_size(size, outer_angle_scale)
        }
    }

    /// 外锥在平面上的半径（逻辑 px）：`h · tan(outer)`。边框光 = 39.0 / 77.0（README §五）。
    pub fn outer_radius(&self) -> f32 {
        self.height * self.outer_cone_deg.to_radians().tan()
    }

    /// 某点的光强（0..=1）：锥形（内锥 1 → 外锥 0，角度线性）× 衰减（按外锥半径归一化）
    /// × 指针光强度。光心 = 1 / constant（边框 1.0、悬停 0.5）。
    pub fn intensity(&self, light: &RevealLight, point: Point) -> f32 {
        if !light.is_on() || !self.outer_cone_deg.is_finite() || self.outer_cone_deg <= 0.0 {
            return 0.0;
        }
        let dx = point.x - light.pointer.x;
        let dy = point.y - light.pointer.y;
        let radial = (dx * dx + dy * dy).sqrt();
        let angle = radial.atan2(self.height).to_degrees();
        let cone = if angle <= self.inner_cone_deg {
            1.0
        } else if angle >= self.outer_cone_deg {
            0.0
        } else {
            let span = self.outer_cone_deg - self.inner_cone_deg;
            (self.outer_cone_deg - angle) / span
        };
        let t = (radial / self.outer_radius().max(1e-6)).clamp(0.0, 1.0);
        let attenuation = 1.0
            / (self.constant_attenuation
                + self.linear_attenuation * t
                + self.quadratic_attenuation * t * t)
                .max(1e-6);
        (cone * attenuation * light.intensity).clamp(0.0, 1.0)
    }

    /// 光在平面上的覆盖外框（含 1 px 抗锯齿余量）。
    pub fn bounds(&self, light: &RevealLight) -> Rect {
        let r = self.outer_radius() + 1.0;
        Rect::new(light.pointer.x - r, light.pointer.y - r, r * 2.0, r * 2.0)
    }
}

/// 每帧的指针光状态。`intensity` / `outer_angle_scale` 由 harness 的状态机推进；
/// 触摸、失活、指针离窗、透明效果关闭、高对比时 `enabled=false`。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct RevealLight {
    pub pointer: Point,
    /// 悬停 / 底光强度 0..=1（R0 的 Inner/OuterConeIntensity 收敛为一个标量）。
    pub intensity: f32,
    /// 边框光强度 0..=1。与悬停光**分开**：R0 的边框开关是 250 ms
    /// （`RevealBorderLight.cpp:284`），悬停光是 166 ms（`RevealHoverLight.cpp:20`）。
    pub border_intensity: f32,
    /// R0 的 `OuterAngleScale`（按下/释放动画会把它推到 4.44）。
    pub outer_angle_scale: f32,
    /// 底光是否用**按下光**的外锥：R0 按下光固定半径 47.25（`RevealHoverLight.cpp:159`），
    /// 悬停光按元素尺寸算（`:158`）。两者高度与衰减相同，只有外锥表达式不同。
    /// 边框光不受此开关影响（它有自己的固定外锥）。
    pub press: bool,
    pub enabled: bool,
}

impl RevealLight {
    /// 关光（指针不在、触摸、失活、透明效果关闭、高对比）。
    pub const OFF: Self = Self {
        pointer: Point::new(-1.0, -1.0),
        intensity: 0.0,
        border_intensity: 0.0,
        outer_angle_scale: 1.0,
        press: false,
        enabled: false,
    };

    /// 逐字段构造（`#[non_exhaustive]` 后跨 crate 只能用构造器）。
    /// 缺省是悬停光的锥；按下光用 [`Self::with_press`] 打开。
    pub const fn new(
        pointer: Point,
        intensity: f32,
        border_intensity: f32,
        outer_angle_scale: f32,
        enabled: bool,
    ) -> Self {
        Self {
            pointer,
            intensity,
            border_intensity,
            outer_angle_scale,
            press: false,
            enabled,
        }
    }

    /// 指针在 `pointer`、光强 1、缩放 1 的基准态。
    pub const fn at(pointer: Point) -> Self {
        Self {
            pointer,
            intensity: 1.0,
            border_intensity: 1.0,
            outer_angle_scale: 1.0,
            press: false,
            enabled: true,
        }
    }

    pub fn is_on(&self) -> bool {
        self.enabled && (self.intensity > 0.0 || self.border_intensity > 0.0)
    }

    /// 切到按下光的锥（R0 的 `Pressing` / `SlowRelease` / `FastRelease`）。
    pub const fn with_press(mut self, press: bool) -> Self {
        self.press = press;
        self
    }

    /// 指针移动：只改位置，保留当前强度 / 缩放。
    pub fn with_pointer(mut self, pointer: Point) -> Self {
        self.pointer = pointer;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32, eps: f32) {
        assert!((a - b).abs() <= eps, "{a} != {b} (eps {eps})");
    }

    #[test]
    fn border_radius_matches_r0_derivation() {
        // 128 * tan(16.94532°) = 39.0；256 * tan(16.7403°) = 77.0。
        approx(Spotlight::border().outer_radius(), 39.0, 0.05);
        approx(Spotlight::border_wide().outer_radius(), 77.0, 0.05);
    }

    #[test]
    fn intensity_three_points_are_r0_derived() {
        let light = RevealLight::at(Point::new(100.0, 100.0));
        let border = Spotlight::border();
        // 光心：角度 0 ≤ 内锥 0，衰减 t=0 → 1/(1+0) = 1。
        approx(
            border.intensity(&light, Point::new(100.0, 100.0)),
            1.0,
            1e-5,
        );
        // 内锥边（内锥 = 0，与光心同点）：仍是 1。
        approx(
            border.intensity(&light, Point::new(100.0, 100.0)),
            1.0,
            1e-5,
        );
        // 外锥边：r = 39.0 → 角度 = 外锥，锥形系数 0 → 强度 0。
        let edge = Point::new(100.0 + border.outer_radius(), 100.0);
        approx(border.intensity(&light, edge), 0.0, 1e-5);
    }

    /// R0 推导的三点（有内锥、带线性衰减）：光心 / 内锥边 / 外锥边。
    /// 设 h=100、内锥 10°、外锥 20°、衰减 1/1/0，则：
    /// - 光心 θ=0 → 锥 1，t=0 → 1/(1+0) = 1；
    /// - 内锥边 θ=10° → 锥 1，t=tan10°/tan20° → 1/(1+t) ≈ 0.6736；
    /// - 外锥边 θ=20° → 锥 0 → 0。
    ///
    /// 边框光的内锥是 0°，内锥边与光心重合，无法区分「锥内保持 1」与「锥间插值」，
    /// 所以用这盏虚构灯验边界。
    #[test]
    fn three_points_match_r0_derivation_with_inner_cone() {
        let spot = Spotlight {
            height: 100.0,
            inner_cone_deg: 10.0,
            outer_cone_deg: 20.0,
            constant_attenuation: 1.0,
            linear_attenuation: 1.0,
            quadratic_attenuation: 0.0,
        };
        let light = RevealLight::at(Point::new(0.0, 0.0));
        approx(spot.intensity(&light, Point::new(0.0, 0.0)), 1.0, 1e-6);
        let inner_edge = 100.0 * 10f32.to_radians().tan();
        let t = inner_edge / (100.0 * 20f32.to_radians().tan());
        approx(
            spot.intensity(&light, Point::new(inner_edge, 0.0)),
            1.0 / (1.0 + t),
            1e-5,
        );
        let outer_edge = 100.0 * 20f32.to_radians().tan();
        assert_eq!(spot.intensity(&light, Point::new(outer_edge, 0.0)), 0.0);
    }

    /// 按下光固定 47.25 半径，悬停光按元素尺寸；`fill` 按 `press` 选。
    #[test]
    fn press_spot_is_fixed_radius_and_selected_by_press_flag() {
        let press = Spotlight::fill(Size::new(400.0, 100.0), 1.0, true);
        let hover = Spotlight::fill(Size::new(400.0, 100.0), 1.0, false);
        approx(press.outer_radius(), 47.25, 0.05);
        // max(400,100)+12 = 412（未触 512 上限）。
        approx(hover.outer_radius(), 412.0, 0.05);
        assert!(press.outer_radius() < hover.outer_radius());
        // 释放缩放 4.44：半径按 tan 后乘 scale，线性放大到 47.25×4.44。
        approx(Spotlight::press(4.44).outer_radius(), 47.25 * 4.44, 0.3);
    }

    /// 两档真实灯的**光心**强度由 R0 衰减系数唯一确定：边框 1/(1+0)=1、悬停 1/(2+0)=0.5。
    #[test]
    fn center_intensity_is_one_over_constant_attenuation() {
        let light = RevealLight::at(Point::new(10.0, 10.0));
        approx(
            Spotlight::border().intensity(&light, Point::new(10.0, 10.0)),
            1.0,
            1e-6,
        );
        let hover = Spotlight::hover_for_size(Size::new(120.0, 40.0), 1.0);
        approx(hover.intensity(&light, Point::new(10.0, 10.0)), 0.5, 1e-6);
        approx(
            Spotlight::border_wide().intensity(&light, Point::new(10.0, 10.0)),
            1.0,
            1e-6,
        );
    }

    #[test]
    fn inner_cone_holds_full_until_edge_then_falls_linearly() {
        let light = RevealLight::at(Point::new(0.0, 0.0));
        let spot = Spotlight {
            height: 100.0,
            inner_cone_deg: 10.0,
            outer_cone_deg: 20.0,
            constant_attenuation: 1.0,
            linear_attenuation: 0.0,
            quadratic_attenuation: 0.0,
        };
        // r=10 → θ=5.71°（内锥内）→ 1。
        approx(spot.intensity(&light, Point::new(10.0, 0.0)), 1.0, 1e-5);
        // r=100·tan(15°)=26.79 → 角 15°，线性插值 (20−15)/10 = 0.5。
        let mid = 100.0 * 15f32.to_radians().tan();
        approx(spot.intensity(&light, Point::new(mid, 0.0)), 0.5, 1e-4);
        // 外锥边 = 0。
        let edge = 100.0 * 20f32.to_radians().tan();
        approx(spot.intensity(&light, Point::new(edge, 0.0)), 0.0, 1e-5);
    }

    #[test]
    fn hover_cone_follows_the_r0_expression() {
        let spot = Spotlight::hover_for_size(Size::new(120.0, 40.0), 1.0);
        // max(120,40)+12 = 132 → atan(132/256) = 27.28°。
        approx(
            spot.outer_cone_deg,
            (132.0f32 / 256.0).atan().to_degrees(),
            1e-5,
        );
        // 释放缩放 4.44 → 半径 586.08，但角度是 atan，不是线性乘。
        let released = Spotlight::hover_for_size(Size::new(120.0, 40.0), 4.44);
        approx(
            released.outer_cone_deg,
            ((132.0f32 * 4.44) / 256.0).atan().to_degrees(),
            1e-5,
        );
    }

    #[test]
    fn disabled_light_has_no_intensity() {
        let spot = Spotlight::border();
        let mut light = RevealLight::at(Point::new(10.0, 10.0));
        assert!(spot.intensity(&light, Point::new(10.0, 10.0)) > 0.0);
        light.enabled = false;
        assert_eq!(spot.intensity(&light, Point::new(10.0, 10.0)), 0.0);
    }

    #[test]
    fn bounds_cover_the_outer_cone() {
        let light = RevealLight::at(Point::new(50.0, 60.0));
        let b = Spotlight::border().bounds(&light);
        assert!(b.contains(Point::new(50.0 + 39.0, 60.0)));
        assert!(!b.contains(Point::new(50.0 + 45.0, 60.0)));
    }
}
