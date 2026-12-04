// Label —— 文本元素（XAML TextBlock）。
//
// 溢出显式（COMPOSITION 契约 5）：单行（默认）= 不换行 + 省略号；`wrap()` = 换行 + 可选最大行数。
// 量测与绘制消费同一 `TextEngine::layout` 结果（契约 7），故文字不会画出量得的矩形。

use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign, TextOverflow};
use kanesumi_core::{Brush, Rect, Size, TextStyle};

use crate::props::Align;
use crate::widget::{AccessInfo, AccessRole, MeasureCtx, PaintCtx, Widget};

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Label {
    pub text: String,
    /// `None` = 主题正文样式。
    pub style: Option<TextStyle>,
    /// `None` = 主题 `on_surface`。
    /// 文字色。None = 主题 `on_surface`；用 `ThemeColor::*` 才随主题变化。
    pub color: Option<Brush>,
    pub align: TextAlign,
    pub wrap: bool,
    pub max_lines: Option<usize>,
}

impl Label {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            style: None,
            color: None,
            align: TextAlign::Left,
            wrap: false,
            max_lines: None,
        }
    }

    pub fn style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }

    pub fn color(mut self, color: impl Into<Brush>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    /// 换行段落（`max_lines` 为 None = 不限）。
    pub fn wrap(mut self, max_lines: Option<usize>) -> Self {
        self.wrap = true;
        self.max_lines = max_lines;
        self
    }

    fn line_count(&self, engine: &TextEngine, style: TextStyle, width: f32) -> usize {
        if !self.wrap {
            return 1;
        }
        let n = engine
            .layout_with_spacing_weighted(&self.text, style.size, style.letter_spacing_em, width, style.weight)
            .len()
            .max(1);
        self.max_lines.map_or(n, |m| n.min(m.max(1)))
    }
}

impl Widget for Label {
    /// 默认摆放：横向不设（Stretch）/ 竖向 Center —— Kanesumi **有意偏离** WinUI `TextBlock`
    /// 的 Stretch / Stretch。列向 Stack 里槽高 = 量得高度，无可见差异；行向容器 / 高于字的
    /// 格子里字自动与邻居居中。参 DEFAULT_ELEGANCE_PLAN §二「Kanesumi 有意偏离一条」。
    fn default_align(&self) -> (Align, Align) {
        (Align::Stretch, Align::Center)
    }

    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
        let style = self.style.unwrap_or(ctx.theme().typography.body);
        let engine = ctx.engine();
        // 量测与绘制必须同字面（T7）：字重影响字宽，窄量测会让绘制被省略号截断
        // （2026-10-03 TopBar 应用名 "Librarian" → "Librar…" 实测）。
        let natural = engine.measure_with_spacing_weighted(
            &self.text,
            style.size,
            style.letter_spacing_em,
            style.weight,
        );
        let width = if self.wrap {
            let lines = engine.layout_with_spacing_weighted(
                &self.text,
                style.size,
                style.letter_spacing_em,
                available.width,
                style.weight,
            );
            lines.iter().map(|l| l.width).fold(0.0, f32::max)
        } else {
            natural
        };
        let lines = self.line_count(engine, style, available.width);
        // 行距是排版选择，行盒高度必须覆盖字体 descent（g/y/p 不被裁）；参
        // `TextEngine::text_block_height` 与 Qt `QFontMetrics::height()` 同义。
        Size::new(
            width.min(available.width),
            engine.text_block_height(style, lines),
        )
    }

    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        let style = self.style.unwrap_or(ctx.theme().typography.body);
        let theme = *ctx.theme();
        let color = self.color.map_or(theme.colors.on_surface, |b| b.resolve(&theme));
        let overflow = if self.wrap {
            TextOverflow::Clip
        } else {
            TextOverflow::Ellipsis
        };
        // 竖向 Center 生效后槽比字高时把字画中间：单行取 measure 同源的块高（`text_block_height`
        // 一行），竖向居中于 `ctx.rect()`；换行维持贴顶。arrange 已因 Center 把矩形缩成内容高，
        // 通常此处无偏移 —— 这一步是双保险，且**不改 measure 的任何结果**。
        // 槽比块矮时贴顶（取 max 0）：向上溢出会被祖先裁掉，且与省略号贴顶的方向一致。
        let rect = if self.wrap {
            ctx.rect()
        } else {
            let r = ctx.rect();
            let block = ctx.engine().text_block_height(style, 1);
            let offset = ((r.size.height - block) / 2.0).max(0.0);
            Rect::new(r.origin.x, r.origin.y + offset, r.size.width, block)
        };
        scene.text_with_options(
            self.text.clone(),
            rect,
            color,
            style,
            self.align,
            self.wrap,
            if self.wrap { self.max_lines } else { Some(1) },
            overflow,
        );
    }

    fn accessibility(&self) -> Option<AccessInfo> {
        Some(AccessInfo {
            role: AccessRole::Label,
            name: self.text.clone(),
            value: None,
            checked: None,
        })
    }
}
