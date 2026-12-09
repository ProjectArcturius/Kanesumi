// 元素树契约测试。参 docs/ELEMENT_TREE.md —— 每条测试对应文中一条契约。

use std::cell::Cell;
use std::rc::Rc;

use kanesumi_anim::Progress;
use kanesumi_canvas::{Scene, SceneCommand};
use kanesumi_core::{Color, Point, Rect, Size};
use kanesumi_element::testing::TestHarness;
use kanesumi_element::widgets::{Border, Label, Stack};
use kanesumi_element::{
    Align, ArrangeCtx, Event, EventCtx, FocusGroupSpec, Insets, Key, LayoutProps, MeasureCtx,
    Modifiers, PaintCtx, PointerButton, PopupDismissed, PopupSpec, UpdateCtx, VisualState, Widget,
};

// ── 测试控件 ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Clicked;

/// 最小交互控件：固定尺寸、可聚焦、Click / Enter 发 `Clicked`，hover 用 VisualState 过渡。
struct TestButton {
    size: Size,
    hover: VisualState,
    measures: Rc<Cell<u32>>,
}

impl TestButton {
    fn new(w: f32, h: f32) -> Self {
        Self {
            size: Size::new(w, h),
            hover: VisualState::pointer(),
            measures: Rc::new(Cell::new(0)),
        }
    }
}

impl Widget for TestButton {
    fn measure(&mut self, _ctx: &mut MeasureCtx, _available: Size) -> Size {
        self.measures.set(self.measures.get() + 1);
        self.size
    }
    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        let t = self.hover.drive(ctx.state().hovered, ctx);
        let base = Color::rgb(0.2, 0.2, 0.2);
        scene.fill_rect(base.lerp(Color::rgb(0.4, 0.4, 0.4), t as f64), ctx.rect());
    }
    fn update(&mut self, ctx: &mut UpdateCtx, dt: f64) {
        self.hover.tick(ctx, dt);
    }
    fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
        match event {
            Event::Click
            | Event::KeyDown {
                key: Key::Enter, ..
            } => {
                ctx.emit(Clicked);
                ctx.set_handled();
            }
            _ => {}
        }
    }
    fn focusable(&self) -> bool {
        true
    }
}

fn fixed(w: f32, h: f32) -> LayoutProps {
    LayoutProps::default()
        .with_width(Some(w))
        .with_height(Some(h))
        .with_h_align(Align::Start)
        .with_v_align(Align::Start)
}

// ── 布局 ──────────────────────────────────────────────────────────────────────

#[test]
fn column_stacks_children_and_grow_takes_remaining_space() {
    let mut h = TestHarness::new(200.0, 300.0);
    let col = h.tree.insert(h.root(), Stack::column().with_spacing(10.0));
    let a = h.tree.insert(col, TestButton::new(50.0, 40.0));
    let b = h.tree.insert_with(
        col,
        TestButton::new(50.0, 40.0),
        LayoutProps::default().with_grow(1.0),
    );
    let c = h.tree.insert(col, TestButton::new(50.0, 40.0));
    h.frame();
    assert_eq!(h.rect(a), Rect::new(0.0, 0.0, 200.0, 40.0));
    // 300 - 3*40 - 2*10 = 160 剩余全给 b。
    assert_eq!(h.rect(b), Rect::new(0.0, 50.0, 200.0, 200.0));
    assert_eq!(h.rect(c), Rect::new(0.0, 260.0, 200.0, 40.0));
    h.assert_contained();
}

#[test]
fn child_larger_than_slot_is_clamped_into_slot() {
    // 保险机制 §Ⅳ.3-1：固定 500 宽的子放进 100 宽的父，结果夹进父槽位，不越界。
    let mut h = TestHarness::new(300.0, 300.0);
    let parent = h
        .tree
        .insert_with(h.root(), Border::new(), fixed(100.0, 100.0));
    let child = h
        .tree
        .insert_with(parent, TestButton::new(10.0, 10.0), fixed(500.0, 20.0));
    h.frame();
    assert_eq!(h.rect(child).size.width, 100.0);
    h.assert_contained();
}

#[test]
fn margin_and_alignment_are_resolved_by_the_framework() {
    let mut h = TestHarness::new(200.0, 100.0);
    let b = h.tree.insert_with(
        h.root(),
        TestButton::new(40.0, 20.0),
        LayoutProps::default()
            .with_margin(Insets::all(10.0))
            .with_h_align(Align::End)
            .with_v_align(Align::Center),
    );
    h.frame();
    assert_eq!(h.rect(b), Rect::new(150.0, 40.0, 40.0, 20.0));
}

#[test]
fn measure_is_cached_until_invalidated() {
    let mut h = TestHarness::new(200.0, 200.0);
    let btn = TestButton::new(40.0, 20.0);
    let counter = btn.measures.clone();
    let id = h.tree.insert(h.root(), btn);
    h.frame();
    let after_first = counter.get();
    assert!(after_first >= 1);
    h.frame();
    h.frame();
    assert_eq!(counter.get(), after_first, "未失效时不得重复量测");
    h.tree.edit::<TestButton, _>(id, |b, ctx| {
        b.size = Size::new(60.0, 20.0);
        ctx.invalidate_measure();
    });
    h.frame();
    assert!(counter.get() > after_first);
}

#[test]
fn hidden_node_takes_no_space_and_is_not_hit() {
    let mut h = TestHarness::new(200.0, 200.0);
    let col = h.tree.insert(h.root(), Stack::column());
    let a = h
        .tree
        .insert_with(col, TestButton::new(50.0, 40.0), fixed(50.0, 40.0));
    let b = h
        .tree
        .insert_with(col, TestButton::new(50.0, 40.0), fixed(50.0, 40.0));
    h.frame();
    let a_center = h.center(a);
    h.tree.update_props(a, |p| p.visible = false);
    h.frame();
    assert_eq!(h.rect(b).origin.y, 0.0, "隐藏节点不占位");
    assert_ne!(h.tree.hit(a_center), Some(a));
}

// ── 输入 ──────────────────────────────────────────────────────────────────────

#[test]
fn click_on_child_label_is_delivered_to_interactive_ancestor() {
    let mut h = TestHarness::new(200.0, 200.0);
    let btn = h
        .tree
        .insert_with(h.root(), TestButton::new(100.0, 40.0), fixed(100.0, 40.0));
    let label = h.tree.insert(btn, Label::new("OK"));
    h.frame();
    assert_eq!(h.tree.hit(h.center(label)), Some(label));
    h.click(label);
    let acts = h.take::<Clicked>();
    assert_eq!(acts, vec![(btn, Clicked)]);
}

/// tb-1：标题栏拖动区判定 —— 交互控件（含其内文字）算应用地盘，容器空白不算。
///
/// 外壳据此把 `title_bar()` 矩形内的空白判给拖动、把控件判给应用；与点击路由用同一条
/// 「命中链上第一个交互祖先」规则，不能另造一套。
#[test]
fn interactive_at_follows_interactive_ancestor() {
    let mut h = TestHarness::new(200.0, 100.0);
    let row = h
        .tree
        .insert_with(h.root(), Stack::row(), fixed(200.0, 24.0));
    let btn = h
        .tree
        .insert_with(row, TestButton::new(60.0, 24.0), fixed(60.0, 24.0));
    let label = h.tree.insert(btn, Label::new("返回"));
    h.frame();
    assert!(h.tree.interactive_at(h.center(btn)), "按钮本体");
    assert!(h.tree.interactive_at(h.center(label)), "按钮内文字经祖先算交互");
    let blank = Point::new(150.0, 12.0);
    assert_ne!(h.tree.hit(blank), Some(btn), "空白处不命中按钮");
    assert!(!h.tree.interactive_at(blank), "容器空白落拖动");
}

#[test]
fn press_then_release_outside_does_not_click() {
    let mut h = TestHarness::new(200.0, 200.0);
    let btn = h
        .tree
        .insert_with(h.root(), TestButton::new(100.0, 40.0), fixed(100.0, 40.0));
    h.frame();
    h.press_at(h.center(btn), PointerButton::Left);
    assert!(h.tree.states_of(btn).pressed);
    h.move_to(Point::new(150.0, 150.0));
    assert!(!h.tree.states_of(btn).pressed, "移出后按下外观恢复");
    h.release_at(Point::new(150.0, 150.0), PointerButton::Left);
    h.frame();
    assert!(h.take::<Clicked>().is_empty());
}

#[test]
fn empty_stack_area_passes_hits_through() {
    // COMPOSITION 契约 12：无背景容器的空白处不命中。
    let mut h = TestHarness::new(200.0, 200.0);
    let col = h.tree.insert(h.root(), Stack::column());
    h.tree
        .insert_with(col, TestButton::new(50.0, 40.0), fixed(50.0, 40.0));
    h.frame();
    assert_eq!(h.tree.hit(Point::new(150.0, 150.0)), None);
}

#[test]
fn right_click_records_context_target() {
    let mut h = TestHarness::new(200.0, 200.0);
    let btn = h
        .tree
        .insert_with(h.root(), TestButton::new(100.0, 40.0), fixed(100.0, 40.0));
    h.frame();
    h.right_click(btn);
    assert_eq!(h.tree.context_target(), Some(btn));
    assert!(h.take::<Clicked>().is_empty(), "右键不触发 Click");
}

#[test]
fn hover_repaints_only_the_hovered_control() {
    let mut h = TestHarness::new(400.0, 400.0);
    let bg = h.tree.insert(
        h.root(),
        Border::new().background(Color::rgb(0.1, 0.1, 0.1)),
    );
    let btn = h
        .tree
        .insert_with(bg, TestButton::new(100.0, 40.0), fixed(100.0, 40.0));
    let first = h.frame().damage;
    assert_eq!(first, None, "首帧全量重绘");
    h.move_to(h.center(btn));
    let out = h.frame().clone();
    let d = out.damage.expect("悬停应产出局部损伤而非全量");
    assert!(
        d.size.width <= 104.0 + 0.01 && d.size.height <= 44.0 + 0.01,
        "损伤 {d:?} 应只覆盖按钮（含焦点视觉外扩）"
    );
    assert!(out.animating, "hover 过渡在动画中");
    h.settle();
    assert!(!h.tree.needs_frame(), "稳态后不再请求帧");
}

