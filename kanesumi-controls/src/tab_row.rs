use kanesumi_anim::{EasingMode, MetroAnim, UwpEasing};
use kanesumi_canvas::glyph;
use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::sizes::ICON_12;
use kanesumi_core::typography::body_weight;
use kanesumi_core::{Color, FontWeight, MetroTheme, Point, Rect, TextStyle};

/// MetroTabRow —— 标签行（Pivot 参考）。参 CONTROL_SPEC §6：
/// - Header 高 48、Padding `12,0,12,0`；头字 24 SemiLight、字距 −2.5%；
/// - 选中 = 文字最深 + 底部 2px 强调色管道；
/// - 无头背景高亮（选中只靠文字色 + 管道）。
///
/// V17：切换从"瞬时"改为"管道时长驱动滑行 + 文字色 crossfade"，
/// 参 UWP TabView / Fluent NavigationView Top 的 SelectionIndicator 动画。
/// 用 `MetroAnim` 而非 `SpringAnim`：管道是次要属性过渡（非位移主运动），
/// UWP 时代约定 0.25s Quadratic/EaseOut。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MetroTab {
    pub label: String,
}

impl MetroTab {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
        }
    }
}

/// 页签条形态。
///
/// - `Pivot`：UWP Pivot / NavigationView Top，大标题 24 Light、按内容定宽、可横向溢出。
/// - `AppTab`：WinUI TabView 的应用页签，14 px 正文、等宽铺满、无溢出翻页，
///   选中靠指示条（办公 / 浏览器多文档页签用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum TabRowVariant {
    #[default]
    Pivot,
    AppTab,
}

/// 应用页签指示条位置（`Pivot` 恒为底部，不读本值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum TabIndicator {
    #[default]
    Bottom,
    Top,
    None,
}

/// 管道滑行时长（秒）。UWP TabView SelectionIndicator = 250ms。
const PIPE_DURATION: f64 = 0.25;
/// 溢出时左右翻页按钮边长（UWP Pivot 页签条翻页键）。
const OVERFLOW_BTN_W: f32 = 40.0;
/// 拖动判定阈值（正典 §Ⅱ：4px；小于此视为点击，避免拖动误触选中）。
const DRAG_THRESHOLD: f32 = kanesumi_core::interaction::DRAG_THRESHOLD_PX;

/// 拖动状态（页签条横向滚动）。
#[derive(Debug, Clone, Copy, PartialEq)]
struct DragState {
    start_x: f32,
    start_scroll: f32,
    moved: bool,
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MetroTabRow {
    pub tabs: Vec<MetroTab>,
    pub selected: usize,
    pub hovered: Option<usize>,
    /// Header 高（UWP 48）。
    pub header_height: f32,
    /// `compact` 样式：标题 15px（Win10 设置二级页签观感），由调用方选择。
    pub compact: bool,
    /// 页签条形态（Pivot / 应用页签）。
    pub variant: TabRowVariant,
    /// 应用页签的指示条位置；`Pivot` 忽略本值。
    pub indicator: TabIndicator,
    /// 页签条水平滚动偏移（逻辑 px，>= 0）。溢出时由滚轮 / 拖动 / 翻页键推进。
    pub scroll: f32,
    /// 整条页签的交互状态（高对比需要区分禁用；普通方案只认 hovered / selected）。
    pub state: crate::state::ControlState,
    /// 上一次选中（切换动画起点）。首次 select 前 = selected 自身（无动画）。
    prev_selected: usize,
    /// 管道位置动画（value ∈ [0, 1]，0 = prev、1 = current）。
    /// 稳态在 1（画在 current 上）；`select` 时 jump_to(0) + set_target(1) 重启滑行。
    select_anim: MetroAnim,
    /// `select` 改变了选中 → 下一帧把选中页签滚入可见（滚轮 / 拖动不置位，避免被拉回）。
    needs_scroll: bool,
    drag: Option<DragState>,
    /// 最近一帧算出的每个页签矩形（供无障碍合成项用）。
    ///
    /// 页签宽要量文字（需要 `TextEngine`），而 `access_items` 只拿得到主题 —— 与侧边导航
    /// 同一个理由：绘制期顺手存下几何，快照本来就在出帧之后。
    last_tab_rects: Vec<Rect>,
}

impl Default for MetroTabRow {
    fn default() -> Self {
        let mut anim = MetroAnim::new(PIPE_DURATION, UwpEasing::Quadratic, EasingMode::EaseOut);
        anim.jump_to(1.0);
        Self {
            tabs: Vec::new(),
            selected: 0,
            hovered: None,
            header_height: 48.0,
            compact: false,
            variant: TabRowVariant::Pivot,
            indicator: TabIndicator::Bottom,
            scroll: 0.0,
            state: crate::state::ControlState::Normal,
            prev_selected: 0,
            select_anim: anim,
            needs_scroll: false,
            drag: None,
            last_tab_rects: Vec::new(),
        }
    }
}

impl MetroTabRow {
    pub fn new(tabs: Vec<MetroTab>) -> Self {
        Self {
            tabs,
            ..Self::default()
        }
    }

    /// 选择 `compact` 样式（标题 15px，参 CONTROL_SPEC §6）。
    pub fn with_compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// 切到应用页签形态：等宽铺满、14 px 正文、无溢出翻页。
    pub fn with_app_tabs(mut self, indicator: TabIndicator) -> Self {
        self.variant = TabRowVariant::AppTab;
        self.indicator = indicator;
        self
    }

    /// 是否应用页签形态。
    pub fn is_app_tab(&self) -> bool {
        self.variant == TabRowVariant::AppTab
    }

    /// 选中指定 tab。若与当前不同，启动管道滑行 + 文字色 crossfade。
    /// 同一 tab 重复 select 幂等，不重启动画。下一帧自动把选中页签滚入可见。
    pub fn select(&mut self, index: usize) {
        if index >= self.tabs.len() || index == self.selected {
            return;
        }
        self.prev_selected = self.selected;
        self.selected = index;
        self.needs_scroll = true;
        // 归零重启：value 直接落到 0（老 bug 参 dialog.rs L110 —— 不 jump_to
        // 则 set_target 会从残余 value 继续，看起来管道会往回蹦一下）。
        self.select_anim.jump_to(0.0);
        self.select_anim.set_target(1.0);
    }

    /// 每帧推进管道动画。GalleryApp / 宿主须调用；未调用则管道停在 prev（旧退化行为）。
    pub fn update(&mut self, dt: f64) {
        self.select_anim.update(dt);
    }

    /// 管道当前进度 [0, 1]，仅用于测试 / 调试。
    pub fn selection_progress(&self) -> f32 {
        self.select_anim.value() as f32
    }

    /// 选中管道是否仍在滑行（宿主据此续帧；静止后不再重绘）。
    pub fn is_animating(&self) -> bool {
        !self.select_anim.is_steady()
    }

    /// Header 文字样式（展开态）：24 Light，字距 −2.5%（UWP CharacterSpacing=−25）。
    /// V16：字距落到 TextStyle.letter_spacing_em，render/measure 全局生效。
    /// 标题类走 Light —— 展开态页签大标题刻意用轻字重（UWP PivotHeader 观感），非正文；
    /// §112 把标题类统一定为 Light（取代旧 Semilight）。
    pub fn header_style() -> TextStyle {
        TextStyle::new(24.0, 30.0, FontWeight::Light).with_letter_spacing_em(-0.025)
    }

