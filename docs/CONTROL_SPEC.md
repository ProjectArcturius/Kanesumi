# Kanesumi 控件行为规格（Metro / UWP 时代）

> 从 `ProjectArcturius/Ether` monorepo 的 `reference/` 参考快照提取（2026-08-10）。
> 目的：控件行为、尺寸、视觉状态、动画参数的**自足规格**——实现时以本文为准，无需再翻参考代码，可安全丢弃 `reference/`。
>
> 来源：
> - `microsoft-ui-xaml` **v2.8.7**（WinUI 2 最终版，Metro 时代）：`dev/CommonStyles/*_v1.xaml`（经典控件完整模板 + 视觉状态 + Storyboard）、`dev/{ProgressBar,ProgressRing,ComboBox}/`（C++ 实现）
> - `WinUI-Gallery` **winui2 分支**：`WinUIGallery/ControlPages/*Page.xaml(.cs)`（用法/交互）
> - 标注 **(OS)** 的 `SystemControl*` 资源为操作系统主题笔刷。**2026-09-22 起这些值已一手取到**：
>   见 `docs/UWP_PRIMARY_SOURCES.md`（Windows SDK 自带 OS 主题字典 + WinUI 2.x 源码字典的路径与取数命令）。
>   本文凡是与一手源冲突之处，均已就地标注并给出 `文件:行号`；未标注者仍是快照近似值。

## 通用规律（先读）

1. **颜色切换是硬切换**：Metro 时代控件状态色用 `DiscreteObjectKeyFrame KeyTime="0"`，**无颜色过渡动画**。除明确标注外，视觉状态变化一律瞬时。
2. **按压反馈 = 缩放+倾斜，不是位移**：`PointerDownThemeAnimation`/`PointerUpThemeAnimation`（OS 主题动画，写 `Projection` 与 `RenderTransform`）。官方文档三处确证桌面语义是「**轻微缩小（shrink）+ 倾斜（tilt）**」，绕 Y 轴倾斜是 **Phone 分支**；时长与幅度 OS 预置、**XAML 里读不到**（一手源 A+A′ 共 64/195 个 Pointer 动画标签全部只有 `TargetName`，带 `Duration`/像素属性的 0 个）。
   ⚠ **本文旧写「Y 向微下沉/复位 ~100ms」在任何 Microsoft 源里都不存在**，属推断；Kanesumi 若继续用「下沉」需登记为自定（见 `CANON_VS_TEMPORARY.md` T19）。
3. **禁用态可辨识度靠前景降透明度**（前景 40%，即 `disabled_opacity = 0.4` 语义；我们取 0.38）。
   ⚠ 一手源更正：OS UWP **没有**通用控件禁用不透明度这一档（`SystemControlDisabledBaseMediumLowBrush` 等是纯字面转发、不带 Opacity），唯一明写的是列表行 `ListViewItemDisabledThemeOpacity` = **0.55**（`themeresources.xaml` L1772）。故 0.38 属 Kanesumi 取值。
4. **无 Focused 视觉状态**：焦点用系统焦点视觉（外框，Margin -3），与控制状态机解耦。Kanesumi 可自绘焦点环（`indication.focus_stroke`），但它是**自适应增强**，非 Metro 状态。
5. **悬停/按压在列表类控件用中性高亮**，不用强调色；**只有选中态用强调色**。
6. 动画时长对 Kanesumi 预设的修正见 §9。

---

## 1 · Button（MetroButton）

| 项 | 值 |
|---|---|
| 模板 | 单个 `ContentPresenter`（背景/边框/内容一体），无包裹 Grid |
| Padding | `8,5,8,5`（RS1 值；§6 把 RS3+ 的 6 下边距收回 5） |
| 高度 | **单行控件统一 32**（`sizes::CONTROL_HEIGHT`；参 Ether `DECISIONS_2026-12-04` §6） |
| BorderThickness | 1（但四态边框全 Transparent → 视觉无边框，只占位） |
| CornerRadius | 2px（`ControlCornerRadius`，参考值）—— **Kanesumi 定夺：默认 `Square`（直角）**。4× MSAA 保证直角边缘质量；`Capsule` 仅限结构性胶囊（Switch/进度条）。参 geometry.rs `CornerRadius` |
| FontSize / Weight | 14 / Normal |
| 无 MinWidth/MinHeight | 尺寸 = 内容 + Padding；最小可点区域靠宿主约束 |
| 激活键 | Space / Enter |
| 内容 | **任意元素**（`Button.Content`）：按钮节点下有子节点时，子节点即内容，标签不再绘制；`label` 转为无障碍名字（`AutomationProperties.Name` 的角色）。内容按 Padding 内矩形排布，命中与点击由事件冒泡回到按钮（2026-11-06 实装，参 `docs/DEV_GUIDE.md` §2.6） |

### 视觉状态（CommonStates，全部瞬时）

| 状态 | 背景 | 前景 | 动画 |
|---|---|---|---|
| Normal | 20% 白（BaseLow） | 不透明基色 | PointerUp |
| PointerOver | **10% 白独立笔刷**（比常态更淡的一层） | 不透明基色 | PointerUp |
| Pressed | **40% 白** | 不透明基色 | PointerDown（Y 下沉） |
| Disabled | 同 Normal | 前景 40% | — |

> Kanesumi 实现注：Ether 为深色空间桌面，底色用 `colors.surface` 不透明（而非半透明白叠层）；悬停/按压用 tint 叠加表达明暗。**tint 强度取 UWP 一手字典**：hover = `SystemListLowColor` **0.10**、press = `SystemListMediumColor` **0.20**（`themeresources.xaml` L228/L229 暗、L4144/L4145 亮；本文旧写 press 0.22 无出处，见 `UWP_PRIMARY_SOURCES.md` §Ⅱ）。

### Accent 按钮

| 项 | 值 |
|---|---|
| 背景三态 | 强调色 → 提亮一档（PointerOver）→ 压暗一档（Pressed）；禁用 = 灰 |
| 前景 | **恒白**（含三态），禁用时 40% |
| 色档派生 | 强调色 Light1/Dark1 为 OS 运行时派生，无固定 hex → Kanesumi 需"提亮/压暗"函数或留 token |

### 焦点
- 系统焦点视觉，`FocusVisualMargin = -3`（框在控件外 3px）。Kanesumi 自绘焦点环用 `indication.focus_stroke`，宽 1。

---

## 2 · IconButton（AppBarButton 参考）

| 项 | 值 |
|---|---|
| 按钮尺寸 | **68 宽 × 56 最小高**（`AppBarThemeMinHeight`） |
| 图标区 | 16px（Viewbox），Margin `0,12,0,4`；标签 FontSize 12，Margin `2,0,2,8` |
| 常态背景 | **Transparent**（无常驻底） |
| PointerOver 背景 | 白 10%（`HighlightListLow`）；Pressed 白 20%（`HighlightListMedium`） |
| 前景 | PointerOver 与 Pressed **同色**（不像 Button 区分） |
| 焦点 | `AllowFocusOnInteraction = False`（点击不夺焦点） |
| 标签塌缩 | Compact 态隐藏标签（`ApplicationViewStates`）——纯图标模式用 |
| 紧凑尺寸 | `IconButtonSize::Compact`：纯图标 **32×32** / 带标签 **40×40**（UWP 紧凑模式确切值未取到，**临时项 T24**）；默认 `Normal` 不变 |

---

## 3 · Switch（ToggleSwitch 参考）

> 数据源：`microsoft-ui-xaml/dev/CommonStyles/ToggleSwitch_themeresources_v1.xaml`
> （winui2/main 分支 = Metro/Lumia 时代规格）。真机对照：Lumia 950 显示器设置界面
> （`wp_ss_20250619_0002.png`，A1 重做参考图）。

### 结构 & 布局

```
┌ Header（可选，body 字号）
│
├──────────────────┐          ← Track 行（含 State text）
│  ⚪──────────────│  On/Off  ← 轨道 40×20 + 右侧 12px + 状态文本
└──────────────────┘
```

- **控件形状 = `SwitchShape { Capsule, Square }`**（Kanesumi 扩展）
- Capsule = UWP/Lumia 复刻本轮做的形态；Square = WP7 直角变体（占位，待完善）

### 尺寸（Capsule）

| 项 | 值 | 来源 |
|---|---|---|
| 控件 MinWidth | 154 | `ToggleSwitchThemeMinWidth` |
| 轨道 | **40 × 20**，全圆角胶囊 | `OuterBorder Width="40" Height="20"` |
| Knob（Ellipse） | **10 × 10** 圆 | `SwitchKnobOn Width="10" Height="10"` |
| Knob 上下留白 | **5px**（对称）= (20−10)/2 | `SwitchKnobBounds` 20×20 承载 10 knob |
| Knob 左右留白 | **5px**（对称） | 同上 |
| Knob 行程 | **20px** = 40 − 5 − 5 − 10 | 由上派生 |
| Track 右→State text | **12px** gap | `ColumnDefinition Width="12" MaxWidth="12"` |
| Header → Track 间距 | 8px（body.line_height + 8） | 排版一致 |
| Track 描边 | **2px**（OFF 态） | Kanesumi 修：v1 用 1px 在 HiDPI 亚像素消失，参 V10 同理 |

### 视觉状态

| 状态 | 轨道 fill | 轨道 stroke | Knob |
|---|---|---|---|
| Off Normal | Transparent | `on_surface_variant` 2px | 白 |
| Off Hovered | Transparent | `on_surface` 2px（加深） | 白 |
| Off Pressed | `on_surface_variant` 实心 | none | 白 |
| On Normal | **强调色**实心 | none | 白 |
| On Hovered | 强调色 lerp 白 15% | none | 白 |
| On Pressed | 强调色 lerp `on_surface_variant` 55%（dim 灰调，Lumia 观感） | none | 白 |
| Disabled | 上述任一 × `disabled_opacity` | 同上 × alpha | 白 × alpha |

> Kanesumi 决策：Pressed 灰调只在**真拖动**（moved=true）时呈现，避免点动闪灰。

### 交互（Kanesumi 扩展 A1）

- **点动**：press → release，位移 <4px → toggle
- **拖动**：press → drag_to（位移 ≥4px 触发）→ release：按 knob 中心过半判 on/off
- **取消**：press 后指针移出轨道再 release → `cancel()`，knob 回原位不 commit
- 命中区 = 整个 Track 矩形（不限于 Knob 圆内），方便触摸/鼠标

### 动画
- **切换滑动 = 150ms Cubic EaseOut**（`RepositionThemeAnimation`，行程 20px）
- 拖动过程中动画暂停（knob 由指针 `jump_to` 直接决定），release 后恢复 set_target 滑动
- 轨道/Knob 换色**瞬时**（无 crossfade）
- v1 模板无拖拽放大（Win8.1 遗产已删）

> Kanesumi 修正：`DURATION_TOGGLE_FLIP` 原 0.22s **改为 0.15s**（§9）。

---

## 4 · ProgressBar

### 尺寸
- MinHeight **4**（v1）/ 经典 3（Track 1）；CornerRadius 1.5（经典）/ 0（v1）
- 无默认宽，由宿主定（Gallery 用 Width=130）

### 确定模式
- 指示条宽 = `(value−min)/(max−min) × (宽 − padding)`
- 值变化 → `RepositionThemeAnimation FromHorizontalOffset=IndicatorLengthDelta` → **150ms 滑动**（两源均未给该时长，属沿用）
- Paused：条色换灰 + Opacity → **暗 0.6 / 亮 1.0**（`ProgressBarIndicatorPauseOpacity`，一手源 `themeresources.xaml` L71 / L2798；0.25s 过渡）；恢复 0.25s
- Error：**一手源更正 —— UWP 不换色，只把指示条 `Opacity` 归零**（`generic.xaml` L12228-12235；`SystemControlErrorTextForegroundBrush` 在 ProgressBar 模板里零引用），过渡 0.25s。
  Kanesumi 保留「错误色指示条」（桌面进度条上「消失」比「变色」更不可读），属**有意偏离**，取值见 `StatusColors::error_fill`

### 不确定模式（两套权威，须二选一）
- **WinUI 2.8.6**：**2.0s** 循环 + `KeySpline="0.4, 0.0, 0.6, 1.0"`（`Themes\Generic.xaml` L3231-3241）——**与本库现用一致**
- **UWP OS 26100**：**3.917s** 整体位移 + 五个圆点 E1–E5（`generic.xaml` L12117-12156），同 0.4/0/0.6/1 曲线
- 两波脉冲：Indicator1 宽 40%、起点 −100%、0→1.5s 滑到 +300%、2s 保持；Indicator2 宽 60%、起点 −150%、0.75s 保持、0.75→2.0s 滑到 +166%；相位差 **0.75s**（Kanesumi 现用近似）

---

## 5 · ProgressRing

### 尺寸
- 默认 **32×32**，Min 16；StrokeThickness 4；`Maximum=100`

### 不确定模式
- **UWP OS 一手值**（`generic.xaml` L12406-12506）：周期 **3.47s**；`E1R` 角度 **−110° → 585°**（净 **+695°**，不是 900°）；**6 点 stagger 0.167s**；关键帧 0 / 0.433 / 1.2 / 1.617 / 2.017 / 2.783 / 3.217s；非对称 KeySpline 串（`0.13,0.21,0.1,0.7` / `0.02,0.33,0.38,0.77` / `0.57,0.17,0.95,0.75` / `0,0.19,0.07,0.72` / `0,0,0.95,0.37`）；**无 `TrimStart/TrimEnd`**
- **WinUI 2.8.6**：改用 Lottie（`AnimatedVisualPlayer`，`Themes\Generic.xaml` L3313-3347），XAML 内**无任何时长**
- ⚠ 本文旧写「同一份快照里的 c_durationTicks = 2.0s / 0→900° / 双段 bezier (0.167,0.167,0.833,0.833)」：该快照已丢弃，且 UWP 一手源与之不符；另外 `0.167` 在 UWP 里是**时间（stagger 步长）**，被误当成了贝塞尔控制点。本库现用 2.0s/900° 须二选一后重定（登记 `CANON_VS_TEMPORARY.md` T20）
- 弧形态（Kanesumi 自定，需保留说明）：前 1s `TrimEnd 0→0.5`、后 1s `TrimStart 0→0.5` —— 「半圆弧 + 旋转」呼吸
- 线帽 round

### 确定模式
- 弧角度 = value% **线性映射**（TrimEnd），值回退时**瞬跳不播反向动画**

---

## 6 · TabRow（Pivot 参考）

### 结构尺寸

| 项 | 值 |
|---|---|
| Header 高 | **48** |
| Header Padding | `12,0,12,0` |
| 头字 FontSize / Weight / 字距 | **24 / Light / −2.5%**（CharacterSpacing −25；§112 标题类 Light，UWP 一手值 SemiLight） |
| 内容 Margin | `12,0,12,0` |

### 选中指示器（SelectedPipe）
- 每个 Header 底部独立 `Rectangle`，**不是共享滑动元素**：高 **2**、贴底 Margin `0,0,0,2`、Fill = **强调色**、宽 = 头文字宽
- 切换 = 各 Header `Visibility` 瞬时切换（无管道滑动 Storyboard）
- 「滑动指示器」观感来自整条 Header 面板平移（`PivotPanel` OS 代码，快照无源）

### 视觉状态（头文本色）
| 状态 | 色 |
|---|---|
| Selected | 不透明基色（最深，`#FFFFFFFF` dark） |
| Unselected | 中性 52%（`#66FFFFFF` dark = 40% 白） |
| 无头背景高亮 | 选中只靠文字色 + 管道 |

### 动画
- `Unselected → UnselectedLocked`：**0.33s**，头滑出 **+40px** + 淡出（`PivotHeaderItemLockedTranslation`）——非选中头滑出签名动效
- Selected 切换瞬时

### 溢出与滚动（2026-10-01 补）
- 页签条总宽 > 可用宽时**横向滚动**：滚轮（优先 `dx`，仅 `dy` 时横移）/ 拖动页签条（拖动阈值 4px，拖动结束不当作点击选中）。
- **选中页签自动滚入可见**（右缘越界右对齐；单个页签比视口宽时退化为左对齐）。
- 左右边缘出现翻页键 `‹ ›`（**40×40，仅溢出时**）；点按翻一页（页签条宽）。到端一侧淡出为
  `MetroIndication.base_medium_low`。
- 页签绘制裁到页签条区（翻页键下不画页签）；翻页键区不命中页签。实现参 `kanesumi-controls/src/tab_row.rs`。

### compact 样式（2026-10-01 补）
- 调用方 `MetroTabRow::with_compact(true)` 选择：标题 **15px / Normal**（Win10 设置二级页签观感），
  默认展开态 24 / Light / −2.5%（§112）。

---

## 7 · List（ListView/ListViewItem 参考）

### 列表项

| 项 | 值 |
|---|---|
| Padding | `12,0,12,0` |
| MinHeight | **40**；MinWidth 88 |
| 禁用 | 整行 Opacity **0.55** |
| 选中描边（多选用） | 4（`ListViewItemSelectedBorderThemeThickness`） |

### 选中/悬停视觉（单选）

| 状态 | 底 | 一手源（2026-09-22 实测） |
|---|---|---|
| 默认 | Transparent | `ListViewItemBackground` = Transparent（`themeresources.xaml` L1782） |
| PointerOver | **中性高亮 `HighlightListLow` = 白 10%（暗）/ 黑 10%（亮）** | `ListViewItemBackgroundPointerOver` → `SystemControlHighlightListLowBrush` → `SystemListLowColor` `#19FFFFFF`/`#19000000`（L1783→L307→L228/L4144） |
| Pressed | 中性高亮 Medium = **20%** | `ListViewItemBackgroundPressed` → `HighlightListMediumBrush`（L1784） |
| **Selected** | **强调色 60%（暗）/ 40%（亮）**（`HighlightListAccentLow`） | `ListViewItemBackgroundSelected`（L1785→L304/L4220） |
| SelectedPointerOver | 强调色 80%（暗）/ 60%（亮）；SelectedPressed 90%/70% | `…AccentMediumBrush` / `…AccentHighBrush`（L1786 / L4221/L303） |

> **2026-09-22 更正（一手源）**：本表原写「PointerOver ≈30% 白」与「Selected = 强调色 75%」，
> 两者都被推翻。30% 的真出处是一个**定义了却从未被任何样式引用**的 Win8 遗留键
> `ListViewItemPointerOverBackgroundThemeBrush` = `#4DFFFFFF`（`generic.xaml` L1912）；
> 75% 在一手源里不存在 —— ListLow/ListAccentLow 的真值是 10% 与 0.6。详见
> `docs/UWP_PRIMARY_SOURCES.md` §Ⅱ。
> Kanesumi 取值现与 UWP 一致（暗 0.6），故「调低一档」的旧说明作废；亮色 0.4 由
> `MetroColors::selection_tint` 按方案给。

### 列表行为（虚拟化 / 键盘 / 选择 / 滚动）

行为核心在 `kanesumi-controls/src/list_view.rs`（纯状态与几何），控件仍是 `MetroList`。

| 项 | 语义 | 来源 |
|---|---|---|
| 虚拟化窗口 | 可见行 + 每侧 overscan **2 行**（总预算 4）；1000 行 / 视口 300 / 行高 40 实测单帧量测 **10 行**（顶端只多出下方 2 行） | 本仓 `list_view.rs` 验收用例 |
| ↑↓ / Home / End | 移动焦点行（lead），夹在首末项，最小滚动使其可见（`bring_into_view`） | INTERACTION_CANON §Ⅳ / §Ⅴ |
| PageUp / PageDown | 步长 = 视口高 − 一行 | INTERACTION_CANON §Ⅴ |
| type-ahead | 连续字符在 1000 ms 窗口内串成一个前缀（小写前缀匹配，从 lead 的下一项起回绕） | 临时值 **T27**（正典未规定） |
| 单击 / Ctrl+点 / Shift+点 | 单选 + 设锚点 / 切换单项并把锚点移到点击项 / 从锚点连选 | INTERACTION_CANON §Ⅶ |
| 悬停 vs 选中 | 悬停 = 中性 10%（`hover_tint`）；选中 = `selection_tint`；两者**并存**时先画选中底再叠悬停底（UWP `PointerOverSelected`） | 本文件 §7 视觉表 |
| 滚轮 | 一格 = 3 行 × 16 = **48 px**；到端不消费，滚动链冒泡给外层容器 | INTERACTION_CANON §Ⅴ |
| 内容变化锚定 | 换行数据时记下视口首行的标签并把它放回原处；锚行被删则夹到末尾（不空白、不回弹） | 本仓 `ScrollAnchor` |

> 行的稳定身份：`rows: Vec<String>` 没有 id，锚定只能按行标签就近匹配（重名取最接近旧索引的一处）。
> 需要「重排后同一项不跳」的调用方，应等列表行模型带稳定键（`ItemsRepeater` 的 `ItemFactory::key` 已有）。

### 元素树 ListView / GridView + ItemTemplate（2026-12-04，de-a5）

`kanesumi-controls/src/list_view_control.rs`：数据条数 + 模板闭包 → 项壳 + 模板子树的虚拟化列表。
模板通过 `ItemBuilder::push` / `push_with` / `push_into` 只描述「一项里放什么」；行高、内边距、
悬停 / 选中底、键盘导航、虚拟化与滚动全由控件负责。

| 项 | ListViewItem | GridViewItem |
|---|---|---|
| Padding | `12,0,12,0` | 0 |
| Margin | 0 | `0,0,4,4` |
| 内容对齐（横 / 竖） | Left / Center | Center / Center |
| MinWidth / MinHeight | 88 / 40 | — / 44 |
| 选中边框厚 | 4（`LIST_ITEM_SELECTED_BAR`，左侧强调条） | 同左 |
| 项高 | `with_item_height(h)`，默认 40、下限 40 | `GridView::new(count, cell, template)` 的 cell 高；运行时可 `set_cell_size(Size)` |
| 流体项宽 | — | `GridView::with_fluid(true)`：列数仍按 `cell.width` 当最小宽，每列外框改成「可用宽 − 间距」均分；模板用 `ItemBuilder::cell()` 取实际内容宽（Gallery 窄档 558×120 拉满）。`set_fluid(bool)` 随宽度档切 |
| 项壳底色 | `with_item_fill(Option<Color>)`，默认 `None`（透明） | 同左（转发 `ListView::with_item_fill`） |

- **项壳底色**（2026-12-07，dg-9）：项壳在 `paint` 里先画底色、再叠悬停 / 选中底，模板子树
  后画。卡片类模板（Gallery 目录卡）需要实心底**又**不能盖掉悬停反馈，所以底色由项壳持有
  （`ListView::with_item_fill` / `GridView::with_item_fill`），模板自己保持透明。若模板自画
  实心底，悬停 / 按下 / 选中底会被整块遮住 —— 这是 dg-9 卡片的实测顺序。

- **虚拟化**：只实现视口 + 上下各 2 行（`LIST_OVERSCAN_ROWS`）。1000 行 / 视口 400 / 行高 40
  实测实现 **12 项**（可见 10 + 下方 2），模板调用 12 次；滚动 200 px 后只给新进入的 5 项
  再调用模板。
- **不支持变高行**：`ItemsRepeater` / 本控件都按定高排布；`with_item_height` 是唯一入口。
  模板内容高于行高时按行高居中并裁剪（不撑行）。
- **滚动条让位**：`MetroScrollView` 与 ListView / GridView 在滚动条可见时，把内容区右缘收到
  `轨道宽 8 + 间距 4 = 12` 的左侧；滚动条仍只画细拇指（视觉值不改）。项内容右缘因此恒在
  拇指左侧。Gallery 的页面滚动器改用 `MetroScrollView::with_overlay_scrollbar(true)`：
  页面右侧内边距 24 / 14 足够容纳拇指，通栏横幅与窄档流体卡片贴窗口右缘；GridView
  自身的滚动条仍按本条让位。
- **选择**：`SelectionMode::{None, Single, Multiple}`，默认 Single；点击 / 空格 / 回车选中，
  ↑↓ / Home / End / PageUp / PageDown 移动焦点，Enter / 点击发 `ListItemInvoked(index)`，
  选中变化发既有 `ListSelectionChanged(index)`。
- **无障碍**：列表报 `List` 角色，项壳报 `ListItem` 角色（名字为「第 N 项」）；模板内容的
  文字没有稳定反查通道，未合成逐项名称。

### 多选（备） | 网格（备）
- 多选：左侧 20×20、2px 边框勾选框，出现动画 X 位移 0↔−32，**0.333s**，spline `0.1,0.9,0.2,1`
- 网格：右上 34×34 对勾角标
- 禁用：整行 `ListViewItemDisabledThemeOpacity` = **0.55**（`themeresources.xaml` L1772；
  注意 OS UWP **没有**通用控件禁用不透明度，只有这一条是明写的）

---

## 8 · SelectorFlyout / DropdownMenu（ComboBox / MenuFlyout 参考）

### ComboBox 触发器（SelectorFlyout）

| 项 | 值 |
|---|---|
| MinHeight 32 / MinWidth 64；Padding `12,5,0,7` | |
| 箭头区 | 右列固定 **32px**，glyph `E70D`（ChevronDown）FontSize 12，Margin `0,0,10,0` |
| 状态色 | Normal=`AltMediumLow`；PointerOver=`PageBackgroundAltMedium`；Pressed=`ListMedium`；Disabled=`BaseLow`（均瞬时） |
| 聚焦 | **强调色 AccentLow 衬底（暗 0.6 / 亮 0.4）、边框全透明** |

> **2026-09-22 更正（一手源）**：原写「聚焦 强调色低透明衬底（`HighlightListAccentLow`）+ 边框」，
> 现已取到三段转发：模板 `HighlightBackground` 的 Background = `ComboBoxBackgroundUnfocused`
> → `SystemControlHighlightListAccentLowBrush`（accent 0.6/0.4，L666→L304/L4220），
> 平时 Opacity 0、**聚焦动画抬到 1**（`generic.xaml` L10381-10385 + L10237）；
> 同态边框 `ComboBoxBackgroundBorderBrushFocused` = **Transparent**（L667）。
> 即：**只加衬底、不加边框**；本库原先的「24% 衬底 + 1px 边框」思路对、强度错、边框多。

### 下拉面板

| 项 | 值 |
|---|---|
| MaxDropDownHeight | **504**；最多 15 项、单侧最多 7 项 |
| 面板 MinWidth | 80（触控 240） |
| 底色 | Metro 时代纯色（`BackgroundChromeMediumLow`），Win10 后期 Acrylic |
| 边框 | 1px；项 Padding 鼠标 `11,5,11,7` / 触控 `11,11,11,13` |
| 项选中 | Selected=`ListAccentLow`（强调色 **0.6 暗 / 0.4 亮**）；SelectedPointerOver=`ListAccentMedium`（0.8/0.6）；SelectedPressed=`ListAccentHigh`（0.9/0.7） |
| 面板动画 | 遮罩淡入 **0.383s**、淡出 **0.216s**（spline `0.1,0.9,0.2,1`，一手源 `generic.xaml` L10166-10177 ✅ 与实现逐字吻合）；面板开合**唯一显式权威**：`CommandBarFlyoutCommandBar` 开 **300ms** / 关 **150ms**（L22093-22118）——`FlyoutPresenter`/`MenuFlyoutPresenter` 模板零 Storyboard，无自身时长 |
| 方向自适应 | `ComboBoxHelper` 判据：弹出容器相对触发器的 `Top > 0` 即向下展开 |

