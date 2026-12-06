// csd.rs —— 自绘外框的 Wayland 接线（tp-a2d：主表面 = 整窗）。
//
// 结构（参 docs/third_party/tasks/tp-a2d-csd-whole-window.md §设计）：
// - 主表面就是整窗，缓冲尺寸 = configure 尺寸（含标题栏与边线），
//   `set_window_geometry(0, 0, W, H)`；外框与内容画在同一块缓冲里。
// - 内容区 = 整窗按外框内缩（`ClientChrome::insets`）；元素树按内容尺寸排版，
//   `render_and_commit` 在绘制前把场景平移到内容原点、再叠外框。
// - 不再有子表面，也没有 viewporter 分数倍率分支：a2 / a2b 的四块外框子表面随
//   本任务删除，主表面既有的整数 / 分数缩放路径直接覆盖外框。
//
// 输入：主表面指针事件先过 `ClientChrome::hit`（主表面空间）；内容区由调用方用
// `ChromeInsets` 换算成内容坐标后交给元素树。

use kanesumi_controls::SsdChromeMetrics;
use kanesumi_core::appearance::{AppearancePack, IconSource};
use kanesumi_core::{Point, Size};
use smithay_client_toolkit::seat::pointer::PointerEventKind;
use smithay_client_toolkit::shell::xdg::window::Window;
use smithay_client_toolkit::shell::xdg::XdgSurface as _;
use smithay_client_toolkit::shell::WaylandSurface;
use wayland_client::protocol::wl_seat::WlSeat;

use super::{chrome, Shell};
use crate::app::{CursorKind, TitleBarInsets};
use crate::client_chrome::{
    resolve_hit, ChromeHit, ChromePointer, ChromeRequest, ClientChrome, ResizeEdge,
};

/// 自绘外框几何：包的窗口几何为零（Adwaita / Breeze 的 `Server` 包，正常交给宿主）
/// 但合成器要求客户端装饰时，退回 Kanesumi 缺省外框（Win10 28 / 44×28 / 1）。
///
/// 否则标题栏与按钮尺寸全为 0，`wants_client_chrome` 说「画」也画不出可拖动的标题栏，
/// GNOME 上照样挪不动、关不掉（de-ap2f F2 的实拍前提）。
fn client_chrome_metrics(appearance: &AppearancePack) -> SsdChromeMetrics {
    if appearance.window.titlebar_h > 0.0 {
        SsdChromeMetrics::from_window(&appearance.window)
    } else {
        SsdChromeMetrics::default()
    }
}

/// 内容延伸决策的**唯一入口**（tb-1）。
///
/// CSD 外框 + 应用声明意图才延伸；服务端装饰不延伸 —— 有意的降级（WinUI 在不支持的
/// 平台上也如此），让 Ether SSD 延伸属于合成器协议，另卡（tb-2）。tb-2 落地时在同一处
/// 加协议分支，`TitleBarInsets` 与命中逻辑（`ClientChrome::title_bar_insets` /
/// `resolve_hit`）原样复用，拖动空白处仍统一走 `xdg_toplevel.move`。
fn wants_extended_content(app_requests: bool, client_chrome: bool) -> bool {
    app_requests && client_chrome
}

pub(super) struct ChromeState {
    pub(super) chrome: ClientChrome,
    /// 外框外观需要跟着下一帧主表面一起重画。
    dirty: bool,
}

impl ChromeState {
    pub(super) fn new(chrome: ClientChrome) -> Self {
        Self { chrome, dirty: true }
    }

    /// 主题 / 标题 / 系统状态变化后请求重画。
    pub(super) fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// 取走「外框需要重画」标记（渲染一帧后清）。外框在主表面上，不再独立提交。
    pub(super) fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    pub(super) fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// 主表面空间的指针位置 → 语义光标（边线缩放 / 其余默认）。
    pub(super) fn cursor_kind(&self, p: Point) -> CursorKind {
        match self.chrome.hit(p) {
            Some(ChromeHit::Edge(edge)) => match edge {
                ResizeEdge::Top | ResizeEdge::Bottom => CursorKind::ResizeVertical,
                ResizeEdge::Left | ResizeEdge::Right => CursorKind::ResizeHorizontal,
                ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorKind::ResizeNwSe,
                ResizeEdge::TopRight | ResizeEdge::BottomLeft => CursorKind::ResizeNeSw,
            },
            _ => CursorKind::Default,
        }
    }
}