/// 声明式损伤（`PaintCtx::damage`）：一个节点画一大块、只改中间一小块时，
/// 损伤必须按声明收窄 —— 否则侧栏 / 列表这类「一节点多行」的控件行内悬停就整块重画。
#[test]
fn declared_damage_narrows_repaint_to_the_declared_rect() {
    /// 画满整块，但声明只损伤 40×40 的小方块（模拟「行内悬停」）。
    struct RowPainter {
        narrow: Rc<Cell<bool>>,
    }
    impl Widget for RowPainter {
        fn measure(&mut self, _ctx: &mut MeasureCtx, _available: Size) -> Size {
            Size::new(300.0, 300.0)
        }
        fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
            let rect = ctx.rect();
            scene.fill_rect(Color::rgb(0.2, 0.2, 0.2), rect);
            let hot = Rect::new(rect.origin.x, rect.origin.y + 40.0, 40.0, 40.0);
            scene.fill_rect(Color::rgb(0.8, 0.2, 0.2), hot);
            if self.narrow.get() {
                ctx.damage(hot);
            }
        }
    }

    let mut h = TestHarness::new(400.0, 400.0);
    let narrow = Rc::new(Cell::new(false));
    let row = h.tree.insert(
        h.root(),
        RowPainter {
            narrow: narrow.clone(),
        },
    );
    h.frame();
    // 先在「不声明」的帧上拿到整块口径的基线。
    h.tree.invalidate_paint(row);
    let wide = h.frame().damage.expect("应产出损伤");
    assert!(
        wide.size.width >= 300.0 && wide.size.height >= 300.0,
        "未声明时按绘制范围整块报：{wide:?}"
    );
    // 声明之后：只损伤声明区（上一帧声明 ∪ 本帧声明）。
    narrow.set(true);
    h.tree.invalidate_paint(row);
    let out = h.frame().clone();
    let d = out.damage.expect("声明帧仍应有损伤");
    assert!(
        d.size.width <= 40.5 && d.size.height <= 40.5,
        "声明后损伤应收窄到 40×40，实际 {d:?}"
    );
    assert!(
        (d.origin.x - 0.0).abs() < 0.5 && (d.origin.y - 40.0).abs() < 0.5,
        "声明区应对准行内小方块，实际 {d:?}"
    );
    // 从声明退回未声明：按整块重画，避免声明漏掉的变化留在屏上。
    narrow.set(false);
    h.tree.invalidate_paint(row);
    let back = h.frame().damage.expect("退回帧应有损伤");
    assert!(
        back.size.width >= 300.0 && back.size.height >= 300.0,
        "不再声明时退回整块：{back:?}"
    );
}

// ── 焦点 ──────────────────────────────────────────────────────────────────────

#[test]
fn tab_order_follows_tree_and_skips_disabled_and_hidden() {
    let mut h = TestHarness::new(400.0, 400.0);
    let col = h.tree.insert(h.root(), Stack::column());
    let a = h.tree.insert(col, TestButton::new(50.0, 20.0));
    let b = h.tree.insert(col, TestButton::new(50.0, 20.0));
    let c = h.tree.insert(col, TestButton::new(50.0, 20.0));
    let d = h.tree.insert(col, TestButton::new(50.0, 20.0));
    h.tree.set_enabled(b, false);
    h.tree.update_props(c, |p| p.visible = false);
    h.frame();
    h.tab();
    assert_eq!(h.tree.focused(), Some(a));
    h.tab();
    assert_eq!(h.tree.focused(), Some(d));
    h.tab();
    assert_eq!(h.tree.focused(), Some(a), "越过末尾环绕");
    h.shift_tab();
    assert_eq!(h.tree.focused(), Some(d));
}

#[test]
fn enter_on_focused_control_activates_it() {
    let mut h = TestHarness::new(200.0, 200.0);
    let btn = h.tree.insert(h.root(), TestButton::new(50.0, 20.0));
    h.frame();
    h.tab();
    assert!(h.key(Key::Enter));
    assert_eq!(h.take::<Clicked>(), vec![(btn, Clicked)]);
}

