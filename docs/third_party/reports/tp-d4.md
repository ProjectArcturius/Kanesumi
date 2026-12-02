# tp-d4：公共面冻结评审（只读）

基于 `origin/main` 2c9b73d。本任务不跑 cargo，结论全部来自静态阅读；`docs/API_SURFACE.txt`
（2478 行、7 节、2460 条签名）为清单真源，源码为逐条核对来源。

**结论一句话**：7 个受闸 crate 的骨架方向对（`Platform` 的请求-事件、元素树的句柄-属性-事件、
`SceneCommand` 的 `#[non_exhaustive]` 都已成立），但**五栈发布名单里有 5 个 crate 完全没过闸、
5 个受闸 crate 的公共面有大量「发布后即锁死」的裸结构 / 裸枚举 / 内部类型 / 临时值**；
按现状冻结会把 29 处应当在 0.1.0 前处理的问题一起冻进去，其中 22 处一旦上传就是破坏性变更。

## 一、口径与图例

- 破坏性列：`是` = 现在改会改变 0.1.0 的公共面；`否` = 纯新增或文档 / 工具级。
  **尚未上传 crates.io，所以所有 `是` 都还是零成本**；这正是本轮评审存在的意义。
- 归口：`L1` / `L2` 指 `BRANCHES.md` 对应道（只在同文件顺手做），`新开书` 指冻结前需另立任务，
  `d1` / `d2` 指 L4 后续书，`用户拍板` 指发布名单 / 产品定位类裁定。
- 「谁消费」只按仓内消费方计（本检出无 Ether 主仓源码）；未发布的应用（gallery / cli）消费
  不计作公共契约，只作「当前真实用法」的证据。

## 二、问题清单

### P0 · 冻结前必须处理（改公共面，或定发布集合）

