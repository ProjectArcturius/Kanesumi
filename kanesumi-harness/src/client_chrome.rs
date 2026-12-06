// client_chrome.rs —— 客户端自绘窗口外框（CSD 后备）。参 docs/THIRD_PARTY_PLAN.md §Ⅲ P0-①。
//
// 缘起：外壳一律请求服务端装饰；GNOME（mutter）不提供 SSD，Kanesumi 窗口在那里没有标题栏、
// 拖不动、不能缩放。本模块是与平台无关的外框模型：几何、命中、指针状态机与绘制。
// Wayland 接线（主表面整窗、xdg_toplevel.move / resize）在 platform 侧，本文件不碰协议。
//
// 外观与 Ether 合成器的 SSD 同源（`kanesumi_controls::MetroSsdChrome` 的度量 +
// Ether `compositor/src/wm/ssd.rs` 的配色规则），裁定 §258「不可换窗口外观」：
// 同一个 Kanesumi 应用在 Ether 与别的桌面上长一个样。
//
// 坐标：一律「主表面空间」—— 原点 = 整窗左上角，**主表面就是整窗**（tp-a2d：
// tp-a2c §3 实测合成器按主表面尺寸记账，外框画在表面之外则窗口盒不含标题栏）。
// 标题栏占 y ∈ [0, 标题栏高)，内容区从 (边线, 标题栏高) 开始，缩放热区收在框内。
// 内容坐标（元素树 / 弹层 / IME / 无障碍的坐标系）↔ 主表面坐标的换算只经本文件的
// `ChromeInsets`，各处不得再硬编码 28 或 1。
//
// tb-1「内容延伸进标题栏」：`extended` 时内容区从外框内缘顶边开始，标题栏底与标题
// 文字不画，只留三枚按钮叠在内容上；拖动区 = 应用声明的 `title_bar()` 元素矩形
// （`title_bar` 字段，主表面空间），其内的交互元素由外壳问树后让给应用（`resolve_hit`）。

use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_controls::{MetroSsdChrome, SsdChromeMetrics};
use kanesumi_core::typography::{FontWeight, TextStyle, TextVAlign};
use kanesumi_core::{Color, MetroTheme, Point, Rect, Size};

use crate::app::TitleBarInsets;

/// 缩放热区宽（逻辑 pt）。主表面 = 整窗后热区只能收在框内（tp-a2d §设计 1：框外热区在
/// wlroots 上不闭合），所以它是窗口四边内侧的透明抓取带，也是内容区最外圈 8 pt 的命中代价。
/// 8 pt 取自 GTK4 CSD 阴影区的可抓宽度量级；临时值，登记 `CANON_VS_TEMPORARY` T28，
/// 真机三桌面验收后再定。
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
    /// 标题栏右键：请求合成器的窗口菜单（`xdg_toplevel.show_window_menu`），坐标为主表面空间。
    WindowMenu(Point),
}

/// 指针按键（外框只区分这三种）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChromePointer {
    Left,
    Right,
    Middle,
}

/// 外框各部件在主表面空间的矩形（原点 = 整窗左上角）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ChromeLayout {
    pub titlebar: Rect,
    pub minimize: Rect,
    pub maximize: Rect,
    pub close: Rect,
    /// 内容区（元素树 / 弹层 / IME / 无障碍的坐标系原点）。
    pub content: Rect,
    /// 整窗矩形，原点恒为 (0,0)：它就是 `set_window_geometry` 的值（tp-a2d §设计 1）。
    pub geometry: Rect,
    /// 标题可用右界（最左可见按钮左缘 − 右留白；无可见按钮时为几何右缘 − 右留白）。
    pub title_right: f32,
    /// 外框覆盖的外接矩形（= `geometry`；热区已收进框内，不再外扩）。
    pub extent: Rect,
    /// 边线粗（逻辑 pt，已按倍率对齐到整物理像素）。
    pub border: f32,
    /// 缩放热区宽（框内侧的抓取带；最大化 / 全屏时为 0）。
    pub margin: f32,
}

/// 主表面坐标 ↔ 内容坐标的唯一换算：内容区在整窗里的内缩量。
///
/// 所有消费方（指针 / 滚轮命中、IME 光标矩形、xdg_popup 锚点、无障碍 bounds、
/// 合成图层位置、拖放落点、show_window_menu、move / resize 起点）都经这里换算；
/// 坐标系里不得再出现写死的 28 或 1（tp-a2d §设计 3）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct ChromeInsets {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl ChromeInsets {
    /// 服务端装饰 / 全屏：内容占满整窗，换算恒等（SSD 路径逐像素不变，tp-a2d §设计 4）。
    pub(crate) const ZERO: Self = Self {
        left: 0.0,
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
    };

    /// 整窗尺寸 → 内容尺寸（负值夹到 0：极窄窗口不能让内容为负）。
    pub(crate) fn content_size(self, window: Size) -> Size {
        Size::new(
            (window.width - self.left - self.right).max(0.0),
            (window.height - self.top - self.bottom).max(0.0),
        )
    }

    /// 内容尺寸 → 整窗尺寸（`content_size` 的逆运算；往返不漂移）。
    pub(crate) fn window_size(self, content: Size) -> Size {
        Size::new(
            (content.width + self.left + self.right).max(1.0),
            (content.height + self.top + self.bottom).max(1.0),
        )
    }

    pub(crate) fn content_origin(self) -> Point {
        Point::new(self.left, self.top)
    }

    /// 主表面坐标 → 内容坐标（指针 / 拖放 / 命中）。
    pub(crate) fn to_content(self, p: Point) -> Point {
        Point::new(p.x - self.left, p.y - self.top)
    }

    /// 内容坐标 → 主表面坐标（IME 光标、弹层锚点、图层位置）。
    pub(crate) fn to_window_point(self, p: Point) -> Point {
        Point::new(p.x + self.left, p.y + self.top)
    }

    pub(crate) fn to_window_rect(self, r: Rect) -> Rect {
        Rect::new(
            r.origin.x + self.left,
            r.origin.y + self.top,
            r.size.width,
            r.size.height,
        )
    }
}