#[test]
fn focus_visual_only_for_keyboard_focus() {
    let mut h = TestHarness::new(200.0, 200.0);
    let btn = h
        .tree
        .insert_with(h.root(), TestButton::new(50.0, 20.0), fixed(50.0, 20.0));
    h.frame();
    let strokes = |h: &TestHarness| {
        h.last
            .scene
            .commands
            .iter()
            .filter_map(|c| match c {
                SceneCommand::StrokeRect { rect, thickness, .. } => Some((*rect, *thickness)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    h.click(btn);
    assert_eq!(h.tree.focused(), Some(btn));
    assert_eq!(strokes(&h).len(), 0, "指针聚焦不画焦点视觉");
    h.tab(); // 唯一可聚焦项 → 环绕回自身，转为键盘焦点
    // 正典 §Ⅳ 双层焦点视觉：外 2px + 内 1px（内矩形外缩 2px）。
    let s = strokes(&h);
    assert_eq!(s.len(), 2, "键盘焦点画外 + 内两条描边");
    assert_eq!(s[0].1, 2.0, "外圈 2px");
    assert_eq!(s[1].1, 1.0, "内圈 1px");
    let outer = s[0].0;
    let inner = s[1].0;
    assert_eq!(inner.origin.x, outer.origin.x + 2.0, "内圈外缩 2px");
    assert_eq!(inner.size.width, outer.size.width - 4.0);
}

#[test]
fn removing_focused_node_clears_focus_and_invalidates_id() {
    let mut h = TestHarness::new(200.0, 200.0);
    let btn = h.tree.insert(h.root(), TestButton::new(50.0, 20.0));
    h.frame();
    h.tab();
    h.tree.remove(btn);
    h.frame();
    assert_eq!(h.tree.focused(), None);
    assert!(h.tree.get::<TestButton>(btn).is_none(), "悬垂 id 查不到");
    // 槽位复用后旧 id 仍查不到新节点。
    let other = h.tree.insert(h.root(), TestButton::new(1.0, 1.0));
    assert_ne!(other, btn);
    assert!(h.tree.get::<TestButton>(btn).is_none());
}

// ── 覆盖层 ────────────────────────────────────────────────────────────────────

fn panel() -> Border {
    Border::new().background(Color::rgb(0.3, 0.3, 0.3))
}

#[test]
fn popup_is_placed_below_anchor_and_clamped_into_surface() {
    let mut h = TestHarness::new(300.0, 200.0);
    let btn = h
        .tree
        .insert_with(h.root(), TestButton::new(80.0, 30.0), fixed(80.0, 30.0));
    h.tree
        .update_props(btn, |p| p.margin = Insets::new(250.0, 20.0, 0.0, 0.0));
    h.frame();
    let pop = h.tree.open_popup(
        panel(),
        PopupSpec::default().with_anchor(Some(btn)).with_gap(4.0),
    );
    let inner = h
        .tree
        .insert_with(pop, TestButton::new(120.0, 60.0), fixed(120.0, 60.0));
    h.frame();
    let r = h.rect(pop);
    assert_eq!(r.origin.y, h.rect(btn).bottom() + 4.0);
    assert!(r.right() <= 300.0, "面板夹进表面 {r:?}");
    assert_eq!(h.tree.hit(h.center(inner)), Some(inner), "覆盖层优先命中");
}

#[test]
fn click_outside_light_dismisses_and_is_swallowed() {
    let mut h = TestHarness::new(300.0, 300.0);
    let under = h
        .tree
        .insert_with(h.root(), TestButton::new(300.0, 300.0), fixed(300.0, 300.0));
    h.frame();
    let pop = h.tree.open_popup(panel(), PopupSpec::default());
    h.tree
        .insert_with(pop, TestButton::new(50.0, 50.0), fixed(50.0, 50.0));
    h.frame();
    h.click_at(Point::new(5.0, 5.0));
    let acts = h.take_actions();
    assert!(
        acts.iter()
            .any(|(id, a)| *id == pop && a.is::<PopupDismissed>())
    );
    assert!(
        !acts.iter().any(|(id, a)| *id == under && a.is::<Clicked>()),
        "关闭弹层的那次点击被吞掉"
    );
    assert!(!h.tree.contains(pop));
}

#[test]
fn modal_popup_swallows_outside_click_and_traps_focus() {
    let mut h = TestHarness::new(300.0, 300.0);
    let outside = h.tree.insert(h.root(), TestButton::new(50.0, 20.0));
    h.frame();
    let pop = h.tree.open_popup(
        panel(),
        PopupSpec::default().with_modal(true),
    );
    let col = h.tree.insert(pop, Stack::column());
    let a = h.tree.insert(col, TestButton::new(50.0, 20.0));
    let b = h.tree.insert(col, TestButton::new(50.0, 20.0));
    h.frame();
    h.click_at(Point::new(1.0, 299.0));
    assert!(h.tree.contains(pop), "模态弹层点外部不关闭");
    for _ in 0..4 {
        h.tab();
        let f = h.tree.focused().unwrap();
        assert!(
            f == a || f == b,
            "焦点不得逃出模态弹层（得到 {f:?}，外部 {outside:?}）"
        );
    }
}

#[test]
fn escape_closes_topmost_popup() {
    let mut h = TestHarness::new(300.0, 300.0);
    h.frame();
    let pop = h.tree.open_popup(panel(), PopupSpec::default());
    h.frame();
    assert!(h.key(Key::Escape));
    assert!(!h.tree.contains(pop));
}

// ── 通用保险断言自检 ───────────────────────────────────────────────────────────

#[test]
fn builtin_widgets_pass_the_insurance_assertions() {
    let mut h = TestHarness::new(320.0, 240.0);
    let border = h.tree.insert_with(
        h.root(),
        Border::new()
            .background(Color::rgb(0.2, 0.2, 0.2))
            .padding(Insets::all(8.0)),
        fixed(200.0, 60.0),
    );
    let label = h.tree.insert(
        border,
        Label::new("一段很长很长很长很长很长很长很长的中文标签，必须省略而不是溢出"),
    );
    h.frame();
    h.assert_contained();
    h.assert_no_hit_outside(border);
    h.assert_paint_within(border, Insets::ZERO);
    h.assert_paint_within(label, Insets::ZERO);
    assert!(h.rect(label).size.width <= 184.0);
}

#[test]
#[should_panic(expected = "绘制越界")]
fn paint_assertion_catches_overflowing_widget() {
    // 反向自检：断言本身必须抓得到越界者，防「检查形同虚设」。
    struct Overflowing;
    impl Widget for Overflowing {
        fn measure(&mut self, _: &mut MeasureCtx, _: Size) -> Size {
            Size::new(10.0, 10.0)
        }
        fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
            let r = ctx.rect();
            scene.fill_rect(
                Color::rgb(1.0, 0.0, 0.0),
                Rect::new(r.origin.x, r.origin.y, 100.0, 100.0),
            );
        }
    }
    let mut h = TestHarness::new(200.0, 200.0);
    let id = h.tree.insert_with(h.root(), Overflowing, fixed(10.0, 10.0));
    h.frame();
    h.assert_paint_within(id, Insets::ZERO);
}

// ── 动画暂停 ──────────────────────────────────────────────────────────────────

/// 永远在动画的控件（模拟不确定进度环）。
struct Spinner {
    ticks: Rc<Cell<u32>>,
}

impl Widget for Spinner {
    fn measure(&mut self, _: &mut MeasureCtx, _: Size) -> Size {
        Size::new(20.0, 20.0)
    }
    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        ctx.request_anim_frame();
        scene.fill_rect(Color::rgb(1.0, 1.0, 1.0), ctx.rect());
    }
    fn update(&mut self, ctx: &mut UpdateCtx, _dt: f64) {
        self.ticks.set(self.ticks.get() + 1);
        ctx.invalidate_paint();
        ctx.request_anim_frame();
    }
}

#[test]
fn hidden_animation_is_parked_and_resumes_when_shown() {
    let mut h = TestHarness::new(200.0, 200.0);
    let ticks = Rc::new(Cell::new(0));
    let s = h.tree.insert(
        h.root(),
        Spinner {
            ticks: ticks.clone(),
        },
    );
    h.frame();
    h.frame();
    assert!(h.tree.needs_frame());
    h.tree.update_props(s, |p| p.visible = false);
    h.frame();
    h.frame();
    assert!(!h.tree.needs_frame(), "隐藏后不再请求帧");
    let parked_at = ticks.get();
    h.frame();
    assert_eq!(ticks.get(), parked_at, "隐藏期间不 tick");
    h.tree.update_props(s, |p| p.visible = true);
    h.frame();
    h.frame();
    assert!(ticks.get() > parked_at, "重新可见后恢复");
    assert!(h.tree.needs_frame());
}

// ── 弹层关闭通知与焦点交还 ────────────────────────────────────────────────────

/// 记录收到的 PopupClosed 次数的锚点控件。
struct Anchor {
    closed: Rc<Cell<u32>>,
}

impl Widget for Anchor {
    fn measure(&mut self, _: &mut MeasureCtx, _: Size) -> Size {
        Size::new(80.0, 30.0)
    }
    fn paint(&mut self, _: &mut PaintCtx, _: &mut Scene) {}
    fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
        match event {
            Event::PopupClosed { .. } => self.closed.set(self.closed.get() + 1),
            Event::Click => {
                let p = ctx.open_popup(
                    Border::new().background(Color::rgb(0.3, 0.3, 0.3)),
                    PopupSpec::default(),
                );
                let _ = p;
            }
            _ => {}
        }
    }
    fn focusable(&self) -> bool {
        true
    }
}

#[test]
fn closing_popup_notifies_anchor_and_returns_focus() {
    let mut h = TestHarness::new(300.0, 300.0);
    let closed = Rc::new(Cell::new(0));
    let a = h.tree.insert_with(
        h.root(),
        Anchor {
            closed: closed.clone(),
        },
        fixed(80.0, 30.0),
    );
    h.frame();
    h.click(a);
    let pop = h.tree.popups().next().expect("点击应打开弹层");
    let inner = h.tree.insert(pop, TestButton::new(40.0, 20.0));
    h.frame();
    h.tree.focus(inner, true);
    assert!(h.key(Key::Escape), "Esc 关闭弹层");
    assert_eq!(closed.get(), 1, "锚点收到 PopupClosed");
    assert_eq!(h.tree.focused(), Some(a), "焦点交还锚点");
    // 程序化关闭同样通知。
    h.click(a);
    let pop2 = h.tree.popups().next().unwrap();
    h.tree.close_popup(pop2);
    assert_eq!(closed.get(), 2);
}

// ── 弹层方位放置与跨节点编辑 ──────────────────────────────────────────────────

fn anchor_at(h: &mut TestHarness, x: f32, y: f32) -> kanesumi_element::WidgetId {
    let a = h
        .tree
        .insert_with(h.root(), TestButton::new(40.0, 20.0), fixed(40.0, 20.0));
    h.tree
        .update_props(a, |p| p.margin = Insets::new(x, y, 0.0, 0.0));
    h.frame();
    a
}

fn open(h: &mut TestHarness, spec: PopupSpec) -> kanesumi_element::WidgetId {
    let p = h.tree.open_popup(panel(), spec);
    h.tree
        .insert_with(p, TestButton::new(100.0, 50.0), fixed(100.0, 50.0));
    h.frame();
    p
}

#[test]
fn popup_side_and_alignment() {
    use kanesumi_element::PopupSide;
    let mut h = TestHarness::new(400.0, 300.0);
    let a = anchor_at(&mut h, 150.0, 120.0); // 锚点 (150,120) 40×20
    // 上方居中：x = 150 + (40-100)/2 = 120，y = 120 - 4 - 50 = 66
    let p = open(
        &mut h,
        PopupSpec::default()
            .with_anchor(Some(a))
            .with_side(PopupSide::Top)
            .with_align(Align::Center)
            .with_gap(4.0),
    );
    assert_eq!(h.rect(p), Rect::new(120.0, 66.0, 100.0, 50.0));
    h.tree.close_popup(p);
    // 右侧、下缘对齐：x = 190 + 4，y = 120 + 20 - 50 = 90
    let p = open(
        &mut h,
        PopupSpec::default()
            .with_anchor(Some(a))
            .with_side(PopupSide::Right)
            .with_align(Align::End)
            .with_gap(4.0),
    );
    assert_eq!(h.rect(p), Rect::new(194.0, 90.0, 100.0, 50.0));
}

#[test]
fn popup_flips_to_opposite_side_when_it_does_not_fit() {
    use kanesumi_element::PopupSide;
    let mut h = TestHarness::new(400.0, 300.0);
    let a = anchor_at(&mut h, 350.0, 10.0); // 贴右上角
    // 首选右侧放不下 → 翻左：x = 350 - 100 = 250
    let p = open(
        &mut h,
        PopupSpec::default().with_anchor(Some(a)).with_side(PopupSide::Right),
    );
    assert_eq!(h.rect(p).origin.x, 250.0);
    h.tree.close_popup(p);
    // 首选上方放不下 → 翻下：y = 30
    let p = open(
        &mut h,
        PopupSpec::default().with_anchor(Some(a)).with_side(PopupSide::Top),
    );
    assert_eq!(h.rect(p).origin.y, 30.0);
}

/// 键入时更新另一个节点（建议弹层）的输入框模拟。
struct Typer {
    target: Option<kanesumi_element::WidgetId>,
}

impl Widget for Typer {
    fn measure(&mut self, _: &mut MeasureCtx, _: Size) -> Size {
        Size::new(100.0, 30.0)
    }
    fn paint(&mut self, _: &mut PaintCtx, _: &mut Scene) {}
    fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
        if let (Event::Commit { text }, Some(t)) = (event, self.target) {
            ctx.edit::<Label, _>(t, |l, e| {
                l.text = text.clone();
                e.invalidate_paint();
            });
            ctx.set_handled();
        }
    }
    fn focusable(&self) -> bool {
        true
    }
}

#[test]
fn event_ctx_can_edit_another_widget_while_focus_stays() {
    let mut h = TestHarness::new(300.0, 200.0);
    let label = h.tree.insert(h.root(), Label::new("旧"));
    let typer = h.tree.insert(
        h.root(),
        Typer {
            target: Some(label),
        },
    );
    h.frame();
    h.tab();
    assert_eq!(h.tree.focused(), Some(typer));
    h.type_text("新");
    assert_eq!(h.tree.get::<Label>(label).unwrap().text, "新");
    assert_eq!(h.tree.focused(), Some(typer), "焦点留在输入方");
}

// ── Star 等分、指针位置、模态遮罩 ──────────────────────────────────────────────

#[test]
fn star_children_share_space_equally_regardless_of_content() {
    // 内容宽 10 / 50 / 30 的三个 Star 子节点在 300 宽的行里必须等宽（XAML `*`）。
    let mut h = TestHarness::new(300.0, 100.0);
    let row = h.tree.insert(h.root(), Stack::row());
    let star = LayoutProps::default().with_grow(1.0);
    let ids: Vec<_> = [10.0, 50.0, 30.0]
        .iter()
        .map(|w| h.tree.insert_with(row, TestButton::new(*w, 20.0), star))
        .collect();
    h.frame();
    for id in &ids {
        assert_eq!(h.rect(*id).size.width, 100.0);
    }
}

#[test]
fn star_weight_and_fixed_siblings() {
    // 固定 60 + Star×1 + Star×2 分 300：剩 240 → 80 / 160。
    let mut h = TestHarness::new(300.0, 100.0);
    let row = h.tree.insert(h.root(), Stack::row());
    let a = h.tree.insert(row, TestButton::new(60.0, 20.0));
    let b = h.tree.insert_with(
        row,
        TestButton::new(5.0, 20.0),
        LayoutProps::default().with_grow(1.0),
    );
    let c = h.tree.insert_with(
        row,
        TestButton::new(5.0, 20.0),
        LayoutProps::default().with_grow(2.0),
    );
    h.frame();
    assert_eq!(h.rect(a).size.width, 60.0);
    assert_eq!(h.rect(b).size.width, 80.0);
    assert_eq!(h.rect(c).size.width, 160.0);
}

