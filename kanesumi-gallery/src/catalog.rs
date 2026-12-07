// catalog.rs —— Gallery 控件目录表（dg-1）。参 docs/elegance/tasks/dg-1-gallery-tree-skeleton.md。
//
// 侧栏、首页卡片、搜索与离屏快照都从这一张表生成；新增控件只改这里 + i18n，不在页面里手抄。
// 分类顺序与名称照 WinUI 2 Gallery，另加「Kanesumi」放本仓专有件。

use kanesumi_controls::symbol::Symbol;

use crate::page::PageBuilder;

/// 目录分类。顺序即侧栏顺序（`Category::ALL`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Category {
    BasicInput,
    Collections,
    DateTime,
    DialogsFlyouts,
    Layout,
    Media,
    MenusToolbars,
    Motion,
    Navigation,
    Scrolling,
    StatusInfo,
    Styles,
    Text,
    Kanesumi,
}

impl Category {
    /// 全部分类，顺序即侧栏顺序。
    pub const ALL: [Category; 14] = [
        Category::BasicInput,
        Category::Collections,
        Category::DateTime,
        Category::DialogsFlyouts,
        Category::Layout,
        Category::Media,
        Category::MenusToolbars,
        Category::Motion,
        Category::Navigation,
        Category::Scrolling,
        Category::StatusInfo,
        Category::Styles,
        Category::Text,
        Category::Kanesumi,
    ];

    /// 稳定 slug（`PAGE` 环境变量与离屏页 id 用）。
    pub fn id(self) -> &'static str {
        match self {
            Category::BasicInput => "basic-input",
            Category::Collections => "collections",
            Category::DateTime => "date-time",
            Category::DialogsFlyouts => "dialogs-flyouts",
            Category::Layout => "layout",
            Category::Media => "media",
            Category::MenusToolbars => "menus-toolbars",
            Category::Motion => "motion",
            Category::Navigation => "navigation",
            Category::Scrolling => "scrolling",
            Category::StatusInfo => "status-info",
            Category::Styles => "styles",
            Category::Text => "text",
            Category::Kanesumi => "kanesumi",
        }
    }

    /// i18n 键（分类名 / 一句话说明）。
    pub fn title_key(self) -> &'static str {
        match self {
            Category::BasicInput => "cat-basic-input",
            Category::Collections => "cat-collections",
            Category::DateTime => "cat-date-time",
            Category::DialogsFlyouts => "cat-dialogs-flyouts",
            Category::Layout => "cat-layout",
            Category::Media => "cat-media",
            Category::MenusToolbars => "cat-menus-toolbars",
            Category::Motion => "cat-motion",
            Category::Navigation => "cat-navigation",
            Category::Scrolling => "cat-scrolling",
            Category::StatusInfo => "cat-status-info",
            Category::Styles => "cat-styles",
            Category::Text => "cat-text",
            Category::Kanesumi => "cat-kanesumi",
        }
    }

    pub fn summary_key(self) -> &'static str {
        match self {
            Category::BasicInput => "cat-basic-input-summary",
            Category::Collections => "cat-collections-summary",
            Category::DateTime => "cat-date-time-summary",
            Category::DialogsFlyouts => "cat-dialogs-flyouts-summary",
            Category::Layout => "cat-layout-summary",
            Category::Media => "cat-media-summary",
            Category::MenusToolbars => "cat-menus-toolbars-summary",
            Category::Motion => "cat-motion-summary",
            Category::Navigation => "cat-navigation-summary",
            Category::Scrolling => "cat-scrolling-summary",
            Category::StatusInfo => "cat-status-info-summary",
            Category::Styles => "cat-styles-summary",
            Category::Text => "cat-text-summary",
            Category::Kanesumi => "cat-kanesumi-summary",
        }
    }

    /// 分类图标。每类一枚，互不共用（dg-1 任务书 §1）。
    pub fn symbol(self) -> Symbol {
        match self {
            Category::BasicInput => Symbol::Keyboard,
            Category::Collections => Symbol::List,
            Category::DateTime => Symbol::CalendarDay,
            Category::DialogsFlyouts => Symbol::Message,
            Category::Layout => Symbol::View,
            // Media 用「图片」符号（XCG 该组含 Image / PersonPicture / Sound 等媒体件）。
            Category::Media => Symbol::Pictures,
            Category::MenusToolbars => Symbol::Bullets,
            Category::Motion => Symbol::Play,
            Category::Navigation => Symbol::GlobalNavigationButton,
            Category::Scrolling => Symbol::Sync,
            Category::StatusInfo => Symbol::Important,
            Category::Styles => Symbol::FontColor,
            Category::Text => Symbol::Character,
            Category::Kanesumi => Symbol::Library,
        }
    }
}

