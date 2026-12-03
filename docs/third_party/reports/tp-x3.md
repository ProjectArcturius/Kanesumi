# tp-x3 · 冻结前机械项清零 + 豁免登记

分支 `tp/x3`，基于 `main` `2241d96` 拉出（本分支未合并其他道）。Linux，独立
`CARGO_TARGET_DIR=/home/rain/kt/target-l4f`，全离线。

## 结论

F3 / F4 / F15 / F19 / F20 / F21 / F23 / F24 / F26 九条机械项已清零：扫描器覆盖发布名单十个 crate
并识别 `pub type/const/static/use`、宏与公开字段；临时值常量收为 `pub(crate)` 或经访问器读取；
内部模块文档隐藏；发布 crate 的公开枚举与配置结构补齐 `#[non_exhaustive]` 并补构造器；
`kanesumi-controls` 对 `kanesumi-platform` 的依赖改为可选 feature `theme-icons`。
`API_STABILITY.md` 新增「0.1.0 已知豁免」八条（F8/F9/F13/F16/F17/F18/F25/F28）。
Kanesumi 侧九条验收命令全绿，`docs/API_SURFACE.txt` 由 2518 条增至 4819 条；Ether 主仓未改，
按 F 编号列出的 51 处编译缺口见 §六。

## 一、逐条做了什么

### F3 · 扫描器覆盖十 crate

`kanesumi-element/tests/api_surface_scan.rs:20`：`CRATES` 从 7 个扩到 10 个，补
`kanesumi-anim` / `kanesumi-i18n` / `kanesumi-appmenu`（`kanesumi-a11y` 原已在）。顺序按依赖方向：
core → i18n → anim → canvas → element → controls → platform → harness → a11y → appmenu。
`kanesumi-render` 不发布、不进快照（用户 12-02 裁定内部化）。

### F4 · 扫描项与 NE / hidden 标注

`api_surface_scan.rs:107-200`（生成与校验共用同一份）：

| 扫描项 | 落行格式 | 依据 |
|---|---|---|
| `pub fn` / `pub const fn` / `pub struct` / `pub enum` / `pub trait` | 原签名（归一化空白） | 原有 |
| `pub type` / `pub const` / `pub static` | 原签名 | F4 |
| `pub use` | 完整重导出路径 | F4 |
| `#[macro_export] macro_rules!` | `macro_rules! <name>` | F4 |
| 公开结构体的 `pub` 字段 | `Struct.field: Type` | F4，新增 1491 行 |
| `#[non_exhaustive]` | 行尾 `[NE]`；结构体字段继承 | F20/F21 的可见性 |
| `#[doc(hidden)]` | 行尾 `[hidden]`；`lib.rs` 标注的隐藏模块整文件继承 | F19/F23 |

`api_surface_scan.rs:203` 新增 `hidden_modules()`：读 `lib.rs` 里 `#[doc(hidden)] pub mod X;`，
把 `X.rs` / `X/` 下所有项标 `[hidden]`，使「模块隐藏」不会被快照遗漏。

### F15 · 临时值收窄

| 项 | 位置 | 处理 |
|---|---|---|
| T26 `MENU_MAX_HEIGHT` | `kanesumi-core/src/sizes.rs:326` | 改为 `pub const fn menu_max_height() -> f32` 访问器；`kanesumi-core/src/sizes.rs` 与 `kanesumi-controls/src/dropdown_menu.rs:36` 两处 `pub const` 重复导出删除（原 dropdown 的是 core 的转发） |
| T27 type-ahead 1000 ms | `kanesumi-controls/src/list_view.rs:32` | `pub(crate)`；`kanesumi-controls/src/lib.rs:149-152` 的重导出删除 |
| T27 滚动物理四个量 | `kanesumi-element/src/scroll.rs:21/27/35/41` | `SAMPLE_WINDOW_MS` / `MAX_SAMPLE_GAP_MS` / `MAX_TICK_MS` / `MAX_VELOCITY_PX_S` 全改 `pub(crate)` |
| T27 起甩门限 50 px/s | `kanesumi-core/src/interaction.rs:91-97` | 常量 `pub(crate)`，新增 `inertia_min_start_velocity()` 访问器；element / controls 调用点改读访问器 |
| T30 图标查询 LRU 容量 | `kanesumi-platform/src/icons/mod.rs:27` | `pub(crate)` |

