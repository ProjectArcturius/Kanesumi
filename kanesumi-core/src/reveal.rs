//! Reveal 光（Fluent 1）的颜色令牌 —— 暗 / 亮 / 高对比三套。
//!
//! 数值出处：`docs/research/reveal/README.md` §八（一手源
//! `Materials/Reveal/RevealBrush_rs2_themeresources_v1.xaml`，WinUI 2.x，commit `ac13413`）。
//! 这里只放**颜色**；光源几何与状态机分别在 `kanesumi-canvas::reveal` 与 harness。
//!
//! 为什么亮色不是「同一份白」：源里亮色主题字典给的是黑系（`#2E000000` 等），
//! 且边框矩阵反相（`RevealBrush.cpp:684`）。第一版取证把两套当同值，已按源更正
//! （参 README §八 的「不能把暗值当两套共用」）。
//!
//! 为什么高对比 `enabled=false`：HC 主题字典把 Reveal 刷整体换成 `SolidColorBrush`
//! （`RevealBrush_rs2_themeresources_v1.xaml:710-909`），没有 RevealBrush 也就没有光。

use crate::color::Color;
use crate::theme::MetroTheme;

/// Reveal 的基础叠色层。控件按状态选用哪一层由 rl-2 决定；
/// 本结构只保证「层 → 颜色」与源一致。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct RevealPalette {
    /// 高对比 / 透明效果关闭时直接关光（任务书 §三-3）。
    pub enabled: bool,
    /// 锥色。源里内 / 外锥色都是白（`RevealHoverLight.cpp:42-43`）。
    /// 亮主题的「反相」只作用于边框（`invert_border`）；底光仍用白光叠在主题的
    /// 深色底上，不要拿黑光去画亮主题的 hover 底（截图夹具里的单色近似仅用于演示边框）。
    pub light: Color,
    /// `SystemRevealListLowColor`：列表行悬停（白 9.4% / 黑 9%）。
    pub overlay_list_low: Color,
    /// `SystemRevealListMediumColor`：列表行按下（白 18.8% / 黑 18%）。
    pub overlay_list_medium: Color,
    /// `SystemRevealBaseLowColor`：按钮底（白 18.8% / 黑 18%）。
    pub overlay_base_low: Color,
    /// `SystemRevealBaseMediumLowColor`：按钮按下 / 边框悬停（白 38% / 黑 38%）。
    pub overlay_base_medium_low: Color,
    /// 回退纯色：`SystemListLowColor`。
    pub fallback_list_low: Color,
    /// 回退纯色：`SystemListMediumColor`。
    pub fallback_list_medium: Color,
    /// 回退纯色：`SystemBaseLowColor`。
    pub fallback_base_low: Color,
    /// 回退纯色：`SystemBaseMediumLowColor`。
    pub fallback_base_medium_low: Color,
    /// 亮主题的边框光把「提亮」改成「压暗」（源里的反相矩阵）。
    pub invert_border: bool,
}

impl RevealPalette {
    /// 暗色：`RevealBrush_rs2_themeresources_v1.xaml:32-49`。
    pub const DARK: Self = Self {
        enabled: true,
        light: Color::rgb(1.0, 1.0, 1.0),
        overlay_list_low: Color::new(1.0, 1.0, 1.0, 24.0 / 255.0),
        overlay_list_medium: Color::new(1.0, 1.0, 1.0, 48.0 / 255.0),
        overlay_base_low: Color::new(1.0, 1.0, 1.0, 48.0 / 255.0),
        overlay_base_medium_low: Color::new(1.0, 1.0, 1.0, 97.0 / 255.0),
        fallback_list_low: Color::new(1.0, 1.0, 1.0, 25.0 / 255.0),
        fallback_list_medium: Color::new(1.0, 1.0, 1.0, 51.0 / 255.0),
        fallback_base_low: Color::new(1.0, 1.0, 1.0, 51.0 / 255.0),
        fallback_base_medium_low: Color::new(1.0, 1.0, 1.0, 102.0 / 255.0),
        invert_border: false,
    };

