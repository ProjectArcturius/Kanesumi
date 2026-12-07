// home.rs —— 首页 / 分类页 / 全部控件页 / 搜索结果页（dg-4）。
//
// 四页共用目录卡网格：首页给「最近新增与更新」+「全部分类」，分类页给该类控件，
// 全部控件按标题排序，搜索结果给命中项。卡片模板在 `cards.rs`，匹配在 `search.rs`。

use kanesumi_controls::symbol::Symbol;
use kanesumi_controls::{GridView, MetroFormLink, SelectionMode, SymbolIcon};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::layout::GridLength;
use kanesumi_harness::element::widgets::{Border, Grid, Label, Stack};
use kanesumi_harness::element::{Align, Insets, LayoutProps};

use crate::cards;
use crate::catalog::{self, Category, ControlInfo};
use crate::page::PageBuilder;
use crate::search;

/// 横幅高度（XCG 1.1.1.0 首页的 250 px 视差横幅；本卡用元素树拼贴，不用位图资产）。
pub const BANNER_H: f32 = 250.0;
/// 横幅内边距。
const BANNER_PAD: f32 = 16.0;
/// 横幅与页头的间距（XCG 250 px 横幅下接页头）。
const BANNER_GAP: f32 = 24.0;
/// 横幅里控件示例卡的列数（4 张卡 + 1 格分类符号）。
const BANNER_COLS: usize = 5;

/// 首页：250 px 横幅 → 页头（24 pt 标题 / 摘要 / 全部控件链接）→ New / Updated / Preview 三段。
///
/// 与 XCG 1.1.1.0 的 `NewControlsPage.xaml` 对齐；某段无项就不出该段，三段都空只留页头。
/// 分类网格不再放首页 —— 侧栏已有全部分类，XCG 首页也只有三段卡片。
pub fn home(p: &mut PageBuilder<'_>) {
    banner(p);
    p.gap(BANNER_GAP);

    let theme = *p.theme();
    let version = version_text("gallery-version");
    let all_controls = kanesumi_i18n::tr("gallery-all-controls");
    p.home_title("gallery-home");
    p.gap(8.0);
    p.summary("gallery-home-summary");
    p.gap(12.0);
    p.row(move |tree, row| {
        tree.insert(
            row,
            Label::new(version)
                .style(theme.typography.caption)
                .color(ThemeColor::OnSurfaceVariant),
        );
        tree.insert(row, MetroFormLink::new(&all_controls, "all-controls"));
    });

    // 空段不出（`catalog::sections` 保证），三段都空时只剩页头。
    for (status, items) in catalog::sections(catalog::CONTROLS) {
        p.gap(32.0);
        p.section(status.heading_key());
        p.gap(12.0);
        let count = items.len();
        let grid = control_grid(count, move |i| items[i]);
        let id = p.widget(grid);
        p.shared().borrow_mut().home_sections[status.index()] = Some(id);
    }
}