### MenuFlyout（DropdownMenu）

| 项 | 值 |
|---|---|
| 项 Padding | `11,9,11,10`（14px 字 → 项高 ≈32）；紧凑 `11,4,11,7` |
| Presenter | MinHeight 32、Padding 0、1px 边框、Metro 时代纯色底（后期 Acrylic） |
| 图标区 | 16×16；有图标/勾选时占位 28px（双占位 56px） |
| 分隔线 | **高 1**、左右留白 12、色 `BaseMediumLow`（遗留纯值 #FF7A7A7A） |
| 状态色 | PointerOver = 中性高亮（暗 #FF212121 / 亮 #FFE5E5E5）；Pressed = 中（暗 #FFFFFFFF / 亮 #FF000000）；**瞬时** |
| 弹出动画 | `PopupThemeAnimation`（OS，~200ms 位移+淡入 ease-out；**未在快照**，用 `sheet_appear`/`sheet_dismiss` 对齐） |
| 面板高度上限 | **504**（`MENU_MAX_HEIGHT`；**推断值** —— 模板里没有 `MaxHeight`，取自同族 ComboBox 的 `MaxDropDownHeight`，登记 `CANON_VS_TEMPORARY` T26）。超过封顶后内容**内部滚动**，右侧 3pt 胶囊滚动指示（2026-11-06） |
| 滚动 | 滚轮 / 触控板（指针在面板内或菜单有焦点时生效）、↑↓ 与 Home/End 自动把选项滚进视口、**拖拽右侧指示条**（命中区左扩 8pt；拖动期不改悬停项、松手不激活下面的项）；偏移夹在 `[0, 内容高 − 面板高]`，面板变矮或项变少时自动夹回 |
| 子菜单间距 | `submenu_gap`（下拉默认 **2**，右键菜单为 **0**；0 表示面板贴边） |
| 禁用项（`MenuFlyoutItem.IsEnabled=false`） | 文字与图标按 `MetroIndication::disabled_opacity`（0.38）降透明度；**不出现悬停底**；点击/回车无动作且菜单不关；键盘 ↑↓ / Home / End 跳过（2026-11-06 实装） |
| 勾选列 | 菜单存在可勾选项（`checked` 或 `radio_group`）时，左缘固定留 **16pt 勾选列**，勾用自绘折线（非字体字形），标签起点不随勾选变化（2026-11-06 实装；旧做法是标签拼「✓」前缀，勾行文字右移一格） |

> **键盘契约（本期）**：↑/↓ 在可用项间循环（跨分隔线、跳过禁用）；Home / End 跳首 / 末个可用项；
> → 展开子菜单并在子菜单内预选首个可用项；← 收起子菜单；Enter / Space 激活（子菜单父项 = 展开）；
> Esc 由框架关闭弹层并把焦点交还锚点。参 `docs/research/2026-11-06_menu_feel.md`。

---

## 9 · Dialog（ContentDialog 参考）

### 尺寸与布局

| 项 | 值 |
|---|---|
| Min/Max 宽 | **320 / 548**；Min/Max 高 **184 / 756** |
| Padding | `24,18,24,24`；TitleMargin 下 12；CommandSpace 上 24 |
| Title | FontSize 20 / Normal，MaxLines 2，MaxHeight 56 |
| 按钮 | 高 **32**、Min 宽 **130** / Max 202 |
| 按钮区 | 四列网格 `Stretch \| 0.5* \| 0.5* \| Stretch`：Primary / Secondary / Close |
| 背景 | Metro 时代纯色 chrome（`BackgroundChromeMediumLow`）；边框 `BaseLow` 1px |

### 内容槽与按钮（2026-11-06）

- **内容 = 任意元素**（`ContentDialog.Content`）：对话框节点下有子节点时，子节点占据**内容区**
  （标题之下、按钮行之上的矩形，`MetroDialog::content_area`），文本正文不再绘制；
  盒体高度按内容自适应并夹在 **184..756**（无子节点时沿用固定 240 的纯文本对话框）。
  内容区矩形由文本与子树共用同一个函数 —— 两种对话框的正文起点不得差几像素。
- **按钮布局只有一处实现**（`button_layout`）：渲染、命中、无障碍三处共用，从右往左紧挨着排，
  只有已配置的按钮占位（缺 Secondary 时 Close 与 Primary 相邻）。
- **键盘**：打开即把「当前按钮」预置为默认按钮；← / → 在**已配置**按钮间循环（视觉顺序 Primary → Secondary → Close，未配置的槽位不占位）；Enter / Space 激活当前按钮；Esc 仍关闭。当前按钮画焦点环（画在按钮之后，否则被底色盖住），并作为 `AccessItem.focused` 报给读屏（2026-11-06）。
- **无障碍**：三个按钮报成 `Button` 合成项（默认按钮名字后缀「（默认）」）；按钮仍是控件自绘、
  不是框架节点，所以 Tab 走到不了它们（做成真节点要动焦点陷阱与 Enter 语义，另开卡）。

### 遮罩（scrim）
- 整个 `LayoutRoot`（含遮罩）背景 = `SystemControlPageBackgroundMediumAltMediumBrush`（OS）
- 经典遗留：`ContentDialogDimmingThemeBrush` = **#99FFFFFF**（白 60% 遮罩）→ 无 Acrylic 时用它
- 无遮罩变体：`DialogShowingWithoutSmokeLayer` 状态 → 背景 null

### 动画（`DialogShowingStates`）

| 轨道 | 入场 | 退场 |
|---|---|---|
| Opacity（整根含遮罩） | 0→1，**0.167s 线性** | 1→0，**0.083s 线性** |
| Scale（对话框本体） | 1.05→1.0，**0.5s** spline `0.1,0.9,0.2,1` | 1.0→1.05，0.5s 同曲线 |

> 退场 opacity 先行熄灭（83ms），缩放随后。遮罩与盒体分别渲染。

### 交互
- **Esc = 轻解除**（走 hide 轨道）；**点击遮罩不关闭**（ContentDialog 不可点外解除）
- 默认按钮（Primary）用 `AccentButtonStyle`（Enter 触发）；按钮顺序 Primary → Secondary → Close（Close 恒最右）
- 按钮可见性由 `ButtonsVisibilityStates` 重组（AllVisible / NoneVisible / 各组合）

---

## 10 · 动画参数汇总表（vs Kanesumi 预设）

> 本表是 2026-08-10 的**迁移对照表**（「参考时长 → 预设改动」），「结论」列是当时的待办。
> 2026-09-22 一手源复核后，其中两行已再次变动，已在行内标注；**当前权威值以
> `kanesumi-anim/src/presets.rs` 的文档注释与 `docs/UWP_PRIMARY_SOURCES.md` §Ⅲ.5 为准。**

| 用途 | 参考时长 | 缓动 | Kanesumi 预设 | 结论 |
|---|---|---|---|---|
| 标准过渡 | 0.25s | Cubic EaseOut | `METRO_STANDARD_DURATION` | ✅ 一致 |
| 快速切换 | **0.167s** | FastOutSlowIn | `quick_switch` 0.167 | ✅ 已对齐（注意：该键属 **WinUI**，非 UWP） |
| Switch 滑动 | **0.15s** | Cubic EaseOut | `toggle_flip` 0.15 | ✅ 已改（UWP 模板里 knob 位移走无参 `RepositionThemeAnimation`，时长 OS 预置；0.15 取自 RepositionThemeAnimation 惯例） |
| 面板入场 | 0.30s | Cubic EaseOut | `sheet_appear` 0.30 | ✅ 且与一手源逐字吻合（CommandBarFlyout 开 300ms） |
| 面板收起 | ~~0.26s~~ → **0.15s** | ~~Quadratic~~ → `0.7,0 1,0.5` 族 | `sheet_dismiss` **0.15** | ⚠ 2026-09-22 更正：0.26 无出处；一手源 ClosingStoryboard = 150ms（`generic.xaml` L22110-22118） |
| 下拉遮罩入/出 | 0.383 / 0.216 | spline(0.1,0.9,0.2,1) | `overlay_open/close` | ✅ 已实现（一手源逐字吻合，L10166-10177） |
| Dialog 缩放 | 0.5s | spline(0.1,0.9,0.2,1) | `dialog_enter` | ✅ 已实现 |
| Dialog 淡入/淡出 | 0.167 / 0.083 线性 | Linear | 已实现 | ✅ |
| ProgressBar/Ring 不确定循环 | **2.0s** | ease-in-out | `DURATION_INDETERMINATE` 2.0 | ⚠ 与 WinUI 2.8.6 一致、与 UWP OS（3.917s / Ring 3.47s）冲突 → 待二选一（`ROADMAP.md` M6-5、T18） |
| 颜色过渡 | 状态色多为瞬时或 ≤0.25s | — | `color_transition` 0.30 | ⚠️ 状态色勿套 0.30 |

### 已实施的预设修正（2026-08-10）
1. `DURATION_TOGGLE_FLIP`: 0.22 → **0.15**
2. `DURATION_QUICK_SWITCH`: 0.18 → **0.167**
3. 新增：`DURATION_INDETERMINATE = 2.0`、`DURATION_OVERLAY_OPEN = 0.383`、`DURATION_OVERLAY_CLOSE = 0.216`、`DURATION_DIALOG_ENTER = 0.5`、`DURATION_DIALOG_FADE_IN = 0.167`、`DURATION_DIALOG_FADE_OUT = 0.083`
4. `MetroIndication`：hover_tint 0.04 → **0.10**，press_tint 0.10 → **0.22**
5. `MetroList`：selected alpha 0.15 → **0.60**，`padding_x` 16 → **12**，行高下限 **40**

## 11 · 未在快照中（勿再翻代码）

### 11.1 权威来源已改：查 SDK，不查开源仓

早先这一节写「后续可从 Win10 SDK `Common_themeresources` 核对一次固化」——
**这件事已经做了（2026-09-19）**，并确认了权威来源的准确位置：

```
C:\Program Files (x86)\Windows Kits\10\DesignTime\CommonConfiguration\
  Neutral\UAP\<SDK 版本>\Generic\
    generic.xaml           控件模板
    themeresources.xaml    ← 主题资源**定义**（色值、时长、尺寸）
```

**关键认识**：`microsoft-ui-xaml` 的 `Generic.xaml` 只**引用**这些资源
（`{ThemeResource …}`），**定义不在开源仓里**。所以「未在快照中」的那些项
永远不可能靠读 `microsoft-ui-xaml` 补全 —— 必须读 SDK 这份。

已取到的动画时长见 `ANIMATION_SPEC.md §Ⅴ`（12 个键，含具体值）。
`SystemControl*` 笔刷的深/浅/高对比三态色值同理，可在同文件读出。

### 11.2 构建期边界：WinUI 2 新增控件 vs 系统控件

**这条是动手做 UWP 实现时才暴露的，规格层面看不出来：**

| 类别 | 命名空间 | 例子 |
|---|---|---|
| UWP **系统**控件 | 默认 XAML 命名空间 | `Button` `TextBox` `ListView` `ComboBox` **`AutoSuggestBox`** `Slider` `ToggleSwitch` |
| **WinUI 2 新增**控件 | `using:Microsoft.UI.Xaml.Controls`（XAML 里写 `muxc:`） | `InfoBar` `Expander` `DropDownButton` `SplitButton` `NumberBox` `RatingControl` `PipsPager` `BreadcrumbBar` `NavigationView` `TabView` `TeachingTip` |

**分界线只能靠编译器确认** —— 猜错会得到 `WMC0001: Unknown type`，
而两个方向的错法都存在：给系统控件加 `muxc:` 会报错，给新增控件用默认命名空间也会报错。

**另一处同类陷阱**：`NavigationView` 在 `Windows.UI.Xaml.Controls` 与
`Microsoft.UI.Xaml.Controls` **两个命名空间里都有**。事件处理器的参数类型
必须完全限定用后者，否则生成代码报「没有与委托匹配的重载」，报错位置离真实原因很远。

### 11.3 UWP 实现侧的既有约定

动手做 Windows 实现时（参 `verify/uwp/README.md`）另外确认的：

| 项 | 值 / 结论 | 来源 |
|---|---|---|
| 圆角 | 由 `ControlCornerRadius`（4px）/ `OverlayCornerRadius`（8px）两个**全局资源**控制，覆盖为 0 即得直角，**无需重写控件模板** | 官方文档，已在工程中落地。⚠ **出处更正（2026-09-22 全量取数）**：这两个键在 **OS UWP 字典里 0 次出现**（`themeresources.xaml` 唯一的 CornerRadius 资源是 `HyperlinkFocusRectCornerRadius` = 4,4,4,4），它们是 **WinUI 2 资源字典**的键 —— 引用时须按 WinUI 2 标注 |
| 直角的**资源版本**前提 | 光覆盖上面两个 CornerRadius 还不够：WinUI 2 的资源版本必须钉在 **`Version1`**（`XamlControlsResources ControlsResourcesVersion="Version1"`，Win10 / Groove 一代）。`Version2` 是 Win11 一代，自带圆角与中灰内容面板，与 Kanesumi 的直角深底冲突，且它那块内容面板改这两个 CornerRadius 改不动 | 实测（2026-09-26 ~ 27，Windows 扇区；参其 `docs/KANESUMI_XAML.md`「运行时主题」与 `AGENTS.md`「立项决策」） |
| 列表行贴边 | `ListViewItem` 的**默认模板本身**带左右留白，只设 `Padding=0` 清不掉，**必须重写模板** | 实测 |
| `ListViewItem` 状态名 | `Normal` / `PointerOver` / `Pressed` / `Selected` / `PointerOverSelected` / `PressedSelected` 固定不变 —— **改名等于状态不再触发** | 模板实现 |
| 系统标题栏配色 | **不在 XAML 资源系统里**，必须走 `ApplicationView.TitleBar` API | 实测 |
| `ThemeDictionaries` | 必须为**每个存在的主题**给出同一组键；缺一个会在 XAML 解析期抛异常（表现为启动即崩、日志无消息） | 实测 |
| 资源键不存在时的失败方式 | `{ThemeResource}` 引用**不存在的键不会报错**，只静默失效成另一副样子；WinUI 3 的键在 WinUI 2 里不存在，最容易踩。故新增资源引用后先跑一次资源审计、扫掉未定义键再提交 | 实测（Windows 扇区用 `ResourceAudit.ps1`）。本仓 M1「未知令牌必须报错」正是对标这一失败模式（参 `ROADMAP.md` M1） |

### 11.4 仍未在快照中的项

| 项 | 位置 | 处理 |
|---|---|---|
| `SystemControl*` 笔刷具体色值 | SDK `themeresources.xaml` | **来源已定位**（见 11.1）；取具体值待做 |
| `PointerDown/UpThemeAnimation` 时长/像素 | OS 主题动画 | 桌面为**缩小+倾斜**（写 `Projection`/`RenderTransform`），时长与幅度 OS 预置、XAML 读不到；本文旧写「~100ms Y 位移」无一手依据（参 §通用规律 2） |
| `SplitOpen/CloseThemeAnimation` | OS | 面板展开 ~333ms，用 `sheet_appear` 对齐。**词汇存在性已确证**，时长待实测 |
| `PivotPanel` 头面板平移 | OS | 签名动效"非选中头滑出 +40px/0.33s"已记录，可选实现 |
| `ListViewItemPresenter` 原生选中绘制 | OS | 行为已由 §7 覆盖 |
| `ComboBox.cpp` 开合定位 | OS | 方向判据已由 `ComboBoxHelper` 记录（Top>0 向下） |
| `ContentDialog.cpp` Esc/遮罩语义 | OS | 已按 UWP 语义记录（Esc 解除、点遮罩不关） |
| MenuFlyout 弹出动画 | OS Popup | ~200ms 位移+淡入 ease-out，用 `sheet_appear/dismiss` 对齐 |

---

## 12 · InfoBar（InfoBar 参考）

> 数据源：`microsoft-ui-xaml/dev/InfoBar/`（InfoBar.cpp + InfoBar_themeresources.xaml + InfoBar.xaml）。
> WinUI 2 时代开源控件（Fluent 风格资源）；Kanesumi 按铁律 6 将 Severity 配色映射为深色空间桌面纯色面板。

### 结构与布局

```
┌ ContentRoot（边框 1px divider）───────────────────────────────┐
│ Padding 16,0,0,0，MinHeight 48                                  │
│  [Icon] │ InfoBarPanel（横排或纵排）            │ [× 38×38] │
│          Title (14 ExtraBold)  Message (14)  [Action]             │
└──────────────────────────────────────────────────────────────────┘
```

### 尺寸

| 项 | 值 |
|---|---|
| MinHeight | **48** |
| BorderThickness / 色 | 1 / `divider`（上游 `CardStrokeColorDefaultBrush`） |
| ContentRoot Padding | `16,0,0,0` |
| Icon | 16px；Margin `0,16,14,16`（上 16、右 14、下 16） |
| Panel Margin | `0,0,16,0` |
| 横排 Padding | `0,0,0,0`；Title `0,14,0,0`、Message `12,14,0,0`、Action `16,8,0,0` |
| 纵排 Padding | `0,14,0,18`；Title `0,14,0,0`、Message `0,4,0,0`、Action `0,12,0,0` |
| Title / Message | 14px；ExtraBold / Normal（§112） |
| Close 按钮 | **38×38**，glyph 16，Margin `5` |

### 横排/纵排判据（InfoBarPanel::MeasureOverride）

1. 仅 1 项 → 纵排；
2. `totalWidth > availableWidth` → 纵排；
3. 任一项在横排高度 `> MinHeight(48)` → 纵排；
4. 否则横排（Title、Message、Action 一字排开，Message 前 12、Action 前 16）。

### Severity 四色（Kanesumi 深色适配）

| Severity | 面板底色 | 图标方块色 | 图标字形 |
|---|---|---|---|
| Informational | `#1E2A38` | `#4FC1FF` | `i` |
| Success | `#1E3328` | `#4CC38A` | `✓` |
| Warning | `#332B1E` | `#E5A94E` | `!` |
| Error | `#331E1E` | `#E5534A` | `✕` |

> 上游为 Fluent `SystemFillColor{Critical/Caution/Success/Attention}{Background}Brush`；Kanesumi 映射为纯色深底面板 + 高亮图标方块（铁律 6 无渐变纯色）。Title/Message 前景 = `on_surface`，图标字形白色。

### 交互
- `IsOpen=false` → 整个 ContentRoot 隐藏（无动画，模板 Collapsed 直接改 Visibility）。
- Close 按钮点击 → `close()` 置 `open=false`（回传关闭理由 CloseButton，无确认钩子）。
- Action 按钮（可选）点击 → 返回动作事件，宿主处理。

---

## 13 · Expander（Expander 参考）

> 数据源：`microsoft-ui-xaml/dev/Expander/`（Expander.cpp + Expander.xaml + Expander_themeresources.xaml）。

### 结构与尺寸

```
┌ Header（ToggleButton，MinHeight 48，Padding 16,0,0,0，bg surface，border divider 1px）┐
│  标题                                 [⋎ 32×32，glyph 12]                          │
├ Content（Padding 16，bg surface_variant，border 1,0,1,1 / 1,1,1,0）────────────────┤
└─────────────────────────────────────────────────────────────────────────────────────┘
```

| 项 | 值 |
|---|---|
| MinHeight | **48**；MinWidth = `FlyoutThemeMinWidth` |
| Header Padding | `16,0,0,0`；Header bg `surface`、边框 `divider` 1px |
| Chevron 按钮 | **32×32**；Margin `20,0,8,0`（左 gap 20、右 8）；glyph 12 |
| Content | Padding **16**；bg `surface_variant` |
| Content 边框 | Down 模式 `1,0,1,1`；Up 模式 `1,1,1,0` |

### 动画（ExpandStates，progress 驱动）

| 方向 | 展开 | 收起 |
|---|---|---|
| Down | Content TranslateY `-contentH → 0`，**0.333s**，KeySpline `(0,0,0,1)` | `0 → +contentH`，**0.167s**，KeySpline `(1,1,0,1)`，0.2s 处隐藏 |
| Up | `+contentH → 0`，**0.333s** | `0 → -contentH`，**0.167s** |

- Chevron 旋转 `0° → 180°`，**0.1s**（`Checked` 状态）。
- Kanesumi 实现：`MetroAnim` 时长 0.333s / 0.167s（Cubic EaseOut 近似），chevron 0.1s。
- 铁律 4：展开只动 Content 位移（视觉属性），不动宿主布局。

### 视觉状态（Header 头）
- Normal / PointerOver / Pressed / Disabled：前景恒 `on_surface`（上游各态同 TextFillColorPrimaryBrush）；Chevron 按钮 PointerOver = `SubtleFillColorSecondary`（**白 5.9%**，一手源 WinUI 2.x 字典）、Pressed = `SubtleFillColorTertiary`（**白 3.9%**；注意 Tertiary 比 Secondary 更淡）。

---

## 14 · InfoBadge（InfoBadge 参考）

> 数据源：`microsoft-ui-xaml/dev/InfoBadge/`（InfoBadge.cpp + InfoBadge_themeresources.xaml）。

### 显示形态（DisplayKindStates）

| 状态 | 触发 | 视觉 |
|---|---|---|
| **Value** | `Value >= 0` | 数字文本（>99 → **"99+"**），FontSize **11**，Padding `4,0,4,2` |
| **Icon** | 有 icon 且 Value<0 | 图标 12×8 / 9×9，Padding `4,4,4,4` |
| **Dot** | 均无 | 最小 **4×4** 圆点 |

### 尺寸 / 色

| 项 | 值 |
|---|---|
| Min | **4×4**；MaxHeight **16** |
| CornerRadius | **ActualHeight/2**（全圆角胶囊；方形时 = 圆） |
| MeasureOverride | 若 `W < H` → 强制 `H×H` 方形（短边取齐） |
| 底 / 前景 | **强调色**（`primary`）/ 白（`on_primary`）——上游 `AccentFillColorDefault` / `TextOnAccentFillColorPrimary` |
| 派生风格 | Attention（`#4FC1FF`）/ Success（`#4CC38A`）/ Caution（`#E5A94E`）/ Critical（`#E5534A`）底（对齐 InfoBar 图标色） |

---

## 15 · PipsPager（PipsPager 参考）

> 数据源：`microsoft-ui-xaml/dev/PipsPager/`（PipsPager.cpp + PipsPager_themeresources.xaml）。
> 上游用 Segoe MDL2 glyph `EA3B` 画 pip；Kanesumi 自绘胶囊条（V7 不依赖私有区字形）。

### 尺寸

| 项 | 值 |
|---|---|
| Pip 命中区 | 横排 **12×20**；纵排 **20×12** |
| Pip 视觉（横排） | 横胶囊条：正常高 **4**（glyph font 4）、选中高 **6**（glyph font 6），宽 12 |
| Pip 视觉（纵排） | 纵胶囊条：正常 **4×12**、选中 **6×12** |
| Nav 按钮 | **20×20**；glyph 8（chevron）；Pressed 缩放 **0.875** |

### 色（上游 ControlStrongFillColorDefault → Kanesumi 映射）

| 项 | 值 |
|---|---|
| Pip（未选） | `on_surface_variant`（上游 ControlStrongFill ≈ 高强调白） |
| Pip（选中） | **强调色**（Kanesumi 适配：上游选中仅放大同色，铁律 5 选中态用强调色） |
| Nav 前景 | `on_surface`；PointerOver `on_surface_variant` |
| Nav 按钮可见性 | `pointer_over` 或 `show_nav` 时显示；选中首尾边缘时对应按钮禁用/隐藏 |

### 行为
- 点 pip → `selected_index` 更新（返回新索引）。
- Nav `<`/`>`：首/尾时隐藏。
- `MaxVisiblePips` < 页数时**居中滚动**（`CalculateScrollViewerSize = default×(n−1)+selected`）；Kanesumi 简化为滚动偏移渲染。

---

## 16 · PersonPicture（PersonPicture 参考）

> 数据源：`microsoft-ui-xaml/dev/PersonPicture/`（PersonPicture.cpp + InitialsGenerator.cpp + PersonPicture_themeresources_v1.xaml）。

### 结构与尺寸

```
┌────────────────┐
│   ╭─────╮      │ ← 头像圆（min(w,h) 方形），Ellipse fill surface_variant
│   │  JJ │      │   Initials 字号 = 42% of size，ExtraBold，白
│   ╰─────╯      │
│     ┌──┐       │ ← Badge（可选）：50% of size 圆，右上角 Margin 0,-4,-4,0
└─────┴──┴───────┘   Badge 字号 = 60% of badge，2px 描边
```

| 项 | 值 |
|---|---|
| 默认尺寸 | **96×96**；尺寸变化维持方形（min 值强制到宽高） |
| 头像圆 | Ellipse fill `surface_variant`、无描边、fg 白 |
| Initials 字号 | **42%** of 边长；ExtraBold（§112） |
| Badge | **50%** of 边长；位置右上 Margin `0,-4,-4,0`；fill `#1A1A1A`、描边 `divider` **2px** opacity 0.8、fg `on_surface`（白） |
| Badge 字号 | **60%** of badge 圆 |
| Badge 数字 | `>99` → **"99+"** |

### 首字母生成（InitialsGenerator::InitialsFromDisplayName）

1. 名字含 CJK/字形（Symbolic/Glyph）→ 空（回退默认图形/留空）；
2. 去尾随括号对（`(…)`/`[…]`/`{…}`）；
3. 按空格拆分：
   - 单词 → 取首字符；
   - 多词 → 首词首字符 + 末词首字符；
   - 全空 → 空；
4. 跳过开头标点（`!…/`、`:…@`、`{|}~`）与后续组合变音符；结果转大写。

---

## 17 · DropDownButton（DropDownButton 参考）

> 数据源：`microsoft-ui-xaml/dev/DropDownButton/`（DropDownButton.cpp + DropDownButton_v1.xaml）。
> WinUI 2 开源；本质 = Button + 右侧 chevron + Flyout。

### 结构与尺寸

```
┌ InnerGrid（Padding 8,5,8,6，bg surface）─────────────────────┐
│  标签                                     [⋎ 12，Margin 6,0,0,0] │
└───────────────────────────────────────────────────────────────┘
```

| 项 | 值 |
|---|---|
| Padding | `8,5,8,6`（同 MetroButton） |
| Chevron | `E70D`（ChevronDown）→ Kanesumi 自绘 `chevron_down`；FontSize **12**；Margin `6,0,0,0` |
| 视觉状态 | 同 MetroButton Standard（四态硬切换、禁用降透明度） |

