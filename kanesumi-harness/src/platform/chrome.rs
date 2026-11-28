// chrome.rs —— tp-a2 自绘外框接线：ClientChrome 模型 ↔ Wayland 子表面 + xdg_toplevel 请求。
// 参 docs/third_party/tasks/tp-a2-csd-wire.md（设计为调度者所定，实现不擅改）。
//
// 职责边界：`client_chrome.rs` 是平台无关模型（几何 / 命中 / 状态机 / 绘制），本文件只做接线：
//   - 四块子表面：顶（标题栏 + 上热区）、左、右、下，按 `ChromeLayout::extent` 不重叠切出，
//     `set_place_below` 置于主表面之下、`set_sync`（随父表面提交原子生效）；
//   - 整框 Scene → 每块 translate + push_clip → CpuRenderer 光栅 → `commit_shm_buffers`
//     （外框面积小、改动稀疏，不值得占 GPU 交换链 —— 任务书 §2）；
//   - `ChromeRequest` → xdg_toplevel.move / resize / set_maximized / set_minimized /
//     show_window_menu；Close 走 `request_close` 同一路径（running = false）；
//   - xdg-decoration 模式双向切换：首个 configure 的 decoration_mode 为 Client → 启用外框，
//     之后合成器切换 configure 要能双向切（任务书 §1）；Server / None → 与现状逐字一致。
//
// 依赖：`SubcompositorState`（layers.rs 同款）；合成器无 subcompositor 时不启用外框并
// 写一次诊断（架构 §5 失败语义）。光标形状归 tp-b3，本文件不碰。

use kanesumi_canvas::Scene;
use kanesumi_core::{Point, Rect};
use smithay_client_toolkit::seat::pointer::{PointerEvent, PointerEventKind};
use smithay_client_toolkit::shell::xdg::XdgSurface as _;
use smithay_client_toolkit::shell::xdg::window::WindowConfigure;
use wayland_client::protocol::{wl_surface, wl_subsurface};
use wayland_client::QueueHandle;

use crate::client_chrome::{ChromePointer, ChromeRequest, ClientChrome, ResizeEdge};
use crate::platform::{ShmBuffers, Shell};
use crate::cpu_raster::CpuRenderer;

/// 外框子表面的四块切法。坐标一律框架空间（原点 = 主表面左上角）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChromeBlockKind {
    Top,
    Left,
    Right,
    Bottom,
}

/// 一块外框子表面：子表面代理 + 独立 SHM 双缓冲 + 独立 CPU 光栅器。
struct ChromeBlock {
    kind: ChromeBlockKind,
    subsurface: wl_subsurface::WlSubsurface,
    surface: wl_surface::WlSurface,
    shm: ShmBuffers,
    /// 本块逻辑尺寸（rect.size）；resize 时跟随。
    cpu: Option<CpuRenderer>,
    /// 本块在框架空间的原点（事件换算与摆放共用）。
    origin: Point,
    /// 本块物理缓冲尺寸（变了 → 整幅重传）。
    raster: (u32, u32),
}

/// 外框接线宿主：模型 + 子表面 + 模式状态。`Shell.chrome` 持 Option，服务端装饰路径为 None。
pub(crate) struct ChromeHost {
    chrome: ClientChrome,
    blocks: Vec<ChromeBlock>,
    /// 当前 decoration 模式（true = 客户端装饰已启用）。
    active: bool,
    /// 上次同步给子表面的几何（变了 → 重摆块 + 整幅重传）。
    last_extent: Option<Rect>,
    /// 上次通报的 buffer 倍率（变了 → 重发 set_buffer_scale + 整幅）。
    last_scale: f32,
    /// 悬停 / 状态变化需要重画外框。
    dirty: bool,
}

impl ChromeHost {
    pub(crate) fn new(title: impl Into<String>, scale: f32) -> Self {
        Self {
            chrome: ClientChrome::new(title, 0.0, 0.0, scale),
            blocks: Vec::new(),
            active: false,
            last_extent: None,
            last_scale: 0.0,
            dirty: true,
        }
    }

    pub(crate) fn enabled(&self) -> bool {
        self.active
    }

    /// 事件是否落在外框子表面上（pointer_frame 分流用）。
    pub(crate) fn owns_surface(&self, surface: &wl_surface::WlSurface) -> bool {
        self.blocks.iter().any(|b| &b.surface == surface)
    }

    /// 外框模型的只读访问（chrome_request 判最大化用）。
    pub(crate) fn chrome(&self) -> &ClientChrome {
        &self.chrome
    }
}

