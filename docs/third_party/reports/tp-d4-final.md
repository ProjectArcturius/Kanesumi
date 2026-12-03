# tp-d4-final：公共面冻结评审（第二轮，只读）

基于 `main` 349d4e9（第一轮提交 6a18d76 基于 2c9b73d；本轮覆盖其间 47 个提交，含 L1 / L2 / L3 / L4 四道的
b6b / b1b / b2b / b5b / a2b、c3b / c3c、a7 / a8 / c4、d1 / d2 / d4 合入）。本任务按任务书
**不跑 cargo**，结论全部来自静态阅读与读快照 diff。

**结论一句话**：第一轮 29 条里**只有 2 条真正清零**（F1 的 `publish = false`、F29 的发布元数据），
F2 / F22 / F27 三条部分收敛（F2 靠用户拍板把 render 移出发布面，F22 的 sokuou 硬阻断因上架而解，
F27 由 d2 换了资源根），其余 **24 条原样仍在**——其中 F5 / F7 的破坏路径已在合入的四道里被当场实证
（`Event::Drop` 加字段、`LifecycleEvent` 加变体）。本轮另发现 **2 条新问题**（N1 `ActionParam` 无 NE、
N2 外壳注入点进公共快照）与 1 条面加宽（N3）。**清单远未清零，按任务书 §验收不得进 tp-d1 的 dry-run。**

> **不要把「清单项已合入」写成「已冻结」。** 本轮只核对第一轮清单；已修的两条也只表示「该问题不再
> 存在」，不表示对应公共面已定型。发布面冻结的前提是清单清零或经用户豁免，二者都还没发生。

## 一、口径

- 破坏性列：`是` = 现在改仍会改变 0.1.0 的公共面（尚未上传，零成本窗口仍开着）。
- 归口：`L1` / `L2` 指 `BRANCHES.md` 的道；`d1` / `d2` 指 L4 后续书；`新开书` 指冻结前需另立任务；
  `用户拍板` 指发布名单 / 产品定位类裁定。
- 状态列：`已修` = 第一轮指出的问题在当前源码里不再成立；`部分修` = 只解了一部分；
  `仍在` = 与第一轮一致；`新增` = 第一轮没有、本轮新入公共面。
- 计数口径：`.rs` 源码按行扫描，`pub struct X {` 起块内出现 `pub 字段` 计一个「有 pub 字段的结构体」，
  `#[non_exhaustive]` 取声明前 4 行。与第一轮脚本口径略有出入（±1~5），故只用于「本轮自身横向比较」，
  不能与第一轮的绝对值直接相减。快照条数取自 `docs/API_SURFACE.txt`（2533 行、7 节、2515 条签名）。

## 二、第一轮清单逐条核对

### P0（第一轮 19 条）

