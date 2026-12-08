# dn-1a · 命令栏三件：AppBarButton / AppBarToggleButton / AppBarSeparator

> 分支 `oc/dn-1a`（起点 `67243be`，rl-2 合入后的 main）；2026-12-08。
> 上位：`docs/RELEASE_0.2.0.md` 判据 A / B；缺口表 `docs/elegance/COVERAGE_2026-12-07.md` §一；
> 原任务书 `docs/elegance/tasks/dn-1-command-bar.md`。本次范围按调度者 12-08 重规划：
> 只做三件三页，**CommandBar 与 CommandBar 页留给 dn-1b**。

## 结论

- 三个控件、三个 Gallery 页全部落地；示例数对齐基准表 **5 / 4 / 1**。
- 21 个控件单测 + 8 个页面测试；三条验收命令全绿（见 §四）。
- 6 张 1920×1260 截图（暗 / 亮 × 2×，逻辑 960×630），路径见 §五。
- 临时登记两条：**T93**（AppBar 主题尺寸档）、**T94**（Reveal 边框光色）。
- 未做：CommandBar 与 CommandBar 页、溢出挪移 / `IsOpen` 展开的行为测试（均随 dn-1b）。
- 未做人眼观感确认：截图只做了尺寸 / 字节 / 颜色数断言（见 §六）。

## 一、控件（`kanesumi-controls`）

真值全部取 `_v1` 字典（只读，未引入仓库）：
`/home/rain/projects/Arcturius/Ether/shared/kanesumi/reference/microsoft-ui-xaml/dev/CommonStyles/`
（本 worktree 内没有 `reference/`，该目录在 Ether 工作区的检出版里，只读引用）。

### 1.1 MetroAppBarButton（`src/app_bar_button.rs`，574 行）

**真值**：`AppBarButton_themeresources_v1.xaml`

| 项 | 取值 | 出处 |
|---|---|---|
| 宽 | 68 | L112 `Width=68` |
| 带标签高 | ≥ 56；标签换行按行数长高 | `AppBarThemeMinHeight`（T93）+ 模板行结构 |
| 折叠高 | 40 | `LabelCollapsed` → `AppBarThemeCompactHeight`（T93） |
| 图标 | 16，上 12 / 下 4，水平居中 | `AppBarButtonContentHeight`；`ContentViewboxCollapsedMargin = 0,12,0,4` |
| 标签 | 12 pt / 行高 16，左右 2、下 8，居中、换行 | `AppBarButtonTextLabelMargin = 2,0,2,8` |
| 底 / 边框 | 透明 / 1 px 透明 | `AppBarButtonBackground`、`BorderBrush*` |
| 悬停 / 按下 | ListLow 10% / ListMedium 20% | 主题字典；`UWP_PRIMARY_SOURCES` §3.2 |
| 圆角 | `Square` | 铁律 6 |

**图标模型**：`AppBarIcon::{Symbol, Glyph, Bitmap}` 对应 UWP `SymbolIcon` / `FontIcon` /
`BitmapIcon`；`PathIcon` 由调用方先光栅化成 `Icon`，控件不解码 SVG（与 `MetroIconSlot` 同口径）。

**Reveal**：`with_reveal(true)` 照 R0 §9.2 `AppBarButtonRevealStyle`：
`TransparentReveal` / `HighlightListLowReveal` / `HighlightListMediumRevealListLow`。
默认关；边框光色近似登记 T94。

**事件**：`Click` / Enter / Space（`repeat=false`）发 `AppBarButtonClicked`；
可选 `AppBarShortcut` 只在控件持有焦点时匹配（元素树无全局快捷键路由）。

**测试**（8 个）：点击 + Enter + Space 三次激活；尺寸 68×56 / 折叠 68×40 与三条
containment 断言；标签排在图标下（y ≥ 32）；折叠只画图标；禁用忽略激活；加速键只在
Ctrl+S 精确匹配时触发（Shift 不同不触发）；Reveal 悬停发 `RevealFill` + `RevealBorder`、
默认关不发；无障碍名字取标签、空标签取 Symbol 名。