/// 控件状态徽标（WinUI Gallery 的 New / Updated / Preview）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Status {
    #[default]
    None,
    New,
    Updated,
    Preview,
}

impl Status {
    /// 首页三段（XCG 1.1.1.0 的 New → Updated → Preview）。
    pub const SECTIONS: [Status; 3] = [Status::New, Status::Updated, Status::Preview];

    /// 段序号（0 起）。
    pub fn index(self) -> usize {
        match self {
            Status::New => 0,
            Status::Updated => 1,
            Status::Preview => 2,
            Status::None => 0,
        }
    }

    /// 段标题 i18n 键（沿用状态徽标文案：新增 / 更新 / 预览）。
    pub fn heading_key(self) -> &'static str {
        match self {
            Status::New => "gallery-status-new",
            Status::Updated => "gallery-status-updated",
            Status::Preview => "gallery-status-preview",
            Status::None => "gallery-status-none",
        }
    }
}

/// 目录项。`id` 是稳定 slug（离屏页 id / `PAGE` 环境变量）。
pub struct ControlInfo {
    pub id: &'static str,
    pub category: Category,
    pub symbol: Symbol,
    pub title_key: &'static str,
    pub summary_key: &'static str,
    pub status: Status,
    /// 真实示例建页函数；未填则用占位页。
    pub page: Option<fn(&mut PageBuilder<'_>)>,
}

impl ControlInfo {
    /// 该控件的占位 / 示例页 id（与 `id` 相同）。
    pub fn page_id(&self) -> &'static str {
        self.id
    }
}

macro_rules! control {
    ($id:literal, $cat:ident, $sym:ident, $status:ident) => {
        ControlInfo {
            id: $id,
            category: Category::$cat,
            symbol: Symbol::$sym,
            title_key: concat!("control-", $id),
            summary_key: concat!("control-", $id, "-summary"),
            status: Status::$status,
            page: None,
        }
    };
}

