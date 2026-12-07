// MetroInfoBar —— 信息横幅。参 CONTROL_SPEC §12。
//
// 移植自 microsoft-ui-xaml/dev/InfoBar（InfoBar.cpp + InfoBarPanel.cpp +
// InfoBar.xaml + InfoBar_themeresources.xaml）：
// - ContentRoot MinHeight 48、Padding 16,0,0,0、边框 1px；
// - [Icon] | InfoBarPanel（Title 14 SemiBold / Message 14 / Action）| [× 38×38]；
// - 横排/纵排判据（InfoBarPanel::MeasureOverride）：仅 1 项 / 超宽 / 单项超 48 → 纵排；
// - Severity 四色映射为深色纯色面板（铁律 6）。
// 无开合动画（模板 Collapsed 直接改 Visibility）。

use kanesumi_canvas::icons::{self, GlyphName};
use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::sizes::ICON_16;
use kanesumi_core::typography::{MetroTypography, TextStyle, base_weight};
use kanesumi_core::{Color, MetroTheme, Point, Rect};

/// 严重级别。参 CONTROL_SPEC §12。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum InfoBarSeverity {
    Informational,
    Success,
    Warning,
    Error,
}

impl InfoBarSeverity {
    /// 面板底色 + 图标色。**一律取自主题令牌**，不再内联字面量。
    ///
    /// - Informational = 「注意」= accent（与 WinUI `SystemFillColorAttention` 绑定
    ///   `SystemAccentColor` 的做法一致）；
    /// - Success / Warning / Error 取语义状态色组（`kanesumi_core::StatusColors`）。
    ///
    /// 为什么必须走令牌：旧实现在此处写死四个深色值，于是**浅色主题下必然浅底浅字**，
    /// 且换强调色时「错误」仍是同一个红 —— 语义色与强调色被混为一谈。
    fn colors(self, theme: &MetroTheme) -> (Color, Color) {
        let s = &theme.status;
        match self {
            InfoBarSeverity::Informational => (s.attention_background, theme.colors.primary),
            InfoBarSeverity::Success => (s.success_background, s.success),
            InfoBarSeverity::Warning => (s.caution_background, s.caution),
            InfoBarSeverity::Error => (s.critical_background, s.critical),
        }
    }

    /// 默认图标字形（**保留**：`MetroInfoBar::icon_glyph` 注入路径的默认来源，旧调用方仍可读）。
    ///
    /// 绘制默认走 [`InfoBarSeverity::glyph_name`] 的图形；这里只在调用方显式注入文本时用作兜底。
    pub fn icon_glyph(self) -> &'static str {
        match self {
            InfoBarSeverity::Informational => "i",
            InfoBarSeverity::Success => "✓",
            InfoBarSeverity::Warning => "!",
            InfoBarSeverity::Error => "✕",
        }
    }

    /// 默认图标（L0 图形层）。参资产仓 `docs/GLYPH_ASSETS.md`。
    pub fn glyph_name(self) -> GlyphName {
        match self {
            InfoBarSeverity::Informational => GlyphName::Info,
            InfoBarSeverity::Success => GlyphName::Check,
            InfoBarSeverity::Warning => GlyphName::Warning,
            InfoBarSeverity::Error => GlyphName::Error,
        }
    }
}

/// InfoBar 点击结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum InfoBarClick {
    None,
    Close,
    Action,
}

/// 布局方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InfoBarLayout {
    Horizontal,
    Vertical,
}

/// 面板子项几何。
#[derive(Debug, Clone, Copy)]
struct PanelGeom {
    title: Rect,
    message: Rect,
    action: Rect,
    height: f32,
}

/// MetroInfoBar —— 信息横幅。参 CONTROL_SPEC §12。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MetroInfoBar {
    pub title: String,
    pub message: String,
    pub severity: InfoBarSeverity,
    /// 可见性（IsOpen）。
    pub open: bool,
    /// 是否可关闭（显示 ×）。
    pub closable: bool,
    /// 是否显示图标。
    pub is_icon_visible: bool,
    /// 操作按钮文本（可选）。
    pub action_label: Option<String>,
    /// 自定义图标字形（None = severity 默认）。
    pub icon_glyph: Option<String>,
    /// Close 按钮 hover 态。
    pub close_hovered: bool,
    /// Action 按钮 hover 态。
    pub action_hovered: bool,
}

