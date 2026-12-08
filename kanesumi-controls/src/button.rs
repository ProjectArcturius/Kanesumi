use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::typography::{TextVAlign, TextStyle};
use kanesumi_core::{MetroTheme, Rect, Size};
use kanesumi_element::Align;

use crate::state::ControlState;
use crate::symbol::Symbol;

/// 内边距（CONTROL_SPEC §1：`8,5,8,6`）。标签与内容槽共用同一组值 ——
/// 两处各写一套会让「有内容 / 无内容」的按钮在同一个界面上差 1px。
pub(crate) const PAD_X: f32 = 8.0;
const PAD_TOP: f32 = kanesumi_core::sizes::BUTTON_PAD_TOP;
const PAD_BOTTOM: f32 = kanesumi_core::sizes::BUTTON_PAD_BOTTOM;

/// `with_symbol` 的图标尺寸：对应 Ncrust「全部播放」按钮里的 `<FontIcon FontSize="14"/>`。
const SYMBOL_SIZE: f32 = kanesumi_core::sizes::SYMBOL_BUTTON_ICON;
/// 图标与文字之间的间距：`<StackPanel Orientation="Horizontal" Spacing="8">`。
const SYMBOL_GAP: f32 = kanesumi_core::sizes::SYMBOL_TEXT_GAP;

/// 按钮种类：Standard（surface 底）/ Accent（强调色底）。对齐 UWP Standard/Accent。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ButtonKind {
    Standard,
    Accent,
}

/// MetroButton —— 命令按钮。参 CONTROL_SPEC §1：
/// - Padding `8,5,8,6`、无 MinWidth（尺寸 = 内容 + Padding）；
/// - 四态颜色硬切换（无过渡）；按压反馈 = 位移微下沉（PointerDown，~100ms）；
/// - Accent 前景恒白，仅禁用降 40%。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MetroButton {
    pub label: String,
    pub state: ControlState,
    pub kind: ButtonKind,
    /// `with_symbol` 设置的图标；`None` = 纯文字按钮。查不到图标时量测与绘制都退化为
    /// 纯文字（同一判据 `shows_symbol`），字段保留原值不改写。
    pub symbol: Option<Symbol>,
    /// 可选 Reveal 样式（R0 §9.2 `ButtonRevealStyle`，默认关）。
    pub reveal: bool,
}

