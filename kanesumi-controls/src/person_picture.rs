// MetroPersonPicture —— 圆形头像（TopBar 用户头像）。参 CONTROL_SPEC §16。
//
// 移植自 microsoft-ui-xaml/dev/PersonPicture（PersonPicture.cpp + InitialsGenerator.cpp）：
// - 圆 = 方形 rect 的 Capsule 圆角（CornerRadius::Capsule 在方形上即正圆）；
// - Initials 字号 = 42% of 边长，SemiBold；
// - Badge 圆 = 50% of 边长，右上角（Margin 0,-4,-4,0 外溢 4px）；
// - Badge 字号 = 60% of badge 圆；数字 >99 → "99+"。
// 首字母生成：Standard 字符集才产出（CJK/字形名返回空 → 宿主可回退默认图形）。

use kanesumi_canvas::icon::Icon;
use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::typography::{TextStyle, base_weight};
use kanesumi_core::{Color, CornerRadius, MetroTheme, Rect};
use kanesumi_element::Align;

/// 名字字符分类。参 InitialsGenerator::GetCharacterType。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NameType {
    Other,
    Glyph,
    Symbolic,
    Standard,
}

/// 单个字符分类。
fn char_type(c: char) -> NameType {
    let u = c as u32;
    // Glyph —— IPA / 阿拉伯 / 天城文 / 孟加拉 / 泰米尔 / 泰文 / 老挝 …
    let glyph = (0x0250..=0x02AF).contains(&u)
        || (0x0600..=0x06FF).contains(&u)
        || (0x0750..=0x077F).contains(&u)
        || (0x08A0..=0x08FF).contains(&u)
        || (0x0900..=0x097F).contains(&u)
        || (0x0980..=0x09FF).contains(&u)
        || (0x0A00..=0x0A7F).contains(&u)
        || (0x0A80..=0x0AFF).contains(&u)
        || (0x0B00..=0x0B7F).contains(&u)
        || (0x0B80..=0x0BFF).contains(&u)
        || (0x0C00..=0x0C7F).contains(&u)
        || (0x0C80..=0x0CFF).contains(&u)
        || (0x0D00..=0x0D7F).contains(&u)
        || (0x0D80..=0x0DFF).contains(&u)
        || (0x0E00..=0x0E7F).contains(&u)
        || (0x0E80..=0x0EFF).contains(&u);
    if glyph {
        return NameType::Glyph;
    }
    // Symbolic —— CJK / 希腊 / 希伯来 / 亚美尼亚。
    let symbolic = (0x4E00..=0x9FFF).contains(&u)
        || (0x3400..=0x4DBF).contains(&u)
        || (0x20000..=0x2A6DF).contains(&u)
        || (0x2E80..=0x2EFF).contains(&u)
        || (0x3000..=0x303F).contains(&u)
        || (0x31C0..=0x31EF).contains(&u)
        || (0x0370..=0x03FF).contains(&u)
        || (0x0590..=0x05FF).contains(&u)
        || (0x0530..=0x058F).contains(&u);
    if symbolic {
        return NameType::Symbolic;
    }
    // Standard —— 拉丁 / 西里尔 / 组合变音符。
    let standard = (u > 0x0000 && u <= 0x007F)
        || (0x0080..=0x00FF).contains(&u)
        || (0x0100..=0x017F).contains(&u)
        || (0x0180..=0x024F).contains(&u)
        || (0x2C60..=0x2C7F).contains(&u)
        || (0xA720..=0xA7FF).contains(&u)
        || (0xAB30..=0xAB6F).contains(&u)
        || (0x1E00..=0x1EFF).contains(&u)
        || (0x0400..=0x04FF).contains(&u)
        || (0x0500..=0x052F).contains(&u)
        || (0x0300..=0x036F).contains(&u);
    if standard {
        return NameType::Standard;
    }
    NameType::Other
}

/// 名字整体类型：前 3 字符按 字形 > 表意 > 拉丁 优先级取最大。
fn name_type(name: &str) -> NameType {
    let mut result = NameType::Other;
    for c in name.chars().take(3) {
        let t = char_type(c);
        match t {
            NameType::Glyph => result = NameType::Glyph,
            NameType::Symbolic if result != NameType::Glyph => result = NameType::Symbolic,
            NameType::Standard if result != NameType::Glyph && result != NameType::Symbolic => {
                result = NameType::Standard
            }
            _ => {}
        }
    }
    result
}

