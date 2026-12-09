# 更新日志

本文件只记对外版本的用户可见变化。开发期的逐日记录在 git log 与 `docs/STATE_*`；
公共面规则在 `docs/API_STABILITY.md`。

## 0.2.1 — 2026-12-09

> 0.2.0 发布后的两处转场缺陷修复，代码面只动 `kanesumi-render` 与 `kanesumi-controls` 的转场路径；
> 版本号升到 0.2.1 是为了让 crates.io 上的包与 `main` 一致（0.2.0 上传于 12-09，不含这两修）。

### 修复

- **转场缩放时裁剪框不缩放**：`PushClip` 记录的矩形此前不参与转场缩放映射，页面钻取动画期间
  文字被裁掉一截（`KANESUMI_CANVAS_VERIFY` 下可见半截行）。GPU 与 CPU 两条光栅路径同步修正，
  判据见 `kanesumi-render` 的 `clip_follows_transition_scale`。
- **转场缩放时图片实例不缩放**：`encode_image` 绕过统一的实例旁路直接落 `Inst`，转场时图标留在
  原坐标、被已收窄的裁剪框切掉，表现为「文字和图标离开」。现与形状 / 文字同一语义，剔除判据也改用
  缩放后的外接框。

## 0.2.0 — 2026-12-08

> 本轮把 Gallery 对齐 WinUI 2 Gallery 作为验收标尺（`docs/RELEASE_0.2.0.md`），同时按 12-08 裁定把桌面观感
> 从平面 Metro 转到 **Fluent 1**（Win10 1709–21H2）：Reveal 光、亚克力材质、投影暗示 Z 轴；移动端仍以 Lumia 950
> 为参考。版本号由 0.1.0 升到 0.2.0，11 个 crate 同版本。

### 桌面方向与材质

- 设计正典改版：新增「深度」一节（光、材质、投影），Reveal 进 0.2.0 范围（`KANESUMI_DESIGN.md` §Ⅲ-5，Ether `DECISIONS_2026-12-08` §1–§2）。
- Reveal：`SceneCommand::RevealBorder` / `RevealFill`、`Spotlight` / `RevealLight` / `RevealPalette`、CPU 聚光与 GPU kind 8/9、
  `RevealMachine` / `RevealFixture`；侧栏项 / 菜单项 / TreeView / 日历日格 / GridView 项默认接光，按钮类可选 `with_reveal(true)`。
- 亚克力按 Win10 配方补饱和 / 亮度层 / 颗粒；背板材质支持 `behind` 源，接 `ext_background_effect_v1` 让合成器做模糊。
- 半透明颜色改在 **sRGB 编码空间**混合，对齐 Windows（`fix(render)!`）；深底白字 / 灰字逐位一致。

### 窗口与外壳

- 内容延伸进标题栏、接入 `ether_titlebar_v1` 服务端标题栏延伸；自绘外框（CSD）后备与 `ChromeInsets` 坐标统一。
- 外观包（`WindowAppearance` / `AppearancePack`）贯通 core / controls / harness / Gallery；宿主主题与截图确定性。
- 宽度三档（窄 / 中 / 宽）与 `on_width_class` 钩子；NavigationView 的 Auto 三档、两级子项、返回键、PaneSearch 与 Settings。
- 导航转场：`MetroFrame` 页面宿主与指示条两段动画；**无合成图层时（如 KWin 独立窗口）转场改在主画面播**
  （整体平移 + 透明度，按帧 dt 累计），不再硬切；损伤按节点实际命令外接框记，悬停整窗重画与切页整幅重绘消除。
- 首帧背景：内容区垫主题 `Background`，切页转场不再露出透明底或旧页残影；窄档返回 / 汉堡改到内容之后绘制。

### 控件库

- NavigationView 全量：Auto 三档、两级子项、ItemHeader / Separator、PaneSearch 与 Settings。
- ListView / GridView 与 `ItemTemplate` 虚拟化；`ItemsRepeater` 运行时选择模式。
- 命令栏三件：`MetroAppBarButton` / `MetroAppBarToggleButton` / `MetroAppBarSeparator`，照 v1 尺寸与状态表。
- 通用 `Flyout` 与 `FlyoutPresenter` 面板；四个基础按钮页配套的 `MetroToggleButton`（两态 / 三态）、
  `MetroHyperlinkButton`、`MetroRepeatButton`、`MetroToggleSplitButton`。
