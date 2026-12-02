// rich_text.rs —— 富文本只读展示控件（P2 / tp-c3、tp-c3b、tp-c3c）。
//
// 与 `MetroText` 同构：量测走 canvas 的 `measure_rich_text`（不落字形），绘制发一条
// `SceneCommand::RichText`。链接片段带下划线，点击后向宿主发 `LinkActivated` 动作；
// URL / 导航语义由应用自己映射（控件只回传 id）。
//
// 选区（tp-c3c）：可选开启，缺省关。语义与 `MetroSelectableText` 完全一致——拖动选、
// Shift 扩选、双击选词、Ctrl+A、Ctrl+C 发同一条 `CopyRequested` 动作；选区模型也
// 是同一份 `TextSelection`，本控件只补「跨 run / 跨视觉行」的命中几何
// （`kanesumi_canvas::rich_text_carets`）。复制内容只取显示文字，链接不另存 URL。
//
// 键盘可达：链接可 Tab / Shift+Tab 在链接之间移动焦点，Enter 触发。Tab 走到最后一个
// 链接后**放行**，交回元素树的焦点顺序，不把键盘困在控件里。
//
// 本期边界：只读（不做编辑）；富文本格式复制（HTML / RTF）不做；RTL 段落未做。

use kanesumi_canvas::rich_text::{RichCaretMap, rich_text_carets};
use kanesumi_canvas::{
    RichLinkSpan, Scene, TextAlign, TextEngine, TextOverflow, TextRun, measure_rich_text,
};
use kanesumi_core::{CornerRadius, Point, Rect, Size};
use kanesumi_element::{
    AccessInfo, AccessRole, Event, EventCtx, Key, MeasureCtx, PaintCtx, UpdateCtx, Widget,
};

use crate::focus::draw_focus_ring;
use crate::text_selection::{CopyRequested, SelectionKey, TextSelection, word_range};

/// 链接被点击：`0` 是 `TextRun::with_link` 给的 id。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkActivated(pub u32);

/// 富文本块：多 run 连续排版，链接可点击、可 Tab 聚焦。
#[derive(Debug, Clone, PartialEq)]
pub struct MetroRichTextBlock {
    pub runs: Vec<TextRun>,
    pub align: TextAlign,
    pub wrap: bool,
    pub max_lines: Option<usize>,
    pub overflow: TextOverflow,
    /// 可选开启选区（缺省关）：与 `MetroSelectableText` 同一套开关语义。
    pub selectable: bool,
    /// 最近一次量测出的链接命中区（相对控件左上角）。
    links: Vec<RichLinkSpan>,
    /// 按下中的链接 id；与释放位置都命中才发动作（与按钮的按下即捕获一致）。
    pressed: Option<u32>,
    /// 键盘焦点落在哪个链接（按 id 去重，不按视觉片段）。
    link_focus: Option<u32>,
    selection: TextSelection,
    /// 最近一次排版出的选区几何（命中 / 高亮共用）。
    carets: RichCaretMap,
}

impl MetroRichTextBlock {
    pub fn new(runs: Vec<TextRun>) -> Self {
        Self {
            runs,
            align: TextAlign::Left,
            wrap: true,
            max_lines: None,
            overflow: TextOverflow::Clip,
            selectable: false,
            links: Vec::new(),
            pressed: None,
            link_focus: None,
            selection: TextSelection::default(),
            carets: RichCaretMap::default(),
        }
    }

    pub fn with_align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    pub fn single_line(mut self) -> Self {
        self.wrap = false;
        self.max_lines = Some(1);
        self.overflow = TextOverflow::Ellipsis;
        self
    }

    pub fn with_max_lines(mut self, max_lines: usize) -> Self {
        self.max_lines = Some(max_lines);
        self
    }

    pub fn with_overflow(mut self, overflow: TextOverflow) -> Self {
        self.overflow = overflow;
        self
    }

    /// 开启 / 关闭选区（缺省关）。
    pub fn with_selectable(mut self, on: bool) -> Self {
        self.selectable = on;
        self
    }

    /// 预选一段字符区间（演示与测试用；缺省不预选）。
    pub fn with_selection(mut self, lo: usize, hi: usize) -> Self {
        self.select_range(lo, hi);
        self
    }

    pub fn select_range(&mut self, lo: usize, hi: usize) {
        self.selection.select_range(lo, hi, self.len());
    }

