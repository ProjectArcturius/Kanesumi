// client_chrome.rs —— 客户端自绘窗口外框（CSD 后备）。参 docs/THIRD_PARTY_PLAN.md §Ⅲ P0-①。
//
// 缘起：外壳一律请求服务端装饰；GNOME（mutter）不提供 SSD，Kanesumi 窗口在那里没有标题栏、
// 拖不动、不能缩放。本模块是与平台无关的外框模型：几何、命中、指针状态机与绘制。
// Wayland 接线（子表面、xdg_toplevel.move / resize）在 platform 侧，本文件不碰协议。
//
// 外观与 Ether 合成器的 SSD 同源（`kanesumi_controls::MetroSsdChrome` 的度量 +
// Ether `compositor/src/wm/ssd.rs` 的配色规则），裁定 §258「不可换窗口外观」：
// 同一个 Kanesumi 应用在 Ether 与别的桌面上长一个样。
//
// 坐标：一律「框架空间」—— 原点 = 主表面（内容）左上角，标题栏在 y ∈ [-标题栏高, 0)，
// 左 / 右 / 下边线在内容之外，缩放热区再往外。调用方按自己的子表面原点平移、裁剪。

use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_controls::{MetroSsdChrome, SsdChromeMetrics};
use kanesumi_core::typography::{FontWeight, TextStyle, TextVAlign};
use kanesumi_core::{Color, MetroTheme, Point, Rect};

/// 缩放热区宽（逻辑 pt，画在窗口几何之外、透明）。8 pt 取自 GTK4 CSD 阴影区的可抓宽度量级；
/// 临时值，登记 `CANON_VS_TEMPORARY`，真机三桌面验收后再定。
const RESIZE_MARGIN: f32 = 8.0;
/// 角热区沿边延伸的长度（逻辑 pt）：角上 16 pt 内按斜向缩放。临时值，同上。
const CORNER_REACH: f32 = 16.0;
/// 标题字号：Ether `compositor/src/config.rs:48` `FONT_SIZE = 16`（SSD 标题同用此字号）。
const TITLE_SIZE: f32 = 16.0;
/// 按钮符号框边长：Ether `config.rs:37` `WIN_SYMBOL_SIZE = 16`。
const SYMBOL: f32 = 16.0;
/// 悬停 / 按下叠色比例：Ether `config.rs:39-40`。
const HOVER_ALPHA: f32 = 0.08;
const PRESS_ALPHA: f32 = 0.16;
/// 失焦时标题与符号的不透明度：Ether `config.rs:42` `WIN_INACTIVE_ALPHA`。
const INACTIVE_ALPHA: f32 = 0.45;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChromeButton {
    Minimize,
    Maximize,
    Close,
}

/// 缩放方向，与 `xdg_toplevel.resize_edge` 一一对应（平台侧直接映射）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ResizeEdge {
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChromeHit {
    Caption,
    Button(ChromeButton),
    Edge(ResizeEdge),
}

/// 外框向平台发出的窗口操作。`Move` / `Resize` 必须在**按下**那一刻发（xdg-shell 要求
/// 携带按下事件的 serial），其余在松开时发。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ChromeRequest {
    Move,
    Resize(ResizeEdge),
    ToggleMaximize,
    Minimize,
    Close,
    /// 标题栏右键：请求合成器的窗口菜单（`xdg_toplevel.show_window_menu`），坐标为框架空间。
    WindowMenu(Point),
}

/// 指针按键（外框只区分这三种）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChromePointer {
    Left,
    Right,
    Middle,
}

/// 外框各部件在框架空间的矩形。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ChromeLayout {
    pub titlebar: Rect,
    pub minimize: Rect,
    pub maximize: Rect,
    pub close: Rect,
    /// 可见外框的外接矩形（标题栏 + 内容 + 边线，原点可为负）。
    ///
    /// 注意它**不是**交给 `xdg_surface.set_window_geometry` 的那个矩形：合成器按主表面尺寸
    /// 记账，窗口几何只能是主表面框（参 `platform/chrome.rs` 的 `geometry_from_content`）。
    pub geometry: Rect,
    /// 标题可用右界（最左可见按钮左缘 − 右留白；无可见按钮时为几何右缘 − 右留白）。
    pub title_right: f32,
    /// 含缩放热区的外接矩形（子表面要覆盖到这里）。
    pub extent: Rect,
    /// 边线粗（逻辑 pt，已按倍率对齐到整物理像素）。
    pub border: f32,
    /// 缩放热区宽（最大化 / 全屏时为 0）。
    pub margin: f32,
}

/// 客户端外框。持窗口状态与指针状态；方法不做 I/O。
#[derive(Debug, Clone)]
pub(crate) struct ClientChrome {
    metrics: SsdChromeMetrics,
    /// 内容（主表面）逻辑尺寸。
    pub content_w: f32,
    pub content_h: f32,
    pub scale: f32,
    pub title: String,
    pub activated: bool,
    pub maximized: bool,
    /// 全屏：外框整体不画、不命中。
    pub fullscreen: bool,
    hover: Option<ChromeHit>,
    pressed: Option<ChromeButton>,
    /// 上一次标题栏左键按下（毫秒时间戳 + 位置），判双击。
    last_caption_down: Option<(u32, Point)>,
}