/// 全部目录项。清单来自 `rg "impl.*Widget for Metro" kanesumi-controls/src`；
/// 内部辅助件（行按钮 / 对话框按钮 / SelectorFlyout / TableRow / TableHeader）不列。
pub static CONTROLS: &[ControlInfo] = &[
    // ── 基本输入 ──
    ControlInfo {
        page: Some(crate::pages::button::page),
        ..control!("button", BasicInput, Edit, None)
    },
    control!("app-bar-button", BasicInput, More, None),
    control!("check-box", BasicInput, Accept, None),
    ControlInfo {
        page: Some(crate::pages::radio_buttons::page),
        ..control!("radio-buttons", BasicInput, Target, None)
    },
    control!("toggle-switch", BasicInput, Switch, None),
    control!("slider", BasicInput, TwoPage, None),
    ControlInfo {
        page: Some(crate::pages::rating_control::page),
        ..control!("rating-control", BasicInput, Favorite, None)
    },
    control!("drop-down-button", BasicInput, Download, None),
    ControlInfo {
        page: Some(crate::pages::split_button::page),
        ..control!("split-button", BasicInput, TwoPage, None)
    },
    ControlInfo {
        page: Some(crate::pages::color_picker::page),
        ..control!("color-picker", BasicInput, FontColor, None)
    },
    control!("combo-box", BasicInput, Download, New),
    // ── 集合 ──
    control!("list", Collections, List, None),
    // ListView / GridView 是 de-a5（2026-12-04）新增的元素树控件，与旧 `list`（MetroList）
    // 不是同一件东西：新控件单独挂页，不塞进旧目录项（dg-5b 任务书补充条款）。
    ControlInfo {
        page: Some(crate::pages::list_view::page),
        ..control!("list-view", Collections, List, New)
    },
    ControlInfo {
        page: Some(crate::pages::grid_view::page),
        ..control!("grid-view", Collections, ViewAll, New)
    },
    ControlInfo {
        page: Some(crate::pages::tree_view::page),
        ..control!("tree-view", Collections, Bullets, None)
    },
    ControlInfo {
        page: Some(crate::pages::swipe_control::page),
        ..control!("swipe-control", Collections, TouchPointer, None)
    },
    // 表格行（table.rs，2026-11-07）原先没有目录项：de-a5 的 ListView 之外它是另一件
    // 「可交互多列行」，挂在自己的页上，不塞进旧 `list`。首次进 Gallery，标 New。
    ControlInfo {
        page: Some(crate::pages::table::page),
        ..control!("table", Collections, ViewAll, New)
    },
    control!("items-repeater", Collections, List, New),
    // ── 日期和时间 ──
    // CalendarView / CalendarDatePicker 2026-10-01 落地（46c2eae / 0b87025），
    // 是本批里除 table 外最新的一对，首次进 Gallery，标 New（口径见 dg-5d 报告 §三）。
    ControlInfo {
        page: Some(crate::pages::calendar_view::page),
        ..control!("calendar-view", DateTime, CalendarDay, New)
    },
    ControlInfo {
        page: Some(crate::pages::calendar_date_picker::page),
        ..control!("calendar-date-picker", DateTime, Calendar, New)
    },
    // ── 对话框和浮出控件 ──
    control!("content-dialog", DialogsFlyouts, Message, None),
    ControlInfo {
        page: Some(crate::pages::teaching_tip::page),
        ..control!("teaching-tip", DialogsFlyouts, Help, None)
    },
    // 工具提示原先没有目录项（dg-5c 补）：控件在 2026-10-02 随元素树接入（1b4f1b2），
    // 是 c 批八件里最新的一件，且首次进 Gallery，标 New。
    ControlInfo {
        page: Some(crate::pages::tooltip::page),
        ..control!("tooltip", DialogsFlyouts, Comment, New)
    },
    // ── 布局 ──
    ControlInfo {
        page: Some(crate::pages::border::page),
        ..control!("border", Layout, View, None)
    },
    ControlInfo {
        page: Some(crate::pages::expander::page),
        ..control!("expander", Layout, OpenPane, None)
    },
    ControlInfo {
        page: Some(crate::pages::grid::page),
        ..control!("grid", Layout, ViewAll, None)
    },
    control!("split-view", Layout, DockLeft, None),
    ControlInfo {
        page: Some(crate::pages::stack_panel::page),
        ..control!("stack-panel", Layout, Orientation, None)
    },
    ControlInfo {
        page: Some(crate::pages::two_pane_view::page),
        ..control!("two-pane-view", Layout, DockRight, None)
    },
    ControlInfo {
        page: Some(crate::pages::variable_sized_wrap_grid::page),
        ..control!("variable-sized-wrap-grid", Layout, SetTile, None)
    },
    // ── 媒体 ──
    // 1.1.1.0 的 ControlInfoData.json 把 Image / PersonPicture 归在 Media（PersonPicture
    // 原先在 BasicInput，dg-6 随 Media 分类一起迁过来）。Image 首次进 Gallery，标 New。
    ControlInfo {
        page: Some(crate::pages::image::page),
        ..control!("image", Media, Pictures, New)
    },
    ControlInfo {
        page: Some(crate::pages::person_picture::page),
        ..control!("person-picture", Media, Contact, None)
    },
    // ── 菜单和工具栏 ──
    ControlInfo {
        page: Some(crate::pages::menu_bar::page),
        ..control!("menu-bar", MenusToolbars, Bullets, None)
    },
    ControlInfo {
        page: Some(crate::pages::command_bar_flyout::page),
        ..control!("command-bar-flyout", MenusToolbars, More, None)
    },
    control!("context-menu", MenusToolbars, More, None),
    control!("dropdown-menu", MenusToolbars, Bullets, None),
    ControlInfo {
        page: Some(crate::pages::menu_flyout::page),
        ..control!("menu-flyout", MenusToolbars, More, None)
    },
    // ── 动效 ──
    ControlInfo {
        page: Some(crate::pages::animated_icon::page),
        ..control!("animated-icon", Motion, Play, None)
    },
    control!("easing", Motion, Sync, None),
    ControlInfo {
        page: Some(crate::pages::parallax_view::page),
        ..control!("parallax-view", Motion, View, None)
    },
    // ── 导航 ──
    ControlInfo {
        page: Some(crate::pages::navigation_view::page),
        ..control!("navigation-view", Navigation, GlobalNavigationButton, None)
    },
    ControlInfo {
        page: Some(crate::pages::tab_view::page),
        ..control!("tab-view", Navigation, TwoPage, None)
    },
    control!("pivot", Navigation, TwoPage, None),
    ControlInfo {
        page: Some(crate::pages::breadcrumb_bar::page),
        ..control!("breadcrumb-bar", Navigation, Forward, None)
    },
    ControlInfo {
        page: Some(crate::pages::pager_control::page),
        ..control!("pager-control", Navigation, Next, None)
    },
    control!("frame", Navigation, Page, None),
    // ── 滚动 ──
    control!("scroll-view", Scrolling, Sync, None),
    ControlInfo {
        page: Some(crate::pages::pips_pager::page),
        ..control!("pips-pager", Scrolling, More, None)
    },
    // ── 状态和信息 ──
    ControlInfo {
        page: Some(crate::pages::info_bar::page),
        ..control!("info-bar", StatusInfo, Help, None)
    },
    ControlInfo {
        page: Some(crate::pages::info_badge::page),
        ..control!("info-badge", StatusInfo, Important, None)
    },
    control!("progress-bar", StatusInfo, ThreeBars, None),
    control!("progress-ring", StatusInfo, Sync, None),
    // ── 样式 ──
    control!("typography", Styles, Font, None),
    control!("color", Styles, FontColor, None),
    ControlInfo {
        page: Some(crate::pages::acrylic::page),
        ..control!("acrylic", Styles, View, None)
    },
    // ── 文本 ──
    control!("text-box", Text, Edit, None),
    control!("password-box", Text, SetLockScreen, None),
    control!("number-box", Text, Calculator, None),
    control!("auto-suggest-box", Text, Find, None),
    control!("text-editor", Text, Edit, None),
    control!("rich-text-block", Text, Document, None),
    control!("text-block", Text, Font, None),
    control!("selectable-text", Text, SelectAll, None),
    // ── Kanesumi ──
    control!("tile", Kanesumi, ViewAll, None),
    control!("title-bar", Kanesumi, NewWindow, None),
    control!("status-bar", Kanesumi, ThreeBars, Preview),
    control!("surface", Kanesumi, Page, None),
    control!("candidate-window", Kanesumi, Keyboard, None),
    control!("window", Kanesumi, NewWindow, Updated),
];

