// csd.rs —— 自绘外框的 Wayland 接线（tp-a2 / M1.2–M1.3）。
//
// 结构：主表面坐标完全不变，外框画在四块子表面上（顶 / 底 / 左 / 右），各自
// `place_below` 主表面、`set_desync` 独立提交。子表面只覆盖外框与缩放热区，
// 内容区仍由主表面承接，元素树 / 弹层 / IME 坐标不需要平移。
//
// 输入：四块子表面默认输入区就是自身，指针落在外框上时事件目标是该子表面；
// 把事件坐标加上该块的框架空间原点，交给 `ClientChrome` 的指针状态机。
//
// 绘制：`ClientChrome::paint` 产出整框 Scene（框架空间，标题栏 y 为负）；每块
// 用 `Scene::translate` 平移到自身原点后交 CPU 光栅 —— 外框面积小、改动稀疏，
// 不值得占 GPU 交换链（与任务书一致）。
//
// 倍率（tp-a2b）：有 viewporter 时按分数倍率出缓冲区（`set_buffer_scale(1)` +
// `set_destination(逻辑尺寸)`），没有时退回整数 `set_buffer_scale`。外框各块边界先
// 吸附到设备像素网格，四块相邻边用同一取整，避免 1.5× 下漏缝。

use kanesumi_canvas::Scene;
use kanesumi_core::{Rect, Size};
use smithay_client_toolkit::shell::xdg::window::Window;
use wayland_client::protocol::{wl_subsurface::WlSubsurface, wl_surface::WlSurface};
use wayland_protocols::wp::viewporter::client::wp_viewport::WpViewport;
use wayland_client::QueueHandle;
use smithay_client_toolkit::seat::pointer::PointerEventKind;
use smithay_client_toolkit::shell::xdg::XdgSurface as _;

use super::{Shell, ShmBuffers, commit_shm_buffers};
use crate::app::CursorKind;
use crate::client_chrome::{ChromeHit, ChromePointer, ChromeRequest, ClientChrome, ResizeEdge};
use crate::cpu_raster::CpuRenderer;

pub(super) struct ChromeStrip {
    surface: WlSurface,
    _subsurface: WlSubsurface,
    cpu: CpuRenderer,
    out: ShmBuffers,
    /// 该块在框架空间的矩形（逻辑坐标，可为负）。
    rect: Rect,
    /// 光栅倍率（分数倍率下不是整数）。
    scale: f32,
    /// 分数倍率的目标尺寸通道；无 viewporter 时为 None。
    viewport: Option<WpViewport>,
}

impl ChromeStrip {
    fn physical(&self) -> (u32, u32) {
        (
            (self.rect.size.width * self.scale).round().max(1.0) as u32,
            (self.rect.size.height * self.scale).round().max(1.0) as u32,
        )
    }
}

pub(super) struct ChromeState {
    pub(super) chrome: ClientChrome,
    strips: Vec<ChromeStrip>,
    dirty: bool,
}

impl ChromeState {
    pub(super) fn new(chrome: ClientChrome) -> Self {
        Self {
            chrome,
            strips: Vec::new(),
            dirty: true,
        }
    }

    /// 主题 / 标题 / 系统状态变化后请求重画。
    pub(super) fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// 外框子表面索引 + 框架空间位置 → 语义光标。
    pub(super) fn cursor_at(&self, idx: usize, p: kanesumi_core::Point) -> CursorKind {
        if idx >= self.strips.len() {
            return CursorKind::Default;
        }
        self.cursor_kind(p)
    }

