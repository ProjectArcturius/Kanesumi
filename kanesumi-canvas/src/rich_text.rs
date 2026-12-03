// rich_text.rs —— 富文本排版：多 run 连续换行、行内样式与颜色、链接命中、装饰线。
//
// 与纯文本共用同一套字形缓存与放置约定（`glyph_key` / `tune_glyph_bitmap`），
// 差别只在「一行由多个样式片段组成」：换行按 token 贪心填充，行盒取该行最大
// 字号的行高，所有片段共享同一基线。
//
// 本期边界（参 docs/THIRD_PARTY_PLAN.md §Ⅲ P2）：
// - 只读展示；跨 run 选区与富文本编辑未做。
// - 斜体：字体栈有真斜体面就用（`TextEngine::shape_line_styled`），没有则按
//   `OBLIQUE_SHEAR` 合成斜切；等宽：栈内有等宽面就用，否则回落主字面（报告里划线）。
// - 段落方向按 LTR 排版；RTL 段落留待后续。
// - 下划线 / 删除线 / 行内代码内衬是临时值，已登记 docs/CANON_VS_TEMPORARY.md。

use std::collections::HashMap;

use unicode_segmentation::UnicodeSegmentation;

use crate::glyph_layout::{GlyphKey, TextRenderTuning, glyph_key, tune_glyph_bitmap};
use crate::text::{FontStyle, GlyphMetrics, TextEngine};
use crate::word_wrap::is_cjk;
use crate::{TextAlign, TextOverflow, TextRun};
use kanesumi_core::{Color, Point, Rect, Size, TextStyle};

/// 行宽比较容差（与 `TextEngine` 排版器的 FIT_EPSILON 同量级）。
const FIT_EPS: f32 = 0.01;

/// 合成斜切斜率（tan θ ≈ 12°）。字体栈里没有真斜体面时的通用做法（GTK / Qt 的
/// 合成 oblique 同量级）；取值登记 `docs/CANON_VS_TEMPORARY.md` T50。
const OBLIQUE_SHEAR: f32 = 0.21;

/// 合成斜切在缓存键的判别位：置在 `font_id` 最高位。字形位图缓存（`GlyphKey`）
/// 不区分「斜切与否」就无法让同一字同时出现在正体与斜体 run 里；而真实字体下标
/// 远小于 1<<31，置位不会撞车。渲染端只用该键查位图，不据此回查字体。
const SYNTHETIC_ITALIC_BIT: u32 = 1 << 31;

/// 行内代码左右内衬（逻辑像素）。临时值，登记 T52。
const CODE_PADDING: f32 = 2.0;

/// 行内代码底色不透明度：由文字色派生，深底浅字出浅底、浅底深字出深底，
/// 不引入新的主题令牌。临时值，登记 T52。
const CODE_BG_ALPHA: f32 = 0.12;

/// 一个已放置的富文本字形（逻辑坐标 + 自己的颜色）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RichGlyph {
    pub key: GlyphKey,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub color: Color,
}

/// 下划线（逻辑坐标的实心矩形）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RichUnderline {
    pub rect: Rect,
    pub color: Color,
}

/// 删除线（与下划线共用 `rule_geometry` 与 `rule_rect`，只有线位不同）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RichStrikeout {
    pub rect: Rect,
    pub color: Color,
}

/// 背景色块（高亮 / 行内代码衬底）。先画它再画字，与字形同属一条排版结果。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RichBackground {
    pub rect: Rect,
    pub color: Color,
}

/// 链接命中区（同一行内相邻的同 id 片段已合并）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RichLinkSpan {
    pub id: u32,
    pub rect: Rect,
}

/// 富文本排版结果：字形、装饰、链接命中区与内容尺寸。
///
/// 绘制顺序是契约：`backgrounds` → `underlines` / `strikeouts` → `glyphs`。
/// 三条渲染路径（CPU 光栅 / GPU v1 / CanvasV2）都按这个序消费同一条结果。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RichTextLayout {
    pub glyphs: Vec<RichGlyph>,
    pub underlines: Vec<RichUnderline>,
    pub strikeouts: Vec<RichStrikeout>,
    pub backgrounds: Vec<RichBackground>,
    pub links: Vec<RichLinkSpan>,
    pub size: Size,
    pub truncated: bool,
}

#[derive(Clone, Default)]
struct Piece {
    run: usize,
    text: String,
}

#[derive(Clone, Default)]
struct Line {
    pieces: Vec<Piece>,
    width: f32,
}

struct Atom {
    run: usize,
    text: String,
    width: f32,
    space: bool,
}

/// 排版一段富文本。参数语义与 `layout_text_glyphs` 一致：
/// `rect` 为逻辑坐标的文本框，`scale` 只影响字形光栅化尺寸。
#[allow(clippy::too_many_arguments)]
pub fn layout_rich_text(
    engine: &TextEngine,
    glyph_bitmaps: &mut HashMap<GlyphKey, (GlyphMetrics, Vec<u8>)>,
    runs: &[TextRun],
    rect: Rect,
    align: TextAlign,
    wrap: bool,
    max_lines: Option<usize>,
    overflow: TextOverflow,
    scale: f32,
    tuning: TextRenderTuning,
) -> RichTextLayout {
    if runs.is_empty() || runs.iter().all(|r| r.text.is_empty()) {
        return RichTextLayout {
            glyphs: Vec::new(),
            underlines: Vec::new(),
            strikeouts: Vec::new(),
            backgrounds: Vec::new(),
            links: Vec::new(),
            size: Size::new(0.0, 0.0),
            truncated: false,
        };
    }
    let (lines, metrics, truncated) = build_layout(engine, runs, rect, wrap, max_lines, overflow);
    if lines.is_empty() {
        return RichTextLayout {
            glyphs: Vec::new(),
            underlines: Vec::new(),
            strikeouts: Vec::new(),
            backgrounds: Vec::new(),
            links: Vec::new(),
            size: Size::new(0.0, 0.0),
            truncated,
        };
    }

    place(
        engine,
        glyph_bitmaps,
        runs,
        &lines,
        &metrics,
        rect,
        align,
        scale,
        tuning,
        truncated,
    )
}

/// 量测结果：内容尺寸 + 链接命中区（坐标相对文本框左上角）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RichTextMetrics {
    pub size: Size,
    pub links: Vec<RichLinkSpan>,
}

