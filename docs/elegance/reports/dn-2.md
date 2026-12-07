# dn-2 · 四个基础按钮（ToggleButton / HyperlinkButton / RepeatButton / ToggleSplitButton）

> 分支 `oc/dn-2`，基点 `e19a855`（含 dg-9）；2026-12-07。
> 上位：`docs/RELEASE_0.2.0.md` 判据 A；缺口表 `docs/elegance/COVERAGE_2026-12-07.md` §一；
> `docs/elegance/GALLERY_GAP_2026-12-04.md` §五。

## 结论

- 四个控件、四个 Gallery 页全部落地；示例数按基准表为 **1 / 2 / 1 / 1**，四页都在 **Commanding**。
- 五条验收命令全部通过：controls 1211 passed、gallery 168 passed、api_surface 1 passed、
  clippy **161** 条告警（基线 161，上限 163）、8 张 1920×1260 快照。
- 每个控件一个提交；另有「复用内边距常量」「测试断言去 clippy 告警」「Gallery 四页」三个提交。
- 唯一临时登记：**T89**（HyperlinkButton 前景档，Win10 OS 字典无此键）。
- 框架补了一处能力：`UpdateCtx::emit`（连发定时器需要向 App 发动作），已同步 API 表面快照。

## 一、控件

四个控件的规格已写入 `docs/CONTROL_SPEC.md` §60–§63（尺寸 / 视觉状态表 / 事件）。

### 1.1 MetroToggleButton（`kanesumi-controls/src/toggle_button.rs`）

**真值出处**：`microsoft-ui-xaml/dev/CommonStyles/ToggleButton_themeresources_v1.xaml`
（上游 `winui2/main`，2026-12-07 取；本地 `reference/` 快照已不存在）。
使用的键：

- `ToggleButtonBackground` → `SystemControlBackgroundBaseLowBrush`（BaseLow，本库 `control_fill`）；
- `ToggleButtonBackgroundPointerOver` → `SystemBaseHighColor` `Opacity=0.1`（`hover_tint`）；
- `ToggleButtonBackgroundPressed` → `SystemControlBackgroundBaseMediumLowBrush`（`press_tint`）；
- `ToggleButtonBackgroundChecked` → `SystemControlHighlightAccentBrush`（强调色）；
- `ToggleButtonBackgroundCheckedPointerOver` → 暗 `SystemAccentColorDark1` / 亮 `Light1`；
- `ToggleButtonBackgroundCheckedPressed` → `SystemControlHighlightBaseMediumLowBrush`；
- `ToggleButtonForegroundChecked` → `SystemControlHighlightAltChromeWhiteBrush`（白）；
- `ToggleButtonBorderBrush*` 全为 `Transparent`（Thickness 1，视觉无描边）。

**实现要点**：`checked: Option<bool>`（`None` = 不确定态）+ `is_three_state`；`Toggle()` 按 UWP
语义循环（选中→三态进不确定、两态回未选；不确定→选中）。选中前景恒白（任务书 §一），
不取 `on_primary` 的自动黑 / 白。点击或 Enter / Space（`repeat=false`）发
`ToggleChanged { checked: Option<bool> }`。

**测试**（`tree_tests`，6 个）：两态点击循环、三态到不确定、空格切换、选中底强调色 + 白字、
单行高 32、无障碍 `checked` 上报。

### 1.2 MetroHyperlinkButton（`kanesumi-controls/src/hyperlink_button.rs`）

**几何真值**：OS UWP `themeresources.xaml` 的 `HyperlinkButtonBorderThemeThickness = 0`、
`HyperlinkButtonPadding = 0,6,0,7`（经 `docs/research/2026-09-22_uwp_constants.md` §3.17 转录；
原行 L154 / L2880 / L4069 / L5896）。

**前景**：`docs/UWP_PRIMARY_SOURCES.md` 的 OS 字典表只有上述两条几何键，没有
`HyperlinkButtonForeground*`；WinUI 2 仓内只有非 v1（Win11 一代）字典。因此按任务书
§一 的兜底口径，照 Button v1 的状态逻辑取 accent 派生档：
Normal `colors.primary`、Hovered `primary_hover`、Pressed `primary_pressed`、Disabled
`on_surface × disabled_opacity`。已登记 **T89**（`CANON_VS_TEMPORARY.md`）。