### 交互
- 点击 → toggle 关联 flyout（`MetroDropdownMenu`）。
- Flyout 打开时按钮呈 Pressed 亮度（对齐 MenuBar 的 Selected 语义）。
- 点 flyout 项 → 关闭并返回 `(item_idx)`；点外部 → 关闭。

---

## 18 · BreadcrumbBar（BreadcrumbBar 参考）

> 数据源：`microsoft-ui-xaml/dev/Breadcrumb/`（BreadcrumbBar.cpp + BreadcrumbBar.xaml + BreadcrumbBar_themeresources.xaml）。

### 结构与尺寸

```
[首页]  ›  [文件夹]  ›  [子目录]  ›  当前页
```

| 项 | 值 |
|---|---|
| Item 字号 | **14**（ControlContentThemeFontSize）/ Normal；LineHeight 20；Padding `1,3` |
| Chevron | `E974`（右）→ Kanesumi 自绘 `chevron_right`；FontSize **12**、Padding `2,0`（每 chevron 占 ~16px） |
| Ellipsis | `E712`（…）→ 文本 `…`；FontSize 14、Padding 3 |
| 当前项（末项） | 非按钮（无 hover）、无尾部 chevron、前景 `on_surface` |

### 前景色（TextFillColor 映射）

| 态 | 值 |
|---|---|
| 正常 | `on_surface`（TextFillColorPrimary） |
| PointerOver | `on_surface` 强（上游 Secondary 转暗；Kanesumi 取 hover 变亮） |
| 当前项 | `on_surface`（同 Primary） |

### 折叠（BreadcrumbLayout 语义）
- 总宽 ≤ 可用宽 → 全部展示；
- 超宽 → 前缀折叠：隐藏前 `k` 项，换成 `…`（Ellipsis），至少保留末项；
- 点 `…` → 弹出隐藏项下拉（Flyout MinHeight 40）；点隐藏项 → 返回其索引。

### 交互
- 点非当前项 → 返回索引（宿主导航）。
- 当前项（末项）不可点。

---

## 19 · SplitButton（SplitButton 参考）

> 数据源：`microsoft-ui-xaml/dev/SplitButton/`（SplitButton.cpp + SplitButton_v1.xaml + SplitButton_themeresources.xaml）。

### 结构与尺寸

```
┌ [PrimaryButton（*，MinWidth 35）] │ 分隔线 1px │ [SecondaryButton 35px] ┐
│  标签                             │            │    ⋎（E70D，12px，Pad 0,0,9,0）│
└──────────────────────────────────────────────────────────────────────────────┘
```

| 项 | 值 |
|---|---|
| Primary 最小宽 | **35** |
| Secondary 宽 | **35**；chevron `E70D` → 自绘 `chevron_down` 12px、Padding `0,0,9,0` |
| Separator | 1px 列，色 `ControlStrokeColorDefaultBrush`（→ Kanesumi `divider`） |
| Border | 1px（ControlElevationBorderBrush → `divider`） |
| Padding | `ButtonPadding`（同 MetroButton `8,5,8,6`） |

### 视觉状态（SplitButtonBackground → Kanesumi 映射）

| 态 | 背景 |
|---|---|
| Normal | `surface`（ControlFillColorDefault） |
| PrimaryPointerOver | Primary 区白 10%、Secondary 区常态 |
| PrimaryPressed | Primary 区白 22%、Secondary 常态 |
| SecondaryPointerOver / Pressed | 同上，作用于 Secondary 区 |
| FlyoutOpen | **两区全 Pressed**（白 22%） |

### 交互
- 点 Primary → 返回 `Primary`（宿主执行主命令）。
- 点 Secondary → toggle 关联 `MenuFlyout`；点 flyout 项 → 返回 `Index`；点外 → 关闭。

---

## 20 · PagerControl（PagerControl 参考 · NumberPanel 模式）

> 数据源：`microsoft-ui-xaml/dev/PagerControl/`（PagerControl.cpp + PagerControl.xaml + PagerControl_themeresources.xaml）。
> Kanesumi 实现 **NumberPanel 显示模式**（数字按钮分页）——NumberBox / ComboBox 模式依赖闭源
> NumberBox / ComboBox，不在此列。

### 结构与尺寸

```
[First ◀◀] [Prev ◀]  1  2  3  4  5  …  n  [Next ▶] [Last ▶▶]
                 （选中数字下方 2px 强调色指示条）
```

| 项 | 值 |
|---|---|
| Nav 按钮 | **40×40**；glyph `E892`（◀◀）/`E76B`（◀）/`E76C`（▶）/`E893`（▶▶）→ Kanesumi 自绘 chevron |
| 数字按钮 | MinWidth **32**、MinHeight **20**、间距 **5** |
| 选中指示 | 数字下 **2px** 强调色条（`PagerControlSelectionIndicatorForeground` = Accent；`RepositionThemeTransition` 滑动 → Kanesumi 直接画在选中数字下） |
| 选中数字前景 | **强调色**（AccentFillColorDefault） |
| Nav 可见性 | 首页隐藏 First/Prev、末页隐藏 Next/Last（保留布局空间，opacity 0） |

### 数字窗口（UpdateNumberPanel 逻辑）

- `n ≤ 7` → 全部 `1..n`；
- `s ≤ 4`（前四页）→ `1 2 3 4 5 … n`（`always_show_first_last` 时含末页）；
- `s ≥ n−3`（后四页）→ `1 … n−4 n−3 n−2 n−1 n`；
- 中间 → `1 … s−1 s s+1 … n`。

> `ButtonPanelAlwaysShowFirstLastPageIndex` 默认 true。`s` 为 1 基选中页。

### 交互
- 点数字按钮 → `Select(page)`（0 基返回）。
- First/Prev/Next/Last → 分页动作；首/末边缘对应按钮隐藏。

---

## 21 · RadioButtons（RadioButtons 参考）

> 数据源：`microsoft-ui-xaml/dev/RadioButtons/`（RadioButtons.cpp + RadioButtons.xaml +
> RadioButtons_themeresources.xaml）。单个 RadioButton 闭源，Kanesumi 自绘单选圆（Metro 时代观感）。

### 结构与尺寸

```
Header（可选，Margin 0,0,0,8）
○  选项 A
○  选项 B          ← RowSpacing 8
●  选项 C          ← 选中：圆内强调色圆点
```

| 项 | 值 |
|---|---|
| 单选圆 | **20×20**、描边 2px（`on_surface_variant`）、透明底 |
| 选中 | 圆心 **10px 强调色**圆点（Metro 8 观感：外圈 + 圆点） |
| 悬停 | 描边转 `on_surface` |
| 圆 → 标签 gap | **6px** |
| ColumnSpacing / RowSpacing | **7 / 8** |
| MaxColumns | 容器列数（默认 **1** = 纵向堆叠；网格按列宽自适应） |
| Header | Margin `0,0,0,8`；前景 `on_surface` |

### 交互
- 点任意项 → 选中（单选框语义，`selected_index` 更新）。
- 点已选中项 → 保持选中（不取消）。

---

## 22 · TwoPaneView（TwoPaneView 参考）

> 数据源：`microsoft-ui-xaml/dev/TwoPaneView/`（TwoPaneView.cpp + TwoPaneView.xaml）。
> 双面板自适应容器（宽屏并排 / 高屏堆叠 / 窄屏单面板）。Kanesumi 实现为**纯布局**
> （返回两面板 rect，宿主渲染内容），无自绘。

### 属性与默认值

| 项 | 默认 | 说明 |
|---|---|---|
| MinWideModeWidth | **641** | 宽于此切 Wide 模式 |
| MinTallModeHeight | **641** | 高于此切 Tall 模式 |
| WideModeConfiguration | LeftRight | LeftRight / RightLeft / SinglePane |
| TallModeConfiguration | TopBottom | TopBottom / BottomTop / SinglePane |
| PanePriority | Pane1 | 单面板模式显示哪个面板 |
| Pane1/Pane2 长度 | 1:1 | Kanesumi 用 `pane1_ratio`（默认 0.5）分栏 |

### 模式判定（UpdateMode，单区域）

```
if  宽 > MinWideModeWidth && config≠SinglePane → Wide（按 config 左右/右左）
else if 高 > MinTallModeHeight && config≠SinglePane → Tall（按 config 上下/下上）
else → SinglePane（PanePriority 指定单面板）
```

### 面板矩形
- **Wide**：Pane1 左 `[0, w·r]`、Pane2 右 `[w·r, w]`；
- **Tall**：Pane1 上 `[0, h·r]`、Pane2 下 `[h·r, h]`；
- **SinglePane**：PanePriority 面板占满，另一面板空。

> 多显示区域（折叠屏 hinge）逻辑不移植（Ether 桌面单屏），单区域判据已覆盖。
> 中缝（PART_ColumnMiddle/RowMiddle）在单区域为 0 —— Kanesumi 无中缝。

---

## 23 · TitleBar（TitleBar 参考）

> 数据源：`microsoft-ui-xaml/dev/TitleBar/`（TitleBar.cpp + TitleBar.xaml + TitleBar_themeresources.xaml）。
> 应用 SSD 标题栏（对齐 Ether Issue #8）。

### 结构与尺寸

```
[← 44×H] [icon 16]  Title ....................  [custom content]
```

| 项 | 值 |
|---|---|
| 高度 | Compact **32** / Expanded **48** |
| Back 按钮 | **44×H**；glyph `E72B`（Back）→ 自绘 `chevron_left` 16px |
| Icon | 16×16、Margin `4,0,0,0` |
| Title | Caption（12px）；Margin `16,0,16,2`；MinWidth **48**；`TextTrimming` |
| Custom content | 右侧（宿主注入） |
| Back 隐藏时 | Icon Margin → `16,0,0,0` |

### 视觉状态

| 态 | Title / Back 前景 |
|---|---|
| Activated | `on_surface`（TextFillColorPrimary） |
| Deactivated | `on_surface_variant`（TextFillColorTertiary，转暗） |
| Back Hover | 底 = 透明底控件通用档 **白 10%**（`AppBarButtonBackgroundPointerOver` → `HighlightListLowBrush`，一手源 `themeresources.xaml` L1680→L228） |
| Back Pressed | 底 = **白 20%**（`AppBarButtonBackgroundPressed` → `HighlightListMediumBrush`，L1681→L229） |

### 交互
- Back 点击 → 返回 `Back`（宿主导航）。
- 无其它交互（图标/标题不可点）。

---

## 24 · RatingControl（RatingControl 参考）

> 数据源：`microsoft-ui-xaml/dev/RatingControl/`（RatingControl.cpp + RatingControl.xaml +
> RatingControl_themeresources.xaml）。上游用 MDL2 `E735`（实星）/`E734`（空星）；
> Kanesumi 用 L0 真源图形 `GlyphName::Star`（`assets/kanesumi-assets/glyphs/star.svg`），
> 不再写字体 `★`/`☆` —— 字体缺这两枚字符时会渲染成方框（参 `docs/VISUAL_ISSUES.md` V7）。
>
> **Kanesumi 适配（2026-11-17，获批 C2）**：用户裁定接受 32 pt 母版几何
> （参 Ether `docs/DECISIONS_2026-11-17.md` §265）。满星可视尺寸由旧字体星形的
> 22×16 变为 **24×22**（1×；2× 为 46×44），这是明确的行为变更，不是等价门；
> 旧实现与对照图保留在 `docs/research/glyph_consume_20261117/`。

### 结构与尺寸

```
★ ★ ★ ☆ ☆        ← MaxRating 5，值 3（整星）；支持小数（半星 = 裁剪）
```

| 项 | 值 |
|---|---|
| 控件 Height | **32**；star cell **24×24**；图形取 **32 pt** L0 母版（`ICON_32`）居中压入星格，墨迹 **24×22**（1×）/ **46×44**（2×） |
| MaxRating | 默认 **5** |
| 实星（Selected） | **强调色**（AccentFillColorDefault → `primary`） |
| 空星（Unselected） | `on_surface_variant` × `base_medium_low`（**0.4**；只读再乘非激活档） |
| Placeholder | `on_surface` |
| PointerOver 实/空星 | 强调色 / `on_surface` |
| Disabled | 空/实星均乘 `inactive_opacity`（TextFillColorDisabled）；alpha 走 `Image.opacity`，不塞 `tint.a` |

### 行为
- `Value` 可为小数（部分星：前景星按比例裁剪）。
- **空星**用同一枚实心星压到 0.4 表达；L0 只有一枚 `Star`，没有字体空心轮廓。
- **半星**只对本星 `push_clip` 到 `fill_frac` 宽并复用同一份光栅，裁不到后续星。
- **PointerOver 预览**：悬停到某星 → `hover_value`（释放时提交）。
- **Clear**：`IsClearEnabled` 时点当前值所在星 → 值清零。
- `IsReadOnly`：只读（无 hover/点击），空/实星都压到非激活档。
- 2× 走 `draw_scaled`；公开 `render` 签名不变，私有 `render_scaled` 仅供快照与测试。

### 交互
- 点击第 k 星 → `Value = k`；`IsClearEnabled` 且点当前值星 → `Value = 0`。
- 返回 `Option<f64>` 新值（None = 未变化）。

---

## 25 · TabView（TabView 参考）

> 数据源：`microsoft-ui-xaml/dev/TabView/`（TabView.cpp + TabView_themeresources.xaml）。
> Chrome 式标签页（区别于 Pivot：可关闭、可拖拽排序）。Kanesumi 实现 tab strip
> （Add/Close/Select + 滚动），拖拽 Reorder 暂略（Phase 3 续）。

### 结构与尺寸

```
┌ Header（Padding 0,8,0,0）─────────────────────────────┐
│ [ Tab1  ×] [ Tab2  ×] [Tab3] [＋]                     │
└───────────────────────────────────────────────────────┘
```

| 项 | 值 |
|---|---|
| Item | MinHeight **32**、MinWidth **100**、MaxWidth **240** |
| Header Padding | `8,3,4,3`（Selected `9,3,5,4`） |
| 字号 | **12**；Icon 16（Margin 0,0,10,0） |
| Close 按钮 | **32×24**、glyph 16、Margin `4,0,0,0` |
| Add 按钮 | **32×24**、+（FontSize 12）、Padding `3,0,0,3` |
| 等宽分配 | `tab_w = clamp(avail/len, 100, 240)`；总宽超可用 → 滚动 |
| 分隔线 | `divider`（DividerStrokeColorDefault，`ShowTabsSeparator` 时） |

### 视觉状态

| 态 | 底 | 前景 |
|---|---|---|
| 未选中 | Transparent | `on_surface_variant` |
| PointerOver | `on_surface` 8% | `on_surface_variant` |
| **Selected** | `surface_variant`（SolidBackgroundFillColorTertiary） | `on_surface` |
| Close 按钮 | hover = `SubtleFillColorSecondary`（**白 5.9%** 暗 / 3.5% 亮）/ press = `SubtleFillColorTertiary`（**白 3.9%** / 2.4%）。一手源：WinUI 2.8 `TabView_themeresources.xaml` L51-52 → `Common_themeresources_any.xaml`；本文旧写 15%/25% 是笔刷名对、百分比错 | — |

### 行为
- 点 tab → `Select`；点 Close（hovered/selected 显示）→ `Close`；点 ＋ → `Add`。
- `IsClosable` 隐藏 Close；`AddButtonEnabled` 隐藏 ＋。
- 滚动：`scroll_by(delta)` 夹紧 `[0, total−avail]`。

---

## 26 · TeachingTip（TeachingTip 参考）

> 数据源：`microsoft-ui-xaml/dev/TeachingTip/`（TeachingTip.cpp + TeachingTip.xaml +
> TeachingTip_rs1/rs2_themeresources.xaml）。新特性引导气泡。

### 结构与尺寸

```
        ┌──────────────────────────────┐
        │ [×]                          │  ← AlternateCloseButton 40×40（glyph 16）
        │  Title（ExtraBold 14）         │
        │  Subtitle（14）               │
        │  Body                        │
        │  [Action] [Close]            │
        └───────────▾──────────────────┘
                    尾（Tail 指向目标）
```

| 项 | 值 |
|---|---|
| 面板 | MinW **320** / MaxW **336**；MinH **40** / MaxH **520** |
| ContentMargin | **12**；Border 1px |
| Title / Subtitle | 14px；ExtraBold / Normal（§112）；前景 `on_surface` |
| Close（Alternate） | **40×40**、× 16；右上；Title 区右让位 Margin `0,0,28,0` |
| 操作区 | Row 2：[Action] [Close] 两列 `*/*`；Margin `0,12,0,0` |
| Tail | 三角指向目标，Fill 面板底 |

### 放置（TeachingTipPlacement 判定）
- 四方向（Top/Bottom/Left/Right）取**可用空间最大**的一侧（`place_teaching_tip` 返回 (rect, side)）。
- 面板 320 宽、贴目标侧；Tail 对齐目标中心。

### 交互
- Action 点击 → 返回 `Action` 并关闭；Close 点击 → `Close` 并关闭。
- 打开 = 淡入（0.167s 线性近似）；关闭 = 淡出（0.083s）。

---

## 27 · TreeView（TreeView 参考）

> 数据源：`microsoft-ui-xaml/dev/TreeView/`（TreeView.cpp + TreeViewItem.cpp +
> TreeView_themeresources.xaml）。文件夹树 / 层级选项。

### 结构与尺寸

```
▸ 文档                    ← 有子项：chevron（折叠 → ▸/展开 → ▾）
  ▾ 项目                  ← 缩进 depth×16
    · 源码
    · 文档
```

| 项 | 值 |
|---|---|
| Item MinHeight | **28**；PresenterPadding `0,3,0,5`（内容 20 居中） |
| PresenterMargin | `4,2` |
| 缩进 | **depth × 16**（TreeViewItem::UpdateIndentation `depth * 16`） |
| Chevron | 16px；折叠 `E70D` 旋转 → Kanesumi 自绘 `chevron_right`（折叠）/`chevron_down`（展开），翻转 0.1s |

### 视觉状态（Kanesumi 映射）

| 态 | 底 | 前景 |
|---|---|---|
| 默认 | Transparent | `on_surface` |
| PointerOver | **白 9.4%**（`TreeViewItemBackgroundPointerOver` → `SystemControlHighlightListLowRevealBackgroundBrush`，一手源 `themeresources.xaml` L1838） | `on_surface` |
| Pressed | **白 18.8%**（`…ListMediumRevealBackgroundBrush` = `#30FFFFFF`，L1839） | `on_surface_variant` |
| **Selected** | **强调色（`SystemControlHighlightAccent3RevealBackgroundBrush` = `SystemAccentColorDark3` 暗 / `Light3` 亮，L1841）** | `on_surface` |
| SelectedPointerOver / SelectedPressed | Accent2Reveal（Dark2/Light2，L1842）/ ListMediumReveal（L1843） | — |

> **2026-09-22 更正（一手源）**：本表原写「PointerOver/Selected 都是白 15%（SubtleFillColorSecondary）」，
> 与 UWP 字典不符 —— 树行悬停是 **9.4%**、选中**根本不是中性白而是强调色**（角色错了）。
> Kanesumi 现实现：悬停用 `hover_tint`（10%，与列表行同族）、选中用 `selection_tint`（强调色，
> 与列表行同族），即已按本表更正；精确采用 Accent3/Dark3 需要的令牌见 `CANON_VS_TEMPORARY` T18。

### 交互
- 点 chevron → toggle 展开/收起（翻转 0.1s）。
- 点行标签 → 选中（返回路径）。
- 折叠时子项隐藏（不参与命中/渲染）。

---

## 28 · NavigationView（NavigationView 参考）

> 数据源：`microsoft-ui-xaml/dev/NavigationView/`（NavigationView.xaml + NavigationView_themeresources.xaml）。
> Settings 左侧导航 / Librarian 侧栏。Kanesumi 实现 Auto（三档自动）/ Left / LeftCompact /
> LeftMinimal / Top 各模式核心：Pane toggle / 项列表（icon+label）/ 选中指示条 / Header+Content
> 布局 / ItemHeader / Separator / PaneSearch 槽 / Settings 项 / 动画式展开收窄 /
> 两级子项（逐项展开）/ Compact 子项浮层 / 返回键 / Symbol 图标。任意深度级联暂略。
>
> **无障碍（2026-11-06）**：导航项报成合成项（ListItem + selected + 展开时的子项与 xpanded）；Header 为空时控件名退回类型名级「导航」（可聚焦元素不得无名）。
>
> **Kanesumi 适配（2026-11-17，获批 C2）**：PaneToggle 图标改取 L0 `GlyphName::Hamburger`
> （参 Ether `docs/DECISIONS_2026-11-17.md` §265）。旧内联三根 14×1.5 的可视为 14×14、
> 线宽 1.5；新 32 pt 母版为 **16×14、线宽 2**（2× 为 32×28）。命中区仍 **40×40**，
> 图形在其中居中。这是明确的行为变更，不是等价门；对照图见
> `docs/research/glyph_consume_20261117/`。

### 结构与尺寸（Left 模式）

```
┌ toggle 40 ────────┐
│ PaneHeader        │
│ ▍设置   ← 选中 3px 强调条│   ← Item 高 40、icon 16、字 14
│ ▸ 外观            │
│ ...               │
├───────────────────┤
│ footer 项         │
└───────────────────┘
```

| 项 | 值 |
|---|---|
| Expanded Pane 宽 | **320**（`OpenPaneLength` 默认；可由 `open_pane_length` 覆盖） |
| Compact Pane 宽 | **48**（`CompactPaneLength` 默认；可由 `compact_pane_length` 覆盖） |
| Top Pane 高 | **48**（NavigationViewTopPaneHeight） |
| PaneToggle 按钮 | **40×40** 命中区（左侧最上）；汉堡图形取 32 pt L0 母版，墨迹 **16×14**、线宽 **2**（C2 前为内联三根 14×1.5） |
| Item | 高 **40**、icon 16（左内边 16）、字 14；文字起于 **48**（图标 16 + 间距 16；WinUI 2 后期模板是 12 → 44，XCG 1.1.1.0 真机实测 48）。参 `docs/research/xcg_1.1.1.0/SAMPLING_2026-12-07.md` §二 |
| 选中指示条 | **3×16** 强调色（NavigationViewSelectionIndicator 3/16），项左侧 |
| Header Margin | `56,44,0,0`（左缘 = **pane 当前推挤宽 + 56**，上 44、Header 高 40） |
| 内容区原点 | `with_content_origin((dx, dy))`，缺省 `(56, 84)` = Header Margin 左 56 + 上 44 + Header 行高 40，**v1 正典行为不变**；`(0, 0)` 让内容贴 pane 右缘与控件顶（XCG 1.1.1.0 外壳 / Gallery，参 `docs/elegance/reports/dg-10.md` §一）。`content_rect` 只跟这个值，Header 自绘仍按 `header_rect` |
| 选中/悬停底 | 白 8% / 15%（SubtleFill） |
| ItemHeader | 行高 **40**（`InnerHeaderGrid Height=40`）、文字左内边距 **10**（`NavigationViewItemInnerHeaderMargin`）、不可选；pane 收起时整项隐藏 |
| Separator | 展开态 1 px 横线、左右缩进 **16**、上下各 10（行高 21）；收起态 1×20 竖线居中（generic.xaml L20286–20296） |
| PaneSearch 槽 | `LayoutRole::PaneSearch`；行高 **40**，水平边距 **16,0,16,0**（320 宽 pane 里搜索框 288 宽；WinUI 模板 `NavigationViewAutoSuggestBoxMargin` 是 `10,0,16,0`，XCG 1.1.1.0 真机量到左 16 / 右 16，按真机取值）；收起时子节点零宽不可命中，改画放大镜按钮 |
| Settings | `IsSettingsVisible` 默认 **true**，footer 末尾一项；label 缺省取 i18n `nav-settings`，宿主可 `with_settings_label(...)` 换成自己的语言域（Gallery 用 `gallery-settings`，dg-10 §四-1） |
| 子项 | 只支持两级；每层缩进 **31**（`NavigationViewItemBase.h:61` `c_itemIndentation`）、行高 40；仅父项 `expanded` 且 pane 展开时占行 |
| 展开箭头 | 字号 **12**、距右缘 **12**；收起 `ChevronDown`、展开 `ChevronUp`（rs1 L286–288；旋转动画未做，见 T83） |
| 返回键 | **40×40**、图标 16；宽 / 中档排在汉堡键**上方**（WinUI 模板为同格叠放），**窄档（LeftMinimal）与汉堡键左右并排**（pane 宽 0，不会像 48px 收起栏那样溢出；XCG 1.1.1.0 窄档 0..48 / 48..96、标题 x=104）；禁用取 `disabled_opacity` 且不命中 |
| Symbol 图标 | `NavigationViewItem::with_symbol`：走 `symbol.rs` 取图链，16 px；取不到回退文本 `icon` |

### 行为
- 点项 → 选中（返回索引路径）；点 toggle → 展开/收窄 Pane（320↔48）。
- `NavigationPaneMode::Auto`（**默认**）：每次 arrange 按自身宽度解析 ——
  `≥ ExpandedModeThresholdWidth` → `Left` 展开；`≥ CompactModeThresholdWidth` → `LeftCompact` 收起；
  否则 `LeftMinimal` 收起。断点取 `kanesumi_core::sizes::breakpoints::{COMPACT, EXPANDED}`（641 / 1008）。
  跨档只改 pane 展开目标并走既有动画，不重量测内容。
- ItemHeader / Separator 不可选、不可聚焦；点击不发 `NavigationItemInvoked`，↑/↓ 直接跳过。
- Footer 项独立（会话操作，非导航）；点设置项发 `NavigationSettingsInvoked`。
- 两级子项：点有子项的父项只展开 / 收起（**不改选中**，本库取只展开）；点子项发
  `NavigationPathInvoked(NavPath { top, child })`，顶层项仍发 `NavigationItemInvoked(i)`。
- 子项选中而父项收起时，选中指示条画在父项行（`FindLowestLevelContainerToDisplaySelectionIndicator` 语义）。
- LeftCompact 图标栏下点父项：在父项右侧弹子项浮层（复用菜单弹层，点外 / Esc 关闭）。
- 返回键：`with_back_button(true)` 显示，`set_back_enabled` 控制可用；点击发 `NavigationBackRequested`。
- 键盘：↑/↓ 跨层遍历可见项，→ 展开、← 回父项 / 收起，Enter / Space 激活。
- `content_rect` = Header 之下；`header_rect` 依 Margin。

### 内容区几何（Left 四态，2026-10-01 修正）
内容 / Header 左缘 = `pane 当前推挤宽 + Header Margin 左（56）`，不再固定从**自身原点 + 56** 起算
—— 旧实现 pane 展开（320）时内容压住左侧类目，点类目被内容子节点截走。pane 有展开/收窄动画，
内容随推挤宽在 `arrange` 中平移（**不重量测**，铁律 4）。

