// MetroSwitch —— Kanesumi 开关。参 CONTROL_SPEC §3（Lumia 950 / UWP ToggleSwitch 复刻）。
//
// 结构：Header（可选，顶部）+ Track（下方）+ State text（Track 右侧）。
// 参 A1 重做与 docs/VISUAL_ISSUES.md V11：原实现 label 居左、Knob 塞满轨道，
// 与 Lumia 观感不符（更像 iOS）。真机截图（wp_ss_20250619_0002）显示：
//   - Knob 明显小于 track（约 70% 高，上下 3-4px 留白）；
//   - ON = 强调色实心无描边；OFF = 透明 + 白色 2px 描边；
//   - Pressed = 中灰实心（accent 被 dim 掉）；
//   - Header 在上、State text（"開啟"/"關閉"）在 Track 右侧。
// 交互：支持点动 + 拖动 slide。3px 阈值区分：
//   - <3px 位移 = 点动 → toggle；
//   - ≥3px 位移 = 拖动 → 按 knob 中心过半判 on/off。

use kanesumi_anim::{EasingMode, MetroAnim, UwpEasing};
use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::{Color, CornerRadius, MetroTheme, Point, Rect};
use kanesumi_element::Align;

use crate::state::ControlState;

/// Switch 形态。Capsule = Lumia/UWP 复刻（本轮重做）；Square = WP7 直角（待完善）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SwitchShape {
    Capsule,
    Square,
}

impl SwitchShape {
    /// 轨道宽/高（逻辑像素）。
    /// 数据源：
    /// - Capsule = `reference/microsoft-ui-xaml/dev/CommonStyles/ToggleSwitch_themeresources_v1.xaml`
    ///   `OuterBorder Width="40" Height="20"`（WinUI 2 v1 = Metro/Lumia 规格）。
    /// - Square = Windows 8 Modern UI ToggleSwitch 真机截图（`11~2.jpg`）——
    ///   同 40×20 底盘，只是 0 圆角 + 瘦长 knob。
    fn track_size(self) -> (f32, f32) {
        match self {
            SwitchShape::Capsule => (40.0, 20.0),
            SwitchShape::Square => (40.0, 20.0),
        }
    }
    /// Knob 宽/高。
    /// - Capsule：10×10 圆（UWP v1 SwitchKnobOn/Off `Width="10" Height="10"`）
    /// - Square：**10×20 瘦长矩形**（Win8 观感 —— knob 与轨道等高、瘦竖块）
    fn knob_size(self) -> (f32, f32) {
        match self {
            SwitchShape::Capsule => (10.0, 10.0),
            SwitchShape::Square => (10.0, 20.0),
        }
    }
    /// Knob 距轨道**左右**边缘的留白（决定行程；垂直方向另有居中计算，与此无关）。
    ///
    /// Capsule = **3** —— 一手源：OS UWP `generic.xaml` 的 ToggleSwitch 模板把 knob 位移写死为
    /// `KnobTranslateTransform To="24"`（L13069-13072），而轨道宽 40、knob 宽 10，
    /// 故左右各留白 (40 − 24 − 10)/2 = **3**，行程 = 40 − 2×3 − 10 = **24**。
    /// 旧值 5（行程 20）源自把「垂直居中的 5px」误当成左右留白，行程因此短了 4px。
    /// Square = 0（贴满宽度，Win8 瘦长 knob 观感）。
    fn knob_margin(self) -> f32 {
        match self {
            SwitchShape::Capsule => 3.0,
            SwitchShape::Square => 0.0,
        }
    }
    fn corner(self) -> CornerRadius {
        match self {
            SwitchShape::Capsule => CornerRadius::Capsule,
            SwitchShape::Square => CornerRadius::Square,
        }
    }
    fn knob_corner(self) -> CornerRadius {
        match self {
            SwitchShape::Capsule => CornerRadius::Capsule,
            SwitchShape::Square => CornerRadius::Square,
        }
    }
}

/// 拖动状态。记录起点位移，用于区分点动/拖动。
#[derive(Debug, Clone, Copy, PartialEq)]
struct DragState {
    start_pointer_x: f32,
    /// 按下瞬间的动画 progress（拖动映射用 —— 可能是动画中途，不能用 0/1）。
    start_progress: f32,
    /// 按下瞬间的**语义**状态（释放决策用 —— 位移要与 0/1 端点比较，而非动画中位）。
    start_checked: bool,
    /// 是否已越过 4px 阈值（正典 §Ⅱ；越过后 knob 跟手）。
    moved: bool,
}

/// **点动意图**上限：释放时若位移（占行程比例）小于此值，按「点动」处理而非就近吸附。
///
/// 来源：sec-a（Android 扇区）`MetroSwitch.kt` L118-125 的两档释放决策，2026-09-22 回流。
/// 它解决两个真实场景：
/// 1. 按下后**微抖并拖回起点**再松手 —— 用户本意是点击。旧实现按「knob 过半」判定，
///    会得到「点了但没翻过去」（原地不动）；现在判定为点动 → 翻转。
/// 2. 与**行程成比例**而不是写死像素 —— 40×20 胶囊（行程 20）、40×20 直角（行程 30）
///    以及将来任何尺寸都得到同一手感，换尺寸不必重调阈值。
///
/// 注意：这与 UWP ToggleSwitch「拖出去再拖回来 = 取消」**不同** —— 本库选择「释放在起点附近
/// 视为点击」，理由是桌面鼠标下「点了没反应」比「多翻了一次」更难受。属有意偏离，
/// 登记于 `docs/CANON_VS_TEMPORARY.md`。
pub const TAP_INTENT_MAX_DISPLACEMENT: f32 = 0.15;