**实现要点**：无底、无框、无水平内衬；高度统一 32（UWP 的 0,6,0,7 高 35 被 de-a2 覆盖，
纵向改居中）。点击或 Enter / Space 发 `HyperlinkInvoked { uri: Option<String> }`；
**控件不打开 URI、不启动外部程序**，宿主自行决定。

**测试**（6 个）：点击带 URI 上报、键盘 Enter 上报、渲染只有一行文字（无 Fill / Stroke）、
三态前景映射、高 32、无障碍 value = URI。

### 1.3 MetroRepeatButton（`kanesumi-controls/src/repeat_button.rs`）

**真值出处**：

- 笔刷 / 状态：`RepeatButton_themeresources_v1.xaml` 的 `RepeatButtonBackground`（BaseLow）、
  `RepeatButtonBackgroundPointerOver`（BaseHigh 10%）、`RepeatButtonBackgroundPressed`
  （BaseMediumLow 40%）、`RepeatButtonBorderThemeThickness`（暗 2 / 亮 0，笔刷透明）；
- `Delay` / `Interval` 缺省：UWP 官方 API 文档
  <https://learn.microsoft.com/en-us/uwp/api/windows.ui.xaml.controls.primitives.repeatbutton.delay>
  与 `…/repeatbutton.interval`（2026-12-07 取）—— **两者默认均 250 ms**。
  `UWP_PRIMARY_SOURCES.md` 的 OS 字典表未收这两项，但官方 API 文档已给出一手值，
  故**不登记临时值**（没有 T90）。

**实现要点**：按下立即发一次 `RepeatClick`（UWP「from the time it is pressed」），
登记 `Delay` 定时器；到期后再发并按 `Interval` 续登记；松开 / 移出 / 失焦停止。
绘制复用 `MetroButton` 标准按钮，不另写颜色。时钟走 `EventCtx::request_timer` /
`UpdateCtx::emit`，**不使用 sleep**。

**键盘差异**：元素树没有 `KeyUp`（`Event` 只有带 `repeat` 的 `KeyDown`），所以键盘路径
把 OS 的 `repeat=true` 逐次翻译成 `RepeatClick`，不走 Delay / Interval 定时器；
松开后 OS 停止发重复键。该差异写进 CONTROL_SPEC §62，未当成 UWP 原样行为。

**测试**（6 个）：按下 + Delay 后连发计数、松开停止、指针移出停止、键盘 repeat 标记、
高 32、默认 250 / 250。

### 1.4 MetroToggleSplitButton（`kanesumi-controls/src/toggle_split_button.rs`）

**真值出处**：

- `dev/SplitButton/ToggleSplitButton.cpp`：`OnClickPrimary` 调 `Toggle()`，把 `IsChecked`
  取反并发 `IsCheckedChanged`；次区仍走 SplitButton 菜单；
- `dev/SplitButton/SplitButton_v1.xaml`：`Checked`、`CheckedPrimaryPointerOver`、
  `CheckedSecondaryPointerOver`、`CheckedPrimaryPressed`、`CheckedSecondaryPressed`、
  `CheckedFlyoutOpen`；
- `dev/SplitButton/SplitButton_themeresources_v1.xaml`：`SplitButtonBackgroundChecked`
  （强调色）、`SplitButtonBackgroundCheckedPointerOver`（暗 `AccentDark1` / 亮 `Light1`）、
  `SplitButtonBackgroundCheckedPressed`（暗 `AccentLight1` / 亮 `Dark1`）、
  `SplitButtonForegroundChecked`（白）。