/// 控件 id → 建页函数（dg-2 起按控件页，未列的用占位页）。
pub fn page_fn(id: &str) -> Option<fn(&mut PageBuilder<'_>)> {
    use crate::pages::{
        acrylic, animated_icon, border, breadcrumb_bar, button, calendar_date_picker,
        calendar_view, candidate_window, color_picker, command_bar_flyout, dropdown_menu,
        expander, frame, grid, grid_view, image, info_badge, info_bar, list_view, menu_bar,
        menu_flyout, migrated, navigation_view, pager_control, parallax_view, person_picture,
        pips_pager, radio_buttons, rating_control, scroll_view, split_button, stack_panel,
        surface, swipe_control, tab_view, table, teaching_tip, text_block, title_bar, tooltip,
        tree_view, two_pane_view, variable_sized_wrap_grid,
    };
    Some(match id {
        "button" => button::page,
        "border" => border::page,
        "grid" => grid::page,
        "stack-panel" => stack_panel::page,
        "variable-sized-wrap-grid" => variable_sized_wrap_grid::page,
        "command-bar-flyout" => command_bar_flyout::page,
        "image" => image::page,
        "expander" => expander::page,
        "info-badge" => info_badge::page,
        "info-bar" => info_bar::page,
        "tooltip" => tooltip::page,
        "menu-bar" => menu_bar::page,
        "menu-flyout" => menu_flyout::page,
        "dropdown-menu" => dropdown_menu::page,
        "teaching-tip" => teaching_tip::page,
        "split-button" => split_button::page,
        "radio-buttons" => radio_buttons::page,
        "rating-control" => rating_control::page,
        "color-picker" => color_picker::page,
        "list-view" => list_view::page,
        "grid-view" => grid_view::page,
        "tree-view" => tree_view::page,
        "tab-view" => tab_view::page,
        "breadcrumb-bar" => breadcrumb_bar::page,
        "pips-pager" => pips_pager::page,
        "pager-control" => pager_control::page,
        "navigation-view" => navigation_view::page,
        "frame" => frame::page,
        "person-picture" => person_picture::page,
        "calendar-view" => calendar_view::page,
        "calendar-date-picker" => calendar_date_picker::page,
        "two-pane-view" => two_pane_view::page,
        "animated-icon" => animated_icon::page,
        "parallax-view" => parallax_view::page,
        "swipe-control" => swipe_control::page,
        "table" => table::page,
        "text-block" => text_block::page,
        "scroll-view" => scroll_view::page,
        "title-bar" => title_bar::page,
        "surface" => surface::page,
        "candidate-window" => candidate_window::page,
        "color" => migrated::color,
        "typography" => migrated::typography,
        "progress-bar" => migrated::progress_bar,
        "progress-ring" => migrated::progress_ring,
        "easing" => migrated::easing,
        "rich-text-block" => migrated::rich_text_block,
        "toggle-switch" => migrated::toggle_switch,
        "app-bar-button" => migrated::app_bar_button,
        "pivot" => migrated::pivot,
        "list" => migrated::list,
        "drop-down-button" => migrated::drop_down_button,
        "combo-box" => migrated::combo_box,
        "context-menu" => migrated::context_menu,
        "acrylic" => acrylic::page,
        "content-dialog" => migrated::content_dialog,
        "text-box" => migrated::text_box,
        "password-box" => migrated::password_box,
        "number-box" => migrated::number_box,
        "auto-suggest-box" => migrated::auto_suggest_box,
        "items-repeater" => migrated::items_repeater,
        "check-box" => migrated::check_box,
        "slider" => migrated::slider,
        "split-view" => migrated::split_view,
        "status-bar" => migrated::status_bar,
        "tile" => migrated::tile,
        "window" => migrated::window,
        "text-editor" => migrated::text_editor,
        "selectable-text" => migrated::selectable_text,
        _ => return None,
    })
}

