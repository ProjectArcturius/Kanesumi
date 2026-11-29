//! portal —— 门户（`org.freedesktop.portal.Settings`）原始值的解析与键名。
//!
//! 取值语义以**本机规范原文**为准：`/usr/share/dbus-1/interfaces/org.freedesktop.portal.Settings.xml`
//! （xdg-desktop-portal 1.22.1，接口版本 2）。原文要点：
//! - `org.freedesktop.appearance` `color-scheme` (`u`)：`0` 无偏好 / `1` 深 / `2` 浅，未知值按 `0`；
//! - `accent-color` (`(ddd)`)：sRGB `[0,1]`，**超界视为未设置**；
//! - `contrast` (`u`)：`0` 无偏好 / `1` 高对比，未知值按 `0`；
//! - `reduced-motion` (`u`)：`0` 无偏好 / `1` 减少动效，未知值按 `0`（版本 2 才有；旧门户读不到时
//!   由 harness 退到 GNOME 后端 `org.gnome.desktop.interface` `enable-animations`）。
//!
//! 「无偏好」一律解析成 `None` —— 它表示「这一级没有意见」，必须落到下一级，不能当作浅色。

use super::{AccentColor, AppearanceValues, ColorSchemePreference, ContrastPreference};

/// 外观命名空间（门户规范里的标准键都在它下面）。
pub const APPEARANCE_NAMESPACE: &str = "org.freedesktop.appearance";
/// 配色偏好键。
pub const KEY_COLOR_SCHEME: &str = "color-scheme";
/// 强调色键。
pub const KEY_ACCENT_COLOR: &str = "accent-color";
/// 对比度键。
pub const KEY_CONTRAST: &str = "contrast";
/// 减少动效键（接口版本 2；读不到由 harness 退到 GNOME 后端）。
pub const KEY_REDUCED_MOTION: &str = "reduced-motion";

/// `color-scheme`：`0` / 未知 → `None`（无偏好），`1` → 深，`2` → 浅。
pub fn color_scheme(value: u32) -> Option<ColorSchemePreference> {
    match value {
        1 => Some(ColorSchemePreference::Dark),
        2 => Some(ColorSchemePreference::Light),
        _ => None,
    }
}

/// `contrast`：`1` → 高对比，其余（含未知）→ `None`。
pub fn contrast(value: u32) -> Option<ContrastPreference> {
    match value {
        1 => Some(ContrastPreference::High),
        _ => None,
    }
}

/// `reduced-motion`：`1` → 减少动效，其余（含未知）→ `None`。
pub fn reduced_motion(value: u32) -> Option<bool> {
    match value {
        1 => Some(true),
        _ => None,
    }
}

/// `accent-color`：超界 / 非有限 → `None`（规范：视为未设置）。
pub fn accent(r: f64, g: f64, b: f64) -> Option<AccentColor> {
    AccentColor::from_srgb(r, g, b)
}

/// GNOME 后端的减少动效兜底：`enable-animations=false` 等价于「减少动效」。
///
/// 门户版本 2 之前的后端不提供 `reduced-motion`，这时读这条键（架构 §3 第 3 级末句）。
pub fn reduced_motion_from_gnome(enable_animations: bool) -> Option<bool> {
    (!enable_animations).then_some(true)
}

/// 由四项已解析值合成一份读值（后端把 D-Bus 回包逐项解析后用它一次交付）。
pub fn values(
    color_scheme: Option<ColorSchemePreference>,
    accent: Option<AccentColor>,
    contrast: Option<ContrastPreference>,
    reduced_motion: Option<bool>,
) -> AppearanceValues {
    AppearanceValues { color_scheme, accent, contrast, reduced_motion }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 规范原文：`0` 是「无偏好」，不是浅色 —— 落到下一级靠这个断言守住。
    #[test]
    fn zero_and_unknown_mean_no_preference() {
        assert_eq!(color_scheme(0), None);
        assert_eq!(color_scheme(7), None);
        assert_eq!(contrast(0), None);
        assert_eq!(reduced_motion(0), None);
    }

    #[test]
    fn documented_values_map_to_preferences() {
        assert_eq!(color_scheme(1), Some(ColorSchemePreference::Dark));
        assert_eq!(color_scheme(2), Some(ColorSchemePreference::Light));
        assert_eq!(contrast(1), Some(ContrastPreference::High));
        assert_eq!(reduced_motion(1), Some(true));
    }

    #[test]
    fn accent_out_of_range_is_unset() {
        assert!(accent(0.2, 0.4, 0.6).is_some());
        assert_eq!(accent(1.2, 0.4, 0.6), None, "通道 >1 视为未设置");
        assert_eq!(accent(-0.1, 0.4, 0.6), None, "通道 <0 视为未设置");
        assert_eq!(accent(f64::NAN, 0.4, 0.6), None, "非有限视为未设置");
    }

    #[test]
    fn accent_round_trips_to_hex() {
        assert_eq!(accent(0.0, 0.0, 1.0).unwrap().to_hex(), 0x00_00_FF);
    }

    #[test]
    fn gnome_fallback_only_reports_reduced_motion_when_animations_are_off() {
        assert_eq!(reduced_motion_from_gnome(false), Some(true));
        assert_eq!(reduced_motion_from_gnome(true), None);
    }
}
