use kanesumi_canvas::{Elevation, Scene};
use kanesumi_core::{Color, CornerRadius, MetroTheme, Rect, Size};

/// 控件形态 tokens —— 参 PLAN.md §4-5（Metro 形态：直角/极轻微圆角、无渐变纯色、内容优先）。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct ControlShape {
    pub corner_radius: CornerRadius,
    pub background: Color,
}

impl ControlShape {
    pub const fn new(corner_radius: CornerRadius, background: Color) -> Self {
        Self {
            corner_radius,
            background,
        }
    }
}

impl From<MetroTheme> for ControlShape {
    fn from(theme: MetroTheme) -> Self {
        Self {
            corner_radius: theme.tokens.corner_radius,
            background: theme.colors.surface,
        }
    }
}

/// MetroSurface —— 面板基底。可叠加交互 tint（hover/press）。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct MetroSurface {
    pub shape: ControlShape,
    /// 交互叠加 tint（悬停/按下）。无则不叠加。
    pub tint: Option<Color>,
    /// 投影档。`None` = 平铺（页面内的普通容器）；浮层 / 卡片用 [`MetroSurface::elevated`]。
    /// 参 `kanesumi_canvas::elevation` 的三档（CARD / FLYOUT / DIALOG）。
    pub elevation: Option<Elevation>,
    /// 1 px 描边。深色主题下黑色投影压在近黑背景上看不出来，分层要靠这道描边
    /// （GTK popover 与 WinUI flyout 都这么做）。
    pub border: Option<Color>,
}

impl MetroSurface {
    /// 面板底：取主题的圆角档与 `surface` 底色。
    ///
    /// 顶栏的浮层面板（控制中心 / 音频 / 电源 / 通知中心）都是这个底，应用不必自己拼
    /// `ControlShape::from(theme)`。参 `docs/CONTROL_SPEC.md` §50。
    pub fn panel(theme: MetroTheme) -> Self {
        Self::new(ControlShape::from(theme))
    }

    pub const fn new(shape: ControlShape) -> Self {
        Self {
            shape,
            tint: None,
            elevation: None,
            border: None,
        }
    }

    /// 带投影的面板：浮出层与卡片。投影画在底色之下（同 `render` 的顺序）。
    pub fn elevated(theme: MetroTheme, elevation: Elevation) -> Self {
        Self {
            elevation: Some(elevation),
            border: Some(theme.colors.divider),
            ..Self::new(ControlShape::from(theme))
        }
    }

    pub const fn with_tint(mut self, tint: Color) -> Self {
        self.tint = Some(tint);
        self
    }

    /// 渲染到 `rect`。顺序：底色 → tint。使用 `shape.corner_radius`（参 V12：
    /// 原本 `fill_rect` 忽略 corner_radius，Slight/Capsule 面板全被拍直角）。
    pub fn render(&self, rect: Rect, scene: &mut Scene) {
        self.render_for(rect, scene, kanesumi_core::ColorScheme::Dark);
    }

    /// 按主题方案渲染（深 / 浅主题的投影浓度不同）。`Widget::paint` 走这里。
    pub fn render_for(&self, rect: Rect, scene: &mut Scene, scheme: kanesumi_core::ColorScheme) {
        if let Some(e) = self.elevation {
            e.paint(scene, scheme, rect, self.shape.corner_radius);
        }
        self.render_body(rect, scene);
    }

    /// 按主题渲染：高对比下去掉投影（正典 §Ⅵ-5 第 5 条），其余同 [`Self::render_for`]。
    pub fn render_for_theme(&self, rect: Rect, scene: &mut Scene, theme: &MetroTheme) {
        if let Some(e) = self.elevation
            && !theme.is_high_contrast()
        {
            e.paint(scene, theme.scheme, rect, self.shape.corner_radius);
        }
        self.render_body(rect, scene);
    }

    fn render_body(&self, rect: Rect, scene: &mut Scene) {
        scene.fill_rounded_rect(self.shape.background, rect, self.shape.corner_radius);
        if let Some(tint) = self.tint {
            scene.fill_rounded_rect(tint, rect, self.shape.corner_radius);
        }
        if let Some(border) = self.border {
            scene.stroke_rounded_rect(border, rect, 1.0, self.shape.corner_radius);
        }
    }
}

