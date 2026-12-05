// frame.rs —— Gallery 的按需建页工厂（dg-1）。参 docs/elegance/tasks/dg-1-gallery-tree-skeleton.md §4。
//
// 返回栈、转场与滚动恢复由 `MetroFrame`（dm-1）负责；这里只做 `PageId → 页子树`。
// 本书每页都是占位页（标题 + 一句说明 + 「示例待补」），真实示例归 dg-2 / dg-3。

use kanesumi_controls::{MetroScrollView, PageFactory};
use kanesumi_core::{MetroTheme, Size, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{Insets, Tree, WidgetId};

use crate::catalog::{self, Category, Status};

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
}

impl GalleryPages {
    fn label<'a>(
        &self,
        tree: &'a mut Tree,
        parent: WidgetId,
        text: impl Into<String>,
        style: kanesumi_core::TextStyle,
        color: ThemeColor,
    ) -> WidgetId {
        tree.insert(parent, Label::new(text).style(style).color(color))
    }

    fn page_root(&self, tree: &mut Tree, host: WidgetId) -> (WidgetId, WidgetId) {
        // 页根 = ScrollView：`MetroFrame::page_scroll` 才能在返回时恢复滚动位置。
        let scroll = tree.insert(host, MetroScrollView::new(Size::new(0.0, 0.0), Size::ZERO));
        let page = tree.insert(
            scroll,
            Border::new()
                .background(ThemeColor::Background)
                .padding(Insets::all(24.0)),
        );
        let col = tree.insert(page, Stack::column().with_spacing(8.0));
        (scroll, col)
    }
}

impl PageFactory<PageId> for GalleryPages {
    fn build(&mut self, key: &PageId, tree: &mut Tree, host: WidgetId) -> WidgetId {
        let (scroll, col) = self.page_root(tree, host);
        let typography = self.theme.typography;
        self.label(
            tree,
            col,
            key.title(),
            typography.title,
            ThemeColor::OnSurface,
        );

        match key {
            PageId::Home => {
                self.label(
                    tree,
                    col,
                    kanesumi_i18n::tr("gallery-home-summary"),
                    typography.body,
                    ThemeColor::OnSurfaceVariant,
                );
                for cat in Category::ALL {
                    let count = catalog::in_category(cat).count();
                    self.label(
                        tree,
                        col,
                        format!(
                            "· {}（{count}）",
                            kanesumi_i18n::tr(cat.title_key())
                        ),
                        typography.body,
                        ThemeColor::OnSurface,
                    );
                    self.label(
                        tree,
                        col,
                        kanesumi_i18n::tr(cat.summary_key()),
                        typography.caption,
                        ThemeColor::OnSurfaceVariant,
                    );
                }
            }
            PageId::Category(cat) => {
                self.label(
                    tree,
                    col,
                    kanesumi_i18n::tr(cat.summary_key()),
                    typography.body,
                    ThemeColor::OnSurfaceVariant,
                );
                for info in catalog::in_category(*cat) {
                    let mut line = format!("· {}", kanesumi_i18n::tr(info.title_key));
                    if info.status != Status::None {
                        line.push_str(&format!(" [{}]", status_text(info.status)));
                    }
                    self.label(tree, col, line, typography.body, ThemeColor::OnSurface);
                    self.label(
                        tree,
                        col,
                        kanesumi_i18n::tr(info.summary_key),
                        typography.caption,
                        ThemeColor::OnSurfaceVariant,
                    );
                }
            }
            PageId::Control(id) => {
                if let Some(info) = catalog::control(id) {
                    self.label(
                        tree,
                        col,
                        kanesumi_i18n::tr(info.summary_key),
                        typography.body,
                        ThemeColor::OnSurfaceVariant,
                    );
                    self.label(
                        tree,
                        col,
                        format!(
                            "{} · {}",
                            kanesumi_i18n::tr(info.category.title_key()),
                            status_text(info.status)
                        ),
                        typography.caption,
                        ThemeColor::OnSurfaceVariant,
                    );
                }
                self.label(
                    tree,
                    col,
                    kanesumi_i18n::tr("gallery-placeholder"),
                    typography.subtitle,
                    ThemeColor::OnSurfaceVariant,
                );
            }
            PageId::Settings => {
                self.label(
                    tree,
                    col,
                    kanesumi_i18n::tr("gallery-settings-summary"),
                    typography.body,
                    ThemeColor::OnSurfaceVariant,
                );
                self.label(
                    tree,
                    col,
                    kanesumi_i18n::tr("gallery-placeholder"),
                    typography.subtitle,
                    ThemeColor::OnSurfaceVariant,
                );
            }
        }

        scroll
    }

    fn title(&self, key: &PageId) -> String {
        key.title()
    }
}


fn status_text(status: Status) -> String {
    kanesumi_i18n::tr(match status {
        Status::None => "gallery-status-none",
        Status::New => "gallery-status-new",
        Status::Updated => "gallery-status-updated",
        Status::Preview => "gallery-status-preview",
    })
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
        let mut pages = GalleryPages { theme };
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