impl MetroButton {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            state: ControlState::Normal,
            kind: ButtonKind::Standard,
            symbol: None,
            reveal: false,
        }
    }

    pub fn accent(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            state: ControlState::Normal,
            kind: ButtonKind::Accent,
            symbol: None,
            reveal: false,
        }
    }

    /// 构造「14pt 图标 + 间距 8 + 文字」按钮（对应 Ncrust「全部播放」按钮的
    /// `<StackPanel Orientation="Horizontal" Spacing="8"><FontIcon FontSize="14"/><TextBlock/></StackPanel>`）。
    ///
    /// 查不到 freedesktop 图标时退化成纯文字按钮，**不留空位**（量测与绘制同一判据）。
    pub fn with_symbol(symbol: Symbol, text: impl Into<String>) -> Self {
        Self {
            label: text.into(),
            state: ControlState::Normal,
            kind: ButtonKind::Standard,
            symbol: Some(symbol),
            reveal: false,
        }
    }

    /// 可选 Reveal 样式（R0 §9.2 `ButtonRevealStyle`，默认关）。
    ///
    /// Normal / PointerOver 底 `BaseLowReveal`、Pressed 底 `BaseMediumLowRevealBaseLow`；
    /// 边框 Normal 透明、PointerOver `BaseMediumLow`、Pressed 透明（见 `render_chrome`）。
    pub fn with_reveal(mut self, on: bool) -> Self {
        self.reveal = on;
        self
    }

    /// 当前图标主题里有没有这颗图标（没有就按纯文字量测 / 绘制）。
    fn shows_symbol(&self) -> bool {
        self.symbol
            .is_some_and(|s| crate::symbol::is_available(s, SYMBOL_SIZE))
    }

    pub fn set_state(&mut self, state: ControlState) {
        self.state = state;
    }

    /// 固有尺寸：文本宽度 + 左右 8px 内边距（UWP `8,5,8,6`），高 = 行高 + 上下 5/6px。
    /// 量测随声明字重（T7）：窄量测会让加粗标签画出量得的矩形。
    ///
    /// `with_symbol` 且图标可解析时再加「图标 14 + 间距 8」；图标不可解析时与纯文字同宽
    /// （`button_with_symbol_measures_icon_plus_text` 两种宽度都测）。
    pub fn measure(&self, engine: &TextEngine, style: TextStyle) -> Size {
        let text = engine.measure_with_spacing_weighted(
            &self.label,
            style.size,
            style.letter_spacing_em,
            style.weight,
        );
        let icon = if self.shows_symbol() {
            SYMBOL_SIZE + SYMBOL_GAP
        } else {
            0.0
        };
        let width = text + 16.0 + icon;
        let height = kanesumi_core::sizes::CONTROL_HEIGHT.max(style.line_height + 10.0);
        Size::new(width, height)
    }

    /// 命中测试。
    pub fn hit_test(&self, rect: Rect, pos: kanesumi_core::Point) -> bool {
        rect.contains(pos)
    }

    /// 渲染到 `rect`。顺序：底色 → 交互 tint → 焦点描边 →（可选）图标 + 标签。
    pub fn render(&self, theme: &MetroTheme, engine: &TextEngine, rect: Rect, scene: &mut Scene) {
        self.render_chrome(theme, rect, scene);

        let fg = self.foreground(theme);
        if self.shows_symbol()
            && let Some(symbol) = self.symbol
        {
            // 图标按按钮矩形竖向居中；文字在同一矩形里用 TextVAlign::Center，
            // 行盒中线也落在矩形中线上，于是两者同中线（回归见
            // `button_with_symbol_centers_icon_and_text`）。
            // 「图标 + 间距 + 文字」整组水平居中（WinUI Button `HorizontalContentAlignment=Center`）：
            // 按钮被拉宽时内容不贴左；固有宽度时起点恰为 PAD_X，窄于固有宽度时也不越过 PAD_X。
            let body = theme.typography.body;
            let text_w = engine.measure_with_spacing_weighted(
                &self.label,
                body.size,
                body.letter_spacing_em,
                body.weight,
            );
            let group_w = SYMBOL_SIZE + SYMBOL_GAP + text_w;
            let start_x = rect.origin.x + ((rect.size.width - group_w) / 2.0).max(PAD_X);
            let icon_rect = Rect::new(
                start_x,
                rect.origin.y + (rect.size.height - SYMBOL_SIZE) / 2.0,
                SYMBOL_SIZE,
                SYMBOL_SIZE,
            );
            // draw_symbol 内部走（Symbol, 物理像素）缓存：首帧查文件，之后每帧只 clone Arc。
            if crate::symbol::draw_symbol(scene, symbol, icon_rect, fg, SYMBOL_SIZE) {
                let text_x = icon_rect.right() + SYMBOL_GAP;
                let label_rect = Rect::new(
                    text_x,
                    rect.origin.y,
                    (rect.right() - PAD_X - text_x).max(0.0),
                    rect.size.height,
                );
                scene.label(
                    self.label.clone(),
                    label_rect,
                    fg,
                    theme.typography.body.with_v_align(TextVAlign::Center),
                    TextAlign::Left,
                );
                return;
            }
        }

        // 标签：用**按钮内边距内的可用矩形**居中，单行省略号收束。
        //
        // 旧实现把绘制矩形宽度设成 `engine.measure(label)` —— 量测宽度只应决定 `measure()`
        // 的固有尺寸，一旦 App 给的 rect 比固有尺寸窄，文字就画到按钮外（参 V6）。
        // 2026-09-22 溢出审计 P0-1：绘制矩形必须由 rect 派生，永不由量测宽度派生。
        // 纵向交给 TextVAlign::Center（墨迹中线对齐矩形中线；de-a2 起为光学中线）。
        // 参 o4 纵向对齐。
        let label_rect = Rect::new(
            rect.origin.x + PAD_X,
            rect.origin.y,
            (rect.size.width - PAD_X * 2.0).max(0.0),
            rect.size.height,
        );
        scene.label(
            self.label.clone(),
            label_rect,
            fg,
            theme.typography.body.with_v_align(TextVAlign::Center),
            TextAlign::Center,
        );
    }

    /// 只画「按钮本身」：底色 → 交互 tint → 焦点描边。内容槽模式复用这里，
    /// 于是「有内容的按钮」与普通按钮在底色与焦点视觉上不可能长得不一样。
    ///
    /// 高对比（正典 §Ⅵ-4 甲族）：悬停 / 按下**底不变**，字与边换 Highlight；
    /// 交互 tint 改实色只在乙族使用，这里不再叠加半透明（结构测试要求 alpha = 1）。
    pub fn render_chrome(&self, theme: &MetroTheme, rect: Rect, scene: &mut Scene) {
        let indication = &theme.indication;
        let palette = theme.high_contrast_palette();
        let hc = palette.map(|p| crate::hc::surface(p, self.state));

        // 可选 `ButtonRevealStyle`（R0 §9.2）：Normal / PointerOver 底 BaseLow，
        // Pressed 底 BaseMediumLow；边框 Normal 透明、PointerOver BaseMediumLow、
        // Pressed 透明。禁用态按样式表回 `BaseLowBrush`（非 Reveal），走下面的旧路径。
        let reveal = self.reveal && hc.is_none() && self.state != ControlState::Disabled;
        if reveal {
            use crate::reveal_style::{RevealBrush, border, fill};
            let corner = theme.tokens.corner_radius;
            let fill_brush = if self.state == ControlState::Pressed {
                RevealBrush::BaseMediumLowBaseLow
            } else {
                RevealBrush::BaseLow
            };
            fill(scene, rect, corner, theme, fill_brush);
            // `ButtonRevealBorderThemeThickness = 2`（README §9.3 的 OS 常量）。
            let border_brush = if self.state == ControlState::Hovered {
                RevealBrush::BaseMediumLowBaseLow
            } else {
                RevealBrush::Transparent
            };
            border(scene, rect, corner, 2.0, theme, border_brush);
        } else {
            let bg = match self.state {
                ControlState::Disabled => {
                    let bg = hc.map_or_else(|| self.background(theme), |c| c.background);
                    bg.with_alpha(bg.a * indication.disabled_opacity)
                }
                _ => hc.map_or_else(|| self.background(theme), |c| c.background),
            };
            scene.fill_rounded_rect(bg, rect, theme.tokens.corner_radius);

            match self.state {
                // 高对比的悬停 / 按下由字与边表达（见 `foreground` / `high_contrast_border`）。
                ControlState::Hovered | ControlState::Pressed if hc.is_none() => {
                    let tint = if self.state == ControlState::Pressed {
                        indication.press_tint
                    } else {
                        indication.hover_tint
                    };
                    scene.fill_rect(tint, rect);
                }
                _ => {}
            }
        }

        // 高对比：透明边框变可见（正典 §Ⅵ-5 第 2 条；按钮边框厚度三种方案都是 2）。
        if let Some(c) = hc {
            scene.stroke_rounded_rect(c.border, rect, 2.0, theme.tokens.corner_radius);
        }

        if self.state == ControlState::Focused {
            match palette {
                // 高对比焦点框：外 ButtonText、内 ButtonFace（正典 §Ⅵ-3）。
                Some(p) => crate::focus::draw_focus_ring_colors(
                    scene,
                    p.button_text,
                    p.button_face,
                    rect,
                    theme.tokens.corner_radius,
                ),
                None => {
                    // 正典 §Ⅳ 双层焦点视觉：外 2px 焦点色 + 内 1px 对比色。
                    crate::focus::draw_focus_ring(
                        scene,
                        indication.focus_stroke,
                        theme.scheme,
                        rect,
                        theme.tokens.corner_radius,
                    );
                }
            }
        }
    }

    /// 高对比下按钮的边框色（非高对比返回 `None`）。
    pub fn high_contrast_border(&self, theme: &MetroTheme) -> Option<kanesumi_core::Color> {
        theme
            .high_contrast_palette()
            .map(|p| crate::hc::surface(p, self.state).border)
    }

    /// 按钮底色（Standard = 控件填充，Accent = 强调色）。
    pub fn background(&self, theme: &MetroTheme) -> kanesumi_core::Color {
        // 高对比：强调色不出现（取证 §3.1 `Background*` / accent 族 → ButtonFace），
        // 两种按钮同一张面，靠字与边区分交互状态。
        if let Some(p) = theme.high_contrast_palette() {
            return p.button_face;
        }
        match self.kind {
            // 标准按钮底取 UWP `ButtonBackground`（BaseLow 20% 叠加色），不得取 `surface` ——
            // 浅色下 `surface` 与页面同为白，#FFFFFF 按钮在白页上不可见
            // （参 docs/research/2026-10-01_light_palette_audit.md）。
            ButtonKind::Standard => theme.colors.control_fill,
            ButtonKind::Accent => theme.colors.primary,
        }
    }

    /// 前景色（标签 / 内容槽里由应用自行取色时的参照）。
    pub fn foreground(&self, theme: &MetroTheme) -> kanesumi_core::Color {
        if let Some(p) = theme.high_contrast_palette() {
            return crate::hc::surface(p, self.state).foreground;
        }
        match self.kind {
            ButtonKind::Standard => theme.colors.on_surface,
            ButtonKind::Accent => theme.colors.on_primary,
        }
    }

    /// 元素树「内容槽」：子节点存在时它就是按钮的内容，标签不再绘制
    /// （对应 XAML `Button.Content` 为任意元素时的语义）。
    ///
    /// `label` 仍然保留 —— 它在内容槽模式下是**无障碍名字**（XAML
    /// `AutomationProperties.Name` 的角色），否则图标按钮在读屏里会是没有名字的按钮。
    pub fn has_content(children: usize) -> bool {
        children > 0
    }

    /// 内容槽的内边距矩形（CONTROL_SPEC §1 `8,5,8,6`）。
    pub fn content_rect(rect: Rect) -> Rect {
        Rect::new(
            rect.origin.x + PAD_X,
            rect.origin.y + PAD_TOP,
            (rect.size.width - PAD_X * 2.0).max(0.0),
            (rect.size.height - PAD_TOP - PAD_BOTTOM).max(0.0),
        )
    }
}

