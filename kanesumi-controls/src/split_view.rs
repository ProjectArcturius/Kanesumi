// MetroSplitView —— 两 pane + 可拖拽分隔条（办公 / 浏览器侧栏的刚需）。
//
// 为什么需要：`MetroTwoPaneView` 只按固定比例分栏（响应式布局），分隔条不可拖；
// 文件管理器、编辑器、邮件三栏这类界面都需要用户自己调宽度。GTK `GtkPaned`、
// Qt `QSplitter`、WinUI 的 `SplitView` 都是这个语义。
//
// 契约：
// - `panes(rect)` 是纯函数：先扣分隔条，再按 `ratio` 分；两侧最小宽度优先于比例。
// - 拖拽只改 `ratio`，不动布局以外的视觉属性；双击分隔条复位 0.5。
// - 命中只认分隔条（其余区域穿透给子节点），与 `MetroTwoPaneView` 的空白穿透一致。

use kanesumi_canvas::Scene;
use kanesumi_core::{Point, Rect, Size};

/// 分栏方向。`Horizontal` = 左右并排（分隔条竖直）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitOrientation {
    Horizontal,
    Vertical,
}

/// 分隔条默认厚度（逻辑像素，命中区；可见线 1 px 居中）。
pub const SPLIT_DIVIDER_PX: f32 = kanesumi_core::sizes::SPLIT_DIVIDER_PX;

/// 两 pane + 可拖拽分隔条。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetroSplitView {
    pub orientation: SplitOrientation,
    /// 第一块占可用主轴的比例（0..1）。拖拽即改它。
    pub ratio: f32,
    /// 第一块最小尺寸（主轴像素）。
    pub min_first: f32,
    /// 第二块最小尺寸（主轴像素）。
    pub min_second: f32,
    /// 分隔条命中区厚度。
    pub divider: f32,
    /// 正在拖拽（PointerDown 在分隔条上开始，PointerUp 结束）。
    pub dragging: bool,
    /// 指针悬停在分隔条上（视觉加粗 / 高亮）。
    pub hovered: bool,
}

impl Default for MetroSplitView {
    fn default() -> Self {
        Self {
            orientation: SplitOrientation::Horizontal,
            ratio: 0.28,
            min_first: 120.0,
            min_second: 160.0,
            divider: SPLIT_DIVIDER_PX,
            dragging: false,
            hovered: false,
        }
    }
}

impl MetroSplitView {
    pub fn new(orientation: SplitOrientation) -> Self {
        Self {
            orientation,
            ..Self::default()
        }
    }

    pub fn with_ratio(mut self, ratio: f32) -> Self {
        self.ratio = ratio.clamp(0.0, 1.0);
        self
    }

    pub fn with_min_sizes(mut self, first: f32, second: f32) -> Self {
        self.min_first = first.max(0.0);
        self.min_second = second.max(0.0);
        self
    }

    /// 可用主轴长度（去掉分隔条）。
    fn track(&self, rect: Rect) -> f32 {
        let total = match self.orientation {
            SplitOrientation::Horizontal => rect.size.width,
            SplitOrientation::Vertical => rect.size.height,
        };
        (total - self.divider).max(0.0)
    }

    /// 夹紧后的第一块主轴长度：最小尺寸优先，余量不足时对半分。
    pub fn first_extent(&self, rect: Rect) -> f32 {
        let track = self.track(rect);
        let want = self.ratio * track;
        let lo = self.min_first.min(track * 0.5);
        let hi = (track - self.min_second).max(lo);
        want.clamp(lo, hi)
    }

    /// 两 pane 矩形（逻辑坐标）。第一块在前（左右 / 上下由方向决定）。
    pub fn panes(&self, rect: Rect) -> (Rect, Rect) {
        let first = self.first_extent(rect);
        let second = (self.track(rect) - first).max(0.0);
        match self.orientation {
            SplitOrientation::Horizontal => (
                Rect::new(rect.origin.x, rect.origin.y, first, rect.size.height),
                Rect::new(
                    rect.origin.x + first + self.divider,
                    rect.origin.y,
                    second,
                    rect.size.height,
                ),
            ),
            SplitOrientation::Vertical => (
                Rect::new(rect.origin.x, rect.origin.y, rect.size.width, first),
                Rect::new(
                    rect.origin.x,
                    rect.origin.y + first + self.divider,
                    rect.size.width,
                    second,
                ),
            ),
        }
    }

    /// 分隔条矩形（命中区）。
    pub fn divider_rect(&self, rect: Rect) -> Rect {
        let first = self.first_extent(rect);
        match self.orientation {
            SplitOrientation::Horizontal => {
                Rect::new(rect.origin.x + first, rect.origin.y, self.divider, rect.size.height)
            }
            SplitOrientation::Vertical => {
                Rect::new(rect.origin.x, rect.origin.y + first, rect.size.width, self.divider)
            }
        }
    }

