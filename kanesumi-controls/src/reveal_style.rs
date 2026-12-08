//! 控件侧的 Reveal 刷映射 —— 「状态 → 刷」只在控件里决定，光源仍由外壳每帧给。
//!
//! 出处：`docs/research/reveal/README.md` §八（刷三元组）与 §九（Win10 默认样式 / 可选样式）。
//! 为什么控件只产出 `RevealFill` / `RevealBorder`：指针位置与按压力度是每帧输入，进命令会让
//! 指针移动重建 Scene（参 rl-1 报告 §二）。命令里只放「底色 + 光色」，光斑由渲染器按
//! `RevealLight` 现算。
//!
//! 高对比不在这里画：HC 主题把 Reveal 刷整体换成纯色（`RevealBrush_rs2…:710-909`），
//! 各控件既有的 `hc::*` 路径继续负责，本模块遇 `palette.enabled == false` 直接不发光。
//!
//! 亮主题的边框反相：一手源是 `RevealBrush.cpp:74-80` 的矩阵反相，rl-1 的渲染器没有单独的
//! 反相位（命令只有 `light_color`），因此边框在亮主题传黑光近似「压暗」；底光仍传白光
//! （`kanesumi-core/src/reveal.rs` 的注释：亮主题不要拿黑光画 hover 底）。这是 rl-2 的接线
//! 取舍，登记在报告「未完成 / 不确定」里，不改 rl-1 的公式。

use kanesumi_canvas::Scene;
use kanesumi_core::reveal::RevealPalette;
use kanesumi_core::{Color, CornerRadius, MetroTheme, Rect};

/// Reveal 刷的语义档。名字照 R0 §八 的刷键，不照控件状态，
/// 这样「哪些状态共用一档」由调用方按 R0 §九 决定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RevealBrush {
    /// `SystemControlTransparentRevealBackgroundBrush`：透明底，只有光。
    Transparent,
    /// `HighlightListLowReveal`。
    ListLow,
    /// `HighlightListMediumReveal`。
    ListMedium,
    /// `HighlightListMediumRevealListLow`：`Color` 是 ListLow（回退 ListMedium）。
    ListMediumListLow,
    /// `HighlightAccentReveal`。
    Accent,
    /// `HighlightAccent2Reveal`。
    Accent2,
    /// `HighlightAccent3Reveal`。
    Accent3,
    /// `HighlightAccent3RevealAccent2`：`Color` 是 Accent2（回退 Accent3）。
    Accent3Accent2,
    /// `BaseLowReveal`。
    BaseLow,
    /// `BaseMediumLowRevealBaseLow`。
    BaseMediumLowBaseLow,
    /// `HighlightBaseMediumLowRevealAccent`：`Color` 是 Accent（回退 BaseMediumLow）。
    BaseMediumLowAccent,
}

impl RevealBrush {
    /// 刷的 `Color`（光叠在它上面）。透明档返回全透明。
    fn base(self, theme: &MetroTheme, palette: &RevealPalette) -> Color {
        match self {
            Self::Transparent => Color::TRANSPARENT,
            Self::ListLow | Self::ListMediumListLow => palette.overlay_list_low,
            Self::ListMedium => palette.overlay_list_medium,
            Self::Accent | Self::BaseMediumLowAccent => theme.accent.base,
            Self::Accent2 | Self::Accent3Accent2 => accent_step(theme, 2),
            Self::Accent3 => accent_step(theme, 3),
            Self::BaseLow => palette.overlay_base_low,
            Self::BaseMediumLowBaseLow => palette.overlay_base_medium_low,
        }
    }

}

/// 强调色阶 2 / 3（`AccentDark2/3` 或 `AccentLight2/3`，按主题亮暗取）。
fn accent_step(theme: &MetroTheme, step: u8) -> Color {
    match (theme.scheme, step) {
        (kanesumi_core::ColorScheme::Dark, 2) => theme.accent.dark2,
        (kanesumi_core::ColorScheme::Dark, _) => theme.accent.dark3,
        (kanesumi_core::ColorScheme::Light, 2) => theme.accent.light2,
        (kanesumi_core::ColorScheme::Light, _) => theme.accent.light3,
    }
}

