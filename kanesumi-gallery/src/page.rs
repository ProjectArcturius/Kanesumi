// page.rs —— 控件页范式（dg-2）：PageBuilder / ExampleBuilder / 页动作转发。
//
// WinUI 2 Gallery 的每页都是同一结构：标题 → 说明 → 若干「小标题 + 示例卡」。
// 示例卡 = 自适应两栏（示例区 / 选项栏）+ 可展开的源代码。全部用现有元素树容器拼装，
// 不在 Gallery 里写 Rect 或阈值判断。
//
// 动作转发：元素树动作统一进 App，`MetroFrame` 不持有页逻辑；页把 handler 放进
// [`PageShared`]，由外壳在 `on_action` 里转发给当前页（换页时 PageBuilder 清空）。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{MetroExpander, MetroScrollView, MetroSelectableText};
use kanesumi_core::{AppearanceId, FontWeight, MetroTheme, Size, TextStyle, ThemeColor};
use kanesumi_harness::element::widgets::{AdaptiveStack, Border, Label, Stack};
use kanesumi_harness::element::{Action, Insets, LayoutProps, Tree, Widget, WidgetId};

/// 页动作回调。
pub type PageAction = Box<dyn FnMut(&mut Tree, WidgetId, &Action)>;

/// 设置页的主题选择（与 `MetroTheme` 的 `ColorScheme` 分开：`System` 不是一种方案）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeChoice {
    Light,
    #[default]
    Dark,
    System,
}

impl ThemeChoice {
    /// `MetroRadioButtons` 的索引（浅色 / 深色 / 跟随系统）。
    pub fn index(self) -> usize {
        match self {
            Self::Light => 0,
            Self::Dark => 1,
            Self::System => 2,
        }
    }

    /// 从单选索引还原；越界回落跟随系统。
    pub fn from_index(index: usize) -> Self {
        match index {
            0 => Self::Light,
            1 => Self::Dark,
            _ => Self::System,
        }
    }
}

/// 设置页的两个单选组（外壳按来源 id 分辨动作）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsIds {
    pub theme_radio: WidgetId,
    pub appearance_radio: WidgetId,
}

/// 工厂与外壳共享的当前页状态。
#[derive(Default)]
pub struct PageShared {
    /// 当前页的动作回调；换页时清空。
    pub action: Option<PageAction>,
    /// 页边距节点（首个示例之前的 `Border`），`on_width_class` 改它。
    pub margin: Option<WidgetId>,
    /// 当前宽度档的页边距（外壳按 `on_width_class` 写；`None` = 24）。
    ///
    /// 为什么要缓存：页边距节点是**建页时**才创建的（横幅要排在它前面），而
    /// `on_width_class` 可能先于建页触发 —— 只改节点会把首帧的窄档边距丢成 24。
    pub page_pad: Option<f32>,
    /// 启动时要聚焦的控件（`EDITOR_FOCUS` 钩子）。
    pub focus: Option<WidgetId>,
    /// 本页的文本输入类控件（光标形状按它们判定，dg-3a 行为测试用）。
    pub text_inputs: Vec<WidgetId>,
    /// 主题选择（设置页读、外壳写）。
    pub theme_choice: ThemeChoice,
    /// 外观包（设置页读、外壳写）。
    pub appearance: AppearanceId,
    /// 分类页 / 全部控件页 / What's New / 搜索结果页的网格。
    pub category_grid: Option<WidgetId>,
    pub category_page: Option<crate::catalog::Category>,
    pub all_controls_grid: Option<WidgetId>,
    /// What's New 页的网格（`status != None` 的项，不分段）。
    pub whats_new_grid: Option<WidgetId>,
    pub search_grid: Option<WidgetId>,
    /// 设置页单选组 id。
    pub settings_ids: Option<SettingsIds>,
    /// 搜索结果查询（外壳导航前写入；`PageBuilder::new` 不清空）。
    pub search_query: String,
}

/// 工厂持有的共享句柄；外壳在 `new` 时留一份克隆。
pub type SharedPage = Rc<RefCell<PageShared>>;

