// MetroTextBox —— 单行文本输入框。参 CONTROL_SPEC §34（TextBox 参考，闭源）。
//
// 数据源：`reference/microsoft-ui-xaml/dev/CommonStyles/TextBox_themeresources_v1.xaml`：
// - 布局三行：Header(Auto) / 内容(*) / Description(Auto)；两列 `*` + Auto（删除按钮）；
// - Border 1px（Focused 2px）；Padding `10,6,6,5`；MinHeight 32；MinWidth 64；
// - 状态色硬切换（Normal/PointerOver/Focused/Disabled）；无颜色过渡动画。
// - 编辑核心在 `text_field.rs`（纯逻辑）：光标 / 选区 / 撤销 / 掩码。
//
// Kanesumi 适配：深色桌面底色 `surface`；选区强调色 35%；光标 1px（正典 §Ⅳ）。

use kanesumi_canvas::icons::{self, GlyphName};
use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Icon, Scene, TextAlign};
use kanesumi_core::sizes::ICON_16;
use kanesumi_core::{MetroTheme, Point, Rect};

use crate::ime::{ImeContentHint, ImeContext};
use crate::spellcheck::{SpellCheck, SpellChecker, SpellIssue, SpellUnavailable};
use crate::state::ControlState;
use crate::text_field::{TextField, TextInputKey};

/// 删除按钮列宽（TextBox 右上角 × 按钮，MinWidth 34）。参 themeresources_v1。
pub const TEXTBOX_DELETE_BUTTON_W: f32 = 34.0;

// ── 单行文本输入共用几何（TextBox / PasswordBox / AutoSuggestBox / NumberBox）──────
//
// 四个控件共享同一套 UWP 文本输入几何（参 CONTROL_SPEC §34 TextControlThemePadding
// `10,6,6,5` + Border 1/2）。旧实现各自复制这段几何、且把文字行贴在内容区**顶部**、
// 裁剪框取内容区（含 5px 下内边距）—— 思源黑体 / Noto CJK 上下伸之和 > 1em，下伸部
// （g / j / p / q / y、中文下缘）会被下内边距切掉（2026-10-11 真机反馈）。此处集中为
// 三个函数：内容区、边框内侧矩形、垂直居中的行盒——四处共用，不再各写一份。

/// 内容区左内边距。
pub const TEXT_INPUT_PAD_L: f32 = 10.0;
/// 内容区上内边距。
pub const TEXT_INPUT_PAD_T: f32 = 6.0;
/// 内容区右内边距。
pub const TEXT_INPUT_PAD_R: f32 = 6.0;
/// 内容区下内边距。
pub const TEXT_INPUT_PAD_B: f32 = 5.0;

/// 边框内侧矩形（`body` 四边各内缩 `border`；**不含内边距**）。字形裁剪框与行盒居中的
/// 基准都用它 —— 下伸部不被下内边距切（2026-10-11 真机反馈）。
///
/// 注意**原点同步内缩**：只减宽高不平移会把矩形钉在 body 左上角，行盒中心随之偏移
/// （2026-10-12 调度者复核指出的旧口径错误）。
pub fn text_input_inner_rect(body: Rect, border: f32) -> Rect {
    Rect::new(
        body.origin.x + border,
        body.origin.y + border,
        (body.size.width - 2.0 * border).max(0.0),
        (body.size.height - 2.0 * border).max(0.0),
    )
}

/// 内容区（`body` 扣边框与 Padding `10,6,6,5`）—— 文本 / 占位 / 滚动的基准矩形。
pub fn text_input_content_rect(body: Rect, border: f32) -> Rect {
    Rect::new(
        body.origin.x + border + TEXT_INPUT_PAD_L,
        body.origin.y + border + TEXT_INPUT_PAD_T,
        (body.size.width - 2.0 * border - TEXT_INPUT_PAD_L - TEXT_INPUT_PAD_R).max(0.0),
        (body.size.height - 2.0 * border - TEXT_INPUT_PAD_T - TEXT_INPUT_PAD_B).max(0.0),
    )
}

/// 单行文本行盒：横向取内容区（`content`），纵向在**边框内侧矩形**（`inner`）内
/// **垂直居中**（行框中心 = 内侧矩形中心）。参裁定 §145（Win10 TextBox 行盒行为）。
///
/// 行盒高 = 样式 `line_height`；内容区矮于一行时行盒上下各溢出（配合
/// [`text_input_inner_rect`] 的裁剪，字形不被切）。光标 / 选区 / 预编辑下划线都以
/// 本矩形为纵向基准，与文字同行移动。基线 = 行盒顶 + 行内主字体 ascent（现有
/// `glyph_layout` 算法），不另加光学偏移。
pub fn text_input_line_rect(
    engine: &TextEngine,
    content: Rect,
    inner: Rect,
    style: kanesumi_core::TextStyle,
) -> Rect {
    let line_height = style.line_height.max(0.0);
    // 光学居中：参照墨迹中线落在内侧矩形中线上（de-a2）。
    let top = inner.origin.y + inner.size.height / 2.0 - engine.optical_center(style);
    Rect::new(content.origin.x, top, content.size.width, line_height)
}
/// 光标宽度（正典 §Ⅳ：1px；2× 下 2 物理像素）。
pub const TEXTBOX_CARET_W: f32 = kanesumi_core::interaction::CARET_WIDTH_PX;
/// 光标闪烁半周期（正典 §Ⅳ：周期 530ms，on/off 各 265ms）。
pub const CARET_BLINK_HALF_PERIOD: f32 =
    kanesumi_core::interaction::CARET_BLINK_PERIOD_MS as f32 / 2000.0;

/// MetroTextBox —— 单行文本输入。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MetroTextBox {
    /// 编辑核心（光标 / 选区 / 撤销）。
    pub field: TextField,
    /// 占位文本（空内容时显示，Focused 时转半透明）。
    pub placeholder: String,
    /// 顶部标题（可选，UWP `Header`）。
    pub header: String,
    /// 交互状态。
    pub state: ControlState,
    /// 是否聚焦（显示光标 + Focused 边框）。
    pub focused: bool,
    /// 是否显示删除按钮（UWP ButtonStates：有内容 + hover/聚焦时）。
    pub show_delete: bool,
    /// 前置图标（搜索 / 链接等）。`Some` 时文本内容整体右移 24 px（16 图标 + 8 间隔）。
    /// 图标由宿主注入光栅位图（与删除按钮同一套 `Icon`），暗色下用 `on_surface_variant` 染色。
    pub leading_icon: Option<Icon>,
    /// 删除按钮图标（可选）。`Some` 时替代字体字形绘制 —— 字体里的 `✕`（U+2715）在
    /// 思源黑体 / Noto CJK 内**缺字形**，会渲染成方框（2026-10-11 锁屏真机反馈）。
    /// 宿主经 [`MetroTextBox::set_delete_icon`] 注入 `window-close.svg` 光栅位图；
    /// `None` 时退回既有 `✕` 字体字形（保持旧行为不 panic）。
    pub delete_icon: Option<Icon>,
    /// 水平滚动偏移（内容超宽时，保持光标可见）。
    pub scroll: f32,
    /// 光标闪烁相位累加（update(dt) 推进）。
    blink_phase: f32,
    /// 拼写检查（默认关；关时不建会话、零开销）。参 `spellcheck.rs`。
    spellcheck: SpellCheck,
}

impl Default for MetroTextBox {
    fn default() -> Self {
        Self {
            field: TextField::new(),
            placeholder: String::new(),
            header: String::new(),
            state: ControlState::Normal,
            focused: false,
            show_delete: false,
            leading_icon: None,
            delete_icon: None,
            scroll: 0.0,
            blink_phase: 0.0,
            spellcheck: SpellCheck::default(),
        }
    }
}

impl MetroTextBox {
    pub fn new() -> Self {
        Self::default()
    }

    /// 带占位文本构造。
    pub fn with_placeholder(text: impl Into<String>) -> Self {
        Self {
            placeholder: text.into(),
            ..Self::default()
        }
    }

    /// 带标题构造（UWP `<TextBox Header="…" />`）。
    pub fn with_header(text: impl Into<String>) -> Self {
        Self {
            header: text.into(),
            ..Self::default()
        }
    }