/// 状态徽标文案（`None` = 空串）。
pub fn status_text(status: Status) -> String {
    kanesumi_i18n::tr(match status {
        Status::None => "gallery-status-none",
        Status::New => "gallery-status-new",
        Status::Updated => "gallery-status-updated",
        Status::Preview => "gallery-status-preview",
    })
}

/// 按 id 找目录项。
pub fn control(id: &str) -> Option<&'static ControlInfo> {
    CONTROLS.iter().find(|c| c.id == id)
}

/// 某分类下的控件（保持目录顺序）。
pub fn in_category(cat: Category) -> impl Iterator<Item = &'static ControlInfo> {
    CONTROLS.iter().filter(move |c| c.category == cat)
}

/// 按 id 找分类。
pub fn category(id: &str) -> Option<Category> {
    Category::ALL.into_iter().find(|c| c.id() == id)
}

/// 「最近新增与更新」：状态非 `None` 的目录项（保持目录顺序）。
pub fn recent_controls() -> Vec<&'static ControlInfo> {
    CONTROLS
        .iter()
        .filter(|c| c.status != Status::None)
        .collect()
}

/// 某个状态段的目录项（首页 New / Updated / Preview 三段各取一份，保持目录顺序）。
pub fn by_status(status: Status) -> Vec<&'static ControlInfo> {
    CONTROLS.iter().filter(|c| c.status == status).collect()
}

