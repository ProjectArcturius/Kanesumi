use kanesumi_canvas::icon::Icon;
use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::sizes::ICON_16;
use kanesumi_core::{MetroTheme, Rect, Size};
use kanesumi_element::Align;

use crate::state::ControlState;
use crate::symbol::Symbol;

/// 图标按钮尺寸档（`Normal` = UWP AppBarButton 默认；`Compact` = 紧凑工具栏档）。
///
/// ⚠ `Compact` 的固有尺寸无一手源（UWP `AppBarButton` 紧凑模式取不到确切值），
/// 取 32 / 40 并登记为临时项 T24（`docs/CANON_VS_TEMPORARY.md`）。默认 [`Normal`]，
/// 现有外观不变。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum IconButtonSize {
    /// 默认：纯图标 48×48 / 带标签 68×56（`AppBarThemeMinHeight`）。
    #[default]
    Normal,
    /// 紧凑：纯图标 32×32 / 带标签 40×40（临时值 T24）。
    Compact,
}

/// MetroIconButton —— 图标按钮（AppBarButton 参考）。参 CONTROL_SPEC §2：
/// - 68 宽 × 56 最小高；图标 16px 上置 + 标签 12px 下置；
/// - 常态背景 Transparent；PointerOver 白 10%、Pressed 白 20%；
/// - 点击不夺焦点（`AllowFocusOnInteraction=false`）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MetroIconButton {
    /// 图标 glyph（字体字符，如 `\u{E72D}`）。`icon_bitmap` 为 `Some` 时优先用位图。
    pub icon: String,
    /// SVG 光栅化位图（可选）。`Some` 时替代字体 glyph 绘制。
    pub icon_bitmap: Option<Icon>,
    /// `with_symbol` 的 Symbol：绘制时按**当前**表面缩放取图（与 `SymbolIcon` 同一缓存）。
    /// 构造期预光栅的 `icon_bitmap` 只按当时的缩放出图 —— 构造早于表面拿到 2× 时会被放大发虚
    /// （de-a4 审阅 2× 样张实测），故 Symbol 优先于位图。
    pub symbol: Option<Symbol>,
    /// 图标染色（`Some` 时按 alpha 蒙版替换颜色；`None` = 原色）。
    pub icon_tint: Option<kanesumi_core::Color>,
    /// 标签（可空 → 纯图标模式，48×48）。
    pub label: String,
    /// 尺寸档（默认 `Normal`，现有外观不变）。
    pub size: IconButtonSize,
    pub state: ControlState,
}

impl MetroIconButton {
    pub fn new(icon: impl Into<String>) -> Self {
        Self {
            icon: icon.into(),
            icon_bitmap: None,
            symbol: None,
            icon_tint: None,
            label: String::new(),
            size: IconButtonSize::Normal,
            state: ControlState::Normal,
        }
    }