- `Symbol` 197 枚全部有图（含 28 枚自带兜底）；`SymbolIcon` 与按钮图标接入、图标可预热。
- 九宫格 `NineGrid` 绘制；单行文字光学中线，单行控件统一高 32。

### Gallery

- Gallery V2：目录表驱动的 NavigationView + MetroFrame，`PageBuilder` / `ExampleBuilder` 页面范式，每例带源码。
- 目录与落地页照 XCG 1.1.1.0 Store 真机重排（9 组 + Kanesumi）；内容起点可配置、按英文名排序、
  宽档控件页右栏（文档 / 相关控件）、窄档流体卡片。
- 基准页 57 / 79、示例 208（`docs/elegance/reports/audit-2026-12-09.md` §二）；目录 77 项全部有真实页，无占位页。

### 渲染与性能

- 逐帧损伤日志、GPU 分段计时、单节点绘制耗时归因；`scripts/perf/gate.sh` 一键性能闸门与 `--judge` 判门。
- 导航全幅帧背景改清屏；`KANESUMI_CANVAS_VERIFY=all` 逐帧对拍增量与整幅。
- KDE 真机闸门（release，120 Hz）：静置 10 s **0 帧、CPU 0.01 %**（12-08 为 0.20 %，根因是
  50 ms 空闲轮询，pf-7 已修）；悬停 `dmg_pct` 中位数 **2.63 %**；切页首帧 4.25 ms；漏帧率 0 %。
- 页内多行自绘控件（侧栏 / 列表）可声明本帧重画范围，行内悬停不再整块重画（侧栏 20.56 % → 0.3 %）。

### 无障碍、国际化与平台

- 无障碍桥：元素树快照 → AccessKit → AT-SPI，Click / Focus 回灌；高对比四套色板接 portal `contrast`。
- 国际化：Fluent 四语言资源、回落链、运行时语言包；Gallery 文案全部走 i18n。
- 平台：portal（外观 / 文件选择 / 打开 URI）、通知、拖放、剪贴板与主选区、光标形状、图标主题、托盘、
  单实例与 D-Bus 激活、区域格式、减少动效、触摸手势。

### 2026-12-09 补记（同日第二次推送）

- 性能：`PaintCtx::damage` 让控件声明自身损伤，侧栏行内悬停 20.56 % → 0.3 %；空闲改事件驱动
  （`App::idle_poll`），静置 10 s CPU 0.128 % → 0.01 %、0 帧；全局菜单点击改为「入队即唤醒」。
- 视觉：品牌标识加白色背板（暗色任务栏 / 深色 README 上可辨，T95）；Gallery 例卡与选项列的底按真机
  互换（纸色卡 + 淡描边 / 灰底选项列），例卡描边改浅 `#E6E6E6` / 深 `#1F1F1F`。
- 内容：What's New 按真机 `IsNew` 11 项重标（本仓有页的 9 项）；三张卡共用的图标拆开，
  修正目录里「AppBarToggleButton / AppBarSeparator 真机没有」的错误注释。
- 审计：`docs/elegance/reports/audit-2026-12-09.md`（几何逐项对数、5 项已修、8 项遗留）。

### 2026-12-09 补记 · 发布后热修

- 转场缩放的裁剪框跟着缩放走：钻取动画里文字不再被拦腰切断、卡片不再被切成矩形
  （`PushScale` 此前只改图元顶点，裁剪框留在未缩放坐标）。
- 侧栏返回键与汉堡键接 Reveal：常驻边框光 + 悬停 `ListLow` 底光，高对比退回纯色。
- 发布物：crates.io 11 个 crate 0.2.0、GitHub Release `v0.2.0` 含预编译包与 AUR 配方、
  AUR `kanesumi-runtime` 0.2.0-1 与新增 `kanesumi-gallery-bin` 0.2.0-1。

### 发布工程

- 11 个 crate 同版本 0.2.0；`kanesumi-gallery` 仍为演示程序（`publish = false`）。
- 已知缺口按 `docs/CANON_VS_TEMPORARY.md` 逐条登记，不以「对齐 WinUI」为由引入 Fluent 取值。

## 0.1.0 — 2026-12-03