| # | crate | 项（文件:行） | 问题 | 建议 | 归口 | 破坏性 |
|---|---|---|---|---|---|---|
| F1 | 全部 | `kanesumi-gallery/Cargo.toml`、`kanesumi-cli/Cargo.toml` | 两个「不发布」的 crate 都没有 `publish = false`，`cargo publish` 会对它们照常打包上传；cli 还会把 `kanesumi` 二进制名占掉 | 两处加 `publish = false`；同时在根 README 写明发布清单 | d1 | 否 |
| F2 | 全部 | `kanesumi-element/tests/api_surface_scan.rs:16`「render 是外壳内部实现，暂不计入」 vs `docs/third_party/ARCHITECTURE.md:74`「crates.io 发布这些：… render …」 | 同一个 crate 一边被判为「无应用侧契约」而不进闸，一边在发布名单里。`kanesumi-render/src/context.rs:42-48` 的 `GpuContext` 还把 5 个 `wgpu` 类型做成 `pub` 字段 | 二选一：**不发布 render**（推荐，harness 已包装 `CpuRenderer` / `CanvasV2`），或把 render 并入闸门并把 `GpuContext` 字段私有化、只留访问器 | 用户拍板 → d1 | 是 |
| F3 | 五栈 | `kanesumi-element/tests/api_surface_scan.rs:29-37`（`CRATES` 只有 7 个） | `anim` / `render` / `structure` / `i18n` / `appmenu` 在 §7 发布名单内，但公共面零覆盖、零快照；其中 `appmenu` 的 `install`（`kanesumi-appmenu/src/install.rs:34-39`）直接吃 `wayland_client::{Connection, WlSurface}` | 冻结前把 12 个发布 crate 全部并入 `CRATES`，一次性重新生成快照；`appmenu` 文档标注 Linux-only + wayland 版本契约 | 新开书 | 否 |
| F4 | 全部 | `api_surface_scan.rs:59-68` | 闸门只收 `pub fn` / `pub const fn` / `pub struct` / `pub enum` / `pub trait`。`pub type`（`kanesumi-element/src/tree.rs:36` `Action`、`kanesumi-canvas/src/decode.rs:129` `Job`、`kanesumi-platform/src/app/lifecycle.rs:14` `PlatformData`）、`pub const`（`kanesumi-core/src/sizes.rs:323`、`kanesumi-element/src/scroll.rs:34,40`）、结构体**字段**、`pub use`、宏，以及 **trait 方法签名**（扫描只收 `pub trait X {` 一行，`App`（`harness/src/app.rs:358`）、`TreeApp`（`tree_host.rs:33`）、`Widget` 的方法全在快照外） | 扫描补 `pub type` / `pub const` / 结构体字段行；不能补的写进 `API_STABILITY.md` §二「不算契约」并在报告说明 | 新开书 | 否 |
| F5 | element | `kanesumi-element/src/event.rs:172`（`pub enum Event`，未 NE；228-238 为本周 tp-b2 新增的 6 个拖放变体） | 最核心的路由事件枚举无 `#[non_exhaustive]`，本周已经用「加变体」扩展过一次；任何下游 `match` 都要重编 | 标 `#[non_exhaustive]`，仓内所有 `match` 补 `_` 兜底 | L1（与 b1b/b2b 同文件） | 是 |
| F6 | harness | `kanesumi-harness/src/app.rs:167` `InputEvent`、`:235` `LockEvent`、`kanesumi-harness/src/layers.rs:97` `LayerCommand`、`:136` `LayerEvent`、`app.rs:928` `ImeAction` | 全是「会随平台能力增长」的事件枚举，全部未 NE；`InputEvent` 的 `ScrollInput`（`app.rs:207`）就是 tp-b2 现加的例子，注释还写着「传统 App 忽略本变体即可」——实际要下游加 `_` 才能编过 | 五个枚举统一标 NE | L1 | 是 |
| F7 | platform | `kanesumi-platform/src/app/lifecycle.rs:18` `LifecycleEvent`、`:29` `AcquireOutcome` | 生命周期事件只有 `Activated` / `Opened` 两变体，且未 NE；`AcquireOutcome` 只有 `Primary` / `Secondary`，缺 `Debug`；platform 其余事件枚举（`PlatformEvent` / `Urgency` / `CloseReason` / `SettingSource` / `ReloadOutcome`）都已是 NE，独缺这两个 | 两处补 NE；`AcquireOutcome` 补 `Debug` | L1（b5b 生命周期域） | 是 |
| F8 | element/harness | `kanesumi-element/src/tree.rs:36` `pub type Action = Box<dyn Any>`；`kanesumi-harness/src/tree_host.rs:45` `on_action(..., action: Action)`；`kanesumi-harness/src/testing.rs` `payload_message(&(dyn Any + Send))` | 控件动作的唯一通道是类型擦除 + downcast，且 `Action` 不在快照里（F4）。这是「句柄 + 属性 + 事件」投影的**硬阻断点**：C ABI 无法表达 `Box<dyn Any>` | 新增具名事件枚举（如 `WidgetEvent { id, kind: WidgetEventKind }`，未 NE）作为规范通道，`on_action` 保留一周期；事件枚举按控件族逐步补齐，先覆盖 button/check/tab/list/text | 新开书（element 契约） | 否 |
| F9 | element | `kanesumi-element/src/tree.rs:1128` `update_props(id, impl FnOnce(&mut LayoutProps))`、`:1205` `edit(id, impl FnOnce)` | 属性写只有闭包形态；读有 `props(id)`（`:1123`），写没有「按 Id 直接写值」的形态，投影时要凭空造一个 setter | 加 `set_props(id, LayoutProps)` 与 `patch_props(id, &LayoutPropsPatch)`；`edit` 保留 | 新开书（同上） | 否 |
| F10 | platform | `kanesumi-platform/src/lib.rs:272` `Platform::new(waker: Arc<dyn Fn() + Send + Sync>)`；`:30` `pub struct RequestId(pub u64)` | 构造唯一入口要求闭包（2026-11-28 条要求闭包只能是便捷写法）；`RequestId` 字段公开 = 下游可伪造句柄，句柄语义失效 | 加 `Platform::with_wake(mpsc::Sender<()>)` 或 `wake_handle()`；`RequestId` 字段改私有 + `pub const fn get()`（`from_u32` 已有） | L1（platform 域） | 是 |
| F11 | harness | `kanesumi-harness/src/layers.rs:24` `pub struct LayerId(pub u32)` | 同 F10：句柄可被外部伪造；`LayerId` 是图层 API 的钥匙 | 字段私有 + `get()`；构造只留 crate 内 | L1 | 是 |
| F12 | harness | `kanesumi-harness/src/canvas_v2.rs:14` `pub struct CanvasV2(pub kanesumi_render::CanvasV2)` | 同名类型两处（render / harness），且公开元组字段把 render 类型塞进 harness 签名；`into_inner()` 也在快照里 | 改为 `pub use kanesumi_render::CanvasV2;`（若需要同名）或私有字段 + `as_inner`/`into_inner` | L1 | 是 |
| F13 | harness | `kanesumi-harness/src/app.rs:358`（`#[deprecated] pub trait App`）、`platform.rs:441` `run(app: &mut dyn App)`、`session_lock.rs:184` `run(app: &'static mut dyn App, engine: TextEngine)` | 发布一个**已标注弃用**的 trait 作为 0.1.0 契约（trait 本体约 50 个方法，快照只记一行 `pub trait App {`），还带 `&'static mut` 的生命周期约束（`platform.rs:446` 靠 `transmute` 延长借用）；新应用只该看到 `TreeApp` | `App` / `run` 标 `#[doc(hidden)]` 并移入 `legacy` 模块（或 feature `legacy-app`）；API_STABILITY 记一行「过渡用，删于 0.2」 | 新开书 | 是 |
| F14 | element/harness | `kanesumi-element/src/lib.rs:26`（`element/src/testing.rs`）、`kanesumi-harness/src/lib.rs:41`（`pub mod testing`）、`harness/src/testing.rs:36` `pub enum Surface` | 测试设施（`TestHarness`、`Surface`、`probe`/`each_frame` 闭包）进公共契约：element 33 项、harness 40 项；`Surface` 还与 `SurfaceKind`、`SurfaceClass` 撞名 | 两处 `#[doc(hidden)]`（或 feature `testing`）；`Surface` 改名 `TestSurface` | 新开书 | 是 |
| F15 | core/controls/element/platform | `kanesumi-core/src/sizes.rs:323` `pub const MENU_MAX_HEIGHT: f32 = 504.0`、`kanesumi-controls/src/dropdown_menu.rs:36` 再导一份；`kanesumi-controls/src/list_view.rs:31` `TYPE_AHEAD_TIMEOUT_MS`；`kanesumi-core/src/interaction.rs:91`、`kanesumi-element/src/scroll.rs:34,40`；`kanesumi-platform/src/icons/mod.rs:27` `ICON_QUERY_CACHE_CAPACITY` | `CANON_VS_TEMPORARY.md` 明确登记为临时（T26 / T27 / T30），代码却以 `pub const` 对外；其中 `ICON_QUERY_CACHE_CAPACITY` 纯属实现细节。临时值与公共契约正面冲突 | 全部改私有（或至少 `pub(crate)`）；`MENU_MAX_HEIGHT` 删掉 controls 的重复导出，只留一处 | 新开书（数值清理，可与 d1 同批） | 是 |
| F16 | controls | `controls/src/breadcrumb_bar.rs:35`、`info_bar.rs:71`、`teaching_tip.rs:38`、`title_bar.rs:26`（`*Click`）；`notice_row.rs:34`、`notification_card.rs:86`、`panel_row.rs:121`、`navigation/dock_rail.rs:274`、`decl.rs:116`（`*Hit`）；`pager_control.rs:35`、`swipe_control.rs:36,63`、`tab_view.rs:42`、`tree_view.rs:63`（`*Action`）；`menu_flyout.rs:25`、`swipe_control.rs:320`、`command_bar_flyout.rs:239`（`*Invoked`）；`navigation/dock.rs:111` `DockActivated`、`form.rs:113` `FormLinkClicked`、`calendar_date_picker.rs:35` `DatePicked`、`table.rs:204` `TableRowClicked`（过去式） | 同一语义（控件事件）五套后缀。发布后改名全是破坏；现在改只改仓内 | 冻结前定一条：`<控件><过去式事件>`（`DockActivated` 一族）为规范，`*Hit` 只留给命中测试结果；一次性机械改名 + 快照重生成 | 新开书（controls 契约整形） | 是 |
| F17 | controls | `items_repeater.rs:79` `ItemsRepeater`、`menu_flyout.rs:35` `MenuFlyout`（导出 `lib.rs:146,153`） | 17 个公开的 `impl Widget` 类型里只有这两个不带 `Metro` 前缀；`Metro*` 是仓内硬约定（AGENTS §二） | 补前缀 `MetroItemsRepeater` / `MetroMenuFlyout`，或写进 `DEV_GUIDE` 作显式例外 | 新开书（同上） | 是 |
| F18 | controls | `kanesumi-controls/src/decl.rs:27,42,375`（`DeclAction` / `Decl` / `DeclChange`）、`retained.rs`（`lib.rs:59` `pub mod retained`） | `decl` 是旧手算路径的声明式 DSL，消费方只有 gallery（不发布）与 `retained`；元素树才是正典。两套 UI 范式同时发进 0.1.0 | `decl` / `retained` 收进 `#[doc(hidden)]` 或 `legacy` 模块，不进主契约 | 新开书（同上） | 是 |
| F19 | platform | `kanesumi-platform/src/lib.rs:210` `pub mod toml_lite`；`toml_lite/mod.rs:109` `pub fn parse(text: &str) -> Result<Doc, String>` | 内部 TOML 解析器整块公开（19 项），错误类型是 `String`；消费方只有未发布的 cli | `#[doc(hidden)]`（cli 走 path 依赖不受影响）；`parse` 错误改 `ParseError` | 新开书 | 是 |

