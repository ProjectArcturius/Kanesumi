// shell.rs —— Gallery 外壳：NavigationView + MetroFrame，整页由元素树写。
//
// dg-3b 起是唯一外壳（旧即时模式 `GalleryApp` 已删）。
// 侧栏底色由 `AcrylicPane` 承担：合成器背板可用时实时模糊，否则客户端壁纸烘焙。

use kanesumi_controls::frame::{go_back, navigate};
use kanesumi_controls::{
    DialogButton, DialogDefaultButton, FrameNavigated, MetroDialog, MetroDialogButton, MetroFrame,
    MetroNavigationView, NavigationBackRequested, NavigationItemInvoked, NavigationPaneMode,
    NavigationSettingsInvoked, NavigationTransition, NavigationViewItem,
};
use kanesumi_core::{Color, MetroTheme, Point, Rect, ThemeColor};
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

use crate::acrylic_pane::{AcrylicPane, PaneMaterial};
use crate::catalog::{self, Category};
use crate::env;
use crate::page::{PAGE_PAD, PAGE_PAD_WIDE, PageShared, SharedPage};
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
    /// 侧栏亚克力参数（来自 `theme.toml`）。
    blur: f32,
    tint_opacity: f32,
    /// Baked 兜底用的壁纸。
    wallpaper: Option<kanesumi_canvas::Icon>,
    /// 当前页的共享状态（动作回调 / 页边距节点）。
    page: SharedPage,
    /// `DRIVE=scroll`：总时长与已过秒数。
    drive: Option<f64>,
    drive_t: f64,
    drive_entered: bool,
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
        let theme = if theme_name == "light" {
            MetroTheme::ether_light()
        } else {
            MetroTheme::ether_dark()
        };
        let backdrop = kanesumi_harness::system_theme::load_backdrop();
        // 壁纸只用于侧栏，解码上限压到 1280×720：反正要模糊，没必要解原图。
        let wallpaper = backdrop
            .wallpaper
            .as_ref()
            .and_then(|p| kanesumi_canvas::rasterize_image(p, Some((1280, 720))));
        Self {
            root: None,
            pane: None,
            backdrop_available: None,
            last_backdrop: None,
            blur: backdrop.blur,
            tint_opacity: backdrop.tint,
            wallpaper,
            config: AppConfig::new(
                "org.ether.gallery",
                "Kanesumi Gallery",
                EtherRole::Browser,
                960.0,
                720.0,
            ),
            theme,
            page: SharedPage::default(),
            drive: env::scroll_drive(),
            drive_t: 0.0,
            drive_entered: false,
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
        // 滚动驱动固定在 items-repeater 页（旧驱动固定 Input 页）。
        if env::scroll_drive().is_some() {
            return PageId::Control("items-repeater");
        }
        std::env::var("KANESUMI_GALLERY_PAGE")
            .ok()
            .and_then(|v| env::parse_page(&v))
            .unwrap_or(PageId::Home)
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
    fn config(&self) -> &AppConfig {
        &self.config
    }

    fn theme(&self) -> MetroTheme {
        self.theme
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
        let pane = tree.insert_with(
            grid,
            AcrylicPane::new(
                PaneMaterial::Baked,
                self.wallpaper.clone(),
                self.blur,
                self.tint_opacity,
            ),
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
        // 旧 tp-a7 驱动语义：0.3 s 后把指针放到 (22%, 82%)，每帧滚 48 px，时长到点退出。
        if let Some(secs) = self.drive {
            self.drive_t += dt.min(0.05);
            let (w, h) = tree
                .rect(tree.root())
                .map_or((960.0, 720.0), |r| (r.size.width, r.size.height));
            let pos = kanesumi_core::Point::new(w * 0.22, h * 0.82);
            if self.drive_t > 0.3 {
                if !self.drive_entered {
                    tree.scroll(pos, 0.0, 0.0, kanesumi_harness::element::Modifiers::NONE);
                    self.drive_entered = true;
                }
                if self.drive_t <= secs {
                    tree.scroll(pos, 0.0, 48.0, kanesumi_harness::element::Modifiers::NONE);
                }
            }
            if self.drive_t > secs + 1.5 {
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
        // Compositor：侧栏只画颗粒，模糊 / 着色交给合成器；Baked：客户端壁纸亚克力。
        let material = if available {
            PaneMaterial::Compositor
        } else {
            PaneMaterial::Baked
        };
        if let Some(pane) = self.pane {
            tree.edit::<AcrylicPane, _>(pane, |p, ctx| {
                p.material = material;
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
        if self.backdrop_available != Some(true) {
            // 能力撤销 / 未探测：撤掉旧材质一次。
            if self.last_backdrop.take().is_some() {
                return vec![LayerCommand::SetBackdrop {
                    target: BackdropTarget::Main,
                    material: None,
                }];
            }
            return Vec::new();
        }
        let c = self.theme.colors.background;
        let rgb = ((c.r * 255.0).round() as u32) << 16
            | ((c.g * 255.0).round() as u32) << 8
            | (c.b * 255.0).round() as u32;
        // HostBackdrop：侧栏看的是窗口背后此刻已合成的内容（ac-1）。
        let material = BackdropMaterial::new(self.blur, rgb, self.tint_opacity, None)
            .with_source(kanesumi_harness::layers::BackdropSource::Behind);
        if self.last_backdrop == Some(material) {
            return Vec::new();
        }
        self.last_backdrop = Some(material);
        vec![LayerCommand::SetBackdrop {
            target: BackdropTarget::Main,
            material: Some(material),
        }]
    }
}
