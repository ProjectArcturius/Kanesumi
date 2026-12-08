// frame.rs —— MetroFrame：页面宿主 + 导航转场。参 docs/GALLERY_GAP §八 第 5 条 / dm-1。
//
// 对应 XAML `Frame`：应用给一个页工厂，`navigate` 时按需建新页、清掉旧页，并按
// `NavigationTransition` 播入场转场；返回栈存 (键, 前进时转场, 滚动位置)。
//
// 与 WinUI 的简化（任务书 dm-1 §4 已写明）：返回时旧页立即移除、不播离场；转场打在
// **frame 节点**而不是每次新建的页根上 —— 图层动画只能中断 / 接续同一个节点，换页换 id
// 后无法从当前呈现值续上，快速连点会跳变。frame 是稳定节点，这条路径才有真正的接续。

use kanesumi_anim::bezier_y;
use kanesumi_canvas::Scene;
use kanesumi_core::{Point, Rect, Size};
use kanesumi_element::{
    AccessInfo, AccessRole, ArrangeCtx, Edge, MeasureCtx, PaintCtx, Transition, TransitionParams,
    Tree, Widget, WidgetId,
};

use crate::scroll_view::MetroScrollView;

/// 页工厂：按导航键建一棵子树并返回页根。
pub trait PageFactory<K> {
    /// 在 `host`（frame 节点）下建页，返回页根 id。
    fn build(&mut self, key: &K, tree: &mut Tree, host: WidgetId) -> WidgetId;
    /// 页标题（无障碍用）。缺省空串。
    fn title(&self, _key: &K) -> String {
        String::new()
    }
}

/// 导航转场（名字照 WinUI `NavigationTransitionInfo`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum NavigationTransition {
    /// 新页入场：`Transition::Entrance { stagger: false }`（缺省）。
    #[default]
    Entrance,
    /// 层级前进：`Transition::DrillIn`。
    DrillIn,
    /// 不播转场。
    Suppress,
    /// 从右侧滑入（页宽的 1/8，临时值）。
    SlideFromRight,
    /// 从左侧滑入。
    SlideFromLeft,
}

/// 导航完成（应用据此同步 NavigationView 选中项 / 返回键可用态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameNavigated {
    /// 当前页在返回栈中的深度（0 = 栈底首帧）。
    pub key_index: usize,
    /// 本次是否返回。
    pub back: bool,
}

/// 页宿主。只有一个子页；旧页在导航时立即移除。
pub struct MetroFrame<K> {
    factory: Option<Box<dyn PageFactory<K>>>,
    current: Option<K>,
    /// (键, 前进时所用转场, 该页离开时的滚动位置)。
    back: Vec<(K, NavigationTransition, f32)>,
    current_transition: NavigationTransition,
    page: Option<WidgetId>,
    title: String,
    /// 没有合成图层（独立窗口 / KWin）时的客户端入场滑动：图层转场不可用，
    /// 这里用页面上移 40 px 落位的降级路径，至少给切页一个连续的运动。
    slide: Option<ClientSlide>,
}

/// 客户端入场滑动（图层转场的降级）。
#[derive(Debug, Clone, Copy)]
struct ClientSlide {
    elapsed_ms: f64,
    duration_ms: f64,
    curve: [f32; 4],
    offset: f32,
}

impl ClientSlide {
    fn from_params(p: &TransitionParams) -> Self {
        Self {
            elapsed_ms: 0.0,
            duration_ms: p.duration_ms.max(1) as f64,
            curve: p.curve,
            offset: p.offset,
        }
    }

    /// 当前位移（px，向下为正；随进度收回到 0）。
    fn dy(&self) -> f32 {
        let t = (self.elapsed_ms / self.duration_ms).clamp(0.0, 1.0) as f32;
        self.offset * (1.0 - bezier_y(self.curve, t))
    }
}