/// 把 extent 切成四块（不重叠、并集 = extent 减内容区）。上下条带占满整宽（角热区归它们），
/// 左右条带含各自边线与热区。最大化 / 全屏（margin=0、border=0）时左右下退化为零面积。
fn block_rects(l: &crate::client_chrome::ChromeLayout) -> [(ChromeBlockKind, Rect); 4] {
    let ext = l.extent;
    let geo = l.geometry;
    let strip = l.border + l.margin;
    // 内容高 = 几何高 − 标题栏 − 底边线（geometry.origin.y = −标题栏高，上无边线）。
    let content_h = geo.size.height - l.titlebar.size.height - l.border;
    let top_h = l.titlebar.size.height + l.margin;
    let bottom_y = geo.origin.y + l.titlebar.size.height + content_h;
    let right_x = geo.origin.x + geo.size.width - l.border;
    [
        (ChromeBlockKind::Top, Rect::new(ext.origin.x, ext.origin.y, ext.size.width, top_h)),
        (ChromeBlockKind::Left, Rect::new(ext.origin.x, 0.0, strip, content_h)),
        (ChromeBlockKind::Right, Rect::new(right_x, 0.0, strip, content_h)),
        (ChromeBlockKind::Bottom, Rect::new(ext.origin.x, bottom_y, ext.size.width, l.border + l.margin)),
    ]
}

// ── Shell 接线（platform.rs 只留调用点，全部实现在本模块）────────────────────
impl Shell {
    /// 启用客户端外框：建四块子表面。首个 configure 判定为客户端装饰时调用；
    /// 之后再切回服务端装饰走 [`Shell::chrome_disable`]。
    pub(crate) fn chrome_enable(&mut self, qh: &QueueHandle<Self>) {
        let Some(host) = self.chrome.as_mut() else { return };
        if host.active {
            return;
        }
        let Some(sub) = self.comp.subcompositor.as_ref() else {
            // 架构 §5：能力缺失只写一次诊断，不刷屏。
            log::warn!("合成器无 wl_subcompositor，客户端外框不启用");
            super::write_diag("ether-chrome.log", "no wl_subcompositor; CSD disabled\n");
            return;
        };
        let scale = chrome_raster_scale(self.scale);
        for kind in [ChromeBlockKind::Top, ChromeBlockKind::Left, ChromeBlockKind::Right, ChromeBlockKind::Bottom] {
            let (subsurface, surface) = sub.create_subsurface(self.surface.clone(), qh);
            // set_sync：外框随主表面提交原子生效（任务书 §2）；below：外框在内容外圈，
            // 任务书指定置于主表面之下。
            subsurface.set_sync();
            subsurface.place_below(&self.surface);
            surface.set_buffer_scale(scale.round().max(1.0) as i32);
            host.blocks.push(ChromeBlock {
                kind,
                subsurface,
                surface,
                shm: ShmBuffers::default(),
                cpu: None,
                origin: Point::new(0.0, 0.0),
                raster: (0, 0),
            });
        }
        host.active = true;
        host.dirty = true;
        // 最小尺寸加回外框（任务书 §4）：内容下限 + 标题栏 + 左右底边线。
        self.chrome_apply_min_size();
    }

    /// 关闭客户端外框（合成器 configure 切回服务端装饰 / None）：拆子表面，
    /// 恢复现状几何与最小尺寸——服务端装饰路径行为与 tp-a2 之前逐字一致。
    pub(crate) fn chrome_disable(&mut self) {
        let Some(host) = self.chrome.as_mut() else { return };
        if !host.active {
            return;
        }
        for mut b in host.blocks.drain(..) {
            if let Some(p) = b.shm.pool.take() {
                p.destroy();
            }
            for slot in b.shm.buffers.iter_mut() {
                if let Some(b) = slot.take() {
                    b.destroy();
                }
            }
            b.subsurface.destroy();
            b.surface.destroy();
        }
        host.active = false;
        host.last_extent = None;
        host.dirty = true;
        self.chrome_apply_min_size();
    }

    /// 最小尺寸随外框开/关重发（内容下限来自 AppConfig 存的字段）。
    fn chrome_apply_min_size(&mut self) {
        let Some(host) = self.chrome.as_ref() else { return };
        let (mut mw, mut mh) = self.min_content_size;
        if host.active {
            let l = host.chrome.layout();
            mw += (-l.geometry.origin.x).round() as u32 * 2;
            mh += (-l.geometry.origin.y).round() as u32 + l.border.round() as u32;
        }
        if let Some(win) = self.window.as_ref() {
            win.set_min_size(Some((mw.max(1), mh.max(1))));
        }
    }