`dropdown_menu.rs` 的重复导出只保留一处值源（core 访问器），不再有第二个同名 `pub const`。

### F19 / F23 · 内部模块

| 模块 | 位置 | 处理 |
|---|---|---|
| `kanesumi-platform::toml_lite` | `kanesumi-platform/src/lib.rs:276-278` | `#[doc(hidden)]` + 「内部模块，不属公共契约」注释 |
| `kanesumi-canvas::census` | `kanesumi-canvas/src/lib.rs:9-11` | 同上 |
| `kanesumi-canvas::font_index` | `kanesumi-canvas/src/lib.rs:14-16` | 同上 |

**为什么没有收成 `pub(crate)`**：三者都有真实跨 crate 消费方——`census` 被 `kanesumi-render`
读取，`font_index` 被 `kanesumi-harness/tests/font_selection_regression.rs` 读写，
`toml_lite` 被 `kanesumi-platform/tests/settings_store.rs` 读取。任务书允许「跨 crate 有内部消费方、
改不了的，改成 `#[doc(hidden)]` 并加注释」，此处按该分支执行；同时从这批内部模块撤掉了本轮误加的
`#[non_exhaustive]`（内部类型不承担 NE 契约）。

### F20 / F21 / F26 · NE 补齐

`#[non_exhaustive]` 属性行从 41 条增至 497 条（`rg '^\s*#\[non_exhaustive\]'`）；按项统计：

| crate | 公开枚举 NE / 总数 | 有 pub 字段结构 NE / 总数 |
|---|---|---|
| core | 5 / 9 | 13 / 17 |
| i18n | 1 / 1 | 1 / 1 |
| anim | 1 / 1 | 0 / 0 |
| canvas | 10 / 13 | 30 / 39 |
| element | 22 / 22 | 38 / 42 |
| controls | 84 / 84 | 160 / 160 |
| platform | 13 / 14 | 11 / 11 |
| harness | 20 / 20 | 20 / 21 |
| a11y | 0 / 0 | 0 / 0 |
| appmenu | 2 / 2 | 5 / 5 |
| **合计** | **158 / 166** | **278 / 296** |

重点结构同时补 `Default` 或构造器：`TextLayoutOptions`（原已有 `wrapped`）、`LayoutProps`（原 `Default`
+ 新增 12 个 `with_*` / `in_role`）、`MenuItem`（原 `new` 链式）、`AppConfig`（原 `new` 链式）。
新增的构造器（新增公共项清单）：

- element：`AccessInfo::new`、`ImeContext::new`、`ScrollerSnapshot::new`、`LayerAnimSpec::new`、
  `LayerClipSpec::new`、`ControlStates::{with_hovered,with_pressed,with_focused,with_keyboard_focused,with_disabled}`、
  `LayoutProps::{with_margin,with_width,with_height,with_min,with_max,with_h_align,with_v_align,with_grow,with_shrink,with_min_main,with_visible,with_grid_cell}`
- element `PopupSpec::{with_anchor,with_at,with_side,with_align,with_gap,with_modal,with_light_dismiss,with_scrim,with_passthrough,with_motion}`、
  `PlacementRequest::{with_margin,with_gap,with_side,with_align}`、`Modifiers::{with_ctrl,with_alt,with_shift,with_super}`
- controls：`MenuPath::new`、`TableRowClicked::new`、`SortRequested::new`、`NotificationContent::new`、
  `NotificationTextStyles::new`
- canvas：`Scene::new`（`const`）、`FontSource::new`、`Acrylic::new`、`TextRenderTuning::{with_contrast,with_gamma,with_stem_darken_px,with_outline_embolden_px}`
- core：`InteractionSettings::{with_double_click_ms,with_wheel_lines,with_tooltip_delay_ms}`、
  `sizes::menu_max_height`、`interaction::inertia_min_start_velocity`
- platform：`AppearanceInputs::new`、`AppearanceValues::{with_color_scheme,with_accent,with_contrast,with_reduced_motion}`
- harness：`LayerAnim::new`、`LayerClipAnim::new`、`BackdropMaterial::new`
- i18n：`Domain::new`；`domain!` 宏改走它（否则宏展开在被调用 crate，NE 会让宏本身不可用）
- appmenu：`MenuItem::item` / `separator` 原已有构造器

