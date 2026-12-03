# Kanesumi 第三方可用化计划（2026-11-28 立，任务卡待确认）

> 目标：Kanesumi 成为 **Linux 上通用的 Rust 界面框架**（Qt / GTK 的位置），第三方应用只依赖 Kanesumi，
> 在 Ether、GNOME、KDE 上都能正常运行。Ether 是 Kanesumi 的一个消费方，不是它的前提。
> 现状依据：Ether 仓 `docs/research/consolidation_2026-11/kanesumi_census.md`（76 项普查，下称「普查」）、
> `docs/PLATFORM_MAP.md`、本仓 `docs/API_STABILITY.md`、`docs/KANESUMI_RUNTIME.md`。

## 〇 用户裁定（2026-11-28）

1. Ncrust Linux 端用 Rust + Kanesumi；Rust 是 Kanesumi 的第一语言。
2. Kanesumi 应用必须在**其他桌面环境上也正常运行**。理由（用户原话大意）：只在 Ether 上能跑，
   成本就转移给了开发者，会引起不满。
3. 分发：**代码按源码 crate 发布、静态链接；运行时资源打成系统包**（例：上传 AUR，作为 Kanesumi 应用的依赖）。
   不走 `.so` + 稳定 ABI 的方案。
4. **第三方应用不依赖 Ether**，本质依赖 Kanesumi。由此，平台服务层（普查 H 组、KF6 的位置）中第三方要用的部分
   归 Kanesumi 一侧，不放 Ether 仓——取代 `PLATFORM_MAP.md` §Ⅶ-1 的「`shared/ether-platform`」建议。
5. 本轮不推进 Ether 主工程；本计划的改动只在 Kanesumi 仓内发生，Ether 五个应用不得因此编译失败
   （照 `API_STABILITY.md` 闸门）。

## 〇-2 用户裁定（2026-12-03）

6. **文字偏淡（tp-c4 §7）取方案 2**：只对文字覆盖率做 sRGB 等效补偿，补偿量随字号收敛；
   半透明遮罩与非文字的线性光混合语义不变。CPU 与 GPU 两条路径同改，`TextRenderTuning` 的 contrast 重标定，
   文字截图基线重取。落点 tp-c4b。
7. **CSD 主表面整窗化（tp-a2c §8）立书**：主表面 = 整窗（含标题栏），内容按外框内缩绘制；
   这条改写 tp-a2 任务书「设计 2」。落点 tp-a2d（L1）。
8. **冻结口径：机械项清零，结构项豁免到 0.2**。0.1.0 上传前清零 F3 / F4 / F15 / F19 / F20 / F21 / F23 / F26
   以及 F24（见 9）。豁免到 0.2 的是 F8 / F9（Action 与 props 形态）、F13（弃用的 `App` trait）、
   F16 / F17 / F18（controls 命名与旧范式）、F25（重名合并）、F28（ether→kanesumi 主题名），
   豁免清单写进 `API_STABILITY.md`。B1 / B3 是 12-02 裁定的执行，不属于豁免范围。落点 tp-x3、tp-d5。
9. **F24 分层**：`kanesumi-controls` 对 `kanesumi-platform` 的依赖放进可选 feature `theme-icons`，默认关闭。
   落点 tp-x3。
10. **`kanesumi-render` 上架，但不承诺稳定**（修正 12-02「render 不发布」的字面）：harness 对 render 是正式依赖，
    还把 `canvas_v2` 类型重导出到了公共面，render 不上架 harness 就发不出去。render 发布到 crates.io，文档写明
    「实现 crate，不面向应用，无 semver 承诺」；harness 用 `=0.1.x` 精确钉版本。Ether 裁定 §132 的
    「独立 kanesumi-render」保持不变。`kanesumi-structure` 仍然不发布（grid 并入 element，harness 里没用到的依赖删掉）。
    落点 tp-d5。

## 〇-3 用户裁定（2026-12-03 晚，LATER 清账）

`tasks/LATER.md` 里「需要用户先拍板」的事项一次定完，各项落点与成书条件见 LATER 的「已裁定、待成书」表。