| 模式 | pane 收起宽 | 推挤行为（WinUI `NavigationViewDisplayMode`） |
|---|---|---|
| `Left` | 48 | 常驻推挤，内容随 320↔48 动画平移（`Expanded`） |
| `LeftCompact` | 48 | 图标栏恒推挤 48；展开的 pane **覆盖**内容（内容不移动，`Compact`） |
| `LeftMinimal` | 0 | 仅汉堡键；展开 pane **覆盖**内容（`Minimal`） |
| `Top` | — | 顶栏下起算，无左侧推挤 |

极端窄窗口（pane 已占满宽）内容退化为零宽，绝不越出父矩形。

---

## 29 · ColorPicker（ColorPicker 参考）

> 数据源：`microsoft-ui-xaml/dev/ColorPicker/`（ColorPicker.cpp + ColorPicker.xaml +
> ColorPicker_themeresources.xaml）。Settings 主题色。
> **Kanesumi 适配**：Scene 纯色无渐变（铁律 6），Spectrum 2D 渐变用**阶梯色带**近似
> （离散 hue 列，on-brand）；RGB/A 滑轨为实心轨道 + 填充段 + 10×10 拇指（可渲染）。

### 结构与尺寸

```
┌ ColorSpectrum（阶梯 hue 带，可选）──────────────────┐
│ ▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒                  │
├───────────────────────────────────────────────────┤
│ R ▓▓▓▓▓▓▓▓○──────────  ← 实心轨道 + 填充段 + 拇指 │
│ G ▓▓▓▓▓▓▓▓○──────────                            │
│ B ▓▓▓▓▓▓▓▓○──────────                            │
│ A ▓▓▓▓▓▓▓▓○──────────                            │
├───────────────────────────────────────────────────┤
│ [预览色块 44]   #2D6FE0                            │
└───────────────────────────────────────────────────┘
```

| 项 | 值 |
|---|---|
| 垂直朝向 | Min **312×312** / Max **392×392**（VerticalOrientation 312..392） |
| 滑轨 | 拇指 **10×10**（ColorPickerSliderInnerThumb 10）；轨道圆角 6 |
| 预览块 | 高 **44**（Spectrum 隐藏时）；边 2px（ColorPickerBorderBrush） |
| 滑轨通道 | R / G / B / A（0..255） |

### 交互
- 点/拖滑轨 → 更新对应通道（`handle_click` / `drag_to` 返回变化）。
- 返回 `Option<Color>` 新颜色（None = 未变化）。

---

## 30 · ParallaxView（ParallaxView 参考）

> 数据源：`microsoft-ui-xaml/dev/ParallaxView/`（ParallaxView.cpp + ParallaxView.idl）。
> 视差滚动：内容以慢于滚动源的速度位移。

### 公式（HorizontalShift / VerticalShift）

```
shift = scroll_offset × ratio
clamp 到 [−MaxShift, +MaxShift]，MaxShift = MaxShiftRatio × 视口主轴
```

| 项 | 默认 |
|---|---|
| ParallaxRatio | **0.5**（视差系数，0..1） |
| Horizontal/VerticalShift | 0（基准） |
| MaxHorizontal/VerticalShiftRatio | **1.0**（上限 = 视口 × 比率） |
| IsShiftClamped | true |

### 行为
- `content_offset(scroll)` → 内容 rect（位移后的视口窗口），宿主据此渲染内容。
- 纯布局/位移辅助（无自绘）。

---

## 31 · AnimatedIcon（AnimatedIcon 参考）

> 数据源：`microsoft-ui-xaml/dev/AnimatedIcon/`（AnimatedIcon.cpp）。上游用 AnimatedVisual
> （Lottie 式）；Kanesumi 用**几何 chevron 插值**（V7 自绘，不依赖 Lottie runtime）。

### 行为
- `dir_off` / `dir_on`：两个正交方向（Down/Up/Left/Right）；
- `set_state(on)` → 0.1s 插值 chevron 从 `dir_off` 翻到 `dir_on`；
- 渲染：三角形 chevron，base/tip 坐标按进度线性插值。

### 交互
- 无指针交互（纯状态动画图标；宿主驱动 `set_state`）。

---

## 32 · SwipeControl（SwipeControl 参考 · Reveal 模式）

> 数据源：`microsoft-ui-xaml/dev/SwipeControl/`（SwipeControl.cpp + SwipeControl.idl）。
> 触屏滑动手势项（桌面优先低，P3）。Kanesumi 实现 Reveal 模式：
> 左右滑动露出操作项（LTR）。

### 结构与尺寸

```
┌ [操作A][操作B] ──────内容──────┐   ← 拖动露出左侧操作项
└──────────────────────────────┘
```

| 项 | 值 |
|---|---|
| SwipeItem | 文本 + 点击；LeftItems/RightItems |
| Mode | **Reveal**（拖出操作项）/ Execute（拖出即触发） |
| 释放吸合阈值 | 拖动距离 > 项区一半 → 吸合展开；否则回弹 |

### 交互
- `drag_to(dx)` → 露出距离（夹紧到项区宽）；`release()` 吸合/回弹。
- 点操作项 → 返回 `Invoke(index)`。
- 点内容 → `Close`（收起）。

---

## 33 · Grid（MetroGrid 布局原语）

> 数据源：UWP `Grid` 为平台内置布局容器（Windows.UI.Xaml，闭源），无独立 .cpp。
> 规格来自 XAML 用法惯例（RowDefinition/ColumnDefinition：Fixed / Auto / Star）+ Metro 时代网格布局。

### 尺寸定义

| 项 | 值 |
|---|---|
| 轨道类型 | `Fixed(px)` / `Auto`（内容自适应）/ `Star(w)`（比例分配剩余，`*`=1） |
| 间距 | UWP Grid 无 gap（子元素用 Margin）；Kanesumi 以 `gap`（row, col）可选扩展 |
| 子单元 | `GridChild { row, col, row_span, col_span }`（UWP `Grid.Row/Column/RowSpan/ColumnSpan`） |

### 布局算法（`resolve`）

1. Fixed 轨道占自身像素；Auto 轨道取宿主量测值（经 `auto_rows/auto_cols` 传入）；
2. 剩余空间（rect − Fixed − Auto − 间距）按 Star 权重比例分配；
3. 无 Star 轨道时剩余空间留空（UWP 行为）；
4. `child_rect` 合并跨度多轨道 + 其间间距。

> Kanesumi 实现：`kanesumi-structure::MetroGrid`（纯布局，不自绘、不持控件状态）。
>
> **元素树容器（2026-11-06 接入）**：`kanesumi_element::widgets::Grid` 把求解器包成容器，
> 子节点的单元改用附着属性 `LayoutProps::grid_cell`（对应 XAML `Grid.Row/Column/RowSpan/ColumnSpan`）——
> 布局信息挂在子身上，换父容器时跟着走，容器不另持旁表。量测期 `Star` 轨道按内容自然尺寸贡献，
> 排布期再按权重瓜分真实空间（放进 `Stack` 不会抢满整行）；跨轨道子节点不参与单轨道 `Auto` 求解。
> 用例与断言见 `kanesumi-element/src/widgets/grid.rs` 的 `tree_tests`。

---

## 34 · TextBox（MetroTextBox）

> 数据源：`reference/microsoft-ui-xaml/dev/CommonStyles/TextBox_themeresources_v1.xaml`
> （Windows.UI.Xaml 平台内置控件，主体闭源，只有默认模板 XAML 可读）。

### 结构与尺寸

```
┌ Header（可选，Margin 0,0,0,4）────────────────────────────┐
│ ┌─────────────────────────────────────────┬────────────┐ │
│ │ 文本 / 占位（Padding 10,6,6,5）           │ [× 34]     │ │
│ └─────────────────────────────────────────┴────────────┘ │
└──────────────────────────────────────────────────────────┘
```

| 项 | 值 |
|---|---|
| MinHeight / MinWidth | **32 / 64**（TextControlThemeMinHeight/MinWidth） |
| 高度 | **单行控件统一 32**（`sizes::CONTROL_HEIGHT`；参 Ether `DECISIONS_2026-12-04` §6） |
| BorderThickness | 1（`TextControlBorderThemeThickness`）；Focused **2** |
| Padding | `10,6,6,5`（TextControlThemePadding v1） |
| 字号 | ControlContentThemeFontSize（14，Kanesumi 用主题 body） |
| 删除按钮 | MinWidth **34**、glyph `E894`（×）→ Kanesumi 自绘 `✕` 字形 |
| 光标 | 1px（正典 §Ⅳ，2× 下 2 物理像素）；闪烁周期 530ms（on/off 各 265ms） |

### 视觉状态（CommonStates，全部瞬时）

| 态 | 边框 | 底 |
|---|---|---|
| Normal | `TextControlBorderBrush` → `SystemControlForegroundBaseMediumLowBrush` = **BaseMediumLow 40%**，粗细 **2px** | `TextControlBackground`（surface） |
| PointerOver | `TextControlBorderBrushPointerOver` → `HighlightBaseMedium` = **BaseMedium 60% 实色**（本库用 `on_surface_variant`） | 同 Normal |
| Focused | `TextControlBorderBrushFocused` → accent，粗细**仍 2px**（一手源：模板内无 BorderThickness 动画） | `TextControlBackgroundFocused` = `SystemControlBackgroundChromeWhiteBrush` = **`#FFFFFFFF`**（暗色下「聚焦变白纸」，并把 `RequestedTheme` 切 Light）——**本库不采用该行为**，用 `surface` |
| Disabled | 前景降透明度 | 前景降透明度 |

> **2026-09-22 一手源补全**（`themeresources.xaml` L850-871 / `generic.xaml` L11564、L28949-28968）：
> 边框粗细恒为 **2px**（本文旧写 1px+divider）；悬停边框是 **60% 实色**而非「on_surface_variant × 90%」；
> 聚焦底在 UWP 暗色下是**纯白**，故其占位文本笔刷为「黑 40%」——本库保留暗底暗字，
> 该组合属**有意偏离**（登记 `CANON_VS_TEMPORARY.md` T16）。

### 交互

- 聚焦（点击/键盘）：**全选**（UWP TextBox 聚焦行为）；点击定位光标（按字符边界最近）。
- 编辑核心（`TextField`）：插入/删除/Backspace/Delete/Left/Right/Home/End + **选区**（Shift+方向）+ **撤销**（栈上限 64）+ 掩码（PasswordBox）。
- 占位文本：空内容时显示，Focused 时转半透明（TextControlPlaceholderForegroundFocused）。
- 删除按钮：有内容 + 聚焦/悬停时显示（ButtonStates ButtonVisible）。

### IME 组合态（zwp_text_input_v3，参 IME_WIRING_PLAN）

- 组合态显示流 = 光标前文本 + **preedit** + 光标后文本；preedit 不入 `text` / 选区 / 撤销栈。
- preedit 视觉规格：**虚线下划线**（`on_surface` 60% opacity，dash 4px / gap 3px，基线下方 2px）；
  无平台固定规格（UWP 闭源），走以上平台默认（参 IME_WIRING_PLAN 阶段 B）。
- 光标 x 后移 `preedit_cursor` 宽；`caret_rect_absolute()` / `ime_context()` 暴露给 harness
  灌 set_surrounding_text / set_cursor_rectangle。
- Escape / 直接键插入 / 周边删除 → 打断组合态（清 preedit）。

### Kanesumi 适配

- 深色桌面底色 `surface`；选区高亮强调色 **35%**（TextControlSelectionHighlightColor → primary）；
- CJK 安全：下标按 char 非字节；IME 协议字节下标一律 UTF-8 边界外扩夹紧（不劈码点）。

---

## 35 · PasswordBox（MetroPasswordBox）

> PasswordBox 是 TextBox 的掩码变体（Windows.UI.Xaml，闭源）。Kanesumi 以
> `MetroTextBox` + `TextField::set_mask(Some('●'))` 实现。

### 规格

| 项 | 值 |
|---|---|
| 掩码字符 | `●`（UWP 默认 PasswordChar） |
| 明文 | 保留于 `field.text()`，显示层全掩码，**绝不渲染明文** |
| 尺寸/状态/交互 | 同 TextBox（§34），仅掩码差异 |
| 输入法 | IME 已接入：组合态同样掩码显示；`ime_focus()` 返回 `content_hint = Password` → harness 映射 `content_purpose = password \| content_hint = sensitive_data \| hidden_text`（fcitx5 自禁候选窗）；周边文本**不外发**（不暴露明文） |

### IME 组合态（PasswordBox 专属）

- preedit 逐字符掩码（与正文同一 `●`）；
- `ime_context()` 清空 surrounding（敏感字段不交给输入法），光标矩形保留。

---

## 36 · CheckBox（MetroCheckBox）

> 数据源：`reference/microsoft-ui-xaml/dev/CommonStyles/CheckBox_themeresources_v1.xaml`
> （Windows.UI.Xaml 平台内置，主体闭源，只有默认模板 XAML 可读）。

### 结构与尺寸

```
┌ [□ 20]  标签（Padding 左 8）──────────────┐
│   列0=20   列1=*                          │
└──────────────────────────────────────────┘
```

| 项 | 值 |
|---|---|
| 勾选框 | **20×20**、列 0 宽 20 |
| Padding | `8,5,0,0` |
| MinWidth / MinHeight | **120 / 32** |
| 描边 | CheckBoxBorderThemeThickness **1** |
| 字形 | ✓（`E73E`）/ —（`E73C`）→ Kanesumi 用标准 Unicode（思源黑体含） |
| CornerRadius | ControlCornerRadius（Kanesumi 默认 Square） |

### 视觉状态（CombinedStates，全瞬时）

| 态 | 勾选框 fill | 勾选框 stroke | 字形 |
|---|---|---|---|
| Unchecked | Transparent | `on_surface_variant`（BaseMedium） | 无 |
| UncheckedPointerOver | Transparent | `on_surface`（Highlight） | 无 |
| UncheckedPressed | `on_surface_variant` **40%**（BaseMediumLow = `#66FFFFFF`，一手源 `themeresources.xaml` L214；本文旧写 35% 无出处） | 无 | 无 |
| **Checked** | **强调色** | Transparent | 白 ✓ |
| CheckedPointerOver | 强调色提亮（Accent Light1） | — | 白 ✓ |
| CheckedPressed | 强调色压暗（Accent Dark1） | — | 白 ✓ |
| **Indeterminate** | **强调色** | Transparent | 白 — |
| Disabled | 上述 × disabled_opacity | 同上 | 白 × alpha |

### 交互

- 点击 → toggle。默认 **两态循环**（Unchecked ↔ Checked，UWP 语义）；
- `allow_indeterminate` = true 时**三态循环**（Unchecked → Checked → Indeterminate → Unchecked）。

### 内容槽（2026-11-06）

与按钮同一套规则（参 `docs/DEV_GUIDE.md` §2.6）：节点下有子节点时，子节点占据**列 1**
（勾选框右侧那一列，与标签同起点），标签不再绘制、但仍是无障碍名字。
量测按子节点尺寸（下限仍为 120×32），`arrange` 把子节点排进列 1，`paint` 走 `render_chrome`
只画选框本体 —— 复选框里放富标签（多行说明、链接）因此不需要另造控件。

---

## 37 · NumberBox（MetroNumberBox）

> 数据源：`reference/microsoft-ui-xaml/dev/NumberBox/`（NumberBox.cpp + NumberBox.xaml，**开源**）。

> 高度：**单行控件统一 32**（`sizes::CONTROL_HEIGHT`；参 Ether `DECISIONS_2026-12-04` §6）。

### 结构与尺寸

```
┌ Header（可选）───────────────────────────────────────────┐
│ ┌ 文本 ────────────────┬───┬───┬───┐                     │
│ │ 数字（Padding 10,6,6,5）│ ▲ │ │ ▼ │  ← Spin 区 72 宽    │
│ └──────────────────────┴───┴───┴───┘                     │
└──────────────────────────────────────────────────────────┘
```

| 项 | 值 |
|---|---|
| MinWidth | **120**（NumberBoxMinWidth） |
| SpinButtonsColumn | **72**（SpinButtonsVisible 态） |
| SpinButton MinWidth | **32**（NumberBoxSpinButtonStyle） |
| 分隔线 | `NumberBoxSpinButtonBorderThickness` `0,1,1,1` → 两按钮间 1px |
| 步进 | SmallChange（默认 1）；Minimum/Maximum（默认 ±∞ = 无界） |
| 模式 | Compact（并排）/ Popup（弹层，首期仅 Compact） |

### 行为

- 上/下按钮 → `Value ± SmallChange`，**夹紧到 [Minimum, Maximum]**（RepeatButton 按住重复语义，Kanesumi 首期单击）。
- 文本编辑：仅接受数字/小数点（唯一）/负号（开头）；Enter/失焦 → 解析 + clamp 回值域。
- 聚焦 → 全选（TextBox 语义）；失焦 → 提交。

### Kanesumi 适配

- chevron 三角自绘（V7 不依赖 Segoe MDL2 glyph E70E/E70D）；
- 数字格式化：整数去小数点（`3` 而非 `3.0`）。

---

## 38 · AutoSuggestBox（MetroAutoSuggestBox）

> 高度：**单行控件统一 32**（`sizes::CONTROL_HEIGHT`；参 Ether `DECISIONS_2026-12-04` §6）。

> 数据源：`reference/microsoft-ui-xaml/dev/AutoSuggestBox/`（AutoSuggestBoxHelper.cpp + 模板，**开源**；
> Helper 只处理键盘导航，主体 TextBox 闭源）。

### 结构与尺寸

```
┌ Header（可选）─────────────────────────────────────────┐
│ ┌ TextBox ───────────────────────────┐                 │
│ │ 文本 / 占位                         │                 │
│ └────────────────────────────────────┘                 │
│ ┌ SuggestionsPopup（MaxH 300）───────────────────────┐  │
│ │  [建议项 40px，Padding 12]                          │  │
│ │  [建议项 40px]                                     │  │
│ └────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────┘
```

| 项 | 值 |
|---|---|
| 建议列表 MaxHeight | **300**（AutoSuggestListMaxHeight，OS 值） |
| 建议项高 | **40**（ListViewItem，参 CONTROL_SPEC §7） |
| 建议项 Padding | **12** |
| 面板边框 | AutoSuggestListBorderThemeThickness **1**；底色 ChromeMediumLow → surface_variant |

### 行为

- 输入变化 → 过滤建议（`suggestions.contains(query)`）+ 展开弹层；空文本不弹（IsSuggestionListOpen false）。
- **键盘导航**：Up/Down 移动高亮（循环）；Enter 提交高亮项（无高亮则提交当前文本）；Esc 关闭。
- 点击建议项 → 提交 + 关闭。
- 高亮 = **中性**（参 §5 规律 5，非强调色）。

> Kanesumi 实现：建议源由宿主 `set_suggestions` 注入（纯逻辑过滤，上限 50 防爆栈）；
> 弹层复用 ListView 语义渲染。

---

## 39 · MenuFlyoutSubItem / RadioMenuFlyoutItem（MetroDropdownMenu 级联）

> 数据源：`reference/microsoft-ui-xaml/dev/RadioMenuFlyoutItem/`（RadioMenuFlyoutItem.cpp，**开源**）。
> MenuFlyoutSubItem 为 MenuFlyout 原生嵌套（闭源）；RadioMenuFlyoutItem 依赖级联容器。

### MenuFlyoutSubItem（二级级联）

- 顶层项带 `submenu: Vec<MenuItem>` → **悬停自动展开**二级面板（悬停其它项或离开两个面板时收起，穿过面板间隙时保持展开）；
- 子菜单面板默认在父项右侧、与父项上缘对齐，右边空间不足时翻左。下拉菜单留 2 pt，右键菜单贴住父面板。
- 子菜单项命中返回 `(parent, child)` 路径（`MenuPath`）；
- 渲染：父项右侧 chevron-right 指示；子菜单项同 MenuFlyout 规格（项高 32、悬停中性高亮）。

### RadioMenuFlyoutItem（单选组）

- 菜单项带 `radio_group: Option<String>` → 同组内**勾选互斥**（选一项自动取消其它）；
- 已勾选项重选不取消（UWP RadioMenuFlyoutItem 语义：`InternalIsChecked` 阻止用户取消）；
- 组名基于字符串；顶层与子菜单内均可出现（组作用域 = 所在菜单层）。

### 视觉

| 态 | 指示 |
|---|---|
| 未勾选 | 勾选列留空 |
| 已勾选 | 勾选列内画勾（自绘折线 `kanesumi_canvas::glyph::check`，4 个三角；不用字体 `U+2713`，参 glyph.rs 头注的 codepoint 政策） |

> **勾选列对齐（2026-11-06）**：勾选列只在「菜单里存在可勾选项」时出现，且对**每一项**都预留，
> 因此勾与不勾的文字起点一致。旧做法是应用在标签里拼「✓」前缀 —— 勾了的行文字整体右移一格，
> 一列命令的下缘看得出错位；现在应用不该再拼前缀（`CONTROL_MATRIX` 的取图证据见
> `kanesumi-gallery/examples/menu_states_snapshot.rs`）。

---

## 40 · CommandBarFlyout（MetroCommandBarFlyout）

> 数据源：`reference/microsoft-ui-xaml/dev/CommandBarFlyout/`（CommandBarFlyout.cpp + 模板，**开源**）。

### 结构与尺寸

```
┌ [40×40][40×40][40×40][40×40] ┐   ← 横向命令条（TextCommandBarFlyout 默认四命令）
└──────────────────────────────┘     边框 1px、按钮 40×40、图标 16
```

| 项 | 值 |
|---|---|
| 按钮 | **40×40**（CommandBarFlyoutAppBarButtonStyleBase Width/Height=40） |
| 图标 | 16px 居中 |
| 边框 | CommandBarFlyoutBorderThemeThickness **1** |
| 底色 | 系统 chrome → Kanesumi `surface_variant` |
| 默认命令 | Copy / Cut / Paste / Select All（TextCommandBarFlyout） |

### 行为

- **选中文本时浮出**（TextCommandBarFlyout 语义）；默认贴选区**上方**水平居中；
  上方不足翻到下方；左右收拢不越屏。
- 按钮 PointerOver = 中性高亮（HighlightListLow 白 10%）。
- **无遮罩**（轻量工具栏不压暗背景，区别于 DropdownMenu）。
- 点命令按钮 → 返回动作（Copy/Cut/Paste/SelectAll）；点外关闭。

### Kanesumi 适配

- 命令图标用标准 Unicode 字形（⧉/✂/★ 等，思源黑体包含），不依赖 MDL2；

---

## 41 · Repeater（MetroRepeater 虚拟化布局引擎）

> 数据源：`reference/microsoft-ui-xaml/dev/Repeater/`（FlowLayout.cpp + ItemsRepeater.cpp，**开源**）。

### 定位

WinUI `ItemsRepeater` 是**元素工厂 + 回收复用**（59 个 cpp）。Kanesumi 状态驱动渲染
无保留视觉树、无 DOM 复用，移植其**虚拟化核心**：给定视口 + 滚动偏移，只计算
应渲染的条目范围与矩形 —— 长列表不再全量遍历/绘制，避免掉帧。

### 布局模式

| 模式 | 对应 WinUI | 行为 |
|---|---|---|
| **Stack** | `StackLayout` | 单轴等尺寸堆叠（横/纵） |
| **UniformGrid** | `UniformGridLayout` | 等宽网格（GridView / 磁贴） |

### 几何

| 项 | 公式 |
|---|---|
| 内容主轴长 | `item_count × (item_extent + spacing) − spacing` |
| 可见范围 | `first = floor(offset/stride)`；`last = ceil((offset+viewport)/stride) − 1`；滚过末尾 → None |
| 条目矩形 | 主轴位置 `index × stride − offset`；Grid 模式含列/行换算 |
| 命中 | 视口内点 + offset 还原 → 条目索引（空白间距不命中） |
| scroll_into_view | 已可见不动；在上方 → 滚到上缘；在下方 → 底边贴视口底（最小滚动） |

### 应用

- `MetroList` 已改用 `virtualizer()`（`visible_range` 只渲染视口内行）；
- TabView / TreeView / Grid 长列表可复用同一引擎。

---

## 42 · ScrollView / ScrollPresenter（MetroScrollView 滚动容器）

> 数据源：`reference/microsoft-ui-xaml/dev/ScrollView/`（ScrollView.idl + ScrollPresenter.cpp，**开源**）。

### 定位

WinUI `ScrollView`/`ScrollPresenter` 是富交互滚动容器（惯性、Chaining、Railing、缩放）。
Kanesumi 移植**纯状态 + 几何**：offset 夹紧、滚动条拇指/轨道几何、滚轮路由、
可选弹簧平滑滚动。宿主渲染内容时以 `content_offset` 平移 + 视口裁剪。

### 尺寸

| 项 | 值 |
|---|---|
| `max_offset` | `ExtentHeight − ViewportHeight`（内容超视口才可滚，对齐 ScrollableHeight） |
| 滚轮离散步 | **48px/格**（正典 §Ⅴ：3 行 × 16px，对齐合成器 Axis discrete） |
| 滚动条宽度 | **8px**（UWP ScrollBar 常规宽） |
| 拇指最小长 | **24px**（避免内容极长时拇指缩为点） |

### 行为

- `ScrollMode`：Auto / Enabled / Disabled（Disabled 阻塞滚动）；
- `ScrollBarVisibility`：Auto（可滚时显示）/ Visible / Hidden；
- 滚动条让位：默认内容右缘让出 `轨道宽 8 + 间距 4 = 12`；
  `with_overlay_scrollbar(true)` 改为**浮层**（内容全宽，拇指叠在右内边距上，缺省 false 不变）。
  Gallery 的页面滚动器用它让通栏横幅 / 窄档流体卡片贴到窗口右缘（dg-10 §一 / §四-2）；
- 滚动条拇指：大小 = `视口/内容 × 轨道长`（下限 24），位置 = `offset/max_offset × 轨道长`；
- 平滑滚动 = sokuou `SpringAnim`（UWP 用 Composition 惯性，Kanesumi 弹簧等价）；
- `scroll_into_view(item_pos, extent)`：已可见不动 / 上方滚到上缘 / 下方底边贴视口底。

---

## 43 · Slider（MetroSlider）

> 数据源：Windows SDK `DesignTime/CommonConfiguration/Neutral/UAP/10.0.26100.0/Generic/generic.xaml`
> （Slider 模板 + ThemeResources，**一手源**）。Kanesumi 移植**纯状态 + 几何**。
> 2026-10-18 更正：旧稿「拇指 20×20 取 Capsule、轨道左右各缩 15」无一手源依据——
> SDK 拇指是 8×24；PreContent / PostContent 15 是**纵向**留白，不是横向缩进。
> 圆点拇指同时违反正典 §Ⅲ-1（无圆角、无曲线）。预览与取舍见 Ether `docs/research/slider_redesign/`。

### 定位

连续数值输入（音量 / 亮度 / 色温）。`MetroSwitch` 是布尔离散，本控件补连续档。

### 尺寸

