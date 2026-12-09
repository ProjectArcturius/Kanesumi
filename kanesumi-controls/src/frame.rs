// frame.rs —— MetroFrame：页面宿主 + 导航转场。参 docs/GALLERY_GAP §八 第 5 条 / dm-1。
//
// 对应 XAML `Frame`：应用给一个页工厂，`navigate` 时按需建新页、清掉旧页，并按
// `NavigationTransition` 播入场转场；返回栈存 (键, 前进时转场, 滚动位置)。
//
// 与 WinUI 的简化（任务书 dm-1 §4 已写明）：返回时旧页立即移除、不播离场；转场打在
// **frame 节点**而不是每次新建的页根上 —— 图层动画只能中断 / 接续同一个节点，换页换 id
// 后无法从当前呈现值续上，快速连点会跳变。frame 是稳定节点，这条路径才有真正的接续。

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
        // 页铺满 frame（XAML `Frame` 的单内容语义）。
        for c in ctx.children() {
            ctx.arrange_child(c, rect);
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

/// 返回转场 → 元素树转场词汇（`DrillIn` 返回用 `DrillOut`，Slide 方向取反）。
fn back_transition(t: NavigationTransition) -> Option<Transition> {
    match t {
        NavigationTransition::Entrance => Some(Transition::Entrance { stagger: false }),
        // 返回 = 钻出：入场页从放大态收回（`drill.gif` 返回段量到 1.20 → 1.00）。
        NavigationTransition::DrillIn => Some(Transition::DrillOut),
        NavigationTransition::Suppress => None,
        NavigationTransition::SlideFromRight => Some(Transition::PopIn { edge: Edge::Left }),
        NavigationTransition::SlideFromLeft => Some(Transition::PopIn { edge: Edge::Right }),
    }
}

/// 起播。Slide 的位移改为页宽 1/8（临时值，任务书 dm-1 §3）；frame 尚未布局时退回缺省位移。
fn play(tree: &mut Tree, frame: WidgetId, t: NavigationTransition, back: bool) {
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
    play(tree, frame, transition, false);
    tree.emit_action(frame, Box::new(FrameNavigated { key_index: depth, back: false }));
}

/// 返回上一页。栈空时什么也不做。调用方需写明页键类型：`go_back::<MyKey>(tree, frame)`。
pub fn go_back<K: Clone + PartialEq + 'static>(tree: &mut Tree, frame: WidgetId) {
    let Some(mut factory) = tree.edit::<MetroFrame<K>, _>(frame, |f, _| f.factory.take()).flatten()
    else {
        return;
    };
    // 返回动画取**当前页**进来时用的转场（钻取进来 → 钻出回去），而不是被弹出那条
    // 记录里的转场：后者是目标页当初进来的方式，首帧应用常是 `Suppress`，会让第一次
    // 返回硬切（2026-12-09 真机观察）。
    let entered_with = tree
        .get::<MetroFrame<K>>(frame)
        .map_or(NavigationTransition::Entrance, |f| f.current_transition);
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
    play(tree, frame, entered_with, true);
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

    /// 钻取转场：没有合成图层时，页面在主画面里做**缩放**（不是上滑）。
    ///
    /// 一手源：微软 `page-transitions` 的 drill 示例动画逐帧量到 0.8 → 1.0（2026-12-09）。
    #[test]
    fn drill_in_scales_the_page_in_the_main_scene() {
        use kanesumi_element::testing::TestHarness;
        let mut h = TestHarness::new(400.0, 300.0);
        h.tree.set_layers_supported(false);
        let frame = h.tree.insert(h.root(), MetroFrame::new(Factory { built: Vec::new() }));
        h.frame();
        navigate(&mut h.tree, frame, K::B, NavigationTransition::DrillIn);
        h.frame();
        let start = h
            .last
            .scene
            .commands
            .iter()
            .find_map(|c| match c {
                kanesumi_canvas::SceneCommand::PushScale { scale, origin } => {
                    Some((*scale, *origin))
                }
                _ => None,
            })
            .expect("起跑帧应有缩放层");
        assert!((start.0 - 0.8).abs() < 1e-3, "钻取入场从 0.8 起：{start:?}");
        let r = h.rect(frame);
        assert!((start.1.x - (r.origin.x + r.size.width * 0.5)).abs() < 0.5, "绕页中心：{start:?}");
        assert!((start.1.y - (r.origin.y + r.size.height * 0.5)).abs() < 0.5, "绕页中心：{start:?}");

        // 走完 300 ms：缩放层消失，页面回到 1.0。
        for _ in 0..24 {
            h.frame();
        }
        assert!(
            !h.last
                .scene
                .commands
                .iter()
                .any(|c| matches!(c, kanesumi_canvas::SceneCommand::PushScale { .. })),
            "稳态不该再有缩放层"
        );
    }

    /// 返回走钻出：入场页从放大态收回（1.2 → 1.0）。
    #[test]
    fn drill_out_starts_scaled_up() {
        use kanesumi_element::testing::TestHarness;
        let mut h = TestHarness::new(400.0, 300.0);
        h.tree.set_layers_supported(false);
        let frame = h.tree.insert(h.root(), MetroFrame::new(Factory { built: Vec::new() }));
        h.frame();
        navigate(&mut h.tree, frame, K::A, NavigationTransition::Suppress);
        navigate(&mut h.tree, frame, K::B, NavigationTransition::DrillIn);
        h.settle();
        go_back::<K>(&mut h.tree, frame);
        h.frame();
        let scale = h
            .last
            .scene
            .commands
            .iter()
            .find_map(|c| match c {
                kanesumi_canvas::SceneCommand::PushScale { scale, .. } => Some(*scale),
                _ => None,
            })
            .expect("钻出也该有缩放层");
        assert!((scale - 1.2).abs() < 1e-3, "钻出从 1.2 收回：{scale}");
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

    /// 合成图层不可用（KWin 独立窗口）时，切页的 Entrance 在主画面里播：起跑帧 frame
    /// 呈现下移 40 px，走完落位。12-08 用户反馈「KDE 上切页没有动画」的回归门；接替
    /// de6f1cb 的客户端滑动（它按 dt 累计，空闲后首帧 dt≈400 ms 一帧走完，等于硬切）。
    #[test]
    fn entrance_without_layers_slides_page_into_place() {
        let mut h = kanesumi_element::testing::TestHarness::new(900.0, 600.0);
        let frame = h
            .tree
            .insert(h.tree.root(), MetroFrame::new(Factory { built: Vec::new() }));
        h.tree.set_layers_supported(false);
        navigate(&mut h.tree, frame, K::A, NavigationTransition::Suppress);
        h.settle();
        navigate(&mut h.tree, frame, K::B, NavigationTransition::Entrance);
        h.frame();
        let (off, op) = h.tree.current_layer_visual(frame, std::time::Instant::now());
        assert!(off.y > 20.0, "图层不可用时应在主画面滑入，实际 dy={}", off.y);
        assert!(op < 1.0, "起跑时未完全显现，实际 {op}");
        h.settle();
        let (off, op) = h.tree.current_layer_visual(frame, std::time::Instant::now());
        assert!(off.y.abs() < 0.5 && op >= 1.0, "走完应落位，实际 {off:?} / {op}");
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