    /// 设置初始内容（光标置尾）。builder 链式。
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.field = TextField::with_text(text);
        self
    }

    /// 直接以内容构造（等同 `new().with_text`）。
    pub fn from_text(text: impl Into<String>) -> Self {
        Self::new().with_text(text)
    }

    /// 链式开关拼写检查（默认关）。开启后错词区间画主题错误色下划线。
    pub fn with_spellcheck(mut self, enabled: bool) -> Self {
        self.spellcheck.set_enabled(enabled);
        self
    }

    /// 链式注入自带词典（同时启用拼写检查）。第三方应用打包词典时用。
    pub fn with_spell_checker(mut self, checker: SpellChecker) -> Self {
        self.spellcheck.set_checker(checker);
        self
    }

    /// 注入自带词典（同时启用拼写检查）。
    pub fn set_spell_checker(&mut self, checker: SpellChecker) {
        self.spellcheck.set_checker(checker);
    }

    pub fn spellcheck_enabled(&self) -> bool {
        self.spellcheck.enabled()
    }

    /// 当前错词区间（字符下标）。
    pub fn spellcheck_issues(&self) -> &[SpellIssue] {
        self.spellcheck.issues()
    }

    /// 词典不可用原因；正常或未启用时为 `None`。
    pub fn spellcheck_unavailable(&self) -> Option<&SpellUnavailable> {
        self.spellcheck.unavailable()
    }

    /// 立即跑一次检查（程序化设值 / 截图 / 测试）；返回区间是否变化。
    pub fn refresh_spellcheck(&mut self) -> bool {
        let text = self.field.text();
        self.spellcheck.force(&text)
    }

    /// 设置删除按钮图标（`None` 退回 `✕` 字体字形）。宿主注入 `window-close.svg` 位图，
    /// 避免依赖字体码位（U+2715 在思源黑体 / Noto CJK 缺字形）。
    pub fn set_delete_icon(&mut self, icon: Option<Icon>) {
        self.delete_icon = icon;
    }

    /// 链式设置删除按钮图标。参 [`Self::set_delete_icon`]。
    pub fn with_delete_icon(mut self, icon: Option<Icon>) -> Self {
        self.delete_icon = icon;
        self
    }

    /// 链式设置前置图标（搜索框放大镜、URL 框锁形等）。
    pub fn with_leading_icon(mut self, icon: Option<Icon>) -> Self {
        self.leading_icon = icon;
        self
    }

    /// 前置图标占用的横向空间（图标 + 间隔）；无图标为 0。
    fn leading_shift(&self) -> f32 {
        if self.leading_icon.is_some() { 24.0 } else { 0.0 }
    }

    /// 聚焦进入。
    pub fn focus(&mut self) {
        self.focused = true;
        self.state = ControlState::Focused;
        self.blink_phase = 0.0;
        // 聚焦时若为空，光标在 0（默认已是）；选择全部（UWP TextBox 聚焦行为：全选）。
        // 但点击定位（place_caret）会再校正。
        self.field.select_all();
    }

    /// 聚焦退出（清除选区，保留光标）。
    pub fn blur(&mut self) {
        self.focused = false;
        self.state = ControlState::Normal;
        // 失焦：光标归一（取消选区）
        self.field.set_cursor(self.field.cursor());
    }

    /// 每帧推进光标闪烁与拼写去抖。
    pub fn update(&mut self, dt: f64) {
        let text = self.field.text();
        self.spellcheck.tick(&text, dt);
        self.update_blink(dt);
    }

    /// 只推进光标闪烁（元素树路径把拼写 tick 单独提前，避免非聚焦时整段跳过）。
    fn update_blink(&mut self, dt: f64) {
        if self.focused {
            self.blink_phase = (self.blink_phase + dt as f32) % (CARET_BLINK_HALF_PERIOD * 2.0);
        }
    }

    /// 光标当前是否可见（闪烁相位前半周期）。
    pub fn caret_visible(&self) -> bool {
        self.blink_phase < CARET_BLINK_HALF_PERIOD
    }

    /// 处理一个编辑键（转发给编辑核心）。返回 true = 内容/光标变化。
    ///
    /// 水平滚动在 `render` 里按「光标可见」推进（那里才有 `TextEngine` 与矩形），
    /// 此处只保证光标立刻亮起。
    pub fn handle_key(&mut self, key: TextInputKey) -> bool {
        let changed = self.field.handle_key(key);
        self.reset_blink();
        changed
    }

    /// 内容变化后重置闪烁相位（光标立刻亮起）。
    fn reset_blink(&mut self) {
        self.blink_phase = 0.0;
    }

    // ── 几何 ──────────────────────────────────────────────────

    /// 内容区（在 `body` 内扣除边框 + Padding）。UWP Padding `10,6,6,5` + Border。
    pub fn content_rect(&self, theme: &MetroTheme, body: Rect) -> Rect {
        let _ = theme;
        let mut c = text_input_content_rect(body, self.border_thickness());
        let shift = self.leading_shift();
        if shift > 0.0 {
            c.origin.x += shift;
            c.size.width = (c.size.width - shift).max(0.0);
        }
        c
    }

    /// 文字行盒（光学中线落在**边框内侧矩形**中线，高 = 样式 line_height）。
    /// 光标 / 选区 / 下划线同基准。参裁定 §145。
    pub fn line_rect(&self, engine: &TextEngine, theme: &MetroTheme, body: Rect) -> Rect {
        let b = self.border_thickness();
        let content = self.content_rect(theme, body);
        let inner = text_input_inner_rect(body, b);
        text_input_line_rect(engine, content, inner, theme.typography.body)
    }

    /// 删除按钮矩形（主体右缘，34 宽）。
    pub fn delete_button_rect(&self, _theme: &MetroTheme, body: Rect) -> Rect {
        let b = self.border_thickness();
        Rect::new(
            body.right() - b - TEXTBOX_DELETE_BUTTON_W,
            body.origin.y + b,
            TEXTBOX_DELETE_BUTTON_W,
            (body.size.height - 2.0 * b).max(0.0),
        )
    }

    /// 边框厚度：聚焦 2px，其余 1px（TextControlBorderThemeThickness/Focused）。
    pub fn border_thickness(&self) -> f32 {
        if self.focused { 2.0 } else { 1.0 }
    }

    /// 控件最小高（UWP TextControlThemeMinHeight 32）。
    pub const fn min_height() -> f32 {
        32.0
    }

    /// 文本显示用字符（掩码或明文）。
    fn display_chars(&self) -> Vec<char> {
        self.field.display_chars()
    }

    /// 当前显示流。组合态插入文本光标处并参与整行塑形，避免切段破坏上下文形态。
    fn display_stream(&self) -> (String, Option<(usize, usize)>) {
        let chars = self.display_chars();
        if !self.field.has_preedit() {
            return (chars.iter().collect(), None);
        }
        let cursor = self.field.cursor().min(chars.len());
        let preedit = self.field.preedit_display();
        let preedit_len = preedit.chars().count();
        let mut stream: String = chars[..cursor].iter().collect();
        stream.push_str(&preedit);
        stream.extend(chars[cursor..].iter());
        (stream, Some((cursor, cursor + preedit_len)))
    }

    fn visual_caret_index(&self) -> usize {
        let cursor = self.field.cursor();
        if self.field.has_preedit() {
            cursor + self.field.preedit_caret_char()
        } else {
            cursor
        }
    }

    /// 光标 x（相对 body 左缘，含滚动偏移）。
    pub fn caret_x(&self, theme: &MetroTheme, engine: &TextEngine, body: Rect) -> f32 {
        let content = self.content_rect(theme, body);
        let size = theme.typography.body.size;
        let (stream, _) = self.display_stream();
        let geometry = engine.line_geometry(&stream, size, 0.0);
        content.origin.x - self.scroll + geometry.caret_x(self.visual_caret_index())
    }

    /// 光标矩形（表面绝对坐标，未做右缘夹紧 —— IME 需要真实位置，参 CONTROL_SPEC §34）。
    pub fn caret_rect_absolute(&self, theme: &MetroTheme, engine: &TextEngine, body: Rect) -> Rect {
        let line = self.line_rect(engine, theme, body);
        let cx = self.caret_x(theme, engine, body);
        Rect::new(cx, line.origin.y, TEXTBOX_CARET_W, line.size.height)
    }

    /// 当前 IME 上下文（周边文本 + 光标矩形 + 内容提示）。`body` 为控件主体矩形。
    pub fn ime_context(&self, theme: &MetroTheme, engine: &TextEngine, body: Rect) -> ImeContext {
        let (before, after, cursor_byte, anchor_byte) = self.field.surrounding_text(1000);
        ImeContext::new(before, after, cursor_byte as u32, anchor_byte as u32, self.caret_rect_absolute(theme, engine, body), ImeContentHint::Normal)
    }

    /// 命中测试（整个控件矩形）。
    pub fn hit_test(&self, rect: Rect, pos: Point) -> bool {
        rect.contains(pos)
    }

    /// 点击定位光标：根据 x 找最近的字符下标。返回 true = 光标移动。
    pub fn place_caret_at(
        &mut self,
        theme: &MetroTheme,
        engine: &TextEngine,
        body: Rect,
        pos: Point,
    ) -> bool {
        let content = self.content_rect(theme, body);
        let size = theme.typography.body.size;
        let click_x = (pos.x + self.scroll - content.origin.x).max(0.0);
        let text = self.field.display_text();
        let geometry = engine.line_geometry(&text, size, 0.0);
        self.field.set_cursor(geometry.caret_at_x(click_x));
        true
    }

    /// 用当前文本的塑形簇边界刷新编辑核心的簇切分 —— 连字（如 `ffi`）等被 OpenType
    /// 合并的簇因此「一步跨过」，与点击定位（`place_caret_at` 走同一塑形几何）语义一致。
    ///
    /// `TextField` 在任何文本变更后清除覆盖（旧边界随即失效），故每次编辑 / 点击前重算；
    /// 塑形结果有缓存，重算代价可忽略。边界必须从 0 起、覆盖到末字符，否则退回
    /// `TextField` 内建的 Unicode 字素簇（保证不因异常塑形丢失编辑能力）。
    /// 参 Ether docs/research/k_text_shaping/DESIGN.md §簇映射。
    fn sync_cluster_boundaries(&mut self, theme: &MetroTheme, engine: &TextEngine) {
        let text = self.field.text();
        let char_count = text.chars().count();
        if char_count == 0 {
            self.field.set_cluster_boundaries_override(None);
            return;
        }
        let style = theme.typography.body;
        let geometry = engine.line_geometry(&text, style.size, style.letter_spacing_em);
        let mut boundaries = geometry.cluster_boundaries();
        boundaries.dedup();
        let valid = boundaries.first() == Some(&0)
            && boundaries.last() == Some(&char_count)
            && boundaries.windows(2).all(|w| w[0] < w[1]);
        self.field
            .set_cluster_boundaries_override(valid.then_some(boundaries));
    }

    /// 确保光标在可视范围内（水平滚动夹紧）。
    ///
    /// **不重置闪烁**（2026-09-30 更正）：本函数在每次 `render` 里调用，旧实现在此
    /// `reset_blink()` 等于「每画一帧光标就重新亮起」—— 逐帧重画的 App 里光标从不闪烁，
    /// 元素树下光标熄灭的那次重画又把它点亮。闪烁重置只属于编辑（`handle_key` 等）。
    ///
    /// **此前是个空壳**（只 `reset_blink()`，`scroll` 无人写入）：单行输入一旦超过内容宽，
    /// 文本被省略号截断而 `scroll` 恒为 0 —— 用户**看不见自己正在打的字**
    /// （`COMPOSITION.md` 要求「绘制与实际显示一致」，`auto_suggest_box` 早有正解）。
    /// 现按「光标必须可见」推进滚动，并夹到 `[0, 文本宽 − 视口宽]`。
    fn ensure_caret_visible(&mut self, theme: &MetroTheme, engine: &TextEngine, body: Rect) {
        let content = self.content_rect(theme, body);
        let view = content.size.width;
        let style = theme.typography.body;
        let text = self.field.display_text();
        if text.is_empty() || view <= 0.0 {
            self.scroll = 0.0;
            return;
        }
        let geometry = engine.line_geometry(&text, style.size, style.letter_spacing_em);
        let caret = geometry.caret_x(self.visual_caret_index());
        let total = engine.measure_with_spacing(&text, style.size, style.letter_spacing_em);
        // 光标右缘留一点呼吸，避免贴着框边；向左则滚到 0。
        let pad = TEXTBOX_CARET_W + 1.0;
        if caret - self.scroll > view - pad {
            self.scroll = caret - view + pad;
        } else if caret - self.scroll < 0.0 {
            self.scroll = caret;
        }
        self.scroll = self.scroll.clamp(0.0, (total - view).max(0.0));
    }

    // ── 渲染 ──────────────────────────────────────────────────

    /// 渲染到 `rect`。顺序：Header → 底色 → 选区 → 文本/占位 → 光标 → 删除按钮 → 边框。
    ///
    /// 取 `&mut self`：渲染前要先按「光标可见」推进水平滚动（`ensure_caret_visible`）——
    /// 与 `auto_suggest_box::render` 同款（那里的做法是滚动到文本末尾，这里跟光标）。
    pub fn render(
        &mut self,
        theme: &MetroTheme,
        engine: &TextEngine,
        rect: Rect,
        scene: &mut Scene,
    ) {
        let colors = &theme.colors;
        let style = theme.typography.body;
        let disabled = self.state == ControlState::Disabled;
        let alpha = if disabled {
            theme.indication.disabled_opacity
        } else {
            1.0
        };
        // 高对比（正典 §Ⅵ-4 甲族）：底 ButtonFace、字 ButtonText、边 ButtonText；
        // 悬停 / 聚焦边 Highlight；禁用字与边 GrayText。
        let hc = theme.high_contrast_palette();

        // Header（顶部一行，UWP TextBoxTopHeaderMargin 0,0,0,4）
        if !self.header.is_empty() {
            let header_rect = Rect::new(
                rect.origin.x,
                rect.origin.y,
                rect.size.width,
                style.line_height,
            );
            scene.text(
                self.header.clone(),
                header_rect,
                hc.map_or(colors.on_surface, |p| if disabled { p.gray_text } else { p.button_text })
                    .with_alpha(alpha),
                style,
                TextAlign::Left,
            );
        }

        let body_rect = self.body_rect(theme, rect);
        let b = self.border_thickness();
        let inner = text_input_inner_rect(body_rect, b);

        // 底色（UWP TextControlBackground；Kanesumi = surface）
        let bg = colors.surface.with_alpha(colors.surface.a * alpha);
        scene.fill_rounded_rect(bg, inner, theme.tokens.corner_radius);

        let content = self.content_rect(theme, body_rect);
        if let Some(icon) = &self.leading_icon {
            let size = 16.0;
            let icon_rect = Rect::new(
                inner.origin.x + 8.0,
                inner.origin.y + (inner.size.height - size) / 2.0,
                size,
                size,
            );
            scene.image(
                icon,
                icon_rect,
                Some(
                    colors
                        .on_surface_variant
                        .with_alpha(colors.on_surface_variant.a * alpha),
                ),
            );
        }
        // 文字行盒：在**边框内侧矩形**内垂直居中（裁定 §145）；光标 / 选区 / 下划线共用同一纵向基准。
        let line = text_input_line_rect(engine, content, inner, style);

        // 渲染前推进水平滚动，让光标（含 IME 组合态）落在视口内。
        self.ensure_caret_visible(theme, engine, body_rect);

        // 容器语义：内容裁到**边框内侧矩形**（不含内边距）。旧实现裁到内容区，下内边距
        // 5px 把下伸部（g / j / p / q / y、中文下缘）切掉（2026-10-11 真机反馈）。
        // 参 COMPOSITION.md 强制契约。
        scene.push_clip(inner);

        // 选区高亮（TextControlSelectionHighlightColor → 强调色 35%）
        if let Some((lo, hi)) = self.field.selection() {
            let text = self.field.display_text();
            let geometry = engine.line_geometry(&text, style.size, style.letter_spacing_em);
            for (x0, x1) in geometry.selection_spans(lo, hi) {
                let sel_rect = Rect::new(
                    content.origin.x - self.scroll + x0,
                    line.origin.y,
                    x1 - x0,
                    line.size.height,
                );
                // 选区高亮 = 强调色 35%（CONTROL_SPEC §34`TextControlSelectionHighlightColor`）。
                // alpha 取令牌自身的 a 再乘禁用系数，避免 0.35 在两处重复书写后漂移。
                scene.fill_rect(
                    colors
                        .text_selection_tint
                        .with_alpha(colors.text_selection_tint.a * alpha),
                    sel_rect,
                );
            }
        }

        // 文本 / 占位
        let has_text = !self.field.is_empty();
        if has_text {
            if self.field.has_preedit() {
                // IME 组合态：显示流 = 光标前文本 + preedit(下划线) + 光标后文本。
                self.render_text_with_preedit(theme, engine, content, line, scene);
            } else {
                let text = self.field.display_text();
                let text_x = content.origin.x - self.scroll;
                let text_rect = Rect::new(
                    text_x,
                    line.origin.y,
                    content.size.width + self.scroll,
                    line.size.height,
                );
                let fg = hc.map_or(colors.on_surface, |p| {
                    if disabled { p.gray_text } else { p.button_text }
                });
                scene.text(
                    text.clone(),
                    text_rect,
                    fg.with_alpha(fg.a * alpha),
                    style,
                    TextAlign::Left,
                );
                // 高对比：选区上的字换 HighlightText（正典 §Ⅵ-4「选区 Highlight /
                // HighlightText」；普通方案仍是强调色 35% 底 + 原字色）。
                if let Some(p) = hc
                    && let Some((lo, hi)) = self.field.selection()
                    && !disabled
                {
                    let geometry = engine.line_geometry(&text, style.size, style.letter_spacing_em);
                    for (x0, x1) in geometry.selection_spans(lo, hi) {
                        let sel_rect = Rect::new(
                            content.origin.x - self.scroll + x0,
                            line.origin.y,
                            x1 - x0,
                            line.size.height,
                        );
                        scene.push_clip(sel_rect);
                        scene.text(
                            text.clone(),
                            text_rect,
                            p.highlight_text,
                            style,
                            TextAlign::Left,
                        );
                        scene.pop_clip();
                    }
                }
            }
        } else if !self.placeholder.is_empty() {
            // 占位文本：Focused 时用 TextControlPlaceholderForegroundFocused（略暗）
            let base = hc.map_or(colors.on_surface_variant, |p| {
                if disabled { p.gray_text } else { p.button_text }
            });
            let ph = base.with_alpha(
                base.a
                    * alpha
                    * if self.focused {
                        theme.indication.placeholder_focused_opacity
                    } else {
                        1.0
                    },
            );
            let ph_rect = Rect::new(
                content.origin.x,
                line.origin.y,
                content.size.width,
                line.size.height,
            );
            scene.text(
                self.placeholder.clone(),
                ph_rect,
                ph,
                style,
                TextAlign::Left,
            );
        }

        // 拼写错误下划线：与正文同一视觉行，颜色走主题错误色令牌（不写死色值）。
        self.render_spellcheck(theme, engine, content, line, alpha, scene);

        // 内容区裁剪结束（与上面的 push_clip 成对；删除键/边框在其外，不受裁剪）。
        scene.pop_clip();

        // 光标（聚焦 + 可见时显示）
        if self.focused && self.caret_visible() {
            let cx = self.caret_x(theme, engine, body_rect);
            // 光标不超出右缘
            let max_x = body_rect.right() - b - 2.0;
            let cx = cx.min(max_x).max(body_rect.origin.x + b);
            let caret_rect = Rect::new(cx, line.origin.y, TEXTBOX_CARET_W, line.size.height);
            scene.fill_rect(
                colors
                    .on_surface
                    .with_alpha(theme.indication.base_medium_high),
                caret_rect,
            );
        }

        // 删除按钮（show_delete + 有内容）：UWP ×（E894）→ Kanesumi 自绘 ×。
        // 优先用宿主注入的图标位图（`window-close.svg`）—— 字体里的 `✕`（U+2715）在
        // 思源黑体 / Noto CJK 缺字形，会在真机上渲染成方框（2026-10-11 锁屏反馈）。
        // 未注入图标时退回旧字体字形，行为与旧版一致。
        if self.show_delete && has_text && !disabled {
            let btn = self.delete_button_rect(theme, body_rect);
            let c = btn.center();
            let col = colors
                .on_surface_variant
                .with_alpha(theme.indication.secondary_opacity);
            if let Some(icon) = &self.delete_icon {
                scene.image(
                    icon,
                    Rect::new(c.x - ICON_16 / 2.0, c.y - ICON_16 / 2.0, ICON_16, ICON_16),
                    Some(col),
                );
            } else {
                // 未注入图标时走 L0 图形层（不写字体字形：字体里有没有 ✕ 不该决定界面）。
                icons::draw(
                    scene,
                    GlyphName::Close,
                    Rect::new(c.x - ICON_16 / 2.0, c.y - ICON_16 / 2.0, ICON_16, ICON_16),
                    col,
                );
            }
        }

        // 边框：聚焦时正典 §Ⅳ 双层（外 2px 焦点色 + 内 1px 对比色）；其余态单层。
        if let Some(p) = hc {
            // 高对比：透明 / 半透明边框改实色 ButtonText（取证 §4-3，文本框边框厚度 2）；
            // 悬停与聚焦边 Highlight，禁用边 GrayText（取证 §3.2 R8/R9）。
            let stroke = if disabled {
                p.gray_text
            } else if self.focused
                || matches!(self.state, ControlState::Hovered | ControlState::Pressed)
            {
                p.highlight
            } else {
                p.button_text
            };
            scene.stroke_rounded_rect(stroke, inner, 2.0, theme.tokens.corner_radius);
            if self.focused {
                crate::focus::draw_focus_ring_colors(
                    scene,
                    p.button_text,
                    p.button_face,
                    inner,
                    theme.tokens.corner_radius,
                );
            }
        } else if self.focused {
            crate::focus::draw_focus_ring(
                scene,
                colors.focus_stroke.with_alpha(alpha),
                theme.scheme,
                inner,
                theme.tokens.corner_radius,
            );
        } else {
            let (stroke, stroke_w) = if self.state == ControlState::Hovered {
                // 悬停边框 = UWP `TextControlBorderBrushPointerOver`
                // → `SystemControlHighlightBaseMediumBrush` → `SystemBaseMediumColor`
                // （themeresources L855 → L298 → L212）= 60% 基色、**不透明**。
                // 本库 `on_surface_variant` 即该档的实色对应物；旧实现再乘 0.9 无依据。
                (colors.on_surface_variant.with_alpha(alpha), 1.0)
            } else {
                // 静止边框 = UWP `TextControlBorderBrush` = BaseMediumLow 40%（亮 #66000000）。
                // 令牌本身带 alpha，必须**乘**衰减而非覆盖（`with_alpha(alpha)` 会把 40% 冲成不透明黑）。
                let cs = colors.control_stroke;
                (cs.with_alpha(cs.a * alpha), 1.0)
            };
            scene.stroke_rounded_rect(stroke, inner, stroke_w, theme.tokens.corner_radius);
        }
    }

    /// 拼写错误下划线：每段连续错误画 1px 实线（复用 `FillRect`，不新增 Scene 图元）。
    ///
    /// 组合态 / 密码掩码期间跳过 —— 前者显示流与编辑文本下标不一致，后者不该泄露词长。
    fn render_spellcheck(
        &self,
        theme: &MetroTheme,
        engine: &TextEngine,
        content: Rect,
        line: Rect,
        alpha: f32,
        scene: &mut Scene,
    ) {
        if !self.spellcheck.enabled()
            || self.field.mask().is_some()
            || self.field.has_preedit()
            || self.spellcheck.issues().is_empty()
        {
            return;
        }
        let text = self.field.display_text();
        let char_len = text.chars().count();
        let style = theme.typography.body;
        let geometry = engine.line_geometry(&text, style.size, style.letter_spacing_em);
        let critical = theme.status.critical;
        let color = critical.with_alpha(critical.a * alpha);
        let x0 = content.origin.x - self.scroll;
        // 与 preedit 下划线同一纵向口径：基线下方 2px。
        let y = line.origin.y + engine.ascent(style.size) + 2.0;
        for issue in self.spellcheck.issues() {
            if issue.start >= char_len {
                continue;
            }
            let end = issue.end.min(char_len);
            for (a, b) in geometry.selection_spans(issue.start, end) {
                scene.fill_rect(color, Rect::new(x0 + a, y, (b - a).max(1.0), 1.0));
            }
        }
    }

    /// 组合态显示流整行塑形；preedit 下划线按同一视觉 cluster 几何绘制。
    fn render_text_with_preedit(
        &self,
        theme: &MetroTheme,
        engine: &TextEngine,
        content: Rect,
        line: Rect,
        scene: &mut Scene,
    ) {
        let colors = &theme.colors;
        let style = theme.typography.body;
        let size = style.size;
        let disabled = self.state == ControlState::Disabled;
        let alpha = if disabled {
            theme.indication.disabled_opacity
        } else {
            1.0
        };
        let (stream, preedit_range) = self.display_stream();
        let fg = colors.on_surface;
        let color = fg.with_alpha(fg.a * alpha);
        let x0 = content.origin.x - self.scroll;
        let y = line.origin.y;
        let h = line.size.height;
        scene.text(
            stream.clone(),
            Rect::new(x0, y, content.size.width + self.scroll, h),
            color,
            style,
            TextAlign::Left,
        );
        if let Some((start, end)) = preedit_range {
            let geometry = engine.line_geometry(&stream, size, style.letter_spacing_em);
            for (span_start, span_end) in geometry.selection_spans(start, end) {
                self.render_preedit_underline(
                    theme,
                    engine,
                    x0 + span_start,
                    y,
                    span_end - span_start,
                    scene,
                );
            }
        }
    }

    /// 组合态虚线下划线 —— 60% opacity `on_surface`，一段段 dash（参 CONTROL_SPEC §34
    /// preedit 规格，IME_WIRING_PLAN 阶段 B）。y 取基线下方 2px。
    fn render_preedit_underline(
        &self,
        theme: &MetroTheme,
        engine: &TextEngine,
        x: f32,
        y: f32,
        width: f32,
        scene: &mut Scene,
    ) {
        let colors = &theme.colors;
        let size = theme.typography.body.size;
        let underline_y = y + engine.ascent(size) + 2.0;
        const DASH: f32 = 4.0;
        const GAP: f32 = 3.0;
        let col = colors
            .on_surface
            .with_alpha(colors.on_surface.a * theme.indication.base_medium);
        let mut dx = x;
        while dx < x + width {
            let seg = DASH.min(x + width - dx);
            scene.fill_rect(col, Rect::new(dx, underline_y, seg, 1.0));
            dx += DASH + GAP;
        }
    }

    /// 主体矩形（Header 之下）。
    fn body_rect(&self, theme: &MetroTheme, rect: Rect) -> Rect {
        let style = theme.typography.body;
        let header_h = if self.header.is_empty() {
            0.0
        } else {
            style.line_height + 4.0 // TextBoxTopHeaderMargin 下 4
        };
        Rect::new(
            rect.origin.x,
            rect.origin.y + header_h,
            rect.size.width,
            (rect.size.height - header_h).max(0.0),
        )
    }
}