/// 页标题字号（XCG 1.1.1.0 分类页 `TitleTextBlockStyle`：24 pt，行高 32、细体）。
pub const PAGE_TITLE_SIZE: f32 = 24.0;
/// 页标题行高（同上）。
pub const PAGE_TITLE_LINE: f32 = 32.0;

/// 内容区左右内边距：宽 / 中档 24、窄档 14（XCG 1.1.1.0 真机采样 2026-12-07）。
/// 出处与取样局限见 `CANON_VS_TEMPORARY` T84。
pub const PAGE_PAD: f32 = 24.0;
/// 宽档页边距：真机宽档与中档同为 24（dg-9 起不再是 56；旧值来自 Win11 一代 WinUI Gallery）。
pub const PAGE_PAD_WIDE: f32 = 24.0;
/// 窄档页边距（真机 125% 下约 14.4 逻辑像素，取整数 14）。
pub const PAGE_PAD_NARROW: f32 = 14.0;
/// 示例区最小宽（触发选项栏换行的阈值来源，~640 总宽）。
const EXAMPLE_CONTENT_MIN_W: f32 = 420.0;
/// 选项栏最小宽。
const EXAMPLE_OPTIONS_MIN_W: f32 = 200.0;

/// 页构造器（目录表 `page` 字段的参数）。
pub struct PageBuilder<'a> {
    tree: &'a mut Tree,
    theme: MetroTheme,
    shared: SharedPage,
    /// 页的外层列（无内边距，铺满内容区）：通栏横幅挂这里。
    outer: WidgetId,
    /// 页内容列（有页边距）。**首次要放内容时才建** —— 横幅必须排在它前面，
    /// 而 `Tree::insert` 只能追加，不能插到已有节点之前（dg-9 通栏横幅）。
    column: Option<WidgetId>,
    /// 页根（ScrollView）。
    scroll: WidgetId,
    first_example: bool,
}

impl<'a> PageBuilder<'a> {
    /// 建页根：ScrollView（Frame 的滚动恢复依赖它）→ 外层列；内容列按需再建。
    pub fn new(tree: &'a mut Tree, host: WidgetId, theme: MetroTheme, shared: SharedPage) -> Self {
        {
            let mut s = shared.borrow_mut();
            s.action = None;
            s.margin = None;
            s.focus = None;
            s.text_inputs.clear();
            // 页级 id 不跨页：设置页 / 目录网格的动作来源只对当前页有效。
            s.category_grid = None;
            s.category_page = None;
            s.all_controls_grid = None;
            s.whats_new_grid = None;
            s.search_grid = None;
            s.settings_ids = None;
        }
        let scroll = tree.insert(host, MetroScrollView::new(Size::new(0.0, 0.0), Size::ZERO));
        let outer = tree.insert(scroll, Stack::column().with_spacing(0.0));
        Self {
            tree,
            theme,
            shared,
            outer,
            column: None,
            scroll,
            first_example: true,
        }
    }

    /// 内容列（带页边距）。第一次调用时建页边距 Border 并登记给 `on_width_class`。
    fn content_column(&mut self) -> WidgetId {
        if let Some(column) = self.column {
            return column;
        }
        let pad = self.shared.borrow().page_pad.unwrap_or(PAGE_PAD);
        let margin = self.tree.insert(
            self.outer,
            Border::new()
                .background(ThemeColor::Background)
                .padding(Insets::all(pad)),
        );
        let column = self.tree.insert(margin, Stack::column().with_spacing(0.0));
        self.shared.borrow_mut().margin = Some(margin);
        self.column = Some(column);
        column
    }

    /// 页根 id（Frame 的页键 / 滚动恢复用）。
    pub fn root(&self) -> WidgetId {
        self.scroll
    }

    pub fn tree(&mut self) -> &mut Tree {
        self.tree
    }

    pub fn theme(&self) -> &MetroTheme {
        &self.theme
    }

    /// 共享状态（页级 id、搜索查询、设置选择）。
    pub fn shared(&self) -> SharedPage {
        self.shared.clone()
    }

    /// 设置页主题选择。
    pub fn theme_choice(&self) -> ThemeChoice {
        self.shared.borrow().theme_choice
    }

    /// 设置页外观包。
    pub fn appearance(&self) -> AppearanceId {
        self.shared.borrow().appearance
    }