/// 去尾随括号对（`(…)` / `[…]` / `{…}`）。参 InitialsGenerator::StripTrailingBrackets。
fn strip_trailing_brackets(name: &str) -> String {
    const DELIMS: [(&str, &str); 3] = [("{", "}"), ("(", ")"), ("[", "]")];
    for (open, close) in DELIMS {
        if name.ends_with(close)
            && let Some(start) = name.rfind(open)
        {
            return name[..start].to_string();
        }
    }
    name.to_string()
}

/// 取首字符（跳过开头标点与后续组合变音符）。
fn first_full_char(word: &str) -> String {
    let mut chars = word.chars();
    // 跳过开头标点：! " # $ % & ' ( ) * + , - . /  | : ; < = > ? @ | { | } ~
    let mut start_char = None;
    for c in chars.by_ref() {
        let u = c as u32;
        let punct = (0x0021..=0x002F).contains(&u)
            || (0x003A..=0x0040).contains(&u)
            || (0x007B..=0x007E).contains(&u);
        if !punct {
            start_char = Some(c);
            break;
        }
    }
    let Some(first) = start_char else {
        // 全标点 → 从 0 起取（上游回退 index 0）。
        return word.chars().next().map(String::from).unwrap_or_default();
    };
    // 吞掉紧随的组合变音符（0x0300..=0x036F）。
    let mut out = String::from(first);
    for c in chars {
        let u = c as u32;
        if (0x0300..=0x036F).contains(&u) {
            out.push(c);
        } else {
            break;
        }
    }
    out
}

/// 从 DisplayName 生成首字母。Standard 名字 → 首词首字符 + 末词首字符（大写）；
/// 单词 → 单字符；CJK / 字形名 → 空串。参 InitialsGenerator::InitialsFromDisplayName。
pub fn initials_from_display_name(name: &str) -> String {
    if name_type(name) != NameType::Standard {
        return String::new();
    }
    let stripped = strip_trailing_brackets(name);
    let words: Vec<&str> = stripped.split(' ').filter(|w| !w.is_empty()).collect();
    let result = match words.len() {
        0 => String::new(),
        1 => first_full_char(words[0]),
        _ => {
            let mut r = first_full_char(words[0]);
            r.push_str(&first_full_char(words[words.len() - 1]));
            r
        }
    };
    result.to_uppercase()
}

/// MetroPersonPicture —— 圆形头像 + 可选角标。
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct MetroPersonPicture {
    /// 显示名（用于自动生成首字母）。
    pub display_name: String,
    /// 显式首字母（优先于 `display_name` 自动生成）。
    pub initials: Option<String>,
    /// 头像位图（UniformToFill 铺满方形；未做圆形裁剪，宿主可用 clip 近似）。
    pub image: Option<Icon>,
    /// 角标数字：0 或负 = 无角标；>99 渲染 "99+"。
    pub badge_number: i32,
}

impl MetroPersonPicture {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_name(name: impl Into<String>) -> Self {
        Self {
            display_name: name.into(),
            ..Self::default()
        }
    }

    /// 头像边 = min(rect 宽高)（维持方形，PersonPicture::OnSizeChanged 语义）。
    pub fn side(rect: Rect) -> f32 {
        rect.size.width.min(rect.size.height).max(1.0)
    }

    /// 头像方形 rect（以给定 rect 左上为原点，短边取齐）。
    pub fn circle_rect(rect: Rect) -> Rect {
        let side = Self::side(rect);
        Rect::new(rect.origin.x, rect.origin.y, side, side)
    }

    /// 最终显示的初始文字。
    pub fn actual_initials(&self) -> String {
        if let Some(i) = &self.initials
            && !i.is_empty()
        {
            return i.clone();
        }
        initials_from_display_name(&self.display_name)
    }

    /// Initials 文本样式：42% of 边长，ExtraBold（§112 强调标签档）。
    pub fn initials_style(side: f32) -> TextStyle {
        let size = (side * 0.42).max(1.0);
        TextStyle::new(size, size * 1.4, base_weight())
    }

