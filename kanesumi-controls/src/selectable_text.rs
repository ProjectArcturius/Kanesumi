// MetroSelectableText —— 只读、可选中复制的文字块（P2 / A8）。
//
// 用途：日志、关于页、说明文字这类只需要读、但用户希望能选中复制的场景。
// 与 MetroTextEditor 共用 `EditorLayout` 的换行 / 光标几何，编辑能力关掉：
// 没有插入、删除、撤销，只有锚点 + 光标两端构成的选区、全选与复制请求。
//
// 复制由宿主完成（元素树动作 `CopyRequested`）—— 跨应用剪贴板是 P1 的活，
// 控件不直接碰 wl_data_device。

use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::{MetroTheme, Point, Rect, TextStyle};
use kanesumi_element::{
    AccessInfo, AccessRole, Event, EventCtx, Key, MeasureCtx, PaintCtx, UpdateCtx, Widget,
};

use crate::state::{ControlState, control_state};
use crate::text_editor::EditorLayout;

/// 宿主请求复制选中文字。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyRequested(pub String);

/// 只读可选文字。
#[derive(Debug, Clone, PartialEq)]
pub struct MetroSelectableText {
    pub text: String,
    /// 覆盖样式（None = 主题正文）。
    pub style: Option<TextStyle>,
    pub focused: bool,
    pub state: ControlState,
    pub scroll: f32,
    /// 选区锚点（None = 只有光标、无选区）。
    anchor: Option<usize>,
    cursor: usize,
    dragging: bool,
    layout: EditorLayout,
    layout_width: f32,
    layout_size: f32,
    layout_dirty: bool,
    viewport_h: f32,
}

impl Default for MetroSelectableText {
    fn default() -> Self {
        Self {
            text: String::new(),
            style: None,
            focused: false,
            state: ControlState::Normal,
            scroll: 0.0,
            anchor: None,
            cursor: 0,
            dragging: false,
            layout: EditorLayout::default(),
            layout_width: -1.0,
            layout_size: -1.0,
            layout_dirty: true,
            viewport_h: 0.0,
        }
    }
}