impl Shell {
    /// 外框外观是否需要在下一帧重画（标题 / 悬停 / 主题 / 配置变化）。
    pub(super) fn chrome_dirty(&self) -> bool {
        self.chrome.as_ref().is_some_and(|c| c.is_dirty())
    }

    /// configure 后同步外框：整窗尺寸、内容尺寸、窗口几何。
    /// `window` 是合成器要求的主表面尺寸（定性见 `chrome::content_size_from_window`）。
    pub(super) fn sync_chrome(
        &mut self,
        window: Size,
        maximized: bool,
        fullscreen: bool,
        activated: bool,
        compositor_client: bool,
    ) {
        let appearance = self.app.appearance();
        // 图标来源是进程级全局，与 CSD / SSD 无关：Server 包也要换。
        self.sync_icon_source(appearance.icon_source);
        let want = chrome::wants_client_chrome(
            self.csd_policy,
            compositor_client,
            appearance.window.decoration,
        );
        if !want {
            // 服务端装饰：有 ether_titlebar_v1 且应用声明延伸 → 发 set_extended(1)，三按钮
            // 由合成器画，insets 到达后回报 extended=true（tb-2）。没有全局时照旧
            // not_extended：内容从系统标题栏下方开始，不改用客户端装饰（裁定 §3-3）。
            let height = appearance.window.titlebar_h;
            let insets = self
                .server_titlebar
                .as_ref()
                .and_then(|t| t.insets)
                .unwrap_or_else(|| TitleBarInsets::not_extended(height));
            if self.server_titlebar.as_ref().is_some_and(|t| !t.requested) {
                if let Some(tb) = self.server_titlebar.as_mut() {
                    tb.object.set_extended(1);
                    tb.requested = true;
                }
                if let Some(win) = self.window.as_ref() {
                    win.commit();
                }
            }
            self.report_title_bar_insets(insets);
            self.drop_chrome();
            return;
        }
        // CSD 路径（KANESUMI_CSD=client 或合成器要求客户端装饰）：tb-1 自绘延伸优先，
        // 撤销可能已发出的服务端延伸，避免两种装饰叠加。
        if let Some(tb) = self.server_titlebar.as_mut() {
            if tb.requested {
                tb.object.set_extended(0);
                tb.requested = false;
            }
            tb.insets = None;
        }
        let title = self.app.config().title.to_string();
        let extended = wants_extended_content(
            self.app.config().extends_content_into_titlebar,
            true,
        );
        let scale = self.scale;
        let metrics = client_chrome_metrics(&appearance);
        let (content, origin, title_insets) = {
            let state = self.chrome.get_or_insert_with(|| {
                ChromeState::new(ClientChrome::with_metrics(
                    metrics,
                    title.clone(),
                    0.0,
                    0.0,
                    scale,
                ))
            });
            // 运行中换包（dg-4 设置页切 Win10 / Win11）：几何不同就按新内缩重排。
            if state.chrome.set_metrics(metrics) {
                state.dirty = true;
            }
            state.chrome.title = title;
            state.chrome.scale = if scale > 0.0 { scale } else { 1.0 };
            state.chrome.maximized = maximized;
            state.chrome.fullscreen = fullscreen;
            state.chrome.activated = activated;
            state.chrome.extended = extended;
            state.chrome.window_w = window.width;
            state.chrome.window_h = window.height;
            state.dirty = true;
            let insets = state.chrome.insets();
            let title_insets = state.chrome.title_bar_insets();
            (
                chrome::content_size_from_window(window, insets),
                insets.content_origin(),
                title_insets,
            )
        };
        // 窗口几何 = 整窗（原点 0,0）。tp-a2c §3.3：几何比主表面小或大都会让 wlroots
        // 反复 configure；与主表面同值才是不动点。
        if let Some(win) = self.window.as_ref() {
            let geometry = chrome::window_geometry(window);
            win.set_window_geometry(
                0,
                0,
                geometry.size.width.round().max(1.0) as u32,
                geometry.size.height.round().max(1.0) as u32,
            );
        }
        // 无障碍快照等「App 自己申报坐标」的地方据此补偏移（参 app.rs `set_content_origin`）。
        self.app.set_content_origin(origin);
        // 标题栏拖动区来自元素树：configure 时先取一次，指针事件前还会再刷新（切页 / 换档）。
        self.refresh_title_bar_rect();
        self.report_title_bar_insets(title_insets);
        // 主表面按整窗尺寸出缓冲，元素树按内容尺寸排版。
        self.apply_size(content.width, content.height);
        // 合成图层挂在主表面上：内缩变化后子表面位置要跟着重算。
        self.replace_main_layers();
    }