    /// 整框 Scene（框架空间）：标题栏 + 按钮 + 标题 + 边线。
    fn chrome_scene(&self) -> Scene {
        let mut scene = Scene::default();
        if let Some(host) = self.chrome.as_ref() {
            host.chrome.paint(&self.system_theme, &mut scene);
        }
        scene
    }

    /// 每帧同步外框：摆块、按块 translate + push_clip 光栅、SHM 提交。
    /// 布局没变且不脏时是零工作（只比 extent 与倍率）。
    pub(crate) fn chrome_sync(&mut self, qh: &QueueHandle<Self>) {
        if self.chrome.as_ref().is_none_or(|h| !h.active) {
            return;
        }
        // 布局 / 倍率快照独立借用段：host 活跃期间不能再整借 self 调方法。
        let (rebuild, scale) = {
            let host = self.chrome.as_mut().expect("chrome 判空后必存在");
            // 倍率跟随主表面（任务书 §7）。
            host.chrome.scale = self.scale;
            let scale = chrome_raster_scale(self.scale);
            let layout = host.chrome.layout();
            let ext = layout.extent;
            let mut rebuild = host.last_extent != Some(ext);
            if rebuild {
                host.last_extent = Some(ext);
            }
            if host.last_scale != scale {
                host.last_scale = scale;
                rebuild = true;
                let bs = scale.round().max(1.0) as i32;
                for b in &mut host.blocks {
                    b.surface.set_buffer_scale(bs);
                }
            }
            (rebuild, scale)
        };
        // 整框 Scene（框架空间）——此刻 chrome 无借用。
        let scene = self.chrome_scene();
        let Some(host) = self.chrome.as_mut() else { return };
        let layout = host.chrome.layout();
        let rects = block_rects(&layout);
        let full = rebuild || host.dirty;
        for (i, block) in host.blocks.iter_mut().enumerate() {
            let (kind, rect) = rects[i];
            debug_assert_eq!(kind, block.kind);
            block.origin = rect.origin;
            let (pw, ph) = (
                (rect.size.width * scale).round().max(0.0) as u32,
                (rect.size.height * scale).round().max(0.0) as u32,
            );
            // 零面积块（最大化 / 全屏的左右下边）：清空旧缓冲，避免残留边框。
            if pw == 0 || ph == 0 {
                if block.raster != (0, 0) {
                    block.raster = (0, 0);
                    block.cpu = None;
                    if let Some(p) = block.shm.pool.take() {
                        p.destroy();
                    }
                    for slot in block.shm.buffers.iter_mut() {
                        if let Some(b) = slot.take() {
                            b.destroy();
                        }
                    }
                    block.shm.in_flight = [false; 2];
                    block.shm.next = 0;
                    block.shm.width = 0;
                    block.shm.height = 0;
                    block.surface.attach(None, 0, 0);
                    block.surface.commit();
                }
                continue;
            }
            block.subsurface.set_position(rect.origin.x.round() as i32, rect.origin.y.round() as i32);
            if block.raster != (pw, ph) {
                block.raster = (pw, ph);
                let cpu = block.cpu.get_or_insert_with(|| CpuRenderer::new(0.0, 0.0, 1.0));
                cpu.resize(rect.size.width, rect.size.height, scale);
                block.shm.needs_full = [true, true];
                block.shm.untouched = [true, true];
            }
            // 每块独立裁剪光栅：整框 Scene 平移到块本地再裁到块尺寸（任务书 §2）。
            if full || block.cpu.is_none() {
                let Some(cpu) = block.cpu.as_mut() else { continue };
                let mut s = scene.clone();
                s.translate(Point::new(-rect.origin.x, -rect.origin.y));
                s.push_clip(Rect::new(0.0, 0.0, rect.size.width, rect.size.height));
                s.pop_clip();
                let rgba = cpu.render(&self.engine, &s, None);
                let Some(shm) = self.shm.as_ref() else { continue };
                super::commit_shm_buffers(
                    shm,
                    qh,
                    &block.surface,
                    &mut block.shm,
                    pw,
                    ph,
                    rgba,
                    scale,
                    (None, true),
                );
            }
        }
        host.dirty = false;
    }