    /// 指针是否落在分隔条上。
    pub fn hit_divider(&self, rect: Rect, pos: Point) -> bool {
        self.divider_rect(rect).contains(pos)
    }

    /// 拖拽到 `pos`：把指针位置换算成第一块长度并写回 `ratio`。
    /// 返回比例是否变化（宿主据此决定重画）。
    pub fn drag_to(&mut self, rect: Rect, pos: Point) -> bool {
        let track = self.track(rect);
        if track <= 0.0 {
            return false;
        }
        let along = match self.orientation {
            SplitOrientation::Horizontal => pos.x - rect.origin.x,
            SplitOrientation::Vertical => pos.y - rect.origin.y,
        };
        let want = (along - self.divider * 0.5).clamp(0.0, track);
        let lo = self.min_first.min(track * 0.5);
        let hi = (track - self.min_second).max(lo);
        let clamped = want.clamp(lo, hi);
        let next = clamped / track;
        if (next - self.ratio).abs() < 1e-6 {
            return false;
        }
        self.ratio = next;
        true
    }

    /// 复位到 0.5（双击分隔条）。
    pub fn reset(&mut self) -> bool {
        if (self.ratio - 0.5).abs() < 1e-6 {
            return false;
        }
        self.ratio = 0.5;
        true
    }

    /// 键盘微调：按像素移动分隔条（方向键 8 px / Shift 32 px）。
    pub fn nudge(&mut self, rect: Rect, delta_px: f32) -> bool {
        let track = self.track(rect);
        if track <= 0.0 || delta_px == 0.0 {
            return false;
        }
        let cur = self.first_extent(rect);
        let lo = self.min_first.min(track * 0.5);
        let hi = (track - self.min_second).max(lo);
        let next = (cur + delta_px).clamp(lo, hi) / track;
        if (next - self.ratio).abs() < 1e-6 {
            return false;
        }
        self.ratio = next;
        true
    }

    /// 画分隔条：1 px 线 + 悬停 / 拖拽时的强调色。
    pub fn render(&self, theme: &kanesumi_core::MetroTheme, rect: Rect, scene: &mut Scene) {
        let zone = self.divider_rect(rect);
        let line = match self.orientation {
            SplitOrientation::Horizontal => Rect::new(
                zone.origin.x + (self.divider - 1.0) * 0.5,
                zone.origin.y,
                1.0,
                zone.size.height,
            ),
            SplitOrientation::Vertical => Rect::new(
                zone.origin.x,
                zone.origin.y + (self.divider - 1.0) * 0.5,
                zone.size.width,
                1.0,
            ),
        };
        let color = if self.dragging {
            theme.colors.primary
        } else if self.hovered {
            theme.colors.on_surface_variant
        } else {
            theme.colors.divider
        };
        scene.fill_rect(color, line);
    }
}


// ── 元素树接入（模板同 two_pane_view：纯布局容器 + 自绘分隔条）────────────────

impl kanesumi_element::Widget for MetroSplitView {
    fn measure(&mut self, _ctx: &mut kanesumi_element::MeasureCtx, available: Size) -> Size {
        Size::new(
            available.width.max(0.0).min(available.width),
            available.height.max(0.0).min(available.height),
        )
    }

    fn arrange(&mut self, ctx: &mut kanesumi_element::ArrangeCtx, rect: Rect) {
        let (a, b) = self.panes(rect);
        let children = ctx.children();
        if let Some(&c) = children.first() {
            ctx.measure_child(c, a.size);
            ctx.arrange_child(c, a);
        }
        if let Some(&c) = children.get(1) {
            ctx.measure_child(c, b.size);
            ctx.arrange_child(c, b);
        }
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        self.render(ctx.theme(), ctx.rect(), scene);
    }