| # | crate | 项（本轮文件:行） | 状态 | 依据与说明 | 破坏性 | 归口 |
|---|---|---|---|---|---|---|
| F1 | 全部 | `kanesumi-gallery/Cargo.toml:9`、`kanesumi-cli/Cargo.toml:9` | **已修** | 两处均有 `publish = false`，`cargo publish` 不再收这两个 crate | 否 | 已由 d1 关闭 |
| F2 | render | `kanesumi-render/Cargo.toml:16` `publish = false`；`docs/third_party/ARCHITECTURE.md:74` 仍列 render / structure 为发布项 | **部分修** | 用户 2026-12-02 拍板 render 不发布，代码已挡上传；但架构 §7 发布名单**未同步**，文档仍与 `Cargo.toml` 矛盾。`GpuContext` 的 5 个 `wgpu` 字段（`kanesumi-render/src/context.rs:42-48`）因不发布而不再是契约，风险降级 | 否（已不发布） | 调度者 / d1 改文档一行 |
| F3 | 五栈 | `kanesumi-element/tests/api_surface_scan.rs:25` `pub const CRATES: [&str; 7]` | **仍在** | 10 个可发布 crate 里 `anim` / `i18n` / `appmenu` 仍零覆盖、零快照；`appmenu` 的 `install` 仍直接吃 `wayland_client`（`kanesumi-appmenu/src/install.rs:34-39`） | 否 | 新开书 |
| F4 | 全部 | `api_surface_scan.rs:64-70` 仍只收 `pub fn` / `pub const fn` / `pub struct` / `pub enum` / `pub trait` | **仍在** | `pub type`（`kanesumi-element/src/tree.rs:36`）、`pub const`（`kanesumi-core/src/sizes.rs:323`）、结构体字段、`pub use`、宏、trait 方法仍全在快照外 | 否 | 新开书 |
| F5 | element | `kanesumi-element/src/event.rs:172` `pub enum Event`（无 NE） | **仍在，且已实证** | 第一轮之后 `tp-b2b` 给 `Drop` 变体加了 `action` 字段（`event.rs:238-243`），只给**该变体**标了 `#[non_exhaustive]`、枚举本身仍没标；既证明「这个枚举还在长」，也说明「按变体打补丁」不能替代枚举级 NE——加新变体照样打穿下游 `match` | 是 | L1（元素树事件） |
| F6 | harness | `kanesumi-harness/src/app.rs:167` `InputEvent`、`:235` `LockEvent`、`:1051` `ImeAction`；`layers.rs:97` `LayerCommand`、`:136` `LayerEvent` | **仍在** | 五个枚举的 `derive` 行都在、`#[non_exhaustive]` 都没加 | 是 | L1 |
| F7 | platform | `kanesumi-platform/src/app/lifecycle.rs:26` `LifecycleEvent`（无 NE）、`:43` `AcquireOutcome`（无 NE、无 `derive(Debug)`） | **仍在，且已实证** | b5b 直接给 `LifecycleEvent` 加了 `ActionInvoked`（`lifecycle.rs:30`）——正是「发布后加变体就破坏」的那一步；`AcquireOutcome::Primary(LifecycleHandle)` 仍不给 `Debug` | 是 | L1（b5b 生命周期域） |
| F8 | element/harness | `kanesumi-element/src/tree.rs:36` `pub type Action = Box<dyn Any>`；`kanesumi-harness/src/tree_host.rs:45` `on_action(..., Action)` | **仍在** | 句柄 + 属性 + 事件投影的硬阻断点未动；`Action` 仍不在快照里（见 F4） | 否（新增具名事件是加法） | 新开书（element 契约） |
| F9 | element | `kanesumi-element/src/tree.rs:1148` `update_props(impl FnOnce)`、`:1225` `edit` | **仍在** | 无 `set_props` / `patch_props`，「按 Id 直接写值」形态仍缺席 | 否 | 新开书（同上） |
| F10 | platform | `kanesumi-platform/src/lib.rs:32` `pub struct RequestId(pub u64)`；`:366` `Platform::new(waker: Arc<dyn Fn() + Send + Sync>)` | **仍在** | 句柄字段仍公开（可伪造）；构造唯一入口仍是闭包，无 `with_wake` / `wake_handle` | 是 | L1（platform 域） |
| F11 | harness | `kanesumi-harness/src/layers.rs:24` `pub struct LayerId(pub u32)` | **仍在** | 与 F10 同型 | 是 | L1 |
| F12 | harness | `kanesumi-harness/src/canvas_v2.rs:14` `pub struct CanvasV2(pub kanesumi_render::CanvasV2)` | **仍在** | 同名两处 + 公开元组字段；快照里仍是这一行 | 是 | L1 |
| F13 | harness | `kanesumi-harness/src/app.rs:357` `#[deprecated] pub trait App`；`platform.rs:448` `run(&mut dyn App)`；`session_lock.rs:184` `run(&'static mut dyn App, …)` | **仍在** | 弃用 trait 仍是一等公共契约，`&'static mut` 约束未解 | 是 | 新开书 |
| F14 | element/harness | `kanesumi-element/src/lib.rs:26` `pub mod testing`；`kanesumi-harness/src/lib.rs:42` `pub mod testing`；`harness/src/testing.rs:36` `pub enum Surface` | **仍在** | 测试设施仍全量公开；`Surface` 未改名、未降级 | 是 | 新开书 |
| F15 | core/controls/element/platform | `kanesumi-core/src/sizes.rs:323`、`kanesumi-controls/src/dropdown_menu.rs:36`（重复导出）、`kanesumi-controls/src/list_view.rs:31`（`lib.rs:151` 再导出）、`kanesumi-core/src/interaction.rs:15-37`、`kanesumi-element/src/scroll.rs:21-40`、`kanesumi-platform/src/icons/mod.rs:27` | **仍在** | 临时值（T26 / T27 / T30）仍以 `pub const` 对外，一处未收 | 是 | 新开书（可与 d1 同批） |
| F16 | controls | `breadcrumb_bar.rs:35` `BreadcrumbClick` / `:426` `BreadcrumbClicked`、`info_bar.rs:71` `InfoBarClick`、`title_bar.rs:26` `TitleBarClick`；`notice_row.rs:34` `NoticeHit`、`navigation/dock_rail.rs:274` `DockHit`、`decl.rs:116` `DeclHit`；`tab_view.rs:42` `TabViewAction`、`tree_view.rs:63` `TreeAction`；`menu_flyout.rs:25` `MenuInvoked`、`command_bar_flyout.rs:239` `CommandInvoked`、`navigation/dock.rs:111` `DockActivated`、`form.rs:113` `FormLinkClicked`、`calendar_date_picker.rs:35` `DatePicked`、`table.rs:204` `TableRowClicked` | **仍在** | 五套后缀一套没动。本轮新增证据：同一文件里 `BreadcrumbClick`（命中结果枚举）与 `BreadcrumbClicked`（动作结构体）并存——命中结果一半叫 `*Click` 一半叫 `*Hit`，比第一轮描述的更乱 | 是 | 新开书（controls 契约整形） |
| F17 | controls | `items_repeater.rs:79` `ItemsRepeater`、`menu_flyout.rs:35` `MenuFlyout` | **仍在** | 两个公开控件仍不带 `Metro` 前缀；`docs/DEV_GUIDE.md:181`、`:260` 直接按现名写用法，没有「显式例外」的说明 | 是 | 新开书（同上） |
| F18 | controls | `kanesumi-controls/src/lib.rs:22` `pub mod decl`、`:59` `pub mod retained` | **仍在** | 旧手算范式仍进主契约；消费方仍是 `retained.rs` 与 gallery（`kanesumi-gallery/src/app.rs:1217`、`:4503`，不发布），元素树那套没有变 | 是 | 新开书（同上） |
| F19 | platform | `kanesumi-platform/src/lib.rs:265` `pub mod toml_lite`；`toml_lite` 的 `parse` 仍返回 `Result<Doc, String>` | **仍在** | 内部解析器整块公开未动 | 是 | 新开书 |

