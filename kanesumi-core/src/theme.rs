use crate::accent::{Accent, ColorScheme};
use crate::color::Color;
use crate::colors::MetroColors;
use crate::indicator::MetroIndication;
use crate::status::StatusColors;
use crate::tokens::Tokens;
use crate::typography::MetroTypography;

/// 主题容器 —— 单一渲染权威。参 SD §III。
///
/// 由 `(scheme, accent)` 唯一决定：**不存在「暗色写死一套、亮色另写一套」的两份常量**，
/// 因此不可能出现「改了 accent、某个控件忘了跟着变」。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct MetroTheme {
    /// 颜色方案（dark / light）。
    pub scheme: ColorScheme,
    /// 强调色全阶（配置真源为 Chorus）。
    pub accent: Accent,
    pub colors: MetroColors,
    /// 语义状态色（success / caution / critical / neutral）。
    ///
    /// 与 `accent` **正交**：换强调色不得改变「错误」的颜色（参 `status.rs` 的裁定）。
    pub status: StatusColors,
    pub typography: MetroTypography,
    pub tokens: Tokens,
    pub indication: MetroIndication,
    /// 弹层遮罩色（对话框 / 下拉）。
    ///
    /// 暗色：黑 70% 强压背景 —— Ether 的 `surface` 只比 `background` 亮一档，
    /// 若按 UWP dark 的白 60% 洗亮，背景反而比对话框更亮，视觉层次倒挂
    /// （参 CONTROL_SPEC §9 + VISUAL_ISSUES V9）。
    /// 亮色：白 60%（UWP light 的常规洗亮方向）。
    pub overlay_color: Color,
}

impl MetroTheme {
    /// 暗色方案。
    pub fn dark(accent: Accent) -> Self {
        let indication = MetroIndication::for_scheme(ColorScheme::Dark, accent);
        Self {
            scheme: ColorScheme::Dark,
            accent,
            colors: MetroColors::dark(accent),
            status: StatusColors::dark(),
            typography: MetroTypography::metro(),
            tokens: Tokens::ether(),
            indication,
            overlay_color: Color::BLACK.with_alpha(0.7),
        }
    }

    /// 亮色方案。
    pub fn light(accent: Accent) -> Self {
        let indication = MetroIndication::for_scheme(ColorScheme::Light, accent);
        Self {
            scheme: ColorScheme::Light,
            accent,
            colors: MetroColors::light(accent),
            status: StatusColors::light(),
            typography: MetroTypography::metro(),
            tokens: Tokens::ether(),
            indication,
            overlay_color: Color::WHITE.with_alpha(0.6),
        }
    }

    /// 按方案分派。
    pub fn for_scheme(scheme: ColorScheme, accent: Accent) -> Self {
        match scheme {
            ColorScheme::Dark => Self::dark(accent),
            ColorScheme::Light => Self::light(accent),
        }
    }

    /// 开启全局圆角：`radius_px` 为逻辑像素半径，`0` = 直角（默认）。
    ///
    /// 只改 `tokens.corner_radius`，所有读该令牌的控件（按钮 / 输入框 / 对话框 /
    /// 菜单 / 卡片 / 磁贴等）同步生效；结构性胶囊（Switch、进度条）不受影响。
    pub fn with_corner_radius(mut self, radius_px: u16) -> Self {
        self.tokens = self.tokens.with_corner_radius(radius_px);
        self
    }

    /// 兼容别名：旧调用点（`MetroTheme::ether_dark()`）= 暗色 + 默认 accent。
    pub fn ether_dark() -> Self {
        Self::dark(Accent::default())
    }

    /// 兼容别名：`MetroTheme::ether_light()` = 亮色 + 默认 accent。
    ///
    /// 库级缺省已改浅色（裁定参 `docs/CANON_VS_TEMPORARY.md` T20 附带），
    /// 显式深色仍走 [`MetroTheme::ether_dark`]。
    pub fn ether_light() -> Self {
        Self::light(Accent::default())
    }
}

impl Default for MetroTheme {
    fn default() -> Self {
        Self::light(Accent::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ether_light_is_default() {
        let t = MetroTheme::default();
        assert_eq!(t, MetroTheme::ether_light());
        assert_eq!(t.scheme, ColorScheme::Light);
        assert_eq!(t.colors.primary, MetroColors::light(Accent::default()).primary);
    }

    /// 主题自洽：colors 的强调令牌、indication 的焦点描边、theme.accent 必须同源。
    #[test]
    fn theme_accent_is_single_source() {
        let accent = Accent::parse("00897B");
        for scheme in [ColorScheme::Dark, ColorScheme::Light] {
            let t = MetroTheme::for_scheme(scheme, accent);
            assert_eq!(t.accent.base, accent.base);
            assert_eq!(t.colors.primary, accent.primary_for(scheme));
            assert_eq!(t.colors.focus_stroke, t.indication.focus_stroke);
            assert_eq!(t.indication.focus_stroke, accent.focus_for(scheme));
        }
    }

    /// 圆角默认关闭，显式开启后只改 tokens（不留第二处半径真源）。
    #[test]
    fn corner_radius_is_opt_in() {
        let base = MetroTheme::ether_dark();
        assert_eq!(base.tokens.corner_radius, crate::CornerRadius::Square);
        let round = base.with_corner_radius(8);
        assert_eq!(round.tokens.corner_radius, crate::CornerRadius::Rounded(8));
        assert_eq!(
            base.with_corner_radius(0).tokens.corner_radius,
            crate::CornerRadius::Square
        );
    }

    /// 深浅两态都可构造且前景方向相反 —— 这是「深浅兼容」的最小验收。
    #[test]
    fn both_schemes_are_usable() {
        let d = MetroTheme::dark(Accent::default());
        let l = MetroTheme::light(Accent::default());
        assert!(d.colors.background.relative_luminance() < 0.2);
        assert!(l.colors.background.relative_luminance() > 0.8);
        assert_ne!(d.overlay_color, l.overlay_color, "遮罩方向必须随方案翻转");
    }
}
