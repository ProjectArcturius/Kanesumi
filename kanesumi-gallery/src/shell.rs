// shell.rs —— Gallery 外壳：NavigationView + MetroFrame，整页由元素树写。
//
// dg-3b 起是唯一外壳（旧即时模式 `GalleryApp` 已删）。
// 侧栏底色：合成器背板可用时由它实时模糊窗口背后内容，客户端只叠 tint；
// 不可用（KWin 无 blur / sway / 离屏）时用主题 fallback 纯色。参 docs/ACRYLIC_RECIPE.md。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::frame::{go_back, navigate};
use kanesumi_controls::symbol::Symbol;
use kanesumi_controls::{
    DialogButton, DialogDefaultButton, FormLinkClicked, FrameNavigated, ListItemInvoked,
    MetroAutoSuggestBox, MetroDialog, MetroDialogButton, MetroFrame, MetroNavigationView,
    NavigationBackRequested, NavigationItemInvoked, NavigationPaneMode, NavigationSettingsInvoked,
    NavigationTransition, NavigationViewItem, QuerySubmitted, RadioSelectionChanged, TextChanged,
};
use kanesumi_core::sizes::WidthClass;
use kanesumi_core::{AppearanceId, AppearancePack, Color, MetroTheme, Point, Rect, ThemeColor};
use kanesumi_harness::element::Insets;
use kanesumi_harness::element::layout::GridLength;
use kanesumi_harness::element::widgets::{Border, Grid, Stack};
use kanesumi_harness::element::{
    Action, Align, Key, LayoutProps, LayoutRole, Modifiers, PopupSide, PopupSpec, Tree, WidgetId,
};
use kanesumi_harness::layers::{BackdropMaterial, BackdropTarget, LayerCommand, LayerEvent};
use kanesumi_harness::{AppConfig, CursorKind, EtherRole, InputEvent, TreeApp, WindowStateRequest};

use crate::GALLERY;
use crate::catalog::{self, Category};
use crate::drive::{DriveRequest, DriveView, Driver};
use crate::env;
use crate::frame::{GalleryPages, PageId};
use crate::page::{PAGE_PAD_NARROW, PAGE_PAD_WIDE, SharedPage, ThemeChoice};
use crate::pages::migrated::{ShowDialogDemo, WindowDemoKind, WindowDemoRequest};
use crate::search::{SUGGESTION_LIMIT, SearchHit, SuggestionInvoked, SuggestionRow};

/// 侧栏分类项的起始下标：All controls（0）/ What's New（1）之后（真机无分隔线）。
const NAV_CATEGORY_START: usize = 2;

/// Gallery V2 外壳。
pub struct GalleryV2 {
    config: AppConfig,
    theme: MetroTheme,
    /// 页工厂共享的主题句柄：设置页换主题后，后续新页立即用新主题。
    pages_theme: Rc<RefCell<MetroTheme>>,
    /// 外壳最近一次推来的系统主题（未加外观包）；「跟随系统」用它，未推过时读盘。
    system_theme: Option<MetroTheme>,
    /// 采纳了系统主题、自持颜色（侧栏底）待下一 tick 跟上。
    theme_resync: bool,
    nav: Option<WidgetId>,
    frame: Option<WidgetId>,
    root: Option<WidgetId>,
    pane: Option<WidgetId>,
    /// 合成器 `ether_backdrop_v1` 是否可用（None = 尚未探测）。
    backdrop_available: Option<bool>,
    /// 最近一次下发的背板材质（只在变化时发）。
    last_backdrop: Option<BackdropMaterial>,
    /// 侧栏背板矩形（内容坐标；`after_layout` 每帧同步）。背板模糊区域就是它。
    pane_rect: Option<Rect>,
    /// 根容器矩形（内容坐标 = 内容区大小）。不透明区域由它与 pane 相减得到。
    root_rect: Option<Rect>,
    /// 最近一次下发的不透明区域声明；`None` = 还没发过。
    last_opaque_region: Option<Option<Rect>>,
    /// 侧栏模糊半径（来自 `theme.toml`）。
    blur: f32,
    /// 当前页的共享状态（动作回调 / 页边距节点）。
    page: SharedPage,
    /// 首帧前图标预热的后台线程（`TreeApp::prewarm` 汇合；汇合后为 None）。
    prewarm_icons: Option<std::thread::JoinHandle<()>>,
    /// 页级文字预热线程（`crate::prefetch`）；只在前一次跑完后才按新宽度再起。
    prefetch_text: Option<std::thread::JoinHandle<()>>,
    /// 已按哪个内容宽预热过文字（`0.0` = 还没做）。
    prefetch_width: f32,
    /// 布局给出了新宽度、等上一次预热跑完后再补（防 resize 期间堆线程）。
    prefetch_pending_width: Option<f32>,
    /// 图标预热已按哪个表面缩放做过（`0.0` = 还没做）。缩放在拿到 configure 后才可信，
    /// 首帧可能是 1.0，故按值比较、变化即补一次。
    prefetch_scale: f32,
    /// `KANESUMI_GALLERY_DRIVE` 的帧时钟驱动（未设置 = None）。
    driver: Option<Driver>,
    /// `EDITOR_FOCUS` / `COPY_AT_START`。
    editor_focus: bool,
    focus_applied: bool,
    pending_copy: Option<String>,
    /// 本页文本输入控件的矩形（`after_layout` 同步；指针形状判定用）。
    text_rects: Vec<Rect>,
    /// 窗口页演示按钮的请求（`window_state_request` / `take_minimize_request`）。
    window_request: Option<WindowStateRequest>,
    window_minimize: bool,
    /// 命令条最近一次动作的回显（与旧外壳的 `command_result` 同名语义）。
    command_result: Option<String>,
    /// 侧栏搜索框（`LayoutRole::PaneSearch` 槽里的 `MetroAutoSuggestBox`）。
    search: Option<WidgetId>,
    /// 建议弹层（自建的 Border + 行列表；控件自带弹层区分大小写且无法刷新，见报告）。
    search_popup: Option<WidgetId>,
    search_column: Option<WidgetId>,
    search_rows: Vec<WidgetId>,
    search_hits: Vec<SearchHit>,
    search_highlight: Option<usize>,
    initial: PageId,
}

impl GalleryV2 {
    /// `theme_name` 同 `KANESUMI_GALLERY_THEME`：`light` = 亮色，其余 = 暗色。
    pub fn new(initial: PageId, theme_name: &str) -> Self {
        kanesumi_i18n::register(GALLERY);
        env::warn_unimplemented();
        // 缺省自带图：宿主 Breeze / Adwaita 的实心与描边混用不进 Gallery。
        // 必须在预热线程启动前钉好，否则预热会按旧来源填一版缓存。
        kanesumi_controls::symbol::set_icon_source(env::icon_source());
        let light = theme_name == "light";
        let theme = AppearancePack::win10().apply(if light {
            MetroTheme::ether_light()
        } else {
            MetroTheme::ether_dark()
        });
        let pages_theme = Rc::new(RefCell::new(theme));
        let page = SharedPage::default();
        {
            let mut shared = page.borrow_mut();
            shared.theme_choice = if light {
                ThemeChoice::Light
            } else {
                ThemeChoice::Dark
            };
            shared.appearance = AppearanceId::Win10;
        }
        let backdrop = kanesumi_harness::system_theme::load_backdrop();
        // 侧栏 10 个 Symbol 的主题图标查找是**逐候选名扫盘**：冷缓存（空 HOME / 新主题）
        // 实测 ~110 ms，全落在首帧 paint 段。与外壳的 GPU / 字体初始化并行预热，
        // `prewarm` 在首帧前汇合 —— 首帧只查缓存。1.0 / 2.0 两档覆盖默认与 HiDPI。
        let prewarm_icons = std::thread::spawn(|| {
            for scale in [1.0f32, 2.0] {
                for cat in Category::ALL {
                    let _ = cat.symbol().prefetch_icon(16.0, scale);
                }
            }
        });
        Self {
            root: None,
            pane: None,
            backdrop_available: None,
            last_backdrop: None,
            pane_rect: None,
            root_rect: None,
            last_opaque_region: None,
            blur: backdrop.blur,
            config: AppConfig::new(
                "org.ether.gallery",
                "Kanesumi Gallery",
                EtherRole::Browser,
                960.0,
                720.0,
            ),
            theme,
            pages_theme,
            system_theme: None,
            theme_resync: false,
            page,
            prewarm_icons: Some(prewarm_icons),
            prefetch_text: None,
            prefetch_width: 0.0,
            prefetch_pending_width: None,
            prefetch_scale: 0.0,
            driver: env::drive_config().map(Driver::new),
            editor_focus: env::editor_focus(),
            focus_applied: false,
            pending_copy: env::copy_at_start(),
            text_rects: Vec::new(),
            window_request: env::window_request(),
            window_minimize: false,
            command_result: None,
            search: None,
            search_popup: None,
            search_column: None,
            search_rows: Vec::new(),
            search_hits: Vec::new(),
            search_highlight: None,
            nav: None,
            frame: None,
            initial,
        }
    }