### P1 · 冻结前应处理（不处理就要在文档里明确豁免）

| # | crate | 项（文件:行） | 问题 | 建议 | 归口 | 破坏性 |
|---|---|---|---|---|---|---|
| F20 | 全部 | 枚举统计：core 9 / canvas 13 / element 21 / controls 84 / platform 12 / harness 20 / structure 2 / render 1 / anim 1 / i18n 1 / appmenu 2；已标 NE 的只有 canvas 1、element 2、controls 5、platform 6、harness 4 | 与 `API_STABILITY.md:42,53`「可扩展枚举从第一天标」差距很大。controls 的 84 个里 79 个未标，含 `ControlState`（`state.rs:5`）、`NotificationEvent`（`notification.rs:63`）、`TreeAction`（`tree_view.rs:63`）、`TabViewAction`（`tab_view.rs:42`） | 按「事件类 → 配置类 → 纯视觉档位」顺序补；控件状态族（如 `ButtonKind`）可在文档登记为刻意闭集 | 新开书 | 是 |
| F21 | 全部 | 有 pub 字段的结构体 297 个（core 17 / canvas 34 / element 35 / controls 163 / platform 12 / harness 19 / structure 8 / appmenu 5 / 其余 4），标 NE 的只有 5 个（platform 3、harness 2） | 与 `API_STABILITY.md:43` 不符：下游字面量构造 / 穷举解构，加一个字段就编不过。高危：`canvas::text::TextLayoutOptions`（`text.rs:37`，8 字段）、`element::props::LayoutProps`（`props.rs:100`，13）、`placement::PlacementRequest`（`placement.rs:77`，7）、`transitions::VisualAnim`（`transitions.rs:342`，9）、`controls::dropdown_menu::MenuItem`（`dropdown_menu.rs:42`，9）、`controls::button::MetroButton`（`button.rs:26`，3）、`harness::app::AppConfig`（`app.rs:82`，8）、`harness::layers::LayerAnim`（`layers.rs:62`，7）、`platform::settings::AppearanceValues`（`settings/mod.rs:100`，4） | 分三类处理：①「下游会构造」的配置结构 → NE + `Default` + 链式；②纯输出结构（`perf::FrameTiming` 25 字段、`perf::SurfacePerf` 21）→ 只加 NE；③内部度量结构（`font_index::*`）→ 私有化 | 新开书 | 是 |
| F22 | 全部 | `harness/src/render.rs:414` `render_backends() -> Vec<wgpu::Backends>`；`render/src/context.rs:42-48`；`canvas/src/lib.rs:50` `pub use rustybuzz::ttf_parser`；`i18n/src/lib.rs:17` + `tr_args(..., &FluentArgs)`（`:158,211`）；`anim/src/lib.rs:26` `pub use sokuou::{…}`；`a11y/src/lib.rs:28-30`；`appmenu/src/install.rs:34-39` | 第三方类型直接进公共签名，等于把 wgpu / rustybuzz / fluent / sokuou / accesskit / wayland-client 的 semver 变成 Kanesumi 的 semver。其中 `a11y` 的 accesskit 是设计使然（它就是 AccessKit 桥），其余五处不是 | 逐处定：`render_backends` 删或返回自家枚举；i18n 包一层 `Args`；anim 若发布必须先有 sokuou 的 crates.io 版本（git 依赖的 crate 不能作为 registry 依赖解析）；canvas 的 `ttf_parser` 与 a11y 的 accesskit 写进 §二「兼容责任」 | L1（harness/render）+ 新开书（i18n/anim） | 是 |
| F23 | canvas | `kanesumi-canvas/src/lib.rs:9` `pub mod census`（`census.rs:35` `pub enum Event`）；`lib.rs:12` `pub mod font_index`（`font_index.rs:142 IndexHeader`、`:529 FontEntry`、`:648 IndexEntrySpec`、`:825 FaceBuild`） | `census` 是 Ether 时代的内存归因调试设施（`census.rs:1-8`），整块公开；`font_index` 的磁盘索引格式结构（13/14 字段）成为公共类型；`census::Event` 与 `element::Event` 同名不同义 | `census` 降 `pub(crate)`；`font_index` 的内部格式结构私有化，只留 `FontIndex::open` / 查询 | 新开书 | 是 |
| F24 | controls | `Cargo.toml:16` `kanesumi-platform` 依赖，用于 `MetroIconButton::with_theme_icon`（`controls/src/icon_button.rs:86`） | 控件库为了「图标名 → 文件」拉进服务层，Linux 下连带 zbus；架构 §1 的分层表没有这条边。第三方只想要按钮也会付 D-Bus 线程的代价 | 把查找抽成 `IconResolver` trait / 回调注入，或把 `with_theme_icon` 移到 harness；平台能力由调用方注入 | 用户拍板（分层）→ 新开书 | 是 |
| F25 | 全部 | 重名：`Event`（`element/event.rs:172`、`canvas/census.rs:35`、`element` 与 `canvas` 两条路径）；`FramePhases`（`element/tree.rs:254`、`render/canvas_v2.rs:265`）；`MENU_MAX_HEIGHT`（F15）；`DialogButton`（`dialog.rs:33`）vs `MetroDialogButton`（`dialog_button.rs:32`）；`Surface`（`testing.rs:36`）vs `SurfaceKind`（`role.rs:83`）vs `SurfaceClass`（`renderer_policy.rs:41`）vs `SurfaceRenderer`（`platform.rs:144`） | 同名不同义 / 近名不同层，发布后改名即破坏；`Surface*` 一族是使用者最容易选错的地方 | 冻结前给「Surface*」四兄弟画一张对照表进 `API_STABILITY` §二；`canvas/census::Event` 随 F23 一起消掉；`FramePhases` 二者合一或改名 | 新开书 | 是 |
| F26 | core | `ThemeColor`（`brush.rs:16`，19 变体）、`ColorScheme`（`accent.rs:28`）、`Brush`（`brush.rs:69`）、`FontWeight`（`typography.rs:7`）、`CornerRadius`、`TextVAlign`、`Phase`、`Origin`、`SnapEvent` — 9 个枚举全部未 NE | 这些是应用最常 `match` 的类型；加一个主题令牌 / 字重就会打断下游。`ThemeColor` 与 `MetroColors` 字段一一对应，涨的概率最高 | 至少 `ThemeColor` / `ColorScheme` / `FontWeight` 三个标 NE；`SnapEvent` / `Phase` / `Origin` 属内部滚动快照，可考虑私有化 | 新开书 | 是 |
| F27 | i18n | `kanesumi-i18n/src/lib.rs:21` `pub const SYSTEM_DIR: &str = "/usr/share/ether/i18n"`、`:6` 注释里的 `ETHER_I18N_DIR` | `tp-a6` 已把诊断根按能力分叉（`harness/state.rs:24-44`），i18n 的语言包目录仍硬写 Ether 路径；第三方装上后读不到自己的翻译 | 改为「`$XDG_DATA_DIRS/kanesumi/i18n` 优先、`/usr/share/ether/i18n` 兼容」，环境变量 `KANESUMI_I18N_DIR` + `ETHER_I18N_DIR` 别名 | d2（独占 i18n） | 否 |
| F28 | core/harness | `core/src/colors.rs:175` `MetroColors::ether_dark/ether_light`；`core/src/theme.rs:85,93` `MetroTheme::ether_dark/ether_light`（注释自称「兼容别名」）；`tokens.rs:45` `Tokens::ether`；`indicator.rs:147` `MetroIndication::ether`；`core/src/theme.rs:98-101` `MetroTheme::default()` = 亮色，而 `harness/src/tree_host.rs:61-62` `TreeApp::theme()` 默认 = `ether_dark()`；`harness/src/role.rs:12` `EtherRole` | 第三方框架的默认主题一半叫 `ether`、一半叫 `default`，而且两份默认值不相等（core 亮 / harness 暗）；`EtherRole` 是协议面（不该改名），但默认值没有 Kanesumi 名字 | 加 `kanesumi()` / `kanesumi_dark()` / `kanesumi_light()` 别名，并让 `TreeApp::theme()` 与 `MetroTheme::default()` 只留一个真值（另一处对齐）；`EtherRole` 在 `API_STABILITY` 写明「协议名，永久保留」 | 新开书 | 是 |
| F29 | 全部 | 各 `Cargo.toml` 无 `repository` / `readme` / `keywords` / `categories` | 发布后 crates.io 页面无仓库链接与 README，`Cargo.toml` 与描述不成套；`license` 声明了 Apache-2.0，根 `LICENSE` 有，但没有 `include` 规则 | d1 统一补元数据；确认 `cargo package --list` 里带上 `LICENSE` | d1 | 否 |

