// text_selection.rs —— 选区模型的唯一实现（tp-c3c）。
//
// `MetroSelectableText` 与 `MetroRichTextBlock` 共用同一套「锚点 + 光标」状态机：
// 两处各写一份的下场是拖动、Shift 扩选、双击选词在两处行为不同，而用户看到的是
// 同一个符号（文字被选中）。字符下标一律按 `char` 计数 —— 两个控件都按字形位置
// 落光标，按字节切会把中文劈成半个。
//
// 复制动作 `CopyRequested` 也住在这里：富文本复制只取显示文字（链接不另存 URL，
// 与 `MetroSelectableText` 同一条元素树动作），宿主负责落剪贴板。

use kanesumi_element::{Key, Modifiers};

/// 宿主请求复制选中文字。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyRequested(pub String);

/// 常用键的处理结果（上下 / Home / End 由调用方按自己的排版处理）。
pub(crate) enum SelectionKey {
    /// 已消费，需要重画。
    Handled,
    /// 复制请求：已消费。
    Copy(CopyRequested),
    /// 不归选区管，交调用方。
    Unhandled,
}

/// 选区的锚点 + 光标状态机。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct TextSelection {
    /// 选区锚点（None = 只有光标、无选区）。
    anchor: Option<usize>,
    cursor: usize,
    dragging: bool,
}

impl TextSelection {
    /// 有序的选区区间 `(lo, hi)`；只有光标或空选区时为 `None`。
    pub(crate) fn selection(&self) -> Option<(usize, usize)> {
        let anchor = self.anchor?;
        let lo = anchor.min(self.cursor);
        let hi = anchor.max(self.cursor);
        (lo != hi).then_some((lo, hi))
    }

    pub(crate) fn cursor(&self) -> usize {
        self.cursor
    }

    pub(crate) fn selected_text(&self, text: &str) -> String {
        let Some((lo, hi)) = self.selection() else {
            return String::new();
        };
        text.chars().skip(lo).take(hi - lo).collect()
    }

    pub(crate) fn select_all(&mut self, len: usize) {
        if len == 0 {
            self.reset();
            return;
        }
        self.anchor = Some(0);
        self.cursor = len;
    }

    /// 指定区间（双击选词 / 程序化预选）。
    pub(crate) fn select_range(&mut self, lo: usize, hi: usize, len: usize) {
        let lo = lo.min(len);
        let hi = hi.min(len);
        if lo == hi {
            self.reset();
            return;
        }
        self.anchor = Some(lo);
        self.cursor = hi;
    }

    pub(crate) fn clear(&mut self) {
        self.anchor = None;
    }

    /// 文本换了：锚点与光标一起回到起点。
    pub(crate) fn reset(&mut self) {
        self.anchor = None;
        self.cursor = 0;
        self.dragging = false;
    }

    pub(crate) fn is_dragging(&self) -> bool {
        self.dragging
    }

    pub(crate) fn begin_drag(&mut self) {
        self.dragging = true;
    }

    pub(crate) fn end_drag(&mut self) {
        self.dragging = false;
    }

    /// 指针落点：`drag` 时以**按下时的光标**为锚点（与文字编辑器一致，
    /// 锚点不会在每次移动时被重置）。
    pub(crate) fn place(&mut self, pos: usize, drag: bool, len: usize) {
        if drag {
            if self.anchor.is_none() {
                self.anchor = Some(self.cursor);
            }
            self.cursor = pos.min(len);
        } else {
            self.cursor = pos.min(len);
            self.anchor = None;
        }
    }

    /// Shift + 落点 / Shift + 方向键：保留既有锚点，只动光标。
    pub(crate) fn extend_to(&mut self, pos: usize, len: usize) {
        if self.anchor.is_none() {
            self.anchor = Some(self.cursor);
        }
        self.cursor = pos.min(len);
    }

    pub(crate) fn move_to(&mut self, pos: usize, select: bool, len: usize) {
        if select {
            self.extend_to(pos, len);
        } else {
            self.clear();
            self.cursor = pos.min(len);
        }
    }

