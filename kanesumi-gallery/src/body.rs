// body.rs —— 页正文两栏容器（例列 + 右栏）。
//
// 为什么不用 `Stack::row` / `Grid`：`Stack` 行向量测子节点时把主轴设为**无穷**
// （行内子项按内容宽排），`Grid` 量测子节点时传**整行**可用宽（不是单元格宽）。
// 页正文的左列是星列：它的子节点（`AdaptiveStack` / 换行文本 / 源码块）必须按
// 「正文宽 − 右栏 − 间隔」量测，否则量测与排布宽度不一致 —— 文字会按更宽的宽度折行、
// 再排进更窄的槽里被裁（dg-10 把正文从 `Stack::column` 挪进两栏时实测一片回归）。
//
// 本容器只做一件事：左列拿真实的星宽、右栏拿固定宽，其余量测 / 排布 / 命中全交给
// 子节点自己。右栏不可见（`visible = false`，中 / 窄档）时左列吃满整宽，间隔也不留。

use kanesumi_canvas::Scene;
use kanesumi_core::{Point, Rect, Size};

use kanesumi_harness::element::{ArrangeCtx, LayoutProps, MeasureCtx, PaintCtx, Widget, WidgetId};

/// 页正文两栏容器。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageBody {
    /// 右栏宽（逻辑像素）。
    pub rail_w: f32,
    /// 左列与右栏的间隔。
    pub gap: f32,
}

impl PageBody {
    pub fn new(rail_w: f32, gap: f32) -> Self {
        Self {
            rail_w: rail_w.max(0.0),
            gap: gap.max(0.0),
        }
    }

    /// 可见子节点（第一个 = 左列，第二个 = 右栏）。
    fn visible(
        &self,
        children: Vec<WidgetId>,
        props: impl Fn(WidgetId) -> LayoutProps,
    ) -> Vec<WidgetId> {
        children.into_iter().filter(|c| props(*c).visible).collect()
    }

    /// 第 `i` 个可见子节点的槽宽。
    fn child_width(&self, total: f32, i: usize, n: usize) -> f32 {
        if n <= 1 || i == 0 {
            let rail = if n > 1 { self.rail_w + self.gap } else { 0.0 };
            (total - rail).max(0.0)
        } else {
            self.rail_w
        }
    }
}

impl Widget for PageBody {
    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
        let kids = self.visible(ctx.children(), |c| ctx.child_props(c));
        let n = kids.len();
        let mut height = 0.0f32;
        for (i, c) in kids.iter().enumerate() {
            let w = self.child_width(available.width, i, n);
            let d = ctx.measure_child(*c, Size::new(w, available.height));
            height = height.max(d.height);
        }
        Size::new(available.width.max(0.0), height)
    }

    fn arrange(&mut self, ctx: &mut ArrangeCtx, rect: Rect) {
        let kids = self.visible(ctx.children(), |c| ctx.child_props(c));
        let n = kids.len();
        for (i, c) in kids.iter().enumerate() {
            // 槽位从父矩形切，不手写矩形字面量（Gallery 的 0.2.0 判据 C）：
            // 左列切掉右栏 + 间隔，右栏切掉左侧全部宽度。
            let slot = if n <= 1 {
                rect
            } else if i == 0 {
                rect.inset(0.0, 0.0, self.rail_w + self.gap, 0.0)
            } else {
                rect.inset((rect.size.width - self.rail_w).max(0.0), 0.0, 0.0, 0.0)
            };
            ctx.arrange_child(*c, slot);
        }
    }

    fn paint(&mut self, _ctx: &mut PaintCtx, _scene: &mut Scene) {}

    /// 与 `Stack` / `Grid` 同：无背景容器不命中，空白处穿透。
    fn hit_test(&self, _rect: Rect, _pos: Point) -> bool {
        false
    }
}