    /// Badge 圆 rect（50% of 边长，右上角，Margin 0,-4,-4,0 外溢）。
    pub fn badge_rect(rect: Rect) -> Option<Rect> {
        let side = Self::side(rect);
        let badge_size = side * 0.5;
        if badge_size <= 0.0 {
            return None;
        }
        Some(Rect::new(
            rect.right() - badge_size + 4.0,
            rect.origin.y - 4.0,
            badge_size,
            badge_size,
        ))
    }

    /// Badge 配色（底，描边）。参 `CONTROL_SPEC` §16：
    /// fill 为**不透明**的暗底（规格写 `#1A1A1A`，即暗色背景令牌），描边 `divider` 2px 且
    /// **opacity 0.8**。
    ///
    /// 旧实现把 0.8 写在了**底色**上、描边反而不透明 —— 规格里的 0.8 是描边强度，
    /// 底色半透明会让头像圆的颜色透出、徽标边界发虚。此处按规格对调，并把底色换成令牌，
    /// 使浅色方案不再沿用暗色的 `#1A1A1A`。
    fn badge_colors(theme: &MetroTheme) -> (Color, Color) {
        (
            theme.colors.background,
            theme
                .colors
                .divider
                .with_alpha(theme.indication.secondary_opacity),
        )
    }

    /// Badge 文本：>99 → "99+"。
    pub fn badge_text(&self) -> Option<String> {
        if self.badge_number <= 0 {
            return None;
        }
        Some(if self.badge_number > 99 {
            "99+".to_string()
        } else {
            self.badge_number.to_string()
        })
    }

    /// 渲染：头像圆（位图或底色+首字母）+ 角标。
    pub fn render(&self, theme: &MetroTheme, engine: &TextEngine, rect: Rect, scene: &mut Scene) {
        let circle = Self::circle_rect(rect);
        let side = Self::side(rect);
        let _ = engine;

        // 位图优先（UniformToFill 近似 = 铺满方形）。
        if let Some(img) = &self.image {
            scene.image(img, circle, None);
        } else {
            // 圆底 + 首字母。
            scene.fill_rounded_rect(theme.colors.surface_variant, circle, CornerRadius::Capsule);
            let initials = self.actual_initials();
            if !initials.is_empty() {
                let style = Self::initials_style(side);
                let text_rect = Rect::new(
                    circle.origin.x,
                    circle.origin.y,
                    circle.size.width,
                    circle.size.height,
                );
                scene.label(
                    initials,
                    text_rect,
                    theme.colors.on_surface,
                    style.with_v_align(kanesumi_core::TextVAlign::Center),
                    TextAlign::Center,
                );
            }
        }

        // Badge。
        if let Some(text) = self.badge_text()
            && let Some(badge) = Self::badge_rect(rect)
        {
            let badge_size = badge.size.width;
            let (fill, stroke) = Self::badge_colors(theme);
            scene.fill_rounded_rect(fill, badge, CornerRadius::Capsule);
            scene.stroke_rounded_rect(stroke, badge, 2.0, CornerRadius::Capsule);
            let style = TextStyle::new(
                (badge_size * 0.6).max(1.0),
                badge_size * 0.6 * 1.4,
                base_weight(),
            );
            let text_rect = Rect::new(badge.origin.x, badge.origin.y, badge_size, badge_size);
            scene.label(
                text,
                text_rect,
                theme.colors.on_surface,
                style.with_v_align(kanesumi_core::TextVAlign::Center),
                TextAlign::Center,
            );
        }
    }
}
// ── 元素树接入（参 docs/ELEMENT_TREE.md §Ⅹ E3；模板同 button.rs）────────────────
//
// 纯展示圆形头像：不可聚焦、不发动作。`measure` 取规格默认 96×96（CONTROL_SPEC §16），
// `paint` 转发旧 `render`。徽标按 Margin `0,-4,-4,0` 画在头像右上**外侧** 4px，故声明
// `paint_overflow` 为 top/right 各 4（与 `person_picture.rs` 既有 `badge_rect` 的
// `right()+4` / `origin.y-4` 方向核对一致）。

