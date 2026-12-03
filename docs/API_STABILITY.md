# Kanesumi 接口稳定策略（落地前必读）

> 触发点：2026-11-07 用户明确要求 —— **一旦 Kanesumi 落地，改接口就是让上层应用（settings /
> librarian / launcher）编译失败**，所以必须在这一阶段把接口问题定死，而不是边用边改。
>
> 本文是「能不能动接口」的唯一判据。与 `docs/CANON_VS_TEMPORARY.md`（临时**数值**登记）互补：
> 那份管数值，这份管**签名**。

## §一 四条硬规矩

1. **先设计后落地**：新能力先写清「谁消费、怎么用、失败怎么表现」，再写实现。
   没有消费方的 API 不加（现在缺的是消费方，不是 API 数量）。
2. **只增不改**：落地后删字段、改名字、改语义一律禁止；要改就加新名字并把旧的标记废弃
   （见 §三）。
3. **变更必须过闸门**：`docs/API_SURFACE.txt` 是公共签名的快照，
   `cargo test -p kanesumi-element --test api_surface` 会红。红了只有两种处理：
   改回去，或**显式重新生成 + 逐行 review + 在提交信息里说明为什么可以对外**。
4. **进 harness 与进 controls 同价**：往 `kanesumi-harness` 加 `pub` 项，与往
   `kanesumi-controls` 加 `pub` 项走同一道门 —— 同样先写清「谁消费、怎么用、失败怎么表现」，
   再写实现。理由：harness 的 `TreeHost` / `App` / `platform` 就是三个真应用
   （settings / launcher / librarian）直接绑的壳，多一个 `pub` 方法就多一条应用侧要长期
   兼容的契约；「它在壳里、不在控件库里」不是随手加的理由。

## §二 哪些算公共接口

发布名单上的十个 crate 全部纳管：`kanesumi-core` / `kanesumi-i18n` / `kanesumi-anim` /
`kanesumi-canvas` / `kanesumi-element` / `kanesumi-controls` / `kanesumi-platform` /
`kanesumi-harness` / `kanesumi-a11y` / `kanesumi-appmenu`，一共十节（2026-12-03 tp-x3 起；
此前只覆盖七个）。它们的 `pub fn` / `pub struct` / `pub enum` / `pub trait` / `pub type` /
`pub const` / `pub static` / `pub use`、`#[macro_export]` 宏与公开结构体的 `pub` 字段全部算，
`#[non_exhaustive]` 与 `#[doc(hidden)]` 在行尾标 `[NE]` / `[hidden]`。
`kanesumi-platform` 自 tp-b0 起纳入：第三方应用直接消费它，`RequestId` + `PlatformEvent` 是
请求-事件契约的范本。

harness 纳入的理由：settings / launcher / librarian 三个真应用绑的正是 harness 的
`TreeHost` / `App` / `platform`，它从三个应用接线那天起就已经是应用侧契约。此前「harness
暂不计入，接第一个外部应用时纳入」的前提那时就过期了 —— 闸门等于放养了最该管的一层。

`kanesumi-render` 自 tp-d5 起随发布名单上架，但**不进本快照与闸门**：用户 2026-12-03 裁定它是
**实现 crate**（供 `kanesumi-harness` 使用，不面向应用，无 semver 承诺），harness 以 `=0.1.0`
精确钉版本；应用请经 harness 使用。参 `THIRD_PARTY_PLAN.md` §〇-2 第 10 条。
`kanesumi-structure` 仍不发布：二维网格求解器已并入 element，本 crate 只做重导出。

`kanesumi-gallery` 仍**不计入**：它是演示程序，没有下游消费方，它的 `pub` 项不构成契约。

**第三方类型的兼容责任（2026-12-03 补）**：公共签名里出现外部类型时，上游的 semver 变化会直接
传给应用。以下五处按「二级兼容面」管理，升级前必须跑一次 `api_surface` 与消费方编译：

| 位置 | 外部类型 | 责任 |
|---|---|---|
| `kanesumi-anim` | `sokuou` 1.0（`EasingMode` / `Progress` / `SpringAnim` / `UwpEasing`） | 只跟 1.x；升主版本当破坏性变更 |
| `kanesumi-harness::render` | `wgpu`（`render_backends()` 返回 `wgpu::Backends`） | 只在 harness 内部使用；不把 wgpu 类型扩进新的公共签名 |
| `kanesumi-canvas` | `rustybuzz` 的 `ttf_parser` 重导出 | 应用不应直接依赖该重导出；它随字体引擎升级 |
| `kanesumi-i18n` | `fluent_bundle`（`FluentArgs` / `FluentValue`） | 只透传参数容器；升级时先补 `tr_args` 的替代签名 |
| `kanesumi-a11y` | `accesskit` 0.25 | 桥接层锁定次版本；升级要重跑 AT-SPI 门 |

## §三 兼容性对照表

