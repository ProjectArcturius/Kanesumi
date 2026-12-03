# tp-g2b：高对比实现（portal `contrast` → 8 系统色 → 控件状态）

> 分支 `tp/g2b`，基于 `main` `55bacf9`（第四轮成书提交）。任务书
> `docs/third_party/tasks/tp-g2b-high-contrast-impl.md`；正典 Ether `docs/KANESUMI_DESIGN.md` §Ⅵ；
> 取证 `docs/research/high_contrast/README.md` 与 `mapping.md`。

## §0 结论

高对比已从「门户读到 `contrast` 但无人消费」接通到 **色板 → 主题 → 8 个核心控件状态**：
`kanesumi-core` 新增 8 色色板（四套 Windows `.theme` 原值）、`MetroTheme::high_contrast` 与可查询标记；
harness 按 `Appearance.contrast == High` 换主题（色板只走一个 Override 入口）；控件按正典 §Ⅵ-4
归甲 / 乙两族改状态色，并完成「tint 改实色、透明边框改 ButtonText、浮出层不画 Elevation」三项结构改动。
`ColorScheme` **未新增变体**，Ether 六个 crate 对本分支的只读编译通过。

**未完成**：GNOME 真实高对比会话截图（本机为 Plasma，按任务书禁止改用户会话设置）；
GalleryApp 八个整页的 HC 结构扫描（`GalleryApp` 无公开主题注入点，改 `kanesumi-gallery/src/app.rs`
超出任务书「允许改动」）。替代证据：8 核心控件合成场景 + gallery 公开 `render_demo_scene` 的结构断言，
以及四类控件页的离线 PNG（§8）。详见 §9 四态。

## §1 做了什么

1. **色板**（`kanesumi-core/src/high_contrast.rs`，新文件）
   - `HighContrastPalette`：8 字段，顺序 `window / window_text / hotlight / gray_text /
     highlight / highlight_text / button_text / button_face`（UWP 命名）。
   - 四套关联常量 `HC_BLACK` / `HC_WHITE` / `HC_1` / `HC_2`，每项注释写 `.theme` 行号；
     数值照抄取证 §2.2：
     - `HC_BLACK`（`hcblack.theme` L28–38）：Window `#202020`、WindowText `#FFFFFF`、
       Hotlight `#75E9FC`、GrayText `#A6A6A6`、Highlight `#8EE3F0`、HighlightText `#263B50`、
       ButtonText `#FFFFFF`、ButtonFace `#202020`。
     - `HC_WHITE`（`hcwhite.theme` L28–38）：`#FFFAEF` / `#3D3D3D` / `#1C5E75` / `#676767` /
       `#903909` / `#FFF5E3` / `#202020` / `#FFFAEF`。
     - `HC_1`（`hc1.theme` L28–38）：`#2D3236` / `#FFFFFF` / `#70EBDE` / `#A6A6A6` /
       `#A1BFDE` / `#212D3B` / `#B6F6F0` / `#2D3236`。
     - `HC_2`（`hc2.theme` L28–38）：`#000000` / `#FFFFFF` / `#8080FF` / `#A6A6A6` /
       `#D6B4FD` / `#2B2B2B` / `#FFEE32` / `#000000`。
   - `PRESETS` 四套数组、`from_name()` 解析（`black` / `white` / `1` / `2`，未知不猜）、
     `scheme()` 按窗口底亮度归到既有 `ColorScheme`（不新增变体）。
2. **主题**（`kanesumi-core/src/{theme,colors,status,indicator}.rs`）
   - `MetroTheme::high_contrast(palette)`、`is_high_contrast()`、`high_contrast_palette()`；
     `MetroTheme` 新增 `high_contrast: Option<HighContrastPalette>` 字段（结构体本就
     `#[non_exhaustive]`）。遮罩 = `Window × 0.6`。
   - `MetroColors::high_contrast` / `StatusColors::high_contrast` / `MetroIndication::high_contrast`
     按角色表填色；完整对照见 §3。