impl MetroSelectableText {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    pub fn with_style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }

    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = text.into();
        self.anchor = None;
        self.cursor = 0;
        self.layout_dirty = true;
    }

    pub fn selection(&self) -> Option<(usize, usize)> {
        let anchor = self.anchor?;
        let lo = anchor.min(self.cursor);
        let hi = anchor.max(self.cursor);
        (lo != hi).then_some((lo, hi))
    }

    pub fn selected_text(&self) -> String {
        let Some((lo, hi)) = self.selection() else {
            return String::new();
        };
        self.text.chars().skip(lo).take(hi - lo).collect()
    }

    pub fn select_all(&mut self) {
        let len = self.text.chars().count();
        if len == 0 {
            self.anchor = None;
            self.cursor = 0;
            return;
        }
        self.anchor = Some(0);
        self.cursor = len;
    }

    pub fn clear_selection(&mut self) {
        self.anchor = None;
    }

    fn style_of(&self, theme: &MetroTheme) -> TextStyle {
        self.style.unwrap_or(theme.typography.body)
    }

    fn body_rect(theme: &MetroTheme, rect: Rect) -> Rect {
        let _ = theme;
        Rect::new(
            rect.origin.x,
            rect.origin.y,
            rect.size.width.max(0.0),
            rect.size.height.max(0.0),
        )
    }

    pub fn ensure_layout(&mut self, engine: &TextEngine, width: f32, size: f32, line_height: f32) {
        if !self.layout_dirty
            && (self.layout_width - width).abs() < 0.01
            && (self.layout_size - size).abs() < 0.001
        {
            return;
        }
        self.layout = EditorLayout::build(engine, &self.text, size, width, line_height);
        self.layout_width = width;
        self.layout_size = size;
        self.layout_dirty = false;
    }

    pub fn layout(&self) -> &EditorLayout {
        &self.layout
    }

    fn chars(&self) -> Vec<char> {
        self.text.chars().collect()
    }

    pub fn place_caret_at(&mut self, rect: Rect, point: Point, drag: bool) -> bool {
        if self.layout.lines.is_empty() {
            return false;
        }
        let body = Self::body_rect(&MetroTheme::ether_dark(), rect);
        let lh = self.layout.line_height.max(1.0);
        let y = point.y - body.origin.y + self.scroll;
        let line = ((y / lh).floor().max(0.0) as usize).min(self.layout.lines.len() - 1);
        let x = (point.x - body.origin.x).max(0.0);
        let pos = self.layout.hit(line, x);
        if drag {
            if self.anchor.is_none() {
                self.anchor = Some(self.cursor);
            }
            self.cursor = pos;
        } else {
            self.cursor = pos;
            self.anchor = None;
        }
        true
    }

    pub fn pointer_down(
        &mut self,
        rect: Rect,
        theme: &MetroTheme,
        engine: &TextEngine,
        point: Point,
    ) {
        let style = self.style_of(theme);
        let body = Self::body_rect(theme, rect);
        self.ensure_layout(engine, body.size.width, style.size, style.line_height);
        self.place_caret_at(rect, point, false);
        self.dragging = true;
        self.focused = true;
    }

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

    pub fn scroll_by(&mut self, dy: f32) {
        self.scroll += dy;
        self.clamp_scroll();
    }

    fn clamp_scroll(&mut self) {
        let max = (self.layout.content_height() - self.viewport_h).max(0.0);
        self.scroll = self.scroll.clamp(0.0, max);
    }

    /// 键盘：全选 / 清除 / Shift 扩选 / 复制请求。
    pub fn handle_key(&mut self, key: Key, modifiers: &kanesumi_element::Modifiers) -> Option<CopyRequested> {
        if modifiers.ctrl {
            match key {
                Key::Char('a' | 'A') => {
                    self.select_all();
                    return None;
                }
                Key::Char('c' | 'C') => {
                    let text = self.selected_text();
                    if !text.is_empty() {
                        return Some(CopyRequested(text));
                    }
                    return None;
                }
                _ => return None,
            }
        }
        let chars = self.chars();
        match key {
            Key::Left => {
                self.move_to(self.cursor.saturating_sub(1), modifiers.shift);
            }
            Key::Right => {
                let len = chars.len();
                self.move_to((self.cursor + 1).min(len), modifiers.shift);
            }
            Key::Up => {
                let pos = self.layout.move_vertical(self.cursor, -1, &chars);
                self.move_to(pos, modifiers.shift);
            }
            Key::Down => {
                let pos = self.layout.move_vertical(self.cursor, 1, &chars);
                self.move_to(pos, modifiers.shift);
            }
            Key::Home => {
                let (start, _) = self.layout.line_bounds(self.cursor, &chars);
                self.move_to(start, modifiers.shift);
            }
            Key::End => {
                let (_, end) = self.layout.line_bounds(self.cursor, &chars);
                self.move_to(end, modifiers.shift);
            }
            Key::Escape => self.clear_selection(),
            _ => return None,
        }
        None
    }

    fn move_to(&mut self, pos: usize, select: bool) {
        if select {
            if self.anchor.is_none() {
                self.anchor = Some(self.cursor);
            }
        } else {
            self.anchor = None;
        }
        self.cursor = pos.min(self.text.chars().count());
    }

    pub fn render(&self, theme: &MetroTheme, rect: Rect, scene: &mut Scene) {
        let styles = self.style_of(theme);
        let body = Self::body_rect(theme, rect);
        scene.push_clip(body);
        for (i, line) in self.layout.lines.iter().enumerate() {
            let y = body.origin.y + i as f32 * self.layout.line_height - self.scroll;
            if y + self.layout.line_height < body.origin.y || y > body.bottom() {
                continue;
            }
            if let Some((lo, hi)) = self.selection()
                && lo < line.end
                && hi > line.start
            {
                let a = lo.max(line.start) - line.start;
                let b = hi.min(line.end) - line.start;
                let x0 = body.origin.x + line.caret_x_at(a);
                let x1 = body.origin.x + line.caret_x_at(b);
                scene.fill_rect(
                    theme.colors.selection_tint.with_alpha(theme.indication.base_medium),
                    Rect::new(x0.min(x1), y, (x1 - x0).abs(), self.layout.line_height),
                );
            }
            if !line.text.is_empty() {
                scene.text(
                    line.text.clone(),
                    Rect::new(body.origin.x, y, body.size.width, self.layout.line_height),
                    theme.colors.on_surface,
                    styles,
                    TextAlign::Left,
                );
            }
        }
        scene.pop_clip();
    }
}

