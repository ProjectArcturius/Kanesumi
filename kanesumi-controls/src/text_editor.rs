// MetroTextEditor —— 多行文本编辑框（P2 / A7）。
//
// 与 MetroTextBox 共用 TextField 的字符级编辑核心（光标 / 选区 / 撤销 / IME / 簇边界），
// 本控件只补多行特有的部分：按宽度自动换行、纵向滚动、上下键 / 行首行尾、
// 回车插入换行、鼠标点选与拖动选区。
//
// 排版复用 `TextEngine::layout`（UAX #14 换行 + 逐簇光标坐标）；这里按段落切分后
// 把每条视觉行的局部字节偏移换算成全局字符下标，编辑核心始终用字符下标（CJK 安全）。
//
// 已知边界（MVP）：不支持富文本；横向不滚动（一律换行）；IE/IME 组合态按覆盖层绘制。

use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::CornerRadius;
use kanesumi_core::{MetroTheme, Point, Rect, TextStyle};
use kanesumi_element::{
    AccessInfo, AccessRole, Event, EventCtx, Key, MeasureCtx, PaintCtx, PointerButton, UpdateCtx,
    Widget,
};

use crate::spellcheck::{SpellCheck, SpellChecker, SpellIssue, SpellUnavailable};
use crate::state::{ControlState, control_state};
use crate::text_box::{CARET_BLINK_HALF_PERIOD, TextChanged};
use crate::text_field::{TextInputKey, TextField};

/// 编辑框最小高度（三行正文）。取值统一引用 `kanesumi_core::sizes`。
pub const TEXT_EDITOR_MIN_HEIGHT: f32 = kanesumi_core::sizes::TEXT_EDITOR_MIN_HEIGHT;
/// 内容内边距（左右 / 上下）。
pub const TEXT_EDITOR_PAD_X: f32 = kanesumi_core::sizes::TEXT_EDITOR_PAD_X;
pub const TEXT_EDITOR_PAD_Y: f32 = kanesumi_core::sizes::TEXT_EDITOR_PAD_Y;
/// 滚动条宽。
const SCROLLBAR_W: f32 = kanesumi_core::sizes::TEXT_EDITOR_SCROLLBAR_W;

/// 一条视觉行（软换行或显式换行切出的行）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct EditorLine {
    /// 该行实际绘制的文本（软换行时末尾空白可能被裁掉）。
    pub text: String,
    /// 全局字符下标（含）。
    pub start: usize,
    /// 全局字符下标（不含）。
    pub end: usize,
    /// 塑形宽度。
    pub width: f32,
    /// 段落序号（显式 `\n` 分隔）。
    pub para: usize,
    /// 该行每个字符边界的 x（长度 = end-start+1）。
    caret_x: Vec<f32>,
}

impl EditorLine {
    /// 行内字符下标（相对 start）的光标 x。
    pub fn caret_x_at(&self, index: usize) -> f32 {
        self.caret_x
            .get(index)
            .copied()
            .or_else(|| self.caret_x.last().copied())
            .unwrap_or(0.0)
    }

    fn char_at_x(&self, x: f32) -> usize {
        let mut best = 0;
        let mut dist = f32::INFINITY;
        for (i, &cx) in self.caret_x.iter().enumerate() {
            let d = (x - cx).abs();
            if d <= dist {
                dist = d;
                best = i;
            }
        }
        best
    }
}

/// 多行排版结果。
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct EditorLayout {
    pub lines: Vec<EditorLine>,
    pub line_height: f32,
}

impl EditorLayout {
    pub fn content_height(&self) -> f32 {
        self.lines.len() as f32 * self.line_height
    }

    /// 从文本构建：按 `\n` 分段，每段再按宽度软换行。
    pub fn build(engine: &TextEngine, text: &str, size: f32, width: f32, line_height: f32) -> Self {
        let chars: Vec<char> = text.chars().collect();
        let mut lines = Vec::new();
        let mut para_start = 0usize;
        let mut para = 0usize;
        loop {
            let para_end = chars[para_start..]
                .iter()
                .position(|&c| c == '\n')
                .map(|i| para_start + i)
                .unwrap_or(chars.len());
            let para_text: String = chars[para_start..para_end].iter().collect();
            let visual = if para_text.is_empty() {
                Vec::new()
            } else {
                engine.layout(&para_text, size, width.max(1.0))
            };
            if visual.is_empty() {
                lines.push(EditorLine {
                    text: String::new(),
                    start: para_start,
                    end: para_start,
                    width: 0.0,
                    para,
                    caret_x: vec![0.0],
                });
            } else {
                let mut search = 0usize;
                for line in visual {
                    let found = para_text[search..]
                        .find(&line.content)
                        .map(|i| search + i)
                        .or_else(|| para_text.find(&line.content))
                        .unwrap_or(search);
                    let start_byte = found;
                    let end_byte = start_byte + line.content.len();
                    let cs = para_start + byte_to_char(&para_text, start_byte);
                    let ce = para_start + byte_to_char(&para_text, end_byte);
                    let mut caret_x = Vec::with_capacity(ce.saturating_sub(cs) + 1);
                    for c in cs..=ce {
                        let b = char_to_byte(&para_text, c.saturating_sub(cs));
                        caret_x.push(line.caret_x(b));
                    }
                    lines.push(EditorLine {
                        text: line.content,
                        start: cs,
                        end: ce,
                        width: line.width,
                        para,
                        caret_x,
                    });
                    search = end_byte;
                }
            }
            if para_end >= chars.len() {
                break;
            }
            para_start = para_end + 1;
            para += 1;
        }
        Self {
            lines,
            line_height,
        }
    }