**实现要点**：主区点击 / Enter / Space 切换 `checked` 并发
`ToggleSplitButtonToggled { checked: bool }`，不弹菜单；次区仍复用 `MenuFlyout`，
菜单项由 `MenuFlyout` 发 `MenuInvoked`。视觉按 v1：选中时**两区都**取强调色与白字；
悬停只改当前区；`CheckedFlyoutOpen` 两区全 Pressed。尺寸复用 SplitButton 的
Primary / 35px Secondary / 1px Separator，单行高 32。

**测试**（6 个）：主区切换不弹菜单、次区菜单保持选中态并上报 owner、键盘 Enter / Down / Esc、
两区强调色 + 白字、高 32、无障碍 `checked`。

### 1.5 既有控件改动（非行为）

- `button.rs`：`PAD_X` 改 `pub(crate)`，供 ToggleButton 复用，避免新增裸尺寸常量；
- `split_button.rs`：`SECONDARY_WIDTH` / `SEPARATOR_WIDTH` 改 `pub(crate)`，供
  ToggleSplitButton 复用；
- 两者都不改取值、断言或渲染行为。

## 二、Gallery 四页

四页都按 dg-2 范式：标题 → 说明 → 示例卡（示例区 + 选项 / 输出栏）→ 源码块。
源码块由 `// [example:<id>]` 标记 + `source::snippet(include_str!(...))` 截取，展示的就是跑着的代码。

| 页 | 目录 id | 分类 | 示例数 | 源码标记 | 页面文件 |
|---|---|---|---:|---|---|
| ToggleButton | `toggle-button` | Commanding | 1 | `toggle-button-basic` | `pages/toggle_button.rs` |
| HyperlinkButton | `hyperlink-button` | Commanding | 2 | `hyperlink-button-basic` / `hyperlink-button-uri` | `pages/hyperlink_button.rs` |
| RepeatButton | `repeat-button` | Commanding | 1 | `repeat-button-basic` | `pages/repeat_button.rs` |
| ToggleSplitButton | `toggle-split-button` | Commanding | 1 | `toggle-split-button-basic` | `pages/toggle_split_button.rs` |

- 目录项在 `catalog.rs`，四页均标 `New`，`page_fn` 已接线；`pages/mod.rs` 已登记四个模块。
- 文案只写源语言 `i18n/zh-CN/gallery.ftl`（dg-1 约定：其余语言暂未翻译，回退到源语言）。
- 页面测试：每个页面至少一个行为测试 + 一个源码标记测试；共 8 个页面测试。
  覆盖三态输出、两条链接各自输出、按住计数、主区切换 / 次区菜单互不干扰。
- 新增页 **0 处** `Rect::new`；`Cargo.toml` / `Cargo.lock` 无改动（无新增依赖）。

## 三、登记与框架改动

### 3.1 临时值

| # | 项 | 现取值 | 位置 | 为什么是临时 |
|---|---|---|---|---|
| T89 | HyperlinkButton 前景档 | 常态 `primary`、悬停 `primary_hover`、按下 `primary_pressed` | `kanesumi-controls/src/hyperlink_button.rs` `foreground` | `UWP_PRIMARY_SOURCES.md` 的 OS 字典表无 `HyperlinkButtonForeground*`；WinUI 2 仓内只有非 v1（Win11）字典。按任务书兜底口径照 Button v1 状态逻辑取 accent 派生档，待 Win10 字典复核 |

RepeatButton 的 `Delay` / `Interval` **没有**登记临时值：官方 UWP API 文档明确给出
250 / 250 ms，已写入 §62 与源码常量。

### 3.2 框架缺口

`kanesumi-element/src/widget.rs` 新增 `UpdateCtx::emit`。原因：RepeatButton 的连发由
`update` 里的定时器驱动，而 `UpdateCtx` 原先只能改字段 / 失效绘制，没有向 App 发动作的通道。
新方法与 `EventCtx::emit` 共用 `Tree::push_action` 队列；`docs/API_SURFACE.txt` 已同步。
这是本卡唯一的框架侧改动，行为测试由 RepeatButton 的「按下 → Delay → 连发」覆盖。

## 四、验收记录

全部在 `/home/rain/kt/dn-2` 下按任务书原命令执行。