    /// 图标来源变化才推全局一次（它是进程级状态，重复设置会无谓清空位图缓存）。
    fn sync_icon_source(&mut self, source: IconSource) {
        if self.icon_source == source {
            return;
        }
        self.icon_source = source;
        kanesumi_controls::set_icon_source(source);
    }

    /// 回报系统标题栏覆盖区（tb-1）：值变了才调应用，避免每次 configure 都让应用重排。
    ///
    /// 应用不是元素树宿主（旧 `App`）时没有桥，静默跳过 —— 旧应用行为不变。
    pub(super) fn report_title_bar_insets(&mut self, insets: TitleBarInsets) {
        if self.last_title_bar_insets == Some(insets) {
            return;
        }
        self.last_title_bar_insets = Some(insets);
        if let Some(bridge) = self.app.tree_chrome_bridge() {
            bridge.set_title_bar_insets(insets);
        }
    }

    /// 从元素树取应用声明的标题栏矩形（内容坐标 → 主表面空间）。
    ///
    /// 每帧布局后矩形可能变（切页 / 宽度档切换），所以指针事件前也调一次，不等 configure。
    /// 未声明 / 非元素树应用 → `None`，延伸时外壳退回「顶部条整幅可拖」。
    fn refresh_title_bar_rect(&mut self) {
        let Some(state) = self.chrome.as_mut() else { return };
        if !state.chrome.extended {
            // 未延伸时拖动区固定是整条标题栏；清掉旧值，避免换包 / 开关后留幽灵矩形。
            state.chrome.title_bar = None;
            return;
        }
        let Some(bridge) = self.app.tree_chrome_bridge() else { return };
        let rect = bridge
            .title_bar_rect()
            .map(|r| state.chrome.insets().to_window_rect(r));
        state.chrome.title_bar = rect;
    }

    /// 运行中换包（dg-4 设置页）：configure 不会因此重发，帧前补一次同步。
    ///
    /// 外观包整体比较：只有真变了才按最近一次 configure 的输入重排外框；没有
    /// configure 记录时（表面尚未配置）只推图标来源，等 configure 再建外框。
    pub(super) fn sync_appearance(&mut self) {
        let appearance = self.app.appearance();
        if appearance == self.appearance {
            return;
        }
        self.appearance = appearance;
        self.dirty = true;
        if let Some((window, maximized, fullscreen, activated, compositor_client)) =
            self.last_chrome_configure
        {
            self.sync_chrome(window, maximized, fullscreen, activated, compositor_client);
        } else {
            self.sync_icon_source(appearance.icon_source);
        }
    }

    fn drop_chrome(&mut self) {
        if self.chrome.take().is_some() {
            self.app.set_content_origin(Point::new(0.0, 0.0));
            // 内缩归零（服务端装饰 / 关闭 CSD）：主表面图层回到内容坐标 = 主表面坐标。
            self.replace_main_layers();
        }
    }