### 1.2 MetroAppBarToggleButton（`src/app_bar_toggle_button.rs`，443 行）

**真值**：`AppBarToggleButton_themeresources_v1.xaml`。尺寸 / 图标 / 标签与 §1.1 同型。

| 态 | 底 | 前景 |
|---|---|---|
| Normal / PointerOver / Pressed（未选） | 透明 / ListLow 10% / ListMedium 20% | `on_surface` |
| Checked | **强调色** | **BaseHigh（`on_surface`）** |
| CheckedPointerOver / CheckedPressed | 强调色 + ListLow / ListMedium | BaseHigh |
| CheckedDisabled | 强调色 × `disabled_opacity` | `on_surface` × `disabled_opacity` |

> 选中前景 **不是白**：v1 `AppBarToggleButtonForegroundChecked` 是
> `SystemControlHighlightAltBaseHighBrush`（暗白 / 亮黑），与 `MetroToggleButton` 的
> 「选中恒白」不同。选中底三态恒 Accent，交互只叠 `AccentOverlayBackground` 高光。

**三态**：`checked: Option<bool>` + `is_three_state`；`Toggle()` 按 UWP 语义循环。
动作 `AppBarToggleChanged { checked: Option<bool> }`；无障碍上报 `checked`。

**测试**（8 个）：两态点击循环；三态经不确定态循环；选中底强调色 + 前景 BaseHigh；
未选无强调色底；尺寸 68×56 / 68×40；禁用忽略激活；无障碍 checked；可选 Reveal 下选中底
仍是强调色且发 `RevealFill`。

### 1.3 MetroAppBarSeparator（`src/app_bar_separator.rs`，193 行）

**真值**：`AppBarSeparator_themeresources_v1.xaml`。

- 线宽 1（`AppBarSeparatorWidth`），边距左 16 / 上 12 / 右 15 / 下 12
  （`AppBarSeparatorMargin = 16,12,15,12`）；固有尺寸 32×40。
- 纵向 `Stretch`（`FullSize` 语义），线随宿主高度拉长，上下各让 12。
- 前景 `SystemControlForegroundBaseMediumLowBrush` = BaseMediumLow 40%；
  实现取 `on_surface × 0.4`，暗 `#66FFFFFF` / 亮 `#66000000`，与一手源同值。
- v1 `IsTabStop=False`：不占 Tab 位、无焦点、不进无障碍树、不发动作。

**测试**（5 个）：32×40；线矩形 `(16,12,1,h-24)` 与 40% 前景；禁用再乘
`disabled_opacity`；高对比取 `ButtonText`；装饰件不聚焦 / 无障碍为空 / 纵向撑满。

## 二、Gallery 三页

示例内容照 `microsoft/WinUI-Gallery` `winui2@820a8e9` 的
`WinUIGallery/ControlPages/{AppBarButton,AppBarToggleButton,AppBarSeparator}Page.xaml`
（经 GitHub API 只读取得，未引入任何文件）。

| 页 | 目录 id | 分类 | 示例数 | 源码标记 | 文件 |
|---|---|---|---:|---|---|
| AppBarButton | `app-bar-button` | Commanding | 5 | `app-bar-button-symbol` / `-bitmap` / `-font` / `-path` / `-shortcut` | `pages/app_bar_button.rs` |
| AppBarToggleButton | `app-bar-toggle-button` | Commanding | 4 | `app-bar-toggle-button-symbol` / `-bitmap` / `-font` / `-three-state` | `pages/app_bar_toggle_button.rs` |
| AppBarSeparator | `app-bar-separator` | Commanding | 1 | `app-bar-separator-buttons` | `pages/app_bar_separator.rs` |

