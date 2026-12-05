// MetroStatusBar —— 窗口底部状态条。办公 / 浏览器 / 编辑器的常见组合件：
// 左侧一行状态文本，右侧若干次要状态项（编码、行列、缩放等）。
//
// 不是 UWP 现成控件（UWP 无 StatusBar），取值按 Kanesumi 设计正典的紧凑行规格：
// 高 32、左右内边距 12、项间距 16、12 px caption 字。登记于 CANON_VS_TEMPORARY。
// 视觉上贴 `surface` 底 + 顶缘 1 px divider，与内容区区分；不参与焦点 / 命中。

use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::{MetroTheme, Rect, Size, TextStyle};

/// 状态条固定高（逻辑 px）。尺寸值在 `kanesumi_core::sizes`。
pub const STATUS_BAR_HEIGHT: f32 = kanesumi_core::sizes::STATUS_BAR_HEIGHT;
/// 左右内边距。尺寸值在 `kanesumi_core::sizes`。
pub const STATUS_BAR_PAD_X: f32 = kanesumi_core::sizes::STATUS_BAR_PAD_X;
/// 右侧状态项之间的间隔。尺寸值在 `kanesumi_core::sizes`。
pub const STATUS_BAR_ITEM_GAP: f32 = kanesumi_core::sizes::STATUS_BAR_ITEM_GAP;

/// 右侧状态项。`active` 为 true 时用正文色，否则用次级色（如「已保存 / 未保存」）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct StatusItem {
    pub label: String,
    pub active: bool,
}

impl StatusItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            active: false,
        }
    }

    pub fn active(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            active: true,
        }
    }
}

/// MetroStatusBar —— 底部状态条。
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
pub struct MetroStatusBar {
    /// 左侧状态文本（可空）。
    pub message: String,
    /// 右侧状态项，按声明顺序从右往左排。
    pub items: Vec<StatusItem>,
}

impl MetroStatusBar {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            items: Vec::new(),
        }
    }

    pub fn with_items(mut self, items: Vec<StatusItem>) -> Self {
        self.items = items;
        self
    }

    /// 状态条文字样式：caption（12 / 16）。
    pub fn style(theme: &MetroTheme) -> TextStyle {
        theme.typography.caption
    }

    /// 右侧每个状态项的矩形（右对齐，最后一项贴右内边距）。
    pub fn item_rects(&self, theme: &MetroTheme, engine: &TextEngine, rect: Rect) -> Vec<Rect> {
        let style = Self::style(theme);
        let mut right = rect.right() - STATUS_BAR_PAD_X;
        let mut out = vec![Rect::new(0.0, 0.0, 0.0, 0.0); self.items.len()];
        for (i, item) in self.items.iter().enumerate().rev() {
            let w = engine.measure(&item.label, style.size).max(0.0);
            right -= w;
            out[i] = Rect::new(
                right,
                rect.origin.y + (rect.size.height - style.line_height) / 2.0,
                w,
                style.line_height,
            );
            right -= STATUS_BAR_ITEM_GAP;
        }
        out
    }

    /// 左侧文本可用宽（扣掉右内边距与全部状态项，最少 0）。
    pub fn message_width(&self, theme: &MetroTheme, engine: &TextEngine, rect: Rect) -> f32 {
        let used = self
            .item_rects(theme, engine, rect)
            .first()
            .map(|r| rect.right() - STATUS_BAR_PAD_X - r.origin.x + STATUS_BAR_ITEM_GAP)
            .unwrap_or(0.0);
        (rect.size.width - STATUS_BAR_PAD_X - used).max(0.0)
    }

    /// 渲染到 `rect`。底 = surface，顶缘 1 px divider。
    pub fn render(&self, theme: &MetroTheme, engine: &TextEngine, rect: Rect, scene: &mut Scene) {
        if rect.size.width <= 0.0 || rect.size.height <= 0.0 {
            return;
        }
        let colors = &theme.colors;
        let style = Self::style(theme);

        scene.fill_rect(colors.surface, rect);
        scene.fill_rect(
            colors.divider,
            Rect::new(rect.origin.x, rect.origin.y, rect.size.width, 1.0),
        );

        if !self.message.is_empty() {
            let w = self.message_width(theme, engine, rect);
            if w > 0.0 {
                scene.label(
                    self.message.clone(),
                    Rect::new(rect.origin.x + STATUS_BAR_PAD_X, rect.origin.y, w, rect.size.height),
                    colors.on_surface_variant,
                    style.with_v_align(kanesumi_core::TextVAlign::Center),
                    TextAlign::Left,
                );
            }
        }

        for (item, r) in self.items.iter().zip(self.item_rects(theme, engine, rect)) {
            let fg = if item.active {
                colors.on_surface
            } else {
                colors.on_surface_variant
            };
            let text = Rect::new(r.origin.x, rect.origin.y, r.size.width, rect.size.height);
            scene.label(
                item.label.clone(),
                text,
                fg,
                style.with_v_align(kanesumi_core::TextVAlign::Center),
                TextAlign::Left,
            );
        }
    }
}

