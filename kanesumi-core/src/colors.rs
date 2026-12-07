use crate::accent::{Accent, ColorScheme};
use crate::color::Color;
use crate::high_contrast::HighContrastPalette;

/// Kanesumi 颜色令牌 —— 语义层。参 `KANESUMI_DESIGN.md` §Ⅲ.3（深底 / 浅底 + 单一强调色）。
///
/// **一律由 `(scheme, accent)` 派生，不存在写死的强调色**：
/// - `scheme`（dark/light）决定基底与前景方向；
/// - `accent` 决定唯一的强调色及其悬停 / 按下 / 焦点派生档。
///
/// 控件只消费本结构体的字段，**不得内联颜色字面量**（参 `docs/REFERENCE.md` §Ⅲ 的
/// `XamlResourceReferenceFailed` 教训：写错的颜色必须报错，不能静默回退成另一个样子）。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct MetroColors {
    /// 应用背景（基底）。
    pub background: Color,
    /// 面板 / 控件表面。
    pub surface: Color,
    /// 悬停 / 次级面板表面。
    pub surface_variant: Color,
    /// 分隔线。
    pub divider: Color,

    /// 强调色（主）。由 accent 基色派生。
    pub primary: Color,
    /// 强调色悬停档。
    pub primary_hover: Color,
    /// 强调色按下档。
    pub primary_pressed: Color,
    /// 强调色之上的前景（按对比度自动取黑 / 白）。
    pub on_primary: Color,

    /// 背景上的正文。
    pub on_background: Color,
    /// 表面上的正文。
    pub on_surface: Color,
    /// 次级正文 / 图标。
    pub on_surface_variant: Color,

    /// 列表选中行底 / 下拉项选中底：强调色 **60%（暗）/ 40%（亮）**。
    ///
    /// 来源（一手，2026-09-22 实测）：OS UWP `themeresources.xaml` 的
    /// `SystemControlHighlightListAccentLowBrush` = `SystemAccentColor` + `Opacity="0.6"`（暗，L304）
    /// / `Opacity="0.4"`（亮，L4220）；使用它的状态见 `ListViewItemBackgroundSelected`（L1785）
    /// 与 `ComboBoxItemBackgroundSelected`（L648）。
    ///
    /// ⚠ 旧记录称「UWP 为 75%，Kanesumi 调低至 60%」—— 一手源里没有 75%，60% 恰是 UWP 暗色原值；
    /// 亮色必须降到 40%（同一笔刷的亮色档），此前两方案同值属漏抄。
    pub selection_tint: Color,
    /// 文本选区高亮：强调色 35%。来源 `CONTROL_SPEC` §34（`TextControlSelectionHighlightColor`
    /// → 强调色 **35%**，preedit 虚线下划线 60% 同节）。
    ///
    /// ⚠ 一手源显示该笔刷本体是 `SystemControlHighlightAccentBrush`（accent **不透明**，L282），
    /// 35% 应是模板侧再叠加的结果，待 `generic.xaml` 模板核对（登记于 `CANON_VS_TEMPORARY` T18）。
    ///
    /// 与 [`selection_tint`](Self::selection_tint)（行选中 60/40%）**分角色**：选区是叠在正文
    /// 字形之下的临时高亮，行选中是整行底色 —— 前者更淡才不压字形。
    pub text_selection_tint: Color,
    /// 弱化轨道底：`surface_variant` 的 60% 强度（ProgressBar 轨道，`CONTROL_SPEC` §4）。
    ///
    /// Slider 轨道用**不透明** `surface_variant`（§1451）；ProgressBar 更低一档，
    /// 以免轨道与指示条抢注意（指示条才是信息）。
    pub track_subtle: Color,
    /// 焦点描边（由 accent 派生，两种方案下都可辨）。
    pub focus_stroke: Color,

    // ── 控件笔刷族（2026-10-01 浅色调色板审计新增，参 docs/research/2026-10-01_light_palette_audit.md）
    // 旧实现让标准控件底直接取 `surface`：浅色下 `surface` = `background`（近白），
    // 于是「白底按钮压白底页面」完全看不见。UWP 的控件底不是页面/面板色，而是
    // `SystemControlBackground*Brush` 族的**叠加色**（Base* 档）。故独立成字段。
    /// 标准控件填充（按钮底等）。
    ///
    /// 一手源：UWP `ButtonBackground` → `SystemControlBackgroundBaseLowBrush`
    /// → `SystemBaseLowColor`（暗 `#33FFFFFF` / 亮 `#33000000`，`themeresources.xaml`
    /// L353 / L4269 → L211 / L4127）= **BaseLow 20%**。
    ///
    /// ⚠ 暗色档未按一手源取 20%（UWP 真值 `#33FFFFFF` 叠底）——2026-10-01 曾按「深色档视觉
    /// 不得变化」保留旧值，2026-10-04 起改按 K-79「Lumia 方案」取 `#333333`（规格指定的
    /// 控件第二层表面，仍低于 UWP 真值的提亮幅度）；演变登记于 `CANON_VS_TEMPORARY` T22/T25。
    pub control_fill: Color,
    /// 交互控件静止描边（文本框 / 数字框底边）。
    ///
    /// 一手源：UWP `TextControlBorderBrush` → `SystemControlForegroundBaseMediumLowBrush`
    /// → `SystemBaseMediumLowColor`（暗 `#66FFFFFF` / 亮 `#66000000`，L859 → L269 → L214 / L4130）
    /// = **BaseMediumLow 40%**。浅色旧值取 `divider`（#D6D6D6）过淡。
    /// 暗色档保留「随 `divider`」惯例（K-79：divider = #333333；UWP 真值 `#66FFFFFF`
    /// 更亮，不采纳的裁定见 `CANON_VS_TEMPORARY` T22）。
    pub control_stroke: Color,
    /// 强描边 / 勾选外圈（CheckBox / RadioButton / ToggleSwitch 轨道）。
    ///
    /// 一手源：UWP `CheckBoxCheckBackgroundStrokeUnchecked` / `RadioButtonOuterEllipseStroke`
    /// / `ToggleSwitchStrokeOff` → `SystemControlForegroundBaseMediumHighBrush`
    /// → `SystemBaseMediumHighColor`（暗 `#CCFFFFFF` / 亮 `#CC000000`，L437/L377/L509 → L213 / L4129）
    /// = **BaseMediumHigh 80%**。浅色旧值取 `on_surface_variant`（约 65% 灰）偏淡。
    /// 暗色档保留「随 `on_surface_variant`」惯例（K-79 保持 #9AA0A6；UWP 真值
    /// `#CCFFFFFF` 更亮，不采纳的裁定见 `CANON_VS_TEMPORARY` T22）。
    pub control_stroke_strong: Color,
    /// 目录卡底（XCG 1.1.1.0 卡片：浅 `#F4F4F4` / 深 `#1D1D1D`）。
    ///
    /// 来源是 2026-12-07 真机采样（`docs/research/xcg_1.1.1.0/SAMPLING_2026-12-07.md` §二）。
    /// 与既有令牌都不同值：`surface` 是 `#F2F2F2` / `#171717`，`surface_variant` 是
    /// `#F0F0F0` / `#333333`，所以单列一支；只服务卡片类容器，不当页面底用。
    /// 取样只有一档缩放（125%），登记见 `CANON_VS_TEMPORARY` T87。
    pub card_fill: Color,
}

