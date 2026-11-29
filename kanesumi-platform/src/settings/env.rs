//! env —— 一级来源：显式覆盖（`KANESUMI_*` 环境变量）。
//!
//! 新名统一 `KANESUMI_*`；本仓现有 `ETHER_*` 变量里没有主题 / 动效这一组（核过 harness 只读
//! `ETHER_ROLE` / `ETHER_THEME_CONFIG` / `ETHER_REFRESH_HZ` / `ETHER_INPUT_CONFIG` /
//! `ETHER_HEADLESS_HZ` / `ETHER_DMABUF` / `ETHER_DECODE_CACHE_MB`），因此没有可当别名的旧名，
//! 也就没有为兼容凭空造一个 —— 报告里记了这一条判断。
//!
//! 取值格式（都大小写不敏感）：
//! - `KANESUMI_COLOR_SCHEME`：`dark` / `light`；其他值忽略（不误判成浅色）。
//! - `KANESUMI_ACCENT`：6 位十六进制（`RRGGBB`，可带 `#`）；非法忽略。
//! - `KANESUMI_REDUCED_MOTION`：`1` / `true` / `0` / `false`；非法忽略。
//! - `KANESUMI_CONTRAST`：`high` / `normal`；非法忽略。

use super::{AccentColor, AppearanceValues, ColorSchemePreference, ContrastPreference};

/// 从进程环境读一级覆盖值（未设置的项为 `None`）。
pub fn overrides() -> AppearanceValues {
    overrides_from(|name| std::env::var(name).ok())
}

/// 用给定取值函数读覆盖值（测试注入用，避免改进程环境带来的用例互踩）。
pub fn overrides_from(mut get: impl FnMut(&str) -> Option<String>) -> AppearanceValues {
    let color_scheme = get("KANESUMI_COLOR_SCHEME").and_then(|v| parse_scheme(&v));
    let accent = get("KANESUMI_ACCENT").and_then(|v| parse_accent(&v));
    let reduced_motion = get("KANESUMI_REDUCED_MOTION").and_then(|v| parse_bool(&v));
    let contrast = get("KANESUMI_CONTRAST").and_then(|v| parse_contrast(&v));
    AppearanceValues { color_scheme, accent, contrast, reduced_motion }
}

fn parse_scheme(raw: &str) -> Option<ColorSchemePreference> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "dark" => Some(ColorSchemePreference::Dark),
        "light" => Some(ColorSchemePreference::Light),
        _ => None,
    }
}

fn parse_contrast(raw: &str) -> Option<ContrastPreference> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "high" => Some(ContrastPreference::High),
        "normal" => Some(ContrastPreference::Normal),
        _ => None,
    }
}

fn parse_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" => Some(true),
        "0" | "false" | "no" => Some(false),
        _ => None,
    }
}

/// 6 位十六进制（可带 `#`）→ 强调色。位数不对 / 非十六进制 → `None`。
fn parse_accent(raw: &str) -> Option<AccentColor> {
    let hex = raw.trim().trim_start_matches('#');
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(hex, 16).ok()?;
    let ch = |shift: u32| ((value >> shift) & 0xFF) as f64 / 255.0;
    AccentColor::from_srgb(ch(16), ch(8), ch(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn getter(pairs: &[(&str, &str)]) -> impl FnMut(&str) -> Option<String> {
        let owned: Vec<(String, String)> =
            pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        move |name: &str| {
            owned
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.clone())
        }
    }

    #[test]
    fn reads_all_four_overrides() {
        let v = overrides_from(getter(&[
            ("KANESUMI_COLOR_SCHEME", "Dark"),
            ("KANESUMI_ACCENT", "#00897B"),
            ("KANESUMI_REDUCED_MOTION", "1"),
            ("KANESUMI_CONTRAST", "high"),
        ]));
        assert_eq!(v.color_scheme, Some(ColorSchemePreference::Dark));
        assert_eq!(v.accent.map(|a| a.to_hex()), Some(0x00_89_7B));
        assert_eq!(v.reduced_motion, Some(true));
        assert_eq!(v.contrast, Some(ContrastPreference::High));
    }

    #[test]
    fn invalid_values_are_ignored_not_guessed() {
        let v = overrides_from(getter(&[
            ("KANESUMI_COLOR_SCHEME", "purple"),
            ("KANESUMI_ACCENT", "12345"),
            ("KANESUMI_REDUCED_MOTION", "maybe"),
            ("KANESUMI_CONTRAST", "extreme"),
        ]));
        assert_eq!(v, AppearanceValues::NONE, "非法值不得被猜成某个偏好");
    }

    #[test]
    fn absent_variables_mean_no_override() {
        assert_eq!(overrides_from(getter(&[])), AppearanceValues::NONE);
    }
}