| 改动 | 判定 | 处理 |
|---|---|---|
| 新增 `pub fn` / 新类型 / 新字段（带 `Default`） | 兼容 | 过闸门即可 |
| 给枚举加变体 | **破坏**（下游 exhaustive match） | 枚举标 `#[non_exhaustive]`，且从**第一次**发布就这么标 |
| 给结构体加字段 | **破坏**（下游字面量构造） | 结构体标 `#[non_exhaustive]` + 提供 `Default` 与链式构造 |
| 改函数名 / 改参数顺序 / 改返回类型 | **破坏** | 加新函数，旧函数标 `#[deprecated(note = "…")]`，至少留一个发布周期 |
| 改默认值（行为变化） | 半破坏 | 允许，但必须写进 `CANON_VS_TEMPORARY` 或对应 SPEC 节，并带回归测试 |
| 收紧参数校验（原先接受、现在拒绝） | 半破坏 | 同上；宁可新增严格版本，不悄悄收紧 |
| 删除 `pub` 项 | **破坏** | 先 `deprecated`，再删 |

### 已标 `#[non_exhaustive]` 的枚举（2026-11-07 / 2026-11-11 补）

`AccessRole`（无障碍角色，已从 5 个长到 12 个）与 `LayoutRole`（布局角色，将来可能加页脚 / 侧栏）
都已标注。下游必须留 `_ => …` 兜底，代价是一行 match；换来的是「框架加角色不会让应用编译失败」。
新加的**可扩展**枚举一律从第一天就这么标，别等落地后再补（补的那次本身就是破坏）。

2026-11-11 补：harness 的表面角色 `EtherRole` 与表面类型 `SurfaceKind` 也已标注（§五）。
它们是合成器与五个应用（settings / launcher / librarian / apps/lock / ceyboard）之间的协议面，
标注后「通知表面」「系统对话框表面」只能以**新增变体**进来。

## §四 闸门怎么跑

```text
# 校验（CI / 提交前）
cargo test -p kanesumi-element --test api_surface

# 确认要改接口时，重新生成并逐行 review
cargo run -q -p kanesumi-element --example api_surface > docs/API_SURFACE.txt
git diff --stat docs/API_SURFACE.txt
```

扫描规则在 `kanesumi-element/tests/api_surface_scan.rs`（生成与校验共用一份，避免两套规则漂移）。
只做**行级签名**比对，不做语义解析：语义比对会随宏与条件编译抖动，反而制造噪音。

## §五 当前明确「还会动」的区域（落地前必须收敛）

| 区域 | 现状 | 结论 |
|---|---|---|
| 对话框按钮 | ✅ **已真节点化**（`MetroDialogButton` + `LayoutRole::Commands` 分区排布，2026-11-07） | 现存语义已按此定稿：`show_modal*` 自动插按钮、焦点落默认按钮、←/→ 挪框架焦点、`access_items` 不再合成按钮。此后只能**增**（如自定义命令区控件），不能再改回自绘 |
| 无障碍平台桥（AT-SPI） | ✅ **已落地、接线、并在 Linux 真机验收通过**（2026-11-07）：`kanesumi-a11y` 把快照映射成 `accesskit::TreeUpdate`（8 条测试）；`TreeHost::enable_a11y()`（harness feature `a11y`）每帧发布；`scripts/a11y_linux.sh` 在 Debian/T14p 上通过 AT-SPI 的 D-Bus 接口读出 9 个节点名字（含对话框三个按钮），判定 5/5 通过 | 纯新增：新 crate + 两个可选 feature，不动任何现有签名。AT 读的一律是快照，故后续加「描述 / 动作回灌」都只是本 crate 的加法。未验的只剩「Orca 真的念出来」（E6 验收门） |
| 画布路径能力 | 闭集图元（无任意路径）；`SceneCommand` **已标 `#[non_exhaustive]`**（2026-11-07） | 若加 `Scene::fill_path`，属**新增**：加图元不再破坏下游穷举 `match`（下游写 `_ => {}` 即可）。四个消费方（`kanesumi-render` CPU/GPU、harness 损伤、element 夹具）都已补显式兜底并留了「新图元必须在此实现」的警告 |
| 命名遗留 | ✅ **三条已收敛**（2026-11-07）：`overflowing` → `has_overflow`、`visible_rows` → `compute_visible_rows`、`path_at` → `try_path_at`；旧名一律 `#[deprecated]` 转发，`tests/deprecated_names.rs` 挡着「旧名坏了没人知道」 | 剩下的只有 `visible_rows` **要不要缓存**（纯性能，不动签名，可落地后再做）。`try_*` 约定成为新代码硬规矩，见 `docs/DEV_GUIDE.md` §八·五 |
| `EventCtx` 的读查询 | `children` / `child_props` / `parent` / `focus_id`（2026-11-07 补齐） | 只读、纯新增。组合型控件要按角色分区、在子节点间挪焦点就必须能读结构；不加则会各自另存一份「当前项」与框架焦点打架 |
| 表面角色 `EtherRole`（`kanesumi-harness/src/role.rs`） | ✅ **已定型（本班）**：8 个变体（`desktop` / `browser` / `topbar` / `dock` / `launcher` / `candidate` / `lock` / `shot-select`）加 `#[non_exhaustive]`（2026-11-11）。五个消费方（settings / launcher / librarian / apps/lock / ceyboard）的角色分派处已补显式降级分支 | 已定型（本班）。角色字符串（`app_id` / namespace）是协议面，不再改；加「通知」「系统对话框」角色只许**新增变体**，下游 `_` 兜底保证不编译失败 |
| 表面类型 `SurfaceKind`（`kanesumi-harness/src/role.rs`） | ✅ **已定型（本班）**：6 个变体加 `#[non_exhaustive]`（2026-11-11）；`EtherRole::surface_kind()` 的现有映射逐条钉死（`role.rs` 单测） | 已定型（本班）。现有映射语义冻结；新增表面类型只加变体，外壳分派与弹层放置对未知类型必须显式降级 |

