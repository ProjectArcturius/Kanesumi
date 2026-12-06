// chrome.rs —— 自绘外框（CSD）接线的决策与几何（tp-a2 / M1）。
//
// 本文件只放**平台无关**的部分：策略解析、装饰模式判定、窗口几何 ↔ 内容尺寸换算。
// 主表面整窗、缓冲与输入分流在 csd.rs / platform.rs；本文件不碰协议。
//
// 为什么单独一层：mutter 不提供服务端装饰，窗口必须有 CSD 才有标题栏（参
// docs/THIRD_PARTY_PLAN.md §Ⅲ P0-①）；但外框几何、尺寸扣减是纯计算，先在这里
// 用单测锁住，平台侧只负责协议调用。

use kanesumi_core::appearance::DecorationMode;
use kanesumi_core::{Rect, Size};

pub(crate) use crate::client_chrome::ChromeInsets;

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

/// 外观包 + 策略 → 是否绘制客户端外框。
///
/// `Auto` 只看合成器答复：它说 `Client`（没有服务端装饰或主动要求）就必须画，
/// 否则 GNOME 上 Adwaita / Breeze 包的窗口没有标题栏、挪不动也关不掉。包的
/// `DecorationMode` 在 `Auto` 下只作数据保留（Ether 窗口由谁装饰另有设计）。
/// `Client` / `Off` 仍是显式调试覆盖。
pub(crate) fn wants_client_chrome(
    policy: CsdPolicy,
    compositor_client: bool,
    _decoration: DecorationMode,
) -> bool {
    match policy {
        CsdPolicy::Auto => compositor_client,
        CsdPolicy::Client => true,
        CsdPolicy::Off => false,
    }
}

/// 是否向合成器请求客户端装饰（`xdg-decoration`）。
///
/// `Auto` 一律不主动申请，由合成器按自己的策略给：Ether / KDE 照旧给 `Server`；
/// 若客户端先要 `Client`，它们的 SSD 就被抢掉（裁定 §239）。外观包不参与「要不要
/// 协商」，只在合成器答复后决定画什么。
pub(crate) fn requests_client_decoration(policy: CsdPolicy, _decoration: DecorationMode) -> bool {
    match policy {
        CsdPolicy::Auto => false,
        CsdPolicy::Client => true,
        CsdPolicy::Off => false,
    }
}

/// 主表面（整窗）尺寸 → 内容尺寸：按外框内缩（标题栏 + 边线）。
///
/// 定性（tp-a2c 实测，sway 1.12 无头 + `WAYLAND_DEBUG` + `get_tree`，见
/// `docs/third_party/reports/tp-a2c.md` §3）：`xdg_toplevel.configure` 的宽高是合成器要
/// **主表面 wl_surface** 成为的尺寸；wlroots 把窗口几何裁到表面树后按主表面尺寸记账。
/// 所以 tp-a2d 起主表面就是整窗（含标题栏与边线），内容只是它按外框内缩的一块。
///
/// 换算的唯一实现是 [`ChromeInsets`]（`client_chrome.rs`）；本函数只把「configure →
/// 内容」这条链路写清楚，便于平台侧调用与单测。
pub(crate) fn content_size_from_window(window: Size, insets: ChromeInsets) -> Size {
    insets.content_size(window)
}

/// 内容尺寸 → 主表面（整窗）尺寸（`content_size_from_window` 的逆运算）。
pub(crate) fn window_size_from_content(content: Size, insets: ChromeInsets) -> Size {
    insets.window_size(content)
}