    pub fn with_label(icon: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            icon: icon.into(),
            icon_bitmap: None,
            symbol: None,
            icon_tint: None,
            label: label.into(),
            size: IconButtonSize::Normal,
            state: ControlState::Normal,
        }
    }

    /// 用 SVG 图标构建（`rasterize_svg` 输出）。`target_size` 为图标最长边像素。
    pub fn with_svg(
        svg_path: impl AsRef<std::path::Path>,
        target_size: u32,
        label: impl Into<String>,
    ) -> Option<Self> {
        let icon = kanesumi_canvas::rasterize_svg(svg_path, target_size)?;
        Some(Self {
            icon: String::new(),
            icon_bitmap: Some(icon),
            symbol: None,
            icon_tint: None,
            label: label.into(),
            size: IconButtonSize::Normal,
            state: ControlState::Normal,
        })
    }

    /// 按主题图标名构建（图标名来源，tp-b4）：`kanesumi-platform::icons` 解析 freedesktop
    /// 主题（含继承与回退链），再走与 [`Self::with_svg`] 同一条光栅化路径。
    /// `size_pt` 为图标标称尺寸（逻辑 pt），`scale` 为目标倍率；查不到返回 `None`，
    /// 调用方按不可用降级（框架不为图标名造占位位图）。
    #[cfg(feature = "theme-icons")]
    pub fn with_theme_icon(
        name: impl AsRef<str>,
        size_pt: f32,
        scale: f32,
        label: impl Into<String>,
    ) -> Option<Self> {
        let file = kanesumi_platform::icons::IconLookup::find(name.as_ref(), size_pt, scale)?;
        // rasterize_image 按 PNG / JPEG / SVG 分派（kind_from_extension），与查找结果同口径。
        let icon = kanesumi_canvas::rasterize_image(&file.path, Some((size_pt.max(1.0) as u32, size_pt.max(1.0) as u32)))?;
        Some(Self {
            icon: String::new(),
            icon_bitmap: Some(icon),
            symbol: None,
            icon_tint: None,
            label: label.into(),
            size: IconButtonSize::Normal,
            state: ControlState::Normal,
        })
    }

    /// 按 WinUI `Symbol` 构建（de-a4）：图标走与 `SymbolIcon` 相同的候选名查找与染色，
    /// 查不到时退回字体 glyph 路径（`icon` = 该 Symbol 的 Segoe MDL2 码位；字体没有该字形
    /// 时只剩 label，与旧行为一致）。
    ///
    /// 染色不在构造期定值：`icon_tint` 保持 `None`，`draw_icon` 每帧取主题前景，
    /// 深 / 浅主题切换时图标跟着变（`symbol_icon_button_tint_follows_theme` 验证）。
    pub fn with_symbol(symbol: Symbol, label: impl Into<String>) -> Self {
        let mut btn = Self::with_label(symbol.mdl2().to_string(), label);
        btn.symbol = Some(symbol);
        #[cfg(feature = "theme-icons")]
        if let Some(icon) = crate::symbol::icon_for(symbol, ICON_16, kanesumi_canvas::surface_scale()) {
            btn.icon_bitmap = Some(icon);
        }
        btn
    }

    /// 设尺寸档（链式）。
    pub fn with_size(mut self, size: IconButtonSize) -> Self {
        self.size = size;
        self
    }

    /// 设置 SVG 位图与染色。
    pub fn set_svg_icon(&mut self, icon: Icon, tint: Option<kanesumi_core::Color>) {
        self.icon_bitmap = Some(icon);
        self.icon_tint = tint;
    }

    pub fn set_state(&mut self, state: ControlState) {
        self.state = state;
    }

    /// 固有尺寸：常规带标签 68×56 / 纯图标 48×48；紧凑带标签 40×40 / 纯图标 32×32。
    pub fn measure(&self) -> Size {
        match (self.size, self.label.is_empty()) {
            (IconButtonSize::Normal, true) => Size::new(48.0, 48.0),
            (IconButtonSize::Normal, false) => Size::new(68.0, 56.0),
            (IconButtonSize::Compact, true) => Size::new(32.0, 32.0),
            (IconButtonSize::Compact, false) => Size::new(40.0, 40.0),
        }
    }

    /// 命中测试。
    pub fn hit_test(&self, rect: Rect, pos: kanesumi_core::Point) -> bool {
        rect.contains(pos)
    }

    /// 渲染到 `rect`。顺序：交互 tint 底 → 图标 → 标签。
    /// 图标：`icon_bitmap` 优先（SVG），否则字体 glyph。
    pub fn render(&self, theme: &MetroTheme, _engine: &TextEngine, rect: Rect, scene: &mut Scene) {
        let colors = &theme.colors;
        let indication = &theme.indication;

        match self.state {
            ControlState::Hovered => scene.fill_rect(indication.hover_tint, rect),
            ControlState::Pressed => scene.fill_rect(indication.press_tint, rect),
            _ => {}
        }
        if self.state == ControlState::Focused {
            // 正典 §Ⅳ 双层焦点视觉：外 2px + 内 1px（图标按钮直角）。
            match theme.high_contrast_palette() {
                Some(p) => crate::focus::draw_focus_ring_colors(
                    scene,
                    p.button_text,
                    p.button_face,
                    rect,
                    kanesumi_core::CornerRadius::Square,
                ),
                None => crate::focus::draw_focus_ring(
                    scene,
                    indication.focus_stroke,
                    theme.scheme,
                    rect,
                    kanesumi_core::CornerRadius::Square,
                ),
            }
        }

        // 高对比乙族（AppBarButton L3637–3648；正典 §Ⅵ-4）：悬停 / 按下底 Highlight、
        // 字与图标 HighlightText；静止 ButtonText；禁用 GrayText。
        let fg = if let Some(p) = theme.high_contrast_palette() {
            crate::hc::item(p, self.state, false).foreground
        } else if self.state == ControlState::Disabled {
            colors
                .on_surface
                .with_alpha(colors.on_surface.a * indication.disabled_opacity)
        } else {
            colors.on_surface
        };

        if self.label.is_empty() {
            // 纯图标：居中
            let icon_rect = Rect::new(
                rect.origin.x + (rect.size.width - ICON_16) / 2.0,
                rect.origin.y + (rect.size.height - ICON_16) / 2.0,
                ICON_16,
                ICON_16,
            );
            self.draw_icon(fg, icon_rect, scene);
        } else {
            // 图标上置（16px），标签下置（12px）；紧凑档收窄上下留白。
            let (icon_top, label_bottom) = match self.size {
                IconButtonSize::Normal => (12.0, 8.0),
                IconButtonSize::Compact => (4.0, 4.0),
            };
            let icon_rect = Rect::new(
                rect.origin.x + (rect.size.width - ICON_16) / 2.0,
                rect.origin.y + icon_top,
                ICON_16,
                ICON_16,
            );
            self.draw_icon(fg, icon_rect, scene);
            let label_style = label_style();
            let label_rect = Rect::new(
                rect.origin.x + 2.0,
                rect.origin.y + rect.size.height - label_bottom - label_style.line_height,
                rect.size.width - 4.0,
                label_style.line_height,
            );
            scene.text(
                self.label.clone(),
                label_rect,
                fg,
                label_style,
                TextAlign::Center,
            );
        }
    }

    /// 绘制图标：Symbol（绘制时按当前缩放取图）→ SVG 位图（tint 染色）→ 字体 glyph。
    fn draw_icon(&self, fg: kanesumi_core::Color, rect: Rect, scene: &mut Scene) {
        if let Some(symbol) = self.symbol
            && crate::symbol::draw_symbol(scene, symbol, rect, self.icon_tint.unwrap_or(fg), rect.size.width)
        {
            return;
        }
        if let Some(icon) = &self.icon_bitmap {
            let tint = self.icon_tint.or(Some(fg));
            scene.image(icon, rect, tint);
        } else {
            scene.text(self.icon.clone(), rect, fg, icon_style(), TextAlign::Center);
        }
    }
}