    /// 光标所在的视觉行。显式换行处归下一行；软换行处留在本行尾。
    pub fn line_of(&self, cursor: usize, chars: &[char]) -> usize {
        if self.lines.is_empty() {
            return 0;
        }
        for (i, line) in self.lines.iter().enumerate() {
            if cursor < line.end {
                return i;
            }
            if cursor == line.end {
                if let Some(next) = self.lines.get(i + 1)
                    && next.start == cursor
                    && cursor > 0
                    && chars.get(cursor - 1) == Some(&'\n')
                {
                    return i + 1;
                }
                return i;
            }
        }
        self.lines.len() - 1
    }

    /// 光标 (行, 行内 x)。
    pub fn caret_xy(&self, cursor: usize, chars: &[char]) -> (usize, f32) {
        let i = self.line_of(cursor, chars);
        let line = &self.lines[i];
        let local = cursor.saturating_sub(line.start);
        (i, line.caret_x_at(local))
    }

    /// 命中：行内 x → 全局字符下标。
    pub fn hit(&self, line: usize, x: f32) -> usize {
        let line = &self.lines[line.min(self.lines.len().saturating_sub(1))];
        line.start + line.char_at_x(x)
    }

    /// 行首 / 行尾（视觉行）。
    pub fn line_bounds(&self, cursor: usize, chars: &[char]) -> (usize, usize) {
        let i = self.line_of(cursor, chars);
        let line = &self.lines[i];
        (line.start, line.end)
    }

    /// 上下移动：保持列位，跨视觉行。
    pub fn move_vertical(&self, cursor: usize, delta: isize, chars: &[char]) -> usize {
        if self.lines.is_empty() {
            return 0;
        }
        let i = self.line_of(cursor, chars);
        let x = self.caret_xy(cursor, chars).1;
        let target = if delta < 0 {
            i.saturating_sub(delta.unsigned_abs())
        } else {
            (i + delta as usize).min(self.lines.len() - 1)
        };
        if target == i {
            return cursor;
        }
        self.hit(target, x)
    }
}

fn byte_to_char(s: &str, byte: usize) -> usize {
    s[..byte.min(s.len())].chars().count()
}

fn char_to_byte(s: &str, char_index: usize) -> usize {
    s.char_indices()
        .nth(char_index)
        .map(|(b, _)| b)
        .unwrap_or(s.len())
}

/// 多行编辑框。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MetroTextEditor {
    pub field: TextField,
    pub placeholder: String,
    pub focused: bool,
    pub state: ControlState,
    /// 垂直滚动偏移（逻辑 px）。
    pub scroll: f32,
    layout: EditorLayout,
    layout_width: f32,
    layout_size: f32,
    layout_dirty: bool,
    blink_phase: f64,
    dragging: bool,
    /// 上一次绘制的内容区高（键盘编辑后把光标滚入可见用）。
    viewport_h: f32,
    /// 拼写检查（默认关；关时不建会话、零开销）。参 `spellcheck.rs`。
    spellcheck: SpellCheck,
}

impl Default for MetroTextEditor {
    fn default() -> Self {
        Self {
            field: TextField::new(),
            placeholder: String::new(),
            focused: false,
            state: ControlState::Normal,
            scroll: 0.0,
            layout: EditorLayout::default(),
            layout_width: -1.0,
            layout_size: -1.0,
            layout_dirty: true,
            blink_phase: 0.0,
            dragging: false,
            viewport_h: 0.0,
            spellcheck: SpellCheck::default(),
        }
    }
}