/// MetroSwitch —— 开关。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MetroSwitch {
    pub checked: bool,
    pub state: ControlState,
    pub shape: SwitchShape,
    /// 顶部标题（可选）—— UWP `Header`。
    pub header: String,
    /// ON 状态文本，缺省取文案 `common-on`（随界面语言）。UWP `OnContent`。
    pub on_text: String,
    /// OFF 状态文本，缺省取文案 `common-off`。UWP `OffContent`。
    pub off_text: String,
    /// Knob 滑动进度 [0,1]，由 `update(dt)` 推进 或 拖动时 jump_to。
    knob: MetroAnim,
    /// 拖动状态。`Some` = 指针按住中。
    drag: Option<DragState>,
}

impl Default for MetroSwitch {
    fn default() -> Self {
        Self {
            checked: false,
            state: ControlState::Normal,
            shape: SwitchShape::Capsule,
            header: String::new(),
            // 参 Ether docs/I18N_PLAN.md §Ⅱ-1：控件缺省文案归 common 域。
            on_text: kanesumi_i18n::tr("common-on"),
            off_text: kanesumi_i18n::tr("common-off"),
            knob: MetroAnim::new(0.15, UwpEasing::Cubic, EasingMode::EaseOut),
            drag: None,
        }
    }
}

impl MetroSwitch {
    pub fn new() -> Self {
        Self::default()
    }

    /// 带 Header 构造（UWP `<ToggleSwitch Header="…" />`）。
    pub fn with_header(header: impl Into<String>) -> Self {
        Self {
            header: header.into(),
            ..Self::default()
        }
    }

    /// 兼容旧调用点 —— label 在 Lumia/UWP 里叫 Header 且位于上方（本次重做修正）。
    #[deprecated(note = "改用 with_header —— label 概念已归入 Header（顶部）")]
    pub fn with_label(label: impl Into<String>) -> Self {
        Self::with_header(label)
    }

    /// 设置 On/Off 状态文本（UWP `OnContent` / `OffContent`）。
    pub fn with_state_text(mut self, on: impl Into<String>, off: impl Into<String>) -> Self {
        self.on_text = on.into();
        self.off_text = off.into();
        self
    }

    /// 切换形态（Capsule / Square）。
    pub fn with_shape(mut self, shape: SwitchShape) -> Self {
        self.shape = shape;
        self
    }

