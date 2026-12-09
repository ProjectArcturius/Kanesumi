<p align="center">
  <img src="https://raw.githubusercontent.com/ProjectArcturius/Kanesumi/main/assets/branding/kanesumi-banner-stacked.png" alt="Kanesumi — Artwork by Project Arcturius" width="420">
</p>

<p align="center">
  <a href="https://crates.io/crates/kanesumi-harness"><img src="https://img.shields.io/crates/v/kanesumi-harness?style=flat-square&color=E57812&label=crates.io&cacheSeconds=3600" alt="crates.io"></a>
  <a href="https://docs.rs/kanesumi-harness"><img src="https://img.shields.io/docsrs/kanesumi-harness?style=flat-square&label=docs.rs&cacheSeconds=3600" alt="docs.rs"></a>
  <a href="https://aur.archlinux.org/packages/kanesumi-runtime"><img src="https://img.shields.io/aur/version/kanesumi-runtime?style=flat-square&label=AUR&color=1793d1&cacheSeconds=3600" alt="AUR"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-1A1A1A?style=flat-square" alt="License: Apache-2.0"></a>
  <img src="https://img.shields.io/badge/MSRV-1.88-1A1A1A?style=flat-square" alt="MSRV 1.88">
  <img src="https://img.shields.io/badge/platform-Linux%20%C2%B7%20Wayland-1A1A1A?style=flat-square" alt="Platform: Linux · Wayland">
</p>

<p align="center"><b>Kanesumi（矩隅）· Linux（Wayland）上的 Rust 原生界面框架</b></p>