impl Default for MetroInfoBar {
    fn default() -> Self {
        Self {
            title: String::new(),
            message: String::new(),
            severity: InfoBarSeverity::Informational,
            open: true,
            closable: true,
            is_icon_visible: true,
            action_label: None,
            icon_glyph: None,
            close_hovered: false,
            action_hovered: false,
        }
    }
}

impl MetroInfoBar {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn error(title: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            severity: InfoBarSeverity::Error,
            ..Self::default()
        }
    }

    /// 关闭横幅（IsOpen = false）。
    pub fn close(&mut self) {
        self.open = false;
    }

    /// 显示（IsOpen = true）。
    pub fn show(&mut self) {
        self.open = true;
    }

    /// Title 样式：14px ExtraBold（§112 强调标签档）。
    fn title_style() -> TextStyle {
        TextStyle::new(14.0, 20.0, base_weight())
    }

    /// Message / Action 样式：14px 正文（走令牌，参 §G-67）。
    fn body_style() -> TextStyle {
        MetroTypography::metro().body_medium
    }

    /// Close 按钮 rect（38×38，Margin 5，右上）。
    pub fn close_rect(rect: Rect) -> Rect {
        Rect::new(rect.right() - 38.0 - 5.0, rect.origin.y + 5.0, 38.0, 38.0)
    }

    /// 图标 rect（16px，Margin 0,16,14,16，ContentRoot Padding 16 之后）。边长 16 见
    /// 尺寸表 `kanesumi_core::sizes::ICON_16`（N18）；Margin/Padding 16 是 UWP 间距，不入档。
    fn icon_rect(rect: Rect) -> Rect {
        Rect::new(rect.origin.x + 16.0, rect.origin.y + 16.0, ICON_16, ICON_16)
    }

    /// 内容可用宽度（除去 Padding 16 与 Close 区）。
    fn content_width(rect: Rect) -> f32 {
        (rect.size.width - 16.0 - 16.0 - 38.0 - 5.0 - 5.0).max(0.0)
    }

    /// 布局几何。返回 Horizontal/Vertical + 各子项 rect（相对 rect 原点）。
    fn layout(&self, engine: &TextEngine, rect: Rect) -> (InfoBarLayout, PanelGeom) {
        let avail_w = Self::content_width(rect);
        let icon_w = if self.is_icon_visible { 30.0 } else { 0.0 }; // 16 icon + 14 right margin
        let panel_w = (avail_w - icon_w).max(0.0);
        let title_w = engine.measure(&self.title, Self::title_style().size);
        let message_w = engine.measure(&self.message, Self::body_style().size);
        let action_w = self
            .action_label
            .as_ref()
            .map(|a| engine.measure(a, Self::body_style().size))
            .unwrap_or(0.0);

        // 横排：Title + 12 + Message + 16 + Action（仅当放得下）。
        let horizontal_total = title_w + 12.0 + message_w + 16.0 + action_w;
        let vertical = horizontal_total > panel_w || panel_w <= 0.0;

        let panel_x = rect.origin.x + 16.0 + icon_w;
        if vertical {
            // 纵排 Padding 0,14,0,18
            let y0 = rect.origin.y + 14.0;
            let title = Rect::new(panel_x, y0, panel_w, Self::title_style().line_height);
            let msg_y = y0 + Self::title_style().line_height + 4.0;
            let message = Rect::new(panel_x, msg_y, panel_w, Self::body_style().line_height);
            let action = if self.action_label.is_some() {
                let ay = msg_y + Self::body_style().line_height + 12.0;
                Rect::new(panel_x, ay, action_w, Self::body_style().line_height)
            } else {
                Rect::new(0.0, 0.0, 0.0, 0.0)
            };
            let height = if self.action_label.is_some() {
                action.bottom() - rect.origin.y + 18.0
            } else {
                message.bottom() - rect.origin.y + 18.0
            };
            (
                InfoBarLayout::Vertical,
                PanelGeom {
                    title,
                    message,
                    action,
                    height,
                },
            )
        } else {
            // 横排 Padding 0,0,0,0；Title top 14、Message left 12、Action left 16
            let y0 = rect.origin.y + 14.0;
            let title = Rect::new(panel_x, y0, title_w, Self::title_style().line_height);
            let msg_x = title.right() + 12.0;
            let message = Rect::new(msg_x, y0, message_w, Self::body_style().line_height);
            let action = if self.action_label.is_some() {
                Rect::new(
                    message.right() + 16.0,
                    rect.origin.y + 8.0,
                    action_w,
                    Self::body_style().line_height,
                )
            } else {
                Rect::new(0.0, 0.0, 0.0, 0.0)
            };
            (
                InfoBarLayout::Horizontal,
                PanelGeom {
                    title,
                    message,
                    action,
                    height: 48.0,
                },
            )
        }
    }

    /// 命中：Close / Action 按钮。
    pub fn hit(&self, engine: &TextEngine, rect: Rect, pos: Point) -> InfoBarClick {
        if !self.open {
            return InfoBarClick::None;
        }
        if self.closable && Self::close_rect(rect).contains(pos) {
            return InfoBarClick::Close;
        }
        if self
            .action_rect(engine, rect)
            .is_some_and(|r| r.contains(pos))
        {
            return InfoBarClick::Action;
        }
        InfoBarClick::None
    }

    /// 操作键 rect（无操作键 / 未布下时为 `None`）。宿主做测试定位或自绘提示时用；
    /// 与 `hit` 消费同一份 `layout` 结果，避免两套几何。
    pub fn action_rect(&self, engine: &TextEngine, rect: Rect) -> Option<Rect> {
        let _ = self.action_label.as_ref()?;
        let (_, geom) = self.layout(engine, rect);
        (geom.action.size.width > 0.0).then_some(geom.action)
    }

    /// 处理点击 —— 命中 Close 则关闭并返回对应事件。
    pub fn handle_click(&mut self, engine: &TextEngine, rect: Rect, pos: Point) -> InfoBarClick {
        let click = self.hit(engine, rect, pos);
        if click == InfoBarClick::Close {
            self.close();
        }
        click
    }

    /// 渲染整个横幅（含 ContentRoot 边框 + 背景 + 图标 + 文本 + Close）。
    pub fn render(&self, theme: &MetroTheme, engine: &TextEngine, rect: Rect, scene: &mut Scene) {
        if !self.open {
            return;
        }
        let colors = &theme.colors;
        let (bg, icon_color) = self.severity.colors(theme);
        let (_, geom) = self.layout(engine, rect);
        let content_w = Self::content_width(rect);
        let content_h = (rect.size.height).max(geom.height);
        let content = Rect::new(rect.origin.x, rect.origin.y, content_w, content_h);

        // ContentRoot 底 + 边框
        scene.fill_rect(bg, content);
        scene.stroke_rect(colors.divider, content, 1.0);

        // 图标：方块 + 图形。默认走 L0 图形层（不再写字体字形：字体里有没有 i / ✓ / ! / ✕
        // 不该决定界面）；`icon_glyph` 注入仍留作逃生口，行为与旧版一致。
        if self.is_icon_visible {
            let icon_rect = Self::icon_rect(rect);
            scene.fill_rounded_rect(icon_color, icon_rect, kanesumi_core::CornerRadius::Slight);
            // 颜色**按对比度取**，不写死白色：方块底是语义色，暗色下 critical 为
            // `#FF99A4`、success 为 `#6CCB5F` —— 白字在其上只有 1.6~1.9:1，等于看不见。
            // 取黑/白中对比度大者恒 ≥4.58:1（参 `Color::most_readable_on`）。
            let ink = Color::most_readable_on(icon_color);
            match &self.icon_glyph {
                Some(text) => {
                    let style = TextStyle::new(11.0, 16.0, base_weight());
                    scene.text(text.clone(), icon_rect, ink, style, TextAlign::Center);
                }
                None => icons::draw(scene, self.severity.glyph_name(), icon_rect, ink),
            }
        }

        // Title
        scene.text(
            self.title.clone(),
            geom.title,
            colors.on_surface,
            Self::title_style(),
            TextAlign::Left,
        );
        // Message
        scene.text(
            self.message.clone(),
            geom.message,
            colors.on_surface,
            Self::body_style(),
            TextAlign::Left,
        );
        // Action
        if let Some(label) = &self.action_label {
            let action_rect = geom.action;
            if self.action_hovered {
                scene.fill_rect(theme.indication.hover_tint, action_rect);
            }
            scene.text(
                label.clone(),
                action_rect,
                colors.primary,
                Self::body_style(),
                TextAlign::Left,
            );
        }

        // Close 按钮
        if self.closable {
            let close = Self::close_rect(rect);
            if self.close_hovered {
                scene.fill_rounded_rect(
                    theme.indication.hover_tint,
                    close,
                    kanesumi_core::CornerRadius::Slight,
                );
            }
            // × 自绘：两条对角三角形对 → 用两条细 rect 近似
            let cx = close.center().x;
            let cy = close.center().y;
            let r = 6.0;
            let t = 1.6;
            // 斜线 → 画两个细矩形（近似），或用 4 个三角形。用 4 三角形画斜十字。
            // 简化：两条水平/垂直不成立，改用两条对角细条（StrokeRect 不支持旋转）——
            // 用两个 Triangle 各拼成对角长条。
            // 方案：对角「乘」号用 4 个三角形（每臂 1 个）—— 视觉上足够。
            let cross = colors.on_surface;
            // 左上臂
            scene.triangle(
                Point::new(cx - r, cy - r + t),
                Point::new(cx - r + t, cy - r),
                Point::new(cx + r - t, cy + r),
                cross,
            );
            scene.triangle(
                Point::new(cx - r + t, cy - r),
                Point::new(cx + r, cy + r - t),
                Point::new(cx + r - t, cy + r),
                cross,
            );
            // 右上臂
            scene.triangle(
                Point::new(cx + r - t, cy - r),
                Point::new(cx + r, cy - r + t),
                Point::new(cx - r + t, cy + r),
                cross,
            );
            scene.triangle(
                Point::new(cx + r, cy - r + t),
                Point::new(cx + r - t, cy + r),
                Point::new(cx - r, cy + r - t),
                cross,
            );
        }
    }
}