3. **接线**（`kanesumi-harness/src/system_theme.rs`）
   - `theme_from`：`Appearance.contrast == High` → `MetroTheme::high_contrast(palette)`；
     色板由唯一 Override 入口 `KANESUMI_HC_PALETTE` 选择，缺省 `HC_BLACK`，未知值回退缺省
     （登记 `CANON_VS_TEMPORARY.md` T55）。同一份外观重新解析即切换，与深浅走同一条 `theme_from`
     通路；新增单测 `high_contrast_pref_selects_theme_and_palette` 与
     `contrast_change_switches_theme_immediately`。
4. **控件**（13 个文件 + 内部 `hc.rs`，见 §5）
   - 甲族：Button、TextBox、CheckBox、Switch、ComboBox 触发器。
   - 乙族：IconButton、List 行、MenuFlyout（`MetroDropdownMenu`）、ComboBox 项、TabRow、菜单栏项路径。
   - 结构三件：tint 改实色（`MetroIndication::high_contrast` 全部实色 + 甲族不叠 tint）；
     透明边框改 ButtonText（按钮 / 文本框 / 下拉框 / 菜单面板，补边规则按取证 §4-3）；
     浮出层不画 Elevation（`popup::render_panel_base`、`MetroSurface::render_for_theme`、Dialog）。
   - 焦点框：新增 `focus::draw_focus_ring_colors`，高对比外 ButtonText、内 ButtonFace
     （正典 §Ⅵ-3）。

## §2 新增公共项清单（对照 `docs/API_SURFACE.txt` diff）

新增类型 / 常量：

```text
HighContrastPalette（8 个 Color 字段，[NE]）
HC_BLACK / HC_WHITE / HC_1 / HC_2（HighContrastPalette 关联常量）
HighContrastPalette::PRESETS
HighContrastPalette::from_name(&str) -> Option<Self>
HighContrastPalette::scheme() -> ColorScheme
MetroTheme::high_contrast(HighContrastPalette) -> MetroTheme
MetroTheme::is_high_contrast(&self) -> bool
MetroTheme::high_contrast_palette(&self) -> Option<HighContrastPalette>
MetroTheme.high_contrast: Option<HighContrastPalette>
focus::draw_focus_ring_colors(scene, outer, inner, rect, corner)
MetroButton::high_contrast_border(&self, theme) -> Option<Color>
MetroSelectorFlyout.state: ControlState（非穷尽结构体新增字段）
MetroTabRow.state: ControlState（非穷尽结构体新增字段）
```

`api_surface` 逐行 diff（原样）：

```diff
@@ -17,6 +17,14 @@ Color.a: f32
 Color.b: f32
 Color.g: f32
 Color.r: f32
+HighContrastPalette.button_face: Color [NE]
+HighContrastPalette.button_text: Color [NE]
+HighContrastPalette.gray_text: Color [NE]
+HighContrastPalette.highlight: Color [NE]
+HighContrastPalette.highlight_text: Color [NE]
+HighContrastPalette.hotlight: Color [NE]
+HighContrastPalette.window: Color [NE]
+HighContrastPalette.window_text: Color [NE]
 InteractionSettings.double_click_ms: u32 [NE]
@@ -52,6 +60,7 @@ MetroIndication.secondary_opacity: f32 [NE]
 MetroIndication.subtle_tint: Color [NE]
 MetroTheme.accent: Accent [NE]
 MetroTheme.colors: MetroColors [NE]
+MetroTheme.high_contrast: Option<HighContrastPalette> [NE]
 MetroTheme.indication: MetroIndication [NE]
@@ -196,6 +205,10 @@ pub const GESTURE_MIN_VELOCITY: f64 = 30.0;
 pub const GRID_BOTTOM: f32 = 8.0;
 pub const GRID_PAD: f32 = 12.0;
+pub const HC_1: Self = Self {
+pub const HC_2: Self = Self {
+pub const HC_BLACK: Self = Self {
+pub const HC_WHITE: Self = Self {
 pub const HOVER_TOLERANCE_PX: f32 = 2.0;
@@ -234,6 +247,7 @@ pub const PATH_BAR_GAP: f32 = 4.0;
 pub const PATH_BAR_H: f32 = 28.0;
 pub const PATH_BAR_MIN_SEGMENT_W: f32 = 24.0;
 pub const PATH_BAR_PAD_H: f32 = 12.0;
+pub const PRESETS: [Self; 4] = [Self::HC_BLACK, Self::HC_WHITE, Self::HC_1, Self::HC_2];
 pub const SCROLL_BY_BASELINE_VELOCITY: f64 = 30.0;
@@ -355,11 +369,15 @@ pub fn for_scheme(scheme: ColorScheme) -> Self {
 pub fn for_scheme(scheme: ColorScheme, accent: Accent) -> Self {
 pub fn from_base(base: Color) -> Self {
 pub fn from_hex(hex: u32) -> Self {
+pub fn from_name(name: &str) -> Option<Self> {
 pub fn grab(&mut self, t: f64) {
+pub fn high_contrast(palette: HighContrastPalette) -> Self {
+pub fn high_contrast_palette(&self) -> Option<HighContrastPalette> {
 pub fn hsv(h: f32, s: f32, v: f32) -> Color {
@@ pub fn is_empty(&self) -> bool {
+pub fn is_high_contrast(&self) -> bool {
@@ pub fn sample(&self, t: f64) -> (f64, f64) {
+pub fn scheme(self) -> crate::ColorScheme {
@@ pub struct Color {
+pub struct HighContrastPalette { [NE]
@@ pub use geometry::{CornerRadius, Point, Rect, Size};
+pub use high_contrast::HighContrastPalette;
@@ MetroSelectorFlyout.selected: Option<usize> [NE]
+MetroSelectorFlyout.state: crate::state::ControlState [NE]
@@ MetroTabRow.selected: usize [NE]
+MetroTabRow.state: crate::state::ControlState [NE]
@@ pub fn draw_focus_ring(
+pub fn draw_focus_ring_colors(
@@ pub fn hide(&mut self) {
+pub fn high_contrast_border(&self, theme: &MetroTheme) -> Option<kanesumi_core::Color> {
```