### P1（第一轮 10 条）

| # | crate | 项（本轮文件:行） | 状态 | 依据与说明 | 破坏性 | 归口 |
|---|---|---|---|---|---|---|
| F20 | 全部 | 未 NE 枚举：core 9 / canvas 13 / element 22 / controls 84 / platform 14 / harness 20；已 NE：0 / 1 / 3 / 5 / 7 / 4 | **仍在** | 与第一轮相比 platform 多 1 个 NE，来自本轮新增的 `SelectionKind`（`kanesumi-platform/src/selection.rs:19-20`）——新代码守了规矩，旧枚举一条没补 | 是 | 新开书 |
| F21 | 全部 | 有 pub 字段结构体 / 已 NE：core 17/0、canvas 39/1、element 34/0、controls 160/0、platform 11/3、harness 19/2 | **仍在（面在变宽）** | 高危结构一条未动：`canvas/src/text.rs:37` `TextLayoutOptions`、`element/src/props.rs:100` `LayoutProps`、`controls/dropdown_menu.rs:42` `MenuItem`、`harness/src/app.rs:82` `AppConfig`。本轮新增面又带进 5 个 pub 字段结构（见 N3） | 是 | 新开书 |
| F22 | 全部 | `kanesumi-harness/src/render.rs:414` `render_backends() -> Vec<wgpu::Backends>`；`kanesumi-canvas/src/lib.rs:50` `pub use rustybuzz::ttf_parser`；`kanesumi-i18n/src/lib.rs:17` `pub use fluent_bundle::{FluentArgs, FluentValue}`；`kanesumi-anim/src/lib.rs:26` `pub use sokuou::{…}`；`kanesumi-a11y/src/lib.rs:28-30`；`kanesumi-appmenu/src/install.rs:34-39` | **部分修** | 六处泄漏原样，但**硬阻断已解除**：`kanesumi-anim/Cargo.toml:21` 已是 `sokuou = { version = "1.0" }`（registry，Sokuou 1.0.0 已上架），第一轮「git 依赖的 crate 不能作为 registry 依赖解析」不再成立；剩下的只是「sokuou / wgpu / rustybuzz / fluent 的 semver 变成 Kanesumi 的 semver」这条兼容责任 | 是 | L1（harness/render 两处）+ 新开书（i18n/anim） |
| F23 | canvas | `kanesumi-canvas/src/lib.rs:9` `pub mod census`、`:12` `pub mod font_index` | **仍在** | `census.rs:35` 的 `Event` 与 `element::Event` 仍同名不同义 | 是 | 新开书 |
| F24 | controls | `kanesumi-controls/Cargo.toml:22` 依赖 `kanesumi-platform`；`src/icon_button.rs:86` `with_theme_icon` | **仍在** | 控件库→服务层这条边未断，第三方只要按钮仍要付 D-Bus 线程代价 | 是 | 用户拍板（分层）→ 新开书 |
| F25 | 全部 | `canvas/census.rs:35` `Event`；`element/tree.rs:254` `FramePhases` vs `render/canvas_v2.rs:265` `FramePhases`；`harness/testing.rs:36` `Surface` vs `role.rs:83` `SurfaceKind`；`controls/dialog.rs:33` `DialogButton` vs `dialog_button.rs:32` `MetroDialogButton` | **仍在** | 四组重名/近名一处未合，`API_STABILITY` 里也没有「Surface* 四兄弟」对照表 | 是 | 新开书 |
| F26 | core | `brush.rs:16` `ThemeColor`（19 变体）、`accent.rs:28` `ColorScheme`、`typography.rs:7` `FontWeight`、`brush.rs:69` `Brush`、`geometry.rs:54` `CornerRadius`、`typography.rs:28` `TextVAlign`、`scroll_tracker.rs:80` `Phase`、`snap_tracker.rs:85` `Origin`、`:96` `SnapEvent` | **仍在** | core 9 个枚举 NE 数仍为 0 | 是 | 新开书 |
| F27 | i18n | `kanesumi-i18n/src/lib.rs:20-23` `RUNTIME_ROOT` / `RUNTIME_DIR = /usr/share/kanesumi/i18n`；`:27` `SYSTEM_DIR = /usr/share/ether/i18n`（降为兼容层）；`:64-70` `KANESUMI_I18N_DIR` + `ETHER_I18N_DIR` 别名 | **部分修** | d2 已按用户 2026-12-02 裁定改成「环境变量 → `/usr/share/kanesumi/i18n` → Ether 兼容根」；第一轮建议里的 **`$XDG_DATA_DIRS` 仍未接**（`dirs_from` 只拼 env + 两个固定目录，`lib.rs:75-82`）。非 XDG 前缀安装（`/usr/local`、`$HOME/.local`）仍需靠环境变量 | 否 | d2 已做主体，XDG 一路留待裁定 |
| F28 | core/harness | `kanesumi-core/src/colors.rs:175` `ether_dark`、`:182`；`theme.rs:85` `ether_dark`、`:93` `ether_light`、`:98-101` `Default` = 亮色；`tokens.rs:44-45` `pub const fn ether()`（`theme.rs:46,61` 两处用它造色板）；`indicator.rs:147` `ether`；`kanesumi-harness/src/tree_host.rs:61-62` `TreeApp::theme()` 默认 `ether_dark` | **仍在** | 无 `kanesumi()` / `kanesumi_dark()` / `kanesumi_light()` 别名；core 默认亮、harness 默认暗的分裂照旧；四个「ether」构造子全在公共面 | 是 | 新开书 |
| F29 | 全部 | 例：`kanesumi-core/Cargo.toml:3-11`（`description` / `license` / `repository` / `readme` / `keywords` / `categories` 齐） | **已修** | d1 统一补齐了元数据；`LICENSE` 是否随包走属 d1 的 `cargo package --list` 结论（本轮未复跑） | 否 | 已由 d1 关闭 |