impl ClientChrome {
    pub(crate) fn new(title: impl Into<String>, content_w: f32, content_h: f32, scale: f32) -> Self {
        Self {
            metrics: SsdChromeMetrics::default(),
            content_w,
            content_h,
            scale: if scale.is_finite() && scale > 0.0 { scale } else { 1.0 },
            title: title.into(),
            activated: true,
            maximized: false,
            fullscreen: false,
            hover: None,
            pressed: None,
            last_caption_down: None,
        }
    }

    /// 标题栏高（全屏为 0）。平台据此把窗口几何上移。
    pub(crate) fn titlebar_height(&self) -> f32 {
        if self.fullscreen { 0.0 } else { self.metrics.titlebar_h }
    }

    pub(crate) fn layout(&self) -> ChromeLayout {
        let (w, h) = (self.content_w.max(0.0), self.content_h.max(0.0));
        if self.fullscreen {
            let r = Rect::new(0.0, 0.0, w, h);
            let z = Rect::new(0.0, 0.0, 0.0, 0.0);
            return ChromeLayout { titlebar: z, minimize: z, maximize: z, close: z, geometry: r, extent: r, title_right: 0.0, border: 0.0, margin: 0.0 };
        }
        // 边线至少 1 物理像素：与合成器 `border_thickness` 同一取整（参 MetroSsdChrome）。
        let (border_px, _) = MetroSsdChrome::new().border_thickness(self.scale as f64);
        let border = if self.maximized { 0.0 } else { border_px as f32 / self.scale };
        let margin = if self.maximized { 0.0 } else { RESIZE_MARGIN };
        let tb = self.metrics.titlebar_h;
        let titlebar = Rect::new(-border, -tb, w + 2.0 * border, tb);
        let right = titlebar.right();
        let bw = self.metrics.btn_w;
        let bh = self.metrics.btn_h;
        let geometry = Rect::new(-border, -tb, w + 2.0 * border, tb + h + border);
        // 极窄窗口（内容宽 < 3 个按钮）：整排放不下 → 从最左开始丢（minimize → maximize →
        // close），右对齐、不越出窗口几何；Win10 窄窗口同语义（只剩关闭键）。全放不下时一个
        // 都不画（窗口仍可经标题栏右键窗口菜单 / Alt+F4 关闭）。丢弃的按钮记零矩形。
        let left = geometry.origin.x;
        let mut close = Rect::new(right - bw, -tb, bw, bh);
        let mut maximize = Rect::new(right - 2.0 * bw, -tb, bw, bh);
        let mut minimize = Rect::new(right - 3.0 * bw, -tb, bw, bh);
        if minimize.origin.x < left {
            minimize = Rect::new(0.0, 0.0, 0.0, 0.0);
        }
        if maximize.origin.x < left {
            maximize = Rect::new(0.0, 0.0, 0.0, 0.0);
        }
        if close.origin.x < left {
            close = Rect::new(0.0, 0.0, 0.0, 0.0);
        }
        let title_right = [minimize, maximize, close]
            .iter()
            .find(|r| r.size.width > 0.0)
            .map_or(geometry.right() - self.metrics.right_pad, |r| r.origin.x - self.metrics.right_pad);
        ChromeLayout {
            titlebar,
            close,
            maximize,
            minimize,
            extent: Rect::new(geometry.origin.x - margin, geometry.origin.y - margin, geometry.size.width + 2.0 * margin, geometry.size.height + 2.0 * margin),
            geometry,
            title_right,
            border,
            margin,
        }
    }

    /// 框架空间命中。内容区（主表面）返回 None —— 那里归应用。
    pub(crate) fn hit(&self, p: Point) -> Option<ChromeHit> {
        if self.fullscreen {
            return None;
        }
        let l = self.layout();
        for (rect, btn) in [(l.close, ChromeButton::Close), (l.maximize, ChromeButton::Maximize), (l.minimize, ChromeButton::Minimize)] {
            if rect.contains(p) {
                return Some(ChromeHit::Button(btn));
            }
        }
        let g = l.geometry;
        let inside = p.x >= g.origin.x && p.x < g.right() && p.y >= g.origin.y && p.y < g.bottom();
        if !inside {
            if l.margin <= 0.0 || !l.extent.contains(p) {
                return None;
            }
            return Some(ChromeHit::Edge(edge_at(g, self.content_w, self.content_h, p)));
        }
        if l.titlebar.contains(p) {
            return Some(ChromeHit::Caption);
        }
        // 内容左右下的边线：可见边线同样可抓（不止透明热区），与 Win10 一致。
        if p.x < 0.0 || p.x >= self.content_w || p.y >= self.content_h {
            if l.margin > 0.0 {
                return Some(ChromeHit::Edge(edge_at(g, self.content_w, self.content_h, p)));
            }
            return None;
        }
        None
    }
}