// ── 元素树接入（参 docs/ELEMENT_TREE.md §Ⅹ E3；模板同 button.rs）────────────────
//
// 横幅（含可选关闭键与操作键）。有关闭键即可聚焦。关闭与操作都走 `PointerUp { pos }`：横幅
// 没有单一交互子元素，`Click` 事件不带坐标，故按框内坐标命中子区再发动作（参 ELEMENT_MIGRATION.md
// §3：命中细分区域时用带 pos 的指针事件）。hover 用旧 `hit` 判定 Close/Action 子区。
// 两条路径的命中判定共用 `hit`，`handle_click` 保持旧语义（只关不发动作事件）。

/// 元素树动作：横幅关闭按钮被激活（点击）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InfoBarClosed;

/// 元素树动作：横幅操作键被激活（点击）。载荷是旧的 `InfoBarClick` 身份（当前恒
/// `Action`），与 `handle_click` 的返回值同型，宿主可两路共用一套分派。
///
/// 为什么补这一支：元素树事件路径此前只处理关闭键，页面摆的「查看更新 / 重试」点了
/// 没有动作事件（V41）；`handle_click` 的 Action 结果留在旧渲染路径里，元素树宿主拿不到。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InfoBarAction(pub InfoBarClick);

impl kanesumi_element::Widget for MetroInfoBar {
    /// 关闭 → 不占空间（旧 `render` 也整体不画）。开着时宽取可用约束（无界轴按排版给固有宽），
    /// 高按 `layout` 的内容高度，且不低于 MinHeight 48（CONTROL_SPEC §12）。
    fn measure(
        &mut self,
        ctx: &mut kanesumi_element::MeasureCtx,
        available: kanesumi_core::Size,
    ) -> kanesumi_core::Size {
        if !self.open {
            return kanesumi_core::Size::ZERO;
        }
        let engine = ctx.engine();
        let width = if available.width.is_finite() {
            available.width
        } else {
            // 无界轴（如 Stack 行内）：按文本排版宽给固有宽 —— ContentRoot Padding 左 16、
            // Icon 30、横排 Title+12+Message+16+Action、Panel 右 16、Close 区 38+5+5。
            let title_w = engine.measure(&self.title, Self::title_style().size);
            let msg_w = engine.measure(&self.message, Self::body_style().size);
            let act_w = self
                .action_label
                .as_ref()
                .map(|a| engine.measure(a, Self::body_style().size))
                .unwrap_or(0.0);
            let icon_w = if self.is_icon_visible { 30.0 } else { 0.0 };
            16.0 + icon_w + title_w + 12.0 + msg_w + 16.0 + act_w + 16.0 + 43.0
        };
        let (_, geom) = self.layout(engine, Rect::new(0.0, 0.0, width, 48.0));
        kanesumi_core::Size::new(width, geom.height.max(48.0))
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        self.render(ctx.theme(), ctx.engine(), ctx.rect(), scene);
    }