（完整 diff 由 `git diff docs/API_SURFACE.txt` 可复现；上面是按节选的原行。）

## §3 `MetroColors` / `StatusColors` / `MetroIndication` 字段 → 角色对照

| 字段 | 高对比取值 | 角色 / 依据 |
|---|---|---|
| `background` | Window | 页面底（R1；`PageBackground*`） |
| `surface` | ButtonFace | 中性分层里的控件面 / 弹层面（`Background*`）；四套 Windows 色板里与 Window 同值 |
| `surface_variant` | ButtonFace | 同上（高对比不分层） |
| `divider` | ButtonText | 边框 / 分隔线（`Foreground*`） |
| `primary` / `primary_hover` / `primary_pressed` | Highlight | 强调色全部用途（`HighlightAccent` / R12） |
| `on_primary` | HighlightText | 落在 Highlight 上的字（`HighlightAlt*`） |
| `on_background` | WindowText | 页面正文（`PageText*`） |
| `on_surface` | ButtonText | 控件文字（`Foreground*`） |
| `on_surface_variant` | ButtonText | 高对比没有「次级文字」档，`Foreground*` 整族坍缩 |
| `selection_tint` | Highlight（实色） | 行选中 / 下拉选中（R6；`HighlightListAccent*`） |
| `text_selection_tint` | Highlight（实色） | 文本选区（R6；`TextControlSelectionHighlightColor`） |
| `track_subtle` | Window | ProgressBar 轨道底（`ProgressBarBackground`） |
| `focus_stroke` | ButtonText | 焦点框外圈（`FocusVisualPrimary`） |
| `control_fill` | ButtonFace | 控件面（`ButtonBackground`） |
| `control_stroke` / `control_stroke_strong` | ButtonText | 可见边框 / 勾选外圈（`Foreground*`） |

`StatusColors`（正典 §Ⅵ-4「强调色与状态色」）：

| 字段 | 高对比取值 | 依据 |
|---|---|---|
| `success` / `caution` / `critical` | HighlightText | 严重度图标字形（InfoBar 图标底 Highlight，R13） |
| `success_background` / `caution_background` / `critical_background` / `neutral_background` | Window | 四种严重度面板底统一 Window（R13） |
| `neutral` | WindowText | 中性正文 |
| `solid_neutral` | ButtonFace | 实心中性填充 |
| `attention_background` | Highlight | attention 即 accent，accent → Highlight |
| `error_fill` | Hotlight | 进度条错误（R13） |
| `danger_fill` | Highlight | **归不进角色**：UWP 无 SwipeItem Danger 高对比取值（取证 §5-7），归到交互高亮，保证可辨实心填充 |

