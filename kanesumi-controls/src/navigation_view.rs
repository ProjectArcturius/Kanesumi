// MetroNavigationView —— 侧边导航。参 CONTROL_SPEC §28。
//
// 移植自 microsoft-ui-xaml/dev/NavigationView（NavigationView.xaml + NavigationView_themeresources.xaml）：
// - Left 模式：Expanded Pane 320 / Compact 48；Toggle 40×40；Item 高 40、icon 16、字 14；
//   选中指示条 3×16 强调色；Header Margin 56,44,0,0；
// - Top 模式：顶栏 48，项横排。
// - de-a3：`Auto` 按自身宽度解析三档；ItemHeader / Separator / PaneSearch / Settings。
// - de-a3b：两级子项（逐项展开）、Compact 子项浮层、返回键、`Symbol` 图标。
// 任意深度级联暂略。

use kanesumi_anim::{EasingMode, MetroAnim, UwpEasing, bezier_y};
use kanesumi_canvas::glyph;
use kanesumi_canvas::icon::Icon;
use kanesumi_canvas::icons::{self, GlyphName};
use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::sizes::{breakpoints, navigation_view as nav_sizes, ICON_12, ICON_32};
use kanesumi_core::typography::{MetroTypography, TextStyle};
use kanesumi_core::{FontWeight, MetroTheme, Point, Rect};

/// Expanded Pane 宽（320）。
pub const NAV_PANE_EXPANDED: f32 = 320.0;
/// Compact Pane 宽（48）。
pub const NAV_PANE_COMPACT: f32 = 48.0;
/// Top Pane 高（48）。
pub const NAV_TOP_HEIGHT: f32 = 48.0;
/// ItemHeader 行高（40；generic.xaml L20254 `InnerHeaderGrid Height=40`）。
pub const NAV_HEADER_ITEM_H: f32 = nav_sizes::HEADER_H;
/// ItemHeader 文字左内边距（`NavigationViewItemInnerHeaderMargin = 10,0,0,0`，themresources L6044）。
pub const NAV_HEADER_ITEM_PAD: f32 = nav_sizes::HEADER_PAD_L;
/// Separator 行高（1 px 线 + 上下各 10 边距；generic.xaml L20296 `Height=1 Margin=16,10`）。
pub const NAV_SEPARATOR_H: f32 = nav_sizes::SEPARATOR_H;
/// Separator 线左右缩进（同上 `Margin=16,10`）。
pub const NAV_SEPARATOR_INSET: f32 = nav_sizes::SEPARATOR_INSET;
/// PaneSearch 行高（同项高 40；`NavigationViewAutoSuggestBoxMargin` 只给水平边距）。
pub const NAV_SEARCH_H: f32 = nav_sizes::SEARCH_H;
/// 搜索框左右边距（左, 右）。
///
/// 取 v1 正典 `NavigationView_rs1_themeresources_v1.xaml` 的 `NavigationViewAutoSuggestBoxMargin =
/// 10,0,16,0`。XAML Controls Gallery 1.1.1.0 真机（系统 NavigationView，2026-12-07 采样）量到左 16；
/// 裁定 DECISIONS_2026-12-06 §4 定「控件正典仍取 `*_v1.xaml`」，故保留 v1 值，差异登记待用户裁
/// （`docs/research/xcg_1.1.1.0/SAMPLING_2026-12-07.md` §二，dg-9 报告）。
pub const NAV_SEARCH_MARGIN: (f32, f32) = (10.0, 16.0);
/// 图标列到文字的间距：左 pane 图标 16 起、文字 48 起（XCG 1.1.1.0 真机侧栏）。
///
/// WinUI 2 后期模板是 12（`x += 16 + 12` → 文字 44）；真机 1.1.1.0 量到 48，故取 16。
pub const NAV_ICON_LABEL_GAP: f32 = nav_sizes::ICON_LABEL_GAP;
/// Footer / 设置区底部留白（NavigationView 模板级 `Padding=0,8`，generic.xaml L19956）。
pub const NAV_FOOTER_PAD_BOTTOM: f32 = nav_sizes::FOOTER_PAD_BOTTOM;
/// Toggle 按钮 40×40。
pub const NAV_TOGGLE: f32 = 40.0;
/// Item 高（40）。
pub const NAV_ITEM_H: f32 = 40.0;
/// Header Margin（56,44,0,0 → 左 56、上 44）。
pub const NAV_HEADER_MARGIN: (f32, f32) = (56.0, 44.0);
/// 选中指示条 3×16。
pub const NAV_INDICATOR: (f32, f32) = (3.0, 16.0);
/// 指示条动画总时长。一手源：WinUI `NavigationView.cpp` `PlayIndicatorAnimations` 600 ms。
const INDICATOR_TOTAL_MS: u32 = 600;
/// 前段「拉伸覆盖新旧两处」的时长（0–200 ms，其余 400 ms 收缩）。
const INDICATOR_STRETCH_MS: u32 = 200;
/// 拉伸段曲线（`PlayIndicatorAnimations` L2003–2006）。
const INDICATOR_STRETCH_CURVE: [f32; 4] = [0.9, 0.1, 1.0, 0.2];
/// 收缩段曲线（同上）。
const INDICATOR_SETTLE_CURVE: [f32; 4] = [0.1, 0.9, 0.2, 1.0];
/// Top 模式 item 起始 padding —— 与 render 内 `x = r.origin.x + 16.0` 一致。
pub const NAV_TOP_ITEM_PAD_LEFT: f32 = 16.0;
/// Top 模式 item 右 padding —— 与 render 内 label `right - 12` 一致。
pub const NAV_TOP_ITEM_PAD_RIGHT: f32 = 12.0;
/// Top 模式 item 最小宽 —— 老硬编码值（40 + 16），保证 icon-only / 短 label 观感稳定。
pub const NAV_TOP_ITEM_MIN_W: f32 = NAV_ITEM_H + 16.0;
/// Top 模式 item 最大宽 —— 对齐 UWP NavigationViewItem 顶模式默认上限，防止长中文标签独占顶栏。
pub const NAV_TOP_ITEM_MAX_W: f32 = 240.0;
/// Top 模式带图标项的 icon 槽宽（含 icon 16 + 与 label 间距 12，与 render 内 `x += 28` 对齐）。
const NAV_TOP_ICON_SLOT: f32 = 28.0;
/// Top 模式无图标项额外左移（保持与带图标项 label 视觉起点接近，对齐 render `else x += 16`）。
const NAV_TOP_NO_ICON_PAD: f32 = 16.0;

/// 导航模式（对应 WinUI `NavigationViewPaneDisplayMode` 的左侧四态 + 顶部）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NavigationPaneMode {
    /// 自动三档（WinUI `Auto`，默认）：按自身宽度解析成下面三档之一。
    ///
    /// `≥ expanded_mode_threshold_width` → [`Left`](Self::Left)；
    /// `≥ compact_mode_threshold_width` → [`LeftCompact`](Self::LeftCompact)；
    /// 否则 [`LeftMinimal`](Self::LeftMinimal)。断点取 `sizes::breakpoints`。
    Auto,
    /// 左侧展开 / 收起（WinUI `Left`）：pane 常驻并**推挤**内容，宽 320↔48 随动画插值。
    Left,
    /// 左侧图标栏（WinUI `LeftCompact`）：收起时 48 图标栏推挤内容；打开时 pane 以 320
    /// **覆盖**内容（内容不随 pane 展开而移动）。
    LeftCompact,
    /// 左侧最小（WinUI `LeftMinimal`）：仅汉堡键，内容占满；打开时 pane **覆盖**内容。
    LeftMinimal,
    /// 顶部（WinUI `Top`）：顶栏横排，内容在顶栏下。
    Top,
}

impl NavigationPaneMode {
    pub fn is_left(self) -> bool {
        !matches!(self, NavigationPaneMode::Top)
    }

    /// 是否是不依赖宽度的显式模式（非 `Auto`）。
    pub fn is_explicit(self) -> bool {
        !matches!(self, NavigationPaneMode::Auto)
    }

    pub fn is_top(self) -> bool {
        matches!(self, NavigationPaneMode::Top)
    }
}

/// 导航项种类（对应 WinUI `NavigationViewItem` / `NavigationViewItemHeader` /
/// `NavigationViewItemSeparator`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum NavigationItemKind {
    /// 可选中的导航项。
    #[default]
    Item,
    /// 分组标题：不可选、不可聚焦、无 icon；pane 收起成图标栏时整项隐藏。
    Header,
    /// 分隔线：不可选、不可聚焦。
    Separator,
}

/// 导航项。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct NavigationViewItem {
    /// 项种类。
    pub kind: NavigationItemKind,
    pub label: String,
    /// 图标文本（16px；None = 无图标）。图像图标 `icon_image` 优先。
    pub icon: Option<String>,
    /// 图像图标（SVG 光栅化，16×16 呈现）。None = 无图像图标，回退文本 `icon`。
    pub icon_image: Option<Icon>,
    /// 子项（Left 模式缩进展示；只支持两级）。
    pub children: Vec<NavigationViewItem>,
    /// 子项是否展开（WinUI `NavigationViewItem.IsExpanded`，默认 false）。
    pub expanded: bool,
    /// WinUI `Symbol` 图标（`IconSource` 语义）；渲染优先于文本 `icon`。
    pub symbol: Option<crate::symbol::Symbol>,
}

impl NavigationViewItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            kind: NavigationItemKind::Item,
            label: label.into(),
            icon: None,
            icon_image: None,
            children: Vec::new(),
            expanded: false,
            symbol: None,
        }
    }

    pub fn with_icon(label: impl Into<String>, icon: impl Into<String>) -> Self {
        Self {
            kind: NavigationItemKind::Item,
            label: label.into(),
            icon: Some(icon.into()),
            icon_image: None,
            children: Vec::new(),
            expanded: false,
            symbol: None,
        }
    }

    pub fn with_image_icon(label: impl Into<String>, icon: Icon) -> Self {
        Self {
            kind: NavigationItemKind::Item,
            label: label.into(),
            icon: None,
            icon_image: Some(icon),
            children: Vec::new(),
            expanded: false,
            symbol: None,
        }
    }

    /// 分组标题（`NavigationViewItemHeader`）：不可选、不可聚焦、无 icon。
    pub fn header(label: impl Into<String>) -> Self {
        Self {
            kind: NavigationItemKind::Header,
            label: label.into(),
            icon: None,
            icon_image: None,
            children: Vec::new(),
            expanded: false,
            symbol: None,
        }
    }

    /// 分隔线（`NavigationViewItemSeparator`）：不可选、不可聚焦。
    pub fn separator() -> Self {
        Self {
            kind: NavigationItemKind::Separator,
            label: String::new(),
            icon: None,
            icon_image: None,
            children: Vec::new(),
            expanded: false,
            symbol: None,
        }
    }

    /// WinUI `Symbol` 图标：出图链见 `crate::symbol`，取不到时退回文本 `icon`。
    pub fn with_symbol(label: impl Into<String>, symbol: crate::symbol::Symbol) -> Self {
        Self {
            kind: NavigationItemKind::Item,
            label: label.into(),
            icon: None,
            icon_image: None,
            children: Vec::new(),
            expanded: false,
            symbol: Some(symbol),
        }
    }

    /// 链式设置子项列表（只支持两级）。
    pub fn with_children(mut self, children: Vec<NavigationViewItem>) -> Self {
        self.children = children;
        self
    }

    /// 链式设置子项展开态。
    pub fn with_expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// 是否可被点选 / 键盘选中（`Item` 才是）。
    pub fn is_selectable(&self) -> bool {
        self.kind == NavigationItemKind::Item
    }

    /// 行高：Item / Header 40、Separator 21（不受 pane 状态影响）。
    pub fn row_height(&self) -> f32 {
        match self.kind {
            NavigationItemKind::Separator => NAV_SEPARATOR_H,
            _ => NAV_ITEM_H,
        }
    }
}

/// 导航点击结果。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum NavigationAction {
    None,
    /// 选中项（索引路径）。
    Select(Vec<usize>),
    /// Pane toggle（Left 模式展开/收窄）。
    Toggle,
    /// Footer 项（索引语义同 `footer_items`）。
    Footer(usize),
    /// 设置项（`IsSettingsVisible`）。
    Settings,
    /// 返回键（`NavigationBackRequested`）。
    Back,
    /// 有子项的父项被点：展开 / 收起（Compact 图标栏下由元素树换成弹出子项浮层）。
    Expand(usize),
}

/// 两级导航路径（顶层 + 可选子项）。
///
/// 只支持两级：Gallery 侧栏「分类 → 控件」与 WinUI 2 的常规导航层级都不超过两级；
/// 任意深度属另一张卡，不在这里预留 `Vec` 路径。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavPath {
    pub top: usize,
    pub child: Option<usize>,
}

/// MetroNavigationView —— 侧边导航。参 CONTROL_SPEC §28。
/// 选中指示条的进行中动画。
#[derive(Debug, Clone, Copy, PartialEq)]
struct IndicatorAnim {
    /// 起点矩形（中断时取当时的呈现矩形，保证从当前视觉续上）。
    from: Option<Rect>,
    /// 目标顶层项索引。
    to: usize,
    /// 已过毫秒。
    elapsed_ms: f32,
}

/// 某项的静态指示条矩形（3×16，行内垂直居中）。
fn indicator_rect(r: Rect) -> Rect {
    Rect::new(
        r.origin.x,
        r.origin.y + (r.size.height - NAV_INDICATOR.1) / 2.0,
        NAV_INDICATOR.0,
        NAV_INDICATOR.1,
    )
}