| 项 | 值 |
|---|---|
| 轨道高 | **2**（SliderTrackThemeHeight） |
| 拇指 | **8×24 直角**（`HorizontalThumb` Width 8 / Height 24；SDK 模板 CornerRadius 4 不取，正典 §Ⅲ-1） |
| 水平整体 MinHeight | **32**（SliderHorizontalHeight） |
| 轨道横向 | **占满控件宽**；拇指中心行程左右各让 4（半个拇指），0 / 100 时拇指恰贴控件边 |
| Header | 可选项；Margin **0,0,0,4**（SliderHeaderThemeMargin）；滑杆区在 Header 之下（轨道中线 = 底部 32 区中线） |
| 默认 MinWidth | **120**（对齐 NumberBox MinW） |

### 颜色（generic.xaml ThemeResources）

| 角色 | SDK 资源 | Kanesumi 映射 |
|---|---|---|
| 轨道底 | SliderTrackFill = BaseMediumLow（0x66） | `on_surface` × **0.4** |
| 悬停轨道底 | SliderTrackFillPointerOver = BaseMedium（0x99） | `on_surface` × **0.6** |
| 按下轨道底 | SliderTrackFillPressed = BaseMediumLow | 同静止 0.4 |
| 填充段 | SliderTrackValueFill = HighlightAccent | `primary`（各状态不变） |
| 拇指 | SliderThumbBackground = ForegroundAccent | `primary` |
| 悬停拇指 | SliderThumbBackgroundPointerOver = ChromeAltLow | `on_surface` |
| 按下拇指 | SliderThumbBackgroundPressed = ChromeHigh | `on_surface` 与 `surface` 各半（中灰） |
| Disabled | DisabledChromeDisabledHigh | 整体 × 0.38 alpha（通用铁律 §通用规律 3） |

旧映射「轨道底 = `surface_variant`」在亮色下是 #F0F0F0 画在 #FFFFFF 上，几乎不可见，已废。

### 行为

- 状态驱动：`value ∈ [min, max]`，`set_value` 夹紧；`fraction()` = `(value−min)/(max−min)`。
- **点击即跳**：在命中区按下 → 直接置值到点击 x（UWP 默认 Slider 点轨道跳值）。
- **拖动**：`press` 记录拖动中，`drag_to` 连续更新；超出行程夹紧。
- 命中区 = 轨道全宽 × 以轨道为中线的 32 高。
- 纯色无渐变，**全部直角**（轨道、填充段、拇指）。

---

## 44 · CandidateWindow（MetroCandidateWindow · IME 候选窗）

> 数据源：**无平台公开规格**（Win10 微软拼音「新体验」候选窗，微软未发布几何文档）。
> 几何/状态/交互由 Kanesumi 定夺，完整产品规格见 `CEYBOARD_SPEC.md` §Ⅲ/§Ⅳ。
> 本控件**纯展示**（内容注入 / 高亮态 / 翻页态），候选生成与选词逻辑全在引擎层（Ceyboard），
> 控件不持输入法状态。参 CEYBOARD_SPEC §Ⅷ「Kanesumi 只负责画，Ceyboard 负责想」。

### 定位

Ceyboard 候选词窗口（`ETHER_ROLE=candidate`，input-method popup surface）。
**横排单行候选**（微软拼音「新体验」横排模式）：候选词横向延伸，preedit 拼音
**不显示在候选窗**（内联文本字段，合成器 text-input 桥接）。每页 9 项。

### 形状（CEYBOARD_SPEC §Ⅲ.1）

| 项 | 值 |
|---|---|
| 圆角 | **`Square`（直角）** |
| 边框 | **无**（transparent） |
| 阴影 | **无**（深度靠明暗） |
| 面板底色 | `surface`（不透明） |
| 透明度 | 不透明（无磨砂） |

### 结构（横排单行）

```
┌──────────────────────────────────────────┐
│ 1.你好  2.尼豪  3.泥蒿  4.逆好  …   ›    │
└──────────────────────────────────────────┘
```

- 每候选 = 序号 + 词横向排列；高亮项以 `primary` 色块包裹。
- preedit 不占候选窗空间。

### 尺寸（CEYBOARD_SPEC §Ⅲ.3）

| 项 | 值 | 状态 |
|---|---|---|
| 面板左右内边距 | 8px | 定 |
| 面板上下内边距 | 4px | 定 |
| 候选行高 | 32px | 定（对齐 Slider 32 / 列表行高惯例） |
| 序号宽 | ~10px（+2px 间隙） | 定 |
| 候选词字号 | 16px（body_large） | 参考 |
| 候选间距 | 10px | 定 |
| 面板最大宽度 | 480px（超省略） | 参考 |
| 面板高度 | 单行 40px | 定 |

### 颜色与状态（CEYBOARD_SPEC §Ⅲ.4）

| 态 | 序号 | 候选词前景 | 行背景 |
|---|---|---|---|
| Normal | `on_surface` 50% | `on_surface` | 透明 |
| Highlight | `on_primary` | `on_primary` | **`primary`** |
| Pressed | — | — | `primary` + press_tint |

preedit 不显示在候选窗（拼音内联文本字段）；高亮块 = 序号 + 词一体 primary 底。
颜色切换 = **瞬时硬切换**（通用规律 1：`DiscreteObjectKeyFrame`，无颜色过渡）。

### 动画（CEYBOARD_SPEC §Ⅲ.5）

| 场景 | 动画 |
|---|---|
| 弹出 | `Progress` 驱动，0.25s Quadratic/EaseOut |
| 高亮切换 / 翻页 | 瞬时 |
| 关闭 | Fade out 0.2s（可选） |

> 铁律：动画只动视觉属性（位移/透明），不动布局；进度驱动，无时间线（AnimRules §III）。

### 行为（CEYBOARD_SPEC §Ⅳ）

- 键盘：数字 1–9 选第 N 候选；空格选高亮；回车提交高亮；↑/↓ 移高亮（边界翻页）；
  PageUp/PageDown 或 +/− 翻页；Esc 取消组合态。
- 鼠标：左键点候选项提交；滚轮翻页。
- 位置：锚定文本字段光标矩形（parent_geometry + popup 光标矩形）；空间不足向上翻；
  位置随光标即时更新。
- 密码字段（content_hint = Password）：不弹候选窗、不外发周边文本。

### 控件 API（纯展示）

```
MetroCandidateWindow {
    candidates: Vec<String>    // 候选词（一页 ≤ 9，横排单行）
    highlighted: Option<usize> // 高亮下标
    page: usize                // 当前页（0-based）
    has_prev / has_next        // 翻页指示
    open: bool                 // 可见性（弹层开关）
    // render(theme, engine, rect, scene)
    // hit_candidate(rect, pos) -> Option<usize>
    // popup_size() -> Size（横排单行，供 popup surface 定位）
    // item_width(i) -> f32（单候选宽估算）
}
```

- 内容注入：引擎层（Ceyboard）填充 candidates / highlighted / page；
  控件只画 + 命中，不产生候选。选词/翻页由引擎层把结果写回本控件状态。
- **无 preedit 字段**：拼音内联文本字段（合成器 text-input 桥接），候选框只显示候选词。

### Kanesumi 适配

- 深色桌面 `surface`；高亮用 `primary`（列表类「选中用强调色」，通用规律 5）。
- CJK 安全：序号 = 数字键 1–9，候选词 UTF-8 边界不劈码点。
- 横排单行：面板最大宽度 480px，超出右缘省略截断（`TextOverflow::Ellipsis`）。

---

## 45 · CalendarView（MetroCalendarView）

> 数据源：**OS UWP 一手源**（本机 Windows SDK 10.0.26100.0）。
> 模板与尺寸：`generic.xaml` `CalendarViewDayItemRevealStyle`（L16137）、`CalendarViewRevealStyle`
> （L16180，头行 40 / 星期行 38 / `CalendarItemBorderThickness` 2 / `BorderThickness` 1）。
> 笔刷：`themeresources.xaml` `CalendarView*` 键（暗 L744-769 / 亮 L4660-4685）。
> 实现：`kanesumi-controls/src/calendar_view.rs`。日期算法自带（proleptic Gregorian），不引依赖。

### 定位

月历控件（UWP `CalendarView`）。三级 `DisplayMode`：

```
Month（日格 7×6） ──点头部──▶ Year（12 月 4×3） ──点头部──▶ Decade（12 年 4×3）
      ◀──选中日/月──────────────┘        ◀──选中年──────────┘
```

### 尺寸（一手源）

| 项 | 值 | 源 |
|---|---|---|
| 日格 MinWidth / MinHeight | **40 / 40** | `CalendarViewDayItemRevealStyle` |
| 日格 Margin | **1**（绘制落 38×38 内） | 同上 |
| 头行高 | **40** | 模板 `RowDefinition Height="40"` |
| 星期行高 | **38** | 模板 `RowDefinition Height="38"` |
| 日格区 | **7 × 6**（42 格） | `MonthView` 网格 |
| 头部列宽比 | **5 : 1 : 1**（标题 / 上月 / 下月） | 模板列定义 |
| 年 / 十年视图 | **4 × 3**（12 项，各占日格区） | `CalendarPanel` |
| 视图固有尺寸 | **280 × 318**（7×40, 40+38+6×40） | 由上式推导 |
| 日格字号 / 星期字号 | body / caption | `CalendarItemForeground` 用 `CaptionTextBlockStyle` |

### 颜色与状态（一手源 → 令牌）

| 态 | 底色 | 前景 | 源键 |
|---|---|---|---|
| 本月普通 | 透明 | `on_surface` | `CalendarItemForeground` = BaseHigh |
| 溢出月（非本月） | `track_subtle`（弱化） | `on_surface_variant` | `OutOfScopeForeground/Background` |
| 悬停 | `surface_variant` | `on_surface` | `HoverBorderBrush` = BaseMediumLow 40% |
| **今天** | 透明 | `primary` | `TodayForeground`（强调色描边，`IsTodayHighlighted`） |
| **选中日** | **`primary` 填充** | `on_primary` | `SelectedBorderBrush` = HighlightAccent |
| 键盘游标（聚焦） | 透明 | — | `focus_stroke` 2px 描边 |
| 年 / 十年选中项 | `primary` 填充 | `on_primary` | 同上 |

颜色切换 = 瞬时硬切换（通用规律 1）。叠加顺序：底 → 今天描边 → 选中填充 → 游标。

### 行为

- 点日格 → 发 `DateSelected(Date)`；点到溢出（上下月）日格会**先切到对应月**再选中。
- 点头部标题逐级上升 `Month → Year → Decade`；年 / 十年视图点月 / 年逐级返回。
- 键盘：←/→ 移一日、↑/↓ 移一周、Enter/Space 选中游标日；PageUp/PageDown 换月。
- 滚轮：正 `dy` 换下一月（年 / 十年视图按月 / 十年步进）。
- 周起始日可配（`week_start`，0 = 周一，默认周一）。

### Kanesumi 适配

- 颜色一律走 `ThemeColor` / `MetroTheme` 令牌，深浅两档通用。
- 「今天」由调用方传入（控件不读系统时钟，便于测试）。
- 挤小时 `render` 成对 `push_clip/pop_clip` 裁到自身 rect（COMPOSITION 容器契约）。

### 控件 API（元素树）

```
MetroCalendarView {
    displayed: Date            // 显示月
    selected: Option<Date>     // 选中日
    today: Option<Date>        // 「今天」（调用方传入）
    display_mode: CalendarDisplayMode  // Month | Year | Decade
    week_start: u8             // 0=周一 … 6=周日
    // Widget：点日格 → emit DateSelected(Date)
}
```

---

### 时钟弹层（MetroCalendarFlyout）

供时钟入口使用的单层月视图，沿用 Ether 时钟预览 `pClock()` 与裁定 §182、§183。
它复用 `MetroCalendarView` 的公历、显示月和选中状态。调用方供给时间、日期、今天、
设置链接文案和悬停状态，并负责定时、弹层锚点和设置动作。

- 弹层 360 × 446，头部 20，星期行 28，网格为 7 列 × 6 行，每格 48 × 40。
- 周一开头，月外格为空。今日整格用强调色填充并沿用白字，其他选中日用次级表面色。悬停日格保持原样。
- 左右三角按钮按下并在同一按钮上释放才翻月。点月标题不切换显示层级。
- `MetroCalendarView` 与 `MetroCalendarDatePicker` 的原入口继续使用 UWP 模板。

## 46 · CalendarDatePicker（MetroCalendarDatePicker）

> 高度：**单行控件统一 32**（`sizes::CONTROL_HEIGHT`；参 Ether `DECISIONS_2026-12-04` §6）。

> 数据源：**OS UWP 一手源**（Windows SDK 10.0.26100.0）。
> 模板与尺寸：`generic.xaml` `CalendarDatePicker`（L16671，`BorderThickness` 取自
> `CalendarDatePickerBorderThemeThickness` = 2，底 `MinHeight` 32，`DateText` Padding `12,0,0,2`，
> 日历字形 `E787` FontSize 12 / 列宽 32）。
> 笔刷：`themeresources.xaml` `CalendarDatePicker*` 键（暗 L727-743 / 亮 L4643-4659）。
> 实现：`kanesumi-controls/src/calendar_date_picker.rs`。弹层里放 `MetroCalendarView`。

### 定位

类 ComboBox 的日期选择触发器：显示选中日期（未选显示占位「选择日期」），点击 / 键盘打开
弹层里的 `MetroCalendarView`；选中后关闭弹层并发 `DatePicked { owner, date }`。

### 尺寸（一手源）

| 项 | 值 | 源 |
|---|---|---|
| 边框粗细 | **2** | `CalendarDatePickerBorderThemeThickness` |
| 触发器最小高 | **32** | 模板 `Background` `MinHeight="32"` |
| 文本左内边距 | **12** | `DateText` `Padding="12,0,0,2"` |
| 日历字形列宽 | **32**（字形 12px） | 模板第 3 列 `Width="32"` |
| 文本右让位 | 8 | 模板列间隙 |

### 颜色与状态（一手源 → 令牌）

| 态 | 底 / 边框 | 前景 | 源键 |
|---|---|---|---|
| Normal | `control_fill` / `control_stroke` | 占位 `on_surface_variant`；已选 `on_surface` | `Background`/`BorderBrush`/`TextForeground` |
| 悬停 | `surface_variant` | 同上 | `BackgroundPointerOver` |
| 聚焦 / 展开 | `control_fill` + `focus_stroke` 2px | 同上 | `BackgroundFocused`（AccentLow 衬底） |
| 禁用 | `control_fill` × `disabled_opacity` | `on_surface_variant` | `BackgroundDisabled` |
| 日历字形 | — | `on_surface_variant` | `CalendarGlyphForeground` = BaseMediumHigh |

### 行为

- 点击 / Enter / Space / Down → 打开弹层（默认锚在触发器下方，放不下自动上翻）。
- 弹层内选中日 → 发 `DatePicked { owner, date }` 并关闭；框架把焦点交还触发器。
- 已展开时再次激活 → 收起；点外部 / Esc → 框架关闭并发 `PopupClosed`，控件复位展开态。
- 展开期间触发器呈「按下」外观（与 DropDownButton 同）。

### Kanesumi 适配

- 颜色一律走 `ThemeColor` / `MetroTheme` 令牌，深浅两档通用。
- 日历字形为 Kanesumi 自绘（外框 + 顶栏 + 两挂环），不依赖符号字体。
- 弹层是覆盖层上的独立节点（参 `ELEMENT_MIGRATION.md` §8），动作带 `owner` 由 App 分派。

### 控件 API（元素树）

```
MetroCalendarDatePicker {
    selected: Option<Date>     // 选中日（None = 占位）
    today: Date                // 「今天」（调用方传入）
    placeholder: String        // 默认「选择日期」
    // Widget：emit DatePicked { owner, date }（来源 id = 弹层面板）
}
```

---

## 47 · MetroTile（磁贴 / Start Tile）

> 数据源：**Win8 / Win10 开始屏幕版式**（Metro 遗产，非 WinUI；`PORT_ROADMAP.md` §控件表记
> MetroTile「无源」）。尺寸档取 `Ether-main TILES_DESIGN.md` §3（Mini 1×1 / Standard 2×2 /
> Large 4×2，只横向延长，高恒 ≤ 2）。实现：`kanesumi-controls/src/metro_tile.rs`。

### 版式（2026-10-01 按 Win10 重排）

| 档 | 图标 | 标题 | 动态内容 | 徽标 |
|---|---|---|---|---|
| **Mini 1×1** | 居中，占短边 **40%** | **无** | 无 | 右下 |
| **Standard 2×2** | 居中，占短边 **40%** | 左下，单行省略 | 单条预览（标题之上） | 右下 |
| **Large 4×2** | 居中，占短边 **40%** | 左下，单行省略 | 最多 3 行（自标题向上） | 右下 |

- **图标居中**：矩形 = 磁贴短边 × 0.4，几何中心与磁贴中心重合；按原图宽高比等比缩放置入
  （不裁切、不设 1.0 上限——调用方负责提供足够分辨率）。
- **标题左下**：左、下内边距各 **8px**；字号 = `typography.caption`（13px / 18px 行高），
  单行省略（`Scene::label`）。小磁贴（Mini）不画标题。
- **徽标角标**：20×20 方块，右、下各留 6px（**右下角**，Win10 开始屏幕角标位）；数字用
  `typography.label` 居中，底色 `colors.primary`、字色 `colors.on_primary`。
- 动态内容（Live Tile）为次级信息，用 `Color::WHITE × secondary_opacity`；Standard 的
  单条预览叠在标题之上，Large 的内容行自标题行向上堆叠。

> ⚠ 旧版式（图标左上、标题紧贴图标下方、徽标右上）为 Kanesumi 早期权宜，**已废止**；
> 与 Win10 开始屏幕不符。若再出现「图标左上」即回归。

### 颜色与状态

| 项 | 值 |
|---|---|
| 底 | `base_color`（manifest 单一基调色；Chorus harmonize 前可直用） |
| 悬停 / 按压 | `indication.hover_tint` / `indication.press_tint` 叠层（硬切换） |
| 图标 | `icon_tint`（默认白，Lumia 磁贴风格）；无 tint 时保留原色 |
| 圆角 | `theme.tokens.corner_radius` |

### 尺寸

- 固有尺寸（元素树）= 跨单元数 × 单元边长 64 + 单元间隔 8 ×（跨单元数 − 1）：
  Mini **64×64**、Standard **136×136**、Large **280×136**。参 `TileSize::cells`。
- 控件只在给定 `rect` 内渲染；rect 由网格（`UniformGrid` / `TileWall`）分配。

### 行为

- 激活：点击 / Enter / Space → emit `TileClicked`；命中测试 = `rect.contains(pos)`。
- 可聚焦（`focusable = true`），无障碍角色 `Button`，名称 = 标题。
- 渲染整体夹进 `rect`（成对 `PushClip` / `PopClip`），压低尺寸不越界。

### 控件 API

```
MetroTile {
    size: TileSize             // Mini | Standard | Large
    base_color: Color          // 基调色
    icon: Option<Icon>         // 透明 glyph（with_svg / set 图标）
    icon_tint: Option<Color>   // 默认白
    label: String              // 标题（Mini 不显示）
    state: ControlState
    live: TileLive             // None | Badge(u32) | Preview(String) | Lines(Vec<String>)
    // Widget：emit TileClicked
}
```

---

## 48 · ToolTip（ToolTip 参考 · 框架行为）

> 数据源：`microsoft-ui-xaml` ToolTip 模板（`A2:13245-13261`，`A1:101/722-726`），
> 见 `docs/research/2026-09-22_controls.md` §5.1。计时数值取 Ether `INTERACTION_CANON` §Ⅲ
> （`kanesumi-core/src/interaction.rs`：初始 500 ms、再现 100 ms、消失 5 s），**只引用常量**。
> 实现：`kanesumi-element/src/widgets/tooltip.rs`（气泡）+ `Tree` 的提示计时 / 挂载。

### 语义

工具提示是**框架行为**，不是控件自持状态。应用给任意元素挂文字：

```rust
let id = tree.insert(col, MetroButton::new("全屏"));
tree.set_tooltip(id, "全屏 (F11)");   // 空串 = 清除；clear_tooltip(id) 等价
```

之后由框架负责显隐，应用无需（也不应）自己开弹层。

| 事 | 行为 |
|---|---|
| 触发 | 指针在元素上**静止**满初始延迟 500 ms；或**键盘焦点**停留在元素上满 500 ms（UWP 行为） |
| 再现 | 已有提示显示时移到相邻目标，延迟降为 100 ms |
| 消失 | 显示后 5 s 自动消失；指针离开、**任意按下**、键盘输入、失焦立即消失 |
| 位置 | 锚点**下方**（`PopupSide::Bottom`，间隙 4 px）；下方放不下则上翻，仍夹进弹层放置区 |
| 顶栏 / Dock | 矮表面由外壳放大 `popup_bounds` 并开 `xdg_popup`，现有弹层分离路径自动适用 |
| 焦点 | **不抢焦点**（弹层非模态、目标不改变焦点） |
| 输入 | **不吃输入**：`PopupSpec::passthrough = true`，命中测试恒假，点击穿透到下层；不参与轻触关闭 / Esc / 焦点陷阱 |

### 视觉（UWP 模板）

| 项 | 值 |
|---|---|
| 背景 | `ToolTipBackground` 暗 `#2B2B2B` / 亮 `#F2F2F2` → 主题 `surface_variant` |
| 前景 | `SystemBaseHighColor` → `on_surface` |
| 边框 | `SystemControlTransientBorderBrush` 黑 36%（暗）/ 14%（亮），粗细 **1** → 主题 `divider` |
| 内边距 | **`8,5,8,7`** |
| 字号 | **12**（`ToolTipContentThemeFontSize`）；行高 16 |
| 最大宽 | **320**（硬编码 `MaxWidth`）；超出按字换行，宽度不足 320 时随可用宽收缩 |
| 圆角 | `theme.tokens.corner_radius` |
| 动画 | 仅 `FadeIn/FadeOutThemeAnimation`（时长未在快照中；本实现暂不做淡入淡出） |

### API

```rust
// kanesumi-element（框架）
Tree::set_tooltip(id, text) -> ()
Tree::clear_tooltip(id) -> ()
Tree::tooltip_text(id) -> Option<&str>
Tree::tooltip_popup() -> Option<WidgetId>   // 正在显示的提示弹层（测试 / 外壳）

// kanesumi-controls 以控件库命名暴露气泡与常量
pub use tooltip::{MetroToolTip, TOOLTIP_GAP, TOOLTIP_MAX_WIDTH, tooltip_style};
pub const TOOLTIP_DELAY_MS / TOOLTIP_RESHOW_MS / TOOLTIP_HIDE_MS;   // 引用 interaction 正典
```

---



## MenuBar 标题宽度与自然量测（2026-10-28）

来源：COMPOSITION §强制契约1/3/6，以及Ether N2的第四个菜单头消失复现。
- 每项逻辑宽度为文字量测加左右内边距；total_width是同一逻辑宽度的累加。
- 自然量测得到的槽位必须能布局全部标题；可见性判定使用槽位内的相对逻辑宽度。
- 不在header几何累加中做物理像素吸附；缩放与表面原点不得改变自然宽下可见项数。
- 背景高亮可在绘制期把相邻边缘吸附到同一像素网格，保持无接缝。
- 真正不足的槽位只显示完整标题；绘制、命中和弹层锚点共用header_rects。
- 回归包含中文/英语四项、非整数原点、自然宽与真实窄槽，以及末项点击打开。

## 49 · 页面语法（form grammar · `Form` / `MetroFormLink`）

来源：`settings/src/window/grammar.rs`（这套版式的原始实现 —— 36 个页面逐项照抄预览页 CSS），
裁定 `DECISIONS_2026-10-05.md` §110。2026-11 提升到控件库：同一套结构此前由每个应用各写一遍，
settings 36 个自绘控件、librarian 15 个、launcher 10 个，重复劳动远大于差异。

### 存在理由

设置页 / 偏好页 / 表单页的结构高度重复：**分区标题 → 一行一个设置项 → 标签在上、控件在中、
说明在下**。这层结构不属于任何单个应用，属于「页面写作能力」。放在控件库里的意义是：
应用只声明「哪个分区有哪些行」，几何、间距、字号、颜色、动作全部由框架给出。

### 构件表

| 构件 | 产出 | 说明 |
|---|---|---|
| `Form::new(parent)` | 页列游标 | 不持有树，可与另建的容器交替使用 |
| `Form::page_title` | 标签 id | 28 Light，下距 20 |
| `Form::section(text, first)` | 标题标签 id | 20 Regular；首节上距 4，其余 36，下距 12 |
| `Form::toggle(label, checked, desc)` | 开关 id | 复用 `MetroSwitch`（带 On/Off 状态文本） |
| `Form::toggle_desc(label, checked, desc)` | (开关 id, 说明 id) | 说明恒建，供运行时改写 / 隐藏 |
| `Form::button(label, desc)` | (按钮 id, 说明 id) | 复用 `MetroButton` |
| `Form::labeled(label, control, desc)` | 控件 id | 任意控件走这里，不再各写三行结构 |
| `Form::info_item(label, value, desc)` | 值标签 id | 只读信息项 |
| `Form::note(text)` | 标签 id | 整宽次级色说明；**按列宽折行、不截断** |
| `Form::link(text, target)` | 链接 id | 强调色；投 `FormLinkClicked { target }` |
| `Form::row_block(mb)` | 容器 id | 行内子件自排水平的全宽行 |
| `Form::slider(label, value_text, …)` | (滑杆 id, 值 id) | 复用 `MetroSlider`，行高 32 |
| `form::related(tree, parent, sections, width)` | 栏容器 id | 「相关设置」栏；`width=None` 时随内容列拉伸 |
| `Form::block(mt, mb)` | 块容器 id | **唯一低级原语**：开一个新块并落「折叠后的」上外边距。上面每个语义块都是它的特例；应用写自定义行时也走它，不必自己算与上一块的间距 |

### 间距规则（必须照做）

CSS 相邻兄弟的垂直外边距**折叠**，取两者较大者；而元素树 Stack 的 margin 不折叠。故 `Form`
只为每个块落**上**外边距（= 与上一块折叠后的间距），并记住本块的 CSS 下外边距供下一块折叠。
按自己的算法加下外边距会得到「两倍间距」，逐页看都不对。

### 尺寸与颜色

- 尺寸全部来自 `kanesumi_core::sizes` 的页面语法族（`FORM_*`），本层不另立常量。
- 颜色只用令牌：`OnSurface`（标签 / 值）、`OnSurfaceVariant`（说明）、`Primary`（链接）、
  `Background`/`Surface`（由页面容器负责）。**页面语法层不出现任何字面色。**

### 动作

- 开关 → `SwitchToggled(bool)`（库动作，非应用自定义）。
- 按钮 → `ButtonClicked`。
- 链接 → `FormLinkClicked { target: Arc<str> }`；`target` 是应用自定义跳转键（如 `"display"`），
  由应用映射到自己的路由枚举 —— 控件层不依赖任何应用的路由类型。

