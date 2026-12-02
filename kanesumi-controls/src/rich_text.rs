// rich_text.rs —— 富文本只读展示控件（P2 / tp-c3）。
//
// 与 `MetroText` 同构：量测走 canvas 的 `measure_rich_text`（不落字形），绘制发一条
// `SceneCommand::RichText`。链接片段带下划线，点击后向宿主发 `LinkActivated` 动作；
// URL / 导航语义由应用自己映射（控件只回传 id）。
//
// 本期边界：只读、不支持跨 run 选区、键盘 Tab 聚焦链接未做；行内样式（斜体 /
// 删除线 / 高亮 / 行内代码）由 `TextRun` 的链式构造携带，控件只透传给排版层。

use kanesumi_canvas::{
    RichLinkSpan, Scene, TextAlign, TextOverflow, TextRun, measure_rich_text,
};
use kanesumi_core::{Point, Rect, Size};
use kanesumi_element::{AccessInfo, AccessRole, Event, EventCtx, MeasureCtx, PaintCtx, Widget};

/// 链接被点击：`0` 是 `TextRun::with_link` 给的 id。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkActivated(pub u32);

/// 富文本块：多 run 连续排版，链接可点击。
#[derive(Debug, Clone, PartialEq)]
pub struct MetroRichTextBlock {
    pub runs: Vec<TextRun>,
    pub align: TextAlign,
    pub wrap: bool,
    pub max_lines: Option<usize>,
    pub overflow: TextOverflow,
    /// 最近一次量测出的链接命中区（相对控件左上角）。
    links: Vec<RichLinkSpan>,
    /// 按下中的链接 id；与释放位置都命中才发动作（与按钮的按下即捕获一致）。
    pressed: Option<u32>,
}

impl MetroRichTextBlock {
    pub fn new(runs: Vec<TextRun>) -> Self {
        Self {
            runs,
            align: TextAlign::Left,
            wrap: true,
            max_lines: None,
            overflow: TextOverflow::Clip,
            links: Vec::new(),
            pressed: None,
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

    pub fn links(&self) -> &[RichLinkSpan] {
        &self.links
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

    fn refresh_links(&mut self, engine: &kanesumi_canvas::text::TextEngine, width: f32) {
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
        self.refresh_links(ctx.engine(), rect.size.width);
        scene.rich_text(
            self.runs.clone(),
            rect,
            self.align,
            self.wrap,
            self.max_lines,
            self.overflow,
        );
    }

    fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
        match event {
            Event::PointerDown {
                pos,
                button: kanesumi_element::PointerButton::Left,
                ..
            } => {
                if let Some(id) = self.link_at(ctx.rect(), *pos) {
                    self.pressed = Some(id);
                    ctx.set_handled();
                }
            }
            Event::PointerUp {
                pos,
                button: kanesumi_element::PointerButton::Left,
                ..
            } => {
                if let Some(id) = self.pressed.take()
                    && self.link_at(ctx.rect(), *pos) == Some(id)
                {
                    ctx.emit(LinkActivated(id));
                }
            }
            _ => {}
        }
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
    use kanesumi_element::{Align, LayoutProps, WidgetId};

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
}