// ── 元素树接入（参 docs/ELEMENT_TREE.md §Ⅹ E2：参照控件 —— 焦点 + 编辑 + IME）───────
//
// 焦点由框架管（FocusIn/FocusOut 驱动 `focus()`/`blur()`），IME 上下文由框架在帧末经
// `Widget::ime` 取走交给外壳；控件只负责编辑语义。布局尺寸与已输入文本无关（按占位 /
// 标题定宽），键入不触发重排，只重画自身。

/// 元素树动作：文本内容被用户修改（键入 / 删除 / IME 提交 / 清除键）。携带新全文。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextChanged(pub String);

/// 元素树动作：在输入框内按下 Enter。携带当前全文。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextSubmitted(pub String);

/// 元素树 `Key` → 编辑核心 `TextInputKey`（与 harness `key_to_text_input` 同表；
/// 控件层不能依赖 harness，故在此另持一份）。
fn edit_key(key: kanesumi_element::Key) -> Option<TextInputKey> {
    use kanesumi_element::Key;
    Some(match key {
        Key::Char(c) => TextInputKey::Char(c),
        Key::Space => TextInputKey::Char(' '),
        Key::Enter => TextInputKey::Enter,
        Key::Backspace => TextInputKey::Backspace,
        Key::Delete => TextInputKey::Delete,
        Key::Left => TextInputKey::Left,
        Key::Right => TextInputKey::Right,
        Key::Up => TextInputKey::Up,
        Key::Down => TextInputKey::Down,
        Key::Home => TextInputKey::Home,
        Key::End => TextInputKey::End,
        Key::Escape => TextInputKey::Escape,
        Key::Tab => TextInputKey::Tab,
        Key::Insert | Key::PageUp | Key::PageDown | Key::F(_) => return None,
        Key::Unknown(_) => return None,
        // 未知键不参与编辑命令（行为不变）。
        _ => return None,
    })
}