    /// 当前文字样式：`compact`（15px，Win10 设置二级页签）或展开态 24px。
    /// compact 无同字号令牌（15/20），只取正文字重（G-67），字号行高保持原位。
    pub fn style(&self) -> TextStyle {
        if self.is_app_tab() {
            // WinUI TabView 页签标题：14 px 正文，单行。
            TextStyle::new(14.0, 20.0, body_weight())
        } else if self.compact {
            TextStyle::new(15.0, 20.0, body_weight())
        } else {
            Self::header_style()
        }
    }

    /// 单个 Header 宽度 = 文字宽（含字距）+ 左右 12px。
    pub fn header_width(&self, engine: &TextEngine, index: usize) -> f32 {
        if index >= self.tabs.len() {
            return 0.0;
        }
        let style = self.style();
        engine.measure_with_spacing(&self.tabs[index].label, style.size, style.letter_spacing_em)
            + 24.0
    }

    /// 全部 Header 总宽。
    pub fn total_width(&self, engine: &TextEngine) -> f32 {
        let style = self.style();
        self.tabs
            .iter()
            .map(|t| {
                engine.measure_with_spacing(&t.label, style.size, style.letter_spacing_em) + 24.0
            })
            .sum()
    }

    /// 从第 0 个页签到 `index` 之前的累计宽（未计滚动偏移）。
    fn tab_offset(&self, engine: &TextEngine, index: usize) -> f32 {
        (0..index.min(self.tabs.len()))
            .map(|i| self.header_width(engine, i))
            .sum()
    }

    /// 页签总宽超出可用宽 → 需要横向滚动与翻页按钮（UWP Pivot 溢出行为）。
    ///
    /// 名字用 `has_*`：布尔查询的肯定式（.NET 命名规则），参 docs/DEV_GUIDE.md §八·五。
    pub fn has_overflow(&self, engine: &TextEngine, rect: Rect) -> bool {
        // 应用页签等宽铺满，恒不溢出（再多页签也是每格变窄，不出现翻页键）。
        !self.is_app_tab() && self.total_width(engine) > rect.size.width + 0.5
    }

    /// 旧名（`has_*` 约定之前）。保留一个周期供下游迁移，之后删除。
    #[deprecated(note = "改用 has_overflow：布尔查询统一 is_/has_/can_ 前缀")]
    pub fn overflowing(&self, engine: &TextEngine, rect: Rect) -> bool {
        self.has_overflow(engine, rect)
    }

    /// 页签条的矩形：溢出时左右各让出翻页按钮宽；否则就是自身矩形。
    fn strip_rect(&self, engine: &TextEngine, rect: Rect) -> Rect {
        if self.has_overflow(engine, rect) {
            let w = (rect.size.width - 2.0 * OVERFLOW_BTN_W).max(0.0);
            Rect::new(rect.origin.x + OVERFLOW_BTN_W, rect.origin.y, w, rect.size.height)
        } else {
            rect
        }
    }

    /// 溢出时左右翻页按钮 `(left, right)`；不溢出返回 None。
    pub fn overflow_buttons(&self, engine: &TextEngine, rect: Rect) -> Option<(Rect, Rect)> {
        if !self.has_overflow(engine, rect) {
            return None;
        }
        let d = OVERFLOW_BTN_W.min(rect.size.height.max(0.0));
        let y = rect.origin.y + (rect.size.height - d) / 2.0;
        Some((
            Rect::new(rect.origin.x, y, d, d),
            Rect::new(rect.right() - OVERFLOW_BTN_W, y, OVERFLOW_BTN_W, d),
        ))
    }

    /// 最大滚动偏移。
    pub fn max_scroll(&self, engine: &TextEngine, rect: Rect) -> f32 {
        let strip = self.strip_rect(engine, rect);
        (self.total_width(engine) - strip.size.width).max(0.0)
    }

    /// 把选中页签完整滚入可见（参 UWP Pivot `BringSelectedTabIntoView`）。
    pub fn ensure_selected_visible(&mut self, engine: &TextEngine, rect: Rect) {
        if self.tabs.is_empty() {
            return;
        }
        let strip = self.strip_rect(engine, rect);
        if strip.size.width <= 0.0 {
            return;
        }
        let sel = self.selected.min(self.tabs.len() - 1);
        let start = self.tab_offset(engine, sel);
        let end = start + self.header_width(engine, sel);
        if start < self.scroll {
            self.scroll = start;
        } else if end > self.scroll + strip.size.width {
            // 右缘越界 → 右对齐；页签比视口还宽时退化为左对齐（左缘优先可见）。
            self.scroll = (end - strip.size.width).min(start);
        }
        self.scroll = self.scroll.clamp(0.0, self.max_scroll(engine, rect));
    }

    /// Header 命中测试：`rect` = TabRow 布局矩形；`pos` = **绝对**指针坐标。
    ///
    /// 与 [`MetroSwitch::hit_test`] 约定一致——命中逻辑集中在控件内，调用方
    /// 无需手动减 origin。溢出的翻页按钮区不算页签（返回 None）。
    pub fn tab_at(&self, engine: &TextEngine, rect: Rect, pos: Point) -> Option<usize> {
        if let Some((l, r)) = self.overflow_buttons(engine, rect)
            && (l.contains(pos) || r.contains(pos))
        {
            return None;
        }
        if self.is_app_tab() {
            return self
                .tab_rects(engine, rect)
                .iter()
                .position(|r| r.contains(pos));
        }
        let strip = self.strip_rect(engine, rect);
        if !strip.contains(pos) {
            return None;
        }
        let style = self.style();
        let mut cursor = strip.origin.x - self.scroll;
        for (i, tab) in self.tabs.iter().enumerate() {
            let w = engine.measure_with_spacing(&tab.label, style.size, style.letter_spacing_em)
                + 24.0;
            if pos.x >= cursor && pos.x < cursor + w {
                return Some(i);
            }
            cursor += w;
        }
        None
    }

    /// 单个 tab 的（label_x, label_w）。Pivot 左对齐并计入滚动；应用页签在格内居中。
    fn label_geoms(&self, engine: &TextEngine, rect: Rect) -> Vec<(f32, f32)> {
        let style = self.style();
        if self.is_app_tab() {
            return self
                .tab_rects(engine, rect)
                .into_iter()
                .zip(self.tabs.iter())
                .map(|(r, tab)| {
                    let w = engine
                        .measure_with_spacing(&tab.label, style.size, style.letter_spacing_em)
                        .max(0.0);
                    (r.origin.x + (r.size.width - w) / 2.0, w)
                })
                .collect();
        }
        let strip = self.strip_rect(engine, rect);
        let mut cursor = strip.origin.x - self.scroll;
        let mut out = Vec::with_capacity(self.tabs.len());
        for tab in &self.tabs {
            let label_w =
                engine.measure_with_spacing(&tab.label, style.size, style.letter_spacing_em);
            out.push((cursor + 12.0, label_w));
            cursor += label_w + 24.0;
        }
        out
    }

