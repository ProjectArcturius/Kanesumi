// props.rs —— 框架级布局属性。参 ELEMENT_TREE §Ⅳ.2（对应 XAML FrameworkElement）。
//
// 这些属性由框架解释，控件不必（也不应）自己处理 Margin / 对齐 / 夹紧 ——
// 否则就回到了「每个控件各算一套几何」的老路。

use kanesumi_core::{Rect, Size};
use crate::layout::GridChild;

/// 四边距（外边距 / 内边距）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Insets {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Insets {
    pub const ZERO: Insets = Insets::all(0.0);

    pub const fn all(v: f32) -> Self {
        Self {
            left: v,
            top: v,
            right: v,
            bottom: v,
        }
    }

    /// 水平 / 垂直对称（XAML `Thickness(h, v)`）。
    pub const fn symmetric(h: f32, v: f32) -> Self {
        Self {
            left: h,
            top: v,
            right: h,
            bottom: v,
        }
    }

    pub const fn new(left: f32, top: f32, right: f32, bottom: f32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn horizontal(self) -> f32 {
        self.left + self.right
    }

    pub fn vertical(self) -> f32 {
        self.top + self.bottom
    }

    /// 从尺寸扣除（下限 0；无穷保持无穷）。
    pub fn shrink(self, size: Size) -> Size {
        Size::new(
            (size.width - self.horizontal()).max(0.0),
            (size.height - self.vertical()).max(0.0),
        )
    }

    pub fn grow(self, size: Size) -> Size {
        Size::new(size.width + self.horizontal(), size.height + self.vertical())
    }

    /// 矩形内缩（宽高下限 0，不翻转）。
    pub fn deflate(self, rect: Rect) -> Rect {
        let w = (rect.size.width - self.horizontal()).max(0.0);
        let h = (rect.size.height - self.vertical()).max(0.0);
        Rect::new(rect.origin.x + self.left, rect.origin.y + self.top, w, h)
    }

    /// 矩形外扩（绘制越界许可用）。
    pub fn inflate(self, rect: Rect) -> Rect {
        Rect::new(
            rect.origin.x - self.left,
            rect.origin.y - self.top,
            rect.size.width + self.horizontal(),
            rect.size.height + self.vertical(),
        )
    }
}

/// 在父分配槽位内的对齐（XAML `HorizontalAlignment` / `VerticalAlignment`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Align {
    /// 未设置；由控件默认样式决定，对应 XAML 未设本地值时取 Style setter。
    ///
    /// 框架在 arrange 时用该节点 `Widget::default_align()` 解析；控件不覆写时
    /// 解析为 `Stretch`（旧行为）。参 `docs/DEFAULT_ELEGANCE_PLAN.md` §三-1。
    #[default]
    Auto,
    /// 撑满槽位（XAML 未设时的 FrameworkElement 默认）。
    Stretch,
    Start,
    Center,
    End,
}

/// 框架级布局属性。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct LayoutProps {
    pub margin: Insets,
    /// 固定宽 / 高（XAML `Width` / `Height`）。
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub min: Size,
    pub max: Size,
    pub h_align: Align,
    pub v_align: Align,
    /// 仅对 `Stack` 父有效：主轴剩余空间分配权重（Star）。
    pub grow: f32,
    /// 仅对 `Stack` 父有效：主轴不足时的压缩权重（0 = 不可压缩）。
    pub shrink: f32,
    /// 仅对 `Stack` 父有效：压缩下限。
    pub min_main: f32,
    /// `false` = 不量测、不绘制、不命中、不可聚焦（XAML `Collapsed`）。
    pub visible: bool,
    /// **附着属性**：在 `Grid` 父里的单元与跨度（XAML `Grid.Row` / `Grid.Column` /
    /// `Grid.RowSpan` / `Grid.ColumnSpan`）。
    ///
    /// 与 XAML 一样挂在**子**身上而不是写在 `Grid` 里：同一个子节点换个父容器时，
    /// 布局信息跟着它走，容器不必维护「谁在哪一格」的旁表。非 `Grid` 父忽略此属性。
    pub grid_cell: GridChild,
    /// **附着属性**：布局角色（内容区 / 命令区）。非分区容器忽略。参 [`LayoutRole`]。
    pub role: LayoutRole,
}