> 11 个 crate 已在最终代码上通过整链 dry-run，并**已按依赖序上传 crates.io**（2026-12-03）。
> 上传命令、yank 与 tag 步骤见 `docs/RELEASE_0.1.0.md`。版本保持 `0.1.0`（`THIRD_PARTY_PLAN.md` §〇-4 第 19 条）。
>
> 仓库同时发布黑橙终端标识、署名横幅与标签页图标（`assets/branding/`）；根 README 用竖排横幅
> （窄屏可读），各 crate 的 crates.io 页面用横排横幅。

### 窗口与外壳

- 自绘外框（CSD）后备：合成器不提供装饰时自绘标题栏 / 边框；主表面整窗化，外框与内容同缓冲，
  坐标换算统一走 `ChromeInsets`（tp-a2d）。
- 窗口状态：最大化 / 最小化 / 全屏 / 标题，移动与缩放请求；configure 按主表面尺寸解释，
  sway 连续缩放不再坍缩（tp-a3、tp-a2c）。
- 分数缩放走 viewporter + 设备像素吸附；整数输出倍率 2× 实测（tp-a2b、tp-a9）。
- GPU 初始化失败时普通窗口退 CPU 光栅（tp-a5）；无头 / 离屏快照用于验收（`kanesumi-harness::snapshot`）。

### 元素树与控件

- `TreeApp` / `TreeHost` 保留树：树建一次，动作与属性按 Id 定位，按损伤登记重绘（`docs/ELEMENT_TREE.md`）。
- 控件库：按钮 / 复选 / 开关 / 输入框 / 多行编辑 / 列表 / 导航 / 对话框 / 候选窗 / 工具提示 /
  富文本；对话框按钮已是真节点（`MetroDialogButton` + `LayoutRole::Commands`）。
- `form` 设置页语义块：页标题、分区、标签行、开关行、链接行、说明（`docs/CONTROL_SPEC.md` §49）。
- 动作注册表 / Keyspec / 快捷键冲突检测 / Alt 助记符 / `dispatch_action`（tp-b3）。
- 触摸：`wl_touch` 接入元素树，点按 / 长按 / 拖动（tp-b5）。

### 文本

- 单行与多行编辑、只读文字选中、富文本展示；富文本支持斜体 / 删除线 / 高亮 / 行内代码、
  跨 run 选区与复制、链接键盘焦点（tp-c3、tp-c3b、tp-c3c）。
- 剪贴板：`wl_data_device` 文本双向读写、主选区（选中即写、中键粘贴）、五种 MIME、`text/uri-list`、
  图片与选择事件（tp-b1、tp-b1b）。
- 拼写检查：spellbook + hunspell，文本框 / 多行编辑器按控件开启（tp-a10；需系统词典）。
- 文字覆盖率按 sRGB 等效补偿，CPU / GPU 同公式、按物理 em 收敛（tp-c4b）。

### 平台服务

- portal：外观（color-scheme / accent-color）来源优先级、文件选择 / 保存 / 打开 URI，
  取消 / 非阻塞 / 父窗口导出（tp-a4、tp-b6、tp-b6b）。
- 通知客户端：发 / 关 / 能力查询 / 动作与关闭信号筛选（tp-b7）。
- 拖放：应用内与跨应用源 / 目标、4 px 阈值、`DragEnter/Over/Drop` + `DropData`、拖动图标与 `ask`（tp-b2、tp-b2b）。
- 光标形状（`cursor-shape-v1`，缺失回退 Xcursor）与 freedesktop 图标主题查找（tp-b3、tp-b4）。
- 应用生命周期：单实例、D-Bus 激活、打开文件、`xdg-activation` 令牌（tp-b5、tp-b5b）。
- 托盘：SNI watcher / Item / Activate / dbusmenu / 图标（tp-d12）。
- 应用设置持久化与系统默认层、合并落盘、外部重读（tp-b8、tp-b9）。
- 区域格式（glibc 子集）与 `$XDG_DATA_DIRS`（tp-g5）；减少动效设置。

### 无障碍与国际化

- 无障碍桥：元素树快照 → AccessKit → AT-SPI；`TreeHost::enable_a11y()`（feature `a11y`），
  Linux 真机经 AT-SPI 读出节点；AccessKit `ActionRequest` 的 Click / Focus 回灌元素树（tp-g1）。
- 国际化：Fluent 四语言资源、语言判定与回落链、`KANESUMI_I18N_DIR` / `/usr/share/kanesumi/i18n` /
  `/usr/share/ether/i18n` / 内置四级查找，`VERSION` 主次版本不匹配只写诊断（tp-d2）。
