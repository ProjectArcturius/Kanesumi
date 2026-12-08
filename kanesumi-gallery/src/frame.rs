// frame.rs —— Gallery 的按需建页工厂（dg-1）。参 docs/elegance/tasks/dg-1-gallery-tree-skeleton.md §4。
//
// 返回栈、转场与滚动恢复由 `MetroFrame`（dm-1）负责；这里只做 `PageId → 页子树`。
// 本书每页都是占位页（标题 + 一句说明 + 「示例待补」），真实示例归 dg-2 / dg-3。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::PageFactory;
use kanesumi_core::MetroTheme;
use kanesumi_harness::element::Tree;
use kanesumi_harness::element::WidgetId;

use crate::catalog::{self, Category};

/// Gallery 的页键。落地页 / What's New / 搜索结果 / 分类 / 控件 / 设置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageId {
    /// 旧落地页 id：dg-9 起是 **All controls 的别名**（`KANESUMI_GALLERY_PAGE=home` 与
    /// 离屏快照仍可用），页面内容与 [`PageId::AllControls`] 完全相同。
    Home,
    AllControls,
    WhatsNew,
    Search,
    Category(Category),
    Control(&'static str),
    Settings,
}

impl PageId {
    /// 从稳定 slug 解析（离屏页 id / `PAGE` 环境变量）。
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "home" => Some(PageId::Home),
            "all-controls" => Some(PageId::AllControls),
            "whats-new" => Some(PageId::WhatsNew),
            "search" => Some(PageId::Search),
            "settings" => Some(PageId::Settings),
            _ => {
                if let Some(cat) = catalog::category(slug) {
                    return Some(PageId::Category(cat));
                }
                // 验收 / 文档用 `category-<slug>` 指向分类页；分类自身的稳定 slug 不变。
                if let Some(cat) = slug.strip_prefix("category-").and_then(catalog::category) {
                    return Some(PageId::Category(cat));
                }
                catalog::control(slug).map(|c| PageId::Control(c.id))
            }
        }
    }

    /// 稳定 slug（离屏文件名 / 对比脚本用）。
    pub fn slug(&self) -> &'static str {
        match self {
            PageId::Home => "home",
            PageId::AllControls => "all-controls",
            PageId::WhatsNew => "whats-new",
            PageId::Search => "search",
            PageId::Settings => "settings",
            PageId::Category(cat) => cat.id(),
            PageId::Control(id) => id,
        }
    }

    /// 页标题（无障碍名字 + 页内标题）。
    pub fn title(&self) -> String {
        match self {
            // Home 是 All controls 的别名，标题也随 All controls。
            PageId::Home | PageId::AllControls => kanesumi_i18n::tr("gallery-all-controls"),
            PageId::WhatsNew => kanesumi_i18n::tr("gallery-nav-whats-new"),
            PageId::Search => kanesumi_i18n::tr("gallery-search-results"),
            PageId::Settings => kanesumi_i18n::tr("gallery-settings"),
            PageId::Category(cat) => kanesumi_i18n::tr(cat.title_key()),
            PageId::Control(id) => {
                let key = catalog::control(id).map_or("gallery-placeholder", |c| c.title_key);
                kanesumi_i18n::tr(key)
            }
        }
    }
}

/// 页工厂。`theme` 是共享句柄：设置页换主题后，后续新页立即用新主题。
pub struct GalleryPages {
    pub theme: Rc<RefCell<MetroTheme>>,
    pub shared: crate::page::SharedPage,
}

impl PageFactory<PageId> for GalleryPages {
    fn build(&mut self, key: &PageId, tree: &mut Tree, host: WidgetId) -> WidgetId {
        let mut page =
            crate::page::PageBuilder::new(tree, host, *self.theme.borrow(), self.shared.clone());
        let root = page.root();
        match key {
            // Home 是 All controls 的别名（老钩子 / 快照 id 不变）。
            PageId::Home | PageId::AllControls => crate::pages::home::all_controls(&mut page),
            PageId::WhatsNew => crate::pages::home::whats_new(&mut page),
            PageId::Search => crate::pages::home::search_results(&mut page),
            PageId::Settings => crate::pages::settings::settings(&mut page),
            PageId::Category(cat) => crate::pages::home::category(&mut page, *cat),
            PageId::Control(id) => {
                match catalog::page_fn(id) {
                    Some(build) => build(&mut page),
                    None => page.control_placeholder(id),
                }
                // 宽档控件页右栏（Documentation / Related controls）；无 XCG 数据的页不建。
                crate::rail::build(&mut page, id);
            }
        }
        root
    }

    fn title(&self, key: &PageId) -> String {
        key.title()
    }
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroScrollView;
    use kanesumi_harness::element::widgets::Border;

    use super::*;

    fn all_pages() -> Vec<PageId> {
        let mut pages = vec![
            PageId::Home,
            PageId::AllControls,
            PageId::WhatsNew,
            PageId::Search,
            PageId::Settings,
        ];
        pages.extend(Category::ALL.into_iter().map(PageId::Category));
        pages.extend(catalog::CONTROLS.iter().map(|c| PageId::Control(c.id)));
        pages
    }

    /// 每个 PageId 都能由工厂建出页（dm-1 的返回栈 / 转场已由控件测试覆盖）。
    #[test]
    fn every_page_id_builds_a_scrollable_page() {
        kanesumi_i18n::register(crate::GALLERY);
        let theme = MetroTheme::ether_dark();
        let mut tree = Tree::new(theme);
        let host = tree.insert(tree.root(), Border::new());
        let shared = crate::page::SharedPage::default();
        let mut pages = GalleryPages {
            theme: Rc::new(RefCell::new(theme)),
            shared,
        };
        for page in all_pages() {
            let id = pages.build(&page, &mut tree, host);
            assert!(
                tree.get::<MetroScrollView>(id).is_some(),
                "{page:?} 的页根应是 MetroScrollView（返回时才能恢复滚动位置）"
            );
            let children = tree.children(host).to_vec();
            assert!(!children.is_empty(), "{page:?} 没建出页子树");
            for child in children {
                tree.remove(child);
            }
        }
    }

    #[test]
    fn slug_round_trips_for_every_page() {
        for page in all_pages() {
            assert_eq!(PageId::from_slug(page.slug()), Some(page), "{page:?}");
        }
    }

    #[test]
    fn page_titles_are_non_empty() {
        kanesumi_i18n::register(crate::GALLERY);
        for page in all_pages() {
            assert!(!page.title().trim().is_empty(), "{page:?} 标题为空");
        }
    }

    /// `home` 是 All controls 的别名：老钩子（`KANESUMI_GALLERY_PAGE=home`）与离屏快照
    /// `home-*.png` 仍然有效，标题也随 All controls。
    #[test]
    fn home_is_an_alias_of_all_controls() {
        kanesumi_i18n::register(crate::GALLERY);
        assert_eq!(PageId::from_slug("home"), Some(PageId::Home));
        assert_eq!(PageId::Home.title(), PageId::AllControls.title());
        assert_eq!(PageId::Home.slug(), "home");
        assert_eq!(
            PageId::from_slug("whats-new"),
            Some(PageId::WhatsNew),
            "What's New 有独立页 id"
        );
    }
}