    /// 搜索结果查询。
    pub fn search_query(&self) -> String {
        self.shared.borrow().search_query.clone()
    }

    /// 页标题（Subheader）。
    pub fn title(&mut self, title_key: &str) -> WidgetId {
        self.label(
            kanesumi_i18n::tr(title_key),
            self.theme.typography.subheader,
            ThemeColor::OnSurface,
        )
    }

    /// 一句说明（Body / 次级色）。
    pub fn summary(&mut self, summary_key: &str) -> WidgetId {
        self.label(
            kanesumi_i18n::tr(summary_key),
            self.theme.typography.body,
            ThemeColor::OnSurfaceVariant,
        )
    }

    /// 分区小标题（Subtitle）。
    pub fn section(&mut self, heading_key: &str) -> WidgetId {
        self.label(
            kanesumi_i18n::tr(heading_key),
            self.theme.typography.subtitle,
            ThemeColor::OnSurface,
        )
    }

    /// 任意文案（调用方给样式 / 颜色；i18n 后的文本）。
    pub fn text(
        &mut self,
        text: impl Into<String>,
        style: kanesumi_core::TextStyle,
        color: ThemeColor,
    ) -> WidgetId {
        self.label(text.into(), style, color)
    }

    /// 往内容列放一个任意控件。
    pub fn widget<W: Widget + 'static>(&mut self, widget: W) -> WidgetId {
        let column = self.content_column();
        self.tree.insert(column, widget)
    }

    /// 往内容列放控件并给布局属性（网格定高这类外壳几何）。
    pub fn widget_with<W: Widget + 'static>(
        &mut self,
        props: LayoutProps,
        widget: W,
    ) -> WidgetId {
        let column = self.content_column();
        self.tree.insert_with(column, widget, props)
    }

    /// 通栏块（横幅）：挂外层列，**不吃页边距**，跨满内容区。
    pub fn bleed<W: Widget + 'static>(&mut self, props: LayoutProps, widget: W) -> WidgetId {
        self.tree.insert_with(self.outer, widget, props)
    }

    /// 页标题（XCG `TitleTextBlockStyle`：24 pt / 行高 32 / 细体）。分类页用。
    pub fn page_title(&mut self, title_key: &str) -> WidgetId {
        let style = TextStyle::new(PAGE_TITLE_SIZE, PAGE_TITLE_LINE, FontWeight::Light);
        self.label(kanesumi_i18n::tr(title_key), style, ThemeColor::OnSurface)
    }

    /// 往内容列放一个横向容器（版本号 + 链接这类一行内容）。
    pub fn row(&mut self, f: impl FnOnce(&mut Tree, WidgetId)) -> WidgetId {
        let column = self.content_column();
        let row = self.tree.insert(column, Stack::row().with_spacing(12.0));
        f(self.tree, row);
        row
    }

    /// 标题 + 说明（键走 gallery i18n）。
    pub fn header(&mut self, title_key: &str, summary_key: &str) {
        self.title(title_key);
        self.gap(8.0);
        self.summary(summary_key);
        self.gap(24.0);
    }

    /// 小标题 + 示例卡。`f` 往卡片里放示例区 / 选项 / 输出 / 源码。
    pub fn example(
        &mut self,
        _id: &'static str,
        heading_key: &str,
        f: impl FnOnce(&mut ExampleBuilder<'_>),
    ) {
        if self.first_example {
            self.first_example = false;
        } else {
            self.gap(32.0);
        }
        self.label(
            kanesumi_i18n::tr(heading_key),
            self.theme.typography.subtitle,
            ThemeColor::OnSurface,
        );
        self.gap(12.0);
        let column = self.content_column();
        let card = self.tree.insert(
            column,
            Border::new()
                .background(self.theme.colors.surface)
                .stroke(self.theme.colors.control_stroke, 1.0),
        );
        let card_col = self
            .tree
            .insert(card, Stack::column().with_spacing(0.0));
        let row = self
            .tree
            .insert(card_col, AdaptiveStack::with_spacing(0.0));
        let content_box = self.tree.insert_with(
            row,
            Border::new().padding(Insets::all(12.0)),
            LayoutProps::default()
                .with_min(Size::new(EXAMPLE_CONTENT_MIN_W, 0.0))
                .with_grow(1.0),
        );
        let content_col = self
            .tree
            .insert(content_box, Stack::column().with_spacing(8.0));
        // 选项栏：1 px divider 描边（元素树没有单边分隔线，整圈描边是最近的现有能力）。
        let options_box = self.tree.insert_with(
            row,
            Border::new()
                .padding(Insets::all(16.0))
                .stroke(self.theme.colors.divider, 1.0),
            LayoutProps::default().with_min(Size::new(EXAMPLE_OPTIONS_MIN_W, 0.0)),
        );
        let options_col = self
            .tree
            .insert(options_box, Stack::column().with_spacing(8.0));

        let mut ex = ExampleBuilder {
            tree: self.tree,
            theme: self.theme,
            shared: self.shared.clone(),
            content_col,
            options_col,
            options_box,
            card_col,
        };
        f(&mut ex);
        // 没有选项 / 输出时去掉空白右栏（否则每张卡右侧都留 200 px 空块）。
        if ex.tree.children(ex.options_col).is_empty() {
            ex.tree.remove(ex.options_box);
        }
    }

    /// 标记启动时要聚焦的控件（`KANESUMI_GALLERY_EDITOR_FOCUS`）。
    pub fn set_focus(&mut self, id: WidgetId) {
        self.shared.borrow_mut().focus = Some(id);
    }

    /// 注册当前页的动作回调（换页自动清空）。
    pub fn on_action(
        &mut self,
        f: impl FnMut(&mut Tree, WidgetId, &Action) + 'static,
    ) {
        self.shared.borrow_mut().action = Some(Box::new(f));
    }

    pub fn control_placeholder(&mut self, id: &'static str) {
        let Some(info) = crate::catalog::control(id) else {
            self.header("gallery-placeholder", "gallery-placeholder");
            return;
        };
        self.header(info.title_key, info.summary_key);
        self.label(
            format!(
                "{} · {}",
                kanesumi_i18n::tr(info.category.title_key()),
                crate::catalog::status_text(info.status)
            ),
            self.theme.typography.caption,
            ThemeColor::OnSurfaceVariant,
        );
        self.gap(24.0);
        self.label(
            kanesumi_i18n::tr("gallery-placeholder"),
            self.theme.typography.subtitle,
            ThemeColor::OnSurfaceVariant,
        );
    }

    fn label(&mut self, text: String, style: kanesumi_core::TextStyle, color: ThemeColor) -> WidgetId {
        let column = self.content_column();
        self.tree
            .insert(column, Label::new(text).style(style).color(color))
    }

    pub fn gap(&mut self, height: f32) {
        let column = self.content_column();
        self.tree.insert_with(
            column,
            Border::new(),
            LayoutProps::default().with_height(Some(height)),
        );
    }
}