    /// 每个页签的命中矩形（含滚动偏移；宽 = 标签宽 + 左右各 12 内边距）。
    fn tab_rects(&self, engine: &TextEngine, rect: Rect) -> Vec<Rect> {
        if self.is_app_tab() {
            let n = self.tabs.len();
            if n == 0 || rect.size.width <= 0.0 {
                return Vec::new();
            }
            let w = rect.size.width / n as f32;
            return (0..n)
                .map(|i| Rect::new(rect.origin.x + i as f32 * w, rect.origin.y, w, rect.size.height))
                .collect();
        }
        let strip = self.strip_rect(engine, rect);
        let style = self.style();
        let mut cursor = strip.origin.x - self.scroll;
        self.tabs
            .iter()
            .map(|tab| {
                let w = engine.measure_with_spacing(&tab.label, style.size, style.letter_spacing_em)
                    + 24.0;
                let r = Rect::new(cursor, rect.origin.y, w, rect.size.height);
                cursor += w;
                r
            })
            .collect()
    }

    /// 渲染到 `rect`（横向排列，垂直到顶）。
    /// V17：管道从 prev tab 到 current tab 用 SpringAnim 滑行；两者的文字色按同一
    /// 进度做 crossfade（prev 淡出到 variant、current 淡入到 on_surface）。
    pub fn render(&self, theme: &MetroTheme, engine: &TextEngine, rect: Rect, scene: &mut Scene) {
        // 退化输入守卫（2026-09-22 审计 P0-3）：空 TabRow 旧实现走 `geoms[self.selected]`
        // 直接越界 panic（`MetroTabRow::default()` 即 `tabs: Vec::new()`）；空矩形无意义。
        if self.tabs.is_empty() || rect.size.width <= 0.0 || rect.size.height <= 0.0 {
            return;
        }
        let colors = &theme.colors;
        let style = self.style();
        let strip = self.strip_rect(engine, rect);
        let geoms = self.label_geoms(engine, rect);
        let progress = self.select_anim.value().clamp(0.0, 1.0) as f32;
        // 高对比（Pivot L2677–2692；正典 §Ⅵ-4 乙族）：静止透明底 + ButtonText；
        // 悬停 / 按下 / 选中底 Highlight、字 HighlightText；禁用字 GrayText、无底。
        let hc = theme.high_contrast_palette();
        let hc_disabled = self.state == crate::state::ControlState::Disabled;

        // 容器语义 = 裁到自身矩形（2026-09-22 审计 P0-2）：页签按内容定宽，总宽可超控件宽。
        // 溢出时另裁到页签条区（strip），避免页签画到左右翻页按钮下面。
        scene.push_clip(strip);

        // 应用页签：悬停 / 选中给格底浅叠（WinUI TabViewItem 观感），Pivot 不加底。
        // 高对比下两种形态都给实色底：选中 / 悬停 = Highlight（UWP Pivot 同款）。
        if self.is_app_tab() || hc.is_some() {
            let tab_rects = self.tab_rects(engine, rect);
            if !hc_disabled
                && let Some(i) = self.hovered
                && let Some(r) = tab_rects.get(i)
                && i != self.selected
            {
                scene.fill_rect(
                    hc.map_or(theme.indication.hover_tint, |p| p.highlight),
                    *r,
                );
            }
            if hc.is_some()
                && !hc_disabled
                && let Some(r) = tab_rects.get(self.selected)
            {
                scene.fill_rect(hc.map_or(colors.primary, |p| p.highlight), *r);
            }
        }

        for (i, tab) in self.tabs.iter().enumerate() {
            let (label_x, label_w) = geoms[i];

            // 文字色：切换中两个头 crossfade；其它按普通规则（hover=on_surface，否则 variant）
            let base = if let Some(p) = hc {
                if hc_disabled {
                    p.gray_text
                } else if self.hovered == Some(i) {
                    p.highlight_text
                } else {
                    p.button_text
                }
            } else if self.hovered == Some(i) {
                colors.on_surface
            } else {
                colors.on_surface_variant
            };
            let fg = if let Some(p) = hc {
                if hc_disabled {
                    p.gray_text
                } else if i == self.selected {
                    p.highlight_text
                } else {
                    base
                }
            } else if i == self.selected {
                // current：progress 0 → variant，progress 1 → on_surface
                Color::lerp(base, colors.on_surface, progress as f64)
            } else if i == self.prev_selected && self.prev_selected != self.selected {
                // prev：progress 0 → on_surface，progress 1 → variant
                Color::lerp(colors.on_surface, base, progress as f64)
            } else {
                base
            };

            // 单行标签：不换行（旧实现给的是 header_height 高的框，宽度一旦不足便会折行）。
            // Pivot 顶部对齐（视觉沿用旧值）；应用页签在 48 高格内垂直居中、水平居中。
            let app_tab = self.is_app_tab();
            let (label_y, label_h, label_style) = if app_tab {
                (
                    rect.origin.y,
                    rect.size.height,
                    style.with_v_align(kanesumi_core::TextVAlign::Center),
                )
            } else {
                (rect.origin.y, style.line_height, style)
            };
            let align = if app_tab { TextAlign::Center } else { TextAlign::Left };
            let text_rect = Rect::new(label_x, label_y, label_w, label_h);
            scene.label(tab.label.clone(), text_rect, fg, label_style, align);
        }

        // 选中管道：SpringAnim 从 prev 到 current 插值 x / w，强调色。
        // 稳态或首启（prev == current）时直接画在 current 下。
        // 索引夹紧：`tabs`/`selected` 均为 pub，App 可能先改 tabs 再改 selected。
        let last = geoms.len() - 1;
        let selected = self.selected.min(last);
        let prev_selected = self.prev_selected.min(last);
        // 应用页签的指示条铺满整格；Pivot 铺满标签宽。
        let cells = self.tab_rects(engine, rect);
        let span = |i: usize| {
            if self.is_app_tab() {
                cells
                    .get(i)
                    .map(|r| (r.origin.x, r.size.width))
                    .unwrap_or((0.0, 0.0))
            } else {
                geoms[i]
            }
        };
        let (cur_x, cur_w) = span(selected);
        let (pipe_x, pipe_w) = if prev_selected == selected {
            (cur_x, cur_w)
        } else {
            let (prev_x, prev_w) = span(prev_selected);
            (
                prev_x + (cur_x - prev_x) * progress,
                prev_w + (cur_w - prev_w) * progress,
            )
        };
        // 应用页签：指示条可顶 / 可底 / 可无；Pivot 恒在底部。
        // 用 rect 实际底边而不是 header_height：宿主给的高度可能小于 48（卡片槽位），
        // 旧式 `origin + header_height - 4` 会落到 rect 外被裁剪，指示条整条消失。
        let pipe_y = match (self.is_app_tab(), self.indicator) {
            (true, TabIndicator::None) => None,
            (true, TabIndicator::Top) => Some(rect.origin.y),
            _ => Some(rect.bottom() - 4.0),
        };
        if let Some(y) = pipe_y {
            // 高对比：Pivot 选中 / 焦点管道 = HighlightText（L2691–2692）。
            scene.fill_rect(
                hc.map_or(colors.primary, |p| p.highlight_text),
                Rect::new(pipe_x, y, pipe_w, 2.0),
            );
        }

        scene.pop_clip();

        // 左右翻页键（仅溢出时）：到底时淡出该侧。
        if let Some((left, right)) = self.overflow_buttons(engine, rect) {
            let max = self.max_scroll(engine, rect);
            // 到端的翻页键淡出（强度用 MetroIndication 具名档，不写字面 alpha）。
            let dim = colors
                .on_surface_variant
                .with_alpha(theme.indication.base_medium_low);
            let lcolor = if self.scroll > 0.5 { colors.on_surface_variant } else { dim };
            let rcolor = if self.scroll < max - 0.5 { colors.on_surface_variant } else { dim };
            glyph::chevron_left(scene, inset_btn(left), lcolor);
            glyph::chevron_right(scene, inset_btn(right), rcolor);
        }
    }
}

/// 翻页键矩形内缩成 12×12 的 chevron 绘制区（12 见尺寸表 `kanesumi_core::sizes::ICON_12`）。
fn inset_btn(btn: Rect) -> Rect {
    let d = ICON_12.min(btn.size.width).min(btn.size.height);
    Rect::new(
        btn.origin.x + (btn.size.width - d) / 2.0,
        btn.origin.y + (btn.size.height - d) / 2.0,
        d,
        d,
    )
}

// ── 元素树接入（参 docs/ELEMENT_TREE.md §Ⅹ E3；模板同 radio_buttons.rs）──────────
//
// 旧 API（`select` / `update` / `tab_at` / `render`）原样保留给未迁移的 App。选择类语义：
// `PointerUp` 用坐标 + 旧 `tab_at` 选页签，方向键切相邻页签。命中与焦点交给框架；管道滑行
// 由 `update` 转发并在未稳态时续帧（参 switch.rs 的 `update` 写法）。

/// 元素树动作：页签被用户切换（点击 / 方向键）。携带新的选中索引。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabSelectionChanged(pub usize);

impl kanesumi_element::Widget for MetroTabRow {
    /// 固有尺寸：宽 = 全部页签标题宽之和；高 = Header 高（默认 48，参 CONTROL_SPEC §6）。
    /// 宽随 `available.width` 收缩 —— 页签总宽可超宿主宽，窄 rect 下不得画出 rect（§6）。
    fn measure(
        &mut self,
        ctx: &mut kanesumi_element::MeasureCtx,
        available: kanesumi_core::Size,
    ) -> kanesumi_core::Size {
        let w = if self.is_app_tab() && available.width.is_finite() {
            // 应用页签铺满可用宽：固有宽就是宿主给的宽，否则布局会按文字宽收窄。
            available.width.max(0.0)
        } else {
            let w = self.total_width(ctx.engine());
            if available.width.is_finite() {
                w.min(available.width.max(0.0))
            } else {
                w
            }
        };
        kanesumi_core::Size::new(w, self.header_height)
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        // 选中变化后把该页签滚入可见（拖动中不打扰用户的横向滚动）。
        if self.needs_scroll && self.drag.is_none() {
            self.ensure_selected_visible(ctx.engine(), ctx.rect());
            self.needs_scroll = false;
        }
        // 顺手缓存每个页签的矩形给无障碍快照（宽要量文字，见字段注释）。
        self.last_tab_rects = self.tab_rects(ctx.engine(), ctx.rect());
        // render 自己成对 PushClip/PopClip 到 rect，无需再加裁剪。
        let saved = self.state;
        self.state = crate::state::control_state(ctx.state());
        self.render(ctx.theme(), ctx.engine(), ctx.rect(), scene);
        self.state = saved;
    }