## 三、逐 crate 结论

发布名单起点是 `ARCHITECTURE.md:74-75`（12 个 + Sokuou）；下表只在**代码现状与名单矛盾**时改结论，
并把矛盾记进问题清单（F2 / F3 / F22）。快照条数取自 `API_SURFACE.txt` 各节。

| crate | 快照条数 | 结论 | 理由与冻结前前置 |
|---|---|---|---|
| `kanesumi-core` | 108 | **发布** | 纯数据层，无平台依赖，最该先发。前置：F20 / F21 / F26（`ThemeColor` 等 9 枚举零 NE）、F28（默认主题名） |
| `kanesumi-canvas` | 259 | **发布** | `Scene` / `TextEngine` / `DecodeService` 是应用直接消费的画布契约，形态已对（`SceneCommand` 已 NE）。前置：F23（`census` / `font_index` 内部类型）、F21（`TextLayoutOptions` 等）、F20 |
| `kanesumi-element` | 404 | **发布** | 元素树是唯一正典 UI 范式，也是最长期契约。前置：F5（`Event` NE）、F8（`Action`）、F9（属性写）、F14（testing） |
| `kanesumi-controls` | 1242 | **发布，但先收面** | 最大面（占快照一半）。17 个公开的 `impl Widget` 类型里 15 个带 `Metro`；但 `decl` / `retained` 旧范式、五套事件后缀、79 个未 NE 枚举都不该冻。前置：F16 / F17 / F18 / F21 / F24 |
| `kanesumi-platform` | 127 | **发布** | 七个受闸 crate 里最接近「句柄 + 属性 + 事件」的（`open_file -> RequestId` + `PlatformEvent`）；`Unavailable` 语义齐全。前置：F7 / F10 / F19 |
| `kanesumi-harness` | 305 | **发布，但内部模块降级** | 三个真应用绑的是 `TreeHost` / `TreeApp` / `run`，这部分必须发。但 `perf`（52 项）、`testing`（40 项）、`render`（19 项）、`dmabuf`、`snapshot`、`session_lock`、`platform` 明细都是实现，不该一起冻。前置：F6 / F11 / F12 / F13 / F14 / F22 |
| `kanesumi-a11y` | 15 | **发布** | 面最小、纯桥接（快照 → AccessKit），加「描述 / 动作回灌」都是加法。唯一代价：`accesskit 0.25` 成为兼容责任，写进 §二即可 |
| `kanesumi-render` | 未覆盖 | **内部化（建议）**，若坚持发布则须先过闸 | 闸门注释自判「外壳内部实现，无应用侧契约」（`api_surface_scan.rs:16`），而 `GpuContext` 的 5 个 `wgpu` 字段（`context.rs:42-48`）会把 wgpu 版本变契约。与 §7 矛盾 → F2，用户拍板 |
| `kanesumi-anim` | 未覆盖 | **发布（有硬前置）** | controls / element 都依赖它，不发布就无法限界依赖。但它 `pub use sokuou::{…}`（`lib.rs:26`）且 Cargo 里是 `git` 依赖：**sokuou 必须先有 crates.io 版本**，否则 d1 的 dry-run 解析失败；同时要在 §二写明「anim 的兼容责任 = sokuou 的兼容责任」 |
| `kanesumi-structure` | 未覆盖 | **合并进 element（建议）** | 真实消费面只有 `grid`（`element/src/widgets/adaptive.rs` 用 `grid::adaptive_columns`，element 的 Cargo 也只依赖这一块）；`Ui`（`ui.rs:140,150` 闭包 builder）、`MetroShell` / `MetroAppBar` / `MetroScaffold`（`lib.rs:24,57,96`）消费方只有 gallery（不发布）。按 §一-1「没有消费方的 API 不发」，不建议整 crate 发布；把 grid 移入 element，其余退为 `#[doc(hidden)]` |
| `kanesumi-i18n` | 未覆盖 | **发布** | 面小、机制完整（域 + 回落链）。前置：F27（Ether 路径）、F22（fluent 类型包装） |
| `kanesumi-appmenu` | 未覆盖 | **发布（Linux-only）**，或首版内部化 | 跨平台部分只有 `tree`（`MenuItem` / `MenuTree`），Linux 部分吃 `wayland_client` / `zbus` 且 `install` 直接收 `&Connection` / `&WlSurface`（`install.rs:34-39`）。若首发只求「能上架」，可先只发 `tree` + `AppMenuHandle` 并把 `install` 标 `#[doc(hidden)]`；决定权在 F3 / F22 |
| `kanesumi-gallery` | — | **不发布** | §7 已定；缺 `publish = false`（F1） |
| `kanesumi-cli` | — | **不发布** | 同上；且它占 `kanesumi` 二进制名 |

