// MetroFlyout —— 通用浮层（XAML Flyout / FlyoutPresenter）。参 CONTROL_SPEC §64。
//
// 与菜单族的分工：MenuFlyout / DropDownButton 的弹层内容是「菜单项」（自绘行、级联、选中回传），
// 本控件的内容是**任意子树**（文字、按钮、输入框、面板……）。它只负责 FlyoutPresenter 那一层：
// 底色 / 1px 描边 / Padding / 最小最大尺寸 / 投影，内容由调用方在打开时填入。
//
// 为什么不做成包住触发控件的装饰器：按钮族在 `Event::Click` 上 `set_handled`（冒泡到此为止），
// 包装层看不到点击；元素树的既有弹层控件（MenuFlyout / TeachingTip / CommandBarFlyout）都是
// 「在触发控件的事件回调里以自身为锚点打开」。`show_at` 沿用同一形状，触发控件因此可以是任意
// 控件（含自绘控件），不要求可聚焦、不要求能被包一层。
//
// 数据源：reference/microsoft-ui-xaml/dev/CommonStyles/FlyoutPresenter_themeresources_v1.xaml
// + OS UWP themeresources.xaml 的 Flyout* 常量（转录见 docs/research/2026-09-22_uwp_constants.md
// §2.12 与 §3）：MinW 96 / MinH 40 / MaxW 456 / MaxH 758 / Padding 12,11,12,12 / Border 1。
// 投影复用 `popup::render_panel_base`（Elevation::FLYOUT，正典 §Ⅲ-5），不另造阴影。

use kanesumi_canvas::Scene;
use kanesumi_core::{Rect, Size};
use kanesumi_element::placement::PopupSide;
use kanesumi_element::{
    AccessInfo, AccessRole, Align, ArrangeCtx, Event, EventCtx, Insets, Key, MeasureCtx, PaintCtx,
    PopupSpec, Widget, WidgetId,
};

/// 面板最小宽（`FlyoutThemeMinWidth = 96`）。
pub const FLYOUT_MIN_WIDTH: f32 = kanesumi_core::sizes::flyout::MIN_WIDTH;
/// 面板最小高（`FlyoutThemeMinHeight = 40`）。
pub const FLYOUT_MIN_HEIGHT: f32 = kanesumi_core::sizes::flyout::MIN_HEIGHT;
/// 面板最大宽（`FlyoutThemeMaxWidth = 456`）。
pub const FLYOUT_MAX_WIDTH: f32 = kanesumi_core::sizes::flyout::MAX_WIDTH;
/// 面板最大高（`FlyoutThemeMaxHeight = 758`）。
pub const FLYOUT_MAX_HEIGHT: f32 = kanesumi_core::sizes::flyout::MAX_HEIGHT;
/// 内容内边距（`FlyoutContentThemePadding = 12,11,12,12`，顺序 左 / 上 / 右 / 下）。
pub const FLYOUT_PADDING: Insets = Insets::new(12.0, 11.0, 12.0, 12.0);
/// 触摸最小宽（`FlyoutThemeTouchMinWidth = 240`）—— 规格值，本版未接（T92）。
pub const FLYOUT_TOUCH_MIN_WIDTH: f32 = kanesumi_core::sizes::flyout::TOUCH_MIN_WIDTH;

/// 浮层相对锚点的方位（XAML `FlyoutPlacementMode`，Win10 1809+ 的 13 项显式方位）。
///
/// 普通四向（`Top` / `Bottom` / `Left` / `Right`）在交叉轴**居中**；`*EdgeAligned*` 变体贴
/// 锚点的对应边。`Full` 铺满放置区。`FlyoutPlacementMode.Auto` 不实现（T92）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum FlyoutPlacement {
    /// 锚点上方，水平居中。
    Top,
    /// 锚点下方，水平居中（缺省）。
    #[default]
    Bottom,
    /// 锚点左侧，垂直居中。
    Left,
    /// 锚点右侧，垂直居中。
    Right,
    /// 居中并铺满放置区。
    Full,
    TopEdgeAlignedLeft,
    TopEdgeAlignedRight,
    BottomEdgeAlignedLeft,
    BottomEdgeAlignedRight,
    LeftEdgeAlignedTop,
    LeftEdgeAlignedBottom,
    RightEdgeAlignedTop,
    RightEdgeAlignedBottom,
}

