// appearance.rs —— 结构外观层。参 docs/APPEARANCE.md §一 / §二。
//
// 这一层只回答「控件与窗口长什么样」：几何、材质、图标来源、密度。它不改变控件的
// 状态机、量测、命中与无障碍语义。平台偏好（深浅 / 强调色 / 对比 / 减少动效）仍由
// `kanesumi-platform::settings::Appearance` 解析，本模块只提供可选的 `AppearancePack`。

use crate::{Accent, ColorScheme, CornerRadius, MetroTheme};

/// 外观包标识。`Win10` 是 Kanesumi 主线；`Win11` 是可选项；`Adwaita` / `Breeze` 是宿主外观。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum AppearanceId {
    /// Kanesumi 主线：Win10 / UWP 直角语言。
    #[default]
    Win10,
    /// 可选：Win11 圆角 + Mica；数值待实机标定。
    Win11,
    /// GNOME / Adwaita 宿主外观（第一阶段只换装饰模式与图标来源）。
    Adwaita,
    /// KDE / Plasma / Breeze 宿主外观（同上）。
    Breeze,
}

impl AppearanceId {
    /// 稳定性字符串（环境变量、截图旁注、诊断用）。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Win10 => "win10",
            Self::Win11 => "win11",
            Self::Adwaita => "adwaita",
            Self::Breeze => "breeze",
        }
    }

    /// 解析 `KANESUMI_APPEARANCE` 的值；未知值返回 `None`，由调用方回落。
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "win10" | "win-10" | "windows10" | "windows-10" => Some(Self::Win10),
            "win11" | "win-11" | "windows11" | "windows-11" => Some(Self::Win11),
            "adwaita" | "gnome" | "gnome-shell" => Some(Self::Adwaita),
            "breeze" | "kde" | "plasma" => Some(Self::Breeze),
            _ => None,
        }
    }
}

/// 窗口装饰由谁画。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DecorationMode {
    /// 客户端自绘（CSD）：标题栏、按钮、边框都进主表面。
    Client,
    /// 服务端 / 合成器装饰（SSD）：客户端不画标题栏，装饰由宿主负责。
    Server,
}

/// 窗口背景材质。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Backdrop {
    /// 实色。
    Solid,
    /// Win10 亚克力：模糊 + 主题着色 + 细颗粒。
    Acrylic,
    /// Win11 Mica：取桌面壁纸色调，不做强模糊。
    Mica,
}

/// 图标来源。截图与 CI 必须钉 `NamedTheme` 或 `Bundled`，不得读 ambient 会话。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum IconSource {
    /// 当前 freedesktop 图标主题；`IconLookup` 负责「声明主题失效 → 本机回退」。
    HostTheme,
    /// 钉住一个已安装的主题名（截图 / CI / 宿主原生外观）。
    NamedTheme(&'static str),
    /// 自带单色字形；缺失名回落宿主，不画占位图。
    Bundled,
}

/// 密度档。`Compact` 只缩间距与行高，不改字号；第一阶段只落字段。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Density {
    #[default]
    Default,
    Compact,
}

/// 窗口外观：标题栏、标题按钮、边框、窗口圆角、背景材质。
///
/// 与控件外观分开：Linux 上装饰可能归 KWin / Mutter，控件仍是 Kanesumi 的；
/// Windows 上 WinUI 两者都画。参 docs/APPEARANCE.md §一。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct WindowAppearance {
    pub decoration: DecorationMode,
    pub backdrop: Backdrop,
    /// 标题栏高（逻辑 pt）；`Server` 模式为 0。
    pub titlebar_h: f32,
    /// 标题按钮宽（逻辑 pt）。
    pub caption_w: f32,
    /// 标题按钮高（逻辑 pt）。
    pub caption_h: f32,
    /// 标题文字左内边距。
    pub title_pad_left: f32,
    /// 窗口圆角；`Server` 模式由宿主决定，客户端不消费。
    pub corner_radius: CornerRadius,
    /// 自绘边线粗（逻辑 pt）；0 = 不画。
    pub border: f32,
}

/// 一份结构外观包：窗口外观 + 控件几何 + 图标来源 + 密度。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct AppearancePack {
    pub id: AppearanceId,
    pub window: WindowAppearance,
    pub icon_source: IconSource,
    /// 控件统一圆角（逻辑 px）。Win10 = 0；Win11 = 4（参考）。
    pub control_radius_px: u16,
    pub density: Density,
}

impl AppearancePack {
    /// Win10 / UWP 主线（定夺值，来自 Ether `compositor/src/config.rs` 与 CONTROL_SPEC §56）。
    pub const fn win10() -> Self {
        Self {
            id: AppearanceId::Win10,
            window: WindowAppearance {
                decoration: DecorationMode::Client,
                backdrop: Backdrop::Acrylic,
                titlebar_h: 28.0,
                caption_w: 44.0,
                caption_h: 28.0,
                title_pad_left: 12.0,
                corner_radius: CornerRadius::Square,
                border: 1.0,
            },
            icon_source: IconSource::HostTheme,
            control_radius_px: 0,
            density: Density::Default,
        }
    }

    /// Win11 可选包。数值是参考，实机量到后改这里并登记。
    pub const fn win11() -> Self {
        Self {
            id: AppearanceId::Win11,
            window: WindowAppearance {
                decoration: DecorationMode::Client,
                backdrop: Backdrop::Mica,
                titlebar_h: 32.0,
                caption_w: 46.0,
                caption_h: 32.0,
                title_pad_left: 16.0,
                corner_radius: CornerRadius::Rounded(8),
                border: 0.0,
            },
            icon_source: IconSource::HostTheme,
            control_radius_px: 4,
            density: Density::Default,
        }
    }