/// 两个矩形的并集外接框（只用于损伤，不参与布局）。
fn union_rect(a: Rect, b: Rect) -> Rect {
    let x = a.origin.x.min(b.origin.x);
    let y = a.origin.y.min(b.origin.y);
    let r = a.right().max(b.right());
    let bt = a.bottom().max(b.bottom());
    Rect::new(x, y, (r - x).max(0.0), (bt - y).max(0.0))
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

impl IndicatorAnim {
    /// 当前呈现矩形：前 200 ms 从起点拉伸到新旧两处的并集，后 400 ms 收缩到目标。
    fn current(&self, rects: &[Rect]) -> Option<Rect> {
        let to = indicator_rect(*rects.get(self.to)?);
        let from = self.from.unwrap_or(to);
        if self.elapsed_ms >= INDICATOR_TOTAL_MS as f32 {
            return Some(to);
        }
        let union_top = from.origin.y.min(to.origin.y);
        let union_bottom = from.bottom().max(to.bottom());
        if self.elapsed_ms <= INDICATOR_STRETCH_MS as f32 {
            let k = bezier_y(
                INDICATOR_STRETCH_CURVE,
                (self.elapsed_ms / INDICATOR_STRETCH_MS as f32).clamp(0.0, 1.0),
            );
            let top = lerp(from.origin.y, union_top, k);
            let bottom = lerp(from.bottom(), union_bottom, k);
            Some(Rect::new(
                to.origin.x,
                top,
                NAV_INDICATOR.0,
                (bottom - top).max(0.0),
            ))
        } else {
            let k = bezier_y(
                INDICATOR_SETTLE_CURVE,
                ((self.elapsed_ms - INDICATOR_STRETCH_MS as f32)
                    / (INDICATOR_TOTAL_MS - INDICATOR_STRETCH_MS) as f32)
                    .clamp(0.0, 1.0),
            );
            let top = lerp(union_top, to.origin.y, k);
            let bottom = lerp(union_bottom, to.bottom(), k);
            Some(Rect::new(
                to.origin.x,
                top,
                NAV_INDICATOR.0,
                (bottom - top).max(0.0),
            ))
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MetroNavigationView {
    pub items: Vec<NavigationViewItem>,
    pub footer_items: Vec<NavigationViewItem>,
    /// 选中路径（索引）。
    pub selected: Option<Vec<usize>>,
    /// 选中指示条动画（0–200 ms 拉伸覆盖新旧两项，200–600 ms 收缩到新项）。
    indicator: Option<IndicatorAnim>,
    /// 显式模式；`Auto` 时实际档位见 [`display_mode`](Self::display_mode)。
    pub mode: NavigationPaneMode,
    /// `Auto` 最近一次 arrange 解析出的档位（几何一律读它，不读 `mode`）。
    resolved_mode: NavigationPaneMode,
    /// `Auto` 的 Compact 起算宽（WinUI `CompactModeThresholdWidth = 641`）。
    pub compact_mode_threshold_width: f32,
    /// `Auto` 的 Expanded 起算宽（WinUI `ExpandedModeThresholdWidth = 1008`）。
    pub expanded_mode_threshold_width: f32,
    /// 展开 pane 宽（WinUI `OpenPaneLength = 320`）。
    pub open_pane_length: f32,
    /// 收起图标栏宽（WinUI `CompactPaneLength = 48`）。
    pub compact_pane_length: f32,
    /// `IsSettingsVisible`：footer 末尾画「设置」项（默认 true，同 WinUI）。
    pub settings_visible: bool,
    /// 是否显示返回键（WinUI `IsBackButtonVisible`）。
    pub back_visible: bool,
    /// 返回键可用态（WinUI `IsBackEnabled`）；禁用 = GrayText、不命中。
    pub back_enabled: bool,
    /// 上一次见到的选中路径（`update` 用来识别「应用直接写了 `selected`」）。
    last_selected: Option<Vec<usize>>,
    /// 是否有 `LayoutRole::PaneSearch` 子节点（arrange 时探测，决定是否预留搜索行）。
    has_pane_search: bool,
    /// `Auto` 是否已完成首次落位（首帧直接跳到目标档位，不从 320 动画到 48）。
    auto_initialized: bool,
    /// Left 模式 Pane 展开态（320）vs 收窄（48）—— 逻辑目标。
    pub pane_expanded: bool,
    /// Pane 展开/收窄进度 [0,1]（0 = 收窄，1 = 展开），`pane_width()` 据此插值。
    /// 参 CONTROL_SPEC §28「动画式展开收窄」—— sokuou 时长驱动，可中断。
    pane: MetroAnim,
    /// 头部标题（Header 区，宿主也可自绘）。
    pub header: String,
    /// 内容区原点：相对控件左缘的 pane 推挤宽、相对控件顶的偏移 `(dx, dy)`。
    ///
    /// 缺省 `(56, 84)` = Header Margin 左 56 + 上 44 + Header 行高 40（v1 正典）。
    /// XCG 1.1.1.0 的外壳让内容贴 pane 右缘与窗口顶（横幅延伸进标题栏），
    /// Gallery 用 [`with_content_origin`](Self::with_content_origin) 传 `(0, 0)`；
    /// 参 `docs/elegance/reports/dg-10.md` §一。
    pub content_origin: (f32, f32),
    /// footer 设置项文案覆盖（`None` = i18n `nav-settings`）。
    ///
    /// 宿主应用的界面语言可能与控件缺省文案域不同（Gallery 的界面语言来自它自己的
    /// `gallery` 域）：设置项是应用级入口，文案应由应用给。缺省行为不变。
    pub settings_label: Option<String>,
    pub toggle_hovered: bool,
    /// 返回键悬停（与 `toggle_hovered` 同源：先 Reveal 底光 / 边框光，高对比下退回纯色）。
    ///
    /// 2026-12-09 用户反馈：返回 / 汉堡两个键不跟 Reveal，与同排导航项的光效不一致，
    /// 指针掠过像「死的」。此前只有汉堡有一个纯色 `hover_tint` 底，返回键连悬停态都没有。
    pub back_hovered: bool,
    /// 指针悬停的顶层项（R0 §9.1：PointerOver = HighlightListLowReveal）。
    ///
    /// 旧实现不跟踪项悬停（导航项没有悬停底）；接 Reveal 后必须知道当前项才能选
    /// `ListLow` 底。只在项索引变化时重画，指针在同一项内移动不触发（与 rl-1 的
    /// 「指针移动不重建 Scene」一致）。
    hovered_item: Option<usize>,
    /// 按下中的顶层项（Pressed = HighlightListMediumReveal）。
    pressed_item: Option<usize>,
    pub footer_selected: Option<usize>,
    /// 最近一帧算出的「路径 → 行矩形」。
    ///
    /// 为什么由 `paint` 缓存而不是在 `access_items` 里现算：Top 模式的项宽要量文字
    /// （需要 `TextEngine`），而 `access_items` 只拿得到主题。绘制期刚好有引擎，
    /// 顺手把几何存下来，无障碍快照直接用 —— 快照本来就发生在出帧之后。
    last_geometry: Vec<(Vec<usize>, Rect)>,
    /// 上一帧绘制时的窄化损伤快照（见 [`DeclaredDamage`]）。`None` = 尚未画过。
    last_paint: Option<PaintSnapshot>,
}

/// 侧栏自绘时的状态快照：用来把「这一帧到底哪几块变了」算成声明损伤。
///
/// 为什么需要它（2026-12-09 性能）：侧栏是一整块自绘区，元素树默认按命令外接框计损伤，
/// 于是行内悬停 = 整块 324×939（整窗 20.56%），切页期间叠加指示条动画直接把整窗撑成
/// 100%。这里逐项比对，只声明真正变了的那几行 / 指示条；档位、栅格、pane 进度这类
/// 一旦变化就是整块重画的，整块报。
#[derive(Debug, Clone, PartialEq)]
struct PaintSnapshot {
    rect: Rect,
    mode: NavigationPaneMode,
    pane_expanded: bool,
    pane_progress: f32,
    has_pane_search: bool,
    hovered: Option<usize>,
    pressed: Option<usize>,
    toggle_hovered: bool,
    back_hovered: bool,
    selected: Option<Vec<usize>>,
    footer_selected: Option<usize>,
    back: (bool, bool),
    /// 指示条当前呈现矩形（动画中每帧不同）。
    indicator: Option<Rect>,
    /// 路径 → 行矩形（本帧布局）。
    rows: Vec<(Vec<usize>, Rect)>,
}

impl Default for MetroNavigationView {
    fn default() -> Self {
        // 初始展开（进度 1.0）。
        let mut pane = MetroAnim::new(0.25, UwpEasing::Quadratic, EasingMode::EaseOut);
        pane.jump_to(1.0);
        Self {
            items: Vec::new(),
            footer_items: Vec::new(),
            selected: None,
            indicator: None,
            mode: NavigationPaneMode::Auto,
            resolved_mode: NavigationPaneMode::Left,
            compact_mode_threshold_width: breakpoints::COMPACT,
            expanded_mode_threshold_width: breakpoints::EXPANDED,
            open_pane_length: NAV_PANE_EXPANDED,
            compact_pane_length: NAV_PANE_COMPACT,
            settings_visible: true,
            back_visible: false,
            back_enabled: true,
            last_selected: None,
            has_pane_search: false,
            auto_initialized: false,
            pane_expanded: true,
            pane,
            header: String::new(),
            content_origin: (NAV_HEADER_MARGIN.0, NAV_HEADER_MARGIN.1 + NAV_ITEM_H),
            settings_label: None,
            toggle_hovered: false,
            back_hovered: false,
            hovered_item: None,
            pressed_item: None,
            footer_selected: None,
            last_geometry: Vec::new(),
            last_paint: None,
        }
    }
}

impl MetroNavigationView {
    pub fn new(items: Vec<NavigationViewItem>) -> Self {
        Self {
            items,
            ..Self::default()
        }
    }

    /// 链式设置内容区原点（相对 pane 推挤右缘 / 控件顶）：`(dx, dy)`。
    ///
    /// 缺省 `(56, 84)` 与 v1 正典一致（Header Margin 左 56、上 44 + Header 行高 40），
    /// 不调用本方法的宿主行为完全不变。XCG 1.1.1.0 真机的横幅与正文都从 pane 右缘、
    /// 窗口顶起算（横幅延伸进标题栏），Gallery 传 `(0, 0)`；参
    /// `docs/elegance/reports/dg-10.md` §一与 `docs/CONTROL_SPEC.md` §28。
    pub fn with_content_origin(mut self, origin: (f32, f32)) -> Self {
        self.content_origin = origin;
        self
    }

    /// 链式设置 footer 设置项文案（缺省取 i18n `nav-settings`）。
    ///
    /// 应用把自己的界面语言键交给控件，避免「应用是中文、共享控件按系统语言给英文」
    /// 的混排（Gallery dg-10 §四-1）。
    pub fn with_settings_label(mut self, label: impl Into<String>) -> Self {
        self.settings_label = Some(label.into());
        self
    }

    /// 链式设置显示模式（`Auto` 为缺省）。
    ///
    /// 构造期同时落位 pane 展开态（V36）：`Left` 展开、`LeftCompact` / `LeftMinimal`
    /// 收起；`Auto` 不抢跑，交给 `resolve_auto` 在首次 arrange 按宽度决定。进度直接
    /// 跳变 —— 这是初始态，不该先画 320 宽的展开 pane 再动画收到 48。
    pub fn with_mode(mut self, mode: NavigationPaneMode) -> Self {
        self.mode = mode;
        let expanded = match mode {
            NavigationPaneMode::Left => Some(true),
            NavigationPaneMode::LeftCompact | NavigationPaneMode::LeftMinimal => Some(false),
            // Top 没有左侧 pane；Auto 由 resolve_auto 解析。
            NavigationPaneMode::Auto | NavigationPaneMode::Top => None,
        };
        if let Some(expanded) = expanded {
            self.pane_expanded = expanded;
            self.pane.jump_to(if expanded { 1.0 } else { 0.0 });
        }
        self
    }

    /// 链式设置 `Auto` 的 Compact 起算宽。
    pub fn with_compact_mode_threshold_width(mut self, width: f32) -> Self {
        self.compact_mode_threshold_width = width;
        self
    }

    /// 链式设置 `Auto` 的 Expanded 起算宽。
    pub fn with_expanded_mode_threshold_width(mut self, width: f32) -> Self {
        self.expanded_mode_threshold_width = width;
        self
    }

    /// 链式设置展开 pane 宽（WinUI `OpenPaneLength`）。
    pub fn with_open_pane_length(mut self, width: f32) -> Self {
        self.open_pane_length = width;
        self
    }

    /// 链式设置收起图标栏宽（WinUI `CompactPaneLength`）。
    pub fn with_compact_pane_length(mut self, width: f32) -> Self {
        self.compact_pane_length = width;
        self
    }

    /// 链式设置 `IsSettingsVisible`。
    pub fn with_settings_visible(mut self, visible: bool) -> Self {
        self.settings_visible = visible;
        self
    }

    /// 链式设置返回键（WinUI `IsBackButtonVisible` + `IsBackEnabled`）。
    pub fn with_back_button(mut self, enabled: bool) -> Self {
        self.back_visible = enabled;
        self.back_enabled = enabled;
        self
    }

    /// 设置返回键可用态（禁用 = GrayText 色、不命中）。
    pub fn set_back_enabled(&mut self, enabled: bool) {
        self.back_enabled = enabled;
    }

    /// 当前实际档位（`Auto` 为最近一次 arrange 的解析结果）。
    pub fn display_mode(&self) -> NavigationPaneMode {
        if self.mode == NavigationPaneMode::Auto {
            self.resolved_mode
        } else {
            self.mode
        }
    }

    /// 按自身宽度解析 `Auto` 三档，并在跨档时复用 pane 展开/收窄动画。
    ///
    /// 断点复用 `sizes::breakpoints`，不写字面量（参 dv-1 / de-a3 任务书 §数值真源 3）。
    fn resolve_auto(&mut self, width: f32) {
        if self.mode != NavigationPaneMode::Auto {
            return;
        }
        let next = if width >= self.expanded_mode_threshold_width {
            NavigationPaneMode::Left
        } else if width >= self.compact_mode_threshold_width {
            NavigationPaneMode::LeftCompact
        } else {
            NavigationPaneMode::LeftMinimal
        };
        if next == self.resolved_mode && self.auto_initialized {
            return;
        }
        let expanded = next == NavigationPaneMode::Left;
        self.resolved_mode = next;
        if !self.auto_initialized {
            // 首帧按当前宽度直接落位：挂载在 800 宽时不该先画 320 宽的展开 pane 再收起。
            self.auto_initialized = true;
            self.pane_expanded = expanded;
            self.pane.jump_to(if expanded { 1.0 } else { 0.0 });
            return;
        }
        // 只有 Expanded 常驻展开；Compact / Minimal 收起（WinUI DisplayMode 语义）。
        self.set_pane_expanded(expanded);
    }

    /// 布局行高：Header 在收起态按 WinUI `HeaderTextCollapsed` 缩到 20（文字隐藏，留占位）。
    fn laid_out_row_height(&self, item: &NavigationViewItem) -> f32 {
        if item.kind == NavigationItemKind::Header
            && self.display_mode().is_left()
            && !self.pane_expanded
        {
            nav_sizes::HEADER_COLLAPSED_H
        } else {
            item.row_height()
        }
    }

    /// 当前 Pane 宽（Left 模式）—— 展开/收窄进度插值。
    ///
    /// `Left` / `LeftCompact`：48↔320（有一根常驻图标栏，展开沿其加宽）。
    /// `LeftMinimal`：0↔320（无图标栏，展开即整块浮出）。
    pub fn pane_width(&self) -> f32 {
        let p = self.pane.value() as f32;
        match self.display_mode() {
            NavigationPaneMode::LeftMinimal => self.open_pane_length * p,
            _ => self.compact_pane_length
                + (self.open_pane_length - self.compact_pane_length) * p,
        }
    }

    /// 内容区被 pane **推挤**的宽度（参 CONTROL_SPEC §28）。
    ///
    /// - `Left`：随 pane 动画插值（展开推挤、收起让位）。
    /// - `LeftCompact`：恒为图标栏宽 48；展开的 pane 覆盖其上，内容不移动。
    /// - `LeftMinimal`：恒为 0；展开的 pane 覆盖内容。
    fn content_push(&self, rect: Rect) -> f32 {
        match self.display_mode() {
            NavigationPaneMode::Left => self.effective_pane_width(rect),
            NavigationPaneMode::LeftCompact => {
                self.compact_pane_length.min(rect.size.width.max(0.0))
            }
            NavigationPaneMode::LeftMinimal | NavigationPaneMode::Top | NavigationPaneMode::Auto => {
                0.0
            }
        }
    }

    /// Pane 展开进度 [0,1]（0 = 收窄，1 = 展开）。
    pub fn pane_progress(&self) -> f32 {
        self.pane.value() as f32
    }

    /// 设置 Pane 展开态并启动展开/收窄动画（可中断）。幂等（目标不变则无操作）。
    pub fn set_pane_expanded(&mut self, expanded: bool) {
        if self.pane_expanded == expanded {
            return;
        }
        self.pane_expanded = expanded;
        self.pane.set_target(if expanded { 1.0 } else { 0.0 });
    }

    /// 直接设定 Pane 展开进度 [0,1]（快照 / 测试用，不启动动画）。
    pub fn set_pane_progress(&mut self, progress: f32) {
        self.pane.jump_to(progress.clamp(0.0, 1.0) as f64);
    }

    /// Pane 展开/收窄或指示条动画是否进行中。
    pub fn is_animating(&self) -> bool {
        !self.pane.is_steady() || self.indicator.is_some()
    }

    /// 每帧推进 Pane 展开/收窄与指示条动画。宿主（App::update）调用。
    pub fn update(&mut self, dt: f64) {
        self.pane.update(dt);
        if let Some(a) = &mut self.indicator {
            a.elapsed_ms += (dt * 1000.0) as f32;
            if a.elapsed_ms >= INDICATOR_TOTAL_MS as f32 {
                self.indicator = None;
            }
        }
    }

    /// 当前指示条矩形（动画中为插值矩形）。诊断 / 测试用。
    pub fn indicator_rect_for(&self, engine: &TextEngine, rect: Rect) -> Option<Rect> {
        let rects = self.top_item_rects(engine, rect);
        if let Some(a) = self.indicator {
            return a.current(&rects);
        }
        // 子项可见时指示条画在子项行；父项收起时回落到父项行（最近可见祖先）。
        let path = self.selected.as_deref()?;
        let rows = self.item_geometry(engine, rect);
        let target = rows
            .iter()
            .find(|(p, _)| p.as_slice() == path)
            .or_else(|| rows.iter().find(|(p, _)| p.first() == path.first()))?;
        Some(indicator_rect(target.1))
    }

    /// 选中变化时启动指示条动画。`old` = 先前的顶层选中索引。
    fn begin_indicator(
        &mut self,
        engine: &TextEngine,
        rect: Rect,
        old: Option<usize>,
        new: usize,
    ) {
        if old == Some(new) || kanesumi_anim::motion::reduced_motion() {
            self.indicator = None;
            return;
        }
        let rects = self.top_item_rects(engine, rect);
        let from = self
            .indicator
            .and_then(|a| a.current(&rects))
            .or_else(|| old.and_then(|i| rects.get(i).copied()).map(indicator_rect));
        self.indicator = Some(IndicatorAnim {
            from,
            to: new,
            elapsed_ms: 0.0,
        });
    }

    /// 给定宿主内实际可用 Pane 宽。窄窗口绝不把 320px 内在宽画出宿主边界。
    pub fn effective_pane_width(&self, rect: Rect) -> f32 {
        self.pane_width().min(rect.size.width.max(0.0))
    }

    /// 窄档（LeftMinimal）返回键与汉堡键**左右并排**：pane 宽 0，没有 48 宽图标栏，
    /// 并排不会溢出；真机 XCG 1.1.1.0 窄档就是返回 0..48、汉堡 48..96、标题 104。
    /// 宽 / 中档仍上下排（48 宽收起栏里左右并排会溢出）。
    fn inline_back(&self) -> bool {
        self.back_visible && self.display_mode() == NavigationPaneMode::LeftMinimal
    }

    /// 返回键在汉堡键**上方**占用的行高（Left / LeftCompact；LeftMinimal 并排时为 0）。
    fn back_row(&self) -> f32 {
        if self.back_visible && !self.inline_back() {
            NAV_TOGGLE
        } else {
            0.0
        }
    }

    /// 返回键 rect（Left / LeftCompact 在汉堡上方 40×40；LeftMinimal 在左 0、与汉堡并排；
    /// 未显示时 None）。
    pub fn back_rect(&self, rect: Rect) -> Option<Rect> {
        self.back_visible
            .then(|| Rect::new(rect.origin.x, rect.origin.y, NAV_TOGGLE, NAV_TOGGLE))
    }

    /// Toggle 按钮 rect（Left / Top；返回键显示时下移一行；LeftMinimal 与返回键并排右移一格）。
    pub fn toggle_rect(&self, rect: Rect) -> Rect {
        Rect::new(
            rect.origin.x + if self.inline_back() { NAV_TOGGLE } else { 0.0 },
            rect.origin.y + self.back_row(),
            NAV_TOGGLE,
            NAV_TOGGLE,
        )
    }

    /// 项区（Left：Pane 内 Toggle 下方；Top：Toggle 右侧横排）。
    ///
    /// 有 `PaneSearch` 子节点时，Left 族在 Toggle 行之下再让出一行搜索区。
    fn item_area(&self, rect: Rect) -> Rect {
        match self.display_mode() {
            NavigationPaneMode::Left
            | NavigationPaneMode::LeftCompact
            | NavigationPaneMode::LeftMinimal
            | NavigationPaneMode::Auto => {
                let top = self.back_row()
                    + NAV_TOGGLE
                    + if self.has_pane_search { NAV_SEARCH_H } else { 0.0 };
                Rect::new(
                    rect.origin.x,
                    rect.origin.y + top,
                    self.effective_pane_width(rect),
                    (rect.size.height - top).max(0.0),
                )
            }
            NavigationPaneMode::Top => Rect::new(
                rect.origin.x + NAV_TOGGLE,
                rect.origin.y,
                (rect.size.width - NAV_TOGGLE).max(0.0),
                NAV_TOP_HEIGHT,
            ),
        }
    }

    /// 搜索区整行（`NavigationView.AutoSuggestBox` 槽所在行）。
    fn search_row(&self, rect: Rect) -> Rect {
        Rect::new(
            rect.origin.x,
            rect.origin.y + self.back_row() + NAV_TOGGLE,
            self.effective_pane_width(rect),
            NAV_SEARCH_H,
        )
    }

    /// 展开态搜索框 rect：行内扣 [`NAV_SEARCH_MARGIN`]（v1 正典 10,0,16,0）。
    fn search_child_rect(&self, rect: Rect) -> Rect {
        let row = self.search_row(rect);
        Rect::new(
            row.origin.x + NAV_SEARCH_MARGIN.0,
            row.origin.y,
            (row.size.width - NAV_SEARCH_MARGIN.0 - NAV_SEARCH_MARGIN.1).max(0.0),
            row.size.height,
        )
    }

    /// 收起态放大镜按钮 rect（替代搜索框，点它展开 pane）。
    ///
    /// 临时值：一手源只给 AutoSuggestBox 的边距 / 最小宽，未给收起态按钮模板尺寸；
    /// 这里按图标栏列宽 × 搜索行高放行（登记 `CANON_VS_TEMPORARY.md` T80）。
    fn search_button_rect(&self, rect: Rect) -> Rect {
        let row = self.search_row(rect);
        Rect::new(
            row.origin.x,
            row.origin.y,
            self.compact_pane_length.min(row.size.width.max(0.0)),
            row.size.height,
        )
    }

    /// footer 行（底部对齐；末尾按 `settings_visible` 追加设置项）。
    ///
    /// 顺序：`footer_items` 自上而下，设置项在最后（WinUI `FooterMenuItems` + Settings）。
    fn footer_rows(&self, rect: Rect) -> Vec<Rect> {
        let n = self.footer_items.len() + usize::from(self.settings_visible);
        if n == 0 || !self.display_mode().is_left() {
            return Vec::new();
        }
        let w = self.effective_pane_width(rect);
        let bottom = rect.bottom() - NAV_FOOTER_PAD_BOTTOM;
        (0..n)
            .map(|i| {
                let y = bottom - (n - i) as f32 * NAV_ITEM_H;
                Rect::new(rect.origin.x, y, w, NAV_ITEM_H)
            })
            .collect()
    }

    /// 设置项 rect（`IsSettingsVisible` 为 false 时 None）。
    pub fn settings_rect(&self, rect: Rect) -> Option<Rect> {
        if !self.settings_visible {
            return None;
        }
        self.footer_rows(rect).last().copied()
    }

    /// Top 模式单项宽度：`pad_left + icon_slot + label_measure + pad_right`，夹紧 [MIN, MAX]。
    /// 与 render 内部 label 起点 / 右缘一致，避免超长中文标签被裁掉。
    fn top_item_width(&self, engine: &TextEngine, index: usize) -> f32 {
        let Some(item) = self.items.get(index) else {
            return NAV_TOP_ITEM_MIN_W;
        };
        let style = Self::item_style();
        let label_w = if item.label.is_empty() {
            0.0
        } else {
            engine.measure_with_spacing_weighted(
                &item.label,
                style.size,
                style.letter_spacing_em,
                style.weight,
            )
        };
        let icon_w = if item.icon.is_some() {
            NAV_TOP_ICON_SLOT
        } else {
            NAV_TOP_NO_ICON_PAD
        };
        let raw = NAV_TOP_ITEM_PAD_LEFT + icon_w + label_w + NAV_TOP_ITEM_PAD_RIGHT;
        raw.clamp(NAV_TOP_ITEM_MIN_W, NAV_TOP_ITEM_MAX_W)
    }

    /// 顶层项 rect（按模式排布）。
    ///
    /// Top 模式按 label 测量算宽（[MIN, MAX] 夹紧）；Left 模式无需测量，`engine` 忽略。
    pub fn top_item_rects(&self, engine: &TextEngine, rect: Rect) -> Vec<Rect> {
        let area = self.item_area(rect);
        match self.display_mode() {
            NavigationPaneMode::Left
            | NavigationPaneMode::LeftCompact
            | NavigationPaneMode::LeftMinimal
            | NavigationPaneMode::Auto => {
                let mut y = area.origin.y;
                self.items
                    .iter()
                    .map(|item| {
                        let h = self.laid_out_row_height(item);
                        let rect = Rect::new(area.origin.x, y, area.size.width, h);
                        y += h;
                        if self.pane_expanded && item.expanded && !item.children.is_empty() {
                            y += item.children.len() as f32 * NAV_ITEM_H;
                        }
                        rect
                    })
                    .collect()
            }
            NavigationPaneMode::Top => {
                let mut x = area.origin.x;
                (0..self.items.len())
                    .map(|i| {
                        let w = self.top_item_width(engine, i);
                        let r = Rect::new(x, area.origin.y, w, NAV_ITEM_H);
                        x += w;
                        r
                    })
                    .collect()
            }
        }
    }

    /// Header rect（Left：**pane 推挤宽 + Header Margin**、y=44；Top：顶栏下）。    ///
    /// 算「路径 → 行矩形」（顶层项 + 展开时的子项），供 `access_items` 使用。
    ///
    /// 与 `render` 的排布同源：Left 族逐行往下推；Top 模式按量测宽横排，子项不在本模式展示。
    /// 本帧状态快照（与上一帧比对用）。
    fn snapshot(&self, engine: &TextEngine, rect: Rect) -> PaintSnapshot {
        let rows = self.item_geometry(engine, rect);
        let indicator = self
            .indicator
            .and_then(|a| a.current(&self.top_item_rects(engine, rect)));
        PaintSnapshot {
            rect,
            mode: self.display_mode(),
            pane_expanded: self.pane_expanded,
            pane_progress: self.pane_progress(),
            has_pane_search: self.has_pane_search,
            hovered: self.hovered_item,
            pressed: self.pressed_item,
            toggle_hovered: self.toggle_hovered,
            back_hovered: self.back_hovered,
            selected: self.selected.clone(),
            footer_selected: self.footer_selected,
            back: (self.back_visible, self.back_enabled),
            indicator,
            rows,
        }
    }

    /// 从路径取行矩形（取不到 → `None`）。
    fn row_of(rows: &[(Vec<usize>, Rect)], path: &[usize]) -> Option<Rect> {
        rows.iter()
            .find(|(p, _)| p.as_slice() == path)
            .map(|(_, r)| *r)
    }

    /// 声明式损伤：返回本帧实际重画的范围；`None` = 不声明（退回归元素树按命令外接框算）。
    ///
    /// 整块重画的判据（档位 / pane 进度 / 栅格 / 控件矩形 / 搜索行有无）一旦成立就返回
    /// `None` —— 宁可让元素树整块报，也不拿窄口径去赌。
    fn narrow_damage(&self, engine: &TextEngine, rect: Rect) -> Option<Rect> {
        let prev = self.last_paint.as_ref()?;
        let cur = self.snapshot(engine, rect);
        let mut d: Option<Rect> = None;
        let mut add = |r: Rect| {
            d = Some(match d {
                Some(p) => union_rect(p, r),
                None => r,
            });
        };
        // 结构性变化：整块。
        if prev.rect != cur.rect
            || prev.mode != cur.mode
            || prev.pane_expanded != cur.pane_expanded
            || prev.pane_progress != cur.pane_progress
            || prev.has_pane_search != cur.has_pane_search
            || prev.rows != cur.rows
        {
            return None;
        }
        // 行内悬停 / 按下：旧行 ∪ 新行。
        for (a, b) in [(prev.hovered, cur.hovered), (prev.pressed, cur.pressed)] {
            if a != b {
                if let Some(i) = a
                    && let Some(r) = Self::row_of(&prev.rows, &[i])
                {
                    add(r);
                }
                if let Some(i) = b
                    && let Some(r) = Self::row_of(&cur.rows, &[i])
                {
                    add(r);
                }
            }
        }
        // 选中项底 + 指示条：旧 / 新两处都要重画，动画期间每帧都在变。
        if prev.selected != cur.selected || prev.indicator != cur.indicator {
            for (rows, sel) in [(&prev.rows, &prev.selected), (&cur.rows, &cur.selected)] {
                if let Some(path) = sel
                    && let Some(r) = Self::row_of(rows, path)
                {
                    add(r);
                }
            }
            for r in [prev.indicator, cur.indicator].into_iter().flatten() {
                add(r);
            }
        }
        // 页脚选中 / 悬停：页脚在项列表之外，整块报（切页时才有，不值当细分）。
        if prev.footer_selected != cur.footer_selected {
            return None;
        }
        // 汉堡悬停 / 返回键显隐与可用态：chrome 画在 `paint_after`，报这两块。
        if prev.toggle_hovered != cur.toggle_hovered {
            add(self.toggle_rect(rect));
        }
        if prev.back_hovered != cur.back_hovered
            && let Some(r) = self.back_rect(rect)
        {
            add(r);
        }
        if prev.back != cur.back {
            if let Some(r) = self.back_rect(rect) {
                add(r);
            }
            add(self.toggle_rect(rect));
        }
        // 什么都没变：这一帧多半是父级（主题 / 强制重画）驱动的，整块报。
        d
    }

    fn item_geometry(&self, engine: &TextEngine, rect: Rect) -> Vec<(Vec<usize>, Rect)> {
        let area = self.item_area(rect);
        if matches!(self.display_mode(), NavigationPaneMode::Top) {
            return self
                .top_item_rects(engine, rect)
                .into_iter()
                .enumerate()
                .map(|(i, r)| (vec![i], r))
                .collect();
        }
        let mut out = Vec::new();
        let mut y = area.origin.y;
        for (i, item) in self.items.iter().enumerate() {
            let h = self.laid_out_row_height(item);
            out.push((
                vec![i],
                Rect::new(area.origin.x, y, area.size.width, h),
            ));
            y += h;
            if self.pane_expanded && item.expanded {
                for j in 0..item.children.len() {
                    out.push((
                        vec![i, j],
                        Rect::new(
                            area.origin.x + nav_sizes::CHILD_INDENT,
                            y,
                            (area.size.width - nav_sizes::CHILD_INDENT).max(0.0),
                            NAV_ITEM_H,
                        ),
                    ));
                    y += NAV_ITEM_H;
                }
            }
        }
        out
    }

    /// 当前可见的可选路径（顶层 + 已展开父项的子项），键盘遍历用。
    fn visible_paths(&self) -> Vec<Vec<usize>> {
        let mut out = Vec::new();
        for (i, item) in self.items.iter().enumerate() {
            if !item.is_selectable() {
                continue;
            }
            out.push(vec![i]);
            if self.pane_expanded && item.expanded {
                for (j, child) in item.children.iter().enumerate() {
                    if child.is_selectable() {
                        out.push(vec![i, j]);
                    }
                }
            }
        }
        out
    }

    /// 按路径取导航项（一层或两层）。
    fn try_item(&self, path: &[usize]) -> Option<&NavigationViewItem> {
        let first = self.items.get(*path.first()?)?;
        match path.get(1) {
            None => Some(first),
            Some(j) => first.children.get(*j),
        }
    }

    /// Header rect（Left：**pane 推挤宽 + Header Margin**、y=44；Top：顶栏下）。    ///
    /// 2026-10-01 修正：旧实现固定从 `origin + (56,44)` 起算，pane 展开（320）时内容区压住
    /// 左侧类目、点类目被内容子节点截走。现按 WinUI `NavigationView` 语义从 pane 当前推挤宽之后起算
    /// —— `Left` 随展开/收窄动画平移（只动 arrange，不重量测），`LeftCompact` / `LeftMinimal`
    /// 打开时 pane 覆盖、内容不移动。
    pub fn header_rect(&self, rect: Rect) -> Rect {
        match self.display_mode() {
            NavigationPaneMode::Left
            | NavigationPaneMode::LeftCompact
            | NavigationPaneMode::LeftMinimal
            | NavigationPaneMode::Auto => {
                let push = self.content_push(rect);
                // 夹到父右缘：极端窄窗口下 pane 已占满，内容退化为零宽，绝不越出父矩形。
                let x = (rect.origin.x + push + NAV_HEADER_MARGIN.0).min(rect.right());
                Rect::new(
                    x,
                    rect.origin.y + NAV_HEADER_MARGIN.1,
                    (rect.right() - x).max(0.0),
                    NAV_ITEM_H,
                )
            }
            NavigationPaneMode::Top => Rect::new(
                rect.origin.x + NAV_TOGGLE,
                rect.origin.y + NAV_TOP_HEIGHT,
                (rect.size.width - NAV_TOGGLE).max(0.0),
                NAV_ITEM_H,
            ),
        }
    }

    /// Content rect（剩余区域）。
    ///
    /// 原点取 `pane 推挤宽 + content_origin`（缺省 56 / 84，与 Header 之下等价）。
    /// 夹到父矩形内：极端窄窗口下内容退化为零宽，绝不越出父矩形。
    pub fn content_rect(&self, rect: Rect) -> Rect {
        let x = (rect.origin.x + self.content_push(rect) + self.content_origin.0)
            .min(rect.right());
        let y = (rect.origin.y + self.content_origin.1).min(rect.bottom());
        Rect::new(
            x,
            y,
            (rect.right() - x).max(0.0),
            (rect.bottom() - y).max(0.0),
        )
    }

    fn item_style() -> TextStyle {
        MetroTypography::metro().body_medium
    }

    /// 命中：Toggle / 顶层项。`engine` 仅 Top 模式用来量 label 宽；Left 模式忽略。
    pub fn hit(&self, engine: &TextEngine, rect: Rect, pos: Point) -> NavigationAction {
        // 返回键在汉堡键上方；禁用态不命中（GrayText 只是视觉）。
        if let Some(br) = self.back_rect(rect) {
            if br.contains(pos) {
                return if self.back_enabled {
                    NavigationAction::Back
                } else {
                    NavigationAction::None
                };
            }
        }
        if self.toggle_rect(rect).contains(pos) {
            return NavigationAction::Toggle;
        }
        // 收起态放大镜：点它展开 pane（复用 Toggle 语义）。
        if self.has_pane_search
            && self.display_mode() == NavigationPaneMode::LeftCompact
            && !self.pane_expanded
            && self.search_button_rect(rect).contains(pos)
        {
            return NavigationAction::Toggle;
        }
        for (path, r) in self.item_geometry(engine, rect) {
            if !r.contains(pos) {
                continue;
            }
            let Some(item) = self.try_item(&path) else {
                continue;
            };
            // Header / Separator 不可选：点在它们身上什么也不发。
            if !item.is_selectable() {
                return NavigationAction::None;
            }
            // 有子项的父项被点 = 展开 / 收起（不改选中）。
            if path.len() == 1 && !item.children.is_empty() {
                return NavigationAction::Expand(path[0]);
            }
            return NavigationAction::Select(path);
        }
        for (i, r) in self.footer_rows(rect).iter().enumerate() {
            if r.contains(pos) {
                return if i < self.footer_items.len() {
                    NavigationAction::Footer(i)
                } else {
                    NavigationAction::Settings
                };
            }
        }
        NavigationAction::None
    }

    /// 应用点击：Toggle / Select。
    pub fn handle_click(
        &mut self,
        engine: &TextEngine,
        rect: Rect,
        pos: Point,
    ) -> NavigationAction {
        match self.hit(engine, rect, pos) {
            NavigationAction::Select(path) => {
                let old = self.selected.as_ref().and_then(|p| p.first()).copied();
                self.selected = Some(path.clone());
                self.footer_selected = None;
                if path.len() > 1 {
                    // 子项选中不做指示条跨父项动画（父项行可能没动）。
                    self.indicator = None;
                } else if let Some(new) = path.first().copied() {
                    self.begin_indicator(engine, rect, old, new);
                }
                self.last_selected = self.selected.clone();
                NavigationAction::Select(path)
            }
            NavigationAction::Footer(i) => {
                self.selected = None;
                self.footer_selected = Some(i);
                NavigationAction::Footer(i)
            }
            NavigationAction::Settings => {
                self.selected = None;
                self.footer_selected = Some(self.footer_items.len());
                NavigationAction::Settings
            }
            NavigationAction::Expand(i) => {
                // Compact 图标栏下不在这里改状态：元素树会弹子项浮层（见 Widget::event）。
                if self.display_mode() != NavigationPaneMode::LeftCompact || self.pane_expanded {
                    if let Some(item) = self.items.get_mut(i) {
                        item.expanded = !item.expanded;
                    }
                    self.indicator = None;
                }
                NavigationAction::Expand(i)
            }
            NavigationAction::Back => NavigationAction::Back,
            NavigationAction::Toggle if self.display_mode().is_left() => {
                self.set_pane_expanded(!self.pane_expanded);
                NavigationAction::Toggle
            }
            NavigationAction::Toggle => NavigationAction::Toggle,
            NavigationAction::None => NavigationAction::None,
        }
    }

    /// 悬停路由。
    pub fn hover(&mut self, rect: Rect, pos: Point) {
        self.toggle_hovered = self.toggle_rect(rect).contains(pos);
        self.back_hovered = self
            .back_rect(rect)
            .is_some_and(|br| br.contains(pos) && self.back_enabled);
    }

    /// 指针命中的顶层导航项（Header / Separator 不算）。
    fn item_index_at(&self, engine: &TextEngine, rect: Rect, pos: Point) -> Option<usize> {
        self.top_item_rects(engine, rect)
            .iter()
            .position(|r| r.contains(pos))
            .filter(|i| {
                self.items
                    .get(*i)
                    .is_some_and(|item| item.kind == NavigationItemKind::Item)
            })
    }

    /// 渲染 Pane / Top 栏（Toggle + 项列表 + Footer）。
    pub fn render(&self, theme: &MetroTheme, engine: &TextEngine, rect: Rect, scene: &mut Scene) {
        self.render_scaled(theme, engine, rect, scene, kanesumi_canvas::surface_scale());
    }

    /// 返回键与汉堡键。单独成一趟，供元素树在内容之后画（`paint_after`）。
    fn render_chrome(&self, theme: &MetroTheme, rect: Rect, scene: &mut Scene, scale: f32) {
        let colors = &theme.colors;
        let palette = kanesumi_core::reveal::RevealPalette::for_theme(theme);
        // 返回 / 汉堡与同排导航项同一套光：常驻一圈 `TransparentRevealBorder`（参与整窗
        // 边框光），悬停叠 `ListLow` 底光。高对比没有 Reveal 刷（`palette.enabled == false`），
        // 退回既有的纯色 `hover_tint` —— 与导航项 `hc::` 路径一致。
        let chrome = |scene: &mut Scene, r: Rect, hovered: bool| {
            if palette.enabled {
                if hovered {
                    crate::reveal_style::fill(
                        scene,
                        r,
                        kanesumi_core::CornerRadius::Square,
                        theme,
                        crate::reveal_style::RevealBrush::ListLow,
                    );
                }
                crate::reveal_style::border(
                    scene,
                    r,
                    kanesumi_core::CornerRadius::Square,
                    1.0,
                    theme,
                    crate::reveal_style::RevealBrush::Transparent,
                );
            } else if hovered {
                scene.fill_rounded_rect(
                    theme.indication.hover_tint,
                    r,
                    theme.tokens.corner_radius,
                );
            }
        };
        if let Some(br) = self.back_rect(rect) {
            let hot = self.back_hovered && self.back_enabled;
            chrome(scene, br, hot);
            // 返回键图标：本库 L0 无 Back 箭头，用 ChevronLeft 代（40×40 命中、16 px 图形）。
            let fg = if self.back_enabled {
                colors.on_surface
            } else {
                colors.on_surface.with_alpha(theme.indication.disabled_opacity)
            };
            let icon = Rect::new(
                br.origin.x + (br.size.width - 16.0) / 2.0,
                br.origin.y + (br.size.height - 16.0) / 2.0,
                16.0,
                16.0,
            );
            icons::draw_scaled(scene, GlyphName::ChevronLeft, icon, fg, scale);
        }
        let tr = self.toggle_rect(rect);
        chrome(scene, tr, self.toggle_hovered);
        let hamburger = Rect::new(
            tr.origin.x + (tr.size.width - ICON_32) / 2.0,
            tr.origin.y + (tr.size.height - ICON_32) / 2.0,
            ICON_32,
            ICON_32,
        );
        icons::draw_scaled(scene, GlyphName::Hamburger, hamburger, colors.on_surface, scale);
    }

    /// [`render`](Self::render) 的显式倍率版本：2× 快照 / 导出走这里。
    /// `icons::draw` 只认外壳注入的当前表面缩放，别的倍率必须显式传 `scale`。
    pub fn render_scaled(
        &self,
        theme: &MetroTheme,
        engine: &TextEngine,
        rect: Rect,
        scene: &mut Scene,
        scale: f32,
    ) {
        self.render_body(theme, engine, rect, scene, scale);
        self.render_chrome(theme, rect, scene, scale);
    }

    /// 除返回 / 汉堡之外的正文（项列表 / 页脚）。
    fn render_body(
        &self,
        theme: &MetroTheme,
        engine: &TextEngine,
        rect: Rect,
        scene: &mut Scene,
        scale: f32,
    ) {
        let colors = &theme.colors;
        let style = Self::item_style();

        scene.push_clip(rect);
        // Toggle：L0 汉堡图形（旧版是三根 14×1.5 的内联 rect）。
        // 32 母版按 32 pt 出图：实测 alpha 包围盒 16×14（1×）、32×28（2×），
        // 旧 e830107 是 14×14 / 28×28。用户裁定 C2 批准母版几何（参 Ether
        // docs/DECISIONS_2026-11-17.md §265 与 docs/CONTROL_SPEC.md §28）：
        // 可视 14×14/线宽 1.5 → 16×14/线宽 2 是明确的行为变更，不是等价门；
        // 控件侧不靠改 rect 或乘系数把包围盒凑回 14。命中区仍是 40×40，图形居中。
        // 返回 / 汉堡由 `paint_after` 画在内容之上：窄档（LeftMinimal）页头带铺的是不透明
        // 页背景，画在 `paint` 里会被页面盖住（2026-12-08 现场：587 宽下两个键消失）。
        // 这里只保留项列表与页脚，chrom 交给 [`render_chrome`]。
        // 项列表裁到 pane 区：LeftMinimal 收起（pane 宽 0）时不得让图标漏到内容上；
        // Top 模式裁到顶栏高。Toggle 已在此之外画好，始终可见。
        let mode = self.display_mode();
        let pane_clip = match mode {
            NavigationPaneMode::Top => Rect::new(
                rect.origin.x,
                rect.origin.y,
                rect.size.width,
                NAV_TOP_HEIGHT,
            ),
            _ => Rect::new(
                rect.origin.x,
                rect.origin.y,
                self.effective_pane_width(rect),
                rect.size.height,
            ),
        };
        scene.push_clip(pane_clip);

        // 收起态搜索按钮：搜索框子节点此时排成零宽，改画放大镜；点它展开 pane。
        if self.has_pane_search
            && mode == NavigationPaneMode::LeftCompact
            && !self.pane_expanded
        {
            let br = self.search_button_rect(rect);
            let icon = Rect::new(
                br.origin.x + (br.size.width - 16.0) / 2.0,
                br.origin.y + (br.size.height - 16.0) / 2.0,
                16.0,
                16.0,
            );
            icons::draw_scaled(
                scene,
                GlyphName::Search,
                icon,
                colors.on_surface_variant,
                scale,
            );
        }

        let rects = self.top_item_rects(engine, rect);
        // 指示条动画中的插值矩形；存在时不再画静态条，避免两条叠加。
        let animated_indicator = self.indicator.and_then(|a| a.current(&rects));
        // Pane 展开进度：label / chevron / 子项按进度淡入（Top 模式恒全显）。
        let pane_p = self.pane_progress();
        let top_mode = mode.is_top();
        // 子项可见性（Left 展开 + 选中展开）——简化为展开态展示 children。
        for (i, item) in self.items.iter().enumerate() {
            let r = rects[i];
            match item.kind {
                NavigationItemKind::Header => {
                    // WinUI `HeaderTextCollapsed`：pane 收起时整项隐藏（不占视觉行）。
                    if self.pane_expanded && pane_p > 0.0 {
                        scene.label(
                            item.label.clone(),
                            Rect::new(
                                r.origin.x + NAV_HEADER_ITEM_PAD,
                                r.origin.y,
                                (r.right() - r.origin.x - NAV_HEADER_ITEM_PAD).max(0.0),
                                r.size.height,
                            ),
                            colors.on_surface_variant.with_alpha(pane_p),
                            theme
                                .typography
                                .caption
                                .with_v_align(kanesumi_core::TextVAlign::Center),
                            TextAlign::Left,
                        );
                    }
                    continue;
                }
                NavigationItemKind::Separator => {
                    // 展开 = HorizontalLine（1 px，Margin 16,10）；收起 = VerticalLine（1×20，Margin 10,0）。
                    let line = if self.pane_expanded {
                        Rect::new(
                            r.origin.x + NAV_SEPARATOR_INSET,
                            r.origin.y + 10.0,
                            (r.size.width - 2.0 * NAV_SEPARATOR_INSET).max(0.0),
                            1.0,
                        )
                    } else {
                        Rect::new(
                            r.origin.x + (r.size.width - 1.0) / 2.0,
                            r.origin.y + (r.size.height - 20.0) / 2.0,
                            1.0,
                            20.0,
                        )
                    };
                    scene.fill_rect(colors.divider, line);
                    continue;
                }
                NavigationItemKind::Item => {}
            }
            let selected = self.selected.as_deref() == Some([i].as_slice());
            // 子项选中而父项收起：指示条 / 底色落在父项（WinUI UpdateIsChildSelected）。
            let child_selected_here = self
                .selected
                .as_deref()
                .and_then(|p| {
                    if p.len() == 2 && p[0] == i {
                        Some(p[1])
                    } else {
                        None
                    }
                });
            let row_selected = selected
                || (child_selected_here.is_some() && !(self.pane_expanded && item.expanded));
            // 底：R0 §9.1 的 NavigationViewItem 六态 —— 常态 / 悬停 / 按下 =
            // Transparent / HighlightListLow / HighlightListMedium，选中态也用 ListLow
            // （OS 侧逐键映射待 Windows 补核，报告里单列）。
            // 高对比没有 Reveal 刷，沿用既有选中底色。
            if theme.high_contrast_palette().is_none() {
                let hovered = self.hovered_item == Some(i);
                let pressed = self.pressed_item == Some(i);
                let brush = if pressed {
                    crate::reveal_style::RevealBrush::ListMedium
                } else if hovered || row_selected {
                    crate::reveal_style::RevealBrush::ListLow
                } else {
                    crate::reveal_style::RevealBrush::Transparent
                };
                crate::reveal_style::fill(
                    scene,
                    r,
                    kanesumi_core::CornerRadius::Square,
                    theme,
                    brush,
                );
                // 常态边框也是 TransparentRevealBorder（透明底 + 光带）。
                crate::reveal_style::border(
                    scene,
                    r,
                    kanesumi_core::CornerRadius::Square,
                    1.0,
                    theme,
                    crate::reveal_style::RevealBrush::Transparent,
                );
            } else if row_selected {
                scene.fill_rect(theme.indication.subtle_tint, r);
            }
            // 选中指示条（3×16 强调色，左侧）；动画中由循环后的插值条替代。
            if row_selected && animated_indicator.is_none() {
                scene.fill_rect(colors.primary, indicator_rect(r));
            }
            // icon（图像图标优先于文本 glyph；SVG 光栅化，缺失回退文本）
            let mut x = r.origin.x + 16.0;
            if let Some(img) = &item.icon_image {
                let icon_rect =
                    Rect::new(x, r.origin.y + (r.size.height - 16.0) / 2.0, 16.0, 16.0);
                scene.image(img, icon_rect, None);
                x += 16.0 + NAV_ICON_LABEL_GAP;
            } else if item.symbol.is_some_and(|sym| {
                let icon_rect =
                    Rect::new(x, r.origin.y + (r.size.height - 16.0) / 2.0, 16.0, 16.0);
                crate::symbol::draw_symbol(scene, sym, icon_rect, colors.on_surface_variant, 16.0)
            }) {
                x += 16.0 + NAV_ICON_LABEL_GAP;
            } else if let Some(icon) = &item.icon {
                let icon_rect =
                    Rect::new(x, r.origin.y + (r.size.height - 16.0) / 2.0, 16.0, 16.0);
                // 图标字形保持 Normal —— 符号笔画本就细，加粗会糊。
                scene.text(
                    icon.clone(),
                    icon_rect,
                    colors.on_surface_variant,
                    TextStyle::new(16.0, 16.0, FontWeight::Normal),
                    TextAlign::Center,
                );
                x += 16.0 + NAV_ICON_LABEL_GAP;
            } else {
                x += 16.0; // 无 icon 时 label 顶到 padding 16
            }
            // label（收窄态隐藏；展开/收窄动画期间按进度淡入淡出）
            if pane_p > 0.0 || top_mode {
                let alpha = if top_mode { 1.0 } else { pane_p };
                let label_w = (r.right() - x - 12.0).max(0.0);
                let fg = if row_selected {
                    colors.on_surface
                } else {
                    colors.on_surface_variant
                }
                .with_alpha(alpha);
                scene.label(
                    item.label.clone(),
                    Rect::new(x, r.origin.y, label_w, r.size.height),
                    fg,
                    style.with_v_align(kanesumi_core::TextVAlign::Center),
                    TextAlign::Left,
                );
                // 子项 chevron：字号 12、距右缘 12（rs1 L286/L288）；收起朝下、展开朝上。
                // 角度动画（100 ms 0→180°）未做：Scene 无旋转变换，改为两端状态切换。
                if !item.children.is_empty() {
                    let chev = Rect::new(
                        r.right() - 12.0 - ICON_12,
                        r.origin.y + (r.size.height - ICON_12) / 2.0,
                        ICON_12,
                        ICON_12,
                    );
                    let tint = colors.on_surface_variant.with_alpha(alpha);
                    if item.expanded {
                        glyph::chevron_up(scene, chev, tint);
                    } else {
                        glyph::chevron_down(scene, chev, tint);
                    }
                }
            }

            // 子项（pane 展开且该项 expanded 时）
            if self.pane_expanded && item.expanded && !item.children.is_empty() {
                let base_y = r.bottom();
                for (j, child) in item.children.iter().enumerate() {
                    let cr = Rect::new(
                        rect.origin.x + nav_sizes::CHILD_INDENT,
                        base_y + j as f32 * NAV_ITEM_H,
                        (self.effective_pane_width(rect) - nav_sizes::CHILD_INDENT).max(0.0),
                        NAV_ITEM_H,
                    );
                    let csel = self.selected.as_deref() == Some([i, j].as_slice());
                    if csel {
                        scene.fill_rect(theme.indication.subtle_tint, cr);
                        scene.fill_rect(colors.primary, indicator_rect(cr));
                    }
                    scene.label(
                        child.label.clone(),
                        Rect::new(cr.origin.x + 16.0, cr.origin.y, cr.size.width - 16.0, cr.size.height),
                        colors.on_surface_variant.with_alpha(pane_p),
                        style.with_v_align(kanesumi_core::TextVAlign::Center),
                        TextAlign::Left,
                    );
                }
            }
        }

        // Footer 项 + 设置项：底部对齐；收起态只显示图标。
        let footer = self.footer_rows(rect);
        let n_footer = self.footer_items.len();
        for (k, fr) in footer.iter().enumerate() {
            let settings = k >= n_footer;
            let selected = self.footer_selected == Some(k);
            if selected {
                scene.fill_rect(theme.indication.subtle_tint, *fr);
                scene.fill_rect(colors.primary, indicator_rect(*fr));
            }
            let mut x = fr.origin.x + 16.0;
            let icon_rect = Rect::new(
                x,
                fr.origin.y + (fr.size.height - 16.0) / 2.0,
                16.0,
                16.0,
            );
            if settings {
                // 临时值：WinUI 用 E713 设置字形；本库 L0 字形集尚无该枚，暂用 ⚙ 文本字形
                //（登记 `CANON_VS_TEMPORARY.md` T81）。
                scene.text(
                    "⚙".to_string(),
                    icon_rect,
                    colors.on_surface_variant,
                    TextStyle::new(16.0, 16.0, FontWeight::Normal),
                    TextAlign::Center,
                );
                x += 16.0 + NAV_ICON_LABEL_GAP;
                if pane_p > 0.0 {
                    scene.label(
                        self.settings_label
                            .clone()
                            .unwrap_or_else(|| kanesumi_i18n::tr("nav-settings")),
                        Rect::new(x, fr.origin.y, (fr.right() - x - 12.0).max(0.0), fr.size.height),
                        colors.on_surface_variant.with_alpha(pane_p),
                        style.with_v_align(kanesumi_core::TextVAlign::Center),
                        TextAlign::Left,
                    );
                }
            } else {
                let item = &self.footer_items[k];
                if let Some(icon) = &item.icon {
                    scene.text(
                        icon.clone(),
                        icon_rect,
                        colors.on_surface_variant,
                        TextStyle::new(16.0, 16.0, FontWeight::Normal),
                        TextAlign::Center,
                    );
                    x += 16.0 + NAV_ICON_LABEL_GAP;
                } else {
                    x += 16.0;
                }
                if pane_p > 0.0 {
                    let fg = if selected {
                        colors.on_surface
                    } else {
                        colors.on_surface_variant
                    };
                    scene.label(
                        item.label.clone(),
                        Rect::new(x, fr.origin.y, (fr.right() - x - 12.0).max(0.0), fr.size.height),
                        fg.with_alpha(pane_p),
                        style.with_v_align(kanesumi_core::TextVAlign::Center),
                        TextAlign::Left,
                    );
                }
            }
        }

        if let Some(ir) = animated_indicator {
            scene.fill_rect(colors.primary, ir);
        }
        scene.pop_clip(); // pane 裁剪
        scene.pop_clip(); // 整体矩形裁剪
    }
}

// ── 元素树接入（参 docs/ELEMENT_TREE.md §Ⅹ E3；模板同 radio_buttons.rs）──────────
//
// **容器**：导航栏（Toggle + 项列表 + Footer）由控件自绘，内容区放**子节点**（App 把页面挂
// 在它下面）。`arrange` 把每个子节点排进 `content_rect(rect)`，`clips_children` 保持 true。
// 点导航项发 `NavigationItemInvoked`；点汉堡键展开 / 收起（Left 模式）。展开 / 收窄动画期间
// 只 `invalidate_arrange`（内容区平移）与 `invalidate_paint`（导航栏随宽度重画），**不**重新
// 量测子树（参 ELEMENT_TREE §Ⅴ.1「动画只动视觉」）。

/// 元素树动作：导航项被选中（点击 / 键盘）。携带顶层项索引（含 header / separator 占位）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavigationItemInvoked(pub usize);

/// 元素树动作：设置项被点击（`IsSettingsVisible`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavigationSettingsInvoked;

/// 元素树动作：返回键被点击。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavigationBackRequested;

/// 元素树动作：子项被选中（两级路径）。顶层项被点仍发 `NavigationItemInvoked`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavigationPathInvoked(pub NavPath);

impl kanesumi_element::Widget for MetroNavigationView {
    /// 容器通常铺满窗口：可用尺寸全要（无界轴归 0 以防非有限矩形）。
    fn measure(
        &mut self,
        _ctx: &mut kanesumi_element::MeasureCtx,
        available: kanesumi_core::Size,
    ) -> kanesumi_core::Size {
        let w = if available.width.is_finite() {
            available.width.max(0.0)
        } else {
            0.0
        };
        let h = if available.height.is_finite() {
            available.height.max(0.0)
        } else {
            0.0
        };
        kanesumi_core::Size::new(w, h)
    }

    fn arrange(&mut self, ctx: &mut kanesumi_element::ArrangeCtx, rect: Rect) {
        // `Auto` 每帧按自身宽度解析档位；跨档复用 pane 展开/收窄动画，不重量测内容。
        self.resolve_auto(rect.size.width);
        if !self.pane.is_steady() {
            // 跨档收窄 / 展开由 arrange 启动，必须登记下一帧，否则自动档位动画永不推进。
            ctx.request_anim_frame();
        }
        self.has_pane_search = self.display_mode().is_left()
            && ctx
                .children()
                .iter()
                .any(|c| ctx.child_props(*c).role == kanesumi_element::LayoutRole::PaneSearch);

        // 内容区随 Pane 宽度变化；PaneSearch 子节点排进 pane 顶部搜索行，其余排进 content_rect。
        let content = self.content_rect(rect);
        let search = self.search_child_rect(rect);
        for c in ctx.children() {
            let role = ctx.child_props(c).role;
            if role == kanesumi_element::LayoutRole::PaneSearch && self.display_mode().is_left() {
                if self.pane_expanded {
                    ctx.measure_child(c, search.size);
                    ctx.arrange_child(c, search);
                } else {
                    // 收起态：子节点不可见、不命中；pane 顶部改画放大镜按钮（见 render）。
                    ctx.measure_child(c, kanesumi_core::Size::new(0.0, 0.0));
                    ctx.arrange_child(c, Rect::new(search.origin.x, search.origin.y, 0.0, 0.0));
                }
                continue;
            }
            // 先按内容区量测：非拉伸对齐的页面要靠期望尺寸定位（未量测 → 期望为 0）。
            ctx.measure_child(c, content.size);
            ctx.arrange_child(c, content);
        }
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        let rect = ctx.rect();
        // 顺手把「路径 → 行矩形」存下来给无障碍快照用（Top 模式量文字需要引擎，见字段注释）。
        self.last_geometry = self.item_geometry(ctx.engine(), rect);
        // 声明本帧重画范围：只报真正变了的那几行 / 指示条，整块才报整块。
        if let Some(d) = self.narrow_damage(ctx.engine(), rect) {
            ctx.damage(d);
        }
        self.last_paint = Some(self.snapshot(ctx.engine(), rect));
        // 正文（项列表 / 页脚）在内容之下，返回 / 汉堡在 `paint_after` 画到内容之上。
        self.render_body(
            ctx.theme(),
            ctx.engine(),
            rect,
            scene,
            kanesumi_canvas::surface_scale(),
        );
    }

    fn paint_after(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        self.render_chrome(
            ctx.theme(),
            ctx.rect(),
            scene,
            kanesumi_canvas::surface_scale(),
        );
    }

    /// 合成项：把导航项（含展开的子项）报成 AT 子项 —— 侧边栏对读屏此前只是一个 Group。
    fn access_items(
        &self,
        rect: Rect,
        _theme: &kanesumi_core::MetroTheme,
    ) -> Vec<kanesumi_element::AccessItem> {
        let mut out = Vec::new();
        // 顶层项与（展开时的）子项；所选路径与项路径比较决定 selected。
        for (path, r) in &self.last_geometry {
            let Some(item) = self.try_item(path) else {
                continue;
            };
            // Header / Separator 不是可选项，不上报成 ListItem。
            if !item.is_selectable() {
                continue;
            }
            let Some(bounds) = r.intersect(rect) else {
                continue;
            };
            let mut ai = kanesumi_element::AccessItem::new(
                kanesumi_element::AccessRole::ListItem,
                item.label.clone(),
                bounds,
            );
            ai.selected = Some(self.selected.as_deref() == Some(path.as_slice()));
            ai.expanded = (!item.children.is_empty()).then_some(item.expanded);
            out.push(ai);
        }
        out
    }

    /// 插树前 / `edit` 改过 Pane 目标（未稳态）→ 请框架登记续帧（k-switch-init）。
    /// `selected` 被外部改也要续帧：指示条动画在 `update` 里起，没有续帧就永远不起。
    fn wants_anim(&self) -> bool {
        !self.pane.is_steady() || self.selected != self.last_selected
    }

    fn update(&mut self, ctx: &mut kanesumi_element::UpdateCtx, dt: f64) {
        // 应用经 `edit` 直接写 `selected`（Gallery 的 `sync_nav` 就是这条路径）：补起指示条
        // 动画并重画。之前只在 `handle_click` 里起动画，应用侧同步的选中于是**原地不动**，
        // 要等下一次别的失效（展开汉堡 / 返回）才刷出来（2026-12-09 用户真机反馈）。
        // 点击 / 键盘路径已自行起动画并同步 `last_selected`，这里只兜外部写字段。
        if self.selected != self.last_selected {
            let old = self.last_selected.as_ref().and_then(|p| p.first().copied());
            self.last_selected = self.selected.clone();
            let new = self
                .selected
                .as_ref()
                .filter(|p| p.len() == 1)
                .and_then(|p| p.first().copied());
            if let (Some(engine), Some(new), true) = (ctx.engine(), new, old.is_some()) {
                self.begin_indicator(engine, ctx.rect(), old, new);
                ctx.invalidate_paint();
            }
        }
        if !self.pane.is_steady() {
            // 统一动画入口：真实时钟推进 + 未稳态自动续帧（参 ELEMENT_TREE §帧调度）。
            ctx.animate(&mut self.pane);
            // 只有 `Left`（常驻 pane 推挤内容）需要逐帧重排；图标栏 / 最小档展开时 pane
            // **覆盖**在内容上，内容矩形不变 —— 逐帧重排整页是汉堡动画卡顿的根因
            // （2026-12-09 用户真机反馈），这里只重画。
            if self.display_mode() == NavigationPaneMode::Left {
                ctx.invalidate_arrange();
            }
            ctx.invalidate_paint();
        }
        if let Some(a) = &mut self.indicator {
            a.elapsed_ms += (dt * 1000.0) as f32;
            if a.elapsed_ms >= INDICATOR_TOTAL_MS as f32 {
                self.indicator = None;
            }
            // 指示条只动视觉：重画即可，不重量测 / 重排。
            ctx.invalidate_paint();
            if self.indicator.is_some() {
                ctx.request_anim_frame();
            }
        }
    }

    fn event(&mut self, ctx: &mut kanesumi_element::EventCtx, event: &kanesumi_element::Event) {
        use kanesumi_element::{Event, PointerButton};
        let rect = ctx.rect();
        match event {
            Event::PointerMove { pos } => {
                // 指针在内容区移动时 `toggle_hovered` 不变，若无条件重画，导航栏这块
                // **整窗**节点每帧都进待绘集合 → 损伤恒为整表面（pf-3 实测悬停 dmg_pct=100%）。
                // 接 Reveal 后项悬停也影响绘制（PointerOver 的 ListLow 底），但只在
                // **项索引变化**时重画；同一项内移动交给每帧 `RevealLight`，不进 Scene。
                let before_toggle = self.toggle_hovered;
                let before_back = self.back_hovered;
                let before_item = self.hovered_item;
                self.hover(rect, *pos);
                if let Some(engine) = ctx.engine() {
                    self.hovered_item = self.item_index_at(engine, rect, *pos);
                }
                if self.toggle_hovered != before_toggle
                    || self.back_hovered != before_back
                    || self.hovered_item != before_item
                {
                    ctx.invalidate_paint();
                }
            }
            Event::PointerLeave => {
                let item = self.hovered_item.take();
                self.pressed_item = None;
                let was_hot = std::mem::take(&mut self.toggle_hovered)
                    | std::mem::take(&mut self.back_hovered)
                    | item.is_some();
                if was_hot {
                    ctx.invalidate_paint();
                }
            }
            Event::PointerDown {
                pos,
                button: PointerButton::Left,
                ..
            } => {
                if let Some(engine) = ctx.engine() {
                    self.pressed_item = self.item_index_at(engine, rect, *pos);
                }
                ctx.invalidate_paint();
            }
            Event::PointerUp {
                pos,
                button: PointerButton::Left,
                ..
            } => {
                self.pressed_item = None;
                // 旧 `handle_click` 需要排版引擎量 Top 模式标签宽；首帧之前引擎为 None。
                let action = match ctx.engine() {
                    Some(engine) => self.handle_click(engine, rect, *pos),
                    None => NavigationAction::None,
                };
                match action {
                    NavigationAction::Select(path) => {
                        if let Some(&i) = path.first() {
                            if path.len() > 1 {
                                ctx.emit(NavigationPathInvoked(NavPath {
                                    top: i,
                                    child: path.get(1).copied(),
                                }));
                            } else {
                                ctx.emit(NavigationItemInvoked(i));
                            }
                        }
                        ctx.invalidate_paint();
                        // 指示条动画是 `update` 里推进的：这里不登记续帧，动画会停在
                        // 起始位置（蓝条不动，要等下一次别的事件才跳过去）——2026-12-09 真机。
                        if self.indicator.is_some() {
                            ctx.request_anim_frame();
                        }
                        ctx.set_handled();
                    }
                    NavigationAction::Expand(i) => {
                        let compact_rail = self.display_mode()
                            == NavigationPaneMode::LeftCompact
                            && !self.pane_expanded;
                        if compact_rail {
                            // 图标栏下：在父项右侧弹子项浮层（菜单弹层基建，点外 / Esc 关闭）。
                            if let Some(engine) = ctx.engine() {
                                let rows = self.top_item_rects(engine, rect);
                                if let Some(row) = rows.get(i) {
                                    let selected_child = self
                                        .selected
                                        .as_deref()
                                        .filter(|p| p.len() == 2 && p[0] == i)
                                        .map(|p| p[1]);
                                    let flyout = NavChildFlyout::new(
                                        i,
                                        &self.items[i],
                                        selected_child,
                                    );
                                    let at = Point::new(
                                        rect.origin.x + self.compact_pane_length,
                                        row.origin.y,
                                    );
                                    let id = ctx.open_popup(
                                        flyout,
                                        kanesumi_element::PopupSpec::default()
                                            .with_anchor(Some(ctx.id()))
                                            .with_at(Some(at))
                                            .with_gap(0.0),
                                    );
                                    ctx.focus_widget(id, false);
                                }
                            }
                        } else {
                            ctx.invalidate_arrange();
                            ctx.invalidate_paint();
                        }
                        ctx.set_handled();
                    }
                    NavigationAction::Back => {
                        ctx.emit(NavigationBackRequested);
                        ctx.set_handled();
                    }
                    NavigationAction::Footer(_) => {
                        ctx.invalidate_paint();
                        ctx.set_handled();
                    }
                    NavigationAction::Settings => {
                        ctx.emit(NavigationSettingsInvoked);
                        ctx.invalidate_paint();
                        ctx.set_handled();
                    }
                    NavigationAction::Toggle => {
                        // 仅左侧模式真正翻转（Top 模式 handle_click 返回 Toggle 但不改状态）。
                        if self.mode.is_left() {
                            ctx.invalidate_arrange();
                            ctx.invalidate_paint();
                            ctx.request_anim_frame();
                        }
                        ctx.set_handled();
                    }
                    NavigationAction::None => {}
                }
            }
            Event::KeyDown { key, .. } => {
                use kanesumi_element::Key;
                let paths = self.visible_paths();
                if paths.is_empty() {
                    return;
                }
                let current = self.selected.clone();
                match key {
                    Key::Down | Key::Up => {
                        let pos = current
                            .as_ref()
                            .and_then(|c| paths.iter().position(|p| p == c));
                        let next = match (key, pos) {
                            (Key::Down, Some(i)) => (i + 1).min(paths.len() - 1),
                            (Key::Down, None) => 0,
                            (Key::Up, Some(i)) => i.saturating_sub(1),
                            (Key::Up, None) => paths.len() - 1,
                            _ => return,
                        };
                        if let Some(path) = paths.get(next).cloned() {
                            if current.as_deref() != Some(path.as_slice()) {
                                let old_top =
                                    current.as_ref().and_then(|p| p.first()).copied();
                                self.selected = Some(path.clone());
                                self.footer_selected = None;
                                if path.len() == 1 {
                                    if let Some(engine) = ctx.engine() {
                                        self.begin_indicator(engine, rect, old_top, path[0]);
                                    }
                                    ctx.emit(NavigationItemInvoked(path[0]));
                                } else {
                                    self.indicator = None;
                                    ctx.emit(NavigationPathInvoked(NavPath {
                                        top: path[0],
                                        child: Some(path[1]),
                                    }));
                                }
                                self.last_selected = self.selected.clone();
                                ctx.invalidate_paint();
                            }
                        }
                        ctx.set_handled();
                    }
                    Key::Right => {
                        if let Some(p) = current.as_ref() {
                            if p.len() == 1
                                && self
                                    .items
                                    .get(p[0])
                                    .is_some_and(|it| !it.children.is_empty() && !it.expanded)
                            {
                                if let Some(item) = self.items.get_mut(p[0]) {
                                    item.expanded = true;
                                }
                                self.indicator = None;
                                ctx.invalidate_arrange();
                                ctx.invalidate_paint();
                            }
                        }
                        ctx.set_handled();
                    }
                    Key::Left => {
                        if let Some(p) = current.as_ref() {
                            if p.len() == 2 {
                                // 子项 → 跳回父项（父项保持展开）。
                                self.selected = Some(vec![p[0]]);
                                self.indicator = None;
                                ctx.emit(NavigationItemInvoked(p[0]));
                                ctx.invalidate_paint();
                            } else if self.items.get(p[0]).is_some_and(|it| it.expanded) {
                                if let Some(item) = self.items.get_mut(p[0]) {
                                    item.expanded = false;
                                }
                                self.indicator = None;
                                ctx.invalidate_arrange();
                                ctx.invalidate_paint();
                            }
                        }
                        ctx.set_handled();
                    }
                    Key::Enter | Key::Space => {
                        if let Some(p) = current.as_ref() {
                            if p.len() == 2 {
                                ctx.emit(NavigationPathInvoked(NavPath {
                                    top: p[0],
                                    child: Some(p[1]),
                                }));
                            } else if self
                                .items
                                .get(p[0])
                                .is_some_and(|it| !it.children.is_empty())
                            {
                                if let Some(item) = self.items.get_mut(p[0]) {
                                    item.expanded = !item.expanded;
                                }
                                self.indicator = None;
                                ctx.invalidate_arrange();
                                ctx.invalidate_paint();
                            } else {
                                ctx.emit(NavigationItemInvoked(p[0]));
                            }
                        }
                        ctx.set_handled();
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    /// 导航栏只按 `toggle_hovered` / `selected` 自绘，不读 `ctx.state` 的悬停 / 按下位
    /// （`event` 里也已改成只在 Toggle 悬停态**变化**时重画）。缺省实现跟着 `focusable`
    /// 为真，会让这块**整窗**容器在指针进出时重画 → 悬停损伤扩成整表面（pf-3 实测）。
    /// 点击不依赖本方法：按下目标由命中节点决定，`PointerUp` 照样投到导航栏。
    fn has_visual_states(&self) -> bool {
        false
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        Some(kanesumi_element::AccessInfo::new(kanesumi_element::AccessRole::Group, if self.header.trim().is_empty() {
                String::from("导航")
            } else {
                self.header.clone()
            }, self
                .selected
                .as_ref()
                .and_then(|p| p.first())
                .and_then(|i| self.items.get(*i))
                .map(|item| item.label.clone()), None))
    }
}

/// Compact 图标栏下父项的子项浮层。
///
/// 复用 `MetroDropdownMenu` 的面板、悬停与键盘移动；选中子项时发 `NavigationPathInvoked`
/// 并关闭自身。不走 `MenuInvoked`，因为导航不需要「菜单 owner 分派」那套语义。
struct NavChildFlyout {
    parent: usize,
    menu: crate::dropdown_menu::MetroDropdownMenu,
}

impl NavChildFlyout {
    fn new(parent: usize, item: &NavigationViewItem, selected_child: Option<usize>) -> Self {
        let items = item
            .children
            .iter()
            .enumerate()
            .map(|(j, child)| {
                let mut entry = crate::dropdown_menu::MenuItem::new(child.label.clone());
                entry.checked = selected_child == Some(j);
                entry
            })
            .collect();
        Self {
            parent,
            menu: crate::dropdown_menu::MetroDropdownMenu::new(items),
        }
    }
}

impl kanesumi_element::Widget for NavChildFlyout {
    fn measure(
        &mut self,
        ctx: &mut kanesumi_element::MeasureCtx,
        available: kanesumi_core::Size,
    ) -> kanesumi_core::Size {
        kanesumi_element::Widget::measure(&mut self.menu, ctx, available)
    }

    fn arrange(&mut self, ctx: &mut kanesumi_element::ArrangeCtx, rect: Rect) {
        kanesumi_element::Widget::arrange(&mut self.menu, ctx, rect)
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        kanesumi_element::Widget::paint(&mut self.menu, ctx, scene)
    }

    fn update(&mut self, ctx: &mut kanesumi_element::UpdateCtx, dt: f64) {
        kanesumi_element::Widget::update(&mut self.menu, ctx, dt)
    }

    fn focusable(&self) -> bool {
        true
    }

    fn focus_visual(&self) -> bool {
        true
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        kanesumi_element::Widget::accessibility(&self.menu)
    }

    fn event(&mut self, ctx: &mut kanesumi_element::EventCtx, event: &kanesumi_element::Event) {
        use kanesumi_element::{Event, Key, PointerButton};
        match event {
            Event::PointerUp {
                pos,
                button: PointerButton::Left,
                ..
            } => {
                if let Some(i) = self.menu.item_at(*pos) {
                    ctx.emit(NavigationPathInvoked(NavPath {
                        top: self.parent,
                        child: Some(i),
                    }));
                    ctx.close_popup(ctx.id());
                }
                ctx.set_handled();
            }
            Event::KeyDown {
                key: Key::Enter | Key::Space,
                ..
            } => {
                if let Some(path) = self.menu.hovered_path() {
                    ctx.emit(NavigationPathInvoked(NavPath {
                        top: self.parent,
                        child: Some(path.index),
                    }));
                    ctx.close_popup(ctx.id());
                }
                ctx.set_handled();
            }
            _ => kanesumi_element::Widget::event(&mut self.menu, ctx, event),
        }
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;

    #[test]
    fn start_aligned_page_gets_its_desired_size() {
        // 回归：arrange 前未量测子节点 → 非拉伸页面期望尺寸为 0（看不见）。
        let mut h = TestHarness::new(800.0, 600.0);
        let nav = h.tree.insert(
            h.root(),
            MetroNavigationView::new(vec![NavigationViewItem::new("一")]),
        );
        let page = h.tree.insert_with(
            nav,
            Label::new("页面内容"),
            LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start),
        );
        h.frame();
        let r = h.rect(page);
        assert!(
            r.size.width > 0.0 && r.size.height > 0.0,
            "页面应有内容尺寸 {r:?}"
        );
        let content = h
            .tree
            .get::<MetroNavigationView>(nav)
            .unwrap()
            .content_rect(h.rect(nav));
        assert_eq!(
            (r.origin.x, r.origin.y),
            (content.origin.x, content.origin.y)
        );
    }
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::widgets::Label;
    use kanesumi_element::{Align, Insets, LayoutProps, WidgetId};

    fn harness(width: f32, height: f32) -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(width, height);
        // 这些用例验的是 Left 模式的既有语义；默认模式改 Auto 后 800 宽会解析成
        // LeftCompact（内容不随展开移动），故夹具显式钉住 Left。断言未改。
        let nav = MetroNavigationView {
            mode: NavigationPaneMode::Left,
            ..MetroNavigationView::new(vec![
                NavigationViewItem::with_icon("设置", "⚙"),
                NavigationViewItem::with_icon("外观", "◐"),
                NavigationViewItem::new("关于"),
            ])
        };
        let id = h.tree.insert_with(
            h.root(),
            nav,
            LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start),
        );
        h.frame();
        (h, id)
    }

    #[test]
    fn label_child_fills_content_rect() {
        let (mut h, id) = harness(800.0, 600.0);
        // 本测试验的是**容器**：子节点铺进 content_rect。de-a1 起 Label 竖向默认 Center
        // （参 DEFAULT_ELEGANCE_PLAN §二），要验「铺满」就得显式声明本地值 Stretch ——
        // 断言不变，只是把夹具原先隐含依赖的旧默认显式写出来。
        let label = h.tree.insert_with(
            id,
            Label::new("页面内容"),
            LayoutProps::default().with_v_align(Align::Stretch),
        );
        h.frame();
        let cr = h
            .tree
            .get::<MetroNavigationView>(id)
            .unwrap()
            .content_rect(h.rect(id));
        assert_eq!(h.rect(label), cr, "子节点应铺满 content_rect");
    }

    #[test]
    fn toggle_moves_child_but_keeps_it_inside() {
        let (mut h, id) = harness(800.0, 600.0);
        let label = h.tree.insert(id, Label::new("页面内容"));
        h.frame();
        let before = h.rect(label);
        let tr = h
            .tree
            .get::<MetroNavigationView>(id)
            .unwrap()
            .toggle_rect(h.rect(id));
        h.click_at(tr.center());
        h.settle();
        let after = h.rect(label);
        assert_ne!(before, after, "收起 Pane 后内容区应随之变化");
        assert!(after.size.width > before.size.width, "Pane 收窄后内容区变宽");
        let nr = h.rect(id);
        assert!(
            after.origin.x >= nr.origin.x && after.right() <= nr.right(),
            "子节点始终在 NavigationView 内：{after:?} ⊄ {nr:?}"
        );
        h.assert_contained();
    }

    #[test]
    fn click_item_invokes_with_index() {
        let (mut h, id) = harness(800.0, 600.0);
        let r = h.rect(id);
        let items = h
            .tree
            .get::<MetroNavigationView>(id)
            .unwrap()
            .top_item_rects(&h.engine, r);
        h.click_at(items[1].center());
        assert_eq!(
            h.take::<NavigationItemInvoked>(),
            vec![(id, NavigationItemInvoked(1))]
        );
        assert_eq!(
            h.tree.get::<MetroNavigationView>(id).unwrap().selected,
            Some(vec![1])
        );
    }

    /// 回归：内容区铺满后压在左侧类目上时，点类目被内容（会吞指针的控件）截走。
    /// 修好后内容从 pane 右起算，类目中心的点先命中导航控件本身。
    #[test]
    fn content_child_does_not_steal_category_clicks() {
        let (mut h, id) = harness(800.0, 600.0);
        // 内容子节点用一个会吞 PointerUp 的按钮铺满，模拟「滚动容器截走点击」。
        let content = h.tree.insert(id, crate::MetroButton::new("页面内容"));
        h.frame();
        let nr = h.rect(id);
        let items = h
            .tree
            .get::<MetroNavigationView>(id)
            .unwrap()
            .top_item_rects(&h.engine, nr);
        assert!(
            !h.rect(content).contains(items[1].center()),
            "内容子节点不应覆盖类目中心 {:?}",
            h.rect(content)
        );
        h.click_at(items[1].center());
        assert_eq!(
            h.take::<NavigationItemInvoked>(),
            vec![(id, NavigationItemInvoked(1))],
            "点类目应选中而非命中内容"
        );
        h.settle();
    }

    #[test]
    fn sizes_and_passes_insurance_checks() {
        let (h, id) = harness(800.0, 600.0);
        assert_eq!(h.rect(id).size.width, 800.0);
        assert_eq!(h.rect(id).size.height, 600.0);
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, Insets::ZERO);
    }

    #[test]
    fn squeezed_with_child_still_passes_insurance_checks() {
        let (mut h, id) = harness(200.0, 150.0);
        let _label = h.tree.insert(id, Label::new("内容"));
        h.frame();
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, Insets::ZERO);
    }

    #[test]
    fn disabled_ignores_input() {
        let (mut h, id) = harness(800.0, 600.0);
        h.tree.set_enabled(id, false);
        h.frame();
        let r = h.rect(id);
        let items = h
            .tree
            .get::<MetroNavigationView>(id)
            .unwrap()
            .top_item_rects(&h.engine, r);
        h.click_at(items[1].center());
        assert!(h.take::<NavigationItemInvoked>().is_empty());
    }

    // ── 无障碍合成项（侧边栏导航项）────────────────────────────────────────

    #[test]
    fn access_items_report_nav_items() {
        let (h, id) = harness(800.0, 600.0);
        let snap = h.access_snapshot();
        let node = snap.find(id).expect("导航视图在快照内");
        let names: Vec<&str> = node.items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, vec!["设置", "外观", "关于"], "三个导航项各报一条");
        assert!(
            node.items
                .iter()
                .all(|i| i.role == kanesumi_element::AccessRole::ListItem),
            "导航项角色 = ListItem"
        );
        h.assert_access_contract();
    }

    #[test]
    fn access_items_follow_selection_and_pane_state() {
        let (mut h, id) = harness(800.0, 600.0);
        h.take::<NavigationItemInvoked>();
        h.tree
            .edit::<MetroNavigationView, _>(id, |v, _| v.selected = Some(vec![1]));
        h.frame();
        let snap = h.access_snapshot();
        let node = snap.find(id).expect("导航视图在快照内");
        let selected: Vec<&str> = node
            .items
            .iter()
            .filter(|i| i.selected == Some(true))
            .map(|i| i.name.as_str())
            .collect();
        assert_eq!(selected, vec!["外观"], "选中项带 selected");
        h.assert_access_contract();
    }

    #[test]
    fn access_items_include_children_when_pane_expanded() {
        let mut h = TestHarness::new(800.0, 600.0);
        // 本测试验的是展开态子项上报；默认 Auto 在 800 宽解析为 LeftCompact（收起），
        // 故夹具显式钉 Left。断言未改。
        let nav = h.tree.insert(
            h.root(),
            MetroNavigationView {
                mode: NavigationPaneMode::Left,
                ..MetroNavigationView::new(vec![
                NavigationViewItem {
                    kind: NavigationItemKind::Item,
                    label: "文档".into(),
                    icon: None,
                    icon_image: None,
                    children: vec![
                        NavigationViewItem::new("项目"),
                        NavigationViewItem::new("报告"),
                    ],
                    expanded: true,
                    symbol: None,
                },
                NavigationViewItem::new("图片"),
            ])
            },
        );
        h.frame();
        let snap = h.access_snapshot();
        let node = snap.find(nav).expect("导航视图在快照内");
        let names: Vec<&str> = node.items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, vec!["文档", "项目", "报告", "图片"], "展开时子项也上报");
        assert_eq!(node.items[0].expanded, Some(true));
        h.assert_access_contract();

        // 收起 Pane → 子项不再上报。
        h.tree
            .edit::<MetroNavigationView, _>(nav, |v, _| v.set_pane_expanded(false));
        h.frame();
        let snap = h.access_snapshot();
        let node = snap.find(nav).expect("导航视图在快照内");
        let names: Vec<&str> = node.items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, vec!["文档", "图片"], "收窄后子项不再上报");
        h.assert_access_contract();
    }

    // ── de-a3：Auto 三档 / ItemHeader / Separator / PaneSearch / Settings ──────────

    /// `Auto` 在 1200 / 800 / 500 宽分别解析为 Left 展开 / LeftCompact 收起 / LeftMinimal 收起，
    /// 内容区左缘 = 推挤宽 + Header Margin（de-a3 任务书·测试 1）。
    #[test]
    fn auto_resolves_three_tiers_by_width() {
        let cases = [
            (1200.0, NavigationPaneMode::Left, 320.0, true),
            (800.0, NavigationPaneMode::LeftCompact, 48.0, false),
            (500.0, NavigationPaneMode::LeftMinimal, 0.0, false),
        ];
        for (width, mode, push, expanded) in cases {
            let mut h = TestHarness::new(width, 600.0);
            let nav = h.tree.insert(
                h.root(),
                MetroNavigationView::new(vec![NavigationViewItem::new("一")]),
            );
            h.frame();
            let v = h.tree.get::<MetroNavigationView>(nav).unwrap();
            assert_eq!(v.display_mode(), mode, "宽 {width} 应解析为 {mode:?}");
            assert_eq!(v.pane_expanded, expanded, "宽 {width} 展开态");
            let cr = v.content_rect(h.rect(nav));
            assert_eq!(
                cr.origin.x,
                push + NAV_HEADER_MARGIN.0,
                "宽 {width} 内容区左缘 = 推挤宽 + Header Margin"
            );
        }
    }

    /// 跨档（1200→800）要真的跑 pane 动画并收口到 48：回归 arrange 内启动的动画
    /// 必须登记下一帧（`ArrangeCtx::request_anim_frame`），否则目标设了却永不推进。
    #[test]
    fn auto_crossing_tier_animates_then_settles() {
        let mut h = TestHarness::new(1200.0, 600.0);
        let nav = h.tree.insert(
            h.root(),
            MetroNavigationView::new(vec![NavigationViewItem::new("一")]),
        );
        h.frame();
        h.resize(800.0, 600.0);
        h.frame();
        {
            let v = h.tree.get::<MetroNavigationView>(nav).unwrap();
            assert_eq!(v.display_mode(), NavigationPaneMode::LeftCompact);
            assert!(v.is_animating(), "跨档应启动 pane 展开/收窄动画");
        }
        h.settle();
        let v = h.tree.get::<MetroNavigationView>(nav).unwrap();
        assert!(!v.is_animating(), "动画应收口");
        assert_eq!(v.pane_progress(), 0.0, "LeftCompact 收起到图标栏");
        assert_eq!(
            v.content_rect(h.rect(nav)).origin.x,
            NAV_PANE_COMPACT + NAV_HEADER_MARGIN.0
        );
    }

    /// Header / Separator 不可选：点击不发 `NavigationItemInvoked`，Down 键直接跳过它们。
    #[test]
    fn header_and_separator_are_not_selectable() {
        let mut h = TestHarness::new(800.0, 600.0);
        let nav = h.tree.insert(
            h.root(),
            MetroNavigationView {
                mode: NavigationPaneMode::Left,
                ..MetroNavigationView::new(vec![
                    NavigationViewItem::new("甲"),
                    NavigationViewItem::header("分组"),
                    NavigationViewItem::new("乙"),
                    NavigationViewItem::separator(),
                    NavigationViewItem::new("丙"),
                ])
            },
        );
        h.frame();
        let rects = h
            .tree
            .get::<MetroNavigationView>(nav)
            .unwrap()
            .top_item_rects(&h.engine, h.rect(nav));
        h.take::<NavigationItemInvoked>();
        h.click_at(rects[1].center());
        assert!(h.take::<NavigationItemInvoked>().is_empty(), "点 header 不选中");
        h.click_at(rects[3].center());
        assert!(
            h.take::<NavigationItemInvoked>().is_empty(),
            "点 separator 不选中"
        );

        h.tab();
        assert_eq!(h.tree.focused(), Some(nav));
        h.click_at(rects[0].center());
        assert_eq!(
            h.take::<NavigationItemInvoked>(),
            vec![(nav, NavigationItemInvoked(0))]
        );
        h.key(kanesumi_element::Key::Down);
        assert_eq!(
            h.take::<NavigationItemInvoked>(),
            vec![(nav, NavigationItemInvoked(2))],
            "Down 从甲直达乙（跳过 header）"
        );
        h.key(kanesumi_element::Key::Down);
        assert_eq!(
            h.take::<NavigationItemInvoked>(),
            vec![(nav, NavigationItemInvoked(4))],
            "再 Down 直达丙（跳过 separator）"
        );
    }

    /// PaneSearch 槽：展开时排进 pane 顶部、宽不超过 OpenPaneLength；收起时零宽不命中，
    /// pane 顶部改画放大镜，点它展开。
    #[test]
    fn pane_search_sits_in_pane_and_hides_when_collapsed() {
        use kanesumi_element::LayoutRole;

        let mut h = TestHarness::new(1200.0, 600.0);
        let nav = h.tree.insert(
            h.root(),
            MetroNavigationView::new(vec![NavigationViewItem::new("一")]),
        );
        let search = h.tree.insert_with(
            nav,
            crate::MetroAutoSuggestBox::new(),
            LayoutProps::default().in_role(LayoutRole::PaneSearch),
        );
        h.frame();
        let sr = h.rect(search);
        let nr = h.rect(nav);
        assert!(sr.size.width > 0.0, "展开时应占宽：{sr:?}");
        assert!(
            sr.size.width <= NAV_PANE_EXPANDED,
            "搜索框宽 {} 不应超过 open_pane_length",
            sr.size.width
        );
        assert!(
            sr.origin.x >= nr.origin.x && sr.right() <= nr.origin.x + NAV_PANE_EXPANDED,
            "搜索框应落在 pane 内：{sr:?}"
        );
        assert_eq!(sr.origin.y, nr.origin.y + NAV_TOGGLE, "搜索行在汉堡键下");

        // 800 宽 → LeftCompact 收起：搜索框零宽，点同一位置命中放大镜并展开 pane。
        let mut h = TestHarness::new(800.0, 600.0);
        let nav = h.tree.insert(
            h.root(),
            MetroNavigationView::new(vec![NavigationViewItem::new("一")]),
        );
        let search = h.tree.insert_with(
            nav,
            crate::MetroAutoSuggestBox::new(),
            LayoutProps::default().in_role(LayoutRole::PaneSearch),
        );
        h.frame();
        assert_eq!(h.rect(search).size.width, 0.0, "收起态搜索框不可见");
        let nr = h.rect(nav);
        h.click_at(kanesumi_core::Point::new(
            nr.origin.x + 24.0,
            nr.origin.y + NAV_TOGGLE + 20.0,
        ));
        h.settle();
        let v = h.tree.get::<MetroNavigationView>(nav).unwrap();
        assert!(v.pane_expanded, "点放大镜应展开 pane");
        assert!(h.rect(search).size.width > 0.0, "展开后搜索框恢复");
    }

    // ── de-a3b：层级项 / 返回键 / Symbol ─────────────────────────────────────────

    fn parent_children_nav() -> MetroNavigationView {
        MetroNavigationView::new(vec![
            NavigationViewItem::new("前"),
            NavigationViewItem {
                kind: NavigationItemKind::Item,
                label: "父".into(),
                icon: None,
                icon_image: None,
                children: vec![
                    NavigationViewItem::new("子0"),
                    NavigationViewItem::new("子1"),
                ],
                expanded: false,
                symbol: None,
            },
            NavigationViewItem::new("后"),
        ])
        .with_mode(NavigationPaneMode::Left)
    }

    fn insert_nav(h: &mut TestHarness, nav: MetroNavigationView) -> WidgetId {
        h.tree.insert_with(
            h.root(),
            nav,
            LayoutProps::default()
                .with_h_align(Align::Start)
                .with_v_align(Align::Start),
        )
    }

    /// 子项未展开时不占行；展开后 y 依次 +40、x 缩进 31。
    #[test]
    fn children_hidden_until_expanded() {
        let mut h = TestHarness::new(800.0, 600.0);
        let nav = insert_nav(&mut h, parent_children_nav());
        h.frame();
        let rects = h
            .tree
            .get::<MetroNavigationView>(nav)
            .unwrap()
            .top_item_rects(&h.engine, h.rect(nav));
        assert_eq!(
            rects[2].origin.y,
            rects[1].origin.y + NAV_ITEM_H,
            "未展开时子项不占行"
        );

        h.tree
            .edit::<MetroNavigationView, _>(nav, |v, _| v.items[1].expanded = true);
        h.frame();
        let v = h.tree.get::<MetroNavigationView>(nav).unwrap();
        let rows = v.item_geometry(&h.engine, h.rect(nav));
        assert_eq!(rows.len(), 5, "父 + 2 子 + 前/后");
        let parent = rows[1].1;
        assert_eq!(rows[2].0, vec![1, 0]);
        assert_eq!(rows[2].1.origin.x, parent.origin.x + 31.0, "子项缩进 31");
        assert_eq!(rows[2].1.origin.y, parent.origin.y + NAV_ITEM_H);
        assert_eq!(rows[3].1.origin.y, rows[2].1.origin.y + NAV_ITEM_H);
        assert_eq!(rows[4].1.origin.y, rows[3].1.origin.y + NAV_ITEM_H);
    }

    /// 点父项只展开 / 收起，不改选中、不发 `NavigationItemInvoked`。
    #[test]
    fn click_parent_toggles_expand_not_selection() {
        let mut h = TestHarness::new(800.0, 600.0);
        let nav = insert_nav(&mut h, parent_children_nav());
        h.frame();
        let row = h
            .tree
            .get::<MetroNavigationView>(nav)
            .unwrap()
            .top_item_rects(&h.engine, h.rect(nav))[1];
        h.take::<NavigationItemInvoked>();
        h.click_at(row.center());
        assert!(h.take::<NavigationItemInvoked>().is_empty());
        {
            let v = h.tree.get::<MetroNavigationView>(nav).unwrap();
            assert!(v.items[1].expanded, "点父项应展开");
            assert!(v.selected.is_none(), "展开不改选中");
        }
        h.click_at(row.center());
        let v = h.tree.get::<MetroNavigationView>(nav).unwrap();
        assert!(!v.items[1].expanded, "再点收起");
    }

    /// 点子项发 `NavigationPathInvoked`，不发 `NavigationItemInvoked`，并选中该路径。
    #[test]
    fn child_invoke_emits_path() {
        let mut h = TestHarness::new(800.0, 600.0);
        let nav = insert_nav(&mut h, parent_children_nav());
        h.frame();
        let parent_row = h
            .tree
            .get::<MetroNavigationView>(nav)
            .unwrap()
            .top_item_rects(&h.engine, h.rect(nav))[1];
        h.click_at(parent_row.center());
        h.take::<NavigationItemInvoked>();
        let child_row = h
            .tree
            .get::<MetroNavigationView>(nav)
            .unwrap()
            .item_geometry(&h.engine, h.rect(nav))
            .into_iter()
            .find(|(p, _)| p == &vec![1, 0])
            .map(|(_, r)| r)
            .expect("子项行");
        h.click_at(child_row.center());
        assert_eq!(
            h.take::<NavigationPathInvoked>(),
            vec![(nav, NavigationPathInvoked(NavPath { top: 1, child: Some(0) }))]
        );
        assert!(h.take::<NavigationItemInvoked>().is_empty());
        assert_eq!(
            h.tree.get::<MetroNavigationView>(nav).unwrap().selected,
            Some(vec![1, 0])
        );
    }

    /// 子项选中后收起父项：指示条回落到父项行。
    #[test]
    fn indicator_moves_to_parent_when_collapsed() {
        let mut h = TestHarness::new(800.0, 600.0);
        let nav = insert_nav(&mut h, parent_children_nav());
        h.frame();
        let parent_row = h
            .tree
            .get::<MetroNavigationView>(nav)
            .unwrap()
            .top_item_rects(&h.engine, h.rect(nav))[1];
        h.click_at(parent_row.center());
        let child_row = h
            .tree
            .get::<MetroNavigationView>(nav)
            .unwrap()
            .item_geometry(&h.engine, h.rect(nav))
            .into_iter()
            .find(|(p, _)| p == &vec![1, 0])
            .map(|(_, r)| r)
            .unwrap();
        h.click_at(child_row.center());
        {
            let v = h.tree.get::<MetroNavigationView>(nav).unwrap();
            let ir = v.indicator_rect_for(&h.engine, h.rect(nav)).expect("子项指示条");
            assert!(
                (ir.center().y - child_row.center().y).abs() < 0.01,
                "展开时指示条在子项行：{ir:?} vs {child_row:?}"
            );
        }
        h.click_at(parent_row.center());
        {
            let v = h.tree.get::<MetroNavigationView>(nav).unwrap();
            let ir = v.indicator_rect_for(&h.engine, h.rect(nav)).expect("父项指示条");
            assert!(
                ir.origin.y >= parent_row.origin.y && ir.bottom() <= parent_row.bottom(),
                "收起后指示条落在父项行：{ir:?} ⊄ {parent_row:?}"
            );
        }
    }

    /// Compact 图标栏下点有子项的父项：弹子项浮层，点子项发路径动作。
    #[test]
    fn compact_parent_opens_flyout() {
        let mut h = TestHarness::new(800.0, 600.0);
        let mut nav_widget = parent_children_nav();
        nav_widget.mode = NavigationPaneMode::Auto;
        let nav = insert_nav(&mut h, nav_widget);
        h.frame();
        assert_eq!(
            h.tree.get::<MetroNavigationView>(nav).unwrap().display_mode(),
            NavigationPaneMode::LeftCompact
        );
        let row = h
            .tree
            .get::<MetroNavigationView>(nav)
            .unwrap()
            .top_item_rects(&h.engine, h.rect(nav))[1];
        h.click_at(row.center());
        h.frame();
        let popup = h.tree.popups().next().expect("应弹出子项浮层");
        let extent = h.tree.popup_extent(popup).expect("浮层范围");
        h.click_at(Point::new(extent.origin.x + 16.0, extent.origin.y + 16.0));
        assert_eq!(
            h.take::<NavigationPathInvoked>(),
            vec![(popup, NavigationPathInvoked(NavPath { top: 1, child: Some(0) }))]
        );
    }

    /// 返回键可用：点击发 `NavigationBackRequested`；汉堡键下移一行。
    #[test]
    fn back_button_emits_request() {
        let mut h = TestHarness::new(800.0, 600.0);
        let nav = insert_nav(
            &mut h,
            MetroNavigationView::new(vec![NavigationViewItem::new("一")])
                .with_mode(NavigationPaneMode::Left)
                .with_back_button(true),
        );
        h.frame();
        let v = h.tree.get::<MetroNavigationView>(nav).unwrap();
        let nr = h.rect(nav);
        let back = v.back_rect(nr).expect("返回键应显示");
        assert_eq!(v.toggle_rect(nr).origin.y, NAV_TOGGLE, "汉堡键在返回键下方");
        h.click_at(back.center());
        assert_eq!(h.take::<NavigationBackRequested>().len(), 1);
    }

    /// 窄档（LeftMinimal）：返回键与汉堡键左右并排、同一行；pane 宽 0 不会溢出。
    /// 宽 / 中档仍上下排（见上一测试）。
    #[test]
    fn minimal_back_and_toggle_are_side_by_side() {
        let mut h = TestHarness::new(400.0, 600.0);
        let nav = insert_nav(
            &mut h,
            MetroNavigationView::new(vec![NavigationViewItem::new("一")])
                .with_mode(NavigationPaneMode::LeftMinimal)
                .with_back_button(true),
        );
        h.frame();
        let v = h.tree.get::<MetroNavigationView>(nav).unwrap();
        let nr = h.rect(nav);
        let back = v.back_rect(nr).expect("窄档应显示返回键");
        let toggle = v.toggle_rect(nr);
        assert_eq!(back.origin.x, nr.origin.x, "返回键在左");
        assert_eq!(toggle.origin.x, nr.origin.x + NAV_TOGGLE, "汉堡在返回键右侧");
        assert_eq!(back.origin.y, toggle.origin.y, "两者同一行");
        assert_eq!(v.back_row(), 0.0, "并排不占额外行高");
    }

    /// 返回键禁用：GrayText 视觉、不命中。
    #[test]
    fn back_button_disabled_not_hit() {
        let mut h = TestHarness::new(800.0, 600.0);
        let nav = insert_nav(
            &mut h,
            MetroNavigationView::new(vec![NavigationViewItem::new("一")])
                .with_mode(NavigationPaneMode::Left)
                .with_back_button(true),
        );
        let back = h
            .tree
            .get::<MetroNavigationView>(nav)
            .unwrap()
            .back_rect(h.rect(nav))
            .unwrap();
        h.tree
            .edit::<MetroNavigationView, _>(nav, |v, _| v.set_back_enabled(false));
        h.frame();
        h.click_at(back.center());
        assert!(h.take::<NavigationBackRequested>().is_empty());
    }

    /// 键盘：Right 展开父项、Down 进子项、Left 回父项、再 Left 收起。
    #[test]
    fn keyboard_right_expands_left_collapses() {
        let mut h = TestHarness::new(800.0, 600.0);
        let nav = insert_nav(&mut h, parent_children_nav());
        h.frame();
        h.tab();
        assert_eq!(h.tree.focused(), Some(nav));
        h.take::<NavigationItemInvoked>();
        h.key(kanesumi_element::Key::Down); // 选中「前」
        h.key(kanesumi_element::Key::Down); // 选中「父」
        h.key(kanesumi_element::Key::Right);
        assert!(
            h.tree.get::<MetroNavigationView>(nav).unwrap().items[1].expanded,
            "Right 应展开父项"
        );
        h.key(kanesumi_element::Key::Down);
        assert_eq!(
            h.tree.get::<MetroNavigationView>(nav).unwrap().selected,
            Some(vec![1, 0]),
            "Down 应进入子项"
        );
        h.key(kanesumi_element::Key::Left);
        assert_eq!(
            h.tree.get::<MetroNavigationView>(nav).unwrap().selected,
            Some(vec![1]),
            "Left 应跳回父项"
        );
        h.key(kanesumi_element::Key::Left);
        assert!(
            !h.tree.get::<MetroNavigationView>(nav).unwrap().items[1].expanded,
            "再 Left 应收起父项"
        );
    }

    /// `IsSettingsVisible`：footer 末尾出现设置项，点它发 `NavigationSettingsInvoked`。
    #[test]
    fn settings_item_at_footer_emits_action() {
        let (mut h, id) = harness(800.0, 600.0);
        h.frame();
        let nr = h.rect(id);
        let sr = h
            .tree
            .get::<MetroNavigationView>(id)
            .unwrap()
            .settings_rect(nr)
            .expect("默认 settings_visible = true");
        assert_eq!(
            sr.bottom(),
            nr.bottom() - NAV_FOOTER_PAD_BOTTOM,
            "设置项贴 footer 底"
        );
        h.click_at(sr.center());
        assert_eq!(
            h.take::<NavigationSettingsInvoked>().len(),
            1,
            "点设置项应发 NavigationSettingsInvoked"
        );
        assert_eq!(
            h.tree.get::<MetroNavigationView>(id).unwrap().footer_selected,
            Some(0),
            "设置项记为 footer 选中"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_render::CpuRenderer;
    use kanesumi_render::glyph_layout::TextRenderTuning;

    fn find_engine() -> Option<TextEngine> {
        if let Ok(p) = std::env::var("KANESUMI_TEST_FONT") {
            if let Ok(e) = TextEngine::load(p) {
                return Some(e);
            }
        }
        for p in [
            "C:/Windows/Fonts/segoeui.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ] {
            if let Ok(e) = TextEngine::load(p) {
                return Some(e);
            }
        }
        None
    }

    fn nav() -> MetroNavigationView {
        MetroNavigationView::new(vec![
            NavigationViewItem::with_icon("设置", "⚙"),
            NavigationViewItem::with_icon("外观", "◐"),
            NavigationViewItem::new("关于"),
        ])
    }

    fn area() -> Rect {
        Rect::new(0.0, 0.0, 800.0, 600.0)
    }

    /// G-67：导航条目属正文类，字重必须跟随正文令牌，不得再写死 Normal 绕过令牌。
    #[test]
    fn item_style_uses_body_weight_token() {
        let item = MetroNavigationView::item_style();
        assert_eq!(item.weight, MetroTypography::metro().body.weight);
        assert_eq!(item.weight, kanesumi_core::typography::body_weight());
        // 字号 / 行高保持原值，本任务不改布局。
        assert_eq!(item.size, 14.0);
        assert_eq!(item.line_height, 20.0);
    }

    #[test]
    fn pane_widths() {
        let n = nav();
        assert_eq!(n.pane_width(), NAV_PANE_EXPANDED);
        let compact = MetroNavigationView {
            pane_expanded: false,
            ..nav()
        };
        // pane_expanded 仅为逻辑目标；宽度由 pane 动画进度决定（未推进 = 仍展开）。
        assert_eq!(compact.pane_width(), NAV_PANE_EXPANDED);
    }

    /// V36：`with_mode` 必须同步 pane 展开态 —— 否则 LeftCompact 初始仍是 320 宽的
    /// 展开 pane（覆盖内容），直到调用方手动 `set_pane_expanded(false)`。
    #[test]
    fn with_mode_syncs_pane_expansion() {
        let compact = nav().with_mode(NavigationPaneMode::LeftCompact);
        assert!(!compact.pane_expanded, "LeftCompact 初始应收起");
        assert_eq!(compact.pane_progress(), 0.0);
        assert_eq!(compact.pane_width(), NAV_PANE_COMPACT, "初始宽 = 图标栏 48");
        assert_eq!(compact.display_mode(), NavigationPaneMode::LeftCompact);

        let minimal = nav().with_mode(NavigationPaneMode::LeftMinimal);
        assert!(!minimal.pane_expanded, "LeftMinimal 无图标栏，pane 收起");
        assert_eq!(minimal.pane_width(), 0.0);

        let expanded = nav().with_mode(NavigationPaneMode::Left);
        assert!(expanded.pane_expanded, "Left 初始展开");
        assert_eq!(expanded.pane_progress(), 1.0);
        assert_eq!(expanded.pane_width(), NAV_PANE_EXPANDED);

        // Auto：由 resolve_auto 在首次 arrange 按宽度落位，`with_mode` 不抢跑。
        let auto = nav().with_mode(NavigationPaneMode::Auto);
        assert!(auto.pane_expanded, "Auto 保留缺省，交给 resolve_auto");
        assert_eq!(auto.pane_progress(), 1.0);
    }

    #[test]
    fn toggle_click_switches() {
        let Some(engine) = find_engine() else { return };
        let mut n = nav();
        let r = area();
        assert_eq!(
            n.handle_click(&engine, r, Point::new(20.0, 20.0)),
            NavigationAction::Toggle
        );
        assert!(!n.pane_expanded, "点 toggle 收窄（逻辑目标翻转）");
        assert!(n.is_animating(), "toggle 后进入展开/收窄动画");
        // 推进到稳态 → 宽度收敛到 48。
        for _ in 0..120 {
            n.update(1.0 / 60.0);
        }
        assert!(!n.is_animating());
        assert_eq!(n.pane_width(), NAV_PANE_COMPACT);
    }

    #[test]
    fn pane_width_interpolates_during_animation() {
        let Some(engine) = find_engine() else { return };
        let mut n = nav();
        let r = area();
        n.handle_click(&engine, r, Point::new(20.0, 20.0)); // 开始收窄
        n.update(0.1);
        let w = n.pane_width();
        assert!(
            w > NAV_PANE_COMPACT && w < NAV_PANE_EXPANDED,
            "中途宽度应插值，实际 {w}"
        );
        // 中断：再点 toggle 展开，应可反向推进。
        n.handle_click(&engine, r, Point::new(20.0, 20.0));
        assert!(n.pane_expanded);
        for _ in 0..120 {
            n.update(1.0 / 60.0);
        }
        assert_eq!(n.pane_width(), NAV_PANE_EXPANDED);
    }

    #[test]
    fn select_top_item() {
        let Some(engine) = find_engine() else { return };
        let mut n = nav();
        let r = area();
        let rects = n.top_item_rects(&engine, r);
        let second = rects[1];
        assert_eq!(
            n.handle_click(&engine, r, second.center()),
            NavigationAction::Select(vec![1])
        );
        assert_eq!(n.selected.as_deref(), Some([1].as_slice()));
    }

    #[test]
    fn content_rect_clears_expanded_pane() {
        // 展开（320）：内容从 pane 右 + Header Margin 起算，不再压住左侧类目。
        let n = nav();
        let r = area();
        let cr = n.content_rect(r);
        assert_eq!(cr.origin.x, NAV_PANE_EXPANDED + NAV_HEADER_MARGIN.0);
        assert_eq!(cr.size.width, r.size.width - NAV_PANE_EXPANDED - NAV_HEADER_MARGIN.0);
        assert_eq!(cr.origin.y, NAV_HEADER_MARGIN.1 + NAV_ITEM_H);
    }

    /// 内容区原点可配：Gallery 传 `(0, 0)` 让横幅/正文贴 pane 右缘与窗口顶
    /// （XCG 1.1.1.0 真机），缺省调用方几何一位不变（v1 正典）。
    #[test]
    fn content_origin_is_configurable_without_changing_the_default() {
        let r = area();
        let default = nav();
        assert_eq!(
            default.content_origin,
            (NAV_HEADER_MARGIN.0, NAV_HEADER_MARGIN.1 + NAV_ITEM_H),
            "缺省原点仍是 Header 之下"
        );
        let flush = nav().with_content_origin((0.0, 0.0));
        let cr = flush.content_rect(r);
        assert_eq!(cr.origin.x, NAV_PANE_EXPANDED, "内容贴 pane 右缘");
        assert_eq!(cr.origin.y, r.origin.y, "内容贴控件顶");
        assert_eq!(cr.size.width, r.size.width - NAV_PANE_EXPANDED);
        assert_eq!(cr.size.height, r.size.height);
        // 收起态同样只跟推挤宽。
        let mut flush = nav().with_content_origin((0.0, 0.0));
        flush.set_pane_expanded(false);
        flush.pane.jump_to(0.0);
        assert_eq!(flush.content_rect(r).origin.x, NAV_PANE_COMPACT);
        // 夹到父矩形：原点大于父右下缘时退化为零宽 / 零高。
        let tiny = Rect::new(0.0, 0.0, 10.0, 10.0);
        let cr = nav().with_content_origin((500.0, 500.0)).content_rect(tiny);
        assert_eq!((cr.size.width, cr.size.height), (0.0, 0.0));
    }

    #[test]
    fn content_rect_follows_collapsed_rail() {
        // Left 收起（48）：内容随 pane 动画平移到 48 + Margin。
        let mut n = nav();
        n.set_pane_expanded(false);
        n.pane.jump_to(0.0);
        let cr = n.content_rect(area());
        assert_eq!(cr.origin.x, NAV_PANE_COMPACT + NAV_HEADER_MARGIN.0);
    }

    #[test]
    fn left_compact_opens_over_content() {
        // LeftCompact：常驻 48 图标栏推挤；打开（320）时 pane 覆盖，内容不移动。
        let mut n = MetroNavigationView {
            mode: NavigationPaneMode::LeftCompact,
            ..nav()
        };
        n.pane.jump_to(0.0);
        let closed = n.content_rect(area());
        n.set_pane_expanded(true);
        n.pane.jump_to(1.0);
        let opened = n.content_rect(area());
        assert_eq!(closed.origin.x, NAV_PANE_COMPACT + NAV_HEADER_MARGIN.0);
        assert_eq!(opened.origin.x, closed.origin.x, "覆盖不推挤内容");
    }

    #[test]
    fn left_minimal_content_full_width() {
        // LeftMinimal：仅汉堡键，内容从 Margin 起算；打开覆盖，内容不动。
        let mut n = MetroNavigationView {
            mode: NavigationPaneMode::LeftMinimal,
            ..nav()
        };
        n.pane.jump_to(0.0);
        let closed = n.content_rect(area());
        assert_eq!(closed.origin.x, NAV_HEADER_MARGIN.0);
        n.set_pane_expanded(true);
        n.pane.jump_to(1.0);
        assert_eq!(n.content_rect(area()).origin.x, NAV_HEADER_MARGIN.0);
    }

    #[test]
    fn top_mode_horizontal() {
        let Some(engine) = find_engine() else { return };
        let n = MetroNavigationView {
            mode: NavigationPaneMode::Top,
            ..nav()
        };
        let r = area();
        let rects = n.top_item_rects(&engine, r);
        // 横排：y 相同、x 递增
        assert_eq!(rects[0].origin.y, rects[1].origin.y);
        assert!(rects[1].origin.x > rects[0].origin.x);
        // 顶栏下 header
        assert_eq!(n.header_rect(r).origin.y, NAV_TOP_HEIGHT);
    }

    /// 长中文标签在 Top 模式下应扩宽（不被硬编码 56px 裁断）。
    #[test]
    fn top_mode_widens_for_long_labels() {
        let Some(engine) = find_engine() else { return };
        let n = MetroNavigationView {
            mode: NavigationPaneMode::Top,
            items: vec![
                NavigationViewItem::with_icon("设置", "⚙"),
                NavigationViewItem::with_icon("网络与共享中心", "◐"),
            ],
            ..MetroNavigationView::default()
        };
        let rects = n.top_item_rects(&engine, area());
        assert!(
            rects[1].size.width > rects[0].size.width,
            "长 label 应比短 label 宽：短={} 长={}",
            rects[0].size.width,
            rects[1].size.width
        );
        assert!(
            rects[0].size.width >= NAV_TOP_ITEM_MIN_W,
            "短 label 不低于 MIN"
        );
        assert!(
            rects[1].size.width <= NAV_TOP_ITEM_MAX_W + 0.01,
            "长 label 不超过 MAX（截断而非无限扩张）"
        );
    }

    /// 极端超长 label 被 MAX 夹紧。
    #[test]
    fn top_mode_clamps_to_max() {
        let Some(engine) = find_engine() else { return };
        let n = MetroNavigationView {
            mode: NavigationPaneMode::Top,
            items: vec![NavigationViewItem::with_icon(
                "这是一个非常非常非常非常非常长的导航标签用来测试上限夹紧",
                "◆",
            )],
            ..MetroNavigationView::default()
        };
        let rects = n.top_item_rects(&engine, area());
        assert!(
            (rects[0].size.width - NAV_TOP_ITEM_MAX_W).abs() < 0.01,
            "超长应夹到 MAX，实际 {}",
            rects[0].size.width
        );
    }

    /// dm-2：指示条先拉伸覆盖新旧两项，再收缩到新项（600 ms）。
    #[test]
    fn indicator_stretches_then_settles() {
        let Some(engine) = find_engine() else { return };
        let mut n = nav();
        let a = area();
        let rects = n.top_item_rects(&engine, a);
        n.selected = Some(vec![0]);
        assert!(!n.is_animating(), "直接设选中不启动动画（与旧行为一致）");

        let p1 = Point::new(rects[1].origin.x + 10.0, rects[1].origin.y + 10.0);
        assert!(matches!(
            n.handle_click(&engine, a, p1),
            NavigationAction::Select(_)
        ));
        let from = indicator_rect(rects[0]);
        let to = indicator_rect(rects[1]);
        let union_h = to.bottom() - from.origin.y;
        assert_eq!(n.indicator_rect_for(&engine, a), Some(from), "t=0 在旧项");

        n.update(0.1);
        let r100 = n.indicator_rect_for(&engine, a).unwrap();
        assert!(
            r100.size.height > from.size.height && r100.size.height < union_h,
            "t=100 拉伸中，实际 {}",
            r100.size.height
        );

        n.update(0.1);
        let r200 = n.indicator_rect_for(&engine, a).unwrap();
        assert!(
            (r200.size.height - union_h).abs() < 0.01,
            "t=200 应覆盖新旧并集 {}，实际 {}",
            union_h,
            r200.size.height
        );

        n.update(0.2);
        let r400 = n.indicator_rect_for(&engine, a).unwrap();
        assert!(
            r400.size.height > to.size.height && r400.size.height < union_h,
            "t=400 收缩中，实际 {}",
            r400.size.height
        );

        n.update(0.2);
        let r600 = n.indicator_rect_for(&engine, a).unwrap();
        assert_eq!(r600, to, "t=600 回到新项");
        assert!(!n.is_animating(), "动画结束");
    }

    /// dm-2：动画中再切选中，从当前呈现位置重新起算，不跳回旧项。
    #[test]
    fn indicator_interrupt_restarts_from_current() {
        let Some(engine) = find_engine() else { return };
        let mut n = nav();
        let a = area();
        let rects = n.top_item_rects(&engine, a);
        n.selected = Some(vec![0]);
        n.handle_click(
            &engine,
            a,
            Point::new(rects[1].origin.x + 10.0, rects[1].origin.y + 10.0),
        );
        n.update(0.1);
        let current = n.indicator_rect_for(&engine, a).unwrap();
        assert!(current.size.height > NAV_INDICATOR.1, "已进入拉伸段");

        n.handle_click(
            &engine,
            a,
            Point::new(rects[2].origin.x + 10.0, rects[2].origin.y + 10.0),
        );
        assert_eq!(
            n.indicator_rect_for(&engine, a),
            Some(current),
            "中断起点 = 当时的呈现矩形"
        );
    }

    /// dm-2：没有选中变化时不跑动画（外壳据此不请求帧）。
    #[test]
    fn indicator_idle_requests_no_frames() {
        let mut n = nav();
        n.selected = Some(vec![1]);
        assert!(!n.is_animating());
        n.update(0.016);
        assert!(!n.is_animating());
    }

    #[test]
    fn indicator_emitted_on_selected() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let mut n = nav();
        n.selected = Some(vec![1]);
        let mut scene = Scene::default();
        n.render(&theme, &engine, area(), &mut scene);
        use kanesumi_canvas::SceneCommand;
        let indicator = scene.commands.iter().any(
            |c| matches!(c, SceneCommand::FillRect { color, .. } if *color == theme.colors.primary),
        );
        assert!(indicator, "选中项应有强调色指示条");
    }

    /// 返回 / 汉堡必须走 Reveal（2026-12-09 用户反馈：这两个键不跟光，与同排导航项不一致）。
    #[test]
    fn chrome_follows_reveal() {
        use kanesumi_canvas::SceneCommand;
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let mut n = nav();
        n.back_visible = true;
        n.back_enabled = true;
        let area = area();
        let toggle = n.toggle_rect(area);
        let back = n.back_rect(area).expect("返回键矩形");
        let has_border = |scene: &Scene, r: Rect| {
            scene.commands.iter().any(|c| match c {
                SceneCommand::RevealBorder { rect, .. } => *rect == r,
                _ => false,
            })
        };
        let has_fill = |scene: &Scene, r: Rect| {
            scene.commands.iter().any(|c| match c {
                SceneCommand::RevealFill { rect, .. } => *rect == r,
                _ => false,
            })
        };

        // 常态：两个键都有常驻边框光（参与整窗边框光），没有底光。
        let mut scene = Scene::default();
        n.render(&theme, &engine, area, &mut scene);
        assert!(has_border(&scene, toggle), "汉堡键应有 Reveal 边框光");
        assert!(has_border(&scene, back), "返回键应有 Reveal 边框光");
        assert!(!has_fill(&scene, toggle), "常态不应有底光");
        assert!(!has_fill(&scene, back), "常态不应有底光");

        // 悬停：各自点亮自己的底光，另一键不跟着亮。
        n.toggle_hovered = true;
        let mut scene = Scene::default();
        n.render(&theme, &engine, area, &mut scene);
        assert!(has_fill(&scene, toggle), "汉堡键悬停应有底光");
        assert!(!has_fill(&scene, back), "返回键不应被汉堡的悬停点亮");

        n.toggle_hovered = false;
        n.back_hovered = true;
        let mut scene = Scene::default();
        n.render(&theme, &engine, area, &mut scene);
        assert!(has_fill(&scene, back), "返回键悬停应有底光");
        assert!(!has_fill(&scene, toggle), "汉堡键不应被返回键的悬停点亮");

        // 禁用态返回键不亮（视觉上仍画灰箭头）。
        n.back_enabled = false;
        let mut scene = Scene::default();
        n.render(&theme, &engine, area, &mut scene);
        assert!(!has_fill(&scene, back), "禁用返回键不亮");
    }

    #[test]
    fn compact_hides_labels() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let mut n = nav();
        n.pane_expanded = false;
        n.pane.jump_to(0.0); // 收窄稳态（宽度 48、进度 0）
        let mut scene = Scene::default();
        n.render(&theme, &engine, area(), &mut scene);
        use kanesumi_canvas::SceneCommand;
        let texts = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::Text { .. }))
            .count();
        // de-a3 起 `settings_visible` 默认 true（同 WinUI）：收起态还有设置图标（⚙），
        // 共 3 条图标文本；label 仍全部隐藏（"关于" 无图标 → 无文本）。
        assert_eq!(texts, 3, "Compact 只显示图标，实际 {texts}");
    }

    /// 状态转录：汉堡键画的是 L0 位图（32 pt 落格、居中于 40×40 命中区、取 on_surface），
    /// 不再是三根内联 rect。
    #[test]
    fn toggle_renders_hamburger_glyph() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let n = nav();
        let mut scene = Scene::default();
        n.render_scaled(&theme, &engine, area(), &mut scene, 1.0);
        use kanesumi_canvas::SceneCommand;

        let image = scene.commands.iter().find_map(|c| match c {
            SceneCommand::Image {
                rect,
                tint,
                width,
                height,
                ..
            } => Some((*rect, *tint, *width, *height)),
            _ => None,
        });
        let (rect, tint, width, height) = image.expect("汉堡键应画出一张位图");
        assert_eq!((rect.size.width, rect.size.height), (ICON_32, ICON_32));
        assert_eq!((width, height), (32, 32), "1× 按 32 px 光栅");
        assert_eq!(tint, Some(theme.colors.on_surface), "取 on_surface 染色");

        let tr = n.toggle_rect(area());
        assert!((rect.center().x - tr.center().x).abs() < 1e-4, "水平居中");
        assert!((rect.center().y - tr.center().y).abs() < 1e-4, "垂直居中");

        // 旧实现的三根 14×1.5 不得再出现。
        let old_bars = scene.commands.iter().filter(|c| {
            matches!(
                c,
                SceneCommand::FillRect { rect, .. }
                    if (rect.size.width - 14.0).abs() < 1e-4
                        && (rect.size.height - 1.5).abs() < 1e-4
            )
        });
        assert_eq!(old_bars.count(), 0, "内联三根 rect 已删除");
    }

    /// 2× 输出：逻辑落格 32 pt 不变，位图按 64 px 出（draw_scaled，不是 1× 放大）。
    #[test]
    fn toggle_glyph_scales_at_two_x() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let n = nav();
        let mut scene = Scene::default();
        n.render_scaled(&theme, &engine, area(), &mut scene, 2.0);
        use kanesumi_canvas::SceneCommand;
        let (rect, width, height) = scene
            .commands
            .iter()
            .find_map(|c| match c {
                SceneCommand::Image {
                    rect,
                    width,
                    height,
                    ..
                } => Some((*rect, *width, *height)),
                _ => None,
            })
            .expect("汉堡键应画出一张位图");
        assert_eq!(rect.size.width, ICON_32, "逻辑尺寸不随倍率变");
        assert_eq!((width, height), (64, 64), "2× 出 64 px 位图");
    }

    /// alpha ≥ 16 的墨迹包围盒（物理像素，闭区间）。
    fn ink_bbox(bytes: &[u8], pw: u32, ph: u32) -> Option<(u32, u32, u32, u32)> {
        let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
        let mut any = false;
        for y in 0..ph {
            for x in 0..pw {
                if bytes[((y * pw + x) * 4 + 3) as usize] >= 16 {
                    any = true;
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x);
                    y1 = y1.max(y);
                }
            }
        }
        any.then_some((x0, y0, x1, y1))
    }

    /// 导航项 label 必须走单行 `label`（wrap=false / max_lines=1）：`scene.text` 的
    /// `wrap=true` 会让 `TextVAlign::Center` 静默失效，文字落在行顶（dg-1 发现）。
    #[test]
    fn item_labels_are_single_line_labels() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let n = MetroNavigationView::new(vec![NavigationViewItem::new("A")])
            .with_mode(NavigationPaneMode::Left);
        let mut scene = Scene::default();
        n.render(&theme, &engine, area(), &mut scene);
        use kanesumi_canvas::SceneCommand;
        let (wrap, max_lines) = scene
            .commands
            .iter()
            .find_map(|c| match c {
                SceneCommand::Text {
                    content,
                    wrap,
                    max_lines,
                    ..
                } if content == "A" => Some((*wrap, *max_lines)),
                _ => None,
            })
            .expect("导航项 label");
        assert!(!wrap, "单行 label 不应换行");
        assert_eq!(max_lines, Some(1));
    }

    /// `with_symbol` 走 Symbol 取图链，画出 16 px 图像图标（不是文本字形）。
    #[test]
    fn symbol_icon_resolves() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        // Home 的 freedesktop 名 `go-home` 在测试机主题里没有、也不在自带兜底集；
        // 用 `Repair`（`tool-wrench`，自带兜底图）验证取图链。
        let n = MetroNavigationView::new(vec![NavigationViewItem::with_symbol(
            "修复",
            crate::symbol::Symbol::Repair,
        )]);
        let mut scene = Scene::default();
        n.render(&theme, &engine, area(), &mut scene);
        use kanesumi_canvas::SceneCommand;
        let images: Vec<Rect> = scene
            .commands
            .iter()
            .filter_map(|c| match c {
                SceneCommand::Image { rect, .. } => Some(*rect),
                _ => None,
            })
            .collect();
        assert!(
            images
                .iter()
                .any(|r| (r.size.width - 16.0).abs() < 0.01 && (r.size.height - 16.0).abs() < 0.01),
            "Symbol::Repair 应画出 16×16 图像：{images:?}"
        );
    }

    /// 真实像素门：1×/2× 的汉堡墨迹包围盒。
    ///
    /// 旧 e830107 是 14×14（1×）/ 28×28（2×）；当前 32 pt 母版是 16×14 / 32×28。
    /// 用户裁定 C2 批准母版几何（参 Ether `docs/DECISIONS_2026-11-17.md` §265 与
    /// `docs/CONTROL_SPEC.md` §28），故此处锁的是**获批的新消费结果**，
    /// 旧尺寸作为行为变更记在 `docs/research/glyph_consume_20261117/REPORT.md`。
    #[test]
    fn toggle_glyph_pixels_match_measured_32pt_box() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        for (scale, expected) in [(1.0, (12, 13, 27, 26)), (2.0, (24, 26, 55, 53))] {
            // 本测试只量汉堡图形；关掉设置项，避免 footer 图标混进墨迹包围盒。
            let n = MetroNavigationView::new(Vec::new()).with_settings_visible(false);
            let mut scene = Scene::default();
            n.render_scaled(
                &theme,
                &engine,
                Rect::new(0.0, 0.0, 40.0, 40.0),
                &mut scene,
                scale,
            );
            let mut cpu = CpuRenderer::new(40.0, 40.0, scale);
            cpu.set_text_tuning(TextRenderTuning::identity());
            let (pw, ph) = cpu.physical_size();
            let bytes = cpu.render(&engine, &scene, None).to_vec();
            assert_eq!(
                ink_bbox(&bytes, pw, ph),
                Some(expected),
                "{scale}× 汉堡墨迹包围盒"
            );
        }
    }
}