    fn update(&mut self, ctx: &mut kanesumi_element::UpdateCtx, dt: f64) {
        MetroTabRow::update(self, dt);
        if !self.select_anim.is_steady() {
            ctx.invalidate_paint();
            ctx.request_anim_frame();
        }
    }

    fn event(&mut self, ctx: &mut kanesumi_element::EventCtx, event: &kanesumi_element::Event) {
        use kanesumi_element::{Event, Key, PointerButton};
        match event {
            Event::PointerDown {
                pos,
                button: PointerButton::Left,
                ..
            } => {
                // 页签条内按下 → 记起点，准备横向拖动（点翻页键不起拖）。
                let in_strip = match ctx.engine() {
                    Some(engine) => {
                        let on_btn = self
                            .overflow_buttons(engine, ctx.rect())
                            .is_some_and(|(l, r)| l.contains(*pos) || r.contains(*pos));
                        self.strip_rect(engine, ctx.rect()).contains(*pos) && !on_btn
                    }
                    None => false,
                };
                if in_strip {
                    self.drag = Some(DragState {
                        start_x: pos.x,
                        start_scroll: self.scroll,
                        moved: false,
                    });
                }
            }
            Event::PointerMove { pos } => {
                if self.drag.is_some() {
                    let max = match ctx.engine() {
                        Some(engine) => self.max_scroll(engine, ctx.rect()),
                        None => 0.0,
                    };
                    if let Some(d) = self.drag.as_mut() {
                        let dx = pos.x - d.start_x;
                        if dx.abs() > DRAG_THRESHOLD {
                            d.moved = true;
                        }
                        if d.moved {
                            self.scroll = (d.start_scroll - dx).clamp(0.0, max);
                        }
                    }
                }
                if let Some(engine) = ctx.engine() {
                    self.hovered = self.tab_at(engine, ctx.rect(), *pos);
                }
                ctx.invalidate_paint();
            }
            Event::PointerLeave => {
                self.hovered = None;
                ctx.invalidate_paint();
            }
            Event::PointerUp {
                pos,
                button: PointerButton::Left,
                ..
            } => {
                // 拖动结束：滚动已生效，不把这次释放当点击（也不触发翻页键，
                // 即使指针恰好停在按钮上）。
                if self.drag.take().is_some_and(|d| d.moved) {
                    ctx.invalidate_paint();
                    return;
                }
                // 翻页键：点左 / 右键翻一页。
                if let Some(engine) = ctx.engine()
                    && let Some((l, r)) = self.overflow_buttons(engine, ctx.rect())
                {
                    let max = self.max_scroll(engine, ctx.rect());
                    let step = self.strip_rect(engine, ctx.rect()).size.width.max(1.0);
                    if l.contains(*pos) && self.scroll > 0.0 {
                        self.scroll = (self.scroll - step).clamp(0.0, max);
                        ctx.invalidate_paint();
                        ctx.set_handled();
                        return;
                    } else if r.contains(*pos) && self.scroll < max {
                        self.scroll = (self.scroll + step).clamp(0.0, max);
                        ctx.invalidate_paint();
                        ctx.set_handled();
                        return;
                    }
                }
                let before = self.selected;
                // 先取出命中结果，结束对 ctx 的不可变借用，再发动作。
                let hit = match ctx.engine() {
                    Some(engine) => self.tab_at(engine, ctx.rect(), *pos),
                    None => None,
                };
                if let Some(i) = hit {
                    self.select(i);
                    if self.selected != before {
                        ctx.emit(TabSelectionChanged(self.selected));
                        ctx.invalidate_paint();
                        ctx.request_anim_frame();
                    }
                    ctx.set_handled();
                }
            }
            Event::Scroll { dx, dy, .. } => {
                let (overflow, max) = match ctx.engine() {
                    Some(engine) => (
                        self.has_overflow(engine, ctx.rect()),
                        self.max_scroll(engine, ctx.rect()),
                    ),
                    None => (false, 0.0),
                };
                if overflow {
                    // 横向条：优先取 dx，普通滚轮只有 dy 时也横移。
                    let delta = if dx.abs() > 0.0 { *dx } else { *dy };
                    self.scroll = (self.scroll + delta).clamp(0.0, max);
                    ctx.invalidate_paint();
                    ctx.set_handled();
                }
            }
            Event::KeyDown { key, .. } => {
                // 空表：无相邻页签可切，也不得越界。
                if self.tabs.is_empty() {
                    return;
                }
                let last = self.tabs.len() - 1;
                let next = match key {
                    Key::Left => self.selected.saturating_sub(1),
                    Key::Right => (self.selected + 1).min(last),
                    _ => return,
                };
                if next != self.selected {
                    self.select(next);
                    ctx.emit(TabSelectionChanged(self.selected));
                    ctx.invalidate_paint();
                    ctx.request_anim_frame();
                }
                ctx.set_handled();
            }
            _ => {}
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        Some(kanesumi_element::AccessInfo::new(kanesumi_element::AccessRole::Group, String::from("页签"), self.tabs.get(self.selected).map(|t| t.label.clone()), None))
    }

    /// 合成项：每个页签一条 `TabItem`（带选中态）。
    ///
    /// 页签条对读屏此前只是一个「页签」分组 —— 读不到有几页、也读不到当前是哪一页。
    /// 几何来自 `paint` 缓存（宽度要量文字）；超出页签条可见区的页签裁到条内再上报。
    fn access_items(
        &self,
        rect: Rect,
        _theme: &kanesumi_core::MetroTheme,
    ) -> Vec<kanesumi_element::AccessItem> {
        let strip = Rect::new(
            rect.origin.x,
            rect.origin.y,
            rect.size.width,
            rect.size.height.min(self.header_height),
        );
        self.tabs
            .iter()
            .enumerate()
            .filter_map(|(i, tab)| {
                let r = *self.last_tab_rects.get(i)?;
                let bounds = r.intersect(strip)?;
                // 完全滚出可见区的页签不报（否则读屏读到看不见的页签）。
                if bounds.size.width < 2.0 {
                    return None;
                }
                let mut item = kanesumi_element::AccessItem::new(
                    kanesumi_element::AccessRole::TabItem,
                    tab.label.clone(),
                    bounds,
                );
                item.selected = Some(self.selected == i);
                Some(item)
            })
            .collect()
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Align, Insets, Key, LayoutProps, WidgetId};

    fn harness(props: LayoutProps) -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(400.0, 300.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroTabRow::new(vec![
                MetroTab::new("邮件"),
                MetroTab::new("日历"),
                MetroTab::new("人脉"),
            ]),
            props.with_h_align(Align::Start).with_v_align(Align::Start),
        );
        h.frame();
        (h, id)
    }