## 三、本轮新增问题

| # | crate | 项（文件:行） | 问题 | 建议 | 归口 | 破坏性 |
|---|---|---|---|---|---|---|
| N1 | platform | `kanesumi-platform/src/app/lifecycle.rs:18` `pub enum ActionParam`（`String` / `Bool` / `Int`） | b5b 新增的事件载荷枚举**没有 `#[non_exhaustive]`**，且它出现在 `LifecycleEvent::ActionInvoked { params }` 的公共载荷里（`:30-34`）。门户 / 桌面将来多给一种 D-Bus 参数类型（`Double`、数组）就得加变体 | 标 NE，并让 `LifecycleEvent` 一起标（与 F7 同一处改） | L1（b5b 生命周期域） | 是 |
| N2 | platform | `kanesumi-platform/src/lib.rs:543` `pub fn publish(&self, event: PlatformEvent)`（注释自称「应用不应调用」）；`selection.rs:33` `set_reader(impl Fn(RequestId, SelectionKind, String) -> bool + Send + Sync)`、`:40` `clear_reader`；`portal/mod.rs:159` `set_default_parent_window`、`:169` `clear_default_parent_window`、`:178` `default_parent_window` | 外壳注入点全部进了公共快照：既有闭包唯一形态的注册口（`set_reader`），又有进程全局可变状态（`DEFAULT_PARENT_WINDOW`，`portal/mod.rs:155`）。发布后这两个口既是兼容负担，也是「应用能伪造外壳事件 / 抢改进程级父窗口」的隐患 | 归入「壳侧 API」：`#[doc(hidden)]` 或单独 feature（如 `shell`）；至少把 `set_reader` 的闭包换成 trait 对象 + 具名 trait，便于将来投影 | L1（b1b / b6b 同文件）或新开书 | 否（收窄是加法） |
| N3 | canvas | 本轮新增的 pub 字段结构：`kanesumi-canvas/src/text.rs:217` `FontStyle`（2 字段）、`rich_text.rs:63` `RichStrikeout`、`:70` `RichBackground`、`:237` `RichLineCarets`（5）、`:250` `RichCaretMap` | c3b / c3c 的富文本面把 canvas 快照从 259 条推到 284 条，带进 5 个无 NE 的配置 / 输出结构。`FontStyle` 尤其像「调用方会构造」的配置（有 `plain()`，`text.rs:224`），却没有 `Default` | 与 F21 合并处理：`FontStyle` 补 `Default` + NE，其余输出结构只补 NE | 新开书（F21 同一张） | 是 |

