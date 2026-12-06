// shell.rs —— Gallery 外壳：NavigationView + MetroFrame，整页由元素树写。
//
// dg-3b 起是唯一外壳（旧即时模式 `GalleryApp` 已删）。
// 侧栏底色：合成器背板可用时由它实时模糊窗口背后内容，客户端只叠 tint；
// 不可用（KWin 无 blur / sway / 离屏）时用主题 fallback 纯色。参 docs/ACRYLIC_RECIPE.md。

use kanesumi_controls::frame::{go_back, navigate};
use kanesumi_controls::{
    DialogButton, DialogDefaultButton, FrameNavigated, MetroDialog, MetroDialogButton, MetroFrame,
    MetroNavigationView, NavigationBackRequested, NavigationItemInvoked, NavigationPaneMode,
    NavigationSettingsInvoked, NavigationTransition, NavigationViewItem,
};
use kanesumi_core::{AppearanceId, AppearancePack, Color, MetroTheme, Point, Rect, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Grid};
use kanesumi_harness::layers::{BackdropMaterial, BackdropTarget, LayerCommand, LayerEvent};
use kanesumi_harness::element::layout::GridLength;
use kanesumi_harness::element::{
    Action, Align, Key, LayoutProps, LayoutRole, Modifiers, PopupSide, PopupSpec, Tree, WidgetId,
};
use kanesumi_harness::element::widgets::Border as MarginBorder;
use kanesumi_core::sizes::WidthClass;
use kanesumi_harness::element::Insets;
use kanesumi_harness::{AppConfig, CursorKind, EtherRole, TreeApp, WindowStateRequest};

use crate::catalog::{self, Category};
use crate::drive::{DriveRequest, DriveView, Driver};
use crate::env;
use crate::page::{PAGE_PAD, PAGE_PAD_WIDE, SharedPage};
use crate::pages::migrated::{ShowDialogDemo, WindowDemoKind, WindowDemoRequest};
use crate::GALLERY;
use crate::frame::{GalleryPages, PageId};

/// Gallery V2 外壳。
pub struct GalleryV2 {
    config: AppConfig,
    theme: MetroTheme,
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
        let theme = if theme_name == "light" {
            MetroTheme::ether_light()
        } else {
            MetroTheme::ether_dark()
        };
        let backdrop = kanesumi_harness::system_theme::load_backdrop();
        // 侧栏 13 个 Symbol 的主题图标查找是**逐候选名扫盘**：冷缓存（空 HOME / 新主题）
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
            page: SharedPage::default(),
            prewarm_icons: Some(prewarm_icons),
            driver: env::drive_config().map(Driver::new),
            editor_focus: env::editor_focus(),
            focus_applied: false,
            pending_copy: env::copy_at_start(),
            text_rects: Vec::new(),
            window_request: env::window_request(),
            window_minimize: false,
            command_result: None,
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
            .unwrap_or(PageId::Home)
    }

    /// `KANESUMI_APPEARANCE` → 外观包；缺省 / 未知一律 Win10（Gallery 不跟随桌面环境）。
    fn resolve_appearance(raw: Option<&str>) -> AppearancePack {
        raw.and_then(AppearanceId::parse)
            .map(AppearancePack::for_id)
            .unwrap_or_else(AppearancePack::win10)
    }

    /// 侧栏项 → 页（侧栏只有 13 个分类；首页是启动页，靠返回键回来）。
    fn page_for_item(index: usize) -> PageId {
        Category::ALL
            .get(index)
            .copied()
            .map_or(PageId::Home, PageId::Category)
    }

    /// 页 → 侧栏选中态（顶层选中 / footer 选中）。
    fn selection_for(page: &PageId) -> (Option<Vec<usize>>, Option<usize>) {
        match page {
            PageId::Home => (None, None),
            PageId::Settings => (None, Some(0)),
            PageId::Category(cat) => Category::ALL
                .iter()
                .position(|c| c == cat)
                .map(|i| (Some(vec![i]), None))
                .unwrap_or((None, None)),
            PageId::Control(id) => catalog::control(id)
                .and_then(|info| Category::ALL.iter().position(|c| *c == info.category))
                .map(|i| (Some(vec![i]), None))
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
        tree.edit::<MetroNavigationView, _>(nav, |v, _| {
            v.selected = selected;
            v.footer_selected = footer;
            // 返回键只在有栈时占位：630 高的小窗里能多放下一行分类。
            v.back_visible = can_back;
            v.set_back_enabled(can_back);
        });
    }

    fn go(&mut self, tree: &mut Tree, page: PageId) {
        let Some(frame) = self.frame else {
            return;
        };
        navigate::<PageId>(tree, frame, page, NavigationTransition::Entrance);
        self.sync_nav(tree);
    }

    fn back(&mut self, tree: &mut Tree) {
        let Some(frame) = self.frame else {
            return;
        };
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

        let mut items = Vec::with_capacity(Category::ALL.len());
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
            .with_back_button(false);
        let nav_id = tree.insert_with(
            grid,
            nav,
            LayoutProps::default()
                .with_h_align(Align::Stretch)
                .with_v_align(Align::Stretch),
        );
        let frame_id = tree.insert_with(
            nav_id,
            MetroFrame::new(GalleryPages {
                theme: self.theme.clone(),
                shared: self.page.clone(),
            }),
            LayoutProps::default()
                .with_h_align(Align::Stretch)
                .with_v_align(Align::Stretch),
        );
        self.nav = Some(nav_id);
        self.frame = Some(frame_id);
        navigate::<PageId>(
            tree,
            frame_id,
            self.initial.clone(),
            NavigationTransition::Suppress,
        );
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
                WindowDemoKind::Maximize => self.window_request = Some(WindowStateRequest::Maximized),
                WindowDemoKind::Restore => self.window_request = Some(WindowStateRequest::Normal),
            }
        }
    }

    /// 侧栏背板宽度跟随 NavigationView 的 pane 实际宽（Auto 三档 + 展开/收窄动画）。
    fn tick(&mut self, tree: &mut Tree, dt: f64) {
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

    fn on_width_class(&mut self, tree: &mut Tree, class: WidthClass) {
        let pad = if class == WidthClass::Expanded {
            PAGE_PAD_WIDE
        } else {
            PAGE_PAD
        };
        let margin = self.page.borrow().margin;
        if let Some(margin) = margin {
            tree.edit::<MarginBorder, _>(margin, |b, ctx| {
                b.padding = Insets::all(pad);
                ctx.invalidate_measure();
            });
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
}