#[test]
fn pointer_position_is_tracked() {
    let mut h = TestHarness::new(200.0, 200.0);
    h.frame();
    assert_eq!(h.tree.pointer(), None);
    h.move_to(Point::new(12.0, 34.0));
    assert_eq!(h.tree.pointer(), Some(Point::new(12.0, 34.0)));
}

#[test]
fn modal_scrim_is_drawn_between_content_and_popup() {
    let mut h = TestHarness::new(300.0, 200.0);
    h.tree.insert(
        h.root(),
        Border::new().background(Color::rgb(0.1, 0.1, 0.1)),
    );
    h.frame();
    let p = h.tree.open_popup(
        panel(),
        PopupSpec::default().with_modal(true).with_scrim(true),
    );
    h.tree
        .insert_with(p, TestButton::new(50.0, 50.0), fixed(50.0, 50.0));
    let out = h.frame().clone();
    assert_eq!(out.damage, None, "遮罩出现整面重画");
    let scrim = h.tree.theme().overlay_color;
    let cmds = &out.scene.commands;
    let i = cmds
        .iter()
        .position(|c| matches!(c, SceneCommand::FillRect { color, rect, .. } if *color == scrim && rect.size.width == 300.0))
        .expect("应画出整面遮罩");
    let panel_i = cmds
        .iter()
        .rposition(|c| matches!(c, SceneCommand::FillRect { color, .. } if *color == Color::rgb(0.3, 0.3, 0.3)))
        .unwrap();
    assert!(panel_i > i, "弹层面板画在遮罩之上");
    h.tree.close_popup(p);
    let out = h.frame().clone();
    assert!(
        !out.scene
            .commands
            .iter()
            .any(|c| matches!(c, SceneCommand::FillRect { color, .. } if *color == scrim))
    );
}


// ── 弹层分离（外壳以 xdg_popup 承载弹层）──────────────────────────────────────

#[test]
fn detached_popup_is_placed_in_bounds_and_composed_separately() {
    // 30px 高的「顶栏」：放置区放大到 800x600 后，面板落在表面之外，主 Scene 不含它。
    let mut h = TestHarness::new(800.0, 30.0);
    h.tree.set_popup_bounds(Some(Rect::new(0.0, 0.0, 800.0, 600.0)));
    h.tree.set_detached_popups(true);
    let anchor = h.tree.insert_with(h.root(), TestButton::new(80.0, 30.0), fixed(80.0, 30.0));
    h.frame();
    let p = h.tree.open_popup(panel(), PopupSpec::default().with_anchor(Some(anchor)));
    h.tree.insert_with(p, TestButton::new(120.0, 200.0), fixed(120.0, 200.0));
    let out = h.frame().clone();
    let r = h.rect(p);
    assert!(r.origin.y >= 30.0 - 0.5 && r.size.height >= 200.0, "面板在锚点下方、未被 30px 表面压扁 {r:?}");
    let panel_color = Color::rgb(0.3, 0.3, 0.3);
    assert!(
        !out.scene.commands.iter().any(|c| matches!(c, SceneCommand::FillRect { color, .. } if *color == panel_color)),
        "分离模式：主 Scene 不画弹层"
    );
    let ps = h.tree.popup_scene(p).expect("弹层 Scene");
    let fill = ps
        .commands
        .iter()
        .find_map(|c| match c {
            SceneCommand::FillRect { color, rect, .. } if *color == panel_color => Some(*rect),
            _ => None,
        })
        .expect("弹层 Scene 含面板背景");
    let ext = h.tree.popup_extent(p).unwrap();
    assert!(ext.origin.x <= r.origin.x && ext.origin.y <= r.origin.y, "范围含节点矩形 {ext:?} ⊇ {r:?}");
    assert_eq!(
        (fill.origin.x, fill.origin.y),
        (r.origin.x - ext.origin.x, r.origin.y - ext.origin.y),
        "弹层 Scene 以绘制范围左上为原点"
    );
    // 命中仍在树坐标里工作：表面之外的点命中弹层内容。
    assert!(h.tree.hit(Point::new(r.origin.x + 10.0, r.origin.y + 10.0)).is_some());
}

// ── 主题令牌（ThemeResource）：切换主题后页面背景 / 文字跟随 ───────────────────

// ── compose 剔除（k-perf 第 2 步）─────────────────────────────────────────────

/// 固定色块、可聚焦（hover 触发重画）的标记控件。
struct Marker {
    color: Color,
}

impl Widget for Marker {
    fn measure(&mut self, _: &mut MeasureCtx, _: Size) -> Size {
        Size::new(50.0, 50.0)
    }
    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        scene.fill_rect(self.color, ctx.rect());
    }
    fn focusable(&self) -> bool {
        true
    }
}

fn has_color(scene: &Scene, color: Color) -> bool {
    scene
        .commands
        .iter()
        .any(|c| matches!(c, SceneCommand::FillRect { color: cc, .. } if *cc == color))
}

/// 最小滚动容器：子节点按 `offset` 排在视口之外（`scrolls_children`），并裁剪。
struct FakeScroll {
    offset: f32,
}

impl Widget for FakeScroll {
    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
        for c in ctx.children() {
            ctx.measure_child(c, Size::new(available.width, f32::INFINITY));
        }
        available
    }
    fn arrange(&mut self, ctx: &mut ArrangeCtx, rect: Rect) {
        let mut cursor = rect.origin.y - self.offset;
        for c in ctx.children() {
            let d = ctx.measure_child(c, rect.size);
            ctx.arrange_child(c, Rect::new(rect.origin.x, cursor, rect.size.width, d.height));
            cursor += d.height;
        }
    }
    fn paint(&mut self, _: &mut PaintCtx, _: &mut Scene) {}
    fn scrolls_children(&self) -> bool {
        true
    }
}

#[test]
fn compose_culls_children_outside_scroll_viewport() {
    let mut h = TestHarness::new(200.0, 200.0);
    let sv = h.tree.insert_with(
        h.root(),
        FakeScroll { offset: 0.0 },
        LayoutProps::default()
            .with_width(Some(200.0))
            .with_height(Some(200.0))
            .with_h_align(Align::Start)
            .with_v_align(Align::Start),
    );
    let red = Color::rgb(1.0, 0.0, 0.0);
    let green = Color::rgb(0.0, 1.0, 0.0);
    h.tree.insert_with(
        sv,
        Border::new().background(red),
        LayoutProps::default().with_height(Some(100.0)),
    );
    h.tree.insert_with(
        sv,
        Border::new().background(green),
        LayoutProps::default().with_height(Some(100.0)),
    );
    h.frame();
    assert!(has_color(&h.last.scene, red) && has_color(&h.last.scene, green));

    // 滚出第一个色块：视口外子节点整棵跳过，命令不再出现在 Scene。
    h.tree
        .edit::<FakeScroll, _>(sv, |s, _| s.offset = 100.0);
    let out = h.frame().clone();
    assert!(!has_color(&out.scene, red), "视口外色块不得进 Scene");
    assert!(has_color(&out.scene, green), "视口内色块仍在 Scene");
}

#[test]
fn compose_local_damage_frame_excludes_non_intersecting_nodes() {
    let mut h = TestHarness::new(400.0, 400.0);
    let bg = Color::rgb(0.1, 0.1, 0.1);
    h.tree.insert(h.root(), Border::new().background(bg));
    let red = Color::rgb(1.0, 0.0, 0.0);
    let blue = Color::rgb(0.0, 0.0, 1.0);
    let m1 = h.tree.insert_with(
        h.root(),
        Marker { color: red },
        LayoutProps::default()
            .with_width(Some(50.0))
            .with_height(Some(50.0))
            .with_margin(Insets::new(10.0, 10.0, 0.0, 0.0))
            .with_h_align(Align::Start)
            .with_v_align(Align::Start),
    );
    h.tree.insert_with(
        h.root(),
        Marker { color: blue },
        LayoutProps::default()
            .with_width(Some(50.0))
            .with_height(Some(50.0))
            .with_margin(Insets::new(300.0, 300.0, 0.0, 0.0))
            .with_h_align(Align::Start)
            .with_v_align(Align::Start),
    );
    let first = h.frame().clone();
    assert_eq!(first.damage, None, "首帧全量");
    assert!(has_color(&first.scene, blue));

    // 默认不按 damage 剔除（整幅消费方 —— wgpu 直出 / 快照 —— 拿到的 Scene 必须完整）。
    h.move_to(h.center(m1));
    let out = h.frame().clone();
    assert!(out.damage.is_some(), "悬停应产出局部 damage");
    assert!(has_color(&out.scene, blue), "未开 damage_cull 时局部帧也须完整");

    // 开启后（外壳确认 CPU 局部光栅）：只含与 damage 相交的节点（近处红，不含远处蓝）。
    h.tree.set_damage_cull(true);
    h.move_to(Point::new(390.0, 10.0));
    h.frame();
    h.move_to(h.center(m1));
    let out = h.frame().clone();
    assert!(out.damage.is_some(), "悬停应产出局部 damage");
    assert!(has_color(&out.scene, red));
    assert!(!has_color(&out.scene, blue), "damage 外节点不得进 Scene");

    // 全量帧不受影响：强制 full_repaint 后蓝块重新出现。
    h.tree.set_theme(*h.tree.theme());
    let full = h.frame().clone();
    assert_eq!(full.damage, None);
    assert!(has_color(&full.scene, blue), "全量帧不剔除");
}

/// 记录 `paint` 调用次数的可聚焦色块（脏集合定向重画的判据）。
struct PaintCounter {
    paints: Rc<Cell<u32>>,
    color: Color,
}

impl Widget for PaintCounter {
    fn measure(&mut self, _: &mut MeasureCtx, _: Size) -> Size {
        Size::new(40.0, 40.0)
    }
    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        self.paints.set(self.paints.get() + 1);
        scene.fill_rect(self.color, ctx.rect());
    }
    fn focusable(&self) -> bool {
        true
    }
}

