// home.rs —— 落地页 All controls / What's New / 分类页 / 搜索结果页（dg-4，dg-9 改照真机）。
//
// 真机 XCG 1.1.1.0：落地页是 All controls（250 高横幅 + 白标题 + 全部项字母序卡片网格），
// What's New 是另一条横幅 + 带状态标记的卡片（不分段），分类页只有页标题 + 网格。
// 三段式首页（New / Updated / Preview）在 dg-9 删除。参 SAMPLING_2026-12-07.md §二。

use kanesumi_controls::symbol::Symbol;
use kanesumi_controls::{GridView, SelectionMode, SymbolIcon};
use kanesumi_core::{Color, ThemeColor};
use kanesumi_harness::element::layout::GridLength;
use kanesumi_harness::element::widgets::{Border, Grid, Label, Stack};
use kanesumi_harness::element::{Align, Insets, LayoutProps, WidgetId};

use crate::cards;
use crate::catalog::{self, Category, ControlInfo};
use crate::page::PageBuilder;
use crate::search;

/// 横幅高度（XCG 1.1.1.0 的 250 px 视差横幅；本卡用元素树拼贴，不用位图资产）。
pub const BANNER_H: f32 = 250.0;
/// 横幅内边距。
const BANNER_PAD: f32 = 16.0;
/// 横幅标题内边距：真机标题在横幅左上（x ≈ 14.4、y ≈ 4.8 逻辑像素），取 16 / 8。
const BANNER_TITLE_PAD: Insets = Insets::new(16.0, 8.0, 16.0, 0.0);
/// 横幅里控件示例卡的列数（4 张卡 + 1 格分类符号）。
const BANNER_COLS: usize = 5;

/// 横幅底：真机是一张位图照片，本仓没有授权资产（dg-6 起用元素树拼贴替代）。
///
/// 拼贴需要一个**足够深**的底：标题按真机是白色细体，若沿用浅色 `SurfaceVariant`，
/// 浅色主题下白字会糊在浅灰上。这里取中性深灰当「照片替身」，两种主题同一底色，
/// 登记 `CANON_VS_TEMPORARY` T88。
fn banner_base() -> Color {
    Color::from_hex(0x26_26_26)
}
/// 横幅标题色：压在「照片」上的固定白（不随主题，参 [`banner_base`]）。
fn banner_title_color() -> Color {
    Color::from_hex(0xFF_FF_FF)
}

/// 落地页 All controls：250 高横幅 + 页标题压在横幅左上 + 全部目录项（标题字母序）网格。
pub fn all_controls(p: &mut PageBuilder<'_>) {
    banner(p, "gallery-all-controls");
    let items = catalog::all_by_title();
    let id = control_grid(p, &items);
    p.shared().borrow_mut().all_controls_grid = Some(id);
}

/// What's New：同款横幅 + 标题 + 所有 `status != None` 的卡片（真机不分段）。
pub fn whats_new(p: &mut PageBuilder<'_>) {
    banner(p, "gallery-nav-whats-new");
    let items = catalog::recent_controls();
    let id = control_grid(p, &items);
    p.shared().borrow_mut().whats_new_grid = Some(id);
}