// ── 元素树接入（参 docs/ELEMENT_TREE.md §Ⅹ E2：参照控件）────────────────────────
//
// 迁移模板：旧 API（`measure(engine, style)` / `render(theme, engine, rect, scene)`）原样保留给
// 未迁移的 App；`Widget` 实现只做三件事 —— 量测转发、按框架状态绘制、把指针 / 键盘激活
// 翻译成动作。命中、焦点、hover / pressed 维护全部交给框架。

/// 元素树动作：按钮被激活（点击 / Enter / Space）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonClicked;

impl kanesumi_element::Widget for MetroButton {
    /// 默认摆放按 WinUI 2 默认样式：Left / Center（参 DEFAULT_ELEGANCE_PLAN §二）。
    fn default_align(&self) -> (Align, Align) {
        (Align::Start, Align::Center)
    }

    fn measure(&mut self, ctx: &mut kanesumi_element::MeasureCtx, available: Size) -> Size {
        let kids = ctx.children();
        if !MetroButton::has_content(kids.len()) {
            return MetroButton::measure(self, ctx.engine(), ctx.theme().typography.body);
        }
        // 内容槽模式：尺寸由内容决定（内边距之内），高度至少容下一行文字，
        // 否则只有 16px 图标的按钮会比同排文字按钮矮一截。
        let style = ctx.theme().typography.body;
        let avail = Size::new(
            (available.width - PAD_X * 2.0).max(0.0),
            (available.height - PAD_TOP - PAD_BOTTOM).max(0.0),
        );
        let mut content = Size::ZERO;
        for c in kids {
            let d = ctx.measure_child(c, avail);
            content = Size::new(content.width.max(d.width), content.height.max(d.height));
        }
        Size::new(
            content.width + PAD_X * 2.0,
            content.height.max(style.line_height) + PAD_TOP + PAD_BOTTOM,
        )
    }