/// 只量测不落字形：控件 `measure` 用，避免为求尺寸把整段字 rasterize 一遍。
pub fn measure_rich_text(
    engine: &TextEngine,
    runs: &[TextRun],
    max_width: f32,
    align: TextAlign,
    wrap: bool,
    max_lines: Option<usize>,
    overflow: TextOverflow,
) -> RichTextMetrics {
    let rect = Rect::new(0.0, 0.0, max_width, f32::INFINITY);
    let (lines, metrics, _) = build_layout(engine, runs, rect, wrap, max_lines, overflow);
    let width = lines.iter().map(|l| l.width).fold(0.0f32, f32::max);
    let height = metrics.iter().map(|m| m.advance).sum();
    let mut links: Vec<RichLinkSpan> = Vec::new();
    let mut y = 0.0f32;
    for (line, m) in lines.iter().zip(&metrics) {
        let x0 = match align {
            TextAlign::Left => 0.0,
            TextAlign::Center => (max_width - line.width) / 2.0,
            TextAlign::Right => max_width - line.width,
        };
        let mut pen = x0;
        for piece in &line.pieces {
            let run = &runs[piece.run];
            let pw = engine.measure_with_spacing_styled(
                &piece.text,
                run.style.size,
                run.style.letter_spacing_em,
                run.style.weight,
                run_font_style(run),
            );
            if let Some(id) = run.link {
                let span = Rect::new(pen, y, pw, m.advance);
                if let Some(last) = links.last_mut()
                    && last.id == id
                    && (last.rect.origin.y - y).abs() < 0.5
                {
                    let right = last.rect.right().max(span.right());
                    last.rect = Rect::new(
                        last.rect.origin.x,
                        last.rect.origin.y,
                        right - last.rect.origin.x,
                        last.rect.size.height,
                    );
                } else {
                    links.push(RichLinkSpan { id, rect: span });
                }
            }
            pen += pw;
        }
        y += m.advance;
    }
    RichTextMetrics { size: Size::new(width, height), links }
}

/// 一行在选区坐标系里的位置：源文本字符区间与每个字符的左边界。
///
/// `start..=end` 是**源文本**（各 run 顺序拼接）的字符下标；软换行会让相邻两行的
/// 区间不连续（换行符本身不属于任何一行）。`xs[i]` 是 `start + i` 处光标的行内 x。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RichLineCarets {
    pub start: usize,
    pub end: usize,
    pub y: f32,
    pub height: f32,
    pub xs: Vec<f32>,
}

/// 富文本选区几何：命中、垂直移动与高亮切片都只认这一份结果。
///
/// 与 `layout_rich_text` 共用同一次 `build_layout`（同一份断行与行盒），差别只在
/// 这里不落字形位图，而把每个字符映射回源文本下标并累计光标位。
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct RichCaretMap {
    pub lines: Vec<RichLineCarets>,
    /// 源文本字符总数（各 run 之和）。
    pub len: usize,
}

impl RichCaretMap {
    /// 指针命中：先按 y 选行，再按 x 取最近的光标位。
    pub fn hit(&self, point: Point) -> usize {
        let Some(idx) = self.line_at_y(point.y) else {
            return 0;
        };
        self.hit_in_line(idx, point.x)
    }

    fn line_at_y(&self, y: f32) -> Option<usize> {
        if self.lines.is_empty() {
            return None;
        }
        let mut idx = 0;
        for (i, line) in self.lines.iter().enumerate() {
            if y >= line.y {
                idx = i;
            }
        }
        Some(idx)
    }

    fn hit_in_line(&self, idx: usize, x: f32) -> usize {
        let line = &self.lines[idx];
        let mut best = 0;
        let mut best_d = f32::INFINITY;
        for (i, &cx) in line.xs.iter().enumerate() {
            let d = (cx - x).abs();
            if d < best_d {
                best_d = d;
                best = i;
            }
        }
        line.start + best
    }

    /// 光标所在行下标（落在换行缝里时归属前一行）。
    pub fn line_of(&self, pos: usize) -> Option<usize> {
        if self.lines.is_empty() {
            return None;
        }
        let mut idx = 0;
        for (i, line) in self.lines.iter().enumerate() {
            if line.start <= pos {
                idx = i;
            }
        }
        Some(idx)
    }

    /// 光标位：`(行下标, 行内 x)`。
    pub fn caret_point(&self, pos: usize) -> Option<(usize, f32)> {
        let idx = self.line_of(pos)?;
        let line = &self.lines[idx];
        let i = pos.saturating_sub(line.start).min(line.xs.len().saturating_sub(1));
        Some((idx, line.xs.get(i).copied().unwrap_or(0.0)))
    }

    /// 上下移动：保持列位置，落到目标行的最近字符边界。
    pub fn move_vertical(&self, pos: usize, delta: isize) -> usize {
        let Some((idx, x)) = self.caret_point(pos) else {
            return pos;
        };
        let target = (idx as isize + delta).clamp(0, self.lines.len() as isize - 1) as usize;
        self.hit_in_line(target, x)
    }

    /// 选区高亮切片：每个视觉行一段（跨行自动断开）。
    pub fn selection_rects(&self, lo: usize, hi: usize) -> Vec<Rect> {
        let (lo, hi) = (lo.min(hi), lo.max(hi));
        let mut out = Vec::new();
        for line in &self.lines {
            let a = lo.max(line.start);
            let b = hi.min(line.end);
            if a >= b {
                continue;
            }
            let x0 = line.xs.get(a - line.start).copied().unwrap_or(0.0);
            let x1 = line.xs.get(b - line.start).copied().unwrap_or(x0);
            out.push(Rect::new(x0.min(x1), line.y, (x1 - x0).abs(), line.height));
        }
        out
    }
}