    fn event(&mut self, ctx: &mut kanesumi_element::EventCtx, event: &kanesumi_element::Event) {
        use kanesumi_element::{Event, PointerButton};
        match event {
            Event::PointerDown {
                pos,
                button: PointerButton::Left,
                ..
            } if self.hit_divider(ctx.rect(), *pos) => {
                self.dragging = true;
                ctx.invalidate_paint();
                ctx.set_handled();
            }
            Event::DoubleTapped { pos, .. } if self.hit_divider(ctx.rect(), *pos) => {
                if self.reset() {
                    ctx.invalidate_paint();
                }
                ctx.set_handled();
            }
            Event::PointerMove { pos } => {
                let hovered = self.hit_divider(ctx.rect(), *pos);
                if hovered != self.hovered {
                    self.hovered = hovered;
                    ctx.invalidate_paint();
                }
                if self.dragging && self.drag_to(ctx.rect(), *pos) {
                    ctx.invalidate_paint();
                }
            }
            Event::KeyDown { key, modifiers, .. } => {
                let step = if modifiers.shift { 32.0 } else { 8.0 };
                let delta = match (self.orientation, key) {
                    (SplitOrientation::Horizontal, kanesumi_element::Key::Left) => -step,
                    (SplitOrientation::Horizontal, kanesumi_element::Key::Right) => step,
                    (SplitOrientation::Vertical, kanesumi_element::Key::Up) => -step,
                    (SplitOrientation::Vertical, kanesumi_element::Key::Down) => step,
                    _ => return,
                };
                if self.nudge(ctx.rect(), delta) {
                    ctx.invalidate_paint();
                }
                ctx.set_handled();
            }
            Event::PointerUp {
                button: PointerButton::Left,
                ..
            } if self.dragging => {
                self.dragging = false;
                ctx.invalidate_paint();
            }
            Event::PointerLeave if self.hovered => {
                self.hovered = false;
                ctx.invalidate_paint();
            }
            _ => {}
        }
    }

    /// 只有分隔条参与命中；其余区域穿透给子节点（与 TwoPaneView 的空白穿透一致）。
    fn hit_test(&self, rect: Rect, pos: Point) -> bool {
        self.hit_divider(rect, pos)
    }

    /// 分隔条可键盘聚焦：方向键移动（无障碍与精确调宽）。
    fn focusable(&self) -> bool {
        true
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        Some(kanesumi_element::AccessInfo {
            role: kanesumi_element::AccessRole::Other,
            name: "分隔条".into(),
            value: Some(format!("{:.0}%", self.ratio * 100.0)),
            checked: None,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn rect() -> Rect {
        Rect::new(0.0, 0.0, 500.0, 300.0)
    }

    #[test]
    fn panes_respect_divider_and_ratio() {
        let s = MetroSplitView::new(SplitOrientation::Horizontal).with_ratio(0.4);
        let (a, b) = s.panes(rect());
        assert_eq!(a.size.width + s.divider + b.size.width, 500.0);
        let track = 500.0 - s.divider;
        assert!((a.size.width - track * 0.4).abs() < 0.01);
        assert_eq!(a.origin.x, 0.0);
        assert_eq!(b.origin.x, a.size.width + s.divider);
    }

    #[test]
    fn minimum_sizes_win_over_ratio() {
        let s = MetroSplitView::new(SplitOrientation::Horizontal)
            .with_ratio(0.05)
            .with_min_sizes(150.0, 200.0);
        let (a, _) = s.panes(rect());
        assert!(a.size.width >= 150.0 - 0.01, "first={}", a.size.width);
    }

    #[test]
    fn drag_moves_ratio_and_clamps() {
        let mut s = MetroSplitView::new(SplitOrientation::Horizontal).with_ratio(0.5);
        assert!(s.drag_to(rect(), Point::new(300.0, 10.0)));
        assert!(s.ratio > 0.5);
        // 拖到最左：不能小于 min_first。
        s.drag_to(rect(), Point::new(0.0, 10.0));
        let (a, _) = s.panes(rect());
        assert!(a.size.width >= s.min_first - 0.01);
        // 拖到最右：不能小于 min_second。
        s.drag_to(rect(), Point::new(499.0, 10.0));
        let (_, b) = s.panes(rect());
        assert!(b.size.width >= s.min_second - 0.01);
    }

    #[test]
    fn vertical_orientation_splits_height() {
        let s = MetroSplitView::new(SplitOrientation::Vertical).with_ratio(0.3);
        let (a, b) = s.panes(rect());
        assert!((a.size.height - b.size.height - 0.0).abs() > 0.0);
        assert_eq!(a.size.width, rect().size.width);
        assert_eq!(b.origin.y, a.size.height + s.divider);
    }

    #[test]
    fn keyboard_nudge_moves_and_clamps() {
        let mut s = MetroSplitView::new(SplitOrientation::Horizontal).with_ratio(0.5);
        assert!(s.nudge(rect(), 8.0));
        assert!(s.ratio > 0.5);
        s.nudge(rect(), -10_000.0);
        let (a, _) = s.panes(rect());
        assert!(a.size.width >= s.min_first - 0.01);
    }

    #[test]
    fn double_click_resets_ratio() {
        let mut s = MetroSplitView::new(SplitOrientation::Horizontal).with_ratio(0.2);
        assert!(s.reset());
        assert_eq!(s.ratio, 0.5);
        assert!(!s.reset());
    }

    #[test]
    fn divider_hit_is_limited_to_the_zone() {
        let s = MetroSplitView::new(SplitOrientation::Horizontal).with_ratio(0.4);
        let d = s.divider_rect(rect());
        assert!(s.hit_divider(rect(), d.center()));
        assert!(!s.hit_divider(rect(), Point::new(2.0, 10.0)));
    }
}
