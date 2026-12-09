// catalog.rs —— Gallery 控件目录表（dg-1）。参 docs/elegance/tasks/dg-1-gallery-tree-skeleton.md。
//
// 侧栏、首页卡片、搜索与离屏快照都从这一张表生成；新增控件只改这里 + i18n，不在页面里手抄。
// 分类顺序与名称照 XCG 1.1.1.0 **Store 包真机**（9 组 + 本仓自留的「Kanesumi」），
// 不是 WinUI 2 后期源码的 13 组 —— 二者同名版本号但目录不同，实证见
// `docs/research/xcg_1.1.1.0/SAMPLING_2026-12-07.md` §一；逐项归组见 `docs/elegance/reports/dg-9.md`。

use kanesumi_controls::symbol::Symbol;

use crate::page::PageBuilder;

/// 目录分类。顺序即侧栏顺序（`Category::ALL`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Category {
    Commanding,
    Collections,
    DataInput,
    Indicators,
    Layout,
    Navigation,
    RichContent,
    Styles,
    Text,
    Kanesumi,
}

impl Category {
    /// 全部分类，顺序即侧栏顺序（真机 `ControlInfoData.json` 的分组原序，非字母序）。
    pub const ALL: [Category; 10] = [
        Category::Commanding,
        Category::Collections,
        Category::DataInput,
        Category::Indicators,
        Category::Layout,
        Category::Navigation,
        Category::RichContent,
        Category::Styles,
        Category::Text,
        Category::Kanesumi,
    ];

    /// 稳定 slug（`PAGE` 环境变量与离屏页 id 用）。
    pub fn id(self) -> &'static str {
        match self {
            Category::Commanding => "commanding",
            Category::Collections => "collections",
            Category::DataInput => "data-input",
            Category::Indicators => "indicators",
            Category::Layout => "layout",
            Category::Navigation => "navigation",
            Category::RichContent => "rich-content",
            Category::Styles => "styles",
            Category::Text => "text",
            Category::Kanesumi => "kanesumi",
        }
    }

    /// i18n 键（分类名 / 一句话说明）。
    pub fn title_key(self) -> &'static str {
        match self {
            Category::Commanding => "cat-commanding",
            Category::Collections => "cat-collections",
            Category::DataInput => "cat-data-input",
            Category::Indicators => "cat-indicators",
            Category::Layout => "cat-layout",
            Category::Navigation => "cat-navigation",
            Category::RichContent => "cat-rich-content",
            Category::Styles => "cat-styles",
            Category::Text => "cat-text",
            Category::Kanesumi => "cat-kanesumi",
        }
    }

    pub fn summary_key(self) -> &'static str {
        match self {
            Category::Commanding => "cat-commanding-summary",
            Category::Collections => "cat-collections-summary",
            Category::DataInput => "cat-data-input-summary",
            Category::Indicators => "cat-indicators-summary",
            Category::Layout => "cat-layout-summary",
            Category::Navigation => "cat-navigation-summary",
            Category::RichContent => "cat-rich-content-summary",
            Category::Styles => "cat-styles-summary",
            Category::Text => "cat-text-summary",
            Category::Kanesumi => "cat-kanesumi-summary",
        }
    }

    /// 分类图标：取真机侧栏图形的最近现有 `Symbol`（本卡不画新图标）。
    ///
    /// 对照表与「没有完全同名图形」的项见 `docs/elegance/reports/dg-9.md` §二。
    pub fn symbol(self) -> Symbol {
        match self {
            // 真机是软盘（保存）图形。
            Category::Commanding => Symbol::Save,
            // 真机是项目符号列表。
            Category::Collections => Symbol::Bullets,
            // 真机是带勾的方框；本库没有 CheckBox 图形，取最近的「确认」勾。
            Category::DataInput => Symbol::Accept,
            // 真机是点状圆环；本库没有 ProgressRing，取最近的循环箭头。
            Category::Indicators => Symbol::Sync,
            // 真机是 3×3 网格。
            Category::Layout => Symbol::ViewAll,
            // 真机是汉堡（三条横线）。
            Category::Navigation => Symbol::GlobalNavigationButton,
            // 真机是播放三角。
            Category::RichContent => Symbol::Play,
            // 真机是调色板；本库没有调色板，取「文字颜色」（Styles 组含排版 / 颜色）。
            Category::Styles => Symbol::FontColor,
            // 真机是「Aa」；本库 `Character` 的醚图是「#」，改取画「A」的字号符号。
            Category::Text => Symbol::FontSize,
            Category::Kanesumi => Symbol::Library,
        }
    }
}