⚠ **StatusColors 的两处不精确**（InfoBar 未逐个改，列入 tp-g2c）：
1. `success/caution/critical` 在 `InfoBarSeverity::colors` 里被当作**图标块底色**用（不是字形色），
   而 R13 要的是「块 Highlight、字形 HighlightText」。本轮取 HighlightText 作块底时，
   InfoBar 自带的 `most_readable_on` 会在块上取白字 —— 可读，但块色与 R13 不同色。
2. `spellcheck` 用 `critical` 画错误下划线；高对比下是 HighlightText 实色，可辨但非一手源指定色
   （一手源只有「错误文字 WindowText」，没有错误下划线键）。
两处都要在 tp-g2c 逐控件收口，不得把本轮取值当成 InfoBar 的正典外观。

`MetroIndication`：`hover_tint` / `press_tint` / `press_subtle_tint` / `subtle_tint` 全为
Highlight 实色；`disabled_opacity` / `base_medium_high` / `base_medium` / `base_medium_low` /
`secondary_opacity` / `inactive_opacity` / `placeholder_focused_opacity` 全为 1.0（否则会产出
半透明字，违反正典 §Ⅵ-5 第 1 条）；`focus_stroke` = ButtonText。

## §4 各控件状态表（正典 §Ⅵ-4 + 取证 §3.2）

| 控件 | 族 | 静止 | 悬停 / 按下 | 选中 / 开 | 禁用 |
|---|---|---|---|---|---|
| Button | 甲 | ButtonFace / ButtonText / 边 ButtonText | 底不变，字边 Highlight | —（Accent 也取 ButtonFace） | 底 ButtonFace，字边 GrayText |
| TextBox | 甲 | ButtonFace / ButtonText / 边 ButtonText | 边 Highlight，字不变 | 聚焦：边 Highlight + ButtonText/ButtonFace 焦点环 | 字边 GrayText |
| CheckBox | 甲 | 透明 / 框线 ButtonText | 框线 Highlight（按下填充 ButtonFace） | 填充 Highlight + 勾 HighlightText；选中 + 悬停反相 ButtonFace/ButtonText | 字 / 框线 / 勾 GrayText |
| Switch | 甲 | 关：透明轨道 + ButtonText 边 + ButtonText 钮 | 关：边钮 Highlight；按下轨道 Highlight | 开：轨道 Highlight + 钮 HighlightText；开 + 悬停反相 | 开：GrayText 轨道、Window 钮；关：GrayText |
| ComboBox 触发器 | 甲 | ButtonFace / ButtonText / 边 ButtonText | 悬停底 Window、边 Highlight；按下底 ButtonFace、边 Highlight | 键盘焦点：底 Highlight + 字 HighlightText | 字边 GrayText |
| IconButton | 乙 | 透明 / ButtonText | Highlight / HighlightText | 子菜单开同悬停 | 透明 / GrayText |
| List 行 | 乙 | 透明 / ButtonText | Highlight / HighlightText | Highlight / HighlightText | GrayText + 整行 0.55（白名单） |
| MenuFlyout 项 | 乙 | 透明 / ButtonText | Highlight / HighlightText | 勾选项同选中 | GrayText |
| ComboBox 项 | 乙 | 透明 / ButtonText | Highlight / HighlightText | Highlight / HighlightText | —（控件未建模项级禁用） |
| TabRow | 乙 | 透明 / ButtonText | Highlight / HighlightText | Highlight / HighlightText，管道 HighlightText | GrayText |

## §5 改动文件

- `kanesumi-core/src/high_contrast.rs`（新）、`lib.rs`、`colors.rs`、`status.rs`、`indicator.rs`、`theme.rs`
- `kanesumi-harness/src/system_theme.rs`
- `kanesumi-controls/src/hc.rs`（新，内部族 / 状态表）、`button.rs`、`text_box.rs`、`check_box.rs`、
  `switch.rs`、`list.rs`、`dropdown_menu.rs`、`selector_flyout.rs`、`tab_row.rs`、`icon_button.rs`、
  `popup.rs`、`surface.rs`、`dialog.rs`、`focus.rs`
