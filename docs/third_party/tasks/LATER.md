# 已立项、未成书

> 2026-12-02：tp-c4、tp-d1、tp-d2、tp-d3、tp-d4 已扩写成书，见 [BRANCHES.md](BRANCHES.md)；下表对应行仅作历史。
> tp-c1 / tp-c2 / tp-c3 已由 M3 完成；tp-e1 已交件。

> 这些条目的接口依赖 A、B 两波的结果，现在写书只会写不准。每条写明「成书条件」：条件满足时由调度者扩写成完整任务书，
> 格式同本目录其他书。

## C 波 · P2 文本（普查 A 组）

| id | 内容 | 参照 | 成书条件 |
|---|---|---|---|
| tp-c1 | 只读文字可选中复制（A8）：`TextBlock.IsTextSelectionEnabled` 级，选区、双击选词、三击选段、Ctrl+A、复制 | WinUI `TextBlock`、Qt `QLabel::setTextInteractionFlags` | b1 合入（复制要走剪贴板） |
| tp-c2 | 多行编辑框（A7）：换行、内部滚动、大文本（≥ 1 MB 不卡）、撤销、IME、与单行框共用编辑核心 `text_field.rs`。先拆「编辑核心（行索引 / 光标 / 选区 / 撤销）」与「控件（滚动 / 虚拟化）」两书 | WinUI `TextBox AcceptsReturn`、Qt `QPlainTextEdit` | b1、b3 合入；c1 的选区模型定型 |
| tp-c3 | 富文本片段（A5）：一段文字多种字号 / 字重 / 颜色 / 链接。动 `SceneCommand`（已 `#[non_exhaustive]`，可新增变体）与 `TextEngine` | WinUI `RichTextBlock` / `Run`、Qt `QTextLayout::FormatRange` | c1 合入（选区要跨片段） |
| tp-c4 | 文字栅格化质量调研（A4）：同字体同字号下与 GTK4 / Qt6 出图对拍，给像素差与小字号可读性数字，**只交报告与建议**，是否做 hinting / 亚像素由用户裁定 | FreeType 的 light hinting、Qt / GTK 默认 | a7 的跨桌面截图门可用 |

## 元件覆盖 · 待排期

| id | 内容 | 参照 | 成书条件 |
|---|---|---|---|
| ~~tp-e1~~（12-03 已成书） | **用现成 Gallery 对照元件完整性**：逐控件比对 `gtk4-demo` / `gtk4-widget-factory`（`gtk4-demos`）、Qt Widgets Gallery 与 Qt Quick Controls Gallery（`qt6-examples`）、`kirigami-gallery`，产出「Kanesumi 有 / 缺 / 行为不同」清单，只做静态与截图对照，不引依赖 | `docs/CONTROL_MATRIX.md`、`docs/CONTROL_SPEC.md` | a7 跨桌面截图门可用；本机装好三个 demo 包（需用户点头） |

## D 波 · P3 发布

| id | 内容 | 成书条件 |
|---|---|---|
| tp-d1 | 发布清单：各 crate manifest 补 `description` / `repository` / `readme` / `keywords` / `categories` / `rust-version`，路径依赖加版本号，Sokuou 改版本依赖；排除大资源；按依赖序跑 `cargo publish --dry-run`（**不上传**，架构 §7） | B 波合入、公共面冻结评审（d4）通过 |
| tp-d2 | 运行时资源包 `kanesumi-runtime`：按 tp-a0 普查定内容（字形资源、默认主题、字体依赖声明、可选的会话级字体索引），写 PKGBUILD 与 `debian/` 配方，应用启动时校验资源版本 | a0、a6 合入 |
| tp-d3 | 第三方应用模板 + 入门指南：仓外新建项目只靠已发布 crate（先用 `[patch]` 指本地模拟）+ 运行时包编过并在三个合成器下跑起来；指南覆盖 TreeApp、控件、平台服务、打包 | d1、d2 |
| tp-d4 | 公共面冻结评审：逐 crate 过一遍 `API_SURFACE.txt`，按「句柄 + 属性 + 事件」新规与 `non_exhaustive` / `Default` 覆盖出问题清单；哪些 crate 发布、哪些内部化 | A、B 两波合入 |

## 已裁定、待成书（2026-12-03，裁定原文 `THIRD_PARTY_PLAN.md` §〇-2 / §〇-3）

**当前没有需要用户拍板的事项。** 下表每行写明归哪一道、什么时候成书；条件满足时由调度者扩写。
新增 **L5 平台服务道**：独占 `kanesumi-platform/`、`kanesumi-appmenu/`、`kanesumi-i18n/`，从 L1 分出
（L1 这一轮的 a9 / a2d 只动 harness，两道不冲突）。

| id | 内容 | 道 | 成书条件 |
|---|---|---|---|
| ~~tp-a2d~~ | CSD 主表面整窗化 | L1 | 已成书 [tp-a2d](tp-a2d-csd-whole-window.md) |
| ~~tp-e1~~ | Gallery 对照元件完整性（装包已批准） | L3 | 已成书 [tp-e1](tp-e1-gallery-parity.md) |
| ~~tp-g2a~~ | 高对比一手源取证 + 正典节草案（Windows 侧，只写文档） | 调度者 / Windows | 已成书 [tp-g2a](tp-g2a-high-contrast-canon.md) |
| ~~tp-g2b~~ | 高对比实现：portal `contrast` 键 → 8 系统色 → 控件状态映射 | L2 | 已成书 [tp-g2b](tp-g2b-high-contrast-impl.md)（正典 12-03 定稿，裁定 §〇-4 第 18 条） |
| tp-g1 | 无障碍动作回灌：AccessKit `ActionRequest` → 元素树事件，Orca 点按钮可用 | L1 | a2d 合入（坐标换算唯一入口定型） |
| tp-b5 | 触摸事件 API：`wl_touch` → 元素树（点、长按、拖动；捏合可后补） | L1 | a2d 合入 |
| tp-b3 | 动作注册表与快捷键：统一注册、菜单快捷键生效、冲突检测、Alt 助记符（补 G3） | L1 | b5 合入（同改 `tree_host.rs` 的输入路由） |
| tp-d12 | 托盘 SNI 客户端，菜单复用 `kanesumi-appmenu` 的 dbusmenu | L5 | x3 合入（platform 公共面规则定型） |
| tp-g5 | 区域格式：glibc locale 子集，trait 接口，可换 ICU4X 后端 | L5 | x3 合入 |
| tp-d2b | portal 列为运行时 Recommends（D5）+ i18n 接 `$XDG_DATA_DIRS`（F27） | L5 | x3 合入；可与 tp-g5 同书 |
| tp-a10 | 拼写检查：spellbook + 系统 hunspell 词典，单行 / 多行框可开，默认关 | L2 | c4b 合入 |

## 1.x（不进 0.x）

| 事项 | 形态 |
|---|---|
| 打印（H12） | portal Print + Scene 渲染成 PDF |
| 媒体播放（H11） | 可选独立 crate（暂名 `kanesumi-media`，GStreamer，视频走 dmabuf 纹理）；首个消费方为 Ether 1.0 多媒体应用 |

## 未排期（用户 12-03 确认暂不做）

| 事项 | 现状 |
|---|---|
| 从右到左布局镜像（G6） | 文字 BiDi 已有，布局镜像没有 |
| 运行时切换语言（G4） | 改语言要重启应用 |