impl kanesumi_element::Widget for MetroPersonPicture {
    /// 默认摆放：横向 Center —— 96 宽固定尺寸不随槽宽拉伸（V45：Auto 曾按 Stretch 拉成
    /// 532×96，角标落到节点右缘）；纵向保留旧 Stretch（本卡只修横向）。参
    /// `docs/VISUAL_ISSUES.md` V45、`docs/DEFAULT_ELEGANCE_PLAN.md` §三-1。
    fn default_align(&self) -> (Align, Align) {
        (Align::Center, Align::Stretch)
    }

    fn measure(
        &mut self,
        _ctx: &mut kanesumi_element::MeasureCtx,
        _available: kanesumi_core::Size,
    ) -> kanesumi_core::Size {
        kanesumi_core::Size::new(96.0, 96.0)
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        self.render(ctx.theme(), ctx.engine(), ctx.rect(), scene);
    }

    /// 徽标外溢：上 4、右 4（左 / 下为 0）。框架据此扩展损伤范围。
    fn paint_overflow(&self) -> kanesumi_element::Insets {
        kanesumi_element::Insets::new(0.0, 4.0, 4.0, 0.0)
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        Some(kanesumi_element::AccessInfo::new(kanesumi_element::AccessRole::Other, self.display_name.clone(), None, None))
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Align, Insets, LayoutProps, Widget, WidgetId};

    /// 徽标实际外溢方向：上 4、右 4。
    const OVERFLOW: Insets = Insets::new(0.0, 4.0, 4.0, 0.0);