/// 运行时预热：把 10 个分类页的标题与说明按给定内容宽先排一遍（pf-4）。
///
/// 说明段是长文本、宽度随窗口变，所以宽度由外壳在布局后传入（内容区宽 − 两侧页边距）。
/// 与 [`PageBuilder::title`] / [`PageBuilder::summary`]（都落到 `Label`）走同一组实参：
/// 标题 `subheader`、说明 `body`，换行宽度 = 内容宽 − 2×页边距。
pub fn prewarm_text(engine: &kanesumi_canvas::text::TextEngine, theme: &MetroTheme, content_width: f32) {
    let width = (content_width - 2.0 * PAGE_PAD).max(1.0);
    for cat in crate::catalog::Category::ALL {
        for (key, style) in [
            (cat.title_key(), theme.typography.subheader),
            (cat.summary_key(), theme.typography.body),
        ] {
            let text = kanesumi_i18n::tr(key);
            engine.measure_with_spacing_weighted(
                &text,
                style.size,
                style.letter_spacing_em,
                style.weight,
            );
            engine.layout_with_spacing_weighted(
                &text,
                style.size,
                style.letter_spacing_em,
                width,
                style.weight,
            );
        }
    }
}

/// 单个示例卡的构造句柄。
pub struct ExampleBuilder<'a> {
    tree: &'a mut Tree,
    theme: MetroTheme,
    shared: SharedPage,
    content_col: WidgetId,
    options_col: WidgetId,
    options_box: WidgetId,
    card_col: WidgetId,
}