/// 控件状态（WinUI Gallery 的 New / Updated / Preview）。
///
/// 三段式首页已在 dg-9 删除；本枚举只剩一件事：What's New 页按 `status != None` 过滤。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Status {
    #[default]
    None,
    New,
    Updated,
    Preview,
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
///
/// `status` 只表示「XCG 1.1.1.0 的 What's New 里有它」，真源是 `xcg_1.1.1.0/ia_store.tsv`
/// 的 flags 列（11 项：SwipeControl / PullToRefresh / TreeView / ColorPicker / RatingControl /
/// ParallaxView / NavigationView / PersonPicture / Acrylic / Reveal / RevealFocus）。
/// 本仓有页的 9 项打 `New`；PullToRefresh / RevealFocus 两页还没移植，等有页再打。
/// 2026-12-09 审计前这里标了 16 项与本仓自有项（table / items-repeater / flyout / window…），
/// 与真机集合无一重合 —— What's New 整页内容因此是错的。
/// 内部辅助件（行按钮 / 对话框按钮 / SelectorFlyout / TableRow / TableHeader）不列。
pub static CONTROLS: &[ControlInfo] = &[
    // ── Commanding（真机 11 项，我们有的 5 项按 json 原序；其后是基准外项）──
    // dn-1a：AppBarButton 独立成控件（旧页只有一个 MetroIconButton，已删）。
    // AppBarToggleButton / AppBarSeparator **真机 1.1.1.0 有这两页**（`xcg_1.1.1.0/ia_store.tsv`
    // 的 Commanding 组明确含 `AppBarSeparator` / `AppBarToggleButton`）；旧注释写成「真机没有」，
    // 2026-12-09 审计据 ia_store.tsv 更正。侧栏 / 分类页仍按英文名排序，不依赖这里的原序。
    ControlInfo {
        page: Some(crate::pages::app_bar_button::page),
        ..control!("app-bar-button", Commanding, More, None)
    },
    ControlInfo {
        page: Some(crate::pages::app_bar_toggle_button::page),
        ..control!("app-bar-toggle-button", Commanding, Switch, None)
    },
    ControlInfo {
        page: Some(crate::pages::app_bar_separator::page),
        ..control!("app-bar-separator", Commanding, Orientation, None)
    },
    ControlInfo {
        page: Some(crate::pages::button::page),
        ..control!("button", Commanding, Edit, None)
    },
    ControlInfo {
        page: Some(crate::pages::menu_flyout::page),
        ..control!("menu-flyout", Commanding, More, None)
    },
    ControlInfo {
        page: Some(crate::pages::swipe_control::page),
        ..control!("swipe-control", Commanding, TouchPointer, New)
    },
    control!("content-dialog", Commanding, Message, None),
    // 以下 6 项真机 1.1.1.0 没有，按 0.2.0 基准（winui2_gallery.tsv）归到最近的 Commanding；
    // 归组是调度者裁量（任务书 §六-1），逐项理由见 dg-9 报告 §一。
    ControlInfo {
        page: Some(crate::pages::menu_bar::page),
        ..control!("menu-bar", Commanding, Bullets, None)
    },
    ControlInfo {
        page: Some(crate::pages::command_bar_flyout::page),
        ..control!("command-bar-flyout", Commanding, More, None)
    },
    // 本仓两个菜单页（基准里没有同名页）：MenuFlyout 的近亲，跟着 Commanding 走。
    control!("context-menu", Commanding, More, None),
    ControlInfo {
        page: Some(crate::pages::dropdown_menu::page),
        ..control!("dropdown-menu", Commanding, Bullets, None)
    },
    control!("drop-down-button", Commanding, Download, None),
    ControlInfo {
        page: Some(crate::pages::split_button::page),
        ..control!("split-button", Commanding, TwoPage, None)
    },
    ControlInfo {
        page: Some(crate::pages::toggle_button::page),
        ..control!("toggle-button", Commanding, Switch, None)
    },
    ControlInfo {
        page: Some(crate::pages::hyperlink_button::page),
        ..control!("hyperlink-button", Commanding, Link, None)
    },
    ControlInfo {
        page: Some(crate::pages::repeat_button::page),
        ..control!("repeat-button", Commanding, Refresh, None)
    },
    ControlInfo {
        page: Some(crate::pages::toggle_split_button::page),
        ..control!("toggle-split-button", Commanding, Save, None)
    },
    // ── Collections（真机 8 项，我们有的 4 项 + 基准外项）──
    control!("combo-box", Collections, Download, None),
    ControlInfo {
        page: Some(crate::pages::grid_view::page),
        ..control!("grid-view", Collections, ViewAll, None)
    },
    // `list` 是本仓旧 `MetroList`（对应基准的 ListBox）；ListView / GridView 是 de-a5
    //（2026-12-04）新增的元素树控件，二者不是同一件东西，各自挂页（dg-5b 补充条款）。
    control!("list", Collections, List, None),
    ControlInfo {
        page: Some(crate::pages::list_view::page),
        ..control!("list-view", Collections, List, None)
    },
    ControlInfo {
        page: Some(crate::pages::tree_view::page),
        ..control!("tree-view", Collections, Bullets, New)
    },
    // 表格行（table.rs，2026-11-07）是基准 DataGrid 的最近对应物：同属集合展示。
    // 首次进 Gallery，标 New。
    ControlInfo {
        page: Some(crate::pages::table::page),
        ..control!("table", Collections, ViewAll, None)
    },
    control!("items-repeater", Collections, List, None),
    // ── Data Input（真机 10 项，按 json 原序；我们 8 项，另加基准外项）──
    // CalendarView / CalendarDatePicker 2026-10-01 落地（46c2eae / 0b87025），首次进 Gallery，
    // 标 New（口径见 dg-5d 报告 §三）。
    ControlInfo {
        page: Some(crate::pages::calendar_date_picker::page),
        ..control!("calendar-date-picker", DataInput, Calendar, None)
    },
    ControlInfo {
        page: Some(crate::pages::calendar_view::page),
        ..control!("calendar-view", DataInput, CalendarDay, None)
    },
    control!("check-box", DataInput, Accept, None),
    ControlInfo {
        page: Some(crate::pages::color_picker::page),
        ..control!("color-picker", DataInput, FontColor, New)
    },
    // RadioButtons 在基准里归 Layout，真机没有该组；按语义归 Data Input（任务书 §一-2）。
    ControlInfo {
        page: Some(crate::pages::radio_buttons::page),
        ..control!("radio-buttons", DataInput, Target, None)
    },
    ControlInfo {
        page: Some(crate::pages::rating_control::page),
        ..control!("rating-control", DataInput, Favorite, New)
    },
    control!("slider", DataInput, TwoPage, None),
    control!("toggle-switch", DataInput, Switch, None),
    // ── Indicators（真机 2 项 + 基准外 2 项）──
    control!("progress-bar", Indicators, ThreeBars, None),
    control!("progress-ring", Indicators, Sync, None),
    ControlInfo {
        page: Some(crate::pages::info_badge::page),
        ..control!("info-badge", Indicators, Important, None)
    },
    ControlInfo {
        page: Some(crate::pages::info_bar::page),
        ..control!("info-bar", Indicators, Help, None)
    },
    // ── Layout controls（真机 12 项，我们 8 项按 json 原序；其后是基准外项）──
    ControlInfo {
        page: Some(crate::pages::border::page),
        ..control!("border", Layout, Page2, None)
    },
    ControlInfo {
        page: Some(crate::pages::grid::page),
        ..control!("grid", Layout, ViewAll, None)
    },
    // ParallaxView 在基准里归 Motion；真机把它放在 Layout controls（任务书 §一-1 点例）。
    ControlInfo {
        page: Some(crate::pages::parallax_view::page),
        ..control!("parallax-view", Layout, SlideShow, New)
    },
    ControlInfo {
        page: Some(crate::pages::scroll_view::page),
        ..control!("scroll-view", Layout, Sync, None)
    },
    control!("split-view", Layout, DockLeft, None),
    // TwoPaneView 是本仓自建的分栏容器（基准无同名页）：与 SplitView 相邻。
    ControlInfo {
        page: Some(crate::pages::two_pane_view::page),
        ..control!("two-pane-view", Layout, DockRight, None)
    },
    ControlInfo {
        page: Some(crate::pages::stack_panel::page),
        ..control!("stack-panel", Layout, Orientation, None)
    },
    // 工具提示在真机归 Layout controls（1.1.1.0 json 原序）；原先没有目录项（dg-5c 补），
    // 控件 2026-10-02 随元素树接入（1b4f1b2），首次进 Gallery，标 New。
    ControlInfo {
        page: Some(crate::pages::tooltip::page),
        ..control!("tooltip", Layout, Comment, None)
    },
    ControlInfo {
        page: Some(crate::pages::variable_sized_wrap_grid::page),
        ..control!("variable-sized-wrap-grid", Layout, SetTile, None)
    },
    // 以下 3 项真机没有、基准里归 Layout（任务书 §一-2 表）。
    ControlInfo {
        page: Some(crate::pages::teaching_tip::page),
        ..control!("teaching-tip", Layout, Help, None)
    },
    ControlInfo {
        page: Some(crate::pages::pips_pager::page),
        ..control!("pips-pager", Layout, More, None)
    },
    ControlInfo {
        page: Some(crate::pages::expander::page),
        ..control!("expander", Layout, OpenPane, None)
    },
    // 通用浮层（dn-3）：基准归 Dialogs and Flyouts，dg-9 §一-1 的真机组表落到 Layout controls
    // （同组 TeachingTip 已在 Layout），故跟随。
    ControlInfo {
        page: Some(crate::pages::flyout::page),
        ..control!("flyout", Layout, Message, None)
    },
    // ── Rich Content（真机 5 项，我们 2 项按 json 原序）──
    // Image 首次进 Gallery，标 New。
    ControlInfo {
        page: Some(crate::pages::image::page),
        ..control!("image", RichContent, Pictures, None)
    },
    ControlInfo {
        page: Some(crate::pages::person_picture::page),
        ..control!("person-picture", RichContent, Contact, New)
    },
    // ── Styles（真机 3 项，我们 2 项：Acrylic / Reveal；动效五项并入本组，不新开 Motion）──
    ControlInfo {
        page: Some(crate::pages::acrylic::page),
        ..control!("acrylic", Styles, Filter, New)
    },
    // Reveal 在真机目录里紧跟 Acrylic（`xcg_1.1.1.0/ia_store.tsv:58`）；RevealFocus 仍 out。
    ControlInfo {
        page: Some(crate::pages::reveal::page),
        ..control!("reveal", Styles, View, New)
    },
    // 以下 4 项真机没有：AnimatedIcon / EasingFunction 按基准归 Styles（动效五项进 Styles 是
    // 调度者裁量，任务书 §六-1）；Typography / Color 是本仓两个样式演示页，随组安放。
    ControlInfo {
        page: Some(crate::pages::animated_icon::page),
        ..control!("animated-icon", Styles, Play, None)
    },
    control!("easing", Styles, Sync, None),
    control!("typography", Styles, Font, None),
    control!("color", Styles, FontColor, None),
    // ── Navigation（真机 3 项，我们 2 项 + 基准外项）──
    ControlInfo {
        page: Some(crate::pages::navigation_view::page),
        ..control!("navigation-view", Navigation, GlobalNavigationButton, New)
    },
    control!("pivot", Navigation, TwoPage, None),
    ControlInfo {
        page: Some(crate::pages::breadcrumb_bar::page),
        ..control!("breadcrumb-bar", Navigation, Forward, None)
    },
    ControlInfo {
        page: Some(crate::pages::tab_view::page),
        ..control!("tab-view", Navigation, TwoPage, None)
    },
    ControlInfo {
        page: Some(crate::pages::pager_control::page),
        ..control!("pager-control", Navigation, Next, None)
    },
    control!("frame", Navigation, Page, None),
    // ── Text controls（真机 6 项，我们 5 项按 json 原序；其后是本仓文本页）──
    control!("auto-suggest-box", Text, Find, None),
    control!("password-box", Text, SetLockScreen, None),
    control!("rich-text-block", Text, Document, None),
    control!("text-block", Text, Font, None),
    control!("text-box", Text, Edit, None),
    control!("number-box", Text, Calculator, None),
    control!("text-editor", Text, Edit, None),
    control!("selectable-text", Text, SelectAll, None),
    // ── Kanesumi ──
    control!("tile", Kanesumi, ViewAll, None),
    control!("title-bar", Kanesumi, NewWindow, None),
    control!("status-bar", Kanesumi, ThreeBars, None),
    control!("surface", Kanesumi, Page, None),
    control!("candidate-window", Kanesumi, Keyboard, None),
    control!("window", Kanesumi, NewWindow, None),
];