#[test]
fn dirty_set_repaints_only_affected_node() {
    let mut h = TestHarness::new(400.0, 400.0);
    let pa = Rc::new(Cell::new(0));
    let pb = Rc::new(Cell::new(0));
    let a = h.tree.insert_with(
        h.root(),
        PaintCounter {
            paints: pa.clone(),
            color: Color::rgb(1.0, 0.0, 0.0),
        },
        LayoutProps::default()
            .with_width(Some(40.0))
            .with_height(Some(40.0))
            .with_margin(Insets::new(10.0, 10.0, 0.0, 0.0))
            .with_h_align(Align::Start)
            .with_v_align(Align::Start),
    );
    h.tree.insert_with(
        h.root(),
        PaintCounter {
            paints: pb.clone(),
            color: Color::rgb(0.0, 0.0, 1.0),
        },
        LayoutProps::default()
            .with_width(Some(40.0))
            .with_height(Some(40.0))
            .with_margin(Insets::new(200.0, 200.0, 0.0, 0.0))
            .with_h_align(Align::Start)
            .with_v_align(Align::Start),
    );
    h.frame();
    h.frame();
    let (ca, cb) = (pa.get(), pb.get());
    assert!(ca >= 1 && cb >= 1, "首帧两节点都画过");

    // 悬停 a：只重画 a，b 的 paint 不再被调用（旧实现每帧整树递归但 b 未失效，
    // 此处验证待绘集合语义 —— b 既不入队也不重画）。
    h.move_to(h.center(a));
    h.frame();
    assert!(pa.get() > ca, "悬停节点重画");
    assert_eq!(pb.get(), cb, "无关节点不得重画");
}

#[test]
fn hidden_node_is_not_painted_and_repaints_when_shown() {
    let mut h = TestHarness::new(200.0, 200.0);
    let p = Rc::new(Cell::new(0));
    let id = h.tree.insert_with(
        h.root(),
        PaintCounter {
            paints: p.clone(),
            color: Color::rgb(1.0, 0.0, 0.0),
        },
        LayoutProps::default()
            .with_width(Some(40.0))
            .with_height(Some(40.0))
            .with_h_align(Align::Start)
            .with_v_align(Align::Start),
    );
    h.frame();
    let baseline = p.get();
    assert!(baseline >= 1);

    h.tree.update_props(id, |pr| pr.visible = false);
    h.frame();
    h.frame();
    assert_eq!(p.get(), baseline, "隐藏期间不绘制");

    h.tree.update_props(id, |pr| pr.visible = true);
    h.frame();
    assert!(p.get() > baseline, "重新可见后重画");
}

#[test]
fn theme_tokens_reskin_on_set_theme() {
    use kanesumi_core::{Accent, MetroTheme, ThemeColor};
    let mut h = TestHarness::new(200.0, 100.0);
    h.tree.insert(h.root(), Border::new().background(ThemeColor::Background));
    let dark = *h.tree.theme();
    let out = h.frame().clone();
    assert!(out.scene.commands.iter().any(|c| matches!(c, SceneCommand::FillRect { color, .. } if *color == dark.colors.background)));
    let light = MetroTheme::light(Accent::default());
    h.tree.set_theme(light);
    let out = h.frame().clone();
    assert!(
        out.scene.commands.iter().any(|c| matches!(c, SceneCommand::FillRect { color, .. } if *color == light.colors.background)),
        "令牌背景随主题切换"
    );
    assert!(
        !out.scene.commands.iter().any(|c| matches!(c, SceneCommand::FillRect { color, .. } if *color == dark.colors.background)),
        "旧主题色不残留"
    );
}

// ── realize 实现钩子（§Ⅳ-bis）───────────────────────────────────────────────

/// 虚拟化容器夹具：记录 realize 调用次数；`keep` 为真时保留一个可聚焦子控件，否则移除。
struct Realizer {
    calls: Rc<Cell<u32>>,
    keep: Rc<Cell<bool>>,
    child: Option<kanesumi_element::WidgetId>,
}

impl Widget for Realizer {
    fn measure(&mut self, _ctx: &mut MeasureCtx, available: Size) -> Size {
        available
    }
    fn paint(&mut self, _ctx: &mut PaintCtx, _scene: &mut Scene) {}
    fn wants_realize(&self) -> bool {
        true
    }
    fn realize(&mut self, ctx: &mut kanesumi_element::RealizeCtx) {
        self.calls.set(self.calls.get() + 1);
        if self.keep.get() {
            if self.child.is_none() {
                self.child = Some(ctx.insert_child(TestButton::new(40.0, 40.0)));
            }
        } else {
            self.child = None;
            for c in ctx.children() {
                ctx.remove_child(c);
            }
        }
    }
}

#[test]
fn realize_runs_only_when_marked() {
    let calls = Rc::new(Cell::new(0));
    let mut h = TestHarness::new(200.0, 200.0);
    let id = h.tree.insert(
        h.root(),
        Realizer {
            calls: calls.clone(),
            keep: Rc::new(Cell::new(true)),
            child: None,
        },
    );
    h.frame();
    assert_eq!(calls.get(), 1, "首帧 realize 一次");
    h.frame();
    h.frame();
    assert_eq!(calls.get(), 1, "无失效不重复 realize");
    h.tree.edit::<Realizer, _>(id, |_r, ctx| ctx.invalidate_measure());
    h.frame();
    assert_eq!(calls.get(), 2, "标记后 realize 一次");
    assert!(!h.tree.children(id).is_empty(), "realize 插入了子节点");
}

#[test]
fn removed_child_releases_focus() {
    let keep = Rc::new(Cell::new(true));
    let mut h = TestHarness::new(200.0, 200.0);
    let id = h.tree.insert(
        h.root(),
        Realizer {
            calls: Rc::new(Cell::new(0)),
            keep: keep.clone(),
            child: None,
        },
    );
    h.frame();
    let child = h.tree.children(id)[0];
    assert!(h.tree.focus(child, false));
    assert_eq!(h.tree.focused(), Some(child));
    keep.set(false);
    h.tree.edit::<Realizer, _>(id, |_r, ctx| ctx.invalidate_measure());
    h.frame();
    assert!(h.tree.children(id).is_empty(), "realize 移除了子节点");
    assert_eq!(h.tree.focused(), None, "被移除的焦点子节点已从焦点表清理");
}

// ── 帧调度：帧内失效不被吞（k-frameclock）─────────────────────────────────────
//
// `frame` 只清「帧开始前就存在」的 dirty；帧内（measure / arrange / paint）新产生的失效
// 必须留到下一帧，否则 ItemsRepeater 这类在 arrange 里 invalidate_realize 的容器会不收敛。

/// 首次 measure 时调 `invalidate_measure`。
struct MeasureInvalidator {
    fired: Rc<Cell<bool>>,
}

impl Widget for MeasureInvalidator {
    fn measure(&mut self, ctx: &mut MeasureCtx, _: Size) -> Size {
        if !self.fired.get() {
            self.fired.set(true);
            ctx.invalidate_measure();
        }
        Size::new(30.0, 20.0)
    }
    fn paint(&mut self, _ctx: &mut PaintCtx, _scene: &mut Scene) {}
}

/// 首次 arrange 时调 `invalidate_realize`（ItemsRepeater 场景）。
struct ArrangeRealizeInvalidator {
    fired: Rc<Cell<bool>>,
}

impl Widget for ArrangeRealizeInvalidator {
    fn measure(&mut self, _: &mut MeasureCtx, _: Size) -> Size {
        Size::new(30.0, 20.0)
    }
    fn arrange(&mut self, ctx: &mut ArrangeCtx, _rect: Rect) {
        if !self.fired.get() {
            self.fired.set(true);
            ctx.invalidate_realize();
        }
    }
    fn paint(&mut self, _ctx: &mut PaintCtx, _scene: &mut Scene) {}
    fn wants_realize(&self) -> bool {
        true
    }
}

/// 首次 paint 时调 `invalidate_paint`。
struct PaintInvalidator {
    fired: Rc<Cell<bool>>,
}

impl Widget for PaintInvalidator {
    fn measure(&mut self, _: &mut MeasureCtx, _: Size) -> Size {
        Size::new(30.0, 20.0)
    }
    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        if !self.fired.get() {
            self.fired.set(true);
            ctx.invalidate_paint();
        }
        scene.fill_rect(Color::rgb(1.0, 0.0, 0.0), ctx.rect());
    }
}

#[test]
fn measure_phase_invalidation_survives_the_frame() {
    let mut h = TestHarness::new(100.0, 100.0);
    h.tree.insert(
        h.root(),
        MeasureInvalidator {
            fired: Rc::new(Cell::new(false)),
        },
    );
    h.frame();
    assert!(h.tree.needs_frame(), "帧内 measure 失效应留下下一帧");
    h.frame();
    assert!(!h.tree.needs_frame(), "失效被消费后进入空闲");
}

#[test]
fn arrange_phase_invalidation_survives_the_frame() {
    let mut h = TestHarness::new(100.0, 100.0);
    h.tree.insert(
        h.root(),
        ArrangeRealizeInvalidator {
            fired: Rc::new(Cell::new(false)),
        },
    );
    h.frame();
    assert!(h.tree.needs_frame(), "帧内 arrange 的 invalidate_realize 应留下下一帧");
    h.frame();
    assert!(!h.tree.needs_frame(), "realize 消费后进入空闲");
}

#[test]
fn paint_phase_invalidation_survives_the_frame() {
    let mut h = TestHarness::new(100.0, 100.0);
    h.tree.insert(
        h.root(),
        PaintInvalidator {
            fired: Rc::new(Cell::new(false)),
        },
    );
    h.frame();
    assert!(h.tree.needs_frame(), "帧内 paint 失效应留下下一帧");
    h.frame();
    assert!(!h.tree.needs_frame(), "失效被消费后进入空闲");
}

/// 用统一入口 `ctx.animate` 驱动的动画控件（`update` 推进；`paint` 仅在启动帧登记一次）。
struct SampleAnim {
    anim: Progress,
    kicked: bool,
}

impl Widget for SampleAnim {
    fn measure(&mut self, _: &mut MeasureCtx, _: Size) -> Size {
        Size::new(40.0, 20.0)
    }
    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        if !self.kicked && !self.anim.is_steady() {
            self.kicked = true;
            ctx.request_anim_frame();
        }
        let t = self.anim.value() as f32;
        scene.fill_rect(Color::rgb(t, t, t), ctx.rect());
    }
    fn update(&mut self, ctx: &mut UpdateCtx, _dt: f64) {
        if self.anim.is_steady() {
            return;
        }
        // 统一入口：真实时钟推进 + 未稳态自动续帧（无需手动 request_anim_frame）。
        ctx.animate(&mut self.anim);
        ctx.invalidate_paint();
    }
}