    pub fn selection(&self) -> Option<(usize, usize)> {
        self.selection.selection()
    }

    pub fn selected_text(&self) -> String {
        self.selection.selected_text(&self.plain_text())
    }

    pub fn select_all(&mut self) {
        self.selection.select_all(self.len());
    }

    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }

    pub fn links(&self) -> &[RichLinkSpan] {
        &self.links
    }

    /// 键盘焦点所在的链接 id。
    pub fn focused_link(&self) -> Option<u32> {
        self.link_focus
    }

    /// 纯文本：各 run 的显示文字顺序拼接（链接只取显示文字）。
    pub fn plain_text(&self) -> String {
        self.runs.iter().map(|r| r.text.as_str()).collect()
    }

    fn len(&self) -> usize {
        self.runs.iter().map(|r| r.text.chars().count()).sum()
    }

    fn link_at(&self, rect: Rect, pos: Point) -> Option<u32> {
        self.links.iter().find_map(|s| {
            let r = Rect::new(
                rect.origin.x + s.rect.origin.x,
                rect.origin.y + s.rect.origin.y,
                s.rect.size.width,
                s.rect.size.height,
            );
            r.contains(pos).then_some(s.id)
        })
    }

    fn refresh_links(&mut self, engine: &TextEngine, width: f32) {
        let m = measure_rich_text(
            engine,
            &self.runs,
            width,
            self.align,
            self.wrap,
            self.max_lines,
            self.overflow,
        );
        self.links = m.links;
    }

    fn refresh_carets(&mut self, engine: &TextEngine, width: f32) {
        self.carets = rich_text_carets(
            engine,
            &self.runs,
            width,
            self.align,
            self.wrap,
            self.max_lines,
            self.overflow,
        );
    }

    fn caret_at(&self, rect: Rect, pos: Point) -> usize {
        self.carets
            .hit(Point::new(pos.x - rect.origin.x, pos.y - rect.origin.y))
    }

    /// 链接 id（按视觉顺序去重）：一个链接折行后是多个片段，Tab 只应停一次。
    fn link_ids(&self) -> Vec<u32> {
        let mut ids: Vec<u32> = Vec::new();
        for span in &self.links {
            if !ids.contains(&span.id) {
                ids.push(span.id);
            }
        }
        ids
    }

    /// Tab / Shift+Tab：在链接之间移动焦点。返回 false = 放下最后一个链接，
    /// 交回元素树的焦点顺序（不把键盘困在块里）。
    fn cycle_link(&mut self, backward: bool) -> bool {
        let ids = self.link_ids();
        if ids.is_empty() {
            return false;
        }
        let next = match (self.link_focus.and_then(|id| ids.iter().position(|&x| x == id)), backward) {
            (None, false) => Some(0),
            (None, true) => Some(ids.len() - 1),
            (Some(i), false) => (i + 1 < ids.len()).then_some(i + 1),
            (Some(i), true) => i.checked_sub(1),
        };
        match next {
            Some(i) => {
                self.link_focus = Some(ids[i]);
                true
            }
            None => {
                self.link_focus = None;
                false
            }
        }
    }

    /// 键盘焦点框：落在某个链接上就框链接，否则框整块（焦点到达但还没进链接）。
    fn draw_focus(&self, theme: &kanesumi_core::MetroTheme, rect: Rect, scene: &mut Scene) {
        let target = self
            .link_focus
            .and_then(|id| self.focus_link_rect(rect, id))
            .unwrap_or(rect);
        draw_focus_ring(
            scene,
            theme.indication.focus_stroke,
            theme.scheme,
            target,
            CornerRadius::Slight,
        );
    }

    /// 某个链接的所有片段的并集矩形（控件坐标）。
    fn focus_link_rect(&self, rect: Rect, id: u32) -> Option<Rect> {
        let mut out: Option<Rect> = None;
        for span in self.links.iter().filter(|s| s.id == id) {
            let r = Rect::new(
                rect.origin.x + span.rect.origin.x,
                rect.origin.y + span.rect.origin.y,
                span.rect.size.width,
                span.rect.size.height,
            );
            out = Some(match out {
                None => r,
                Some(prev) => {
                    let x0 = prev.origin.x.min(r.origin.x);
                    let y0 = prev.origin.y.min(r.origin.y);
                    let x1 = prev.right().max(r.right());
                    let y1 = prev.bottom().max(r.bottom());
                    Rect::new(x0, y0, x1 - x0, y1 - y0)
                }
            });
        }
        out
    }

    fn emit_primary_selection(ctx: &mut EventCtx, text: &str) {
        if !text.is_empty() {
            ctx.emit(kanesumi_element::PrimarySelectionWrite(text.to_string()));
        }
    }

    /// 选区相关的键盘处理（选区关闭时一律不接管）。
    fn handle_selection_key(
        &mut self,
        ctx: &mut EventCtx,
        key: Key,
        modifiers: kanesumi_element::Modifiers,
    ) -> bool {
        let text = self.plain_text();
        match self.selection.handle_common_key(key, &modifiers, &text) {
            SelectionKey::Copy(req) => {
                let copy = req.0;
                ctx.emit(CopyRequested(copy.clone()));
                Self::emit_primary_selection(ctx, &copy);
                true
            }
            SelectionKey::Handled => true,
            SelectionKey::Unhandled => {
                if modifiers.ctrl {
                    return false;
                }
                let rect = ctx.rect();
                let Some(engine) = ctx.engine().cloned() else {
                    return false;
                };
                self.refresh_carets(&engine, rect.size.width);
                let len = self.len();
                let cursor = self.selection.cursor();
                let (pos, handled) = match key {
                    Key::Up => (self.carets.move_vertical(cursor, -1), true),
                    Key::Down => (self.carets.move_vertical(cursor, 1), true),
                    Key::Home => (
                        self.carets
                            .line_of(cursor)
                            .and_then(|i| self.carets.lines.get(i))
                            .map(|l| l.start)
                            .unwrap_or(cursor),
                        true,
                    ),
                    Key::End => (
                        self.carets
                            .line_of(cursor)
                            .and_then(|i| self.carets.lines.get(i))
                            .map(|l| l.end)
                            .unwrap_or(cursor),
                        true,
                    ),
                    _ => (cursor, false),
                };
                if !handled {
                    return false;
                }
                self.selection.move_to(pos, modifiers.shift, len);
                let selected = self.selected_text();
                Self::emit_primary_selection(ctx, &selected);
                true
            }
        }
    }
}