/// 客户端外框。持窗口状态与指针状态；方法不做 I/O。
#[derive(Debug, Clone)]
pub(crate) struct ClientChrome {
    metrics: SsdChromeMetrics,
    /// 主表面（整窗）逻辑尺寸 = configure 尺寸。
    pub window_w: f32,
    pub window_h: f32,
    pub scale: f32,
    pub title: String,
    pub activated: bool,
    pub maximized: bool,
    /// 全屏：外框整体不画、不命中。
    pub fullscreen: bool,
    /// 内容延伸进标题栏（tb-1）。**来源只在外壳一处判定**（`sync_chrome`：CSD + 应用请求；
    /// tb-2 的合成器协议延伸在同一处写它），本类型只消费结果。
    pub extended: bool,
    /// 应用声明的标题栏元素矩形（主表面空间，`TreeApp::title_bar`）。
    ///
    /// `None` = 应用没声明：延伸时退回「顶部条整幅可拖」，否则窗口挪不动。元素树每帧
    /// 布局后矩形可能变（切页），外壳在指针事件前刷新它，不等 configure。
    pub title_bar: Option<Rect>,
    hover: Option<ChromeHit>,
    pressed: Option<ChromeButton>,
    /// 上一次标题栏左键按下（毫秒时间戳 + 位置），判双击。
    last_caption_down: Option<(u32, Point)>,
}

impl ClientChrome {
    pub(crate) fn new(title: impl Into<String>, window_w: f32, window_h: f32, scale: f32) -> Self {
        Self::with_metrics(SsdChromeMetrics::default(), title, window_w, window_h, scale)
    }

    /// 指定外框几何（来自 `AppearancePack::window`）。参 docs/APPEARANCE.md §二。
    pub(crate) fn with_metrics(
        metrics: SsdChromeMetrics,
        title: impl Into<String>,
        window_w: f32,
        window_h: f32,
        scale: f32,
    ) -> Self {
        Self {
            metrics,
            window_w,
            window_h,
            scale: if scale.is_finite() && scale > 0.0 { scale } else { 1.0 },
            title: title.into(),
            activated: true,
            maximized: false,
            fullscreen: false,
            extended: false,
            title_bar: None,
            hover: None,
            pressed: None,
            last_caption_down: None,
        }
    }

    /// 运行时换外观包：几何不同才更新并按新内缩重排。返回是否真的换了。
    ///
    /// 内缩由 [`Self::insets`] 现算，`sync_chrome` 在本调用之后重算内容尺寸与窗口几何；
    /// 指针悬停 / 按下状态保留（旧命中矩形可能已失效，下一次 `pointer_motion` 会重算）。
    pub(crate) fn set_metrics(&mut self, metrics: SsdChromeMetrics) -> bool {
        if self.metrics == metrics {
            return false;
        }
        self.metrics = metrics;
        true
    }

    /// 主表面逻辑尺寸。
    pub(crate) fn window_size(&self) -> Size {
        Size::new(self.window_w.max(0.0), self.window_h.max(0.0))
    }

    /// 内容区在整窗里的内缩量（坐标换算的唯一来源）。
    pub(crate) fn insets(&self) -> ChromeInsets {
        if self.fullscreen {
            return ChromeInsets::ZERO;
        }
        let l = self.layout();
        ChromeInsets {
            left: l.content.origin.x.max(0.0),
            top: l.content.origin.y.max(0.0),
            right: (self.window_w - l.content.right()).max(0.0),
            bottom: (self.window_h - l.content.bottom()).max(0.0),
        }
    }

    /// 内容区矩形（主表面空间）。
    pub(crate) fn content_rect(&self) -> Rect {
        self.layout().content
    }

    /// 主表面坐标 → 内容坐标。
    pub(crate) fn window_to_content(&self, p: Point) -> Point {
        self.insets().to_content(p)
    }

    /// 内容坐标 → 主表面坐标。
    pub(crate) fn content_to_window(&self, p: Point) -> Point {
        self.insets().to_window_point(p)
    }

    /// 内容矩形 → 主表面矩形（IME 光标 / 弹层锚点 / a11y bounds）。
    pub(crate) fn content_rect_to_window(&self, r: Rect) -> Rect {
        self.insets().to_window_rect(r)
    }

    /// 标题栏高（全屏为 0）。
    pub(crate) fn titlebar_height(&self) -> f32 {
        if self.fullscreen { 0.0 } else { self.metrics.titlebar_h }
    }