impl FlyoutPlacement {
    /// 主方位（翻边由框架 `placement::place` 负责）。
    pub fn side(self) -> PopupSide {
        match self {
            Self::Top | Self::TopEdgeAlignedLeft | Self::TopEdgeAlignedRight => PopupSide::Top,
            Self::Left | Self::LeftEdgeAlignedTop | Self::LeftEdgeAlignedBottom => PopupSide::Left,
            Self::Right | Self::RightEdgeAlignedTop | Self::RightEdgeAlignedBottom => {
                PopupSide::Right
            }
            Self::Full => PopupSide::Center,
            _ => PopupSide::Bottom,
        }
    }

    /// 沿锚点边的对齐。`Full` 与居中弹层无关（`place` 对 `Center` 忽略交叉轴对齐）。
    pub fn align(self) -> Align {
        match self {
            Self::TopEdgeAlignedLeft
            | Self::BottomEdgeAlignedLeft
            | Self::LeftEdgeAlignedTop
            | Self::RightEdgeAlignedTop => Align::Start,
            Self::TopEdgeAlignedRight
            | Self::BottomEdgeAlignedRight
            | Self::LeftEdgeAlignedBottom
            | Self::RightEdgeAlignedBottom => Align::End,
            _ => Align::Center,
        }
    }

    /// 是否铺满放置区（`Full`）。
    pub fn is_full(self) -> bool {
        self == Self::Full
    }
}

/// 元素树动作：浮层已打开。来源 id = 打开它的控件（`show_at` 的调用方）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct FlyoutOpened {
    /// 锚点 / 触发控件。
    pub target: WidgetId,
    /// 弹层节点（= 面板自身）。
    pub popup: WidgetId,
}

/// 元素树动作：浮层已关闭（Esc / `hide`）。
///
/// 轻触外部关闭走框架的 `PopupDismissed`（来源 id = 弹层 id），不重复发本动作 ——
/// 框架保证 `Event::PopupClosed` 会送到锚点，应用不必为 light dismiss 另接一条路。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct FlyoutClosed {
    /// 被关闭的弹层节点。
    pub popup: WidgetId,
}

/// 通用浮层的内容面板（XAML `FlyoutPresenter`）。
///
/// 只做面板层：底色 / 描边 / 内边距 / 尺寸约束 / 投影。内容子树由 [`MetroFlyout::show_at`]
/// 的 `build` 填入，面板按内容量测（夹在 96×40 … 456×758 之间；`Full` 铺满放置区除外）。
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct MetroFlyout {
    /// 相对锚点的方位。
    pub placement: FlyoutPlacement,
    /// 与锚点的间隙。
    pub gap: f32,
    /// 无障碍名字（`AccessRole::Group`）。
    pub accessible_name: String,
    /// 锚点（打开时写入弹层实例；Esc 关闭时用于报表）。
    target: Option<WidgetId>,
}

impl Default for MetroFlyout {
    fn default() -> Self {
        Self {
            placement: FlyoutPlacement::default(),
            gap: crate::popup::POPUP_GAP,
            accessible_name: "浮层".to_string(),
            target: None,
        }
    }
}