    fn arrange(&mut self, ctx: &mut kanesumi_element::ArrangeCtx, rect: Rect) {
        // 内容排进内边距之内的矩形；没有内容时零开销（默认铺满不适用于内容槽语义，
        // 子节点若被铺满会顶到描边上）。
        let inner = MetroButton::content_rect(rect);
        for c in ctx.children() {
            ctx.arrange_child(c, inner);
        }
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        let saved = self.state;
        self.state = crate::state::control_state(ctx.state());
        let has_content = MetroButton::has_content(ctx.children().len());
        if has_content {
            // 底色 / 交互 tint / 焦点环照画，标签让位给内容（内容由框架按树序绘制）。
            self.render_chrome(ctx.theme(), ctx.rect(), scene);
        } else {
            self.render(ctx.theme(), ctx.engine(), ctx.rect(), scene);
        }
        self.state = saved;
    }

    fn event(&mut self, ctx: &mut kanesumi_element::EventCtx, event: &kanesumi_element::Event) {
        use kanesumi_element::{Event, Key};
        match event {
            Event::Click => {
                ctx.emit(ButtonClicked);
                ctx.set_handled();
            }
            // 按钮族忽略按住连发（repeat=true）：否则按住 Enter/Space 会连发激活
            // （任务 k-key-repeat §设计 4）。
            Event::KeyDown {
                key: Key::Enter | Key::Char(' '),
                repeat: false,
                ..
            } => {
                ctx.emit(ButtonClicked);
                ctx.set_handled();
            }
            _ => {}
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        Some(kanesumi_element::AccessInfo::new(kanesumi_element::AccessRole::Button, self.label.clone(), None, None))
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Align, Key, LayoutProps};

    fn harness() -> (TestHarness, kanesumi_element::WidgetId) {
        let mut h = TestHarness::new(320.0, 200.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroButton::new("确定"),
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
        assert_eq!(h.take::<ButtonClicked>().len(), 3);
    }

    #[test]
    fn sizes_to_content_and_passes_insurance_checks() {
        let (mut h, id) = harness();
        let r = h.rect(id);
        assert!(r.size.width > 16.0 && r.size.height > 11.0, "{r:?}");
        h.move_to(h.center(id));
        h.frame();
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, kanesumi_element::Insets::ZERO);
        h.assert_access_contract();
    }

    /// 无障碍契约（E3）：快照带角色与标签文本；禁用反映在快照（参 access.rs）。
    #[test]
    fn access_contract_and_disabled_reflection() {
        use kanesumi_element::{AccessRole, AccessViolationKind};
        let (mut h, id) = harness();
        let snap = h.access_snapshot();
        let node = snap.find(id).expect("按钮在快照内");
        assert_eq!(node.role, Some(AccessRole::Button));
        assert_eq!(node.name.as_deref(), Some("确定"), "名字取自控件标签");
        assert!(node.focusable);
        assert!(kanesumi_element::check_access_contract(&h.tree, &snap).is_empty());

        h.tree.set_enabled(id, false);
        h.frame();
        let snap = h.access_snapshot();
        assert!(snap.find(id).unwrap().disabled, "禁用反映在快照");
        h.assert_access_contract();

        // 反向自检：过期快照被禁用检查抓住（防止检查形同虚设）。
        let stale = snap;
        h.tree.set_enabled(id, true);
        h.frame();
        let vs = kanesumi_element::check_disabled_state(&h.tree, &stale);
        assert!(
            vs.iter().any(|v| v.id == id && v.kind == AccessViolationKind::DisabledMismatch),
            "过期快照被抓住"
        );
    }

    #[test]
    fn hover_uses_framework_state() {
        let (mut h, id) = harness();
        let normal = h.tree.painted(id).to_vec();
        h.move_to(h.center(id));
        h.frame();
        assert_ne!(h.tree.painted(id), normal.as_slice(), "悬停后应重画出 hover tint");
    }

    #[test]
    fn disabled_button_ignores_activation() {
        let (mut h, id) = harness();
        h.tree.set_enabled(id, false);
        h.frame();
        h.click(id);
        assert!(h.take::<ButtonClicked>().is_empty());
    }

    /// 按住 Enter/Space 的连发（repeat=true）不得重复激活按钮（任务 k-key-repeat §设计 4）。
    #[test]
    fn repeat_keydown_ignores_activation() {
        let (mut h, id) = harness();
        h.click(id); // 指针激活一次
        h.tab(); // 聚焦
        h.tree
            .key_down_ex(Key::Enter, kanesumi_element::Modifiers::NONE, false);
        h.tree
            .key_down_ex(Key::Enter, kanesumi_element::Modifiers::NONE, true);
        assert_eq!(
            h.take::<ButtonClicked>().len(),
            2,
            "指针 + 首次按下各一次；repeat=true 连发不得激活"
        );
    }

    // ── 内容槽（Button.Content 对等物，2026-11-06）──────────────────────────────

    /// 按钮里放内容：`MetroButton` 之下再挂子节点即为内容（图标 + 文字这类图标按钮）。
    fn content_harness() -> (TestHarness, kanesumi_element::WidgetId, kanesumi_element::WidgetId) {
        use kanesumi_element::widgets::{Label, Stack};
        let mut h = TestHarness::new(320.0, 200.0);
        let button = h.tree.insert_with(
            h.root(),
            MetroButton::new("复制到剪贴板"),
            LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start),
        );
        let row = h.tree.insert(button, Stack::row().with_spacing(6.0));
        let label = h.tree.insert(row, Label::new("复制"));
        h.frame();
        (h, button, label)
    }

