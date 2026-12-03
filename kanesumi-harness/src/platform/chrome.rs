// chrome.rs —— 自绘外框（CSD）接线的决策与几何（tp-a2 / M1）。
//
// 本文件只放**平台无关**的部分：策略解析、装饰模式判定、窗口几何 ↔ 内容尺寸换算。
// Wayland 子表面、缓冲与输入分流在 M1.2 / M1.3 接进 platform.rs。
//
// 为什么单独一层：mutter 不提供服务端装饰，窗口必须有 CSD 才有标题栏（参
// docs/THIRD_PARTY_PLAN.md §Ⅲ P0-①）；但外框几何、尺寸扣减是纯计算，先在这里
// 用单测锁住，平台侧只负责协议调用。

use kanesumi_core::{Rect, Size};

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

/// 合成器 configure 的尺寸 → 主表面内容尺寸。
///
/// 定性（tp-a2c 实测，sway 1.12 无头 + `WAYLAND_DEBUG` + `get_tree`，见
/// `docs/third_party/reports/tp-a2c.md` §3）：`xdg_toplevel.configure` 的宽高是合成器要
/// **主表面 wl_surface** 成为的尺寸。xdg-shell 的措辞是「窗口几何坐标」，但 wlroots 把客户端
/// 申报的窗口几何裁到表面树，并按主表面尺寸记账——客户端提交一块更小的主表面后，回弹的
/// configure 恰好就是这块主表面的尺寸。
///
/// 自绘外框画在主表面**之外**的子表面上（参 tp-a2 任务书 §设计 2），所以内容尺寸必须原样
/// 采用 configure。若再减去标题栏与边线，每轮回弹都会再少一层外框：实测一次 +60/+40 的拖动
/// 触发 467 次 configure，窗口缩到 148×29（参 reports/tp-a8.md §5.1 与 tp-a2c §3）。
pub(crate) fn content_size_from_configure(configure: Size) -> Size {
    Size::new(configure.width.max(0.0), configure.height.max(0.0))
}

/// 内容尺寸 → 交给 `xdg_surface.set_window_geometry` 的窗口几何。
///
/// 只能是主表面框（原点 0,0）：几何一旦大于主表面，wlroots 会裁回主表面尺寸并把它当作窗口
/// 尺寸重新 configure，于是每轮再少一层外框（自缩）。外框在主表面之外，故窗口几何不含
/// 标题栏与边线——这是「外框画在子表面」这一结构的直接后果；长期修法是把主表面做成整窗、
/// 内容内缩绘制，需另立任务（参 tp-a2c §5）。
pub(crate) fn geometry_from_content(content: Size) -> Rect {
    Rect::new(0.0, 0.0, content.width.max(1.0), content.height.max(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_core::Point;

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

    /// 内容 ↔ 窗口几何往返不漂移：内容 → 几何 → 内容仍是同一尺寸。
    #[test]
    fn window_geometry_round_trips_to_content_size() {
        for (w, h) in [(800.0f32, 600.0f32), (960.0, 600.0), (1020.0, 640.0)] {
            let content = content_size_from_configure(Size::new(w, h));
            let geometry = geometry_from_content(content);
            assert_eq!(geometry.origin, Point::new(0.0, 0.0));
            assert_eq!(geometry.size.width, w);
            assert_eq!(geometry.size.height, h);
            let back = content_size_from_configure(geometry.size);
            assert_eq!(back.width, content.width);
            assert_eq!(back.height, content.height);
        }
    }

    /// 连续两次各 +60/+40 的缩放：缺口不累积（旧语义每轮少一层外框）。
    #[test]
    fn two_consecutive_resizes_do_not_accumulate_frame_gap() {
        let mut content = Size::new(960.0, 600.0);
        for _ in 0..2 {
            // 当前状态申报的几何覆盖整块主表面。
            assert_eq!(geometry_from_content(content).size.width, content.width);
            let configure = Size::new(content.width + 60.0, content.height + 40.0);
            content = content_size_from_configure(configure);
        }
        assert_eq!(content, Size::new(1080.0, 680.0));
    }

    /// wlroots 回弹的 configure 就是主表面尺寸：再映射回去必须是不动点（原缺陷每轮缩一层）。
    #[test]
    fn echoed_surface_size_is_a_fixpoint() {
        let mut content = Size::new(1020.0, 640.0);
        for _ in 0..3 {
            content = content_size_from_configure(geometry_from_content(content).size);
        }
        assert_eq!(content, Size::new(1020.0, 640.0));
    }

    #[test]
    fn never_returns_negative_content_size() {
        let content = content_size_from_configure(Size::new(-5.0, 0.0));
        assert_eq!(content.width, 0.0);
        assert_eq!(content.height, 0.0);
    }
}