    /// pointer_frame 分流：事件落在外框子表面上时换算框架坐标并推进状态机。
    /// 返回 true = 事件已被外框消费（主表面 / 浮层不再处理）。
    /// 坐标换算：块表面原点 = 该块在框架空间的原点，事件坐标加回原点。
    pub(crate) fn chrome_dispatch_pointer(&mut self, event: &PointerEvent) -> bool {
        let Some(host) = self.chrome.as_mut() else { return false };
        if !host.active || !host.owns_surface(&event.surface) {
            return false;
        }
        let Some(origin) = host
            .blocks
            .iter()
            .find(|b| b.surface == event.surface)
            .map(|b| b.origin)
        else {
            return false;
        };
        let p = Point::new(event.position.0 as f32 + origin.x, event.position.1 as f32 + origin.y);
        let button = match &event.kind {
            PointerEventKind::Press { button, .. } | PointerEventKind::Release { button, .. } => {
                chrome_pointer(super::map_button(*button))
            }
            _ => ChromePointer::Left,
        };
        // 请求先收集后发：chrome_request 是整借 self 的方法，host 活跃期间不能调用。
        let mut request: Option<ChromeRequest> = None;
        match &event.kind {
            PointerEventKind::Enter { .. } | PointerEventKind::Motion { .. } => {
                if host.chrome.pointer_motion(p) {
                    host.dirty = true;
                    self.dirty = true;
                }
            }
            PointerEventKind::Leave { .. } => {
                if host.chrome.pointer_leave() {
                    host.dirty = true;
                    self.dirty = true;
                }
            }
            PointerEventKind::Press { time, .. } => {
                // 按下 serial 已在 pointer_frame 开头记入 last_input_serial（xdg 请求要用）。
                let (req, redraw) = host.chrome.pointer_down(p, button, *time);
                if redraw {
                    host.dirty = true;
                    self.dirty = true;
                }
                request = req;
            }
            PointerEventKind::Release { .. } => {
                let (req, redraw) = host.chrome.pointer_up(p, button);
                if redraw {
                    host.dirty = true;
                    self.dirty = true;
                }
                request = req;
            }
            // 滚轮在外框上无语义：吞掉即可。
            PointerEventKind::Axis { .. } => {}
        }
        if let Some(req) = request {
            self.chrome_request(req);
        }
        true
    }

    /// ChromeRequest → xdg_toplevel 请求。Move / Resize 必须带**按下** serial
    /// （xdg-shell 契约），用 pointer_frame 已记录的 `last_input_serial`。
    fn chrome_request(&mut self, req: ChromeRequest) {
        let Some(win) = self.window.as_ref() else { return };
        let Some(seat) = self.seat.as_ref() else { return };
        let serial = self.last_input_serial.unwrap_or(0);
        match req {
            ChromeRequest::Move => {
                win.move_(seat, serial);
            }
            ChromeRequest::Resize(e) => {
                win.resize(seat, serial, map_resize_edge(e));
            }
            ChromeRequest::ToggleMaximize => {
                let maximized = self.chrome.as_ref().is_some_and(|h| h.chrome().maximized);
                if maximized {
                    win.unset_maximized();
                } else {
                    win.set_maximized();
                }
            }
            ChromeRequest::Minimize => {
                win.set_minimized();
            }
            // 与 request_close 同一路径：置 running = false，主循环自然退出。
            ChromeRequest::Close => self.running = false,
            // show_window_menu 坐标 = 主表面局部（框架空间原点即主表面左上角）；sctk 0.19 收元组。
            ChromeRequest::WindowMenu(p) => {
                win.show_window_menu(seat, serial, (p.x.round() as i32, p.y.round() as i32));
            }
        }
    }

