// wrap.rs —— 可变尺寸子项的换行容器（Gallery 内兜底，**不是**库控件）。
//
// 为什么在这里：dg-8 的 VariableSizedWrapGrid 页要演示「宽高不一的子项按可用宽换行」。
// 元素树现有容器只有 Stack / Grid / AdaptiveStack / AdaptiveGrid：前三者不换行，
// AdaptiveGrid 的单元等宽且不支持跨格，都表达不了不等尺寸。任务书禁止为做页新增库控件，
// 故把最小实现留在 Gallery。若以后别处也要用，再按 docs/ELEMENT_TREE.md 的控件流程
// 移进 kanesumi-element 并补 CONTROL_SPEC。
//
// 只做布局：不绘制、不命中（空白穿透，与 `Stack` 同契约）。子项槽位取各自量测尺寸，
// 行高取该行最高子项；换行判定与 `AdaptiveStack::fits_in_row` 同口径（多 0.01 的容差）。

use kanesumi_canvas::Scene;
use kanesumi_core::{Point, Rect, Size};
use kanesumi_harness::element::{ArrangeCtx, LayoutProps, MeasureCtx, PaintCtx, Widget, WidgetId};

/// 行主序换行容器：从左到右排，放不下就换到下一行。
#[derive(Debug, Clone, PartialEq)]
pub struct Wrap {
    row_gap: f32,
    col_gap: f32,
    /// 上一次**有限**可用宽。行父容器（`Stack::row`）量测给的是 ∞，沿用它才能算出正确的
    /// 行数 —— 否则量测按单行报高，排布却换成多行，第二行会被父容器裁掉（dg-8 离屏实测）。
    last_width: f32,
}

impl Wrap {
    /// 缺省间距 (8, 8)。
    pub fn new() -> Self {
        Self {
            row_gap: 8.0,
            col_gap: 8.0,
            last_width: 0.0,
        }
    }

    pub fn with_gaps(mut self, row_gap: f32, col_gap: f32) -> Self {
        self.set_gaps(row_gap, col_gap);
        self
    }

    /// 运行时改间距（调用方负责 `invalidate_measure`）。
    pub fn set_gaps(&mut self, row_gap: f32, col_gap: f32) {
        self.row_gap = row_gap.max(0.0);
        self.col_gap = col_gap.max(0.0);
    }

    /// 当前 (行间距, 列间距)。
    pub fn gaps(&self) -> (f32, f32) {
        (self.row_gap, self.col_gap)
    }

    /// 可见子项（隐藏项不参与排布，与 `Stack` 同口径）。
    fn visible_children(
        ids: Vec<WidgetId>,
        props: impl Fn(WidgetId) -> LayoutProps,
    ) -> Vec<WidgetId> {
        ids.into_iter().filter(|c| props(*c).visible).collect()
    }

    /// 统一的流式排布：返回每个子项的相对矩形与整块尺寸。
    ///
    /// 量测与排列必须走同一份游标逻辑，否则「量得下、排不下」会在窄窗口下漂移。
    fn flow(
        kids: &[WidgetId],
        width: f32,
        row_gap: f32,
        col_gap: f32,
        mut measure: impl FnMut(WidgetId) -> Size,
    ) -> (Vec<(WidgetId, Rect)>, Size) {
        let bounded = width.is_finite() && width > 0.0;
        let limit = if bounded { width } else { f32::INFINITY };
        let mut placed = Vec::with_capacity(kids.len());
        let (mut x, mut y, mut row_h, mut used_w) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let mut row_started = false;
        for &id in kids {
            let desired = measure(id);
            let w = if bounded {
                desired.width.min(limit)
            } else {
                desired.width
            }
            .max(0.0);
            let h = desired.height.max(0.0);
            if row_started && x + col_gap + w > limit + 0.01 {
                y += row_h + row_gap;
                x = 0.0;
                row_h = 0.0;
                row_started = false;
            }
            if row_started {
                x += col_gap;
            }
            placed.push((id, Rect::new(x, y, w, h)));
            x += w;
            row_h = row_h.max(h);
            used_w = used_w.max(x);
            row_started = true;
        }
        let height = if placed.is_empty() { 0.0 } else { y + row_h };
        let width = if bounded { width } else { used_w };
        (placed, Size::new(width, height))
    }
}

impl Default for Wrap {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for Wrap {
    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
        let kids = Self::visible_children(ctx.children(), |c| ctx.child_props(c));
        if kids.is_empty() {
            return Size::ZERO;
        }
        // 行父容器的量测主轴是 ∞；用上一次排列的有限宽，保证量出的行数与排列一致。
        let width = if available.width.is_finite() {
            available.width
        } else {
            self.last_width
        };
        // 还没有有限宽时（首帧）按子项自然宽量测，不能把 0 当可用宽传下去 ——
        // 固定宽子项会被压成内边距宽度，量出的整块宽再小一圈。
        let child_width = if width > 0.0 { width } else { f32::INFINITY };
        let (_, size) = Self::flow(&kids, width, self.row_gap, self.col_gap, |c| {
            ctx.measure_child(c, Size::new(child_width, f32::INFINITY))
        });
        size
    }