// ── 元素树接入（参 docs/ELEMENT_TREE.md §Ⅹ E3；模板同 button.rs）────────────────
//
// 容器外观：只画底 + tint，**不写 `arrange`** —— 框架默认把子节点铺满自身矩形
// （XAML `ContentControl` 语义），正好就是 MetroSurface 的内容容器语义。量测取子节点
// 期望尺寸的最大值，与 `kanesumi-element/src/widgets/border.rs` 同法。

impl kanesumi_element::Widget for MetroSurface {
    fn measure(&mut self, ctx: &mut kanesumi_element::MeasureCtx, available: Size) -> Size {
        let mut s = Size::ZERO;
        for c in ctx.children() {
            let d = ctx.measure_child(c, available);
            s = Size::new(s.width.max(d.width), s.height.max(d.height));
        }
        s
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        let theme = *ctx.theme();
        self.render_for_theme(ctx.rect(), scene, &theme);
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        Some(kanesumi_element::AccessInfo::new(kanesumi_element::AccessRole::Group, String::new(), None, None))
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use crate::text::MetroText;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Align, Insets, LayoutProps, WidgetId};

    fn theme() -> MetroTheme {
        MetroTheme::ether_dark()
    }

    /// 在表面下挂一个文本子节点，验证「容器量测取子节点最大值」。
    fn harness(child: Option<MetroText>) -> (TestHarness, WidgetId, Option<WidgetId>) {
        let mut h = TestHarness::new(300.0, 200.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroSurface::new(ControlShape::from(theme())),
            LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start),
        );
        let child = child.map(|c| {
            h.tree.insert_with(
                id,
                c,
                LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start),
            )
        });
        h.frame();
        (h, id, child)
    }

    #[test]
    fn measures_to_child_extent_and_passes_insurance_checks() {
        let (h, id, child) = harness(Some(MetroText::body(
            "一段用来撑开容器宽度的文本",
            Color::WHITE,
        )));
        let r = h.rect(id);
        assert!(r.size.width > 0.0 && r.size.height > 0.0, "应撑开：{r:?}");
        assert_eq!(
            r.size,
            h.rect(child.unwrap()).size,
            "表面尺寸 = 子节点期望尺寸"
        );
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, Insets::ZERO);
    }

    #[test]
    fn empty_surface_measures_zero() {
        let (h, id, _) = harness(None);
        assert_eq!(h.rect(id).size.width, 0.0);
        assert_eq!(h.rect(id).size.height, 0.0);
    }

    /// 压窄用例：表面被强制 40px 宽后子文本换行，三断言仍成立。
    #[test]
    fn squeezed_width_still_within() {
        let mut h = TestHarness::new(300.0, 200.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroSurface::new(ControlShape::from(theme())),
            LayoutProps::default()
                .with_width(Some(40.0))
                .with_h_align(Align::Start)
                .with_v_align(Align::Start),
        );
        h.tree.insert_with(
            id,
            MetroText::body("很长的一行中文文本需要换行收束", Color::WHITE),
            LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start),
        );
        h.frame();
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, Insets::ZERO);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_canvas::SceneCommand;

    #[test]
    fn renders_background() {
        let theme = MetroTheme::ether_dark();
        let surface = MetroSurface::new(ControlShape::from(theme));
        let mut scene = Scene::default();
        surface.render(Rect::new(0.0, 0.0, 100.0, 50.0), &mut scene);
        assert_eq!(scene.commands.len(), 1);
        assert!(matches!(scene.commands[0], SceneCommand::FillRect { .. }));
    }

    #[test]
    fn tint_adds_overlay() {
        let theme = MetroTheme::ether_dark();
        let surface =
            MetroSurface::new(ControlShape::from(theme)).with_tint(theme.indication.press_tint);
        let mut scene = Scene::default();
        surface.render(Rect::new(0.0, 0.0, 100.0, 50.0), &mut scene);
        assert_eq!(scene.commands.len(), 2);
    }
}