    #[test]
    fn content_slot_sizes_button_by_its_child() {
        let (h, button, _) = content_harness();
        let r = h.rect(button);
        let inner = h.rect(h.tree.children(button)[0]);
        assert!(
            r.size.width >= inner.size.width + 16.0 - 0.5,
            "按钮宽 = 内容宽 + 左右内边距（按钮 {r:?}，内容 {inner:?}）"
        );
        assert!(
            (r.size.width - (inner.size.width + 16.0)).abs() <= 0.5,
            "内容槽模式按内容定宽，不按标签：按钮 {} vs 内容 {}",
            r.size.width,
            inner.size.width
        );
        assert!(
            inner.origin.x >= r.origin.x + 8.0 - 0.5 && inner.right() <= r.right() - 8.0 + 0.5,
            "内容被内边距收进按钮内：{inner:?} ⊄ {r:?}"
        );
        h.assert_contained();
    }

    #[test]
    fn content_slot_suppresses_label_painting() {
        use kanesumi_canvas::SceneCommand;
        let (h, button, _) = content_harness();
        let texts: Vec<String> = h
            .tree
            .painted(button)
            .iter()
            .filter_map(|c| match c {
                SceneCommand::Text { content, .. } => Some(content.clone()),
                _ => None,
            })
            .collect();
        assert!(
            !texts.iter().any(|t| t == "复制到剪贴板"),
            "内容槽模式下按钮不再画自己的标签（实得 {texts:?}）"
        );
        // 但仍然画了按钮本身（底色 / 圆角）。
        assert!(
            h.tree
                .painted(button)
                .iter()
                .any(|c| matches!(c, SceneCommand::FillRect { .. })),
            "内容槽模式仍要画底色"
        );
    }