fn sample_anim<'a>(id: &kanesumi_element::WidgetId, h: &'a TestHarness) -> &'a SampleAnim {
    h.tree.get::<SampleAnim>(*id).expect("SampleAnim")
}

#[test]
fn dropped_frames_do_not_extend_animation_duration() {
    let mut h = TestHarness::new(100.0, 100.0);
    let mut anim = Progress::new(0.25);
    anim.set_target(1.0);
    let id = h.tree.insert(
        h.root(),
        SampleAnim {
            anim,
            kicked: false,
        },
    );
    h.frame(); // 启动帧：paint 登记动画（尚不推进）
    assert!(!sample_anim(&id, &h).anim.is_steady(), "启动帧后动画应仍在进行");

    // 模拟掉帧：真实时钟一次跳 120ms，再一次 130ms（外壳会把逻辑 dt 限幅到 50ms，
    // 但动画用真实 dt）—— 0.25s 必须在两次内走完，总时长不因掉帧被拉长。
    h.tree.frame(&h.engine, h.size, 0.12);
    h.tree.frame(&h.engine, h.size, 0.13);
    let s = sample_anim(&id, &h);
    assert!(s.anim.is_steady(), "两次掉帧内应完成 0.25s 动画");
    assert!((s.anim.value() - 1.0).abs() < 1e-9, "终点精确到 1.0");
}

#[test]
fn needs_frame_is_true_while_animating_and_false_after() {
    let mut h = TestHarness::new(100.0, 100.0);
    let mut anim = Progress::new(0.1);
    anim.set_target(1.0);
    let id = h.tree.insert(
        h.root(),
        SampleAnim {
            anim,
            kicked: false,
        },
    );
    h.frame();
    assert!(h.tree.needs_frame(), "动画进行中 needs_frame 恒真");
    // 步进到稳态（最多 600 帧，防死循环）。
    for _ in 0..600 {
        if sample_anim(&id, &h).anim.is_steady() && !h.tree.needs_frame() {
            break;
        }
        h.frame();
    }
    assert!(sample_anim(&id, &h).anim.is_steady(), "动画应到稳态");
    assert!(!h.tree.needs_frame(), "稳态后 needs_frame 转假");
}

/// 只用新入口、**从不** `request_anim_frame` 的示例控件：在 `paint` 里 `animate` 推进
/// 并 `invalidate_paint`，靠「帧内失效不被吞」+ 自动登记续帧直到完成。
struct PaintDrivenAnim {
    anim: Progress,
}

impl Widget for PaintDrivenAnim {
    fn measure(&mut self, _: &mut MeasureCtx, _: Size) -> Size {
        Size::new(20.0, 20.0)
    }
    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        if !self.anim.is_steady() {
            ctx.animate(&mut self.anim);
            ctx.invalidate_paint();
        }
        let t = self.anim.value() as f32;
        scene.fill_rect(Color::rgb(t, 0.0, 0.0), ctx.rect());
    }
}

#[test]
fn entry_only_control_plays_full_animation_without_manual_frame_requests() {
    let mut h = TestHarness::new(100.0, 100.0);
    let mut anim = Progress::new(0.1);
    anim.set_target(1.0);
    let id = h.tree.insert(h.root(), PaintDrivenAnim { anim });
    h.frame();
    for _ in 0..600 {
        if h.tree.get::<PaintDrivenAnim>(id).unwrap().anim.is_steady() {
            break;
        }
        h.frame();
    }
    assert!(
        h.tree.get::<PaintDrivenAnim>(id).unwrap().anim.is_steady(),
        "仅用新入口也应播完动画"
    );
    h.frame();
    assert!(!h.tree.needs_frame(), "完成后进入空闲");
}

// ── 定时器墙钟语义（k-timer-realdt：定时器按真实经过时间推进，不限幅）─────────

/// 定时器探针：点击时请求 `delay` 秒定时器；每次被 `update`（到期回调路径）计数。
/// 到期的定时器经 `request_anim` 走动画帧路径回调本节点 `update`。
struct TimerProbe {
    delay: f64,
    ticks: Rc<Cell<u32>>,
}

impl Widget for TimerProbe {
    fn measure(&mut self, _ctx: &mut MeasureCtx, _available: Size) -> Size {
        Size::new(10.0, 10.0)
    }
    fn paint(&mut self, _ctx: &mut PaintCtx, scene: &mut Scene) {
        scene.fill_rect(Color::rgb(0.1, 0.1, 0.1), Rect::new(0.0, 0.0, 10.0, 10.0));
    }
    fn update(&mut self, _ctx: &mut UpdateCtx, _dt: f64) {
        self.ticks.set(self.ticks.get() + 1);
    }
    fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
        // 用 PointerDown 而非 Click：探针没有视觉状态，Click 只投给 interactive_ancestor。
        if matches!(event, Event::PointerDown { .. }) {
            ctx.request_timer(self.delay);
            ctx.set_handled();
        }
    }
}

#[test]
fn timer_fires_after_real_elapsed_time_not_clamped_steps() {
    // 0.3 s 一次的空闲唤醒 × 1.5 s 定时器：第 5 次唤醒到期（限幅旧路要 9 s，STATE §Ⅲ #8）。
    let mut h = TestHarness::new(60.0, 60.0);
    let ticks = Rc::new(Cell::new(0));
    let id = h.tree.insert(h.root(), TimerProbe { delay: 1.5, ticks: ticks.clone() });
    h.frame();
    h.click(id); // 点击武装定时器（update 只对动画队列节点回调，挂载首帧不跑）
    assert_eq!(ticks.get(), 0);
    // click 内部的收尾帧以 dt = 1/60 走了一次 tick_timers，起点即 1.5 − 1/60。
    assert!(
        h.tree.next_timer().is_some_and(|t| (t - (1.5 - 1.0 / 60.0)).abs() < 1e-9),
        "武装后剩余应约 1.4833 s，得到 {:?}",
        h.tree.next_timer()
    );
    for _ in 0..4 {
        h.idle(0.3); // 累计 1.2 s，未到期
    }
    assert_eq!(ticks.get(), 0, "1.2 s 时不应到期");
    let left = h.tree.next_timer().expect("定时器应仍在");
    assert!(
        left > 0.0 && left <= 0.3 - 1.0 / 60.0 + 1e-9,
        "剩余应约 0.2833 s，得到 {left:?}"
    );
    h.idle(0.3); // 第 5 次：累计 1.5 s 到期
    assert_eq!(ticks.get(), 1, "到期触发一次 update");
    assert_eq!(h.tree.next_timer(), None, "到期后定时器移除");
    h.idle(0.3);
    assert_eq!(ticks.get(), 1, "到期后不再触发");
}

#[test]
fn suspend_resume_settles_timer_exactly_once() {
    // 挂起恢复：一次 30 s 的大步长把 1.5 s 定时器一次结算；不重复触发、不 panic。
    let mut h = TestHarness::new(60.0, 60.0);
    let ticks = Rc::new(Cell::new(0));
    let id = h.tree.insert(h.root(), TimerProbe { delay: 1.5, ticks: ticks.clone() });
    h.frame();
    h.click(id);
    h.idle(30.0);
    assert_eq!(ticks.get(), 1, "30 s 一步长到期且只触发一次");
    assert_eq!(h.tree.next_timer(), None);
    h.idle(30.0);
    assert_eq!(ticks.get(), 1, "已到期的定时器不得重复触发");
}

#[test]
fn tooltip_delay_and_hide_expire_by_real_elapsed_time() {
    // 工具提示计时与控件定时器同路（tick_timers）：500 ms 延迟、5 s 隐藏，都按真实时间到期。
    let mut h = TestHarness::new(120.0, 80.0);
    let b = h.tree.insert(h.root(), TestButton::new(50.0, 40.0));
    h.tree.set_tooltip(b, "提示");
    h.frame();
    h.move_to(h.center(b)); // 悬停 → 武装显示计时
    assert_eq!(h.tree.tooltip_popup(), None, "延迟期内不显示");
    h.idle(0.2); // 0.2 s 不足
    assert_eq!(h.tree.tooltip_popup(), None);
    h.idle(0.4); // 累计 0.6 s 越过 500 ms
    assert!(h.tree.tooltip_popup().is_some(), "真实时间累计到期应显示提示");
    h.idle(2.0); // 显示后 2 s，未到 5 s
    assert!(h.tree.tooltip_popup().is_some());
    h.idle(4.0); // 累计 6 s，越过 5 s 隐藏计时
    assert_eq!(h.tree.tooltip_popup(), None, "隐藏计时按真实时间到期");
}

// ── 焦点组（任务 k-keyboard-nav，正典 §Ⅳ）───────────────────────────────────

/// 纵向组内方向键移动：跳过禁用 / 隐藏，到端不循环（键仍消费），Home / End 到首末。
#[test]
fn focus_group_arrows_move_and_skip_disabled_and_stop_at_ends() {
    let mut h = TestHarness::new(300.0, 300.0);
    let col = h.tree.insert(h.root(), Stack::column());
    h.tree.set_focus_group(col, Some(FocusGroupSpec::vertical()));
    let a = h.tree.insert(col, TestButton::new(50.0, 20.0));
    let b = h.tree.insert(col, TestButton::new(50.0, 20.0));
    let c = h.tree.insert(col, TestButton::new(50.0, 20.0));
    let d = h.tree.insert(col, TestButton::new(50.0, 20.0));
    h.tree.set_enabled(b, false);
    h.tree.update_props(c, |p| p.visible = false);
    h.frame();
    assert!(h.tree.focus(a, true));
    assert!(h.key(Key::Down), "组内方向键应被消费");
    assert_eq!(h.tree.focused(), Some(d), "禁用 b 与隐藏 c 被跳过");
    assert!(h.key(Key::Down));
    assert_eq!(h.tree.focused(), Some(d), "到端不循环：焦点停在末项");
    assert!(h.key(Key::Up));
    assert_eq!(h.tree.focused(), Some(a), "回到首项后再 Up 同样不循环");
    assert!(h.key(Key::Home));
    assert_eq!(h.tree.focused(), Some(a));
    assert!(h.key(Key::End));
    assert_eq!(h.tree.focused(), Some(d));
}