impl MetroTextBox {
    fn emit_changed(&mut self, ctx: &mut kanesumi_element::EventCtx) {
        self.reset_blink();
        ctx.emit(TextChanged(self.field.text()));
        ctx.invalidate_paint();
    }

    fn after_ime_edit(&mut self, ctx: &mut kanesumi_element::EventCtx, before: &str) {
        if self.field.text() != before {
            self.emit_changed(ctx);
        } else {
            ctx.invalidate_paint();
        }
        ctx.set_handled();
    }
}

impl MetroTextBox {
    fn event_impl(&mut self, ctx: &mut kanesumi_element::EventCtx, event: &kanesumi_element::Event) {
        use kanesumi_element::{Event, Key, PointerButton};
        match event {
            Event::PointerDown {
                pos,
                button: PointerButton::Middle,
                ..
            } => {
                // Linux 惯例：中键在本控件内粘贴主选区（密码框同样允许粘贴）。
                if let Some(text) = ctx.primary_text()
                    && !text.is_empty()
                {
                    let rect = ctx.rect();
                    let theme = *ctx.theme();
                    let body = self.body_rect(&theme, rect);
                    if let Some(engine) = ctx.engine().cloned() {
                        self.sync_cluster_boundaries(&theme, &engine);
                        self.place_caret_at(&theme, &engine, body, *pos);
                    }
                    self.reset_blink();
                    if self.field.insert_str(&text) {
                        self.emit_changed(ctx);
                        ctx.invalidate_paint();
                    }
                }
                ctx.set_handled();
            }
            Event::FocusIn { .. } => {
                self.focus();
                ctx.invalidate_paint();
                ctx.request_anim_frame();
            }
            Event::FocusOut => {
                self.field.clear_preedit();
                self.blur();
                ctx.invalidate_paint();
            }
            Event::PointerDown {
                pos,
                button: PointerButton::Left,
                ..
            } => {
                let rect = ctx.rect();
                let theme = *ctx.theme();
                let body = self.body_rect(&theme, rect);
                if self.show_delete && self.delete_button_rect(&theme, body).contains(*pos) {
                    self.field.set_text("");
                    self.scroll = 0.0;
                    self.emit_changed(ctx);
                } else if let Some(engine) = ctx.engine().cloned() {
                    self.sync_cluster_boundaries(&theme, &engine);
                    self.place_caret_at(&theme, &engine, body, *pos);
                    self.reset_blink();
                    ctx.invalidate_paint();
                }
                ctx.set_handled();
            }
            Event::KeyDown { key, modifiers, .. } => {
                // Tab 留给框架做焦点遍历；Esc 留给弹层关闭。
                if matches!(key, Key::Tab | Key::Escape) {
                    return;
                }
                if *key == Key::Enter {
                    ctx.emit(TextSubmitted(self.field.text()));
                    ctx.set_handled();
                    return;
                }
                if modifiers.ctrl {
                    match key {
                        Key::Char('a' | 'A') => self.field.select_all(),
                        Key::Char('z' | 'Z') => {
                            if self.field.undo() {
                                self.emit_changed(ctx);
                            }
                        }
                        // 密码框（掩码）禁止复制 / 剪切；粘贴仍允许（与 Win10 PasswordBox 同）。
                        Key::Char('c' | 'C') if self.field.mask().is_none() => {
                            let text = self.field.selected_text();
                            if !text.is_empty() {
                                ctx.emit(kanesumi_element::ClipboardWrite(text));
                            }
                        }
                        Key::Char('x' | 'X') if self.field.mask().is_none() => {
                            if let Some(text) = self.field.cut_selection() {
                                ctx.emit(kanesumi_element::ClipboardWrite(text));
                                self.emit_changed(ctx);
                            }
                        }
                        Key::Char('v' | 'V') => {
                            if let Some(text) = ctx.clipboard_text()
                                && self.field.insert_str(&text)
                            {
                                self.emit_changed(ctx);
                            }
                        }
                        _ => return,
                    }
                    self.reset_blink();
                    ctx.invalidate_paint();
                    ctx.set_handled();
                    return;
                }
                // X11 惯例：Shift+Insert 粘贴。
                if modifiers.shift && *key == Key::Insert {
                    if let Some(text) = ctx.clipboard_text()
                        && self.field.insert_str(&text)
                    {
                        self.emit_changed(ctx);
                    }
                    self.reset_blink();
                    ctx.invalidate_paint();
                    ctx.set_handled();
                    return;
                }
                // 编辑前按塑形簇刷新边界（连字一步跨过）；无引擎时退回 Unicode 字素簇。
                if let Some(engine) = ctx.engine().cloned() {
                    let theme = *ctx.theme();
                    self.sync_cluster_boundaries(&theme, &engine);
                }
                let before = self.field.text();
                if modifiers.shift {
                    match key {
                        Key::Left => self.field.move_left(true),
                        Key::Right => self.field.move_right(true),
                        Key::Home => self.field.move_home(true),
                        Key::End => self.field.move_end(true),
                        _ => {
                            if let Some(k) = edit_key(*key) {
                                self.handle_key(k);
                            }
                        }
                    }
                } else if let Some(k) = edit_key(*key) {
                    self.handle_key(k);
                } else {
                    return;
                }
                if self.field.text() != before {
                    self.emit_changed(ctx);
                } else {
                    self.reset_blink();
                    ctx.invalidate_paint();
                }
                ctx.set_handled();
            }
            Event::Preedit { text, cursor_byte } => {
                self.field.set_preedit(text, *cursor_byte);
                self.reset_blink();
                ctx.invalidate_paint();
                ctx.set_handled();
            }
            // IME 提交 / 周边删除：只在**文本**真的变化时发 TextChanged ——
            // 空提交（输入法启用时常见）只清组合态，`commit_ime` 仍返回 true。
            Event::Commit { text } => {
                let before = self.field.text();
                self.field.commit_ime(text);
                self.after_ime_edit(ctx, &before);
            }
            Event::DeleteSurrounding {
                before_bytes,
                after_bytes,
            } => {
                let before = self.field.text();
                self.field.delete_surrounding(*before_bytes, *after_bytes);
                self.after_ime_edit(ctx, &before);
            }
            _ => {}
        }
    }

}