    /// 亮色：同一文件 `:381-398`；回退取 OS `System*Color`（黑系）。
    pub const LIGHT: Self = Self {
        enabled: true,
        light: Color::rgb(1.0, 1.0, 1.0),
        overlay_list_low: Color::new(0.0, 0.0, 0.0, 23.0 / 255.0),
        overlay_list_medium: Color::new(0.0, 0.0, 0.0, 46.0 / 255.0),
        overlay_base_low: Color::new(0.0, 0.0, 0.0, 46.0 / 255.0),
        overlay_base_medium_low: Color::new(0.0, 0.0, 0.0, 97.0 / 255.0),
        fallback_list_low: Color::new(0.0, 0.0, 0.0, 25.0 / 255.0),
        fallback_list_medium: Color::new(0.0, 0.0, 0.0, 51.0 / 255.0),
        fallback_base_low: Color::new(0.0, 0.0, 0.0, 51.0 / 255.0),
        fallback_base_medium_low: Color::new(0.0, 0.0, 0.0, 102.0 / 255.0),
        invert_border: true,
    };

    /// 高对比：没有 Reveal 刷（`…:710-909` 全是 `SolidColorBrush`），因此关光。
    /// 颜色字段保留系统色语义的替身，调用方应在 `enabled=false` 时**不画光**。
    pub const HIGH_CONTRAST: Self = Self {
        enabled: false,
        light: Color::rgb(1.0, 1.0, 1.0),
        overlay_list_low: Color::new(1.0, 1.0, 1.0, 25.0 / 255.0),
        overlay_list_medium: Color::new(1.0, 1.0, 1.0, 51.0 / 255.0),
        overlay_base_low: Color::new(1.0, 1.0, 1.0, 51.0 / 255.0),
        overlay_base_medium_low: Color::new(1.0, 1.0, 1.0, 102.0 / 255.0),
        fallback_list_low: Color::new(1.0, 1.0, 1.0, 25.0 / 255.0),
        fallback_list_medium: Color::new(1.0, 1.0, 1.0, 51.0 / 255.0),
        fallback_base_low: Color::new(1.0, 1.0, 1.0, 51.0 / 255.0),
        fallback_base_medium_low: Color::new(1.0, 1.0, 1.0, 102.0 / 255.0),
        invert_border: false,
    };

    /// 按主题取一档：高对比优先（HC 下 `scheme` 仍有值，但 `high_contrast.is_some()` 才是第三种方案）。
    pub fn for_theme(theme: &MetroTheme) -> Self {
        if theme.high_contrast.is_some() {
            return Self::HIGH_CONTRAST;
        }
        match theme.scheme {
            crate::accent::ColorScheme::Dark => Self::DARK,
            crate::accent::ColorScheme::Light => Self::LIGHT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accent::Accent;
    use crate::high_contrast::HighContrastPalette;

    #[test]
    fn theme_picks_dark_and_light() {
        let dark = MetroTheme::dark(Accent::default());
        let light = MetroTheme::light(Accent::default());
        assert_eq!(RevealPalette::for_theme(&dark), RevealPalette::DARK);
        assert_eq!(RevealPalette::for_theme(&light), RevealPalette::LIGHT);
        assert!(RevealPalette::for_theme(&light).invert_border);
        assert!(!RevealPalette::for_theme(&dark).invert_border);
    }

    #[test]
    fn high_contrast_disables_reveal() {
        let hc = MetroTheme::high_contrast(HighContrastPalette::HC_BLACK);
        let p = RevealPalette::for_theme(&hc);
        assert!(!p.enabled, "HC 主题字典把 Reveal 刷换成纯色，必须关光");
        assert_eq!(p, RevealPalette::HIGH_CONTRAST);
    }

    #[test]
    fn light_overlays_are_black_and_dark_overlays_are_white() {
        for layer in [
            RevealPalette::DARK.overlay_list_low,
            RevealPalette::DARK.overlay_list_medium,
            RevealPalette::DARK.overlay_base_low,
            RevealPalette::DARK.overlay_base_medium_low,
        ] {
            assert_eq!(layer.r, 1.0, "暗色叠层是白");
            assert!(layer.a > 0.0 && layer.a < 0.5);
        }
        for layer in [
            RevealPalette::LIGHT.overlay_list_low,
            RevealPalette::LIGHT.overlay_list_medium,
            RevealPalette::LIGHT.overlay_base_low,
            RevealPalette::LIGHT.overlay_base_medium_low,
        ] {
            assert_eq!(layer.r, 0.0, "亮色叠层是黑");
        }
    }
}
