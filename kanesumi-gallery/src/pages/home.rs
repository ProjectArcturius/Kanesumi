// home.rs —— 首页 / 分类页 / 全部控件页 / 搜索结果页（dg-4）。
//
// 四页共用目录卡网格：首页给「最近新增与更新」+「全部分类」，分类页给该类控件，
// 全部控件按标题排序，搜索结果给命中项。卡片模板在 `cards.rs`，匹配在 `search.rs`。

use kanesumi_controls::{GridView, MetroFormLink, SelectionMode};
use kanesumi_core::ThemeColor;
use kanesumi_harness::element::widgets::Label;

use crate::cards;
use crate::catalog::{self, Category, ControlInfo};
use crate::page::PageBuilder;
use crate::search;

/// 首页：标题 + 版本、最近新增与更新、全部分类。
pub fn home(p: &mut PageBuilder<'_>) {
    let caption = p.theme().typography.caption;
    let version = version_text("gallery-version");
    let all_controls = kanesumi_i18n::tr("gallery-all-controls");
    p.title("gallery-home");
    p.gap(4.0);
    p.row(move |tree, row| {
        tree.insert(
            row,
            Label::new(version)
                .style(caption)
                .color(ThemeColor::OnSurfaceVariant),
        );
        tree.insert(row, MetroFormLink::new(&all_controls, "all-controls"));
    });
    p.gap(12.0);
    p.summary("gallery-home-summary");
    p.gap(32.0);
    p.section("gallery-home-recent");
    p.gap(12.0);

    let recent = catalog::recent_controls();
    let recent_count = recent.len();
    let grid = control_grid(recent_count, move |i| recent[i]);
    let recent_grid = p.widget(grid);
    p.shared().borrow_mut().home_recent = Some(recent_grid);

    p.gap(32.0);
    p.section("gallery-home-categories");
    p.gap(12.0);
    let categories: Vec<Category> = Category::ALL.to_vec();
    let category_count = categories.len();
    let grid = GridView::new(category_count, cards::cell(), move |b, i| {
        let cat = categories[i];
        cards::category_card(b, cat, catalog::in_category(cat).count());
    })
    .with_spacing(cards::CARD_GAP)
    .with_selection_mode(SelectionMode::None)
    .with_entrance(false);
    let category_grid = p.widget(grid);
    p.shared().borrow_mut().home_categories = Some(category_grid);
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

    #[test]
    fn home_lists_new_and_updated_only() {
        let (h, shared) = build(home, 900.0);
        let recent = catalog::recent_controls();
        let shared = shared.borrow();
        let recent_id = shared.home_recent.expect("首页缺「最近新增与更新」网格");
        assert_eq!(grid_count(&h, Some(recent_id)), recent.len());
        assert!(shared.home_categories.is_some(), "首页缺「全部分类」网格");
        assert_eq!(grid_count(&h, shared.home_categories), Category::ALL.len());
        assert!(!recent.is_empty(), "目录应有最近新增 / 更新的项");
        assert!(
            recent
                .iter()
                .all(|info| info.status != catalog::Status::None)
        );

        let texts = labels(&h, recent_id);
        assert!(
            texts.iter().any(|t| t == "下拉框"),
            "新增项应出现：{texts:?}"
        );
        assert!(texts.iter().any(|t| t == "窗口"), "更新项应出现：{texts:?}");
        assert!(
            !texts.iter().any(|t| t == "按钮"),
            "无状态项不应出现：{texts:?}"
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