/// 边线 / 热区上一点 → 缩放方向。`w`、`h` 为内容尺寸（内容占 x∈[0,w)、y∈[0,h)）。
/// 先判点落在哪几条边上，再按「沿边 `CORNER_REACH` 内算角」把单边扩成斜向。
/// 标题栏顶沿之上才算上边：标题栏本身是拖动区，不是缩放区。
fn edge_at(g: Rect, w: f32, h: f32, p: Point) -> ResizeEdge {
    let mut left = p.x < 0.0;
    let mut right = p.x >= w;
    let mut top = p.y < g.origin.y;
    let mut bottom = p.y >= h;
    if top || bottom {
        left |= p.x < g.origin.x + CORNER_REACH;
        right |= p.x >= g.right() - CORNER_REACH;
    }
    if left || right {
        top |= p.y < g.origin.y + CORNER_REACH;
        bottom |= p.y >= g.bottom() - CORNER_REACH;
    }
    match (top, bottom, left, right) {
        (true, _, true, _) => ResizeEdge::TopLeft,
        (true, _, _, true) => ResizeEdge::TopRight,
        (_, true, true, _) => ResizeEdge::BottomLeft,
        (_, true, _, true) => ResizeEdge::BottomRight,
        (true, ..) => ResizeEdge::Top,
        (_, true, ..) => ResizeEdge::Bottom,
        (.., true, _) => ResizeEdge::Left,
        _ => ResizeEdge::Right,
    }
}

// ── 指针状态机 ───────────────────────────────────────────────────────────────
impl ClientChrome {
    /// 当前悬停部件（平台据此选光标形状：缩放方向箭头 / 默认）。
    pub(crate) fn hover(&self) -> Option<ChromeHit> {
        self.hover
    }

    /// 指针移动。返回 true = 外观变了，需要重画外框。
    pub(crate) fn pointer_motion(&mut self, p: Point) -> bool {
        let hit = self.hit(p);
        let changed = paints_differently(self.hover, hit);
        self.hover = hit;
        changed
    }

    /// 指针离开外框表面：清悬停与按下（按下后拖出再松开不触发按钮，同 Win10）。
    pub(crate) fn pointer_leave(&mut self) -> bool {
        let changed = self.hover.is_some_and(|h| matches!(h, ChromeHit::Button(_))) || self.pressed.is_some();
        self.hover = None;
        self.pressed = None;
        changed
    }

    /// 按下。`time_ms` 用事件时间戳（不用墙钟），双击阈值取交互正典。
    /// 返回 `(请求, 是否重画)`。
    pub(crate) fn pointer_down(&mut self, p: Point, button: ChromePointer, time_ms: u32) -> (Option<ChromeRequest>, bool) {
        let Some(hit) = self.hit(p) else { return (None, false) };
        match (hit, button) {
            (ChromeHit::Button(b), ChromePointer::Left) => {
                self.pressed = Some(b);
                self.last_caption_down = None;
                (None, true)
            }
            (ChromeHit::Caption, ChromePointer::Left) => {
                let double = self.last_caption_down.is_some_and(|(t, at)| {
                    time_ms.wrapping_sub(t) <= kanesumi_core::interaction::DOUBLE_CLICK_MS
                        && (p.x - at.x).abs() <= kanesumi_core::interaction::DOUBLE_CLICK_TOLERANCE_PX
                        && (p.y - at.y).abs() <= kanesumi_core::interaction::DOUBLE_CLICK_TOLERANCE_PX
                });
                if double {
                    self.last_caption_down = None;
                    (Some(ChromeRequest::ToggleMaximize), false)
                } else {
                    self.last_caption_down = Some((time_ms, p));
                    (Some(ChromeRequest::Move), false)
                }
            }
            (ChromeHit::Caption, ChromePointer::Right) => (Some(ChromeRequest::WindowMenu(p)), false),
            (ChromeHit::Edge(e), ChromePointer::Left) => (Some(ChromeRequest::Resize(e)), false),
            _ => (None, false),
        }
    }

    /// 松开：只有按下与松开落在同一按钮上才执行（Win10 `Click` 语义）。
    pub(crate) fn pointer_up(&mut self, p: Point, button: ChromePointer) -> (Option<ChromeRequest>, bool) {
        if button != ChromePointer::Left {
            return (None, false);
        }
        let Some(pressed) = self.pressed.take() else { return (None, false) };
        let req = (self.hit(p) == Some(ChromeHit::Button(pressed))).then_some(match pressed {
            ChromeButton::Minimize => ChromeRequest::Minimize,
            ChromeButton::Maximize => ChromeRequest::ToggleMaximize,
            ChromeButton::Close => ChromeRequest::Close,
        });
        (req, true)
    }
}

/// 只有按钮的悬停进出会改外观；标题栏 / 边线之间移动不必重画。
fn paints_differently(a: Option<ChromeHit>, b: Option<ChromeHit>) -> bool {
    let btn = |h: Option<ChromeHit>| match h {
        Some(ChromeHit::Button(b)) => Some(b),
        _ => None,
    };
    btn(a) != btn(b)
}