impl MetroSelectableText {
    fn event_impl(&mut self, ctx: &mut EventCtx, event: &Event) {
        match event {
            Event::PointerDown {
                pos,
                button: kanesumi_element::PointerButton::Left,
                ..
            } => {
                if let Some(engine) = ctx.engine().cloned() {
                    let theme = *ctx.theme();
                    self.pointer_down(ctx.rect(), &theme, &engine, *pos);
                    ctx.invalidate_paint();
                }
                ctx.set_handled();
            }
            Event::PointerMove { pos } if self.dragging => {
                self.pointer_move(ctx.rect(), *pos);
                ctx.invalidate_paint();
            }
            Event::PointerUp { .. } => {
                self.pointer_up();
            }
            Event::Scroll { dy, .. } if self.layout.content_height() > self.viewport_h => {
                self.scroll_by(*dy);
                ctx.invalidate_paint();
                ctx.set_handled();
            }
            Event::KeyDown {
                key,
                modifiers,
                ..
            } => {
                if let Some(req) = self.handle_key(*key, modifiers) {
                    ctx.emit(req);
                }
                if !matches!(key, Key::Tab) {
                    ctx.invalidate_paint();
                    ctx.set_handled();
                }
            }
            _ => {}
        }
    }

}

impl Widget for MetroSelectableText {
    fn measure(&mut self, _ctx: &mut MeasureCtx, available: kanesumi_core::Size) -> kanesumi_core::Size {
        let w = if available.width.is_finite() {
            available.width.max(120.0)
        } else {
            320.0
        };
        let h = if available.height.is_finite() {
            available.height.max(48.0)
        } else {
            96.0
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
        self.focused = state.focused;
        let rect = ctx.rect();
        let theme = *ctx.theme();
        let style = self.style_of(&theme);
        let body = Self::body_rect(&theme, rect);
        self.viewport_h = body.size.height;
        {
            let engine = ctx.engine();
            self.ensure_layout(engine, body.size.width, style.size, style.line_height);
        }
        self.clamp_scroll();
        self.render(&theme, rect, scene);
    }

    fn update(&mut self, _ctx: &mut UpdateCtx, _dt: f64) {}

    fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
        self.event_impl(ctx, event);
        // 选中即写主选区（Linux 中键粘贴）；只读文字不消费中键。
        if matches!(
            event,
            Event::PointerUp {
                button: kanesumi_element::PointerButton::Left,
                ..
            } | Event::KeyDown { .. }
        ) {
            let text = self.selected_text();
            if !text.is_empty() {
                ctx.emit(kanesumi_element::PrimarySelectionWrite(text));
            }
        }
    }


    fn focusable(&self) -> bool {
        true
    }

    fn accessibility(&self) -> Option<AccessInfo> {
        Some(AccessInfo {
            role: AccessRole::Label,
            name: String::new(),
            value: Some(self.text.clone()),
            checked: None,
        })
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

    #[test]
    fn drag_builds_selection_and_text() {
        let Some(e) = engine() else { return };
        let mut t = MetroSelectableText::new("abcdef");
        let theme = MetroTheme::ether_dark();
        let style = t.style_of(&theme);
        t.ensure_layout(&e, 400.0, style.size, style.line_height);
        let rect = Rect::new(0.0, 0.0, 400.0, 120.0);
        t.pointer_down(rect, &theme, &e, Point::new(0.0, 5.0));
        t.place_caret_at(rect, Point::new(e.measure("abc", style.size), 5.0), true);
        assert_eq!(t.selected_text(), "abc");
    }

    #[test]
    fn select_all_and_copy_request() {
        let mut t = MetroSelectableText::new("你好世界");
        t.select_all();
        assert_eq!(t.selected_text(), "你好世界");
        let req = t.handle_key(
            Key::Char('c'),
            &kanesumi_element::Modifiers {
                ctrl: true,
                ..Default::default()
            },
        );
        assert_eq!(req, Some(CopyRequested("你好世界".into())));
    }

    fn harness() -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(400.0, 240.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroSelectableText::new("abcdef"),
            LayoutProps {
                width: Some(300.0),
                h_align: Align::Start,
                v_align: Align::Start,
                ..LayoutProps::default()
            },
        );
        h.frame();
        (h, id)
    }

    #[test]
    fn ctrl_a_then_ctrl_c_emits_copy_action() {
        let (mut h, id) = harness();
        h.tab();
        assert_eq!(h.tree.focused(), Some(id));
        h.key_with(Key::Char('a'), kanesumi_element::Modifiers {
            ctrl: true,
            ..Default::default()
        });
        h.key_with(Key::Char('c'), kanesumi_element::Modifiers {
            ctrl: true,
            ..Default::default()
        });
        assert_eq!(h.take::<CopyRequested>(), vec![(id, CopyRequested("abcdef".into()))]);
    }
}