/// 计算选区几何（坐标相对文本框左上角）。参数语义与 `measure_rich_text` 一致。
pub fn rich_text_carets(
    engine: &TextEngine,
    runs: &[TextRun],
    max_width: f32,
    align: TextAlign,
    wrap: bool,
    max_lines: Option<usize>,
    overflow: TextOverflow,
) -> RichCaretMap {
    let len = runs.iter().map(|r| r.text.chars().count()).sum();
    let rect = Rect::new(0.0, 0.0, max_width, f32::INFINITY);
    let (lines, metrics, _) = build_layout(engine, runs, rect, wrap, max_lines, overflow);
    let mut starts = Vec::with_capacity(runs.len());
    let mut acc = 0usize;
    for run in runs {
        starts.push(acc);
        acc += run.text.chars().count();
    }
    // 每个 run 已映射到的字符下标（源文本全局下标）：片段按顺序消费，不会回退。
    let mut cursor = starts.clone();
    let mut out = Vec::with_capacity(lines.len());
    let mut y = 0.0f32;
    for (line, m) in lines.iter().zip(&metrics) {
        let x0 = match align {
            TextAlign::Left => 0.0,
            TextAlign::Center => (max_width - line.width) / 2.0,
            TextAlign::Right => max_width - line.width,
        };
        // 已消费的源字符总数 = 下一行的起点（未开始的 run 贡献 0）。
        let start: usize = cursor.iter().zip(&starts).map(|(c, s)| c - s).sum();
        let mut entries: Vec<(usize, f32)> = Vec::new();
        let mut pen = x0;
        let mut end_x = x0;
        for piece in &line.pieces {
            let run = &runs[piece.run];
            let src: Vec<char> = run.text.chars().collect();
            let bounds = piece_cluster_carets(engine, run, &piece.text);
            let adv = bounds.last().map(|b| b.1).unwrap_or(0.0);
            let mut local = cursor[piece.run] - starts[piece.run];
            for (byte, ch) in piece.text.char_indices() {
                // 被裁掉的空白与换行符不在任何一行里：在源文本里向后跳过它们。
                let mut found = None;
                while local < src.len() {
                    let sc = src[local];
                    if sc == ch || (sc.is_whitespace() && ch.is_whitespace()) {
                        found = Some(local);
                        break;
                    }
                    local += 1;
                }
                let Some(si) = found else { break };
                entries.push((starts[piece.run] + si, pen + caret_in(&bounds, byte)));
                end_x = pen + caret_in(&bounds, byte + ch.len_utf8());
                local = si + 1;
            }
            cursor[piece.run] = starts[piece.run] + local;
            pen += adv;
        }
        let end = entries.last().map(|e| e.0 + 1).unwrap_or(start);
        // 每行补齐成连续的光标表：源文本里落在本行但没被映射的字符沿用前一光标位。
        let mut xs = Vec::with_capacity(end.saturating_sub(start) + 1);
        let mut last_x = entries.first().map(|e| e.1).unwrap_or(x0);
        let mut next = 0usize;
        for g in start..=end {
            while next < entries.len() && entries[next].0 < g {
                next += 1;
            }
            if g == end {
                xs.push(end_x);
                break;
            }
            if next < entries.len() && entries[next].0 == g {
                last_x = entries[next].1;
                next += 1;
            }
            xs.push(last_x);
        }
        out.push(RichLineCarets {
            start,
            end,
            y,
            height: m.advance,
            xs,
        });
        y += m.advance;
    }
    RichCaretMap { lines: out, len }
}

/// 单个片段的簇光标表：`(片内字节偏移, 相对片段起点的 x)`，末项是片段终点。
/// 与绘制同走 `shape_line_styled`，字距推进与字形位置同源。
fn piece_cluster_carets(engine: &TextEngine, run: &TextRun, text: &str) -> Vec<(usize, f32)> {
    let mut out: Vec<(usize, f32)> = Vec::new();
    let mut pen = 0.0f32;
    for g in engine.shape_line_styled(
        text,
        run.style.size,
        run.style.letter_spacing_em,
        run.style.weight,
        run_font_style(run),
    ) {
        let b = g.cluster as usize;
        if out.last().map(|e| e.0) != Some(b) {
            out.push((b, pen));
        }
        pen += g.x_advance;
    }
    out.push((text.len(), pen));
    out
}

/// 字节偏移处的行内光标位（落在簇中间时取前一个簇边界）。
fn caret_in(bounds: &[(usize, f32)], byte: usize) -> f32 {
    let mut x = 0.0;
    for (b, cx) in bounds {
        if *b <= byte {
            x = *cx;
        } else {
            break;
        }
    }
    x
}

fn build_layout(
    engine: &TextEngine,
    runs: &[TextRun],
    rect: Rect,
    wrap: bool,
    max_lines: Option<usize>,
    overflow: TextOverflow,
) -> (Vec<Line>, Vec<LineMetric>, bool) {
    if runs.is_empty() || runs.iter().all(|r| r.text.is_empty()) {
        return (Vec::new(), Vec::new(), false);
    }
    let base = runs.first().map(|r| r.style).unwrap_or_else(default_style);
    let mut widths: Widths = HashMap::new();
    let paragraphs = atomize(engine, runs, wrap, &mut widths);
    let mut lines = build_lines(engine, runs, &paragraphs, rect.size.width, wrap, &mut widths);

    // 行宽以实际塑形宽度为准（token 量测只用于断行；片段的 kerning 以整段为准）。
    for line in &mut lines {
        line.width = 0.0;
        for piece in &line.pieces {
            let run = &runs[piece.run];
            line.width += engine.measure_with_spacing_styled(
                &piece.text,
                run.style.size,
                run.style.letter_spacing_em,
                run.style.weight,
                run_font_style(run),
            );
        }
    }

    // 高度上限：逐行累计，至少保留一行（与纯文本「半行可见好过空白」一致）。
    let mut metrics: Vec<LineMetric> = lines
        .iter()
        .map(|line| line_metric(engine, runs, line, base))
        .collect();
    let mut truncated = false;
    if wrap && rect.size.height > 0.0 && rect.size.height.is_finite() {
        let mut total = 0.0;
        let mut keep = 0;
        for m in &metrics {
            if keep > 0 && total + m.advance > rect.size.height + FIT_EPS {
                break;
            }
            total += m.advance;
            keep += 1;
        }
        if keep < lines.len() {
            lines.truncate(keep);
            metrics.truncate(keep);
            truncated = true;
        }
    }
    if let Some(limit) = max_lines
        && lines.len() > limit
    {
        lines.truncate(limit);
        metrics.truncate(limit);
        truncated = true;
    }

    // 末行省略号：截断或单行超宽时从尾部逐字回退。
    let last_over = lines.last().is_some_and(|l| l.width > rect.size.width + FIT_EPS);
    if overflow == TextOverflow::Ellipsis && (truncated || last_over) {
        if let Some(last) = lines.last_mut() {
            ellipsize(engine, runs, last, rect.size.width, &mut widths);
            if let Some(m) = metrics.last_mut() {
                *m = line_metric(engine, runs, last, base);
            }
        }
        truncated = true;
    }
    (lines, metrics, truncated)
}

fn default_style() -> TextStyle {
    TextStyle::new(14.0, 18.0, kanesumi_core::FontWeight::Normal)
}