    fn event(&mut self, ctx: &mut kanesumi_element::EventCtx, event: &kanesumi_element::Event) {
        use kanesumi_element::{Event, PointerButton};
        match event {
            Event::PointerMove { pos } => {
                let Some(engine) = ctx.engine() else { return };
                let click = self.hit(engine, ctx.rect(), *pos);
                let close = click == InfoBarClick::Close;
                let action = click == InfoBarClick::Action;
                if close != self.close_hovered || action != self.action_hovered {
                    self.close_hovered = close;
                    self.action_hovered = action;
                    ctx.invalidate_paint();
                }
            }
            Event::PointerLeave if self.close_hovered || self.action_hovered => {
                self.close_hovered = false;
                self.action_hovered = false;
                ctx.invalidate_paint();
            }
            Event::PointerUp {
                pos,
                button: PointerButton::Left,
                ..
            } => {
                let Some(engine) = ctx.engine() else { return };
                let click = self.hit(engine, ctx.rect(), *pos);
                match click {
                    // `hit` 只在 `closable` 时返回 Close；Action 只在有操作键且命中时返回。
                    InfoBarClick::Close => {
                        self.close();
                        ctx.emit(InfoBarClosed);
                        ctx.invalidate_measure();
                        ctx.invalidate_paint();
                        ctx.set_handled();
                    }
                    InfoBarClick::Action => {
                        ctx.emit(InfoBarAction(InfoBarClick::Action));
                        ctx.set_handled();
                    }
                    InfoBarClick::None => {}
                }
            }
            _ => {}
        }
    }

