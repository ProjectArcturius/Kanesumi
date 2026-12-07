// MetroInfoBadge —— 徽标（Dock 应用未读计数 / 通知角标）。参 CONTROL_SPEC §14。
//
// 移植自 microsoft-ui-xaml/dev/InfoBadge（InfoBadge.cpp + InfoBadge_themeresources.xaml）：
// - Value >= 0 → 数字文本（>99 → "99+"），FontSize 11、Padding 4,0,4,2；
// - 有 icon 且 Value < 0 → 图标态（Kanesumi 暂以文本 glyph 承载）；
// - 均无 → 最小 4×4 圆点。
// - CornerRadius = ActualHeight/2（全胶囊）；MeasureOverride：W<H 时强制方形。
// 底/前景：强调色 / on_primary（上游 AccentFillColorDefault / TextOnAccentFillColorPrimary）。

use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::typography::{MetroTypography, TextStyle};
use kanesumi_core::{CornerRadius, MetroTheme, Rect, Size};

/// InfoBadge 派生风格底色（对齐 InfoBar Severity 图标色，参 CONTROL_SPEC §14 表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum InfoBadgeKind {
    /// 默认强调色（accent）。
    Accent,
    Attention,
    Success,
    Caution,
    Critical,
}

impl InfoBadgeKind {
    /// 徽标底色。
    ///
    /// **一律取自主题令牌**：`Accent` 与 `Attention` 都是 accent（WinUI 的
    /// `SystemFillColorAttention` 即 `SystemAccentColor`），其余取语义状态色组。
    /// 旧实现把三个语义色写死为深色值 → 浅色主题下徽标底与文字必然失衡，
    /// 且换 accent 时它们纹丝不动（语义色与强调色被混为一谈）。
    fn color(self, theme: &MetroTheme) -> kanesumi_core::Color {
        let s = &theme.status;
        match self {
            InfoBadgeKind::Accent | InfoBadgeKind::Attention => theme.colors.primary,
            InfoBadgeKind::Success => s.success,
            InfoBadgeKind::Caution => s.caution,
            InfoBadgeKind::Critical => s.critical,
        }
    }
}

/// MetroInfoBadge —— 角标。参 CONTROL_SPEC §14。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MetroInfoBadge {
    /// 数值显示：`>= 0` 显示数字；`< 0` 走 icon / dot。
    pub value: i32,
    /// 图标文本（Value < 0 且 Some 时显示）。单个符号字符 = §14 图标态（12×8 槽）；
    /// 多字符 / 字母数字 = 文本标（Gallery 卡片的状态文字），沿用 11px 文本排版。
    pub icon: Option<String>,
    /// 派生风格（仅影响底色）。
    pub kind: InfoBadgeKind,
}

impl Default for MetroInfoBadge {
    fn default() -> Self {
        Self {
            value: -1,
            icon: None,
            kind: InfoBadgeKind::Accent,
        }
    }
}

impl MetroInfoBadge {
    pub fn new() -> Self {
        Self::default()
    }

    /// 数值徽标（`> 99` 渲染为 "99+"）。
    pub fn value(value: i32) -> Self {
        Self {
            value,
            ..Self::default()
        }
    }

    /// 圆点徽标。
    pub fn dot() -> Self {
        Self {
            value: -1,
            icon: None,
            kind: InfoBadgeKind::Accent,
        }
    }

    /// 图标徽标（Value 必须 < 0 才生效）。单个符号字符按 §14 图标态（12×8 槽 + Padding 4）；
    /// 多字符 / 字母数字仍是文本标（既有的「New / Updated / Preview」状态文字用法）。
    pub fn icon(glyph: impl Into<String>) -> Self {
        Self {
            value: -1,
            icon: Some(glyph.into()),
            kind: InfoBadgeKind::Accent,
        }
    }

