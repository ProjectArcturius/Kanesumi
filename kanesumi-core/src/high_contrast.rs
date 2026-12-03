//! 高对比 8 系统色（UWP 模型）。参正典 `KANESUMI_DESIGN.md` §Ⅵ。
//!
//! 一手源与逐键映射见 `docs/research/high_contrast/README.md`（下称「取证」）：
//! 控件键先坍缩到 `SystemControl*Brush` 语义层，再由运行时注入的 8 个系统色取色
//! （取证 §3.1）。因此本模块只保留 8 色，**不写控件级颜色**。
//!
//! 四套预置色板照抄 Windows 11 25H2 的 `.theme` 文件 `[Control Panel\Colors]` 段
//! （取证 §2.2）。注意 `hcblack` 的窗口底是 `#202020`，不是纯黑。

use crate::color::Color;

/// 高对比的 8 个系统色（UWP `SystemColor*Color` 的对应物）。
///
/// 字段命名取 WinRT `UIElementType` / `.theme` 键（取证 §2.1），不用 XAML 键长名。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct HighContrastPalette {
    /// 页面与内容区底、对话框底。
    pub window: Color,
    /// 页面正文、对话框正文。
    pub window_text: Color,
    /// 超链接。
    pub hotlight: Color,
    /// 禁用的文字、边框、字形。
    pub gray_text: Color,
    /// 交互高亮：悬停 / 按下 / 选中的底，或有面控件悬停时的字与边。
    pub highlight: Color,
    /// 落在 Highlight 上的文字与字形。
    pub highlight_text: Color,
    /// 控件文字、图标、边框、分隔线。
    pub button_text: Color,
    /// 控件面、弹层面板面。
    pub button_face: Color,
}

impl HighContrastPalette {
    /// 高对比黑（Windows 11 25H2 默认；`hcblack.theme` L28–38）。
    ///
    /// 逐项：ButtonFace L28 / ButtonText L29 / GrayText L30 / Hilight L31 /
    /// HilightText L32 / HotTrackingColor L33 / Window L37 / WindowText L38。
    pub const HC_BLACK: Self = Self {
        window: Color::from_hex(0x20_20_20),      // L37 Window=32 32 32
        window_text: Color::from_hex(0xFF_FF_FF), // L38 WindowText=255 255 255
        hotlight: Color::from_hex(0x75_E9_FC),    // L33 HotTrackingColor=117 233 252
        gray_text: Color::from_hex(0xA6_A6_A6),   // L30 GrayText=166 166 166
        highlight: Color::from_hex(0x8E_E3_F0),   // L31 Hilight=142 227 240
        highlight_text: Color::from_hex(0x26_3B_50), // L32 HilightText=38 59 80
        button_text: Color::from_hex(0xFF_FF_FF), // L29 ButtonText=255 255 255
        button_face: Color::from_hex(0x20_20_20), // L28 ButtonFace=32 32 32
    };

    /// 高对比白（`hcwhite.theme` L28–38；取证 §2.2 第二张表左列）。
    pub const HC_WHITE: Self = Self {
        window: Color::from_hex(0xFF_FA_EF), // L37 Window=255 250 239
        window_text: Color::from_hex(0x3D_3D_3D), // L38 WindowText=61 61 61
        hotlight: Color::from_hex(0x1C_5E_75), // L33 HotTrackingColor=28 94 117
        gray_text: Color::from_hex(0x67_67_67), // L30 GrayText=103 103 103
        highlight: Color::from_hex(0x90_39_09), // L31 Hilight=144 57 9
        highlight_text: Color::from_hex(0xFF_F5_E3), // L32 HilightText=255 245 227
        button_text: Color::from_hex(0x20_20_20), // L29 ButtonText=32 32 32
        button_face: Color::from_hex(0xFF_FA_EF), // L28 ButtonFace=255 250 239
    };

    /// 高对比度 #1（`hc1.theme` L28–38；取证 §2.2 第二张表中列）。
    pub const HC_1: Self = Self {
        window: Color::from_hex(0x2D_32_36),      // L37 Window=45 50 54
        window_text: Color::from_hex(0xFF_FF_FF), // L38 WindowText=255 255 255
        hotlight: Color::from_hex(0x70_EB_DE),    // L33 HotTrackingColor=112 235 222
        gray_text: Color::from_hex(0xA6_A6_A6),   // L30 GrayText=166 166 166
        highlight: Color::from_hex(0xA1_BF_DE),   // L31 Hilight=161 191 222
        highlight_text: Color::from_hex(0x21_2D_3B), // L32 HilightText=33 45 59
        button_text: Color::from_hex(0xB6_F6_F0), // L29 ButtonText=182 246 240
        button_face: Color::from_hex(0x2D_32_36), // L28 ButtonFace=45 50 54
    };

    /// 高对比度 #2（`hc2.theme` L28–38；取证 §2.2 第二张表右列）。
    pub const HC_2: Self = Self {
        window: Color::from_hex(0x00_00_00),         // L37 Window=0 0 0
        window_text: Color::from_hex(0xFF_FF_FF),    // L38 WindowText=255 255 255
        hotlight: Color::from_hex(0x80_80_FF),       // L33 HotTrackingColor=128 128 255
        gray_text: Color::from_hex(0xA6_A6_A6),      // L30 GrayText=166 166 166
        highlight: Color::from_hex(0xD6_B4_FD),      // L31 Hilight=214 180 253
        highlight_text: Color::from_hex(0x2B_2B_2B), // L32 HilightText=43 43 43
        button_text: Color::from_hex(0xFFEE32),      // L29 ButtonText=255 238 50
        button_face: Color::from_hex(0x00_00_00),    // L28 ButtonFace=0 0 0
    };