    fn focusable(&self) -> bool {
        // 有关闭键才占 Tab 位（关闭后自身塌缩，不再可聚焦）。
        self.closable && self.open
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        Some(kanesumi_element::AccessInfo::new(kanesumi_element::AccessRole::Other, if self.title.is_empty() {
                self.message.clone()
            } else {
                self.title.clone()
            }, None, None))
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Align, Insets, LayoutProps, WidgetId};

    fn bar() -> MetroInfoBar {
        MetroInfoBar::error("连接失败", "请检查网络后重试")
    }

    fn harness(bar: MetroInfoBar, props: LayoutProps) -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(400.0, 200.0);
        let id = h.tree.insert_with(h.root(), bar, props);
        h.frame();
        (h, id)
    }

    fn start() -> LayoutProps {
        LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start)
    }

    #[test]
    fn passes_insurance_checks() {
        let (h, id) = harness(bar(), start());
        assert!(h.rect(id).size.height >= 48.0);
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, Insets::ZERO);
    }

    /// 压窄用例：强制 200px 宽触发纵排（CONTROL_SPEC §12 判据），三断言仍成立。
    #[test]
    fn squeezed_width_still_within() {
        let (h, id) = harness(
            bar(),
            start().with_width(Some(200.0)),
        );
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, Insets::ZERO);
    }

    #[test]
    fn close_click_emits_action_and_collapses() {
        let (mut h, id) = harness(bar(), start());
        let close = MetroInfoBar::close_rect(h.rect(id));
        h.click_at(close.center());
        assert_eq!(h.take::<InfoBarClosed>().len(), 1);
        assert!(!h.tree.get::<MetroInfoBar>(id).unwrap().open);
        assert_eq!(h.rect(id).size.height, 0.0, "关闭后量测归零");
    }

    /// V41 回归：元素树路径的操作键必须发 `InfoBarAction`，且不关闭横幅。
    #[test]
    fn action_click_emits_action_without_closing() {
        let mut b = bar();
        b.action_label = Some("重试".into());
        let (mut h, id) = harness(b, start());
        let rect = h.rect(id);
        let action = h
            .tree
            .get::<MetroInfoBar>(id)
            .unwrap()
            .action_rect(&h.engine, rect)
            .expect("有操作键就有 action rect");
        h.click_at(action.center());
        assert_eq!(
            h.take::<InfoBarAction>(),
            vec![(id, InfoBarAction(InfoBarClick::Action))]
        );
        assert!(h.take::<InfoBarClosed>().is_empty(), "操作键不得发关闭动作");
        assert!(h.tree.get::<MetroInfoBar>(id).unwrap().open);
        assert!(h.rect(id).size.height >= 48.0, "操作键不改变横幅高度");
    }

    /// 关闭键只发关闭：不得顺带发一个 Action 事件。
    #[test]
    fn close_click_emits_only_closed() {
        let mut b = bar();
        b.action_label = Some("重试".into());
        let (mut h, id) = harness(b, start());
        let close = MetroInfoBar::close_rect(h.rect(id));
        h.click_at(close.center());
        assert_eq!(h.take::<InfoBarClosed>().len(), 1);
        assert!(h.take::<InfoBarAction>().is_empty(), "关闭键不得发操作动作");
    }

    #[test]
    fn non_closable_bar_is_not_focusable() {
        let (mut h, id) = harness(bar(), start());
        h.tab();
        assert_eq!(h.tree.focused(), Some(id));

        let mut b = bar();
        b.closable = false;
        let (mut h2, _) = harness(b, start());
        h2.tab();
        assert_eq!(h2.tree.focused(), None, "无关闭键不占 Tab 位");
    }

    #[test]
    fn disabled_bar_ignores_close() {
        let (mut h, id) = harness(bar(), start());
        h.tree.set_enabled(id, false);
        h.frame();
        let close = MetroInfoBar::close_rect(h.rect(id));
        h.click_at(close.center());
        assert!(h.take::<InfoBarClosed>().is_empty());
        assert!(h.tree.get::<MetroInfoBar>(id).unwrap().open);
    }

    #[test]
    fn hover_over_close_repaints() {
        let (mut h, id) = harness(bar(), start());
        let normal = h.tree.painted(id).to_vec();
        let close = MetroInfoBar::close_rect(h.rect(id));
        h.move_to(close.center());
        h.frame();
        assert!(h.tree.get::<MetroInfoBar>(id).unwrap().close_hovered);
        assert_ne!(h.tree.painted(id), normal.as_slice(), "悬停关闭键应重画");
        h.move_to(h.rect(id).origin);
        h.frame();
        assert!(!h.tree.get::<MetroInfoBar>(id).unwrap().close_hovered);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_canvas::SceneCommand;

    fn find_engine() -> Option<TextEngine> {
        if let Ok(p) = std::env::var("KANESUMI_TEST_FONT") {
            if let Ok(e) = TextEngine::load(p) {
                return Some(e);
            }
        }
        for p in [
            "C:/Windows/Fonts/segoeui.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ] {
            if let Ok(e) = TextEngine::load(p) {
                return Some(e);
            }
        }
        None
    }

    fn bar() -> MetroInfoBar {
        MetroInfoBar::error("连接失败", "请检查网络后重试")
    }

    #[test]
    fn default_severity_is_informational() {
        assert_eq!(MetroInfoBar::new().severity, InfoBarSeverity::Informational);
    }

    #[test]
    fn close_hides() {
        let mut b = MetroInfoBar::new();
        assert!(b.open);
        b.close();
        assert!(!b.open);
        b.show();
        assert!(b.open);
    }

    #[test]
    fn close_rect_is_top_right_38() {
        let r = Rect::new(0.0, 0.0, 400.0, 48.0);
        let c = MetroInfoBar::close_rect(r);
        assert_eq!(c.size.width, 38.0);
        assert_eq!(c.size.height, 38.0);
        assert!((c.right() - (400.0 - 5.0)).abs() < 0.01, "右缘距右 5px");
        assert_eq!(c.origin.y, 5.0);
    }

    #[test]
    fn wide_bar_uses_horizontal_layout() {
        let Some(engine) = find_engine() else { return };
        let mut b = bar();
        b.action_label = Some("重试".into());
        let r = Rect::new(0.0, 0.0, 600.0, 48.0);
        let (mode, geom) = b.layout(&engine, r);
        assert_eq!(mode, InfoBarLayout::Horizontal);
        assert!(geom.action.size.width > 0.0);
        // 横排 message 在 title 右侧
        assert!(geom.message.origin.x >= geom.title.right());
    }

    #[test]
    fn narrow_bar_uses_vertical_layout() {
        let Some(engine) = find_engine() else { return };
        let b = bar();
        let r = Rect::new(0.0, 0.0, 200.0, 120.0);
        let (mode, geom) = b.layout(&engine, r);
        assert_eq!(mode, InfoBarLayout::Vertical);
        // 纵排 message 在 title 下方
        assert!(geom.message.origin.y > geom.title.origin.y);
    }

    #[test]
    fn hit_close_and_action() {
        let Some(engine) = find_engine() else { return };
        let mut b = bar();
        b.action_label = Some("重试".into());
        let r = Rect::new(0.0, 0.0, 600.0, 48.0);
        let close = MetroInfoBar::close_rect(r);
        assert_eq!(
            b.hit(&engine, r, Point::new(close.center().x, close.center().y)),
            InfoBarClick::Close
        );
        let (_, geom) = b.layout(&engine, r);
        assert_eq!(
            b.hit(
                &engine,
                r,
                Point::new(geom.action.center().x, geom.action.center().y)
            ),
            InfoBarClick::Action
        );
        assert_eq!(
            b.hit(&engine, r, Point::new(100.0, 40.0)),
            InfoBarClick::None
        );
    }

    #[test]
    fn handle_click_close_closes() {
        let Some(engine) = find_engine() else { return };
        let mut b = bar();
        let r = Rect::new(0.0, 0.0, 600.0, 48.0);
        let close = MetroInfoBar::close_rect(r);
        let click = b.handle_click(&engine, r, Point::new(close.center().x, close.center().y));
        assert_eq!(click, InfoBarClick::Close);
        assert!(!b.open, "点 × 后关闭");
    }

    #[test]
    fn render_emits_commands_when_open() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let b = bar();
        let mut scene = Scene::default();
        b.render(
            &theme,
            &engine,
            Rect::new(0.0, 0.0, 600.0, 48.0),
            &mut scene,
        );
        assert!(!scene.is_empty());
        // 文本：title + message = 2
        let texts = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::Text { .. }))
            .count();
        assert!(texts >= 2, "title + message，实际 {texts}");
    }

    #[test]
    fn closed_bar_renders_nothing() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let mut b = bar();
        b.close();
        let mut scene = Scene::default();
        b.render(
            &theme,
            &engine,
            Rect::new(0.0, 0.0, 600.0, 48.0),
            &mut scene,
        );
        assert!(scene.is_empty());
    }

    /// 图标方块上的字形必须**自动取色**：方块底是语义色，暗色 critical/success 都是浅色，
    /// 写死白字在其上只有 1.6~1.9:1。此断言覆盖四种严重度 × 两种方案 × 两个 accent。
    #[test]
    fn icon_glyph_color_is_readable_on_every_severity_block() {
        let Some(engine) = find_engine() else { return };
        for scheme in [
            kanesumi_core::ColorScheme::Dark,
            kanesumi_core::ColorScheme::Light,
        ] {
            for accent in [
                kanesumi_core::Accent::default(),
                kanesumi_core::Accent::parse("00897B"),
            ] {
                let theme = MetroTheme::for_scheme(scheme, accent);
                for severity in [
                    InfoBarSeverity::Informational,
                    InfoBarSeverity::Success,
                    InfoBarSeverity::Warning,
                    InfoBarSeverity::Error,
                ] {
                    let mut b = bar();
                    b.severity = severity;
                    let mut scene = Scene::default();
                    b.render(
                        &theme,
                        &engine,
                        Rect::new(0.0, 0.0, 600.0, 48.0),
                        &mut scene,
                    );
                    let (_, icon_color) = severity.colors(&theme);
                    // 图标现在是一张按墨色染色的位图（Success 的勾例外：走几何三角）。
                    let drawn = scene.commands.iter().find_map(|c| match c {
                        SceneCommand::Image { tint, .. } => *tint,
                        SceneCommand::Triangle { color, .. } => Some(*color),
                        _ => None,
                    });
                    let drawn = drawn
                        .unwrap_or_else(|| panic!("{scheme:?}/{severity:?} 未见图标图形"));
                    let ratio = drawn.contrast_ratio(icon_color);
                    assert!(
                        ratio >= 4.5,
                        "{scheme:?}/{severity:?} 图标对比度仅 {ratio}（底色 {icon_color:?}）"
                    );
                }
            }
        }
    }

    /// 语义色：三档互不相同；**换方案必须变**（旧实现写死深色值，浅色主题下纹丝不动）；
    /// 且**不随 accent 变化** —— 语义色与强调色正交，换主题不该让「错误」变色。
    #[test]
    fn severity_colors_are_distinct_and_scheme_aware() {
        let dark = MetroTheme::dark(kanesumi_core::Accent::default());
        let light = MetroTheme::light(kanesumi_core::Accent::default());
        let teal = MetroTheme::dark(kanesumi_core::Accent::parse("00897B"));

        let (d_err, _) = InfoBarSeverity::Error.colors(&dark);
        let (d_ok, _) = InfoBarSeverity::Success.colors(&dark);
        assert_ne!(d_err, d_ok, "错误与成功不得同色");

        let (l_err, _) = InfoBarSeverity::Error.colors(&light);
        assert_ne!(d_err, l_err, "语义色必须随深浅方案变化");

        let (t_err, _) = InfoBarSeverity::Error.colors(&teal);
        assert_eq!(d_err, t_err, "换 accent 不得改动语义色");

        // Informational 走 attention = accent，故必须随 accent 变化。
        let (_, d_info) = InfoBarSeverity::Informational.colors(&dark);
        let (_, t_info) = InfoBarSeverity::Informational.colors(&teal);
        assert_ne!(d_info, t_info, "Informational 的 attention 色即 accent");
        assert_eq!(d_info, dark.colors.primary);
    }

    #[test]
    fn closable_false_hides_close_button() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let mut b = bar();
        b.closable = false;
        let mut scene = Scene::default();
        b.render(
            &theme,
            &engine,
            Rect::new(0.0, 0.0, 600.0, 48.0),
            &mut scene,
        );
        let tris = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::Triangle { .. }))
            .count();
        assert_eq!(tris, 0, "不可关闭 → 无 × 三角形");
    }
}