// ── 元素树接入 ────────────────────────────────────────────────────────────────

impl kanesumi_element::Widget for MetroStatusBar {
    fn measure(
        &mut self,
        _ctx: &mut kanesumi_element::MeasureCtx,
        available: Size,
    ) -> Size {
        let w = if available.width.is_finite() {
            available.width.max(0.0)
        } else {
            0.0
        };
        Size::new(w, STATUS_BAR_HEIGHT)
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        let theme = *ctx.theme();
        self.render(&theme, ctx.engine(), ctx.rect(), scene);
    }

    /// 状态条只读：不参与命中，指针事件穿透给下层。
    fn hit_test(&self, _rect: Rect, _pos: kanesumi_core::Point) -> bool {
        false
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        if self.message.is_empty() && self.items.is_empty() {
            return None;
        }
        let mut value = self.message.clone();
        for item in &self.items {
            if !value.is_empty() {
                value.push_str(" · ");
            }
            value.push_str(&item.label);
        }
        Some(kanesumi_element::AccessInfo::new(kanesumi_element::AccessRole::Other, "状态条".to_string(), Some(value), None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_core::Rect;

    fn engine() -> Option<TextEngine> {
        for p in [
            std::env::var("KANESUMI_TEST_FONT").unwrap_or_default(),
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

    fn theme() -> MetroTheme {
        MetroTheme::ether_dark()
    }

    #[test]
    fn items_are_right_aligned_and_ordered() {
        let Some(e) = engine() else { return };
        let bar = MetroStatusBar::new("就绪").with_items(vec![
            StatusItem::new("UTF-8"),
            StatusItem::active("行 12, 列 4"),
        ]);
        let rect = Rect::new(0.0, 0.0, 600.0, STATUS_BAR_HEIGHT);
        let rs = bar.item_rects(&theme(), &e, rect);
        assert_eq!(rs.len(), 2);
        assert!(rs[0].right() < rs[1].origin.x);
        assert!((rs[1].right() - (600.0 - STATUS_BAR_PAD_X)).abs() < 0.01);
        for r in &rs {
            assert!(r.origin.y >= 0.0 && r.bottom() <= STATUS_BAR_HEIGHT);
        }
    }

    #[test]
    fn message_shrinks_to_leave_room_for_items() {
        let Some(e) = engine() else { return };
        let bar = MetroStatusBar::new("很长很长很长很长的状态文本").with_items(vec![
            StatusItem::new("UTF-8"),
            StatusItem::new("100%"),
        ]);
        let rect = Rect::new(0.0, 0.0, 300.0, STATUS_BAR_HEIGHT);
        let w = bar.message_width(&theme(), &e, rect);
        let first = bar.item_rects(&theme(), &e, rect)[0];
        assert!(w > 0.0);
        assert!(STATUS_BAR_PAD_X + w <= first.origin.x + 0.01);
    }

    #[test]
    fn no_items_uses_full_width_for_message() {
        let Some(e) = engine() else { return };
        let bar = MetroStatusBar::new("就绪");
        let rect = Rect::new(0.0, 0.0, 400.0, STATUS_BAR_HEIGHT);
        assert!((bar.message_width(&theme(), &e, rect) - (400.0 - STATUS_BAR_PAD_X)).abs() < 0.01);
    }
}
