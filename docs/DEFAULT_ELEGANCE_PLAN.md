# 默认即优雅 · 计划（2026-12-04 立）

> 用户原话（2026-12-04）：构图「看起来极其廉价」，文字和控件「某些时候并不居中」，「需要人手调而不是
> 自适应的东西到处都是」；「在 Windows 上开发 WinUI 是开发即 WinUI 的」。要求：参考 WinUI 的做法，
> **语言和结构用 WinUI 2**，WinUI 3 的好特性择优学；**默认出优雅**；实现派 Saiku
> （opencode-go / deepseek-v4.1-flash）；性能要做到 WinUI 宣称的「高效能、流畅」，否则就是
> 「另一个 Qt / GTK」。
>
> 本文是调度者（Claude）的设计稿：判据、真值、分期与任务书索引。改它的结论要用户点头。

## 一、证据（2026-12-04 实看）

对照物：Ncrust `oc/rust-port`（`rust/crates/ncrust-app/src/main.rs`，776 行）与同仓 C#
`windows/src/Ncrust.App/{Shell/ShellPage,Pages/HomePage}.xaml`。截图：Arch
`/tmp/opencode/ncrust-run/home-a.png`（tmpfs，重启即失）。

| 现象 | 根因 | 层 |
|---|---|---|
| 全界面零图标，侧栏 / 播放栏全是文字按钮 | 没有 WinUI `Symbol` / `SymbolIcon` 对应物；`theme-icons` 存在但无稳定枚举，移植者不会去找 freedesktop 名 | 框架缺口 |
| 侧栏是灰底居中文字按钮，「登录」216 宽、「设置」205 宽左右不齐 | 没用 `MetroNavigationView`；它也缺 AutoSuggestBox 槽、ItemHeader、按宽自适应三态 | 框架缺口 + 移植未用 |
| 歌名歌手贴顶、时长居中，高低不齐 | `TextStyle` 默认 `v_align: Top`，`Label` 画进整个被拉伸的槽 | 框架默认值 |
| 按钮被拉满 / 拉高，处处手写 `with_h_align(Start)` | `LayoutProps` 默认 `Stretch`，控件无法声明自己的默认摆放（WinUI 写在默认样式里） | 框架默认值 |
| 同一行里各控件文字高低不一 | 30 处控件内手算 `(h − line_height)/2` 行盒居中；墨迹光学居中 `LineBox::optical_center_offset` 已实现但控件层 0 调用 | 框架实现 |
| 列表每行手拼、封面方块相贴、末行截断 | 没有 ListView / GridView + ItemTemplate；只有工厂式 `ItemsRepeater` | 框架缺口 |
| 「全部播放」压在滚动条上 | 滚动容器不给滚动条让位 | 框架实现 |
| 手填几何：Rust 约 60 处，C# 两页 18 处 | 以上合计 | — |

## 二、WinUI 2 真值（默认样式，取自 Windows SDK 10.0.26100 `generic.xaml`）

| 控件 | HorizontalAlignment | VerticalAlignment | 备注 |
|---|---|---|---|
| Button / RepeatButton / ToggleButton / HyperlinkButton | Left | Center | |
| CheckBox / RadioButton | Left | Center | MinWidth 120（CheckBox MinHeight 32） |
| ToggleSwitch / DatePicker / TimePicker | Left | Center | |
| ComboBox | Left | Top | |
| AppBarButton | Left | Top | |
| AutoSuggestBox | （Stretch） | Top | |
| ProgressBar | （Stretch） | Center | |
| TextBox / PasswordBox / Slider / ListView | Stretch | Stretch | 未设 = FrameworkElement 默认 |
| TextBlock | Stretch | Stretch | 字画在槽顶 |

**Kanesumi 有意偏离一条**：`Label`（TextBlock）竖向默认 `Center`。列向 Stack 里槽高 = 量得高度，
没有可见差异；行向容器 / 高于字的格子里，字自动与邻居居中。这正是 WinUI 开发者每次手写
`VerticalAlignment="Center"` 的地方，「默认出优雅」比逐字照搬更重要。

## 三、设计决定（调度者，2026-12-04）

1. **默认样式层**：`Align` 加 `Auto` 变体，`LayoutProps::default()` 两轴取 `Auto`；`Widget` 加
   `default_align()`，框架在 arrange 时把 `Auto` 解析成控件默认值（= XAML「本地值覆盖样式 setter」）。
   取值严格按 §二。→ `de-a1`。
2. **单行文字统一按墨迹居中**：控件内单行文字的竖向放置只走一个 helper（基于 `LineBox`），
   30 处手算全部迁移；验收看截图 + 墨迹中线偏差数字。→ `de-a2`。
3. **NavigationView 补齐到 WinUI 2**：`AutoSuggestBox` 槽、`NavigationViewItemHeader`、
   `PaneDisplayMode::Auto` + `CompactModeThresholdWidth` 641 / `ExpandedModeThresholdWidth` 1008、
   `OpenPaneLength`、`IsSettingsVisible`、选中指示条。→ `de-a3`。
4. **`Symbol` 枚举**：照 WinUI `Windows.UI.Xaml.Controls.Symbol` 命名，映射 freedesktop
   `*-symbolic` 名经 `theme-icons` 取图，缺图退 L0 字形或占位；不在 Kanesumi 内画 L1 图标
   （守 `GLYPH_ASSETS.md` 的层界）。`AppBarButton` / `MetroIconButton` / NavigationViewItem 直接收 `Symbol`。→ `de-a4`。