    /// xdg configure 接线（任务书 §1 / §3 / §4 / §6）：
    ///   - decoration_mode 为 Client → 启用外框；Server / None → 关闭（现状路径）；
    ///   - 状态写回：MAXIMIZED / FULLSCREEN / ACTIVATED（TILED_* 视同最大化去边线，
    ///     未单独实现磁贴边缘语义，报告记缺口）；
    ///   - 尺寸换算：configure 给窗口几何尺寸，内容尺寸 = 几何 − 标题栏 − 边线；
    ///   - 几何必须显式设（platform.rs 1401 注释同款理由）。
    ///
    /// 返回主表面应使用的内容尺寸（服务端装饰路径 = configure 尺寸，现状不变）。
    pub(crate) fn chrome_on_configure(&mut self, configure: &WindowConfigure, qh: &QueueHandle<Self>) -> (f32, f32) {
        let w = configure.new_size.0.map(|v| v.get() as f32);
        let h = configure.new_size.1.map(|v| v.get() as f32);
        let Some(host) = self.chrome.as_mut() else {
            return (w.unwrap_or(self.width), h.unwrap_or(self.height));
        };
        // DecorationMode 定义在 sctk window 模块；WindowState 来自 wayland-csd-frame 重导出。
        use smithay_client_toolkit::reexports::csd_frame::WindowState;
        use smithay_client_toolkit::shell::xdg::window::DecorationMode;
        let client_mode = matches!(configure.decoration_mode, DecorationMode::Client);
        if client_mode && !host.active {
            self.chrome_enable(qh);
        } else if !client_mode && host.active {
            self.chrome_disable();
        }
        let Some(host) = self.chrome.as_mut() else {
            return (w.unwrap_or(self.width), h.unwrap_or(self.height));
        };
        // 状态写回（任务书 §6）：sctk 0.19 WindowState 位标志；TILED_* 视同最大化去边线
        // （sctk 预置组合常量 TILED），磁贴边缘语义未单独实现——报告记缺口。
        let st = &configure.state;
        let maximized = st.contains(WindowState::MAXIMIZED) || st.contains(WindowState::TILED);
        let fullscreen = st.contains(WindowState::FULLSCREEN);
        let activated = st.contains(WindowState::ACTIVATED);
        let changed = host.chrome.maximized != maximized
            || host.chrome.fullscreen != fullscreen
            || host.chrome.activated != activated;
        host.chrome.maximized = maximized;
        host.chrome.fullscreen = fullscreen;
        host.chrome.activated = activated;
        if changed {
            host.dirty = true;
        }
        let w = w.unwrap_or(self.width);
        let h = h.unwrap_or(self.height);
        if host.active {
            // 几何尺寸 → 内容尺寸（外框占掉标题栏与左右底边线，任务书 §4）。
            let l = host.chrome.layout();
            let cw = (w - l.border * 2.0).max(1.0);
            let ch = (h - l.titlebar.size.height - l.border).max(1.0);
            host.chrome.content_w = cw;
            host.chrome.content_h = ch;
            host.dirty = true;
            // 几何必须显式设（platform.rs 1401 注释同款理由），且原点可为负——
            // sctk 0.19 包装层收 u32，负原点走原生 xdg_surface 代理（协议本就允许负值）。
            let l = host.chrome.layout();
            if let Some(win) = self.window.as_ref() {
                use smithay_client_toolkit::shell::xdg::XdgSurface as _;
                win.xdg_surface().set_window_geometry(
                    l.geometry.origin.x.round() as i32,
                    l.geometry.origin.y.round() as i32,
                    l.geometry.size.width.round() as i32,
                    l.geometry.size.height.round() as i32,
                );
            }
            (cw, ch)
        } else {
            // 服务端装饰：几何回现状形态（创建时的 0,0 起点）。
            if let Some(win) = self.window.as_ref() {
                win.set_window_geometry(0, 0, w.round().max(1.0) as u32, h.round().max(1.0) as u32);
            }
            (w, h)
        }
    }
}

/// client_chrome 的 ResizeEdge → xdg_toplevel::ResizeEdge（一一对应，任务书 §5）。
/// xdg-shell 不在 wayland-client 核心协议里，走 wayland-protocols 的 xdg::shell。
fn map_resize_edge(e: ResizeEdge) -> wayland_protocols::xdg::shell::client::xdg_toplevel::ResizeEdge {
    use wayland_protocols::xdg::shell::client::xdg_toplevel::ResizeEdge as X;
    match e {
        ResizeEdge::Top => X::Top,
        ResizeEdge::Bottom => X::Bottom,
        ResizeEdge::Left => X::Left,
        ResizeEdge::Right => X::Right,
        ResizeEdge::TopLeft => X::TopLeft,
        ResizeEdge::TopRight => X::TopRight,
        ResizeEdge::BottomLeft => X::BottomLeft,
        ResizeEdge::BottomRight => X::BottomRight,
    }
}

/// PointerButton → 外框按键。外框只认三键：侧键 / 未识别按钮不落任何命中语义
/// （ChromePointer::Middle 与 Left / Right 的分支互不影响）。
fn chrome_pointer(b: crate::app::PointerButton) -> ChromePointer {
    match b {
        crate::app::PointerButton::Left => ChromePointer::Left,
        crate::app::PointerButton::Right => ChromePointer::Right,
        _ => ChromePointer::Middle,
    }
}

/// 子表面光栅倍率（与 layers.rs `subsurface_raster_scale` 同款：非整数倍向上取整通报）。
/// 不直接引用彼处是因为其为 layers 模块私有，而任务书允许改动清单不含 layers.rs。
fn chrome_raster_scale(scale: f32) -> f32 {
    if scale.is_finite() && scale > 1.0 {
        scale.ceil()
    } else {
        1.0
    }
}