## 四、逐 crate 结论

发布名单起点仍是 `ARCHITECTURE.md:74-75`，但**该行已过期**（render / structure 已由用户 2026-12-02 拍板不发布，
见 `docs/third_party/reports/tp-d1.md:75`），下表按实际可发布集合写。快照条数以本轮 `API_SURFACE.txt` 为准。

| crate | 快照条数 | 结论 | 理由与冻结前前置（全部来自上文条目） |
|---|---|---|---|
| `kanesumi-core` | 108 | **发布** | 纯数据层，形态没问题。前置：F20 / F21（17 个 pub 字段结构 0 个 NE）、F26（9 枚举 0 NE）、F28（默认主题名与默认值分裂） |
| `kanesumi-canvas` | 284 | **发布** | `Scene` / `TextEngine` / `DecodeService` 形态已对（`scene.rs:106-107` 已 NE）。前置：F23（`census` / `font_index` 内部类型）、F21 + N3（富文本新增面）、F20 |
| `kanesumi-element` | 409 | **发布（被 B3 结构卡住）** | 元素树是唯一正典范式，但 `Cargo.toml:21` 仍依赖已 `publish = false` 的 `kanesumi-structure`，打包解析即失败（tp-d1 报告 B3），**「发布」当前是结论不是可执行状态**。前置：B3 + F5 / F8 / F9 / F14 |
| `kanesumi-controls` | 1247 | **发布，但先收面（被 B3 卡住同因）** | 占快照一半。`dev-dependencies` 仍指 `kanesumi-render`（已不发布），同样卡在 B3。前置：F16 / F17 / F18 / F21 / F24 + B3 |
| `kanesumi-platform` | 139 | **发布（先处理 N2）** | 仍是最接近「句柄 + 属性 + 事件」的一层（`open_file -> RequestId` + `PlatformEvent`）。前置：F7 / F10 / F19 + N1 / N2 |
| `kanesumi-harness` | 313 | **发布，但内部模块降级** | 真应用绑的只有 `TreeHost` / `TreeApp` / `run`；`perf` / `testing` / `render` / `dmabuf` / `snapshot` / `platform` 明细仍是实现。前置：F6 / F11 / F12 / F13 / F14 / F22 + B3（`controls` 卡住它也卡住） |
| `kanesumi-a11y` | 15 | **发布** | 面最小、纯桥接（`lib.rs:28-30`），后续加描述 / 动作回灌都是加法。唯一冻结项：把 `accesskit 0.25` 写进 `API_STABILITY` §二兼容责任（F22） |
| `kanesumi-render` | 未覆盖 | **内部化（用户已拍板）** | `Cargo.toml:16` `publish = false`；`GpuContext` 的 wgpu 字段因此不再是契约。剩一件事：`ARCHITECTURE.md:74` 与本结论对齐（F2 残留） |
| `kanesumi-anim` | 未覆盖 | **发布** | 硬阻断已解：`Cargo.toml:21` 吃 registry 版 sokuou 1.0。前置：F22（`lib.rs:26` 重导出仍让 sokuou 的 semver 变成 anim 的 semver，写进 §二） |
| `kanesumi-structure` | 未覆盖 | **合并进 element（用户已拍板不发布）** | `Cargo.toml:16` `publish = false`；真实消费面仍只有 `grid::adaptive_columns`（`kanesumi-structure/src/grid.rs:297`，被 `kanesumi-element/Cargo.toml:21` 引用）。grid 并入 element 的动作未做 → B3 |
| `kanesumi-i18n` | 未覆盖 | **发布** | 面小、机制完整。前置：F22（`lib.rs:17` fluent 类型包装）、F27 的 XDG 一路（可选，需裁定） |
| `kanesumi-appmenu` | 未覆盖 | **发布（Linux-only）或首版内部化** | 跨平台部分只有 `tree`；`install.rs:34-39` 仍吃 `&Connection` / `&WlSurface`。决定权在 F3 / F22 |
| `kanesumi-gallery` / `kanesumi-cli` | — | **不发布** | 均已 `publish = false`（F1 已修） |