5. **ListView / GridView + ItemTemplate**：数据源 + 模板闭包生成子树，选中 / 悬停 / 键盘导航 /
   虚拟化由控件负责，行高与内边距取 WinUI 2 `ListViewItem` 主题值。→ `de-a5`。
6. **滚动容器给滚动条让位**（或 WinUI 式悬浮细条、悬停变粗），不压内容。→ 并入 `de-a5`。
7. **性能线**：见 §五。→ `de-p1`。

以上全部完成后，调度者亲自用新能力**重写 Ncrust 首页**作为验收：与 C# 版同窗口截图并排、手填几何
计数 ≤ C# 的 1.5 倍、零手写对齐修正。

## 四、字迹偏淡（2026-12-04 复查结论）

见 `docs/research/dark_ink_2026-12-04.md`（数字与复现命令）。要点：2× 浅色主题墨量只有 GTK 的
0.77–0.91，根因是 fw1 / §112 的 2× 六行标定以 Chrome 期望图为基准（`Ether/docs/research/fw1/TUNE.md`），
而 Chrome 本身比 GTK / Qt / DirectWrite 淡；用户 12-03 裁定「守 §112、六行 ±2% 不放开」，**改基准须用户拍板**。

## 五、性能线（WinUI「高效能」的可量判据）

| 指标 | 目标 | 量法 |
|---|---|---|
| 首帧（冷启动到首帧上屏） | ≤ 300 ms（L470 级）/ ≤ 150 ms（t14p） | 进程 exec → 首个 `wl_surface.commit` |
| 滚动长列表 120 Hz | 漏帧率 ≤ 1%，p99 帧时间 ≤ 8.3 ms | 1000 行 ListView，触摸板惯性 + 滚轮 |
| 输入到上屏 | p50 ≤ 1 帧，p99 ≤ 2 帧 | 点按钮 → 视觉状态变化的 present |
| 静止 CPU | 0（无动画时不出帧） | 10 s 静置 `pidstat` |
| 常驻内存 | ≤ WinUI 同界面（参考值待 Windows 侧量） | RSS |

先建基线（Ncrust 外壳 + gallery），再按瓶颈派工。性能判门时同机不得有别的工人负载。

**2026-12-06 用户裁定：性能一律按 release 量与判，debug 构建不作任何性能或体感结论。**
要求做到极致：交互帧硬指标见 `docs/elegance/tasks/pf-1-perf-gate.md`（CPU / GPU p99 ≤ 4 ms、漏帧 < 1%、悬停损伤 < 10%），
执行卡 pf-1（闸门）、pf-2（非 Ether 合成器不 CPU 光栅图层）、pf-3（模糊区域 / 增量重画 / 冷启动）。

## 六、任务书与顺序

| ID | 书 | 依赖 | 状态 |
|---|---|---|---|
| de-a1 | `docs/elegance/tasks/de-a1-default-style.md` | — | 已派（2026-12-04） |
| de-a2 | 单行文字墨迹居中 | de-a1 合入 | 待成书 |
| de-a3 | NavigationView 补齐 | de-a1 合入 | 待成书 |
| de-a4 | Symbol 枚举 | — | 待成书 |
| de-a5 | ListView / GridView + 模板 + 滚动条让位 | de-a1 合入 | 待成书 |
| de-p1 | 性能基线 | — | 待成书（调度者亲自量或派） |

**Gallery 主线（2026-12-04 晚立）**：Gallery 对照 WinUI 2 Gallery 的差距、难点与 dc / de-a3b / dg 系列任务书见
`docs/elegance/GALLERY_GAP_2026-12-04.md`。

机器：t14p Arch（`ssh ether-arch-wire`）。`/home` 2026-12-04 仅余 15 GB，同时只派一件，
`CARGO_INCREMENTAL=0`。

## 七、能力留口：将来的 Office 套件（2026-12-06 用户）

**设计方向不变，仍以 Win10 为原本**；默认外观不向 Office 2013 靠。用户给的参照是 Office 2013 起始页
（左侧整列品牌色 + 大号细体标题，右侧白底模板网格，内容顶到窗口上沿、只留右上角三个标题按钮，窗口 1 px 品牌色边）。
要求是：将来 Office 套件要这样做时，库**不挡路**。逐项现状：

| # | 能力 | 现状 | 缺口 |
|---|---|---|---|
| 1 | 内容延伸进标题栏，只留三个标题按钮 | tb-1 任务书，**仅 CSD** | 已裁（Ether DECISIONS_2026-12-06 §3）：Ether 用合成器协议延伸（tb-2），KWin 等服务端装饰桌面不延伸、不改用客户端装饰 |
| 2 | 窗口边框用应用色 | 外框配色跟主题，无应用级入口 | 外框颜色可由应用指定（CSD 路径） |
| 3 | 应用级强调色（蓝 / 绿 / 橙） | `MetroTheme::for_scheme(scheme, accent)` 可构造 | 是否会被系统外观覆盖，待核 |
| 4 | 大号细体字阶（Header 46 / Subheader 34 Light） | `typography.rs` 已有 | — |
| 5 | 模板网格、头像、搜索框 | GridView（repeater）、`person_picture`、AutoSuggestBox 已有 | HyperlinkButton 未做（GAP §五第 2 批） |

不单独立卡：tb-1 派工时带上第 1、2 条的接口留口（不改默认外观），其余随 Office 立项再做。