| # | 命令 | 结果 |
|---|---|---|
| 1 | `cargo test -p kanesumi-controls` | exit 0；lib **1211 passed / 0 failed / 1 ignored**，各集成测试全绿 |
| 2 | `cargo test -p kanesumi-gallery` | exit 0；lib **168 passed**，集成 18 + 17 + 1 passed |
| 3 | `cargo test -p kanesumi-element --test api_surface` | exit 0；1 passed（快照匹配） |
| 4 | `cargo clippy --workspace --all-targets` | exit 0；`grep -c '^warning:'` = **161**，与基线 161 持平，≤ 163 |
| 5 | `KANESUMI_SNAPSHOT_DIR=… KANESUMI_SNAPSHOT_SCALES=2 … cargo run -p kanesumi-gallery --example offscreen_pages` | exit 0；8 张 PNG，均为 1920×1260 |

日志：`/tmp/dn2_controls_final.log`、`/tmp/dn2_gallery_final.log`、`/tmp/dn2_api_final.log`、
`/tmp/dn2_clippy2.log`、`/tmp/dn2_snapshot.log`。

## 五、快照清单

目录：`/home/rain/.local/state/kanesumi/dn-2/`；逻辑尺寸 960×630、2×（物理 1920×1260）。

| 文件 | 字节 | 尺寸 |
|---|---:|---|
| `toggle-button-light-2x.png` | 135725 | 1920×1260 |
| `toggle-button-dark-2x.png` | 133449 | 1920×1260 |
| `hyperlink-button-light-2x.png` | 166600 | 1920×1260 |
| `hyperlink-button-dark-2x.png` | 162350 | 1920×1260 |
| `repeat-button-light-2x.png` | 128481 | 1920×1260 |
| `repeat-button-dark-2x.png` | 126699 | 1920×1260 |
| `toggle-split-button-light-2x.png` | 139499 | 1920×1260 |
| `toggle-split-button-dark-2x.png` | 135797 | 1920×1260 |

## 六、未完成 / 不确定

- **没有做人眼视觉确认**：本卡只验证了 PNG 尺寸与非空字节量，没有读图；亮 / 暗两套的
  实际观感（尤其选中态白字对比、链接悬停色）需要人眼或下一轮并排截图确认。
- **HyperlinkButton 前景仍是 T89**：Win10 OS 字典不在 Linux 上，无法在本机复核；
  若调度者有 Windows 窗口，应查 `HyperlinkButtonForeground*` 后转正或改值。
- **RepeatButton 键盘不是 Delay / Interval 定时器**：元素树没有 `KeyUp`，键盘走 OS
  `repeat` 标记；指针路径与 UWP 一致，键盘路径是框架能力限制下的等价方案，已在 §62 写明。
- **ToggleSplitButton 未单独建模高对比**：与现有 `MetroSplitButton` 一致，走普通主题色；
  UWP 的 HC `SplitButtonBackgroundChecked` 映射未实现，属后续控件族统一补齐项。
- **未 rebase 到最新 main**：本班次期间 `main` 从 `e19a855` 前进到 dc-7 系列
  （`tree_view` / `navigation_view` / `pips_pager` / `parallax_view` / `list_view`）。
  本分支与这些文件无重叠，但未做 rebase / 合并冲突验证。

## 七、范围外发现

- `cargo clippy --workspace --all-targets` 在基线上已有 **161** 条告警；本卡未清理，
  只保证不新增（最终仍 161）。其中包含 `candidate_window` / `radio_buttons` 的未用变量、
  `assertions_on_constants` 等既有项。
- `cargo fmt --check` 对基线即失败：本机 rustfmt 会把约三百个既有文件整体重排
  （2026-12-07 实测 `cargo fmt --all` 产生数百文件 diff，已全部还原）。
  本卡只对新增文件单独执行 rustfmt，没有提交全局格式化噪声。
- 本地 `reference/` 快照目录不存在；本次真值取自上游 `microsoft-ui-xaml` 的
  `winui2/main`（GitHub API / raw）与 UWP 官方 API 文档，路径与键名已逐条写入上文。