    /// 命令条最近一次动作的 i18n 键（`None` = 尚未执行命令）。
    pub fn command_result(&self) -> Option<&str> {
        self.command_result.as_deref()
    }

    /// `KANESUMI_GALLERY_PAGE`（兼容旧值）解析出的初始页。
    pub fn initial_from_env() -> PageId {
        // 滚动驱动固定在 items-repeater 页（短页兜底也要有可滚示例）。
        if env::has_scroll() {
            return PageId::Control("items-repeater");
        }
        std::env::var("KANESUMI_GALLERY_PAGE")
            .ok()
            .and_then(|v| env::parse_page(&v))
            .unwrap_or(PageId::AllControls)
    }

    /// `KANESUMI_APPEARANCE` → 外观包；缺省 / 未知一律 Win10（Gallery 不跟随桌面环境）。
    fn resolve_appearance(raw: Option<&str>) -> AppearancePack {
        raw.and_then(AppearanceId::parse)
            .map(AppearancePack::for_id)
            .unwrap_or_else(AppearancePack::win10)
    }

    /// 侧栏项 → 页。真机 1.1.1.0：0 = All controls、1 = What's New，**其后直接**是 9 个分组
    ///（没有分隔线），末尾是本仓自留的 Kanesumi。分类仍是「分类页」，不是可展开子项。
    fn page_for_item(index: usize) -> PageId {
        match index {
            0 => PageId::AllControls,
            1 => PageId::WhatsNew,
            _ => index
                .checked_sub(NAV_CATEGORY_START)
                .and_then(|i| Category::ALL.get(i).copied())
                .map_or(PageId::AllControls, PageId::Category),
        }
    }

    /// 页 → 侧栏选中态（顶层选中 / footer 选中）。
    ///
    /// `PageId::Home` 是 All controls 的别名，选中它自己；What's New 选中第 2 项；
    /// 搜索结果页不占侧栏项。
    fn selection_for(page: &PageId) -> (Option<Vec<usize>>, Option<usize>) {
        match page {
            PageId::Home | PageId::AllControls => (Some(vec![0]), None),
            PageId::WhatsNew => (Some(vec![1]), None),
            PageId::Search => (None, None),
            PageId::Settings => (None, Some(0)),
            PageId::Category(cat) => Category::ALL
                .iter()
                .position(|c| c == cat)
                .map(|i| (Some(vec![i + NAV_CATEGORY_START]), None))
                .unwrap_or((None, None)),
            PageId::Control(id) => catalog::control(id)
                .and_then(|info| Category::ALL.iter().position(|c| *c == info.category))
                .map(|i| (Some(vec![i + NAV_CATEGORY_START]), None))
                .unwrap_or((None, None)),
        }
    }

    /// 把 Frame 当前页同步到侧栏选中 / 返回键可用态。
    fn sync_nav(&self, tree: &mut Tree) {
        let (Some(frame), Some(nav)) = (self.frame, self.nav) else {
            return;
        };
        let current = tree
            .get::<MetroFrame<PageId>>(frame)
            .and_then(|f| f.current().cloned());
        let (selected, footer) = current
            .as_ref()
            .map_or((None, None), Self::selection_for);
        let can_back = tree
            .get::<MetroFrame<PageId>>(frame)
            .is_some_and(|f| f.can_go_back());
        // 窄档恒显示返回键：真机 XCG 1.1.1.0 窄档是「返回 + 汉堡并排、标题 x=104」，
        // 深链直达也要占位；无栈时禁用。宽 / 中档沿用 dg-9「有栈才占位」（630 高小窗
        // 多放一行分类）。`back_enabled` 仍只跟栈。
        let narrow = self.page.borrow().width_class == Some(WidthClass::Minimal);
        let back_visible = can_back || narrow;
        // 只有返回键显隐会改布局（多占一行）；选中 / 禁用态纯视觉。整块按「量测失效」走
        // 会把整页重新量排一遍 —— 每次切页白付一次全页布局（2026-12-09 与指示条不动同源）。
        let back_changed = tree
            .get::<MetroNavigationView>(nav)
            .is_none_or(|v| v.back_visible != back_visible);
        tree.edit::<MetroNavigationView, _>(nav, |v, ctx| {
            v.selected = selected;
            v.footer_selected = footer;
            v.back_visible = back_visible;
            v.set_back_enabled(can_back);
            ctx.invalidate_paint();
            if back_changed {
                ctx.invalidate_arrange();
            }
        });
    }

    fn go(&mut self, tree: &mut Tree, page: PageId) {
        let Some(frame) = self.frame else {
            return;
        };
        self.close_search_popup(tree);
        // 目录 → 控件页是「向下一层」，按 Win10 钻取语义播缩放（不是上滑）。
        navigate::<PageId>(tree, frame, page, NavigationTransition::DrillIn);
        self.sync_nav(tree);
    }

    fn back(&mut self, tree: &mut Tree) {
        let Some(frame) = self.frame else {
            return;
        };
        self.close_search_popup(tree);
        go_back::<PageId>(tree, frame);
        self.sync_nav(tree);
    }

    /// 内容对话框演示：真弹层（模态 / 遮罩 / 焦点陷阱），按钮是真节点。
    fn open_demo_dialog(&self, tree: &mut Tree) {
        if tree.popups().next().is_some() {
            return;
        }
        let mut dialog = MetroDialog::new(
            kanesumi_i18n::tr("dialog-demo-title"),
            kanesumi_i18n::tr("dialog-demo-body"),
        );
        dialog.buttons.primary = Some(kanesumi_i18n::tr("dialog-save"));
        dialog.buttons.secondary = Some(kanesumi_i18n::tr("dialog-dont-save"));
        dialog.buttons.close = Some(kanesumi_i18n::tr("dialog-cancel"));
        dialog.buttons.default_button = DialogDefaultButton::Primary;
        let popup = tree.open_popup(
            dialog,
            PopupSpec::default()
                .with_side(PopupSide::Center)
                .with_modal(true)
                .with_light_dismiss(false)
                .with_scrim(true),
        );
        let mut first = None;
        for (slot, label, is_default) in [
            (
                DialogButton::Primary,
                kanesumi_i18n::tr("dialog-save"),
                true,
            ),
            (
                DialogButton::Secondary,
                kanesumi_i18n::tr("dialog-dont-save"),
                false,
            ),
            (
                DialogButton::Close,
                kanesumi_i18n::tr("dialog-cancel"),
                false,
            ),
        ] {
            let id = tree.insert_with(
                popup,
                MetroDialogButton::new(slot, label).default_button(is_default),
                LayoutProps::default().in_role(LayoutRole::Commands),
            );
            first.get_or_insert(id);
        }
        if let Some(first) = first {
            tree.focus(first, true);
        }
    }

    /// 按 `PageShared` 的选择重建主题并推给整棵树（设置页即时生效）。
    fn apply_theme(&mut self, tree: &mut Tree) {
        let (choice, appearance) = {
            let shared = self.page.borrow();
            (shared.theme_choice, shared.appearance)
        };
        let base = match choice {
            ThemeChoice::Light => MetroTheme::ether_light(),
            ThemeChoice::Dark => MetroTheme::ether_dark(),
            // 跟随系统：读 Chorus 的 theme.toml（缺失时它自己回落浅色）。
            ThemeChoice::System => self
                .system_theme
                .unwrap_or_else(kanesumi_harness::system_theme::load),
        };
        let theme = AppearancePack::for_id(appearance).apply(base);
        self.theme = theme;
        *self.pages_theme.borrow_mut() = theme;
        tree.set_theme(theme);
        self.refresh_pane_brush(tree);
    }

    /// 主题变了：侧栏的 fallback 纯色要跟着换；合成器背板可用时仍叠 tint。
    fn refresh_pane_brush(&self, tree: &mut Tree) {
        let Some(pane) = self.pane else {
            return;
        };
        let brush = self.theme.host_backdrop_brush();
        let available = self.backdrop_available == Some(true);
        tree.edit::<Border, _>(pane, |border, ctx| {
            border.background = Some(if available {
                brush.tint.with_alpha(brush.tint_opacity).into()
            } else {
                brush.fallback.into()
            });
            ctx.invalidate_paint();
        });
    }

    /// 搜索结果页（查询写进 `PageShared`，页工厂建页时读取）。
    fn open_search(&mut self, tree: &mut Tree, query: &str) {
        self.close_search_popup(tree);
        self.page.borrow_mut().search_query = query.trim().to_string();
        self.go(tree, PageId::Search);
    }