impl MetroFlyout {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_placement(mut self, placement: FlyoutPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn with_gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    pub fn with_accessible_name(mut self, name: impl Into<String>) -> Self {
        self.accessible_name = name.into();
        self
    }

    /// 以 `target` 为锚点打开（指针路径：焦点进入浮层但不显示键盘焦点视觉）。
    ///
    /// `build` 拿到面板 id，往里插内容根（`ctx.insert_child`），并返回首焦点控件；
    /// `None` = 焦点落在面板上。返回弹层 id，供 [`Self::hide`] 或后续查询。
    #[must_use]
    pub fn show_at<F>(&self, ctx: &mut EventCtx, target: WidgetId, build: F) -> WidgetId
    where
        F: FnOnce(&mut EventCtx, WidgetId) -> Option<WidgetId>,
    {
        self.show_at_with(ctx, target, false, build)
    }

    /// 同 [`Self::show_at`]，但按键盘打开处理（首焦点控件显示焦点环）。
    #[must_use]
    pub fn show_at_keyboard<F>(&self, ctx: &mut EventCtx, target: WidgetId, build: F) -> WidgetId
    where
        F: FnOnce(&mut EventCtx, WidgetId) -> Option<WidgetId>,
    {
        self.show_at_with(ctx, target, true, build)
    }

    /// 打开 + 填内容的完整入口（`keyboard` = 是否由键盘触发）。
    #[must_use]
    pub fn show_at_with<F>(
        &self,
        ctx: &mut EventCtx,
        target: WidgetId,
        keyboard: bool,
        build: F,
    ) -> WidgetId
    where
        F: FnOnce(&mut EventCtx, WidgetId) -> Option<WidgetId>,
    {
        let mut flyout = self.clone();
        flyout.target = Some(target);
        // light_dismiss = true、modal = false：模态会禁掉「点外部关闭」，与本控件的轻触语义互斥。
        let popup = ctx.open_popup(
            flyout,
            PopupSpec::default()
                .with_anchor(Some(target))
                .with_side(self.placement.side())
                .with_align(self.placement.align())
                .with_gap(self.gap)
                .with_light_dismiss(true)
                .with_modal(false),
        );
        let initial = build(ctx, popup);
        // 焦点进入浮层：首焦点控件优先；它不可聚焦（或没给）时落在面板上，Esc 仍能到达。
        if !initial.is_some_and(|id| ctx.focus_widget(id, keyboard)) {
            ctx.focus_widget(popup, keyboard);
        }
        ctx.emit(FlyoutOpened { target, popup });
        popup
    }

    /// 关闭浮层（先发 `FlyoutClosed`，再由框架交还焦点 / 发 `PopupClosed`）。
    ///
    /// 应用应在收到关闭信号后丢弃 `popup` id；对已关闭的 id 再调一次会**再发一条**
    /// `FlyoutClosed`（框架侧的关闭本身是空操作），这也是本函数不做「是否已关」判断的原因。
    pub fn hide(ctx: &mut EventCtx, popup: WidgetId) {
        ctx.emit(FlyoutClosed { popup });
        ctx.close_popup(popup);
    }
}

impl Widget for MetroFlyout {
    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
        let pad = FLYOUT_PADDING;
        if self.placement.is_full() {
            // Full：铺满放置区（内容仍按 Padding 内缩；v1 的 Full 也是「居中铺满」）。
            // 尺寸约束（96×40 … 456×758）让位于「铺满」这一语义。
            return available;
        }
        // 内容可用区先扣 Padding、再封顶到 Max（否则内容按更宽的可用区排版，收窄时溢出）。
        let inner = pad.shrink(available);
        let cap = Size::new(
            (FLYOUT_MAX_WIDTH - pad.horizontal()).max(0.0),
            (FLYOUT_MAX_HEIGHT - pad.vertical()).max(0.0),
        );
        let inner = Size::new(inner.width.min(cap.width), inner.height.min(cap.height));
        let mut content = Size::ZERO;
        for c in ctx.children() {
            let d = ctx.measure_child(c, inner);
            content = Size::new(content.width.max(d.width), content.height.max(d.height));
        }
        let wanted = pad.grow(content);
        Size::new(
            wanted
                .width
                .clamp(FLYOUT_MIN_WIDTH, FLYOUT_MAX_WIDTH)
                .min(available.width),
            wanted
                .height
                .clamp(FLYOUT_MIN_HEIGHT, FLYOUT_MAX_HEIGHT)
                .min(available.height),
        )
    }

