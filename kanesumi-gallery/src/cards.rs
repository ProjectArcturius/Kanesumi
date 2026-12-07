// cards.rs —— 目录卡（dg-4）：GridView 的项模板，目录表一项一张。
//
// 卡 = 左图标 32 + 右侧「标题（base）+ 说明（caption，最多 2 行省略）」，
// 状态非 `None` 时右上角一枚文字 `MetroInfoBadge`。悬停 / 按下 / 焦点一律由
// `GridView` 的项壳负责：卡本身不画底、不画描边、不判状态，否则会盖住项壳的 tint。
//
// 尺寸 320 × 96 是临时值（见 `CANON_VS_TEMPORARY` T86）；不要把它当设计真值。

use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign, TextOverflow};
use kanesumi_controls::{InfoBadgeKind, ItemBuilder, MetroInfoBadge, SymbolIcon};
use kanesumi_core::{MetroTheme, Size, TextStyle, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{
    AccessInfo, AccessRole, Align, Insets, LayoutProps, MeasureCtx, PaintCtx, Widget,
};

use crate::catalog::{self, Category, ControlInfo, Status};

/// 控件卡宽（临时值，T86）。
pub const CARD_W: f32 = 320.0;
/// 控件卡高（临时值，T86）。
pub const CARD_H: f32 = 96.0;
/// 卡内边距。
pub const CARD_PAD: f32 = 12.0;
/// 卡与卡的间距；`GridView` 自己再加 GridViewItem 的 4 px 外边距。
pub const CARD_GAP: f32 = 8.0;
/// 左侧图标边长。
pub const ICON_SIZE: f32 = 32.0;
/// 图标与文字列之间的间距。
pub const ICON_TEXT_GAP: f32 = 12.0;
/// 文字列与右上角徽标的间距。
pub const BADGE_GAP: f32 = 12.0;
/// 标题与说明的行距。
const TEXT_GAP: f32 = 2.0;
/// 说明最多两行。
const SUMMARY_LINES: usize = 2;

/// 卡的 GridView 单元格（内容尺寸，不含 GridViewItem 的 4 px 外边距）。
pub const fn cell() -> Size {
    Size::new(CARD_W, CARD_H)
}

/// 一张控件卡。`b` 是 GridView 的项模板插入器，卡尺寸由 `b.push_with` 钉死。
pub fn control_card(b: &mut ItemBuilder<'_, '_>, info: &'static ControlInfo) {
    let theme = *b.theme();
    let badge = (info.status != Status::None).then(|| {
        let mut badge = MetroInfoBadge::icon(catalog::status_text(info.status));
        badge.kind = badge_kind(info.status);
        badge
    });
    let text_w = text_width(info, b.engine());

    let card = b.push_with(
        Border::new().padding(Insets::all(CARD_PAD)),
        LayoutProps::default()
            .with_width(Some(CARD_W))
            .with_height(Some(CARD_H)),
    );
    let row = b.push_into(card, Stack::row().with_spacing(ICON_TEXT_GAP));
    b.push_into_with(
        row,
        SymbolIcon::new(info.symbol)
            .with_size(ICON_SIZE)
            .with_color(ThemeColor::OnSurfaceVariant),
        LayoutProps::default().with_v_align(Align::Center),
    );

    // 文字列宽由 `text_width` 统一算（预热也要同一个数，见 [`prewarm_text`]）。
    let text = b.push_into_with(
        row,
        Stack::column().with_spacing(TEXT_GAP),
        LayoutProps::default()
            .with_width(Some(text_w.max(0.0)))
            .with_v_align(Align::Center),
    );
    b.push_into(
        text,
        Label::new(kanesumi_i18n::tr(info.title_key))
            .style(theme.typography.base)
            .color(ThemeColor::OnSurface),
    );
    b.push_into(
        text,
        SummaryText::new(
            kanesumi_i18n::tr(info.summary_key),
            theme.typography.caption,
        ),
    );

    if let Some(badge) = badge {
        b.push_into_with(
            row,
            badge,
            LayoutProps::default().with_v_align(Align::Start),
        );
    }
}

/// 一张分类卡：图标 + 类名 + 项数（首页「全部分类」）。
pub fn category_card(b: &mut ItemBuilder<'_, '_>, cat: Category, count: usize) {
    let theme = *b.theme();
    let card = b.push_with(
        Border::new().padding(Insets::all(CARD_PAD)),
        LayoutProps::default()
            .with_width(Some(CARD_W))
            .with_height(Some(CARD_H)),
    );
    let row = b.push_into(card, Stack::row().with_spacing(ICON_TEXT_GAP));
    b.push_into_with(
        row,
        SymbolIcon::new(cat.symbol())
            .with_size(ICON_SIZE)
            .with_color(ThemeColor::OnSurfaceVariant),
        LayoutProps::default().with_v_align(Align::Center),
    );
    let text_w = category_text_width();
    let text = b.push_into_with(
        row,
        Stack::column().with_spacing(TEXT_GAP),
        LayoutProps::default()
            .with_width(Some(text_w))
            .with_v_align(Align::Center),
    );
    b.push_into(
        text,
        Label::new(kanesumi_i18n::tr(cat.title_key()))
            .style(theme.typography.base)
            .color(ThemeColor::OnSurface),
    );
    b.push_into(
        text,
        Label::new(category_count_text(count))
            .style(theme.typography.caption)
            .color(ThemeColor::OnSurfaceVariant),
    );
}

/// 「N 个控件」（Fluent 参数在本模块集中处理，页面不拼文案）。
pub fn category_count_text(count: usize) -> String {
    let mut args = kanesumi_i18n::FluentArgs::new();
    args.set("count", count as i64);
    kanesumi_i18n::tr_args("gallery-category-count", &args)
}

/// 控件卡「文字列」的宽度：卡的固定宽减去内边距 / 图标 / 间距 / 右上角徽标。
///
/// 卡在 `Stack::row` 里、文字列宽度又被显式钉死，所以这个数与窗口尺寸无关 ——
/// 运行时预热（[`prewarm_text`]）可以照同一个数先把文字排好。
fn text_width(info: &ControlInfo, engine: &TextEngine) -> f32 {
    let badge_w = (info.status != Status::None).then(|| {
        let mut badge = MetroInfoBadge::icon(catalog::status_text(info.status));
        badge.kind = badge_kind(info.status);
        badge.measure(engine).width
    });
    let badge_w = badge_w.unwrap_or(0.0);
    CARD_W
        - 2.0 * CARD_PAD
        - ICON_SIZE
        - ICON_TEXT_GAP
        - badge_w
        - if badge_w > 0.0 { BADGE_GAP } else { 0.0 }
}

/// 分类卡「文字列」的宽度（分类卡没有徽标）。
fn category_text_width() -> f32 {
    CARD_W - 2.0 * CARD_PAD - ICON_SIZE - ICON_TEXT_GAP
}

/// 运行时预热：把目录里每张卡的标题 / 说明按真实宽度先排一遍（pf-4）。
///
/// 为什么要有：`Label` 与 `SummaryText` 的量测走 `measure_with_spacing_weighted` /
/// `layout_with_spacing_weighted`，换行是**逐折行点量前缀**的（O(n²) 次塑形）。
/// 冷缓存实测一段 30 字说明 1.1~1.5 ms，一页 12 张卡就是 7 ms 量级，全落在
/// 「点侧栏 → 新页首帧」的量测段。这里用**同一组实参**先调一遍，塑形缓存热了之后
/// 真实首帧的同一调用只要 0.02 ms（实测 100× 差）。
///
/// 参数必须与控件逐字一致（函数 / 字号 / 字距 / 字重 / 宽度），否则缓存键不同、
/// 预热等于白做；因此宽度取自 [`text_width`] 而不是另写一份。
pub fn prewarm_text(engine: &TextEngine, theme: &MetroTheme) {
    let base = theme.typography.base;
    let caption = theme.typography.caption;
    for info in catalog::CONTROLS {
        let width = text_width(info, engine).max(0.0);
        let title = kanesumi_i18n::tr(info.title_key);
        engine.measure_with_spacing_weighted(&title, base.size, base.letter_spacing_em, base.weight);
        engine.layout_with_spacing_weighted(
            &title,
            base.size,
            base.letter_spacing_em,
            width,
            base.weight,
        );
        let summary = kanesumi_i18n::tr(info.summary_key);
        engine.layout_with_spacing_weighted(
            &summary,
            caption.size,
            caption.letter_spacing_em,
            width.max(1.0),
            caption.weight,
        );
    }
    for cat in Category::ALL {
        let title = kanesumi_i18n::tr(cat.title_key());
        engine.measure_with_spacing_weighted(&title, base.size, base.letter_spacing_em, base.weight);
        engine.layout_with_spacing_weighted(
            &title,
            base.size,
            base.letter_spacing_em,
            category_text_width(),
            base.weight,
        );
    }
}

fn badge_kind(status: Status) -> InfoBadgeKind {
    match status {
        Status::New => InfoBadgeKind::Accent,
        Status::Updated => InfoBadgeKind::Success,
        Status::Preview => InfoBadgeKind::Caution,
        Status::None => InfoBadgeKind::Accent,
    }
}

/// 说明文字：最多两行，超出用省略号（`Label::wrap` 走 Clip，这里要 Ellipsis）。
struct SummaryText {
    text: String,
    style: TextStyle,
}

impl SummaryText {
    fn new(text: String, style: TextStyle) -> Self {
        Self { text, style }
    }
}

impl Widget for SummaryText {
    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
        let engine: &TextEngine = ctx.engine();
        let width = available.width.max(0.0);
        let lines = engine.layout_with_spacing_weighted(
            &self.text,
            self.style.size,
            self.style.letter_spacing_em,
            width.max(1.0),
            self.style.weight,
        );
        let count = lines.len().clamp(1, SUMMARY_LINES);
        let natural = lines.iter().map(|line| line.width).fold(0.0, f32::max);
        Size::new(
            natural.min(width),
            engine.text_block_height(self.style, count),
        )
    }

    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        scene.text_with_options(
            self.text.clone(),
            ctx.rect(),
            ThemeColor::OnSurfaceVariant.resolve(ctx.theme()),
            self.style,
            TextAlign::Left,
            true,
            Some(SUMMARY_LINES),
            TextOverflow::Ellipsis,
        );
    }

    fn default_align(&self) -> (Align, Align) {
        (Align::Stretch, Align::Center)
    }

    fn accessibility(&self) -> Option<AccessInfo> {
        Some(AccessInfo::new(
            AccessRole::Label,
            self.text.clone(),
            None,
            None,
        ))
    }
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::GridView;

    /// 预热只是「先把缓存焐热」，不得改变排版结果（pf-4 的「不改视觉终态」在文字层的对应断言）。
    #[test]
    fn prewarm_text_does_not_change_layout() {
        let Some(font) = kanesumi_harness::platform::find_font() else {
            eprintln!("skip: 本机无测试字体");
            return;
        };
        let Ok(engine) = TextEngine::load(&font) else {
            eprintln!("skip: 字体加载失败");
            return;
        };
        let theme = kanesumi_core::MetroTheme::default();
        let info = &catalog::CONTROLS[0];
        let width = text_width(info, &engine).max(1.0);
        let caption = theme.typography.caption;
        let summary = kanesumi_i18n::tr(info.summary_key);

        let before = engine.layout_with_spacing_weighted(
            &summary,
            caption.size,
            caption.letter_spacing_em,
            width,
            caption.weight,
        );
        prewarm_text(&engine, &theme);
        let after = engine.layout_with_spacing_weighted(
            &summary,
            caption.size,
            caption.letter_spacing_em,
            width,
            caption.weight,
        );
        assert_eq!(before.len(), after.len(), "预热改变了行数");
        for (a, b) in before.iter().zip(after.iter()) {
            assert_eq!(a.width, b.width, "预热改变了行宽（换行点会跟着变）");
            assert_eq!(a.cluster_offsets, b.cluster_offsets, "预热改变了簇边界");
        }
    }

    use kanesumi_harness::element::WidgetId;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Border;

    use super::*;

    fn descendants(h: &TestHarness, root: WidgetId) -> Vec<WidgetId> {
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            out.push(id);
            stack.extend(h.tree.children(id).iter().copied());
        }
        out
    }

    fn grid_with(info: &'static ControlInfo) -> (TestHarness, WidgetId) {
        kanesumi_i18n::register(crate::GALLERY);
        let mut h = TestHarness::with_theme(700.0, 300.0, kanesumi_core::MetroTheme::ether_dark());
        let grid = h.tree.insert(
            h.root(),
            GridView::new(1, cell(), move |b, _| control_card(b, info)).with_entrance(false),
        );
        h.frame();
        h.frame();
        (h, grid)
    }

    /// 卡 = 320×96，图标 32，徽标贴右上角。
    #[test]
    fn card_is_320x96_with_top_right_badge() {
        let info = catalog::control("combo-box").unwrap();
        let (h, grid) = grid_with(info);
        let ids = descendants(&h, grid);
        let card = ids
            .iter()
            .filter_map(|id| h.tree.get::<Border>(*id).map(|_| *id))
            .find(|id| {
                let r = h.rect(*id);
                (r.size.width - CARD_W).abs() < 0.5 && (r.size.height - CARD_H).abs() < 0.5
            })
            .expect("没找到 320×96 的卡");
        let card_rect = h.rect(card);
        let icon = ids
            .iter()
            .copied()
            .find(|id| h.tree.get::<SymbolIcon>(*id).is_some())
            .expect("卡里应有 SymbolIcon");
        let icon_rect = h.rect(icon);
        assert!(
            (icon_rect.size.width - ICON_SIZE).abs() < 0.5,
            "{icon_rect:?}"
        );
        assert!(
            (icon_rect.center().y - card_rect.center().y).abs() < 0.5,
            "图标应与卡中线对齐：icon={icon_rect:?} card={card_rect:?}"
        );
        let title = ids
            .iter()
            .copied()
            .find(|id| h.tree.get::<Label>(*id).is_some())
            .expect("卡里应有标题");
        let title_rect = h.rect(title);
        let text_col = h.tree.parent(title).expect("标题所在文字列");
        let text_rect = h.rect(text_col);
        assert!(
            (text_rect.center().y - card_rect.center().y).abs() < 0.5,
            "文字块应与卡中线对齐：text={text_rect:?} card={card_rect:?}"
        );
        assert!(
            (title_rect.center().y - (text_rect.origin.y + 11.0)).abs() < 0.5,
            "标题应贴文字列顶（base 行高 22）：{title_rect:?} {text_rect:?}"
        );
        assert!(
            title_rect.center().y < icon_rect.center().y,
            "标题在文字块顶部，应高于图标中线：{icon_rect:?} {title_rect:?}"
        );
        let badge = ids
            .iter()
            .copied()
            .find(|id| h.tree.get::<MetroInfoBadge>(*id).is_some())
            .expect("New 卡应有徽标");
        let badge_rect = h.rect(badge);
        assert!(
            (badge_rect.right() - (card_rect.right() - CARD_PAD)).abs() < 0.5,
            "徽标应贴右上角：badge={badge_rect:?} card={card_rect:?}"
        );
        assert!(
            (badge_rect.origin.y - (card_rect.origin.y + CARD_PAD)).abs() < 0.5,
            "徽标顶部应贴卡内边距：badge={badge_rect:?} card={card_rect:?}"
        );
    }

    /// 说明最多两行：更长的文本量测高度仍封顶在 2 行。
    #[test]
    fn summary_is_capped_to_two_lines() {
        kanesumi_i18n::register(crate::GALLERY);
        let theme = kanesumi_core::MetroTheme::ether_dark();
        let text =
            "这是一句故意写得非常长的说明，用来验证第三行会被截掉而不是把卡片撑高。".repeat(2);
        let mut h = TestHarness::with_theme(400.0, 400.0, theme);
        let style = theme.typography.caption;
        let id = h.tree.insert_with(
            h.root(),
            SummaryText::new(text.clone(), style),
            LayoutProps::default().with_width(Some(120.0)),
        );
        h.frame();
        let lines = h
            .engine
            .layout_with_spacing_weighted(
                &text,
                style.size,
                style.letter_spacing_em,
                120.0,
                style.weight,
            )
            .len();
        assert!(lines > 2, "夹具应超过两行：{lines}");
        let capped = h.engine.text_block_height(style, 2);
        assert!(
            (h.rect(id).size.height - capped).abs() < 0.5,
            "高度应封顶 2 行：{:?} vs {capped}",
            h.rect(id).size
        );
    }

    #[test]
    fn none_status_has_no_badge() {
        let info = catalog::control("button").unwrap();
        assert_eq!(info.status, Status::None);
        let (h, grid) = grid_with(info);
        let ids = descendants(&h, grid);
        assert!(
            !ids.iter()
                .any(|id| h.tree.get::<MetroInfoBadge>(*id).is_some()),
            "无状态卡不应有徽标"
        );
    }
}