/// 底光：`base` 铺满矩形，光斑叠在上面。透明底也发命令（只显示光）。
pub(crate) fn fill(
    scene: &mut Scene,
    rect: Rect,
    corner: CornerRadius,
    theme: &MetroTheme,
    brush: RevealBrush,
) {
    let palette = RevealPalette::for_theme(theme);
    if !palette.enabled {
        // 高对比没有 Reveal 刷；调用方在 HC 下走既有纯色路径。
        return;
    }
    scene.reveal_fill(rect, corner, brush.base(theme, &palette), palette.light);
}

/// 边框光：`base` 是边框带的底色（通常是透明），光斑打在边框带上。
pub(crate) fn border(
    scene: &mut Scene,
    rect: Rect,
    corner: CornerRadius,
    thickness: f32,
    theme: &MetroTheme,
    brush: RevealBrush,
) {
    let palette = RevealPalette::for_theme(theme);
    if !palette.enabled {
        return;
    }
    // 亮主题的边框反相用黑光近似（见文件头）；底光不走这里。
    let light = if palette.invert_border {
        Color::BLACK
    } else {
        palette.light
    };
    scene.reveal_border(rect, corner, thickness, brush.base(theme, &palette), light);
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_core::Accent;

    fn dark() -> MetroTheme {
        MetroTheme::dark(Accent::default())
    }

    fn light() -> MetroTheme {
        MetroTheme::light(Accent::default())
    }

    #[test]
    fn brush_layers_follow_r0_dark_and_light() {
        let d = dark();
        let l = light();
        let pd = RevealPalette::for_theme(&d);
        let pl = RevealPalette::for_theme(&l);
        assert_eq!(RevealBrush::ListLow.base(&d, &pd), pd.overlay_list_low);
        assert_eq!(RevealBrush::ListLow.base(&l, &pl), pl.overlay_list_low);
        assert_eq!(RevealBrush::ListMedium.base(&d, &pd), pd.overlay_list_medium);
        assert_eq!(RevealBrush::Transparent.base(&d, &pd), Color::TRANSPARENT);
        assert_eq!(RevealBrush::Accent.base(&d, &pd), d.accent.base);
        assert_eq!(RevealBrush::Accent2.base(&l, &pl), l.accent.light2);
        assert_eq!(RevealBrush::Accent3.base(&d, &pd), d.accent.dark3);
    }

    #[test]
    fn high_contrast_emits_no_reveal_commands() {
        let hc = MetroTheme::high_contrast(kanesumi_core::HighContrastPalette::HC_BLACK);
        let mut scene = Scene::default();
        let rect = Rect::new(0.0, 0.0, 40.0, 20.0);
        fill(&mut scene, rect, CornerRadius::Square, &hc, RevealBrush::ListLow);
        border(
            &mut scene,
            rect,
            CornerRadius::Square,
            1.0,
            &hc,
            RevealBrush::Transparent,
        );
        assert!(scene.commands.is_empty(), "HC 下不得发 Reveal 命令");
    }

    #[test]
    fn dark_border_uses_white_light_and_light_border_uses_black() {
        let rect = Rect::new(0.0, 0.0, 40.0, 20.0);
        let mut dark_scene = Scene::default();
        border(
            &mut dark_scene,
            rect,
            CornerRadius::Square,
            1.0,
            &dark(),
            RevealBrush::Transparent,
        );
        let mut light_scene = Scene::default();
        border(
            &mut light_scene,
            rect,
            CornerRadius::Square,
            1.0,
            &light(),
            RevealBrush::Transparent,
        );
        let dark_light = match &dark_scene.commands[0] {
            kanesumi_canvas::SceneCommand::RevealBorder { light_color, .. } => *light_color,
            other => panic!("应为 RevealBorder：{other:?}"),
        };
        let light_light = match &light_scene.commands[0] {
            kanesumi_canvas::SceneCommand::RevealBorder { light_color, .. } => *light_color,
            other => panic!("应为 RevealBorder：{other:?}"),
        };
        assert_eq!(dark_light, Color::WHITE);
        assert_eq!(light_light, Color::BLACK);
    }
}