impl Default for LayoutProps {
    fn default() -> Self {
        Self {
            margin: Insets::ZERO,
            width: None,
            height: None,
            min: Size::ZERO,
            max: Size::new(f32::INFINITY, f32::INFINITY),
            h_align: Align::Auto,
            v_align: Align::Auto,
            grow: 0.0,
            shrink: 1.0,
            min_main: 0.0,
            visible: true,
            grid_cell: GridChild::at(0, 0),
            role: LayoutRole::Normal,
        }
    }
}

impl LayoutProps {
    /// 把控件内容尺寸按固定尺寸 / min / max 夹紧（不含 margin）。
    pub(crate) fn clamp_size(&self, size: Size) -> Size {
        let w = self.width.unwrap_or(size.width);
        let h = self.height.unwrap_or(size.height);
        Size::new(
            clamp_axis(w, self.min.width, self.max.width),
            clamp_axis(h, self.min.height, self.max.height),
        )
    }

    /// 量测时给控件的可用尺寸：扣 margin，再被固定尺寸 / max 收窄。
    pub(crate) fn inner_available(&self, available: Size) -> Size {
        let a = self.margin.shrink(available);
        let w = self.width.unwrap_or(a.width).min(self.max.width).min(a.width);
        let h = self.height.unwrap_or(a.height).min(self.max.height).min(a.height);
        Size::new(w.max(0.0), h.max(0.0))
    }

    /// 放进 `Grid` 的某个单元（XAML `Grid.Row="r" Grid.Column="c"` 的等价写法）。
    ///
    /// 让「在哪一格」像属性赋值一样写，而不是让每个应用自造 `cell()` 辅助函数：
    ///
    /// ```ignore
    /// tree.insert_with(form, Label::new("设备名称"), LayoutProps::in_cell(0, 0));
    /// tree.insert_with(form, MetroTextBox::new(), LayoutProps::in_cell(0, 1));
    /// ```
    pub fn in_cell(row: usize, col: usize) -> Self {
        Self {
            grid_cell: GridChild::at(row, col),
            ..Self::default()
        }
    }

    /// 跨多行 / 多列（`Grid.RowSpan` / `Grid.ColumnSpan`）；与 [`Self::in_cell`] 链式搭配。
    pub fn spanning(mut self, row_span: usize, col_span: usize) -> Self {
        self.grid_cell = self.grid_cell.with_span(row_span.max(1), col_span.max(1));
        self
    }

    /// 声明布局角色（`Content` / `Commands`）；与 [`LayoutRole`] 配套，链式搭配。
    pub fn in_role(mut self, role: LayoutRole) -> Self {
        self.role = role;
        self
    }

    // ── 链式构造（`#[non_exhaustive]` 后外部不能再写字面量，统一走这些方法） ──
    // 参 `docs/API_STABILITY.md` §三：结构体标 NE + 提供 Default 与链式构造。

    /// 外边距。
    pub fn with_margin(mut self, margin: Insets) -> Self {
        self.margin = margin;
        self
    }

    /// 固定宽（逻辑像素）。
    pub fn with_width(mut self, width: impl Into<Option<f32>>) -> Self {
        self.width = width.into();
        self
    }

    /// 固定高（逻辑像素）。
    pub fn with_height(mut self, height: impl Into<Option<f32>>) -> Self {
        self.height = height.into();
        self
    }

    /// 最小尺寸。
    pub fn with_min(mut self, min: Size) -> Self {
        self.min = min;
        self
    }

    /// 最大尺寸。
    pub fn with_max(mut self, max: Size) -> Self {
        self.max = max;
        self
    }

    /// 水平对齐。
    pub fn with_h_align(mut self, align: Align) -> Self {
        self.h_align = align;
        self
    }

    /// 垂直对齐。
    pub fn with_v_align(mut self, align: Align) -> Self {
        self.v_align = align;
        self
    }

