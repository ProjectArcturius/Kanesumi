// rich_text.rs —— 富文本排版：多 run 连续换行、行内样式与颜色、链接命中、下划线。
//
// 与纯文本共用同一套字形缓存与放置约定（`glyph_key` / `tune_glyph_bitmap`），
// 差别只在「一行由多个样式片段组成」：换行按 token 贪心填充，行盒取该行最大
// 字号的行高，所有片段共享同一基线。
//
// 本期边界（参 docs/THIRD_PARTY_PLAN.md §Ⅲ P2）：
// - 只读展示；斜体 / 删除线 / 背景高亮 / 行内代码未做。
// - 段落方向按 LTR 排版；RTL 段落与跨 run 选区留待后续。
// - 下划线几何是临时值，已登记 docs/CANON_VS_TEMPORARY.md。

use std::collections::HashMap;

use unicode_segmentation::UnicodeSegmentation;

use crate::glyph_layout::{GlyphKey, TextRenderTuning, glyph_key, tune_glyph_bitmap};
use crate::text::{GlyphMetrics, TextEngine};
use crate::word_wrap::is_cjk;
use crate::{TextAlign, TextOverflow, TextRun};
use kanesumi_core::{Color, Rect, Size, TextStyle};

/// 行宽比较容差（与 `TextEngine` 排版器的 FIT_EPSILON 同量级）。
const FIT_EPS: f32 = 0.01;

/// 一个已放置的富文本字形（逻辑坐标 + 自己的颜色）。
#[derive(Debug, Clone, PartialEq)]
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
pub struct RichUnderline {
    pub rect: Rect,
    pub color: Color,
}

/// 链接命中区（同一行内相邻的同 id 片段已合并）。
#[derive(Debug, Clone, PartialEq)]
pub struct RichLinkSpan {
    pub id: u32,
    pub rect: Rect,
}

/// 富文本排版结果：字形、装饰、链接命中区与内容尺寸。
#[derive(Debug, Clone, PartialEq)]
pub struct RichTextLayout {
    pub glyphs: Vec<RichGlyph>,
    pub underlines: Vec<RichUnderline>,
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
            let pw = engine.measure_with_spacing_weighted(
                &piece.text,
                run.style.size,
                run.style.letter_spacing_em,
                run.style.weight,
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
            let style = runs[piece.run].style;
            line.width += engine.measure_with_spacing_weighted(
                &piece.text,
                style.size,
                style.letter_spacing_em,
                style.weight,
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
                let width = measure(engine, &run.style, &text, run_idx, widths);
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
    let width = measure(engine, &runs[run].style, &text, run, widths);
    out.push(Atom { run, text, width, space });
}

/// 量测缓存：外层按 run 分表，内层用 `&str` 查询，重复 CJK 字不反复分配。
type Widths = HashMap<usize, HashMap<String, f32>>;

fn measure(engine: &TextEngine, style: &TextStyle, text: &str, run: usize, widths: &mut Widths) -> f32 {
    let table = widths.entry(run).or_default();
    if let Some(w) = table.get(text) {
        return *w;
    }
    let w = engine.measure_with_spacing_weighted(
        text,
        style.size,
        style.letter_spacing_em,
        style.weight,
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
    let style = &runs[atom.run].style;
    for g in atom.text.graphemes(true) {
        let w = measure(engine, style, g, atom.run, widths);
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
    let style = &runs[run].style;
    let ellipsis_w = measure(engine, style, "…", run, widths);
    while line.width + ellipsis_w > max_w + FIT_EPS {
        let Some(last) = line.pieces.last_mut() else { break };
        let Some((idx, _)) = last.text.grapheme_indices(true).next_back() else {
            line.pieces.pop();
            continue;
        };
        let g = last.text[idx..].to_string();
        let w = measure(engine, &runs[last.run].style, &g, last.run, widths);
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
            for g in engine.shape_line_weighted(
                &piece.text,
                run.style.size,
                run.style.letter_spacing_em,
                run.style.weight,
            ) {
                let size_phys = run.style.size * scale;
                let key = glyph_key(engine.identity(), g.font_id, g.glyph_id, size_phys);
                let gm = glyph_metrics(
                    engine,
                    glyph_bitmaps,
                    key,
                    g.font_id,
                    g.glyph_id,
                    size_phys,
                    tuning,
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
            if run.underline || run.link.is_some() {
                let thickness = (run.style.size * 0.06).max(1.0);
                let offset = (m.descent * 0.55).max(1.0);
                underlines.push(RichUnderline {
                    rect: Rect::new(start, baseline + offset, pen - start, thickness),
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
        links,
        size: Size::new(max_w, y - rect.origin.y),
        truncated,
    }
}

/// 字形位图缓存（与纯文本共用同一张表）：miss 才光栅化。
fn glyph_metrics(
    engine: &TextEngine,
    glyph_bitmaps: &mut HashMap<GlyphKey, (GlyphMetrics, Vec<u8>)>,
    key: GlyphKey,
    font_id: u32,
    glyph_id: u16,
    size_phys: f32,
    tuning: TextRenderTuning,
) -> GlyphMetrics {
    if let Some((m, _)) = glyph_bitmaps.get(&key) {
        return *m;
    }
    let embolden = tuning.outline_embolden_for_size(size_phys);
    let (m, b) = engine.rasterize_glyph_emboldened(font_id, glyph_id, size_phys, embolden);
    let (m, b) = tune_glyph_bitmap(m, b, size_phys, tuning);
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
}
