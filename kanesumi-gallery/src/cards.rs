// cards.rs —— 目录卡（dg-4，dg-9 改照 XCG 1.1.1.0 真机）：GridView 的项模板，目录表一项一张。
//
// 卡 = 左图标 36（内边 12）+ 右侧「标题（强调色，x 64）+ 说明（body，最多 4 行省略）」。
// 卡底由 GridView 项壳画（`GridView::with_item_fill`），卡本身**不画底、不画描边、不带状态徽标**
// —— 真机 1.1.1.0 卡片没有右上角徽标；实心底放项壳也是为了不盖掉悬停 / 按下反馈。
//
// 尺寸 345 × 140 与间距 20 取自 2026-12-07 真机采样（`SAMPLING_2026-12-07.md` §二）；
// 登记见 `CANON_VS_TEMPORARY` T86。

use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign, TextOverflow};
use kanesumi_controls::{ItemBuilder, SymbolIcon};
use kanesumi_core::{MetroTheme, Size, TextStyle, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{
    AccessInfo, AccessRole, Align, Insets, LayoutProps, MeasureCtx, PaintCtx, Widget,
};

use crate::catalog::{self, ControlInfo};

/// 控件卡宽（真机 345，T86）。
pub const CARD_W: f32 = 345.0;
/// 控件卡高（真机 140，T86）。
pub const CARD_H: f32 = 140.0;
/// 窄档卡高：真机窄档单列卡 697 × 150 物理 = 558 × 120 逻辑（dg-10 §四-2）。
pub const CARD_H_NARROW: f32 = 120.0;
/// 卡内边距（真机图标内边 12）。
pub const CARD_PAD: f32 = 12.0;
/// 卡与卡的**额外**间距：GridView 的项壳自带 4 px 外边距，故 16 + 4 = 视觉 20（真机）。
pub const CARD_GAP: f32 = 16.0;
/// 左侧图标边长（真机 45 物理 / 36 逻辑）。
pub const ICON_SIZE: f32 = 36.0;
/// 图标与文字列之间的间距：12（内边） + 36（图标） + 16 = 64，即真机标题起点。
pub const ICON_TEXT_GAP: f32 = 16.0;
/// 文字列右内边距。
const TEXT_PAD_R: f32 = 12.0;
/// 标题与说明的行距。
const TEXT_GAP: f32 = 2.0;
/// 说明最多四行（真机 4 行、末行省略号）。
const SUMMARY_LINES: usize = 4;

/// 卡的 GridView 单元格（内容尺寸，不含 GridViewItem 的 4 px 外边距）。
///
/// 宽是**最小列宽**：宽 / 中档固定 345（真机两列左对齐），窄档由
/// `GridView::with_fluid(true)` 拉满可用宽（真机 558），高降为 120。
pub const fn cell_for(class: kanesumi_core::sizes::WidthClass) -> Size {
    match class {
        kanesumi_core::sizes::WidthClass::Minimal => Size::new(CARD_W, CARD_H_NARROW),
        kanesumi_core::sizes::WidthClass::Compact
        | kanesumi_core::sizes::WidthClass::Expanded => Size::new(CARD_W, CARD_H),
    }
}

/// 宽档单元格（旧调用点 / 预热用的缺省）。
pub const fn cell() -> Size {
    cell_for(kanesumi_core::sizes::WidthClass::Expanded)
}

/// 一张控件卡。`b` 是 GridView 的项模板插入器；卡宽取 [`ItemBuilder::cell`]
/// （流体网格里随视口变），高度按内容尺寸钉死。
pub fn control_card(b: &mut ItemBuilder<'_, '_>, info: &'static ControlInfo) {
    let theme = *b.theme();
    let cell = b.cell();
    let text_w = text_width_for(cell.width);

    let card = b.push_with(
        Border::new().padding(Insets::all(CARD_PAD)),
        LayoutProps::default()
            .with_width(Some(cell.width))
            .with_height(Some(cell.height)),
    );
    let row = b.push_into(card, Stack::row().with_spacing(ICON_TEXT_GAP));
    b.push_into_with(
        row,
        SymbolIcon::new(info.symbol)
            .with_size(ICON_SIZE)
            .with_color(ThemeColor::OnSurfaceVariant),
        LayoutProps::default().with_v_align(Align::Start),
    );

    // 文字列宽由 `text_width` 统一算（预热也要同一个数，见 [`prewarm_text`]）。
    let text = b.push_into_with(
        row,
        Stack::column().with_spacing(TEXT_GAP),
        LayoutProps::default()
            .with_width(Some(text_w.max(0.0)))
            .with_v_align(Align::Start),
    );
    b.push_into(
        text,
        Label::new(kanesumi_i18n::tr(info.title_key))
            .style(theme.typography.body)
            .color(ThemeColor::Primary),
    );
    b.push_into(
        text,
        SummaryText::new(kanesumi_i18n::tr(info.summary_key), theme.typography.body),
    );
}

/// 控件卡「文字列」的宽度：卡宽减去内边距 / 图标 / 间距 / 右内边距。
///
/// 卡在 `Stack::row` 里、文字列宽度又被显式钉死，所以这个数只随卡片宽变 ——
/// 流体网格的窄档卡（宽 558）文字列因此比宽档（宽 345）多 213。
fn text_width_for(card_w: f32) -> f32 {
    card_w - 2.0 * CARD_PAD - ICON_SIZE - ICON_TEXT_GAP - TEXT_PAD_R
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
/// 预热等于白做；因此宽度取自 [`text_width_for`] 而不是另写一份。
pub fn prewarm_text(engine: &TextEngine, theme: &MetroTheme) {
    let body = theme.typography.body;
    let width = text_width_for(CARD_W).max(1.0);
    for info in catalog::CONTROLS {
        let title = kanesumi_i18n::tr(info.title_key);
        engine.measure_with_spacing_weighted(
            &title,
            body.size,
            body.letter_spacing_em,
            body.weight,
        );
        engine.layout_with_spacing_weighted(
            &title,
            body.size,
            body.letter_spacing_em,
            width,
            body.weight,
        );
        let summary = kanesumi_i18n::tr(info.summary_key);
        engine.layout_with_spacing_weighted(
            &summary,
            body.size,
            body.letter_spacing_em,
            width,
            body.weight,
        );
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
        let width = text_width_for(CARD_W).max(1.0);
        let body = theme.typography.body;
        let summary = kanesumi_i18n::tr(info.summary_key);

        let before = engine.layout_with_spacing_weighted(
            &summary,
            body.size,
            body.letter_spacing_em,
            width,
            body.weight,
        );
        prewarm_text(&engine, &theme);
        let after = engine.layout_with_spacing_weighted(
            &summary,
            body.size,
            body.letter_spacing_em,
            width,
            body.weight,
        );
        assert_eq!(before.len(), after.len(), "预热改变了行数");
        for (a, b) in before.iter().zip(after.iter()) {
            assert_eq!(a.width, b.width, "预热改变了行宽（换行点会跟着变）");
            assert_eq!(a.cluster_offsets, b.cluster_offsets, "预热改变了簇边界");
        }
    }

    use kanesumi_controls::MetroInfoBadge;
    use kanesumi_core::Brush;
    use kanesumi_harness::element::WidgetId;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Border;

    use super::*;
    use crate::catalog::Status;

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

    /// 卡 = 345×140，图标 36 贴内边 12，标题在 x 64、强调色、Body 级；不带状态徽标。
    #[test]
    fn card_is_345x140_with_icon_12_and_title_at_64() {
        // combo-box 带 New 标记：徽标时代它是最容易被画上角标的一项。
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
            .expect("没找到 345×140 的卡");
        let card_rect = h.rect(card);
        let icon = ids
            .iter()
            .copied()
            .find(|id| h.tree.get::<SymbolIcon>(*id).is_some())
            .expect("卡里应有 SymbolIcon");
        let icon_rect = h.rect(icon);
        assert!(
            (icon_rect.size.width - ICON_SIZE).abs() < 0.5,
            "图标应为 36：{icon_rect:?}"
        );
        assert!(
            (icon_rect.origin.x - (card_rect.origin.x + CARD_PAD)).abs() < 0.5
                && (icon_rect.origin.y - (card_rect.origin.y + CARD_PAD)).abs() < 0.5,
            "图标应贴内边 12：icon={icon_rect:?} card={card_rect:?}"
        );
        let title = ids
            .iter()
            .copied()
            .find(|id| h.tree.get::<Label>(*id).is_some())
            .expect("卡里应有标题");
        let title_rect = h.rect(title);
        assert!(
            (title_rect.origin.x - (card_rect.origin.x + 64.0)).abs() < 0.5,
            "标题应起于 x 64：title={title_rect:?} card={card_rect:?}"
        );
        let label = h.tree.get::<Label>(title).expect("刚判过");
        assert_eq!(
            label.color,
            Some(Brush::Theme(ThemeColor::Primary)),
            "标题应为强调色"
        );
        let body = kanesumi_core::MetroTheme::ether_dark().typography.body;
        assert_eq!(label.style, Some(body), "标题应为 Body 级（15/22）");
        assert!(
            !ids.iter()
                .any(|id| h.tree.get::<MetroInfoBadge>(*id).is_some()),
            "真机 1.1.1.0 卡片没有右上角状态徽标"
        );
    }

    /// 说明最多两行：更长的文本量测高度仍封顶在 2 行。
    #[test]
    fn summary_is_capped_to_four_lines() {
        kanesumi_i18n::register(crate::GALLERY);
        let theme = kanesumi_core::MetroTheme::ether_dark();
        let text =
            "这是一句故意写得非常长的说明，用来验证第五行会被截掉而不是把卡片撑高。".repeat(3);
        let mut h = TestHarness::with_theme(400.0, 400.0, theme);
        let style = theme.typography.body;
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
        assert!(lines > 4, "夹具应超过四行：{lines}");
        let capped = h.engine.text_block_height(style, 4);
        assert!(
            (h.rect(id).size.height - capped).abs() < 0.5,
            "高度应封顶 4 行：{:?} vs {capped}",
            h.rect(id).size
        );
    }

    #[test]
    fn status_does_not_change_card_geometry() {
        // 无状态项与带状态项同一套几何（徽标已删）。
        let info = catalog::control("button").unwrap();
        assert_eq!(info.status, Status::None);
        let (h, grid) = grid_with(info);
        let ids = descendants(&h, grid);
        assert!(
            ids.iter()
                .any(|id| (h.rect(*id).size.width - CARD_W).abs() < 0.5),
            "无状态卡也应是 345 宽"
        );
        assert!(
            !ids.iter()
                .any(|id| h.tree.get::<MetroInfoBadge>(*id).is_some()),
            "无状态卡不应有徽标"
        );
    }
}