- `kanesumi-gallery/examples/hc_pages.rs`（新，离屏四类页 + 结构扫描）
- `docs/API_SURFACE.txt`、`docs/CANON_VS_TEMPORARY.md`（T55）、本报告

控件目录共 **14 个文件**（含新 `hc.rs`），未越过任务书「约 15 个文件」止损线。

## §6 写死 alpha / tint 清单（rg 结果）与处理

先 `rg` 出的候选（`kanesumi-controls/src`）：

| 位置 | 写死值 | 处理结果 |
|---|---|---|
| `button/text_box/check_box/switch/list/tab_row/...` 的 `theme.indication.*_opacity` | 令牌（0.38 / 0.8 / 0.6 / 0.4 / 0.5 / 0.7 / 0.55） | **已改**：高对比 `MetroIndication` 全部 1.0；列表行 0.55 是正典白名单，保留 |
| 各控件 `theme.indication.hover_tint` / `press_tint` / `subtle_tint` | 令牌（10% / 20% / 5.9%） | **已改**：高对比令牌改为 Highlight 实色；甲族不叠 tint |
| `button.rs` 透明边框 | 无边框 | **已改**：高对比画 2 px ButtonText / Highlight / GrayText |
| `text_box.rs` / `selector_flyout.rs` 透明 / 40% 边框 | 40% BaseMediumLow | **已改**：高对比实色 ButtonText，悬停 / 聚焦 Highlight，禁用 GrayText |
| `popup.rs` / `surface.rs` / `dialog.rs` `Elevation` | FLYOUT / DIALOG / CARD | **已改**：高对比不画投影 |
| `text_box.rs` 选区 35% | 令牌 | **已改**：高对比 selection tint 实色 Highlight，选区内文字改 HighlightText |
| `notification_card.rs` `NOTIFY_BG_ALPHA=0.97`、`NOTIFY_BTN_TINT=0.06/0.12/0.18`、`NOTIFY_CLOSE_TINT=0.12` | 字面量 | **未改**（范围外，见下） |
| `slider.rs` `SLIDER_TRACK_ALPHA=0.4`、`SLIDER_TRACK_HOVER_ALPHA=0.6` | 字面量 | **未改** |
| `osd/overlay.rs` `MUTED_TRACK_OPACITY=0.45` | 字面量 | **未改** |
| `navigation/dock.rs` `GHOST_ICON_OPACITY=0.25` | 字面量 | **未改** |
| `panel_row.rs` 禁用 0.55 | 字面量 | **未改**（0.55 对列表行是白名单，但 panel_row 不在正典列表行豁免内，待 g2c 判定） |
| `text_editor.rs:625` 选区 `selection_tint * 0.6` | 字面量乘子 | **未改** |
| `progress.rs` 暂停 alpha 0.6（仅暗色） | 字面量 | **未改** |
| `style.rs` `DISABLED_OPACITY=0.4` | 字面量 | **未改** |
| `rich_text.rs` 高亮 0.3 | 字面量 | **未改** |

**为什么未改**：任务书止损线是「控件逐个改动超过约 15 个文件时停在中间……剩余控件列清单，另立 tp-g2c」。
本轮已用满 14 个控件文件（8 个核心控件 + 焦点 / 弹层 / 面板 / 图标按钮），上表各项属于剩余控件，
按止损线列入 **tp-g2c 候选**；本轮的结构断言只覆盖 8 核心控件 + gallery 公开 demo 场景，
不宣称全控件库已无半透明。

### §6.1 剩余控件清单（tp-g2c 候选，未逐个验收）

Slider、RadioButtons、ProgressBar / ProgressRing、InfoBar / InfoBadge、Expander、NavigationView、
MenuBar、TabView、ToolTip、DialogButton、NoticeRow / NotificationCard、OSD 覆盖层、PanelRow、
SwipeControl、RatingControl、PipsPager、PagerControl、BreadcrumbBar、AutoSuggestBox、NumberBox、
PasswordBox、SplitButton / DropDownButton、TreeView、TitleBar、CalendarView。