    /// 四套预置色板（顺序 = Override 入口的取值顺序：black / white / 1 / 2）。
    pub const PRESETS: [Self; 4] = [Self::HC_BLACK, Self::HC_WHITE, Self::HC_1, Self::HC_2];

    /// 按 `.theme` 名解析预置色板；未知值返回 `None`（不猜）。
    ///
    /// 入口只有 `KANESUMI_HC_PALETTE` 一个（满足任务书「只做一个 Override 级入口」），
    /// 登记于 `docs/CANON_VS_TEMPORARY.md` T55。
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "black" | "hcblack" => Some(Self::HC_BLACK),
            "white" | "hcwhite" => Some(Self::HC_WHITE),
            "1" | "hc1" => Some(Self::HC_1),
            "2" | "hc2" => Some(Self::HC_2),
            _ => None,
        }
    }

    /// 底色明暗 → `ColorScheme`。高对比不新增方案变体，`scheme` 只用于焦点内圈等
    /// 仍按深浅分派的既有路径（正典 §Ⅵ-1：第三种方案，不改 `ColorScheme`）。
    pub fn scheme(self) -> crate::ColorScheme {
        if self.window.relative_luminance() < 0.5 {
            crate::ColorScheme::Dark
        } else {
            crate::ColorScheme::Light
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 四套色板与取证 §2.2 的数字逐项比对（十六进制是 `.theme` RGB 的直抄）。
    #[test]
    fn presets_match_windows_theme_files() {
        let cases = [
            (
                HighContrastPalette::HC_BLACK,
                [
                    0x20_20_20, 0xFF_FF_FF, 0x75_E9_FC, 0xA6_A6_A6, 0x8E_E3_F0, 0x26_3B_50,
                    0xFF_FF_FF, 0x20_20_20,
                ],
            ),
            (
                HighContrastPalette::HC_WHITE,
                [
                    0xFF_FA_EF, 0x3D_3D_3D, 0x1C_5E_75, 0x67_67_67, 0x90_39_09, 0xFF_F5_E3,
                    0x20_20_20, 0xFF_FA_EF,
                ],
            ),
            (
                HighContrastPalette::HC_1,
                [
                    0x2D_32_36, 0xFF_FF_FF, 0x70_EB_DE, 0xA6_A6_A6, 0xA1_BF_DE, 0x21_2D_3B,
                    0xB6_F6_F0, 0x2D_32_36,
                ],
            ),
            (
                HighContrastPalette::HC_2,
                [
                    0x00_00_00, 0xFF_FF_FF, 0x80_80_FF, 0xA6_A6_A6, 0xD6_B4_FD, 0x2B_2B_2B,
                    0xFFEE32, 0x00_00_00,
                ],
            ),
        ];
        for (p, want) in cases {
            let got = [
                p.window,
                p.window_text,
                p.hotlight,
                p.gray_text,
                p.highlight,
                p.highlight_text,
                p.button_text,
                p.button_face,
            ];
            for (g, w) in got.iter().zip(want) {
                let rgb = |c: Color| {
                    ((c.r * 255.0).round() as u32) << 16
                        | ((c.g * 255.0).round() as u32) << 8
                        | (c.b * 255.0).round() as u32
                };
                assert_eq!(rgb(*g), w, "色板取值必须与 .theme 原值一致");
                assert_eq!(g.a, 1.0, "系统色必须不透明");
            }
        }
    }

    /// 四套色板的三组正文 / 背景对比度都必须 ≥ 4.5（正典 §Ⅵ-2 引用取证 §2.3）。
    #[test]
    fn preset_contrast_pairs_meet_wcag() {
        for p in HighContrastPalette::PRESETS {
            for (name, fg, bg) in [
                ("WindowText/Window", p.window_text, p.window),
                ("ButtonText/ButtonFace", p.button_text, p.button_face),
                ("HighlightText/Highlight", p.highlight_text, p.highlight),
            ] {
                let ratio = fg.contrast_ratio(bg);
                assert!(ratio >= 4.5, "{name} 对比度仅 {ratio}");
            }
        }
    }

    /// 名称解析：四套色板都能按 `.theme` 名找回来，未知值不猜。
    #[test]
    fn parses_preset_names() {
        assert_eq!(
            HighContrastPalette::from_name("black"),
            Some(HighContrastPalette::HC_BLACK)
        );
        assert_eq!(
            HighContrastPalette::from_name("HCWHITE"),
            Some(HighContrastPalette::HC_WHITE)
        );
        assert_eq!(
            HighContrastPalette::from_name("1"),
            Some(HighContrastPalette::HC_1)
        );
        assert_eq!(
            HighContrastPalette::from_name("hc2"),
            Some(HighContrastPalette::HC_2)
        );
        assert_eq!(HighContrastPalette::from_name("neon"), None);
    }

    /// 高对比黑 / 白 / #1 / #2 的深浅方案分派（只影响焦点内圈等既有路径）。
    #[test]
    fn scheme_follows_window_luminance() {
        assert_eq!(
            HighContrastPalette::HC_BLACK.scheme(),
            crate::ColorScheme::Dark
        );
        assert_eq!(
            HighContrastPalette::HC_WHITE.scheme(),
            crate::ColorScheme::Light
        );
        assert_eq!(HighContrastPalette::HC_1.scheme(), crate::ColorScheme::Dark);
        assert_eq!(HighContrastPalette::HC_2.scheme(), crate::ColorScheme::Dark);
    }
}