/// 控件 id → 建页函数（dg-2 起按控件页，未列的用占位页）。
pub fn page_fn(id: &str) -> Option<fn(&mut PageBuilder<'_>)> {
    use crate::pages::{
        acrylic, animated_icon, app_bar_button, app_bar_separator, app_bar_toggle_button,
        border, breadcrumb_bar, button, calendar_date_picker,
        calendar_view, candidate_window, color_picker, command_bar_flyout, dropdown_menu,
        expander, flyout, frame, grid, grid_view, image, info_badge, info_bar, list_view, menu_bar,
        menu_flyout, migrated, navigation_view, pager_control, parallax_view, person_picture,
        pips_pager, radio_buttons, rating_control, scroll_view, split_button, stack_panel,
        surface, swipe_control, tab_view, table, teaching_tip, text_block, title_bar,
        toggle_button, toggle_split_button, tooltip, tree_view, two_pane_view,
        variable_sized_wrap_grid,
        hyperlink_button, repeat_button, reveal,
    };
    Some(match id {
        "app-bar-button" => app_bar_button::page,
        "app-bar-toggle-button" => app_bar_toggle_button::page,
        "app-bar-separator" => app_bar_separator::page,
        "button" => button::page,
        "border" => border::page,
        "grid" => grid::page,
        "stack-panel" => stack_panel::page,
        "variable-sized-wrap-grid" => variable_sized_wrap_grid::page,
        "command-bar-flyout" => command_bar_flyout::page,
        "image" => image::page,
        "expander" => expander::page,
        "flyout" => flyout::page,
        "info-badge" => info_badge::page,
        "info-bar" => info_bar::page,
        "tooltip" => tooltip::page,
        "menu-bar" => menu_bar::page,
        "menu-flyout" => menu_flyout::page,
        "dropdown-menu" => dropdown_menu::page,
        "teaching-tip" => teaching_tip::page,
        "split-button" => split_button::page,
        "toggle-button" => toggle_button::page,
        "hyperlink-button" => hyperlink_button::page,
        "repeat-button" => repeat_button::page,
        "toggle-split-button" => toggle_split_button::page,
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
        "pivot" => migrated::pivot,
        "list" => migrated::list,
        "drop-down-button" => migrated::drop_down_button,
        "combo-box" => migrated::combo_box,
        "context-menu" => migrated::context_menu,
        "acrylic" => acrylic::page,
        "reveal" => reveal::page,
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

/// XCG 1.1.1.0 的英文控件名（目录 slug 对应的英文标题）。
///
/// 两个用途：①「全部控件 / What's New / 分类页」按它排字母序 —— 真机按英文名排，
/// 按中文码位排（上、下、亚、信…）没有意义；②控件页右栏 `RelatedControls` 用 XCG
/// 原名反查本仓页面（`ControlInfoData.json` 的引用是英文 `UniqueId`）。
///
/// 在 XCG 目录里的 38 项取 `ControlInfoData.json` 的原名（`ScrollViewer` 不写
/// `ScrollView`、`ListBox` 不写 `List`）；本仓自有的页取同一命名风格的英文名。
/// 逐项对照见 `docs/elegance/reports/dg-10.md` §二。
pub fn english(id: &str) -> &'static str {
    match id {
        // Commanding
        "app-bar-button" => "AppBarButton",
        "app-bar-toggle-button" => "AppBarToggleButton",
        "app-bar-separator" => "AppBarSeparator",
        "button" => "Button",
        "menu-flyout" => "MenuFlyout",
        "swipe-control" => "SwipeControl",
        "content-dialog" => "ContentDialog",
        "menu-bar" => "MenuBar",
        "command-bar-flyout" => "CommandBarFlyout",
        "context-menu" => "ContextMenu",
        "dropdown-menu" => "DropdownMenu",
        "drop-down-button" => "DropDownButton",
        "split-button" => "SplitButton",
        "toggle-button" => "ToggleButton",
        "hyperlink-button" => "HyperlinkButton",
        "repeat-button" => "RepeatButton",
        "toggle-split-button" => "ToggleSplitButton",
        // Collections
        "combo-box" => "ComboBox",
        "grid-view" => "GridView",
        "list" => "ListBox",
        "list-view" => "ListView",
        "tree-view" => "TreeView",
        "table" => "Table",
        "items-repeater" => "ItemsRepeater",
        // Data Input
        "calendar-date-picker" => "CalendarDatePicker",
        "calendar-view" => "CalendarView",
        "check-box" => "CheckBox",
        "color-picker" => "ColorPicker",
        "radio-buttons" => "RadioButton",
        "rating-control" => "RatingControl",
        "slider" => "Slider",
        "toggle-switch" => "ToggleSwitch",
        // Indicators
        "progress-bar" => "ProgressBar",
        "progress-ring" => "ProgressRing",
        "info-badge" => "InfoBadge",
        "info-bar" => "InfoBar",
        // Layout
        "border" => "Border",
        "grid" => "Grid",
        "parallax-view" => "ParallaxView",
        "scroll-view" => "ScrollViewer",
        "split-view" => "SplitView",
        "two-pane-view" => "TwoPaneView",
        "stack-panel" => "StackPanel",
        "tooltip" => "ToolTip",
        "variable-sized-wrap-grid" => "VariableSizedWrapGrid",
        "teaching-tip" => "TeachingTip",
        "pips-pager" => "PipsPager",
        "expander" => "Expander",
        "flyout" => "Flyout",
        // Rich Content
        "image" => "Image",
        "person-picture" => "PersonPicture",
        // Styles
        "acrylic" => "Acrylic",
        "reveal" => "Reveal",
        "animated-icon" => "AnimatedIcon",
        "easing" => "EasingFunction",
        "typography" => "Typography",
        "color" => "Color",
        // Navigation
        "navigation-view" => "NavigationView",
        "pivot" => "Pivot",
        "breadcrumb-bar" => "BreadcrumbBar",
        "tab-view" => "TabView",
        "pager-control" => "PagerControl",
        "frame" => "Frame",
        // Text controls
        "auto-suggest-box" => "AutoSuggestBox",
        "password-box" => "PasswordBox",
        "rich-text-block" => "RichTextBlock",
        "text-block" => "TextBlock",
        "text-box" => "TextBox",
        "number-box" => "NumberBox",
        "text-editor" => "TextEditor",
        "selectable-text" => "SelectableText",
        // Kanesumi
        "tile" => "Tile",
        "title-bar" => "TitleBar",
        "status-bar" => "StatusBar",
        "surface" => "Surface",
        "candidate-window" => "CandidateWindow",
        "window" => "Window",
        _ => "",
    }
}

/// 反查：XCG 英文名 → 本仓目录项（右栏相关控件用）。
pub fn by_english(name: &str) -> Option<&'static ControlInfo> {
    CONTROLS.iter().find(|c| english(c.id) == name)
}

/// 按英文名（不分大小写）排字母序。
fn sorted_by_english<'a>(
    items: impl Iterator<Item = &'a ControlInfo>,
) -> Vec<&'a ControlInfo> {
    let mut items: Vec<&ControlInfo> = items.collect();
    items.sort_by_key(|c| english(c.id).to_ascii_lowercase());
    items
}