    /// 带初值构造 —— knob **直接跳到终点**（`jump_to`，不播动画）。
    /// Win10 设置页载入时开关静止在正确位置（实证 ime3/07：「开」态 knob 却在左端，
    /// 用户反馈「knob 反了」—— 实为插树不登记动画、progress 停在 0）。运行中被外部
    /// 状态改变用 `set_checked`（滑过去）。
    pub fn with_checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self.knob.jump_to(if checked { 1.0 } else { 0.0 });
        self
    }

    /// 编程式设置选中 —— 动画从当前 progress 滑向新目标。
    pub fn set_checked(&mut self, checked: bool) {
        if self.checked == checked {
            return;
        }
        self.checked = checked;
        self.knob.set_target(if checked { 1.0 } else { 0.0 });
    }

    /// 每帧推进 Knob 滑动动画。拖动进行中不推进 —— knob 由指针位置直接决定。
    pub fn update(&mut self, dt: f64) {
        if self.drag.is_none() {
            self.knob.update(dt);
        }
    }

    /// 当前 Knob progress [0,1]。
    pub fn progress(&self) -> f32 {
        self.knob.value() as f32
    }

    pub fn is_animating(&self) -> bool {
        !self.knob.is_steady()
    }

    /// 轨道行程（Knob 可移动像素数）= 轨宽 − 2×留白 − 轮宽。
    fn travel(&self) -> f32 {
        let (tw, _) = self.shape.track_size();
        let (kw, _) = self.shape.knob_size();
        tw - 2.0 * self.shape.knob_margin() - kw
    }

    /// 轨道在宿主 `rect` 内的实际位置（Header 占顶后再垂直居中）。
    pub fn track_rect(&self, rect: Rect, theme: &MetroTheme) -> Rect {
        let (tw, th) = self.shape.track_size();
        let body = theme.typography.body;
        let header_h = if self.header.is_empty() {
            0.0
        } else {
            body.line_height + 8.0
        };
        // Track 行高 = max(track, body.line_height) —— 让 state text 与 track 同基线居中
        let track_row_h = th.max(body.line_height);
        let track_y = rect.origin.y + header_h + (track_row_h - th) / 2.0;
        Rect::new(rect.origin.x, track_y, tw, th)
    }

    /// Knob 矩形（含当前 progress 位移）。
    pub fn knob_rect(&self, rect: Rect, theme: &MetroTheme) -> Rect {
        let track = self.track_rect(rect, theme);
        let (kw, kh) = self.shape.knob_size();
        let margin = self.shape.knob_margin();
        let knob_x = track.origin.x + margin + self.travel() * self.progress();
        let knob_y = track.origin.y + (track.size.height - kh) / 2.0;
        Rect::new(knob_x, knob_y, kw, kh)
    }

    /// 命中：整个控件矩形（UWP `ToggleSwitch` 语义 —— 点轨道、点状态文本都切换）。
    ///
    /// 只认轨道会让「点在旁边那行状态字上」变成无效点击，元素树里尤其明显：控件固有宽
    /// 154，轨道只占左端 40，点击控件中心必然落空。参 `CONTROL_SPEC.md` §3。
    pub fn hit_test(&self, rect: Rect, _theme: &MetroTheme, pos: Point) -> bool {
        rect.contains(pos)
    }

    /// 指针按下 —— 命中轨道则记录起点，进入 Pressed 态。
    pub fn press(&mut self, rect: Rect, theme: &MetroTheme, pos: Point) {
        if !self.hit_test(rect, theme, pos) {
            return;
        }
        self.state = ControlState::Pressed;
        self.drag = Some(DragState {
            start_pointer_x: pos.x,
            start_progress: self.progress(),
            start_checked: self.checked,
            moved: false,
        });
    }

    /// 指针移动 —— 若正在拖动，实时更新 knob progress。
    pub fn drag_to(&mut self, pos: Point) {
        let travel = self.travel();
        let Some(drag) = self.drag.as_mut() else {
            return;
        };
        let dx = pos.x - drag.start_pointer_x;
        if dx.abs() > kanesumi_core::interaction::DRAG_THRESHOLD_PX {
            drag.moved = true;
        }
        if drag.moved && travel > 0.0 {
            let new_progress = (drag.start_progress + dx / travel).clamp(0.0, 1.0);
            self.knob.jump_to(new_progress as f64);
        }
    }

    /// 指针释放 —— 两档决策（参 [`TAP_INTENT_MAX_DISPLACEMENT`]）：
    /// - 位移小于 15% 行程（含未越过 4px 阈值、以及拖出去又拖回起点）→ 当**点动**，翻转状态；
    /// - 否则按 knob 当前位置**就近吸附**（≥ 0.5 = on）。
    ///
    /// 返回 true 表示 `checked` 变化。
    pub fn release(&mut self) -> bool {
        let Some(drag) = self.drag.take() else {
            return false;
        };
        self.state = ControlState::Normal;
        let old = self.checked;
        // 位移以**语义端点**为基准（0/1），不以动画中位为基准 —— 否则「动画未走完时按下」
        // 会把位移算小、误判成点动。
        let semantic_start = if drag.start_checked { 1.0 } else { 0.0 };
        let displacement = (self.progress() - semantic_start).abs();
        self.checked = if !drag.moved || displacement < TAP_INTENT_MAX_DISPLACEMENT {
            !self.checked
        } else {
            self.progress() >= 0.5
        };
        self.knob.set_target(if self.checked { 1.0 } else { 0.0 });
        self.checked != old
    }

    /// 取消拖动 —— 不 commit，knob 回到当前 checked 对应位置。
    /// 用于「按下后指针移出轨道再释放」的取消语义（对齐 UWP 拖出取消行为）。
    pub fn cancel(&mut self) {
        self.drag = None;
        self.state = ControlState::Normal;
        self.knob.set_target(if self.checked { 1.0 } else { 0.0 });
    }

    /// 渲染到宿主 `rect`。
    /// 布局：Header（可选，顶部一行）→ Track（左）+ State text（右）。
    pub fn render(&self, theme: &MetroTheme, engine: &TextEngine, rect: Rect, scene: &mut Scene) {
        let colors = &theme.colors;
        let body = theme.typography.body;
        let disabled = self.state == ControlState::Disabled;
        let a = if disabled {
            theme.indication.disabled_opacity
        } else {
            1.0
        };
        let hc_text = theme
            .high_contrast_palette()
            .map_or(colors.on_surface, |p| if disabled { p.gray_text } else { p.button_text });
        let _ = engine; // 现阶段不需要度量文本（rect 由外层给定）

        // Header（顶部一行）
        if !self.header.is_empty() {
            let fg = hc_text.with_alpha(colors.on_surface.a * a);
            let header_rect = Rect::new(
                rect.origin.x,
                rect.origin.y,
                rect.size.width,
                body.line_height,
            );
            scene.text(
                self.header.clone(),
                header_rect,
                fg,
                body,
                TextAlign::Left,
            );
        }

        // Track（底 / 描边）
        let track_rect = self.track_rect(rect, theme);
        let (track_fill, track_stroke, knob_color) = self.compute_colors(theme, a);
        if track_fill.a > 0.0 {
            scene.fill_rounded_rect(track_fill, track_rect, self.shape.corner());
        }
        if track_stroke.a > 0.0 {
            scene.stroke_rounded_rect(track_stroke, track_rect, 2.0, self.shape.corner());
        }

        // Knob
        let knob_rect = self.knob_rect(rect, theme);
        scene.fill_rounded_rect(knob_color, knob_rect, self.shape.knob_corner());

        // State text（Track 右侧）
        let state_text = if self.checked {
            &self.on_text
        } else {
            &self.off_text
        };
        if !state_text.is_empty() {
            let fg = hc_text.with_alpha(colors.on_surface.a * a);
            let text_x = track_rect.right() + 12.0;
            let right_avail = (rect.right() - text_x).max(0.0);
            let text_rect = Rect::new(
                text_x,
                track_rect.origin.y,
                right_avail,
                track_rect.size.height,
            );
            scene.label(
                state_text.clone(),
                text_rect,
                fg,
                body.with_v_align(kanesumi_core::TextVAlign::Center),
                TextAlign::Left,
            );
        }
    }

    /// 计算三色 —— (track_fill, track_stroke, knob_color)。
    /// 参 Lumia 950：ON=accent 实心；OFF=透明+白描边；Pressed=中灰实心。
    fn compute_colors(&self, theme: &MetroTheme, alpha: f32) -> (Color, Color, Color) {
        // 高对比（ToggleSwitch L2263–2286；正典 §Ⅵ-4）：开态轨道 Highlight + 钮
        // HighlightText；开态悬停反相（轨道 HighlightText + 钮 Highlight）；
        // 关态透明轨道 + ButtonText 描边，悬停边与钮 Highlight，按下轨道 Highlight。
        if let Some(p) = theme.high_contrast_palette() {
            let disabled = self.state == ControlState::Disabled;
            let hovered = self.state == ControlState::Hovered;
            let pressed = self.state == ControlState::Pressed;
            let (fill, stroke, knob) = if disabled {
                if self.checked {
                    // 开态禁用：整体 GrayText，钮取 Window（L2274/L2286）。
                    (p.gray_text, p.gray_text, p.window)
                } else {
                    (Color::TRANSPARENT, p.gray_text, p.gray_text)
                }
            } else if self.checked {
                if hovered {
                    // R7 反相：轨道 HighlightText、钮 Highlight。
                    (p.highlight_text, p.highlight, p.highlight)
                } else {
                    (p.highlight, p.highlight, p.highlight_text)
                }
            } else if pressed {
                // 关态按下：轨道 Highlight、描边 ButtonText、钮 HighlightText。
                (p.highlight, p.button_text, p.highlight_text)
            } else if hovered {
                (Color::TRANSPARENT, p.highlight, p.highlight)
            } else {
                (Color::TRANSPARENT, p.button_text, p.button_text)
            };
            return (fill, stroke, knob.with_alpha(alpha));
        }

        let colors = &theme.colors;
        // 只有真实"按下 + 拖动"（moved=true）视觉才走 pressed 灰调；
        // 仅按住未拖动时保持原色（避免点动闪灰）。
        let is_pressed = matches!(self.state, ControlState::Pressed)
            && self.drag.map(|d| d.moved).unwrap_or(false);
        let is_hovered = matches!(self.state, ControlState::Hovered);

        // 滑块色按 UWP `ToggleSwitchKnobFill*`：关态常态取 BaseMediumHigh（与关态描边同色，
        // 参 themeresources.xaml L521），关态悬停取 BaseHigh（L522，本库取 `on_surface`），
        // 关态按下与开态取 ChromeWhite（L523 / L525–527）。
        // 旧实现四态恒白，亮色下白点落在近白页底上直接看不见（GALLERY_GAP V1）。
        let knob_base = match (self.checked, is_pressed, is_hovered) {
            (true, _, _) => Color::WHITE,
            (false, true, _) => Color::WHITE,
            (false, false, true) => colors.on_surface,
            (false, false, false) => colors.control_stroke_strong,
        };
        let knob = knob_base.with_alpha(knob_base.a * alpha);

        let (fill, stroke) = match (self.checked, is_pressed) {
            (true, false) => {
                // ON：accent 实心；悬停取**强调色派生档**而不是就地手算 lerp ——
                // `primary_hover` 是 `Accent::hover_for(scheme)` 的派生结果（单一真源）。
                // ⚠ `CONTROL_SPEC` §3 写「On Hovered = 强调色 lerp 白 15%」，
                // 本库派生档是 25%（`Accent::LIGHT_MIX[0]`）—— 取派生档，
                // 免得每换一次 accent 都要重算一遍手写比例。
                let base = if is_hovered {
                    colors.primary_hover
                } else {
                    colors.primary
                };
                (base.with_alpha(base.a * alpha), Color::TRANSPARENT)
            }
            (true, true) => {
                // ON 按下：dim（accent → 中灰调，Lumia 观感）
                let base = colors.primary.lerp(colors.on_surface_variant, 0.55);
                (base.with_alpha(base.a * alpha), Color::TRANSPARENT)
            }
            (false, false) => {
                // OFF：透明 + 描边（悬停加深）。UWP `ToggleSwitchStrokeOff` = BaseMediumHigh 80%。
                let s = if is_hovered {
                    colors.on_surface
                } else {
                    colors.control_stroke_strong
                };
                (Color::TRANSPARENT, s.with_alpha(s.a * alpha))
            }
            (false, true) => {
                // OFF 按下：中灰实心（Lumia 观感）
                let base = colors.on_surface_variant;
                (base.with_alpha(base.a * alpha), Color::TRANSPARENT)
            }
        };
        (fill, stroke, knob)
    }
}