**名单汇总**：发布 10（core / canvas / element / controls / platform / harness / a11y / anim / i18n / appmenu）、
内部化 3（render / gallery / cli）、合并 1（structure → element）。与 §7 的 12 个发布相比，
差异是 render 与 structure 两个——这两条必须由用户拍板，本报告不改名单。

## 四、`API_STABILITY.md` §五 逐条对照

| §五 区域 | 证据（文件:行） | 判定 | 说明 / 待办 |
|---|---|---|---|
| 对话框按钮 | `dialog_button.rs:32` `MetroDialogButton`；`props.rs:212-220` `LayoutRole::Commands`（已 NE）；`dialog.rs:528-559` `show_modal*` 自动插真节点、`role = Commands`；`dialog.rs:1108` 注释「节点模式由框架焦点说了算」 | **建议冻结前收敛**（语义已定、形态有残留） | 语义已按真节点定稿。残留：`dialog.rs:409-430` 仍保留「命令区无真节点时自绘按钮」的即时模式兜底，`MetroDialog` 的 `focused_button`（`dialog.rs:77`）只服务这条路径。**建议冻结前收敛**：文档写明自绘兜底只服务即时模式，或把 `focused_button` 与 `render` 一起降为 `#[doc(hidden)]` |
| 无障碍平台桥 | `a11y/src/lib.rs:28-30` 重导出 `A11yNode/A11yNodeId/A11yRole/A11yUpdate`；`harness/src/tree_host.rs:1038` `a11y_update()`；`kanesumi-harness/Cargo.toml:62` `a11y` feature | **已收敛** | 纯新增面（新 crate + 两个可选 feature），后续「描述 / 动作回灌」都是本 crate 加法。唯一冻结项：`accesskit 0.25` 写进 §二兼容责任（F22） |
| 画布路径能力 | `canvas/src/scene.rs:68` `pub enum SceneCommand`（已 NE）；`scene.rs:11` `TextAlign` 未 NE | **已收敛** | 加图元属新增，四个消费方都留了兜底。能力缺口另记：仍无 `Scene::fill_path` / 任意路径，发布 0.1.0 时第三方做任意路径只能自己画——这是「没做」不是「不稳」，写进发布说明即可 |
| 命名遗留 | `controls/src/tab_row.rs:227,233-235`（`has_overflow` + deprecated `overflowing`）；`context_menu.rs:145,151` 与 `dropdown_menu.rs:500,519`（`try_path_at` + deprecated `path_at`）；`controls/tests/deprecated_names.rs` | **已收敛**（同族事件命名另案 F16） | `*_try` / `is_` / `has_` 约定已成立，旧名有转发测试。**同族另案**：controls 其余事件名五套后缀（F16），属于「命名遗留」的剩余部分，**建议冻结前收敛** |
| `EventCtx` 的读查询 | `element/src/widget.rs:437` `pub struct EventCtx`；`widget.rs:295` `children()`、`widget.rs:298` `child_props()`；`tests` 覆盖 | **已收敛** | 只读、纯新增。唯一建议：`child_props` 返回 `LayoutProps` 值（克隆），文档说明代价即可 |
| 表面角色 `EtherRole` | `harness/src/role.rs:12`（8 变体 + NE，2026-11-11）；`role.rs` 映射单测 | **已收敛** | 名字含 Ether 但它是**协议面**（`ETHER_ROLE` 字符串），不改名是对的。待补：在 `API_STABILITY` §二写一行「协议名，永久保留」，免得后续评审反复提（F28） |
| 表面类型 `SurfaceKind` | `harness/src/role.rs:83`（6 变体 + NE）；`EtherRole::surface_kind()` 映射单测 | **已收敛** | 映射语义已钉死。注意与 `testing::Surface`（F14）、`SurfaceClass` / `SurfaceRenderer` 的区分要靠文档（F25） |