这些控件多数已通过 `MetroColors` / `MetroIndication` 令牌自动取到 Highlight / ButtonFace / GrayText，
但**没有**逐控件五态断言，也未清除上表列出的写死 alpha —— 不能算「已验收」。

## §7 验收命令与结果

| # | 命令（原样） | 退出码 | 结果 |
|---|---|---|---|
| 1 | `cargo test -p kanesumi-core -p kanesumi-controls -p kanesumi-harness` | 0 | 全绿（第二次；汇总 1650 passed / 0 failed，含 doc-tests）。第一次有 1 个既有并行日志用例 `errors::tests::consecutive_identical_failures_fold_into_one_line` 失败，单跑与重跑均通过（README 已记「errors.rs 测试并行互踩共享日志」） |
| 2a | `cargo run -p kanesumi-element --example api_surface` | 0 | 快照已更新，diff 见 §2 |
| 2b | `cargo test -p kanesumi-element --test api_surface` | 0 | `1 passed` |
| 3 | `cargo clippy -p kanesumi-core -p kanesumi-controls -p kanesumi-harness --all-targets` | 0 | `Finished`；`warning: ` 行数 **104**，与 `origin/main`（`3fd82a8`）同命令的 104 条**逐类相同**（`diff` 空），无新增告警 |
| 4 | Ether 侧只读复检（见下） | 0 | 六个 crate 编译通过（44.78s） |
| 5 | `cargo run -p kanesumi-gallery --example hc_pages` | 0 | 10 张 PNG，HC 场景结构断言全过（§8） |
| 6 | `busctl --user call org.freedesktop.portal.Desktop /org/freedesktop/portal/desktop org.freedesktop.portal.Settings ReadOne ss org.freedesktop.appearance contrast` | 0 | `v u 0`（本机 Plasma 无高对比偏好） |

第 4 条的说明：Ether 检出里的 `shared/kanesumi` 子模块指针不是本分支，直接 `cargo check` 只验证旧代码。
为不污染用户工作树，用**符号链接农场**（`/home/rain/kt/ether-check`：Ether 各目录软链 + `shared/kanesumi` →
`/home/rain/kt/l2f`）跑同一条命令：

```text
cargo check -p ether -p ether-settings -p ether-launcher -p ether-librarian -p ether-ceyboard -p ether-sysstate
→ Finished dev profile in 44.78s，exit 0
```

证明：`ColorScheme` 未加变体、`MetroTheme` 新增字段未破坏 Ether 的穷举 / 构造点。

日志：`~/.local/state/kanesumi/tp-g2b/{test.log,test-final.log,clippy.log,clippy-main.log}`。

## §8 截图（离线）与看图结论

命令：`CARGO_TARGET_DIR=/home/rain/kt/target-l2f cargo run -p kanesumi-gallery --example hc_pages`
产物目录：`~/.local/state/kanesumi-live/g2b/`

| 页 | HC_BLACK | 对照（ether_dark） |
|---|---|---|
| buttons（按钮五态 + 图标按钮 + 开关 + 复选框 + 文本框 + 页签） | `buttons-hc-black.png` | `buttons-dark.png` |
| list（选中 / 悬停 / 整表禁用） | `list-hc-black.png` | `list-dark.png` |
| menu（MenuFlyout 面板 + 下拉触发器 / 面板） | `menu-hc-black.png` | `menu-dark.png` |
| dialog（ContentDialog） | `dialog-hc-black.png` | `dialog-dark.png` |
| gallery-demo（`render_demo_scene`：Button/IconButton/Switch/Progress/Tab/List） | `gallery-demo-hc-black.png` | `gallery-demo-dark.png` |

看图结论（已逐张读图）：
- 按钮：静止白字白边；悬停 / 按下字边变青、底保持 `#202020`；焦点白双环；禁用灰字灰边；
  Accent 按钮与标准按钮同面（强调色消失）。
- 图标按钮 / 开关 / 复选框：乙族悬停为青色实底 + 深色字；开关开态青轨 + 深色钮；勾选青底深勾。
- 列表：选中行与悬停行都是青色实底 + 深色字；非选中白字；禁用整表明显变淡（0.55 白名单）。
- 菜单：面板深灰底 + 白边、无投影；悬停项青色实底 + 深色字；禁用项灰字。
- 对话框：Window 底 + 白边、无投影；标题 / 正文白字。
- 页签：选中页签青底深字 + 深色管道。