/// 把 run 序列拆成段落 → token。CJK 逐字可断，西文按词，空白单独成 token；
/// `wrap == false` 时换行当空格，整段只排一行。
fn atomize(
    engine: &TextEngine,
    runs: &[TextRun],
    wrap: bool,
    widths: &mut Widths,
) -> Vec<Vec<Atom>> {
    let mut paragraphs = vec![Vec::new()];
    for (run_idx, run) in runs.iter().enumerate() {
        let mut word = String::new();
        let mut space = String::new();
        for ch in run.text.chars() {
            if ch == '\n' {
                {
                    let para = paragraphs.last_mut().expect("段落表非空");
                    push_atom(engine, runs, run_idx, &mut word, false, widths, para);
                    push_atom(engine, runs, run_idx, &mut space, true, widths, para);
                }
                if wrap {
                    paragraphs.push(Vec::new());
                } else {
                    space.push(' ');
                }
            } else if ch.is_whitespace() {
                let para = paragraphs.last_mut().expect("段落表非空");
                push_atom(engine, runs, run_idx, &mut word, false, widths, para);
                space.push(ch);
            } else if is_cjk(ch) {
                let para = paragraphs.last_mut().expect("段落表非空");
                push_atom(engine, runs, run_idx, &mut word, false, widths, para);
                push_atom(engine, runs, run_idx, &mut space, true, widths, para);
                let mut text = String::new();
                text.push(ch);
                let width = measure(engine, runs, &text, run_idx, widths);
                para.push(Atom { run: run_idx, text, width, space: false });
            } else {
                let para = paragraphs.last_mut().expect("段落表非空");
                push_atom(engine, runs, run_idx, &mut space, true, widths, para);
                word.push(ch);
            }
        }
        let para = paragraphs.last_mut().expect("段落表非空");
        push_atom(engine, runs, run_idx, &mut word, false, widths, para);
        push_atom(engine, runs, run_idx, &mut space, true, widths, para);
    }
    paragraphs
}

fn push_atom(
    engine: &TextEngine,
    runs: &[TextRun],
    run: usize,
    buf: &mut String,
    space: bool,
    widths: &mut Widths,
    out: &mut Vec<Atom>,
) {
    if buf.is_empty() {
        return;
    }
    let text = std::mem::take(buf);
    let width = measure(engine, runs, &text, run, widths);
    out.push(Atom { run, text, width, space });
}

/// 量测缓存：外层按 run 分表，内层用 `&str` 查询，重复 CJK 字不反复分配。
type Widths = HashMap<usize, HashMap<String, f32>>;

/// run 的面偏好：斜体与行内代码（等宽）都走 `TextEngine` 的同一条选面规则。
fn run_font_style(run: &TextRun) -> FontStyle {
    FontStyle::plain()
        .with_italic(run.italic)
        .with_monospace(run.code)
}

/// 单段宽度（含该 run 的斜体 / 等宽面偏好）。量测与落字必须同源，否则斜体链接
/// 的命中区会与字形错位。
fn measure(
    engine: &TextEngine,
    runs: &[TextRun],
    text: &str,
    run: usize,
    widths: &mut Widths,
) -> f32 {
    let table = widths.entry(run).or_default();
    if let Some(w) = table.get(text) {
        return *w;
    }
    let style = runs[run].style;
    let w = engine.measure_with_spacing_styled(
        text,
        style.size,
        style.letter_spacing_em,
        style.weight,
        run_font_style(&runs[run]),
    );
    table.insert(text.to_string(), w);
    w
}

fn build_lines(
    engine: &TextEngine,
    runs: &[TextRun],
    paragraphs: &[Vec<Atom>],
    max_w: f32,
    wrap: bool,
    widths: &mut Widths,
) -> Vec<Line> {
    let mut lines = Vec::new();
    for atoms in paragraphs {
        let mut line = Line::default();
        for atom in atoms {
            if atom.space && line.pieces.is_empty() {
                continue;
            }
            if line.width + atom.width <= max_w + FIT_EPS || !wrap {
                push_piece(&mut line, atom);
                continue;
            }
            if line.pieces.is_empty() {
                hard_break_atom(engine, runs, atom, max_w, widths, &mut lines, &mut line);
                continue;
            }
            trim_trailing_space(&mut line);
            lines.push(std::mem::take(&mut line));
            if atom.space {
                continue;
            }
            if atom.width > max_w + FIT_EPS {
                hard_break_atom(engine, runs, atom, max_w, widths, &mut lines, &mut line);
            } else {
                push_piece(&mut line, atom);
            }
        }
        trim_trailing_space(&mut line);
        lines.push(line);
    }
    lines
}

fn push_piece(line: &mut Line, atom: &Atom) {
    if let Some(last) = line.pieces.last_mut()
        && last.run == atom.run
    {
        last.text.push_str(&atom.text);
    } else {
        line.pieces.push(Piece { run: atom.run, text: atom.text.clone() });
    }
    line.width += atom.width;
}

fn trim_trailing_space(line: &mut Line) {
    while let Some(last) = line.pieces.last_mut() {
        let trimmed = last.text.trim_end();
        if trimmed.len() == last.text.len() {
            break;
        }
        last.text.truncate(trimmed.len());
        if last.text.is_empty() {
            line.pieces.pop();
        } else {
            break;
        }
    }
}

/// 单个 token 比整行还宽时，按字素硬断（西文长单词 / URL）。
fn hard_break_atom(
    engine: &TextEngine,
    runs: &[TextRun],
    atom: &Atom,
    max_w: f32,
    widths: &mut Widths,
    lines: &mut Vec<Line>,
    line: &mut Line,
) {
    for g in atom.text.graphemes(true) {
        let w = measure(engine, runs, g, atom.run, widths);
        if !line.pieces.is_empty() && line.width + w > max_w + FIT_EPS {
            trim_trailing_space(line);
            lines.push(std::mem::take(line));
        }
        if let Some(last) = line.pieces.last_mut()
            && last.run == atom.run
        {
            last.text.push_str(g);
        } else {
            line.pieces.push(Piece { run: atom.run, text: g.to_string() });
        }
        line.width += w;
    }
}

struct LineMetric {
    ascent: f32,
    descent: f32,
    advance: f32,
}

fn line_metric(engine: &TextEngine, runs: &[TextRun], line: &Line, base: TextStyle) -> LineMetric {
    if line.pieces.is_empty() {
        let ascent = engine.ascent(base.size);
        let descent = (engine.line_height(base.size) - ascent).max(0.0);
        return LineMetric {
            ascent,
            descent,
            advance: base.line_height.max(ascent + descent),
        };
    }
    let mut ascent = 0.0f32;
    let mut descent = 0.0f32;
    let mut line_height = 0.0f32;
    let mut seen = std::collections::HashSet::new();
    for piece in &line.pieces {
        if !seen.insert(piece.run) {
            continue;
        }
        let style = runs[piece.run].style;
        let a = engine.ascent(style.size);
        let d = (engine.line_height(style.size) - a).max(0.0);
        ascent = ascent.max(a);
        descent = descent.max(d);
        line_height = line_height.max(style.line_height);
    }
    LineMetric {
        ascent,
        descent,
        advance: line_height.max(ascent + descent),
    }
}