    /// GNOME / Adwaita 宿主外观。第一阶段把装饰交给宿主，控件仍按 Kanesumi 口径。
    pub const fn adwaita() -> Self {
        Self::delegated(AppearanceId::Adwaita)
    }

    /// KDE / Plasma / Breeze 宿主外观（同上）。
    pub const fn breeze() -> Self {
        Self::delegated(AppearanceId::Breeze)
    }

    /// 宿主装饰包的共同形状：客户端不画标题栏 / 边框，背景实色，图标取宿主主题。
    const fn delegated(id: AppearanceId) -> Self {
        Self {
            id,
            window: WindowAppearance {
                decoration: DecorationMode::Server,
                backdrop: Backdrop::Solid,
                titlebar_h: 0.0,
                caption_w: 0.0,
                caption_h: 0.0,
                title_pad_left: 0.0,
                corner_radius: CornerRadius::Square,
                border: 0.0,
            },
            icon_source: IconSource::HostTheme,
            control_radius_px: 0,
            density: Density::Default,
        }
    }

    /// 按标识取包。
    pub const fn for_id(id: AppearanceId) -> Self {
        match id {
            AppearanceId::Win10 => Self::win10(),
            AppearanceId::Win11 => Self::win11(),
            AppearanceId::Adwaita => Self::adwaita(),
            AppearanceId::Breeze => Self::breeze(),
        }
    }

    /// 把结构外观应用到已解析主题：只改控件圆角，不改颜色、排版或指示。
    ///
    /// 高对比下强制直角（正典 §Ⅵ）：高对比是契约，任何包都不能把圆角带进来。
    pub fn apply(self, theme: MetroTheme) -> MetroTheme {
        if theme.is_high_contrast() {
            theme.with_corner_radius(0)
        } else {
            theme.with_corner_radius(self.control_radius_px)
        }
    }

    /// 按方案 / 强调色解析主题后再应用结构外观。
    pub fn theme_for(self, scheme: ColorScheme, accent: Accent) -> MetroTheme {
        self.apply(MetroTheme::for_scheme(scheme, accent))
    }
}

impl Default for AppearancePack {
    fn default() -> Self {
        Self::win10()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::HighContrastPalette;

    #[test]
    fn win10_pack_matches_measured_chrome() {
        let pack = AppearancePack::win10();
        let w = pack.window;
        assert_eq!(pack.id, AppearanceId::Win10);
        assert_eq!(w.decoration, DecorationMode::Client);
        assert_eq!(w.backdrop, Backdrop::Acrylic);
        assert_eq!(
            (w.titlebar_h, w.caption_w, w.caption_h, w.title_pad_left),
            (28.0, 44.0, 28.0, 12.0)
        );
        assert_eq!(w.corner_radius, CornerRadius::Square);
        assert_eq!(pack.control_radius_px, 0);
    }

    #[test]
    fn win11_pack_is_opt_in_and_rounded() {
        let pack = AppearancePack::win11();
        let w = pack.window;
        assert_eq!(pack.id, AppearanceId::Win11);
        assert_eq!(w.backdrop, Backdrop::Mica);
        assert_eq!(
            (w.titlebar_h, w.caption_w, w.caption_h, w.title_pad_left),
            (32.0, 46.0, 32.0, 16.0)
        );
        assert_eq!(w.corner_radius, CornerRadius::Rounded(8));
        assert_eq!(pack.control_radius_px, 4);
    }

    #[test]
    fn host_packs_delegate_decoration() {
        for pack in [AppearancePack::adwaita(), AppearancePack::breeze()] {
            let w = pack.window;
            assert_eq!(w.decoration, DecorationMode::Server);
            assert_eq!(w.backdrop, Backdrop::Solid);
            assert_eq!(
                (w.titlebar_h, w.caption_w, w.caption_h, w.title_pad_left, w.border),
                (0.0, 0.0, 0.0, 0.0, 0.0)
            );
            assert_eq!(pack.icon_source, IconSource::HostTheme);
        }
    }

    #[test]
    fn appearance_apply_sets_control_radius_but_keeps_colors() {
        let theme = MetroTheme::ether_dark();
        let rounded = AppearancePack::win11().apply(theme);
        assert_eq!(rounded.tokens.corner_radius, CornerRadius::Rounded(4));
        assert_eq!(rounded.colors.background, theme.colors.background);
        assert_eq!(rounded.scheme, theme.scheme);

        let square = AppearancePack::win10().apply(theme);
        assert_eq!(square.tokens.corner_radius, CornerRadius::Square);
    }

    #[test]
    fn high_contrast_forces_square_corners() {
        let hc = MetroTheme::high_contrast(HighContrastPalette::HC_BLACK);
        let rounded = AppearancePack::win11().apply(hc);
        assert_eq!(rounded.tokens.corner_radius, CornerRadius::Square);
    }

    #[test]
    fn appearance_id_parse_and_for_id_round_trip() {
        for id in [
            AppearanceId::Win10,
            AppearanceId::Win11,
            AppearanceId::Adwaita,
            AppearanceId::Breeze,
        ] {
            assert_eq!(AppearanceId::parse(id.as_str()), Some(id));
            assert_eq!(AppearancePack::for_id(id).id, id);
        }
        assert_eq!(AppearanceId::parse("KDE"), Some(AppearanceId::Breeze));
        assert_eq!(AppearanceId::parse("GNOME"), Some(AppearanceId::Adwaita));
        assert_eq!(AppearanceId::parse("nonsense"), None);
        assert_eq!(AppearanceId::default(), AppearanceId::Win10);
    }
}