    /// 输入变化 → 重建建议列表（≤ `SUGGESTION_LIMIT` 条）。
    ///
    /// 为什么不用 `MetroAutoSuggestBox` 自带弹层：它的过滤是大小写敏感的
    /// `str::contains`，`suggestions` 也没有公开的 setter / refresh；为不改控件库，
    /// 外壳只把它当输入框，建议列表在这里自建。已记入报告。
    fn update_search_popup(&mut self, tree: &mut Tree, query: &str) {
        let Some(search) = self.search else {
            return;
        };
        let hits = crate::search::suggest(query, SUGGESTION_LIMIT);
        let width = tree.rect(search).map_or(0.0, |rect| rect.size.width - 2.0);
        if hits.is_empty() || width < 8.0 {
            self.close_search_popup(tree);
            return;
        }
        if let (Some(popup), Some(column)) = (self.search_popup, self.search_column) {
            tree.clear_children(column);
            self.search_rows.clear();
            for hit in &hits {
                let row = tree.insert(
                    column,
                    SuggestionRow::new(hit.info.id, hit.title.clone(), width),
                );
                self.search_rows.push(row);
            }
            tree.invalidate_measure(popup);
        } else {
            let popup = tree.open_popup(
                Border::new()
                    .background(ThemeColor::SurfaceVariant)
                    .stroke(ThemeColor::Divider, 1.0)
                    .padding(Insets::all(1.0)),
                PopupSpec::default()
                    .with_anchor(search)
                    .with_side(PopupSide::Bottom)
                    .with_gap(4.0)
                    .with_light_dismiss(true),
            );
            let column = tree.insert(popup, Stack::column());
            self.search_popup = Some(popup);
            self.search_column = Some(column);
            self.search_rows.clear();
            for hit in &hits {
                let row = tree.insert(
                    column,
                    SuggestionRow::new(hit.info.id, hit.title.clone(), width),
                );
                self.search_rows.push(row);
            }
        }
        self.search_hits = hits;
        self.search_highlight = None;
    }

    fn close_search_popup(&mut self, tree: &mut Tree) {
        if let Some(popup) = self.search_popup.take() {
            tree.close_popup(popup);
        }
        self.search_column = None;
        self.search_rows.clear();
        self.search_hits.clear();
        self.search_highlight = None;
    }

    /// ↑ / ↓：移动建议高亮；由 `on_input` 在树之前截住，焦点仍留在输入框。
    fn move_search_highlight(&mut self, tree: &mut Tree, delta: isize) {
        let n = self.search_hits.len();
        if n == 0 {
            return;
        }
        let next = match self.search_highlight {
            Some(i) => (i as isize + delta).rem_euclid(n as isize) as usize,
            None if delta > 0 => 0,
            None => n - 1,
        };
        self.search_highlight = Some(next);
        for (i, row) in self.search_rows.iter().enumerate() {
            tree.edit::<SuggestionRow, _>(*row, |row, ctx| {
                row.highlighted = i == next;
                ctx.invalidate_paint();
            });
        }
    }

    /// Enter：有高亮就导航到该控件；没有高亮返回 false，让输入框发 `QuerySubmitted`。
    fn activate_search_highlight(&mut self, tree: &mut Tree) -> bool {
        let Some(index) = self.search_highlight else {
            return false;
        };
        let Some(hit) = self.search_hits.get(index).cloned() else {
            return false;
        };
        self.close_search_popup(tree);
        self.go(tree, PageId::Control(hit.info.id));
        true
    }

    /// 目录网格的点击 → 页。索引按各网格自己的列表顺序解释。
    fn grid_target(&self, from: WidgetId, index: usize) -> Option<PageId> {
        let shared = self.page.borrow();
        if Some(from) == shared.whats_new_grid {
            return catalog::recent_controls()
                .get(index)
                .map(|info| PageId::Control(info.id));
        }
        if Some(from) == shared.category_grid {
            return shared
                .category_page
                .and_then(|cat| catalog::in_category(cat).nth(index))
                .map(|info| PageId::Control(info.id));
        }
        if Some(from) == shared.all_controls_grid {
            return catalog::all_by_english()
                .get(index)
                .map(|info| PageId::Control(info.id));
        }
        if Some(from) == shared.search_grid {
            return crate::search::hits(&shared.search_query)
                .get(index)
                .map(|hit| PageId::Control(hit.info.id));
        }
        None
    }

    /// 首帧布局完成后起页级预热线程：文字一次，图标按表面缩放各一次。
    ///
    /// 时机是「布局完成」而不是「首帧前」：宽度要等布局才可信（页头说明按内容宽换行），
    /// 而预热本身不进任何帧计时，早一点只会跟冷启动抢 CPU（参 `crate::prefetch`）。
    pub(crate) fn start_prefetch(&mut self, tree: &mut Tree) {
        let Some(root) = self.root_rect else { return };
        let scale = kanesumi_canvas::surface_scale();
        if scale != self.prefetch_scale {
            self.prefetch_scale = scale;
            crate::prefetch::spawn_icons(scale);
        }
        let pane_w = self.pane_rect.map_or(0.0, |r| r.size.width);
        let content_width = (root.size.width - pane_w).max(1.0);
        // 宽度变了才需要重排（说明段按内容宽折行；卡片文字是定宽，重排一遍也是缓存命中）。
        if (content_width - self.prefetch_width).abs() < 1.0 {
            return;
        }
        // 上一次还在跑就先记下，下一帧再看 —— resize 会逐帧给宽度，不能每帧起一个线程。
        if self.prefetch_text.as_ref().is_some_and(|h| !h.is_finished()) {
            self.prefetch_pending_width = Some(content_width);
            return;
        }
        // 补上「跑的过程中又变了宽度」的那一档（只补最新值）。
        let width = self.prefetch_pending_width.take().unwrap_or(content_width);
        let Some(engine) = tree.engine() else { return };
        // 引擎是 Arc 共享的（字形栈 + 三个缓存都在 `Arc` 里），克隆只 bump 引用计数：
        // 预热线程写的就是绘制线程读的那几份缓存。
        self.prefetch_width = width;
        self.prefetch_text = Some(crate::prefetch::spawn_text(engine.clone(), self.theme, width));
    }
}

impl TreeApp for GalleryV2 {
    /// 首帧前汇合图标预热线程。外壳在帧计时之外调用一次；线程通常在等 GPU / 字体时已跑完。
    fn prewarm(&mut self) {
        if let Some(handle) = self.prewarm_icons.take() {
            let _ = handle.join();
        }
    }

    fn config(&self) -> &AppConfig {
        &self.config
    }

    fn theme(&self) -> MetroTheme {
        self.theme
    }

    /// 外壳推来的系统主题：只有「跟随系统」时采纳，显式浅 / 深色以 Gallery 的选择为准。
    ///
    /// 不裁决时外壳会把树切到系统主题、而侧栏底与页工厂仍是 Gallery 自己的主题，
    /// 真机上页面浅、侧栏与卡片深（2026-12-07 实测）。
    fn resolve_theme(&mut self, system: MetroTheme) -> MetroTheme {
        self.system_theme = Some(system);
        let (choice, appearance) = {
            let shared = self.page.borrow();
            (shared.theme_choice, shared.appearance)
        };
        if choice == ThemeChoice::System {
            AppearancePack::for_id(appearance).apply(system)
        } else {
            self.theme
        }
    }

    /// 采纳了系统主题（树已换）：页工厂立即用新主题，侧栏底下一 tick 跟上。
    fn on_theme(&mut self, theme: MetroTheme) {
        if theme != self.theme {
            self.theme = theme;
            *self.pages_theme.borrow_mut() = theme;
            self.theme_resync = true;
        }
    }

    /// Gallery 的缺省外观钉 Win10（截图 / CI 确定性，参 docs/APPEARANCE.md §四）；
    /// 显式 `KANESUMI_APPEARANCE` 仍可换包（真机实拍 adwaita / breeze 用），但不读桌面环境。
    fn appearance(&self) -> AppearancePack {
        Self::resolve_appearance(
            std::env::var(kanesumi_platform::appearance::ENV_APPEARANCE)
                .ok()
                .as_deref(),
        )
    }