- 高对比：portal 的 `contrast` 接通四套 UWP 色板（默认高对比黑）→ 8 个系统色 → 核心控件状态；
  `ColorScheme` 不新增变体，主题走单一 Override 入口（tp-g2b）。
- `KANESUMI_RUNTIME.md` 定义的三层 runtime 中，R1 共享资源已落地：字形按需解码
  （CJK 字体 VmRSS 增量 333.6 → 19.2 MiB）。

### 发布工程

- 11 个 crate 整链 `cargo publish --workspace --dry-run` 通过（含 `kanesumi-render`，实现 crate、
  无 semver 承诺，harness 以 `=0.1.0` 精确钉住）；MSRV 1.88 复跑通过（tp-d1-final、tp-d5）。
- 发布闭包无 `path` 指向未发布 crate；canvas 的 16 枚 glyph 随包发布并逐字节钉住真源（tp-d5）。
- 第三方应用模板 `templates/kanesumi-app/` 与 `docs/GETTING_STARTED.md`；仓外冷编、单实例、
  三合成器首屏与判门通过（tp-d3）。
- `kanesumi-runtime` 只装数据的 Arch 配方已实打并核对清单，AUR 已发布 `0.1.0-1`；deb 配方已写、
  未在 dpkg 环境实跑（tp-d2）。
- 跨桌面验收门：四个合成器 × GPU / CPU × 1× / 2× 的截图与帧耗时（tp-a7）；实机补验清单（tp-a8）。

### 已知豁免（0.1.0 保留，0.2 再改）

按 `docs/API_STABILITY.md` §五-2：机械项 F3 / F4 / F15 / F19 / F20 / F21 / F23 / F24 / F26 已在 tp-x3 清零；
下表八条**明确保留到 0.2**，不属稳定承诺。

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

豁免不等于「不用改」：0.2 按 `docs/API_STABILITY.md` §三 的兼容路径（新增别名 + 弃用转发）逐条替换，
每条带一条能抓住旧形态的回归测试。

### 已知缺口

- **1× 大字墨量**：tp-c4b 守 §112 后，1× 20 pt 墨量比仍为 0.788 / 0.824，1× 9 pt 对 GTK 显著差异
  12.2–18.2%；根因 hinting / 相位，两项门不变，留给后续大字 / hinting 专项
  （`docs/STATE_KANESUMI_2026-12-03.md` §四「文字检查的两处已知缺口」）。
- **mutter 截图通道**：GNOME / mutter 没有无头截图通道，外观、拖动缩放、悬停关闭键只能在真会话人工确认
  （STATE 12-03 §三-2、§四「a8 实机缺陷」；`docs/third_party/reports/tp-a7.md` §3.4）。
- **Qt 对照**：Qt Widgets / Quick 缺可执行 Gallery，现有对照只有 GTK4 与 Kirigami 的截图与逐控件表
  （STATE 12-03 §四「控件面缺口」）。
- **多窗口定向激活**：未做；发起方令牌申请也没有端到端演示（STATE 12-03 §四「b5b 尾巴」）。
- **倍率覆盖**：只有 `wl_output.scale` 的老合成器未实跑（仅单测）；1.25 / 1.75 未截图
  （STATE 12-03 §四「harness 整数输出倍率」余项）。
- **主选区回归已复跑**：GTK4 第二次写主选区读回为空已由 tp-b1b §5.2 修复，tp-a8b 复跑 7 次全过；
  中键粘贴抖动查明为门的时序缺陷，修门后 4/4 通过（`reports/tp-a8b.md` §6.2）。
- **运行时包与上传**：`kanesumi-runtime` 已 `pacman -U` 实装（11.37 KiB），deb 未跑 D-Bus；
  11 个 crate 已上传 crates.io。
- **高对比截图**：GNOME 真实高对比会话截图未做（本机 Plasma，未改用户会话设置）；现有证据是
  8 核心控件合成场景、结构断言与离线 PNG（`docs/third_party/reports/tp-g2b.md` §0、§9）。
- **Ether 侧**：DnD 图标合成未做（`ClientDndGrabHandler::started` 未保存 icon）；launcher 两条
  transcript 用例的主题隔离缺陷另立任务（STATE 12-03 §四「Ether 侧」）。