### 布局铁律

左对齐单列，标签在上、控件在中、说明在下。**禁止 Win11 式「左标题右控件」**（§110）。
将来若确需那种排布，必须作为独立布局变体显式 opt-in，不得改本默认。

### 已知缺口（未实现，勿当成可用能力）

1. 行内联布局（左标题右控件）——无。
2. 行首图标槽（列表行图标）——无。
3. 整行可点（点标签也切换开关）——无；目前只有开关自身可点，命中范围是整个控件矩形。
4. `MetroRepeater` / `MetroTextField` 尚无元素树 `Widget` 实现，页面里暂不可用。

## 50 · 面板（panel · 顶栏浮层与侧栏容器）

来源：`settings/src/topbar/{control,audio,net,power}_panel.rs`（分别 994 / 1575 / 2698 / 1240 行），
`action_center.rs`（1213 行）。这五个面板目前各是一个**整块自绘的 `Widget`**：`paint` 里先
`scene.fill_rect` 铺底，再按手算矩形摆「图标 + 名称 + 数值 + 滑杆」的若干块，命中靠自持的
`PanelRegion` 枚举与悬停/按压字段。

### 结论：不需要新控件，需要**用页面语法重写**

面板的内容行与设置页的行同形（标签 + 控件 + 数值），差别只在容器：面板落地在一个浮层表面上，
不是滚动页面。所以面板 = **容器 + 页面语法的行 + 底部命令行**：

```text
MetroSurface（背景 / 圆角 / 裁剪）           ← 已有控件
  ├─ Form::section("音量")                    ← 页面语法
  ├─ Form::labeled(滑杆 + 数值)                或 Form::slider
  ├─ Form::toggle(...)
  └─ 命令行（Stack::row + MetroButton / MetroIconButton，右对齐）
```

这样一来：命中、悬停、焦点、Tab、无障碍全部由元素树与控件负责，面板不必再手算
`volume_block(rect)` 这类矩形，也不必自持 `PanelRegion`。

### 迁移判据

| 现状（整块自绘） | 迁移后 |
|---|---|
| `paint` 里 `scene.fill_rect(surface)` | `MetroSurface` 容器 |
| `volume_block(rect)` 等手算矩形 | `Form::labeled` / `Form::slider` 行 |
| `PanelRegion` 枚举 + 逐块 `contains` | 元素树命中（无枚举） |
| `pressed` / `mute_hover` 字段 | 控件 `ControlState` |
| 底部的「设置 / 锁屏 / 关机」按钮 | `Stack::row` + `MetroButton`，或 `Form::button` |

### 已知缺口（未实现，勿当成可用能力）

1. 面板的**尺寸自适配**：现有面板各自算 `panel_w()` / `panel_h()`，页面语法层只给内容尺寸，
   容器高度需由内容决定。`MetroSurface` 是否按内容撑开需在迁移时确认。
2. 面板出现的**位置与动画**（贴哪个角、从哪个方向展开）属外壳职责，不在本层。

---

## 51 · 表格行（table row · 可交互列表行）

来源：`librarian/src/window/views/list.rs`（847 行）。`ListRow` 与设置页的行不是一回事：

```rust
pub struct ListRow { index: usize, shared: SharedRef, pressed: Option<Point>, dragging: bool }
pub struct RowPointerDown { index: usize, modifiers: Modifiers }  // 逐列命中
pub struct RowToggleRequested(usize);                             // 展开三角
```

即：**选择态 / 拖拽阈值（4pt）/ 展开三角 / 逐列命中 / 修饰键**。`Form::list_item` 是静态的
「图标 + 标题 + 右侧次要文本」，套不上——硬套会把可交互性丢掉。

### 规格要点（已落地）

- 列定义：`ColumnSet` + `Column { header, width, align }`，`ColumnWidth::Px(f32) | Star`。
- 行状态：`Normal / Hover / Selected / Focused`，选中高亮取 `ThemeColor::SelectionTint`。
- 行首可选项：展开三角（有子项时才出现）、图标（16 档）。
- 命中：整行点击 = 选择；三角区域单独命中 = 展开；拖拽超过 4pt 转拖拽而非选择（参
  `docs/INTERACTION_CANON.md`）。
- 排序头：点击列头切换升/降序，箭头 12 档。

### 实装（`kanesumi-controls/src/table.rs`）

| 名字 | 作用 |
|---|---|
| `ColumnSet` / `Column` / `ColumnWidth` / `ColumnAlign` | 列定义，行与表头共享一份（`Arc`，逐行克隆只加计数） |
| `column_rects(columns, area)` | **唯一**列几何来源：绘制、命中、表头箭头都消费它 |
| `MetroTableRow` | 一行：三角槽 + 图标槽 + 多列文本 + 选中 / 悬停底 |
| `MetroTableHeader` | 列标题 + 排序箭头，点列头投意图 |
| `TableRowClicked { index, column }` | 点行身，带回行号与列号 |
| `TableRowActivated(usize)` | 双击 / Enter：打开 |
| `TableRowContextRequested { index, pos }` | 右键，`pos` 直接当菜单锚点 |
| `TableRowToggled(usize)` | 点展开三角（**不**同时触发选择） |
| `TableRowDragged { index, pos }` | 位移超 4pt 后松开：拖动，**不**触发选择 |
| `SortRequested { column, ascending }` | 点列头；同一列再点反序，换列从升序起步 |
| `paint_row(scene, theme, rect, &RowLook)` | **自绘容器复用**：不把行做成独立节点也能得到同一套行外观 |
| `column_at(columns, rect, x)` | 自绘容器判「点在第几列」，与行内命中同源 |

槽位恒占：不可展开的行也留 12 宽的三角槽、无图标的行也留 16 宽的图标槽，否则树里「有子项 /
无子项」两种行的名称左缘会错开（照抄 `librarian/src/window/views/list.rs` 的 `name_parts`）。

### 自绘容器怎么复用（虚拟化列表）

librarian 的列表是 `ItemsRepeater` + 自己按数据画行：一行不是独立控件，行内还有 rename 输入框、
条纹与框选。这类容器**不要**为了用控件把行改成子节点（会与虚拟化、原地改名打架），走
`paint_row` + `column_at`：

```rust
fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
    // 自己的容器语义（条纹 / rename 输入框）照旧先画，再调库里的行外观。
    paint_row(scene, ctx.theme(), ctx.rect(), &RowLook {
        columns: &self.columns,
        cells: &self.cells,
        indent: self.depth,
        expandable: self.is_dir,
        expanded: self.expanded,
        selected: self.selected,
        hovered: ctx.state().hovered,
        icon: self.icon.as_ref(),
    });
}
// 命中：column_at(&self.columns, rect, pos.x)
```

这样「控件版」与「自绘版」只有一份几何与一份视觉，不会随时间漂成两种长相。

### 未实现与归容器的部分

1. **`ColumnWidth::Fit` 未实现**：`Fit` 要「行与表头同宽」，而这只有容器先把各列内容量测一遍
   再下发给行才能做到 —— 行自己量自己的内容、表头量表头文字，两边必然对不上。等「列宽表」
   接口（容器前置量测 → 一份已解析宽度）落地再补；当前请用 `Px` 与 `Star`。
2. 键盘上下移动选中、左右折叠 / 展开、Home / End 归**容器**（行不知道自己的兄弟）。
3. 隔行底色（librarian 现状的 `nth-child(even)` 条纹）、列宽拖拽、虚拟化滚动都不在行内。
4. 行内重命名编辑框（列表行原地变输入框）未抽：它要持文本输入状态与 IME，属另一个控件。

### 与 librarian 现状的差异（迁移时会看到）

- 选中底：librarian 用强调色实底，本层用 `SelectionTint`（与 `MetroList` 统一）；选中行整行
  文本切主前景色，次级色不上强调底（否则糊掉）。
- 列间留 8pt 右内缩：否则「12 KB」与「Markdown 文档」会读成一串（本层实测发现）。


## 52 · 通知卡片（notification card）

来源：`settings/src/topbar/action_center.rs`（1213 行，通知中心面板）。现状是整块自绘：面板自己按
「应用名分组 → 组头 → 组内通知」手算矩形、逐条绘图标/标题/正文/时间/关闭叉，命中靠自持的区域枚举。

### 为什么不能直接用行语法

一行设置项是「标签在上、控件在下」的纵向块，而通知是**卡片**：左侧应用图标、右上关闭、中间两行
文本（标题/正文，正文按行数截断）、底部时间。它需要的语义行语法一个都没有：卡片内多列、右上角
角标按钮、正文行数上限、整卡可点但角标不可点（点关闭不能顺带打开应用）。

### 规格要点（待实现）

- **数据形态**（来自 `org.freedesktop.Notifications`，`ether-sysstate` 已订阅）：

  ```rust
  struct NotificationItem {
      id: u32,               // 关闭时回传
      app_name: String,      // 空串 → 「其他」
      summary: String,       // 标题，单行省略
      body: String,          // 正文，最多 2 行，超出省略
      timestamp: u64,
      icon: Option<Icon>,    // 应用图标（16/32 档），缺省用组图标
  }
  ```

- **分组**：按 `app_name`；组序 = 首次出现序（新的在上），组内按 `timestamp` 新在前。空应用名归「其他」。
  这条与 `group_history()` 现有实现一致，**抽到库里时行为逐字保持**。
- **卡片布局**：高由内容决定（图标 32 / 标题 14pt / 正文 14pt 次级色最多 2 行 / 时间 12pt），
  卡片间距 8，圆角取主题档，底色 `Surface`，悬停 `SurfaceVariant`。
- **命中分工**：卡片本体点击 = 打开来源应用并消去该条；右上关闭（24×24）单独命中 = 只消去。
  **关闭区域不得触发卡片点击**（与列表行「整行可点 + 行尾按钮」同一类陷阱）。
- **动效**：消去时高度收起 + 淡出（`Progress`，只动视觉属性，不触发量测重排）。
- **无障碍**：卡片 = `Button`，名 = `"{app_name}：{summary}"`，值 = 正文首行；关闭 = 独立 `Button`，名「关闭通知」。

### 状态

**未实现。** 在 `MetroNotificationCard` 落地前，通知中心面板继续用现有自绘实现；**不要**把它塞进
`Form::row_button`（会丢「卡片可点但关闭不可点」这条分工，且正文两行截断与时间行都没有位置）。


## MetroDock 定位线查询的兼容契约（2026-11-17）

- `indicator_rect(&DockSlotLayout) -> Rect` 保留旧签名与旧几何：图标左沿、图标底加 2、图标宽、`DOCK_LINE` 高。
  这是旧调用方的兼容入口，标记废弃但至少保留一个发布周期，参 `docs/API_STABILITY.md` §三。
- 新调用方与渲染使用 `try_indicator_rect(&DockSlotLayout) -> Option<Rect>`，直接返回轨道的 `slot.indicator`。
  被裁掉的槽返回 `None`，禁止拿旧入口推算可见定位线；旧入口不参与新渲染。
- 返回类型不得通过重录 API 快照原地改为 `Option`；新增入口同时保留旧入口。


## MetroDock 启动动效输入（2026-11-17）

消费方 launcher 的定位线呼吸周期为 1.0 s，图标轻跳周期为 0.9 s，必须能独立驱动。
新增 `set_starting_motion(breathe, jump)`，两个 0..1 相位由调用方的动画时基提供；非有限值归零，越界夹紧。
原 `set_starting_progress(progress)` 保留共同驱动两者的语义，不能让新输入悄悄改变旧调用方。
控件不创建时钟；非启动项的轻跳恒为零。


## 53 · 磁贴墙提供方兼容（tile wall provider profile）

> 缺口与 C0 真值：Ether `docs/research/m1115_tilewall/PROVIDER_REVIEW.md`。
> 完整契约与本件边界：`docs/research/tilewall_profile_20261117/SPEC.md`。
> 实现：`kanesumi-controls/src/navigation/tile_wall.rs`、`tile_wall_control.rs`。
> 2026-11-18 补滚动偏移 / 视口外预取 / 拖动基准，契约见
> `docs/research/tilewall_scroll_drag_20261118/REPORT.md`。

### 启用方式与默认

- 旧 `layout` / `MetroTileWall::render` / `cycle_size` / 公开签名与默认值不变。
- 兼容档必须显式启用：`MetroTileWall::set_compat_metrics(Some(metrics))`。
  未启用时控制器继续用 `TileWallMetrics::BASE`（`cell=70`、`gap=10`、`group_gap=70`、
  `title_band=72`、`margin_x=120`）。
- 不用给既有公开结构体加字段：4×2 只加 `TileWallSize` 变体（枚举已 `#[non_exhaustive]`）。

### 响应式度量

`TileWallMetrics::from_provider(cell, gap, group_gap, title_band, margin_x)` 接收应用
`tile_metrics::Metrics` 的五个字段；`columns` / `min_rows` / `bottom_band` 仍取本库缺省。
控制器在重排时把它传给 `TileWallInput.metrics`，应用不再在 launcher 侧补偏移或重写矩形。
C0（1280×752，两组 18+2 个 Standard）的 `margin_x = 1280×120/1366 = 112.4451`，
首格 `(112.4451, 201, 150, 150)`，第二组首格 `x = 1132.4451`。

### 兼容组头

- `TILE_TITLE_H = 40`、`TILE_TITLE_GAP = 8`（对应应用 `TITLE_H` / `TITLE_GAP`）。
- 标题带顶 = 组内最上磁贴顶 − 40 − 8；无磁贴组回落到组块顶。
- 文本用 `theme.typography.caption`、`theme.colors.on_surface_variant`，左对齐、单行省略，
  在 40 高带内垂直居中。C0 首组 caption 文本框 `y = 164`、高 18；`(200,170)` 读到「常用」。
- 按组入口：`compat_title_band` / `compat_title_rect` / `render_group_title`；
  `render_compat` 画兼容组头与磁贴底。组名只来自模型，空标题不画。
- 旧 `render` 继续画 15/20、`base_weight()`、`on_surface`、框高 20 的旧组头。

### 尺寸映射

| 应用 `TileSize` | 墙尺寸 | 单元 |
|---|---|---|
| `Mini` | `Small` | 1×1 |
| `Standard` | `Large` | 2×2 |
| `Large` | `ExtraLarge` | 4×2 |
| —（库内旧档） | `Wide` | 2×1 |

`Large` 仍是 2×2，`Wide` 仍是 2×1。`ExtraLarge` 宽 `4×cell + 3×gap`、高 `2×cell + gap`，
按应用 `find_large` 找横向相邻两个空闲宏单元放置。缺省循环仍是
`Small → Wide → Large → Small`；`ExtraLarge` 不进循环，循环落到它时回 `Small`。

### 滚动偏移

- 输入：`MetroTileWall::set_scroll(f32)`，读数 `scroll()`；夹到 `[0, layout.max_scroll]`，
  非有限值归零。每次 `relayout` 后把夹紧值写回，`set_groups` / `cycle_size` / `apply_move`
  不会悄悄丢滚动。
- 命中与绘制消费同一份 `layout`：磁贴 `rect` / `clip` / `hit` 一起按 `-scroll` 平移，
  控件不做「按指针平移去模拟滚动」的补偿。
- 不调用时 `scroll = 0`，旧 `relayout` / `layout` / `render` 逐命令不变。

### 视口外预取

- 输入：`MetroTileWall::set_overscan_cols(usize)`，读数 `overscan_cols()`；几何层入口
  `tile_wall::layout_with_overscan(input, cols)`。默认 0 = 旧输出逐字段不变。
- 1 列 = 组列步距（`group_width + group_gap`），视口左右各扩 `cols` 列。C0 的 20 枚在
  `cols = 2` 时全在（`app20` 的 `clip` / `hit` 为空矩形）；12 组 @1366 回 ≥ 3 组，
  含视口左右各一组。
- 预取槽位不参与命中；`render` / `render_compat` / `render_group_title` 跳过空裁剪，
  不为屏外几何发绘制命令。

### 拖动基准与落点

- `tile_wall::layout_without(input, group, index)`：摘除一枚后的**全量**布局（组索引不变，
  摘空的组保留 —— 删组是应用策略，与 launcher `remove_tile` 的唯一差别）。
- 控件入口 `layout_without(group, index)` / `drag_baseline()`（未拖动为 `None`）/
  `drop_target_at(pos)`（未拖动为 `None`）。
- `WallDropTarget` 三态：`InGroup { group, index }`（基准布局插入位）、`NewGroup { at }`、
  `Activated(String)`（落点即原位，按点击处理）。
- 判定照 launcher `tiles.rs::drop_target`：指针 x 落在某组 x 区间时，命中磁贴按左右半
  插前 / 后；组内空白（含标题带、组块底部）追加组尾；组间缝隙与墙两侧空白 → `NewGroup`。
- 旧 `release` 语义不变（仍按「被拖项还在原位」的静息布局判落点，墙外仍为 `Cancelled`）；
  需要旧 launcher 落点的调用方改用 `drop_target_at`。既有 `drop_target()` 无参、回
  `Option<(usize, usize)>`，故新入口加 `_at` 后缀。

### 本件不做

应用 C1、拖放结果类型、键盘默认行为、时间 / 动画 / GPU、从屏高自动推导度量、
C0 图与 12 份转录均不在本件范围（2026-11-18 补的三件也不含应用侧接线）。
## 54 · MetroDock 呈现几何与按槽绘制（2026-11-17）

由来：`MetroDock::render` 只消费 `DockRail::layout` 的**落定几何**，而旧 launcher 的 Dock 还有
两帧之间的中间态（`disp_x` / `start_off` 的逐槽位移、`plate_shown` 的板宽插值、`scroll_pos` 的
分数滚动、`line_from` 的线色插值）与逐槽损伤（`DockSpot` 只把悬停底记到一格）。本层把这两类
能力补进控件，消费方不再自己算偏移、插值或混色。

### 输入形状（`navigation::dock_rail::DockPresentation`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `plate_width` | `Option<f32>` | 完整板宽（含左右各 12 内边距）。`None` = 落定板宽；`0` = 收成无板。 |
| `plate_top` / `plate_height` | `Option<f32>` | 板顶 / 板高。`None` = 落定值；高夹到轨道高。 |
| `slot_offsets` | `Vec<(String, f32)>` | 逐槽水平位移；键按稳定 id，找不到再按 `#<source>`，两处都命中则相加。 |
| `scroll` | `Option<[f32; 2]>` | 每区**当前**滚动位置（单位 = 槽，可含小数）。整数目标仍由 `set_scroll([usize; 2])` 给。 |
| `line_progress` | `Vec<(String, f32)>` | 逐槽线色进度：`0` = `Divider`、`0.5` = `Primary`、`1` = `PrimaryHover`，两段内线性插值。缺省取 `indicator_kind` 的自然端点。 |

`DockPresentation::default()` 全是覆盖项缺省，套用后与落定几何一致。用
`MetroDock::set_presentation(Some(...))` 显式启用；`set_presentation(None)` 回到落定。

### 输出形状

- `MetroDock::presented_layout() -> DockPresentedLayout`：板 / 入口格 / 两区视口 / 计数格 /
  每槽 `rect`、`hit`、`icon_rect`、`indicator`、`line_progress`、`dx`。启动轻跳已并进
  `icon_rect`，消费方不再减偏移。`DockPresentedLayout::hit(pos)` 与呈现矩形同源。
- `MetroDock::render_slots(theme, engine, scene) -> Vec<DockCellDraw>`：按格绘制并返回
  `cell` / `rect` / `damage` / `commands`（`Scene.commands` 的半开区间）。格分
  `Plate` / `Entry` / `Slot { display, source }` / `Chip { zone, direction }`；槽位格包含
  悬停 / 按下 / 激活底、定位线、紧急点、计数徽标，入口格与计数格各自一份损伤。
  槽位损伤 x 只到本槽，徽标那 1 pt 上沿与轻跳已算进 `damage`。
- 板宽插值从「呈现后的板左沿 + 内边距」重新排内容，槽位随板收放，不是全体平移一个常量。
- 分数滚动的整数目标来自落定布局的 `before`；`scroll` 只给当前小数位置，偏移 =
  `(before − scroll) × 槽宽`。因此 `set_scroll([1, 0])` + `with_scroll([0.5, 0])` 就是
  「第 1 页目标、当前滚到半格」。

### 不变量（回归钉住）

1. **旧出口逐像素不变**：`render` / `set_items` / `layout()` / `indicator_rect` /
   `try_indicator_rect` 的签名与默认输出不变；`render` 永远走落定路径，即使
   `set_presentation(Some(...))` 也不读呈现输入。`DockRail::layout` 不改语义。
2. **控件内不出现 `Color::new`**：线色只用 `ThemeColor` 令牌与 `Color::lerp`；
   10% 叠色用 `Color::over`。新增通用算法才允许下沉 `kanesumi-core`。
3. **损伤按格**：`Slot` 的 `damage` 不越过本槽 x 范围（滚出视口的槽不产出），
   相邻槽 / 计数格 / 入口格的损伤互不重叠（板是整块背景，另行登记）。
4. **线色端点**：进度 `0 / 0.5 / 1` 必须分别等于 `Divider / Primary / PrimaryHover` 的
   token 解析值；`0.25` / `0.75` 是两段的中点。
5. **状态仍由控件产出**：悬停 / 按下 / 激活底、计数徽标、计数格、入口格、关闭幽灵、
   启动呼吸与轻跳都在控件里；消费方只给 `DockItem` 状态、`set_*` 输入与动画进度。

### 与旧 `MetroDock::render` 的关系

`render` 保留为「一次画完」的旧路径，供尚未接损伤的调用方原样使用；新调用方用
`render_slots` 拿逐格命令区间与损伤。两者共用同一份落定布局与 `DockPresentation`
缺省值，但 `render` 不消费呈现输入是有意为之：先保证迁移期间旧截图不变，再由调用方
显式切到新入口。

### 未做 / 边界

- RTL 仍与 LTR 同几何（沿用 `DockDirection` 的 TODO），呈现层不做镜像。
- 呈现 `hit` 只在 `presented_layout().hit(pos)` 上提供；`MetroDock::hit(pos)` 仍是落定命中，
  避免过渡帧的命中抖动。需要动画期命中时由调用方显式用呈现快照。
- 图标解码仍归调用方：`presented_layout()` 只给 `icon_rect` 与 `icon_opacity`。

---

## 55 · 面板部件四件（节头 / 图标位 / 通知行 / 方块网格 · 2026-11-18）

> 缺口来源：Ether `docs/research/m1115_panels/REPORT.md` §四-2（通知行是四段卡片，
> `PanelRowGeometry` 表示不了）、§四-4（`MetroPanelGroupHeader` 从不存在）、§五（组头 /
> 图标位 / 方块网格都没有对应控件）。实现：`kanesumi-controls/src/{section_header,icon_slot,
> notice_row,tile_grid}.rs`。逐条真值的取证命令与现有用例变更表见
> `docs/research/panels_parts_20261118/REPORT.md`。

### 共同约定

- **旧出口不动**：`PanelRow` / `MetroPanelRow`（`panel_row.rs`）一行未改；应用侧 `SliderRow`
  不在本库，也未改。四件都是**新增**模块，不改任何既有 `Metro*` 标识符。
- **几何与绘制分离**：`measure` / `layout` 产出几何值对象（`*Geometry`），`render` 只消费它；
  命中在几何对象上（与 `PanelRowGeometry::hit` 同构）。绘制、命中、逐段损伤同源。
- **颜色只取主题令牌**，四件生产段无 `Color::new`（`token_discipline` 守门）。
- **尺寸**只取两处：`kanesumi_core::sizes`（如 `ICON_20`）与控件自身的**字段缺省**（可配的
  内距 / 间隔 / 格高）；与面板规格同源的**固定布局数**写在 `measure` 里的具名局部量，出处标在
  紧邻注释里。**不新增 `const f32`**：`kanesumi-controls/tests/size_discipline.rs` 的裸尺寸
  白名单只减不增，而尺寸的定义归 `kanesumi_core::sizes`（本卡不改 core）。
- **未启用 / 空输入不出像素**：不产出绘制命令、不改元素数目（`TileGridGeometry::rects()` 的格数
  只由 rows×cols 决定，哪怕面积为 0）。这样损伤矩形不会在两帧之间抖动。

### 55.1 MetroSectionHeader（`section_header.rs`）

| 项 | 值 | 依据 |
|---|---|---|
| 文本样式 | `theme.typography.caption`（13 pt / 行高 18） | 卡 §一；`action_center.rs` 组头同档 |
| 文本色 | `theme.colors.on_surface_variant` | 同上 |
| 上 / 下内距 | 缺省 10 / 4（`with_padding` 可改，负值夹 0） | `action_center.rs:49-50` 的 `GRP_TOP` / `GRP_BOTTOM` |
| 行高 | `18 + 10 + 4 = 32` | 与 `action_center::GROUP_ROW_H` / `net_panel::HD_H` / `panel_rows::HD_H` 三个 32 同值 |
| 文本矩形 | `(origin.x, origin.y + 10, width, 18)`，左对齐 | `.grp` 的 `padding: 10px 16px 4px`（左右内距归容器） |

- 输入：文本、可选上下内距（`with_padding`，负值夹 0）。输出：`SectionHeaderGeometry`（`rect` = 整行、
  `text` = 文本行盒）。
- `height()` 不需要字体引擎（样式固定）；`measure(origin, width)` 给它一个原点与可用宽。
- `render(...) -> Option<Rect>`：有文本返回损伤矩形（整行盒），空 / 全空白文本返回 `None` 且
  **不产出任何命令**。

### 55.2 MetroIconSlot（`icon_slot.rs`）

| 项 | 值 | 依据 |
|---|---|---|
| 缺省边长 | `sizes::ICON_20`（20 pt） | `panel_rows.rs:27` `ICON_PT = 20`、`net_panel.rs:72` `ROW_ICON = 20` |
| 居中规则 | 在给定槽矩形内水平 / 垂直居中；槽小于边长时**夹到槽的短边**再居中 | `panel_rows::IconSlot::paint` 的 `(w - pt)/2` |
| 染色 | `theme.colors.on_surface` | 同上 |
| 命中性 | 恒 `rect()` 一个方框（损伤盒与 blit 目标同一份） | 卡 §一「提供 rect() 供损伤」 |

- `MetroIconSlot::new()`（20）/ `with_size(pt)`（非有限值回落 20，负值夹 0）；`rect(slot)` 给居中方框。
- `render(theme, slot, icon: Option<&Icon>, scene) -> Option<Rect>`：无图返回 `None`、零命令；
  有图在 `rect(slot)` 上 `scene.image` 并返回该矩形。**控件不解码**：`Icon` 由调用方光栅化。

`MetroSlotStrip` 为顶栏状态簇提供变宽槽位。前置槽可省略，中间槽由调用方按图标墨迹宽
传入，末槽贴住右缘。旧行为要求在窄条发生重叠时，前置槽优先，其次是末槽和中间槽。
整条之外无命中，槽之间的余量归最后一个中间槽。绘制、悬停与事件从同一份布局取槽位。
- 边长 0 或槽面积为 0 时 `rect` 为零矩形，`render` 恒 `None`（不产出一个 0×0 的图像命令）。