11. **区域格式（G5）用 glibc locale 子集**：`nl_langinfo` / `strftime` 读系统 locale（月份与星期名、日期时间格式、
    小数点与千分位），与 GLib 的做法一致，不引入 ICU4X。公共 API 做成 trait，以后可以换成 ICU4X 后端；
    相对时间与数字缩写不做；musl 上只有 C locale，文档写明。仍属 P1。
12. **高对比（G2）照搬 UWP 高对比模型**：8 个系统色（WindowText / Window / Hotlight / GrayText / Highlight /
    HighlightText / ButtonText / ButtonFace），加上「控件状态 → 8 色」的映射规则；一手源是 Windows SDK 的 HighContrast
    主题字典。通过 portal `org.freedesktop.appearance` 的 `contrast` 键启用，默认色取 Windows「高对比黑」。
    **先在设计正典 `KANESUMI_DESIGN.md` 写一节，再改代码。**
13. **没有 portal 时不自绘文件选择框（D5）**：portal 列为运行时依赖，`kanesumi-runtime` 的 deb / AUR 配方写成 Recommends，
    `Unavailable` 时由应用决定怎么提示。
14. **排进框架**：无障碍动作回灌（G1）、托盘 SNI 客户端（D12，托盘菜单复用 `kanesumi-appmenu` 的 dbusmenu）、
    拼写检查（A10，用纯 Rust 的 spellbook 读系统 hunspell 词典，默认关闭，不做中文）、
    动作注册表与快捷键（B3，含菜单快捷键生效、键位冲突检测、Alt 助记符，一并补 G3）、触摸事件 API（B5）。
15. **打印（H12）与媒体播放（H11）不进 0.x，记为 1.x**：打印只走 portal Print + Scene 渲染成 PDF；
    媒体做成可选的独立 crate（暂名 `kanesumi-media`，封装 GStreamer，视频走 dmabuf 纹理），第一个消费方是 Ether 1.0
    的多媒体应用。Ncrust 的音频播放由应用自选库。
16. **tp-e1 同意在 t14p 装 `gtk4-demos`、`qt6-examples`、`kirigami-gallery`**，只用来截图对照，用完可以卸。
17. **留在 LATER、暂不排期**：从右到左布局镜像（G6）、运行时切换语言（G4）。

## 〇-4 用户裁定（2026-12-03 夜，Windows 侧）

18. **高对比正典定稿**（Ether `docs/KANESUMI_DESIGN.md` §Ⅵ，取证 `docs/research/high_contrast/`）。草案 §Ⅵ-6 的七条按调度者建议定：
    1. 语义状态色照搬 UWP：高对比下严重度只靠图标字形区分，不保留成组状态色（§Ⅲ-3 的例外）。
    2. TreeView 按 OS 字典（乙族）；WinUI 2 的 SplitButton、TeachingTip 关闭钮按甲族，不照抄反常值。
    3. 一手源里写死的颜色不采：弹层底取 ButtonFace，错误文字取 WindowText。
    4. 无 UWP 对应的控件：StatusBar 按乙族；TextEditor 按文本框规则；SelectableText / RichTextBlock 按页面规则
       （Window / WindowText，选区 Highlight / HighlightText，链接 Hotlight）；SplitView 窗格取 Window；
       MetroTitleBar 标题取 WindowText、按钮按乙族（不用 WinUI 2 的红色哨兵键）。
    5. 高对比下去掉浮出层投影，靠 ButtonText 边框分层（§Ⅳ-6 的例外）。
    6. 预置四套 Windows 色板，默认「高对比黑」；用户自定义颜色暂不做。
    7. 默认值用 Windows 11 新版「高对比黑」（`#202020` 底、`#8EE3F0` 高亮）。
    落点 tp-g2b（L2）。
19. **Kanesumi 首发版本保持 `0.1.0`**，不改称 0.9.0 或 1.0.0。用户原话大意：还没有实战经历，等在 PezMax-One 或
    Ncrust 上实际跑起来再看。Sokuou 已发布的 `1.0.0` 不受影响。