// ── 绘制 ─────────────────────────────────────────────────────────────────────
impl ClientChrome {
    /// 在框架空间画整个外框（标题栏 + 按钮 + 标题 + 边线 + 激活定位线）。热区透明不画。
    /// 配色规则逐条对应 Ether `compositor/src/wm/ssd.rs` `titlebar_fills` / `border_fills`。
    pub(crate) fn paint(&self, theme: &MetroTheme, scene: &mut Scene) {
        if self.fullscreen {
            return;
        }
        let l = self.layout();
        let c = &theme.colors;
        let chrome = MetroSsdChrome::new();
        let bar = c.surface.with_alpha(1.0);
        let fg = if self.activated { c.on_surface } else { chrome.over(bar, c.on_surface, INACTIVE_ALPHA) };
        scene.fill_rect(bar, l.titlebar);
        for (rect, btn) in [(l.minimize, ChromeButton::Minimize), (l.maximize, ChromeButton::Maximize), (l.close, ChromeButton::Close)] {
            if rect.size.width <= 0.0 || rect.size.height <= 0.0 {
                continue; // 极窄窗口被丢弃的按钮（零矩形）。
            }
            let pressed = self.pressed == Some(btn);
            let hovered = self.hover == Some(ChromeHit::Button(btn));
            let close_hot = btn == ChromeButton::Close && (pressed || hovered);
            let fill = if close_hot {
                theme.status.error_fill.with_alpha(1.0)
            } else if pressed {
                chrome.over(bar, c.on_surface, PRESS_ALPHA)
            } else if hovered {
                chrome.over(bar, c.on_surface, HOVER_ALPHA)
            } else {
                bar
            };
            if fill != bar {
                scene.fill_rect(fill, rect);
            }
            // 关闭键在红底上用白符号（ssd.rs `button_icon` 的 close_icon_white）。
            let ink = if close_hot { Color::new(1.0, 1.0, 1.0, 1.0) } else { fg };
            self.paint_symbol(scene, btn, rect, ink);
        }
        let title_x = l.titlebar.origin.x + self.metrics.title_pad_left;
        if !self.title.is_empty() && l.title_right > title_x {
            let style = TextStyle::new(TITLE_SIZE, self.metrics.titlebar_h, FontWeight::Normal).with_v_align(TextVAlign::Center);
            let rect = Rect::new(title_x, l.titlebar.origin.y, l.title_right - title_x, l.titlebar.size.height);
            scene.label(self.title.clone(), rect, fg, style, TextAlign::Left);
        }
        let g = l.geometry;
        let divider = c.divider.with_alpha(1.0);
        if l.border > 0.0 {
            let b = l.border;
            scene.fill_rect(divider, Rect::new(g.origin.x, g.origin.y, g.size.width, b));
            scene.fill_rect(divider, Rect::new(g.origin.x, g.bottom() - b, g.size.width, b));
            scene.fill_rect(divider, Rect::new(g.origin.x, g.origin.y, b, g.size.height));
            scene.fill_rect(divider, Rect::new(g.right() - b, g.origin.y, b, g.size.height));
        }
        if self.activated {
            let (_, line_px) = chrome.border_thickness(self.scale as f64);
            scene.fill_rect(c.primary.with_alpha(1.0), Rect::new(g.origin.x, g.origin.y, g.size.width, line_px as f32 / self.scale));
        }
    }

    /// 按钮符号：与 ether-theme `window-*.svg`（32 格、2 笔画）同形，按 16 pt 框缩一半、
    /// 笔画 1 pt 且至少 1 物理像素。直接用图元画，第三方应用不必依赖 Ether 图标包。
    fn paint_symbol(&self, scene: &mut Scene, btn: ChromeButton, button: Rect, ink: Color) {
        let s = self.scale;
        let snap = |v: f32| (v * s).floor() / s;
        let t = (s.round().max(1.0)) / s;
        let x0 = snap(button.origin.x + (button.size.width - SYMBOL) / 2.0);
        let y0 = snap(button.origin.y + (button.size.height - SYMBOL) / 2.0);
        // 32 格坐标 → 框架空间（÷2 再平移）。SVG 笔画以路径为中线，故外缘 = 路径 ± t/2。
        let gx = |g: f32| x0 + g / 2.0;
        let gy = |g: f32| y0 + g / 2.0;
        // SVG 全部 `stroke-linecap="butt"`（window-*.svg 实测）：开放路径两端不外延；闭合路径
        // 按 `stroke-linejoin="miter"` 在角部补满（外缘 = 路径 ± t/2）。`e0`/`e1` 标记该端
        // 是否为连接角（闭合路径或折线的转角 → true，自由端 → false）。端点对齐整物理像素。
        let hline = |scene: &mut Scene, g0: f32, g1: f32, g: f32, e0: bool, e1: bool| {
            let x = snap(gx(g0) - if e0 { t / 2.0 } else { 0.0 });
            let r = snap(gx(g1) + if e1 { t / 2.0 } else { 0.0 });
            scene.fill_rect(ink, Rect::new(x, snap(gy(g) - t / 2.0), r - x, t));
        };
        let vline = |scene: &mut Scene, g: f32, g0: f32, g1: f32, e0: bool, e1: bool| {
            let y = snap(gy(g0) - if e0 { t / 2.0 } else { 0.0 });
            let b = snap(gy(g1) + if e1 { t / 2.0 } else { 0.0 });
            scene.fill_rect(ink, Rect::new(snap(gx(g) - t / 2.0), y, t, b - y));
        };
        let square = |scene: &mut Scene, x0g: f32, y0g: f32, x1g: f32, y1g: f32| {
            hline(scene, x0g, x1g, y0g, true, true);
            hline(scene, x0g, x1g, y1g, true, true);
            vline(scene, x0g, y0g, y1g, true, true);
            vline(scene, x1g, y0g, y1g, true, true);
        };
        let at = |x: f32, y: f32| Point::new(gx(x), gy(y));
        match btn {
            ChromeButton::Minimize => hline(scene, 9.0, 23.0, 16.0, false, false),
            ChromeButton::Maximize if self.maximized => {
                // window-restore.svg：后框 `M11,7 H25 V19`（转角连一处、两端 butt），前框闭合。
                hline(scene, 11.0, 25.0, 7.0, false, true);
                vline(scene, 25.0, 7.0, 19.0, true, false);
                square(scene, 7.0, 11.0, 21.0, 25.0);
            }
            ChromeButton::Maximize => square(scene, 9.0, 9.0, 23.0, 23.0),
            ChromeButton::Close => {
                diagonal(scene, at(6.0, 6.0), at(26.0, 26.0), t, ink);
                diagonal(scene, at(26.0, 6.0), at(6.0, 26.0), t, ink);
            }
        }
    }
}