**名单汇总**：发布 10（core / canvas / element / controls / platform / harness / a11y / anim / i18n / appmenu），
其中 element / controls / harness 三个**被 B3 卡住、现在发布不出去**；内部化 3（render / gallery / cli）；
合并 1（structure → element）。与第一轮的差别只有 render / structure 两条——**用户拍了拍板，代码也跟上了，
文档没跟上**。

## 五、`API_STABILITY.md` §五 逐条对照

| §五 区域 | 本轮证据（文件:行） | 判定 | 说明 |
|---|---|---|---|
| 对话框按钮 | `kanesumi-controls/src/dialog.rs:76-79`（`focused_button` 注释「只服务即时模式」）；`:348-349`（`has_command_children` 有真节点就不自绘）；`:421-429`（自绘按钮与 `MetroDialogButton::paint_at` 共用）；`:1107-1108`（节点模式读框架焦点）；`dialog_button.rs:32` `MetroDialogButton` | **建议冻结前收敛** | 与第一轮同状：语义已按真节点定稿，自绘兜底仍在公共面（`render` / `hit_button` / `focused_button` 都在快照里）。本轮未发现新变化 |
| 无障碍平台桥 | `kanesumi-a11y/src/lib.rs:28-30`；`kanesumi-harness/src/tree_host.rs:1068` `a11y_update()`；`kanesumi-harness/Cargo.toml:69` `a11y = ["dep:kanesumi-a11y", "kanesumi-a11y/at-spi"]` | **已收敛** | 纯新增面，本轮零变化。唯一冻结项仍是把 `accesskit 0.25` 写进 §二兼容责任（F22） |
| 画布路径能力 | `kanesumi-canvas/src/scene.rs:105-107` `SceneCommand` 已 NE；`scene.rs` 仍无任意路径图元 | **已收敛** | 加图元属新增；能力缺口（无 `fill_path`）是「没做」不是「不稳」，写发布说明即可 |
| 命名遗留 | `kanesumi-controls/src/context_menu.rs:150`、`dropdown_menu.rs:519`（`path_at` → `try_path_at`）；`tab_row.rs:233`（`overflowing` → `has_overflow`）；`tree_view.rs:130`（`visible_rows` → `compute_visible_rows`）；`switch.rs:151`（`with_label` → `with_header`）；`kanesumi-controls/tests/deprecated_names.rs` 仍在 | **已收敛（同族另案仍在）** | `try_*` / `is_` / `has_` 约定与旧名转发都还在。**同族另案 F16 一条未动**，仍是冻结前必须收敛项 |
| `EventCtx` 的读查询 | `kanesumi-element/src/widget.rs:437` `pub struct EventCtx`；`:295-298` / `:333-336` / `:409-412` / `:595-600` `children` / `child_props`；`:605` `parent`；`:613` `focus_id` | **已收敛** | 只读、本轮零变化 |
| 表面角色 `EtherRole` | `kanesumi-harness/src/role.rs:11-12`（8 变体 + NE） | **已收敛** | 协议名不改是对的；待补「协议面，永久保留」一行进 §二（F28 附带项），仍没写 |
| 表面类型 `SurfaceKind` | `kanesumi-harness/src/role.rs:82-83`（6 变体 + NE）；`EtherRole::surface_kind()` 映射未动 | **已收敛** | 语义已钉死；与 `testing::Surface`（`testing.rs:36`）的区分仍只靠文档（F25 / F14） |