/// 横幅：通栏（不吃页边距）+ 元素树拼贴 + 白色 Header 级标题压在左上。
///
/// 标题与拼贴放进同一个 Grid 单元格叠放；横幅高度由定高的 Grid 给出。
fn banner(p: &mut PageBuilder<'_>, title_key: &str) {
    let theme = *p.theme();
    let title = kanesumi_i18n::tr(title_key);
    let grid = p.bleed(
        LayoutProps::default().with_height(Some(BANNER_H)),
        Grid::new(vec![GridLength::star()], vec![GridLength::star()]),
    );
    let banner = p.tree().insert_with(
        grid,
        Border::new()
            .background(banner_base())
            .padding(Insets::all(BANNER_PAD)),
        LayoutProps::default()
            .with_h_align(Align::Stretch)
            .with_v_align(Align::Stretch),
    );
    let collage = p.tree().insert_with(
        banner,
        Grid::new(
            vec![GridLength::star()],
            (0..BANNER_COLS).map(|_| GridLength::star()).collect(),
        )
        .with_gap(0.0, 12.0),
        // 顶部让出标题行（8 内边 + 56 行高 + 余量）：拼贴第一列在白卡上，白色标题压上去
        // 会看不见（dg-9 首次截图实测）。真机照片本身够暗，这里用留白换可读性。
        LayoutProps::default()
            .with_margin(Insets::new(0.0, 56.0, 0.0, 0.0))
            .with_h_align(Align::Stretch)
            .with_v_align(Align::Stretch),
    );
    // 错落的高度与竖向对齐拼出层次；内容只放符号 + 名称，横幅里的控件不接交互。
    let cards: [(&str, Symbol, f32, Align); 4] = [
        ("control-button", Symbol::Edit, 132.0, Align::Start),
        ("control-toggle-switch", Symbol::Switch, 112.0, Align::Center),
        ("control-list-view", Symbol::List, 152.0, Align::End),
        ("control-calendar-view", Symbol::CalendarDay, 124.0, Align::Center),
    ];
    for (col, (title_key, symbol, height, align)) in cards.into_iter().enumerate() {
        let card = p.tree().insert_with(
            collage,
            // 卡底用 Background 而不是 Surface：深底上白卡（浅色）与黑卡（深色）都要能分层。
            Border::new()
                .background(ThemeColor::Background)
                .stroke(ThemeColor::ControlStroke, 1.0)
                .padding(Insets::all(12.0)),
            LayoutProps::in_cell(0, col)
                .with_height(Some(height))
                .with_v_align(align),
        );
        let column = p.tree().insert(card, Stack::column().with_spacing(8.0));
        p.tree().insert(
            column,
            SymbolIcon::new(symbol)
                .with_size(28.0)
                .with_color(ThemeColor::OnSurfaceVariant),
        );
        p.tree().insert(
            column,
            Label::new(kanesumi_i18n::tr(title_key))
                .style(theme.typography.base)
                .color(ThemeColor::OnSurface),
        );
    }
    // 分类符号格：9 个真机分组排 3×3（Kanesumi 自留分类不进横幅）。
    let tile = p.tree().insert_with(
        collage,
        Border::new()
            .background(ThemeColor::Background)
            .stroke(ThemeColor::ControlStroke, 1.0)
            .padding(Insets::all(12.0)),
        LayoutProps::in_cell(0, BANNER_COLS - 1)
            .with_height(Some(160.0))
            .with_v_align(Align::Center),
    );
    let symbols = p.tree().insert(
        tile,
        Grid::new(
            (0..3).map(|_| GridLength::star()).collect(),
            (0..3).map(|_| GridLength::star()).collect(),
        )
        .with_gap(6.0, 6.0),
    );
    let cats: Vec<Category> = Category::ALL
        .iter()
        .copied()
        .filter(|cat| *cat != Category::Kanesumi)
        .take(9)
        .collect();
    for (i, cat) in cats.into_iter().enumerate() {
        p.tree().insert_with(
            symbols,
            SymbolIcon::new(cat.symbol())
                .with_size(20.0)
                .with_color(ThemeColor::OnSurfaceVariant),
            LayoutProps::in_cell(i / 3, i % 3),
        );
    }
    // 标题压在同一格左上：46 pt / 细体 / 固定白（真机 Header 级）。
    let title_box = p.tree().insert_with(
        grid,
        Border::new().padding(BANNER_TITLE_PAD),
        LayoutProps::in_cell(0, 0)
            .with_h_align(Align::Start)
            .with_v_align(Align::Start),
    );
    p.tree().insert(
        title_box,
        Label::new(title)
            .style(theme.typography.header)
            .color(banner_title_color()),
    );
}