`/tmp` 之外无新增测试；仓内所有原结构体字面量改为构造器或 `Default` + 赋值，未删测试、未加
`#[allow]`。

**不加 NE 的例外（逐个理由）**

枚举（8）：

| 项 | 理由 |
|---|---|
| `core::ColorScheme` | 值语义闭集，只有 Dark / Light 两种方案，第三种方案属于改设计而非加变体 |
| `core::CornerRadius` | 值语义闭集（Square / Slight / Capsule / Rounded），是几何值不是可增长状态 |
| `core::FontWeight` | 值语义闭集（7 档字重），字体层按 UWP 字重表固定 |
| `core::TextVAlign` | 值语义闭集（Top / Center / Bottom） |
| `canvas::census::Event` | 内部模块（`[hidden]`），不属公共契约 |
| `canvas::font_index::IndexError` | 同上 |
| `canvas::font_index::OpenError` | 同上 |
| `platform::toml_lite::Value` | 同上 |

结构体（18）：

| 项 | 理由 |
|---|---|
| `core::Color` / `Point` / `Size` / `Rect` | 几何 / 颜色 POD 值类型，字段就是值本身，调用方处处字面量构造 |
| `canvas::Triangle` | 三角形图元 POD |
| `canvas::Icon` | 光栅图标 POD（rgba + 宽高），画布与测试都直接构造 |
| `canvas::FontSource` | 字体源值（路径 + TTC 标签），已补 `new` 但保持可字面量构造以不打断字体夹具 |
| `element::Modifiers` | 修饰键位图值，四个布尔位是协议面 |
| `element::WidgetId` | 不透明句柄（`new` 发放），无需 NE 也不应允许外部伪造 |
| `element::Insets` / `element::LayerInsets` / `harness::LayerInsets` | 四边内缩 POD，参与布局算术，调用方大量字面量构造 |
| `canvas::font_index` 的 6 个结构（`IndexHeader` / `FontEntry` / `DirFingerprint` / `IndexEntrySpec` / `DirFpSpec` / `FaceBuild`） | 内部模块（`[hidden]`），不属公共契约 |

### F24 · controls 分层

- `kanesumi-controls/Cargo.toml:22-23`：`kanesumi-platform` 改 `optional = true`；
  `:27-29` 新增 `[features] default = []` 与 `theme-icons = ["dep:kanesumi-platform"]`。
- `kanesumi-controls/src/icon_button.rs:88`：`with_theme_icon` 加 `#[cfg(feature = "theme-icons")]`。
- `kanesumi-controls/tests/icon_theme_source.rs:1`：整文件 `#![cfg(feature = "theme-icons")]`。
- harness / gallery 没有调用 `with_theme_icon`，无需显式打开；需要图标名来源的第三方按
  `kanesumi-controls = { features = ["theme-icons"] }` 打开。

### 豁免登记与快照

- `docs/API_STABILITY.md:100-121` 新增「0.1.0 已知豁免（用户 2026-12-03 裁定）」，逐条列
  F8 / F9 / F13 / F16 / F17 / F18 / F25 / F28 的现状与 0.2 改法。
- `docs/API_STABILITY.md:26-30` 同步 §二 的覆盖名单（七个 → 十个，含新扫描项与标注说明）。
- `docs/API_SURFACE.txt` 重新生成。

## 二、扫描器 diff 统计（按 crate）

以 `main` 的 2518 条为基准：

| crate | 旧行数 | 新行数 | 新增 |
|---|---:|---:|---:|
| kanesumi-core | 108 | 417 | +309 |
| kanesumi-i18n | 0 | 34 | +34 |
| kanesumi-anim | 0 | 68 | +68 |
| kanesumi-canvas | 284 | 490 | +206 |
| kanesumi-element | 409 | 674 | +265 |
| kanesumi-controls | 1247 | 2350 | +1103 |
| kanesumi-platform | 140 | 202 | +62 |
| kanesumi-harness | 315 | 516 | +201 |
| kanesumi-a11y | 15 | 17 | +2 |
| kanesumi-appmenu | 0 | 51 | +51 |
| **合计** | **2518** | **4819** | **+2301** |