- **AppBarButton 5 例**：符号 / 位图 / 字体 / 路径图标 + Ctrl+S 加速键，与 WinUI 页逐例对应。
  位图用本仓 `assets/icons/share.svg` 光栅化；路径图标把 WinUI 的
  `Data="F1 M 20,20L 24,10L 24,24L 5,24"` 写成内联 SVG 再光栅化，走同一 `Icon` 管线。
- **AppBarToggleButton 4 例**：同前三例 + 三态路径图标（`IsThreeState`），输出行显示
  「已选中 / 未选中 / 不确定」。
- **AppBarSeparator 1 例**：AttachCamera / Like / Dislike / Orientation 四个按钮 + 两条分隔线。
  **偏离**：WinUI 页把它们放进 `CommandBar.PrimaryCommands`；CommandBar 属 dn-1b，本卡用横向
  `Stack::row()` 放同样顺序的按钮与分隔线，几何等价。dn-1b 落地后可切回 CommandBar 容器。
- 目录：`app-bar-toggle-button` / `app-bar-separator` 为新增项（基准表有、真机 1.1.1.0 没有），
  均归 Commanding；`app-bar-button` 改接新页，旧 `migrated::app_bar_button` 与其
  `MetroIconButton` 导入已删除。
- 文案：新增 33 条（其中 1 条是改写的 `control-app-bar-button-summary`），只写源语言
  `zh-CN/gallery.ftl`（dg-1 约定：其余语言回退源语言）。
- 页面测试 8 个：三页各自的示例数（数 `MetroExpander` 源码块）+ 行为（四个图标例各写输出、
  Ctrl+S 输出、Toggle 两态 / 三态、Separator 点击写输出）；`catalog` 另加
  `dn1a_app_bar_pages_are_wired` 钉三页都在 Commanding 且 `page_fn` 已接。

## 三、文档与快照

- `docs/CONTROL_SPEC.md` 新增 **§65 AppBarButton**、**§66 AppBarToggleButton**、
  **§67 AppBarSeparator**（共 134 行：尺寸 / 状态表 / Reveal / 交互 / 无障碍）。
- `docs/CANON_VS_TEMPORARY.md` 新增 **T93**（AppBar 主题尺寸档 56 / 40 / 16 取自 v1 时代
  RS1 Reveal 字典，非 AppBar 自身；待 OS 字典复核）与 **T94**（AppBar 按钮 Reveal 边框光色
  用 `Transparent` 档近似 `TransparentRevealListLowBorder` / `HighlightTransparentRevealBorder`）。
- `docs/API_SURFACE.txt` 重生成：**+40 行**，只含三个控件的公开类型 / 字段 / 方法。

## 四、验收记录

全部在 `/home/rain/kt/dn-1a` 下按派工单原命令执行（workspace 全量测试与 clippy
按 12-08 口径**不跑**，由调度者合入时跑）：

| # | 命令 | 结果 |
|---|---|---|
| 1 | `cargo test -p kanesumi-controls --lib` | exit 0；**1246 passed / 0 failed / 1 ignored** |
| 2 | `cargo test -p kanesumi-gallery` | exit 0；lib **196 passed**；`behavior_controls` 18、`behavior_input` 17、`nav_hierarchy_snapshot` 1；main 0 |
| 3 | `cargo test -p kanesumi-element --test api_surface` | exit 0；**1 passed**（快照匹配） |

控件单测分布：AppBarButton 8、AppBarToggleButton 8、AppBarSeparator 5 = **21**。

## 五、快照清单

目录：`/home/rain/.local/state/kanesumi/dn-1a/`；逻辑 960×630、2×（物理 1920×1260）。