保留式元素树 + 标准控件库 + 设计令牌 + 平台服务层 + 无障碍桥。动画由 [Sokuou](https://github.com/GuitaristRin/Sokuou)（即応エンジン）提供，设计语言为 Kanesumi Design。

- 当前版本 `0.2.1`，Apache-2.0，MSRV Rust 1.88。
- Kanesumi 也是 Ether 桌面的界面层，但对外发布与 Ether 解耦：普通应用不需要 Ether 会话。
- `Metro*` 是历史代码名，文档统一称「Kanesumi 风格」。

## 快速开始

应用只写四条直接依赖，其余 crate 传递引入：

```toml
[dependencies]
kanesumi-harness = "0.2"
kanesumi-controls = "0.2"
kanesumi-core = "0.2"
kanesumi-platform = "0.2"
```

| crate | 作用 |
|---|---|
| `harness` | 外壳 + `TreeApp` + 元素树 |
| `controls` | 控件与 `form` 页面语法 |
| `core` | 主题令牌与基础类型 |
| `platform` | 与窗口无关的平台服务 |

`0.2.1` 为本轮发布版本（0.2.0 的补丁版，只含两处转场修复，见[`docs/RELEASE_0.2.1.md`](docs/RELEASE_0.2.1.md)）；`0.1.0` 于 2026-12-03 按依赖序上传 crates.io，各 crate 的上架状态以上方徽章与[crates.io](https://crates.io/search?q=kanesumi) 为准；上传顺序、yank 与 tag 步骤见[`docs/RELEASE_0.1.0.md`](docs/RELEASE_0.1.0.md)。

起步工程是仓内模板 [`templates/kanesumi-app/`](templates/kanesumi-app/)：两页导航、表单、列表、系统通知、单实例与 `.desktop` / `.service` 入口都齐。复制到仓外即可编译；模板用`[patch.crates-io]` 指向本地检出，方便在未发布改动上开发。

- 环境、构建、跨桌面验收、常见坑：[`docs/GETTING_STARTED.md`](docs/GETTING_STARTED.md)
- 元素树与控件写法：[`docs/DEV_GUIDE.md`](docs/DEV_GUIDE.md)
- API 文档：[docs.rs/kanesumi-harness](https://docs.rs/kanesumi-harness)

## 能力

- **元素树**：`TreeApp` + `TreeHost`，树只建一次；动作与属性按 Id 定位，动画只动视觉属性，渲染按损伤登记重绘。
- **控件**：按钮 / 列表 / 输入框 / 对话框 / 候选窗 / 工具提示 / 富文本等；设置页有 `form` 语义块。
- **平台**：自绘外框（CSD）、窗口状态、分数缩放与整数输出倍率、剪贴板与主选区、拖放、光标形状、图标主题、portal（外观 / 文件选择 / 打开 URI）、通知、托盘（SNI）、单实例与 D-Bus 激活、区域格式、拼写检查（需系统 hunspell 词典）、触摸手势。
- **无障碍**：元素树快照 → AccessKit（AT-SPI），读屏可枚举控件并回灌 Click / Focus。
- **高对比**：portal 的 `contrast` 接入四套 UWP 色板（默认高对比黑）→ 8 个系统色 → 控件状态；浮出层在高对比下去掉投影，改用边框分层。
- **国际化**：Fluent 文案、语言回落链、可选运行时语言包。
- **渲染**：wgpu 实例化批渲染与 CPU 光栅两条路径；`KANESUMI_RENDERER=cpu` 可显式回退。

## 发布 crate（11 个）

以下名字省略 `kanesumi-` 前缀，如 `core` 即 `kanesumi-core`。

| crate | 分工 |
|---|---|
| `core` | 设计 token / 主题 / 排版 / 几何原语 |
| `i18n` | 语言判定 / Fluent 资源 / 回落链 |
| `anim` | 消费 Sokuou，提供动画预设 |
| `canvas` | Scene 渲染命令 + 文本排版 |
| `render` | GPU 批渲染 / CPU 光栅 / 字形排版¹ |
| `element` | 元素树：布局失效 / 路由事件 / 焦点 / 覆盖层 / 损伤 |
| `a11y` | 元素树快照 → AccessKit 树 |
| `platform` | 设置来源 / portal / 图标 / 通知 / 生命周期 |
| `controls` | 标准控件库 + `form` 语法 + 输入层 |
| `harness` | `TreeApp` / `TreeHost` + Wayland + wgpu 外壳 |
| `appmenu` | 全局菜单：dbusmenu / KDE appmenu / Registrar |

¹ `kanesumi-render` 是实现 crate，**无 semver 承诺**（harness 以 `=0.1.0` 精确钉住），应用请经 harness 使用。`kanesumi-structure`、`kanesumi-gallery`、`kanesumi-cli` 为 `publish = false`。

## 平台支持

平台是 **Linux + Wayland**；X11 原生会话不是目标。无头模式下四个合成器的结果：

- **sway 1.12**：跑起 gallery、走剧本、`grim` 截图、量帧耗时。
- **weston 15**：跑起 gallery、走剧本、Xvfb 整屏抓图、量帧耗时。
- **KWin 6.8（Plasma）**：跑起 gallery、走剧本、`ScreenShot2` 截图、量帧耗时。
- **mutter 51 / gnome-shell 51**：跑起 gallery、量帧耗时；**没有无头截图通道**（GNOME 不允许非 shell 调用者截图，portal 需用户授权）。

gallery 滚动帧耗时 p95：GPU 0.67–2.02 ms，CPU 8.63–10.53 ms（1× / 2×）；sway / weston 的 CPU 2× 约 24 ms，受 llvmpipe 合成 2200×1400 限制。

- GPU 初始化失败时普通窗口退 CPU 光栅。
- HiDPI：整数 2× 已实测；分数缩放走 viewporter，1.25 / 1.75 倍率尚未截图。

<details>
<summary>无头门与真会话验收</summary>

无头门是 `scripts/cross_de_gate.sh`（四个合成器 × GPU / CPU × 1× / 2×），判定器`scripts/cross_de_gate.py`，证据与跳过项见 `docs/third_party/reports/tp-a7.md`。

真会话才可见的项目（GNOME / KDE 的 CSD / SSD 外观、拖动缩放、悬停关闭键、portal 父窗口、文件管理器实拖）收在 `scripts/field/MANUAL.md`，每桌面贴一次脚本、中途不回传；本轮尚未全部跑完，未做项列入 `CHANGELOG.md`。

</details>

## 运行时包

`kanesumi-runtime` 只装**数据**：四语言 Fluent 语言包与 `VERSION` 标记；字体只声明发行版依赖。

- Arch：AUR [`kanesumi-runtime`](https://aur.archlinux.org/packages/kanesumi-runtime) 已发布 `0.1.0-1`；仓内配方 [`packaging/kanesumi-runtime/PKGBUILD`](packaging/kanesumi-runtime/PKGBUILD) 是源码树变体，`pacman -U` 已实装验证。
- deb：配方在 `packaging/kanesumi-runtime/debian/`，未在 dpkg 环境实跑。
- 不装运行时包应用照常运行，文案回落 crate 内置的四语言资源。

## 稳定性承诺

`0.1.0` 的冻结口径是**机械项清零、结构项豁免到 0.2**（`docs/API_STABILITY.md` §五-2）。下面八条是**已知豁免，不是稳定承诺**；0.2 按兼容路径（新增别名 + 弃用转发）逐条替换。

<details>
<summary>0.1.0 的八条豁免</summary>

- **F8**：`element::Action = Box<dyn Any>`，`TreeHost::on_action` 收它。<br>→ 0.2 改成具名事件枚举 + 可投影的 `Action` trait。
- **F9**：只有 `update_props(impl FnOnce)` / `edit`，没有按 Id 直接写值。<br>→ 0.2 增加 `set_props(id, …)` / `patch_props(id, …)`。
- **F13**：`#[deprecated] App` trait 仍是一等契约，`run(&'static mut dyn App)`。<br>→ 0.2 删 `App`，统一 `TreeApp`，收成拥有型句柄。
- **F16**：controls 事件命名五套后缀。<br>→ 0.2 统一为 `*Clicked` / `*Invoked` / `*Hit` 三族。
- **F17**：`ItemsRepeater` / `MenuFlyout` 不带 `Metro` 前缀。<br>→ 0.2 加 `MetroItemsRepeater` / `MetroMenuFlyout` 别名。
- **F18**：`controls::decl` / `controls::retained` 旧手算范式仍在主契约。<br>→ 0.2 移到可选 feature 或标注「旧范式」。
- **F25**：四组重名：`census::Event`、`FramePhases`、`Surface`、`DialogButton`。<br>→ 0.2 合并 / 改名并出「Surface* 四兄弟」对照表。
- **F28**：`ether_dark` / `ether_light` / `Tokens::ether` 等主题构造子。<br>→ 0.2 加 `kanesumi()` / `kanesumi_dark()` / `kanesumi_light()` 别名。

</details>

除这八条外，新增公共项走 `docs/API_STABILITY.md` §三 的兼容路径：可扩展枚举与结构体从第一天标`#[non_exhaustive]`，破坏性改动先加新函数、旧项弃用一个发布周期。纳管的十个 crate 由`cargo test -p kanesumi-element --test api_surface` 做行级签名闸门（快照 `docs/API_SURFACE.txt`）。

## 已知限制（0.1.0）

- 元素树还没有滚动容器控件；长页面目前只能分页或缩短内容（`docs/GETTING_STARTED.md` §七）。
- 1× 20 pt 文字墨量比仍为 0.788 / 0.824，1× 9 pt 对 GTK 的显著差异 12.2–18.2%，根因是 hinting / 相位，留给后续专项。
- 多窗口定向激活、令牌申请端到端演示未做。
- 高对比只做到 8 个核心控件的状态色；GNOME 真实高对比会话截图未做。

逐条出处与更多缺口见 [`CHANGELOG.md`](CHANGELOG.md)。

## 文档

| 想知道 | 去看 |
|---|---|
| 从零写一个应用 | [`GETTING_STARTED`](docs/GETTING_STARTED.md) |
| 元素树 / 控件 / 平台服务 | [`DEV_GUIDE`](docs/DEV_GUIDE.md) |
| 控件规格与设计契约 | [`CONTROL_SPEC`](docs/CONTROL_SPEC.md) · [`COMPOSITION`](docs/COMPOSITION.md) |
| 公共面稳定性与豁免 | [`API_STABILITY`](docs/API_STABILITY.md) |
| 版本能力与已知缺口 | [`CHANGELOG`](CHANGELOG.md) |
| 首发上传步骤 | [`RELEASE_0.1.0`](docs/RELEASE_0.1.0.md) |
| 临时值登记 | [`CANON_VS_TEMPORARY`](docs/CANON_VS_TEMPORARY.md) |

## 品牌资产

都在 [`assets/branding/`](assets/branding)：

- 图标：[SVG](assets/branding/kanesumi.svg) · [PNG](assets/branding/kanesumi.png) · [标签页图标](assets/branding/kanesumi-favicon.png)
- 竖排横幅（本 README，窄屏可读）：[SVG](assets/branding/kanesumi-banner-stacked.svg) · [PNG](assets/branding/kanesumi-banner-stacked.png)
- 横排横幅（各 crate 的 crates.io 页面）：[SVG](assets/branding/kanesumi-banner.svg) · [PNG](assets/branding/kanesumi-banner.png)

## 许可

Apache License 2.0，见 [`LICENSE`](LICENSE)。