/// 组是单个 Tab 停靠位：进组落入口项（首次首项），出组跳过组内其余项，
/// Shift+Tab 回组落「上次键盘焦点」（入口记忆）。
#[test]
fn focus_group_is_single_tab_stop_with_memory() {
    let mut h = TestHarness::new(300.0, 300.0);
    let col = h.tree.insert(h.root(), Stack::column());
    h.tree.set_focus_group(col, Some(FocusGroupSpec::vertical()));
    let a = h.tree.insert(col, TestButton::new(50.0, 20.0));
    let b = h.tree.insert(col, TestButton::new(50.0, 20.0));
    let c = h.tree.insert(col, TestButton::new(50.0, 20.0));
    let d = h.tree.insert_with(h.root(), TestButton::new(50.0, 20.0), fixed(50.0, 20.0));
    h.tree.update_props(d, |p| p.margin = Insets::new(0.0, 120.0, 0.0, 0.0));
    h.frame();
    h.tab();
    assert_eq!(h.tree.focused(), Some(a), "首个停靠位是组，落组内首项");
    assert!(h.key(Key::Down));
    assert_eq!(h.tree.focused(), Some(b));
    h.tab();
    assert_eq!(h.tree.focused(), Some(d), "出组直接到组外的下一停靠位");
    h.tab();
    assert_eq!(h.tree.focused(), Some(b), "末尾环绕回组停靠位，落上次焦点（入口记忆）");
    h.shift_tab();
    assert_eq!(h.tree.focused(), Some(d));
    h.shift_tab();
    assert_eq!(h.tree.focused(), Some(b), "Shift+Tab 进组落上次焦点，不回首项");
    let _ = c;
}

/// 网格组按声明列数行主序移动：行内 Left / Right、跨行 Up / Down，行列到界不动。
#[test]
fn focus_group_grid_moves_row_major() {
    let mut h = TestHarness::new(300.0, 300.0);
    let grid = h.tree.insert(h.root(), Stack::column());
    h.tree.set_focus_group(grid, Some(FocusGroupSpec::grid(3)));
    let mut ids = Vec::new();
    for i in 0..7 {
        ids.push(h.tree.insert(grid, TestButton::new(50.0, 20.0)));
    }
    h.frame();
    assert!(h.tree.focus(ids[0], true));
    h.key(Key::Right);
    assert_eq!(h.tree.focused(), Some(ids[1]));
    h.key(Key::Down);
    assert_eq!(h.tree.focused(), Some(ids[4]), "Down 跨一行（±3）");
    h.key(Key::Down);
    assert_eq!(h.tree.focused(), Some(ids[4]), "第 1 列下方无项（末行 1 项），原地不动");
    h.key(Key::Down);
    assert_eq!(h.tree.focused(), Some(ids[4]), "到端不循环");
    h.key(Key::End);
    assert_eq!(h.tree.focused(), Some(ids[6]));
}

/// 嵌套组：外层纵向、内层横向行。行内 Right / Left 走行轴；行内 Down 穿越到
/// 外层组的下一项；外层 Down 进入行时落其入口项。
#[test]
fn focus_group_nested_group_crosses_axes_outward() {
    let mut h = TestHarness::new(300.0, 300.0);
    let outer = h.tree.insert(h.root(), Stack::column());
    h.tree.set_focus_group(outer, Some(FocusGroupSpec::vertical()));
    let above = h.tree.insert(outer, TestButton::new(50.0, 20.0));
    let row = h.tree.insert(outer, Stack::row());
    h.tree.set_focus_group(row, Some(FocusGroupSpec::horizontal()));
    let r1 = h.tree.insert(row, TestButton::new(30.0, 20.0));
    let r2 = h.tree.insert(row, TestButton::new(30.0, 20.0));
    let below = h.tree.insert(outer, TestButton::new(50.0, 20.0));
    h.frame();
    assert!(h.tree.focus(above, true));
    h.key(Key::Down);
    assert_eq!(h.tree.focused(), Some(r1), "外层 Down 进内层行，落行入口项");
    h.key(Key::Right);
    assert_eq!(h.tree.focused(), Some(r2), "行内 Right 沿行轴");
    h.key(Key::Down);
    assert_eq!(h.tree.focused(), Some(below), "行内 Down 穿越到外层纵向轴");
    h.key(Key::Up);
    assert_eq!(h.tree.focused(), Some(r2), "外层 Up 回行停靠项（上次焦点）");
    h.key(Key::Left);
    assert_eq!(h.tree.focused(), Some(r1), "回行后 Left 沿行轴");
}

/// 弹层：打开后焦点移入弹层（控件职责），方向键在弹层内的焦点组里移动；
/// 轻触关闭后焦点归还锚点（框架 `close_popup` 契约）。
#[test]
fn popup_group_focus_enters_moves_and_returns_to_anchor() {
    let mut h = TestHarness::new(300.0, 300.0);
    let anchor = h
        .tree
        .insert_with(h.root(), TestButton::new(80.0, 30.0), fixed(80.0, 30.0));
    h.frame();
    let pop = h.tree.open_popup(
        panel(),
        PopupSpec::default().with_anchor(Some(anchor)).with_light_dismiss(true),
    );
    let col = h.tree.insert(pop, Stack::column());
    h.tree.set_focus_group(col, Some(FocusGroupSpec::vertical()));
    let p1 = h.tree.insert(col, TestButton::new(50.0, 20.0));
    let p2 = h.tree.insert(col, TestButton::new(50.0, 20.0));
    h.frame();
    // 控件开弹层后自行把焦点移入（menu_flyout 等的既有模式）。
    assert!(h.tree.focus(p1, true));
    assert!(h.key(Key::Down));
    assert_eq!(h.tree.focused(), Some(p2), "弹层内的组照常工作");
    h.key(Key::Escape);
    assert!(!h.tree.contains(pop), "Esc 关闭轻触弹层");
    assert_eq!(h.tree.focused(), Some(anchor), "关闭后焦点归还锚点");
}

// ── 右键菜单（INTERACTION_CANON §Ⅱ/§Ⅵ：右键**释放**时弹，目标 = 按下命中项）───────

#[derive(Debug, Clone, Copy, PartialEq)]
enum CtxEv {
    /// `ContextRequested`（携带事件坐标）。
    ContextAt(Point),
    /// 右键 `PointerUp`。
    RightUp(Point),
}

/// 记录 ContextRequested / 右键释放到达顺序的最小目标（n1104-e4 红测）。
struct CtxProbe {
    events: Rc<std::cell::RefCell<Vec<CtxEv>>>,
}

impl Widget for CtxProbe {
    fn measure(&mut self, _: &mut MeasureCtx, _: Size) -> Size {
        Size::new(80.0, 40.0)
    }
    fn paint(&mut self, _: &mut PaintCtx, _: &mut Scene) {}
    fn event(&mut self, _ctx: &mut EventCtx, event: &Event) {
        match event {
            Event::ContextRequested { pos } => {
                self.events.borrow_mut().push(CtxEv::ContextAt(*pos));
            }
            Event::PointerUp {
                button: PointerButton::Right,
                pos,
                ..
            } => self.events.borrow_mut().push(CtxEv::RightUp(*pos)),
            _ => {}
        }
    }
    fn has_visual_states(&self) -> bool {
        true
    }
}

/// 正典 §Ⅱ/§Ⅵ：右键菜单在**释放**时出现、锚在松开点；按下不投递。
/// 交付次序 = 先 `ContextRequested` 后 `PointerUp`（librarian 桌面格子的
/// 「按下登记意图、释放弹菜单」既有流程依赖这一先后）。
#[test]
fn context_menu_fires_on_right_release_at_release_point() {
    let mut h = TestHarness::new(300.0, 200.0);
    let events = Rc::new(std::cell::RefCell::new(Vec::new()));
    h.tree.insert_with(
        h.root(),
        CtxProbe {
            events: events.clone(),
        },
        fixed(80.0, 40.0),
    );
    h.frame();
    let pa = Point::new(20.0, 10.0);
    let pb = Point::new(60.0, 30.0);
    h.tree.pointer_move(pa);
    h.tree.pointer_down(pa, PointerButton::Right, Modifiers::NONE);
    h.frame();
    assert!(
        events.borrow().is_empty(),
        "右键按下不得投 ContextRequested（正典 §Ⅱ 释放才弹）：{:?}",
        events.borrow()
    );
    h.tree.pointer_move(pb);
    h.tree.pointer_up(pb, PointerButton::Right, Modifiers::NONE);
    h.frame();
    let seen = events.borrow();
    assert_eq!(
        seen.as_slice(),
        &[CtxEv::ContextAt(pb), CtxEv::RightUp(pb)][..],
        "释放时才弹、先菜单后 ButtonUp、锚在松开点 {pb:?}：{seen:?}"
    );
}

/// 正典 §Ⅳ：弹层关闭后焦点回到触发元素；触发元素不可聚焦（Dock 条同款）时
/// 退到最近可聚焦祖先，无可聚焦祖先则清空 —— 焦点不得悬在已移除的弹层节点上。
#[test]
fn closing_popup_restores_focus_or_clears_when_anchor_not_focusable() {
    // 1) 锚点不可聚焦且无可聚焦祖先：Esc 关闭 → 焦点清空（不得悬在已移除的弹层上）。
    let mut h = TestHarness::new(300.0, 300.0);
    let rail = h
        .tree
        .insert_with(h.root(), Border::new(), fixed(200.0, 40.0));
    h.frame();
    let pop = h.tree.open_popup(
        panel(),
        PopupSpec::default().with_anchor(Some(rail)),
    );
    let item = h.tree.insert(pop, TestButton::new(50.0, 20.0));
    h.frame();
    assert!(h.tree.focus(item, true), "焦点移入弹层");
    assert!(h.key(Key::Escape), "Esc 关闭弹层");
    assert!(!h.tree.contains(pop));
    let f = h.tree.focused();
    assert!(
        f.is_none_or(|id| h.tree.contains(id)),
        "关闭后焦点不得悬在已移除的弹层节点（focused={f:?}）"
    );
    assert_eq!(f, None, "无可聚焦祖先 → 焦点清空");

    // 2) 锚点不可聚焦但有可聚焦祖先：焦点交还祖先。
    let group = h
        .tree
        .insert_with(h.root(), TestButton::new(200.0, 60.0), fixed(200.0, 60.0));
    let trigger = h.tree.insert(group, Border::new());
    h.frame();
    let pop = h.tree.open_popup(
        panel(),
        PopupSpec::default().with_anchor(Some(trigger)),
    );
    let item = h.tree.insert(pop, TestButton::new(50.0, 20.0));
    h.frame();
    assert!(h.tree.focus(item, true));
    h.key(Key::Escape);
    assert_eq!(
        h.tree.focused(),
        Some(group),
        "锚点不可聚焦时焦点退到最近可聚焦祖先"
    );
}