impl MetroTextEditor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.field = TextField::with_text(text);
        self.layout_dirty = true;
        self
    }

    pub fn text(&self) -> String {
        self.field.text()
    }

    pub fn set_text(&mut self, text: impl Into<String>) {
        self.field.set_text(text);
        self.layout_dirty = true;
    }

    /// 链式开关拼写检查（默认关）。开启后错词区间画主题错误色下划线。
    pub fn with_spellcheck(mut self, enabled: bool) -> Self {
        self.spellcheck.set_enabled(enabled);
        self
    }

    /// 链式注入自带词典（同时启用拼写检查）。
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

    pub fn focus(&mut self) {
        self.focused = true;
        self.reset_blink();
    }

    pub fn blur(&mut self) {
        self.focused = false;
        self.field.clear_preedit();
        self.dragging = false;
    }

    /// 推进光标闪烁与拼写去抖。返回 true = 需要重绘。
    pub fn update(&mut self, dt: f64) -> bool {
        let text = self.field.text();
        let spell_changed = self.spellcheck.tick(&text, dt);
        spell_changed || self.update_blink(dt)
    }

    /// 只推进光标闪烁。返回 true = 可见性翻转。
    fn update_blink(&mut self, dt: f64) -> bool {
        let before = self.caret_visible();
        self.blink_phase += dt;
        self.caret_visible() != before
    }

    /// 距离下一次光标闪烁翻转的秒数（宿主 `next_wake_hint` 用）。
    pub fn next_blink_secs(&self) -> f64 {
        let half = CARET_BLINK_HALF_PERIOD as f64;
        (half - self.blink_phase % half).max(0.01)
    }

    /// 指针按下：聚焦并把光标放到点击处。
    pub fn pointer_down(
        &mut self,
        rect: Rect,
        theme: &MetroTheme,
        engine: &TextEngine,
        point: Point,
    ) {
        let style = Self::style(theme);
        let inner = Self::body_rect(theme, rect);
        self.ensure_layout(engine, inner.size.width, style.size, style.line_height);
        self.focus();
        self.place_caret_at(rect, point, false);
        self.dragging = true;
    }

    /// 指针拖动：扩选区（未按下时无操作）。
    pub fn pointer_move(&mut self, rect: Rect, point: Point) {
        if self.dragging {
            self.place_caret_at(rect, point, true);
        }
    }

    pub fn pointer_up(&mut self) {
        self.dragging = false;
    }

    pub fn is_dragging(&self) -> bool {
        self.dragging
    }

    /// 宿主在布局后告知正文视口高（键盘编辑后把光标滚入可见）。
    pub fn set_viewport_height(&mut self, h: f32) {
        self.viewport_h = h.max(0.0);
        self.clamp_scroll();
    }

    /// 外部改过 `field`（撤销 / 粘贴 / 全选）后调用：重排 + 光标滚入可见。
    pub fn after_edit(&mut self) {
        self.layout_dirty = true;
        self.reset_blink();
        self.ensure_caret_visible();
    }

    /// 滚轮：纵向滚动（内容不足时不动）。
    pub fn scroll_by(&mut self, dy: f32) {
        self.scroll += dy;
        self.clamp_scroll();
    }

    pub fn caret_visible(&self) -> bool {
        let half = CARET_BLINK_HALF_PERIOD as f64;
        (self.blink_phase % (half * 2.0)) < half
    }

    fn reset_blink(&mut self) {
        self.blink_phase = 0.0;
    }

    /// 正文样式。
    pub fn style(theme: &MetroTheme) -> TextStyle {
        theme.typography.body
    }

    /// 控件外框内的正文区。
    pub fn body_rect(theme: &MetroTheme, rect: Rect) -> Rect {
        let _ = theme;
        Rect::new(
            rect.origin.x + 1.0 + TEXT_EDITOR_PAD_X,
            rect.origin.y + 1.0 + TEXT_EDITOR_PAD_Y,
            (rect.size.width - 2.0 - TEXT_EDITOR_PAD_X - SCROLLBAR_W - 6.0).max(0.0),
            (rect.size.height - 2.0 - TEXT_EDITOR_PAD_Y * 2.0).max(0.0),
        )
    }

    /// 重新排版（文本 / 宽度 / 字号变化时）。
    pub fn ensure_layout(&mut self, engine: &TextEngine, width: f32, size: f32, line_height: f32) {
        if !self.layout_dirty
            && (self.layout_width - width).abs() < 0.01
            && (self.layout_size - size).abs() < 0.001
        {
            return;
        }
        let text = self.field.text();
        self.layout = EditorLayout::build(engine, &text, size, width, line_height);
        self.layout_width = width;
        self.layout_size = size;
        self.layout_dirty = false;
    }

    pub fn layout(&self) -> &EditorLayout {
        &self.layout
    }

    /// 键盘编辑。`select` = Shift 按下（扩选区）。
    pub fn handle_key(&mut self, key: TextInputKey, select: bool) -> bool {
        let chars: Vec<char> = self.field.text().chars().collect();
        let changed = match key {
            TextInputKey::Char(c) => {
                if c == '\n' {
                    self.field.insert_char('\n')
                } else {
                    self.field.insert_char(c)
                }
            }
            TextInputKey::Enter => self.field.insert_char('\n'),
            TextInputKey::Backspace => self.field.backspace(),
            TextInputKey::Delete => self.field.delete(),
            TextInputKey::Left => {
                self.field.move_left(select);
                true
            }
            TextInputKey::Right => {
                self.field.move_right(select);
                true
            }
            TextInputKey::Up => {
                let pos = self.layout.move_vertical(self.field.cursor(), -1, &chars);
                self.set_cursor(pos, select);
                true
            }
            TextInputKey::Down => {
                let pos = self.layout.move_vertical(self.field.cursor(), 1, &chars);
                self.set_cursor(pos, select);
                true
            }
            TextInputKey::Home => {
                let (start, _) = self.layout.line_bounds(self.field.cursor(), &chars);
                self.set_cursor(start, select);
                true
            }
            TextInputKey::End => {
                let (_, end) = self.layout.line_bounds(self.field.cursor(), &chars);
                self.set_cursor(end, select);
                true
            }
            TextInputKey::Escape => {
                self.field.anchor().is_some()
                    || {
                        self.field.clear_preedit();
                        false
                    }
            }
            TextInputKey::Tab => false,
        };
        if changed {
            self.layout_dirty = true;
            self.reset_blink();
            self.ensure_caret_visible();
        }
        changed
    }

    fn set_cursor(&mut self, pos: usize, select: bool) {
        if select {
            self.field.drag_caret(pos);
        } else {
            self.field.place_caret(pos);
        }
    }

    /// 点击 / 拖动定位：`pos` 为控件本地坐标。
    pub fn place_caret_at(&mut self, rect: Rect, point: Point, drag: bool) -> bool {
        if self.layout.lines.is_empty() {
            return false;
        }
        let theme_style = self.layout.line_height.max(1.0);
        let body = Rect::new(
            rect.origin.x + 1.0 + TEXT_EDITOR_PAD_X,
            rect.origin.y + 1.0 + TEXT_EDITOR_PAD_Y,
            (rect.size.width - 2.0 - TEXT_EDITOR_PAD_X - SCROLLBAR_W - 6.0).max(0.0),
            (rect.size.height - 2.0 - TEXT_EDITOR_PAD_Y * 2.0).max(0.0),
        );
        let y = point.y - body.origin.y + self.scroll;
        let line = (y / theme_style).floor().max(0.0) as usize;
        let line = line.min(self.layout.lines.len() - 1);
        let x = (point.x - body.origin.x).max(0.0);
        let pos = self.layout.hit(line, x);
        if drag {
            self.field.drag_caret(pos);
        } else {
            self.field.place_caret(pos);
        }
        self.reset_blink();
        true
    }

    /// 内容高超出视口时，把光标滚入可见。
    pub fn ensure_caret_visible(&mut self) {
        if self.layout.lines.is_empty() || self.viewport_h <= 0.0 {
            return;
        }
        let chars: Vec<char> = self.field.text().chars().collect();
        let (line, _) = self.layout.caret_xy(self.field.cursor(), &chars);
        let y = line as f32 * self.layout.line_height;
        if y < self.scroll {
            self.scroll = y;
        } else if y + self.layout.line_height > self.scroll + self.viewport_h {
            self.scroll = y + self.layout.line_height - self.viewport_h;
        }
        self.clamp_scroll();
    }

    fn clamp_scroll(&mut self) {
        let max = (self.layout.content_height() - self.viewport_h).max(0.0);
        self.scroll = self.scroll.clamp(0.0, max);
    }

    /// 渲染。调用前须 `ensure_layout`。
    pub fn render(&self, theme: &MetroTheme, engine: &TextEngine, rect: Rect, scene: &mut Scene) {
        let colors = &theme.colors;
        let style = Self::style(theme);
        let corner = theme.tokens.corner_radius;
        let body = Rect::new(
            rect.origin.x + 1.0,
            rect.origin.y + 1.0,
            (rect.size.width - 2.0).max(0.0),
            (rect.size.height - 2.0).max(0.0),
        );
        scene.fill_rounded_rect(colors.surface, body, corner);
        let border = if self.focused {
            (colors.primary, 2.0)
        } else {
            (colors.divider, 1.0)
        };
        scene.stroke_rounded_rect(border.0, rect, border.1, corner);

        let inner = Rect::new(
            body.origin.x + TEXT_EDITOR_PAD_X,
            body.origin.y + TEXT_EDITOR_PAD_Y,
            (body.size.width - TEXT_EDITOR_PAD_X - SCROLLBAR_W - 6.0).max(0.0),
            (body.size.height - TEXT_EDITOR_PAD_Y * 2.0).max(0.0),
        );
        scene.push_clip(inner);

        if self.field.text().is_empty() && !self.placeholder.is_empty() {
            scene.text(
                self.placeholder.clone(),
                Rect::new(inner.origin.x, inner.origin.y, inner.size.width, style.line_height),
                colors.on_surface_variant,
                style,
                TextAlign::Left,
            );
        }

        for (i, line) in self.layout.lines.iter().enumerate() {
            let y = inner.origin.y + i as f32 * self.layout.line_height - self.scroll;
            if y + self.layout.line_height < inner.origin.y || y > inner.bottom() {
                continue;
            }
            // 选区
            if let Some((lo, hi)) = self.field.selection()
                && lo < line.end
                && hi > line.start
            {
                let a = lo.max(line.start) - line.start;
                let b = hi.min(line.end) - line.start;
                let x0 = inner.origin.x + line.caret_x_at(a);
                let x1 = inner.origin.x + line.caret_x_at(b);
                scene.fill_rect(
                    colors.selection_tint.with_alpha(colors.selection_tint.a * 0.6),
                    Rect::new(x0.min(x1), y, (x1 - x0).abs(), self.layout.line_height),
                );
            }
            if !line.text.is_empty() {
                scene.text(
                    line.text.clone(),
                    Rect::new(inner.origin.x, y, inner.size.width, self.layout.line_height),
                    colors.on_surface,
                    style,
                    TextAlign::Left,
                );
            }
            // 拼写错误下划线：颜色走主题错误色令牌，几何按本视觉行的字符边界取。
            if self.spellcheck.enabled() && !self.field.has_preedit() {
                let critical = theme.status.critical;
                let uy = y + engine.ascent(style.size) + 2.0;
                // 区间按起点有序：先跳过整段在本行之前的，遇到起点越界即停。
                let issues = self.spellcheck.issues();
                let first = issues.partition_point(|issue| issue.end <= line.start);
                for issue in &issues[first..] {
                    if issue.start >= line.end {
                        break;
                    }
                    let a = issue.start.max(line.start) - line.start;
                    let b = issue.end.min(line.end) - line.start;
                    let x0 = inner.origin.x + line.caret_x_at(a);
                    let x1 = inner.origin.x + line.caret_x_at(b);
                    if (x1 - x0).abs() > 0.0 {
                        scene.fill_rect(
                            critical,
                            Rect::new(x0.min(x1), uy, (x1 - x0).abs().max(1.0), 1.0),
                        );
                    }
                }
            }
        }

        // 光标
        if self.focused && self.caret_visible() {
            let chars: Vec<char> = self.field.text().chars().collect();
            let (line, x) = self.layout.caret_xy(self.field.cursor(), &chars);
            let y = inner.origin.y + line as f32 * self.layout.line_height - self.scroll;
            if y + self.layout.line_height >= inner.origin.y && y <= inner.bottom() {
                scene.fill_rect(
                    colors.on_surface,
                    Rect::new(
                        inner.origin.x + x,
                        y,
                        1.0,
                        self.layout.line_height.min(inner.size.height.max(1.0)),
                    ),
                );
            }
            // IME 组合态：覆盖在光标处，带下划线。
            let preedit = self.field.preedit_display();
            if !preedit.is_empty() {
                let px = inner.origin.x + x;
                scene.text(
                    preedit.clone(),
                    Rect::new(px, y, (inner.right() - px).max(0.0), self.layout.line_height),
                    colors.on_surface,
                    style,
                    TextAlign::Left,
                );
                let w = engine.measure(&preedit, style.size);
                scene.fill_rect(
                    colors.primary,
                    Rect::new(px, y + style.line_height - 2.0, w.max(1.0), 1.0),
                );
            }
        }

        scene.pop_clip();

        // 滚动条
        let content = self.layout.content_height();
        if content > inner.size.height && inner.size.height > 0.0 {
            let track = Rect::new(
                inner.right() + 3.0,
                inner.origin.y,
                SCROLLBAR_W,
                inner.size.height,
            );
            scene.fill_rect(colors.surface_variant, track);
            let ratio = (inner.size.height / content).clamp(0.0, 1.0);
            let thumb_h = (track.size.height * ratio).max(16.0);
            let max_scroll = (content - inner.size.height).max(1.0);
            let t = (self.scroll / max_scroll).clamp(0.0, 1.0);
            let y = track.origin.y + (track.size.height - thumb_h) * t;
            scene.fill_rounded_rect(
                colors.on_surface_variant.with_alpha(theme.indication.base_medium),
                Rect::new(track.origin.x, y, SCROLLBAR_W, thumb_h),
                CornerRadius::Capsule,
            );
        }
    }

    /// IME 上下文（光标矩形 + 周边文本）。
    pub fn ime_context(&self, rect: Rect, theme: &MetroTheme, engine: &TextEngine) -> kanesumi_element::ImeContext {
        let style = Self::style(theme);
        let inner = Self::body_rect(theme, rect);
        let chars: Vec<char> = self.field.text().chars().collect();
        let (line, x) = self.layout.caret_xy(self.field.cursor(), &chars);
        let y = inner.origin.y + line as f32 * style.line_height - self.scroll;
        let (before, after, cursor_byte, anchor_byte) = self.field.surrounding_text(1000);
        let _ = engine;
        kanesumi_element::ImeContext::new(before, after, cursor_byte as u32, anchor_byte as u32, Rect::new(inner.origin.x + x, y, 1.0, style.line_height), kanesumi_element::ImeContentHint::Normal)
    }
}

