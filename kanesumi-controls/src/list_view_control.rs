// list_view_control.rs —— ListView / GridView 元素控件：数据条数 + ItemTemplate → 虚拟化项。
//
// 真值：Windows SDK 10.0.26100 `generic.xaml` / `themeresources.xaml` 的 ListViewItem /
// GridViewItem 默认样式（参 docs/CONTROL_SPEC.md §7）。行高、左右内边距、悬停 / 选中底、
// 键盘导航、虚拟化与滚动全由控件负责；模板只描述「一项里放什么」。
//
// 虚拟化复用 ItemsRepeater 同源的核心：`MetroRepeater`（Stack 可见范围）、
// `MetroScrollView`（offset / 滚动条 / 滚轮），以及 `list_view.rs` 的 `ListSelection`
//（单选 / 多选 / Shift 锚点）。本文件只做「索引 → 项壳 + 模板子树」的簿记。
//
// 为什么不像 ItemsRepeater 那样内嵌一个 repeater 子节点：`ItemFactory::build` 没有树句柄，
// 模板子节点只能等项壳 realize 后才有父节点可插；内嵌会多出一帧空白。这里在 ListView 自己的
// realize 里建壳、随即把模板铺进壳的内容容器（`RealizeCtx::insert_child_at`），首帧即完整。
//
// 任务书原写「新文件 list_view.rs」，该文件名已被纯状态与几何的列表行为核心占用；为守住
// 那份文件「不持 Scene、不做命中、不建节点」的契约，控件落在这里，类型仍从 lib.rs 导出。

use std::collections::BTreeMap;

use kanesumi_canvas::Scene;
use kanesumi_canvas::text::TextEngine;
use kanesumi_core::{Brush, MetroTheme, Point, Rect, Size, sizes};
use kanesumi_element::widgets::Stack;
use kanesumi_element::{
    AccessInfo, AccessRole, Align, ArrangeCtx, Event, EventCtx, Insets, Key, LayoutProps,
    MeasureCtx, Modifiers, PaintCtx, RealizeCtx, ScrollPhase, ScrollSource, UpdateCtx, Widget,
    WidgetId,
};

use crate::list::ListSelectionChanged;
use crate::list_view::{LIST_OVERSCAN_ROWS, ListSelection};
use crate::repeater::MetroRepeater;
use crate::scroll_view::{MetroScrollView, SCROLLBAR_THICKNESS, ScrollOffsetChanged};

/// 滚动条可见时内容区右侧预留的空白：轨道宽 + 间距（与 `MetroScrollView` 同一算式）。
const SCROLLBAR_GUTTER: f32 = SCROLLBAR_THICKNESS + sizes::SCROLLBAR_CONTENT_GAP;

/// 选择模式（XAML `ListViewSelectionMode` 的子集）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum SelectionMode {
    /// 只移动焦点 / 发点击动作，不改选中集合。
    None,
    /// 单选：点击 / 空格 / 回车 / 方向键都只保留一项。
    #[default]
    Single,
    /// 多选：点击与空格切换单项，Shift+点击 / Shift+方向键从锚点连选。
    Multiple,
}

/// 某项被激活（点击或回车）。`0` 起索引。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListItemInvoked(pub usize);

/// 模板可用的项内插入器。
///
/// 插入目标 = 该项的内容容器（ListView 是横向 Stack，GridView 是纵向 Stack）；
/// 容器负责间距，项壳负责 Padding / 居中 / 命中。模板**只在项 realize 时调用**。
pub struct ItemBuilder<'a, 'b> {
    ctx: &'a mut RealizeCtx<'b>,
    host: WidgetId,
    axis: StackAxis,
    /// 本项内容框尺寸（模板按它排版；流体网格里随视口变）。
    cell: Size,
}

impl ItemBuilder<'_, '_> {
    /// 本项内容框尺寸（已扣项壳的 4 px 右下外边距）。
    ///
    /// 固定格 `GridView::new(count, cell, …)` 里就是传入的 `cell`；`with_fluid(true)`
    /// 时宽随视口流体变化（高仍是 cell 高），模板在 `push_with` 里用这个宽定卡片宽。
    pub fn cell(&self) -> Size {
        self.cell
    }

    /// 追加一个子元素；交叉轴按项类型给默认对齐（List 竖向 Center、Grid 横向 Center）。
    pub fn push(&mut self, widget: impl Widget) -> WidgetId {
        self.push_with(widget, LayoutProps::default())
    }

    /// 追加一个子元素并给出框架布局属性。显式对齐 / 宽高 / grow 优先于项默认。
    pub fn push_with(&mut self, widget: impl Widget, mut props: LayoutProps) -> WidgetId {
        match self.axis {
            StackAxis::Row => {
                if props.v_align == Align::Auto {
                    // ListViewItem 内容对齐 = Left / Center（generic.xaml）。行内容器里
                    // 每个子项竖向居中，色块不会把行撑满、文字也不会贴顶。
                    props.v_align = Align::Center;
                }
            }
            StackAxis::Column => {
                if props.h_align == Align::Auto {
                    // GridViewItem 内容对齐 = Center / Center。
                    props.h_align = Align::Center;
                }
            }
        }
        self.ctx.insert_child_at_with(self.host, widget, props)
    }

    /// 在任意已插入节点下追加子元素（搭两行文字 / 图标 + 文本列这类嵌套结构）。
    /// 与 [`Self::push`] 不同，这里不套项默认对齐 —— 嵌套容器自己决定子项摆放。
    pub fn push_into(&mut self, parent: WidgetId, widget: impl Widget) -> WidgetId {
        self.ctx.insert_child_at(parent, widget)
    }

    /// 同 [`Self::push_into`]，带框架布局属性。
    pub fn push_into_with(
        &mut self,
        parent: WidgetId,
        widget: impl Widget,
        props: LayoutProps,
    ) -> WidgetId {
        self.ctx.insert_child_at_with(parent, widget, props)
    }

    /// 模板量测 / 取色用的主题。
    pub fn theme(&self) -> &MetroTheme {
        self.ctx.theme()
    }

    /// 模板量测文字用的排版引擎。
    pub fn engine(&self) -> &TextEngine {
        self.ctx.engine()
    }