impl ExampleBuilder<'_> {
    pub fn theme(&self) -> &MetroTheme {
        &self.theme
    }

    /// 往示例区放控件，返回 id。
    pub fn content<W: Widget + 'static>(&mut self, widget: W) -> WidgetId {
        self.tree.insert(self.content_col, widget)
    }

    /// 带布局属性的示例区插入：控件需要按规范定宽 / 定高时用（dg-5a 起）。
    ///
    /// 不用 `content` + 事后 `update_props`：量测在插入后才发生，先给属性省一次重排。
    pub fn content_with<W: Widget + 'static>(
        &mut self,
        props: LayoutProps,
        widget: W,
    ) -> WidgetId {
        self.tree.insert_with(self.content_col, widget, props)
    }

    /// 带布局属性的容器插入：插入后立刻往容器里放子节点（dg-5d 起）。
    ///
    /// `content_with` 只返回 id，拿不到 `&mut Tree`；容器类控件（TwoPaneView / ParallaxView /
    /// 覆盖式 SwipeControl）必须在插入的同一处填子节点，故单列一个入口，避免页面为拿树而
    /// 复制一份 `PageBuilder` 的内部结构。
    pub fn content_container<W: Widget + 'static>(
        &mut self,
        props: LayoutProps,
        widget: W,
        f: impl FnOnce(&mut Tree, WidgetId),
    ) -> WidgetId {
        let id = self.tree.insert_with(self.content_col, widget, props);
        f(self.tree, id);
        id
    }

    /// 文本输入类控件：插入并登记，外壳据此给出 I 形光标。
    pub fn text_input<W: Widget + 'static>(&mut self, widget: W) -> WidgetId {
        let id = self.content(widget);
        self.shared.borrow_mut().text_inputs.push(id);
        id
    }

    /// 多控件示例区：创建一个纵向 Stack，调用方往里插子节点。
    pub fn content_stack(
        &mut self,
        f: impl FnOnce(&mut Tree, WidgetId),
    ) -> WidgetId {
        let col = self.tree.insert(self.content_col, Stack::column().with_spacing(8.0));
        f(self.tree, col);
        col
    }

    /// 往选项栏放控件（可与 `output` 交错调用）。
    pub fn options(&mut self, f: impl FnOnce(&mut OptionsBuilder<'_>)) {
        let mut o = OptionsBuilder {
            tree: self.tree,
            column: self.options_col,
        };
        f(&mut o);
    }

    /// 输出行（Label），返回 id 供页面逻辑改写。
    ///
    /// 初值不可见：空输出行仍占一行高，会把同列的选项（复选框等）推下去，
    /// 视觉上像「选项在面板里居中」。页面写第一段文字时再 `set_visible`。
    pub fn output(&mut self, _key: &str) -> WidgetId {
        self.tree.insert_with(
            self.options_col,
            Label::new(String::new())
                .style(self.theme.typography.body)
                .color(ThemeColor::OnSurfaceVariant),
            LayoutProps::default().with_visible(false),
        )
    }

    /// 源代码块（默认收起的 Expander）；返回 Expander id（测试用，调用方可忽略）。
    pub fn source(&mut self, source: impl Into<String>) -> WidgetId {
        let expander = self.tree.insert(
            self.card_col,
            MetroExpander::new(kanesumi_i18n::tr("example-source")),
        );
        self.tree.insert(
            expander,
            MetroSelectableText::new(source.into()).with_style(self.theme.typography.body_small),
        );
        expander
    }
}

/// 改写 [`ExampleBuilder::output`] 建的行并显示它（页动作回调里用）。
///
/// 输出行初值不可见（见 [`ExampleBuilder::output`]），第一次写入才显形；
/// 传 `None` 时空操作，页面不必为「还没拿到 id」写分支。
pub fn set_output(tree: &mut Tree, id: Option<WidgetId>, text: impl Into<String>) {
    let Some(id) = id else { return };
    let text = text.into();
    tree.update_props(id, |p| p.visible = true);
    tree.edit::<Label, _>(id, |label, ctx| {
        label.text = text;
        ctx.invalidate_measure();
    });
}