/// 某分类下的控件（按英文名字母序 —— 真机分类页同款）。
pub fn in_category(cat: Category) -> impl Iterator<Item = &'static ControlInfo> {
    sorted_by_english(CONTROLS.iter().filter(move |c| c.category == cat)).into_iter()
}

/// 按 id 找分类。
pub fn category(id: &str) -> Option<Category> {
    Category::ALL.into_iter().find(|c| c.id() == id)
}

/// 「最近新增与更新」：状态非 `None` 的目录项（按英文名字母序）。
///
/// What's New 页的唯一数据源：真机 1.1.1.0 的该页不分段，只按标记过滤。
pub fn recent_controls() -> Vec<&'static ControlInfo> {
    sorted_by_english(CONTROLS.iter().filter(|c| c.status != Status::None))
}

/// 全部控件，按**英文控件名**排字母序（「全部控件」页与搜索结果共用）。
pub fn all_by_english() -> Vec<&'static ControlInfo> {
    sorted_by_english(CONTROLS.iter())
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

    /// 侧栏顺序 = 真机 `ControlInfoData.json` 的分组原序，Kanesumi 自留组排最后。
    #[test]
    fn categories_follow_xcg_store_order() {
        let order: Vec<&str> = Category::ALL.iter().map(|c| c.id()).collect();
        assert_eq!(
            order,
            vec![
                "commanding",
                "collections",
                "data-input",
                "indicators",
                "layout",
                "navigation",
                "rich-content",
                "styles",
                "text",
                "kanesumi",
            ],
            "侧栏不是字母序；Kanesumi 必须是最后一组"
        );
    }

    /// 真机 60 项里我们有的按 `ia_store.tsv` 归组；基准外项按任务书 §一-2 的裁量表归组。
    /// 逐项全表见 `docs/elegance/reports/dg-9.md` §一。
    #[test]
    fn controls_are_grouped_like_the_store_ia() {
        let expect = |id: &str, cat: Category| {
            let info = control(id).unwrap_or_else(|| panic!("缺目录项 {id}"));
            assert_eq!(info.category, cat, "{id} 归组与真机 / 裁量表不符");
        };
        // 任务书 §一-1 点名的例子。
        expect("combo-box", Category::Collections);
        expect("tooltip", Category::Layout);
        expect("scroll-view", Category::Layout);
        expect("parallax-view", Category::Layout);
        expect("content-dialog", Category::Commanding);
        expect("person-picture", Category::RichContent);
        expect("image", Category::RichContent);
        expect("swipe-control", Category::Commanding);
        // 任务书 §一-2 的基准外项。
        expect("menu-bar", Category::Commanding);
        expect("command-bar-flyout", Category::Commanding);
        expect("drop-down-button", Category::Commanding);
        expect("split-button", Category::Commanding);
        // DataGrid 本仓没有，最近对应物是 table（多列行）。
        expect("table", Category::Collections);
        expect("items-repeater", Category::Collections);
        expect("radio-buttons", Category::DataInput);
        expect("info-badge", Category::Indicators);
        expect("info-bar", Category::Indicators);
        expect("teaching-tip", Category::Layout);
        expect("pips-pager", Category::Layout);
        expect("expander", Category::Layout);
        expect("breadcrumb-bar", Category::Navigation);
        expect("tab-view", Category::Navigation);
        expect("animated-icon", Category::Styles);
        expect("easing", Category::Styles);
        expect("number-box", Category::Text);
    }

    /// 已删的 13 组时代分类不得借道 i18n / 目录残留复活。
    #[test]
    fn thirteen_group_categories_are_gone() {
        for old in [
            "basic-input",
            "date-time",
            "dialogs-flyouts",
            "media",
            "menus-toolbars",
            "motion",
            "scrolling",
            "status-info",
        ] {
            assert!(
                category(old).is_none(),
                "旧分类 {old} 仍在 Category::ALL 里"
            );
        }
    }

    /// What's New 的唯一过滤口径：`status != None`，且不分组；顺序是英文名。
    #[test]
    fn recent_controls_are_exactly_the_flagged_items() {
        // 精确集合 + 顺序：不是「数量 + 每项带标记」这种弱断言。
        let mut expected: Vec<&str> = CONTROLS
            .iter()
            .filter(|c| c.status != Status::None)
            .map(|c| c.id)
            .collect();
        expected.sort_by_key(|id| english(id).to_ascii_lowercase());
        let got: Vec<&str> = recent_controls().iter().map(|c| c.id).collect();
        assert_eq!(got, expected, "What's New = 全部带标记项，按英文名排序");
        let mut names: Vec<&str> = got.iter().map(|id| english(id)).collect();
        let sorted = {
            let mut n = names.clone();
            n.sort_by_key(|n| n.to_ascii_lowercase());
            n
        };
        assert_eq!(names, sorted, "What's New 按英文控件名排序");
        names.dedup();
        assert!(!got.is_empty(), "What's New 至少要有几项");
    }

    /// 分类页同款：每个分类内的控件按英文名升序（不是目录原序）。
    #[test]
    fn category_items_are_sorted_by_english() {
        for cat in Category::ALL {
            let names: Vec<&str> = in_category(cat).map(|c| english(c.id)).collect();
            let mut sorted = names.clone();
            sorted.sort_by_key(|n| n.to_ascii_lowercase());
            assert_eq!(names, sorted, "分类 {} 应按英文名排序", cat.id());
            assert!(!names.is_empty(), "分类 {} 至少有一项", cat.id());
        }
    }

    /// 每个目录项都有唯一的英文名（右栏反查与排序都依赖它）。
    #[test]
    fn every_control_has_a_unique_english_name() {
        for c in CONTROLS {
            let name = english(c.id);
            assert!(!name.is_empty(), "{} 缺英文名", c.id);
            assert!(
                name.chars().next().is_some_and(|ch| ch.is_ascii_uppercase()),
                "{} 的英文名 `{name}` 应以大写字母开头（XCG 原名风格）",
                c.id
            );
            assert_eq!(
                by_english(name).map(|c| c.id),
                Some(c.id),
                "{} 的英文名 `{name}` 反查不到自己",
                c.id
            );
        }
        let mut names: Vec<&str> = CONTROLS.iter().map(|c| english(c.id)).collect();
        let before = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), before, "英文名不得重复");
    }

    /// 英文名与 XCG `ControlInfoData.json` 的原名一致（右栏 `RelatedControls` 靠它匹配）。
    /// 只钉本仓有页的关键几个（其余逐项见 dg-10 报告 §二；dn-2 的四个按钮页一并钉住）。
    #[test]
    fn english_names_follow_the_xcg_store_json() {
        for (id, name) in [
            ("app-bar-button", "AppBarButton"),
            ("app-bar-toggle-button", "AppBarToggleButton"),
            ("app-bar-separator", "AppBarSeparator"),
            ("button", "Button"),
            ("combo-box", "ComboBox"),
            ("list", "ListBox"),
            ("list-view", "ListView"),
            ("scroll-view", "ScrollViewer"),
            ("radio-buttons", "RadioButton"),
            ("toggle-switch", "ToggleSwitch"),
            ("rich-text-block", "RichTextBlock"),
            // dn-2 的四个基础按钮页：目录里有页之后，右栏 RelatedControls 才能反查到。
            ("toggle-button", "ToggleButton"),
            ("hyperlink-button", "HyperlinkButton"),
            ("repeat-button", "RepeatButton"),
            ("toggle-split-button", "ToggleSplitButton"),
        ] {
            assert_eq!(english(id), name);
        }
        // dn-2 之前 ToggleButton 在本仓没有页，曾用它钉「本仓没有的项不反查」；
        // 现在改用 XCG 1.1.1.0 有、本仓仍未建页的 FlipView，断言语义不变。
        assert!(by_english("FlipView").is_none(), "本仓没有的项不反查");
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

    /// dn-1a 的三个命令栏页：都在 Commanding、都接真实页（判据 A 的「非占位」）。
    #[test]
    fn dn1a_app_bar_pages_are_wired() {
        for (id, name) in [
            ("app-bar-button", "AppBarButton"),
            ("app-bar-toggle-button", "AppBarToggleButton"),
            ("app-bar-separator", "AppBarSeparator"),
        ] {
            let info = control(id).unwrap_or_else(|| panic!("缺目录项 {id}"));
            assert_eq!(info.category, Category::Commanding, "{id} 应在 Commanding");
            assert!(info.page.is_some(), "{id} 缺 page_fn");
            assert!(page_fn(id).is_some(), "{id} 的 page_fn 未接");
            assert_eq!(english(id), name);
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