    fn harness(pic: MetroPersonPicture, props: LayoutProps) -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(300.0, 200.0);
        let id = h.tree.insert_with(h.root(), pic, props);
        h.frame();
        (h, id)
    }

    fn start() -> LayoutProps {
        LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start)
    }

    fn badged() -> MetroPersonPicture {
        MetroPersonPicture {
            display_name: "John Smith".into(),
            badge_number: 7,
            ..MetroPersonPicture::default()
        }
    }

    #[test]
    fn default_size_and_passes_insurance_checks() {
        let (h, id) = harness(badged(), start());
        assert_eq!(h.rect(id).size.width, 96.0);
        assert_eq!(h.rect(id).size.height, 96.0);
        assert_eq!(
            h.tree
                .get::<MetroPersonPicture>(id)
                .unwrap()
                .paint_overflow(),
            OVERFLOW,
            "paint_overflow 必须与实际外溢方向一致"
        );
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, OVERFLOW);
    }

    /// V45：532 宽内容列里不给定宽，头像保持自然 96×96 并横向居中，角标随头像圆缘
    /// 而不是被拉伸的节点右缘（§16：Badge Margin `0,-4,-4,0`）。
    #[test]
    fn default_align_keeps_natural_size_and_badge_on_circle() {
        use kanesumi_element::widgets::Stack;

        let mut h = TestHarness::new(532.0, 400.0);
        let col = h.tree.insert(h.root(), Stack::column());
        let id = h.tree.insert(col, badged());
        h.frame();

        let rect = h.rect(id);
        assert_eq!(
            (rect.size.width, rect.size.height),
            (96.0, 96.0),
            "532 宽列里不被横向拉满：{rect:?}"
        );
        assert_eq!(rect.origin.x, (532.0 - 96.0) / 2.0, "横向居中：{rect:?}");

        let circle = MetroPersonPicture::circle_rect(rect);
        let badge = MetroPersonPicture::badge_rect(rect).expect("有角标");
        assert_eq!(
            badge.right(),
            circle.right() + 4.0,
            "角标右缘 = 头像圆缘 + 4，而非节点右缘：badge={badge:?} circle={circle:?}"
        );
        assert_eq!(
            badge.origin.y,
            circle.origin.y - 4.0,
            "角标上缘 = 头像圆上缘 - 4：badge={badge:?} circle={circle:?}"
        );
        let (bc, cc) = (badge.center(), circle.center());
        let dist = ((bc.x - cc.x).powi(2) + (bc.y - cc.y).powi(2)).sqrt();
        assert!(
            dist < circle.size.width / 2.0,
            "角标圆心落在头像圆内（缘上），不在被拉伸的节点右缘：badge_center={bc:?} circle_center={cc:?}"
        );
    }

    /// 压窄用例：头像被强制 40px 宽（短边取齐）后徽标仍只外溢 4px，三断言成立。
    #[test]
    fn squeezed_width_still_within() {
        let (h, id) = harness(
            badged(),
            start().with_width(Some(40.0)),
        );
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, OVERFLOW);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_two_words() {
        assert_eq!(initials_from_display_name("John Smith"), "JS");
        assert_eq!(initials_from_display_name("takahashi rinta"), "TR");
    }

    #[test]
    fn initials_single_word() {
        assert_eq!(initials_from_display_name("Ether"), "E");
    }

    #[test]
    fn initials_strips_trailing_brackets() {
        // "John Smith (OSG)" → "John Smith " → 两词 → JS
        assert_eq!(initials_from_display_name("John Smith (OSG)"), "JS");
        // "John [Smith]" → "John " → 单词 → J（上游同行为）
        assert_eq!(initials_from_display_name("John [Smith]"), "J");
    }

    #[test]
    fn initials_skip_leading_punctuation() {
        assert_eq!(initials_from_display_name("-John -Smith"), "JS");
    }

    #[test]
    fn initials_cjk_returns_empty() {
        assert_eq!(initials_from_display_name("张三"), "");
        assert_eq!(initials_from_display_name("李四"), "");
    }

    #[test]
    fn initials_empty_for_blank() {
        assert_eq!(initials_from_display_name("   "), "");
    }

    /// 徽标配色按规格：底 = 背景令牌且**不透明**，0.8 落在**描边**上。
    #[test]
    fn badge_colors_follow_composition_spec() {
        for scheme in [
            kanesumi_core::ColorScheme::Dark,
            kanesumi_core::ColorScheme::Light,
        ] {
            let theme = MetroTheme::for_scheme(scheme, kanesumi_core::Accent::default());
            let (fill, stroke) = MetroPersonPicture::badge_colors(&theme);
            assert_eq!(fill, theme.colors.background, "{scheme:?} 底色取背景令牌");
            assert_eq!(
                fill.a, 1.0,
                "{scheme:?} 底色必须不透明（规格的 #1A1A1A 无 alpha）"
            );
            assert_eq!(stroke.a, 0.8, "{scheme:?} 0.8 是描边强度");
            assert_eq!(
                stroke.r, theme.colors.divider.r,
                "{scheme:?} 描边取 divider"
            );
        }
    }

    #[test]
    fn actual_initials_prefers_explicit() {
        let pic = MetroPersonPicture::with_name("John Smith");
        assert_eq!(pic.actual_initials(), "JS");
        let pic2 = MetroPersonPicture {
            initials: Some("JT".into()),
            display_name: "John Smith".into(),
            ..MetroPersonPicture::default()
        };
        assert_eq!(pic2.actual_initials(), "JT");
    }

    #[test]
    fn circle_maintains_square() {
        let r = Rect::new(0.0, 0.0, 96.0, 64.0);
        let c = MetroPersonPicture::circle_rect(r);
        assert_eq!(c.size.width, 64.0);
        assert_eq!(c.size.height, 64.0);
    }

    #[test]
    fn initials_font_is_42_percent() {
        let style = MetroPersonPicture::initials_style(96.0);
        assert!((style.size - 96.0 * 0.42).abs() < 0.01);
    }

    #[test]
    fn badge_is_half_and_top_right() {
        let r = Rect::new(0.0, 0.0, 96.0, 96.0);
        let b = MetroPersonPicture::badge_rect(r).unwrap();
        assert_eq!(b.size.width, 48.0, "Badge = 50% of 边长");
        // 右上角 + 外溢 4px
        assert!((b.right() - (r.right() + 4.0)).abs() < 0.01);
        assert!((b.origin.y - (r.origin.y - 4.0)).abs() < 0.01);
    }

    #[test]
    fn badge_text_clamps() {
        let pic = MetroPersonPicture {
            badge_number: 150,
            ..MetroPersonPicture::default()
        };
        assert_eq!(pic.badge_text().as_deref(), Some("99+"));
        let pic2 = MetroPersonPicture {
            badge_number: 7,
            ..MetroPersonPicture::default()
        };
        assert_eq!(pic2.badge_text().as_deref(), Some("7"));
        let pic3 = MetroPersonPicture::default();
        assert_eq!(pic3.badge_text(), None);
    }
}