    pub(crate) fn layout(&self) -> ChromeLayout {
        let (w, h) = (self.window_w.max(0.0), self.window_h.max(0.0));
        if self.fullscreen {
            let r = Rect::new(0.0, 0.0, w, h);
            let z = Rect::new(0.0, 0.0, 0.0, 0.0);
            return ChromeLayout { titlebar: z, minimize: z, maximize: z, close: z, content: r, geometry: r, extent: r, title_right: 0.0, border: 0.0, margin: 0.0 };
        }
        // 外框按外观包的 `border` 重绘：与合成器 `border_thickness` 同一取整。
        let (border_px, _) = MetroSsdChrome::with_metrics(self.metrics).border_thickness(self.scale as f64);
        let border = if self.maximized { 0.0 } else { border_px as f32 / self.scale };
        let margin = if self.maximized { 0.0 } else { RESIZE_MARGIN };
        let tb = self.metrics.titlebar_h;
        // 内容区 = 整窗按外框内缩；最大化去左右下边线但保留标题栏，全屏上面已整体去掉。
        // 延伸时内容顶到外框内缘（不再减标题栏高），标题栏区域成为内容之上的一层。
        let content_top = if self.extended { border } else { tb };
        let content = Rect::new(
            border,
            content_top,
            (w - 2.0 * border).max(0.0),
            (h - content_top - border).max(0.0),
        );
        let titlebar = Rect::new(0.0, 0.0, w, tb);
        let geometry = Rect::new(0.0, 0.0, w, h);
        // 极窄窗口（内容宽 < 3 个按钮）：整排放不下 → 从最左开始丢（minimize → maximize →
        // close），右对齐、不越出窗口；Win10 窄窗口同语义（只剩关闭键）。全放不下时一个
        // 都不画（窗口仍可经标题栏右键窗口菜单 / Alt+F4 关闭）。丢弃的按钮记零矩形。
        let right = (w - border).max(0.0);
        let left = border.min(right);
        let bw = self.metrics.btn_w;
        let bh = self.metrics.btn_h;
        let mut close = Rect::new(right - bw, 0.0, bw, bh);
        let mut maximize = Rect::new(right - 2.0 * bw, 0.0, bw, bh);
        let mut minimize = Rect::new(right - 3.0 * bw, 0.0, bw, bh);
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
            .map_or(right - self.metrics.right_pad, |r| r.origin.x - self.metrics.right_pad);
        ChromeLayout {
            titlebar,
            close,
            maximize,
            minimize,
            content,
            extent: geometry,
            geometry,
            title_right,
            border,
            margin,
        }
    }

    /// 主表面空间命中。内容区返回 None —— 那里归应用。
    pub(crate) fn hit(&self, p: Point) -> Option<ChromeHit> {
        if self.fullscreen {
            return None;
        }
        let l = self.layout();
        for (rect, btn) in [(l.close, ChromeButton::Close), (l.maximize, ChromeButton::Maximize), (l.minimize, ChromeButton::Minimize)] {
            if rect.size.width > 0.0 && rect.contains(p) {
                return Some(ChromeHit::Button(btn));
            }
        }
        let g = l.geometry;
        if p.x < g.origin.x || p.x >= g.right() || p.y < g.origin.y || p.y >= g.bottom() {
            return None;
        }
        // 缩放带在框内侧：热区不能伸出主表面（合成器只把表面内的指针事件交给客户端）。
        if l.margin > 0.0 && edges_hit(g, l.margin, p) {
            return Some(ChromeHit::Edge(edge_at(g, l.margin, p)));
        }
        // 拖动区：延伸时 = `title_bar()` 元素矩形（应用声明的拖动区），未声明时退回
        // 顶部条整幅（否则窗口挪不动）；未延伸时整条标题栏都是拖动区。
        let caption = match (self.extended, self.title_bar) {
            (true, Some(rect)) => rect.contains(p),
            _ => l.titlebar.contains(p),
        };
        if caption {
            return Some(ChromeHit::Caption);
        }
        None
    }

    /// 系统标题栏覆盖区（tb-1，对应 WinUI `CoreApplicationViewTitleBar`）。
    ///
    /// `right` 取**实际可见**按钮的总宽：窄窗口丢按钮（参 `layout`）时随之收窄，
    /// 应用不必自己猜；全屏按钮隐藏 → 0。未延伸时左右覆盖为 0（内容不在系统层下）。
    pub(crate) fn title_bar_insets(&self) -> TitleBarInsets {
        let height = self.metrics.titlebar_h;
        if self.fullscreen {
            return TitleBarInsets {
                left: 0.0,
                right: 0.0,
                height,
                extended: self.extended,
            };
        }
        let l = self.layout();
        if !self.extended {
            return TitleBarInsets::not_extended(height);
        }
        let right = [l.minimize, l.maximize, l.close]
            .iter()
            .map(|r| r.size.width)
            .sum();
        TitleBarInsets {
            left: l.content.origin.x.max(0.0),
            right,
            height,
            extended: true,
        }
    }
}