    /// Ctrl+A / Ctrl+C / Esc / 左右键。
    ///
    /// 不处理上下与 Home / End：富文本与纯文本的换行几何不同，垂直移动必须由
    /// 各自的排版结果回答（参 `RichCaretMap::move_vertical`、`EditorLayout::move_vertical`）。
    pub(crate) fn handle_common_key(
        &mut self,
        key: Key,
        modifiers: &Modifiers,
        text: &str,
    ) -> SelectionKey {
        let len = text.chars().count();
        if modifiers.ctrl {
            return match key {
                Key::Char('a' | 'A') => {
                    self.select_all(len);
                    SelectionKey::Handled
                }
                Key::Char('c' | 'C') => {
                    let text = self.selected_text(text);
                    if text.is_empty() {
                        SelectionKey::Handled
                    } else {
                        SelectionKey::Copy(CopyRequested(text))
                    }
                }
                _ => SelectionKey::Unhandled,
            };
        }
        match key {
            Key::Left => {
                self.move_to(self.cursor.saturating_sub(1), modifiers.shift, len);
                SelectionKey::Handled
            }
            Key::Right => {
                self.move_to((self.cursor + 1).min(len), modifiers.shift, len);
                SelectionKey::Handled
            }
            Key::Escape => {
                self.clear();
                SelectionKey::Handled
            }
            _ => SelectionKey::Unhandled,
        }
    }
}

/// 双击选词：返回 `(lo, hi)` 字符区间。
///
/// 连续同类字符成词：空白成段、字母数字（含 CJK）成词，其余标点逐字符。
/// 只借用 `Unicode` 的 `is_alphanumeric` / `is_whitespace`，不引入分词依赖。
pub(crate) fn word_range(text: &str, pos: usize) -> (usize, usize) {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return (0, 0);
    }
    let pos = pos.min(chars.len() - 1);
    let class = char_class(chars[pos]);
    if class == Class::Other {
        return (pos, pos + 1);
    }
    let mut lo = pos;
    let mut hi = pos + 1;
    while lo > 0 && char_class(chars[lo - 1]) == class {
        lo -= 1;
    }
    while hi < chars.len() && char_class(chars[hi]) == class {
        hi += 1;
    }
    (lo, hi)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Space,
    Word,
    Other,
}

fn char_class(c: char) -> Class {
    if c.is_whitespace() {
        Class::Space
    } else if c.is_alphanumeric() || c == '_' {
        Class::Word
    } else {
        Class::Other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_selection_keeps_anchor() {
        let mut s = TextSelection::default();
        s.place(2, false, 10);
        s.begin_drag();
        s.place(5, true, 10);
        s.place(7, true, 10);
        assert_eq!(s.selection(), Some((2, 7)));
        assert_eq!(s.selected_text("abcdefghij"), "cdefg");
    }

    #[test]
    fn shift_move_without_anchor_starts_from_cursor() {
        let mut s = TextSelection::default();
        s.place(3, false, 10);
        s.extend_to(6, 10);
        assert_eq!(s.selection(), Some((3, 6)));
    }

    #[test]
    fn ctrl_a_then_ctrl_c_copies_whole_text() {
        let mut s = TextSelection::default();
        let mods = Modifiers {
            ctrl: true,
            ..Modifiers::NONE
        };
        assert!(matches!(
            s.handle_common_key(Key::Char('a'), &mods, "你好"),
            SelectionKey::Handled
        ));
        match s.handle_common_key(Key::Char('c'), &mods, "你好") {
            SelectionKey::Copy(req) => assert_eq!(req, CopyRequested("你好".into())),
            _ => panic!("应按 Ctrl+C 发复制请求"),
        }
    }

    #[test]
    fn double_click_word_range_covers_word() {
        let text = "点这里看链接：示例链接";
        let pos = text.chars().count() - 2;
        let (lo, hi) = word_range(text, pos);
        let picked: String = text.chars().skip(lo).take(hi - lo).collect();
        assert_eq!(picked, "示例链接");
    }

    #[test]
    fn double_click_on_space_keeps_it_separate() {
        assert_eq!(word_range("ab  cd", 2), (2, 4));
    }
}