    /// 内容容器节点（一般不需要；要挂自定义布局时用）。
    pub fn host(&self) -> WidgetId {
        self.host
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StackAxis {
    Row,
    Column,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum ListKind {
    /// 纵向等高行（ItemsRepeater `ItemLayout::Stack` 的语义）。
    List { item_height: f32 },
    /// 等格网格（ItemsRepeater `ItemLayout::UniformGrid` 的语义）；`cell` 为**内容**尺寸，
    /// 外边距 4 由项壳加在右 / 下（GridViewItem 真值）。
    Grid { cell: Size, spacing: f32 },
}

/// 模板闭包类型：项索引 + 项内插入器（只在项 realize 时调用）。
type ItemTemplate = Box<dyn FnMut(&mut ItemBuilder<'_, '_>, usize)>;

/// ListView —— 数据条数 + ItemTemplate 的虚拟化列表容器。
///
/// 只实现视口 + 上下各 [`LIST_OVERSCAN_ROWS`] 行的项；滚动 / 选择 / 键盘 / 命中全在控件内。
/// 模板通过 [`ItemBuilder`] 往项的内容容器里插子元素，不接触行高、内边距、命中几何。
///
/// ```
/// use kanesumi_controls::{ListView, ListItemInvoked};
/// use kanesumi_element::widgets::Label;
///
/// let list = ListView::new(3, |b, i| {
///     b.push(Label::new(format!("第 {i} 项")));
/// });
/// assert_eq!(list.item_count(), 3);
/// let _ = core::mem::size_of::<ListItemInvoked>();
/// ```
pub struct ListView {
    count: usize,
    template: Option<ItemTemplate>,
    kind: ListKind,
    selection_mode: SelectionMode,
    selection: ListSelection,
    /// 焦点行（lead）。单选时通常也是选中项；多选时可以不选中。
    lead: Option<usize>,
    scroll: MetroScrollView,
    realized: BTreeMap<usize, WidgetId>,
    /// 上一帧视口（realize 的首帧用表面兜底）。
    viewport: Size,
    /// 网格列数（ListView 恒 1）。
    columns: usize,
    /// 本轮 realize 要重建全部项（数据变化 / 换模板）。
    dirty: bool,
    /// 首次出现 / 整体换数据后的下一次 realize：给可见项播 Entrance（dm-2）。
    entrance_pending: bool,
    /// 是否允许入场动画（`with_entrance(false)` 关闭）。
    entrance: bool,
    /// 模板累计调用次数（验收：只对首次进入实现区的项调用）。
    template_calls: usize,
    /// 内容区右侧让给滚动条的宽度（0 = 无滚动条）。
    gutter: f32,
    /// 最近一次按下的修饰键（`Event::Click` 不带修饰键，Ctrl / Shift 点选靠它）。
    last_modifiers: Modifiers,
    /// 项壳底色（None = 透明，悬停 / 选中底直接落在列表底上）。
    ///
    /// 为什么要壳来画而不是模板自己画（2026-12-07，dg-9）：项壳的悬停 / 选中底在
    /// `paint` 里先画、模板子树后画 —— 模板自带的实心卡底会把它整块盖掉。卡片类模板
    /// （Gallery 目录卡 345×140）需要实心底又要保留悬停反馈，故底色上移一层由壳持有。
    item_fill: Option<Brush>,
    /// 网格项是否按可用宽**流体**铺满（`GridView::with_fluid(true)`）。
    ///
    /// 列数仍由 `cell.width` 当最小宽算出；每列的外框宽改成「可用宽 − 间距」的均分，
    /// 模板经 [`ItemBuilder::cell`] 拿到实际内容宽，自己按该宽排版（Gallery 窄档卡片
    /// 拉满 558 宽就是这条路径）。列表模式忽略本字段。
    fluid: bool,
    /// Reveal 可选样式（R0 §9.2 的 `ListViewItemRevealStyle` / `GridViewItemRevealStyle`）。
    ///
    /// `None` = 按控件缺省：GridViewItem 默认用 Reveal（R0 §9.1，WinUI 2.x 源；
    /// OS 侧待补核），ListViewItem 默认不用。`with_reveal(true)` 可让列表行也走 Reveal。
    reveal: Option<bool>,
}

impl ListView {
    /// 等高行列表；`item_height` 默认 40（ListViewItem MinHeight）。
    pub fn new(
        count: usize,
        template: impl FnMut(&mut ItemBuilder<'_, '_>, usize) + 'static,
    ) -> Self {
        Self::with_kind(
            count,
            ListKind::List {
                item_height: sizes::LIST_ROW_MIN_HEIGHT,
            },
            Box::new(template),
        )
    }

    fn with_kind(count: usize, kind: ListKind, template: ItemTemplate) -> Self {
        let mut scroll = MetroScrollView::default();
        // 与 ItemsRepeater 同：滚轮离散步即时生效，不做 150 ms 平滑追踪。
        scroll.smooth_scroll = false;
        Self {
            count,
            template: Some(template),
            kind,
            selection_mode: SelectionMode::Single,
            selection: ListSelection::default(),
            lead: None,
            scroll,
            realized: BTreeMap::new(),
            viewport: Size::ZERO,
            columns: 1,
            dirty: true,
            entrance_pending: true,
            entrance: true,
            template_calls: 0,
            gutter: 0.0,
            last_modifiers: Modifiers::NONE,
            item_fill: None,
            fluid: false,
            reveal: None,
        }
    }

    /// 项壳底色（`None` = 透明，默认）。卡片类模板用它画实心卡底，同时保住悬停反馈。
    pub fn with_item_fill(mut self, fill: Option<impl Into<Brush>>) -> Self {
        self.item_fill = fill.map(Into::into);
        self.dirty = true;
        self
    }

    /// 行高（夹到 MinHeight 40）。变高行未做（`ItemsRepeater` 只支持定高，见报告）。
    pub fn with_item_height(mut self, height: f32) -> Self {
        if let ListKind::List { item_height } = &mut self.kind {
            *item_height = height.max(sizes::LIST_ROW_MIN_HEIGHT);
            self.dirty = true;
        }
        self
    }

    /// 选择模式（默认 Single）。
    pub fn with_selection_mode(mut self, mode: SelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// 运行时切换选择模式（语义与 [`Self::with_selection_mode`] 一致）。
    ///
    /// 切到 `None` 清空选中；切到 `Single` 把多选收窄到一项（优先焦点行，焦点未选中
    /// 时取最小选中项；本来就空则保持空）；切到 `Multiple` 保留现有选中。
    ///
    /// 已实现项壳的选中底在下一轮 realize 对账 —— 调用方须经 `Tree::edit`
    ///（它默认置量测失效并触发 realize），否则屏上的旧高亮会留一帧。
    pub fn set_selection_mode(&mut self, mode: SelectionMode) {
        if self.selection_mode == mode {
            return;
        }
        self.selection_mode = mode;
        match mode {
            SelectionMode::None => self.selection.clear(),
            SelectionMode::Single => {
                let keep = self
                    .lead
                    .filter(|index| self.selection.contains(*index))
                    .or_else(|| self.selection.items().first().copied());
                match keep {
                    Some(index) => self.selection.select_only(index),
                    None => self.selection.clear(),
                }
            }
            // 多选不主动改集合：从 None 回来时保持「没有选中」的既有状态。
            SelectionMode::Multiple => {}
        }
    }

    /// 首次入场动画开关（默认开；WinUI `ItemContainerTransitions` 的 Entrance）。
    pub fn with_entrance(mut self, on: bool) -> Self {
        self.entrance = on;
        self
    }

    /// 可选 Reveal 样式（R0 §9.2 `ListViewItemRevealStyle`，默认关）。
    ///
    /// `GridView` 另有缺省开（R0 §9.1）；列表行要 Reveal 时显式开。
    pub fn with_reveal(mut self, on: bool) -> Self {
        self.reveal = Some(on);
        self
    }

    /// 初始滚动偏移（夹到 [0, max]；用于快照 / 恢复位置）。
    pub fn with_initial_scroll(mut self, offset: f32) -> Self {
        self.scroll.offset = offset.max(0.0);
        self
    }

    /// 数据条数变化：夹紧选中 / 焦点，下一帧重建实现区。
    ///
    /// 调用方须经 `Tree::edit`（它会置量测失效，框架据此重新 realize），或自行
    /// `invalidate_measure`。参 `Tree::edit` 的失效契约。
    pub fn set_count(&mut self, count: usize) {
        if self.count == count {
            return;
        }
        // 0 → N：首次有项，补一次入场（初始的空 realize 已把首次标志消费掉）。
        if self.count == 0 && count > 0 {
            self.entrance_pending = true;
        }
        self.count = count;
        self.selection.retain_within(count);
        self.lead = match self.lead {
            Some(i) if count > 0 => Some(i.min(count - 1)),
            _ => None,
        };
        self.dirty = true;
    }

    /// 数据内容 / 顺序变化：下一帧对实现区重跑模板（节点按索引重建）。
    pub fn items_changed(&mut self) {
        self.dirty = true;
        self.entrance_pending = true;
    }

    pub fn item_count(&self) -> usize {
        self.count
    }

    /// 当前选中项（升序）。
    pub fn selected_indices(&self) -> &[usize] {
        self.selection.items()
    }

    pub fn is_selected(&self, index: usize) -> bool {
        self.selection.contains(index)
    }

    /// 焦点行（键盘光标）；未聚焦过为 None。
    pub fn focus_index(&self) -> Option<usize> {
        self.lead
    }

    pub fn selection_mode(&self) -> SelectionMode {
        self.selection_mode
    }

    /// 已实现的项数（视口 + overscan，远小于数据条数）。
    pub fn realized_count(&self) -> usize {
        self.realized.len()
    }

    /// 已实现项的索引（升序）。
    pub fn realized_indices(&self) -> Vec<usize> {
        self.realized.keys().copied().collect()
    }

    /// 模板累计调用次数。
    pub fn template_calls(&self) -> usize {
        self.template_calls
    }

    pub fn offset(&self) -> f32 {
        self.scroll.offset
    }

    pub fn max_offset(&self) -> f32 {
        self.max_offset_with(self.viewport.height)
    }

    fn max_offset_with(&self, viewport_h: f32) -> f32 {
        (self.content_length() - viewport_h).max(0.0)
    }

    /// 滚动到指定偏移（夹紧；下一帧由调用方触发 realize / arrange）。
    pub fn scroll_to(&mut self, offset: f32) {
        let max = self.max_offset();
        self.scroll.scroll_to(offset.clamp(0.0, max), false);
    }

    /// 按增量滚动（正 = 向下）。
    pub fn scroll_by(&mut self, dy: f32) {
        self.scroll_to(self.scroll.offset + dy);
    }
}

impl ListView {
    /// 内容区宽（视口宽减滚动条让位）。
    fn content_width(&self) -> f32 {
        (self.viewport.width - self.gutter).max(0.0)
    }

    /// 网格列数；ListView 恒 1。
    fn columns_for(&self, width: f32) -> usize {
        match self.kind {
            ListKind::List { .. } => 1,
            ListKind::Grid { cell, spacing } => {
                let outer_w = cell.width + sizes::GRID_ITEM_MARGIN;
                let stride = outer_w + spacing;
                if stride <= 0.0 || width <= 0.0 {
                    1
                } else {
                    (((width + spacing) / stride).floor() as usize).max(1)
                }
            }
        }
    }

    /// 内容总主轴长（不含滚动偏移）。
    fn content_length_with(&self, columns: usize) -> f32 {
        match self.kind {
            ListKind::List { item_height } => self.count as f32 * item_height,
            ListKind::Grid { cell, spacing } => {
                let rows = self.count.div_ceil(columns.max(1));
                let outer_h = cell.height + sizes::GRID_ITEM_MARGIN;
                (rows as f32 * (outer_h + spacing) - spacing).max(0.0)
            }
        }
    }

    fn content_length(&self) -> f32 {
        self.content_length_with(self.columns)
    }

    /// 单个项槽位的量测约束（壳自己扣 Padding / Margin）。
    fn item_size(&self) -> Size {
        match self.kind {
            ListKind::List { item_height } => Size::new(self.content_width(), item_height),
            ListKind::Grid { cell, spacing } => {
                let outer_w = self.item_outer_width(spacing);
                Size::new(outer_w, cell.height + sizes::GRID_ITEM_MARGIN)
            }
        }
    }

    /// 网格项外框宽（含 4 px 外边距）。固定格 = cell + 4；流体 = 可用宽均分。
    fn item_outer_width(&self, spacing: f32) -> f32 {
        let columns = self.columns.max(1);
        let base = match self.kind {
            ListKind::Grid { cell, .. } => cell.width + sizes::GRID_ITEM_MARGIN,
            ListKind::List { .. } => return self.content_width().max(0.0),
        };
        if !self.fluid {
            return base;
        }
        let gaps = spacing * (columns - 1) as f32;
        // 可用宽小于最小格宽时列数 = 1，外框就是可用宽（卡片缩进视口，不溢出）。
        ((self.content_width() - gaps) / columns as f32).max(0.0)
    }

    /// 模板看到的内容框尺寸（项壳扣掉 4 px 右下外边距后的宽）。
    fn item_cell(&self) -> Size {
        match self.kind {
            ListKind::List { item_height } => {
                Size::new(self.content_width(), item_height)
            }
            ListKind::Grid { cell, spacing } => Size::new(
                (self.item_outer_width(spacing) - sizes::GRID_ITEM_MARGIN).max(0.0),
                cell.height,
            ),
        }
    }

    /// 同步视口 / 列数 / 内容长 / 滚动夹紧。返回「列数、让位或流体项宽变了」——
    /// 调用方据此重新 realize（流体网格的卡片宽随视口变，模板必须重跑）。
    fn sync_geometry(&mut self, viewport: Size) -> bool {
        let spacing = match self.kind {
            ListKind::Grid { spacing, .. } => spacing,
            ListKind::List { .. } => 0.0,
        };
        let old_item_w = self.item_outer_width(spacing);
        self.viewport = viewport;
        let old_columns = self.columns;
        let old_gutter = self.gutter;
        // 先按整宽排一遍判断「是否可滚」，再决定让位。网格列数会随让位减少、行数增加，
        // 内容只会更长，不会出现「让位后又不可滚」的来回抖动（参 scroll_view.rs 同款理由）。
        let full_columns = self.columns_for(viewport.width);
        let full_content = self.content_length_with(full_columns);
        let scrollable = full_content > viewport.height.max(0.0);
        let visible = match self.scroll.scrollbar_visibility {
            crate::scroll_view::ScrollBarVisibility::Visible => true,
            crate::scroll_view::ScrollBarVisibility::Hidden => false,
            crate::scroll_view::ScrollBarVisibility::Auto => {
                scrollable && self.scroll.mode != crate::scroll_view::ScrollMode::Disabled
            }
        };
        self.gutter = if visible { SCROLLBAR_GUTTER } else { 0.0 };
        self.columns = self.columns_for(self.content_width());
        self.scroll.viewport_size = viewport;
        self.scroll.content_size = Size::new(viewport.width, self.content_length());
        let max = self.scroll.max_offset();
        if self.scroll.offset > max {
            self.scroll.offset = max;
        }
        self.columns != old_columns
            || self.gutter != old_gutter
            || (self.item_outer_width(spacing) - old_item_w).abs() > 0.01
    }

    /// 项 `index` 的槽位矩形（表面坐标；已扣滚动偏移）。
    fn item_rect(&self, index: usize, viewport: Rect) -> Rect {
        match self.kind {
            ListKind::List { item_height } => Rect::new(
                viewport.origin.x,
                viewport.origin.y + index as f32 * item_height - self.scroll.offset,
                self.content_width().max(sizes::LIST_ITEM_MIN_WIDTH),
                item_height,
            ),
            ListKind::Grid { cell, spacing } => {
                let columns = self.columns.max(1);
                let col = index % columns;
                let row = index / columns;
                let outer_w = self.item_outer_width(spacing);
                let outer_h = cell.height + sizes::GRID_ITEM_MARGIN;
                Rect::new(
                    viewport.origin.x + col as f32 * (outer_w + spacing),
                    viewport.origin.y + row as f32 * (outer_h + spacing) - self.scroll.offset,
                    outer_w,
                    outer_h,
                )
            }
        }
    }

    /// 需要实现（realize）的索引：可见范围 ± overscan 行。
    fn visible_indices(&self) -> Vec<usize> {
        if self.count == 0 || self.viewport.height <= 0.0 {
            return Vec::new();
        }
        match self.kind {
            ListKind::List { item_height } => {
                let repeater = MetroRepeater::stack_vertical(self.count, item_height);
                let Some((first, last)) = repeater.visible_range(
                    self.viewport.height,
                    self.scroll.offset.clamp(0.0, self.max_offset()),
                ) else {
                    return Vec::new();
                };
                let lo = first.saturating_sub(LIST_OVERSCAN_ROWS);
                let hi = (last + LIST_OVERSCAN_ROWS).min(self.count - 1);
                (lo..=hi).collect()
            }
            ListKind::Grid { cell, spacing } => {
                let stride = cell.height + sizes::GRID_ITEM_MARGIN + spacing;
                if stride <= 0.0 {
                    return Vec::new();
                }
                let offset = self.scroll.offset.clamp(0.0, self.max_offset());
                let first_row = (offset / stride).floor() as usize;
                let last_row =
                    (((offset + self.viewport.height) / stride).ceil() as usize).saturating_sub(1);
                let first_row = first_row.saturating_sub(LIST_OVERSCAN_ROWS);
                let last_row = last_row + LIST_OVERSCAN_ROWS;
                let columns = self.columns.max(1);
                let first = (first_row * columns).min(self.count - 1);
                let last = ((last_row + 1) * columns)
                    .saturating_sub(1)
                    .min(self.count - 1);
                (first..=last).collect()
            }
        }
    }

    /// 索引 → 当前项壳节点（测试 / 排障用）。
    #[cfg(test)]
    fn realized_node(&self, index: usize) -> Option<WidgetId> {
        self.realized.get(&index).copied()
    }

    fn shell_for(&self, index: usize) -> ListViewItem {
        let mut shell = match self.kind {
            ListKind::List { .. } => ListViewItem::list(index),
            ListKind::Grid { .. } => ListViewItem::grid(index),
        };
        shell.fill = self.item_fill;
        // 缺省：GridViewItem 用 Reveal（R0 §9.1），ListViewItem 不用（§9.2 只在可选样式里）。
        shell.reveal = self
            .reveal
            .unwrap_or(matches!(self.kind, ListKind::Grid { .. }));
        shell
    }

    fn content_host(&self) -> Stack {
        match self.kind {
            ListKind::List { .. } => Stack::row().with_spacing(sizes::LIST_ITEM_CONTENT_GAP),
            ListKind::Grid { .. } => Stack::column().with_spacing(sizes::GRID_ITEM_CONTENT_GAP),
        }
    }

    fn axis(&self) -> StackAxis {
        match self.kind {
            ListKind::List { .. } => StackAxis::Row,
            ListKind::Grid { .. } => StackAxis::Column,
        }
    }
}

impl ListView {
    /// 应用一次指针选择；返回选中集合是否变化（焦点变化不单独发事件）。
    fn apply_selection(&mut self, index: usize, _ctrl: bool, shift: bool) -> bool {
        if index >= self.count {
            return false;
        }
        let before = self.selection.items().to_vec();
        match self.selection_mode {
            SelectionMode::None => {}
            SelectionMode::Single => self.selection.select_only(index),
            SelectionMode::Multiple => {
                if shift {
                    let anchor = self.selection.anchor().unwrap_or(index);
                    self.selection.set_anchor_if_none(anchor);
                    self.selection.select_range(anchor, index);
                } else {
                    // Multiple：普通点击切换单项（WinUI Multiple 语义；Ctrl 不改行为）。
                    self.selection.click(index, true, false, self.count);
                }
            }
        }
        self.lead = Some(index);
        before != self.selection.items()
    }

    /// 移动键盘焦点，返回选中集合是否变化。
    fn move_lead(&mut self, index: usize, extend: bool) -> bool {
        if self.count == 0 {
            return false;
        }
        let index = index.min(self.count - 1);
        let before_items = self.selection.items().to_vec();
        let before_lead = self.lead;
        self.lead = Some(index);
        match self.selection_mode {
            SelectionMode::None => {}
            SelectionMode::Single => self.selection.select_only(index),
            SelectionMode::Multiple if extend => {
                let anchor = self
                    .selection
                    .anchor()
                    .or(before_lead)
                    .unwrap_or(index)
                    .min(self.count - 1);
                self.selection.set_anchor_if_none(anchor);
                self.selection.select_range(anchor, index);
            }
            SelectionMode::Multiple => {}
        }
        before_items != self.selection.items()
    }

    /// 把 `index` 滚进视口；返回偏移是否变化。
    fn ensure_visible(&mut self, index: usize) -> bool {
        if self.count == 0 || self.viewport.height <= 0.0 {
            return false;
        }
        let (top, bottom) = match self.kind {
            ListKind::List { item_height } => {
                let top = index as f32 * item_height;
                (top, top + item_height)
            }
            ListKind::Grid { cell, spacing } => {
                let stride = cell.height + sizes::GRID_ITEM_MARGIN + spacing;
                let top = (index / self.columns.max(1)) as f32 * stride;
                (top, top + cell.height + sizes::GRID_ITEM_MARGIN)
            }
        };
        let max = self.max_offset();
        let offset = self.scroll.offset;
        let target = if top < offset {
            top
        } else if bottom > offset + self.viewport.height {
            bottom - self.viewport.height
        } else {
            return false;
        };
        let target = target.clamp(0.0, max);
        if (target - offset).abs() < 0.01 {
            return false;
        }
        self.scroll.scroll_to(target, false);
        true
    }

    /// 指针位置 → 项索引（滚动条让位区 / 网格间隙不算项）。
    fn index_at(&self, pos: Point, rect: Rect) -> Option<usize> {
        if !rect.contains(pos) || self.count == 0 {
            return None;
        }
        let local_x = pos.x - rect.origin.x;
        let local_y = pos.y - rect.origin.y + self.scroll.offset;
        // 行壳的最小宽度可以超出窄视口，滚动条的让位区仍在行命中范围之外。
        if local_x < 0.0 || local_x >= self.content_width() {
            return None;
        }
        match self.kind {
            ListKind::List { item_height } => {
                if item_height <= 0.0 {
                    return None;
                }
                let index = (local_y / item_height).floor();
                (index >= 0.0)
                    .then_some(index as usize)
                    .filter(|i| *i < self.count)
            }
            ListKind::Grid { cell, spacing } => {
                let stride = cell.height + sizes::GRID_ITEM_MARGIN + spacing;
                let col_stride = cell.width + sizes::GRID_ITEM_MARGIN + spacing;
                if stride <= 0.0 || col_stride <= 0.0 {
                    return None;
                }
                let row = (local_y / stride).floor();
                let col = (local_x / col_stride).floor();
                if row < 0.0 || col < 0.0 {
                    return None;
                }
                // 落在行 / 列的 margin + spacing 里 → 不是项。
                if local_y - row * stride > cell.height + sizes::GRID_ITEM_MARGIN
                    || local_x - col * col_stride > cell.width + sizes::GRID_ITEM_MARGIN
                {
                    return None;
                }
                let col = col as usize;
                if col >= self.columns.max(1) {
                    return None;
                }
                let index = row as usize * self.columns.max(1) + col;
                (index < self.count).then_some(index)
            }
        }
    }

    /// 把选中态写进已实现的项壳（只失效绘制，不重量测）。
    fn refresh_item_states(&self, ctx: &mut EventCtx) {
        for (&index, &shell) in &self.realized {
            let selected = self.selection.contains(index);
            ctx.edit(shell, |item: &mut ListViewItem, edit| {
                if item.selected != selected {
                    item.selected = selected;
                    edit.invalidate_paint();
                }
            });
        }
    }

    /// 发选中事件（`list.rs` 的既有动作类型，载荷 = 焦点行）。
    fn announce(&self, ctx: &mut EventCtx, index: usize) {
        ctx.emit(ListSelectionChanged(index));
    }

    /// 选中变化后的统一收尾：刷新壳、保证可见、发出事件、失效三件套。
    fn after_selection_change(&mut self, ctx: &mut EventCtx, index: usize, changed: bool) {
        if changed {
            self.refresh_item_states(ctx);
            self.announce(ctx, index);
        }
        let scrolled = self.ensure_visible(index);
        if changed || scrolled {
            ctx.invalidate_realize();
            ctx.invalidate_arrange();
        }
        ctx.invalidate_paint();
    }
}

impl ListView {
    /// PageUp / PageDown 的项步长 = 视口可容行数 − 1（网格再乘列数）。
    fn page_items(&self) -> usize {
        match self.kind {
            ListKind::List { item_height } => {
                if item_height <= 0.0 {
                    1
                } else {
                    ((self.viewport.height / item_height).floor() as usize)
                        .saturating_sub(1)
                        .max(1)
                }
            }
            ListKind::Grid { cell, spacing } => {
                let stride = cell.height + sizes::GRID_ITEM_MARGIN + spacing;
                let rows = if stride <= 0.0 {
                    1
                } else {
                    ((self.viewport.height / stride).floor() as usize)
                        .saturating_sub(1)
                        .max(1)
                };
                rows * self.columns.max(1)
            }
        }
    }
}

impl Widget for ListView {
    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
        let width = if available.width.is_finite() {
            available.width.max(0.0)
        } else {
            self.viewport.width
        };
        let viewport_h = if available.height.is_finite() {
            available.height.max(0.0)
        } else {
            self.viewport.height
        };
        if self.sync_geometry(Size::new(width, viewport_h)) {
            // 列数 / 让位 / 流体项宽变了：下一帧按新几何重新实现（本帧已有项先按旧节点量测）。
            // 必须置 dirty：仅 `invalidate_realize` 会调度 realize，但 dirty=false 时
            // realize 不会重跑模板，卡片宽会停在旧视口（窄档实测 535 而非 555）。
            self.dirty = true;
            ctx.invalidate_realize();
        }
        let item = self.item_size();
        let shells: Vec<WidgetId> = self.realized.values().copied().collect();
        for shell in shells {
            ctx.measure_child(shell, item);
        }
        let content = self.content_length();
        let height = if available.height.is_finite() {
            content.min(available.height.max(0.0))
        } else {
            content
        };
        Size::new(width, height)
    }

    fn arrange(&mut self, ctx: &mut ArrangeCtx, rect: Rect) {
        let viewport_changed = rect.size != self.viewport;
        let geometry_changed = self.sync_geometry(rect.size);
        if geometry_changed {
            // 同 measure：列数 / 让位 / 流体项宽变了，已实现项必须重跑模板。
            self.dirty = true;
        }
        let shells: Vec<(usize, WidgetId)> = self
            .realized
            .iter()
            .map(|(index, shell)| (*index, *shell))
            .collect();
        for (index, shell) in shells {
            ctx.arrange_child(shell, self.item_rect(index, rect));
        }
        if viewport_changed || geometry_changed {
            // 视口变了 → 下一帧按新视口重新实现（首帧 realize 以表面尺寸兜底）。
            ctx.invalidate_realize();
        }
    }

    fn paint(&mut self, _ctx: &mut PaintCtx, _scene: &mut Scene) {}

    /// 滚动条与焦点框画在内容之上：拇指在让位后的轨道里，焦点框贴住 lead 行。
    fn paint_after(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        let rect = ctx.rect();
        let theme = ctx.theme();
        if self.scroll.scrollbar_visible() {
            let t = self.scroll.scrollbar_thumb_rect();
            let thumb = Rect::new(
                rect.origin.x + t.origin.x,
                rect.origin.y + t.origin.y,
                t.size.width,
                t.size.height,
            );
            scene.fill_rect(
                theme
                    .colors
                    .on_surface_variant
                    .with_alpha(theme.indication.base_medium_low),
                thumb,
            );
        }
        if ctx.state().keyboard_focused
            && let Some(index) = self.lead
            && index < self.count
        {
            let row = self.item_rect(index, rect);
            if row.bottom() > rect.origin.y && row.origin.y < rect.bottom() {
                scene.push_clip(rect);
                scene.stroke_rect(theme.indication.focus_stroke, row, 1.0);
                scene.pop_clip();
            }
        }
    }

    fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
        match event {
            Event::PointerDown { modifiers, .. } => {
                self.last_modifiers = *modifiers;
            }
            Event::Click => {
                if let Some(pos) = ctx.pointer()
                    && let Some(index) = self.index_at(pos, ctx.rect())
                {
                    let changed = self.apply_selection(
                        index,
                        self.last_modifiers.ctrl,
                        self.last_modifiers.shift,
                    );
                    self.after_selection_change(ctx, index, changed);
                    // 点击 = 激活：与 Enter 同一动作（新动作类型，载荷为数据索引）。
                    ctx.emit(ListItemInvoked(index));
                    ctx.set_handled();
                }
            }
            Event::KeyDown {
                key,
                modifiers,
                repeat,
            } => {
                let _ = repeat;
                if self.count == 0 {
                    return;
                }
                let last = self.count - 1;
                let (target, handled) = match key {
                    Key::Down => (Some(self.lead.map_or(0, |i| (i + 1).min(last))), true),
                    Key::Up => (Some(self.lead.map_or(last, |i| i.saturating_sub(1))), true),
                    Key::Home => (Some(0), true),
                    Key::End => (Some(last), true),
                    Key::PageDown => (
                        Some(self.lead.map_or(0, |i| (i + self.page_items()).min(last))),
                        true,
                    ),
                    Key::PageUp => (
                        Some(
                            self.lead
                                .map_or(last, |i| i.saturating_sub(self.page_items())),
                        ),
                        true,
                    ),
                    Key::Enter => (self.lead.or(Some(0)), true),
                    Key::Space | Key::Char(' ') => (self.lead.or(Some(0)), true),
                    _ => (None, false),
                };
                let Some(index) = target else {
                    return;
                };
                let index = index.min(last);
                if *key == Key::Enter {
                    let before = self.selection.items().to_vec();
                    self.lead = Some(index);
                    match self.selection_mode {
                        SelectionMode::None => {}
                        SelectionMode::Single => self.selection.select_only(index),
                        SelectionMode::Multiple => {
                            if !self.selection.contains(index) {
                                self.selection.click(index, true, false, self.count);
                            }
                        }
                    }
                    let changed = before != self.selection.items();
                    self.after_selection_change(ctx, index, changed);
                    ctx.emit(ListItemInvoked(index));
                } else if matches!(key, Key::Space | Key::Char(' ')) {
                    let changed = self.apply_selection(index, false, false);
                    self.after_selection_change(ctx, index, changed);
                } else if handled {
                    let changed = self.move_lead(index, modifiers.shift);
                    self.after_selection_change(ctx, index, changed);
                }
                if handled {
                    ctx.set_handled();
                }
            }
            Event::Scroll {
                dy, source, phase, ..
            } => {
                // 不可滚不截停：滚动链交给外层容器（XAML ScrollChaining）。
                if self.content_length() <= self.viewport.height {
                    return;
                }
                let before = self.scroll.offset;
                let mut needs_tick = false;
                match source {
                    ScrollSource::Wheel { .. } => {
                        if *phase == ScrollPhase::Update {
                            self.scroll.scroll_wheel(*dy);
                        }
                    }
                    ScrollSource::Finger | ScrollSource::Continuous => {
                        if *phase == ScrollPhase::End {
                            self.scroll.scroll_end();
                        } else {
                            self.scroll.scroll_finger(*dy);
                            needs_tick = true;
                        }
                    }
                    _ => {
                        if *phase == ScrollPhase::End {
                            self.scroll.scroll_end();
                        } else {
                            self.scroll.scroll_finger(*dy);
                            needs_tick = true;
                        }
                    }
                }
                if self.scroll.offset != before {
                    ctx.invalidate_realize();
                    ctx.invalidate_arrange();
                    ctx.invalidate_paint();
                    ctx.emit(ScrollOffsetChanged(self.scroll.offset));
                    ctx.set_handled();
                }
                if self.scroll.is_animating() || needs_tick {
                    ctx.request_anim_frame();
                }
            }
            // 键盘焦点进入列表：lead 落在首项（不自动选中；Down 才移动 / 选中）。
            Event::FocusIn { .. } if self.lead.is_none() && self.count > 0 => {
                self.lead = Some(0);
                ctx.invalidate_paint();
            }
            Event::FocusOut => {
                ctx.invalidate_paint();
            }
            _ => {}
        }
    }

    fn update(&mut self, ctx: &mut UpdateCtx, dt: f64) {
        let before = self.scroll.offset;
        self.scroll.update(dt);
        if self.scroll.offset != before {
            ctx.invalidate_realize();
            ctx.invalidate_arrange();
            ctx.invalidate_paint();
        }
        if self.scroll.is_animating() {
            ctx.request_anim_frame();
        }
    }

    fn wants_anim(&self) -> bool {
        self.scroll.is_animating()
    }

    fn wants_realize(&self) -> bool {
        true
    }

    fn realize(&mut self, ctx: &mut RealizeCtx) {
        let r = ctx.rect();
        let viewport = if r.size.width > 0.0 && r.size.height > 0.0 {
            r.size
        } else {
            ctx.surface().size
        };
        if viewport.width <= 0.0 || viewport.height <= 0.0 {
            return;
        }
        // 列数 / 让位 / 流体项宽变了：已实现项必须按新 cell 重跑模板，否则卡片宽停在
        // 旧视口（窄档 resize 实测 535 而非 555）。`invalidate_realize` 只调度 realize，
        // 不会替这里置 dirty。
        if self.sync_geometry(viewport) {
            self.dirty = true;
        }
        if self.dirty {
            let old: Vec<WidgetId> = self.realized.values().copied().collect();
            for shell in old {
                ctx.remove_child(shell);
            }
            self.realized.clear();
            self.dirty = false;
        }
        let needed = self.visible_indices();
        let remove: Vec<usize> = self
            .realized
            .keys()
            .filter(|index| !needed.contains(index))
            .copied()
            .collect();
        for index in remove {
            if let Some(shell) = self.realized.remove(&index) {
                ctx.remove_child(shell);
            }
        }
        let anim = self.entrance && self.entrance_pending && !kanesumi_anim::motion::reduced_motion();
        let mut new_ord = 0usize;
        for index in needed {
            if self.realized.contains_key(&index) {
                continue;
            }
            let shell = ctx.insert_child(self.shell_for(index));
            let host = ctx.insert_child_at(shell, self.content_host());
            let axis = self.axis();
            let cell = self.item_cell();
            {
                let mut builder = ItemBuilder { ctx, host, axis, cell };
                if let Some(template) = self.template.as_mut() {
                    template(&mut builder, index);
                }
            }
            self.template_calls += 1;
            self.realized.insert(index, shell);
            if anim {
                // 逐项错位 30 ms，上限第 10 项（WinUI `IsStaggeringEnabled` 缺省）。
                let p = kanesumi_element::TransitionParams::ENTRANCE
                    .with_delay(new_ord.min(9) as u32 * 30);
                ctx.play_transition(
                    shell,
                    kanesumi_element::Transition::Entrance { stagger: false },
                    p,
                );
                new_ord += 1;
            }
        }
        self.entrance_pending = false;
        // 选中集合可能在控件外部被改（`set_selection_mode` 的运行时收窄 / 清空）：
        // 项壳是子节点，不会自动重读父状态，realize 时统一对账一次，避免旧高亮留屏。
        // 只在状态确实不同的时候失效绘制 —— realize 也会因滚动触发，幂等很重要。
        let states: Vec<(WidgetId, bool)> = self
            .realized
            .iter()
            .map(|(index, shell)| (*shell, self.selection.contains(*index)))
            .collect();
        for (shell, selected) in states {
            ctx.edit(shell, |item: &mut ListViewItem, edit| {
                if item.selected != selected {
                    item.selected = selected;
                    edit.invalidate_paint();
                }
            });
        }
        // 新壳 / 新偏移 → 下一帧重排并绘制（框架会在 realize 后清除 needs_realize）。
        ctx.invalidate_measure();
    }

    fn focusable(&self) -> bool {
        true
    }

    fn has_visual_states(&self) -> bool {
        true
    }

    fn focus_visual(&self) -> bool {
        // 焦点框由自己画在 lead 行上（整表描边不是列表的焦点语义）。
        false
    }

    fn scrolls_children(&self) -> bool {
        true
    }

    fn bring_into_view(&mut self, ctx: &mut EventCtx, target: Rect) -> bool {
        let rect = ctx.rect();
        if rect.size.height <= 0.0 || self.count == 0 {
            return false;
        }
        let content_y = target.origin.y - rect.origin.y + self.scroll.offset;
        let index = match self.kind {
            ListKind::List { item_height } if item_height > 0.0 => {
                (content_y / item_height).floor().max(0.0) as usize
            }
            ListKind::Grid { cell, spacing } => {
                let stride = cell.height + sizes::GRID_ITEM_MARGIN + spacing;
                if stride <= 0.0 {
                    return false;
                }
                let row = (content_y / stride).floor().max(0.0) as usize;
                row * self.columns.max(1)
            }
            _ => return false,
        };
        let index = index.min(self.count - 1);
        self.lead = Some(index);
        if self.ensure_visible(index) {
            ctx.invalidate_realize();
            ctx.invalidate_arrange();
            ctx.invalidate_paint();
            true
        } else {
            false
        }
    }

    fn accessibility(&self) -> Option<AccessInfo> {
        Some(AccessInfo::new(
            AccessRole::List,
            match self.kind {
                ListKind::List { .. } => "列表",
                ListKind::Grid { .. } => "网格",
            }
            .to_string(),
            None,
            None,
        ))
    }
}

/// ListViewItem / GridViewItem 的项壳：Padding / 外边距、内容居中、悬停与选中底、选中条。
///
/// 壳由列表在 realize 时创建并持索引；模板子节点挂在它的内容容器（`Stack`）下。
/// 壳参与命中（整行 / 磁贴），但不是焦点节点 —— 焦点归列表，方向键由列表处理。
struct ListViewItem {
    index: usize,
    selected: bool,
    /// 左右内边距（List = 12,0,12,0；Grid = 0）。
    padding: Insets,
    min_height: f32,
    grid: bool,
    /// 内容容器上一帧量得的尺寸（壳据此竖向 / 横向居中）。
    content: Size,
    /// 壳底色（卡片类模板的实心底；见 `ListView::item_fill`）。
    fill: Option<Brush>,
    /// 本项是否画 Reveal（容器按 `ListView::reveal` / 网格缺省决定）。
    reveal: bool,
}

impl ListViewItem {
    fn list(index: usize) -> Self {
        Self {
            index,
            selected: false,
            padding: Insets::new(sizes::LIST_ITEM_PAD_X, 0.0, sizes::LIST_ITEM_PAD_X, 0.0),
            min_height: sizes::LIST_ROW_MIN_HEIGHT,
            grid: false,
            content: Size::ZERO,
            fill: None,
            reveal: false,
        }
    }

    fn grid(index: usize) -> Self {
        Self {
            index,
            selected: false,
            padding: Insets::ZERO,
            min_height: sizes::GRID_ITEM_MIN_HEIGHT,
            grid: true,
            content: Size::ZERO,
            fill: None,
            reveal: true,
        }
    }

    /// 选中 / 悬停底与选中条的绘制矩形（List = 整行；Grid = 去掉 4px 外边距的磁贴）。
    fn paint_box(&self, rect: Rect) -> Rect {
        if self.grid {
            Rect::new(
                rect.origin.x,
                rect.origin.y,
                (rect.size.width - sizes::GRID_ITEM_MARGIN).max(0.0),
                (rect.size.height - sizes::GRID_ITEM_MARGIN).max(0.0),
            )
        } else {
            rect
        }
    }

    /// 内容可用矩形：List 去掉左右 Padding；Grid 再去掉右 / 下 Margin。
    fn content_box(&self, rect: Rect) -> Rect {
        self.padding.deflate(self.paint_box(rect))
    }

    /// 画项壳的底（悬停 / 选中 / Reveal）。拆出来是为了让单测能只测状态 → 刷，
    /// 不搭整棵元素树（合成滚动器下项壳内容不进主 Scene）。
    fn paint_background(
        &self,
        theme: &MetroTheme,
        box_rect: Rect,
        state: kanesumi_element::ControlStates,
        scene: &mut Scene,
    ) {
        if self.reveal && !state.disabled && theme.high_contrast_palette().is_none() {
            // R0 §9.1 / §9.2：网格项与 `*ItemRevealStyle` 的六态刷。选中档网格用
            // Accent，列表行用 Accent3（两条可选样式的差别只在选中首档）。
            let brush = if self.selected {
                if state.pressed {
                    crate::reveal_style::RevealBrush::Accent3Accent2
                } else if state.hovered {
                    crate::reveal_style::RevealBrush::Accent2
                } else if self.grid {
                    crate::reveal_style::RevealBrush::Accent
                } else {
                    crate::reveal_style::RevealBrush::Accent3
                }
            } else if state.pressed {
                crate::reveal_style::RevealBrush::ListMediumListLow
            } else if state.hovered {
                crate::reveal_style::RevealBrush::ListLow
            } else {
                crate::reveal_style::RevealBrush::Transparent
            };
            crate::reveal_style::fill(
                scene,
                box_rect,
                kanesumi_core::CornerRadius::Square,
                theme,
                brush,
            );
            // GridViewItem 的边框各态都是 TransparentRevealBorder；列表行只在
            // Over / Pressed 挂边框（选中态透明）。
            if self.grid || state.hovered || state.pressed {
                crate::reveal_style::border(
                    scene,
                    box_rect,
                    kanesumi_core::CornerRadius::Square,
                    1.0,
                    theme,
                    crate::reveal_style::RevealBrush::Transparent,
                );
            }
        } else {
            // 选中 = 强调色低透明底（与 MetroList 同一取值）；悬停 = 中性 10%；两者可并存。
            if self.selected {
                scene.fill_rect(theme.colors.selection_tint, box_rect);
            }
            if !state.disabled {
                if state.hovered {
                    scene.fill_rect(theme.indication.hover_tint, box_rect);
                }
                if state.pressed {
                    scene.fill_rect(theme.indication.press_tint, box_rect);
                }
            }
        }
    }
}

impl Widget for ListViewItem {
    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
        // List 行最小宽 88（ListViewItem MinWidth）；窄视口里行不跟着缩，超出部分由列表裁剪。
        let layout_width = if self.grid {
            available.width
        } else {
            available.width.max(sizes::LIST_ITEM_MIN_WIDTH)
        };
        let box_rect = Rect::new(0.0, 0.0, layout_width, available.height);
        let content_box = self.content_box(box_rect);
        let mut desired = Size::ZERO;
        for child in ctx.children() {
            let d = ctx.measure_child(child, content_box.size);
            desired.width = desired.width.max(d.width);
            desired.height = desired.height.max(d.height);
        }
        let max_h = if available.height.is_finite() {
            available.height
        } else {
            desired.height
        };
        self.content = Size::new(
            desired.width.min(content_box.size.width),
            desired.height.min(max_h.max(0.0)),
        );
        let height = max_h.max(self.min_height);
        let width = if available.width.is_finite() {
            layout_width
        } else {
            self.padding
                .grow(self.content)
                .width
                .max(sizes::LIST_ITEM_MIN_WIDTH)
        };
        Size::new(width, height)
    }

    fn arrange(&mut self, ctx: &mut ArrangeCtx, rect: Rect) {
        let box_rect = self.content_box(rect);
        // List 的行内容容器铺满内容宽（文字列 / 时长靠 grow 分配）；Grid 的列容器按内容宽居中。
        let w = if self.grid {
            self.content.width.min(box_rect.size.width)
        } else {
            box_rect.size.width
        }
        .max(0.0);
        let h = self.content.height.min(box_rect.size.height).max(0.0);
        let x = if self.grid {
            box_rect.origin.x + (box_rect.size.width - w) / 2.0
        } else {
            box_rect.origin.x
        };
        let y = box_rect.origin.y + (box_rect.size.height - h) / 2.0;
        for child in ctx.children() {
            ctx.arrange_child(child, Rect::new(x, y, w, h));
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        let rect = ctx.rect();
        let box_rect = self.paint_box(rect);
        let theme = ctx.theme();
        // 卡底先画，悬停 / 选中底叠在它上面（模板子树是透明的，不会盖住反馈）。
        // 底色是 Brush、绘制时解析：主题切换后卡底跟着变，不留建页时的旧色。
        if let Some(fill) = self.fill {
            scene.fill_rect(fill.resolve(theme), box_rect);
        }
        let state = ctx.state();
        self.paint_background(theme, box_rect, state, scene);
        if self.selected {
            // 选中边框厚 4 的 Kanesumi 表达 = 左侧强调条（值取 LIST_ITEM_SELECTED_BAR）。
            scene.fill_rect(
                theme.colors.primary,
                Rect::new(
                    box_rect.origin.x,
                    box_rect.origin.y,
                    sizes::LIST_ITEM_SELECTED_BAR,
                    box_rect.size.height,
                ),
            );
        }
    }

    fn hit_test(&self, rect: Rect, pos: Point) -> bool {
        if self.grid {
            self.paint_box(rect).contains(pos)
        } else {
            // 命中整行（含左右 Padding）——点内边距也选中这一项。
            rect.contains(pos)
        }
    }

    fn has_visual_states(&self) -> bool {
        true
    }

    fn accessibility(&self) -> Option<AccessInfo> {
        Some(AccessInfo::new(
            AccessRole::ListItem,
            format!("第 {} 项", self.index + 1),
            None,
            None,
        ))
    }
}

/// GridView —— 等格网格版 ListView（ItemLayout::UniformGrid 语义）。
///
/// `cell` 是**磁贴内容**尺寸（不含 GridViewItem 的 0,0,4,4 外边距）；列数按视口宽与
/// `spacing` 自适应。其余行为（选择 / 键盘 / 虚拟化 / 滚动条让位）与 [`ListView`] 相同。
pub struct GridView {
    inner: ListView,
}

impl GridView {
    pub fn new(
        count: usize,
        cell: Size,
        template: impl FnMut(&mut ItemBuilder<'_, '_>, usize) + 'static,
    ) -> Self {
        let cell = Size::new(
            cell.width.max(1.0),
            cell.height.max(sizes::GRID_ITEM_MIN_HEIGHT),
        );
        Self {
            inner: ListView::with_kind(
                count,
                ListKind::Grid { cell, spacing: 0.0 },
                Box::new(template),
            ),
        }
    }

    /// 磁贴间距（默认 0）。
    pub fn with_spacing(mut self, spacing: f32) -> Self {
        if let ListKind::Grid { spacing: s, .. } = &mut self.inner.kind {
            *s = spacing.max(0.0);
            self.inner.dirty = true;
        }
        self
    }

    /// 流体项宽（默认关）：列数仍按 `cell` 宽当最小宽算，每列外框改成可用宽均分，
    /// 模板用 [`ItemBuilder::cell`] 取实际内容宽。窄档「一张卡拉满」用它。
    pub fn with_fluid(mut self, on: bool) -> Self {
        self.inner.fluid = on;
        self.inner.dirty = true;
        self
    }

    /// 可选 Reveal 样式（R0 §9.2 `GridViewItemRevealStyle`）。
    ///
    /// 缺省已开（R0 §9.1 的 WinUI 2.x 默认样式）；传 `false` 可回到纯色悬停底。
    pub fn with_reveal(mut self, on: bool) -> Self {
        self.inner.reveal = Some(on);
        self
    }

    /// 运行时切流体项宽（尺寸档变化时由宿主调；下一帧重新 realize）。
    pub fn set_fluid(&mut self, on: bool) {
        if self.inner.fluid != on {
            self.inner.fluid = on;
            self.inner.dirty = true;
        }
    }

    /// 运行时改格尺寸（`cell` 是内容尺寸，外边距 4 由项壳加）。宽当最小列宽用。
    pub fn set_cell_size(&mut self, cell: Size) {
        if let ListKind::Grid { cell: c, .. } = &mut self.inner.kind {
            let next = Size::new(
                cell.width.max(1.0),
                cell.height.max(sizes::GRID_ITEM_MIN_HEIGHT),
            );
            if *c != next {
                *c = next;
                self.inner.dirty = true;
            }
        }
    }

    pub fn with_selection_mode(mut self, mode: SelectionMode) -> Self {
        self.inner = self.inner.with_selection_mode(mode);
        self
    }

    /// 磁贴底色（`None` = 透明）。卡片类模板用它画实心卡底，悬停 / 按下反馈仍由项壳叠加。
    pub fn with_item_fill(mut self, fill: Option<impl Into<Brush>>) -> Self {
        self.inner = self.inner.with_item_fill(fill);
        self
    }

    /// 运行时切换选择模式（转发给内部 `ListView`，语义见其文档）。
    pub fn set_selection_mode(&mut self, mode: SelectionMode) {
        self.inner.set_selection_mode(mode);
    }

    /// 首次入场动画开关（默认开，转发给内部 `ListView`）。
    pub fn with_entrance(mut self, on: bool) -> Self {
        self.inner = self.inner.with_entrance(on);
        self
    }

    pub fn with_initial_scroll(mut self, offset: f32) -> Self {
        self.inner = self.inner.with_initial_scroll(offset);
        self
    }

    pub fn set_count(&mut self, count: usize) {
        self.inner.set_count(count);
    }

    pub fn items_changed(&mut self) {
        self.inner.items_changed();
    }

    pub fn item_count(&self) -> usize {
        self.inner.item_count()
    }

    pub fn selected_indices(&self) -> &[usize] {
        self.inner.selected_indices()
    }

    pub fn is_selected(&self, index: usize) -> bool {
        self.inner.is_selected(index)
    }

    pub fn focus_index(&self) -> Option<usize> {
        self.inner.focus_index()
    }

    pub fn selection_mode(&self) -> SelectionMode {
        self.inner.selection_mode()
    }

    pub fn realized_count(&self) -> usize {
        self.inner.realized_count()
    }

    pub fn realized_indices(&self) -> Vec<usize> {
        self.inner.realized_indices()
    }

    pub fn template_calls(&self) -> usize {
        self.inner.template_calls()
    }

    pub fn offset(&self) -> f32 {
        self.inner.offset()
    }

    pub fn max_offset(&self) -> f32 {
        self.inner.max_offset()
    }

    pub fn scroll_to(&mut self, offset: f32) {
        self.inner.scroll_to(offset);
    }

    pub fn scroll_by(&mut self, dy: f32) {
        self.inner.scroll_by(dy);
    }
}

impl Widget for GridView {
    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
        self.inner.measure(ctx, available)
    }

    fn arrange(&mut self, ctx: &mut ArrangeCtx, rect: Rect) {
        self.inner.arrange(ctx, rect);
    }

    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        self.inner.paint(ctx, scene);
    }