/// 末行省略：从尾部逐字素回退到「内容 + …」放得下为止。
fn ellipsize(
    engine: &TextEngine,
    runs: &[TextRun],
    line: &mut Line,
    max_w: f32,
    widths: &mut Widths,
) {
    let run = line.pieces.last().map(|p| p.run).unwrap_or(0);
    let ellipsis_w = measure(engine, runs, "…", run, widths);
    while line.width + ellipsis_w > max_w + FIT_EPS {
        let Some(last) = line.pieces.last_mut() else { break };
        let Some((idx, _)) = last.text.grapheme_indices(true).next_back() else {
            line.pieces.pop();
            continue;
        };
        let g = last.text[idx..].to_string();
        let w = measure(engine, runs, &g, last.run, widths);
        last.text.truncate(idx);
        line.width -= w;
        if last.text.is_empty() {
            line.pieces.pop();
        }
    }
    if let Some(last) = line.pieces.last_mut()
        && last.run == run
    {
        last.text.push('…');
    } else {
        line.pieces.push(Piece { run, text: "…".into() });
    }
    line.width += ellipsis_w;
}

#[allow(clippy::too_many_arguments)]
fn place(
    engine: &TextEngine,
    glyph_bitmaps: &mut HashMap<GlyphKey, (GlyphMetrics, Vec<u8>)>,
    runs: &[TextRun],
    lines: &[Line],
    metrics: &[LineMetric],
    rect: Rect,
    align: TextAlign,
    scale: f32,
    tuning: TextRenderTuning,
    truncated: bool,
) -> RichTextLayout {
    let inv = 1.0 / scale;
    let mut glyphs = Vec::new();
    let mut underlines = Vec::new();
    let mut strikeouts = Vec::new();
    let mut backgrounds: Vec<RichBackground> = Vec::new();
    let mut links: Vec<RichLinkSpan> = Vec::new();
    let mut y = rect.origin.y;
    let mut max_w = 0.0f32;
    for (line, m) in lines.iter().zip(metrics) {
        max_w = max_w.max(line.width);
        let x0 = match align {
            TextAlign::Left => rect.origin.x,
            TextAlign::Center => rect.origin.x + (rect.size.width - line.width) / 2.0,
            TextAlign::Right => rect.origin.x + rect.size.width - line.width,
        };
        let baseline = y + m.ascent;
        let mut pen = x0;
        for piece in &line.pieces {
            let run = &runs[piece.run];
            let start = pen;
            for g in engine.shape_line_styled(
                &piece.text,
                run.style.size,
                run.style.letter_spacing_em,
                run.style.weight,
                run_font_style(run),
            ) {
                let size_phys = run.style.size * scale;
                // 斜体面缺失 → 合成斜切。位图在排版期切一次、进字形缓存，三条渲染
                // 路径读同一份（与「同一 layout_rich_text 结果」的契约一致）。
                let synthetic = run.italic && !engine.face_is_italic(g.font_id);
                let font_bits = if synthetic {
                    g.font_id | SYNTHETIC_ITALIC_BIT
                } else {
                    g.font_id
                };
                let key = glyph_key(engine.identity(), font_bits, g.glyph_id, size_phys);
                let gm = glyph_metrics(
                    engine,
                    glyph_bitmaps,
                    key,
                    g.font_id,
                    g.glyph_id,
                    size_phys,
                    tuning,
                    synthetic,
                );
                if gm.width > 0 && gm.height > 0 {
                    glyphs.push(RichGlyph {
                        key,
                        x: pen + g.x_offset + gm.xmin as f32 * inv,
                        y: baseline
                            - g.y_offset
                            - gm.ymin as f32 * inv
                            - gm.height as f32 * inv,
                        w: gm.width as f32 * inv,
                        h: gm.height as f32 * inv,
                        color: run.color,
                    });
                }
                pen += g.x_advance;
            }
            // 背景：高亮 / 行内代码衬底。piece 本身就落在单个视觉行上，跨行断开
            // 是「每行一段」的直接结果，不需要额外切分。
            let bg = if run.code {
                Some(run.color.with_alpha(CODE_BG_ALPHA))
            } else {
                run.highlight
            };
            if let Some(color) = bg {
                let pad = if run.code { CODE_PADDING } else { 0.0 };
                backgrounds.push(RichBackground {
                    rect: Rect::new(start - pad, y, (pen - start) + pad * 2.0, m.advance),
                    color,
                });
            }
            let geom = rule_geometry(engine, run.style.size, m.descent);
            if run.underline || run.link.is_some() {
                underlines.push(RichUnderline {
                    rect: rule_rect(start, pen, baseline, geom.underline_top, geom.thickness),
                    color: run.color,
                });
            }
            if run.strikethrough {
                // 删除线以字体 strikeout 度量为线中心；矩形顶边再上推半个线粗。
                let top = -geom.strike_center - geom.thickness * 0.5;
                strikeouts.push(RichStrikeout {
                    rect: rule_rect(start, pen, baseline, top, geom.thickness),
                    color: run.color,
                });
            }
            if let Some(id) = run.link {
                let span = Rect::new(start, y, pen - start, m.advance);
                if let Some(last) = links.last_mut()
                    && last.id == id
                    && (last.rect.origin.y - y).abs() < 0.5
                {
                    let right = last.rect.right().max(span.right());
                    last.rect = Rect::new(
                        last.rect.origin.x,
                        last.rect.origin.y,
                        right - last.rect.origin.x,
                        last.rect.size.height,
                    );
                } else {
                    links.push(RichLinkSpan { id, rect: span });
                }
            }
        }
        y += m.advance;
    }
    RichTextLayout {
        glyphs,
        underlines,
        strikeouts,
        backgrounds,
        links,
        size: Size::new(max_w, y - rect.origin.y),
        truncated,
    }
}

/// 下划线与删除线共用的几何：**唯一来源**。粗细走同一条 `size × 0.06` 曲线，
/// 下划线线位沿用 T32 的视觉取值，删除线线位取字体 strikeout 度量。若两条线
/// 各自算几何，同一段字在 CPU 与 GPU 路径上迟早会出现粗细 / 错位不一致。
struct RuleGeometry {
    thickness: f32,
    /// 下划线顶边相对基线的距离（基线下方为正）。
    underline_top: f32,
    /// 删除线中心相对基线的距离（基线上方为正）。
    strike_center: f32,
}