**§五 之外的「仍在动」区**（本轮新增，建议一并冻结前收敛）：controls 事件命名（F16）、
临时值常量（F15）、controls 的 `decl` / `retained` 旧范式（F18）、五栈发布面（F3）。

## 五、五类检查的逐 crate 结果

记号：✅ 达标；⚠️ 有缺口但可增量补；❌ 结构性不满足（要改契约）。括号内为计数口径
（枚举总数 / 已 NE；有 pub 字段的结构体总数 / 已 NE）。

| crate | NE 枚举 | `Default` + 链式 | 句柄 + 属性 + 事件 | 内部类型泄漏 | 命名一致 | 一句话判据 |
|---|---|---|---|---|---|---|
| core | ❌ 9 / 0 | ✅ 17 个里 11 有 `Default`、5 有链式 | ✅ 纯数据，无行为 | ✅ | ⚠️ `ether` 主题名（F28） | 冻结前只需补 NE 与主题别名 |
| canvas | ⚠️ 13 / 1 | ⚠️ 34 个里仅 5 有 `Default` | ⚠️ `Scene` 是数据；`DecodeService`（`decode.rs:367-423` + `Peek`）已接近请求-事件，但 `Job = Arc<dyn Fn>`（`decode.rs:129`）是闭包 | ❌ `census` / `font_index`（F23） | ⚠️ `Event` 与 element 撞名（F25） | 面大但可分块收 |
| element | ⚠️ 21 / 2 | ⚠️ 35 个里 13 有 `Default` | ⚠️ `WidgetId` + `props(id)` + `Event` 三件套齐；`Action = Box<dyn Any>`（F8）与闭包写属性（F9）阻断投影 | ✅（`testing` 除外，F14） | ✅ `try_*` / `is_*` 已统一 | 骨架最正，两个洞明确 |
| controls | ❌ 84 / 5 | ❌ 163 个里 58 有 `Default`、37 有链式，90 个既无 `Default` 也无链式 | ❌ 控件是 `Widget` trait + `render(&Scene)` + `Action` downcast，闭包/泛型之外没有第二形态 | ⚠️ `decl` / `retained` 旧范式（F18） | ❌ 事件五套后缀、两个 widget 缺 `Metro`（F16/F17） | 面最大，必须先收窄再冻 |
| platform | ✅ 12 / 6 | ✅ 12 个里 6 有 `Default`、5 有链式；`FileDialogOptions` / `Notification` 已是 NE + 链式 | ✅ `open_file -> RequestId` + `PlatformEvent` 就是架构 §4 的范本；例外是 `Platform::new(waker)`（F10） | ⚠️ `toml_lite`（F19） | ✅ `with_*` / `*Options` / `*Event` 自成体系 | 最接近目标形态 |
| harness | ⚠️ 20 / 4 | ⚠️ 19 个里 8 有 `Default`、2 有链式 | ❌ `App` / `TreeApp` trait 对象 + `Box<dyn Any>` + `&'static mut dyn`（F8/F13） | ❌ `platform` / `render` / `perf` / `testing` 明细全公开（F3/F14/F22） | ❌ `CanvasV2` 同名、`Surface*` 四兄弟（F12/F25） | 只该发壳，内部模块要降级 |
| a11y | — 0 枚举 | — | ✅ `TreeUpdate` 纯数据 | ✅（accesskit 是设计使然） | ✅ | 直接发 |
| render | ❌ 1 / 0 | ⚠️ `GpuContext` 无 `Default`（也不该有） | ⚠️ wgpu 句柄可直接用，但不可投影 | ❌ wgpu 进语法（F22） | ⚠️ 与 harness `CanvasV2` 同名 | 建议内部化（F2） |
| anim | — 1 / 0 | ⚠️ `MetroPresets` 无 `Default` | ✅ 纯数值 | ❌ sokuou 重导出（F22） | ✅ | 发布前先解 sokuou 依赖形态 |
| structure | ❌ 2 / 0 | ❌ 8 个里 0 有 `Default`、4 有链式 | ❌ `Ui::horizontal/vertical(impl FnOnce)` 是闭包 builder（`ui.rs:140,150`） | ✅ | ⚠️ `MetroShell` 等只有 gallery 用 | 建议只留 grid 并合并进 element |
| i18n | — 1 / 0 | ⚠️ `Domain` 无 `Default`（自有 `domain!` 宏） | ⚠️ `tr(id) -> String` 投影友好，`tr_args(&FluentArgs)` 阻断 | ❌ fluent 类型重导出（F22） | ✅ | 发布 + 两处收口 |
| appmenu | ❌ 2 / 0 | ⚠️ `MenuTree` 有 `Default`，`MenuItem` 无 | ✅ `MenuTree` 数据 + `AppMenuHandle`；`walk(&mut dyn FnMut)`（`tree.rs:132,174`）可补 `iter()` | ⚠️ `install` 吃 wayland 类型 | ✅ | Linux-only，需标注 |