/// 横幅：元素树拼贴（4 张控件示例卡 + 1 格分类符号），跨满内容宽、定高 250。
fn banner(p: &mut PageBuilder<'_>) {
    let theme = *p.theme();
    let banner = p.widget_with(
        LayoutProps::default().with_height(Some(BANNER_H)),
        Border::new()
            .background(ThemeColor::SurfaceVariant)
            .stroke(ThemeColor::Divider, 1.0)
            .padding(Insets::all(BANNER_PAD)),
    );
    let grid = p.tree().insert_with(
        banner,
        Grid::new(
            vec![GridLength::star()],
            (0..BANNER_COLS).map(|_| GridLength::star()).collect(),
        )
        .with_gap(0.0, 12.0),
        LayoutProps::default()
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
            grid,
            // 卡底用 Background 而不是 Surface：浅色下 Surface（#F2F2F2）与横幅的
            // SurfaceVariant（#F0F0F0）只差 2 级，卡会糊进横幅；Background 两级主题都能分开。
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
    // 分类符号格：取 9 个分类排 3×3（Kanesumi 自留分类不进横幅）。
    let tile = p.tree().insert_with(
        grid,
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
}

/// 分类页：该类全部控件卡（保持目录顺序）。
pub fn category(p: &mut PageBuilder<'_>, cat: Category) {
    p.header(cat.title_key(), cat.summary_key());
    let items: Vec<&'static ControlInfo> = catalog::in_category(cat).collect();
    let count = items.len();
    let grid = control_grid(count, move |i| items[i]);
    let id = p.widget(grid);
    {
        let shared = p.shared();
        let mut shared = shared.borrow_mut();
        shared.category_grid = Some(id);
        shared.category_page = Some(cat);
    }
}

/// 全部控件：全部控件卡，按标题排序。
pub fn all_controls(p: &mut PageBuilder<'_>) {
    p.header("gallery-all-controls", "gallery-all-controls-summary");
    let items = catalog::all_by_title();
    let count = items.len();
    let grid = control_grid(count, move |i| items[i]);
    let id = p.widget(grid);
    p.shared().borrow_mut().all_controls_grid = Some(id);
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
    let count = items.len();
    let grid = control_grid(count, move |i| items[i]);
    let id = p.widget(grid);
    p.shared().borrow_mut().search_grid = Some(id);
}

/// 目录卡网格的统一参数：320×96、间距 8、不选中（点击即导航）、无入场动画。
fn control_grid(count: usize, item: impl Fn(usize) -> &'static ControlInfo + 'static) -> GridView {
    GridView::new(count, cards::cell(), move |b, i| {
        cards::control_card(b, item(i));
    })
    .with_spacing(cards::CARD_GAP)
    .with_selection_mode(SelectionMode::None)
    .with_entrance(false)
}

/// Fluent 参数：版本号。
pub fn version_text(key: &str) -> String {
    let mut args = kanesumi_i18n::FluentArgs::new();
    args.set("version", env!("CARGO_PKG_VERSION"));
    kanesumi_i18n::tr_args(key, &args)
}

/// Fluent 参数：查询串。
fn with_query(key: &str, query: &str) -> String {
    let mut args = kanesumi_i18n::FluentArgs::new();
    args.set("query", query);
    kanesumi_i18n::tr_args(key, &args)
}

#[cfg(test)]
mod tests {
    use kanesumi_core::MetroTheme;
    use kanesumi_harness::element::WidgetId;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Border;

    use super::*;
    use crate::catalog::Status;
    use crate::page::{HOME_HEADER_SIZE, SharedPage};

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

    /// New → Updated → Preview 三段各一张网格；某段无项就不出该段（XCG 1.1.1.0 的空集合语义）。
    #[test]
    fn home_sections_follow_new_updated_preview() {
        let (h, shared) = build(home, 1200.0);
        let shared = shared.borrow();
        for status in Status::SECTIONS {
            let items = catalog::by_status(status);
            assert_eq!(
                shared.home_sections[status.index()].is_some(),
                !items.is_empty(),
                "{status:?} 段的网格存在性应与目录一致"
            );
            let Some(id) = shared.home_sections[status.index()] else {
                continue;
            };
            assert_eq!(grid_count(&h, Some(id)), items.len(), "{status:?} 段项数");
            let texts = labels(&h, id);
            for info in &items {
                let title = kanesumi_i18n::tr(info.title_key);
                assert!(
                    texts.contains(&title),
                    "{status:?} 段缺「{title}」：{texts:?}"
                );
            }
            assert!(items.iter().all(|info| info.status == status));
        }
        assert!(!catalog::by_status(Status::New).is_empty());
        assert!(!catalog::by_status(Status::Updated).is_empty());
        assert_eq!(
            catalog::by_status(Status::Preview).len(),
            1,
            "预览段当前只有状态栏"
        );
    }

    /// 横幅：250 高、跨满内容宽、下接 24 间距；页头 24 pt（`HeaderTextBlockStyle`）。
    #[test]
    fn home_banner_is_250_high_and_header_is_24pt() {
        let (h, shared) = build(home, 1200.0);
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
                    .is_some_and(|label| label.text == "Kanesumi Gallery")
            })
            .expect("首页标题");
        let title_rect = h.rect(title);
        assert_eq!(
            h.tree
                .get::<Label>(title)
                .unwrap()
                .style
                .expect("标题应有样式")
                .size,
            HOME_HEADER_SIZE,
            "页头应按 HeaderTextBlockStyle 的 24 pt"
        );
        assert!(
            (title_rect.origin.y - (banner_rect.bottom() + BANNER_GAP)).abs() < 0.5,
            "横幅下应留 24：banner={banner_rect:?} title={title_rect:?}"
        );

        // 跨满内容宽：与第一段网格同左缘、同宽。
        let grid = h.rect(shared.borrow().home_sections[0].expect("新增段"));
        assert!((banner_rect.origin.x - grid.origin.x).abs() < 0.5);
        assert!(
            (banner_rect.size.width - grid.size.width).abs() < 0.5,
            "横幅应跨满内容宽：banner={banner_rect:?} grid={grid:?}"
        );
    }

    #[test]
    fn category_page_lists_its_controls() {
        let (h, shared) = build(|p| category(p, Category::BasicInput), 900.0);
        let items: Vec<_> = catalog::in_category(Category::BasicInput).collect();
        let id = shared.borrow().category_grid.expect("分类页缺网格");
        assert_eq!(grid_count(&h, Some(id)), items.len());
        let texts = labels(&h, id);
        assert!(texts.iter().any(|t| t == "按钮"), "{texts:?}");
        assert!(texts.iter().any(|t| t == "下拉框"), "{texts:?}");
        assert!(
            !texts.iter().any(|t| t == "列表"),
            "别类控件不应出现：{texts:?}"
        );
    }

    #[test]
    fn all_controls_page_uses_title_order() {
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