    fn build(&mut self, tree: &mut Tree) {
        // 根背景 + 1×1 Grid：左栏 320 亚克力垫在 NavigationView 之下。
        // 合成器背板可用时根部改透明（材质由 `ether_backdrop_v1` 画），否则由控件烘焙壁纸；
        // 内容页的 Background 始终盖住右半边。
        let root = tree.insert(
            tree.root(),
            Border::new().background(ThemeColor::Background),
        );
        let grid = tree.insert(
            root,
            Grid::new(vec![GridLength::star()], vec![GridLength::star()]),
        );
        // 窗口背后模糊可用时由合成器画；客户端只在上面叠 tint。
        let brush = self.theme.host_backdrop_brush();
        let pane = tree.insert_with(
            grid,
            Border::new().background(brush.fallback),
            LayoutProps::default()
                .with_width(Some(320.0))
                .with_h_align(Align::Start)
                .with_v_align(Align::Stretch),
        );
        self.root = Some(root);
        self.pane = Some(pane);

        let mut items = Vec::with_capacity(Category::ALL.len() + 2);
        // 真机 1.1.1.0：All controls → What's New → 9 个分组，**两项与分组之间没有分隔线**。
        // 图标按真机侧栏取最近现有 Symbol（All controls = 叠放的方块 → Copy；
        // What's New = 时钟 → Clock；分组图标见 `catalog::Category::symbol`）。
        items.push(NavigationViewItem::with_symbol(
            kanesumi_i18n::tr("gallery-all-controls"),
            Symbol::Copy,
        ));
        items.push(NavigationViewItem::with_symbol(
            kanesumi_i18n::tr("gallery-nav-whats-new"),
            Symbol::Clock,
        ));
        for cat in Category::ALL {
            items.push(NavigationViewItem::with_symbol(
                kanesumi_i18n::tr(cat.title_key()),
                cat.symbol(),
            ));
        }
        // Auto（de-a3）：宽档展开、常规档 48 图标栏、窄档只留汉堡键。
        // dg-1 曾钉 Left；dg-2 的 960 / 540 截图需要真实的三档，否则 540 下 320 的
        // pane 会把内容压到 164 px（报告「偏离」节记录）。
        let nav = MetroNavigationView::new(items)
            .with_mode(NavigationPaneMode::Auto)
            .with_back_button(false)
            // dg-10：内容贴 pane 右缘与窗口顶（横幅延伸进标题栏），不再让出 Header Margin。
            // 这是可选 API，控件缺省 (56, 84) 未动（v1 正典）。
            .with_content_origin((0.0, 0.0))
            // footer 设置项跟 Gallery 自己的语言域走（dg-10 §四-1）。
            .with_settings_label(kanesumi_i18n::tr("gallery-settings"));
        let nav_id = tree.insert_with(
            grid,
            nav,
            LayoutProps::default()
                .with_h_align(Align::Stretch)
                .with_v_align(Align::Stretch),
        );
        // 搜索槽（de-a3 的 PaneSearch）：控件高 32，在 40 的搜索行里竖向居中。
        // 建议列表由外壳自建（见 `update_search_popup` 的理由）。
        let search_slot = tree.insert_with(
            nav_id,
            Border::new(),
            LayoutProps::default().in_role(LayoutRole::PaneSearch),
        );
        let search = tree.insert_with(
            search_slot,
            MetroAutoSuggestBox::with_placeholder(kanesumi_i18n::tr("gallery-search-placeholder")),
            LayoutProps::default()
                .with_height(Some(32.0))
                .with_v_align(Align::Center),
        );
        self.search = Some(search);

        // 内容区底：合成器背板可用时根 Border 是透明的（模糊要透出来），页面的不透明底
        // 又在页面自己的图层里。转场把页面提升成图层后，这个图层的不透明度从 0 淡入，
        // 主表面就会露出透明区（真机 2026-12-08：切页瞬间整块内容变空，亮色下是黑闪）。
        // 在内容区垫一层随主题解析的 Background，且它不随页面图层动画。
        let _content_bg = tree.insert_with(
            nav_id,
            Border::new().background(ThemeColor::Background),
            LayoutProps::default()
                .with_h_align(Align::Stretch)
                .with_v_align(Align::Stretch),
        );
        let frame_id = tree.insert_with(
            nav_id,
            MetroFrame::new(GalleryPages {
                theme: self.pages_theme.clone(),
                shared: self.page.clone(),
            }),
            LayoutProps::default()
                .with_h_align(Align::Stretch)
                .with_v_align(Align::Stretch),
        );
        self.nav = Some(nav_id);
        self.frame = Some(frame_id);
        navigate::<PageId>(tree, frame_id, self.initial, NavigationTransition::Suppress);
        self.sync_nav(tree);
    }

    fn on_action(&mut self, tree: &mut Tree, from: WidgetId, action: Action) {
        // 先给当前页：页面自己的示例（按钮 / 勾选）在换页时由 PageBuilder 清空。
        {
            let mut shared = self.page.borrow_mut();
            if let Some(handler) = shared.action.as_mut() {
                handler(tree, from, &action);
            }
        }
        // 侧栏搜索：输入 → 建议；回车（无高亮）→ 结果页。
        if Some(from) == self.search {
            if let Some(TextChanged(text)) = action.downcast_ref::<TextChanged>() {
                self.update_search_popup(tree, text);
                return;
            }
            if let Some(QuerySubmitted(text)) = action.downcast_ref::<QuerySubmitted>() {
                self.open_search(tree, text);
                return;
            }
        }
        // 建议行点击：直接导航到该控件。
        if self.search_rows.contains(&from)
            && let Some(SuggestionInvoked(id)) = action.downcast_ref::<SuggestionInvoked>()
        {
            self.close_search_popup(tree);
            self.go(tree, PageId::Control(id));
            return;
        }
        // 设置页：主题 / 外观包即时生效。
        let settings = self.page.borrow().settings_ids;
        if let Some(settings) = settings {
            if from == settings.theme_radio
                && let Some(RadioSelectionChanged(index)) =
                    action.downcast_ref::<RadioSelectionChanged>()
            {
                self.page.borrow_mut().theme_choice = ThemeChoice::from_index(*index);
                self.apply_theme(tree);
                return;
            }
            if from == settings.appearance_radio
                && let Some(RadioSelectionChanged(index)) =
                    action.downcast_ref::<RadioSelectionChanged>()
            {
                self.page.borrow_mut().appearance = if *index == 1 {
                    AppearanceId::Win11
                } else {
                    AppearanceId::Win10
                };
                self.apply_theme(tree);
                return;
            }
        }
        if let Some(link) = action.downcast_ref::<FormLinkClicked>() {
            let target = link.target.as_ref();
            // 仓库地址只展示：HyperlinkButton 尚未实现，不用 FormLink 冒充外链。
            if target == "all-controls" {
                self.go(tree, PageId::AllControls);
                return;
            }
            // 控件页右栏「相关控件」行：在 Gallery 内导航（dg-10 §三）。
            if let Some(id) = target.strip_prefix("control:")
                && let Some(info) = catalog::control(id)
            {
                self.go(tree, PageId::Control(info.id));
                return;
            }
            // `doc:` 前缀的文档链接只发事件：Gallery 不打开外部程序，收到也不动作。
        }
        if let Some(ListItemInvoked(index)) = action.downcast_ref::<ListItemInvoked>()
            && let Some(page) = self.grid_target(from, *index)
        {
            self.go(tree, page);
            return;
        }
        if let Some(NavigationItemInvoked(i)) = action.downcast_ref::<NavigationItemInvoked>() {
            let page = Self::page_for_item(*i);
            self.go(tree, page);
        } else if action.downcast_ref::<NavigationSettingsInvoked>().is_some() {
            self.go(tree, PageId::Settings);
        } else if action.downcast_ref::<NavigationBackRequested>().is_some() {
            self.back(tree);
        } else if action.downcast_ref::<FrameNavigated>().is_some() {
            self.sync_nav(tree);
        } else if action.downcast_ref::<ShowDialogDemo>().is_some() {
            self.open_demo_dialog(tree);
        } else if let Some(inv) = action.downcast_ref::<kanesumi_controls::CommandInvoked>() {
            self.command_result = Some(
                match inv.index {
                    0 => "command-bar-copied",
                    1 => "command-bar-cut",
                    2 => "command-bar-pasted",
                    _ => "command-bar-selected",
                }
                .to_string(),
            );
        } else if let Some(req) = action.downcast_ref::<WindowDemoRequest>() {
            match req.0 {
                WindowDemoKind::Minimize => self.window_minimize = true,
                WindowDemoKind::Maximize => {
                    self.window_request = Some(WindowStateRequest::Maximized)
                }
                WindowDemoKind::Restore => self.window_request = Some(WindowStateRequest::Normal),
            }
        }
    }