    /// 主表面指针事件：外框优先。返回 true = 外框已消费（调用方不要再交给应用）。
    ///
    /// `pos` 是主表面空间；外框命中（标题栏 / 按钮 / 框内缩放带）消费事件，
    /// 内容区返回 false，由调用方换算成内容坐标后投给元素树。
    #[allow(clippy::too_many_arguments)] // 指针上下文（坐标 / 事件 / serial / 窗口 / seat）一次传清
    pub(super) fn chrome_pointer(
        &mut self,
        pos: Point,
        kind: &PointerEventKind,
        serial: Option<u32>,
        window: Option<&Window>,
        seat: Option<&WlSeat>,
    ) -> bool {
        // 拖动区来自元素树上一帧的布局：切页 / 换宽度档后矩形会变，事件前刷新。
        self.refresh_title_bar_rect();
        let Some(state) = self.chrome.as_mut() else {
            return false;
        };
        // 延伸时，`title_bar()` 矩形里的交互元素归应用：几何命中是 Caption，但树说这点有
        // 按钮 / 输入框，外壳就不消费（命中顺序见 `client_chrome::resolve_hit`）。只在
        // 「几何上真是拖动区」时问树，内容区的指针移动不必为标题栏付一次命中测试。
        let content_pos = state.chrome.window_to_content(pos);
        let over_caption = state.chrome.extended
            && matches!(state.chrome.hit(pos), Some(ChromeHit::Caption));
        let app_interactive = over_caption
            && self
                .app
                .tree_chrome_bridge()
                .is_some_and(|bridge| bridge.interactive_at(content_pos));
        let mut request: Option<ChromeRequest> = None;
        let mut repaint = false;
        let mut consumed = false;
        match kind {
            PointerEventKind::Enter { .. } | PointerEventKind::Motion { .. } => {
                repaint = state.chrome.pointer_motion(pos, app_interactive);
                consumed = state.chrome.hover().is_some();
            }
            PointerEventKind::Leave { .. } => {
                // 不消费：离开主表面时应用也要收到 PointerLeft。
                repaint = state.chrome.pointer_leave();
            }
            PointerEventKind::Press { time, button, .. } => {
                consumed = resolve_hit(state.chrome.hit(pos), app_interactive).is_some();
                if consumed {
                    let b = match *button {
                        0x110 => ChromePointer::Left,  // BTN_LEFT
                        0x111 => ChromePointer::Right, // BTN_RIGHT
                        _ => ChromePointer::Middle,
                    };
                    let (req, redraw) =
                        state.chrome.pointer_down(pos, b, *time, app_interactive);
                    request = req;
                    repaint = redraw;
                }
            }
            PointerEventKind::Release { button: 0x110, .. } => {
                // 只有「按下在外框」才消费松开：内容区按下的拖选，即使指针中途移进标题栏，
                // 松开也必须交还应用，否则应用的拖选 / 拖动状态永远收不到结束（tp-a2d 整窗化
                // 后标题栏与内容同属一块主表面，这条边界必须由按下归属决定）。
                consumed = state.chrome.pressed().is_some();
                if consumed {
                    let (req, redraw) = state.chrome.pointer_up(pos, ChromePointer::Left);
                    request = req;
                    repaint = redraw;
                }
            }
            PointerEventKind::Axis { .. } => {
                // 标题栏上滚轮不滚内容（与旧外框子表面消费轴事件一致）；延伸时交互元素
                // 上的滚轮照常归应用。
                consumed = resolve_hit(state.chrome.hit(pos), app_interactive).is_some();
            }
            _ => {}
        }
        if repaint {
            state.dirty = true;
        }
        let maximized = state.chrome.maximized;
        if let Some(req) = request {
            match req {
                ChromeRequest::Move => {
                    if let (Some(w), Some(s), Some(sr)) = (window, seat, serial) {
                        w.move_(s, sr);
                    }
                }
                ChromeRequest::Resize(edge) => {
                    if let (Some(w), Some(s), Some(sr)) = (window, seat, serial) {
                        w.resize(s, sr, super::map_resize_edge(edge));
                    }
                }
                ChromeRequest::ToggleMaximize => {
                    if let Some(w) = window {
                        if maximized {
                            w.unset_maximized();
                        } else {
                            w.set_maximized();
                        }
                    }
                }
                ChromeRequest::Minimize => {
                    if let Some(w) = window {
                        w.set_minimized();
                    }
                }
                ChromeRequest::Close => {
                    self.running = false;
                }
                ChromeRequest::WindowMenu(p) => {
                    // 坐标已是主表面空间，直接交给 show_window_menu。
                    if let (Some(w), Some(s), Some(sr)) = (window, seat, serial) {
                        w.show_window_menu(s, sr, (p.x.round() as i32, p.y.round() as i32));
                    }
                }
            }
            if let Some(state) = self.chrome.as_mut() {
                state.dirty = true;
            }
        }
        consumed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_map_to_resize_cursors_in_window_space() {
        let chrome = ClientChrome::new("测试", 802.0, 629.0, 1.0);
        let state = ChromeState::new(chrome);
        // 顶沿内侧 8 pt 抓取带。
        assert_eq!(state.cursor_kind(Point::new(400.0, 2.0)), CursorKind::ResizeVertical);
        assert_eq!(state.cursor_kind(Point::new(800.0, 300.0)), CursorKind::ResizeHorizontal);
        assert_eq!(state.cursor_kind(Point::new(800.0, 627.0)), CursorKind::ResizeNwSe);
        assert_eq!(
            state.cursor_kind(Point::new(400.0, 14.0)),
            CursorKind::Default,
            "标题栏中部是拖动区，不是缩放"
        );
    }

    #[test]
    fn maximized_has_no_resize_band() {
        let mut chrome = ClientChrome::new("测试", 800.0, 600.0, 1.0);
        chrome.maximized = true;
        let state = ChromeState::new(chrome);
        assert_eq!(state.cursor_kind(Point::new(400.0, 2.0)), CursorKind::Default);
        assert_eq!(state.cursor_kind(Point::new(799.0, 300.0)), CursorKind::Default);
        assert!(matches!(
            state.chrome.hit(Point::new(400.0, 14.0)),
            Some(ChromeHit::Caption)
        ));
    }

    /// tb-1：服务端装饰不延伸 —— 即使应用声明意图，`extended` 仍为 false，内容照常
    /// 从标题栏下方开始（有意的降级；Ether SSD 的延伸属于合成器协议 tb-2）。
    #[test]
    fn ssd_reports_not_extended() {
        assert!(!wants_extended_content(true, false), "SSD 下不延伸");
        assert!(wants_extended_content(true, true), "CSD + 应用请求才延伸");
        assert!(!wants_extended_content(false, true), "未请求不延伸");
        let chrome = ClientChrome::new("测试", 800.0, 600.0, 1.0);
        assert_eq!(chrome.layout().content.origin.y, 28.0, "内容照常下移");
        let insets = chrome.title_bar_insets();
        assert_eq!(
            (insets.left, insets.right, insets.height, insets.extended),
            (0.0, 0.0, 28.0, false)
        );
    }

    /// F2：委托装饰包（Adwaita / Breeze）被迫自绘时，外框几何退回缺省，不能是 0 高。
    #[test]
    fn delegated_pack_forced_to_csd_uses_default_geometry() {
        for pack in [AppearancePack::adwaita(), AppearancePack::breeze()] {
            let metrics = client_chrome_metrics(&pack);
            assert_eq!(
                (metrics.titlebar_h, metrics.btn_w, metrics.btn_h, metrics.border),
                (28.0, 44.0, 28.0, 1.0),
                "{} 包被迫自绘时必须有可拖动 / 可关闭的标题栏",
                pack.id.as_str()
            );
        }
        // 非委托包仍按包几何走（Win11 32 / 0 边线）。
        let win11 = client_chrome_metrics(&AppearancePack::win11());
        assert_eq!((win11.titlebar_h, win11.border), (32.0, 0.0));
    }
}