标注计数：`[NE]` 1905 行、`[hidden]` 202 行。新增行里 1491 行是结构体字段（此前完全不在快照内），
其余为 3 个新 crate、`pub type/const/static/use`、宏、以及新增的 `pub fn` 构造器。

## 三、验收命令（原样、退出码、汇总）

除 Ether 外均在 `/home/rain/kt/l4f`，`CARGO_TARGET_DIR=/home/rain/kt/target-l4f`、`--offline`。

```text
$ cargo check --workspace
exit 0

$ cargo test --workspace -- --test-threads=1
exit 0
70 个测试二进制：2392 passed / 0 failed / 7 ignored

$ cargo test -p kanesumi-controls --features theme-icons --test icon_theme_source
exit 0
test result: ok. 2 passed; 0 failed; 0 ignored

$ cargo check -p kanesumi-controls --no-default-features
exit 0

$ cargo tree -p kanesumi-controls -e normal | grep -c kanesumi-platform
0                     # grep 无匹配，退出码 1；期望值 0

$ cargo run -p kanesumi-element --example api_surface   # 与 docs/API_SURFACE.txt 比对
exit 0；diff 为空
$ cargo test -p kanesumi-element --test api_surface
exit 0；1 passed

$ cargo clippy --workspace --all-targets
exit 0
143 warning；与 main（13c1a96，同样 143）逐文件/告警种类比对新增 0
```

Ether 主仓（只读检出 `/home/rain/kt/ether-x3`，其 `shared/kanesumi` 符号链接到本分支；
未改 Ether 源码）：

```text
$ cargo check -p ether -p ether-settings -p ether-launcher -p ether-librarian -p ether-ceyboard -p ether-sysstate
exit 101
ether 12 / ether-ceyboard 2 / ether-launcher 33 / ether-librarian 1 / ether-settings 3 = 51 errors
其中 E0639（NE 结构字面量）35、E0004（NE 枚举穷举）16。
```

## 四、F15 在 Ether 主仓的引用清单

在 Ether 主仓（排除 `shared/kanesumi` 子模块自身）`rg` 全部收窄常量：

| 常量 | Ether 引用 | 替代写法 |
|---|---|---|
| `kanesumi_core::sizes::MENU_MAX_HEIGHT` | 无 | 若外部需要：`kanesumi_core::sizes::menu_max_height()`（值随实现，不承诺常量身份） |
| `kanesumi_controls::MENU_MAX_HEIGHT` | 无 | 同上；菜单控件内部已自行封顶，外部不应读 |
| `TYPE_AHEAD_TIMEOUT_MS` | 无 | 用 `TypeAhead` 的行为；该窗口是内部实现 |
| `SAMPLE_WINDOW_MS` / `MAX_SAMPLE_GAP_MS` / `MAX_TICK_MS` / `MAX_VELOCITY_PX_S` | 无 | 用 `ScrollPhysics` / `ScrollTracker` 的公开 API，不读物理常量 |
| `ICON_QUERY_CACHE_CAPACITY` | 无 | 不读；缓存容量是图标服务内部实现 |
| `INERTIA_MIN_START_VELOCITY` | 无 | `kanesumi_core::interaction::inertia_min_start_velocity()` |

结论：Ether 主仓没有直接引用这些临时值，F15 的收窄不会在 Ether 侧产生编译错误。

## 五、Ether 侧编译缺口（仅 NE 引起，按任务要求不改 Ether）

替换口径：

- `LayoutProps { … , ..Default::default() }` → `LayoutProps::default().with_*()`（字段名对应方法见 §一 F20）。
- `PopupSpec` → `PopupSpec::default().with_*()`；`AccessInfo` → `AccessInfo::new(role, name, value, checked)`。
- `LayerAnimSpec` / `LayerClipSpec` / `LayerAnim` / `LayerClipAnim` / `NotificationContent` /
  `NotificationTextStyles` / `Acrylic` / `BackdropMaterial` / `Domain` → 同名 `::new(...)`。
- `SnapParams` 已有 `Default`：改为 `let mut p = SnapParams::default(); p.field = …;`。
- E0004：在穷举 `match` 末尾补 `_ => …` 降级分支（今日既有变体语义不变）。

