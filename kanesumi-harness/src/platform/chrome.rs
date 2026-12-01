// chrome.rs —— 自绘外框（CSD）接线的决策与几何（tp-a2 / M1）。
//
// 本文件只放**平台无关**的部分：策略解析、装饰模式判定、窗口几何 ↔ 内容尺寸换算。
// Wayland 子表面、缓冲与输入分流在 M1.2 / M1.3 接进 platform.rs。
//
// 为什么单独一层：mutter 不提供服务端装饰，窗口必须有 CSD 才有标题栏（参
// docs/THIRD_PARTY_PLAN.md §Ⅲ P0-①）；但外框几何、尺寸扣减是纯计算，先在这里
// 用单测锁住，平台侧只负责协议调用。

use kanesumi_core::Size;

use crate::client_chrome::ClientChrome;

/// CSD 策略（`KANESUMI_CSD`）。
///
/// - `Auto`（缺省）：按合成器 configure 的 decoration mode 决定 —— 服务端装饰时与旧行为一致。
/// - `Client`：请求客户端装饰（KDE 等支持协商的合成器上可用来在真会话验收 CSD）。
/// - `Off`：永不启用 CSD（诊断开关，强制走服务端装饰请求）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CsdPolicy {
    Auto,
    Client,
    Off,
}

impl CsdPolicy {
    /// 解析环境变量（大小写不敏感；未知值回 Auto，拼错不该改变行为）。
    pub(crate) fn parse(raw: Option<&str>) -> Self {
        match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
            Some("client") => Self::Client,
            Some("off") => Self::Off,
            _ => Self::Auto,
        }
    }

    pub(crate) fn from_env() -> Self {
        Self::parse(std::env::var("KANESUMI_CSD").ok().as_deref())
    }

    /// 是否绘制客户端外框。`compositor_client` = configure 报的
    /// `DecorationMode::Client`（合成器没有服务端装饰或主动要求客户端画）。
    pub(crate) fn draws_client_chrome(self, compositor_client: bool) -> bool {
        match self {
            Self::Auto => compositor_client,
            Self::Client => true,
            Self::Off => false,
        }
    }
}

/// 合成器给的窗口几何（含外框）→ 主表面内容尺寸。
///
/// xdg-shell 的 configure 尺寸是**窗口几何**；内容尺寸要扣掉左右边线与标题栏
/// （下边线算在高度里）。外框的边线 / 标题栏与内容尺寸无关，故直接读当前布局。
#[allow(dead_code)] // M1.2 外框接线时启用：configure 的窗口几何 → 主表面内容尺寸。
pub(crate) fn content_size_from_geometry(geometry: Size, chrome: &ClientChrome) -> Size {
    let layout = chrome.layout();
    let border = layout.border.max(0.0);
    let titlebar = layout.titlebar.size.height.max(0.0);
    Size::new(
        (geometry.width - 2.0 * border).max(0.0),
        (geometry.height - titlebar - border).max(0.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_parses_known_values_only() {
        assert_eq!(CsdPolicy::parse(None), CsdPolicy::Auto);
        assert_eq!(CsdPolicy::parse(Some("client")), CsdPolicy::Client);
        assert_eq!(CsdPolicy::parse(Some(" CLIENT ")), CsdPolicy::Client);
        assert_eq!(CsdPolicy::parse(Some("off")), CsdPolicy::Off);
        assert_eq!(CsdPolicy::parse(Some("server")), CsdPolicy::Auto);
        assert_eq!(CsdPolicy::parse(Some("typo")), CsdPolicy::Auto);
    }

    #[test]
    fn auto_follows_compositor_and_overrides_are_explicit() {
        assert!(CsdPolicy::Auto.draws_client_chrome(true));
        assert!(!CsdPolicy::Auto.draws_client_chrome(false));
        assert!(CsdPolicy::Client.draws_client_chrome(true));
        assert!(CsdPolicy::Client.draws_client_chrome(false));
        assert!(!CsdPolicy::Off.draws_client_chrome(true));
        assert!(!CsdPolicy::Off.draws_client_chrome(false));
    }

    /// 窗口几何扣完外框应精确回到内容尺寸（四舍五入误差内）。
    #[test]
    fn window_geometry_round_trips_to_content_size() {
        let mut chrome = ClientChrome::new("测试", 800.0, 600.0, 1.0);
        let layout = chrome.layout();
        let geometry = layout.geometry.size;
        let content = content_size_from_geometry(geometry, &chrome);
        assert!((content.width - 800.0).abs() < 0.01);
        assert!((content.height - 600.0).abs() < 0.01);

        // 最大化：无边框，几何 == 内容。
        chrome.maximized = true;
        let layout = chrome.layout();
        let content = content_size_from_geometry(layout.geometry.size, &chrome);
        assert!((content.width - 800.0).abs() < 0.01);
        assert!((content.height - 600.0).abs() < 0.01);
    }

    #[test]
    fn never_returns_negative_content_size() {
        let chrome = ClientChrome::new("小", 10.0, 10.0, 1.0);
        let content = content_size_from_geometry(Size::new(0.0, 0.0), &chrome);
        assert_eq!(content.width, 0.0);
        assert_eq!(content.height, 0.0);
    }
}