    #[test]
    fn content_slot_keeps_label_as_accessibility_name() {
        let (h, button, _) = content_harness();
        let snap = h.access_snapshot();
        let node = snap.find(button).expect("按钮在快照内");
        assert_eq!(
            node.name.as_deref(),
            Some("复制到剪贴板"),
            "内容槽模式下标签是读屏名字（XAML AutomationProperties.Name）"
        );
        h.assert_access_contract();
    }

    #[test]
    fn clicking_content_still_activates_button() {
        let (mut h, button, label) = content_harness();
        // 点在内容上：事件命中子节点后冒泡到按钮，按钮照样发出动作。
        let p = h.center(label);
        h.click_at(p);
        assert_eq!(
            h.take::<ButtonClicked>().len(),
            1,
            "点内容 = 点按钮（事件冒泡），实得矩形 {button:?}"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_canvas::SceneCommand;

    fn find_font() -> Option<std::path::PathBuf> {
        if let Ok(p) = std::env::var("KANESUMI_TEST_FONT") {
            let p = std::path::PathBuf::from(p);
            if p.exists() {
                return Some(p);
            }
        }
        for p in [
            "C:/Windows/Fonts/segoeui.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ] {
            let p = std::path::PathBuf::from(p);
            if p.exists() {
                return Some(p);
            }
        }
        None
    }

    fn scene_of(btn: &MetroButton, state: ControlState) -> Scene {
        let p = find_font().expect("测试字体缺失，请设 KANESUMI_TEST_FONT");
        let engine = TextEngine::load(p).unwrap();
        let theme = MetroTheme::ether_dark();
        let mut btn = btn.clone();
        btn.state = state;
        let rect = Rect::new(0.0, 0.0, 100.0, 38.0);
        let mut scene = Scene::default();
        btn.render(&theme, &engine, rect, &mut scene);
        scene
    }

    fn font_available() -> bool {
        find_font().is_some()
    }

    #[test]
    fn renders_surface_and_label() {
        if !font_available() {
            return;
        }
        let scene = scene_of(&MetroButton::new("OK"), ControlState::Normal);
        assert_eq!(scene.commands.len(), 2, "底色 + 标签");
        assert!(matches!(scene.commands[0], SceneCommand::FillRect { .. }));
        assert!(matches!(scene.commands[1], SceneCommand::Text { .. }));
    }

    #[test]
    fn focus_adds_stroke() {
        if !font_available() {
            return;
        }
        let scene = scene_of(&MetroButton::new("OK"), ControlState::Focused);
        assert!(
            scene
                .commands
                .iter()
                .any(|c| matches!(c, SceneCommand::StrokeRect { .. }))
        );
    }

    #[test]
    fn disabled_reduces_alpha() {
        if !font_available() {
            return;
        }
        let scene = scene_of(&MetroButton::new("OK"), ControlState::Disabled);
        let Some(SceneCommand::FillRect { color, .. }) = scene.commands.first() else {
            panic!("首命令应为底色");
        };
        assert!(color.a < 1.0, "禁用态底色应半透明，实际 a={}", color.a);
    }

    #[test]
    fn measure_grows_with_label() {
        let Some(p) = find_font() else { return };
        let engine = TextEngine::load(p).unwrap();
        let style = MetroTheme::default().typography.body;
        let short = MetroButton::new("OK");
        let long = MetroButton::new("很长很长的按钮文本很长很长的按钮文本");
        assert!(long.measure(&engine, style).width > short.measure(&engine, style).width);
    }

    #[test]
    fn hit_test_contains() {
        let btn = MetroButton::new("OK");
        let rect = Rect::new(10.0, 10.0, 100.0, 38.0);
        assert!(btn.hit_test(rect, kanesumi_core::Point::new(60.0, 30.0)));
        assert!(!btn.hit_test(rect, kanesumi_core::Point::new(200.0, 30.0)));
    }

    /// P0-1 回归（2026-09-22 溢出审计）：窄按钮 + 长标签时，文本矩形必须落在按钮矩形内，
    /// 且以省略号收束。旧实现把文本矩形宽度设成 `engine.measure(label)` → 文字画到按钮外。
    #[test]
    fn long_label_is_clamped_inside_button() {
        let Some(p) = find_font() else { return };
        let engine = TextEngine::load(p).unwrap();
        let theme = MetroTheme::ether_dark();
        let btn = MetroButton::new("很长很长的按钮文本很长很长的按钮文本");
        let rect = Rect::new(10.0, 20.0, 60.0, 38.0);
        let mut scene = Scene::default();
        btn.render(&theme, &engine, rect, &mut scene);

        let (text_rect, wrap, max_lines, overflow) = scene
            .commands
            .iter()
            .find_map(|c| match c {
                SceneCommand::Text {
                    rect,
                    wrap,
                    max_lines,
                    overflow,
                    ..
                } => Some((*rect, *wrap, *max_lines, *overflow)),
                _ => None,
            })
            .expect("应有标签文本命令");
        assert!(text_rect.origin.x >= rect.origin.x - 0.01, "标签不得越过按钮左缘");
        assert!(text_rect.right() <= rect.right() + 0.01, "标签不得越过按钮右缘");
        assert!(text_rect.origin.y >= rect.origin.y - 0.01);
        assert!(text_rect.bottom() <= rect.bottom() + 0.01);
        assert!(!wrap, "单行标签不换行");
        assert_eq!(max_lines, Some(1));
        assert_eq!(overflow, kanesumi_canvas::TextOverflow::Ellipsis);
    }

    /// tp-g2b：高对比五态取色（正典 §Ⅵ-4 甲族，取值见取证 §3.2 R2/R4/R8）。
    /// Button L2111–2122：静止 ButtonFace/ButtonText/ButtonText；
    /// 悬停、按下底不变、字与边 Highlight；禁用 GrayText。
    /// 按钮没有「选中」态，第五格用 Accent 变体验证「强调色不出现」。
    #[test]
    fn high_contrast_five_states_match_canon() {
        use kanesumi_core::HighContrastPalette;
        let p = HighContrastPalette::HC_BLACK;
        let theme = MetroTheme::high_contrast(p);
        for (state, bg, fg, border) in [
            (ControlState::Normal, p.button_face, p.button_text, p.button_text),
            (ControlState::Hovered, p.button_face, p.highlight, p.highlight),
            (ControlState::Pressed, p.button_face, p.highlight, p.highlight),
            (ControlState::Disabled, p.button_face, p.gray_text, p.gray_text),
        ] {
            let mut btn = MetroButton::new("确定");
            btn.set_state(state);
            assert_eq!(btn.background(&theme), bg, "{state:?} 底");
            assert_eq!(btn.foreground(&theme), fg, "{state:?} 字");
            assert_eq!(btn.high_contrast_border(&theme), Some(border), "{state:?} 边");
        }
        // 「选中 / 强调」位：Accent 按钮在高对比下也取 ButtonFace（强调色不出现）。
        let accent = MetroButton::accent("确定");
        assert_eq!(accent.background(&theme), p.button_face);
        assert_eq!(accent.foreground(&theme), p.button_text);
    }

    /// 默认样式层：`MetroButton` 默认 (Start, Center)（参 DEFAULT_ELEGANCE_PLAN §二）。
    /// 只 `tree.insert`、不传 LayoutProps —— 按钮就应落到自己的默认摆放，不必应用手写
    /// `with_h_align(Align::Start)` / `with_v_align(Align::Center)`。
    #[test]
    fn default_align_keeps_measured_width_and_centers_in_row() {
        use kanesumi_element::LayoutProps;
        use kanesumi_element::testing::TestHarness;
        use kanesumi_element::widgets::Stack;

        let measured = {
            let h = TestHarness::new(400.0, 200.0);
            MetroButton::new("确定").measure(&h.engine, h.tree.theme().typography.body)
        };

        // 400 宽列 Stack：默认 Start，不被拉满。
        let mut h = TestHarness::new(400.0, 200.0);
        let col = h.tree.insert(h.root(), Stack::column());
        let btn = h.tree.insert(col, MetroButton::new("确定"));
        h.frame();
        let r = h.rect(btn);
        assert!(r.size.width < 400.0, "按钮不被拉满 400：{r:?}");
        assert_eq!(r.size.width, measured.width, "宽度 = 量测宽");
        assert_eq!(r.origin.x, 0.0, "默认 Start：贴父内容左缘");

        // 64 高行 Stack：默认 Center，竖向居中（行定高 64，与按钮高度无关）。
        let mut h = TestHarness::new(400.0, 200.0);
        let row = h.tree.insert_with(
            h.root(),
            Stack::row(),
            LayoutProps::default().with_height(Some(64.0)),
        );
        let btn = h.tree.insert(row, MetroButton::new("确定"));
        h.frame();
        let r = h.rect(btn);
        assert_eq!(r.size.height, measured.height, "高度 = 量测高");
        assert!(
            (r.center().y - 32.0).abs() <= 0.5,
            "竖向居中于 64 高行槽：{r:?}"
        );
    }
}