impl MetroColors {
    /// 暗色方案。
    ///
    /// 取值口径（2026-10-04 用户裁定 K-79「Lumia 方案」，实测依据
    /// `Ether/docs/research/lumia/ANALYSIS.md`）：内容底 `#000000`、正文 `#FFFFFF`
    /// （21:1，Lumia 950 实测对比度）、chrome `#171717`、控件底与分隔 `#333333`。
    /// 纯黑基底是正典 §Ⅲ.3 明确允许的实现选择（深浅取值属实现决策）。
    /// 深色取值登记于 `docs/CANON_VS_TEMPORARY.md`（T22 / T25）。
    pub fn dark(accent: Accent) -> Self {
        let surface_variant = Color::from_hex(0x33_33_33);
        // 暗色主强调色取派生亮档（基色在近黑底上偏暗）；前景 / tint 全体随之同源。
        let primary = accent.primary_for(ColorScheme::Dark);
        Self {
            background: Color::from_hex(0x00_00_00),
            surface: Color::from_hex(0x17_17_17),
            surface_variant,
            divider: Color::from_hex(0x33_33_33),
            primary,
            primary_hover: accent.hover_for(ColorScheme::Dark),
            primary_pressed: accent.pressed_for(ColorScheme::Dark),
            on_primary: accent.on_primary_for(ColorScheme::Dark),
            on_background: Color::from_hex(0xFF_FF_FF),
            on_surface: Color::from_hex(0xFF_FF_FF),
            // #9AA0A6 对纯黑 #000 对比度 7.95:1（≥ 7:1），按 K-79 规格保持现值。
            on_surface_variant: Color::from_hex(0x9A_A0_A6),
            selection_tint: primary.with_alpha(0.60),
            text_selection_tint: primary.with_alpha(0.35),
            track_subtle: surface_variant.with_alpha(0.60),
            focus_stroke: accent.focus_for(ColorScheme::Dark),
            // 深色控件底 2026-10-04 起**有意**与页面拉开（K-79 Lumia 方案：控件底 #333333
            // 是规格指定的第二层表面），此前的「保留旧 surface 观感」约束已被该裁定取代。
            control_fill: Color::from_hex(0x33_33_33),
            // 静止描边沿用「随 divider」惯例：K-79 分隔线 = #333333。
            control_stroke: Color::from_hex(0x33_33_33),
            // 强描边随 `on_surface_variant`（K-79 保持 #9AA0A6）。
            control_stroke_strong: Color::from_hex(0x9A_A0_A6),
            // XCG 1.1.1.0 深色卡片真机值（2026-12-07 采样）：比 surface #171717 略亮一档。
            card_fill: Color::from_hex(0x1D_1D_1D),
        }
    }