**§五 之外仍在动（本轮复核结论不变，且在变宽）**：控件事件命名（F16）、临时值常量（F15）、
`decl` / `retained` 旧范式（F18）、五栈发布面（F3，`anim` / `i18n` / `appmenu` 仍零覆盖）、
以及本轮新入的富文本结构面（N3）。

## 六、五类检查的逐 crate 复核

记号：✅ 达标；⚠️ 有缺口但可增量补；❌ 结构性不满足。括号内为本轮脚本口径（枚举总数 / 已 NE；
有 pub 字段结构体总数 / 已 NE）。

| crate | NE 枚举 | `Default` + 链式 | 句柄 + 属性 + 事件 | 内部类型泄漏 | 命名一致 |
|---|---|---|---|---|---|
| core | ❌ 9 / 0 | ✅ 与第一轮同（17 个里 11 有 `Default`） | ✅ 纯数据 | ✅ | ⚠️ `ether` 主题名（F28） |
| canvas | ⚠️ 13 / 1 | ⚠️ 新增 5 个 pub 字段结构无一有 `Default`（N3） | ⚠️ `Job = Arc<dyn Fn>` 未变 | ❌ `census` / `font_index`（F23） | ⚠️ `Event` 撞名（F25） |
| element | ⚠️ 22 / 3 | ⚠️ `LayoutProps` 有 `Default` 无 NE | ⚠️ `Action = Box<dyn Any>` + 闭包写属性（F8 / F9） | ✅（`testing` 除外，F14） | ✅ |
| controls | ❌ 84 / 5 | ❌ 160 个 0 NE | ❌ 同上 | ⚠️ `decl` / `retained`（F18） | ❌ 五套后缀（F16）+ 两个 widget 缺 `Metro`（F17） |
| platform | ✅ 14 / 7 | ✅ 11 个里 3 NE；新增 `SelectionKind` 一落地就 NE | ⚠️ 范本仍在，例外是 `Platform::new(waker)`（F10）+ 新增 N2 注入口 | ⚠️ `toml_lite`（F19） | ✅ |
| harness | ⚠️ 20 / 4 | ⚠️ 19 个里 2 NE | ❌ `App` / `&'static mut`（F13） | ❌ `testing` / `perf` / `render`（F14 / F22） | ❌ `CanvasV2` 同名（F12）、`Surface*`（F25） |
| a11y | — 0 枚举 | — | ✅ 纯数据 | ✅（accesskit 设计使然） | ✅ |
| anim | — 1 / 0 | ⚠️ 无 `Default` | ✅ 纯数值 | ❌ sokuou 重导出（F22，已非阻断） | ✅ |
| structure | ❌ 2 / 0 | ❌ 8 个 0 NE | ❌ 闭包 builder 未变 | ✅ | ⚠️ 仅 gallery 消费 |
| i18n | — 1 / 0 | ⚠️ `Domain` 无 `Default`（自有宏） | ⚠️ `tr_args(&FluentArgs)` 仍阻断 | ❌ fluent 重导出（F22） | ✅ |
| appmenu | ❌ 2 / 0 | ⚠️ `MenuItem` 无 `Default` 未变 | ⚠️ `walk(&mut dyn FnMut)` 未变 | ⚠️ `install` 吃 wayland 类型 | ✅ |

## 七、统计与证据等级

| 项 | 结果 |
|---|---|
| 覆盖 | 14 个 crate 全部纳入核对（12 个库 + gallery / cli）；7 个受闸 crate 有快照，5 个（anim / i18n / appmenu / render / structure）仍零覆盖 |
| 快照 | 2533 行 / 7 节 / 2515 条（core 108、canvas 284、element 409、controls 1247、platform 139、harness 313、a11y 15）；第一轮 2460 条，净增 55 条 |
| 第一轮清单 | 29 条：已修 2（F1 / F29）、部分修 3（F2 / F22 / F27）、仍在 24 |
| 本轮新增 | 3 条（N1 破坏性、N2 非破坏、N3 破坏性） |
| 发布候选 | 10 个，其中 3 个（element / controls / harness）被 B3 结构依赖卡住，当前发不出去 |