fn rule_geometry(engine: &TextEngine, size: f32, descent: f32) -> RuleGeometry {
    RuleGeometry {
        thickness: (size * 0.06).max(1.0),
        underline_top: (descent * 0.55).max(1.0),
        strike_center: engine.strikeout_position(size),
    }
}

/// 装饰线矩形：`top` 为相对基线的顶边偏移（下方为正）。下划线与删除线共用。
fn rule_rect(start: f32, end: f32, baseline: f32, top: f32, thickness: f32) -> Rect {
    Rect::new(start, baseline + top, (end - start).max(0.0), thickness)
}

/// 合成斜切：按 `OBLIQUE_SHEAR` 绕基线剪切覆盖率位图，并同步修正 `xmin` / 宽度。
///
/// 剪切在排版期做一次、结果进字形缓存：CPU blit、GPU v1 图集与 CanvasV2 图集
/// 都读同一份位图，三条路径自然同源。按行做线性重采样（相邻两列加权），
/// 代价只在首个斜体字形光栅化时付一次。
fn oblique_glyph(m: GlyphMetrics, bitmap: Vec<u8>) -> (GlyphMetrics, Vec<u8>) {
    let (w, h) = (m.width, m.height);
    if w == 0 || h == 0 || bitmap.len() < w * h {
        return (m, bitmap);
    }
    let ymin = m.ymin as f32;
    // 位图第 r 行的中心高度（Y+ 向上，相对基线）。
    let row_y = |r: usize| ymin + (h - r) as f32 - 0.5;
    let max_s = OBLIQUE_SHEAR * row_y(0).max(0.0);
    let min_s = OBLIQUE_SHEAR * row_y(h - 1).min(0.0);
    let right = max_s.ceil().max(0.0) as usize;
    let left = (-min_s).ceil().max(0.0) as usize;
    let nw = w + left + right;
    let mut out = vec![0u8; nw * h];
    for r in 0..h {
        let s = OBLIQUE_SHEAR * row_y(r);
        let src_row = &bitmap[r * w..(r + 1) * w];
        let dst = &mut out[r * nw..(r + 1) * nw];
        for (c, slot) in dst.iter_mut().enumerate() {
            // 输出列 c 的中心（含左扩展）减去该行剪切量 → 源列左边界下标。
            let x = c as f32 + 0.5 - left as f32 - s;
            let i0 = x.floor();
            let t = x - i0;
            let a = sample_row(src_row, i0 as isize);
            let b = sample_row(src_row, i0 as isize + 1);
            *slot = (a as f32 * (1.0 - t) + b as f32 * t).round().clamp(0.0, 255.0) as u8;
        }
    }
    (
        GlyphMetrics {
            xmin: m.xmin - left as i32,
            ymin: m.ymin,
            width: nw,
            height: h,
            advance_width: m.advance_width,
        },
        out,
    )
}

fn sample_row(row: &[u8], i: isize) -> u8 {
    if i < 0 || i as usize >= row.len() {
        0
    } else {
        row[i as usize]
    }
}