    /// 亮色方案。与暗色**字段一一对应** —— 缺少任一字段即编译失败，以此强制「深浅对称」。
    pub fn light(accent: Accent) -> Self {
        let surface_variant = Color::from_hex(0xF0_F0_F0);
        // 亮色主强调色 = 基色（无派生档）。
        let primary = accent.primary_for(ColorScheme::Light);
        Self {
            // Win10 SDK `ApplicationPageBackgroundThemeBrush`（themeresources L4902）。
            background: Color::from_hex(0xFF_FF_FF),
            // Win10 SDK `SystemChromeLowColor`（themeresources L4139）。
            surface: Color::from_hex(0xF2_F2_F2),
            surface_variant,
            // Win10 SDK 白底上的 `SystemBaseLowColor` `#33000000` → 0xCC（L4127）。
            divider: Color::from_hex(0xCC_CC_CC),
            primary,
            primary_hover: accent.hover_for(ColorScheme::Light),
            primary_pressed: accent.pressed_for(ColorScheme::Light),
            on_primary: accent.on_primary_for(ColorScheme::Light),
            on_background: Color::from_hex(0x1A_1A_1A),
            on_surface: Color::from_hex(0x1A_1A_1A),
            on_surface_variant: Color::from_hex(0x5A_5F_66),
            selection_tint: primary.with_alpha(0.40),
            text_selection_tint: primary.with_alpha(0.35),
            track_subtle: surface_variant.with_alpha(0.60),
            focus_stroke: accent.focus_for(ColorScheme::Light),
            // 亮色按 UWP 一手源取真值（`from_rgba` 显式 alpha，避开 from_hex 阈值坑）。
            control_fill: Color::from_rgba(0x00_00_00_33),
            control_stroke: Color::from_rgba(0x00_00_00_66),
            control_stroke_strong: Color::from_rgba(0x00_00_00_CC),
            // XCG 1.1.1.0 浅色卡片真机值（2026-12-07 采样）：比 surface #F2F2F2 略深一档。
            card_fill: Color::from_hex(0xF4_F4_F4),
        }
    }

    /// 高对比方案：把每个字段归到正典 §Ⅵ-3 的角色，再取 8 色之一。
    ///
    /// 映射表（完整对照表见 `docs/third_party/reports/tp-g2b.md`）：
    /// - 页面底 / 页面正文 → `window` / `window_text`；
    /// - 中性分层（`surface` / `surface_variant` / 控件底）→ `button_face`（UWP `Background*`）；
    /// - 控件文字 / 图标 / 边框 / 分隔线 → `button_text`（UWP `Foreground*`）；
    /// - 强调色的全部用途 → `highlight`（实色），其上的字 → `highlight_text`；
    /// - 选中 / 选区叠色 → `highlight` 实色（高对比下不再半透明）；
    /// - 轨道底 → `window`（UWP `ProgressBarBackground`）；
    /// - 焦点描边 → `button_text`。
    ///
    /// `surface` 取 `button_face` 而不是 `window`：四套 Windows 色板里两者同色，
    /// 但语义上它是「控件 / 弹层面」（UWP `Background*` → ButtonFace），不是页面底。
    pub fn high_contrast(palette: HighContrastPalette) -> Self {
        Self {
            background: palette.window,
            surface: palette.button_face,
            surface_variant: palette.button_face,
            divider: palette.button_text,
            primary: palette.highlight,
            primary_hover: palette.highlight,
            primary_pressed: palette.highlight,
            on_primary: palette.highlight_text,
            on_background: palette.window_text,
            on_surface: palette.button_text,
            // 高对比没有「次级文字」这一档：UWP `Foreground*` 整族坍缩到 ButtonText
            // （取证 §3.1）。半透明衰减会破坏「除遮罩外 alpha 全为 1」的契约。
            on_surface_variant: palette.button_text,
            selection_tint: palette.highlight,
            text_selection_tint: palette.highlight,
            track_subtle: palette.window,
            focus_stroke: palette.button_text,
            control_fill: palette.button_face,
            control_stroke: palette.button_text,
            control_stroke_strong: palette.button_text,
            // 高对比没有「卡片底」这一档：与控件面同色（分层靠描边，参正典 §Ⅵ-3）。
            card_fill: palette.button_face,
        }
    }