impl kanesumi_element::Widget for MetroTextBox {
    /// 宽 = max(MinWidth 64, 占位 / 标题宽 + Padding 16 + 删除键 34)；
    /// 高 = 标题行 + max(MinHeight 32, 行高 + 上下 Padding 11 + 边框 2)。
    fn measure(
        &mut self,
        ctx: &mut kanesumi_element::MeasureCtx,
        _available: kanesumi_core::Size,
    ) -> kanesumi_core::Size {
        let style = ctx.theme().typography.body;
        let engine = ctx.engine();
        let content_w = engine
            .measure(&self.placeholder, style.size)
            .max(engine.measure_with_spacing_weighted(&self.header, style.size, style.letter_spacing_em, style.weight));
        let width = (content_w + 16.0 + TEXTBOX_DELETE_BUTTON_W).max(64.0);
        let header_h = if self.header.is_empty() {
            0.0
        } else {
            style.line_height + 4.0
        };
        let body_h = (style.line_height + 10.0).max(Self::min_height());
        kanesumi_core::Size::new(width, header_h + body_h)
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        let s = ctx.state();
        self.state = if s.disabled {
            ControlState::Disabled
        } else if s.focused {
            ControlState::Focused
        } else {
            crate::state::control_state(s)
        };
        // UWP ButtonStates：有内容且聚焦时显示删除键。
        self.show_delete = s.focused && !self.field.is_empty();
        // 非聚焦 / 无动画的输入框也要推进拼写去抖：绘制期登记续帧，update 里累计 dt。
        if self.spellcheck.needs_check(&self.field.text()) {
            ctx.request_anim_frame();
        }
        let rect = ctx.rect();
        let theme = *ctx.theme();
        self.render(&theme, ctx.engine(), rect, scene);
    }

    fn update(&mut self, ctx: &mut kanesumi_element::UpdateCtx, dt: f64) {
        // 拼写检查与聚焦无关：失焦后仍要把最后一段文本检查完。
        let text = self.field.text();
        if self.spellcheck.tick(&text, dt) {
            ctx.invalidate_paint();
        }
        if self.spellcheck.remaining_secs().is_some() {
            // 去抖按帧推进：稀疏 timer 的 dt 只是帧间隔，累计不到真实 150 ms。
            ctx.request_anim_frame();
        }
        if !self.focused {
            return;
        }
        let before = self.caret_visible();
        self.update_blink(dt);
        if self.caret_visible() != before {
            ctx.invalidate_paint();
        }
        // 下次翻转时再唤醒（等待期间不占帧；聚焦的输入框不再让外壳逐帧重画）。
        let half = CARET_BLINK_HALF_PERIOD;
        ctx.request_timer((half - self.blink_phase % half).max(0.01) as f64);
    }

    fn event(&mut self, ctx: &mut kanesumi_element::EventCtx, event: &kanesumi_element::Event) {
        self.event_impl(ctx, event);
        // 选中即写主选区（Linux 中键粘贴）；密码框（掩码）不写。只在可能改变选区的
        // 事件上发，且空选区不清全局主选区（X11 惯例：primary 保留到下一次选中）。
        if self.field.mask().is_none()
            && matches!(
                event,
                kanesumi_element::Event::PointerUp {
                    button: kanesumi_element::PointerButton::Left,
                    ..
                } | kanesumi_element::Event::KeyDown { .. }
            )
        {
            let text = self.field.selected_text();
            if !text.is_empty() {
                ctx.emit(kanesumi_element::PrimarySelectionWrite(text));
            }
        }
    }


    fn focusable(&self) -> bool {
        true
    }

    /// 输入框自绘聚焦边框（2px，CONTROL_SPEC §34），不要框架再叠一层焦点视觉。
    fn focus_visual(&self) -> bool {
        false
    }

    fn ime(
        &self,
        rect: Rect,
        theme: &MetroTheme,
        engine: &TextEngine,
    ) -> Option<kanesumi_element::ImeContext> {
        self.focused
            .then(|| self.ime_context(theme, engine, self.body_rect(theme, rect)))
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        Some(kanesumi_element::AccessInfo::new(kanesumi_element::AccessRole::TextInput, if self.header.is_empty() {
                self.placeholder.clone()
            } else {
                self.header.clone()
            }, Some(self.field.text()), None))
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Align, Insets, Key, LayoutProps, Modifiers, WidgetId};