## §9 四态

- ✅ **实测通过**
  - `cargo test -p kanesumi-core`（108 + 8 + 4）、`cargo test -p kanesumi-controls`（1113 lib + 各集成）、
    `cargo test -p kanesumi-harness`（298 + 集成）。
  - 8 个核心控件五态取色单测（`button / text_box / check_box / switch / list / dropdown_menu /
    selector_flyout / tab_row` 的 `high_contrast_five_states_match_canon`），断言等于正典系统色。
  - 结构测试（`hc::tests::high_contrast_scene_has_no_translucency_or_accent`）：8 核心控件合成场景
    无白名单外半透明、无强调色、无投影，所有 `MetroColors` 字段都来自 8 色。
  - 四套色板对比度单测（`preset_contrast_pairs_meet_wcag`）：WindowText/Window、ButtonText/ButtonFace、
    HighlightText/Highlight ≥ 4.5。
  - 离线四页截图 + 看图（§8）。
  - Ether 六个 crate 对本分支只读编译通过。
  - 门户只读探测可读（本机 `contrast = 0`）。
- ⚠ **只编译 / 覆盖有限**
  - GalleryApp **八个整页**的 HC 结构扫描：`GalleryApp` 只有 `with_theme(engine, "light"|其它)`，
    `theme` 字段私有；要注入 HC 需改 `kanesumi-gallery/src/app.rs`，超出允许改动。现以
    `render_demo_scene`（gallery 公开 API）+ 8 核心控件合成场景替代。
  - 运行期门户订阅：harness 只在每次 `theme_from` 时读外观；Kanesumi 独立进程没有门户监听循环
    （既有架构，Ether 外壳负责重解析）。逻辑切换有单测，但未在真实会话里做「值变化即时切换」的实拍。
- ❌ **没做**
  - GNOME 真实高对比会话截图（按钮 / 列表 / 菜单 / 对话框 + 切回对照）。本机 Plasma，
    任务书禁止改用户会话设置；未执行。
  - §6 表中剩余控件的写死 alpha 改造（tp-g2c 候选）。
- 🚫 **已知不做**
  - 用户自定义颜色、Ether Settings 高对比页（正典 §Ⅵ-6 第 6 条）。
  - 焦点框加粗（一手源没有焦点厚度键，取证 §4-5）。
  - 改 dark / light 两套现有取值、给 `ColorScheme` 加变体。

### 需要用户在 GNOME 会话执行的确切命令（只读 → 设置 → 截图 → 恢复）

```bash
# 0) 先确认门户可读（预期 v u 1；若是 v u 0 说明门户没转发，先停下）
busctl --user call org.freedesktop.portal.Desktop /org/freedesktop/portal/desktop \
  org.freedesktop.portal.Settings ReadOne ss org.freedesktop.appearance contrast

# 1) 记下原值（通常是 false）
gsettings get org.gnome.desktop.a11y.interface high-contrast

# 2) 开启高对比
gsettings set org.gnome.desktop.a11y.interface high-contrast true
#    预期：门户 contrast → 1；Kanesumi 应用 / gallery 整体切到 HC_BLACK

# 3) 截四页（gallery 用 KANESUMI_GALLERY_PAGE 切页）
KANESUMI_GALLERY_PAGE=controls kanesumi-gallery   # 按钮页
KANESUMI_GALLERY_PAGE=input    kanesumi-gallery   # 列表页
KANESUMI_GALLERY_PAGE=structure kanesumi-gallery  # 菜单页
KANESUMI_GALLERY_PAGE=window   kanesumi-gallery   # 对话框页
#    截图存 ~/.local/state/kanesumi-live/g2b/gnome-*.png

# 4) 切回并再截一次对照
gsettings set org.gnome.desktop.a11y.interface high-contrast false
```

若想先在不改系统设置的前提下验证应用侧：`KANESUMI_CONTRAST=high kanesumi-gallery`（Override 级
`KANESUMI_CONTRAST`，已在 platform 既有实现里）；换色板用 `KANESUMI_HC_PALETTE=white|1|2`（T55）。