impl<K> MetroFrame<K> {
    pub fn new(factory: impl PageFactory<K> + 'static) -> Self {
        Self {
            factory: Some(Box::new(factory)),
            current: None,
            back: Vec::new(),
            current_transition: NavigationTransition::Entrance,
            page: None,
            title: String::new(),
            slide: None,
        }
    }

    pub fn current(&self) -> Option<&K> {
        self.current.as_ref()
    }

    pub fn can_go_back(&self) -> bool {
        !self.back.is_empty()
    }

    pub fn back_stack(&self) -> &[(K, NavigationTransition, f32)] {
        &self.back
    }
}

impl<K: 'static> Widget for MetroFrame<K> {
    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
        let mut s = Size::ZERO;
        for c in ctx.children() {
            let d = ctx.measure_child(c, available);
            s = Size::new(s.width.max(d.width), s.height.max(d.height));
        }
        s
    }

    fn arrange(&mut self, ctx: &mut ArrangeCtx, rect: Rect) {
        // 页铺满 frame（XAML `Frame` 的单内容语义）；图层不可用时按客户端滑动下移。
        let dy = self.slide.map_or(0.0, |s| s.dy());
        let page = Rect::new(rect.origin.x, rect.origin.y + dy, rect.size.width, rect.size.height);
        for c in ctx.children() {
            ctx.arrange_child(c, page);
        }
    }

    fn wants_anim(&self) -> bool {
        self.slide.is_some()
    }

    fn update(&mut self, ctx: &mut kanesumi_element::UpdateCtx, dt: f64) {
        let Some(s) = &mut self.slide else { return };
        s.elapsed_ms += dt * 1000.0;
        if s.elapsed_ms >= s.duration_ms {
            self.slide = None;
            ctx.invalidate_arrange();
            ctx.invalidate_paint();
        } else {
            ctx.invalidate_arrange();
            ctx.request_anim_frame();
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        // 透明填充只为产出绘制命令：转场的「内容就绪门控」以节点是否有绘制为准，
        // 纯容器若不画东西会永远停在门控里（页根同理）。透明命令不改观感。
        scene.fill_rect(kanesumi_core::Color::TRANSPARENT, ctx.rect());
    }

    /// 透明容器：空白处不挡下层。
    fn hit_test(&self, _rect: Rect, _pos: Point) -> bool {
        false
    }

    /// 页容器不画悬停 / 按下外观（`paint` 只有一条透明命令），故不参与「状态变化即重画」。
    /// 缺省实现跟着 `focusable` 为真，会让这块**整页**节点在指针进出时重画 → 损伤扩成
    /// 整表面（pf-3 实测悬停 `dmg_pct=100%`）。
    fn has_visual_states(&self) -> bool {
        false
    }

    fn accessibility(&self) -> Option<AccessInfo> {
        Some(AccessInfo::new(
            AccessRole::Page,
            self.title.clone(),
            None,
            None,
        ))
    }
}

/// 页内可滚区域：页根本身是滚动器，或页根的第一个子节点是滚动器。
fn page_scroll(tree: &Tree, page: WidgetId) -> Option<WidgetId> {
    if tree.get::<MetroScrollView>(page).is_some() {
        return Some(page);
    }
    tree.children(page)
        .iter()
        .copied()
        .find(|&c| tree.get::<MetroScrollView>(c).is_some())
}

/// 前进转场 → 元素树转场词汇。
fn forward_transition(t: NavigationTransition) -> Option<Transition> {
    match t {
        NavigationTransition::Entrance => Some(Transition::Entrance { stagger: false }),
        NavigationTransition::DrillIn => Some(Transition::DrillIn),
        NavigationTransition::Suppress => None,
        NavigationTransition::SlideFromRight => Some(Transition::PopIn { edge: Edge::Right }),
        NavigationTransition::SlideFromLeft => Some(Transition::PopIn { edge: Edge::Left }),
    }
}