/// 隐藏一个输出行（选项把控件恢复原状时用，避免旧提示留在面板里）。
pub fn hide_output(tree: &mut Tree, id: Option<WidgetId>) {
    let Some(id) = id else { return };
    tree.update_props(id, |p| p.visible = false);
}

/// 选项栏构造句柄。
pub struct OptionsBuilder<'a> {
    tree: &'a mut Tree,
    column: WidgetId,
}

impl OptionsBuilder<'_> {
    pub fn add<W: Widget + 'static>(&mut self, widget: W) -> WidgetId {
        self.tree.insert(self.column, widget)
    }
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::{MetroButton, MetroCheckBox};
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Border;

    use super::*;

    fn build_example(width: f32) -> (TestHarness, WidgetId, WidgetId) {
        kanesumi_i18n::register(crate::GALLERY);
        let mut h = TestHarness::new(width, 1400.0);
        let host = h.tree.insert(h.root(), Border::new());
        let theme = MetroTheme::ether_dark();
        let mut page = PageBuilder::new(&mut h.tree, host, theme, SharedPage::default());
        let mut content = None;
        let mut option = None;
        page.example("demo", "button-example-text", |ex| {
            content = Some(ex.content(MetroButton::new("B")));
            ex.options(|o| {
                option = Some(o.add(MetroCheckBox::new("C")));
            });
        });
        h.frame();
        (h, content.unwrap(), option.unwrap())
    }

    /// 宽内容区：选项栏在示例区右侧（同一行、x 更大）。
    #[test]
    fn example_options_beside_when_wide() {
        let (h, content, option) = build_example(900.0);
        let c = h.rect(content);
        let o = h.rect(option);
        assert!(o.origin.x > c.right(), "选项栏应在右侧：{o:?} vs {c:?}");
        assert!(
            o.origin.y < c.bottom() && o.bottom() > c.origin.y,
            "应在同一行：{o:?} vs {c:?}"
        );
    }

    /// 选项栏内容顶端对齐（WinUI `ControlExample` 选项区带内边距、从顶排起）。
    #[test]
    fn option_controls_start_at_panel_top() {
        let (h, _content, option) = build_example(900.0);
        let parent = h.tree.parent(option).expect("选项列");
        let panel = h.tree.parent(parent).expect("选项框");
        let o = h.rect(option);
        let p = h.rect(panel);
        assert!(
            (o.origin.y - p.origin.y - 16.0).abs() <= 1.0,
            "选项内容应从面板顶 + padding 起排：option={o:?} panel={p:?}"
        );
    }

    /// 首帧路径：页边距节点在**建页时**创建，宽度档回调可能先于建页 —— 新页要读
    /// `PageShared::page_pad` 的当前值，而不是恒用 24（否则窄档首帧错成 24）。
    #[test]
    fn new_page_uses_carried_page_pad() {
        kanesumi_i18n::register(crate::GALLERY);
        let mut h = TestHarness::new(400.0, 400.0);
        let host = h.tree.insert(h.root(), Border::new());
        let shared = SharedPage::default();
        shared.borrow_mut().page_pad = Some(crate::page::PAGE_PAD_NARROW);
        {
            let mut page =
                PageBuilder::new(&mut h.tree, host, MetroTheme::ether_dark(), shared.clone());
            page.gap(10.0);
        }
        h.frame();
        let margin = shared.borrow().margin.expect("建页后应有页边距节点");
        let padding = h.tree.get::<Border>(margin).expect("页边距应是 Border").padding;
        assert!(
            (padding.left - crate::page::PAGE_PAD_NARROW).abs() < 0.5
                && (padding.right - crate::page::PAGE_PAD_NARROW).abs() < 0.5,
            "新页应继承 page_pad=14：{padding:?}"
        );
    }

    /// 窄内容区：选项栏换到示例区下方（横排容器换成纵向）。
    #[test]
    fn example_options_below_when_narrow() {
        let (h, content, option) = build_example(500.0);
        let c = h.rect(content);
        let o = h.rect(option);
        assert!(
            o.origin.y >= c.bottom(),
            "选项栏应在下方：{o:?} vs {c:?}"
        );
    }
}