    /// 框架空间的指针位置 → 语义光标（边线缩放 / 其余默认）。
    pub(super) fn cursor_kind(&self, p: kanesumi_core::Point) -> CursorKind {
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
    /// 子表面可用（合成器有 wl_subcompositor）。
    fn can_draw_csd(&self) -> bool {
        self.comp.subcompositor.is_some()
    }

    /// configure 后同步外框：内容尺寸、四块子表面、窗口几何。
    /// `configure` 是合成器要求的主表面尺寸（定性见 `chrome::content_size_from_configure`）。
    pub(super) fn sync_chrome(
        &mut self,
        qh: &QueueHandle<Self>,
        configure: Size,
        maximized: bool,
        fullscreen: bool,
        activated: bool,
        compositor_client: bool,
    ) {
        let want = self.csd_policy.draws_client_chrome(compositor_client) && self.can_draw_csd();
        if !want {
            self.drop_chrome();
            return;
        }
        let title = self.app.config().title.to_string();
        let scale = self.scale;
        let (content, needs_rebuild) = {
            let state = self
                .chrome
                .get_or_insert_with(|| ChromeState::new(ClientChrome::new(title, 0.0, 0.0, scale)));
            state.chrome.title = self.app.config().title.to_string();
            state.chrome.scale = if scale > 0.0 { scale } else { 1.0 };
            state.chrome.maximized = maximized;
            state.chrome.fullscreen = fullscreen;
            state.chrome.activated = activated;
            let content = super::chrome::content_size_from_configure(configure);
            state.chrome.content_w = content.width;
            state.chrome.content_h = content.height;
            let strips = strip_rects(&state.chrome);
            let needs_rebuild = state.strips.len() != strips.len()
                || state
                    .strips
                    .iter()
                    .zip(strips.iter())
                    .any(|(s, r)| {
                        (s.rect.size.width - r.size.width).abs() > 0.5
                            || (s.rect.size.height - r.size.height).abs() > 0.5
                    });
            if !needs_rebuild {
                for (s, r) in state.strips.iter_mut().zip(strips) {
                    s.rect = r;
                }
            }
            state.dirty = true;
            (content, needs_rebuild)
        };
        if needs_rebuild {
            self.rebuild_chrome_strips(qh);
        }
        // 窗口几何 = 主表面框（原点 0,0）。外框在主表面之外，几何不能比主表面大：
        // 大了 wlroots 会裁回主表面尺寸再 configure，形成自缩（参 tp-a2c §3）。
        if let Some(win) = self.window.as_ref() {
            let geometry = super::chrome::geometry_from_content(content);
            win.xdg_surface().set_window_geometry(
                geometry.origin.x.round() as i32,
                geometry.origin.y.round() as i32,
                geometry.size.width.round().max(1.0) as i32,
                geometry.size.height.round().max(1.0) as i32,
            );
        }
        // 主表面按内容尺寸重排。
        self.apply_size(content.width, content.height);
    }

    fn drop_chrome(&mut self) {
        if let Some(state) = self.chrome.take() {
            for s in state.strips {
                if let Some(vp) = s.viewport {
                    vp.destroy();
                }
                s._subsurface.destroy();
                s.surface.destroy();
            }
        }
    }

    fn rebuild_chrome_strips(&mut self, qh: &QueueHandle<Self>) {
        let Some(sub) = self.comp.subcompositor.as_ref() else {
            return;
        };
        let Some(state) = self.chrome.as_mut() else {
            return;
        };
        for s in state.strips.drain(..) {
            if let Some(vp) = s.viewport {
                vp.destroy();
            }
            s._subsurface.destroy();
            s.surface.destroy();
        }
        let scale = state.chrome.scale;
        // 有 viewporter 且倍率不是整数 → 缓冲区按分数倍率光栅，目标尺寸给逻辑尺寸；
        // 整数倍率仍走 `set_buffer_scale`，避免多一次协议对象。
        let fractional = (scale - scale.round()).abs() > 1e-4;
        let use_viewport = fractional && self.viewporter.is_some();
        log::info!(
            "外框子表面：scale {scale:.3}，{}",
            if use_viewport {
                "走 viewporter 分数倍率"
            } else {
                "走整数 buffer_scale"
            }
        );
        let buffer_scale = if use_viewport { 1 } else { scale.ceil().max(1.0) as i32 };
        let strips = strip_rects(&state.chrome);
        for rect in strips {
            let (subsurface, surface) = sub.create_subsurface(self.surface.clone(), qh);
            subsurface.set_desync();
            subsurface.set_position(rect.origin.x.round() as i32, rect.origin.y.round() as i32);
            subsurface.place_below(&self.surface);
            surface.set_buffer_scale(buffer_scale);
            let viewport = self
                .viewporter
                .as_ref()
                .map(|vp| vp.get_viewport(&surface, qh, ()));
            if let Some(vp) = viewport.as_ref() {
                vp.set_destination(
                    rect.size.width.round().max(1.0) as i32,
                    rect.size.height.round().max(1.0) as i32,
                );
            }
            // 输入区默认即整个缓冲；外框块本身就是热区，无需额外 region。
            state.strips.push(ChromeStrip {
                surface,
                _subsurface: subsurface,
                cpu: CpuRenderer::new(
                    rect.size.width.max(1.0),
                    rect.size.height.max(1.0),
                    scale,
                ),
                out: ShmBuffers::default(),
                rect,
                scale,
                viewport,
            });
        }
        state.dirty = true;
    }

    /// 外框有变化（悬停 / 状态）时重画四块。返回是否画了。
    pub(super) fn render_chrome(&mut self, qh: &QueueHandle<Self>) -> bool {
        let Some(state) = self.chrome.as_mut() else {
            return false;
        };
        if !state.dirty || state.strips.is_empty() || state.chrome.fullscreen {
            return false;
        }
        // 外框与内容用同一套主题：标题栏跟随 App 当前主题，避免「暗色应用 + 亮色标题栏」。
        let theme = self.app.theme();
        let mut scene = Scene::default();
        state.chrome.paint(&theme, &mut scene);
        let mut drew = false;
        for s in state.strips.iter_mut() {
            let (pw, ph) = s.physical();
            if pw == 0 || ph == 0 {
                continue;
            }
            let mut strip_scene = scene.clone();
            strip_scene.translate(kanesumi_core::Point::new(
                -s.rect.origin.x,
                -s.rect.origin.y,
            ));
            let rgba = s.cpu.render(&self.engine, &strip_scene, None).to_vec();
            if let Some(shm) = self.shm.as_ref() {
                let surface = s.surface.clone();
                drew |= commit_shm_buffers(
                    shm,
                    qh,
                    &surface,
                    &mut s.out,
                    pw,
                    ph,
                    &rgba,
                    s.scale,
                    (None, true),
                );
            }
        }
        state.dirty = false;
        drew
    }

    pub(super) fn chrome_dirty(&self) -> bool {
        self.chrome.as_ref().is_some_and(|c| c.dirty)
    }

    /// 指针所在子表面索引（框架空间坐标由调用方加 `strip.rect.origin`）。
    pub(super) fn chrome_strip_at(&self, surface: &WlSurface) -> Option<usize> {
        self.chrome
            .as_ref()?
            .strips
            .iter()
            .position(|s| &s.surface == surface)
    }

    /// 外框指针事件：坐标已换算回框架空间。返回是否消费。
    #[allow(clippy::too_many_arguments)] // 指针上下文（表面 / 坐标 / 事件 / serial / 窗口 / seat）一次传清
    pub(super) fn chrome_pointer(
        &mut self,
        idx: usize,
        pos: kanesumi_core::Point,
        kind: &PointerEventKind,
        serial: Option<u32>,
        window: Option<&Window>,
        seat: Option<&wayland_client::protocol::wl_seat::WlSeat>,
    ) -> bool {
        let Some(state) = self.chrome.as_mut() else {
            return false;
        };
        if idx >= state.strips.len() {
            return false;
        }
        let mut request: Option<ChromeRequest> = None;
        let mut repaint = false;
        match kind {
            PointerEventKind::Enter { .. } | PointerEventKind::Motion { .. } => {
                repaint = state.chrome.pointer_motion(pos);
            }
            PointerEventKind::Leave { .. } => {
                repaint = state.chrome.pointer_leave();
            }
            PointerEventKind::Press { time, button, .. } => {
                let b = match *button {
                    0x110 => ChromePointer::Left,  // BTN_LEFT
                    0x111 => ChromePointer::Right, // BTN_RIGHT
                    _ => ChromePointer::Middle,
                };
                let (req, redraw) = state.chrome.pointer_down(pos, b, *time);
                request = req;
                repaint = redraw;
            }
            PointerEventKind::Release { button: 0x110, .. } => {
                let (req, redraw) = state.chrome.pointer_up(pos, ChromePointer::Left);
                request = req;
                repaint = redraw;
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
                    if let (Some(w), Some(s), Some(sr)) = (window, seat, serial) {
                        w.show_window_menu(s, sr, (p.x.round() as i32, p.y.round() as i32));
                    }
                }
            }
            if let Some(state) = self.chrome.as_mut() {
                state.dirty = true;
            }
        }
        true
    }
}