    fn arrange(&mut self, ctx: &mut ArrangeCtx, rect: Rect) {
        let inner = FLYOUT_PADDING.deflate(rect);
        for c in ctx.children() {
            ctx.arrange_child(c, inner);
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        // 与菜单 / 下拉共用同一块面板底座：surface 底 + divider 1px + Elevation::FLYOUT。
        // 高对比下投影自动撤掉、描边转 ButtonText（popup::render_panel_base 的既有规则）。
        let theme = *ctx.theme();
        crate::popup::render_panel_base(&theme, ctx.rect(), 1.0, scene);
    }

    fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
        if let Event::KeyDown {
            key: Key::Escape,
            repeat: false,
            ..
        } = event
        {
            // 内容控件先拿 Esc（例如内嵌下拉）；未被消费才冒泡到这里。
            ctx.emit(FlyoutClosed { popup: ctx.id() });
            ctx.close_popup(ctx.id());
            ctx.set_handled();
        }
    }

    /// 面板承接焦点（键盘用户打开后可立即 Esc）；不画焦点框 —— 视觉上等同 v1 的
    /// `FlyoutPresenter IsTabStop=False`，只是 Tab 序多一个无视觉停靠位。
    fn focusable(&self) -> bool {
        true
    }

    fn focus_visual(&self) -> bool {
        false
    }

    /// 容器没有随状态变化的底色，别为悬停反复重画。
    fn has_visual_states(&self) -> bool {
        false
    }

    /// 无障碍：把整块浮层报成一组（读屏整块播报，内部控件各自有角色）。
    fn accessibility(&self) -> Option<AccessInfo> {
        Some(AccessInfo::new(
            AccessRole::Group,
            self.accessible_name.clone(),
            None,
            None,
        ))
    }
}

#[cfg(test)]
mod tree_tests {
    use kanesumi_canvas::Scene;
    use kanesumi_core::{Point, Size};
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{LayoutProps, MeasureCtx, PaintCtx, PopupDismissed};

    use super::*;
    use crate::button::MetroButton;

    /// 测试触发控件：点击时以自身为锚点打开浮层（= 应用侧触发控件的正常写法）。
    struct Opener {
        flyout: MetroFlyout,
        /// 内容根（`None` = 空内容）。
        content: Option<fn(&mut EventCtx, WidgetId) -> Option<WidgetId>>,
        popup: Option<WidgetId>,
        closed: usize,
    }

    impl Opener {
        fn new(flyout: MetroFlyout) -> Self {
            Self {
                flyout,
                content: None,
                popup: None,
                closed: 0,
            }
        }

        fn with_content(
            flyout: MetroFlyout,
            f: fn(&mut EventCtx, WidgetId) -> Option<WidgetId>,
        ) -> Self {
            Self {
                flyout,
                content: Some(f),
                popup: None,
                closed: 0,
            }
        }
    }

    impl Widget for Opener {
        fn measure(&mut self, _ctx: &mut MeasureCtx, _available: Size) -> Size {
            Size::new(120.0, 32.0)
        }

        fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
            let theme = *ctx.theme();
            scene.fill_rect(theme.colors.surface, ctx.rect());
        }

        fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
            match event {
                Event::Click => {
                    let content = self.content;
                    self.popup = Some(self.flyout.show_at(ctx, ctx.id(), |ctx, root| {
                        content.and_then(|f| f(ctx, root))
                    }));
                    ctx.set_handled();
                }
                Event::PopupClosed { .. } => self.closed += 1,
                _ => {}
            }
        }

        fn focusable(&self) -> bool {
            true
        }
    }

    fn layout(x: f32, y: f32) -> LayoutProps {
        LayoutProps::default()
            .with_margin(Insets::new(x, y, 0.0, 0.0))
            .with_width(120.0)
            .with_height(32.0)
            .with_h_align(Align::Start)
            .with_v_align(Align::Start)
    }

    fn place(h: &mut TestHarness, flyout: MetroFlyout, x: f32, y: f32) -> WidgetId {
        let id = h
            .tree
            .insert_with(h.root(), Opener::new(flyout), layout(x, y));
        h.frame();
        id
    }

    fn place_with_content(
        h: &mut TestHarness,
        flyout: MetroFlyout,
        x: f32,
        y: f32,
        f: fn(&mut EventCtx, WidgetId) -> Option<WidgetId>,
    ) -> WidgetId {
        let id = h
            .tree
            .insert_with(h.root(), Opener::with_content(flyout, f), layout(x, y));
        h.frame();
        id
    }

    /// 在浮层里放一个按钮并让它成为首焦点。
    fn focus_button(ctx: &mut EventCtx, root: WidgetId) -> Option<WidgetId> {
        let b = ctx.insert_child(root, MetroButton::new("浮层里的按钮"));
        Some(b)
    }

    #[test]
    fn opens_below_target_and_focuses_presenter() {
        let mut h = TestHarness::new(320.0, 240.0);
        let opener = place(&mut h, MetroFlyout::new(), 40.0, 20.0);
        h.click(opener);

        let popup = h.tree.popups().next().expect("应打开浮层");
        let trigger = h.rect(opener);
        let panel = h.rect(popup);
        assert_eq!(
            panel.origin.y,
            trigger.bottom() + crate::popup::POPUP_GAP,
            "缺省下方、带 4px 间隙"
        );
        assert_eq!(
            panel.center().x,
            trigger.center().x,
            "普通 Bottom 在交叉轴居中"
        );
        assert_eq!(h.tree.focused(), Some(popup), "焦点进入浮层（面板）");
        let opened = h.take::<FlyoutOpened>();
        assert_eq!(opened.len(), 1);
        assert_eq!(opened[0].0, opener, "来源 = 打开者");
        assert_eq!(opened[0].1.popup, popup);
        assert_eq!(opened[0].1.target, opener);
    }

    fn open_at(
        h: &mut TestHarness,
        placement: FlyoutPlacement,
        x: f32,
        y: f32,
    ) -> (WidgetId, WidgetId) {
        let opener = place(h, MetroFlyout::new().with_placement(placement), x, y);
        h.click(opener);
        let popup = h.tree.popups().next().expect("应打开浮层");
        (opener, popup)
    }

    #[test]
    fn escape_closes_and_returns_focus_to_trigger() {
        let mut h = TestHarness::new(320.0, 240.0);
        let (opener, popup) = open_at(&mut h, FlyoutPlacement::Bottom, 40.0, 20.0);
        let handled = h.key(Key::Escape);
        assert!(handled, "Esc 由浮层消费");
        assert_eq!(h.tree.popups().count(), 0, "Esc 后弹层移除");
        assert_eq!(h.tree.focused(), Some(opener), "焦点回到触发控件");
        let closed = h.take::<FlyoutClosed>();
        assert_eq!(closed.len(), 1);
        assert_eq!(closed[0].1.popup, popup);
        assert!(
            h.take::<PopupDismissed>().is_empty(),
            "浮层自己处理 Esc，不再走框架的 PopupDismissed"
        );
        assert_eq!(
            h.tree.get::<Opener>(opener).unwrap().closed,
            1,
            "锚点收到 PopupClosed"
        );
    }

    #[test]
    fn outside_click_light_dismisses_and_returns_focus() {
        let mut h = TestHarness::new(320.0, 240.0);
        let (opener, popup) = open_at(&mut h, FlyoutPlacement::Bottom, 40.0, 20.0);
        h.click_at(Point::new(2.0, 2.0));
        assert_eq!(h.tree.popups().count(), 0, "点外部关闭（light dismiss）");
        assert_eq!(h.tree.focused(), Some(opener), "焦点回到触发控件");
        let dismissed = h.take::<PopupDismissed>();
        assert_eq!(dismissed.len(), 1, "框架发关闭信号");
        assert_eq!(dismissed[0].0, popup, "来源 = 弹层 id");
        assert!(
            h.take::<FlyoutClosed>().is_empty(),
            "轻触关闭是框架语义，不重复发 FlyoutClosed（见 FlyoutClosed 文档）"
        );
        assert_eq!(h.tree.get::<Opener>(opener).unwrap().closed, 1);
    }

    #[test]
    fn bottom_flips_up_when_no_space_below() {
        let mut h = TestHarness::new(320.0, 240.0);
        let (opener, popup) = open_at(&mut h, FlyoutPlacement::Bottom, 40.0, 200.0);
        let trigger = h.rect(opener);
        let panel = h.rect(popup);
        assert_eq!(
            panel.bottom(),
            trigger.origin.y - crate::popup::POPUP_GAP,
            "下方放不下 → 上翻"
        );
        assert!(panel.origin.y >= 0.0, "不越屏");
    }

    #[test]
    fn top_flips_down_when_no_space_above() {
        let mut h = TestHarness::new(320.0, 240.0);
        let (opener, popup) = open_at(&mut h, FlyoutPlacement::Top, 40.0, 0.0);
        let trigger = h.rect(opener);
        let panel = h.rect(popup);
        assert_eq!(
            panel.origin.y,
            trigger.bottom() + crate::popup::POPUP_GAP,
            "上方放不下 → 下翻"
        );
    }

    #[test]
    fn right_flips_left_when_no_space_right() {
        let mut h = TestHarness::new(320.0, 240.0);
        let (opener, popup) = open_at(&mut h, FlyoutPlacement::Right, 180.0, 80.0);
        let trigger = h.rect(opener);
        let panel = h.rect(popup);
        assert_eq!(
            panel.right(),
            trigger.origin.x - crate::popup::POPUP_GAP,
            "右侧放不下 → 左翻"
        );
        assert!(panel.origin.x >= 0.0, "不越屏");
    }

    #[test]
    fn left_flips_right_when_no_space_left() {
        let mut h = TestHarness::new(320.0, 240.0);
        let (opener, popup) = open_at(&mut h, FlyoutPlacement::Left, 0.0, 80.0);
        let trigger = h.rect(opener);
        let panel = h.rect(popup);
        assert_eq!(
            panel.origin.x,
            trigger.right() + crate::popup::POPUP_GAP,
            "左侧放不下 → 右翻"
        );
    }

    #[test]
    fn edge_aligned_variants_align_to_target_edges() {
        let mut h = TestHarness::new(320.0, 240.0);
        let (opener, popup) = open_at(&mut h, FlyoutPlacement::BottomEdgeAlignedRight, 100.0, 20.0);
        assert_eq!(h.rect(popup).right(), h.rect(opener).right(), "右缘对齐");

        let mut h = TestHarness::new(320.0, 240.0);
        let (opener, popup) = open_at(&mut h, FlyoutPlacement::BottomEdgeAlignedLeft, 100.0, 20.0);
        assert_eq!(h.rect(popup).origin.x, h.rect(opener).origin.x, "左缘对齐");

        let mut h = TestHarness::new(320.0, 240.0);
        let (opener, popup) = open_at(&mut h, FlyoutPlacement::RightEdgeAlignedTop, 40.0, 80.0);
        assert_eq!(h.rect(popup).origin.y, h.rect(opener).origin.y, "顶边对齐");
    }

    #[test]
    fn full_placement_fills_surface() {
        let mut h = TestHarness::new(320.0, 240.0);
        let (_opener, popup) = open_at(&mut h, FlyoutPlacement::Full, 100.0, 80.0);
        assert_eq!(
            h.rect(popup),
            Rect::new(0.0, 0.0, 320.0, 240.0),
            "Full 铺满"
        );
    }

    #[test]
    fn empty_content_uses_min_size() {
        let mut h = TestHarness::new(320.0, 240.0);
        let (_opener, popup) = open_at(&mut h, FlyoutPlacement::Bottom, 100.0, 20.0);
        assert_eq!(
            h.rect(popup).size,
            Size::new(FLYOUT_MIN_WIDTH, FLYOUT_MIN_HEIGHT),
            "空内容 = 96×40"
        );
    }

    #[test]
    fn padding_insets_content() {
        let mut h = TestHarness::new(320.0, 240.0);
        let opener = place_with_content(&mut h, MetroFlyout::new(), 100.0, 20.0, focus_button);
        h.click(opener);
        let popup = h.tree.popups().next().unwrap();
        let content = h.tree.children(popup)[0];
        let panel = h.rect(popup);
        let inner = h.rect(content);
        assert_eq!(inner.origin.x, panel.origin.x + FLYOUT_PADDING.left);
        assert_eq!(inner.origin.y, panel.origin.y + FLYOUT_PADDING.top);
        assert_eq!(
            inner.size.width,
            panel.size.width - FLYOUT_PADDING.horizontal()
        );
        assert_eq!(
            inner.size.height,
            panel.size.height - FLYOUT_PADDING.vertical()
        );
    }

    #[test]
    fn max_width_clamps_wide_content() {
        let mut h = TestHarness::new(960.0, 240.0);
        let opener = place_with_content(&mut h, MetroFlyout::new(), 100.0, 20.0, |ctx, root| {
            Some(ctx.insert_child_with(
                root,
                kanesumi_element::widgets::Border::new(),
                LayoutProps::default().with_width(600.0).with_height(50.0),
            ))
        });
        h.click(opener);
        let popup = h.tree.popups().next().unwrap();
        assert_eq!(h.rect(popup).size.width, FLYOUT_MAX_WIDTH, "宽度封顶 456");
    }

    #[test]
    fn focus_moves_into_content_and_escape_returns() {
        let mut h = TestHarness::new(320.0, 240.0);
        let opener = place_with_content(&mut h, MetroFlyout::new(), 100.0, 20.0, focus_button);
        h.click(opener);
        let popup = h.tree.popups().next().unwrap();
        let button = h.tree.children(popup)[0];
        assert_eq!(h.tree.focused(), Some(button), "首焦点控件优先于面板");
        h.key(Key::Escape);
        assert_eq!(h.tree.popups().count(), 0);
        assert_eq!(h.tree.focused(), Some(opener), "焦点回触发控件");
    }

    /// 浮层内容里的「关闭」按钮：点它关闭包住自己的浮层（演示 `Hide`）。
    struct HideButton {
        button: MetroButton,
        popup: WidgetId,
    }

    impl Widget for HideButton {
        fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
            Widget::measure(&mut self.button, ctx, available)
        }
        fn arrange(&mut self, ctx: &mut kanesumi_element::ArrangeCtx, rect: Rect) {
            Widget::arrange(&mut self.button, ctx, rect);
        }
        fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
            Widget::paint(&mut self.button, ctx, scene);
        }
        fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
            if matches!(event, Event::Click) {
                MetroFlyout::hide(ctx, self.popup);
                ctx.set_handled();
            }
        }
        fn focusable(&self) -> bool {
            true
        }
    }

    #[test]
    fn hide_closes_from_a_content_button() {
        let mut h = TestHarness::new(320.0, 240.0);
        let opener = place_with_content(&mut h, MetroFlyout::new(), 100.0, 20.0, |ctx, root| {
            let hb = HideButton {
                button: MetroButton::new("是，清空购物车"),
                popup: root,
            };
            Some(ctx.insert_child(root, hb))
        });
        h.click(opener);
        let popup = h.tree.popups().next().unwrap();
        let button = h.tree.children(popup)[0];
        h.click(button);
        assert_eq!(h.tree.popups().count(), 0, "内容按钮关闭浮层");
        assert_eq!(h.tree.focused(), Some(opener), "焦点回触发控件");
        let closed = h.take::<FlyoutClosed>();
        assert_eq!(closed.len(), 1);
        assert_eq!(closed[0].1.popup, popup);
    }

    #[test]
    fn content_is_an_arbitrary_subtree() {
        use kanesumi_element::widgets::{Label, Stack};
        let mut h = TestHarness::new(320.0, 240.0);
        let opener = place_with_content(&mut h, MetroFlyout::new(), 100.0, 20.0, |ctx, root| {
            let col = ctx.insert_child(root, Stack::column().with_spacing(4.0));
            ctx.insert_child(col, Label::new("第一行"));
            ctx.insert_child(col, Label::new("第二行"));
            Some(col)
        });
        h.click(opener);
        let popup = h.tree.popups().next().unwrap();
        let root = h.tree.children(popup)[0];
        assert_eq!(h.tree.children(root).len(), 2, "任意子树原样承载");
        assert!(h.rect(popup).size.height > 40.0, "两行内容把面板撑过最小高");
    }

    /// 行为转录：打开 → 焦点在浮层 → 点外部关闭 → 焦点回触发控件；Esc 同理；
    /// 四个方向的翻转各一行。数字取自真实布局（不是推导）。
    #[test]
    fn transcript_lifecycle_and_four_flips() {
        let mut h = TestHarness::new(320.0, 240.0);
        let opener = place(&mut h, MetroFlyout::new(), 40.0, 20.0);
        h.click(opener);
        let popup = h.tree.popups().next().expect("打开");
        let trigger = h.rect(opener);
        let panel = h.rect(popup);
        let focused = h.tree.focused().expect("有焦点");
        let mut lines = vec![format!(
            "01 open bottom          popups={} focus_inside={} below_gap={:.0}",
            h.tree.popups().count(),
            h.tree.is_ancestor_or_self(popup, focused) as u8,
            panel.origin.y - trigger.bottom()
        )];
        h.click_at(Point::new(2.0, 2.0));
        lines.push(format!(
            "02 click outside        popups={} focus_trigger={} dismissed={}",
            h.tree.popups().count(),
            (h.tree.focused() == Some(opener)) as u8,
            h.take::<PopupDismissed>().len()
        ));
        h.click(opener);
        let popup = h.tree.popups().next().expect("重开");
        lines.push(format!(
            "03 reopen Esc           popups={} focus_inside={}",
            h.tree.popups().count(),
            h.tree.is_ancestor_or_self(popup, h.tree.focused().unwrap()) as u8
        ));
        h.key(Key::Escape);
        lines.push(format!(
            "04 Esc                  popups={} focus_trigger={} closed={}",
            h.tree.popups().count(),
            (h.tree.focused() == Some(opener)) as u8,
            h.take::<FlyoutClosed>().len()
        ));
        for (name, placement, x, y) in [
            (
                "05 bottom->flip up   ",
                FlyoutPlacement::Bottom,
                40.0,
                200.0,
            ),
            ("06 top->flip down    ", FlyoutPlacement::Top, 40.0, 0.0),
            ("07 right->flip left  ", FlyoutPlacement::Right, 180.0, 80.0),
            ("08 left->flip right  ", FlyoutPlacement::Left, 0.0, 80.0),
        ] {
            let mut h = TestHarness::new(320.0, 240.0);
            let opener = place(&mut h, MetroFlyout::new().with_placement(placement), x, y);
            h.click(opener);
            let popup = h.tree.popups().next().expect("打开");
            let t = h.rect(opener);
            let p = h.rect(popup);
            lines.push(match placement {
                FlyoutPlacement::Bottom => format!(
                    "{name} panel_bottom={:.0} trigger_top={:.0} gap={:.0}",
                    p.bottom(),
                    t.origin.y,
                    t.origin.y - p.bottom()
                ),
                FlyoutPlacement::Top => format!(
                    "{name} panel_top={:.0} trigger_bottom={:.0} gap={:.0}",
                    p.origin.y,
                    t.bottom(),
                    p.origin.y - t.bottom()
                ),
                FlyoutPlacement::Right => format!(
                    "{name} panel_right={:.0} trigger_left={:.0} gap={:.0}",
                    p.right(),
                    t.origin.x,
                    t.origin.x - p.right()
                ),
                _ => format!(
                    "{name} panel_left={:.0} trigger_right={:.0} gap={:.0}",
                    p.origin.x,
                    t.right(),
                    p.origin.x - t.right()
                ),
            });
        }
        let text = lines.join("\n");
        println!("{text}");
        assert_eq!(
            text,
            "01 open bottom          popups=1 focus_inside=1 below_gap=4\n\
             02 click outside        popups=0 focus_trigger=1 dismissed=1\n\
             03 reopen Esc           popups=1 focus_inside=1\n\
             04 Esc                  popups=0 focus_trigger=1 closed=1\n\
             05 bottom->flip up    panel_bottom=196 trigger_top=200 gap=4\n\
             06 top->flip down     panel_top=36 trigger_bottom=32 gap=4\n\
             07 right->flip left   panel_right=176 trigger_left=180 gap=4\n\
             08 left->flip right   panel_left=124 trigger_right=120 gap=4"
        );
    }
}