调度者按惯例补定（不属用户裁定，用户可推翻）：F27 的 `$XDG_DATA_DIRS` 一路照 XDG Base Directory 规范接上，
并入 tp-x3 之后的 i18n 小改。

## Ⅰ 现状：缺口三层

| 层 | 现状（证据见普查对应编号） |
|---|---|
| 窗口模型绑 Ether | 只请求服务端装饰（`kanesumi-harness/src/platform.rs:1390`，无自绘标题栏后备 → GNOME 上无标题栏、拖不动）；toplevel 无最大化 / 全屏 / 窗口图标、一个进程一个主窗口（D2/D9/D10）；合成图层与背板依赖 Ether 私有协议，别处退化为跳终值 / 纯色；主题只读 `~/.config/ether/theme.toml`（不读 portal）；`ETHER_ROLE` 决定表面类型 |
| 标准对接空白 | 剪贴板、拖放（B7/B8）无；光标形状、图标主题（E9/E3）无；单实例 / 激活 / 打开文件（D1）、系统对话框（D5）无；平台服务 H 组 0 有 / 2 部分 / 10 无；区域格式、减少动效、高对比无 |
| 文本能力 | 无多行编辑（A7）、无只读文字选中（A8）、无富文本片段（A5）、无 hinting / 亚像素（A4） |
| 发布形态 | 13 个 crate 均 0.1.0、未发布；Sokuou 为未钉版本的 git 依赖；接口闸门只管源码签名（`docs/API_SURFACE.txt`，2213 行），无 ABI |

> 以上「GNOME 上无标题栏」等是读代码的推断，**未在其他 DE 实机验证**；P0 第一件事就是实机出图确认。

## Ⅱ 分发形态

- **代码**：各 crate 语义版本发布（crates.io 或自有源，名称可用性未查），第三方 `cargo` 依赖、静态链接。
  Sokuou 同样发布并钉版本。
- **运行时包 `kanesumi-runtime`**（AUR 与 deb 两份配方，同源）：只装**数据与会话级服务**，不装 Rust 代码。
  候选内容（P3 盘点后定稿）：字形资源（`assets/kanesumi-assets`）、默认主题、字体依赖声明（CJK 字体包）、
  会话级字体索引（`KANESUMI_RUNTIME.md` R1-3）、`kanesumi-gallery` 作演示。
- **版本对位**：应用编译期记录所需运行时资源版本，启动时检查；不满足给明确报错，不静默降级。
- 已有的 `ether-manifest` / `min_runtime` 属 Ether 分发链，第三方应用不强制使用。

## Ⅲ 路线

每步交付都要：Kanesumi 工作区测试全绿、`api_surface` 闸门过（新增项逐行 review）、Ether 五消费方编译不坏。
实机验收在 Linux 机器（t14p）上做，Windows 只改文档与 git。

| 步 | 交付 | 验收 | 止损 |
|---|---|---|---|
| **P0 脱离 Ether 运行** | ① 自绘标题栏后备（合成器不给 SSD 时启用，复用 `ssd-chrome` 元件）② toplevel 最大化 / 全屏 / 移动 / 缩放 / 最小尺寸 ③ 主题优先读 portal `org.freedesktop.appearance`（color-scheme / accent-color），Ether 配置为后备 ④ `ETHER_ROLE` 只给系统应用，普通应用默认 xdg 窗口 ⑤ 私有协议缺失时的退化路径逐项确认 | 示例应用在 Ether、GNOME（mutter）、KDE（KWin）三处各出截图并亲自看；窗口可拖、可缩放、可最大化，深浅色随系统 | 某 DE 的问题三次修不好 → 记录现场，先交另两处 |
| **P1 Qt 级标准对接** | 剪贴板（含主选区，`wl_data_device` + primary-selection）、应用内与跨应用拖放、`wp-cursor-shape-v1`（缺失回退 Xcursor）、freedesktop 图标主题查找、`xdg-activation`、单实例与 D-Bus 激活、portal FileChooser / OpenURI、通知客户端、减少动效、区域格式 | 每项单测；跨应用复制粘贴 / 拖放各一条实机转录（Kanesumi 应用 ↔ 一个 GTK 应用） | 同上 |
| **P2 文本** | 多行编辑框、可选中只读文字、富文本片段；hinting 是否做先给对拍数字再定 | 截图对拍 + 数字（与 GTK/Qt 同字号同字体的像素差） | 同上 |
| **P3 发布** | 逐 crate 冻结公共面（确认 `non_exhaustive` / `Default` 覆盖）、Sokuou 钉版本、定 MSRV、第三方应用模板 + 入门文档、`kanesumi-runtime` AUR / deb 配方 | 一个**仓外**新项目只靠已发布 crate + 运行时包能编过并在三个 DE 上跑起来 | 发布前任一闸门红 → 不发 |
| **P4 框架补齐**（12-03 排入，§〇-3） | 无障碍动作回灌（G1）、托盘 SNI（D12）、动作注册表与快捷键（B3 + G3）、触摸事件 API（B5）、高对比（G2，正典先行）、拼写检查（A10）；区域格式（G5）仍算 P1 | 每项单测 + 至少一条实机转录（读屏点按钮、托盘菜单点击、触摸注入、高对比截图） | 同上；加法项可在 0.1.0 之后以小版本发布 |