    /// 主轴剩余空间权重。
    pub fn with_grow(mut self, grow: f32) -> Self {
        self.grow = grow;
        self
    }

    /// 主轴压缩权重。
    pub fn with_shrink(mut self, shrink: f32) -> Self {
        self.shrink = shrink;
        self
    }

    /// 主轴压缩下限。
    pub fn with_min_main(mut self, min_main: f32) -> Self {
        self.min_main = min_main;
        self
    }

    /// 可见性（`false` = 不量测、不绘制、不命中、不可聚焦）。
    pub fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// `Grid` 单元与跨度。
    pub fn with_grid_cell(mut self, grid_cell: GridChild) -> Self {
        self.grid_cell = grid_cell;
        self
    }
}

/// min 优先于 max（XAML 语义：MinWidth > MaxWidth 时取 MinWidth）；NaN / 负 → 0。
fn clamp_axis(v: f32, min: f32, max: f32) -> f32 {
    let v = if v.is_nan() { 0.0 } else { v.max(0.0) };
    v.min(max).max(min.max(0.0))
}

/// 布局角色（附着属性，挂**子**身上）：告诉容器「把我放在哪一区」。
///
/// 为什么需要它：对话框要同时容纳两类子节点 —— 正文（内容槽）与按钮行。两者都在
/// 同一个父节点下，容器只看 `LayoutProps` 无法区分。有了角色，容器按角色分区排布，
/// 应用只管把按钮插进来，不必让对话框自己画按钮（那样按钮就不是框架节点，Tab 到不了）。
///
/// 与 `grid_cell` 同一套思路：布局信息跟着子节点走，容器不维护旁表。
///
/// `#[non_exhaustive]`：分区容器将来可能要多一类角色（页脚 / 侧栏），届时加变体不该让
/// 下游的 match 编译失败。参 `docs/API_STABILITY.md` §三。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum LayoutRole {
    /// 普通子节点（容器自定：Stack 走主轴、Grid 走格子）。
    #[default]
    Normal,
    /// 内容区（对话框正文、Expander 内容）：容器把它排进自己预留的内容矩形。
    Content,
    /// 命令区（对话框按钮行、卡片底部操作条）：容器把它排进预留的命令矩形，
    /// 通常右对齐、等高。
    Commands,
    /// 导航栏搜索槽（对应 `NavigationView.AutoSuggestBox`）：`MetroNavigationView`
    /// 把它排进 pane 顶部、汉堡键行之下；pane 收起时不可见、不命中。
    PaneSearch,
}
/// 焦点组的移动轴（正典 §Ⅳ：方向键在组内移动，UWP XYFocus）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum FocusGroupAxis {
    /// 纵向列表：Up / Down 移动。
    #[default]
    Vertical,
    /// 横向条：Left / Right 移动。
    Horizontal,
    /// 网格：按声明列数行主序移动（Up / Down ±列数，Left / Right 行内 ±1）。
    Grid,
}

/// 焦点组声明。容器经 `Tree::set_focus_group` 声明后：
///
/// - 方向键在组内**可聚焦**子元素间移动（跳过禁用 / 不可见），到端**不循环**，
///   与 UWP 列表一致（任务 k-keyboard-nav §设计 1）；
/// - 嵌套焦点组在组间移动时按**整体**经过（入口项 = 其上次焦点或首项），
///   与该组轴无关的方向键向外层组穿越（如横向缩略图行内按 Down 走到行下方项）；
/// - Home / End 到组内首末；组本身占**一个** Tab 停靠位（进组落入口项）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct FocusGroupSpec {
    pub axis: FocusGroupAxis,
    /// `Grid` 的列数（≥1，行主序按树先序）；其余轴忽略。
    pub columns: usize,
}

impl FocusGroupSpec {
    pub fn vertical() -> Self {
        Self { axis: FocusGroupAxis::Vertical, columns: 1 }
    }

    pub fn horizontal() -> Self {
        Self { axis: FocusGroupAxis::Horizontal, columns: 1 }
    }

    pub fn grid(columns: usize) -> Self {
        Self { axis: FocusGroupAxis::Grid, columns: columns.max(1) }
    }
}