    fn arrange(&mut self, ctx: &mut ArrangeCtx, rect: Rect) {
        let kids = Self::visible_children(ctx.children(), |c| ctx.child_props(c));
        if kids.is_empty() {
            return;
        }
        let width = rect.size.width;
        if (width - self.last_width).abs() > 0.01 {
            self.last_width = width;
            // 量测期拿到的是 ∞，本帧高度按旧宽算；标记下一帧重量测，行数才跟上。
            ctx.invalidate_measure();
        }
        let (placed, _) = Self::flow(&kids, width, self.row_gap, self.col_gap, |c| {
            ctx.measure_child(c, Size::new(width, f32::INFINITY))
        });
        for (id, local) in placed {
            ctx.arrange_child(
                id,
                Rect::new(
                    rect.origin.x + local.origin.x,
                    rect.origin.y + local.origin.y,
                    local.size.width,
                    local.size.height,
                ),
            );
        }
    }

    fn paint(&mut self, _ctx: &mut PaintCtx, _scene: &mut Scene) {}

    /// 无背景容器不命中：行间空白穿透到下层（COMPOSITION 契约 12，与 `Stack` 同）。
    fn hit_test(&self, _rect: Rect, _pos: Point) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use kanesumi_core::ThemeColor;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::{Border, Label, Stack};

    use super::*;

    fn tile(h: &mut TestHarness, parent: WidgetId, w: f32, height: f32, text: &str) -> WidgetId {
        let border = h.tree.insert_with(
            parent,
            Border::new()
                .background(ThemeColor::SurfaceVariant)
                .padding(kanesumi_harness::element::Insets::all(4.0)),
            LayoutProps::default()
                .with_width(Some(w))
                .with_height(Some(height)),
        );
        h.tree.insert(border, Label::new(text));
        border
    }

    /// 三个 120 宽的子项在 300 宽里排成两行；第二个 120 放得下，第三个换行。
    #[test]
    fn wraps_when_next_item_does_not_fit() {
        let mut h = TestHarness::new(300.0, 200.0);
        let wrap = h.tree.insert(h.root(), Wrap::new().with_gaps(4.0, 8.0));
        let a = tile(&mut h, wrap, 120.0, 40.0, "a");
        let b = tile(&mut h, wrap, 120.0, 40.0, "b");
        let c = tile(&mut h, wrap, 120.0, 60.0, "c");
        h.frame();
        assert_eq!(h.rect(a).origin.y, 0.0);
        assert_eq!(h.rect(b).origin.y, 0.0);
        assert_eq!(h.rect(b).origin.x, 128.0, "列间距 8");
        assert_eq!(h.rect(c).origin.x, 0.0);
        assert_eq!(h.rect(c).origin.y, 44.0, "行间距 4 + 行高 40");
        assert_eq!(h.rect(c).size.height, 60.0, "子项保留自身高度");
    }

    /// 改间距后立即重排（调用方 invalidate_measure 的契约）。
    #[test]
    fn gap_change_reflows() {
        let mut h = TestHarness::new(300.0, 200.0);
        let wrap = h.tree.insert(h.root(), Wrap::new().with_gaps(4.0, 8.0));
        let a = tile(&mut h, wrap, 120.0, 40.0, "a");
        let b = tile(&mut h, wrap, 120.0, 40.0, "b");
        h.frame();
        assert_eq!(h.rect(b).origin.x, 128.0);
        h.tree.edit::<Wrap, _>(wrap, |w, ctx| {
            w.set_gaps(4.0, 24.0);
            ctx.invalidate_measure();
        });
        h.frame();
        assert_eq!(h.rect(b).origin.x, 144.0, "24 列间距");
        assert_eq!(h.tree.get::<Wrap>(wrap).unwrap().gaps(), (4.0, 24.0));
        // 300 宽放不下 120 + 24 + 120 → 第二项换行。
        h.tree.edit::<Wrap, _>(wrap, |w, ctx| {
            w.set_gaps(4.0, 80.0);
            ctx.invalidate_measure();
        });
        h.frame();
        assert_eq!(h.rect(a).origin.y, 0.0);
        assert_eq!(h.rect(b).origin.y, 44.0, "放不下时换行");
    }

    /// 行父容器量测给 ∞：先按上一次排列的有限宽算，下一帧高度才追上真实行数。
    ///
    /// 复现 dg-8 离屏实测：不记有限宽时量测始终按单行报高，第二行被卡片裁掉。
    #[test]
    fn infinite_row_measure_uses_last_finite_width() {
        let mut h = TestHarness::new(300.0, 200.0);
        let row = h.tree.insert(h.root(), Stack::row());
        let wrap = h.tree.insert(row, Wrap::new().with_gaps(8.0, 8.0));
        let a = tile(&mut h, wrap, 120.0, 40.0, "a");
        let b = tile(&mut h, wrap, 120.0, 40.0, "b");
        let c = tile(&mut h, wrap, 120.0, 40.0, "c");
        // 第一帧：量测时还是 ∞，高度按单行；排列拿到有限宽后标记重量测。
        h.frame();
        assert_eq!(h.rect(a).origin.y, h.rect(b).origin.y, "a/b 同行");
        assert_eq!(h.rect(c).origin.y, 48.0, "c 换行（行高 40 + 间距 8）");
        h.frame();
        assert_eq!(
            h.rect(c).bottom(),
            88.0,
            "两行高度 40 + 8 + 40（行父容器把节点本身拉满高，看最后一块的底）"
        );
    }
}
