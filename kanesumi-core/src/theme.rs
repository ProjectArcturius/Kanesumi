use crate::accent::{Accent, ColorScheme};
use crate::color::Color;
use crate::colors::MetroColors;
use crate::high_contrast::HighContrastPalette;
use crate::indicator::MetroIndication;
use crate::status::StatusColors;
use crate::tokens::Tokens;
use crate::typography::MetroTypography;

/// 主题容器 —— 单一渲染权威。参 SD §III。
///
/// 由 `(scheme, accent)` 唯一决定：**不存在「暗色写死一套、亮色另写一套」的两份常量**，
/// 因此不可能出现「改了 accent、某个控件忘了跟着变」。
///
/// 高对比是深浅之外的**第三种方案**（正典 §Ⅵ-1），由 [`MetroTheme::high_contrast`] 构造；
/// `scheme` 仍是 dark / light 之一，`high_contrast` 字段标记色板来源。`ColorScheme`
/// **不新增变体** —— 它没有 `#[non_exhaustive]`，加变体会打破 Ether 的穷举 match。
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
    /// 高对比色板。`None` = 普通深浅方案；`Some` = 高对比（第三种方案）。
    pub high_contrast: Option<HighContrastPalette>,
    /// 弹层遮罩色（对话框 / 下拉）。
    ///
    /// 暗色：黑 70% 强压背景 —— Ether 的 `surface` 只比 `background` 亮一档，
    /// 若按 UWP dark 的白 60% 洗亮，背景反而比对话框更亮，视觉层次倒挂
    /// （参 CONTROL_SPEC §9 + VISUAL_ISSUES V9）。
    /// 亮色：白 60%（UWP light 的常规洗亮方向）。
    pub overlay_color: Color,
}

/// HostBackdrop 窗口画刷（Win10 `SystemControlAcrylicWindowBrush`，SDK 10.0.26100）。
///
/// tint 是合成器材质的着色，fallback 是能力不可用 / 关闭透明效果时的纯色。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct HostBackdropBrush {
    pub tint: Color,
    pub tint_opacity: f32,
    pub fallback: Color,
}

impl MetroTheme {
    /// 窗口背后实时模糊（HostBackdrop）的取值。参 `docs/ACRYLIC_RECIPE.md`。
    ///
    /// SDK `Generic/themeresources.xaml` `SystemControlAcrylicWindowBrush`：tint ChromeAltHigh、
    /// TintOpacity 0.6；用户 2026-12-05 裁定取 0.8（身后纯白时暗色白字约 9:1），
    /// fallback 取 ChromeMedium。
    pub fn host_backdrop_brush(&self) -> HostBackdropBrush {
        match self.scheme {
            ColorScheme::Dark => HostBackdropBrush {
                tint: Color::from_hex(0x1C1C1C),
                tint_opacity: 0.8,
                fallback: Color::from_hex(0x1F1F1F),
            },
            ColorScheme::Light => HostBackdropBrush {
                tint: Color::from_hex(0xFFFFFF),
                tint_opacity: 0.8,
                fallback: Color::from_hex(0xE6E6E6),
            },
        }
    }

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
            high_contrast: None,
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
            high_contrast: None,
            overlay_color: Color::WHITE.with_alpha(0.6),
        }
    }

    /// 高对比方案（正典 §Ⅵ）。`palette` 决定 8 个系统色的取值，默认 `HC_BLACK`。
    ///
    /// 强调色仍传 `Accent::default()`：高对比下强调色的**全部用途**都被 `highlight`
    /// 取代（取证 §3.1 `HighlightAccent` → Highlight），`accent` 字段只为类型自洽保留。
    /// 遮罩 = `Window × 0.6`（正典 §Ⅵ-4 弹层；唯一允许的半透明例外）。
    pub fn high_contrast(palette: HighContrastPalette) -> Self {
        let scheme = palette.scheme();
        Self {
            scheme,
            accent: Accent::default(),
            colors: MetroColors::high_contrast(palette),
            status: StatusColors::high_contrast(palette),
            typography: MetroTypography::metro(),
            tokens: Tokens::ether(),
            indication: MetroIndication::high_contrast(palette),
            high_contrast: Some(palette),
            overlay_color: palette.window.with_alpha(0.6),
        }
    }

    /// 是否高对比方案（第三种方案的可查询标记）。
    pub fn is_high_contrast(&self) -> bool {
        self.high_contrast.is_some()
    }

    /// 当前高对比色板；普通方案返回 `None`。
    pub fn high_contrast_palette(&self) -> Option<HighContrastPalette> {
        self.high_contrast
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

    /// 高对比主题：8 色按正典 §Ⅵ-3 角色表填进既有令牌，标记可查询，
    /// 并且除遮罩（Window × 0.6）外没有半透明色。
    #[test]
    fn high_contrast_theme_maps_roles() {
        let p = crate::HighContrastPalette::HC_BLACK;
        let t = MetroTheme::high_contrast(p);
        assert!(t.is_high_contrast());
        assert_eq!(t.high_contrast_palette(), Some(p));
        assert_eq!(t.scheme, ColorScheme::Dark, "黑底色板归暗色路径");
        let c = t.colors;
        assert_eq!((c.background, c.surface, c.control_fill), (p.window, p.button_face, p.button_face));
        assert_eq!((c.on_background, c.on_surface), (p.window_text, p.button_text));
        assert_eq!((c.primary, c.primary_hover, c.primary_pressed), (p.highlight, p.highlight, p.highlight));
        assert_eq!(c.on_primary, p.highlight_text);
        assert_eq!((c.selection_tint, c.text_selection_tint), (p.highlight, p.highlight));
        assert_eq!((c.control_stroke, c.control_stroke_strong, c.divider), (p.button_text, p.button_text, p.button_text));
        assert_eq!(t.status.error_fill, p.hotlight);
        assert_eq!(t.overlay_color, p.window.with_alpha(0.6));
        for (name, color) in [
            ("background", c.background), ("surface", c.surface), ("divider", c.divider),
            ("primary", c.primary), ("on_primary", c.on_primary), ("on_surface", c.on_surface),
            ("selection_tint", c.selection_tint), ("track_subtle", c.track_subtle),
            ("control_fill", c.control_fill), ("focus_stroke", c.focus_stroke),
        ] {
            assert_eq!(color.a, 1.0, "高对比 {name} 必须是实色");
        }
        assert_eq!(t.indication.hover_tint, p.highlight, "交互叠色改实色");
        assert_eq!(t.indication.disabled_opacity, 1.0);
    }

    /// 普通方案必须保持 `high_contrast = None`：不能让高对比成为「另一套深浅」。
    #[test]
    fn normal_themes_are_not_high_contrast() {
        for t in [MetroTheme::dark(Accent::default()), MetroTheme::light(Accent::default())] {
            assert!(!t.is_high_contrast());
            assert_eq!(t.high_contrast_palette(), None);
        }
    }


    #[test]
    fn host_backdrop_brush_matches_sdk_values() {
        let dark = MetroTheme::ether_dark().host_backdrop_brush();
        assert_eq!(dark.tint, Color::from_hex(0x1C1C1C));
        assert_eq!(dark.fallback, Color::from_hex(0x1F1F1F));
        assert!((dark.tint_opacity - 0.8).abs() < 1e-6);

        let light = MetroTheme::ether_light().host_backdrop_brush();
        assert_eq!(light.tint, Color::WHITE);
        assert_eq!(light.fallback, Color::from_hex(0xE6E6E6));
        assert!((light.tint_opacity - 0.8).abs() < 1e-6);
    }
}