    fn harness() -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(400.0, 200.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroTextBox::with_placeholder("搜索设置"),
            LayoutProps::default()
                .with_width(Some(240.0))
                .with_h_align(Align::Start)
                .with_v_align(Align::Start),
        );
        h.frame();
        (h, id)
    }

    fn text(h: &TestHarness, id: WidgetId) -> String {
        h.tree.get::<MetroTextBox>(id).unwrap().field.text()
    }

    #[test]
    fn shift_selection_writes_primary() {
        let (mut h, id) = harness();
        h.tab();
        h.key(Key::Char('a'));
        h.key(Key::Char('b'));
        h.key_with(Key::Left, Modifiers { shift: true, ..Modifiers::NONE });
        assert_eq!(
            h.take::<kanesumi_element::PrimarySelectionWrite>(),
            vec![(id, kanesumi_element::PrimarySelectionWrite("b".into()))],
            "选中即写主选区"
        );
    }

    #[test]
    fn middle_click_pastes_primary_at_pointer() {
        let (mut h, id) = harness();
        h.tab();
        h.tree.set_primary_text("中键");
        let pos = h.center(id);
        h.press_at(pos, kanesumi_element::PointerButton::Middle);
        h.frame();
        assert_eq!(text(&h, id), "中键", "中键应把主选区插到点击处");
    }

    #[test]
    fn ctrl_c_emits_clipboard_write() {
        let (mut h, id) = harness();
        h.tab();
        h.key(Key::Char('a'));
        h.key(Key::Char('b'));
        h.key_with(
            Key::Char('a'),
            Modifiers { ctrl: true, ..Modifiers::NONE },
        );
        h.key_with(
            Key::Char('c'),
            Modifiers { ctrl: true, ..Modifiers::NONE },
        );
        assert_eq!(
            h.take::<kanesumi_element::ClipboardWrite>(),
            vec![(id, kanesumi_element::ClipboardWrite("ab".into()))]
        );
    }

    #[test]
    fn ctrl_x_cuts_selection_and_emits_write() {
        let (mut h, id) = harness();
        h.tab();
        h.key(Key::Char('a'));
        h.key(Key::Char('b'));
        h.key_with(
            Key::Char('a'),
            Modifiers { ctrl: true, ..Modifiers::NONE },
        );
        h.key_with(
            Key::Char('x'),
            Modifiers { ctrl: true, ..Modifiers::NONE },
        );
        assert_eq!(text(&h, id), "");
        assert_eq!(
            h.take::<kanesumi_element::ClipboardWrite>(),
            vec![(id, kanesumi_element::ClipboardWrite("ab".into()))]
        );
    }

    #[test]
    fn ctrl_v_and_shift_insert_paste_tree_clipboard() {
        let (mut h, id) = harness();
        h.tab();
        h.tree.set_clipboard_text("粘贴");
        h.key_with(
            Key::Char('v'),
            Modifiers { ctrl: true, ..Modifiers::NONE },
        );
        assert_eq!(text(&h, id), "粘贴");

        h.tree.set_clipboard_text("二");
        h.key_with(
            Key::Insert,
            Modifiers { shift: true, ..Modifiers::NONE },
        );
        assert_eq!(text(&h, id), "粘贴二");
    }

    #[test]
    fn tab_focus_then_typing_and_ime_commit_edit_text() {
        let (mut h, id) = harness();
        h.tab();
        assert_eq!(h.tree.focused(), Some(id));
        h.key(Key::Char('a'));
        h.key(Key::Char('b'));
        h.type_text("中文");
        h.key(Key::Backspace);
        assert_eq!(text(&h, id), "ab中");
        let changes = h.take::<TextChanged>();
        assert_eq!(changes.last().unwrap().1, TextChanged("ab中".into()));
    }

    #[test]
    fn enter_submits_and_tab_moves_focus_away() {
        let (mut h, id) = harness();
        let other = h.tree.insert(h.root(), crate::button::MetroButton::new("下一个"));
        h.frame();
        h.tab();
        h.type_text("wifi");
        h.key(Key::Enter);
        assert_eq!(h.take::<TextSubmitted>(), vec![(id, TextSubmitted("wifi".into()))]);
        h.tab();
        assert_eq!(h.tree.focused(), Some(other), "Tab 不被输入框吞掉");
        assert!(!h.tree.get::<MetroTextBox>(id).unwrap().focused);
    }

    #[test]
    fn ime_context_exists_only_while_focused() {
        let (mut h, id) = harness();
        assert!(h.tree.ime_context().is_none());
        h.click(id);
        let ctx = h.tree.ime_context().expect("聚焦后应有 IME 上下文");
        assert!(h.rect(id).contains(ctx.caret_rect.center()), "光标矩形在控件内");
        h.tree.remove(id);
        h.frame();
        assert!(h.tree.ime_context().is_none());
    }

    #[test]
    fn empty_ime_commit_keeps_selection_and_reports_no_change() {
        let (mut h, id) = harness();
        h.tab(); // Tab 聚焦 = 全选
        h.take_actions();
        h.tree.commit(String::new());
        h.frame();
        assert_eq!(text(&h, id), "");
        assert!(h.take::<TextChanged>().is_empty());
        h.type_text("x");
        h.tree.commit(String::new());
        h.frame();
        assert_eq!(text(&h, id), "x");
        assert_eq!(h.take::<TextChanged>().len(), 1, "只有真实输入发一次");
    }

    #[test]
    fn caret_blinks_on_timer_without_continuous_frames() {
        let (mut h, _id) = harness();
        h.tab();
        h.frame();
        assert!(!h.tree.needs_frame(), "聚焦静止时不逐帧重画");
        let lit = h.tree.painted(_id).to_vec();
        h.idle(CARET_BLINK_HALF_PERIOD as f64 + 0.05); // 越过半周期 → 光标熄灭，重画一次
        assert_ne!(h.tree.painted(_id), lit.as_slice());
        assert!(h.tree.next_timer().is_some(), "下一次翻转已排定");
    }

    #[test]
    fn ctrl_a_then_typing_replaces_selection() {
        let (mut h, id) = harness();
        h.tab();
        h.type_text("旧内容");
        let ctrl = Modifiers {
            ctrl: true,
            ..Modifiers::NONE
        };
        h.key_with(Key::Char('a'), ctrl);
        h.type_text("新");
        assert_eq!(text(&h, id), "新");
    }

    #[test]
    fn typing_does_not_relayout_and_passes_insurance_checks() {
        let (mut h, id) = harness();
        let before = h.rect(id);
        h.tab();
        h.type_text("一段很长很长很长很长很长很长很长很长很长很长很长很长的输入内容");
        assert_eq!(h.rect(id), before, "键入不改变布局");
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, Insets::ZERO);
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
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ] {
            let p = std::path::PathBuf::from(p);
            if p.exists() {
                return Some(p);
            }
        }
        None
    }

    fn font_available() -> bool {
        find_font().is_some()
    }

    fn engine() -> TextEngine {
        TextEngine::load(find_font().unwrap()).unwrap()
    }

    fn theme() -> MetroTheme {
        MetroTheme::ether_dark()
    }

    /// 关键回归：单行输入超宽时**必须水平滚动跟随光标**，否则用户看不见自己在打什么。
    /// 旧实现 `ensure_caret_visible()` 只重置闪烁、`scroll` 恒为 0，长文本被省略号截断而
    /// 光标停在右缘 —— 输入体验实际是坏的（2026-09-22 由 sec-a 对照发现）。
    #[test]
    fn long_text_scrolls_to_keep_caret_visible() {
        if !font_available() {
            return;
        }
        let mut tb = MetroTextBox::from_text("Ether Kanesumi 一行很长很长的文本用于触发水平滚动");
        tb.focus();
        let theme = theme();
        let mut scene = Scene::default();
        tb.render(
            &theme,
            &engine(),
            Rect::new(0.0, 0.0, 80.0, 32.0),
            &mut scene,
        );
        assert!(tb.scroll > 0.0, "超宽文本必须滚动，实际 scroll={}", tb.scroll);
        // 滚动不得超过「文本宽 − 视口宽」
        let content_w = tb.content_rect(&theme, tb.body_rect(&theme, Rect::new(0.0, 0.0, 80.0, 32.0))).size.width;
        let text_w = engine().measure(&tb.field.display_text(), theme.typography.body.size);
        assert!(
            tb.scroll <= (text_w - content_w).max(0.0) + 0.01,
            "滚动量不得超出可滚范围"
        );
        // 容器语义：内容区裁剪成对（COMPOSITION.md 强制契约）
        let clips = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::PushClip { .. }))
            .count();
        let pops = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::PopClip))
            .count();
        assert!(clips >= 1, "内容必须被裁到内容区");
        assert_eq!(clips, pops, "PushClip / PopClip 必须成对");
    }

    /// 反向：装得下就不滚动（滚动量 0），避免「无超宽也偏移」的过修。
    #[test]
    fn short_text_does_not_scroll() {
        if !font_available() {
            return;
        }
        let mut tb = MetroTextBox::from_text("Hi");
        tb.focus();
        let mut scene = Scene::default();
        tb.render(
            &theme(),
            &engine(),
            Rect::new(0.0, 0.0, 200.0, 32.0),
            &mut scene,
        );
        assert_eq!(tb.scroll, 0.0, "装得下不得滚动");
    }

    #[test]
    fn typing_via_handle_key() {
        let mut tb = MetroTextBox::new();
        tb.focus();
        for c in ['h', 'i'] {
            tb.handle_key(TextInputKey::Char(c));
        }
        assert_eq!(tb.field.text(), "hi");
        assert_eq!(tb.field.cursor(), 2);
        assert!(tb.handle_key(TextInputKey::Backspace));
        assert_eq!(tb.field.text(), "h");
    }

    #[test]
    fn placeholder_shown_when_empty() {
        if !font_available() {
            return;
        }
        let mut tb = MetroTextBox::with_placeholder("搜索…");
        let mut scene = Scene::default();
        tb.render(
            &theme(),
            &engine(),
            Rect::new(0.0, 0.0, 200.0, 32.0),
            &mut scene,
        );
        let texts: Vec<&String> = scene
            .commands
            .iter()
            .filter_map(|c| match c {
                SceneCommand::Text { content, .. } => Some(content),
                _ => None,
            })
            .collect();
        assert!(
            texts.iter().any(|t| t.as_str() == "搜索…"),
            "空框显示占位文本"
        );
    }

    #[test]
    fn text_hides_placeholder() {
        if !font_available() {
            return;
        }
        let mut tb = MetroTextBox::with_placeholder("搜索…").with_text("Ether");
        let mut scene = Scene::default();
        tb.render(
            &theme(),
            &engine(),
            Rect::new(0.0, 0.0, 200.0, 32.0),
            &mut scene,
        );
        let texts: Vec<String> = scene
            .commands
            .iter()
            .filter_map(|c| match c {
                SceneCommand::Text { content, .. } => Some(content.clone()),
                _ => None,
            })
            .collect();
        assert!(texts.iter().any(|t| t == "Ether"));
        assert!(!texts.iter().any(|t| t == "搜索…"));
    }

    #[test]
    fn focused_renders_caret() {
        if !font_available() {
            return;
        }
        let mut tb = MetroTextBox::new();
        tb.focus();
        tb.update(0.1); // 闪烁相位 < 半周期 → 可见
        let theme = theme();
        let mut scene = Scene::default();
        tb.render(&theme, &engine(), Rect::new(0.0, 0.0, 200.0, 32.0), &mut scene);
        // 光标 = 一个 2px 宽的 FillRect（色为 on_surface × base_medium_high）。
        // 判据取自令牌本身，不再写「> 0.8」这类魔法阈值 —— 令牌改档位时测试会跟着走。
        let caret_alpha = theme.indication.base_medium_high;
        let carets = scene
            .commands
            .iter()
            .filter_map(|c| match c {
                SceneCommand::FillRect { rect, color, .. } => {
                    if rect.size.width == TEXTBOX_CARET_W && (color.a - caret_alpha).abs() < 1e-6 {
                        Some(())
                    } else {
                        None
                    }
                }
                _ => None,
            })
            .count();
        assert_eq!(carets, 1, "聚焦时渲染光标");
    }

    #[test]
    fn caret_blinks_off_after_half_period() {
        let mut tb = MetroTextBox::new();
        tb.focus();
        tb.update(CARET_BLINK_HALF_PERIOD as f64 + 0.1);
        assert!(!tb.caret_visible(), "过半周期光标隐藏");
        tb.update(CARET_BLINK_HALF_PERIOD as f64 + 0.1);
        assert!(tb.caret_visible(), "再半周期光标再现");
    }

    /// 前置图标整体右移内容区（24 px），光标从图标之后开始。
    #[test]
    fn leading_icon_shifts_content_and_caret() {
        if !font_available() {
            return;
        }
        let theme = theme();
        let body = Rect::new(0.0, 0.0, 200.0, 32.0);
        let plain = MetroTextBox::new();
        let with_icon = MetroTextBox::new().with_leading_icon(Some(Icon {
            rgba: std::sync::Arc::from(vec![255u8; 4]),
            width: 1,
            height: 1,
        }));
        let a = plain.content_rect(&theme, body);
        let b = with_icon.content_rect(&theme, body);
        assert!((b.origin.x - a.origin.x - 24.0).abs() < 0.01);
        assert!((b.size.width - (a.size.width - 24.0)).abs() < 0.01);
        let e = engine();
        assert!(with_icon.caret_x(&theme, &e, body) > plain.caret_x(&theme, &e, body));
    }

    #[test]
    fn caret_x_after_content() {
        if !font_available() {
            return;
        }
        let e = engine();
        let th = theme();
        let tb = MetroTextBox::from_text("Ether");
        let body = Rect::new(0.0, 0.0, 200.0, 32.0);
        let empty = MetroTextBox::new();
        let x_empty = empty.caret_x(&th, &e, body);
        let x_text = tb.caret_x(&th, &e, body);
        assert!(x_text > x_empty, "有内容时光标更靠右");
        assert!(
            (x_empty - (1.0 + 10.0)).abs() < 0.1,
            "空框光标 = 边框+左Padding"
        );
    }

    #[test]
    fn place_caret_moves_cursor() {
        if !font_available() {
            return;
        }
        let e = engine();
        let th = theme();
        let mut tb = MetroTextBox::from_text("ab");
        let body = Rect::new(0.0, 0.0, 200.0, 32.0);
        let size = th.typography.body.size;
        let w_a = e.measure("a", size);
        // 点在第 1 字符中部 → 光标 1
        tb.place_caret_at(&th, &e, body, Point::new(11.0 + w_a / 2.0, 16.0));
        assert_eq!(tb.field.cursor(), 1);
        // 点在最左 → 光标 0
        tb.place_caret_at(&th, &e, body, Point::new(5.0, 16.0));
        assert_eq!(tb.field.cursor(), 0);
    }

    #[test]
    fn focus_selects_all() {
        let mut tb = MetroTextBox::from_text("hello");
        tb.focus();
        assert_eq!(tb.field.selection(), Some((0, 5)));
        tb.blur();
        assert_eq!(tb.field.selection(), None, "失焦清除选区");
    }

    #[test]
    fn header_reserves_top() {
        if !font_available() {
            return;
        }
        let tb = MetroTextBox::with_header("用户名");
        let th = theme();
        let rect = Rect::new(0.0, 0.0, 200.0, 60.0);
        let body = tb.body_rect(&th, rect);
        assert!(body.origin.y > 0.0, "Header 占用顶部空间");
    }

    #[test]
    fn disabled_lowers_alpha() {
        if !font_available() {
            return;
        }
        let mut tb = MetroTextBox::from_text("x");
        tb.state = ControlState::Disabled;
        let mut scene = Scene::default();
        tb.render(
            &theme(),
            &engine(),
            Rect::new(0.0, 0.0, 200.0, 32.0),
            &mut scene,
        );
        // 首命令是底色填充，alpha < 1
        let Some(SceneCommand::FillRect { color, .. }) = scene.commands.first() else {
            panic!("首命令应为底色");
        };
        assert!(color.a < 1.0, "禁用降透明度，实际 a={}", color.a);
    }

    #[test]
    fn hit_test_contains() {
        let tb = MetroTextBox::new();
        let rect = Rect::new(0.0, 0.0, 200.0, 32.0);
        assert!(tb.hit_test(rect, Point::new(100.0, 16.0)));
        assert!(!tb.hit_test(rect, Point::new(300.0, 16.0)));
    }

    // ── IME 组合态渲染（阶段 B，参 IME_WIRING_PLAN） ────────────

    #[test]
    fn render_shapes_preedit_in_full_stream_and_underlines() {
        if !font_available() {
            return;
        }
        let mut tb = MetroTextBox::from_text("Ether");
        tb.field.set_cursor(2);
        tb.field.set_preedit("nǐ", Some(0));
        let mut scene = Scene::default();
        tb.render(
            &theme(),
            &engine(),
            Rect::new(0.0, 0.0, 200.0, 32.0),
            &mut scene,
        );
        let texts: Vec<String> = scene
            .commands
            .iter()
            .filter_map(|c| match c {
                SceneCommand::Text { content, .. } => Some(content.clone()),
                _ => None,
            })
            .collect();
        assert!(texts.iter().any(|t| t == "Etnǐher"), "组合态整行塑形");
        // 虚线下划线 = preedit 下的一段 1px FillRect（on_surface 60%）
        let underlines: Vec<&Rect> = scene
            .commands
            .iter()
            .filter_map(|c| match c {
                SceneCommand::FillRect { rect, color, .. }
                    if color.a < 1.0 && rect.size.height == 1.0 =>
                {
                    Some(rect)
                }
                _ => None,
            })
            .collect();
        assert!(!underlines.is_empty(), "preedit 应有虚线下划线");
    }

    #[test]
    fn no_preedit_no_underline() {
        if !font_available() {
            return;
        }
        let mut tb = MetroTextBox::from_text("Ether");
        let mut scene = Scene::default();
        tb.render(
            &theme(),
            &engine(),
            Rect::new(0.0, 0.0, 200.0, 32.0),
            &mut scene,
        );
        let underlines = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::FillRect { rect, .. } if rect.size.height == 1.0))
            .count();
        assert_eq!(underlines, 0, "无组合态不画下划线");
    }

    #[test]
    fn caret_x_shifts_with_preedit_cursor() {
        if !font_available() {
            return;
        }
        let e = engine();
        let th = theme();
        let body = Rect::new(0.0, 0.0, 200.0, 32.0);
        let mut tb = MetroTextBox::from_text("ab");
        tb.field.move_end(false);
        let base = tb.caret_x(&th, &e, body);
        tb.field.set_preedit("cd", Some(1)); // 光标在 c 与 d 之间
        let with_preedit = tb.caret_x(&th, &e, body);
        assert!(with_preedit > base, "组合态光标后移");
        tb.field.set_preedit("cd", Some(2)); // 光标到组合态尾
        let at_end = tb.caret_x(&th, &e, body);
        assert!(at_end > with_preedit, "光标随 preedit_cursor 移动");
    }

    #[test]
    fn rtl_caret_and_click_follow_visual_geometry() {
        if !font_available() {
            return;
        }
        let e = engine();
        let th = theme();
        let body = Rect::new(0.0, 0.0, 200.0, 32.0);
        let content = MetroTextBox::new().content_rect(&th, body);
        let mut tb = MetroTextBox::from_text("אבג");
        tb.field.move_end(false);
        let logical_end = tb.caret_x(&th, &e, body);
        tb.field.move_home(false);
        let logical_start = tb.caret_x(&th, &e, body);
        assert!(logical_end < logical_start, "RTL 逻辑尾应位于视觉左侧");

        tb.place_caret_at(
            &th,
            &e,
            body,
            Point::new(content.origin.x, content.center().y),
        );
        assert_eq!(tb.field.cursor(), 3, "RTL 视觉左缘对应逻辑尾");
    }

    #[test]
    fn caret_rect_absolute_matches_caret() {
        if !font_available() {
            return;
        }
        let e = engine();
        let th = theme();
        let body = Rect::new(0.0, 0.0, 200.0, 32.0);
        let tb = MetroTextBox::from_text("ab");
        let rect = tb.caret_rect_absolute(&th, &e, body);
        // 光标纵向与文字行盒一致（内容区垂直居中），随文字同行移动。
        let line = tb.line_rect(&e, &th, body);
        assert_eq!(rect.origin.x, tb.caret_x(&th, &e, body));
        assert_eq!(rect.origin.y, line.origin.y);
        assert_eq!(rect.size.height, line.size.height);
        assert_eq!(rect.size.width, TEXTBOX_CARET_W);
    }

    #[test]
    fn ime_context_exposes_surrounding_and_rect() {
        if !font_available() {
            return;
        }
        let e = engine();
        let th = theme();
        let body = Rect::new(0.0, 0.0, 200.0, 32.0);
        let mut tb = MetroTextBox::from_text("你好世界");
        tb.field.set_cursor(2);
        let ctx = tb.ime_context(&th, &e, body);
        assert_eq!(ctx.surrounding_before, "你好");
        assert_eq!(ctx.surrounding_after, "世界");
        assert_eq!(ctx.cursor_byte, 6, "你好 = 6 字节");
        assert_eq!(ctx.anchor_byte, 6, "无选区 anchor = cursor");
        assert_eq!(ctx.caret_rect, tb.caret_rect_absolute(&th, &e, body));
        assert_eq!(ctx.content_hint, crate::ime::ImeContentHint::Normal);
    }

    // ── 垂直居中与共用基线（2026-10-11 k-textbox-vcenter）────────────────────────

    /// 行框中心 = 边框内侧矩形中心（差 < 0.01 逻辑 px）；行盒高 = 样式 line_height。
    /// 参裁定 §145（契约：行盒中心 = 内侧矩形中心，非内容区中心）。
    #[test]
    fn line_box_centers_in_inner_rect() {
        if !font_available() {
            return;
        }
        let th = theme();
        let e = engine();
        let body = Rect::new(0.0, 0.0, 200.0, 35.0);
        for tb in [
            MetroTextBox::new(),
            MetroTextBox::from_text("Hgjpqy 中文汉字"),
            MetroTextBox::with_header("标题"),
        ] {
            let b = tb.border_thickness();
            let inner = text_input_inner_rect(body, b);
            let line = tb.line_rect(&e, &th, body);
            let ink_mid = line.origin.y + e.optical_center(th.typography.body);
            assert!(
                (ink_mid - inner.center().y).abs() <= 0.5,
                "墨迹中线 {ink_mid} 应贴内侧矩形中心 {}",
                inner.center().y
            );
            assert_eq!(line.size.height, th.typography.body.line_height);
            assert_eq!(line.origin.x, inner.origin.x + TEXT_INPUT_PAD_L);
        }
    }

    /// 光标 / 选区 / 预编辑下划线与文字同一行盒基准（一起移动）。
    #[test]
    fn caret_selection_underline_share_text_line() {
        if !font_available() {
            return;
        }
        let e = engine();
        let th = theme();
        let body = Rect::new(0.0, 0.0, 240.0, 35.0);
        let mut tb = MetroTextBox::from_text("Ether");
        tb.focus(); // 全选
        tb.field.set_preedit("nǐ", Some(0));
        let mut scene = Scene::default();
        tb.render(&th, &e, body, &mut scene);

        let line = tb.line_rect(&e, &th, body);
        let baseline = line.origin.y + e.ascent(th.typography.body.size);

        // 文字行盒矩形（首个 Text 命令）。
        let text_rect = scene
            .commands
            .iter()
            .find_map(|c| match c {
                SceneCommand::Text { rect, .. } => Some(*rect),
                _ => None,
            })
            .expect("应有文本命令");
        assert_eq!(text_rect.origin.y, line.origin.y, "文字在行盒顶部");
        assert_eq!(text_rect.size.height, line.size.height);

        // 光标（宽 = TEXTBOX_CARET_W）。
        let carets: Vec<Rect> = scene
            .commands
            .iter()
            .filter_map(|c| match c {
                SceneCommand::FillRect { rect, .. } if rect.size.width == TEXTBOX_CARET_W => {
                    Some(*rect)
                }
                _ => None,
            })
            .collect();
        assert_eq!(carets.len(), 1, "聚焦时恰好一个光标");
        assert_eq!(carets[0].origin.y, line.origin.y, "光标贴行盒顶");
        assert_eq!(carets[0].size.height, line.size.height, "光标跨整行盒");

        // 选区高亮（色 = text_selection_tint）。
        let sel_tint = th.colors.text_selection_tint;
        let sels: Vec<Rect> = scene
            .commands
            .iter()
            .filter_map(|c| match c {
                SceneCommand::FillRect { rect, color, .. } if *color == sel_tint => Some(*rect),
                _ => None,
            })
            .collect();
        assert!(!sels.is_empty(), "全选应有选区高亮");
        for s in &sels {
            assert_eq!(s.origin.y, line.origin.y, "选区贴行盒顶");
            assert_eq!(s.size.height, line.size.height, "选区跨整行盒");
        }

        // 预编辑虚线下划线（高 1px）：基线下方 2px。
        let underlines: Vec<Rect> = scene
            .commands
            .iter()
            .filter_map(|c| match c {
                SceneCommand::FillRect { rect, .. } if rect.size.height == 1.0 => Some(*rect),
                _ => None,
            })
            .collect();
        assert!(!underlines.is_empty(), "组合态应有下划线");
        for u in &underlines {
            assert!(
                (u.origin.y - (baseline + 2.0)).abs() < 0.05,
                "下划线在基线下方 2px：{} vs {}",
                u.origin.y,
                baseline + 2.0
            );
        }
    }

    /// 删除按钮图标位图优先于字体字形（`window-close.svg` 接线）。
    #[test]
    fn delete_button_uses_icon_bitmap_when_set() {
        if !font_available() {
            return;
        }
        let e = engine();
        let th = theme();
        let mut tb = MetroTextBox::from_text("Ether");
        tb.focus();
        tb.show_delete = true;
        // 1×1 不透明占位图标：仅验证走 `SceneCommand::Image` 而非 Text 字形。
        let icon = kanesumi_canvas::Icon {
            rgba: std::sync::Arc::from(vec![255u8, 255, 255, 255].into_boxed_slice()),
            width: 1,
            height: 1,
        };
        tb.set_delete_icon(Some(icon));
        let mut scene = Scene::default();
        tb.render(&th, &e, Rect::new(0.0, 0.0, 200.0, 35.0), &mut scene);
        let images = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::Image { .. }))
            .count();
        assert_eq!(images, 1, "有图标时删除按钮走 Image 路径");
        let glyph_x = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::Text { content, .. } if content == "✕"))
            .count();
        assert_eq!(glyph_x, 0, "不再画 ✕ 字体字形");
    }

    /// 未注入图标时，删除键画的是 L0 图形层的关闭叉（不是字体字形）。
    #[test]
    fn delete_button_falls_back_to_glyph_layer() {
        if !font_available() {
            return;
        }
        let e = engine();
        let th = theme();
        let mut tb = MetroTextBox::from_text("Ether");
        tb.focus();
        tb.show_delete = true;
        let mut scene = Scene::default();
        tb.render(&th, &e, Rect::new(0.0, 0.0, 200.0, 35.0), &mut scene);

        let images: Vec<_> = scene
            .commands
            .iter()
            .filter_map(|c| match c {
                SceneCommand::Image { rect, tint, .. } => Some((*rect, *tint)),
                _ => None,
            })
            .collect();
        assert_eq!(images.len(), 1, "删除键恰好一张位图");
        let (rect, tint) = images[0];
        assert_eq!(rect.size.width, ICON_16, "16 pt 落格");
        assert!(tint.is_some(), "按前景色染色（不是原色贴图）");
        assert!(
            !scene
                .commands
                .iter()
                .any(|c| matches!(c, SceneCommand::Text { content, .. } if content == "✕")),
            "不许再写字体字形 ✕"
        );
    }

    /// tp-g2b：高对比五态取色（TextControl L2604–2622；取证 §3.2 R2/R4/R8/R9）。
    /// 静止 ButtonFace/ButtonText/边 ButtonText；悬停与按下边 Highlight、字不变；
    /// 聚焦（「选中」位）= 边 Highlight + ButtonText/ButtonFace 焦点环；禁用字边 GrayText。
    #[test]
    fn high_contrast_five_states_match_canon() {
        if !font_available() {
            return;
        }
        use kanesumi_core::HighContrastPalette;
        let p = HighContrastPalette::HC_BLACK;
        let theme = MetroTheme::high_contrast(p);
        let engine = engine();
        let rect = Rect::new(0.0, 0.0, 200.0, 32.0);

        let render = |state: ControlState, focused: bool| {
            let mut tb = MetroTextBox::from_text("Ether");
            tb.state = state;
            tb.focused = focused;
            let mut scene = Scene::default();
            tb.render(&theme, &engine, rect, &mut scene);
            let fills: Vec<_> = scene.commands.iter().filter_map(|c| match c {
                SceneCommand::FillRect { color, rect, .. } if rect.size.width > 100.0 => Some(*color),
                _ => None,
            }).collect();
            let strokes: Vec<_> = scene.commands.iter().filter_map(|c| match c {
                SceneCommand::StrokeRect { color, .. } => Some(*color),
                _ => None,
            }).collect();
            let texts: Vec<_> = scene.commands.iter().filter_map(|c| match c {
                SceneCommand::Text { color, .. } => Some(*color),
                _ => None,
            }).collect();
            (fills, strokes, texts)
        };

        let (fills, strokes, texts) = render(ControlState::Normal, false);
        assert!(fills.contains(&p.button_face), "底 = ButtonFace");
        assert_eq!(texts, vec![p.button_text], "字 = ButtonText");
        assert!(strokes.contains(&p.button_text), "静止边 = ButtonText");

        for state in [ControlState::Hovered, ControlState::Pressed] {
            let (_, strokes, texts) = render(state, false);
            assert!(strokes.contains(&p.highlight), "{state:?} 边 = Highlight");
            assert_eq!(texts, vec![p.button_text], "{state:?} 字不变（甲族只换边）");
        }

        let (_, strokes, _) = render(ControlState::Normal, true);
        assert!(strokes.contains(&p.highlight), "聚焦边 = Highlight");
        assert!(strokes.contains(&p.button_text) && strokes.contains(&p.button_face), "焦点环外 ButtonText 内 ButtonFace");

        let (_, strokes, texts) = render(ControlState::Disabled, false);
        assert_eq!(texts, vec![p.gray_text], "禁用字 = GrayText");
        assert!(strokes.contains(&p.gray_text), "禁用边 = GrayText");
    }
}
