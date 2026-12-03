# Kanesumi（矩隅）

![Kanesumi — Artwork by Project Arcturius](assets/branding/kanesumi-banner.png)

[品牌资产](assets/branding) · [图标 SVG](assets/branding/kanesumi.svg) · [图标 PNG](assets/branding/kanesumi.png) · [标签页图标](assets/branding/kanesumi-favicon.png) · [横幅 SVG](assets/branding/kanesumi-banner.svg)

crates.io：[全部 11 个 crate](https://crates.io/search?q=kanesumi)（入口 [`kanesumi-harness`](https://crates.io/crates/kanesumi-harness) / [`kanesumi-controls`](https://crates.io/crates/kanesumi-controls) / [`kanesumi-core`](https://crates.io/crates/kanesumi-core)） · API 文档：[docs.rs/kanesumi-harness](https://docs.rs/kanesumi-harness)

**Linux（Wayland）上的 Rust 原生界面框架。** 保留式元素树 + 标准控件库 + 设计令牌 + 平台服务层 +
无障碍桥，动画由 [Sokuou](https://github.com/GuitaristRin/Sokuou)（即応エンジン）提供。设计语言为
Kanesumi Design；`Metro*` 是历史代码名，文档统一称「Kanesumi 风格」。

首发版本 `0.1.0`（Apache-2.0，MSRV Rust 1.88）。Kanesumi 同时是 Ether 桌面（本项目主扇区）的界面层，
但对外发布与 Ether 解耦：普通应用不需要 Ether 会话。

## 能力概览

- **元素树**：`TreeApp` + `TreeHost`，树只建一次；动作与属性按 Id 定位，动画只动视觉属性，
  渲染按损伤登记重绘。
- **控件**：按钮 / 列表 / 输入框 / 对话框 / 候选窗 / 工具提示 / 富文本等，设置页有 `form` 语义块。
- **平台**：自绘外框（CSD）、窗口状态（最大化 / 最小化 / 全屏 / 标题）、分数缩放与整数输出倍率、
  剪贴板与主选区、拖放、光标形状、图标主题、portal（外观 / 文件选择 / 打开 URI）、通知、
  托盘（SNI）、单实例与 D-Bus 激活、区域格式、拼写检查（需系统 hunspell 词典）、触摸手势。
- **无障碍**：元素树快照 → AccessKit（AT-SPI），读屏可枚举控件并回灌 Click / Focus。
- **高对比**：portal 的 `contrast` 接入四套 UWP 色板（默认高对比黑）→ 8 个系统色 → 控件状态；
  浮出层在高对比下去掉投影，改用边框分层。
- **国际化**：Fluent 文案、语言回落链、可选运行时语言包。
- **渲染**：wgpu 实例化批渲染与 CPU 光栅两条路径；`KANESUMI_RENDERER=cpu` 可显式回退。

## 发布 crate（11 个）

| crate | 一句话分工 |
|---|---|
| `kanesumi-core` | 设计 token / 主题 / 排版 / 几何原语 |
| `kanesumi-i18n` | 界面语言判定 / Fluent 资源加载 / 回落链 |
| `kanesumi-anim` | 动画层，消费 Sokuou 并提供 Kanesumi 动画预设 |
| `kanesumi-canvas` | 2D 图形：Scene 渲染命令 + 文本排版 |
| `kanesumi-render` | 平台无关渲染基座：GPU 批渲染 / CPU 光栅器 / 字形排版。**实现 crate，无 semver 承诺**，应用请经 harness 使用 |
| `kanesumi-element` | 元素树本体：布局失效 / 路由事件 / 焦点 / 覆盖层 / 损伤 |
| `kanesumi-a11y` | 无障碍平台桥：元素树快照 → AccessKit 树 |
| `kanesumi-platform` | 平台服务层：设置来源 / portal / 图标 / 通知 / 应用生命周期（请求-事件模型） |
| `kanesumi-controls` | 标准控件库 + `form` 页面语法 + 输入层 |
| `kanesumi-harness` | 应用壳：`TreeApp` / `TreeHost` 装配与 Linux Wayland + wgpu 外壳 |
| `kanesumi-appmenu` | 全局应用菜单：dbusmenu 服务 / KDE appmenu / Registrar 兜底 |

`kanesumi-structure`、`kanesumi-gallery`、`kanesumi-cli` 是 `publish = false`，不作为第三方依赖。

## 最小示例

完整可运行的起步工程是仓内模板 [`templates/kanesumi-app/`](templates/kanesumi-app/)：两页导航、表单、
列表、系统通知、单实例与 `.desktop` / `.service` 入口都齐。把它复制到仓外，按模板 `Cargo.toml` 的
`[patch.crates-io]` 指向本地检出即可编译。

逐步说明（环境、依赖、构建、跨桌面验收、常见坑）见
[`docs/GETTING_STARTED.md`](docs/GETTING_STARTED.md)；元素树与控件写法见
[`docs/DEV_GUIDE.md`](docs/DEV_GUIDE.md)。

应用只写四条直接依赖，其余 crate 传递引入：

```toml
[dependencies]
kanesumi-harness = "0.1"     # 外壳 + TreeApp + 元素树
kanesumi-controls = "0.1"    # 控件与 form 页面语法
kanesumi-core = "0.1"        # 主题令牌与基础类型
kanesumi-platform = "0.1"    # 与窗口无关的平台服务
```

**`0.1.0` 已发布到 crates.io（2026-12-03）。** 应用直接按上表写 `"0.1"`；仓内模板仍用
`[patch.crates-io]` 指向本地检出，方便在未发布改动上开发。上传顺序、yank 与 tag 步骤见
[`docs/RELEASE_0.1.0.md`](docs/RELEASE_0.1.0.md)。

## 运行时包

`kanesumi-runtime` 只装**数据**：四语言 Fluent 语言包与 `VERSION` 标记；字体只声明发行版依赖，
包内不带字体文件。

- Arch 配方 [`packaging/kanesumi-runtime/PKGBUILD`](packaging/kanesumi-runtime/PKGBUILD)：已实打并核对清单。
- deb 配方在 `packaging/kanesumi-runtime/debian/`：已写好，未在 dpkg 环境实跑。
- 不装运行时包应用照常运行，文案回落 crate 内置的四语言资源；读不到 `VERSION` 只写一行诊断。
- `pacman -U` 已在本机 Arch 实装验证（`kanesumi-runtime 0.1.0-1`，11.37 KiB）；deb 未跑 dpkg 环境。

## 平台支持

平台是 **Linux + Wayland**；X11 原生会话不是目标。

| 合成器 | 无头模式下的结果 |
|---|---|
| sway 1.12 | 跑起 gallery、走剧本、`grim` 截图、量帧耗时 |
| weston 15 | 跑起 gallery、走剧本、Xvfb 整屏抓图、量帧耗时 |
| KWin 6.8（Plasma） | 跑起 gallery、走剧本、`ScreenShot2` 截图、量帧耗时 |
| mutter 51 / gnome-shell 51 | 跑起 gallery、量帧耗时；**没有无头截图通道**（GNOME 不允许非 shell 调用者截图，portal 需用户授权） |

无头门是 `scripts/cross_de_gate.sh`（四个合成器 × GPU / CPU × 1× / 2×），判定器
`scripts/cross_de_gate.py`，证据与跳过项见 `docs/third_party/reports/tp-a7.md`。无头模式下 gallery
滚动帧耗时 p95：GPU 0.67–2.02 ms，CPU 8.63–10.53 ms（1× / 2×）；sway / weston 的 CPU 2× 是例外，
约 24 ms，受 llvmpipe 合成 2200×1400 限制。

真会话才可见的项目（GNOME / KDE 的 CSD / SSD 外观、拖动缩放、悬停关闭键、portal 父窗口、
文件管理器实拖）收在 `scripts/field/MANUAL.md`，每桌面贴一次脚本、中途不回传；本轮尚未全部跑完，
未做项列入 `CHANGELOG.md`。

- GPU 初始化失败时普通窗口退 CPU 光栅；CPU 路径也用于对照与无 GPU 环境。
- HiDPI：整数 2× 已实测（2×2 块同色率与 GTK 对照）；分数缩放走 viewporter，
  1.25 / 1.75 倍率尚未截图。

## 稳定性承诺

`0.1.0` 的冻结口径是**机械项清零、结构项豁免到 0.2**（`docs/API_STABILITY.md` §五-2）。
下列八条是**已知豁免，不是稳定承诺**；0.2 会按兼容路径（新增别名 + 弃用转发）逐条替换：

| 编号 | 0.1.0 保留的现状 | 0.2 打算 |
|---|---|---|
| F8 | `element::Action = Box<dyn Any>`，`TreeHost::on_action` 收它 | 改成具名事件枚举 + 可投影的 `Action` trait |
| F9 | 只有 `update_props(impl FnOnce)` / `edit`，没有按 Id 直接写值 | 增加 `set_props(id, …)` / `patch_props(id, …)` |
| F13 | `#[deprecated] App` trait 仍是一等契约，`run(&'static mut dyn App)` | 删 `App`，统一 `TreeApp`，收成拥有型句柄 |
| F16 | controls 事件命名五套后缀 | 统一为 `*Clicked` / `*Invoked` / `*Hit` 三族 |
| F17 | `ItemsRepeater` / `MenuFlyout` 不带 `Metro` 前缀 | 加 `MetroItemsRepeater` / `MetroMenuFlyout` 别名 |
| F18 | `controls::decl` / `controls::retained` 旧手算范式仍在主契约 | 移到可选 feature 或标注「旧范式」 |
| F25 | 四组重名：`census::Event`、`FramePhases`、`Surface`、`DialogButton` | 合并 / 改名并出「Surface* 四兄弟」对照表 |
| F28 | `ether_dark` / `ether_light` / `Tokens::ether` 等主题构造子 | 加 `kanesumi()` / `kanesumi_dark()` / `kanesumi_light()` 别名 |

除这八条外，新增公共项走 `docs/API_STABILITY.md` §三 的兼容路径：可扩展枚举与结构体从第一天标
`#[non_exhaustive]`，破坏性改动先加新函数、旧项弃用一个发布周期。纳管的十个 crate 由
`cargo test -p kanesumi-element --test api_surface` 做行级签名闸门（快照 `docs/API_SURFACE.txt`）。

`kanesumi-render` 上架但**不作稳定承诺**（无 semver 承诺，harness 以 `=0.1.0` 精确钉住）；
`kanesumi-structure` 不发布。完整编号、判定流程与兼容路径见 `docs/API_STABILITY.md`。

## 已知限制（0.1.0）

- 元素树还没有滚动容器控件；长页面目前只能分页或缩短内容（`docs/GETTING_STARTED.md` §七）。
- 1× 20 pt 文字墨量比仍为 0.788 / 0.824，1× 9 pt 对 GTK 的显著差异 12.2–18.2%，根因是 hinting /
  相位；留给后续大字 / hinting 专项。
- 多窗口定向激活、令牌申请端到端演示未做。
- 高对比只做到 8 个核心控件的状态色；GNOME 真实高对比会话截图未做，现有证据是合成场景与离线 PNG。

逐条出处与更多缺口见 [`CHANGELOG.md`](CHANGELOG.md)。

## 文档

| 想知道 | 去看 |
|---|---|
| 从零写一个应用 | `docs/GETTING_STARTED.md` |
| 元素树、控件、平台服务写法 | `docs/DEV_GUIDE.md` |
| 控件规格与设计契约 | `docs/CONTROL_SPEC.md`、`docs/COMPOSITION.md` |
| 公共面稳定性与 0.1.0 豁免 | `docs/API_STABILITY.md` |
| 本版本能力与已知缺口 | `CHANGELOG.md` |
| 首发上传步骤（未执行） | `docs/RELEASE_0.1.0.md` |
| 临时值登记 | `docs/CANON_VS_TEMPORARY.md` |

## 许可

Apache License 2.0，见 [`LICENSE`](LICENSE)。