// ── 拖放（tp-b2）─────────────────────────────────────────────────────────────

use std::cell::RefCell;

use kanesumi_element::drag::DndActions;

/// 可拖出 / 可接收的探针控件：拖出 text/plain，接收后记录读回的字节。
struct DragProbe {
    log: Rc<RefCell<Vec<String>>>,
}

impl Widget for DragProbe {
    fn measure(&mut self, _ctx: &mut MeasureCtx, _available: Size) -> Size {
        Size::new(120.0, 40.0)
    }
    fn paint(&mut self, _ctx: &mut PaintCtx, _scene: &mut Scene) {}
    fn can_drag(&self) -> bool {
        true
    }
    fn allow_drop(&self) -> bool {
        true
    }
    fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
        match event {
            Event::DragStarting { .. } => {
                ctx.begin_drag(DndActions::COPY);
                ctx.set_drag_data("text/plain", b"drag me".to_vec());
            }
            Event::DragEnter { actions, .. } => {
                assert!(actions.contains(DndActions::COPY));
                ctx.accept_drop(DndActions::COPY);
            }
            Event::Drop { action, .. } => {
                if *action != DndActions::NONE {
                    self.log
                        .borrow_mut()
                        .push(format!("drop-action:{}", action.bits()));
                }
                ctx.request_drop("text/plain");
            }
            Event::DropData { mime, bytes } => {
                self.log
                    .borrow_mut()
                    .push(format!("{mime}:{}", String::from_utf8_lossy(bytes)));
            }
            _ => {}
        }
    }
}

#[test]
fn drag_starts_only_after_threshold() {
    let mut h = TestHarness::new(400.0, 200.0);
    let id = h.tree.insert_with(
        h.root(),
        DragProbe { log: Rc::new(RefCell::new(Vec::new())) },
        fixed(120.0, 40.0),
    );
    h.frame();
    let c = h.center(id);
    h.press_at(c, PointerButton::Left);
    h.move_to(Point::new(c.x + 3.0, c.y));
    assert!(h.tree.take_drag_start().is_none(), "阈值内不得启动拖动");
    h.move_to(Point::new(c.x + 5.0, c.y));
    let start = h.tree.take_drag_start().expect("超过 4 px 必须启动拖动");
    assert_eq!(start.data.get("text/plain"), Some(b"drag me".as_slice()));
    assert_eq!(start.data.actions, DndActions::COPY);
    h.release_at(Point::new(c.x + 5.0, c.y), PointerButton::Left);
}

#[test]
fn drop_routes_to_accepting_widget_and_reads_data() {
    let mut h = TestHarness::new(400.0, 200.0);
    let log = Rc::new(RefCell::new(Vec::new()));
    let id = h.tree.insert_with(
        h.root(),
        DragProbe { log: log.clone() },
        fixed(120.0, 40.0),
    );
    h.frame();
    let c = h.center(id);
    let accepted = h.tree.drag_enter(
        c,
        vec!["text/plain".into()],
        DndActions::COPY,
    );
    assert_eq!(accepted, DndActions::COPY, "控件接受的动作要回给宿主");
    let mime = h
        .tree
        .drag_drop(c, vec!["text/plain".into()])
        .expect("Drop 必须请求读数据");
    assert_eq!(mime, "text/plain");
    h.tree.drag_data(mime, b"from outside".to_vec());
    assert_eq!(log.borrow().as_slice(), ["text/plain:from outside"]);
}

#[test]
fn drop_carries_selected_action() {
    let mut h = TestHarness::new(400.0, 200.0);
    let log = Rc::new(RefCell::new(Vec::new()));
    let id = h.tree.insert_with(
        h.root(),
        DragProbe { log: log.clone() },
        fixed(120.0, 40.0),
    );
    h.frame();
    let c = h.center(id);
    h.tree.drag_enter(c, vec!["text/plain".into()], DndActions::COPY);
    h.tree
        .drag_drop_with_action(c, vec!["text/plain".into()], DndActions::MOVE)
        .expect("Drop 必须请求读数据");
    assert_eq!(
        log.borrow().as_slice(),
        ["drop-action:2"],
        "Ask 协商后的最终动作要随 Drop 到达控件（2 = MOVE）"
    );
}

#[test]
fn drag_leave_clears_target_without_drop() {
    let mut h = TestHarness::new(400.0, 200.0);
    let id = h.tree.insert_with(
        h.root(),
        DragProbe { log: Rc::new(RefCell::new(Vec::new())) },
        fixed(120.0, 40.0),
    );
    h.frame();
    let c = h.center(id);
    h.tree.drag_enter(c, vec!["text/plain".into()], DndActions::COPY);
    h.tree.drag_leave();
    assert!(
        h.tree.drag_drop(c, vec!["text/plain".into()]).is_none(),
        "离开后不得再向旧目标投 Drop"
    );
}

// ── 默认样式层（参 docs/DEFAULT_ELEGANCE_PLAN.md §二、§三-1）─────────────────────
//
// `Align::Auto` = 应用没设本地值；框架在 arrange 时取控件 `default_align()`。
// 应用显式设了本地值（`with_h_align` / `with_v_align`）时本地值优先 —— 对应 XAML
// 「本地值覆盖 Style setter」。

/// 覆写默认样式的测试控件：固定 80×24，默认 (Start, Center)。
struct DefaultAligned;

impl Widget for DefaultAligned {
    fn measure(&mut self, _ctx: &mut MeasureCtx, _available: Size) -> Size {
        Size::new(80.0, 24.0)
    }
    fn paint(&mut self, _ctx: &mut PaintCtx, _scene: &mut Scene) {}
    fn default_align(&self) -> (Align, Align) {
        (Align::Start, Align::Center)
    }
}

#[test]
fn widget_default_align_positions_child_in_column_stack() {
    let mut h = TestHarness::new(200.0, 100.0);
    let col = h.tree.insert(h.root(), Stack::column());
    let child = h.tree.insert(col, DefaultAligned);
    h.frame();
    let r = h.rect(child);
    assert_eq!(
        r.size.width, 80.0,
        "控件默认 Start：宽度 = 量测宽，不拉满 200"
    );
    assert_eq!(r.origin.x, 0.0, "x = 父内容左缘");
}

#[test]
fn widget_default_align_centers_child_in_row_stack() {
    let mut h = TestHarness::new(200.0, 100.0);
    let row = h.tree.insert(h.root(), Stack::row());
    let child = h.tree.insert(row, DefaultAligned);
    h.frame();
    let r = h.rect(child);
    assert_eq!(r.size.height, 24.0, "控件默认 Center：高度 = 量测高");
    assert!(
        (r.center().y - 50.0).abs() <= 0.5,
        "竖向居中于 100 高行槽：{r:?}"
    );
}

#[test]
fn explicit_local_align_overrides_widget_default() {
    let mut h = TestHarness::new(200.0, 100.0);
    let col = h.tree.insert(h.root(), Stack::column());
    let child = h.tree.insert_with(
        col,
        DefaultAligned,
        LayoutProps::default().with_h_align(Align::Stretch),
    );
    h.frame();
    assert_eq!(
        h.rect(child).size.width,
        200.0,
        "本地值 Stretch 覆盖控件默认 Start（本地值优先）"
    );
}

/// Kanesumi 有意偏离：`Label` 竖向默认 Center（参计划 §二）。行槽比字高时字居中。
#[test]
fn label_defaults_to_vertical_center_in_row_stack() {
    let mut h = TestHarness::new(300.0, 64.0);
    let row = h.tree.insert(h.root(), Stack::row());
    // 64 高定高邻居把行槽撑到 64：Label 自己的槽比字高，才看得见居中。
    let _tall = h.tree.insert_with(
        row,
        Border::new(),
        LayoutProps::default()
            .with_width(Some(40.0))
            .with_height(Some(64.0)),
    );
    let label = h.tree.insert(row, Label::new("居中"));
    h.frame();
    let r = h.rect(label);
    assert!(r.size.height > 0.0, "Label 有字高：{r:?}");
    assert!(
        (r.center().y - 32.0).abs() <= 0.5,
        "Label 竖向居中于 64 高行槽：{r:?}"
    );
}

/// 绘制期双保险：本地值 Stretch 让 Label 的 rect 保持槽高（arrange 不缩），单行文字仍按
/// measure 块高画在槽的竖向中间 —— 这条路径只在「槽比字高」时可见，且不改 measure 结果。
#[test]
fn label_paints_single_line_centered_in_taller_slot() {
    let mut h = TestHarness::new(300.0, 64.0);
    let row = h.tree.insert(h.root(), Stack::row());
    let _tall = h.tree.insert_with(
        row,
        Border::new(),
        LayoutProps::default()
            .with_width(Some(40.0))
            .with_height(Some(64.0)),
    );
    let label = h.tree.insert_with(
        row,
        Label::new("居中"),
        LayoutProps::default().with_v_align(Align::Stretch),
    );
    h.frame();
    assert_eq!(
        h.rect(label).size.height,
        64.0,
        "本地 Stretch：rect 保持槽高"
    );
    let text = h
        .tree
        .painted(label)
        .iter()
        .find_map(|c| match c {
            SceneCommand::Text { rect, .. } => Some(*rect),
            _ => None,
        })
        .expect("Label 必有一条 Text 命令");
    assert!(
        text.size.height < 64.0,
        "绘制矩形取块高、不铺满槽：{text:?}"
    );
    assert!(
        (text.center().y - 32.0).abs() <= 0.5,
        "单行字画在槽的竖向中间：{text:?}"
    );
}