/// 分类页：页标题（Title 级，左 24）+ 该组卡片网格，**无横幅**（真机如此）。
pub fn category(p: &mut PageBuilder<'_>, cat: Category) {
    p.page_title(cat.title_key());
    p.gap(32.0);
    let items: Vec<&'static ControlInfo> = catalog::in_category(cat).collect();
    let id = control_grid(p, &items);
    {
        let shared = p.shared();
        let mut shared = shared.borrow_mut();
        shared.category_grid = Some(id);
        shared.category_page = Some(cat);
    }
}

/// 搜索结果：命中项卡片网格；0 结果给一句「没有找到 “xxx”」。
pub fn search_results(p: &mut PageBuilder<'_>) {
    let query = p.search_query();
    let body = p.theme().typography.body;
    let subtitle = p.theme().typography.subtitle;
    p.title("gallery-search-results");
    p.gap(8.0);
    p.text(
        with_query("gallery-search-summary", &query),
        body,
        ThemeColor::OnSurfaceVariant,
    );
    p.gap(24.0);
    let hits = search::hits(&query);
    if hits.is_empty() {
        p.text(
            with_query("gallery-search-empty", &query),
            subtitle,
            ThemeColor::OnSurfaceVariant,
        );
        return;
    }
    let items: Vec<&'static ControlInfo> = hits.iter().map(|hit| hit.info).collect();
    let id = control_grid(p, &items);
    p.shared().borrow_mut().search_grid = Some(id);
}

/// 目录卡网格的统一参数：345×140、视觉间距 20、不选中（点击即导航）、无入场动画。
///
/// 卡底交给 GridView 的项壳（`with_item_fill`）：卡模板自己是透明的，否则实心卡底会
/// 盖掉项壳的悬停 / 按下反馈。
fn control_grid(p: &mut PageBuilder<'_>, items: &[&'static ControlInfo]) -> WidgetId {
    let fill = p.theme().colors.card_fill;
    let items = items.to_vec();
    let grid = GridView::new(items.len(), cards::cell(), move |b, i| {
        cards::control_card(b, items[i]);
    })
    .with_spacing(cards::CARD_GAP)
    .with_selection_mode(SelectionMode::None)
    .with_item_fill(Some(fill))
    .with_entrance(false);
    p.widget(grid)
}

/// Fluent 参数：查询串。
fn with_query(key: &str, query: &str) -> String {
    let mut args = kanesumi_i18n::FluentArgs::new();
    args.set("query", query);
    kanesumi_i18n::tr_args(key, &args)
}

#[cfg(test)]
mod tests {
    use kanesumi_core::{Brush, Color, MetroTheme};
    use kanesumi_harness::element::WidgetId;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Border;

    use super::*;
    use crate::page::SharedPage;

    fn build(page: impl FnOnce(&mut PageBuilder<'_>), width: f32) -> (TestHarness, SharedPage) {
        kanesumi_i18n::register(crate::GALLERY);
        let mut h = TestHarness::with_theme(width, 900.0, MetroTheme::ether_dark());
        let host = h.tree.insert(h.root(), Border::new());
        let shared = SharedPage::default();
        {
            let mut builder =
                PageBuilder::new(&mut h.tree, host, MetroTheme::ether_dark(), shared.clone());
            page(&mut builder);
        }
        h.frame();
        h.frame();
        (h, shared)
    }

    fn descendants(h: &TestHarness, root: WidgetId) -> Vec<WidgetId> {
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            out.push(id);
            stack.extend(h.tree.children(id).iter().copied());
        }
        out
    }

    fn labels(h: &TestHarness, root: WidgetId) -> Vec<String> {
        descendants(h, root)
            .into_iter()
            .filter_map(|id| h.tree.get::<Label>(id).map(|label| label.text.clone()))
            .collect()
    }