### 55.3 MetroNoticeRow（`notice_row.rs`）

来源 `settings/src/topbar/action_center.rs::NoteRow`（`:635-816`）。**四段结构**：整行底 +
标题一行 + 正文换行 + 关闭叉；旧 `MetroPanelRow` 只有「单行主文字 + 同行右对齐次文字 + 右侧控件」，
表示不了正文换行与独立的关闭命中（m1115 REPORT §四-2）。

| 项 | 值 | 依据 |
|---|---|---|
| 上 / 下内距 | 8 / 10 | `.nt` 的 `padding: 8px 16px 10px`（`:56-57`） |
| 左右内距 | 16 | `PAD`（`:42`） |
| 标题行高 | 20（`body_medium`） | `NOTE_TITLE_H`（`:59`） |
| 标题 / 正文间隔 | 2 | `NOTE_GAP`（`:61`） |
| 正文行高 | 18（`caption`） | `NOTE_BODY_H`（`:63`） |
| 正文行数上限 | `NOTICE_MAX_LINES = 2`（可配，0 = 只有标题） | `NOTE_BODY_LINES`（`:64`） |
| 关闭叉命中边长 | 24，图形 12 | `NOTE_CLOSE`（`:66`） |
| 关闭叉上距 | 上内距 − 2 = 6 | `NoteRow::close_rect`（`:661-668`） |
| 标题与叉的间隔 | 8 | `NoteRow::paint` 的 `time.origin.x - 8 - title_x`（`:728`） |

行高由内容算出（**不写死**）：`上 8 + 标题 20 + （有正文时 间隔 2 + 正文 18 × 行数）+ 下 10`
→ 两行 76、一行 58、只有标题 38（与 C0 转录里
「展开 58 / 收起 38」同源，两行 76 由公式推出）。

- **正文换行与省略由控件做**：`measure` 用 `TextEngine::layout` 数行（按实际字形量测，不在应用里
  估 `body_lines`），`render` 走 `scene.text_with_options(wrap=true, max_lines, Ellipsis)`。
- **逐段几何**：`NoticeRowGeometry { row, title, body: Option<Rect>, close: Option<Rect> }`，
  `segments()` 给非空的段矩形（行底 / 标题 / 正文 / 叉），`damage()` 同源 —— 按段损伤用。
- **关闭叉不占位**：`with_close(false)` 时 `close = None`，标题宽度从 `close.x - 8` 扩到
  `row.right() - 16`（360 宽的行：296 → 328）。
- **命中独立**：`NoticeHit::{Row, Close}`，`hit(pos)` **Close 优先**；叉隐藏时永不给 `Close`。
- **状态**：`set_hovered` / `set_pressed` / `set_close_hovered`，`state()` 走 `ControlState`
  （按下 > 悬停 > 常态）。行底：悬停 `indication.hover_tint`、按下 `indication.press_tint`；
  叉在悬停于叉上时从 `on_surface_variant` 提到 `on_surface`（旧 `NoteRow::hover_close`）。
- **空输入**：标题与正文都为空 → `render` 不产出命令（连悬停底也不画），行高仍是 38，元素数目不变。

### 55.4 MetroTileGrid（`tile_grid.rs`）

来源 `settings/src/topbar/action_center.rs::TilesGrid::tile_rects`（`:908-924`）：4 列等宽、两行、
间隔 2、格高 56、标签 `body_small` 左下、图标位由调用方 blit。

| 项 | 值 | 依据 |
|---|---|---|
| 缺省间隔 | 2（`with_gap` 可改） | `TILE_GAP`（`:77`） |
| 缺省格高 | 56（`with_tile_height` 可改） | `TILE_H`（`:74`） |
| 格宽 | `(area.width − (cols−1) × gap) / cols`，夹 ≥ 0 | `tile_rects`（`:909-911`） |
| 网格高 | `rows × tile_h + (rows−1) × gap` | 同上（`:917-921`） |
| 标签 | `body_small`，左对齐；矩形 `(cell.x+8, cell.bottom−6−16, cell.w−16, 16)` | `TILE_PAD` / `TILE_PAD_Y`（`:82-83`、`:973-978`） |
| 开 / 关底色 | 开 = `colors.primary`、关 = `colors.surface_variant`（C0 转录 `tile_on_bg` / 首行 `#171717` 面板底） | `tile_bg`（`:284-290`） |
| 开 / 关前景 | 开 = `colors.on_primary`、关 = `colors.on_surface` | `tile_fg`（`:292-299`） |
| 禁用 | 底色与前景乘 `indication.disabled_opacity`，不画悬停描边 | `TilesGrid::paint`（`:944-949`） |
| 悬停 | 2 pt 内描边 `on_surface.with_alpha(indication.base_medium)`，**只换描边不换底** | 同上（`:950-959`） |
| 图标位 | 缺省 `(cell.x+8, cell.y+8, 20, 20)`；`with_icon_box(size, pad_x, pad_y)` 可改（action_center 用 18 / 8 / 6） | `TILE_ICON`（`:84`）与 `net_panel::ROW_ICON` |

- 几何入口 `layout(area) -> TileGridGeometry`（`rect()` / `rects()` / `cell(i)` / `hit(pos)` /
  `damage(i)`）。`rects()` 的格数恒为 `rows × cols`；**面积为 0 时格矩形为零矩形**，数目不变。
- `render(theme, engine, &layout, scene) -> Vec<TileCellDraw>`：逐格 `{ index, rect, damage,
  commands }`，`commands` 是该格命令在 `scene.commands` 里的半开区间，`damage` **只盖本格**。
  零宽 / 零高的格不产出（命令与 draw 条目都不加）。
- **不画图标**：只给 `icon_rect(cell)`，图像命令由调用方 blit；本控件不接 `Icon`、不解码。
- **空输入**：`rows = 0` 或 `cols = 0` → `rects()` 空、`render` 空、零命令。

`render_segments(theme, &layout, scene)` 是单行档位选择的呈现入口，沿用 Ether
`settings/src/topbar/power_panel.rs::ProfileSegments` 的预览契约。其几何和命中仍来自
`layout` 和 `hit`。当前档用强调底配白字，其余档用次级表面色与常规字色。只有非当前档
且可用的格叠悬停色，文字用 `caption` 在格内居中。

### 55.5 回归与边界

- 四件各带 `#[cfg(test)] mod tests`，期望值按上表常量手算成字面量（不调被测函数生成 expected）。
- 既有 `panel_row.rs` / `table.rs` / `tab_view.rs` 的用例与输出未改；`#[ignore]` 未新增。
- **未做**：应用迁移（`m-panels-c1`）、图标解码、时间列（C0 的时间列归应用或另件：本控件只按
  「标题 + 正文 + 叉」四段，卡面未列时间）、RTL、键盘焦点、无障碍树角色。
- 已知会让 C0 转录变的一行：`action_row_pointer.txt` 的 `press(note_row)` 段。旧 `NoteRow` 没有
  按下态，本控件按下铺 `press_tint` —— 这条属行为变更，迁移时须由 C2 裁定放行。

## 56 · 通知卡（MetroNotificationCard · 2026-11-18）

迁移版通知卡：把 Ether 合成器 `compositor/src/shell/notifications.rs` 的几何 / 命中 / 悬停
逐值搬进 Kanesumi，作为 `docs/research/n1112_element_bridge/NOTIFY_PLAN.md` §二 步骤 1 的控件。
**本卡不改像素**：同一输入（宽 320、同样的应用名 / 标题 / 正文行数 / 按钮数）给出同一组矩形
与同一命中结果。正文换行与省略仍在合成器（步骤 2 才迁 canvas），本卡只按调用方切好的行排矩形。

> 与 §55.3 的 `MetroNoticeRow` **不是同一个东西**：本卡是迁移契约，不量测。
> 同文件里原有的量测版（`CardGeometry` / `render_card`，把换行与省略交给 `TextEngine`）
> 已在 m1115_cleanup 整块删除 —— 两份通知卡实现不可并存，删因与证据见
> `docs/research/m1115_cleanup/REPORT.md` §一。实现见 `kanesumi-controls/src/notification_card.rs`。

### 56.1 常量（全部抄自 notifications.rs，不按 WinUI 规格重定）

| 常量 | 值 | 来源行 | 用途 |
|---|---|---|---|
| `NOTIFY_PAD` | 12 | `notifications.rs:42` | 卡内边距（四边同值） |
| `NOTIFY_IMAGE_SIZE` | 48 | `:44` | 左侧图片边长 |
| `NOTIFY_IMAGE_GAP` | 12 | `:45` | 图片列与文字间距 |
| `NOTIFY_LINE_H` | 22 | `:48` | 标题 / 正文行高 |
| `NOTIFY_APP_LINE_H` | 16 | `:49` | 应用名行高 |
| `NOTIFY_BODY_MAX_LINES` | 3 | `:52` | 正文最多行数 |
| `NOTIFY_BTN_H` | 28 | `:53` | 按钮高度 |
| `NOTIFY_BTN_GAP` | 8 | `:54` | 按钮间距 |
| `NOTIFY_BTN_TOP_GAP` | 10 | `:55` | 正文末行到按钮行的间距 |
| `NOTIFY_BTN_MAX` | 3 | `:56` | 按钮最多个数 |
| `NOTIFY_CLOSE_SIZE` | 18 | `:58` | 关闭叉命中边长 |
| `NOTIFY_CLOSE_INSET` | 6 | `:59` | 关闭叉距右上角的内缩 |
| `NOTIFY_BORDER` | 1 | `:1928-1940` | 描边宽度（四边细矩形） |
| `NOTIFY_MIN_EXTENT` | 1 | `:1613-1618` | 源 `rect_from` 的宽 / 高下限 |
| `NOTIFY_BG_ALPHA` | 0.97 | `theme.rs:191` | 卡片底 `surface_variant @ 0.97` |
| `NOTIFY_BTN_TINT` | 0.06 | `:2062-2064` | 按钮常态底：文字色叠 6% |
| `NOTIFY_BTN_TINT_HOVER` | 0.12 | `:2062-2064` | 按钮悬停底：文字色叠 12% |
| `NOTIFY_BTN_TINT_PRESS` | 0.18 | `:2062-2064` | 按下且仍悬停在同一按钮：文字色叠 18% |
| `NOTIFY_CLOSE_TINT` | 0.12 | `:2072-2076` | 关闭叉悬停底：文字色叠 12% |

卡宽不在常量表里：源 `CARD_W = config::NOTIFICATION_WIDTH`（`config.rs:67`，值 320）由
`geometry(width)` 的入参取代；步骤 1 的调用方传 320。

### 56.2 输入字段与取值范围

| 字段 | 类型 / 取值 | 语义与来源 |
|---|---|---|
| `app_name` | `&str`，可空 | 空串 = 无应用名行（`layout_card:1870-1876` 的 `Option`），不占 16 pt |
| `summary` | `&str`，可空 | 空串 = 无标题行（`:1877-1883`），不占 22 pt；`title` 退化为零高矩形 |
| `body_lines` | `&[String]`，已切好 | 只排前 `min(len, 3)` 行（`:52`、`:1884-1888`）；本卡不计算换行 / 截断（行由调用方切好） |
| `buttons` | `&[&str]`，0..n | 只排前 `min(len, 3)` 个（`:56`）；有按钮就加 `10 + 28` 的行高（`:1787-1789`） |
| `has_image` | `bool` | 只把文字列左移 `48 + 12`，不画图（图片由调用方 blit） |

`NotificationContent` 只在 `new(content)` 时借一次：控件把五个字段复制进 `MetroNotificationCard`
（卡片要活过调用方的借期，外壳按通知 id 缓存一张、内容变时重建），所以 `MetroNotificationCard`
本身没有生命周期参数。

`set_pressed_action` 接收当前按下的动作序号。仅同一按钮同时悬停和按下时使用按下底色；
指针移出按钮立即回到常态。状态变化保持几何和命令数量。

几何输出 `NotifyCardGeometry` 的字段：`card` / `icon: Option` / `app: Option` / `title` /
`body` / `body_lines` / `close` / `buttons`。坐标**以卡左上为原点**；`title` 为空标题时高 0；
`body` 是正文整体盒（0 行时高 0，源文件没有这个盒，仅作裁剪 / 损伤用），逐行以 `body_lines` 为准。

### 56.3 卡高与子矩形公式（源 `card_height:1778-1792`、`layout_card:1859-1917`）

```text
卡高 = 12
     + (app_name 非空 ? 16 : 0)
     + (summary  非空 ? 22 : 0)
     + 22 × min(body_lines.len(), 3)
     + (buttons  非空 ? 10 + 28 : 0)
     + 12
     下限 72（= 12×2 + 48）

文字列 x = 12 + (has_image ? 48 + 12 : 0)
文字列宽 = 卡宽 − 12 − (has_image ? 60 : 0) − 12
应用名 / 标题 / 正文行：x = 文字列 x，y 从 12 起逐行 + 行高
按钮：区域 x = 12，宽 = 卡宽 − 24；等分宽 = (区域宽 − 8×(n−1)) / n
      贴卡底：y = 卡高 − 12 − 28；x_k = 12 + (等分宽 + 8) × k
关闭叉：(卡宽 − 6 − 18, 6, 18, 18)
```

坐标按源 `rect_from:1613-1618` 四舍五入成整数逻辑像素、宽 / 高夹到至少 1；宽 320 时
上面的值本身就是整数。按钮等分出现小数时逐边四舍五入（3 个按钮：宽 93，x = 12 / 113 / 215）。

**已核对样例**（宽 320，应用名 + 标题 + 两行正文、无按钮）：卡高 106；应用名
`(12,12,296,16)`；标题 `(12,28,296,22)`；正文行 `(12,50,296,22)`、`(12,72,296,22)`；
关闭叉 `(296,6,18,18)`。有图时文字列 x = 72、宽 236。单按钮卡高 100、按钮 `(12,60,296,28)`；
两按钮各 144、第二枚 x = 164。

### 56.4 命中与悬停

- 命中优先级照 `hit:2146-2163`：**关闭叉 > 动作按钮 > 卡体**；卡外一律 `None`
  （半开区间，源 `rect_contains:1620-1626`）。
- `set_hover(...)` 只存悬停目标，不改几何；`pointer_move` 的「变化才重绘」由调用方比较前后命中。
- `render` 每个槽位**恒定发命令**：卡底 1 条、描边 4 条、应用名 / 标题 / 正文逐行各 1 条、
  每个按钮 1 底 + 4 边 + 1 标签、关闭叉 1 底 + 1 字形。悬停只换颜色，命令数不变。
- 颜色全部经 `ThemeColor`：卡底 `SurfaceVariant`（α 0.97）、描边 / 按钮边 `Divider`、
  标题 / 正文 / 按钮字 `OnSurface`、应用名与关闭叉 `OnSurfaceVariant`；按钮底与关闭叉底
  是 `blend(卡底, OnSurface, 0.06 | 0.12 | 0.18)`（源 `blend:1628-1635`，α 取较大值）。
  关闭叉在卡片无悬停时画 `Color::TRANSPARENT`（源按 alpha 0 常驻），有悬停即点亮。
- 文字样式（渲染选择，不参与几何）：应用名 `body_small`、标题 `base`、正文 `body`、
  按钮 `body_small`（28 高盒内垂直居中）；本卡**不量测**，样式不改矩形。
- 合成器通过 `render_with_text_styles` 继续使用迁移前的字号：基准 16pt，
  标题 16pt Bold，正文 16pt Regular，应用名和按钮分别为基准的 0.8 和 0.85。
  `kanesumi_canvas::wrap_words_with_width` 消费相同倍率和单字宽度，保留中文字符边界、
  完整西文单词、三行上限及末行省略号。已切好的正文在 Scene 中保持单行裁剪。
  参 Ether `docs/DECISIONS_2026-11-18.md` §268。

### 56.5 边界与未做

- 不画图片、不画 critical 竖条（`NotificationContent` 没有 urgency 字段；源 `URGENCY_BAR_W`
  未迁）、无退出态、无键盘焦点 / 无障碍角色。
- 正文行超过 3 行、按钮超过 3 个：多出的不进几何也不渲染；调用方要保内容就自己先裁。
- 坐标相对卡左上；`geometry` 没有原点入参，`Scene` 也没有平移命令 —— 调用方需自行把命令
  矩形平移到卡片位置（步骤 3 走 SceneBridge 时再定）。
- 常量用 f64 与源同精度；它们不是 Kanesumi 设计尺寸，`size_discipline` 的 f32 规则不覆盖，
  已在 `docs/research/m1115_notify/REPORT.md` 记录，等步骤 2/3 整块删除。
- **缺令牌项（如实登记）**：`surface_variant` 的 0.97 不透明度没有独立 `ThemeColor` 令牌
  （源是 `theme.rs:191` 的合成配方），按具名常量 `NOTIFY_BG_ALPHA` 保留；按钮 / 关闭叉的
  0.06 / 0.12 / 0.18 叠色同理，由令牌色 + 常量算出，控件内没有硬写 RGBA。关闭叉未悬停时用
  `Color::TRANSPARENT`（无墨迹，不是色值）。

## 57 · SSD 几何（MetroSsdChrome · 2026-11-18）

> 缺口来源：判据 2「合成器三块自绘走同一元件层」的最后一块。Ether `compositor/src/wm/ssd.rs`
> 里五处自造算术（`ssd_rects_logical` / `ssd_rects` / `title_row` / `border_thickness` / `over`）
> 只长在合成器里，控件库没有对应件。实现：`kanesumi-controls/src/ssd_chrome.rs`；逐条真值的
> 取证行与旧→新对照见 `docs/research/m1115_ssd_chrome/REPORT.md`。**本件只做 Kanesumi 侧控件，
> `compositor/` 一行未改**（合成器接线由调度者做）。

### 57.1 形状

```rust
pub struct SsdChromeMetrics { /* 11 个 f32 字段，缺省 = config.rs:31-46 与两处 px(8.0) */ }
pub struct SsdGeometry { pub titlebar: Rect, pub minimize: Rect, pub maximize: Rect,
                         pub close: Rect, pub outer: Rect }   // 逻辑 pt
pub struct SsdTitleRow { pub icon_x: f64, pub name_x: f64, pub sep_x: Option<f64>,
                         pub title_x: f64, pub title_avail: f64 }   // 物理 px

MetroSsdChrome::new() / ::with_metrics(m)
  .geometry(loc: Point, geo_offset_x: f64, content: Size) -> SsdGeometry
  .title_row(titlebar: Rect, btn_w: f64, scale: f64, icon_w: f64, name_w: f64,
             has_title: bool) -> SsdTitleRow
  .border_thickness(scale: f64) -> (f64, f64)
  .over(base: Color, top: Color, a: f32) -> Color
```

### 57.2 数值（全部来自 `compositor/src/config.rs`）

物理外框可交给 `border_rects(outer, scale)` 取得顶、底、左、右四条分隔以及顶边激活线，
顺序与窗口绘制一致。线宽在物理像素中取整，普通描边与激活定位线各自保持原厚度。

标题、应用名和应用图标使用 `title_part_rect` 按物理像素居中并裁到标题区右边界。
`title_separator_rect` 和 `symbol_rect` 分别给出竖分隔及三按钮图形的旧落点。
`fit_ssd_title` 用调用方实际光栅尺寸决定整串或带省略号的前缀。

| 字段 | 值 | 出处行 |
|---|---|---|
| `titlebar_h` | 28 | `config.rs:31` `WIN_TITLEBAR_HEIGHT` |
| `btn_w` | 44 | `config.rs:33` `WIN_BTN_WIDTH` |
| `btn_h` | 28 | `config.rs:34` `WIN_BTN_HEIGHT` |
| `title_pad_left` | 12 | `config.rs:36` `WIN_TITLE_PAD_LEFT` |
| `app_icon_gap` | 8 | `config.rs:40` `WIN_APP_ICON_GAP` |
| `app_name_gap` | 12 | `config.rs:42` `WIN_APP_NAME_GAP` |
| `sep_w` | 1 | `config.rs:46` `WIN_DIVIDER`（`ssd.rs:216` 以 `px(1).max(1)` 用） |
| `sep_gap` | 8 | `ssd.rs:216` 的 `px(8.0)` |
| `right_pad` | 8 | `ssd.rs:205` 的 `px(8.0)` |
| `divider` | 1 | `config.rs:46` `WIN_DIVIDER` |
| `position_line` | 2 | `config.rs:44` `WIN_POSITION_LINE` |

尺寸只住字段缺省，**不立 `const f32`**：`kanesumi-controls/tests/size_discipline.rs` 的白名单
只减不增，本卡不改 `kanesumi_core::sizes`（与 §55 的 `section_header` / `tile_grid` 同做法）。

### 57.3 算法

- `geometry`：`x0 = loc.x + geo_offset_x`、`y0 = loc.y − titlebar_h`、`right = x0 + content_w`；
  三按钮 44×28 相邻贴右缘（关闭最右 → 最大化 → 最小化）；`outer` = `(x0, y0, content_w,
  titlebar_h + content_h)`，逻辑坐标（物理外框由调用方按 `display::scale_rect` 的两端点取整得出）。
  content 宽或高 ≤ 0、或任一分量非有限 → 全 `default`（窗口未提交首帧）。
- `title_row`：`px(pt) = (pt*scale).round()`；左起 `px(title_pad_left)`，图标 `icon_w + px(8)`，
  名称 `name_w + px(12)`，分隔只在 `name_w > 0 && has_title` 时占 `px(1).max(1) + px(8)`；
  右界 = 右缘 − `3*btn_w` − `px(8)`；`title_avail = right − title_x`（≤ 0 = 不画标题）。
- `border_thickness`：`(divider*scale).round().max(1)` 与 `(position_line*scale).round().max(1)`。
- `over`：逐通道 `base + (top − base) * a`，alpha 恒 `1.0`；输入可为预乘值（本式不看 input alpha）。

### 57.4 边界

- **不画**：本件无 `render`，不产 `Scene` 命令；颜色 / 命中 / 渲染由合成器接线。
- `Rect` 是 `kanesumi_core` 的 f32 类型：逻辑坐标落进 f32 的精确整数范围，分数倍率只在 `px`
  里取整；`title_row` / `border_thickness` 出参是 f64，与 `ssd.rs` 的 i32 落位由调用方决定。
- `SsdGeometry` 手写 `Default`（`Rect` 无 `Default`，本卡不改 core）：零矩形 = 未提交首帧。
- 12 条用例把旧 `wm/ssd.rs` 的六条数值期望原样搬来（同输入同输出），另加 6 条边界 / 叠色 /
  metrics 覆写用例；`#[ignore]` 未新增。

## 58 · 顶栏屏幕提示（MetroOsdOverlay）

参 Ether `docs/OSD_DESIGN.md` §Ⅲ–Ⅳ 与 `1044d8d0:settings/src/topbar/osd.rs`。
应用给控件已格式化的标题、数值、进度、媒体文字、图标与入场进度。左上锚点、sysstate 订阅、
图标解码和计时由宿主保留。`MetroOsd` 原入口继续提供独立的贴底提示。

- 卡片宽 320，基本态高 74、无进度高 58，媒体态沿用原媒体行高度公式。深浅主题沿用
  `Surface`、`Divider`、`OnSurface` 与 `Primary`。静音保持轨道填充长度，以次级前景色置淡。
- 媒体行保留封面、两行文字和三个 32 pt 按钮。控件按同一几何绘制和命中。左键按下记录动作，
  抬起发出原动作，指针离开取消。媒体能力沿用原图标置淡，命令仍由消费方的系统端口处理。
- 控件按宿主提供的进度绘制透明度与入场位移。宿主保留 1.5 s 停留、悬停保持、
  200 ms 入场与 150 ms 淡出。

## 59 · 图片与九宫格（Image / NineGrid · 2026-12-07）

参 XAML `Image` / `Image.Stretch` / `Image.NineGrid`（`Thickness` 四值）与 dg-6 任务书 §一-2。
实现：`kanesumi_element::widgets::image`，公开 `Image` / `ImageSource` / `Stretch` / `NineGrid` / `fitted_rect`。

### 59.1 图源与解码

- `ImageSource::Raster(Icon)`：已光栅化的 RGBA，paint 直接出图。
- `ImageSource::Svg { path, natural }`：paint **只查缓存**，未命中提交后台解码并保持占位尺寸；
  解码目标像素 = 拟合矩形最长边 × `scale`，2× 表面按物理像素重光栅（不糊）。
- 尺寸契约：量测只由固有尺寸 / 显式宽高决定，与解码是否就绪无关（占位不跳）。

### 59.2 Stretch 四值

`fitted_rect(source, dest, stretch)` 纯函数，结果在 `dest` 内居中：

| 值 | 几何 |
|---|---|
| `None` | 固有尺寸、居中（可越出，绘制时裁到自身矩形） |
| `Uniform`（默认） | 等比放进 `dest`（letterbox） |
| `UniformToFill` | 等比铺满 `dest`（越出部分裁剪） |
| `Fill` | 非等比拉满 `dest` |

### 59.3 NineGrid（XAML 同名能力）

`NineGrid { left_width, top_height, right_width, bottom_height }`，链式入口
`Image::nine_grid(NineGrid::new(l, t, r, b))`；`NineGrid::all(t)` 四边同厚。

- 切法：四边厚度把**源图**切成 3×3，也把 `Stretch` 求出的拟合矩形切成 3×3。四角按
  1 源像素 : 1 逻辑像素落位（不拉伸），四边只沿一个方向拉伸，中心两向拉伸 ——
  即九宫格「角不动、边单向、中心两向」的语义。
- 夹紧：任一轴上两侧厚度之和超过源图或目标尺寸时，该轴按比例夹到该尺寸（`NineGrid::clamped`）；
  被夹轴的中间块退化为零宽 / 零高并跳过，不产生负尺寸。
- 与 `Stretch` 的顺序：先按 `Stretch` 求拟合矩形，再在它里面切九块（与 XAML 把九宫格作用在
  渲染矩形上的口径一致）。源图与展示框长宽比不同时，缺省 `Uniform` 会先等比缩成居中块，
  九宫格只在这个块里生效；要让边 / 中心吃满展示框，显式给 `Stretch::Fill`（Image 页的
  九宫格示例即如此）。
- 绘制：不发新 Scene 命令。九块各自 `PushClip(目标块)` + 把整图按该块的缩放平移后画一次 +
  `PopClip`，共 9 条 Image 命令（零厚度时退回 1 条整图命令）。

> 取值来源与验证状态：XAML `NineGrid` 的类型是 `Thickness`，本实现把四值同时当作源图切点与
> 目标边框厚度（固有尺寸下 1:1）。Windows 侧源码 / 截图本轮不可达，**该口径尚未与 WinUI 实现
> 逐行核对**；若后续核对发现 XAML 按其它空间解释，只需改 `NineGrid::clamped` 与 `nine_grid_cells`
> 的换算，页面 API 不变。参 `docs/elegance/reports/dg-6.md` §六。

