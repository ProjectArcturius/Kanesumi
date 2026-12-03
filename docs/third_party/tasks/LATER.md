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
| tp-e1 | **用现成 Gallery 对照元件完整性**：逐控件比对 `gtk4-demo` / `gtk4-widget-factory`（`gtk4-demos`）、Qt Widgets Gallery 与 Qt Quick Controls Gallery（`qt6-examples`）、`kirigami-gallery`，产出「Kanesumi 有 / 缺 / 行为不同」清单，只做静态与截图对照，不引依赖 | `docs/CONTROL_MATRIX.md`、`docs/CONTROL_SPEC.md` | a7 跨桌面截图门可用；本机装好三个 demo 包（需用户点头） |

## D 波 · P3 发布

| id | 内容 | 成书条件 |
|---|---|---|
| tp-d1 | 发布清单：各 crate manifest 补 `description` / `repository` / `readme` / `keywords` / `categories` / `rust-version`，路径依赖加版本号，Sokuou 改版本依赖；排除大资源；按依赖序跑 `cargo publish --dry-run`（**不上传**，架构 §7） | B 波合入、公共面冻结评审（d4）通过 |
| tp-d2 | 运行时资源包 `kanesumi-runtime`：按 tp-a0 普查定内容（字形资源、默认主题、字体依赖声明、可选的会话级字体索引），写 PKGBUILD 与 `debian/` 配方，应用启动时校验资源版本 | a0、a6 合入 |
| tp-d3 | 第三方应用模板 + 入门指南：仓外新建项目只靠已发布 crate（先用 `[patch]` 指本地模拟）+ 运行时包编过并在三个合成器下跑起来；指南覆盖 TreeApp、控件、平台服务、打包 | d1、d2 |
| tp-d4 | 公共面冻结评审：逐 crate 过一遍 `API_SURFACE.txt`，按「句柄 + 属性 + 事件」新规与 `non_exhaustive` / `Default` 覆盖出问题清单；哪些 crate 发布、哪些内部化 | A、B 两波合入 |

## 尚未排期、需要用户先拍板

| 事项 | 为什么要拍板 |
|---|---|
| 区域格式（普查 G5：日期 / 时间 / 数字随 `LC_TIME` 等） | 要做对需要 ICU4X 一类新依赖（体积与编译时间不小）；或者只做 POSIX locale 的子集 |
| 高对比（普查 G2） | 要一套高对比配色，属设计正典 `KANESUMI_DESIGN.md` 的范围，不是工程决定 |
| CSD 主表面整窗化（tp-a2c §8） | tp-a2c 把窗口几何收敛到主表面框后，标题栏画在盒上方 28 px，浮动窗口贴屏幕上沿或保留 CSD 的合成器最大化时会被裁。彻底解法是主表面 = 整窗、内容按外框内缩绘制，但要改渲染原点、输入换算、IME 光标与弹层定位，等于改 tp-a2 任务书 §设计 2，需用户点头 |
| 无 portal 时的自绘文件选择框（D5 退化） | 工作量接近一个小应用；tp-b6 先返回 `Unavailable` |
| 托盘 SNI 客户端（D12）、无障碍动作回灌（G1） | 第三方需求度待定 |
| 拼写检查（A10）、打印（H12）、媒体播放（H11） | 各自都是独立大件，按第三方实际需求再立 |