| 文件 | 字节 | 尺寸 | 颜色数（非空白断言） |
|---|---:|---|---:|
| `app-bar-button-dark-2x.png` | 205946 | 1920×1260 | 408 |
| `app-bar-button-light-2x.png` | 214459 | 1920×1260 | 423 |
| `app-bar-toggle-button-dark-2x.png` | 218636 | 1920×1260 | 415 |
| `app-bar-toggle-button-light-2x.png` | 227647 | 1920×1260 | 424 |
| `app-bar-separator-dark-2x.png` | 160306 | 1920×1260 | 413 |
| `app-bar-separator-light-2x.png` | 165449 | 1920×1260 | 427 |

生成命令：

```
KANESUMI_SNAPSHOT_DIR=~/.local/state/kanesumi/dn-1a \
KANESUMI_SNAPSHOT_THEMES=dark,light KANESUMI_SNAPSHOT_SCALES=2 \
KANESUMI_SNAPSHOT_PAGES=app-bar-button,app-bar-toggle-button,app-bar-separator \
KANESUMI_SNAPSHOT_SIZE=960x630 \
cargo run -q -p kanesumi-gallery --example offscreen_pages
```

## 六、未完成 / 不确定

- **没有读图做人眼确认**：只验证 PNG 尺寸、字节量与颜色数（400+ 色，非空白）；
  暗 / 亮两套的实际观感（图标是否清晰、标签换行、分隔线位置）需人眼或并排截图确认。
- **CommandBar 与 CommandBar 页未做**（dn-1b）：派工要求的「溢出挪移按宽度逐档转录」
  与「`IsOpen` 展开」行为测试**不属于本卡**，随 dn-1b。
- **AppBarSeparator 示例没有用 CommandBar 容器**：见 §二 的偏离说明；是等 dn-1b 的临时形态。
- **LabelPosition 只做 Bottom / Collapsed**：UWP 还有 `Right`；本卡任务书只要求
  「默认（图标上、标签下）/ 折叠」，未实现 Right。
- **键盘加速键只在控件持有焦点时匹配**：元素树 `KeyDown` 只投焦点节点，没有全局快捷键路由；
  宿主若要全局 Ctrl+S，需在 App 层分发。已写入 §65。
- **`AllowFocusOnInteraction=False` 未复刻**：元素树焦点 / 激活由框架统一，控件保持
  `focusable() = true`，否则 Tab / 加速键不可用。
- **T93 / T94 仍是临时值**：AppBar 主题尺寸档待 Win10 OS 字典复核；Reveal 边框光色待
  `reveal_style` 支持逐刷光色。
- **位图 / 路径图标按 32 px 预光栅化**：构造期固定，其他缩放下可能发虚（与
  `MetroIconButton::with_svg` 同限制）。
- **溢出区的勾选 glyph 未画**：v1 `OverflowCheckGlyph` 只在溢出菜单用，主命令区不画；
  dn-1b 若在溢出菜单展示 Toggle，需另接线。

## 七、范围外发现

- `main` 在本班次期间前进了 `dba9f18`（只改 `STATE_KANESUMI_2026-12-08.md` 与
  `PROMO_GALLERY_PLAN.md`，与本人改动无重叠）；本分支仍以派工指定的 `67243be` 为基点，
  未 rebase。
- `docs/CANON_VS_TEMPORARY.md` 原有**两个 T89**（HyperlinkButton 前景、Reveal 聚光灯），
  编号冲突是既有问题；本卡追加 T93 / T94，未改旧行。
- `reference/` 快照只在 Ether 工作区检出版内（`/home/rain/projects/Arcturius/Ether/shared/kanesumi/reference/`），
  本 worktree 没有；本次只读引用，未复制进仓。
- clippy 按派工不跑；dn-2 报告记录的基线是 161 条告警，本卡未复核。

## 下一步

合入后由 dn-1b 从新 main 起做 `MetroCommandBar` + CommandBar 页：复用本卡三个控件与
`MetroCommandBarFlyout` 的溢出逻辑，补「宽度逐档溢出挪移」「`IsOpen` 展开」测试，
并把 AppBarSeparator 示例切回真正的 CommandBar 容器。