impl Widget for MetroRichTextBlock {
    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
        let max_width = if available.width.is_finite() {
            available.width
        } else {
            f32::INFINITY
        };
        let m = measure_rich_text(
            ctx.engine(),
            &self.runs,
            max_width,
            self.align,
            self.wrap,
            self.max_lines,
            self.overflow,
        );
        self.links = m.links;
        m.size
    }

    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        let rect = ctx.rect();
        let state = ctx.state();
        let theme = *ctx.theme();
        self.refresh_links(ctx.engine(), rect.size.width);
        if self.selectable {
            self.refresh_carets(ctx.engine(), rect.size.width);
            // 选区高亮压在字形之下：先画切片、再发一条成段富文本。
            if let Some((lo, hi)) = self.selection.selection() {
                for slice in self.carets.selection_rects(lo, hi) {
                    scene.fill_rect(
                        theme.colors.text_selection_tint,
                        Rect::new(
                            rect.origin.x + slice.origin.x,
                            rect.origin.y + slice.origin.y,
                            slice.size.width.max(1.0),
                            slice.size.height,
                        ),
                    );
                }
            }
        }
        scene.rich_text(
            self.runs.clone(),
            rect,
            self.align,
            self.wrap,
            self.max_lines,
            self.overflow,
        );
        if state.keyboard_focused {
            self.draw_focus(&theme, rect, scene);
        }
    }

    fn update(&mut self, _ctx: &mut UpdateCtx, _dt: f64) {}

    fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
        match event {
            Event::PointerDown {
                pos,
                button: kanesumi_element::PointerButton::Left,
                modifiers,
            } => {
                let rect = ctx.rect();
                let Some(engine) = ctx.engine().cloned() else {
                    return;
                };
                self.refresh_links(&engine, rect.size.width);
                if self.selectable {
                    self.refresh_carets(&engine, rect.size.width);
                    let caret = self.caret_at(rect, *pos);
                    if modifiers.shift {
                        self.selection.extend_to(caret, self.len());
                    } else {
                        self.selection.place(caret, false, self.len());
                        self.selection.begin_drag();
                    }
                    self.link_focus = None;
                }
                if let Some(id) = self.link_at(rect, *pos) {
                    self.pressed = Some(id);
                    ctx.set_handled();
                } else if self.selectable {
                    ctx.set_handled();
                }
                ctx.invalidate_paint();
            }
            Event::PointerMove { pos } if self.selection.is_dragging() && self.selectable => {
                let rect = ctx.rect();
                let Some(engine) = ctx.engine().cloned() else {
                    return;
                };
                self.refresh_carets(&engine, rect.size.width);
                let caret = self.caret_at(rect, *pos);
                self.selection.place(caret, true, self.len());
                // 拖动即取消「点链接」：按下锚点还在，但这次是选文字不是导航。
                self.pressed = None;
                ctx.invalidate_paint();
                ctx.set_handled();
            }
            Event::PointerUp {
                pos,
                button: kanesumi_element::PointerButton::Left,
                ..
            } => {
                self.selection.end_drag();
                let rect = ctx.rect();
                if let Some(id) = self.pressed.take()
                    && self.link_at(rect, *pos) == Some(id)
                {
                    ctx.emit(LinkActivated(id));
                }
                if self.selectable {
                    let selected = self.selected_text();
                    Self::emit_primary_selection(ctx, &selected);
                }
                ctx.invalidate_paint();
            }
            Event::DoubleTapped {
                pos,
                button: kanesumi_element::PointerButton::Left,
            } if self.selectable => {
                let rect = ctx.rect();
                let Some(engine) = ctx.engine().cloned() else {
                    return;
                };
                self.refresh_carets(&engine, rect.size.width);
                let caret = self.caret_at(rect, *pos);
                let (lo, hi) = word_range(&self.plain_text(), caret);
                self.selection.select_range(lo, hi, self.len());
                ctx.invalidate_paint();
                ctx.set_handled();
            }
            Event::KeyDown { key, modifiers, .. } => {
                if matches!(key, Key::Tab) {
                    // Tab 只在本块内部还有链接时消费；最后一条之后放行给元素树，
                    // 否则键盘会被困在控件里。
                    if self.cycle_link(modifiers.shift) {
                        ctx.invalidate_paint();
                        ctx.set_handled();
                    }
                    return;
                }
                if let Some(id) = self.link_focus
                    && matches!(key, Key::Enter)
                {
                    ctx.emit(LinkActivated(id));
                    ctx.set_handled();
                    return;
                }
                if self.selectable && self.handle_selection_key(ctx, *key, *modifiers) {
                    ctx.invalidate_paint();
                    ctx.set_handled();
                }
            }
            _ => {}
        }
    }

    fn focusable(&self) -> bool {
        // 有链接就要能被 Tab 到达；开了选区也占一个 Tab 位（否则键盘选不了）。
        self.selectable || self.runs.iter().any(|r| r.link.is_some())
    }

    fn focus_visual(&self) -> bool {
        // 焦点视觉由本控件自绘（链接框 / 整块框），避免框架再套一圈。
        false
    }

    fn accessibility(&self) -> Option<AccessInfo> {
        Some(AccessInfo {
            role: AccessRole::Label,
            name: self.runs.iter().map(|r| r.text.as_str()).collect(),
            value: None,
            checked: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_core::{FontWeight, TextStyle};
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Align, LayoutProps, Modifiers, PointerButton, WidgetId};

    fn white() -> kanesumi_core::Color {
        kanesumi_core::Color::rgb(1.0, 1.0, 1.0)
    }

    fn harness(block: MetroRichTextBlock) -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(400.0, 200.0);
        let id = h.tree.insert_with(
            h.root(),
            block,
            LayoutProps {
                h_align: Align::Start,
                v_align: Align::Start,
                ..LayoutProps::default()
            },
        );
        h.frame();
        (h, id)
    }

    fn block() -> MetroRichTextBlock {
        let style = TextStyle::new(16.0, 22.0, FontWeight::Normal);
        MetroRichTextBlock::new(vec![
            TextRun::new("see ", style, white()),
            TextRun::new("this", style, white()).with_link(9),
        ])
    }

    fn two_links() -> MetroRichTextBlock {
        let style = TextStyle::new(16.0, 22.0, FontWeight::Normal);
        MetroRichTextBlock::new(vec![
            TextRun::new("see ", style, white()),
            TextRun::new("this", style, white()).with_link(9),
            TextRun::new(" and ", style, white()),
            TextRun::new("that", style, white()).with_link(11),
        ])
    }

    /// 光标在 `carets` 里的坐标（控件坐标）。
    fn caret_pos(h: &TestHarness, id: WidgetId, index: usize) -> Point {
        let rect = h.rect(id);
        let b = h.tree.get::<MetroRichTextBlock>(id).unwrap();
        let line = b
            .carets
            .lines
            .iter()
            .find(|l| index >= l.start && index <= l.end)
            .expect("光标下标落在某一行");
        let i = index - line.start;
        Point::new(
            rect.origin.x + line.xs[i],
            rect.origin.y + line.y + line.height / 2.0,
        )
    }

    fn ctrl(_key: char) -> Modifiers {
        Modifiers {
            ctrl: true,
            ..Modifiers::NONE
        }
    }

    /// 量测出正尺寸与链接命中区。
    #[test]
    fn measures_and_collects_links() {
        let (h, id) = harness(block());
        let rect = h.rect(id);
        assert!(rect.size.width > 0.0 && rect.size.height >= 22.0);
        let links = h.tree.get::<MetroRichTextBlock>(id).unwrap().links();
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].id, 9);
        assert!(links[0].rect.size.width > 0.0);
    }

    /// 四种行内样式可共存：量测为正尺寸，链接命中区仍只收集一条。
    #[test]
    fn measures_styled_runs() {
        let style = TextStyle::new(15.0, 22.0, FontWeight::Normal);
        let white = white();
        let block = MetroRichTextBlock::new(vec![
            TextRun::new("斜体 ", style, white).with_italic(true),
            TextRun::new("删除线", style, white).with_strikethrough(true),
            TextRun::new("高亮", style, white)
                .with_highlight(kanesumi_core::Color::rgb(1.0, 0.9, 0.2).with_alpha(0.3)),
            TextRun::new(" code ", style, white).with_code(true),
            TextRun::new("链接", style, white).with_link(3),
        ]);
        let (h, id) = harness(block);
        let rect = h.rect(id);
        assert!(rect.size.width > 0.0 && rect.size.height >= 22.0, "{rect:?}");
        let links = h.tree.get::<MetroRichTextBlock>(id).unwrap().links();
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].id, 3);
    }

    /// 点链接发 LinkActivated；点非链接文字不发。
    #[test]
    fn clicking_link_emits_action() {
        let (mut h, id) = harness(block());
        let rect = h.rect(id);
        let link = h.tree.get::<MetroRichTextBlock>(id).unwrap().links()[0].rect;
        let target = Point::new(
            rect.origin.x + link.origin.x + 1.0,
            rect.origin.y + link.origin.y + link.size.height / 2.0,
        );
        h.click_at(target);
        assert_eq!(h.take::<LinkActivated>(), vec![(id, LinkActivated(9))]);

        // 点在链接左侧的普通文字上：不动作。
        h.click_at(Point::new(rect.origin.x + 1.0, target.y));
        assert!(h.take::<LinkActivated>().is_empty());
    }

    /// 选区缺省关闭：拖动不建选区，Ctrl+C 也不发复制动作。
    #[test]
    fn selection_is_off_by_default() {
        let (mut h, id) = harness(two_links());
        assert!(!h.tree.get::<MetroRichTextBlock>(id).unwrap().selectable);
        // 选区关闭时不做排版几何，直接在块内拖过整段。
        let rect = h.rect(id);
        let a = Point::new(rect.origin.x + 2.0, rect.origin.y + rect.size.height / 2.0);
        let b = Point::new(rect.right() - 2.0, a.y);
        h.press_at(a, PointerButton::Left);
        h.move_to(b);
        h.release_at(b, PointerButton::Left);
        h.frame();
        assert_eq!(
            h.tree.get::<MetroRichTextBlock>(id).unwrap().selection(),
            None
        );
        h.key_with(Key::Char('c'), ctrl('c'));
        assert!(h.take::<CopyRequested>().is_empty());
    }

    /// 跨两个 run 拖选 → Ctrl+C：复制动作等于期望的纯文本。
    #[test]
    fn drag_across_runs_then_ctrl_c_copies_plain_text() {
        let (mut h, id) = harness(block().with_selectable(true));
        let a = caret_pos(&h, id, 1);
        let b = caret_pos(&h, id, 7);
        h.press_at(a, PointerButton::Left);
        h.move_to(b);
        h.release_at(b, PointerButton::Left);
        h.frame();
        assert_eq!(
            h.tree.get::<MetroRichTextBlock>(id).unwrap().selection(),
            Some((1, 7)),
            "选区应跨过 run 边界"
        );
        assert_eq!(
            h.tree.get::<MetroRichTextBlock>(id).unwrap().selected_text(),
            "ee thi"
        );

        h.key_with(Key::Char('c'), ctrl('c'));
        assert_eq!(
            h.take::<CopyRequested>(),
            vec![(id, CopyRequested("ee thi".into()))]
        );
    }

    /// Ctrl+A 全选 → Ctrl+C 取各 run 的显示文字（链接只取文字，不带 URL）。
    #[test]
    fn select_all_copies_display_text_of_links() {
        let (mut h, id) = harness(two_links().with_selectable(true));
        h.tab();
        assert_eq!(h.tree.focused(), Some(id));
        h.key_with(Key::Char('a'), ctrl('a'));
        assert_eq!(
            h.tree.get::<MetroRichTextBlock>(id).unwrap().selected_text(),
            "see this and that"
        );
        h.key_with(Key::Char('c'), ctrl('c'));
        assert_eq!(
            h.take::<CopyRequested>(),
            vec![(id, CopyRequested("see this and that".into()))]
        );
    }

    /// 双击选词：选中的是整个词，Ctrl+C 只复制该词。
    #[test]
    fn double_click_selects_word() {
        let (mut h, id) = harness(block().with_selectable(true));
        let at = caret_pos(&h, id, 5);
        h.double_click_at(at);
        assert_eq!(
            h.tree.get::<MetroRichTextBlock>(id).unwrap().selection(),
            Some((4, 8))
        );
        h.key_with(Key::Char('c'), ctrl('c'));
        assert_eq!(h.take::<CopyRequested>(), vec![(id, CopyRequested("this".into()))]);
    }

    /// Shift 点击从当前光标扩选（不重置锚点）。
    #[test]
    fn shift_click_extends_selection() {
        let (mut h, id) = harness(block().with_selectable(true));
        let a = caret_pos(&h, id, 1);
        let b = caret_pos(&h, id, 6);
        h.click_at(a);
        let shift = Modifiers {
            shift: true,
            ..Modifiers::NONE
        };
        h.tree.pointer_move(b);
        h.tree.pointer_down(b, PointerButton::Left, shift);
        h.tree.pointer_up(b, PointerButton::Left, shift);
        h.frame();
        assert_eq!(
            h.tree.get::<MetroRichTextBlock>(id).unwrap().selection(),
            Some((1, 6)),
            "Shift+按下应以既有光标为锚点扩选"
        );
    }

    /// Tab 两次焦点落到第二个链接，Enter 触发它的动作。
    #[test]
    fn tab_focuses_links_and_enter_activates() {
        let (mut h, id) = harness(two_links());
        h.tab();
        assert_eq!(h.tree.focused(), Some(id), "首次 Tab 聚焦富文本块");
        h.tab();
        assert_eq!(
            h.tree.get::<MetroRichTextBlock>(id).unwrap().focused_link(),
            Some(9)
        );
        h.tab();
        assert_eq!(
            h.tree.get::<MetroRichTextBlock>(id).unwrap().focused_link(),
            Some(11)
        );
        h.shift_tab();
        assert_eq!(
            h.tree.get::<MetroRichTextBlock>(id).unwrap().focused_link(),
            Some(9),
            "Shift+Tab 应退回前一条链接"
        );
        h.tab();
        h.key(Key::Enter);
        assert_eq!(h.take::<LinkActivated>(), vec![(id, LinkActivated(11))]);
    }

    /// 走到最后一个链接后 Tab 放行，焦点离开块（不把键盘困住）。
    #[test]
    fn tab_past_last_link_leaves_the_block() {
        let mut h = TestHarness::new(400.0, 240.0);
        let id = h.tree.insert_with(
            h.root(),
            two_links(),
            LayoutProps {
                h_align: Align::Start,
                v_align: Align::Start,
                ..LayoutProps::default()
            },
        );
        h.tree.insert(
            h.root(),
            crate::MetroButton::new("after"),
        );
        h.frame();
        h.tab();
        h.tab();
        h.tab();
        assert_eq!(
            h.tree.get::<MetroRichTextBlock>(id).unwrap().focused_link(),
            Some(11)
        );
        h.tab();
        assert_ne!(h.tree.focused(), Some(id), "最后一条链接之后应放行 Tab");
    }
}
