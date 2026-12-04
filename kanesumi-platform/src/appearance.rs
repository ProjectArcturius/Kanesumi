//! appearance.rs —— 宿主外观探测。参 docs/APPEARANCE.md §三。
//!
//! 只回答「这台机器默认用哪个外观包」：显式覆盖 > 桌面环境 > Kanesumi 兜底。
//! 颜色偏好（深浅 / 强调色 / 对比 / 减少动效）仍归 `settings::Appearance`，本模块不重复解析。

pub use kanesumi_core::appearance::{AppearanceId, AppearancePack};

/// 显式覆盖变量。截图 / CI / Gallery 必须钉它，不得依赖 ambient 桌面。
pub const ENV_APPEARANCE: &str = "KANESUMI_APPEARANCE";

/// 当前宿主默认外观包。
pub fn current() -> AppearancePack {
    pack(detect())
}

/// 按标识取外观包。
pub const fn pack(id: AppearanceId) -> AppearancePack {
    AppearancePack::for_id(id)
}

/// 探测当前外观标识：环境覆盖优先，其次桌面环境，最后 Win10。
pub fn detect() -> AppearanceId {
    detect_from(
        std::env::var("XDG_CURRENT_DESKTOP").ok().as_deref(),
        std::env::var("DESKTOP_SESSION").ok().as_deref(),
        std::env::var(ENV_APPEARANCE).ok().as_deref(),
    )
}

/// 纯函数探测（测试与外壳注入共用）。
///
/// `current` / `session` 来自 `XDG_CURRENT_DESKTOP` / `DESKTOP_SESSION`；
/// `override_value` 来自 [`ENV_APPEARANCE`]。未知覆盖值不生效，继续看桌面。
pub fn detect_from(
    current: Option<&str>,
    session: Option<&str>,
    override_value: Option<&str>,
) -> AppearanceId {
    if let Some(id) = override_value.and_then(AppearanceId::parse) {
        return id;
    }
    let mut combined = String::new();
    for value in [current, session].into_iter().flatten() {
        if !combined.is_empty() {
            combined.push(':');
        }
        combined.push_str(value);
    }
    let combined = combined.to_ascii_lowercase();
    if combined.contains("kde") || combined.contains("plasma") {
        AppearanceId::Breeze
    } else if combined.contains("gnome") || combined.contains("unity") || combined.contains("pantheon")
    {
        AppearanceId::Adwaita
    } else {
        AppearanceId::Win10
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kde_and_plasma_map_to_breeze() {
        assert_eq!(detect_from(Some("KDE"), None, None), AppearanceId::Breeze);
        assert_eq!(detect_from(None, Some("plasma"), None), AppearanceId::Breeze);
        assert_eq!(
            detect_from(Some("X-Cinnamon"), Some("plasma5"), None),
            AppearanceId::Breeze
        );
    }

    #[test]
    fn gnome_family_maps_to_adwaita() {
        assert_eq!(detect_from(Some("GNOME"), None, None), AppearanceId::Adwaita);
        assert_eq!(
            detect_from(Some("ubuntu:GNOME"), None, None),
            AppearanceId::Adwaita
        );
        assert_eq!(detect_from(None, Some("pantheon"), None), AppearanceId::Adwaita);
    }

    #[test]
    fn unknown_desktop_and_no_source_fall_back_to_win10() {
        assert_eq!(detect_from(Some("sway"), None, None), AppearanceId::Win10);
        assert_eq!(detect_from(None, None, None), AppearanceId::Win10);
    }

    #[test]
    fn explicit_override_wins_and_unknown_override_is_ignored() {
        assert_eq!(
            detect_from(Some("KDE"), None, Some("win11")),
            AppearanceId::Win11
        );
        assert_eq!(
            detect_from(Some("KDE"), None, Some("bogus")),
            AppearanceId::Breeze
        );
    }

    #[test]
    fn pack_keeps_the_detected_id() {
        for id in [
            AppearanceId::Win10,
            AppearanceId::Win11,
            AppearanceId::Adwaita,
            AppearanceId::Breeze,
        ] {
            assert_eq!(pack(id).id, id);
        }
    }
}