/// 命中顺序的最后一环（tb-1）：外框几何命中 × 应用命中 → 最终归属。
///
/// 顺序：标题按钮 > 缩放边 > 应用元素树（交互元素） > `title_bar()` 矩形内空白 = 拖动。
/// 按钮与缩放边是系统层，应用元素盖不住（与 WinUI 2 同：交互控件只盖拖动区）；只有
/// 落进拖动区的**空白**才由应用交互元素接管。`app_interactive` 由外壳问树得到
/// （`Tree::interactive_at`），本函数保持纯计算，tb-2 的合成器协议延伸复用同一判定。
pub(crate) fn resolve_hit(hit: Option<ChromeHit>, app_interactive: bool) -> Option<ChromeHit> {
    match hit {
        Some(ChromeHit::Caption) if app_interactive => None,
        other => other,
    }
}

/// 点是否落在窗口内侧的缩放带里（四边各 `m` 宽）。
fn edges_hit(g: Rect, m: f32, p: Point) -> bool {
    p.x < g.origin.x + m || p.x >= g.right() - m || p.y < g.origin.y + m || p.y >= g.bottom() - m
}

/// 边线 / 热区上一点 → 缩放方向。`g` = 整窗矩形，`m` = 框内侧抓取带宽。
/// 先判点落在哪几条边上，再按「沿边 `CORNER_REACH` 内算角」把单边扩成斜向。
fn edge_at(g: Rect, m: f32, p: Point) -> ResizeEdge {
    let mut left = p.x < g.origin.x + m;
    let mut right = p.x >= g.right() - m;
    let mut top = p.y < g.origin.y + m;
    let mut bottom = p.y >= g.bottom() - m;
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

    /// 是否有按钮处于按下态（松开时判断这次释放归不归外框）。
    pub(crate) fn pressed(&self) -> Option<ChromeButton> {
        self.pressed
    }

    /// 指针移动。返回 true = 外观变了，需要重画外框。
    ///
    /// `app_interactive` = 该点是否命中应用元素树上的交互元素（外壳问树得到，仅延伸时
    /// 有意义）：为 true 时拖动区让给应用，外框不再自称悬停。
    pub(crate) fn pointer_motion(&mut self, p: Point, app_interactive: bool) -> bool {
        let hit = resolve_hit(self.hit(p), app_interactive);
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
    ///
    /// `app_interactive` 语义同 [`Self::pointer_motion`]：拖动区的交互元素归应用，
    /// 外壳不在这里发起 `move`。
    pub(crate) fn pointer_down(
        &mut self,
        p: Point,
        button: ChromePointer,
        time_ms: u32,
        app_interactive: bool,
    ) -> (Option<ChromeRequest>, bool) {
        let Some(hit) = resolve_hit(self.hit(p), app_interactive) else { return (None, false) };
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
    /// 在主表面空间画整个外框（标题栏 + 按钮 + 标题 + 边线 + 激活定位线）。热区透明不画。
    /// 外框与内容画在同一块主表面缓冲区里（tp-a2d：不再用子表面）。
    /// 配色规则逐条对应 Ether `compositor/src/wm/ssd.rs` `titlebar_fills` / `border_fills`。
    pub(crate) fn paint(&self, theme: &MetroTheme, scene: &mut Scene) {
        if self.fullscreen {
            return;
        }
        let l = self.layout();
        let c = &theme.colors;
        let chrome = MetroSsdChrome::with_metrics(self.metrics);
        let bar = c.surface.with_alpha(1.0);
        // 失焦：普通标题栏按「与标题栏底混合」变淡；延伸时按钮底透明，混合色会变成不透明
        // 的一块，压在任意内容上都不像淡出 —— 改为直接降 alpha（同一 INACTIVE_ALPHA 规则）。
        let fg = if self.activated {
            c.on_surface
        } else if self.extended {
            c.on_surface.with_alpha(INACTIVE_ALPHA)
        } else {
            chrome.over(bar, c.on_surface, INACTIVE_ALPHA)
        };
        // 延伸时标题栏区域是应用内容：不画标题栏底、不画标题文字，只留按钮与红色关闭键。
        if !self.extended {
            scene.fill_rect(bar, l.titlebar);
        }
        for (rect, btn) in [(l.minimize, ChromeButton::Minimize), (l.maximize, ChromeButton::Maximize), (l.close, ChromeButton::Close)] {
            if rect.size.width <= 0.0 || rect.size.height <= 0.0 {
                continue; // 极窄窗口被丢弃的按钮（零矩形）。
            }
            let pressed = self.pressed == Some(btn);
            let hovered = self.hover == Some(ChromeHit::Button(btn));
            let close_hot = btn == ChromeButton::Close && (pressed || hovered);
            let fill = if close_hot {
                Some(theme.status.error_fill.with_alpha(1.0))
            } else if pressed {
                Some(chrome.over(bar, c.on_surface, PRESS_ALPHA))
            } else if hovered {
                Some(chrome.over(bar, c.on_surface, HOVER_ALPHA))
            } else if self.extended {
                // 延伸：按钮常态底透明（内容透上来），只画符号。
                None
            } else {
                Some(bar)
            };
            if let Some(fill) = fill
                && fill != bar
            {
                scene.fill_rect(fill, rect);
            }
            // 关闭键在红底上用白符号（ssd.rs `button_icon` 的 close_icon_white）。
            let ink = if close_hot { Color::new(1.0, 1.0, 1.0, 1.0) } else { fg };
            self.paint_symbol(scene, btn, rect, ink);
        }
        let title_x = l.titlebar.origin.x + self.metrics.title_pad_left;
        if !self.extended && !self.title.is_empty() && l.title_right > title_x {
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
        // 32 格坐标 → 主表面空间（÷2 再平移）。SVG 笔画以路径为中线，故外缘 = 路径 ± t/2。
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
    fn layout_puts_titlebar_inside_window_and_buttons_on_the_right() {
        let l = chrome().layout();
        assert_eq!(l.border, 1.0);
        assert_eq!(l.titlebar, Rect::new(0.0, 0.0, 800.0, 28.0));
        assert_eq!(l.content, Rect::new(1.0, 28.0, 798.0, 571.0));
        assert_eq!(l.close, Rect::new(799.0 - 44.0, 0.0, 44.0, 28.0));
        assert_eq!(l.minimize.origin.x, 799.0 - 132.0);
        assert_eq!(l.geometry, Rect::new(0.0, 0.0, 800.0, 600.0));
        assert_eq!(l.extent, l.geometry, "热区收在框内，外接矩形就是整窗");
    }

    #[test]
    fn insets_round_trip_between_window_and_content() {
        let c = chrome();
        let insets = c.insets();
        assert_eq!((insets.left, insets.top, insets.right, insets.bottom), (1.0, 28.0, 1.0, 1.0));
        let content = insets.content_size(c.window_size());
        assert_eq!(content, c.content_rect().size);
        assert_eq!(insets.window_size(content), c.window_size());
        // 点 / 矩形往返不漂移。
        let p = Point::new(300.0, 200.0);
        assert_eq!(insets.to_window_point(insets.to_content(p)), p);
        let r = Rect::new(16.0, 20.0, 100.0, 40.0);
        assert_eq!(insets.to_window_rect(r), Rect::new(17.0, 48.0, 100.0, 40.0));
        assert_eq!(c.window_to_content(Point::new(17.0, 48.0)), Point::new(16.0, 20.0));
    }

    #[test]
    fn appearance_metrics_drive_insets() {
        use kanesumi_core::AppearancePack;
        let win10 = SsdChromeMetrics::from_window(&AppearancePack::win10().window);
        let win11 = SsdChromeMetrics::from_window(&AppearancePack::win11().window);
        let c10 = ClientChrome::with_metrics(win10, "t", 800.0, 600.0, 1.0);
        let c11 = ClientChrome::with_metrics(win11, "t", 800.0, 600.0, 1.0);
        assert_eq!(c10.insets().top, 28.0);
        assert_eq!(c11.insets().top, 32.0);
        assert_eq!(c11.layout().titlebar.size.height, 32.0);
        assert_eq!(c10.layout().border, 1.0);
        assert_eq!(c11.layout().border, 0.0);
    }

    /// tb-1：延伸时内容从外框内缘顶边开始（Win10 边框 1），三按钮仍在右上角。
    #[test]
    fn extended_content_starts_at_top() {
        let mut c = chrome();
        c.extended = true;
        let l = c.layout();
        assert_eq!(l.content, Rect::new(1.0, 1.0, 798.0, 598.0), "不再减标题栏高");
        assert_eq!(c.insets().top, 1.0, "内容坐标 = 外框内缘");
        assert_eq!(l.close, Rect::new(755.0, 0.0, 44.0, 28.0));
        assert_eq!(l.maximize, Rect::new(711.0, 0.0, 44.0, 28.0));
        assert_eq!(l.minimize, Rect::new(667.0, 0.0, 44.0, 28.0));
    }

    /// tb-1：拖动区 = 应用声明的 `title_bar()` 矩形；矩形外是普通内容，不给 Caption。
    #[test]
    fn title_bar_blank_area_is_caption() {
        let mut c = chrome();
        c.extended = true;
        // 元素树标题栏行：x ∈ [200, 650)，高 28（主表面空间，外壳按内缩换算后写入）。
        // 右界停在按钮群（667 起）左侧，避免落进最小化键 —— 按钮优先是另一条测试。
        c.title_bar = Some(Rect::new(200.0, 0.0, 450.0, 28.0));
        assert_eq!(c.hit(Point::new(300.0, 14.0)), Some(ChromeHit::Caption), "矩形内空白 = 拖动");
        assert_eq!(c.hit(Point::new(200.0, 14.0)), Some(ChromeHit::Caption), "左闭");
        assert_eq!(c.hit(Point::new(649.0, 14.0)), Some(ChromeHit::Caption), "右开");
        assert_eq!(c.hit(Point::new(100.0, 14.0)), None, "侧栏贴顶区归应用");
        assert_eq!(c.hit(Point::new(650.0, 14.0)), None);
        // 未声明标题栏元素：退回顶部条整幅可拖，否则窗口挪不动。
        c.title_bar = None;
        assert_eq!(c.hit(Point::new(100.0, 14.0)), Some(ChromeHit::Caption));
    }

    /// tb-1：拖动区里的交互元素（返回键 / 搜索框）归应用，空白才落拖动。
    #[test]
    fn interactive_child_in_title_bar_gets_input() {
        let mut c = chrome();
        c.extended = true;
        c.title_bar = Some(Rect::new(200.0, 0.0, 500.0, 28.0));
        let p = Point::new(260.0, 14.0);
        assert_eq!(c.hit(p), Some(ChromeHit::Caption), "几何上在拖动区");
        assert_eq!(resolve_hit(c.hit(p), true), None, "命中交互元素 → 应用收输入");
        assert_eq!(resolve_hit(c.hit(p), false), Some(ChromeHit::Caption));
        // 按下也不发起 move：应用自己处理这次点击。
        assert_eq!(c.pointer_down(p, L, 0, true), (None, false));
        assert_eq!(c.pointer_down(p, L, 10, false).0, Some(ChromeRequest::Move));
    }

    /// tb-1：标题按钮盖住拖动区，应用元素再好也抢不到系统按钮。
    #[test]
    fn caption_buttons_win_over_app() {
        let mut c = chrome();
        c.extended = true;
        c.title_bar = Some(Rect::new(0.0, 0.0, 800.0, 28.0));
        let close = c.layout().close;
        let p = Point::new(close.origin.x + 10.0, 14.0);
        assert_eq!(c.hit(p), Some(ChromeHit::Button(ChromeButton::Close)));
        assert_eq!(resolve_hit(c.hit(p), true), Some(ChromeHit::Button(ChromeButton::Close)), "按钮优先");
        // 缩放边同样压过应用元素（按在顶沿发起 resize，不是拖动）。
        let edge = Point::new(300.0, 4.0);
        assert_eq!(c.hit(edge), Some(ChromeHit::Edge(ResizeEdge::Top)));
        assert_eq!(resolve_hit(c.hit(edge), true), Some(ChromeHit::Edge(ResizeEdge::Top)));
    }

    /// tb-1：`TitleBarInsets` 跟随外观包（Win10 28 / 3×44，Win11 32 / 3×46）。
    #[test]
    fn insets_follow_appearance() {
        use kanesumi_core::AppearancePack;
        let win10 = SsdChromeMetrics::from_window(&AppearancePack::win10().window);
        let win11 = SsdChromeMetrics::from_window(&AppearancePack::win11().window);
        let mut c10 = ClientChrome::with_metrics(win10, "t", 800.0, 600.0, 1.0);
        let mut c11 = ClientChrome::with_metrics(win11, "t", 800.0, 600.0, 1.0);
        c10.extended = true;
        c11.extended = true;
        let i10 = c10.title_bar_insets();
        let i11 = c11.title_bar_insets();
        assert_eq!((i10.height, i10.right, i10.extended), (28.0, 132.0, true));
        assert_eq!((i10.left, i10.right), (1.0, 132.0), "Win10 外框边线 1");
        assert_eq!((i11.height, i11.right), (32.0, 138.0), "Win11 3 × 46");
        assert_eq!(i11.left, 0.0, "Win11 无外框边线");
        // 最大化：外框 0，其余同常态；全屏：按钮隐藏 → right 0。
        c10.maximized = true;
        assert_eq!((c10.title_bar_insets().left, c10.title_bar_insets().right), (0.0, 132.0));
        c10.fullscreen = true;
        assert_eq!(c10.title_bar_insets().right, 0.0);
        // 未延伸（CSD 普通标题栏）：左右覆盖为 0，仍报高度。
        c11.extended = false;
        let i = c11.title_bar_insets();
        assert_eq!((i.left, i.right, i.height, i.extended), (0.0, 0.0, 32.0, false));
    }

    /// tb-1：延伸时外壳只画按钮与外框——不画标题栏底、不画标题文字。
    #[test]
    fn extended_paints_no_titlebar_fill_or_text() {
        let theme = MetroTheme::ether_light();
        let mut c = chrome();
        c.extended = true;
        let mut scene = Scene::default();
        c.paint(&theme, &mut scene);
        let bar = theme.colors.surface.with_alpha(1.0);
        assert!(
            !fills(&scene).iter().any(|(r, col)| *col == bar && r.size.width == 800.0),
            "不得铺整条标题栏底"
        );
        assert!(
            scene.commands.iter().all(|cmd| !matches!(cmd, SceneCommand::Text { .. })),
            "延伸时标题文字归应用"
        );
        // 三枚符号仍在：每个按钮矩形内至少有一条图元（最小化 / 最大化是填充，关闭是三角形）。
        let inside = |b: Rect, r: Rect| {
            r.origin.x >= b.origin.x - 1e-4
                && r.right() <= b.right() + 1e-4
                && r.origin.y >= b.origin.y - 1e-4
                && r.bottom() <= b.bottom() + 1e-4
        };
        for b in [c.layout().minimize, c.layout().maximize, c.layout().close] {
            let has_symbol = scene.commands.iter().any(|cmd| match cmd {
                SceneCommand::FillRect { rect, .. } | SceneCommand::StrokeRect { rect, .. } => {
                    inside(b, *rect)
                }
                SceneCommand::Triangle { p0, p1, p2, .. } => {
                    [p0, p1, p2].iter().all(|p| b.contains(**p))
                }
                _ => false,
            });
            assert!(has_symbol, "按钮 {b:?} 应有符号");
        }
    }

    /// tb-1：延伸 + 未激活：三按钮按 `INACTIVE_ALPHA` 变淡（按钮底透明，不能与标题栏底混合）。
    #[test]
    fn extended_inactive_buttons_fade() {
        let theme = MetroTheme::ether_light();
        let mut c = chrome();
        c.extended = true;
        c.activated = false;
        let mut scene = Scene::default();
        c.paint(&theme, &mut scene);
        let expect = theme.colors.on_surface.with_alpha(INACTIVE_ALPHA);
        let min = c.layout().minimize;
        assert!(
            scene.commands.iter().any(|cmd| match cmd {
                SceneCommand::FillRect { color, rect, .. } => {
                    *color == expect
                        && rect.origin.x >= min.origin.x
                        && rect.right() <= min.right()
                        && rect.origin.y >= min.origin.y
                        && rect.bottom() <= min.bottom()
                }
                _ => false,
            }),
            "最小化键符号应是 INACTIVE_ALPHA 的 on_surface"
        );
    }

    /// F5：同一 `ClientChrome` 在运行中换包，内缩与外框几何跟着变。
    #[test]
    fn chrome_metrics_follow_runtime_pack_change() {
        use kanesumi_core::AppearancePack;
        let win10 = SsdChromeMetrics::from_window(&AppearancePack::win10().window);
        let win11 = SsdChromeMetrics::from_window(&AppearancePack::win11().window);
        let mut chrome = ClientChrome::with_metrics(win10, "Gallery", 800.0, 600.0, 1.0);
        assert_eq!(chrome.insets().top, 28.0);

        assert!(chrome.set_metrics(win11), "换包必须报告变化");
        assert_eq!(chrome.insets().top, 32.0);
        assert_eq!(chrome.layout().titlebar.size.height, 32.0);
        assert!(!chrome.set_metrics(win11), "同一包重复同步不得再报变化");
        assert_eq!(chrome.insets().top, 32.0);
    }

    #[test]
    fn server_side_decoration_has_zero_inset() {
        // SSD：不画外框，内容 = 主表面，偏移 0（逐像素与旧行为一致）。
        let insets = ChromeInsets::ZERO;
        assert_eq!(insets.content_origin(), Point::new(0.0, 0.0));
        let p = Point::new(123.0, 45.0);
        assert_eq!(insets.to_content(p), p);
        assert_eq!(insets.to_window_point(p), p);
        assert_eq!(insets.content_size(Size::new(960.0, 600.0)), Size::new(960.0, 600.0));
    }

    #[test]
    fn maximized_keeps_titlebar_but_drops_border_and_resize_band() {
        let mut c = chrome();
        c.maximized = true;
        let l = c.layout();
        assert_eq!((l.border, l.margin), (0.0, 0.0));
        assert_eq!(l.titlebar, Rect::new(0.0, 0.0, 800.0, 28.0));
        assert_eq!(l.content, Rect::new(0.0, 28.0, 800.0, 572.0));
        assert_eq!(l.geometry, Rect::new(0.0, 0.0, 800.0, 600.0));
        assert_eq!(c.insets(), ChromeInsets { left: 0.0, top: 28.0, right: 0.0, bottom: 0.0 });
    }

    #[test]
    fn fullscreen_drops_all_chrome_and_insets() {
        let mut c = chrome();
        c.fullscreen = true;
        let l = c.layout();
        assert_eq!(l.content, Rect::new(0.0, 0.0, 800.0, 600.0));
        assert_eq!(c.insets(), ChromeInsets::ZERO);
        assert_eq!(c.titlebar_height(), 0.0);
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
    fn hit_maps_parts_in_window_space() {
        let c = chrome();
        let hit = |x, y| c.hit(Point::new(x, y));
        assert_eq!(hit(780.0, 14.0), Some(ChromeHit::Button(ChromeButton::Close)));
        assert_eq!(hit(735.0, 14.0), Some(ChromeHit::Button(ChromeButton::Maximize)));
        assert_eq!(hit(690.0, 14.0), Some(ChromeHit::Button(ChromeButton::Minimize)));
        assert_eq!(hit(300.0, 14.0), Some(ChromeHit::Caption));
        assert_eq!(hit(300.0, 300.0), None, "内容区归应用");
        assert_eq!(hit(300.0, 4.0), Some(ChromeHit::Edge(ResizeEdge::Top)), "顶沿 8 pt 抓取带");
        assert_eq!(hit(3.0, 300.0), Some(ChromeHit::Edge(ResizeEdge::Left)));
        assert_eq!(hit(0.5, 300.0), Some(ChromeHit::Edge(ResizeEdge::Left)), "可见边线也能抓");
        assert_eq!(hit(797.0, 300.0), Some(ChromeHit::Edge(ResizeEdge::Right)));
        assert_eq!(hit(300.0, 597.0), Some(ChromeHit::Edge(ResizeEdge::Bottom)));
        assert_eq!(hit(3.0, 4.0), Some(ChromeHit::Edge(ResizeEdge::TopLeft)));
        assert_eq!(hit(10.0, 4.0), Some(ChromeHit::Edge(ResizeEdge::TopLeft)), "沿边 16 pt 内算角");
        assert_eq!(hit(797.0, 597.0), Some(ChromeHit::Edge(ResizeEdge::BottomRight)));
        assert_eq!(hit(795.0, 597.0), Some(ChromeHit::Edge(ResizeEdge::BottomRight)));
        assert_eq!(hit(3.0, 10.0), Some(ChromeHit::Edge(ResizeEdge::TopLeft)));
        assert_eq!(hit(3.0, 20.0), Some(ChromeHit::Edge(ResizeEdge::Left)), "角只延 16 pt");
        assert_eq!(hit(3.0, 40.0), Some(ChromeHit::Edge(ResizeEdge::Left)));
        assert_eq!(hit(300.0, 700.0), None, "窗口之外（主表面收不到事件）");
    }

    const L: ChromePointer = ChromePointer::Left;

    #[test]
    fn caption_press_moves_and_double_click_toggles_maximize() {
        let mut c = chrome();
        let p = Point::new(300.0, 14.0);
        assert_eq!(c.pointer_down(p, L, 1000, false).0, Some(ChromeRequest::Move));
        c.pointer_up(p, L);
        assert_eq!(c.pointer_down(Point::new(301.0, 13.0), L, 1400, false).0, Some(ChromeRequest::ToggleMaximize));
        // 第三下重新计：不是三连击当两次双击。
        assert_eq!(c.pointer_down(p, L, 1500, false).0, Some(ChromeRequest::Move));
        // 超过 500 ms 或移出 ±2 px 都不算双击。
        assert_eq!(c.pointer_down(p, L, 2100, false).0, Some(ChromeRequest::Move));
        assert_eq!(c.pointer_down(Point::new(310.0, 14.0), L, 2200, false).0, Some(ChromeRequest::Move));
    }

    #[test]
    fn buttons_fire_on_release_over_same_button() {
        let mut c = chrome();
        let close = Point::new(780.0, 14.0);
        let max = Point::new(735.0, 14.0);
        assert_eq!(c.pointer_down(close, L, 0, false), (None, true));
        assert_eq!(c.pointer_up(close, L).0, Some(ChromeRequest::Close));
        c.pointer_down(close, L, 10, false);
        assert_eq!(c.pointer_up(max, L).0, None, "按下关闭、在最大化上松开 → 不执行");
        c.pointer_down(max, L, 20, false);
        assert_eq!(c.pointer_up(max, L).0, Some(ChromeRequest::ToggleMaximize));
        c.pointer_down(Point::new(690.0, 14.0), L, 30, false);
        assert!(c.pointer_leave());
        assert_eq!(c.pointer_up(Point::new(690.0, 14.0), L).0, None, "拖出表面再回来松开 → 不执行");
    }

    #[test]
    fn edges_resize_and_right_click_opens_window_menu() {
        let mut c = chrome();
        assert_eq!(c.pointer_down(Point::new(797.0, 597.0), L, 0, false).0, Some(ChromeRequest::Resize(ResizeEdge::BottomRight)));
        let p = Point::new(200.0, 14.0);
        assert_eq!(c.pointer_down(p, ChromePointer::Right, 0, false).0, Some(ChromeRequest::WindowMenu(p)));
        assert_eq!(c.pointer_down(p, ChromePointer::Middle, 0, false).0, None);
    }

    #[test]
    fn only_button_hover_changes_request_repaint() {
        let mut c = chrome();
        assert!(!c.pointer_motion(Point::new(300.0, 14.0), false));
        assert!(c.pointer_motion(Point::new(780.0, 14.0), false));
        assert!(!c.pointer_motion(Point::new(781.0, 14.0), false));
        assert!(c.pointer_motion(Point::new(3.0, 300.0), false));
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
        c.pointer_motion(Point::new(780.0, 14.0), false);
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
        // 窗口宽 100 < 3×44+2：minimize 放不下丢弃，maximize / close 保留且不越出几何。
        let c = ClientChrome::new("窄", 100.0, 80.0, 1.0);
        let l = c.layout();
        assert_eq!(l.minimize, Rect::new(0.0, 0.0, 0.0, 0.0), "放不下 → 丢弃（零矩形）");
        assert_eq!(l.maximize, Rect::new(11.0, 0.0, 44.0, 28.0));
        assert_eq!(l.close, Rect::new(55.0, 0.0, 44.0, 28.0));
        assert_eq!(c.hit(Point::new(78.0, 14.0)), Some(ChromeHit::Button(ChromeButton::Close)));
        assert_eq!(c.hit(Point::new(9.0, 14.0)), Some(ChromeHit::Caption), "丢弃区归标题栏");
        // 窗口宽 40 < 1×44：三个全丢。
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
        let close = Point::new(780.0, 14.0);
        let max = Point::new(735.0, 14.0);
        c.pointer_down(close, L, 0, false);
        assert!(c.pointer_leave());
        // 离开后外观无按下态：关闭键没有红底（close_hot 需 hover/pressed）。
        let mut scene = Scene::default();
        c.paint(&theme, &mut scene);
        let close_r = c.layout().close;
        assert!(!fills(&scene).contains(&(close_r, theme.status.error_fill.with_alpha(1.0))));
        // 旧按下不残留：离开后按别处按钮、在同处松开 → 只执行新按下。
        c.pointer_down(max, L, 10, false);
        assert_eq!(c.pointer_up(max, L).0, Some(ChromeRequest::ToggleMaximize));
        // 新一轮 close 按下/松开照常工作。
        assert_eq!(c.pointer_down(close, L, 20, false), (None, true));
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

    /// 外框画在主表面空间（原点 = 整窗左上）。旧版外框在内容坐标系（标题栏负 y），快照
    /// 画布原点取外框 extent 左上；现在 extent 就是整窗，平移量为 0，保留这段是为了
    /// 命令覆盖与后续变体。外框只发 FillRect / Text / Triangle，其余变体一并覆盖。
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
                                c.pointer_motion(Point::new(cr.origin.x + 10.0, -14.0), false);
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