平台服务层（P1 中与窗口无关的部分：通知、打开 URL、文件选择、MIME、图标主题等）建一组独立 crate
（暂名 `kanesumi-platform`，名待定），实现**一律走 portal / freedesktop 规范**；
Ether 自有 D-Bus 服务只能作为可选后端，不得成为必需依赖。

## Ⅳ 其他语言（远期，对应 runtime R3）

参照物的共同做法是「稳定边界 + 对象模型 + 机器可读的元数据 → 自动生成各语言投影」：

| 参照 | 稳定边界 | 元数据 | 投影 |
|---|---|---|---|
| .NET | CLR + IL | 程序集元数据 | C# / F# / VB 平级 |
| WinRT / WinUI | COM 式 ABI | `.winmd` | C++/WinRT、C#/WinRT、windows-rs |
| GTK | C ABI + GObject | GIR（GObject Introspection） | PyGObject、gjs、gtk-rs |
| Slint | 内部 C ABI | `.slint` 标记语言 | Rust / C++ / JS / Python |

Kanesumi 的对应形态：`kanesumi-abi`（C ABI）只暴露**内置控件的句柄 + 属性读写 + 事件订阅 + 主循环**；
从 Rust 侧生成元数据文件，再生成各语言投影。自定义控件（实现 `Widget` trait）跨语言要走回调表（COM 式 vtable），
放在第二期。可选的声明式标记（XAML / `.slint` 的位置）另议。

**时机**：照 §242，R3 在 K4 应用模型统一与框架审计之后；且要等出现第一个非 Rust 使用方。
**现在就要遵守的一条**：新增公共契约必须能用「句柄 + 属性 + 事件」表达——闭包、泛型可以作为 Rust 侧的语法糖，
但不得是唯一用法。这条写进 `API_STABILITY.md` 前需用户确认。

## Ⅴ 架构与任务

- 架构（分层、能力探测、设置来源、线程、失败语义、接口规矩）：`docs/third_party/ARCHITECTURE.md`。
- 任务队列与公共规矩：`docs/third_party/tasks/README.md`；A、B 两波 17 张书已成书，C、D 两波见 `tasks/LATER.md`。
- 自绘外框初稿在分支 `wip/p0-csd-model`（`81295ff`，未编译），由 tp-a1 接手。

## Ⅵ 待用户确认（已结）

1. ~~是否开工~~ —— 2026-11-28 用户批准，P0 先行。
2. ~~Ⅳ 末尾那条是否立为接口新规~~ —— 2026-11-28 用户批准，已写入 `API_STABILITY.md`。
3. ~~发布渠道~~ —— 2026-11-28 用户定为 crates.io；同日查询现有 13 个 crate 名与 `kanesumi-platform` / `kanesumi-abi` / `kanesumi-runtime` / `sokuou` 均未被占用（API 404，`serde` 对照 200）。
