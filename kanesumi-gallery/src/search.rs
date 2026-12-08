// search.rs —— 目录搜索（dg-4）：子串匹配 + 建议行。
//
// 匹配对象是 i18n 后的标题与说明（不是 `title_key`）：用户输入的是屏幕上看到的字。
// 大小写不敏感用 `to_lowercase`（CJK 不变，ASCII 折叠）；空串 / 纯空白不算命中。
//
// 建议列表的键控高亮由外壳负责；本模块只提供匹配结果与一行建议的绘制。

use kanesumi_canvas::Scene;
use kanesumi_core::{Size, TextVAlign, ThemeColor};
use kanesumi_harness::element::{
    AccessInfo, AccessRole, Align, Event, Insets, MeasureCtx, PaintCtx, Widget,
};

use crate::catalog::{self, ControlInfo};

/// 建议列表最多显示几条。
pub const SUGGESTION_LIMIT: usize = 8;
/// 建议行高（ListViewItem 40）。
pub const SUGGESTION_ROW_H: f32 = 40.0;
/// 建议行文字左右内边距。
pub const SUGGESTION_PAD_X: f32 = 12.0;

/// 一条搜索命中。标题在命中时解析，避免绘制 / 导航两条路径各做一次 i18n。
#[derive(Clone)]
pub struct SearchHit {
    pub info: &'static ControlInfo,
    pub title: String,
}

impl std::fmt::Debug for SearchHit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SearchHit")
            .field("id", &self.info.id)
            .field("title", &self.title)
            .finish()
    }
}

/// 子串匹配（不分大小写）。空查询不命中任何东西。
pub fn matches(query: &str, text: &str) -> bool {
    let query = query.trim();
    !query.is_empty() && text.to_lowercase().contains(&query.to_lowercase())
}

/// 控件是否命中：标题或说明任一含查询串。
pub fn control_matches(query: &str, info: &ControlInfo) -> bool {
    matches(query, &kanesumi_i18n::tr(info.title_key))
        || matches(query, &kanesumi_i18n::tr(info.summary_key))
}

/// 全部命中，按标题排序（与「全部控件」页同一顺序）。
pub fn hits(query: &str) -> Vec<SearchHit> {
    if query.trim().is_empty() {
        return Vec::new();
    }
    catalog::all_by_english()
        .into_iter()
        .filter(|info| control_matches(query, info))
        .map(|info| SearchHit {
            info,
            title: kanesumi_i18n::tr(info.title_key),
        })
        .collect()
}

/// 建议列表：命中的前 `limit` 条。
pub fn suggest(query: &str, limit: usize) -> Vec<SearchHit> {
    hits(query).into_iter().take(limit).collect()
}

/// 建议面板里的一行。高亮由外壳改 `highlighted`，悬停由框架状态给。
pub struct SuggestionRow {
    /// 目录 id（点击后按它导航，不靠显示文本反查）。
    id: &'static str,
    text: String,
    width: f32,
    pub highlighted: bool,
}

impl SuggestionRow {
    pub fn new(id: &'static str, text: String, width: f32) -> Self {
        Self {
            id,
            text,
            width: width.max(0.0),
            highlighted: false,
        }
    }
}

impl Widget for SuggestionRow {
    fn measure(&mut self, _ctx: &mut MeasureCtx, available: Size) -> Size {
        Size::new(self.width.min(available.width.max(0.0)), SUGGESTION_ROW_H)
    }

    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        let theme = ctx.theme();
        if self.highlighted {
            scene.fill_rect(theme.colors.selection_tint, ctx.rect());
        } else if ctx.state().hovered {
            scene.fill_rect(theme.indication.hover_tint, ctx.rect());
        }
        let inner = Insets::symmetric(SUGGESTION_PAD_X, 0.0).deflate(ctx.rect());
        scene.label(
            self.text.clone(),
            inner,
            ThemeColor::OnSurface.resolve(theme),
            theme.typography.body.with_v_align(TextVAlign::Center),
            kanesumi_canvas::TextAlign::Left,
        );
    }

    fn event(&mut self, ctx: &mut kanesumi_harness::element::EventCtx, event: &Event) {
        if let Event::Click = event {
            ctx.emit(SuggestionInvoked(self.id));
            ctx.set_handled();
        }
    }

    fn default_align(&self) -> (Align, Align) {
        (Align::Stretch, Align::Start)
    }

    /// 参与指针按下 / 悬停重画，但不占 Tab 位（焦点留在搜索框）。
    fn has_visual_states(&self) -> bool {
        true
    }

    fn accessibility(&self) -> Option<AccessInfo> {
        Some(AccessInfo::new(
            AccessRole::ListItem,
            self.text.clone(),
            None,
            None,
        ))
    }
}

/// 建议行被选中。载荷是目录 id，外壳直接导航。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SuggestionInvoked(pub &'static str);

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() {
        kanesumi_i18n::register(crate::GALLERY);
    }

    #[test]
    fn search_matches_cjk_and_ascii_case_insensitive() {
        assert!(matches("按钮", "标准按钮"));
        assert!(matches("下拉", "下拉框"));
        assert!(matches("BUTTON", "Button"));
        assert!(matches("but", "Standard Button"));
        assert!(matches("BuTtOn", "standard button"));
        assert!(!matches("按钮", "列表"));
    }

    #[test]
    fn empty_query_matches_nothing() {
        assert!(!matches("", "按钮"));
        assert!(!matches("   ", "按钮"));
        assert!(hits("").is_empty());
        assert!(hits("  ").is_empty());
    }

    #[test]
    fn search_finds_title_and_summary() {
        setup();
        let by_title = hits("下拉框");
        assert!(
            by_title.iter().any(|h| h.info.id == "combo-box"),
            "{by_title:?}"
        );
        let by_summary = hits("虚拟滚动");
        assert!(
            by_summary.iter().any(|h| h.info.id == "list"),
            "说明也应参与匹配：{by_summary:?}"
        );
    }

    #[test]
    fn search_without_match_is_empty() {
        setup();
        assert!(hits("没有这种控件").is_empty());
        assert!(suggest("没有这种控件", SUGGESTION_LIMIT).is_empty());
    }

    #[test]
    fn suggestions_are_capped() {
        setup();
        let all = suggest("a", SUGGESTION_LIMIT);
        assert!(all.len() <= SUGGESTION_LIMIT);
        assert!(hits("a").len() >= all.len());
    }
}