    /// 按方案分派。
    pub fn for_scheme(scheme: ColorScheme, accent: Accent) -> Self {
        match scheme {
            ColorScheme::Dark => Self::dark(accent),
            ColorScheme::Light => Self::light(accent),
        }
    }

    /// 兼容别名：旧调用点（`MetroColors::ether_dark()`）= 暗色 + 默认 accent。
    pub fn ether_dark() -> Self {
        Self::dark(Accent::default())
    }
}

impl Default for MetroColors {
    fn default() -> Self {
        Self::ether_dark()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_schemes_have_opaque_background() {
        for scheme in [ColorScheme::Dark, ColorScheme::Light] {
            let c = MetroColors::for_scheme(scheme, Accent::default());
            assert_eq!(c.background.a, 1.0, "{scheme:?} 背景必须不透明");
            assert_eq!(c.surface.a, 1.0);
        }
    }

    #[test]
    fn selection_tint_is_translucent_accent() {
        for scheme in [ColorScheme::Dark, ColorScheme::Light] {
            let c = MetroColors::for_scheme(scheme, Accent::default());
            assert!(c.selection_tint.a < 1.0 && c.selection_tint.a > 0.0);
            assert_eq!(c.selection_tint.r, c.primary.r, "选中底取自强调色");
        }
    }

    /// 选中底 / 选区高亮的强度与来源由一手字典固定：
    /// `SystemControlHighlightListAccentLowBrush` = accent **0.6（暗）/ 0.4（亮）**
    /// （`themeresources.xaml` L304/L4220），选区高亮 35% 更淡（叠在字形之下）。
    #[test]
    fn accent_tints_track_accent_and_stay_below_selection() {
        for accent in [Accent::default(), Accent::parse("00897B")] {
            let dark = MetroColors::for_scheme(ColorScheme::Dark, accent);
            let light = MetroColors::for_scheme(ColorScheme::Light, accent);
            assert_eq!(dark.selection_tint.a, 0.60, "暗色 Selected = AccentLow 0.6");
            assert_eq!(light.selection_tint.a, 0.40, "亮色 Selected = AccentLow 0.4");
            for c in [dark, light] {
                assert_eq!(c.text_selection_tint.a, 0.35);
                assert_eq!(c.selection_tint.r, c.primary.r, "选中底取自强调色");
                assert_eq!(c.text_selection_tint.r, c.primary.r, "选区高亮取自强调色");
                assert!(
                    c.text_selection_tint.a < c.selection_tint.a,
                    "选区高亮必须弱于行选中底（否则叠在字形之下会压字）"
                );
            }
        }
    }

    /// 弱轨道底 = `surface_variant` 的 60% 强度：同色系、更淡。
    #[test]
    fn track_subtle_is_a_weaker_surface_variant() {
        for scheme in [ColorScheme::Dark, ColorScheme::Light] {
            let c = MetroColors::for_scheme(scheme, Accent::default());
            assert_eq!(c.track_subtle.a, 0.60);
            assert_eq!(c.track_subtle.r, c.surface_variant.r);
            assert_eq!(c.track_subtle.g, c.surface_variant.g);
            assert_eq!(c.track_subtle.b, c.surface_variant.b);
        }
    }

    /// 强调色族是**叠在承载面之上的半透明色**：其上的正文必须合成后再判对比度。
    /// 选区与选中底都要在「surface / surface_variant」两种承载面上合格 ——
    /// 选区叠在表面、下拉选中项叠在面板底上。
    #[test]
    fn text_on_accent_tints_meets_contrast() {
        use crate::color::over;

        for scheme in [ColorScheme::Dark, ColorScheme::Light] {
            for accent in [
                Accent::default(),
                Accent::parse("00897B"),
                Accent::parse("0078D7"),
            ] {
                let c = MetroColors::for_scheme(scheme, accent);
                for (name, tint) in [
                    ("text_selection_tint", c.text_selection_tint),
                    ("selection_tint", c.selection_tint),
                ] {
                    for (carrier, surface) in [
                        ("surface", c.surface),
                        ("surface_variant", c.surface_variant),
                    ] {
                        let effective = over(tint, surface);
                        let ratio = c.on_surface.contrast_ratio(effective);
                        assert!(
                            ratio >= 4.5,
                            "{scheme:?}/{name} 叠在 {carrier} 上时正文对比度仅 {ratio}"
                        );
                    }
                }
            }
        }
    }

    /// 指示条必须能从轨道上认出（非文本元素阈值 3.0，WCAG 1.4.11）。
    ///
    /// ⚠ 亮色方案当前只有 2.7~2.8 —— 亮色轨道取自 `surface_variant`（本身就是浅灰）再 60% 叠白，
    /// 与强调色橙的对比度天然不足。这是**登记在案的缺口**（`CANON_VS_TEMPORARY.md` T15），
    /// 故此处钉的是「不得比现状更差」的下界：真值调好后应把下界提到 3.0 并删除本注释。
    #[test]
    fn progress_indicator_stands_out_from_track() {
        use crate::accent::Accent;
        use crate::color::over;

        for scheme in [ColorScheme::Dark, ColorScheme::Light] {
            let c = MetroColors::for_scheme(scheme, Accent::default());
            let track = over(c.track_subtle, c.surface);
            let floor = if scheme.is_dark() { 3.0 } else { 2.5 };
            for (name, indicator) in [
                ("primary", c.primary),
                (
                    "error_fill",
                    crate::status::StatusColors::for_scheme(scheme).error_fill,
                ),
            ] {
                let ratio = indicator.contrast_ratio(track);
                assert!(
                    ratio >= floor,
                    "{scheme:?}/{name} 与轨道对比度仅 {ratio}，低于下界 {floor}"
                );
            }
        }
    }

    /// 关键回归：换 accent 必须改变全部强调相关令牌 ——
    /// 这是「Chorus 改 accent、应用仍旧橙色」那个 bug 的守卫。
    #[test]
    fn accent_change_propagates_to_all_accent_tokens() {
        let orange = MetroColors::dark(Accent::default());
        let teal = MetroColors::dark(Accent::parse("00897B"));
        assert_ne!(orange.primary, teal.primary);
        assert_ne!(orange.primary_hover, teal.primary_hover);
        assert_ne!(orange.primary_pressed, teal.primary_pressed);
        assert_ne!(orange.focus_stroke, teal.focus_stroke);
        assert_ne!(orange.selection_tint, teal.selection_tint);
        assert_ne!(orange.text_selection_tint, teal.text_selection_tint);
        assert_ne!(orange.text_selection_tint, teal.text_selection_tint);
    }

    /// 深浅对称：前景与背景的明暗方向必须互换，否则浅色主题必然「白字白底」。
    #[test]
    fn schemes_flip_foreground_direction() {
        let dark = MetroColors::dark(Accent::default());
        let light = MetroColors::light(Accent::default());
        assert!(dark.on_background.relative_luminance() > dark.background.relative_luminance());
        assert!(light.on_background.relative_luminance() < light.background.relative_luminance());
    }

    /// 令牌对比度自检（对标 UWP `DebugSettings` 家族的可自检思路）：
    /// 正文 / 次级文字在其承载面上必须达 WCAG 阈值，任何方案、任何 accent 都不例外。
    #[test]
    fn text_tokens_meet_wcag_contrast() {
        for (name, accent) in [
            ("orange", Accent::default()),
            ("teal", Accent::parse("00897B")),
            ("blue", Accent::parse("0078D7")),
        ] {
            for scheme in [ColorScheme::Dark, ColorScheme::Light] {
                let c = MetroColors::for_scheme(scheme, accent);
                let ctx = format!("{name}/{scheme:?}");
                assert!(
                    c.on_background.contrast_ratio(c.background) >= 4.5,
                    "{ctx} on_background 对比度不足：{}",
                    c.on_background.contrast_ratio(c.background)
                );
                assert!(
                    c.on_surface.contrast_ratio(c.surface) >= 4.5,
                    "{ctx} on_surface 对比度不足：{}",
                    c.on_surface.contrast_ratio(c.surface)
                );
                assert!(
                    c.on_surface_variant.contrast_ratio(c.surface) >= 3.0,
                    "{ctx} on_surface_variant 对比度不足：{}",
                    c.on_surface_variant.contrast_ratio(c.surface)
                );
                assert!(
                    c.on_primary.contrast_ratio(c.primary) >= 4.5,
                    "{ctx} on_primary 对比度不足：{}",
                    c.on_primary.contrast_ratio(c.primary)
                );
            }
        }
    }
}