// ── 元素树接入（参 docs/ELEMENT_TREE.md §Ⅹ E3；模板同 button.rs）──────────────────
//
// 旧 API（`press` / `drag_to` / `release` / `update` / `render`）原样保留给未迁移的
// App；`Widget` 实现把指针按下 / 移动 / 释放与 Space 键翻译成拖动或点动，命中与
// 焦点交给框架。注意：旧 `hit_test` 需要 `theme` 而 `Widget::hit_test` 拿不到，故
// 保留默认整矩形命中；`press` 内部仍会用旧 `hit_test` 复核轨道，落在 Header / 状态
// 文本上不会误切换（详见本批报告）。

/// 元素树动作：开关被用户切换（点击 / 拖动 / Space）。携带切换后的新状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwitchToggled(pub bool);

impl kanesumi_element::Widget for MetroSwitch {
    /// 默认摆放按 WinUI 2 默认样式：Left / Center（参 DEFAULT_ELEGANCE_PLAN §二）。
    fn default_align(&self) -> (Align, Align) {
        (Align::Start, Align::Center)
    }

    /// 固有尺寸（CONTROL_SPEC §3）：宽 = max(MinWidth 154, 轨道 40 + 12 gap + 状态文本宽)；
    /// 高 = Header 行（可选）+ max(轨道 20, 行高)。状态文本取 On/Off 较宽者，避免切换跳动。
    fn measure(
        &mut self,
        ctx: &mut kanesumi_element::MeasureCtx,
        _available: kanesumi_core::Size,
    ) -> kanesumi_core::Size {
        let style = ctx.theme().typography.body;
        let (tw, th) = self.shape.track_size();
        let state_w = ctx
            .engine()
            .measure(&self.on_text, style.size)
            .max(ctx.engine().measure(&self.off_text, style.size));
        let header_h = if self.header.is_empty() {
            0.0
        } else {
            style.line_height + 8.0
        };
        kanesumi_core::Size::new(
            (tw + 12.0 + state_w).max(154.0),
            header_h + th.max(style.line_height),
        )
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        let saved = self.state;
        self.state = crate::state::control_state(ctx.state());
        self.render(ctx.theme(), ctx.engine(), ctx.rect(), scene);
        self.state = saved;
    }

    fn update(&mut self, ctx: &mut kanesumi_element::UpdateCtx, _dt: f64) {
        // 拖动进行中 knob 由指针直接决定，不推进（同 `MetroSwitch::update`）。
        if self.drag.is_none() && !self.knob.is_steady() {
            // 统一动画入口：真实时钟推进 + 未稳态自动续帧（参 ELEMENT_TREE §帧调度）。
            ctx.animate(&mut self.knob);
            ctx.invalidate_paint();
        }
    }

    /// knob 未稳态（插树前 `set_checked` / `edit` 改目标）→ 请框架登记续帧。
    fn wants_anim(&self) -> bool {
        self.is_animating()
    }