    /// 当前显示文本（Value 态）。>99 → "99+"；否则数字。
    pub fn display_text(&self) -> Option<String> {
        if self.value >= 0 {
            Some(if self.value > 99 {
                "99+".to_string()
            } else {
                self.value.to_string()
            })
        } else if self.icon.is_some() {
            self.icon.clone()
        } else {
            None
        }
    }

    /// 显示形态：Value 数字 / 图标 / 圆点。
    pub fn is_dot(&self) -> bool {
        self.value < 0 && self.icon.is_none()
    }

    /// 是否为 §14 的 **Icon 态**：Value<0 且 `icon` 是单个**非字母数字**字符。
    ///
    /// 多字符（以及可能被译成一个字的字母 / 数字）沿用文本标：Gallery 卡片用
    /// `icon("New")` 这类状态文字，是既有的文本用法，不是图标。符号（★ / ✓ / !）
    /// 才是 §14 的图标，按图标尺寸量测 / 绘制（V40）。
    fn is_icon_glyph(&self) -> bool {
        self.value < 0
            && self.icon.as_ref().is_some_and(|s| {
                let mut chars = s.chars();
                matches!((chars.next(), chars.next()), (Some(c), None) if !c.is_alphanumeric())
            })
    }

    /// 值文本样式：11px（`InfoBadgeValueFontSize`）。
    pub fn value_style() -> TextStyle {
        MetroTypography::metro().label
    }

    /// 图标槽：12×8（上游 `InfoBadgeIconWidth` / `InfoBadgeIconHeight` 的 Default 档）。
    /// 加 `Padding 4,4,4,4` 后总高 16，正好等于 `InfoBadgeMaxHeight`；不再按 11px 行高
    /// 算成 22（V40：图标徽标比数值徽标高 6 px，行内重心偏下）。
    fn icon_slot() -> Size {
        Size::new(kanesumi_core::sizes::ICON_12, 8.0)
    }

    /// 图标字形字号：按图标槽高 8 画（§14「不是 11 px 文字」）。
    fn icon_style() -> TextStyle {
        TextStyle::new(8.0, 8.0, Self::value_style().weight)
            .with_v_align(kanesumi_core::TextVAlign::Center)
    }

    /// 固有尺寸（含 Padding `4,0,4,2`；图标态 `4,4,4,4`）。
    /// 圆点 = 4×4；Icon 态 = 图标槽 + 上下 Padding（高夹到 MaxHeight 16）；
    /// 其余内容宽 + 左右 Padding，高 = 行高 + 上下 Padding。
    pub fn measure(&self, engine: &TextEngine) -> Size {
        if self.is_dot() {
            return Size::new(4.0, 4.0);
        }
        if self.is_icon_glyph() {
            let slot = Self::icon_slot();
            // 16 = §14 InfoBadgeMaxHeight（图标 12×8 + Padding 4+4 恰好等于 16）。
            return Size::new(slot.width + 8.0, (slot.height + 8.0).min(16.0));
        }
        let style = Self::value_style();
        let text = self.display_text().unwrap_or_default();
        let (pad_x, pad_top, pad_bottom) = if self.value >= 0 {
            (4.0, 0.0, 2.0)
        } else {
            (4.0, 4.0, 4.0)
        };
        let text_w = engine.measure_with_spacing_weighted(
            &text,
            style.size,
            style.letter_spacing_em,
            style.weight,
        );
        let w = text_w + pad_x * 2.0;
        let h = style.line_height + pad_top + pad_bottom;
        Size::new(w, h)
    }