/// 按状态把目录项分成首页三段（New → Updated → Preview）：**空段不出**。
///
/// 与 XCG 1.1.1.0 `NewControlsPage` 的空集合语义一致 —— 某段没有项就不画该段标题与网格，
/// 三段都空时首页只剩页头。纯函数，便于用空目录 / 单段目录钉住「不出空段」。
pub fn sections<'a>(
    items: impl IntoIterator<Item = &'a ControlInfo>,
) -> Vec<(Status, Vec<&'a ControlInfo>)> {
    let all: Vec<&ControlInfo> = items.into_iter().collect();
    Status::SECTIONS
        .into_iter()
        .filter_map(|status| {
            let list: Vec<&ControlInfo> = all
                .iter()
                .copied()
                .filter(|info| info.status == status)
                .collect();
            (!list.is_empty()).then_some((status, list))
        })
        .collect()
}

/// 全部控件，按 i18n 后的标题排序（「全部控件」页与搜索结果共用）。
pub fn all_by_title() -> Vec<&'static ControlInfo> {
    let mut items: Vec<&'static ControlInfo> = CONTROLS.iter().collect();
    items.sort_by_key(|c| kanesumi_i18n::tr(c.title_key));
    items
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn ids_are_unique() {
        let mut seen = HashSet::new();
        for c in CONTROLS {
            assert!(seen.insert(c.id), "目录 id 重复：{}", c.id);
        }
    }

    /// 首页三段：空段不出（三段都空 → 空表），顺序固定 New → Updated → Preview。
    #[test]
    fn sections_skip_empty_statuses_and_keep_order() {
        let item = |id: &'static str, status: Status| ControlInfo {
            id,
            category: Category::BasicInput,
            symbol: Symbol::Edit,
            title_key: "control-button",
            summary_key: "control-button-summary",
            status,
            page: None,
        };
        assert!(sections(std::iter::empty()).is_empty(), "空目录不应出段");

        // 只有无状态项：三段都不出。
        let none = item("none", Status::None);
        assert!(sections([&none]).is_empty(), "None 不是首页段");

        let new = item("new", Status::New);
        let updated = item("updated", Status::Updated);
        let preview = item("preview", Status::Preview);
        let got = sections([&preview, &new, &updated, &none]);
        let order: Vec<Status> = got.iter().map(|(status, _)| *status).collect();
        assert_eq!(
            order,
            vec![Status::New, Status::Updated, Status::Preview],
            "段顺序应为 New → Updated → Preview"
        );
        assert!(got.iter().all(|(_, items)| items.len() == 1));
    }

    #[test]
    fn every_category_has_controls() {
        for cat in Category::ALL {
            assert!(
                in_category(cat).next().is_some(),
                "分类 {:?} 没有控件",
                cat
            );
        }
    }

    /// dg-8 的四个布局页在目录里、在 Layout 分类、且都接到真实页面（不是占位页）。
    #[test]
    fn dg8_layout_pages_are_wired() {
        for id in [
            "border",
            "grid",
            "stack-panel",
            "variable-sized-wrap-grid",
        ] {
            let info = control(id).unwrap_or_else(|| panic!("缺目录项 {id}"));
            assert_eq!(info.category, Category::Layout, "{id} 应在 Layout");
            assert_eq!(info.status, Status::None, "{id} 的 Status 口径未裁");
            assert!(info.page.is_some(), "{id} 缺 page_fn");
            assert!(page_fn(id).is_some(), "{id} 的 page_fn 未接");
        }
    }

    #[test]
    fn category_symbols_are_distinct() {
        let mut seen = HashSet::new();
        for cat in Category::ALL {
            assert!(seen.insert(cat.symbol()), "分类图标共用：{:?}", cat);
        }
    }

    #[test]
    fn title_and_summary_keys_exist_in_source_locale() {
        let manifest = env!("CARGO_MANIFEST_DIR");
        let src = std::fs::read_to_string(format!("{manifest}/i18n/zh-CN/gallery.ftl"))
            .expect("读不到 zh-CN/gallery.ftl");
        let has = |key: &str| {
            src.lines()
                .any(|line| line.split_once('=').is_some_and(|(k, _)| k.trim() == key))
        };
        for cat in Category::ALL {
            assert!(has(cat.title_key()), "缺分类标题键 {}", cat.title_key());
            assert!(has(cat.summary_key()), "缺分类说明键 {}", cat.summary_key());
        }
        for c in CONTROLS {
            assert!(has(c.title_key), "缺标题键 {}", c.title_key);
            assert!(has(c.summary_key), "缺说明键 {}", c.summary_key);
        }
    }
}