// ── 元素树接入 ────────────────────────────────────────────────────────────────

impl MetroTextEditor {
    fn event_impl(&mut self, ctx: &mut EventCtx, event: &Event) {
        match event {
            Event::PointerDown {
                pos,
                button: PointerButton::Middle,
                ..
            } => {
                // Linux 惯例：中键粘贴主选区（插到点击处）。
                if let Some(text) = ctx.primary_text()
                    && !text.is_empty()
                {
                    let engine = ctx.engine().cloned();
                    if let Some(engine) = engine {
                        let theme = *ctx.theme();
                        let style = Self::style(&theme);
                        let inner = Self::body_rect(&theme, ctx.rect());
                        self.ensure_layout(&engine, inner.size.width, style.size, style.line_height);
                        self.place_caret_at(ctx.rect(), *pos, false);
                        if self.field.insert_str(&text) {
                            self.layout_dirty = true;
                            ctx.emit(TextChanged(self.field.text()));
                        }
                        self.mark_typed_invalidated(ctx);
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
                self.blur();
                ctx.invalidate_paint();
            }
            Event::PointerDown {
                pos,
                button: PointerButton::Left,
                ..
            } => {
                self.focus();
                let engine = ctx.engine().cloned();
                if let Some(engine) = engine {
                    let theme = *ctx.theme();
                    let style = Self::style(&theme);
                    let inner = Self::body_rect(&theme, ctx.rect());
                    self.ensure_layout(&engine, inner.size.width, style.size, style.line_height);
                    self.place_caret_at(ctx.rect(), *pos, false);
                    self.dragging = true;
                    self.mark_typed_invalidated(ctx);
                }
                ctx.set_handled();
            }
            Event::PointerMove { pos } if self.dragging => {
                self.place_caret_at(ctx.rect(), *pos, true);
                ctx.invalidate_paint();
            }
            Event::PointerUp { .. } => {
                self.dragging = false;
            }
            Event::Scroll { dy, .. } if self.layout.content_height() > self.viewport_h => {
                self.scroll += *dy;
                self.clamp_scroll();
                ctx.invalidate_paint();
                ctx.set_handled();
            }
            Event::KeyDown { key, modifiers, .. } => {
                if matches!(key, Key::Tab) {
                    return;
                }
                if modifiers.ctrl {
                    match key {
                        Key::Char('a' | 'A') => {
                            self.field.select_all();
                            self.reset_blink();
                            ctx.invalidate_paint();
                            ctx.set_handled();
                            return;
                        }
                        Key::Char('z' | 'Z') => {
                            let before = self.field.text();
                            if self.field.undo() {
                                self.layout_dirty = true;
                            }
                            self.reset_blink();
                            if self.field.text() != before {
                                ctx.emit(TextChanged(self.field.text()));
                            }
                            ctx.invalidate_paint();
                            ctx.set_handled();
                            return;
                        }
                        Key::Home => {
                            self.field.place_caret(0);
                            self.ensure_caret_visible();
                            ctx.invalidate_paint();
                            ctx.set_handled();
                            return;
                        }
                        Key::End => {
                            let len = self.field.len();
                            self.field.place_caret(len);
                            self.ensure_caret_visible();
                            ctx.invalidate_paint();
                            ctx.set_handled();
                            return;
                        }
                        // 与 MetroTextBox 同一份剪贴板契约（旧 App 层行为下沉到控件）。
                        Key::Char('c' | 'C') => {
                            let text = self.field.selected_text();
                            if !text.is_empty() {
                                ctx.emit(kanesumi_element::ClipboardWrite(text));
                            }
                            self.reset_blink();
                            ctx.invalidate_paint();
                            ctx.set_handled();
                            return;
                        }
                        Key::Char('x' | 'X') => {
                            if let Some(text) = self.field.cut_selection() {
                                ctx.emit(kanesumi_element::ClipboardWrite(text));
                                self.layout_dirty = true;
                                ctx.emit(TextChanged(self.field.text()));
                            }
                            self.reset_blink();
                            ctx.invalidate_paint();
                            ctx.set_handled();
                            return;
                        }
                        Key::Char('v' | 'V') => {
                            if let Some(text) = ctx.clipboard_text()
                                && self.field.insert_str(&text)
                            {
                                self.layout_dirty = true;
                                ctx.emit(TextChanged(self.field.text()));
                            }
                            self.reset_blink();
                            ctx.invalidate_paint();
                            ctx.set_handled();
                            return;
                        }
                        _ => return,
                    }
                }
                let engine = ctx.engine().cloned();
                if let Some(engine) = engine {
                    let theme = *ctx.theme();
                    let style = Self::style(&theme);
                    let inner = Self::body_rect(&theme, ctx.rect());
                    self.ensure_layout(&engine, inner.size.width, style.size, style.line_height);
                }
                let select = modifiers.shift;
                let text_key = match key {
                    Key::Char(c) => Some(TextInputKey::Char(*c)),
                    Key::Enter => Some(TextInputKey::Enter),
                    Key::Backspace => Some(TextInputKey::Backspace),
                    Key::Delete => Some(TextInputKey::Delete),
                    Key::Left => Some(TextInputKey::Left),
                    Key::Right => Some(TextInputKey::Right),
                    Key::Up => Some(TextInputKey::Up),
                    Key::Down => Some(TextInputKey::Down),
                    Key::Home => Some(TextInputKey::Home),
                    Key::End => Some(TextInputKey::End),
                    Key::Escape => Some(TextInputKey::Escape),
                    _ => None,
                };
                if let Some(k) = text_key {
                    let before = self.field.text();
                    self.handle_key(k, select);
                    if self.field.text() != before {
                        ctx.emit(TextChanged(self.field.text()));
                    }
                    self.mark_typed_invalidated(ctx);
                    ctx.set_handled();
                }
            }
            Event::Preedit { text, cursor_byte } => {
                self.field.set_preedit(text, *cursor_byte);
                self.reset_blink();
                ctx.invalidate_paint();
                ctx.set_handled();
            }
            Event::Commit { text } => {
                let before = self.field.text();
                if self.field.commit_ime(text) {
                    self.layout_dirty = true;
                    self.reset_blink();
                    self.ensure_caret_visible();
                }
                if self.field.text() != before {
                    ctx.emit(TextChanged(self.field.text()));
                }
                ctx.invalidate_paint();
                ctx.set_handled();
            }
            Event::DeleteSurrounding {
                before_bytes,
                after_bytes,
            } => {
                let before = self.field.text();
                if self.field.delete_surrounding(*before_bytes, *after_bytes) {
                    self.layout_dirty = true;
                }
                if self.field.text() != before {
                    ctx.emit(TextChanged(self.field.text()));
                }
                ctx.invalidate_paint();
                ctx.set_handled();
            }
            _ => {}
        }
    }

}

impl Widget for MetroTextEditor {
    fn measure(&mut self, _ctx: &mut MeasureCtx, available: kanesumi_core::Size) -> kanesumi_core::Size {
        let w = if available.width.is_finite() {
            available.width.max(240.0)
        } else {
            480.0
        };
        let h = if available.height.is_finite() {
            available.height.max(TEXT_EDITOR_MIN_HEIGHT)
        } else {
            TEXT_EDITOR_MIN_HEIGHT
        };
        kanesumi_core::Size::new(w, h)
    }

    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        let state = ctx.state();
        self.state = if state.disabled {
            ControlState::Disabled
        } else if state.focused {
            ControlState::Focused
        } else {
            control_state(state)
        };
        // 非聚焦 / 无动画的编辑框也要推进拼写去抖：绘制期登记续帧，update 里累计 dt。
        if self.spellcheck.needs_check(&self.field.text()) {
            ctx.request_anim_frame();
        }
        let rect = ctx.rect();
        let theme = *ctx.theme();
        let style = Self::style(&theme);
        let inner = Self::body_rect(&theme, rect);
        self.viewport_h = inner.size.height;
        {
            let engine = ctx.engine();
            self.ensure_layout(engine, inner.size.width, style.size, style.line_height);
        }
        self.clamp_scroll();
        self.render(&theme, ctx.engine(), rect, scene);
    }

    fn update(&mut self, ctx: &mut UpdateCtx, dt: f64) {
        // 拼写检查与聚焦无关：失焦后仍要把最后一段文本检查完。
        let text = self.field.text();
        let spell_changed = self.spellcheck.tick(&text, dt);
        if self.spellcheck.remaining_secs().is_some() {
            // 去抖按帧推进：稀疏 timer 的 dt 只是帧间隔，累计不到真实 150 ms。
            ctx.request_anim_frame();
        }
        if !self.focused {
            if spell_changed {
                ctx.invalidate_paint();
            }
            return;
        }
        if spell_changed || self.update_blink(dt) {
            ctx.invalidate_paint();
        }
        let half = CARET_BLINK_HALF_PERIOD as f64;
        ctx.request_timer((half - self.blink_phase % half).max(0.01));
    }

    fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
        self.event_impl(ctx, event);
        // 选中即写主选区（Linux 中键粘贴）；空选区不清全局 primary。
        if matches!(
            event,
            Event::PointerUp {
                button: PointerButton::Left,
                ..
            } | Event::KeyDown { .. }
        ) {
            let text = self.field.selected_text();
            if !text.is_empty() {
                ctx.emit(kanesumi_element::PrimarySelectionWrite(text));
            }
        }
    }