/// 图标字形样式：16px。图标字形保持 Normal —— 符号笔画本就细，加粗会糊。
fn icon_style() -> kanesumi_core::TextStyle {
    kanesumi_core::TextStyle::new(16.0, 16.0, kanesumi_core::FontWeight::Normal)
}

/// 标签样式：12px 正文小号（走令牌，参 §G-67）。
fn label_style() -> kanesumi_core::TextStyle {
    kanesumi_core::MetroTypography::metro().body_small
}

// ── 元素树接入（参 docs/ELEMENT_TREE.md §Ⅹ E3；模板同 button.rs）──────────────────
//
// 旧 API（无参 `measure` / `render` / `hit_test`）原样保留给未迁移的 App；
// `Widget` 实现只做量测转发、按框架状态绘制、把点击 / 键盘激活翻译成动作。
// 命中、焦点、hover / pressed 维护交给框架。

/// 元素树动作：图标按钮被激活（点击 / Enter / Space）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IconButtonClicked;

impl kanesumi_element::Widget for MetroIconButton {
    /// 默认摆放按 WinUI 2 默认样式：Left / Center（参 DEFAULT_ELEGANCE_PLAN §二）。
    fn default_align(&self) -> (Align, Align) {
        (Align::Start, Align::Center)
    }

    fn measure(
        &mut self,
        _ctx: &mut kanesumi_element::MeasureCtx,
        _available: Size,
    ) -> Size {
        MetroIconButton::measure(self)
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        let saved = self.state;
        self.state = crate::state::control_state(ctx.state());
        self.render(ctx.theme(), ctx.engine(), ctx.rect(), scene);
        self.state = saved;
    }