| 位置 | 错误 | 类型 | 表达式 |
|---|---|---|---|
| `compositor/src/render/kanesumi/probe.rs:67:13` | E0639 | `LayoutProps` | /             LayoutProps { |
| `compositor/src/render/kanesumi/probe.rs:76:13` | E0639 | `LayoutProps` | /             LayoutProps { |
| `compositor/src/render/kanesumi/probe.rs:93:13` | E0639 | `LayoutProps` | /             LayoutProps { |
| `compositor/src/shell/notifications.rs:995:51` | E0639 | `NotificationContent` | let card = MetroNotificationCard::new(Notifica |
| `compositor/src/shell/notifications.rs:1286:32` | E0639 | `NotificationContent` | MetroNotificationCard::new(NotificationContent |
| `compositor/src/shell/notifications.rs:1959:13` | E0639 | `NotificationTextStyles` | /             NotificationTextStyles { |
| `librarian/src/i18n.rs:27:31` | E0639 | `Domain` | pub const LIBRARIAN: Domain = Domain { |
| `compositor/src/wm/ssd_bridge.rs:550:13` | E0639 | `LayoutProps` | /             LayoutProps { |
| `compositor/src/input/gesture/mod.rs:49:9` | E0639 | `SnapParams` | /         SnapParams { |
| `ceyboard/src/app.rs:1207:13` | E0639 | `LayoutProps` | /             LayoutProps { |
| `settings/src/i18n.rs:24:28` | E0639 | `Domain` | pub const TOPBAR: Domain = Domain { |
| `settings/src/i18n.rs:49:29` | E0639 | `Domain` | pub const SF_LOCK: Domain = Domain { |
| `ceyboard/src/i18n.rs:22:30` | E0639 | `Domain` | pub const CEYBOARD: Domain = Domain { |
| `launcher/src/i18n.rs:28:30` | E0639 | `Domain` | pub const LAUNCHER: Domain = Domain { |
| `launcher/src/shell/all_apps/rows.rs:232:48` | E0639 | `AccessInfo` | RowContent::Header(letter) => Some(AccessInfo  |
| `launcher/src/shell/all_apps/rows.rs:238:59` | E0639 | `AccessInfo` | RowContent::App { name, comment, .. } => Some( |
| `launcher/src/shell/backdrop.rs:49:5` | E0639 | `BackdropMaterial` | /     BackdropMaterial { |
| `launcher/src/shell/backdrop.rs:73:9` | E0639 | `Acrylic` | /         Acrylic { |
| `launcher/src/shell/backdrop.rs:311:13` | E0639 | `Acrylic` | /             Acrylic { |
| `launcher/src/shell/dock_rail.rs:119:16` | E0639 | `Acrylic` | let spec = kanesumi_canvas::acrylic::Acrylic { |
| `launcher/src/shell/dock_rail.rs:1239:21` | E0639 | `LayoutProps` | /                     LayoutProps { |
| `launcher/src/shell/dock_rail.rs:1458:28` | E0639 | `Acrylic` | let spec = kanesumi_canvas::acrylic::Acrylic { |
| `launcher/src/shell/dock_rail.rs:1530:13` | E0639 | `PopupSpec` | /             kanesumi_harness::element::Popup |
| `launcher/src/shell/dock_rail.rs:2227:14` | E0639 | `AccessInfo` | Some(AccessInfo { |
| `launcher/src/shell/tile_wall.rs:485:5` | E0639 | `LayoutProps` | /     LayoutProps { |
| `settings/src/i18n.rs:98:11` | E0004 | `UiLocale` | match locale { |
| `launcher/src/shell/mod.rs:1403:23` | E0639 | `LayoutProps` | let stretch = LayoutProps { |
| `launcher/src/shell/mod.rs:1454:13` | E0639 | `LayoutProps` | /             LayoutProps { |
| `launcher/src/shell/mod.rs:1477:13` | E0639 | `LayoutProps` | /             LayoutProps { |
| `launcher/src/shell/mod.rs:1494:13` | E0639 | `LayoutProps` | /             LayoutProps { |
| `launcher/src/shell/mod.rs:1511:13` | E0639 | `LayoutProps` | /             LayoutProps { |
| `launcher/src/shell/mod.rs:1831:28` | E0639 | `PopupSpec` | let spec = PopupSpec { |
| `launcher/src/shell/mod.rs:2077:13` | E0639 | `LayoutProps` | /             LayoutProps { |
| `launcher/src/shell/mod.rs:2339:13` | E0639 | `LayoutProps` | /             LayoutProps { |
| `launcher/src/shell/mod.rs:3264:13` | E0639 | `LayerAnimSpec` | /             LayerAnimSpec { |
| `launcher/src/shell/mod.rs:3297:13` | E0639 | `LayerClipSpec` | LayerClipSpec { serial, duration_ms, delay_ms: |
| `launcher/src/shell/all_apps.rs:665:19` | E0004 | `Peek` | match kanesumi_canvas::decode::global().peek(& |
| `launcher/src/shell/all_apps.rs:1091:23` | E0004 | `ScrollSource` | match source { |
| `launcher/src/shell/backdrop.rs:345:15` | E0004 | `Peek` | match kanesumi_canvas::decode::global().peek(& |
| `launcher/src/shell/dock_rail.rs:592:11` | E0004 | `kanesumi_controls::DockZone` | match zone { |
| `launcher/src/shell/dock_rail.rs:1885:32` | E0004 | `DockChipDirection` | dir: match chip.direction { |
| `launcher/src/shell/dock_rail.rs:2058:41` | E0004 | `DockChipDirection` | let dir = match direction { |
| `launcher/src/shell/dock_rail.rs:2125:41` | E0004 | `DockChipDirection` | let dir = match direction { |
| `launcher/src/shell/tile_wall.rs:176:11` | E0004 | `kanesumi_controls::TileSize` | match size { |
| `launcher/src/shell/tile_wall.rs:212:11` | E0004 | `WallDropTarget` | match *t { |
| `launcher/src/shell/tile_wall.rs:1267:11` | E0004 | `kanesumi_controls::TileSize` | match s { |
| `launcher/src/shell/tiles.rs:301:11` | E0004 | `kanesumi_controls::TileSize` | match size { |
| `compositor/src/shell/notifications.rs:895:19` | E0004 | `Peek` | match self.decode.peek(&pending.key) { |
| `compositor/src/shell/notifications.rs:1314:11` | E0004 | `NotifyHit` | match hit { |
| `compositor/src/composition/scroller.rs:114:11` | E0004 | `kanesumi_core::scroll_tracker::Phase` | match p { |
| `compositor/src/input/gesture/log.rs:126:22` | E0004 | `SnapEvent` | let line = match ev { |

## 六、四态

✅ **实测通过**：F3 / F4 / F15 / F19 / F20 / F21 / F23 / F24 / F26 的源码改动；九条 Kanesumi 验收命令；
快照与 `api_surface` 闸门一致；clippy 无新增告警；Ether 只读编译复现（51 处缺口）。
⚠️ **只编译 / 未测**：Ether 侧未运行任何运行时测试（任务要求不改 Ether，只列编译缺口）。
❌ **没做**：B1 / B3（tp-d5）；`Cargo.toml` 版本与元数据未动（仅 controls 的 feature）；未推送、
未 force-push、未清理他人 worktree。
🚫 **已知不做**：豁免八条（F8 / F9 / F13 / F16 / F17 / F18 / F25 / F28）一项未动，只登记。

截图：无（本轮不改渲染行为）。

## 七、边界

- 允许范围内：各发布 crate 的 `src/`（可见性、属性、Default / 构造器）、`kanesumi-controls/Cargo.toml`、
  扫描器与示例、`docs/API_SURFACE.txt`、`docs/API_STABILITY.md`、本报告。
- 必要连带：`kanesumi-render` / `kanesumi-cli` / `kanesumi-gallery` 与各 crate 的 `tests/ examples/`
  只做了「NE 后的构造写法 / 穷举兜底」改动，没有新功能，也没有改任何既有变体的分支语义。
- 未动：`Cargo.toml` 的版本与元数据（仅 controls 的 feature）、子模块指针、`docs/STATE_*` / `ROADMAP_*`、
  `tasks/README.md` 队列、Ether 主仓任何文件；未推送、未 force-push、未清理他人 worktree。

## 八、范围外发现（未修）

- `kanesumi-element/src/widgets/image.rs` 的 `Peek` 匹配原先在 `_` 分支之后还有具体分支的写法在
  本轮之前不存在；本轮只在末尾补兜底，没有重排其它文件。
- `cargo fmt --all --check` 在 `main` 上即有大量差异（本次未改格式），故未跑 `cargo fmt` 全仓。