    fn paint_after(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        self.inner.paint_after(ctx, scene);
    }

    fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
        self.inner.event(ctx, event);
    }

    fn update(&mut self, ctx: &mut UpdateCtx, dt: f64) {
        self.inner.update(ctx, dt);
    }

    fn wants_anim(&self) -> bool {
        self.inner.wants_anim()
    }

    fn wants_realize(&self) -> bool {
        true
    }

    fn realize(&mut self, ctx: &mut RealizeCtx) {
        self.inner.realize(ctx);
    }

    fn focusable(&self) -> bool {
        true
    }

    fn has_visual_states(&self) -> bool {
        true
    }

    fn focus_visual(&self) -> bool {
        false
    }

    fn scrolls_children(&self) -> bool {
        true
    }

    fn bring_into_view(&mut self, ctx: &mut EventCtx, target: Rect) -> bool {
        self.inner.bring_into_view(ctx, target)
    }

    fn accessibility(&self) -> Option<AccessInfo> {
        Some(AccessInfo::new(
            AccessRole::List,
            "网格".to_string(),
            None,
            None,
        ))
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::widgets::{Border, Label};
    use kanesumi_element::{Key, LayoutProps};

    const VIEWPORT_H: f32 = 400.0;
    const ROW_H: f32 = 40.0;

    fn harness(count: usize) -> (TestHarness, WidgetId, Rc<Cell<usize>>) {
        let mut h = TestHarness::new(400.0, VIEWPORT_H);
        let calls = Rc::new(Cell::new(0));
        let c = Rc::clone(&calls);
        let list = ListView::new(count, move |b, i| {
            c.set(c.get() + 1);
            b.push(Label::new(format!("行 {i}")));
        });
        let id = h.tree.insert_with(
            h.root(),
            list,
            LayoutProps::default()
                .with_width(Some(400.0))
                .with_height(Some(VIEWPORT_H)),
        );
        h.frame();
        (h, id, calls)
    }

    #[test]
    fn virtualizes_thousand_rows() {
        let (h, id, calls) = harness(1000);
        let list = h.tree.get::<ListView>(id).unwrap();
        let capacity = (VIEWPORT_H / ROW_H).ceil() as usize;
        assert!(
            list.realized_count() <= capacity + 2 * LIST_OVERSCAN_ROWS,
            "只实现视口 + overscan：realized={} capacity={capacity}",
            list.realized_count()
        );
        assert_eq!(
            list.realized_count(),
            12,
            "400 / 40 = 10 行 + 下方 2 行 overscan"
        );
        assert_eq!(calls.get(), 12, "模板只对 12 个实现项调用");
        assert_eq!(list.template_calls(), 12);
    }

    #[test]
    fn template_runs_only_for_newly_entering_items() {
        let (mut h, id, calls) = harness(1000);
        let before = calls.get();
        let before_set: Vec<usize> = h.tree.get::<ListView>(id).unwrap().realized_indices();
        h.tree
            .scroll(Point::new(100.0, 200.0), 0.0, 200.0, Modifiers::NONE);
        h.frame();
        let list = h.tree.get::<ListView>(id).unwrap();
        let after_set = list.realized_indices();
        let entering = after_set.iter().filter(|i| !before_set.contains(i)).count();
        assert_eq!(
            calls.get() - before,
            entering,
            "滚动后只为新进入实现区的项调用模板（新进入 {entering}）"
        );
        assert!(entering > 0);
        assert_eq!(list.offset(), 200.0);
    }

    #[test]
    fn keyboard_moves_focus_and_enter_invokes() {
        let (mut h, id, _) = harness(100);
        h.tab();
        assert_eq!(h.tree.focused(), Some(id));
        for _ in 0..3 {
            assert!(h.key(Key::Down), "方向键应被列表消费");
        }
        let list = h.tree.get::<ListView>(id).unwrap();
        assert_eq!(list.focus_index(), Some(3), "Down 三次（首项 0）到第 3 项");
        assert_eq!(list.selected_indices(), &[3], "Single 只保留唯一选中");
        assert_eq!(h.take::<ListSelectionChanged>().len(), 3);
        assert!(h.key(Key::Enter));
        assert_eq!(h.take::<ListItemInvoked>(), vec![(id, ListItemInvoked(3))]);
        let list = h.tree.get::<ListView>(id).unwrap();
        assert_eq!(list.selected_indices(), &[3], "Enter 后仍唯一选中");
    }

    #[test]
    fn moving_focus_without_selection_does_not_emit_selection_change() {
        for mode in [SelectionMode::None, SelectionMode::Multiple] {
            let (mut h, id, _) = harness(100);
            h.tree.edit(id, |list: &mut ListView, _| list.selection_mode = mode);
            h.tab();
            assert!(h.key(Key::Down));
            let list = h.tree.get::<ListView>(id).unwrap();
            assert_eq!(list.focus_index(), Some(1));
            assert!(list.selected_indices().is_empty());
            assert!(h.take::<ListSelectionChanged>().is_empty());
        }
    }

    #[test]
    fn row_content_is_inset_and_vertically_centered() {
        let (h, id, _) = harness(100);
        let list = h.tree.get::<ListView>(id).unwrap();
        let shell = list.realized_node(3).expect("第 3 项已实现");
        let row = h.rect(shell);
        let host = h.tree.children(shell)[0];
        let content = h.rect(host);
        assert!(
            (content.origin.x - (row.origin.x + 12.0)).abs() <= 0.5,
            "内容左缘 = 行左缘 + 12：row={row:?} content={content:?}"
        );
        assert!(
            (row.right() - content.right() - 12.0).abs() <= 0.5,
            "内容右缘 = 行右缘 − 12：row={row:?} content={content:?}"
        );
        assert!(
            (content.center().y - row.center().y).abs() <= 0.5,
            "内容竖向居中：row={row:?} content={content:?}"
        );
    }

    #[test]
    fn content_stays_left_of_the_scrollbar() {
        let (h, id, _) = harness(1000);
        let list = h.tree.get::<ListView>(id).unwrap();
        let viewport = h.rect(id);
        let scrollbar_left = viewport.right() - SCROLLBAR_THICKNESS;
        assert!(
            list.content_length() > viewport.size.height,
            "可滚才有滚动条"
        );
        for index in list.realized_indices() {
            let shell = list.realized_node(index).unwrap();
            let host = h.tree.children(shell)[0];
            assert!(
                h.rect(host).right() <= scrollbar_left + 0.01,
                "项内容右缘 {} 不得超过滚动条左缘 {scrollbar_left}（index {index}）",
                h.rect(host).right()
            );
        }
    }

    #[test]
    fn grid_uses_uniform_cells_and_virtualizes() {
        let mut h = TestHarness::new(400.0, VIEWPORT_H);
        let grid = GridView::new(24, Size::new(176.0, 232.0), |b, i| {
            b.push(Label::new(format!("磁贴 {i}")));
        });
        let id = h.tree.insert_with(
            h.root(),
            grid,
            LayoutProps::default()
                .with_width(Some(400.0))
                .with_height(Some(VIEWPORT_H)),
        );
        h.frame();
        let gv = h.tree.get::<GridView>(id).unwrap();
        // 内容宽 400 − 12 = 388 → 2 列（每格 180）；视口 400 / 236 → 2 行可见 + 2 行 overscan。
        assert_eq!(gv.inner.columns, 2, "400 宽只放得下 2 个 176+4 磁贴");
        assert!(gv.realized_count() <= 2 * (2 + 2 * LIST_OVERSCAN_ROWS));
        assert_eq!(gv.realized_count(), 8);
        let shell = gv.inner.realized_node(0).unwrap();
        assert_eq!(h.rect(shell).size, Size::new(180.0, 236.0));
    }

    /// 流体网格：列数仍按 cell 宽当最小宽，外框按可用宽均分；模板经
    /// `ItemBuilder::cell()` 拿到实际内容宽（Gallery 窄档 558 卡走这条路径）。
    /// `set_fluid` / `set_cell_size` 是宽度档变化时的运行时入口。
    #[test]
    fn fluid_grid_fills_width_and_cell_tracks_it() {
        let mut h = TestHarness::new(400.0, VIEWPORT_H);
        let grid = GridView::new(24, Size::new(176.0, 100.0), |b, _| {
            let cell = b.cell();
            b.push_with(
                Border::new(),
                LayoutProps::default()
                    .with_width(Some(cell.width))
                    .with_height(Some(cell.height)),
            );
        })
        .with_spacing(16.0)
        .with_fluid(true);
        let id = h.tree.insert_with(
            h.root(),
            grid,
            LayoutProps::default()
                .with_width(Some(400.0))
                .with_height(Some(VIEWPORT_H)),
        );
        h.frame();
        // 内容 400 − 12 滚动条 = 388；2 列，列间距 16 → 外框 (388−16)/2 = 186，
        // 模板内容 = 186 − 4 项壳外边距 = 182。
        let gv = h.tree.get::<GridView>(id).unwrap();
        assert_eq!(gv.inner.columns, 2, "列数仍按 176 + 4 + 16 的最小宽算");
        let shell = gv.inner.realized_node(0).unwrap();
        assert_eq!(h.rect(shell).size, Size::new(186.0, 104.0), "流体外框");
        let host = h.tree.children(shell)[0];
        let first = h.tree.children(host)[0];
        assert_eq!(h.rect(first).size, Size::new(182.0, 100.0), "模板拿到的内容宽");

        // 关流体：回到固定 180 外框。
        h.tree.edit::<GridView, _>(id, |v, ctx| {
            v.set_fluid(false);
            ctx.invalidate_measure();
        });
        h.frame();
        let gv = h.tree.get::<GridView>(id).unwrap();
        let shell = gv.inner.realized_node(0).unwrap();
        assert_eq!(h.rect(shell).size, Size::new(180.0, 104.0), "固定格 176+4");

        // 改最小格宽：200 + 4 + 16 → 1 列；流体外框吃满 388，内容 384。
        h.tree.edit::<GridView, _>(id, |v, ctx| {
            v.set_cell_size(Size::new(200.0, 100.0));
            v.set_fluid(true);
            ctx.invalidate_measure();
        });
        h.frame();
        let gv = h.tree.get::<GridView>(id).unwrap();
        assert_eq!(gv.inner.columns, 1, "200 最小宽只放得下 1 列");
        let shell = gv.inner.realized_node(0).unwrap();
        assert_eq!(h.rect(shell).size, Size::new(388.0, 104.0), "1 列吃满可用宽");
        let host = h.tree.children(shell)[0];
        let first = h.tree.children(host)[0];
        assert_eq!(h.rect(first).size, Size::new(384.0, 100.0));
    }

    #[test]
    fn narrow_viewport_keeps_list_item_min_width() {
        let mut h = TestHarness::new(80.0, 200.0);
        let list = ListView::new(100, |b, i| {
            b.push(Label::new(format!("行 {i}")));
        });
        let id = h.tree.insert_with(
            h.root(),
            list,
            LayoutProps::default()
                .with_width(Some(80.0))
                .with_height(Some(200.0)),
        );
        h.frame();
        let list = h.tree.get::<ListView>(id).unwrap();
        let shell = list.realized_node(0).unwrap();
        assert_eq!(h.rect(shell).size.width, 88.0, "ListViewItem MinWidth 88");
        let host = h.tree.children(shell)[0];
        assert_eq!(h.rect(host).size.width, 64.0, "内容 = 88 − 左右各 12");
        let viewport = h.rect(id);
        let thumb = Point::new(viewport.right() - 4.0, viewport.origin.y + 10.0);
        h.click_at(thumb);
        assert!(h.take::<ListItemInvoked>().is_empty());
        h.click_at(Point::new(viewport.origin.x + 24.0, thumb.y));
        assert_eq!(h.take::<ListItemInvoked>(), vec![(id, ListItemInvoked(0))]);
    }

    /// V35：运行时切选择模式 —— `None` 清空、`Single` 收窄到焦点项、`Multiple` 保留；
    /// 已实现项壳的高亮必须跟着对账（壳是子节点，不会自动重读控件状态）。
    #[test]
    fn runtime_selection_mode_clears_narrows_and_preserves() {
        let mut h = TestHarness::new(400.0, VIEWPORT_H);
        let list = ListView::new(100, |b, i| {
            b.push(Label::new(format!("行 {i}")));
        })
        .with_selection_mode(SelectionMode::Multiple)
        .with_entrance(false);
        let id = h.tree.insert_with(
            h.root(),
            list,
            LayoutProps::default()
                .with_width(Some(400.0))
                .with_height(Some(VIEWPORT_H)),
        );
        h.frame();

        let row_center = |h: &TestHarness, index: usize| {
            let list = h.tree.get::<ListView>(id).unwrap();
            h.rect(list.realized_node(index).unwrap()).center()
        };
        h.click_at(row_center(&h, 0));
        h.frame();
        h.click_at(row_center(&h, 2));
        h.frame();
        assert_eq!(
            h.tree.get::<ListView>(id).unwrap().selected_indices(),
            &[0, 2],
            "多选下点两行应同时选中"
        );

        // Multiple → Multiple：选中集合原样保留。
        h.tree
            .edit::<ListView, _>(id, |l, _| l.set_selection_mode(SelectionMode::Multiple));
        h.frame();
        assert_eq!(
            h.tree.get::<ListView>(id).unwrap().selected_indices(),
            &[0, 2]
        );

        // → Single：收窄到焦点行（lead = 2）。
        h.tree
            .edit::<ListView, _>(id, |l, _| l.set_selection_mode(SelectionMode::Single));
        h.frame();
        let list = h.tree.get::<ListView>(id).unwrap();
        assert_eq!(list.selection_mode(), SelectionMode::Single);
        assert_eq!(list.selected_indices(), &[2], "收窄优先保留焦点行");
        let shell0 = list.realized_node(0).unwrap();
        let shell2 = list.realized_node(2).unwrap();
        assert!(
            !h.tree.get::<ListViewItem>(shell0).unwrap().selected,
            "第 0 行应灭高亮"
        );
        assert!(
            h.tree.get::<ListViewItem>(shell2).unwrap().selected,
            "第 2 行应亮高亮"
        );

        // → None：清空选中（焦点保留）。
        h.tree
            .edit::<ListView, _>(id, |l, _| l.set_selection_mode(SelectionMode::None));
        h.frame();
        let list = h.tree.get::<ListView>(id).unwrap();
        assert_eq!(list.selection_mode(), SelectionMode::None);
        assert!(list.selected_indices().is_empty(), "None 清空选中");
        assert_eq!(list.focus_index(), Some(2), "焦点行不属于选中，保留");
        let shell2 = list.realized_node(2).unwrap();
        assert!(
            !h.tree.get::<ListViewItem>(shell2).unwrap().selected,
            "清空后壳不再高亮"
        );

        // None → Multiple：保留（此时为空集合，不得凭空造选中项）。
        h.tree
            .edit::<ListView, _>(id, |l, _| l.set_selection_mode(SelectionMode::Multiple));
        h.frame();
        assert!(
            h.tree
                .get::<ListView>(id)
                .unwrap()
                .selected_indices()
                .is_empty()
        );
    }

    /// V35：GridView 转发运行时模式 setter。
    #[test]
    fn grid_view_forwards_runtime_selection_mode() {
        let mut grid = GridView::new(4, Size::new(120.0, 88.0), |b, i| {
            b.push(Label::new(format!("磁贴 {i}")));
        });
        assert_eq!(grid.selection_mode(), SelectionMode::Single);
        grid.set_selection_mode(SelectionMode::Multiple);
        assert_eq!(grid.selection_mode(), SelectionMode::Multiple);
        grid.set_selection_mode(SelectionMode::None);
        assert_eq!(grid.selection_mode(), SelectionMode::None);
    }
}