    /// 侧栏背板宽度跟随 NavigationView 的 pane 实际宽（Auto 三档 + 展开/收窄动画）。
    fn tick(&mut self, tree: &mut Tree, dt: f64) {
        if std::mem::take(&mut self.theme_resync) {
            self.refresh_pane_brush(tree);
        }
        // 建议弹层：焦点离开输入框 / 弹层已被轻触关闭 → 清掉外壳侧状态。
        if let Some(popup) = self.search_popup
            && (tree.focused() != self.search || !tree.popups().any(|id| id == popup))
        {
            self.close_search_popup(tree);
        }
        // pf-1：帧时钟驱动。标记行在渲染前落盘，所以第一个 `# drive=<段> begin`
        // 之后的帧归属该段；结束 + 1.5 s 在 tick 里退出 0。
        if self.driver.is_some() {
            let (request, markers, exit) = {
                let driver = self.driver.as_mut().expect("刚判过 is_some");
                let view = DriveView {
                    frame: self.frame,
                    nav: self.nav,
                };
                let request = driver.tick(tree, dt, view);
                (request, driver.take_markers(), driver.exit_now())
            };
            for marker in markers {
                crate::drive::append_marker(&marker);
            }
            if let Some(request) = request {
                match request {
                    DriveRequest::Navigate(page) => self.go(tree, page),
                    DriveRequest::Back => self.back(tree),
                }
            }
            if exit {
                std::process::exit(0);
            }
        }
        // EDITOR_FOCUS：进入 text-editor 页后聚焦编辑器一次。
        if self.editor_focus
            && !self.focus_applied
            && self
                .page
                .borrow()
                .focus
                .is_some()
            && tree
                .get::<MetroFrame<PageId>>(self.frame.unwrap_or_else(|| {
                    // 无 frame（构造早期）时什么也不做。
                    tree.root()
                }))
                .and_then(|f| f.current().cloned())
                == Some(PageId::Control("text-editor"))
        {
            let id = self.page.borrow().focus.unwrap();
            tree.focus(id, true);
            self.focus_applied = true;
        }
        let (Some(nav), Some(pane)) = (self.nav, self.pane) else {
            return;
        };
        let Some(view) = tree.get::<MetroNavigationView>(nav) else {
            return;
        };
        let target = view.pane_width();
        let current = tree.rect(pane).map_or(0.0, |r| r.size.width);
        if (target - current).abs() > 0.5 {
            tree.update_props(pane, |p| p.width = Some(target));
            tree.invalidate_measure(pane);
        }
    }

    /// 驱动期间即使树静止也按刷新周期醒来推进状态（不靠 sleep）。
    fn next_wake_hint(&self) -> Option<f64> {
        self.driver.as_ref().and_then(Driver::next_wake)
    }

    /// Gallery 不轮询任何非 Wayland 通道：图标解码 / 文本塑形都走控件定时器，
    /// 全局菜单命令走 [`kanesumi_harness::wake::request`]（点击即唤醒）。
    ///
    /// 因此静置段直接阻塞到下一个事件 —— 12-08 真机闸门第 14 项「静置 10 s CPU」
    /// 实测 0.128%（每秒 20 次空 step），声明之后降到 0 附近的量级（pf-7）。
    fn idle_poll(&self) -> Option<std::time::Duration> {
        None
    }

    fn on_width_class(&mut self, tree: &mut Tree, class: WidthClass) {
        // 真机 1.1.1.0：宽 / 中档都是 24，窄档 14（SAMPLING §二「页边距」）。
        // dg-10：页头带高、标题位置 / 字号、横幅底边距、网格格尺寸 / 流体项宽、右栏显隐
        // 也随档位改（都在 `page::apply_width_class` 里，正文内部相对布局不动）。
        {
            let mut shared = self.page.borrow_mut();
            shared.width_class = Some(class);
            shared.page_pad = Some(match class {
                WidthClass::Expanded | WidthClass::Compact => PAGE_PAD_WIDE,
                WidthClass::Minimal => PAGE_PAD_NARROW,
            });
        }
        crate::page::apply_width_class(tree, &self.page, class);
        // 窄档返回键的占位随档位变（深链无栈也要显示），立即同步一次。
        self.sync_nav(tree);
    }

    /// 搜索建议的键盘导航必须在树之前截住：焦点留在 `MetroAutoSuggestBox`，
    /// ↑/↓ 不应被它当成无弹层的空操作，Enter 有高亮时也不该发 `QuerySubmitted`。
    fn on_input(&mut self, tree: &mut Tree, event: &InputEvent) -> bool {
        if self.search_popup.is_none() || tree.focused() != self.search {
            return false;
        }
        let InputEvent::KeyPressed { key, .. } = event else {
            return false;
        };
        match key {
            Key::Down => {
                self.move_search_highlight(tree, 1);
                true
            }
            Key::Up => {
                self.move_search_highlight(tree, -1);
                true
            }
            Key::Enter => self.activate_search_highlight(tree),
            Key::Escape => {
                self.close_search_popup(tree);
                true
            }
            _ => false,
        }
    }

    fn on_key(&mut self, tree: &mut Tree, key: Key, modifiers: Modifiers) -> bool {
        // Alt+← 返回（WinUI 习惯；鼠标后退键由外壳映射到同一路径）。
        if key == Key::Left && modifiers.alt {
            self.back(tree);
            return true;
        }
        false
    }

    /// 文本输入控件的矩形每次布局后同步；`cursor_kind` 没有树句柄，只能读这份缓存。
    fn after_layout(&mut self, tree: &mut Tree) {
        // 背板 / 不透明区域都按**内容坐标**算：两者在 `take_layer_commands` 里只读这份缓存，
        // 外壳负责加外框内缩换算到表面坐标。窗口尺寸与 Auto 三档都经重排落到这两个矩形。
        self.pane_rect = self.pane.and_then(|p| tree.rect(p));
        self.root_rect = tree.rect(tree.root());
        self.start_prefetch(tree);
        let ids = self.page.borrow().text_inputs.clone();
        self.text_rects.clear();
        for id in ids {
            if let Some(r) = tree.rect(id) {
                self.text_rects.push(r);
            }
        }
    }

    fn cursor_kind(&self, pos: Point) -> CursorKind {
        if self.text_rects.iter().any(|r| r.contains(pos)) {
            CursorKind::Text
        } else {
            CursorKind::Default
        }
    }

    fn window_state_request(&self) -> Option<WindowStateRequest> {
        self.window_request
    }

    fn take_minimize_request(&mut self) -> bool {
        std::mem::take(&mut self.window_minimize)
    }

    /// 首帧前探测合成器背板能力（`ether_backdrop_v1`）。
    fn initial_backdrop_probe(&self) -> bool {
        true
    }

    fn on_layer_event(&mut self, tree: &mut Tree, _widget: Option<WidgetId>, event: LayerEvent) {
        let LayerEvent::BackdropAvailability { target, available } = event else {
            return;
        };
        if target != BackdropTarget::Main {
            return;
        }
        self.backdrop_available = Some(available);
        // 模糊交给合成器 / KWin；客户端画与 Win10 同值的半透明 tint（0.8），
        // 这样 Ether 与 KWin 两条路观感一致。不可用时退回 fallback 纯色。
        let brush = self.theme.host_backdrop_brush();
        if let Some(pane) = self.pane {
            tree.edit::<Border, _>(pane, |b, ctx| {
                b.background = Some(if available {
                    brush.tint.with_alpha(brush.tint_opacity).into()
                } else {
                    brush.fallback.into()
                });
                ctx.invalidate_paint();
            });
        }
        // 合成器材质要透出来：主表面在这块区域必须是透明的。
        if let Some(root) = self.root {
            tree.edit::<Border, _>(root, |b, ctx| {
                b.background = Some(if available {
                    Color::TRANSPARENT.into()
                } else {
                    ThemeColor::Background.into()
                });
                ctx.invalidate_paint();
            });
        }
    }

    fn take_clipboard_copy(&mut self) -> Option<String> {
        self.pending_copy.take()
    }

    fn take_layer_commands(&mut self) -> Vec<LayerCommand> {
        let mut out = Vec::new();
        // 背板：模糊区域收到侧栏实际矩形（pf-3）。此前 `region: None` = 整窗模糊，
        // KWin 会把内容区一起糊一遍；内容区本来不透明，白付一份合成开销。
        if self.backdrop_available != Some(true) {
            // 能力撤销 / 未探测：撤掉旧材质一次。
            if self.last_backdrop.take().is_some() {
                out.push(LayerCommand::SetBackdrop {
                    target: BackdropTarget::Main,
                    material: None,
                });
            }
        } else {
            // tint 由客户端画（Ether / KWin 两条路一致），合成器只负责模糊。
            // HostBackdrop：侧栏看的是窗口背后此刻已合成的内容（ac-1）。
            let material = BackdropMaterial::new(self.blur, 0, 0.0, self.pane_rect)
                .with_source(kanesumi_harness::layers::BackdropSource::Behind);
            if self.last_backdrop != Some(material) {
                self.last_backdrop = Some(material);
                out.push(LayerCommand::SetBackdrop {
                    target: BackdropTarget::Main,
                    material: Some(material),
                });
            }
        }
        // 不透明区域：页面根铺的是 `ThemeColor::Background` 不透明底，所以内容区不透明；
        // 侧栏那块要透出模糊（能力不可用时是回退纯色，也不透明）。
        //   · 背板可用 → 内容区减去侧栏（侧栏是 0.8 alpha 的 tint，不能声明不透明）；
        //   · 背板不可用 → 整个内容区。
        // 只在声明值变化时发；外壳按值比较，不会每帧重建 `wl_region`。
        if let (Some(root), Some(pane)) = (self.root_rect, self.pane_rect) {
            let opaque = opaque_region(root, pane, self.backdrop_available == Some(true));
            if self.last_opaque_region != Some(opaque) {
                self.last_opaque_region = Some(opaque);
                out.push(LayerCommand::SetOpaqueRegion { region: opaque });
            }
        }
        out
    }
}