/// 返回转场 → 元素树转场词汇（`DrillIn` 返回用 `Content`，Slide 方向取反）。
fn back_transition(t: NavigationTransition) -> Option<Transition> {
    match t {
        NavigationTransition::Entrance => Some(Transition::Entrance { stagger: false }),
        NavigationTransition::DrillIn => Some(Transition::Content),
        NavigationTransition::Suppress => None,
        NavigationTransition::SlideFromRight => Some(Transition::PopIn { edge: Edge::Left }),
        NavigationTransition::SlideFromLeft => Some(Transition::PopIn { edge: Edge::Right }),
    }
}

/// 起播。Slide 的位移改为页宽 1/8（临时值，任务书 dm-1 §3）；frame 尚未布局时退回缺省位移。
fn play<K: 'static>(tree: &mut Tree, frame: WidgetId, t: NavigationTransition, back: bool) {
    let Some(transition) = (if back {
        back_transition(t)
    } else {
        forward_transition(t)
    }) else {
        return;
    };
    let mut params = TransitionParams::for_transition(transition);
    if matches!(
        t,
        NavigationTransition::SlideFromRight | NavigationTransition::SlideFromLeft
    ) {
        let width = tree.rect(frame).map_or(0.0, |r| r.size.width);
        if width > 0.0 {
            params.offset = width / 8.0;
        }
    }
    tree.play_transition(frame, transition, params);
    // 合成图层不可用（独立窗口）：图层动画整段跳过，改由 frame 自己做客户端滑动。
    if !tree.layers_supported() {
        tree.edit::<MetroFrame<K>, _>(frame, |f, ctx| {
            f.slide = Some(ClientSlide::from_params(&params));
            ctx.invalidate_arrange();
        });
    }
}

/// 导航到 `key`：清掉旧页、按需建新页、播转场、发 [`FrameNavigated`]。
pub fn navigate<K: Clone + PartialEq + 'static>(
    tree: &mut Tree,
    frame: WidgetId,
    key: K,
    transition: NavigationTransition,
) {
    let Some(mut factory) = tree.edit::<MetroFrame<K>, _>(frame, |f, _| f.factory.take()).flatten()
    else {
        return;
    };
    let (page, current, current_transition) = match tree.get::<MetroFrame<K>>(frame) {
        Some(f) => (f.page, f.current.clone(), f.current_transition),
        None => return,
    };
    // 离开当前页：记下滚动位置与它进来时的转场。
    if let Some(cur) = current {
        let scroll = page
            .and_then(|p| page_scroll(tree, p))
            .and_then(|s| tree.get::<MetroScrollView>(s))
            .map_or(0.0, |v| v.offset);
        tree.edit::<MetroFrame<K>, _>(frame, |f, _| {
            f.back.push((cur, current_transition, scroll));
        });
    }
    tree.clear_children(frame);
    let new_page = factory.build(&key, tree, frame);
    let title = factory.title(&key);
    let depth = tree
        .get::<MetroFrame<K>>(frame)
        .map_or(0, |f| f.back.len());
    tree.edit::<MetroFrame<K>, _>(frame, |f, _| {
        f.factory = Some(factory);
        f.page = Some(new_page);
        f.current = Some(key);
        f.current_transition = transition;
        f.title = title;
    });
    play::<K>(tree, frame, transition, false);
    tree.emit_action(frame, Box::new(FrameNavigated { key_index: depth, back: false }));
}