/// 四块子表面的框架空间矩形（顶 / 底 / 左 / 右，含缩放热区）。
fn strip_rects(chrome: &ClientChrome) -> Vec<Rect> {
    let l = chrome.layout();
    let snap = |v: f32| {
        let scale = chrome.scale.max(1e-4);
        (v * scale).round() / scale
    };
    let snapped = |r: Rect| Rect::new(snap(r.origin.x), snap(r.origin.y), snap(r.size.width), snap(r.size.height));
    let g = l.geometry;
    let m = l.margin;
    if chrome.fullscreen {
        return Vec::new();
    }
    let top_h = -g.origin.y + m;
    let top = Rect::new(g.origin.x - m, g.origin.y - m, g.size.width + 2.0 * m, top_h);
    let bottom = Rect::new(
        g.origin.x - m,
        chrome.content_h,
        g.size.width + 2.0 * m,
        (g.bottom() + m - chrome.content_h).max(0.0),
    );
    let left_w = -g.origin.x + m;
    let left = Rect::new(g.origin.x - m, 0.0, left_w, chrome.content_h);
    let right = Rect::new(
        chrome.content_w,
        0.0,
        (g.right() + m - chrome.content_w).max(0.0),
        chrome.content_h,
    );
    [top, bottom, left, right]
        .into_iter()
        .map(snapped)
        .filter(|r| r.size.width > 0.5 && r.size.height > 0.5)
        .collect()
}