    fn focusable(&self) -> bool {
        true
    }

    fn focus_visual(&self) -> bool {
        false
    }

    fn ime(
        &self,
        rect: Rect,
        theme: &MetroTheme,
        engine: &TextEngine,
    ) -> Option<kanesumi_element::ImeContext> {
        self.focused.then(|| self.ime_context(rect, theme, engine))
    }

    fn accessibility(&self) -> Option<AccessInfo> {
        Some(AccessInfo::new(AccessRole::TextInput, "多行文本".to_string(), Some(self.field.text()), None))
    }
}

impl MetroTextEditor {
    fn mark_typed_invalidated(&mut self, ctx: &mut EventCtx) {
        ctx.invalidate_paint();
        ctx.request_anim_frame();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Align, LayoutProps, WidgetId};

    fn engine() -> Option<TextEngine> {
        for p in [
            std::env::var("KANESUMI_TEST_FONT").unwrap_or_default(),
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc".into(),
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf".into(),
            "/usr/share/fonts/TTF/DejaVuSans.ttf".into(),
        ] {
            let p = std::path::PathBuf::from(p);
            if p.exists()
                && let Ok(e) = TextEngine::load(p)
            {
                return Some(e);
            }
        }
        None
    }

    fn editor_harness(text: &str) -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(400.0, 300.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroTextEditor::new().with_text(text),
            LayoutProps::default()
                .with_width(Some(320.0))
                .with_height(Some(160.0))
                .with_h_align(Align::Start)
                .with_v_align(Align::Start),
        );
        h.frame();
        (h, id)
    }

    fn ctrl() -> kanesumi_element::Modifiers {
        kanesumi_element::Modifiers {
            ctrl: true,
            ..Default::default()
        }
    }

    #[test]
    fn ctrl_c_copies_selection_and_ctrl_v_pastes() {
        let (mut h, id) = editor_harness("ab
cd");
        h.tab();
        h.key_with(Key::Char('a'), ctrl());
        h.key_with(Key::Char('c'), ctrl());
        assert_eq!(
            h.take::<kanesumi_element::ClipboardWrite>(),
            vec![(id, kanesumi_element::ClipboardWrite("ab\ncd".into()))]
        );
        h.tree.set_clipboard_text("XY");
        h.key_with(Key::Char('v'), ctrl());
        assert_eq!(h.tree.get::<MetroTextEditor>(id).unwrap().text(), "XY");
    }

    #[test]
    fn ctrl_x_cuts_selection() {
        let (mut h, id) = editor_harness("abcdef");
        h.tab();
        h.key_with(Key::Char('a'), ctrl());
        h.key_with(Key::Char('x'), ctrl());
        assert_eq!(
            h.take::<kanesumi_element::ClipboardWrite>(),
            vec![(id, kanesumi_element::ClipboardWrite("abcdef".into()))]
        );
        assert_eq!(h.tree.get::<MetroTextEditor>(id).unwrap().text(), "");
    }

    #[test]
    fn build_splits_explicit_newlines() {
        let Some(e) = engine() else { return };
        let l = EditorLayout::build(&e, "ab\ncd", 14.0, 400.0, 20.0);
        assert_eq!(l.lines.len(), 2);
        assert_eq!(l.lines[0].text, "ab");
        assert_eq!(l.lines[1].text, "cd");
        assert_eq!((l.lines[0].start, l.lines[0].end), (0, 2));
        assert_eq!((l.lines[1].start, l.lines[1].end), (3, 5));
    }

    #[test]
    fn soft_wrap_keeps_global_offsets() {
        let Some(e) = engine() else { return };
        let text = "abcdefghijklmnopqrstuvwxyz0123456789";
        let l = EditorLayout::build(&e, text, 14.0, 80.0, 20.0);
        assert!(l.lines.len() > 1);
        let chars: Vec<char> = text.chars().collect();
        for i in 1..l.lines.len() {
            assert_eq!(l.lines[i - 1].end, l.lines[i].start, "软换行连续");
            assert!(chars.len() >= l.lines[i].end);
        }
    }

    #[test]
    fn vertical_movement_preserves_column() {
        let Some(e) = engine() else { return };
        let text = "abcdef\nxy\nuvw";
        let l = EditorLayout::build(&e, text, 14.0, 400.0, 20.0);
        let chars: Vec<char> = text.chars().collect();
        // 光标在第二行 "y" 后（下标 8），上移应落到第一行相近列。
        let up = l.move_vertical(8, -1, &chars);
        assert!(up < 6, "应落到第一行");
        let down = l.move_vertical(up, 1, &chars);
        assert!((7..=8).contains(&down), "下移回到第二行，实际 {down}");
    }

    #[test]
    fn home_end_are_visual_line() {
        let Some(e) = engine() else { return };
        let text = "abcdef\nxy";
        let l = EditorLayout::build(&e, text, 14.0, 400.0, 20.0);
        let chars: Vec<char> = text.chars().collect();
        assert_eq!(l.line_bounds(7, &chars), (7, 9));
        assert_eq!(l.line_bounds(2, &chars), (0, 6));
    }

    #[test]
    fn enter_inserts_newline_and_splits() {
        let Some(e) = engine() else { return };
        let mut ed = MetroTextEditor::new().with_text("ab");
        ed.ensure_layout(&e, 400.0, 14.0, 20.0);
        assert!(ed.handle_key(TextInputKey::Enter, false));
        assert_eq!(ed.text(), "ab\n");
        ed.ensure_layout(&e, 400.0, 14.0, 20.0);
        assert_eq!(ed.layout().lines.len(), 2);
    }

    #[test]
    fn caret_hit_and_drag_select() {
        let Some(e) = engine() else { return };
        let mut ed = MetroTextEditor::new().with_text("abcdef");
        ed.ensure_layout(&e, 400.0, 14.0, 20.0);
        // 控件矩形 (0,0,400,120)，正文起点 (11,7)
        let rect = Rect::new(0.0, 0.0, 400.0, 120.0);
        let measure = e.measure("abc", 14.0);
        ed.place_caret_at(rect, Point::new(11.0 + measure, 7.0 + 10.0), false);
        assert_eq!(ed.field.cursor(), 3);
        ed.place_caret_at(rect, Point::new(11.0 + e.measure("abcde", 14.0), 7.0 + 10.0), true);
        assert_eq!(ed.field.selection(), Some((3, 5)));
    }
    fn harness() -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(400.0, 240.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroTextEditor::new().with_text("ab"),
            LayoutProps::default()
                .with_width(Some(300.0))
                .with_h_align(Align::Start)
                .with_v_align(Align::Start),
        );
        h.frame();
        (h, id)
    }

    #[test]
    fn typing_enter_edits_and_emits_text_changed() {
        let (mut h, id) = harness();
        h.tab();
        assert_eq!(h.tree.focused(), Some(id));
        h.key(Key::Char('c'));
        h.key(Key::Enter);
        h.key(Key::Char('d'));
        let text = h.tree.get::<MetroTextEditor>(id).unwrap().text();
        assert_eq!(text, "abc\nd");
        let changes = h.take::<TextChanged>();
        assert_eq!(changes.last().unwrap().1, TextChanged("abc\nd".into()));
    }

}