/// 返回上一页。栈空时什么也不做。调用方需写明页键类型：`go_back::<MyKey>(tree, frame)`。
pub fn go_back<K: Clone + PartialEq + 'static>(tree: &mut Tree, frame: WidgetId) {
    let Some(mut factory) = tree.edit::<MetroFrame<K>, _>(frame, |f, _| f.factory.take()).flatten()
    else {
        return;
    };
    let entry = tree.edit::<MetroFrame<K>, _>(frame, |f, _| f.back.pop()).flatten();
    let Some((key, transition, scroll)) = entry else {
        // 栈空：工厂原样放回。
        tree.edit::<MetroFrame<K>, _>(frame, |f, _| f.factory = Some(factory));
        return;
    };
    tree.clear_children(frame);
    let new_page = factory.build(&key, tree, frame);
    let title = factory.title(&key);
    if let Some(s) = page_scroll(tree, new_page) {
        tree.edit::<MetroScrollView, _>(s, |v, ctx| {
            v.scroll_to(scroll, false);
            ctx.invalidate_paint();
        });
    }
    let depth = tree
        .get::<MetroFrame<K>>(frame)
        .map_or(0, |f| f.back.len());
    tree.edit::<MetroFrame<K>, _>(frame, |f, _| {
        f.factory = Some(factory);
        f.page = Some(new_page);
        f.current = Some(key);
        f.current_transition = transition;
        f.title = title;
    });
    play::<K>(tree, frame, transition, true);
    tree.emit_action(frame, Box::new(FrameNavigated { key_index: depth, back: true }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_core::{MetroTheme, Size};
    use kanesumi_element::LayerOp;
    use kanesumi_element::testing::test_engine;
    use kanesumi_element::widgets::{Border, Label};

    #[derive(Debug, Clone, PartialEq)]
    enum K {
        A,
        B,
        C,
    }

    struct Factory {
        built: Vec<K>,
    }

    impl PageFactory<K> for Factory {
        fn build(&mut self, key: &K, tree: &mut Tree, host: WidgetId) -> WidgetId {
            self.built.push(key.clone());
            let root = tree.insert(host, Border::new());
            let scroll = tree.insert(
                root,
                MetroScrollView::new(Size::new(0.0, 1000.0), Size::new(0.0, 300.0)),
            );
            tree.insert(scroll, Label::new(format!("{key:?}")));
            root
        }

        fn title(&self, key: &K) -> String {
            format!("{key:?}")
        }
    }

    fn frame_tree() -> (Tree, WidgetId) {
        let mut tree = Tree::new(MetroTheme::ether_dark());
        let frame = tree.insert(tree.root(), MetroFrame::new(Factory { built: Vec::new() }));
        (tree, frame)
    }

    fn subtree_len(tree: &Tree, id: WidgetId) -> usize {
        1 + tree
            .children(id)
            .iter()
            .map(|&c| subtree_len(tree, c))
            .sum::<usize>()
    }

    fn scroll_of(tree: &Tree, frame: WidgetId) -> WidgetId {
        let page = tree.children(frame)[0];
        page_scroll(tree, page).expect("页里有滚动器")
    }

    /// 连续导航 10 次后，frame 下始终只有一棵页子树（不缓存旧页）。
    #[test]
    fn navigate_keeps_single_page_subtree() {
        let (mut tree, frame) = frame_tree();
        let after_first = {
            navigate(&mut tree, frame, K::A, NavigationTransition::Suppress);
            subtree_len(&tree, frame)
        };
        for i in 0..9 {
            let key = match i % 3 {
                0 => K::B,
                1 => K::C,
                _ => K::A,
            };
            navigate(&mut tree, frame, key, NavigationTransition::Suppress);
            assert_eq!(tree.children(frame).len(), 1, "只能有一页");
            assert_eq!(subtree_len(&tree, frame), after_first, "旧页子树必须已移除");
        }
    }

    /// 合成图层不可用（独立窗口）时，Entrance 改由 frame 做客户端滑动：
    /// 新页先下移 40 px，再在 300 ms 内落位。
    #[test]
    fn entrance_without_layers_slides_page_into_place() {
        let mut h = kanesumi_element::testing::TestHarness::new(900.0, 600.0);
        let frame = h
            .tree
            .insert(h.tree.root(), MetroFrame::new(Factory { built: Vec::new() }));
        h.tree.set_layers_supported(false);
        navigate(&mut h.tree, frame, K::A, NavigationTransition::Suppress);
        h.frame();
        navigate(&mut h.tree, frame, K::B, NavigationTransition::Entrance);
        h.frame();
        let page = h.tree.children(frame)[0];
        let dy = h.rect(page).origin.y - h.rect(frame).origin.y;
        assert!(dy > 20.0, "图层不可用时应做客户端滑动，实际 dy={dy}");
        h.settle();
        let dy = h.rect(page).origin.y - h.rect(frame).origin.y;
        assert!(dy.abs() < 0.5, "滑动结束后页面应落位，实际 dy={dy}");
    }

    /// 返回恢复上一页的键与滚动位置。
    #[test]
    fn back_restores_previous_key_and_scroll() {
        let (mut tree, frame) = frame_tree();
        navigate(&mut tree, frame, K::A, NavigationTransition::Suppress);
        let s = scroll_of(&tree, frame);
        tree.edit::<MetroScrollView, _>(s, |v, _| v.offset = 120.0);
        navigate(&mut tree, frame, K::B, NavigationTransition::Suppress);
        assert_eq!(
            tree.get::<MetroFrame<K>>(frame).unwrap().current(),
            Some(&K::B)
        );

        go_back::<K>(&mut tree, frame);
        let f = tree.get::<MetroFrame<K>>(frame).unwrap();
        assert_eq!(f.current(), Some(&K::A), "回到上一页");
        assert!(!f.can_go_back(), "栈底不能再返回");
        let s = scroll_of(&tree, frame);
        assert_eq!(
            tree.get::<MetroScrollView>(s).unwrap().offset,
            120.0,
            "滚动位置恢复"
        );
    }

    /// 导航后 frame 上出现转场图层；Suppress 不产生动画。
    #[test]
    fn entrance_plays_layer_transition() {
        let engine = test_engine();
        let (mut tree, frame) = frame_tree();
        navigate(&mut tree, frame, K::A, NavigationTransition::Entrance);
        let out = tree.frame(&engine, Size::new(400.0, 300.0), 0.0);
        tree.report_content_committed(&out.painted);
        let ops = tree.take_layer_ops();
        assert!(
            ops.iter()
                .any(|op| matches!(op, LayerOp::Animate { id, .. } if *id == frame)),
            "Entrance 应在 frame 上发起图层动画"
        );

        navigate(&mut tree, frame, K::B, NavigationTransition::Suppress);
        tree.frame(&engine, Size::new(400.0, 300.0), 0.0);
        let ops = tree.take_layer_ops();
        assert!(
            !ops.iter()
                .any(|op| matches!(op, LayerOp::Animate { id, .. } if *id == frame)),
            "Suppress 不得发起动画"
        );
    }

    /// 快速连点：转场未完时再导航，树里仍只有一页，且第二次动画仍打在同一个节点上
    ///（同一节点才能被转场库从当前呈现值接续）。
    #[test]
    fn rapid_navigation_continues_from_current_visual() {
        let engine = test_engine();
        let (mut tree, frame) = frame_tree();
        navigate(&mut tree, frame, K::A, NavigationTransition::Entrance);
        let out = tree.frame(&engine, Size::new(400.0, 300.0), 0.0);
        tree.report_content_committed(&out.painted);
        let _ = tree.take_layer_ops();
        navigate(&mut tree, frame, K::B, NavigationTransition::Entrance);
        let out = tree.frame(&engine, Size::new(400.0, 300.0), 0.0);
        tree.report_content_committed(&out.painted);
        assert_eq!(tree.children(frame).len(), 1);
        let ops = tree.take_layer_ops();
        assert!(
            ops.iter()
                .any(|op| matches!(op, LayerOp::Animate { id, .. } if *id == frame)),
            "第二次转场仍在 frame 节点上，转场库据此接续"
        );
    }

    #[test]
    fn can_go_back_false_on_first_page() {
        let (mut tree, frame) = frame_tree();
        assert!(!tree.get::<MetroFrame<K>>(frame).unwrap().can_go_back());
        navigate(&mut tree, frame, K::A, NavigationTransition::Suppress);
        assert!(!tree.get::<MetroFrame<K>>(frame).unwrap().can_go_back());
        navigate(&mut tree, frame, K::B, NavigationTransition::Suppress);
        assert!(tree.get::<MetroFrame<K>>(frame).unwrap().can_go_back());
    }
}