## §五-2 · 0.1.0 已知豁免（用户 2026-12-03 裁定）

冻结口径是**机械项清零、结构项豁免到 0.2**（`THIRD_PARTY_PLAN.md` §〇-2 第 8 条）。
F3 / F4 / F15 / F19 / F20 / F21 / F23 / F24 / F26 已在 tp-x3 清零；下表八条**明确保留到 0.2**，
0.1.0 的发布说明与 README 必须按此写，不得把「已豁免」讲成「已稳定」。

| 编号 | 现状（0.1.0 保留） | 0.2 打算怎么改 |
|---|---|---|
| F8 | `element::Action = Box<dyn Any>`，`TreeHost::on_action` 收它 | 改成具名事件枚举 + 可投影的 `Action` trait（句柄 + 属性 + 事件），保留 downcast 适配一层 |
| F9 | 只有 `update_props(impl FnOnce)` / `edit`，没有按 Id 直接写值 | 增加 `set_props(id, …)` / `patch_props(id, …)`，旧闭包形态保留一个周期 |
| F13 | `#[deprecated] App` trait 仍是一等契约，`run(&'static mut dyn App)` | 删 `App`，统一 `TreeApp`；把 `&'static mut` 收成拥有型句柄，迁移三个应用 |
| F16 | controls 事件命名五套后缀（`*Click` / `*Hit` / `*Action` / `*Invoked` / `*Activated`） | 统一为 `*Clicked` / `*Invoked` / `*Hit` 三族并写对照表；旧名 `#[deprecated]` 转发 |
| F17 | `ItemsRepeater` / `MenuFlyout` 不带 `Metro` 前缀 | 加 `MetroItemsRepeater` / `MetroMenuFlyout` 别名，旧名弃用；`DEV_GUIDE` 同步 |
| F18 | `controls::decl` / `controls::retained` 旧手算范式仍在主契约 | 移到可选 feature 或文档标注「旧范式」；元素树示例不再引用 |
| F25 | 四组重名：`census::Event`、`FramePhases`、`Surface`、`DialogButton` | 合并 / 改名并出「Surface* 四兄弟」对照表；`DialogButton` 与 `MetroDialogButton` 只留一个 |
| F28 | `ether_dark` / `ether_light` / `Tokens::ether` 等主题构造子 | 加 `kanesumi()` / `kanesumi_dark()` / `kanesumi_light()` 别名，旧名弃用；统一 core 与 harness 的默认明暗 |

豁免不等于「不用改」：0.2 动手时按 §三 的兼容路径（新增别名 + 弃用转发）逐条替换，
每条都带一条能抓住旧形态的回归测试。

## §六 判定流程（每次想动接口时照走）

1. 这条签名有消费方吗？没有 → 不加，或先加进「实验区」并在文档标注（目前无实验区，
   所以等于「先找消费方」）。
2. 上游应用会不会因此编译失败？会 → 走 §三 的兼容路径（新增而非修改）。
3. 改完跑闸门，红了就重新生成快照并**逐行**看 diff。
4. 提交信息写清「为什么这次变动可以对外」。

## 2026-11-17 · IME 表面释放维护钩子

App 增加默认空的 `ime_engine_popup_hidden()`，用于既有平台在释放候选 surface 后通知 TreeHost
撤下无障碍候选节点。旧 App 实现不需增加方法，旧绘制/输入语义保持；不增加 EtherFrame 方法。
消费方和失败语义见 A11Y_SURFACES.md §表面释放入口。当前行级快照只记录 trait 声明，
不捕获其内部默认方法，本次新增由人工显式复核，不能把扫描零增减写成没有 API 新增。

## 2026-11-28 · 新增公共契约须可投影（用户批准）

新增的公共契约必须能用「句柄 + 属性 + 事件」表达。闭包、泛型与 trait 对象可以作为 Rust 侧的便捷写法，
但不得是唯一用法：同一能力要有按元素 Id 读写属性、按事件类型订阅的形态。
理由：将来的 C ABI 与多语言投影（`THIRD_PARTY_PLAN.md` §Ⅳ）只能投影这种形态；现在不守，届时要返工整批接口。
§六 判定流程第 1 步之后加问一句「它能写成句柄 + 属性 + 事件吗」，不能则先改设计。已有接口不追溯。