**证据等级**：⚠️ 静态阅读 + 逐条 `文件:行` + `git diff 6a18d76..HEAD -- docs/API_SURFACE.txt`。
本任务按任务书**不跑 cargo**，因此 `cargo test -p kanesumi-element --test api_surface` **未运行**，
快照与源码的一致性只做了抽查（按 diff 逐条回源码定位），没有用闸门做权威比对。

**本轮核对过（✅ 有出处）**：F1–F29 全部 29 条的当前文件:行；本轮新增的 3 条；`API_STABILITY` §五 全部
7 个区域；`git log 6a18d76..HEAD` 的 47 个提交对公共面的净变化（快照 diff +56/-1 行）。

**未覆盖（❌ 明确划界）**：

- ❌ 未跑任何 cargo 命令（含 `--dry-run`、`api_surface` 闸门）；B3 的「element / controls / harness 打不出去」
  是读 tp-d1 报告的结论，本轮没有复跑证实。
- ❌ 未在主仓侧对拍 Ether 的实际调用面：本检出没有 Ether 源码，「谁消费」仍只按仓内消费方判。
- ❌ 未审 `#[cfg]` 条件编译差异面：a11y 的 `at-spi`、harness / platform 的 Linux-only 项在快照里仍与
  跨平台项混编。第一轮把这条留给「d4-final 在 Linux 上重跑闸门时逐条标」；本轮仍按任务书只读、不跑 cargo，
  **这条没做**，不是「已收敛」。
  （附注：F28 的 `Tokens::ether` 起初在本轮 grep 里漏掉，后按 `pub const fn` 补中 `tokens.rs:45`，已回填上表。）
- ❌ 未交叉核对宏导出面（i18n `domain!`、控件 decl 宏）与 `cargo doc` 的 public items 列表。
- ❌ 未评估 0.1.0 的文档质量（README / docs.rs 注释完整性），只审签名与结构。

## 八、与第一轮的差异表

| 维度 | 第一轮（tp-d4，基于 2c9b73d） | 本轮（tp-d4-final，基于 349d4e9） | 差异性质 |
|---|---|---|---|
| 基线 | 2c9b73d（四道并行条表刚立） | 349d4e9（L1 / L2 / L3 / L4 全部合入） | 覆盖四道全部合入的成果 |
| 快照规模 | 2478 行 / 2460 条 | 2533 行 / 2515 条（+25 canvas、+12 platform、+8 harness、+5 element、+5 controls） | 净增 55 条，全部为加法 |
| 问题数 | 29（P0 19 / P1 10） | 29 条复核 + 3 条新增 | 未清零，反增 3 条 |
| 已清零 | — | F1（`publish = false`）、F29（元数据） | 2 条 |
| 部分收敛 | — | F2（用户拍板 render 不发布）、F22（sokuou 已上架，硬阻断解除）、F27（d2 换根 + 环境变量） | 3 条 |
| 破坏性项 | 22 条 | 首轮 22 条里 F2 随拍板退出（已不发布）、F1 / F29 本是非破坏性；现役破坏性 21 条 + 新增 2 条（N1 / N3）= **23 条** | 22 → 23 |
| 归口变化 | L1 6 / d1 2 / d2 1 / 新开书 17 / 用户拍板 3 | L1 6 + 2（N1 / N2 可并进同文件）/ d1 1（F2 文档）/ d2 1（F27 的 XDG 一路待裁定）/ 新开书 19（含 F21+N3 同批）/ 用户拍板 3（F3 全发与否、F24 分层、F27 是否需要 XDG） | 总量变多，但 L1 那 6 条仍是同一批文件 |
| 名单 | 发布 10 / 内部化 3 / 合并 1（render、structure 待拍板） | 同上，但拍板已落，剩 B3 结构动作与文档同步 | 结论不变，可执行性变差（B3） |
| 实证 | F7 / F5 只是「将会破坏」的推断 | F5（`event.rs:238-243` 给 `Drop` 加字段）与 F7（`lifecycle.rs:30` 加 `ActionInvoked`）都在本轮周期内**真发生过公共面改动**，推断变成既成事实 | 风险等级上修 |