    fn event(&mut self, ctx: &mut kanesumi_element::EventCtx, event: &kanesumi_element::Event) {
        use kanesumi_element::{Event, Key, PointerButton};
        match event {
            Event::PointerDown {
                pos,
                button: PointerButton::Left,
                ..
            } => {
                let rect = ctx.rect();
                let theme = *ctx.theme();
                self.press(rect, &theme, *pos);
                ctx.set_handled();
            }
            // 框架在按下后自动捕获指针，移出控件也会收到 Move。
            Event::PointerMove { pos } if self.drag.is_some() => {
                self.drag_to(*pos);
                ctx.invalidate_paint();
            }
            Event::PointerUp {
                button: PointerButton::Left,
                ..
            } => {
                if self.release() {
                    ctx.emit(SwitchToggled(self.checked));
                }
                ctx.invalidate_paint();
                if self.is_animating() {
                    ctx.request_anim_frame();
                }
                ctx.set_handled();
            }
            Event::KeyDown {
                key: Key::Char(' '),
                ..
            } => {
                self.set_checked(!self.checked);
                ctx.emit(SwitchToggled(self.checked));
                ctx.invalidate_paint();
                ctx.request_anim_frame();
                ctx.set_handled();
            }
            // Tab / Escape 留给框架（焦点遍历 / 弹层关闭）。
            _ => {}
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        Some(kanesumi_element::AccessInfo::new(kanesumi_element::AccessRole::Switch, self.header.clone(), Some(if self.checked {
                self.on_text.clone()
            } else {
                self.off_text.clone()
            }), Some(self.checked)))
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Align, Insets, Key, LayoutProps, PointerButton, WidgetId};

    fn harness() -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(320.0, 200.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroSwitch::with_header("Wi-Fi"),
            LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start),
        );
        h.frame();
        (h, id)
    }

    fn track_center(h: &TestHarness, id: WidgetId) -> Point {
        let theme = MetroTheme::ether_dark();
        let sw = h.tree.get::<MetroSwitch>(id).unwrap();
        sw.track_rect(h.rect(id), &theme).center()
    }

    #[test]
    fn click_toggles_and_reports_new_state() {
        let (mut h, id) = harness();
        let c = track_center(&h, id);
        h.press_at(c, PointerButton::Left);
        h.release_at(c, PointerButton::Left);
        h.frame();
        assert_eq!(h.take::<SwitchToggled>(), vec![(id, SwitchToggled(true))]);
        assert!(h.tree.get::<MetroSwitch>(id).unwrap().checked);
        h.settle();
    }

    #[test]
    fn drag_past_midpoint_snaps_on() {
        let (mut h, id) = harness();
        let theme = MetroTheme::ether_dark();
        let track = h
            .tree
            .get::<MetroSwitch>(id)
            .unwrap()
            .track_rect(h.rect(id), &theme);
        let start = Point::new(track.origin.x + 3.0, track.center().y);
        let end = Point::new(track.right() - 3.0, track.center().y);
        h.press_at(start, PointerButton::Left);
        h.move_to(end);
        h.release_at(end, PointerButton::Left);
        h.frame();
        assert_eq!(
            h.take::<SwitchToggled>(),
            vec![(id, SwitchToggled(true))],
            "拖到右侧过半 → on"
        );
        h.settle();
    }

    #[test]
    fn space_toggles_and_tab_focuses() {
        let (mut h, id) = harness();
        h.tab();
        assert_eq!(h.tree.focused(), Some(id));
        h.key(Key::Char(' '));
        assert_eq!(h.take::<SwitchToggled>(), vec![(id, SwitchToggled(true))]);
        h.settle();
    }

    #[test]
    fn sizes_and_passes_insurance_checks() {
        let (h, id) = harness();
        assert!(h.rect(id).size.width >= 154.0);
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, Insets::ZERO);
    }

    #[test]
    fn disabled_ignores_input() {
        let (mut h, id) = harness();
        h.tree.set_enabled(id, false);
        h.frame();
        let c = track_center(&h, id);
        h.press_at(c, PointerButton::Left);
        h.release_at(c, PointerButton::Left);
        h.frame();
        assert!(h.take::<SwitchToggled>().is_empty());
        assert!(!h.tree.get::<MetroSwitch>(id).unwrap().checked);
    }

    /// ① `with_checked(true)` 插树后**首帧** knob 就在右端（jump_to 终点，不播动画）。
    #[test]
    fn with_checked_true_paints_knob_at_right_on_first_frame() {
        let mut h = TestHarness::new(320.0, 200.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroSwitch::with_header("Wi-Fi").with_checked(true),
            LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start),
        );
        h.frame();
        let theme = MetroTheme::ether_dark();
        let sw = h.tree.get::<MetroSwitch>(id).unwrap();
        assert!((sw.progress() - 1.0).abs() < 0.001, "初值即稳态终点");
        let rect = h.rect(id);
        let track = sw.track_rect(rect, &theme);
        let knob = sw.knob_rect(rect, &theme);
        assert!(
            (knob.origin.x - (track.right() - knob.size.width - 3.0)).abs() < 0.5,
            "首帧 knob 在轨道右端（右留白 3），实际 x={}",
            knob.origin.x
        );
        // 下一帧仍稳态：动画不应空转续帧。
        assert!(!sw.is_animating());
    }

    /// ② 插树前 `set_checked(true)`（未稳态）→ 框架插树登记动画，若干帧内 knob 到右端。
    #[test]
    fn set_checked_before_insert_still_reaches_target() {
        let mut h = TestHarness::new(320.0, 200.0);
        let mut sw = MetroSwitch::with_header("Wi-Fi");
        sw.set_checked(true);
        assert!(sw.is_animating(), "set_checked 后未稳态");
        let id = h.tree.insert_with(
            h.root(),
            sw,
            LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start),
        );
        // 不手动 settle：给最多 30 帧让它自己滑过去（框架若不登记,永远到不了）。
        let mut reached = false;
        for _ in 0..30 {
            h.frame();
            if (h.tree.get::<MetroSwitch>(id).unwrap().progress() - 1.0).abs() < 0.001 {
                reached = true;
                break;
            }
        }
        assert!(reached, "插树后动画应被框架登记并推进到 1.0");
    }

    /// ③ 运行中 `tree.edit` 改 `set_checked(false)` → edit 自查 wants_anim 登记，
    /// knob 滑回左端（edit 路径与插树同因，k-switch-init）。
    #[test]
    fn edit_set_checked_animates_after_edit() {
        let (mut h, id) = harness();
        h.tree
            .edit::<MetroSwitch, _>(id, |c, _| c.set_checked(true));
        h.settle();
        assert!((h.tree.get::<MetroSwitch>(id).unwrap().progress() - 1.0).abs() < 0.001);
        h.tree
            .edit::<MetroSwitch, _>(id, |c, _| c.set_checked(false));
        h.settle();
        let p = h.tree.get::<MetroSwitch>(id).unwrap().progress();
        assert!((p - 0.0).abs() < 0.001, "edit 后动画应推进回 0，实际 {p}");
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
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "C:/Windows/Fonts/segoeui.ttf",
        ] {
            let p = std::path::PathBuf::from(p);
            if p.exists() {
                return Some(p);
            }
        }
        None
    }

    #[test]
    fn capsule_dimensions_match_uwp_v1_spec() {
        // 数据源：microsoft-ui-xaml winui2/main ToggleSwitch_themeresources_v1.xaml
        // Track 40×20；Knob 10×10；
        // 左右留白由 OS 模板写死的行程反推：`KnobTranslateTransform To="24"`
        // （SDK 26100 `generic.xaml` L13069-13072）→ margin=(40−24−10)/2=3、travel=24。
        let s = MetroSwitch::new();
        assert_eq!(s.shape, SwitchShape::Capsule);
        assert_eq!(s.shape.track_size(), (40.0, 20.0));
        assert_eq!(s.shape.knob_size(), (10.0, 10.0));
        assert_eq!(s.shape.knob_margin(), 3.0);
        assert!((s.travel() - 24.0).abs() < 0.001, "行程 = UWP 写死的 24");
    }

    #[test]
    fn square_dimensions_match_win8_style() {
        // 数据源：Windows 8 Modern UI ToggleSwitch 真机截图（11~2.jpg）
        // 同 40×20 底盘；knob = 10×20 瘦长矩形；margin=0；travel=30
        let s = MetroSwitch::new().with_shape(SwitchShape::Square);
        assert_eq!(s.shape.track_size(), (40.0, 20.0));
        assert_eq!(s.shape.knob_size(), (10.0, 20.0));
        assert_eq!(s.shape.knob_margin(), 0.0);
        assert!((s.travel() - 30.0).abs() < 0.001);
    }

    #[test]
    fn square_renders_with_zero_radius() {
        let Some(p) = find_font() else { return };
        let engine = TextEngine::load(p).unwrap();
        let theme = MetroTheme::ether_dark();
        let mut s = MetroSwitch::new().with_shape(SwitchShape::Square);
        s.set_checked(true);
        s.update(1.0);
        let mut scene = Scene::default();
        s.render(&theme, &engine, Rect::new(0.0, 0.0, 100.0, 40.0), &mut scene);
        // Square: 所有 FillRect 的 corner_radius = 0（track + knob）
        for c in &scene.commands {
            if let SceneCommand::FillRect { corner_radius, .. } = c {
                assert_eq!(*corner_radius, 0.0, "Square 变体所有 fill 应为 0 圆角");
            }
        }
    }

    #[test]
    fn toggle_animates_to_target() {
        let mut s = MetroSwitch::new();
        s.set_checked(true);
        assert!(s.is_animating());
        for _ in 0..120 {
            s.update(1.0 / 60.0);
        }
        assert!(!s.is_animating());
        assert!((s.progress() - 1.0).abs() < 0.001);
    }

    /// `with_checked` = jump_to 终点：初值即稳态，不播动画（k-switch-init）。
    #[test]
    fn with_checked_jumps_without_animation() {
        let on = MetroSwitch::new().with_checked(true);
        assert!(on.checked);
        assert!((on.progress() - 1.0).abs() < 0.001);
        assert!(!on.is_animating(), "载入不播动画");
        let off = MetroSwitch::new().with_checked(false);
        assert!(!off.checked);
        assert!((off.progress() - 0.0).abs() < 0.001);
        assert!(!off.is_animating());
    }

    #[test]
    fn toggle_is_interruptible() {
        let mut s = MetroSwitch::new();
        s.set_checked(true);
        s.update(0.05);
        let mid = s.progress();
        assert!(mid > 0.0 && mid < 1.0);
        s.set_checked(false);
        for _ in 0..120 {
            s.update(1.0 / 60.0);
        }
        assert!((s.progress() - 0.0).abs() < 0.001);
    }

    #[test]
    fn tap_toggles_via_press_release() {
        let mut s = MetroSwitch::new();
        let theme = MetroTheme::ether_dark();
        let rect = Rect::new(0.0, 0.0, 200.0, 60.0);
        let track = s.track_rect(rect, &theme);
        s.press(
            rect,
            &theme,
            Point::new(track.origin.x + 5.0, track.origin.y + 10.0),
        );
        assert!(s.drag.is_some());
        assert_eq!(s.state, ControlState::Pressed);
        let changed = s.release();
        assert!(changed);
        assert!(s.checked);
        assert!(s.drag.is_none());
        assert_eq!(s.state, ControlState::Normal);
    }

    #[test]
    fn drag_beyond_threshold_snaps_to_end() {
        let mut s = MetroSwitch::new(); // off
        let theme = MetroTheme::ether_dark();
        let rect = Rect::new(0.0, 0.0, 200.0, 60.0);
        let track = s.track_rect(rect, &theme);
        s.press(
            rect,
            &theme,
            Point::new(track.origin.x + 5.0, track.origin.y + 10.0),
        );
        // 拖到轨道 60% —— 应最终吸到 on（≥50%）
        s.drag_to(Point::new(
            track.origin.x + track.size.width * 0.6,
            track.origin.y + 10.0,
        ));
        let changed = s.release();
        assert!(changed);
        assert!(s.checked, "拖到过半应吸到 on");
    }

    #[test]
    fn drag_below_threshold_is_treated_as_tap() {
        let mut s = MetroSwitch::new(); // off
        let theme = MetroTheme::ether_dark();
        let rect = Rect::new(0.0, 0.0, 200.0, 60.0);
        let track = s.track_rect(rect, &theme);
        s.press(
            rect,
            &theme,
            Point::new(track.origin.x + 5.0, track.origin.y + 10.0),
        );
        // 1.5px 位移 < 4px 阈值 → 视为点动
        s.drag_to(Point::new(
            track.origin.x + 6.5,
            track.origin.y + 10.0,
        ));
        let changed = s.release();
        assert!(changed);
        assert!(s.checked, "微小位移视为点动，翻转");
    }

    /// 正典 §Ⅱ 拖拽阈值边界：位移恰 4px 不算拖动（判据 `>`），4.1px 进入拖动。
    #[test]
    fn drag_threshold_boundary_at_4px() {
        for (dx, expect_moved) in [(4.0_f32, false), (4.1_f32, true)] {
            let mut s = MetroSwitch::new();
            let theme = MetroTheme::ether_dark();
            let rect = Rect::new(0.0, 0.0, 200.0, 60.0);
            let track = s.track_rect(rect, &theme);
            let x0 = track.origin.x + 5.0;
            s.press(rect, &theme, Point::new(x0, track.origin.y + 10.0));
            s.drag_to(Point::new(x0 + dx, track.origin.y + 10.0));
            assert_eq!(s.drag.unwrap().moved, expect_moved, "dx={dx}");
        }
    }

    /// **回流自 sec-a 的两档释放决策**（`MetroSwitch.kt` L118-125，2026-09-22）：
    /// 越过拖动阈值后又拖回起点附近再松手 —— 用户本意是点击，必须翻转。
    /// 旧实现按「knob 过半」判定 → 原地不动，表现为「点了没反应」。
    #[test]
    fn drag_away_and_back_counts_as_tap() {
        let mut s = MetroSwitch::new(); // off
        let theme = MetroTheme::ether_dark();
        let rect = Rect::new(0.0, 0.0, 200.0, 60.0);
        let track = s.track_rect(rect, &theme);
        let x0 = track.origin.x + 5.0;
        s.press(rect, &theme, Point::new(x0, track.origin.y + 10.0));
        // 先拖出 8px（越阈值 → moved=true，knob 跟手到 ~0.4）
        s.drag_to(Point::new(x0 + 8.0, track.origin.y + 10.0));
        assert!(s.drag.unwrap().moved, "越 4px 后应进入跟手");
        assert!(s.progress() > 0.0, "拖动期间 knob 跟手");
        // 再拖回起点（位移≈0 < 15% 行程）
        s.drag_to(Point::new(x0, track.origin.y + 10.0));
        let changed = s.release();
        assert!(changed, "拖出去又拖回 = 点动意图，应翻转");
        assert!(s.checked, "点动 → on");
    }

    /// 反向：真拖动（位移 ≥ 15% 行程）仍按就近吸附 —— 门槛不能宽到把拖拽吃掉。
    #[test]
    fn real_drag_still_snaps_by_position() {
        let mut s = MetroSwitch::new(); // off
        let theme = MetroTheme::ether_dark();
        let rect = Rect::new(0.0, 0.0, 200.0, 60.0);
        let track = s.track_rect(rect, &theme);
        let x0 = track.origin.x + 5.0;
        // 拖到 30% 行程就松手：位移够大（> 15%）但未过半 → 吸附回 off，不翻转
        s.press(rect, &theme, Point::new(x0, track.origin.y + 10.0));
        s.drag_to(Point::new(x0 + 6.0, track.origin.y + 10.0));
        assert!(
            s.progress() >= TAP_INTENT_MAX_DISPLACEMENT,
            "本例位移应超过点动上限，实际 {}",
            s.progress()
        );
        let changed = s.release();
        assert!(!changed, "未过半的真拖动应吸回原位");
        assert!(!s.checked);
    }

    /// 点动上限与行程成比例：直角形态行程 30 > 胶囊 20，同一比例的位移结论必须一致。
    #[test]
    fn tap_intent_tier_scales_with_travel() {
        let capsule = MetroSwitch::new();
        let square = MetroSwitch::new().with_shape(SwitchShape::Square);
        assert!(square.travel() > capsule.travel(), "直角行程更长（knob 更窄）");
        assert_eq!(TAP_INTENT_MAX_DISPLACEMENT, 0.15);
        // 同一比例下的绝对位移不同 → 阈值必须按行程换算，不能写死像素
        assert!((capsule.travel() * TAP_INTENT_MAX_DISPLACEMENT - 3.6).abs() < 0.01);
        assert!((square.travel() * TAP_INTENT_MAX_DISPLACEMENT - 4.5).abs() < 0.01);
    }

    #[test]
    fn press_outside_track_ignored() {
        let mut s = MetroSwitch::new();
        let theme = MetroTheme::ether_dark();
        let rect = Rect::new(0.0, 0.0, 200.0, 60.0);
        s.press(rect, &theme, Point::new(1000.0, 1000.0));
        assert!(s.drag.is_none());
    }

    #[test]
    fn cancel_reverts_knob_and_clears_drag() {
        let mut s = MetroSwitch::new(); // off
        let theme = MetroTheme::ether_dark();
        let rect = Rect::new(0.0, 0.0, 200.0, 60.0);
        let track = s.track_rect(rect, &theme);
        s.press(
            rect,
            &theme,
            Point::new(track.origin.x + 5.0, track.origin.y + 10.0),
        );
        s.drag_to(Point::new(
            track.origin.x + track.size.width * 0.7,
            track.origin.y + 10.0,
        ));
        s.cancel();
        assert!(s.drag.is_none());
        assert!(!s.checked, "取消后状态不变");
        // 动画目标应回到 0（off）
        for _ in 0..120 {
            s.update(1.0 / 60.0);
        }
        assert!((s.progress() - 0.0).abs() < 0.001);
    }

    #[test]
    fn renders_header_track_knob_state_text() {
        let Some(p) = find_font() else { return };
        let engine = TextEngine::load(p).unwrap();
        let theme = MetroTheme::ether_dark();
        let mut s = MetroSwitch::with_header("Wi-Fi");
        s.set_checked(true);
        s.update(1.0);
        let mut scene = Scene::default();
        s.render(
            &theme,
            &engine,
            Rect::new(0.0, 0.0, 200.0, 60.0),
            &mut scene,
        );
        // header + state text = 2 texts；track fill + knob = 2 fills（ON 无描边）
        let texts = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::Text { .. }))
            .count();
        assert_eq!(texts, 2, "header + state text");
        let fills = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::FillRect { .. }))
            .count();
        assert_eq!(fills, 2, "ON = track fill + knob");
        assert!(
            scene
                .commands
                .iter()
                .all(|c| !matches!(c, SceneCommand::StrokeRect { .. })),
            "ON 无描边"
        );
    }

    #[test]
    fn off_state_renders_stroke_not_fill() {
        let Some(p) = find_font() else { return };
        let engine = TextEngine::load(p).unwrap();
        let theme = MetroTheme::ether_dark();
        let s = MetroSwitch::new(); // off
        let mut scene = Scene::default();
        s.render(
            &theme,
            &engine,
            Rect::new(0.0, 0.0, 100.0, 40.0),
            &mut scene,
        );
        assert!(
            scene
                .commands
                .iter()
                .any(|c| matches!(c, SceneCommand::StrokeRect { .. })),
            "OFF 应有 track 描边"
        );
        // 仅 knob 是 fill（1 个），track 无 fill
        let fills = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::FillRect { .. }))
            .count();
        assert_eq!(fills, 1, "OFF 只有 knob 是 fill");
    }

    #[test]
    fn disabled_lowers_alpha() {
        let Some(p) = find_font() else { return };
        let engine = TextEngine::load(p).unwrap();
        let theme = MetroTheme::ether_dark();
        let mut s = MetroSwitch::new();
        s.state = ControlState::Disabled;
        s.set_checked(true);
        s.update(1.0);
        let mut scene = Scene::default();
        s.render(
            &theme,
            &engine,
            Rect::new(0.0, 0.0, 100.0, 40.0),
            &mut scene,
        );
        let Some(SceneCommand::FillRect { color, .. }) = scene.commands.first() else {
            panic!("首命令应为轨道填充");
        };
        assert!(color.a < 1.0, "禁用降 alpha，实际 a={}", color.a);
    }

    /// tp-g2b：高对比五态取色（ToggleSwitch L2263–2286；正典 §Ⅵ-4 + R7 反相）。
    #[test]
    fn high_contrast_five_states_match_canon() {
        use kanesumi_core::HighContrastPalette;
        let p = HighContrastPalette::HC_BLACK;
        let theme = MetroTheme::high_contrast(p);
        let mut sw = MetroSwitch::with_header("飞行模式");

        let mut case = |checked: bool, state: ControlState| {
            sw.checked = checked;
            sw.state = state;
            sw.compute_colors(&theme, 1.0)
        };

        let (fill, stroke, knob) = case(false, ControlState::Normal);
        assert_eq!((fill, stroke, knob), (Color::TRANSPARENT, p.button_text, p.button_text), "关静止");

        let (_, stroke, knob) = case(false, ControlState::Hovered);
        assert_eq!((stroke, knob), (p.highlight, p.highlight), "关悬停：边与钮 Highlight");

        let (fill, stroke, knob) = case(false, ControlState::Pressed);
        assert_eq!((fill, stroke, knob), (p.highlight, p.button_text, p.highlight_text), "关按下");

        let (fill, stroke, knob) = case(true, ControlState::Normal);
        assert_eq!((fill, stroke, knob), (p.highlight, p.highlight, p.highlight_text), "开：轨道 Highlight、钮 HighlightText");

        let (fill, stroke, knob) = case(true, ControlState::Hovered);
        assert_eq!((fill, stroke, knob), (p.highlight_text, p.highlight, p.highlight), "开悬停反相（R7）");

        let (fill, stroke, knob) = case(true, ControlState::Disabled);
        assert_eq!((fill, stroke, knob), (p.gray_text, p.gray_text, p.window), "禁用：GrayText，开态钮 Window");
    }

    /// dc-1：关态常态滑块取 BaseMediumHigh（参 themeresources.xaml L521）。
    /// 旧实现四态恒白，亮色下白点落在白底上不可见（GALLERY_GAP V1）。
    #[test]
    fn knob_off_uses_base_medium_high() {
        for theme in [MetroTheme::ether_light(), MetroTheme::ether_dark()] {
            let sw = MetroSwitch::new();
            let (_, _, knob) = sw.compute_colors(&theme, 1.0);
            assert_eq!(knob, theme.colors.control_stroke_strong);
        }
    }

    /// dc-1：开态常态与悬停的滑块恒为 ChromeWhite（参 themeresources.xaml L525–527）。
    #[test]
    fn knob_on_is_white() {
        for state in [ControlState::Normal, ControlState::Hovered] {
            let mut sw = MetroSwitch::new();
            sw.checked = true;
            sw.state = state;
            let (_, _, knob) = sw.compute_colors(&MetroTheme::ether_light(), 1.0);
            assert_eq!(knob, Color::WHITE);
        }
    }

    /// dc-1：亮色页底上关态滑块必须可辨 —— 与 `surface` 的相对亮度差 ≥ 0.4。
    #[test]
    fn knob_off_visible_on_light_surface() {
        let theme = MetroTheme::ether_light();
        let (_, _, knob) = MetroSwitch::new().compute_colors(&theme, 1.0);
        let diff =
            (knob.relative_luminance() - theme.colors.surface.relative_luminance()).abs();
        assert!(diff >= 0.4, "关态滑块与页面底亮度差 {diff} < 0.4");
    }
}