    /// 第 `i` 个页签的中心点（表面坐标）—— x 用累计标题宽推。
    fn tab_center(h: &TestHarness, id: WidgetId, i: usize) -> Point {
        let rect = h.rect(id);
        let row = h.tree.get::<MetroTabRow>(id).unwrap();
        let mut x = rect.origin.x;
        for k in 0..i {
            x += row.header_width(&h.engine, k);
        }
        x += row.header_width(&h.engine, i) / 2.0;
        Point::new(x, rect.origin.y + rect.size.height / 2.0)
    }

    #[test]
    fn click_selects_tab_and_reports() {
        let (mut h, id) = harness(LayoutProps::default());
        h.click_at(tab_center(&h, id, 2));
        assert_eq!(
            h.take::<TabSelectionChanged>(),
            vec![(id, TabSelectionChanged(2))]
        );
        assert_eq!(h.tree.get::<MetroTabRow>(id).unwrap().selected, 2);
        h.settle();
    }

    #[test]
    fn click_same_tab_reports_nothing() {
        let (mut h, id) = harness(LayoutProps::default());
        h.click_at(tab_center(&h, id, 0));
        assert!(h.take::<TabSelectionChanged>().is_empty(), "已选中不重复发动作");
        assert_eq!(h.tree.get::<MetroTabRow>(id).unwrap().selected, 0);
        h.settle();
    }

    #[test]
    fn arrow_keys_move_selection_and_tab_focuses() {
        let (mut h, id) = harness(LayoutProps::default());
        h.tab();
        assert_eq!(h.tree.focused(), Some(id));
        h.key(Key::Right);
        assert_eq!(h.tree.get::<MetroTabRow>(id).unwrap().selected, 1);
        h.key(Key::Right);
        assert_eq!(h.tree.get::<MetroTabRow>(id).unwrap().selected, 2);
        h.key(Key::Right); // 末页：不变、不发动作
        assert_eq!(h.tree.get::<MetroTabRow>(id).unwrap().selected, 2);
        h.key(Key::Left);
        assert_eq!(h.tree.get::<MetroTabRow>(id).unwrap().selected, 1);
        assert_eq!(
            h.take::<TabSelectionChanged>(),
            vec![
                (id, TabSelectionChanged(1)),
                (id, TabSelectionChanged(2)),
                (id, TabSelectionChanged(1)),
            ]
        );
        h.settle();
    }

    #[test]
    fn indicator_settles_after_selection() {
        let (mut h, id) = harness(LayoutProps::default());
        h.tab();
        h.key(Key::Right);
        // 切换后动画未稳态，settle 应能跑到稳态（管道贴 current）。
        assert!(h.tree.get::<MetroTabRow>(id).unwrap().selection_progress() < 1.0);
        h.settle();
        let p = h.tree.get::<MetroTabRow>(id).unwrap();
        assert!((p.selection_progress() - 1.0).abs() < 0.01, "稳态停在 current");
    }

    #[test]
    fn pointer_move_sets_and_leave_clears_hover() {
        let (mut h, id) = harness(LayoutProps::default());
        h.move_to(tab_center(&h, id, 1));
        h.frame();
        assert_eq!(h.tree.get::<MetroTabRow>(id).unwrap().hovered, Some(1));
        h.tree.pointer_leave();
        h.frame();
        assert_eq!(h.tree.get::<MetroTabRow>(id).unwrap().hovered, None);
    }

    #[test]
    fn sizes_and_passes_insurance_checks() {
        let (h, id) = harness(LayoutProps::default());
        assert!(h.rect(id).size.width > 0.0 && h.rect(id).size.height > 0.0);
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, Insets::ZERO);
    }

    #[test]
    fn squeezed_still_passes_insurance_checks() {
        // 页签按内容定宽、总宽可超控件宽；挤到 40 时 render 必须裁到 rect（§6）。
        let (h, id) = harness(LayoutProps::default().with_width(Some(40.0)));
        assert_eq!(h.rect(id).size.width, 40.0);
        h.assert_contained();
        h.assert_no_hit_outside(id);
        h.assert_paint_within(id, Insets::ZERO);
    }