/// 交给 `xdg_surface.set_window_geometry` 的窗口几何：整窗，原点恒为 (0,0)。
///
/// 几何必须覆盖整块主表面：tp-a2c §3.3 的控制变量法里，「几何比主表面小」（`C−(2,29)`）
/// 与「几何含框外区域」（`(0,-28,C+2,C+29)`）两种映射都让 wlroots 反复 configure
/// （3 次 / 124 次，后者反向膨胀）。主表面 = 整窗后几何与主表面同值，是不动点。
pub(crate) fn window_geometry(window: Size) -> Rect {
    Rect::new(0.0, 0.0, window.width.max(1.0), window.height.max(1.0))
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

    #[test]
    fn appearance_decoration_gates_client_chrome() {
        use kanesumi_core::appearance::DecorationMode::{Client, Server};
        assert!(wants_client_chrome(CsdPolicy::Auto, true, Client));
        assert!(!wants_client_chrome(CsdPolicy::Auto, false, Client));
        // F2：合成器要求客户端装饰时，`Server` 包也必须画——旧断言 `!wants(.., true, Server)` 已反转。
        assert!(wants_client_chrome(CsdPolicy::Auto, true, Server));
        assert!(!wants_client_chrome(CsdPolicy::Auto, false, Server));
        assert!(wants_client_chrome(CsdPolicy::Client, false, Server));
        assert!(!wants_client_chrome(CsdPolicy::Off, true, Client));
        // F1：Auto 不再按包主动申请——de-ap2 的旧断言 `assert!(Auto, Client)` 已反转。
        assert!(!requests_client_decoration(CsdPolicy::Auto, Client));
        assert!(!requests_client_decoration(CsdPolicy::Auto, Server));
        assert!(requests_client_decoration(CsdPolicy::Client, Server));
        assert!(!requests_client_decoration(CsdPolicy::Off, Client));
    }

    /// F1：缺省 `Auto` 下，任何外观包都不得向合成器申请客户端装饰。
    #[test]
    fn auto_never_requests_client_decoration() {
        use kanesumi_core::appearance::DecorationMode::{Client, Server};
        assert!(!requests_client_decoration(CsdPolicy::Auto, Client));
        assert!(!requests_client_decoration(CsdPolicy::Auto, Server));
    }

    /// F2：`Auto` 只看合成器答复，包的装饰模式不参与「画不画」。
    #[test]
    fn auto_follows_compositor_for_any_pack() {
        use kanesumi_core::appearance::DecorationMode::{Client, Server};
        assert!(wants_client_chrome(CsdPolicy::Auto, true, Server));
        assert!(!wants_client_chrome(CsdPolicy::Auto, false, Client));
    }

    /// 整窗 → 内容 → 整窗往返不漂移，窗口几何恒为整窗且原点 (0,0)。
    #[test]
    fn window_and_content_round_trip_through_insets() {
        let insets = ChromeInsets { left: 1.0, top: 28.0, right: 1.0, bottom: 1.0 };
        for (w, h) in [(800.0f32, 600.0f32), (960.0, 600.0), (1020.0, 640.0)] {
            let content = content_size_from_window(Size::new(w, h), insets);
            assert_eq!(content, Size::new(w - 2.0, h - 29.0));
            let window = window_size_from_content(content, insets);
            assert_eq!(window, Size::new(w, h));
            let geometry = window_geometry(window);
            assert_eq!(geometry.origin, Point::new(0.0, 0.0));
            assert_eq!(geometry.size, Size::new(w, h));
        }
    }

    /// 连续两次各 +60/+40 的缩放：缺口不累积（旧「外框在框外」语义每轮会少一层外框）。
    #[test]
    fn two_consecutive_resizes_do_not_accumulate_frame_gap() {
        let insets = ChromeInsets { left: 1.0, top: 28.0, right: 1.0, bottom: 1.0 };
        let mut window = Size::new(960.0, 600.0);
        for _ in 0..2 {
            let content = content_size_from_window(window, insets);
            assert_eq!(window_size_from_content(content, insets), window);
            window = Size::new(content.width + 60.0 + 2.0, content.height + 40.0 + 29.0);
        }
        assert_eq!(window, Size::new(1080.0, 680.0));
    }

    /// wlroots 回弹的 configure 就是主表面尺寸：再映射回去必须是不动点。
    #[test]
    fn echoed_surface_size_is_a_fixpoint() {
        let insets = ChromeInsets { left: 1.0, top: 28.0, right: 1.0, bottom: 1.0 };
        let mut window = Size::new(1020.0, 640.0);
        for _ in 0..3 {
            window = window_size_from_content(content_size_from_window(window, insets), insets);
        }
        assert_eq!(window, Size::new(1020.0, 640.0));
    }

    /// 服务端装饰 / 全屏：内缩为 0，内容 = 主表面（SSD 路径逐像素不变）。
    #[test]
    fn zero_insets_are_identity() {
        let window = Size::new(960.0, 600.0);
        assert_eq!(content_size_from_window(window, ChromeInsets::ZERO), window);
        assert_eq!(window_size_from_content(window, ChromeInsets::ZERO), window);
        assert_eq!(window_geometry(window), Rect::new(0.0, 0.0, 960.0, 600.0));
    }

    /// IME 光标矩形与弹层锚点：内容坐标 → 主表面坐标各加一个内缩量，且往返一致。
    #[test]
    fn ime_caret_and_popup_anchor_carry_the_inset() {
        let insets = ChromeInsets { left: 1.0, top: 28.0, right: 1.0, bottom: 1.0 };
        let caret = Rect::new(16.0, 166.0, 2.0, 20.0);
        assert_eq!(
            insets.to_window_rect(caret),
            Rect::new(17.0, 194.0, 2.0, 20.0),
            "IME set_cursor_rectangle 用主表面坐标"
        );
        let anchor = Point::new(220.0, 260.0);
        assert_eq!(insets.to_window_point(anchor), Point::new(221.0, 288.0), "xdg_popup 锚点同理");
        assert_eq!(insets.to_content(insets.to_window_point(anchor)), anchor);
    }

    #[test]
    fn never_returns_negative_content_size() {
        let content = content_size_from_window(Size::new(0.0, 10.0), ChromeInsets { left: 1.0, top: 28.0, right: 1.0, bottom: 1.0 });
        assert_eq!(content.width, 0.0);
        assert_eq!(content.height, 0.0);
    }
}