#[cfg(test)]
mod paint_tests {
    use super::*;
    use kanesumi_canvas::SceneCommand;
    use kanesumi_core::Color;
    use kanesumi_element::LayoutProps;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::widgets::Label;

    /// 静态绘制夹具：关掉入场动画，断言主场景里的行底色 / 焦点框。
    /// 入场动画会把项壳移到独立图层表面，由 `entrance_*` 三条测试单独覆盖。
    fn harness() -> (TestHarness, WidgetId) {
        harness_with_entrance(false)
    }

    fn harness_with_entrance(on: bool) -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(400.0, 400.0);
        let list = ListView::new(20, |b, i| {
            b.push(Label::new(format!("行 {i}")));
        })
        .with_entrance(on);
        let id = h.tree.insert_with(
            h.root(),
            list,
            LayoutProps::default()
                .with_width(Some(400.0))
                .with_height(Some(400.0)),
        );
        h.frame();
        (h, id)
    }

    fn row_rect(h: &TestHarness, id: WidgetId, index: usize) -> Rect {
        let list = h.tree.get::<ListView>(id).unwrap();
        let shell = list.realized_node(index).unwrap();
        h.rect(shell)
    }

    #[test]
    fn selected_row_paints_tint_and_four_px_bar() {
        let (mut h, id) = harness();
        let row = row_rect(&h, id, 3);
        h.click_at(row.center());
        let theme = *h.tree.theme();
        let cmds = &h.last.scene.commands;
        assert!(
            cmds.iter().any(|c| matches!(
                c,
                SceneCommand::FillRect { rect, color, .. }
                    if *color == theme.colors.selection_tint && rect.contains(row.center())
            )),
            "选中行应画 selection_tint 底"
        );
        assert!(
            cmds.iter().any(|c| matches!(
                c,
                SceneCommand::FillRect { rect, color, .. }
                    if *color == theme.colors.primary
                        && (rect.size.width - sizes::LIST_ITEM_SELECTED_BAR).abs() < 0.01
                        && (rect.size.height - row.size.height).abs() < 0.01
            )),
            "选中行应画 4px 左侧强调条"
        );
        assert_eq!(h.tree.get::<ListView>(id).unwrap().selected_indices(), &[3]);
    }

    /// dm-2：首次有项时给可见项播 Entrance，逐项错位 30 ms、上限第 10 项。
    #[test]
    fn first_appearance_plays_staggered_entrance() {
        let (mut h, id) = harness_with_entrance(true);
        let realized = h.tree.get::<ListView>(id).unwrap().realized_count();
        let mut delays: Vec<u32> = h
            .tree
            .take_layer_ops()
            .iter()
            .filter_map(|op| match op {
                kanesumi_element::LayerOp::Animate { spec, .. } => Some(spec.delay_ms),
                _ => None,
            })
            .collect();
        delays.sort_unstable();
        assert_eq!(delays.len(), realized, "每个可见项各一条入场");
        let expect: Vec<u32> = (0..realized.min(10) as u32).map(|i| i * 30).collect();
        assert_eq!(&delays[..expect.len()], expect.as_slice(), "前 10 项依次错位");
        assert!(
            delays[expect.len()..].iter().all(|&d| d == 270),
            "第 10 项之后同拍，实际 {:?}",
            &delays[expect.len()..]
        );
    }

    /// dm-2：滚动带出的新项不重播入场。
    #[test]
    fn scrolling_does_not_replay_entrance() {
        let (mut h, id) = harness_with_entrance(true);
        let _ = h.tree.take_layer_ops();
        h.tree.edit::<ListView, _>(id, |l, _| l.scroll_to(400.0));
        h.frame();
        assert!(
            !h.tree
                .take_layer_ops()
                .iter()
                .any(|op| matches!(op, kanesumi_element::LayerOp::Animate { .. })),
            "滚动新增项不得播入场"
        );
    }

    /// dm-2：整体替换数据源后再播一次入场。
    #[test]
    fn items_changed_replays_entrance() {
        let (mut h, id) = harness_with_entrance(true);
        let _ = h.tree.take_layer_ops();
        h.tree.edit::<ListView, _>(id, |l, _| l.items_changed());
        h.frame();
        assert!(
            h.tree
                .take_layer_ops()
                .iter()
                .any(|op| matches!(op, kanesumi_element::LayerOp::Animate { .. })),
            "替换数据源后应重新入场"
        );
    }

    #[test]
    fn hover_row_paints_neutral_tint() {
        let (mut h, id) = harness();
        let row = row_rect(&h, id, 2);
        h.move_to(row.center());
        h.frame();
        let theme = *h.tree.theme();
        assert!(
            h.last.scene.commands.iter().any(|c| matches!(
                c,
                SceneCommand::FillRect { rect, color, .. }
                    if *color == theme.indication.hover_tint && rect.contains(row.center())
            )),
            "悬停行应画 hover_tint 中性底"
        );
        // 指针移出后悬停底消失；只验状态，不依赖重绘队列。
        h.move_to(Point::new(399.0, 399.0));
        h.frame();
        assert!(
            !h.last.scene.commands.iter().any(|c| matches!(
                c,
                SceneCommand::FillRect { rect, color, .. }
                    if *color == theme.indication.hover_tint && rect.contains(row.center())
            )),
            "移出后不再画该行悬停底"
        );
    }

    /// dg-9：项壳实心底画在模板之上、悬停 tint 之下 —— 卡片有了实心底也还能看见悬停。
    #[test]
    fn item_fill_sits_under_hover_tint() {
        let mut h = TestHarness::new(400.0, 400.0);
        let fill = Color::from_hex(0xF4_F4_F4);
        let list = ListView::new(3, |b, i| {
            b.push(Label::new(format!("行 {i}")));
        })
        .with_entrance(false)
        .with_item_fill(Some(fill));
        let id = h.tree.insert_with(
            h.root(),
            list,
            LayoutProps::default()
                .with_width(Some(400.0))
                .with_height(Some(400.0)),
        );
        h.frame();
        let row = row_rect(&h, id, 1);
        h.move_to(row.center());
        h.frame();
        let theme = *h.tree.theme();
        let pos = |color: Color| {
            h.last.scene.commands.iter().position(|c| {
                matches!(
                    c,
                    SceneCommand::FillRect { rect, color: c, .. }
                        if *c == color && rect.contains(row.center())
                )
            })
        };
        let fill_at = pos(fill).expect("应画项壳底色");
        let hover_at = pos(theme.indication.hover_tint).expect("应画悬停底");
        assert!(
            fill_at < hover_at,
            "项壳底色应先于悬停 tint 画（否则悬停被遮）：fill={fill_at} hover={hover_at}"
        );
    }
}