    #[test]
    fn empty_tab_row_is_safe() {
        // P0-3 回归（树内路径）：空表 measure / 键盘 / 渲染都不得 panic。
        let mut h = TestHarness::new(200.0, 100.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroTabRow::default(),
            LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start),
        );
        h.frame();
        h.tab();
        assert_eq!(h.tree.focused(), Some(id));
        h.key(Key::Left);
        h.key(Key::Right);
        assert!(h.take::<TabSelectionChanged>().is_empty());
        h.assert_contained();
        h.assert_paint_within(id, Insets::ZERO);
    }

    #[test]
    fn disabled_ignores_input() {
        let (mut h, id) = harness(LayoutProps::default());
        h.tree.set_enabled(id, false);
        h.frame();
        h.click_at(tab_center(&h, id, 1));
        assert!(h.take::<TabSelectionChanged>().is_empty());
        assert_eq!(h.tree.get::<MetroTabRow>(id).unwrap().selected, 0);
        h.settle();
    }

    /// 六个中文页签塞进窄条 → 溢出。
    fn wide_harness(width: f32) -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(width, 120.0);
        let tabs: Vec<MetroTab> = (0..6).map(|i| MetroTab::new(format!("标签{i}"))).collect();
        let id = h.tree.insert_with(
            h.root(),
            MetroTabRow::new(tabs),
            LayoutProps::default().with_h_align(Align::Start).with_v_align(Align::Start),
        );
        h.frame();
        (h, id)
    }

    #[test]
    fn no_pager_when_not_overflowing() {
        let (h, id) = harness(LayoutProps::default());
        let row = h.tree.get::<MetroTabRow>(id).unwrap();
        assert!(!row.has_overflow(&h.engine, h.rect(id)));
        assert!(row.overflow_buttons(&h.engine, h.rect(id)).is_none());
    }

    #[test]
    fn overflow_shows_pager_and_right_click_scrolls() {
        let (mut h, id) = wide_harness(160.0);
        let right = {
            let row = h.tree.get::<MetroTabRow>(id).unwrap();
            assert!(row.has_overflow(&h.engine, h.rect(id)), "总宽应超可用宽");
            row.overflow_buttons(&h.engine, h.rect(id))
                .expect("溢出应有翻页键")
                .1
        };
        assert_eq!(h.tree.get::<MetroTabRow>(id).unwrap().scroll, 0.0);
        h.click_at(right.center());
        assert!(
            h.tree.get::<MetroTabRow>(id).unwrap().scroll > 0.0,
            "点右键应横向翻页"
        );
        h.assert_paint_within(id, Insets::ZERO);
    }

    #[test]
    fn selecting_last_tab_scrolls_it_into_view() {
        // 宽 240：单个页签窄于页签条（160），可完整滚入。
        let (mut h, id) = wide_harness(240.0);
        h.tree.edit::<MetroTabRow, _>(id, |r, _| r.select(5));
        h.frame();
        let row = h.tree.get::<MetroTabRow>(id).unwrap();
        let rect = h.rect(id);
        let strip = row.strip_rect(&h.engine, rect);
        let last = row.tabs.len() - 1;
        let start = row.tab_offset(&h.engine, last);
        let end = start + row.header_width(&h.engine, last);
        assert!(start >= row.scroll - 0.01, "选中页签左缘应在视口内");
        assert!(
            end <= row.scroll + strip.size.width + 0.01,
            "选中页签右缘应完全可见（end={end}, 视口右={}）",
            row.scroll + strip.size.width
        );
    }

    #[test]
    fn wheel_scrolls_horizontally() {
        let (mut h, id) = wide_harness(160.0);
        let c = h.rect(id).center();
        h.tree
            .scroll(c, 40.0, 0.0, kanesumi_element::Modifiers::NONE);
        h.frame();
        assert!(h.tree.get::<MetroTabRow>(id).unwrap().scroll > 0.0);
    }

    #[test]
    fn drag_scrolls_without_selecting() {
        let (mut h, id) = wide_harness(160.0);
        let rect = h.rect(id);
        let p0 = Point::new(rect.origin.x + 80.0, rect.center().y);
        let m = kanesumi_element::Modifiers::NONE;
        let p1 = Point::new(p0.x - 60.0, p0.y);
        h.tree.pointer_down(p0, kanesumi_element::PointerButton::Left, m);
        h.tree.pointer_move(p1);
        h.tree.pointer_up(p1, kanesumi_element::PointerButton::Left, m);
        h.frame();
        assert!(
            h.tree.get::<MetroTabRow>(id).unwrap().scroll > 0.0,
            "左拖应向右滚"
        );
        assert!(h.take::<TabSelectionChanged>().is_empty(), "拖动不应选中");
    }

    #[test]
    fn compact_style_uses_15px_title() {
        let row = MetroTabRow::new(vec![MetroTab::new("常规")]).with_compact(true);
        assert_eq!(row.style().size, 15.0);
        assert_eq!(MetroTabRow::header_style().size, 24.0, "展开态仍是 24");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn header_height_matches_spec() {
        assert_eq!(MetroTabRow::default().header_height, 48.0);
        assert_eq!(MetroTabRow::header_style().size, 24.0);
    }

    /// P0-3 回归：空 TabRow 渲染不得 panic（旧实现 `geoms[self.selected]` 越界）。
    #[test]
    fn empty_tab_row_render_is_noop() {
        let Some(engine) = find_engine() else { return };
        let row = MetroTabRow::default();
        let mut scene = Scene::default();
        row.render(
            &MetroTheme::ether_dark(),
            &engine,
            Rect::new(0.0, 0.0, 300.0, 48.0),
            &mut scene,
        );
        assert!(scene.is_empty(), "空表不得产生任何命令");
    }

    /// P0-3 回归：`selected`/`prev_selected` 是 pub 字段，App 可改成任意值 → 必须夹紧。
    #[test]
    fn out_of_range_selection_is_clamped() {
        let Some(engine) = find_engine() else { return };
        let mut row = MetroTabRow::new(vec![MetroTab::new("A"), MetroTab::new("B")]);
        row.selected = 99;
        row.prev_selected = 99;
        let mut scene = Scene::default();
        row.render(
            &MetroTheme::ether_dark(),
            &engine,
            Rect::new(0.0, 0.0, 300.0, 48.0),
            &mut scene,
        );
        assert!(!scene.is_empty());
    }

    /// P0-2 回归：容器语义 = 裁到自身矩形（成对 PushClip/PopClip）。
    #[test]
    fn tab_row_clips_to_its_rect() {
        let Some(engine) = find_engine() else { return };
        let row = MetroTabRow::new(vec![MetroTab::new("Home"), MetroTab::new("Settings")]);
        let rect = Rect::new(10.0, 5.0, 300.0, 48.0);
        let mut scene = Scene::default();
        row.render(&MetroTheme::ether_dark(), &engine, rect, &mut scene);
        assert!(
            matches!(scene.commands.first(), Some(kanesumi_canvas::SceneCommand::PushClip { rect: r }) if *r == rect)
        );
        assert!(matches!(
            scene.commands.last(),
            Some(kanesumi_canvas::SceneCommand::PopClip)
        ));
    }

    /// P0-1 回归：页签标签是单行省略号（旧实现给 header_height 高的框 + 默认换行 → 会折行）。
    #[test]
    fn tab_labels_are_single_line_ellipsis() {
        let Some(engine) = find_engine() else { return };
        let row = MetroTabRow::new(vec![MetroTab::new("标签很长很长很长很长很长")]);
        let mut scene = Scene::default();
        row.render(
            &MetroTheme::ether_dark(),
            &engine,
            Rect::new(0.0, 0.0, 300.0, 48.0),
            &mut scene,
        );
        assert!(scene.commands.iter().any(|c| matches!(
            c,
            kanesumi_canvas::SceneCommand::Text {
                wrap: false,
                max_lines: Some(1),
                overflow: kanesumi_canvas::TextOverflow::Ellipsis,
                ..
            }
        )));
    }

    #[test]
    fn tab_at_maps_x() {
        let Some(engine) = find_engine() else { return };
        let row = MetroTabRow::new(vec![MetroTab::new("Mail"), MetroTab::new("Calendar")]);
        let w0 = row.header_width(&engine, 0);
        // rect 有非零 origin，验证内部相对化正确
        let rect = Rect::new(50.0, 100.0, 400.0, 48.0);
        assert_eq!(
            row.tab_at(&engine, rect, Point::new(50.0 + 1.0, 100.0 + 10.0)),
            Some(0)
        );
        assert_eq!(
            row.tab_at(&engine, rect, Point::new(50.0 + w0 + 2.0, 100.0 + 10.0)),
            Some(1)
        );
        // rect 外
        assert_eq!(
            row.tab_at(&engine, rect, Point::new(10.0, 10.0)),
            None,
            "点在 rect 外应返回 None"
        );
        // rect 内但 x 超过所有 header 宽度
        assert_eq!(
            row.tab_at(&engine, rect, Point::new(400.0, 110.0)),
            None,
            "命中失败应返回 None"
        );
    }

    #[test]
    fn selected_draws_pipe_only_on_selected() {
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let mut row = MetroTabRow::new(vec![MetroTab::new("Mail"), MetroTab::new("Calendar")]);
        row.select(1);
        // V17：动画驱动后管道始终画（滑行插值），不再分"选中才画"；
        // 稳态推进后位置落在 current。
        for _ in 0..120 {
            row.update(1.0 / 60.0);
        }
        let mut scene = Scene::default();
        row.render(
            &theme,
            &engine,
            Rect::new(0.0, 0.0, 300.0, 48.0),
            &mut scene,
        );
        let pipes = scene
            .commands
            .iter()
            .filter(|c| matches!(c, kanesumi_canvas::SceneCommand::FillRect { .. }))
            .count();
        assert_eq!(pipes, 1, "画且只画一条管道");
    }

    #[test]
    fn select_out_of_range_ignored() {
        let mut row = MetroTabRow::new(vec![MetroTab::new("A")]);
        row.select(5);
        assert_eq!(row.selected, 0);
    }

    #[test]
    fn select_starts_pipe_slide_from_prev_to_current() {
        // V17：Default 时无动画，progress 稳态在 1.0（管道贴 current 上，因 prev==cur
        // render 分支不看 progress）。select(new) 才 jump_to(0.0) + set_target(1.0) 起滑，
        // 首帧 progress=0（管道在 prev），若干 update 后 progress→1（管道到 current）。
        let Some(engine) = find_engine() else { return };
        let theme = MetroTheme::ether_dark();
        let mut row = MetroTabRow::new(vec![
            MetroTab::new("Mail"),
            MetroTab::new("Calendar"),
            MetroTab::new("People"),
        ]);
        assert!((row.selection_progress() - 1.0).abs() < 1e-6, "Default 稳态 progress=1");
        row.select(2);
        // 刚 select，progress = 0，管道应在 prev（0）位。
        assert_eq!(row.prev_selected, 0);
        assert!((row.selection_progress() - 0.0).abs() < 1e-6);
        let mut scene0 = Scene::default();
        row.render(
            &theme,
            &engine,
            Rect::new(0.0, 0.0, 600.0, 48.0),
            &mut scene0,
        );
        // 稳态推进
        for _ in 0..120 {
            row.update(1.0 / 60.0);
        }
        assert!((row.selection_progress() - 1.0).abs() < 0.01);
        let mut scene1 = Scene::default();
        row.render(
            &theme,
            &engine,
            Rect::new(0.0, 0.0, 600.0, 48.0),
            &mut scene1,
        );
        // 从两次 render 提取 pipe x（最后一个 FillRect）
        let pipe_x = |s: &Scene| {
            s.commands
                .iter()
                .rev()
                .find_map(|c| match c {
                    kanesumi_canvas::SceneCommand::FillRect { rect, .. } => Some(rect.origin.x),
                    _ => None,
                })
                .unwrap()
        };
        let x_start = pipe_x(&scene0);
        let x_end = pipe_x(&scene1);
        assert!(
            x_end > x_start,
            "管道应从 prev tab（0）滑到 current tab（2）：x_start={x_start}, x_end={x_end}"
        );
    }

    #[test]
    fn select_same_index_is_noop() {
        let mut row = MetroTabRow::new(vec![MetroTab::new("A"), MetroTab::new("B")]);
        row.select(1);
        row.update(1.0);
        assert!((row.selection_progress() - 1.0).abs() < 0.01);
        // 再 select 1 —— 幂等，不应重启动画
        row.select(1);
        assert!((row.selection_progress() - 1.0).abs() < 0.01);
    }

    #[test]
    fn header_style_carries_negative_letter_spacing() {
        // V16: header_style 应带 −0.025em 字距（UWP CharacterSpacing=−25）
        let s = MetroTabRow::header_style();
        assert!((s.letter_spacing_em - (-0.025)).abs() < 1e-6);
        // 24px × −0.025 = −0.6 px/字
        assert!((s.letter_spacing_px() - (-0.6)).abs() < 1e-6);
    }

    #[test]
    fn header_width_reflects_letter_spacing() {
        // V16: header_width（含字距）应 < 无字距 measure（负字距收紧）
        let Some(engine) = find_engine() else { return };
        let row = MetroTabRow::new(vec![MetroTab::new("邮件")]);
        let style = MetroTabRow::header_style();
        let w_spaced = row.header_width(&engine, 0);
        let w_raw = engine.measure("邮件", style.size) + 24.0;
        assert!(
            w_spaced < w_raw,
            "字距 −0.025em 应收紧宽度：w_spaced={w_spaced}, w_raw={w_raw}"
        );
        // 差异 = n_chars × letter_spacing_px = 2 × −0.6 = −1.2
        assert!((w_spaced - w_raw - (2.0 * -0.6)).abs() < 0.01);
    }

    // ── 无障碍合成项（TabItem）────────────────────────────────────────────

    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Align, LayoutProps, WidgetId};

    /// 本模块独立的页签条夹具（三页签）。
    fn tab_fixture(props: LayoutProps) -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(400.0, 300.0);
        let id = h.tree.insert_with(
            h.root(),
            MetroTabRow::new(vec![
                MetroTab::new("邮件"),
                MetroTab::new("日历"),
                MetroTab::new("人脉"),
            ]),
            props.with_h_align(Align::Start).with_v_align(Align::Start),
        );
        h.frame();
        (h, id)
    }

    #[test]
    fn access_items_report_each_tab_with_selection() {
        let (mut h, id) = tab_fixture(LayoutProps::default());
        h.tree.edit::<MetroTabRow, _>(id, |t, _| t.selected = 1);
        h.frame();

        let snap = h.access_snapshot();
        let node = snap.find(id).expect("页签条在快照内");
        let names: Vec<&str> = node.items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, vec!["邮件", "日历", "人脉"], "三个页签各报一条");
        assert!(
            node.items
                .iter()
                .all(|i| i.role == kanesumi_element::AccessRole::TabItem),
            "角色 = TabItem"
        );
        let selected: Vec<&str> = node
            .items
            .iter()
            .filter(|i| i.selected == Some(true))
            .map(|i| i.name.as_str())
            .collect();
        assert_eq!(selected, vec!["日历"], "当前页带 selected");
        h.assert_access_contract();
    }

    #[test]
    fn access_items_skip_tabs_scrolled_out_of_the_strip() {
        // 窄宽度 + 大滚动：靠前的页签滚出可见区后不再上报。
        let (mut h, id) = tab_fixture(LayoutProps::default().with_width(Some(120.0)));
        h.tree.edit::<MetroTabRow, _>(id, |t, _| t.scroll = 400.0);
        h.frame();

        let snap = h.access_snapshot();
        let node = snap.find(id).expect("页签条在快照内");
        let names: Vec<&str> = node.items.iter().map(|i| i.name.as_str()).collect();
        assert!(
            names.len() < 3,
            "滚出可见区的页签不再上报：{names:?}"
        );
        for item in &node.items {
            assert!(
                item.bounds.origin.x >= node.bounds.origin.x - 0.5
                    && item.bounds.right() <= node.bounds.right() + 0.5,
                "合成项裁到页签条内：{} {:?} ⊄ {:?}",
                item.name,
                item.bounds,
                node.bounds
            );
        }
        h.assert_access_contract();
    }
    #[test]
    fn app_tabs_split_width_equally() {
        let Some(engine) = find_engine() else { return };
        let row = MetroTabRow::new(vec![
            MetroTab::new("首页"),
            MetroTab::new("文档"),
            MetroTab::new("设置"),
        ])
        .with_app_tabs(TabIndicator::Top);
        let rect = Rect::new(0.0, 0.0, 300.0, 48.0);
        let cells = row.tab_rects(&engine, rect);
        assert_eq!(cells.len(), 3);
        for c in &cells {
            assert!((c.size.width - 100.0).abs() < 0.01);
            assert!((c.size.height - 48.0).abs() < 0.01);
        }
        assert!((cells[2].origin.x - 200.0).abs() < 0.01);
        assert!(!row.has_overflow(&engine, rect));
        assert!(row.overflow_buttons(&engine, rect).is_none());
    }

    #[test]
    fn app_tabs_hit_each_cell() {
        let Some(engine) = find_engine() else { return };
        let row = MetroTabRow::new(vec![MetroTab::new("A"), MetroTab::new("B")])
            .with_app_tabs(TabIndicator::Bottom);
        let rect = Rect::new(0.0, 0.0, 200.0, 48.0);
        assert_eq!(row.tab_at(&engine, rect, Point::new(10.0, 20.0)), Some(0));
        assert_eq!(row.tab_at(&engine, rect, Point::new(150.0, 20.0)), Some(1));
        assert_eq!(row.tab_at(&engine, rect, Point::new(-5.0, 20.0)), None);
    }

    #[test]
    fn app_tabs_measure_fills_available_width() {
        let Some(engine) = find_engine() else { return };
        let row = MetroTabRow::new(vec![MetroTab::new("A"), MetroTab::new("B")])
            .with_app_tabs(TabIndicator::None);
        let cells = row.tab_rects(&engine, Rect::new(0.0, 0.0, 400.0, 48.0));
        assert!((cells[0].size.width - 200.0).abs() < 0.01);
    }

    /// 回归：宿主给的 rect 矮于 header_height 时（卡片槽位 42 px），底部指示条
    /// 仍须画在 rect 内 —— 旧式 `origin + header_height - 4` 会越界被整条裁掉。
    #[test]
    fn app_tab_indicator_stays_inside_short_rect() {
        let Some(engine) = find_engine() else { return };
        let row = MetroTabRow::new(vec![MetroTab::new("A"), MetroTab::new("B")])
            .with_app_tabs(TabIndicator::Bottom);
        let theme = MetroTheme::ether_dark();
        let rect = Rect::new(0.0, 0.0, 200.0, 42.0);
        let mut scene = Scene::default();
        row.render(&theme, &engine, rect, &mut scene);
        let pipes: Vec<Rect> = scene
            .commands
            .iter()
            .filter_map(|cmd| match cmd {
                kanesumi_canvas::SceneCommand::FillRect { rect, color, .. }
                    if color == &theme.colors.primary =>
                {
                    Some(*rect)
                }
                _ => None,
            })
            .collect();
        assert_eq!(pipes.len(), 1, "指示条缺失");
        assert!(pipes[0].bottom() <= rect.bottom() + 0.01);
        assert!(pipes[0].origin.y >= rect.origin.y);
        assert!((pipes[0].size.width - 100.0).abs() < 0.01);
    }

    #[test]
    fn selection_animation_reports_until_settled() {
        let mut row = MetroTabRow::new(vec![MetroTab::new("A"), MetroTab::new("B")]);
        assert!(!row.is_animating(), "初始稳态");
        row.select(1);
        assert!(row.is_animating(), "select 后应续帧");
        for _ in 0..40 {
            row.update(1.0 / 60.0);
        }
        assert!(!row.is_animating(), "0.25s 后应到稳态");
    }

    /// tp-g2b：高对比五态取色（Pivot L2677–2692；正典 §Ⅵ-4 乙族）。
    #[test]
    fn high_contrast_five_states_match_canon() {
        let Some(engine) = find_engine() else { return };
        use kanesumi_core::HighContrastPalette;
        use kanesumi_canvas::SceneCommand;
        let p = HighContrastPalette::HC_BLACK;
        let theme = MetroTheme::high_contrast(p);
        let rect = Rect::new(0.0, 0.0, 320.0, 48.0);

        let render = |selected: usize, hovered: Option<usize>, state: crate::state::ControlState| {
            let mut row = MetroTabRow::new(vec![MetroTab::new("A"), MetroTab::new("B")]);
            row.selected = selected;
            row.prev_selected = selected;
            row.hovered = hovered;
            row.state = state;
            let mut scene = Scene::default();
            row.render(&theme, &engine, rect, &mut scene);
            let fills: Vec<_> = scene.commands.iter().filter_map(|c| match c {
                SceneCommand::FillRect { color, .. } => Some(*color),
                _ => None,
            }).collect();
            let texts: Vec<_> = scene.commands.iter().filter_map(|c| match c {
                SceneCommand::Text { color, .. } => Some(*color),
                _ => None,
            }).collect();
            (fills, texts)
        };

        let (fills, texts) = render(0, None, crate::state::ControlState::Normal);
        assert!(fills.contains(&p.highlight), "选中页签底 = Highlight");
        assert_eq!(texts[0], p.highlight_text, "选中页签字 = HighlightText");
        assert!(texts.contains(&p.button_text), "未选中页签字 = ButtonText");

        let (fills, texts) = render(0, Some(1), crate::state::ControlState::Normal);
        assert!(fills.contains(&p.highlight), "悬停底 = Highlight");
        assert_eq!(texts[1], p.highlight_text, "悬停字 = HighlightText");

        let (fills, texts) = render(0, Some(1), crate::state::ControlState::Pressed);
        assert!(fills.contains(&p.highlight), "按下底 = Highlight");
        assert_eq!(texts[1], p.highlight_text, "按下字 = HighlightText");

        let (fills, texts) = render(1, None, crate::state::ControlState::Normal);
        assert!(fills.contains(&p.highlight), "选中底 = Highlight");
        assert!(fills.contains(&p.highlight_text), "选中管道 = HighlightText");
        assert_eq!(texts[1], p.highlight_text, "选中字 = HighlightText");

        let (fills, texts) = render(0, None, crate::state::ControlState::Disabled);
        assert!(!fills.contains(&p.highlight), "禁用无 Highlight 底");
        assert!(texts.iter().all(|c| *c == p.gray_text), "禁用字 = GrayText");
    }
}