    fn event(&mut self, ctx: &mut kanesumi_element::EventCtx, event: &kanesumi_element::Event) {
        use kanesumi_element::{Event, Key};
        if matches!(
            event,
            Event::Click
                | Event::KeyDown {
                    key: Key::Enter | Key::Char(' '),
                    ..
                }
        ) {
            ctx.emit(IconButtonClicked);
            ctx.set_handled();
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        Some(kanesumi_element::AccessInfo::new(kanesumi_element::AccessRole::Button, if self.label.is_empty() {
                self.icon.clone()
            } else {
                self.label.clone()
            }, None, None))
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Align, Insets, Key, LayoutProps, WidgetId};

    fn harness() -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(320.0, 200.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroIconButton::with_label("\u{E72D}", "分享"),
            LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start),
        );
        h.frame();
        (h, id)
    }

    #[test]
    fn click_and_keyboard_activate() {
        let (mut h, id) = harness();
        h.click(id);
        h.tab();
        h.key(Key::Enter);
        h.key(Key::Char(' '));
        assert_eq!(h.take::<IconButtonClicked>().len(), 3);
    }

    #[test]
    fn sizes_and_passes_insurance_checks() {
        let (h, id) = harness();
        assert_eq!(h.rect(id).size, kanesumi_core::Size::new(68.0, 56.0));
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, Insets::ZERO);
    }

    #[test]
    fn compact_size_measures_and_passes_insurance_checks() {
        let mut h = TestHarness::new(320.0, 200.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroIconButton::new("\u{E72D}").with_size(IconButtonSize::Compact),
            LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start),
        );
        h.frame();
        assert_eq!(h.rect(id).size, kanesumi_core::Size::new(32.0, 32.0));
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, Insets::ZERO);
    }

    #[test]
    fn tab_focuses() {
        let (mut h, id) = harness();
        h.tab();
        assert_eq!(h.tree.focused(), Some(id));
    }

    #[test]
    fn disabled_ignores_activation() {
        let (mut h, id) = harness();
        h.tree.set_enabled(id, false);
        h.frame();
        h.click(id);
        assert!(h.take::<IconButtonClicked>().is_empty());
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
        ] {
            if let Ok(e) = TextEngine::load(p) {
                return Some(e);
            }
        }
        None
    }

    #[test]
    fn measure_follows_label() {
        assert_eq!(MetroIconButton::new("x").measure(), Size::new(48.0, 48.0));
        assert_eq!(
            MetroIconButton::with_label("x", "Share").measure(),
            Size::new(68.0, 56.0)
        );
        // 紧凑档（T24：32 / 40）；默认档不受影响。
        assert_eq!(
            MetroIconButton::new("x")
                .with_size(IconButtonSize::Compact)
                .measure(),
            Size::new(32.0, 32.0)
        );
        assert_eq!(
            MetroIconButton::with_label("x", "Share")
                .with_size(IconButtonSize::Compact)
                .measure(),
            Size::new(40.0, 40.0)
        );
    }

    #[test]
    fn compact_renders_within_bounds() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let btn =
            MetroIconButton::with_label("\u{E72D}", "分享").with_size(IconButtonSize::Compact);
        assert_eq!(btn.measure(), Size::new(40.0, 40.0));
        let mut scene = Scene::default();
        btn.render(
            &theme,
            &engine,
            Rect::new(0.0, 0.0, 40.0, 40.0),
            &mut scene,
        );
        let texts = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::Text { .. }))
            .count();
        assert_eq!(texts, 2, "图标 + 标签");
        for cmd in &scene.commands {
            if let SceneCommand::Text { rect: r, .. } = cmd {
                assert!(
                    r.origin.y >= -0.5 && r.origin.y + r.size.height <= 40.5,
                    "紧凑档文本不得越出 rect：{r:?}"
                );
            }
        }
    }

    #[test]
    fn renders_icon_and_label() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let btn = MetroIconButton::with_label("\u{E72D}", "Share");
        let mut scene = Scene::default();
        btn.render(&theme, &engine, Rect::new(0.0, 0.0, 68.0, 56.0), &mut scene);
        let texts = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::Text { .. }))
            .count();
        assert_eq!(texts, 2, "图标 + 标签");
    }

    #[test]
    fn hover_adds_tint() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let mut btn = MetroIconButton::new("x");
        btn.state = ControlState::Hovered;
        let mut scene = Scene::default();
        btn.render(&theme, &engine, Rect::new(0.0, 0.0, 48.0, 48.0), &mut scene);
        assert!(
            scene
                .commands
                .iter()
                .any(|c| matches!(c, SceneCommand::FillRect { .. }))
        );
    }

    #[test]
    fn hit_test_contains() {
        let btn = MetroIconButton::new("x");
        let rect = Rect::new(0.0, 0.0, 48.0, 48.0);
        assert!(btn.hit_test(rect, kanesumi_core::Point::new(24.0, 24.0)));
        assert!(!btn.hit_test(rect, kanesumi_core::Point::new(100.0, 100.0)));
    }

    #[test]
    fn disabled_lowers_fg() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let mut btn = MetroIconButton::new("x");
        btn.state = ControlState::Disabled;
        let mut scene = Scene::default();
        btn.render(&theme, &engine, Rect::new(0.0, 0.0, 48.0, 48.0), &mut scene);
        let Some(SceneCommand::Text { color, .. }) = scene
            .commands
            .iter()
            .find(|c| matches!(c, SceneCommand::Text { .. }))
        else {
            panic!("应画图标文本");
        };
        assert!(color.a < 1.0, "禁用态前景应降透明度");
    }

    #[test]
    fn svg_bitmap_renders_image_command() {
        // 最小 SVG → IconButton 位图
        let dir = std::env::temp_dir();
        let path = dir.join("kanesumi_iconbtn_test.svg");
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="16" height="16" fill="#fff"/></svg>"##;
        std::fs::write(&path, svg).unwrap();
        let Some(btn) = MetroIconButton::with_svg(&path, 16, "Share") else {
            panic!("SVG 图标构建失败");
        };
        assert!(btn.icon_bitmap.is_some(), "位图已光栅化");
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let mut scene = Scene::default();
        btn.render(&theme, &engine, Rect::new(0.0, 0.0, 68.0, 56.0), &mut scene);
        assert!(
            scene
                .commands
                .iter()
                .any(|c| matches!(c, SceneCommand::Image { .. })),
            "SVG 图标应产出 Image 命令"
        );
    }
}