/// 字形位图缓存（与纯文本共用同一张表）：miss 才光栅化。
#[allow(clippy::too_many_arguments)]
fn glyph_metrics(
    engine: &TextEngine,
    glyph_bitmaps: &mut HashMap<GlyphKey, (GlyphMetrics, Vec<u8>)>,
    key: GlyphKey,
    font_id: u32,
    glyph_id: u16,
    size_phys: f32,
    tuning: TextRenderTuning,
    synthetic_italic: bool,
) -> GlyphMetrics {
    if let Some((m, _)) = glyph_bitmaps.get(&key) {
        return *m;
    }
    let embolden = tuning.outline_embolden_for_size(size_phys);
    let (m, b) = engine.rasterize_glyph_emboldened(font_id, glyph_id, size_phys, embolden);
    let (m, b) = tune_glyph_bitmap(m, b, size_phys, tuning);
    let (m, b) = if synthetic_italic {
        oblique_glyph(m, b)
    } else {
        (m, b)
    };
    if m.width > 0 && m.height > 0 {
        glyph_bitmaps.insert(key, (m, b));
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_core::{FontWeight, Point};

    fn test_font_path() -> Option<std::path::PathBuf> {
        if let Ok(p) = std::env::var("KANESUMI_TEST_FONT") {
            let p = std::path::PathBuf::from(p);
            if p.exists() {
                return Some(p);
            }
        }
        ["C:/Windows/Fonts/segoeui.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
            .into_iter()
            .map(std::path::PathBuf::from)
            .find(|p| p.exists())
    }

    fn run(text: &str, size: f32, lh: f32, color: Color) -> TextRun {
        TextRun::new(
            text,
            TextStyle::new(size, lh, FontWeight::Normal),
            color,
        )
    }

    fn layout(runs: &[TextRun], width: f32, height: f32, wrap: bool) -> Option<RichTextLayout> {
        let path = test_font_path()?;
        let engine = TextEngine::load(path).unwrap();
        let mut bitmaps = HashMap::new();
        Some(layout_rich_text(
            &engine,
            &mut bitmaps,
            runs,
            Rect::new(0.0, 0.0, width, height),
            TextAlign::Left,
            wrap,
            None,
            TextOverflow::Clip,
            1.0,
            TextRenderTuning::default(),
        ))
    }

    /// 一段里两种颜色都在；窄框会换行。
    #[test]
    fn preserves_run_colors_and_wraps() {
        let red = Color::rgb(1.0, 0.0, 0.0);
        let blue = Color::rgb(0.0, 0.0, 1.0);
        let runs = [run("hello ", 16.0, 20.0, red), run("world", 16.0, 20.0, blue)];
        let Some(out) = layout(&runs, 60.0, 200.0, true) else { return };
        assert!(out.size.height > 20.0, "60 px 宽应换行: {:?}", out.size);
        assert!(out.glyphs.iter().any(|g| g.color == red));
        assert!(out.glyphs.iter().any(|g| g.color == blue));
    }

    /// 行盒高度取该行最大字号的行高。
    #[test]
    fn line_height_takes_max_run() {
        let white = Color::rgb(1.0, 1.0, 1.0);
        let runs = [run("A", 12.0, 16.0, white), run("B", 24.0, 30.0, white)];
        let Some(out) = layout(&runs, 300.0, 200.0, true) else { return };
        assert!((out.size.height - 30.0).abs() < 1e-3, "高度 {:?}", out.size);
    }

    /// 相邻同 id 链接合并为一条命中区，并带下划线。
    #[test]
    fn merges_link_spans_and_draws_underline() {
        let white = Color::rgb(1.0, 1.0, 1.0);
        let runs = [
            run("see ", 14.0, 18.0, white),
            run("this", 14.0, 18.0, white).with_link(7),
            run(" link", 14.0, 18.0, white).with_link(7),
        ];
        let Some(out) = layout(&runs, 300.0, 100.0, true) else { return };
        assert_eq!(out.links.len(), 1);
        assert_eq!(out.links[0].id, 7);
        assert!(out.links[0].rect.size.width > 0.0);
        assert!(!out.underlines.is_empty());
    }

    /// 单行超宽 + 省略号：截断标记与宽度上限。
    #[test]
    fn ellipsis_marks_and_fits() {
        let white = Color::rgb(1.0, 1.0, 1.0);
        let runs = [run("a very long single line of text", 16.0, 20.0, white)];
        let path = test_font_path();
        let Some(path) = path else { return };
        let engine = TextEngine::load(path).unwrap();
        let mut bitmaps = HashMap::new();
        let out = layout_rich_text(
            &engine,
            &mut bitmaps,
            &runs,
            Rect::new(0.0, 0.0, 60.0, 20.0),
            TextAlign::Left,
            false,
            Some(1),
            TextOverflow::Ellipsis,
            1.0,
            TextRenderTuning::default(),
        );
        assert!(out.truncated);
        assert!(out.size.width <= 60.0 + 1.0, "宽度 {:?}", out.size);
        assert!(!out.glyphs.is_empty());
    }

    /// 超长单词按字素硬断，不在单词中段丢字。
    #[test]
    fn hard_breaks_long_word() {
        let white = Color::rgb(1.0, 1.0, 1.0);
        let runs = [run("abcdefghijklmnopqrstuvwxyz", 16.0, 20.0, white)];
        let Some(out) = layout(&runs, 30.0, 200.0, true) else { return };
        assert!(out.size.height >= 40.0, "应断成多行: {:?}", out.size);
        assert!(out.size.width <= 30.0 + 1.0);
    }

    /// 右对齐：最后一行贴右边。
    #[test]
    fn right_aligns_last_line() {
        let white = Color::rgb(1.0, 1.0, 1.0);
        let runs = [run("x", 16.0, 20.0, white)];
        let path = test_font_path();
        let Some(path) = path else { return };
        let engine = TextEngine::load(path).unwrap();
        let mut bitmaps = HashMap::new();
        let out = layout_rich_text(
            &engine,
            &mut bitmaps,
            &runs,
            Rect::new(0.0, 0.0, 100.0, 20.0),
            TextAlign::Right,
            true,
            None,
            TextOverflow::Clip,
            1.0,
            TextRenderTuning::default(),
        );
        let right = out.glyphs.iter().map(|g| g.x + g.w).fold(0.0f32, f32::max);
        assert!(right > 90.0, "右对齐末端 {:?}", Point::new(right, 0.0));
    }

    // ── 四种行内样式（tp-c3b）──

    /// 带额外字面的测试引擎（真实系统字体，缺失即跳过）。
    fn test_engine_extra(extra: &[&str]) -> Option<TextEngine> {
        use crate::text::FontSource;
        let primary = std::path::PathBuf::from("/usr/share/fonts/TTF/DejaVuSans.ttf");
        if !primary.exists() {
            return None;
        }
        let extras: Vec<FontSource> = extra
            .iter()
            .filter(|p| std::path::Path::new(p).exists())
            .map(|p| FontSource { path: std::path::PathBuf::from(p), collection_tag: None })
            .collect();
        TextEngine::load_stack(
            &FontSource { path: primary, collection_tag: None },
            &extras,
        )
        .ok()
    }

    fn body(text: &str) -> TextRun {
        run(text, 16.0, 20.0, Color::rgb(1.0, 1.0, 1.0))
    }

    /// 背景高亮按视觉行断开：一行一个矩形，纵向互不重叠。
    #[test]
    fn highlight_breaks_per_visual_line() {
        let Some(engine) = test_engine_extra(&[]) else { return };
        let mut bitmaps = HashMap::new();
        let runs = [body("one two three four five six seven eight nine ten")
            .with_highlight(Color::rgb(1.0, 0.9, 0.2).with_alpha(0.35))];
        let out = layout_rich_text(
            &engine,
            &mut bitmaps,
            &runs,
            Rect::new(0.0, 0.0, 120.0, 400.0),
            TextAlign::Left,
            true,
            None,
            TextOverflow::Clip,
            1.0,
            TextRenderTuning::default(),
        );
        assert!(out.backgrounds.len() >= 2, "窄框应把高亮断成多行: {:?}", out.size);
        for b in &out.backgrounds {
            assert!(b.rect.size.width > 0.0 && b.rect.size.height > 0.0);
        }
        // 每行一条：纵向起点两两不同。
        let mut ys: Vec<f32> = out.backgrounds.iter().map(|b| b.rect.origin.y).collect();
        ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
        ys.dedup_by(|a, b| (*a - *b).abs() < 0.5);
        assert_eq!(ys.len(), out.backgrounds.len(), "同一行不应出现两块高亮");
    }

    /// 删除线与下划线几何同源：同粗、同 x / 同宽；删除线在基线上方、下划线在下方。
    #[test]
    fn strikeout_and_underline_share_geometry() {
        let Some(engine) = test_engine_extra(&[]) else { return };
        let mut bitmaps = HashMap::new();
        let runs = [body("both").with_underline(true).with_strikethrough(true)];
        let out = layout_rich_text(
            &engine,
            &mut bitmaps,
            &runs,
            Rect::new(0.0, 0.0, 200.0, 40.0),
            TextAlign::Left,
            false,
            None,
            TextOverflow::Clip,
            1.0,
            TextRenderTuning::default(),
        );
        assert_eq!(out.underlines.len(), 1);
        assert_eq!(out.strikeouts.len(), 1);
        let u = &out.underlines[0].rect;
        let s = &out.strikeouts[0].rect;
        assert!((u.size.height - s.size.height).abs() < 1e-4, "线粗不同源");
        assert!((u.size.width - s.size.width).abs() < 1e-4, "线长不同源");
        assert!((u.origin.x - s.origin.x).abs() < 1e-4, "起点不同源");
        let strike_center = s.origin.y + s.size.height / 2.0;
        assert!(strike_center < u.origin.y, "删除线必须在基线上方、下划线下方");
    }

    /// 无斜体面时合成斜切：位图变宽（上缘右移），而且与正体用不同的缓存键。
    #[test]
    fn synthetic_italic_shears_without_italic_face() {
        let Some(engine) = test_engine_extra(&[]) else { return };
        if engine.has_italic_face() {
            return; // 字体栈自带斜体面时走真字面，另有用例覆盖
        }
        let mut bitmaps = HashMap::new();
        let upright = layout_rich_text(
            &engine,
            &mut bitmaps,
            &[body("H")],
            Rect::new(0.0, 0.0, 200.0, 40.0),
            TextAlign::Left,
            false,
            None,
            TextOverflow::Clip,
            1.0,
            TextRenderTuning::default(),
        );
        let italic = layout_rich_text(
            &engine,
            &mut bitmaps,
            &[body("H").with_italic(true)],
            Rect::new(0.0, 0.0, 200.0, 40.0),
            TextAlign::Left,
            false,
            None,
            TextOverflow::Clip,
            1.0,
            TextRenderTuning::default(),
        );
        let (a, b) = (&upright.glyphs[0], &italic.glyphs[0]);
        assert_ne!(a.key, b.key, "斜切位图必须与正体分键缓存");
        assert!(
            b.key.font_id & SYNTHETIC_ITALIC_BIT != 0,
            "合成斜切应在缓存键上置判别位"
        );
        assert!(b.w > a.w, "斜切后位图应更宽: {} vs {}", b.w, a.w);
    }

    /// 字体栈里有真斜体面时优先用真面（不合成、不置位）。
    #[test]
    fn real_italic_face_is_preferred() {
        let Some(engine) =
            test_engine_extra(&["/usr/share/fonts/TTF/DejaVuSans-Oblique.ttf"])
        else {
            return;
        };
        assert!(engine.has_italic_face(), "测试字体栈应含斜体面");
        let mut bitmaps = HashMap::new();
        let out = layout_rich_text(
            &engine,
            &mut bitmaps,
            &[body("H").with_italic(true)],
            Rect::new(0.0, 0.0, 200.0, 40.0),
            TextAlign::Left,
            false,
            None,
            TextOverflow::Clip,
            1.0,
            TextRenderTuning::default(),
        );
        let g = &out.glyphs[0];
        assert_eq!(g.key.font_id & SYNTHETIC_ITALIC_BIT, 0, "不该合成斜切");
        assert!(engine.face_is_italic(g.key.font_id), "应落在真斜体面");
    }

    /// 行内代码走等宽链：有等宽面时同一串字比正体更宽；衬底左右各留内衬。
    #[test]
    fn code_uses_monospace_chain_and_padded_background() {
        let Some(engine) =
            test_engine_extra(&["/usr/share/fonts/TTF/DejaVuSansMono.ttf"])
        else {
            return;
        };
        assert!(engine.has_monospace_face(), "测试字体栈应含等宽面");
        let mut bitmaps = HashMap::new();
        let plain = layout_rich_text(
            &engine,
            &mut bitmaps,
            &[body("iiii")],
            Rect::new(0.0, 0.0, 400.0, 40.0),
            TextAlign::Left,
            false,
            None,
            TextOverflow::Clip,
            1.0,
            TextRenderTuning::default(),
        );
        let code = layout_rich_text(
            &engine,
            &mut bitmaps,
            &[body("iiii").with_code(true)],
            Rect::new(0.0, 0.0, 400.0, 40.0),
            TextAlign::Left,
            false,
            None,
            TextOverflow::Clip,
            1.0,
            TextRenderTuning::default(),
        );
        assert!(code.size.width > plain.size.width, "等宽面应比正体 i 更宽");
        assert_eq!(code.backgrounds.len(), 1);
        let bg = &code.backgrounds[0].rect;
        assert!(bg.size.width > code.size.width, "衬底应含左右内衬");
        assert!(bg.origin.x < 0.0, "左内衬延伸到文字起点之外");
    }

    fn carets(runs: &[TextRun], width: f32, wrap: bool) -> Option<RichCaretMap> {
        let path = test_font_path()?;
        let engine = TextEngine::load(path).unwrap();
        Some(rich_text_carets(
            &engine,
            runs,
            width,
            TextAlign::Left,
            wrap,
            None,
            TextOverflow::Clip,
        ))
    }

    /// 选区几何：跨 run 的字符下标连续，段尾光标落在最后一段之后。
    #[test]
    fn caret_map_spans_runs() {
        let white = Color::rgb(1.0, 1.0, 1.0);
        let runs = [run("see ", 16.0, 20.0, white), run("this", 16.0, 20.0, white)];
        let Some(map) = carets(&runs, 400.0, true) else { return };
        assert_eq!(map.len, 8);
        assert_eq!(map.lines.len(), 1);
        let line = &map.lines[0];
        assert_eq!((line.start, line.end), (0, 8));
        assert_eq!(line.xs.len(), 9);
        assert!(line.xs.windows(2).all(|w| w[0] <= w[1]), "光标位应单调");
        assert_eq!(map.hit(Point::new(-10.0, 5.0)), 0, "行首左侧夹到 0");
        assert_eq!(map.hit(Point::new(1e6, 5.0)), 8, "行尾右侧夹到末字之后");
    }

    /// 选区高亮按视觉行断开：跨行选区得到多段，且都落在各自行盒上。
    #[test]
    fn selection_rects_break_per_visual_line() {
        let white = Color::rgb(1.0, 1.0, 1.0);
        let runs = [run(
            "hello world this text wraps across lines",
            16.0,
            20.0,
            white,
        )];
        let Some(map) = carets(&runs, 60.0, true) else { return };
        assert!(map.lines.len() > 1, "60 px 宽应换行: {}", map.lines.len());
        let rects = map.selection_rects(0, map.len);
        assert_eq!(rects.len(), map.lines.len(), "每个视觉行一段高亮");
        for (r, line) in rects.iter().zip(&map.lines) {
            assert_eq!(r.origin.y, line.y);
            assert_eq!(r.size.height, line.height);
            assert!(r.size.width > 0.0);
        }
    }

    /// 垂直移动保持列位置，落在目标行的最近光标边界。
    #[test]
    fn vertical_move_keeps_column() {
        let white = Color::rgb(1.0, 1.0, 1.0);
        let runs = [run("hello world", 16.0, 20.0, white)];
        let Some(map) = carets(&runs, 40.0, true) else { return };
        assert!(map.lines.len() > 1, "40 px 宽应换行");
        let pos = 2;
        let down = map.move_vertical(pos, 1);
        assert!(down > pos, "向下应落到后面的行");
        assert!(
            map.lines.iter().any(|l| down >= l.start && down <= l.end),
            "落点应在某行的字符区间内"
        );
    }
}