    /// 渲染到 `rect`。全胶囊（CornerRadius = 高/2）；W < H 时按方形（H×H）居中绘制。
    pub fn render(&self, theme: &MetroTheme, engine: &TextEngine, rect: Rect, scene: &mut Scene) {
        let _ = engine;
        let bg = self.kind.color(theme);
        let side = rect.size.width.min(rect.size.height).max(4.0);
        // MeasureOverride：W<H → 短边取齐（方形），但保留给定位置、按 H 定宽居中。
        let size = if rect.size.width < rect.size.height {
            Size::new(side, side)
        } else {
            rect.size
        };
        let badge_rect = Rect::new(
            rect.origin.x + (rect.size.width - size.width) / 2.0,
            rect.origin.y + (rect.size.height - size.height) / 2.0,
            size.width,
            size.height,
        );

        // 底色 —— 全胶囊（CornerRadius::Capsule = 短边一半 → 方形时即圆）。
        scene.fill_rounded_rect(bg, badge_rect, CornerRadius::Capsule);

        if let Some(text) = self.display_text() {
            if self.is_icon_glyph() {
                // §14 图标态：12×8 槽 + 四周 Padding 4，字形按 8 px 画在槽心。
                let slot = Self::icon_slot();
                let slot_w = slot.width.min((badge_rect.size.width - 8.0).max(0.0));
                let slot_h = slot.height.min((badge_rect.size.height - 8.0).max(0.0));
                let slot_rect = Rect::new(
                    badge_rect.origin.x + (badge_rect.size.width - slot_w) / 2.0,
                    badge_rect.origin.y + (badge_rect.size.height - slot_h) / 2.0,
                    slot_w,
                    slot_h,
                );
                scene.text(
                    text,
                    slot_rect,
                    theme.colors.on_primary,
                    Self::icon_style(),
                    TextAlign::Center,
                );
                return;
            }
            let style = Self::value_style();
            let (pad_top, pad_bottom) = if self.value >= 0 {
                (0.0, 2.0)
            } else {
                (4.0, 4.0)
            };
            let text_rect = Rect::new(
                badge_rect.origin.x,
                badge_rect.origin.y + pad_top,
                badge_rect.size.width,
                style.line_height,
            );
            scene.text(
                text,
                text_rect,
                theme.colors.on_primary,
                style,
                TextAlign::Center,
            );
            let _ = pad_bottom;
        }
    }
}

// ── 元素树接入（参 docs/ELEMENT_TREE.md §Ⅹ E3；模板同 button.rs）────────────────
//
// 纯展示徽标：不可聚焦、不发动作。`measure` 转发控件自身的徽标尺寸（CONTROL_SPEC §14）：
// 圆点 4×4，Value 态按 11px 行高加 Padding，Icon 态按 12×8 图标槽加 Padding（总高 16），
// 多字符 icon 仍是文本标；全胶囊。命中保持默认整矩形。

impl kanesumi_element::Widget for MetroInfoBadge {
    fn measure(&mut self, ctx: &mut kanesumi_element::MeasureCtx, _available: Size) -> Size {
        MetroInfoBadge::measure(self, ctx.engine())
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        self.render(ctx.theme(), ctx.engine(), ctx.rect(), scene);
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        Some(kanesumi_element::AccessInfo::new(kanesumi_element::AccessRole::Other, self.display_text().unwrap_or_default(), None, None))
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Align, Insets, LayoutProps, WidgetId};