    fn grid_count(h: &TestHarness, id: Option<WidgetId>) -> usize {
        let id = id.expect("页里应有网格");
        h.tree
            .get::<GridView>(id)
            .map_or_else(|| panic!("{id:?} 不是 GridView"), GridView::item_count)
    }

    /// 落地页横幅：250 高、**通栏**（左缘 0、跨满内容宽）、标题白 46 pt 压在横幅左上，
    /// 网格从页边距 24 起排。参 XCG 1.1.1.0 真机截图 `L-wide-allcontrols.png`。
    #[test]
    fn banner_is_full_bleed_250_with_header_title() {
        let (h, shared) = build(all_controls, 1200.0);
        let ids = descendants(&h, h.tree.root());
        let borders: Vec<WidgetId> = ids
            .iter()
            .copied()
            .filter(|id| h.tree.get::<Border>(*id).is_some())
            .collect();
        let banner = borders
            .iter()
            .copied()
            .find(|id| (h.rect(*id).size.height - BANNER_H).abs() < 0.5)
            .expect("应有 250 高的横幅");
        let banner_rect = h.rect(banner);
        assert!(
            banner_rect.origin.x.abs() < 0.5,
            "横幅应通栏（不吃页边距）：{banner_rect:?}"
        );
        assert!(
            banner_rect.size.width > 1100.0,
            "横幅应铺满内容区（扣除滚动条让位）：{banner_rect:?}"
        );

        // 横幅里 4 张控件示例卡 + 1 格分类符号（高度见 `banner()` 的卡片表）。
        for height in [132.0, 112.0, 152.0, 124.0, 160.0] {
            assert!(
                borders
                    .iter()
                    .any(|id| (h.rect(*id).size.height - height).abs() < 0.5),
                "横幅缺 {height} 高的拼贴块"
            );
        }

        let title = ids
            .iter()
            .copied()
            .find(|id| {
                h.tree
                    .get::<Label>(*id)
                    .is_some_and(|label| label.text == "全部控件")
            })
            .expect("横幅标题");
        let title_rect = h.rect(title);
        let label = h.tree.get::<Label>(title).expect("刚判过");
        assert_eq!(
            label.style.expect("标题应有样式").size,
            MetroTheme::ether_dark().typography.header.size,
            "横幅标题应按 Header 级（46）"
        );
        assert_eq!(
            label.color,
            Some(Brush::Solid(Color::from_hex(0xFF_FF_FF))),
            "横幅标题应为白色"
        );
        assert!(
            title_rect.origin.x >= banner_rect.origin.x
                && title_rect.origin.y >= banner_rect.origin.y
                && title_rect.bottom() <= banner_rect.bottom(),
            "标题应压在横幅内：title={title_rect:?} banner={banner_rect:?}"
        );

        let grid = h.rect(shared.borrow().all_controls_grid.expect("全部控件网格"));
        assert!(
            (grid.origin.x - 24.0).abs() < 0.5,
            "网格应从页边距 24 起排：{grid:?}"
        );
        assert!(
            (banner_rect.size.width - (grid.size.width + 48.0)).abs() < 0.5,
            "横幅 = 网格宽 + 两侧页边距：banner={banner_rect:?} grid={grid:?}"
        );
    }

    /// 落地页 = All controls：全部目录项、按标题字母序，单一网格（没有 New / Updated / Preview 段）。
    #[test]
    fn all_controls_page_lists_everything_in_title_order() {
        let (h, shared) = build(all_controls, 900.0);
        let id = shared.borrow().all_controls_grid.expect("全部控件页缺网格");
        assert_eq!(grid_count(&h, Some(id)), catalog::CONTROLS.len());
        let titles: Vec<String> = catalog::all_by_title()
            .iter()
            .map(|info| kanesumi_i18n::tr(info.title_key))
            .collect();
        let mut sorted = titles.clone();
        sorted.sort();
        assert_eq!(titles, sorted, "全部控件应按标题排序");
        let texts = labels(&h, id);
        let first = &titles[0];
        assert!(
            texts.contains(first),
            "首屏应出现第一张卡「{first}」：{texts:?}"
        );
    }