impl Shell {
    /// 事件坐标（子表面局部）→ 框架空间。
    pub(super) fn chrome_frame_point(&self, idx: usize, local: kanesumi_core::Point) -> kanesumi_core::Point {
        match self.chrome.as_ref().and_then(|c| c.strips.get(idx)) {
            Some(s) => kanesumi_core::Point::new(
                local.x + s.rect.origin.x,
                local.y + s.rect.origin.y,
            ),
            None => local,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_snap_to_device_pixels_at_fractional_scales() {
        for scale in [1.25f32, 1.5, 1.75, 2.0] {
            let mut chrome = ClientChrome::new("测试", 800.0, 600.0, scale);
            chrome.content_w = 800.0;
            chrome.content_h = 600.0;
            let strips = strip_rects(&chrome);
            assert_eq!(strips.len(), 4, "{scale}× 四块");
            for r in &strips {
                for v in [r.origin.x, r.origin.y, r.size.width, r.size.height] {
                    let px = v * scale;
                    assert!(
                        (px - px.round()).abs() < 1e-3,
                        "{scale}× 边界 {v} 未落设备像素（{px}）"
                    );
                }
            }
            // 相邻块共用同一条边：顶 / 底同 x 范围，左 / 右同 y 范围，且与内容区对齐。
            let top = &strips[0];
            let bottom = &strips[1];
            let left = &strips[2];
            let right = &strips[3];
            assert!((top.origin.x - left.origin.x).abs() < 1e-3, "{scale}× 顶左同边");
            assert!((top.right() - right.right()).abs() < 1e-3, "{scale}× 顶右同边");
            assert!((left.bottom() - right.bottom()).abs() < 1e-3, "{scale}× 左右同底");
            assert!((left.right() - 0.0).abs() < 1e-3, "{scale}× 左块贴内容左边");
            assert!((right.origin.x - 800.0).abs() < 1e-3, "{scale}× 右块贴内容右边");
            assert!((bottom.origin.y - 600.0).abs() < 1e-3, "{scale}× 底块贴内容底边");
        }
    }

    #[test]
    fn strips_cover_titlebar_borders_and_margins() {
        let chrome = ClientChrome::new("测试", 800.0, 600.0, 1.0);
        let layout = chrome.layout();
        let strips = strip_rects(&chrome);
        assert_eq!(strips.len(), 4, "顶 / 底 / 左 / 右");
        // 四块并集覆盖含热区的外接矩形。
        let extent = layout.extent;
        for s in &strips {
            assert!(s.origin.x >= extent.origin.x - 0.01);
            assert!(s.origin.y >= extent.origin.y - 0.01);
            assert!(s.right() <= extent.right() + 0.01);
            assert!(s.bottom() <= extent.bottom() + 0.01);
        }
        // 顶块含标题栏与上热区，底块只有下边线 + 下热区。
        let top = &strips[0];
        assert!(top.size.height > layout.titlebar.size.height);
        let bottom = &strips[1];
        assert!(bottom.origin.y >= 600.0);
        // 左 / 右不覆盖内容区。
        assert!(strips[2].size.width < 16.0);
        assert!(strips[3].origin.x >= 800.0);
    }

    #[test]
    fn edges_map_to_resize_cursors() {
        let chrome = ClientChrome::new("测试", 800.0, 600.0, 1.0);
        let state = ChromeState::new(chrome);
        let layout = state.chrome.layout();
        let top = layout.geometry.origin.y - 2.0;
        assert_eq!(
            state.cursor_kind(kanesumi_core::Point::new(400.0, top)),
            CursorKind::ResizeVertical
        );
        assert_eq!(
            state.cursor_kind(kanesumi_core::Point::new(801.0, 300.0)),
            CursorKind::ResizeHorizontal
        );
        assert_eq!(
            state.cursor_kind(kanesumi_core::Point::new(801.0, 601.0)),
            CursorKind::ResizeNwSe
        );
        assert_eq!(
            state.cursor_kind(kanesumi_core::Point::new(400.0, -8.0)),
            CursorKind::Default,
            "标题栏是拖动区，不是缩放"
        );
    }

    #[test]
    fn fullscreen_has_no_strips() {
        let mut chrome = ClientChrome::new("测试", 800.0, 600.0, 1.0);
        chrome.fullscreen = true;
        assert!(strip_rects(&chrome).is_empty());
    }

    #[test]
    fn maximized_drops_borders_and_margins() {
        let mut chrome = ClientChrome::new("测试", 800.0, 600.0, 1.0);
        chrome.maximized = true;
        let strips = strip_rects(&chrome);
        // 最大化：无左右下边框 / 热区，只剩标题栏。
        assert_eq!(strips.len(), 1);
        assert!((strips[0].size.height - chrome.layout().titlebar.size.height).abs() < 0.01);
    }
}