## 六、统计与证据等级

| 项 | 结果 |
|---|---|
| 覆盖 crate | 14（12 个发布候选 + gallery + cli）；7 个受闸、5 个零覆盖、2 个确认不发布 |
| 快照行 | 2460 条（core 108 / canvas 259 / element 404 / controls 1242 / platform 127 / harness 305 / a11y 15） |
| 问题 | 29 条（P0 19 条、P1 10 条）；破坏性 22 条、非破坏 7 条 |
| 归口 | L1 6 条、d1 2 条、d2 1 条、新开书 17 条、用户拍板 3 处（F2 发布名单、F24 分层、F3 五栈是否全发） |
| 枚举 | 发布候选共 166 个 `pub enum`，已 NE 18 个；controls 84 个中 5 个 |
| 结构体 | 297 个有 pub 字段，已 NE 5 个；有 `Default` 约 103 个、有链式约 58 个（脚本按 `impl Default` / `derive(Default)` / `with_*` 计） |
| 句柄+属性+事件 | 达标 4（core / platform / a11y / anim）、有缺口 5（canvas / element / render / i18n / appmenu）、不满足 3（controls / harness / structure） |

**证据等级**：⚠️ 静态阅读 + 逐条 `文件:行`。本任务按任务书**不跑 cargo**，因此
`cargo test -p kanesumi-element --test api_surface`（§四 闸门）**未运行**；
`API_SURFACE.txt` 与源码的一致性只做了抽查（7 节都读过、枚举 / 结构体清单用脚本对过源码），
没有用闸门做权威比对。

**未覆盖 / 未做（明确划界）**：

- ❌ 未跑任何 cargo 命令（含 `cargo publish --dry-run`）；`anim` 的 git 依赖是否真会挡住上传，
  是按 Cargo 对 registry 依赖的要求推断的，**需 d1 实际 dry-run 证实**。
- ❌ 未核对 Ether 主仓（settings / launcher / librarian / apps/lock / ceyboard）的实际调用面：
  本检出没有 Ether 源码，「谁消费」只按 Kanesumi 仓内消费方判定。跨仓兼容的真值要等主仓侧对拍。
- ❌ 未审文档质量（README / docs.rs 注释完整性），只审签名与结构。
- ❌ 未审 `#[cfg]` 条件编译的差异面：a11y 的 `at-spi` feature、harness / platform 的
  Linux-only 项在快照里与跨平台项混在一节，全平台发布前的「哪些项在 Windows 上不存在」
  需要 d4-final 在 Linux 上重跑闸门时逐条标。
- ⚠️ 未评估宏导出面（i18n `domain!`、各控件的 decl 宏）：闸门扫不到，d4-final 要把
  `cargo doc` 的 public items 列表与快照做一次交叉核对。