    /// What's New：同款横幅 + 所有 `status != None` 的项，**不分段**（没有段标题）。
    #[test]
    fn whats_new_lists_flagged_items_without_sections() {
        let (h, shared) = build(whats_new, 1200.0);
        let id = shared.borrow().whats_new_grid.expect("What's New 缺网格");
        let items = catalog::recent_controls();
        assert_eq!(grid_count(&h, Some(id)), items.len());
        assert!(
            !items.is_empty(),
            "目录里应有带状态标记的项，否则 What's New 是空页"
        );
        let texts = labels(&h, h.tree.root());
        assert!(
            texts.iter().any(|t| t == "新增功能"),
            "What's New 应有横幅标题：{texts:?}"
        );
        let first = kanesumi_i18n::tr(items[0].title_key);
        assert!(
            texts.contains(&first),
            "首屏应出现第一张卡「{first}」：{texts:?}"
        );
        // 三段时代的段标题（新增 / 更新 / 预览）不得再出现。
        for heading in ["新增", "更新", "预览"] {
            assert!(
                !texts.iter().any(|t| t == heading),
                "What's New 不应再有段标题「{heading}」：{texts:?}"
            );
        }
    }

    /// 分类页：页标题（Title 级 24，左 24）+ 该组卡片网格，无横幅。
    #[test]
    fn category_page_has_title_at_24_and_its_controls() {
        let (h, shared) = build(|p| category(p, Category::Commanding), 900.0);
        let items: Vec<_> = catalog::in_category(Category::Commanding).collect();
        let id = shared.borrow().category_grid.expect("分类页缺网格");
        assert_eq!(grid_count(&h, Some(id)), items.len());
        let texts = labels(&h, id);
        let first = kanesumi_i18n::tr(items[0].title_key);
        assert!(texts.contains(&first), "分类页缺「{first}」：{texts:?}");
        assert!(
            !texts.iter().any(|t| t == "下拉框"),
            "别类控件不应出现：{texts:?}"
        );

        let title = descendants(&h, h.tree.root())
            .into_iter()
            .find(|id| {
                h.tree
                    .get::<Label>(*id)
                    .is_some_and(|label| label.text == "命令")
            })
            .expect("分类页应有页标题");
        let rect = h.rect(title);
        assert!(
            (rect.origin.x - 24.0).abs() < 0.5,
            "页标题应从页边距 24 起：{rect:?}"
        );
        assert_eq!(
            h.tree
                .get::<Label>(title)
                .unwrap()
                .style
                .expect("标题应有样式")
                .size,
            crate::page::PAGE_TITLE_SIZE,
            "分类页标题应为 Title 级 24"
        );
        let grid = h.rect(id);
        assert!(
            (grid.origin.x - 24.0).abs() < 0.5,
            "网格应从页边距 24 起：{grid:?}"
        );
        assert!(
            grid.origin.y > rect.bottom(),
            "标题应在网格上方：title={rect:?} grid={grid:?}"
        );
        // 分类页没有横幅：整页找不到 250 高的块。
        assert!(
            !descendants(&h, h.tree.root()).iter().any(|id| {
                h.tree.get::<Border>(*id).is_some()
                    && (h.rect(*id).size.height - BANNER_H).abs() < 0.5
            }),
            "分类页不应有横幅"
        );
    }

    #[test]
    fn search_results_page_caps_and_reports_empty() {
        let (h, shared) = build(
            |p| {
                p.shared().borrow_mut().search_query = "没有这种控件".into();
                search_results(p);
            },
            900.0,
        );
        assert!(shared.borrow().search_grid.is_none(), "0 结果不应建网格");
        let texts = labels(&h, h.tree.root());
        assert!(
            texts.iter().any(|t| t.contains("没有找到")),
            "应有 0 结果文案：{texts:?}"
        );
    }
}