/// 主表面不透明区域（内容坐标）：根矩形减去侧栏。
///
/// 页面根铺的是 `ThemeColor::Background` 不透明底，所以内容区不透明；侧栏在背板可用时
/// 是 0.8 alpha 的 tint（下面还有模糊），**不能**声明成不透明 —— 否则合成器把半透明处
/// 当不透明画，露出错误底色。
///
/// - 背板可用且侧栏有宽 → 内容区减去侧栏；
/// - 背板不可用（回退纯色）或侧栏收起到 0 宽 → 整个内容区；
/// - 根矩形为零（还没排布）→ `None`（不声明，合成器按整表面可能透明处理）。
fn opaque_region(root: Rect, pane: Rect, backdrop_available: bool) -> Option<Rect> {
    if root.size.width <= 0.0 || root.size.height <= 0.0 {
        return None;
    }
    if !backdrop_available || pane.size.width <= 0.0 {
        return Some(root);
    }
    let left = pane.right();
    let width = (root.right() - left).max(0.0);
    (width > 0.0).then(|| Rect::new(left, root.origin.y, width, root.size.height))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 背板可用：不透明区从侧栏右缘起（侧栏半透明，不能算不透明）。
    #[test]
    fn opaque_region_excludes_sidebar_when_backdrop_available() {
        let root = Rect::new(0.0, 0.0, 960.0, 720.0);
        let pane = Rect::new(0.0, 0.0, 320.0, 720.0);
        assert_eq!(
            opaque_region(root, pane, true),
            Some(Rect::new(320.0, 0.0, 640.0, 720.0))
        );
    }

    /// 背板不可用：侧栏画回退纯色，整个内容区都不透明。
    #[test]
    fn opaque_region_covers_content_when_backdrop_unavailable() {
        let root = Rect::new(0.0, 0.0, 960.0, 720.0);
        let pane = Rect::new(0.0, 0.0, 320.0, 720.0);
        assert_eq!(opaque_region(root, pane, false), Some(root));
    }

    /// 侧栏收到 0 宽（LeftMinimal 收起）：没有要透出的地方，整个内容区不透明。
    #[test]
    fn opaque_region_covers_content_when_sidebar_collapsed() {
        let root = Rect::new(0.0, 0.0, 960.0, 720.0);
        let pane = Rect::new(0.0, 0.0, 0.0, 720.0);
        assert_eq!(opaque_region(root, pane, true), Some(root));
    }

    /// 侧栏占满整行 / 零尺寸根：不声明（`None` 撤销），不造零宽区域。
    #[test]
    fn opaque_region_is_none_when_nothing_is_opaque() {
        let root = Rect::new(0.0, 0.0, 960.0, 720.0);
        let full = Rect::new(0.0, 0.0, 960.0, 720.0);
        assert_eq!(opaque_region(root, full, true), None);
        assert_eq!(
            opaque_region(Rect::new(0.0, 0.0, 0.0, 0.0), full, true),
            None
        );
    }

    /// F4：Gallery 缺省钉 Win10（不随桌面环境），显式覆盖仍可换包。
    #[test]
    fn gallery_appearance_defaults_win10_and_honors_override() {
        assert_eq!(GalleryV2::resolve_appearance(None).id, AppearanceId::Win10);
        assert_eq!(
            GalleryV2::resolve_appearance(Some("win11")).id,
            AppearanceId::Win11
        );
        assert_eq!(
            GalleryV2::resolve_appearance(Some("adwaita")).id,
            AppearanceId::Adwaita
        );
        assert_eq!(
            GalleryV2::resolve_appearance(Some("bogus")).id,
            AppearanceId::Win10
        );
    }

    use kanesumi_controls::MetroRadioButtons;
    use kanesumi_core::{ColorScheme, CornerRadius};
    use kanesumi_harness::element::testing::TestHarness;

    fn gallery(page: PageId) -> (GalleryV2, TestHarness) {
        gallery_at(page, 960.0)
    }

    fn gallery_at(page: PageId, width: f32) -> (GalleryV2, TestHarness) {
        let mut app = GalleryV2::new(page, "dark");
        let mut h = TestHarness::with_theme(width, 720.0, app.theme());
        app.build(&mut h.tree);
        for _ in 0..4 {
            app.tick(&mut h.tree, 1.0 / 60.0);
            h.frame();
        }
        (app, h)
    }

    fn pump(app: &mut GalleryV2, h: &mut TestHarness) {
        for _ in 0..8 {
            let actions = h.tree.take_actions();
            if actions.is_empty() {
                break;
            }
            for (from, action) in actions {
                app.on_action(&mut h.tree, from, action);
            }
            h.frame();
        }
    }

    fn click_radio(app: &mut GalleryV2, h: &mut TestHarness, id: WidgetId, index: usize) {
        let rects = h
            .tree
            .get::<MetroRadioButtons>(id)
            .expect("单选组")
            .layout(&h.engine, h.rect(id))
            .1;
        h.click_at(rects[index].center());
        pump(app, h);
    }

    #[test]
    fn theme_radio_switches_theme() {
        let (mut app, mut h) = gallery(PageId::Settings);
        let ids = app.page.borrow().settings_ids.expect("设置页单选组");
        assert_eq!(h.tree.theme().scheme, ColorScheme::Dark);
        click_radio(&mut app, &mut h, ids.theme_radio, 0);
        assert_eq!(h.tree.theme().scheme, ColorScheme::Light, "整棵树应换浅色");
        assert_eq!(app.theme().scheme, ColorScheme::Light);
        assert_eq!(
            h.tree.theme().tokens.corner_radius,
            CornerRadius::Square,
            "Win10 包应保持直角"
        );
    }

    #[test]
    fn appearance_switch_changes_control_radius() {
        let (mut app, mut h) = gallery(PageId::Settings);
        let ids = app.page.borrow().settings_ids.expect("设置页单选组");
        assert_eq!(h.tree.theme().tokens.corner_radius, CornerRadius::Square);
        click_radio(&mut app, &mut h, ids.appearance_radio, 1);
        assert_eq!(
            h.tree.theme().tokens.corner_radius,
            CornerRadius::Rounded(4),
            "Win11 包的控件圆角应为 4"
        );
        assert_eq!(app.page.borrow().appearance, AppearanceId::Win11);
    }

    fn label_rect(h: &TestHarness, text: &str) -> kanesumi_core::Rect {
        // 同一条文案可能有隐形态（横幅页的页头带标题在宽档 `visible = false`）；
        // 取可见那枚，否则量到 (0,0,0,0)。
        let id = h
            .tree
            .all_ids()
            .into_iter()
            .find(|id| {
                h.tree
                    .get::<kanesumi_harness::element::widgets::Label>(*id)
                    .is_some_and(|label| label.text == text)
                    && h.tree.props(*id).is_none_or(|p| p.visible)
            })
            .unwrap_or_else(|| panic!("找不到文案 {text}"));
        h.rect(id)
    }

    /// 落地页几何：横幅**通栏**（比网格宽两侧各 24）、标题压在横幅内、卡 345×140、
    /// 横向步进 365（345 + 4 外边距 + 16 间距）、纵向步进 160。
    #[test]
    fn all_controls_geometry_banner_title_and_cards() {
        // 960 宽 = 48 pane（Compact）+ 内容原点 0（dg-10 不再让 56 nav Header Margin）。
        let (app, h) = gallery_at(PageId::Home, 960.0);
        let shared = app.page.borrow();
        let grid = h.rect(shared.all_controls_grid.expect("全部控件网格"));
        let banner = h
            .tree
            .all_ids()
            .into_iter()
            .filter(|id| {
                h.tree
                    .get::<kanesumi_harness::element::widgets::Border>(*id)
                    .is_some()
            })
            .map(|id| h.rect(id))
            .find(|r| (r.size.height - crate::pages::home::BANNER_H).abs() < 0.5)
            .expect("落地页应有 250 高的横幅");
        assert!(
            (grid.origin.x - 72.0).abs() < 0.5,
            "960 宽下网格左缘 = 48 pane + 0 内容原点 + 24 pad：{}",
            grid.origin.x
        );
        assert!(
            (banner.origin.x - (grid.origin.x - 24.0)).abs() < 0.5,
            "横幅应通栏（比网格左移一个页边距）：banner={banner:?} grid={grid:?}"
        );
        assert!(
            (banner.size.width - (grid.size.width + 48.0)).abs() < 0.5,
            "横幅 = 网格宽 + 两侧页边距：banner={banner:?} grid={grid:?}"
        );
        // 浮层滚动条（dg-10）：通栏横幅贴到窗口右缘，网格仍留 24 页边距。
        assert!(
            (banner.right() - 960.0).abs() < 0.5,
            "960 宽下横幅应贴右缘：banner={banner:?}"
        );
        assert!(
            (grid.right() - (960.0 - 24.0)).abs() < 0.5,
            "网格右缘 = 窗口 − 24：grid={grid:?}"
        );

        let title = label_rect(&h, "全部控件");
        assert!(
            title.origin.x >= banner.origin.x
                && title.origin.y >= banner.origin.y
                && title.bottom() <= banner.bottom(),
            "标题应压在横幅内：title={title:?} banner={banner:?}"
        );

        let mut cards: Vec<kanesumi_core::Rect> = h
            .tree
            .all_ids()
            .into_iter()
            .filter(|id| {
                h.tree
                    .get::<kanesumi_harness::element::widgets::Border>(*id)
                    .is_some()
            })
            .map(|id| h.rect(id))
            .filter(|r| (r.size.width - 345.0).abs() < 0.5 && (r.size.height - 140.0).abs() < 0.5)
            .collect();
        cards.sort_by(|a, b| {
            a.origin
                .y
                .partial_cmp(&b.origin.y)
                .unwrap()
                .then(a.origin.x.partial_cmp(&b.origin.x).unwrap())
        });
        assert!(cards.len() >= 3, "{cards:?}");
        assert!((cards[0].origin.x - grid.origin.x).abs() < 0.5);
        assert!(
            (cards[0].origin.y - (banner.bottom() + 24.0)).abs() < 0.5,
            "横幅下应留 24 再起卡：card={:?} banner={banner:?}",
            cards[0]
        );
        assert!(
            (cards[1].origin.x - cards[0].origin.x - 365.0).abs() < 0.5,
            "横向步进应为 345 + 4 外边距 + 16 间距 = 365：{cards:?}"
        );
        assert!(
            (cards[1].origin.y - cards[0].origin.y).abs() < 0.5,
            "前两张应在同一行：{cards:?}"
        );
        assert!(
            (cards[2].origin.y - cards[0].origin.y - 160.0).abs() < 0.5,
            "纵向步进应为 140 + 4 外边距 + 16 间距 = 160：{cards:?}"
        );
    }

    /// 窄档页边距 = 14（真机 125% 下 ≈14.4，取 14）；宽 / 中档 = 24。
    ///
    /// `TestHarness` 不派发 `on_width_class`（真实 `TreeHost` 会在每次跨档时调），
    /// 所以这里手动调外壳回调，验「档位 → 边距」的映射与改动落地。
    #[test]
    fn narrow_page_padding_is_14() {
        let (mut app, mut h) = gallery_at(PageId::AllControls, 587.0);
        app.on_width_class(&mut h.tree, WidthClass::Minimal);
        h.frame();
        let grid = h.rect(app.page.borrow().all_controls_grid.expect("全部控件网格"));
        // LeftMinimal：pane 推挤 0 + 内容原点 0 + 页边距 14（dg-10 起不再让 Header Margin 56）。
        assert!(
            (grid.origin.x - 14.0).abs() < 0.5,
            "587 宽下网格左缘应为 14：{}",
            grid.origin.x
        );
    }

    /// 窄档卡片拉满可用宽：587 − 2×14 = 559 外框，卡模板 559 − 4 项壳外边距 = 555；
    /// 高 120（真机 GridViewItem 558 含 4px 外边距，可见卡 ≈554）。浮层滚动条不占宽。
    #[test]
    fn narrow_cards_fill_available_width() {
        let (mut app, mut h) = gallery_at(PageId::AllControls, 587.0);
        app.on_width_class(&mut h.tree, WidthClass::Minimal);
        h.frame();
        // 第一帧按旧视口 realize，arrange 更新视口后置 dirty；第二帧重跑模板拿到 555。
        h.frame();
        let grid = h.rect(app.page.borrow().all_controls_grid.expect("全部控件网格"));
        assert!(
            (grid.size.width - 559.0).abs() < 0.5,
            "587 宽、14 页边距、浮层滚动条：网格宽 559，实际 {grid:?}"
        );
        let banner = h
            .tree
            .all_ids()
            .into_iter()
            .filter(|id| {
                h.tree
                    .get::<kanesumi_harness::element::widgets::Border>(*id)
                    .is_some()
            })
            .map(|id| h.rect(id))
            .find(|r| (r.size.height - crate::pages::home::BANNER_H).abs() < 0.5)
            .expect("落地页应有横幅");
        assert!(
            (banner.right() - 587.0).abs() < 0.5,
            "窄档横幅也应贴右缘：{banner:?}"
        );
        let mut cards: Vec<kanesumi_core::Rect> = h
            .tree
            .all_ids()
            .into_iter()
            .filter(|id| {
                h.tree
                    .get::<kanesumi_harness::element::widgets::Border>(*id)
                    .is_some()
            })
            .map(|id| h.rect(id))
            .filter(|r| (r.size.width - 555.0).abs() < 0.5 && (r.size.height - 120.0).abs() < 0.5)
            .collect();
        cards.sort_by(|a, b| a.origin.y.total_cmp(&b.origin.y));
        assert!(!cards.is_empty(), "窄档应有 555 × 120 的卡");
        let first = cards[0];
        assert!((first.origin.x - 14.0).abs() < 0.5, "卡左缘 14：{first:?}");
        assert!(
            (first.origin.y - (banner.bottom() + 14.0)).abs() < 0.5,
            "横幅下留 14 起卡：{first:?} banner={banner:?}"
        );
        assert!((first.right() - 569.0).abs() < 0.5, "卡右缘：{first:?}");
    }

    /// 窄档 nav：返回 + 汉堡并排（XCG 的 0..48 / 48..96），页标题同一行 x=104。
    /// 深链无栈也显示返回键（禁用）；宽 / 中档仍「有栈才占位」。
    #[test]
    fn narrow_nav_has_back_and_toggle_side_by_side() {
        let (mut app, mut h) = gallery_at(PageId::AllControls, 587.0);
        app.on_width_class(&mut h.tree, WidthClass::Minimal);
        h.frame();
        let nav_id = app.nav.expect("侧栏");
        let nav = h.tree.get::<MetroNavigationView>(nav_id).unwrap();
        assert!(nav.back_visible, "窄档应显示返回键（无栈时禁用）");
        assert!(!nav.back_enabled, "无栈时返回键禁用");
        let nr = h.rect(nav_id);
        let back = nav.back_rect(nr).expect("返回键 rect");
        let toggle = nav.toggle_rect(nr);
        assert_eq!((back.origin.x, back.origin.y), (nr.origin.x, nr.origin.y));
        assert!(
            (toggle.origin.x - back.right()).abs() < 0.5,
            "汉堡应紧贴返回键右侧：back={back:?} toggle={toggle:?}"
        );
        assert_eq!(toggle.origin.y, back.origin.y, "两者同一行");
        let title = label_rect(&h, &kanesumi_i18n::tr("gallery-all-controls"));
        assert!(
            (title.origin.x - 104.0).abs() < 0.5,
            "窄档页标题 x=104：{title:?}"
        );
        assert!(title.origin.y < 20.0, "页标题在顶栏行：{title:?}");
    }

    /// 侧栏顺序照真机 1.1.1.0：All controls → What's New → 9 组 + Kanesumi，**没有分隔线**。
    #[test]
    fn sidebar_is_all_controls_then_whats_new_without_separator() {
        let (app, h) = gallery(PageId::Home);
        let node = h
            .tree
            .get::<MetroNavigationView>(app.nav.expect("侧栏"))
            .expect("NavigationView");
        assert_eq!(node.items.len(), Category::ALL.len() + 2);
        assert_eq!(node.items[0].label, kanesumi_i18n::tr("gallery-all-controls"));
        assert_eq!(
            node.items[1].label,
            kanesumi_i18n::tr("gallery-nav-whats-new")
        );
        assert!(
            node.items
                .iter()
                .all(|item| item.kind != kanesumi_controls::NavigationItemKind::Separator),
            "真机两项与分组之间没有分隔线"
        );
        for (i, cat) in Category::ALL.iter().enumerate() {
            assert_eq!(node.items[2 + i].label, kanesumi_i18n::tr(cat.title_key()));
        }
        assert_eq!(node.selected, Some(vec![0]), "落地页选中 All controls");
    }

    /// 分类选中态要算上顶部两项的偏移，返回键语义不变（无栈不可退）。
    #[test]
    fn category_selection_accounts_for_top_items() {
        let (app, h) = gallery(PageId::Category(Category::Commanding));
        let node = h
            .tree
            .get::<MetroNavigationView>(app.nav.expect("侧栏"))
            .expect("NavigationView");
        let commanding = Category::ALL
            .iter()
            .position(|c| *c == Category::Commanding)
            .expect("Commanding 分类");
        assert_eq!(node.selected, Some(vec![2 + commanding]));
        assert!(!node.back_visible, "落地页直接进分类页，无返回栈");
        assert_eq!(
            GalleryV2::page_for_item(2 + commanding),
            PageId::Category(Category::Commanding)
        );
        assert_eq!(GalleryV2::page_for_item(0), PageId::AllControls);
        assert_eq!(GalleryV2::page_for_item(1), PageId::WhatsNew);
        assert_eq!(
            GalleryV2::selection_for(&PageId::AllControls),
            (Some(vec![0]), None)
        );
        assert_eq!(
            GalleryV2::selection_for(&PageId::Home),
            (Some(vec![0]), None),
            "Home 是 All controls 的别名，选中同一项"
        );
        assert_eq!(
            GalleryV2::selection_for(&PageId::WhatsNew),
            (Some(vec![1]), None)
        );
        assert_eq!(GalleryV2::selection_for(&PageId::Search), (None, None));
    }

    /// 右栏「相关控件」行点进 Gallery 内的对应控件页（dg-10 §三）。
    #[test]
    fn related_control_link_navigates_within_gallery() {
        let (mut app, mut h) = gallery_at(PageId::Control("button"), 1387.0);
        let link = h
            .tree
            .all_ids()
            .into_iter()
            .find(|id| {
                h.tree
                    .get::<kanesumi_controls::MetroFormLink>(*id)
                    .is_some_and(|l| l.target.as_ref() == "control:app-bar-button")
            })
            .expect("Button 页右栏应有 AppBarButton 相关行");
        h.click_at(h.rect(link).center());
        pump(&mut app, &mut h);
        let current = h
            .tree
            .get::<MetroFrame<PageId>>(app.frame.unwrap())
            .and_then(|f| f.current().copied());
        assert_eq!(current, Some(PageId::Control("app-bar-button")));
        // 正常导航有栈：返回键可见且可用（窄档的并排布局另测）。
        let nav = h
            .tree
            .get::<MetroNavigationView>(app.nav.expect("侧栏"))
            .expect("NavigationView");
        assert!(nav.back_visible, "导航后应显示返回键");
        assert!(nav.back_enabled, "有栈返回键应可用");
    }

    /// 文档链接只发事件，不在 Gallery 里打开外部程序、也不换页。
    #[test]
    fn documentation_link_does_not_navigate_or_open_external() {
        let (mut app, mut h) = gallery_at(PageId::Control("button"), 1387.0);
        let link = h
            .tree
            .all_ids()
            .into_iter()
            .find(|id| {
                h.tree
                    .get::<kanesumi_controls::MetroFormLink>(*id)
                    .is_some_and(|l| l.target.starts_with("doc:"))
            })
            .expect("Button 页右栏应有文档链接");
        h.click_at(h.rect(link).center());
        pump(&mut app, &mut h);
        let current = h
            .tree
            .get::<MetroFrame<PageId>>(app.frame.unwrap())
            .and_then(|f| f.current().copied());
        assert_eq!(current, Some(PageId::Control("button")), "文档链接不换页");
        assert!(app.window_state_request().is_none(), "文档链接不动窗口");
    }

    /// footer 设置项文案取 Gallery 自己的语言域（dg-10 §四-1），不是控件缺省 `nav-settings`。
    #[test]
    fn footer_settings_label_uses_gallery_domain() {
        let (app, h) = gallery(PageId::Home);
        let nav = h
            .tree
            .get::<MetroNavigationView>(app.nav.expect("侧栏"))
            .expect("NavigationView");
        assert_eq!(
            nav.settings_label.as_deref(),
            Some(kanesumi_i18n::tr("gallery-settings").as_str())
        );
    }

    /// 旧首页的「全部控件」链接已随三段页删除，但 `FormLinkClicked("all-controls")`
    /// 的转发语义保留（外部页面 / 演示仍可能发这个动作）。
    #[test]
    fn all_controls_link_action_still_navigates() {
        let (mut app, mut h) = gallery_at(PageId::Category(Category::Layout), 960.0);
        // 页里不再有链接，就临时挂一枚真链接到根上，点它 → 外壳转发 → 导航。
        let link = h.tree.insert(
            h.root(),
            kanesumi_controls::MetroFormLink::new("全部控件", "all-controls"),
        );
        h.frame();
        h.click_at(h.rect(link).center());
        pump(&mut app, &mut h);
        let current = h
            .tree
            .get::<MetroFrame<PageId>>(app.frame.unwrap())
            .and_then(|f| f.current().copied());
        assert_eq!(current, Some(PageId::AllControls));
    }

    /// 分类卡点击 → 该类第一个控件页。
    #[test]
    fn category_card_click_navigates() {
        let (mut app, mut h) = gallery_at(PageId::Category(Category::Commanding), 960.0);
        let grid = app.page.borrow().category_grid.expect("分类网格");
        let card = h
            .tree
            .all_ids()
            .into_iter()
            .filter(|id| h.tree.get::<kanesumi_harness::element::widgets::Border>(*id).is_some())
            .map(|id| (id, h.rect(id)))
            .filter(|(_, r)| (r.size.width - 345.0).abs() < 0.5 && (r.size.height - 140.0).abs() < 0.5)
            .min_by(|a, b| a.1.origin.y.partial_cmp(&b.1.origin.y).unwrap())
            .map(|(id, _)| id);
        let card = card.expect("分类页应有卡");
        assert!(h.rect(card).bottom() <= h.rect(grid).bottom() + 0.5);
        h.click_at(h.rect(card).center());
        pump(&mut app, &mut h);
        let current = h
            .tree
            .get::<MetroFrame<PageId>>(app.frame.unwrap())
            .and_then(|f| f.current().copied());
        let first = catalog::in_category(Category::Commanding)
            .next()
            .expect("Commanding 至少一项");
        assert_eq!(current, Some(PageId::Control(first.id)));
    }

    /// ↑ 高亮首条，Enter 直接导航（走 `on_input`，树之前截住）。
    #[test]
    fn search_arrow_enter_navigates() {
        let (mut app, mut h) = gallery_at(PageId::Home, 1200.0);
        let search = app.search.expect("侧栏搜索框");
        h.click(search);
        h.tree.focus(search, true);
        h.key(Key::Char('按'));
        pump(&mut app, &mut h);
        let expected = app.search_hits.first().expect("至少一条命中").info.id;
        let down = InputEvent::KeyPressed {
            key: Key::Down,
            modifiers: Modifiers::NONE,
            repeat: false,
        };
        assert!(app.on_input(&mut h.tree, &down), "↓ 应被搜索建议截住");
        assert_eq!(app.search_highlight, Some(0));
        let enter = InputEvent::KeyPressed {
            key: Key::Enter,
            modifiers: Modifiers::NONE,
            repeat: false,
        };
        assert!(app.on_input(&mut h.tree, &enter), "Enter 应选中高亮项");
        pump(&mut app, &mut h);
        let current = h
            .tree
            .get::<MetroFrame<PageId>>(app.frame.unwrap())
            .and_then(|f| f.current().copied());
        assert_eq!(current, Some(PageId::Control(expected)));
    }

    /// 回车无高亮 → 搜索结果页（有高亮时由 `on_input` 导航到控件）。
    #[test]
    fn search_enter_opens_results() {
        let (mut app, mut h) = gallery_at(PageId::Home, 1200.0);
        let search = app.search.expect("侧栏搜索框");
        h.click(search);
        h.tree.focus(search, true);
        h.key(Key::Char('按'));
        pump(&mut app, &mut h);
        assert!(app.search_highlight.is_none(), "键入后不应自动高亮");
        h.key(Key::Enter);
        pump(&mut app, &mut h);
        let current = h
            .tree
            .get::<MetroFrame<PageId>>(app.frame.unwrap())
            .and_then(|f| f.current().copied());
        assert_eq!(current, Some(PageId::Search));
        assert_eq!(app.page.borrow().search_query, "按");
    }

    /// 侧栏搜索：键入出建议，点选建议直接导航到该控件页。
    #[test]
    fn search_suggestion_click_navigates() {
        let (mut app, mut h) = gallery_at(PageId::Home, 1200.0);
        let search = app.search.expect("侧栏搜索框");
        assert!(h.rect(search).size.width > 0.0, "1200 宽应展开 pane");
        h.click(search);
        h.tree.focus(search, true);
        h.key(Key::Char('按'));
        pump(&mut app, &mut h);
        assert!(app.search_popup.is_some(), "键入应打开建议弹层");
        let row = h
            .tree
            .all_ids()
            .into_iter()
            .find(|id| h.tree.get::<SuggestionRow>(*id).is_some())
            .expect("建议弹层里应有行");
        let expected = app.search_hits.first().expect("至少一条命中").info.id;
        h.click_at(h.rect(row).center());
        pump(&mut app, &mut h);
        let current = h
            .tree
            .get::<MetroFrame<PageId>>(app.frame.unwrap())
            .and_then(|f| f.current().copied());
        assert_eq!(current, Some(PageId::Control(expected)));
    }
}