### 59.4 命中与无障碍

`Image` 无子节点，`hit_test` 沿用矩形内命中；`NineGrid` 不改变命中矩形与量测结果。

## 60 · ToggleButton（ToggleButton 参考）

> 数据源：`microsoft-ui-xaml/dev/CommonStyles/ToggleButton_themeresources_v1.xaml`
> （WinUI 2 `winui2/main`，2026-12-07 取；对应 UWP `ToggleButton` 的 v1 字典）。
> 模板状态全部是 `DiscreteObjectKeyFrame KeyTime="0"`，即四态硬切换、无过渡。

### 结构与尺寸

```
┌──────────────────────────────┐
│  标签（Padding 8,5,8,6）      │
└──────────────────────────────┘
```

| 项 | 值 | 出处 |
|---|---|---|
| 高度 | **32**（单行控件统一高度，de-a2 裁定） | 本库 `sizes::CONTROL_HEIGHT` |
| 左右内边距 | **8** | `ButtonPadding`（`ToggleButton` 复用） |
| 最小宽 | 无（= 文本 + 16） | 模板无 `MinWidth` |
| 边框 | 透明 1px（视觉无描边） | `ToggleButtonBorderBrush` 全为 `Transparent` |
| 圆角 | `Square` | Kanesumi 铁律 6（不用 Fluent 圆角） |

### 视觉状态（`ToggleButton*` → Kanesumi 映射）

| 态 | 底 | 前景 |
|---|---|---|
| Normal（未选） | `ToggleButtonBackground` → BaseLow（`control_fill`） | `ToggleButtonForeground` → `on_surface` |
| PointerOver（未选） | BaseHigh **10%** 叠底（`hover_tint`） | `HighlightBaseHigh` → `on_surface` |
| Pressed（未选） | BaseMediumLow **40%** 叠底（`press_tint`） | `HighlightBaseHigh` → `on_surface` |
| Checked | `ToggleButtonBackgroundChecked` = **强调色** | `ToggleButtonForegroundChecked` = **白**（`SystemControlHighlightAltChromeWhiteBrush`） |
| CheckedPointerOver | `SystemAccentColorDark1`（暗）/ `Light1`（亮）→ `primary_hover` | 白 |
| CheckedPressed | `ToggleButtonBackgroundCheckedPressed` = BaseMediumLow（`control_fill` + `press_tint`） | 白 |
| Indeterminate | 同 Normal（BaseLow） | 同 Normal |
| Disabled | BaseLow × `disabled_opacity` | 前景 × `disabled_opacity` |

### 交互与事件

- 点击（按下后在同一矩形内释放）或 **Enter / Space**（`repeat=false`）切换；
- 两态：`Unchecked ⇄ Checked`；`IsThreeState` 时 `Checked → Indeterminate → Checked`；
- 每次切换发 `ToggleChanged { checked: Option<bool> }`，`None` 表示不确定态；
- 无障碍：`AccessRole::Button`，名字 = 标签，`checked` 上报当前选中态。
- 键盘按住连发（`repeat=true`）不重复切换（参任务 k-key-repeat §设计 4）。

## 61 · HyperlinkButton（HyperlinkButton 参考）

> 数据源：OS UWP `themeresources.xaml` 的 `HyperlinkButton*` 几何常量（经
> `docs/research/2026-09-22_uwp_constants.md` §3.17 / §3.32 转录）：
> `HyperlinkButtonBorderThemeThickness = 0`、`HyperlinkButtonPadding = 0,6,0,7`。
> Win10 的 `HyperlinkButtonForeground*` 笔刷在 `UWP_PRIMARY_SOURCES.md` 的 OS 字典表里
> 无条目；WinUI 2 仓内只有非 v1（Win11 一代）字典。故前景按 Button v1 的状态逻辑取
> accent 派生档，登记 `CANON_VS_TEMPORARY` T89。

### 结构与尺寸

```
项目主页   ← 只有文字：无底、无框、无内衬
```

| 项 | 值 | 出处 |
|---|---|---|
| 高度 | **32**（de-a2 统一高度；UWP `Padding 0,6,0,7` 的高 35 被统一值覆盖，纵向改居中） | 本库 `sizes::CONTROL_HEIGHT` |
| 水平内边距 | **0** | `HyperlinkButtonPadding` 的左右值 |
| 边框 | **0**（不画） | `HyperlinkButtonBorderThemeThickness` |
| 前景 | 常态强调色；悬停 `primary_hover`、按下 `primary_pressed`；禁用 × `disabled_opacity` | T89（临时：无 Win10 前景一手源） |
| 圆角 | 不适用（无底） | — |

### 视觉状态

| 态 | 底 | 前景 |
|---|---|---|
| Normal | 无 | 强调色（`colors.primary`） |
| PointerOver | 无 | `colors.primary_hover` |
| Pressed | 无 | `colors.primary_pressed` |
| Disabled | 无 | `on_surface` × `disabled_opacity` |
| HighContrast | 无 | `hc::item` 的按钮文字 / Highlight / GrayText |

### 交互与事件

- 点击或 **Enter / Space**（`repeat=false`）发 `HyperlinkInvoked { uri: Option<String> }`；
- **控件不打开 URI、不启动外部程序**：`uri` 原样交给宿主，由宿主决定是否调用系统浏览器；
- 无障碍：`AccessRole::Button`，名字 = 标签，`value` = URI（可为空）。

## 62 · RepeatButton（RepeatButton 参考）

> 数据源：`microsoft-ui-xaml/dev/CommonStyles/RepeatButton_themeresources_v1.xaml`
> （WinUI 2 `winui2/main`，2026-12-07 取）给笔刷与状态；
> `Delay` / `Interval` 缺省值取 UWP 官方 API 文档（2026-12-07 取）：
> <https://learn.microsoft.com/en-us/uwp/api/windows.ui.xaml.controls.primitives.repeatbutton.delay>
> 与 `…/repeatbutton.interval` —— **默认均为 250 ms**（`UWP_PRIMARY_SOURCES.md` 的 OS
> 字典表未收这两项，故以官方 API 文档为准，不登记临时值）。

### 结构与尺寸

| 项 | 值 | 出处 |
|---|---|---|
| 高度 | **32**（单行控件统一高度） | 本库 `sizes::CONTROL_HEIGHT`；de-a2 |
| 内边距 | `8,5,8,5` | `ButtonPadding`（`RepeatButton` 复用） |
| 边框 | 透明（暗色 Thickness 2 / 亮色 0，笔刷均为 Transparent） | `RepeatButtonBorderThemeThickness` |
| 底 | BaseLow（`control_fill`） | `RepeatButtonBackground` |

### 视觉状态

与 `MetroButton` 标准按钮同源（绘制直接复用，不另写颜色）：

| 态 | 底 | 前景 |
|---|---|---|
| Normal | BaseLow | `on_surface` |
| PointerOver | BaseHigh 10% 叠底 | `on_surface` |
| Pressed | BaseMediumLow 40% 叠底 | `on_surface` |
| Disabled | BaseLow × `disabled_opacity` | `on_surface` × `disabled_opacity` |

### 交互与事件

- 指针按下：立即发一次 `RepeatClick`，并登记 `Delay`（**250 ms**）定时器；
- 定时器到期：再发 `RepeatClick`，并按 `Interval`（**250 ms**）续登记，直到松开；
- 松开、指针移出、失焦：停止续发（已登记的定时器到期后因 `held = false` 不再发声）；
- 键盘：元素树没有 `KeyUp`，空格 / Enter 的首次按下与 OS 连发（`repeat=true`）各发一次
  `RepeatClick`，松开后 OS 停止连发；**键盘路径不走 Delay / Interval 定时器**（该差异
  已在 dn-2 报告记录）；
- 时钟全部走元素树定时器（`EventCtx::request_timer` / `UpdateCtx::emit`），不使用 `sleep`；
- 无障碍：`AccessRole::Button`，名字 = 标签。

## 63 · ToggleSplitButton（ToggleSplitButton 参考）

> 数据源：`microsoft-ui-xaml/dev/SplitButton/`（WinUI 2 `winui2/main`，2026-12-07 取）：
> `ToggleSplitButton.cpp`（主区 `OnClickPrimary` → `Toggle()` → `IsCheckedChanged`）、
> `SplitButton_v1.xaml`（`Checked*` 视觉状态）与 `SplitButton_themeresources_v1.xaml`
> （Checked 笔刷）。次区仍复用 `SplitButton` 的 MenuFlyout 逻辑。

### 结构与尺寸

```
┌ [Primary（*，MinWidth 35）] │ 分隔线 1px │ [Secondary 35px] ┐
│  标签（选中时白字）          │            │   ⋎（12px）       │
└──────────────────────────────────────────────────────────────┘
```

| 项 | 值 | 出处 |
|---|---|---|
| 高度 | **32**（单行控件统一高度） | de-a2；`sizes::CONTROL_HEIGHT` |
| Primary 最小宽 | **35** | `SplitButton_v1.xaml` 模板 |
| Secondary 宽 | **35** | 同上 |
| Separator | **1px** | 同上 |
| 边框 | 1px（`divider`；v1 常态 BorderBrush 透明，本库沿用 `MetroSplitButton` 的 divider） | §19 同族 |
| 圆角 | `Square` | Kanesumi 铁律 6 |

### 视觉状态（`SplitButton*` → Kanesumi 映射）

| 态 | 主区底 | 次区底 | 前景 |
|---|---|---|---|
| Normal | BaseLow（`control_fill`） | BaseLow | `on_surface` |
| PrimaryPointerOver | BaseHigh 10% | BaseLow | `on_surface` |
| SecondaryPointerOver | BaseLow | BaseHigh 10% | `on_surface` |
| PrimaryPressed / SecondaryPressed | 对应区 BaseMediumLow 40% | 同左 | `on_surface` |
| Checked | **强调色** | **强调色** | **白** |
| CheckedPrimaryPointerOver | `AccentDark1`（暗）/ `Light1`（亮） | 强调色 | 白 |
| CheckedSecondaryPointerOver | 强调色 | `AccentDark1`（暗）/ `Light1`（亮） | 白 |
| CheckedPressed | `AccentLight1`（暗）/ `Dark1`（亮） | 同左 | 白 |
| CheckedFlyoutOpen | CheckedPressed | CheckedPressed | 白 |
| Disabled | BaseLow × `disabled_opacity` | 同左 | 前景 × `disabled_opacity` |

### 交互与事件

- 主区点击 / **Enter / Space**：切换 `IsChecked` 并发
  `ToggleSplitButtonToggled { checked: bool }`；**不打开菜单**；
- 次区点击：toggle MenuFlyout；菜单项选中由 `MenuFlyout` 发 `MenuInvoked { owner, … }`，
  主区选中态不变；Esc / 点外部关闭并复位；
- Down 键：打开菜单并把焦点移入首项（与 `MetroSplitButton` 同）；
- 无障碍：`AccessRole::Button`，名字 = 标签，`checked` 上报 `IsChecked`。

## 64 · Flyout（通用浮层 · FlyoutPresenter 参考）

> 数据源：
> - `microsoft-ui-xaml/dev/CommonStyles/FlyoutPresenter_themeresources_v1.xaml`（v1 模板：`Background` /
>   `BorderBrush` / `BorderThickness` / `Padding` / 四向 Min|Max / `OverlayCornerRadius` / 内容外包 `ScrollViewer`）；
> - OS UWP `themeresources.xaml` 的 Flyout 常量（转录：`docs/research/2026-09-22_uwp_constants.md` §2.12、
>   §3 的 `FlyoutContentThemePadding`；原行 L45 / L44 / L43 / L42 / L148）：
>   `FlyoutThemeMinWidth 96`、`FlyoutThemeMinHeight 40`、`FlyoutThemeMaxWidth 456`、
>   `FlyoutThemeMaxHeight 758`、`FlyoutContentThemePadding 12,11,12,12`、
>   `FlyoutThemeTouchMinWidth 240`；
> - 方位取 Win10 1809+ 的 `FlyoutPlacementMode`（共 14 项；本库实现 13 项显式方位，`Auto` 不实现）；
> - 用法参考 `microsoft/WinUI-Gallery` `winui2@820a8e9` `WinUIGallery/ControlPages/FlyoutPage.xaml`
>   （两例：带按钮的确认浮层、可切换 ShowMode 的浮层）。

### 结构

```text
┌ FlyoutPresenter（本库 MetroFlyout；底色 + 1px 描边 + Elevation::FLYOUT 投影）┐
│  Padding 12,11,12,12                                                          │
│  ┌ 内容根（任意子树，XAML ContentPresenter Content）────────────────────────┐ │
│  └───────────────────────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────────────────────────┘
```

v1 的 `ScrollViewer` 只负责内容超高时滚动；本库不做内建滚动，内容超出 Max 时由
`clips_children` 裁到面板内（登记 **T92**）。

| 项 | 值 | 出处 |
|---|---|---|
| 内边距 | **12, 11, 12, 12**（左 / 上 / 右 / 下） | `FlyoutContentThemePadding` |
| 最小宽 × 高 | **96 × 40** | `FlyoutThemeMinWidth` / `FlyoutThemeMinHeight` |
| 最大宽 × 高 | **456 × 758** | `FlyoutThemeMaxWidth` / `FlyoutThemeMaxHeight` |
| 边框 | **1 px** | `FlyoutBorderThemeThickness = 1` |
| 圆角 | `theme.tokens.corner_radius`（Kanesumi：默认直角） | v1 `OverlayCornerRadius`；铁律「不用 Fluent 大圆角」 |
| 底色 | `colors.surface` | `FlyoutPresenterBackground` = `SystemControlBackgroundChromeMediumLowBrush`（v1 的 contract7 分支是亚克力；本库用纯色，见 T92） |
| 描边色 | `colors.divider`（高对比 = `ButtonText`） | `FlyoutBorderThemeBrush` = `SystemControlTransientBorderBrush` |
| 投影 | `Elevation::FLYOUT`（blur 12 / offsetY 4） | 正典 §Ⅲ-5「浮出层档」；复用 `popup::render_panel_base` |
| 触摸最小宽 | **未实现**（240） | `FlyoutThemeTouchMinWidth`；本库无触摸专用度量，登记 T92 |
| 与目标间隙 | **4** | 复用 `popup::POPUP_GAP`（菜单族同值）；v1 不定义定位间隙 |

### 方位（`FlyoutPlacement`）

主方位与交叉轴对齐分别映射到框架唯一的定位实现
[`placement::place`](../../kanesumi-element/src/placement.rs)（经 `PopupSpec` 的
`side` + `align` + `gap`）。空间不足时按同一套规则**翻到对侧**，再滑移 / 夹紧，绝不画到放置区外。

| `FlyoutPlacement` | 主方位 `PopupSide` | 交叉轴 `Align` |
|---|---|---|
| `Top` | `Top` | `Center` |
| `Bottom`（缺省） | `Bottom` | `Center` |
| `Left` | `Left` | `Center` |
| `Right` | `Right` | `Center` |
| `Full` | `Center`（居中） | —（面板铺满放置区） |
| `TopEdgeAlignedLeft` | `Top` | `Start` |
| `TopEdgeAlignedRight` | `Top` | `End` |
| `BottomEdgeAlignedLeft` | `Bottom` | `Start` |
| `BottomEdgeAlignedRight` | `Bottom` | `End` |
| `LeftEdgeAlignedTop` | `Left` | `Start` |
| `LeftEdgeAlignedBottom` | `Left` | `End` |
| `RightEdgeAlignedTop` | `Right` | `Start` |
| `RightEdgeAlignedBottom` | `Right` | `End` |

> 普通四向的「居中」是推断：`FlyoutPlacementMode` 文档只写方位，没有写对齐；*EdgeAligned 变体
> 的存在说明普通变体不贴边。待真机核对（T92）。

### 交互与事件

- 打开：`MetroFlyout::show_at(ctx, target, build)` —— 以 `target` 为锚点、`light_dismiss = true`、
  非模态；`build` 拿到内容根（面板自身 id），往里插任意子树，并返回首焦点控件（`None` = 焦点落在面板上）。
  发 `FlyoutOpened { target, popup }`。
- 焦点：打开后焦点进入浮层（首焦点控件，或面板本身）；面板 `focus_visual = false`（不画焦点框）。
  关闭时框架把焦点交还 `target`（`Tree::close_popup` 的既有语义）。
- 轻触外部：框架 light dismiss（整次点击被吞掉，不落到底下控件），焦点交还锚点；
  关闭信号是框架动作 `PopupDismissed`（来源 id = 弹层 id）。
- **Esc**：浮层自己处理（发 `FlyoutClosed { popup }` 后关闭）；内容控件先拿到 Esc，未消费才冒泡到浮层。
- `MetroFlyout::hide(ctx, popup)`：程序化关闭，先发 `FlyoutClosed { popup }`。
- 模态与否：本控件**非模态**（`modal = false`）——模态会禁掉点外部关闭，与 light dismiss 互斥。
  Tab 序按框架非模态规则：`[弹层, 根]`。
- 无障碍：`AccessRole::Group`，名字由 `with_accessible_name` 提供（缺省「浮层」）。

### API

| 项 | 签名 |
|---|---|
| 构造 | `MetroFlyout::new()` / `.with_placement(FlyoutPlacement)` / `.with_gap(f32)` / `.with_accessible_name(impl Into<String>)` |
| 打开 | `show_at(ctx, target, build) -> WidgetId`（指针）；`show_at_keyboard(...)`（键盘）；`show_at_with(ctx, target, keyboard, build)` |
| 关闭 | `hide(ctx, popup)` |
| 事件 | `FlyoutOpened { target, popup }` / `FlyoutClosed { popup }` |

### 未实现 / 差异（T92）

- 亚克力底 → 纯色 `surface` + `Elevation::FLYOUT`；
- 内容 `ScrollViewer` → 裁剪；
- `FlyoutThemeTouchMinWidth 240` → 未接（无触摸专用度量）；
- `FlyoutBase.ShowMode`（1809 / 2004 的 Auto / Standard / Transient / …）→ 未实现；Gallery 第二例
  改演示 `Placement` 选项；
- `FlyoutPlacementMode.Auto` → 未实现（本库实现 13 项显式方位的其余全部；缺省 `Bottom`）；
- 普通四向的居中对齐待真机核对。
## 65 · AppBarButton（AppBarButton 参考）

> 数据源：`microsoft-ui-xaml/dev/CommonStyles/AppBarButton_themeresources_v1.xaml`
> （WinUI 2 `winui2/main` 的 **v1** 字典；非 v1 是 Win11 一代，不取）。
> 高度用的 `AppBarThemeMinHeight` / `AppBarThemeCompactHeight` / `AppBarButtonContentHeight`
> 不在该文件内，值取自 v1 时代 Reveal 主题字典
> `Materials/Reveal/RevealBrush_rs1_themeresources_v1.xaml:623-625`（16 / 56 / 40），
> 因未进 `docs/UWP_PRIMARY_SOURCES.md` 登记 **T93**。

### 结构与尺寸

```
┌──────────────────────────────┐
│         图标 16（上 12）      │
│          （下 4）             │
│   标签 12 pt（左右 2、下 8）  │
└──────────────────────────────┘
        宽 68（v1 `Width=68`，L112）
```

| 项 | 值 | 出处 |
|---|---|---|
| 宽 | **68** | `AppBarButton_themeresources_v1.xaml:112` |
| 带标签高 | 最小 **56**；标签换行时按行数长高（行高 16） | `AppBarThemeMinHeight`（T93）+ 模板行结构 |
| 折叠高 | **40** | `LabelCollapsed` 状态 → `AppBarThemeCompactHeight`（T93） |
| 图标 | **16 × 16**，上 12、下 4，水平居中 | `AppBarButtonContentHeight`；`ContentViewboxCollapsedMargin = 0,12,0,4` |
| 标签 | 12 pt / 行高 16，左右 2、下 8，居中，换行（宽 64） | `AppBarButtonTextLabelMargin = 2,0,2,8`；`TextWrapping=Wrap` |
| 背景 | 常态 **透明**（`AppBarButtonBackground` → Transparent） | 同文件主题字典 |
| 边框 | 1 px 透明（视觉无描边） | `AppBarButtonBorderBrush*` 全 Transparent |
| 圆角 | `Square` | Kanesumi 铁律 6 |

### 图标来源

照 UWP `IconElement` 的三种可用形态（`AppBarIcon`）：

| `AppBarIcon` | UWP 对应 | 绘制 |
|---|---|---|
| `Symbol(Symbol)` | `SymbolIcon` | 本库画稿；缺图退回 Segoe MDL2 码位字形 |
| `Glyph(char)` | `FontIcon` | 正文字体 16 px 字形 |
| `Bitmap(Icon)` | `BitmapIcon` / `PathIcon` | 已光栅化位图，按前景染色 |

PathIcon 由调用方先把路径光栅化成 `Icon`；控件不解码 SVG（与 `MetroIconSlot` 同口径）。

### 视觉状态（`CommonStates`，全部瞬时）

| 态 | 底 | 前景 |
|---|---|---|
| Normal | 透明 | `on_surface`（BaseHigh） |
| PointerOver | `HighlightListLow` **10%**（`hover_tint`） | `on_surface` |
| Pressed | `HighlightListMedium` **20%**（`press_tint`） | `on_surface` |
| Disabled | 透明 | `on_surface` × `disabled_opacity` |
| Focused | 框架统一画焦点环，控件不另画 | — |

> 悬停 / 按下取值见 `docs/UWP_PRIMARY_SOURCES.md` §3.2（AppBarButton 行）。
> 高对比走乙族（透明底 + ButtonText，悬停 / 按下底 Highlight、字 HighlightText）。

### 可选 Reveal（`AppBarButtonRevealStyle`，默认关）

`with_reveal(true)` 时照 `docs/research/reveal/README.md` §9.2：

| 态 | 底刷 | 边框刷 |
|---|---|---|
| Normal | `TransparentReveal` | `BackgroundTransparentRevealBorder` |
| PointerOver | `HighlightListLowReveal` | `TransparentRevealListLowBorder` |
| Pressed | `HighlightListMediumRevealListLow` | `TransparentRevealListLowBorder` |

> 本库的边框光只有一个主题光色，PointerOver / Pressed 用 `Transparent` 档近似
> `TransparentRevealListLowBorder` 的 ListLow 光色；登记 **T94**。

### 交互与事件

- 点击（按下后在同一矩形内释放）或 **Enter / Space**（`repeat=false`）发
  `AppBarButtonClicked`；
- 可选键盘加速键（`AppBarShortcut::ctrl('s')` 等）：**只在控件持有键盘焦点时**匹配
  `KeyDown` 的键与修饰键；元素树没有全局快捷键路由，宿主若要全局加速键需在 App 层另行分发；
- 无障碍：`AccessRole::Button`，名字 = 标签（空标签时取 Symbol 名）。
- `AllowFocusOnInteraction=False` 属 UWP 的指针不夺焦语义；元素树上焦点与激活由框架统一，
  本控件 `focusable() = true`，**未复刻「点击不夺焦点」**（否则 Tab / 加速键无法工作）。

## 66 · AppBarToggleButton（AppBarToggleButton 参考）

> 数据源：`microsoft-ui-xaml/dev/CommonStyles/AppBarToggleButton_themeresources_v1.xaml`
> （v1 字典）。尺寸 / 图标 / 标签与 §65 完全同型，这里只列差异。

### 视觉状态（选中族）

| 态 | 底 | 前景 |
|---|---|---|
| Normal（未选） | 透明 | `on_surface` |
| PointerOver（未选） | `HighLightOverlayPointerOver` = ListLow 10% | `on_surface` |
| Pressed（未选） | `HighLightOverlayPressed` = ListMedium 20% | `on_surface` |
| Checked | `BackgroundChecked` = **强调色** | `ForegroundChecked` = **BaseHigh（`on_surface`）** |
| CheckedPointerOver | 强调色 + ListLow 10% | BaseHigh |
| CheckedPressed | 强调色 + ListMedium 20% | BaseHigh |
| CheckedDisabled | 强调色 × `disabled_opacity` | `on_surface` × `disabled_opacity` |
| Disabled（未选） | 透明 | `on_surface` × `disabled_opacity` |

> **不要照 `MetroToggleButton` 的「选中恒白」**：v1 的 `AppBarToggleButtonForegroundChecked`
> 是 `SystemControlHighlightAltBaseHighBrush`（暗白 / 亮黑），与常态前景同色。
> 选中底三态恒 Accent，交互只叠中性高光层（`AccentOverlayBackground`）。

### 可选 Reveal（`AppBarToggleButtonRevealStyle`，默认关）

底：未选三态同 §65；选中时先铺 Accent，再叠
`HighLightOverlayCheckedPointerOver`（ListLow）/ `…CheckedPressed`（ListMedium）。
边框：Normal / Checked 为 `BackgroundTransparentRevealBorder`，Over / Pressed 为
`HighlightTransparentRevealBorder`；本库同样用 `Transparent` 档近似（T94）。

### 交互与事件

- 点击 / Enter / Space / 匹配的加速键：切换 `IsChecked` 并发
  `AppBarToggleChanged { checked: Option<bool> }`（`None` = 不确定态）；
- 两态：`Unchecked ⇄ Checked`；`IsThreeState` 时 `Checked → Indeterminate → Checked`；
- 无障碍：`AccessRole::Button`，名字 = 标签，`checked` 上报当前态。
- 模板里的 `OverflowCheckGlyph` 只在**溢出菜单**中使用；主命令区不画勾，选中由强调色底表达。
  dn-1b 的 CommandBar 溢出区若要勾，需另接线。

## 67 · AppBarSeparator（AppBarSeparator 参考）

> 数据源：`microsoft-ui-xaml/dev/CommonStyles/AppBarSeparator_themeresources_v1.xaml`。

| 项 | 值 | 出处 |
|---|---|---|
| 线宽 | **1** | `AppBarSeparatorWidth = 1` |
| 边距 | 左 **16** / 上 **12** / 右 **15** / 下 **12** | `AppBarSeparatorMargin = 16,12,15,12` |
| 固有尺寸 | **32 × 40**（1+16+15；高取 `AppBarThemeCompactHeight`，T93） | 同上 + `Compact` 状态 |
| 纵向 | `Stretch`（`FullSize` 语义）；线随宿主高度拉长，上下各让 12 | 模板 `FullSize` |
| 前景 | `SystemControlForegroundBaseMediumLowBrush` = BaseMediumLow **40%** | 主题字典；`UWP_PRIMARY_SOURCES` §3.1 |
| 圆角 | 无（1 px 矩形） | — |

- 实现取 `on_surface × 0.4`：暗 `#66FFFFFF`、亮 `#66000000`，与一手源同值；
- 高对比：`ButtonText`（禁用 `GrayText`）；
- v1 `IsTabStop=False`：不占 Tab 位、无焦点、不进无障碍树、不发动作。