/// 粗 `t` 的线段，两三角拼成（画布无任意路径，参 docs/research/2026-11-07_library_and_dotnet_style.md §Ⅰ）。
fn diagonal(scene: &mut Scene, a: Point, b: Point, t: f32, ink: Color) {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len = (dx * dx + dy * dy).sqrt().max(f32::EPSILON);
    let (nx, ny) = (-dy / len * t / 2.0, dx / len * t / 2.0);
    let p = |q: Point, k: f32| Point::new(q.x + nx * k, q.y + ny * k);
    scene.triangle(p(a, 1.0), p(b, 1.0), p(b, -1.0), ink);
    scene.triangle(p(a, 1.0), p(b, -1.0), p(a, -1.0), ink);
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_canvas::scene::SceneCommand;

    fn chrome() -> ClientChrome {
        ClientChrome::new("文档 — 编辑器", 800.0, 600.0, 1.0)
    }

    #[test]
    fn layout_puts_titlebar_above_content_and_buttons_on_the_right() {
        let l = chrome().layout();
        assert_eq!(l.border, 1.0);
        assert_eq!(l.titlebar, Rect::new(-1.0, -28.0, 802.0, 28.0));
        assert_eq!(l.close, Rect::new(801.0 - 44.0, -28.0, 44.0, 28.0));
        assert_eq!(l.minimize.origin.x, 801.0 - 132.0);
        assert_eq!(l.geometry, Rect::new(-1.0, -28.0, 802.0, 629.0));
        assert_eq!(l.extent, Rect::new(-9.0, -36.0, 818.0, 645.0));
    }

    #[test]
    fn border_is_one_physical_pixel_at_fractional_scale() {
        let mut c = chrome();
        c.scale = 1.5;
        // 1 pt × 1.5 = 1.5 → round 2 px → 2/1.5 pt；落整物理像素，不出半像素缝。
        assert!((c.layout().border * 1.5 - 2.0).abs() < 1e-5);
        c.scale = 2.0;
        assert_eq!(c.layout().border, 1.0);
    }

    #[test]
    fn maximized_drops_border_and_resize_margin() {
        let mut c = chrome();
        c.maximized = true;
        let l = c.layout();
        assert_eq!((l.border, l.margin), (0.0, 0.0));
        assert_eq!(l.geometry, Rect::new(0.0, -28.0, 800.0, 628.0));
        assert_eq!(c.hit(Point::new(-3.0, 100.0)), None);
    }

    #[test]
    fn fullscreen_has_no_chrome() {
        let mut c = chrome();
        c.fullscreen = true;
        assert_eq!(c.titlebar_height(), 0.0);
        assert_eq!(c.hit(Point::new(10.0, -10.0)), None);
        let mut scene = Scene::default();
        c.paint(&MetroTheme::ether_light(), &mut scene);
        assert!(scene.is_empty());
    }

    #[test]
    fn hit_maps_parts() {
        let c = chrome();
        let hit = |x, y| c.hit(Point::new(x, y));
        assert_eq!(hit(780.0, -14.0), Some(ChromeHit::Button(ChromeButton::Close)));
        assert_eq!(hit(735.0, -14.0), Some(ChromeHit::Button(ChromeButton::Maximize)));
        assert_eq!(hit(690.0, -14.0), Some(ChromeHit::Button(ChromeButton::Minimize)));
        assert_eq!(hit(300.0, -14.0), Some(ChromeHit::Caption));
        assert_eq!(hit(300.0, 300.0), None, "内容区归应用");
        assert_eq!(hit(300.0, -32.0), Some(ChromeHit::Edge(ResizeEdge::Top)));
        assert_eq!(hit(-5.0, 300.0), Some(ChromeHit::Edge(ResizeEdge::Left)));
        assert_eq!(hit(-0.5, 300.0), Some(ChromeHit::Edge(ResizeEdge::Left)), "可见边线也能抓");
        assert_eq!(hit(805.0, 300.0), Some(ChromeHit::Edge(ResizeEdge::Right)));
        assert_eq!(hit(300.0, 605.0), Some(ChromeHit::Edge(ResizeEdge::Bottom)));
        assert_eq!(hit(-5.0, -33.0), Some(ChromeHit::Edge(ResizeEdge::TopLeft)));
        assert_eq!(hit(5.0, -33.0), Some(ChromeHit::Edge(ResizeEdge::TopLeft)), "沿边 16 pt 内算角");
        assert_eq!(hit(805.0, 595.0), Some(ChromeHit::Edge(ResizeEdge::BottomRight)));
        assert_eq!(hit(795.0, 605.0), Some(ChromeHit::Edge(ResizeEdge::BottomRight)));
        assert_eq!(hit(-5.0, -20.0), Some(ChromeHit::Edge(ResizeEdge::TopLeft)));
        assert_eq!(hit(-5.0, -10.0), Some(ChromeHit::Edge(ResizeEdge::Left)), "角只延 16 pt");
        assert_eq!(hit(-5.0, 10.0), Some(ChromeHit::Edge(ResizeEdge::Left)));
        assert_eq!(hit(300.0, 700.0), None, "热区之外");
    }

    const L: ChromePointer = ChromePointer::Left;

    #[test]
    fn caption_press_moves_and_double_click_toggles_maximize() {
        let mut c = chrome();
        let p = Point::new(300.0, -14.0);
        assert_eq!(c.pointer_down(p, L, 1000).0, Some(ChromeRequest::Move));
        c.pointer_up(p, L);
        assert_eq!(c.pointer_down(Point::new(301.0, -13.0), L, 1400).0, Some(ChromeRequest::ToggleMaximize));
        // 第三下重新计：不是三连击当两次双击。
        assert_eq!(c.pointer_down(p, L, 1500).0, Some(ChromeRequest::Move));
        // 超过 500 ms 或移出 ±2 px 都不算双击。
        assert_eq!(c.pointer_down(p, L, 2100).0, Some(ChromeRequest::Move));
        assert_eq!(c.pointer_down(Point::new(310.0, -14.0), L, 2200).0, Some(ChromeRequest::Move));
    }

    #[test]
    fn buttons_fire_on_release_over_same_button() {
        let mut c = chrome();
        let close = Point::new(780.0, -14.0);
        let max = Point::new(735.0, -14.0);
        assert_eq!(c.pointer_down(close, L, 0), (None, true));
        assert_eq!(c.pointer_up(close, L).0, Some(ChromeRequest::Close));
        c.pointer_down(close, L, 10);
        assert_eq!(c.pointer_up(max, L).0, None, "按下关闭、在最大化上松开 → 不执行");
        c.pointer_down(max, L, 20);
        assert_eq!(c.pointer_up(max, L).0, Some(ChromeRequest::ToggleMaximize));
        c.pointer_down(Point::new(690.0, -14.0), L, 30);
        assert!(c.pointer_leave());
        assert_eq!(c.pointer_up(Point::new(690.0, -14.0), L).0, None, "拖出表面再回来松开 → 不执行");
    }

    #[test]
    fn edges_resize_and_right_click_opens_window_menu() {
        let mut c = chrome();
        assert_eq!(c.pointer_down(Point::new(805.0, 605.0), L, 0).0, Some(ChromeRequest::Resize(ResizeEdge::BottomRight)));
        let p = Point::new(200.0, -10.0);
        assert_eq!(c.pointer_down(p, ChromePointer::Right, 0).0, Some(ChromeRequest::WindowMenu(p)));
        assert_eq!(c.pointer_down(p, ChromePointer::Middle, 0).0, None);
    }

    #[test]
    fn only_button_hover_changes_request_repaint() {
        let mut c = chrome();
        assert!(!c.pointer_motion(Point::new(300.0, -14.0)));
        assert!(c.pointer_motion(Point::new(780.0, -14.0)));
        assert!(!c.pointer_motion(Point::new(781.0, -14.0)));
        assert!(c.pointer_motion(Point::new(-5.0, 300.0)));
        assert_eq!(c.hover(), Some(ChromeHit::Edge(ResizeEdge::Left)));
    }

    fn fills(scene: &Scene) -> Vec<(Rect, Color)> {
        scene.commands.iter().filter_map(|c| match c {
            SceneCommand::FillRect { rect, color, .. } => Some((*rect, *color)),
            _ => None,
        }).collect()
    }

    #[test]
    fn close_hover_uses_error_fill_and_inactive_drops_accent_line() {
        let theme = MetroTheme::ether_light();
        let mut c = chrome();
        c.pointer_motion(Point::new(780.0, -14.0));
        let mut scene = Scene::default();
        c.paint(&theme, &mut scene);
        let f = fills(&scene);
        let close = c.layout().close;
        assert!(f.contains(&(close, theme.status.error_fill.with_alpha(1.0))));
        let accent = theme.colors.primary.with_alpha(1.0);
        assert!(f.iter().any(|(_, col)| *col == accent), "激活态有顶边定位线");
        c.activated = false;
        let mut scene = Scene::default();
        c.paint(&theme, &mut scene);
        assert!(!fills(&scene).iter().any(|(_, col)| *col == accent), "失焦不画定位线");
    }

    #[test]
    fn title_is_one_line_label_left_of_buttons() {
        let c = chrome();
        let mut scene = Scene::default();
        c.paint(&MetroTheme::ether_light(), &mut scene);
        let text = scene.commands.iter().find_map(|cmd| match cmd {
            SceneCommand::Text { content, rect, wrap, .. } => Some((content.clone(), *rect, *wrap)),
            _ => None,
        });
        let (content, rect, wrap) = text.expect("应画标题");
        assert_eq!(content, "文档 — 编辑器");
        assert!(!wrap);
        assert!(rect.right() <= c.layout().minimize.origin.x);
    }

    #[test]
    fn border_snaps_to_whole_physical_pixel_at_quarter_scales() {
        let mut c = chrome();
        c.scale = 1.25;
        // 1 pt × 1.25 = 1.25 px → round 1 px（max(1)）；1.75 → round 2 px。落整物理像素。
        assert!((c.layout().border * 1.25 - 1.0).abs() < 1e-5);
        c.scale = 1.75;
        assert!((c.layout().border * 1.75 - 2.0).abs() < 1e-5);
    }

    #[test]
    fn empty_title_draws_no_text() {
        let c = ClientChrome::new("", 800.0, 600.0, 1.0);
        let mut scene = Scene::default();
        c.paint(&MetroTheme::ether_light(), &mut scene);
        assert!(
            scene.commands.iter().all(|cmd| !matches!(cmd, SceneCommand::Text { .. })),
            "空标题不得发 Text 命令"
        );
    }

    #[test]
    fn narrow_window_drops_buttons_that_do_not_fit() {
        // 内容宽 100 < 3×44：minimize 放不下丢弃，maximize / close 保留且不越出几何。
        let c = ClientChrome::new("窄", 100.0, 80.0, 1.0);
        let l = c.layout();
        assert_eq!(l.minimize, Rect::new(0.0, 0.0, 0.0, 0.0), "放不下 → 丢弃（零矩形）");
        assert_eq!(l.maximize, Rect::new(13.0, -28.0, 44.0, 28.0));
        assert_eq!(l.close, Rect::new(57.0, -28.0, 44.0, 28.0));
        assert_eq!(c.hit(Point::new(78.0, -14.0)), Some(ChromeHit::Button(ChromeButton::Close)));
        assert_eq!(c.hit(Point::new(0.0, -14.0)), Some(ChromeHit::Caption), "丢弃区归标题栏");
        // 内容宽 40 < 1×44：三个全丢。
        let tiny = ClientChrome::new("极窄", 40.0, 40.0, 1.0);
        let lt = tiny.layout();
        assert_eq!(
            (lt.close.size.width, lt.maximize.size.width, lt.minimize.size.width),
            (0.0, 0.0, 0.0)
        );
        // 画不 panic，且一切填充都落在几何内（含丢弃按钮零矩形不产生填充）。
        let mut scene = Scene::default();
        c.paint(&MetroTheme::ether_light(), &mut scene);
        tiny.paint(&MetroTheme::ether_light(), &mut scene);
        let g = l.geometry;
        for (r, _) in fills(&scene) {
            assert!(
                r.origin.x >= g.origin.x - 1e-4 && r.right() <= g.right() + 1e-4
                    && r.origin.y >= g.origin.y - 1e-4 && r.bottom() <= g.bottom() + 1e-4,
                "越界：{r:?} 在 {g:?}"
            );
        }
    }

    #[test]
    fn pointer_leave_then_repress_does_not_keep_stale_press() {
        let theme = MetroTheme::ether_light();
        let mut c = chrome();
        let close = Point::new(780.0, -14.0);
        let max = Point::new(735.0, -14.0);
        c.pointer_down(close, L, 0);
        assert!(c.pointer_leave());
        // 离开后外观无按下态：关闭键没有红底（close_hot 需 hover/pressed）。
        let mut scene = Scene::default();
        c.paint(&theme, &mut scene);
        let close_r = c.layout().close;
        assert!(!fills(&scene).contains(&(close_r, theme.status.error_fill.with_alpha(1.0))));
        // 旧按下不残留：离开后按别处按钮、在同处松开 → 只执行新按下。
        c.pointer_down(max, L, 10);
        assert_eq!(c.pointer_up(max, L).0, Some(ChromeRequest::ToggleMaximize));
        // 新一轮 close 按下/松开照常工作。
        assert_eq!(c.pointer_down(close, L, 20), (None, true));
        assert_eq!(c.pointer_up(close, L).0, Some(ChromeRequest::Close));
    }

    // ── 快照（#[ignore]，显式跑）：CpuRenderer 真光栅出 PNG，供调度者亲自看图。 ────────

    fn snapshot_engine() -> Option<kanesumi_canvas::text::TextEngine> {
        // 与 context_menu.rs 测试同序：环境变量优先，Windows 雅黑 / Linux DejaVu 兜底。
        if let Ok(p) = std::env::var("KANESUMI_TEST_FONT") {
            return kanesumi_canvas::text::TextEngine::load(p).ok();
        }
        for p in [
            "C:/Windows/Fonts/msyh.ttc",
            "C:/Windows/Fonts/segoeui.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ] {
            if let Ok(e) = kanesumi_canvas::text::TextEngine::load(p) {
                return Some(e);
            }
        }
        None
    }

    /// 快照输出目录（持久路径，不用系统临时目录）：环境变量 → CARGO_TARGET_DIR → target。
    fn snapshot_dir() -> std::path::PathBuf {
        if let Ok(d) = std::env::var("KANESUMI_CHROME_SNAPSHOT_DIR") {
            return std::path::PathBuf::from(d);
        }
        std::env::var_os("CARGO_TARGET_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("target"))
            .join("chrome-snapshots")
    }

    /// 外框画在「框架空间」（原点 = 内容左上，标题栏在负 y）；快照画布原点取外框 extent
    /// 左上，这里把命令平移进画布空间。外框只发 FillRect / Text / Triangle，其余变体一并
    /// 覆盖以防后续绘制用到。
    fn offset_cmd(cmd: SceneCommand, dx: f32, dy: f32) -> SceneCommand {
        let t = |r: Rect| Rect::new(r.origin.x + dx, r.origin.y + dy, r.size.width, r.size.height);
        let p = |q: Point| Point::new(q.x + dx, q.y + dy);
        match cmd {
            SceneCommand::FillRect { color, rect, corner_radius } => {
                SceneCommand::FillRect { color, rect: t(rect), corner_radius }
            }
            SceneCommand::StrokeRect { color, rect, thickness, corner_radius } => {
                SceneCommand::StrokeRect { color, rect: t(rect), thickness, corner_radius }
            }
            SceneCommand::Text { content, rect, color, style, align, wrap, max_lines, overflow } => {
                SceneCommand::Text { content, rect: t(rect), color, style, align, wrap, max_lines, overflow }
            }
            SceneCommand::RichText { runs, rect, align, wrap, max_lines, overflow } => {
                SceneCommand::RichText { runs: runs.clone(), rect: t(rect), align, wrap, max_lines, overflow }
            }
            SceneCommand::Arc { center, radius, thickness, color, start_deg, end_deg } => {
                SceneCommand::Arc { center: p(center), radius, thickness, color, start_deg, end_deg }
            }
            SceneCommand::PushClip { rect } => SceneCommand::PushClip { rect: t(rect) },
            SceneCommand::PopClip => SceneCommand::PopClip,
            SceneCommand::Image { rgba, width, height, rect, tint, opacity } => {
                SceneCommand::Image { rgba, width, height, rect: t(rect), tint, opacity }
            }
            SceneCommand::Triangle { p0, p1, p2, color } => {
                SceneCommand::Triangle { p0: p(p0), p1: p(p1), p2: p(p2), color }
            }
            // 枚举 `#[non_exhaustive]`：新增无几何命令原样透传。
            other => other,
        }
    }

    #[test]
    #[ignore]
    fn chrome_snapshots() {
        let engine = snapshot_engine().expect("快照需要字体引擎（KANESUMI_TEST_FONT 或系统字体）");
        let dir = snapshot_dir();
        std::fs::create_dir_all(&dir).expect("建快照目录失败");
        let light = MetroTheme::ether_light();
        let dark = MetroTheme::ether_dark();
        let mut written = 0usize;
        for (tn, theme) in [("light", &light), ("dark", &dark)] {
            for (an, act) in [("active", true), ("inactive", false)] {
                for state in ["normal", "close_hover", "maximized"] {
                    for scale in [1.0f32, 2.0] {
                        let mut c = ClientChrome::new("文档 — 编辑器", 800.0, 600.0, scale);
                        c.activated = act;
                        match state {
                            "maximized" => c.maximized = true,
                            "close_hover" => {
                                let cr = c.layout().close;
                                c.pointer_motion(Point::new(cr.origin.x + 10.0, -14.0));
                            }
                            _ => {}
                        }
                        let mut scene = Scene::default();
                        c.paint(theme, &mut scene);
                        let ext = c.layout().extent;
                        let mut canvas = Scene::default();
                        for cmd in scene.commands {
                            canvas.commands.push(offset_cmd(cmd, -ext.origin.x, -ext.origin.y));
                        }
                        let mut cpu = crate::cpu_raster::CpuRenderer::new(ext.size.width, ext.size.height, scale);
                        let rgba = cpu.render(&engine, &canvas, None).to_vec();
                        let (w, h) = cpu.physical_size();
                        let pixmap = resvg::tiny_skia::Pixmap::from_vec(
                            rgba,
                            resvg::tiny_skia::IntSize::from_wh(w, h).expect("尺寸为零"),
                        )
                        .expect("像素缓冲尺寸不符");
                        let out = dir.join(format!("{tn}-{an}-{state}-{}x.png", scale as u32));
                        pixmap.save_png(&out).expect("写 PNG 失败");
                        written += 1;
                    }
                }
            }
        }
        assert_eq!(written, 24, "浅深 × 激活 × 三态 × 两倍率 = 24 张");
        println!("chrome 快照 {} 张 → {}", written, dir.display());
    }
}