    fn harness(badge: MetroInfoBadge) -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(200.0, 120.0);
        let id = h.tree.insert_with(
            h.root(),
            badge,
            LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start),
        );
        h.frame();
        (h, id)
    }

    #[test]
    fn value_badge_sizes_to_content_and_passes_insurance_checks() {
        let (h, id) = harness(MetroInfoBadge::value(7));
        let r = h.rect(id);
        assert!(r.size.width >= 4.0 && r.size.height >= 4.0, "{r:?}");
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, Insets::ZERO);
    }

    #[test]
    fn dot_badge_is_minimum_square_and_passes_insurance_checks() {
        let (h, id) = harness(MetroInfoBadge::dot());
        assert_eq!(h.rect(id).size.width, 4.0);
        assert_eq!(h.rect(id).size.height, 4.0);
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, Insets::ZERO);
    }

    #[test]
    fn icon_badge_passes_insurance_checks() {
        let (h, id) = harness(MetroInfoBadge::icon("★"));
        assert_eq!(h.rect(id).size, Size::new(20.0, 16.0));
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, Insets::ZERO);
    }

    /// 数值徽标与图标徽标并排：两者同高（16），行内基线不跳（V40）。
    #[test]
    fn value_and_icon_badges_share_baseline() {
        use kanesumi_element::widgets::Stack;
        let mut h = TestHarness::new(200.0, 120.0);
        let row = h.tree.insert(h.root(), Stack::row().with_spacing(12.0));
        let value = h.tree.insert_with(
            row,
            MetroInfoBadge::value(8),
            LayoutProps::default()
                .with_h_align(Align::Start)
                .with_v_align(Align::Center),
        );
        let icon = h.tree.insert_with(
            row,
            MetroInfoBadge::icon("★"),
            LayoutProps::default()
                .with_h_align(Align::Start)
                .with_v_align(Align::Center),
        );
        h.frame();
        assert_eq!(h.rect(value).size.height, h.rect(icon).size.height);
        assert_eq!(h.rect(value).size.height, 16.0);
        assert_eq!(h.rect(value).center().y, h.rect(icon).center().y, "同一条基线");
        h.assert_contained();
    }

    /// 压窄用例：数字徽标被强制 40px 宽（W>H，走横向胶囊分支）后三断言仍成立。
    #[test]
    fn squeezed_width_still_within() {
        let mut h = TestHarness::new(200.0, 120.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroInfoBadge::value(150),
            LayoutProps::default()
                .with_width(Some(40.0))
                .with_h_align(Align::Start)
                .with_v_align(Align::Start),
        );
        h.frame();
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, Insets::ZERO);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_canvas::SceneCommand;

    fn find_engine() -> Option<TextEngine> {
        if let Ok(p) = std::env::var("KANESUMI_TEST_FONT") {
            if let Ok(e) = TextEngine::load(p) {
                return Some(e);
            }
        }
        for p in [
            "C:/Windows/Fonts/segoeui.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ] {
            if let Ok(e) = TextEngine::load(p) {
                return Some(e);
            }
        }
        None
    }

    #[test]
    fn dot_is_minimum_and_square() {
        let badge = MetroInfoBadge::dot();
        assert!(badge.is_dot());
        let Some(engine) = find_engine() else { return };
        let size = badge.measure(&engine);
        assert_eq!(size.width, 4.0);
        assert_eq!(size.height, 4.0);
    }

    /// V40 回归：Icon 态按 §14 的 12×8 图标槽 + Padding 4 量测，总高 16（旧值 22）。
    #[test]
    fn icon_glyph_measures_icon_slot_not_text_line() {
        let badge = MetroInfoBadge::icon("★");
        assert!(badge.is_icon_glyph());
        let Some(engine) = find_engine() else { return };
        let size = badge.measure(&engine);
        assert_eq!(size.height, 16.0, "12×8 槽 + 上下 4 = 16 = MaxHeight");
        assert_eq!(size.width, 20.0, "宽 = 图标 12 + 左右 4");
        assert!(size.height <= 16.0, "不得超过 §14 MaxHeight");
    }

    /// 数值态尺寸不变：11px 行高 14 + 下 Padding 2 = 16；宽 = 字宽 + 8。
    #[test]
    fn value_state_size_is_unchanged() {
        let Some(engine) = find_engine() else { return };
        let badge = MetroInfoBadge::value(8);
        let style = MetroInfoBadge::value_style();
        let text_w = engine.measure_with_spacing_weighted(
            "8",
            style.size,
            style.letter_spacing_em,
            style.weight,
        );
        assert_eq!(badge.measure(&engine), Size::new(text_w + 8.0, 16.0));
    }

    /// 多字符 icon 是文本标（Gallery 卡片 New / Updated / Preview），沿用 11px 行高语义；
    /// 单个字母 / 数字同理 —— 状态文字可能被译成一个字，不能按图标缩小。
    #[test]
    fn multi_char_icon_stays_on_text_path() {
        for text in ["New", "新"] {
            let badge = MetroInfoBadge::icon(text);
            assert!(!badge.is_icon_glyph(), "{text} 不应判为图标");
            let Some(engine) = find_engine() else { return };
            assert_eq!(
                badge.measure(&engine).height,
                22.0,
                "{text} 文本标：14 + 4 + 4"
            );
        }
    }

    /// Icon 态字形按 8 px 画在 12×8 槽内，不再当 11 px 文字。
    #[test]
    fn icon_glyph_draws_at_icon_size_inside_slot() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let badge = MetroInfoBadge::icon("★");
        let size = badge.measure(&engine);
        let mut scene = Scene::default();
        badge.render(
            &theme,
            &engine,
            Rect::new(0.0, 0.0, size.width, size.height),
            &mut scene,
        );
        let SceneCommand::Text { style, rect, .. } = scene
            .commands
            .iter()
            .find(|c| matches!(c, SceneCommand::Text { .. }))
            .expect("图标态应有字形")
        else {
            unreachable!()
        };
        assert_eq!(style.size, 8.0);
        assert_eq!(rect.size.height, 8.0, "字形绘制框高 = 图标槽高");
        assert!(rect.size.width <= 12.0, "字形绘制框宽 ≤ 12");
    }

    #[test]
    fn value_clamps_to_99_plus() {
        let badge = MetroInfoBadge::value(150);
        assert_eq!(badge.display_text().as_deref(), Some("99+"));
        assert_eq!(
            MetroInfoBadge::value(42).display_text().as_deref(),
            Some("42")
        );
        assert_eq!(
            MetroInfoBadge::value(99).display_text().as_deref(),
            Some("99")
        );
    }

    #[test]
    fn value_renders_accent_fill_and_text() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let badge = MetroInfoBadge::value(7);
        let size = badge.measure(&engine);
        let rect = Rect::new(0.0, 0.0, size.width, size.height);
        let mut scene = Scene::default();
        badge.render(&theme, &engine, rect, &mut scene);
        // 底色 Fill + 文本
        let fills: Vec<_> = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::FillRect { .. }))
            .collect();
        assert_eq!(fills.len(), 1, "一个底色填充");
        let texts = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::Text { .. }))
            .count();
        assert_eq!(texts, 1, "数值文本");
    }

    #[test]
    fn dot_renders_no_text() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let badge = MetroInfoBadge::dot();
        let mut scene = Scene::default();
        badge.render(&theme, &engine, Rect::new(0.0, 0.0, 4.0, 4.0), &mut scene);
        let texts = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::Text { .. }))
            .count();
        assert_eq!(texts, 0, "圆点无文本");
        // 全胶囊 = 圆
        let SceneCommand::FillRect { corner_radius, .. } = &scene.commands[0] else {
            panic!("应画底色");
        };
        assert_eq!(*corner_radius, 2.0, "4×4 圆点 CornerRadius = 高/2 = 2");
    }

    /// 徽标色一律来自令牌：Accent / Attention 都是 accent；语义档随方案变、不随 accent 变。
    #[test]
    fn kind_colors_map() {
        let dark = MetroTheme::dark(kanesumi_core::Accent::default());
        let light = MetroTheme::light(kanesumi_core::Accent::default());

        assert_eq!(InfoBadgeKind::Accent.color(&dark), dark.colors.primary);
        assert_eq!(
            InfoBadgeKind::Attention.color(&dark),
            dark.colors.primary,
            "attention 即 accent（与 WinUI SystemFillColorAttention 一致）"
        );
        assert_eq!(
            InfoBadgeKind::Success.color(&dark),
            dark.status.success,
            "语义档取状态色令牌，不再内联字面量"
        );
        assert_ne!(
            InfoBadgeKind::Success.color(&dark),
            InfoBadgeKind::Success.color(&light),
            "语义色必须随深浅方案变化"
        );
    }
}
