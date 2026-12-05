// frame.rs —— Gallery 的按需建页工厂（dg-1）。参 docs/elegance/tasks/dg-1-gallery-tree-skeleton.md §4。
//
// 返回栈、转场与滚动恢复由 `MetroFrame`（dm-1）负责；这里只做 `PageId → 页子树`。
// 本书每页都是占位页（标题 + 一句说明 + 「示例待补」），真实示例归 dg-2 / dg-3。

use kanesumi_controls::{MetroScrollView, PageFactory};
use kanesumi_core::MetroTheme;
use kanesumi_harness::element::Tree;
use kanesumi_harness::element::WidgetId;

use crate::catalog::{self, Category};

/// Gallery 的页键。只支持「首页 / 分类页 / 控件页 / 设置页」。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageId {
    Home,
    Category(Category),
    Control(&'static str),
    Settings,
}

impl PageId {
    /// 从稳定 slug 解析（离屏页 id / `PAGE` 环境变量）。
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "home" => Some(PageId::Home),
            "settings" => Some(PageId::Settings),
            _ => {
                if let Some(cat) = catalog::category(slug) {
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
            PageId::Settings => "settings",
            PageId::Category(cat) => cat.id(),
            PageId::Control(id) => id,
        }
    }

    /// 页标题（无障碍名字 + 页内标题）。
    pub fn title(&self) -> String {
        match self {
            PageId::Home => kanesumi_i18n::tr("gallery-home"),
            PageId::Settings => kanesumi_i18n::tr("gallery-settings"),
            PageId::Category(cat) => kanesumi_i18n::tr(cat.title_key()),
            PageId::Control(id) => {
                let key = catalog::control(id).map_or("gallery-placeholder", |c| c.title_key);
                kanesumi_i18n::tr(key)
            }
        }
    }
}

/// 页工厂。`theme` 在启动时快照（应用随系统主题切换时由外壳重建）。
pub struct GalleryPages {
    pub theme: MetroTheme,
    pub shared: crate::page::SharedPage,
}

impl PageFactory<PageId> for GalleryPages {
    fn build(&mut self, key: &PageId, tree: &mut Tree, host: WidgetId) -> WidgetId {
        let mut page = crate::page::PageBuilder::new(
            tree,
            host,
            self.theme.clone(),
            self.shared.clone(),
        );
        let root = page.root();
        match key {
            PageId::Home => page.home(),
            PageId::Settings => page.settings(),
            PageId::Category(cat) => page.category(*cat),
            PageId::Control(id) => match catalog::control(id).and_then(|c| c.page) {
                Some(build) => build(&mut page),
                None => page.control_placeholder(id),
            },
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
        let mut pages = vec![PageId::Home, PageId::Settings];
        pages.extend(Category::ALL.into_iter().map(PageId::Category));
        pages.extend(catalog::CONTROLS.iter().map(|c| PageId::Control(c.id)));
        pages
    }

    /// 每个 PageId 都能由工厂建出页（dm-1 的返回栈 / 转场已由控件测试覆盖）。
    #[test]
    fn every_page_id_builds_a_scrollable_page() {
        kanesumi_i18n::register(crate::GALLERY);
        let theme = MetroTheme::ether_dark();
        let mut tree = Tree::new(theme.clone());
        let host = tree.insert(tree.root(), Border::new());
        let shared = crate::page::SharedPage::default();
        let mut pages = GalleryPages { theme, shared };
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
}
