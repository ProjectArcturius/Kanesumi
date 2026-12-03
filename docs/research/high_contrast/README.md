# 高对比一手源取证（tp-g2a，2026-12-03，Windows 侧）

> 任务书：`docs/third_party/tasks/tp-g2a-high-contrast-canon.md`；裁定：`THIRD_PARTY_PLAN.md` §〇-3 第 12 条。
> 正典节草案：Ether 主仓 `docs/KANESUMI_DESIGN.md` §Ⅵ（**草案，待用户过目**）。本文只放证据；规则以正典为准。
> 全表：同目录 `mapping.md`（908 行，由 `tools/` 两个脚本生成，可重跑）。
> 取数纪律照 `docs/UWP_PRIMARY_SOURCES.md` §Ⅰ：每个值带 `文件:行号`，引用解析到终端，找不到写「未在一手源中」。

## §0 结论

1. UWP 高对比是**两层坍缩**：控件键 → `SystemControl*Brush` 语义层 → 8 个运行时系统色。语义层按**族名**整族映射到同一色
   （§3.1），所以控件层看起来逐键不同，规律只有一张小表。
2. 字典里没有任何 alpha 混色：悬停 10% / 按下 20% / 选中 AccentLow 0.6 这些半透明全部变成实色 `Highlight`（§4-2）。
3. 边框**不加粗**，而是「透明边框变可见」：按钮 / 文本框 / 下拉框三种主题的边框都是 2 px，Default 下边框笔刷透明，高对比
   下变成 `ButtonText`（§4-3）。另有 18 个 Default 为 0 的厚度键在高对比下改为 1 / 2 px，4 个由 1 改为 2。
4. **焦点框加粗：未在一手源中**。高对比字典只改焦点框颜色（外 `ButtonText` / 内 `ButtonFace`），没有任何焦点厚度键（§4-5）。
5. 默认 8 色取本机 `hcblack.theme`（Windows 11 25H2 build 26200）：窗口底是 `#202020`，**不是纯黑**（§2.2）。

## §1 源与版本

| 记号 | 源 | 路径 | 版本 / 校验 |
|---|---|---|---|
| A | OS UWP 主题字典 | `C:\Program Files (x86)\Windows Kits\10\DesignTime\CommonConfiguration\Neutral\UAP\10.0.26100.0\Generic\themeresources.xaml` | SDK 10.0.26100.0，13124 行；`HighContrast` 段 **L1962–3919**（`Default` L4、`Light` L3920）；与 10.0.22621.0 同名文件 `cmp` 逐字节相同 |
| A2 | OS UWP 控件模板 | 同目录 `generic.xaml` | 同上；用于核对模板确实引用了表中的键 |
| C | WinUI 2.8.7 控件字典 | `github.com/microsoft/microsoft-ui-xaml` tag `v2.8.7` = commit `232a16e5ddfc22c9a1b79a2c51abeb9a39a94494`，`dev/<控件>/<控件>_themeresources.xaml` 与 `dev/CommonStyles/Common_themeresources_any.xaml` | 28 个控件字典 + 令牌字典，每份的 `HighContrast` 段；本机 NuGet 包 `microsoft.ui.xaml\2.8.7\…\Generic.xaml` 只含 ToggleButton 一段 HC，令牌在 PRI 里读不到（同 `UWP_PRIMARY_SOURCES.md` §Ⅰ-B） |
| T | 系统高对比主题 | `C:\Windows\Resources\Ease of Access Themes\{hcblack,hcwhite,hc1,hc2}.theme` | 四个文件 LastWriteTime 2024-04-01；`[Control Panel\Colors]` 段 L25–56 |
| R | 运行时 | WinRT `UISettings.UIElementColor` / `AccessibilitySettings`（`powershell.exe` 5.1）与 `HKCU\Control Panel\Colors` | 2026-12-03 本机读数，见 §2.1 |

`mapping.md` 里出处写法：`A:2111` = A 文件第 2111 行；`C:Button_themeresources.xaml:20` = C 中该文件第 20 行（完整仓内路径见 §6）。

## §2 八个系统色

### 2.1 三套名字的对应

| XAML 键（A 中引用） | `.theme` / 注册表键 | WinRT `UIElementType` | 本机非高对比读数（WinRT = 注册表） |
|---|---|---|---|
| `SystemColorWindowTextColor` | `WindowText` | `WindowText` | 0 0 0 |
| `SystemColorWindowColor` | `Window` | `Window` | 255 255 255 |
| `SystemColorHotlightColor` | `HotTrackingColor` | `Hotlight` | 0 102 204 |
| `SystemColorGrayTextColor` | `GrayText` | `GrayText` | 109 109 109 |
| `SystemColorHighlightColor` | `Hilight` | `Highlight` | 0 120 212 |
| `SystemColorHighlightTextColor` | `HilightText` | `HighlightText` | 255 255 255 |
| `SystemColorButtonTextColor` | `ButtonText` | `ButtonText` | 0 0 0 |
| `SystemColorButtonFaceColor` | `ButtonFace` | `ButtonFace` | 240 240 240 |

- 8 个 `SystemColor*Color` 在 A 的三段里**都没有定义**（`grep 'x:Key="SystemColor'` 0 命中），由运行时注入——与裁定「不在字典里写死」一致。
- WinRT 名与注册表名逐项读数相等（`Hotlight` = `HotTrackingColor` = 0 102 204 是唯一能区分的一项，也对上了）。
  XAML 键与 `UIElementType` 之间只是**同名对应**，⚠ 未在高对比开启状态下实测运行时注入值（本机 `HighContrast=False`，
  未切换系统主题，避免改动用户桌面）。

### 2.2 默认值：`hcblack.theme`（显示名「高对比黑色」，`themeui.dll,-2103`）

| 系统色 | `hcblack.theme` 行 | RGB | XAML `#AARRGGBB` | Kanesumi `RRGGBBAA` |
|---|---|---|---|---|
| WindowText | L38 `WindowText=255 255 255` | 255 255 255 | `#FFFFFFFF` | `FFFFFFFF` |
| Window | L37 `Window=32 32 32` | 32 32 32 | `#FF202020` | `202020FF` |
| Hotlight | L33 `HotTrackingColor=117 233 252` | 117 233 252 | `#FF75E9FC` | `75E9FCFF` |
| GrayText | L30 `GrayText=166 166 166` | 166 166 166 | `#FFA6A6A6` | `A6A6A6FF` |
| Highlight | L31 `Hilight=142 227 240` | 142 227 240 | `#FF8EE3F0` | `8EE3F0FF` |
| HighlightText | L32 `HilightText=38 59 80` | 38 59 80 | `#FF263B50` | `263B50FF` |
| ButtonText | L29 `ButtonText=255 255 255` | 255 255 255 | `#FFFFFFFF` | `FFFFFFFF` |
| ButtonFace | L28 `ButtonFace=32 32 32` | 32 32 32 | `#FF202020` | `202020FF` |

其余三套（同为 L28–38，供 tp-g2b 做主题切换时参考；显示名经 `SHLoadIndirectString` 解析）：

| 系统色 | `hcwhite`「高对比白色」 | `hc1`「高对比度 #1」 | `hc2`「高对比度 #2」 |
|---|---|---|---|
| WindowText | 61 61 61 | 255 255 255 | 255 255 255 |
| Window | 255 250 239 | 45 50 54 | 0 0 0 |
| Hotlight | 28 94 117 | 112 235 222 | 128 128 255 |
| GrayText | 103 103 103 | 166 166 166 | 166 166 166 |
| Highlight | 144 57 9 | 161 191 222 | 214 180 253 |
| HighlightText | 255 245 227 | 33 45 59 | 43 43 43 |
| ButtonText | 32 32 32 | 182 246 240 | 255 238 50 |
| ButtonFace | 255 250 239 | 45 50 54 | 0 0 0 |

### 2.3 对比度（WCAG 2.x 相对亮度公式，脚本计算）

| 前景 / 背景 | hcblack | hcwhite | hc1 | hc2 |
|---|---|---|---|---|
| WindowText / Window | 16.29 | 10.43 | 12.95 | 21.00 |
| ButtonText / ButtonFace | 16.29 | 15.65 | 10.75 | 17.53 |
| HighlightText / Highlight | 7.89 | 7.00 | 7.33 | 7.96 |
| Highlight / Window | 11.17 | 7.27 | 6.80 | 11.81 |
| Hotlight / Window | 11.50 | 6.94 | 9.02 | 6.45 |
| GrayText / Window | 6.69 | 5.43 | 5.32 | 8.63 |

四套主题所有成对组合都 ≥ 5.3:1；`HighlightText / Highlight` 四套都在 7.0–8.0 之间。这些对子正是 §3.2 规则里实际配对出现的组合。

## §3 映射规则（从字典归纳，逐条可回查）

### 3.1 语义层整族坍缩（A `HighContrast` 段 L1989–2087、L3291–3324）

| `SystemControl*` 族 | 高对比终端 | 行 | 族内例外 |
|---|---|---|---|
| `Background*` | ButtonFace | L1989–2007 | `BackgroundChromeBlackLow/MediumLow`（L2001–2002）→ 字面 `#33000000` / `#66000000` |
| `Disabled*` | GrayText | L2008–2017 | `DisabledChromeMediumLow`（L2015）→ ButtonFace |
| `FocusVisualPrimary` / `Secondary` | ButtonText / ButtonFace | L2018–2019 | `RevealFocusVisual`（L2020）→ `SystemAccentColor`，见 §5-3 |
| `Foreground*` | ButtonText | L2021–2039 | `ForegroundChromeBlackMediumLow`（L2035）→ ButtonFace |
| `HighlightAccent`、`Highlight*`（非 Alt） | Highlight | L2040、L2054–2067 | 无 |
| `HighlightAlt*` | HighlightText | L2041–2053 | 无 |
| `Hyperlink*` | Hotlight | L2068–2071 | `HyperlinkBaseMedium`（L2070）→ WindowText |
| `PageBackground*` | Window | L2072–2080 | `PageBackgroundMediumAltMedium`（L2074）带 `Opacity="0.6"` |
| `PageText*` | WindowText | L2081–2083 | 无 |
| `ErrorTextForeground` | WindowText | L2085 | — |
| `TransientBorder` / `TransientBackground` | ButtonText / 字面 `#FF2B2B2B` | L2086 / L2087 | 后者经 `SystemChromeMediumLowColor`（L1983）落到写死的深灰，见 §5-2 |
| `*Acrylic*Brush`（34 个） | Window（实色） | L3291–3324 | 无 |

Default 主题里同一族名的语义（Background = 控件面、Foreground = 控件字、Highlight = 交互高亮、HighlightAlt = 高亮上的字、
Disabled、Page）原样保留，只是每族收成一个色。控件层几乎全部经这一层取色，所以只要控件按 Default 的语义取键，高对比就自动成立。

### 3.2 控件状态规则

| # | 规则 | 证据（A 行号，C 为 WinUI 2.8.7） |
|---|---|---|
| R1 | 页面：底 Window，正文 WindowText | A L2072–2083；ContentDialog L2465–2466 |
| R2 | 有面控件静止：底 ButtonFace、字 ButtonText、边 ButtonText | Button L2111 / L2115 / L2119；TextControl L2608 / L2604 / L2612；ComboBox L2420 / L2427 / L2433 |
| R3 | 无面控件（项）静止：底 Transparent、字 ButtonText | AppBarButton L3637 / L3641；ListViewItem L3729 / L3735；MenuFlyoutItem L3506 / L3510；PivotHeaderItem L2677 / L2684 |
| R4 | **甲族**（有面控件）悬停 / 按下：底不变，字 + 边 → Highlight | Button L2112–2121；TextControl 边 L2613；ComboBox 边 L2434–2435；CheckBox 框线 L2196–2197；Radio 外圈 L2136–2137；Slider 拇指 L2095–2096；MenuBarItem 边 L3634–3635；Expander C L78–82 |
| R5 | **乙族**（项）悬停 / 按下：底 → Highlight，字 → HighlightText | AppBarButton L3638–3643；ListViewItem L3730–3731 / L3736；ComboBoxItem L2394–2395 / L2403–2404；MenuFlyoutItem L3507–3512；PivotHeaderItem L2678–2686；NavigationViewItem L3561–3574；TabView C L174–180 |
| R6 | 选中 / 开：底 Highlight，字与字形 HighlightText；列表族「选中 + 悬停 / 按下」仍同色 | ListViewItem L3732–3734 / L3737；ComboBoxItem L2406–2409 / L2397–2400；Pivot L2680–2689；NavigationView L3568–3582；CheckBox 填充 L2211 + 勾 L2223；Switch 轨道 L2271 + 钮 L2283；InfoBadge C L42–43 |
| R7 | 勾选 / 开关的「选中 + 悬停」反相 | CheckBox 填充 ButtonFace + 勾 ButtonText（L2212 / L2224）；Switch 轨道 HighlightText + 钮 Highlight（L2272 / L2284）；Radio 圆芯 Highlight + 点 HighlightText（L2148 / L2152） |
| R8 | 禁用：字、边、字形 → GrayText；底保持 ButtonFace 或 Transparent | Button L2114 / L2118 / L2122；TextControl L2611 / L2607 / L2615；CheckBox L2162 / L2198 / L2226；列表行另有不透明度 0.55（L3750，§4-2） |
| R9 | 焦点：系统焦点框外 ButtonText、内 ButtonFace；文本框聚焦 = 边 Highlight、底不变；下拉框键盘焦点 = 底 Highlight + 字 HighlightText | L2018–2019、ListViewItem L3738–3739；TextControl L2610 / L2614；ComboBox L2424 / L2429（显现机制参 `UWP_PRIMARY_SOURCES.md` §Ⅱ「accent_low_tint」行） |
| R10 | 链接：Hotlight | L2068–2071；InfoBar 链接 C L76 |
| R11 | 弹层：面板底 ButtonFace + 边 ButtonText；对话框 / 教学提示底 Window；轻量关闭遮罩 Window × 0.6 | MenuFlyoutPresenter L3504–3505；ToolTip L2530–2531；ComboBox 下拉 L2446–2448；ContentDialog L2465–2467；TeachingTip C L54 / L58；遮罩 L2719 / L3529 → L2074 |
| R12 | 强调色不出现：accent 族改指 Highlight / ButtonFace / ButtonText | L2040、L2061–2063、L1989、L2021；进度条前景 C ProgressBar L20；评分选中 L3548；Pips 选中 C L73 |
| R13 | 状态色收拢：InfoBar 四种严重度底都是 Window、图标底都是 Highlight，只靠图标字形区分；进度条错误 Hotlight、暂停 WindowText | C InfoBar L59–72；C ProgressBar L23–24 |

模板确实消费这些键（抽查 Button）：A2 L6239–6243 设 `ButtonBackground` / `Foreground` / `BorderBrush` / `ButtonBorderThemeThickness`，
`PointerOver` / `Pressed` / `Disabled` 三个视觉状态在 L6278–6317 逐键换成对应的 `…PointerOver` / `…Pressed` / `…Disabled`。

### 3.3 Kanesumi 控件速查（`CONTROL_MATRIX.md` 清单；逐键全表见 `mapping.md`）

记法：底 / 字 / 边；`—` = 字典里该状态无此部位的键；甲 / 乙 = R4 / R5 族。

| 控件（UWP 对应） | 静止 | 悬停 / 按下 | 选中 / 开 | 禁用 | 出处 |
|---|---|---|---|---|---|
| MetroButton（Button） | ButtonFace / ButtonText / ButtonText | 甲：底不变 / Highlight / Highlight | — | ButtonFace / GrayText / GrayText | A L2111–2122 |
| MetroIconButton（AppBarButton） | Transparent / ButtonText | 乙：Highlight / HighlightText | 子菜单开：Highlight / HighlightText | Transparent / GrayText | A L3637–3648、L3903–3906 |
| MetroSwitch（ToggleSwitch） | 关：轨道透明、轨道边 ButtonText、钮 ButtonText | 关悬停：边与钮 Highlight；关按下：轨道 Highlight、钮 HighlightText | 开：轨道与边 Highlight、钮 HighlightText（悬停反相 R7） | 全部 GrayText，开态钮 Window | A L2263–2286 |
| MetroCheckBox | 框线 ButtonText、填充透明 | 框线 Highlight | 填充 Highlight、勾 HighlightText | GrayText | A L2195–2230 |
| MetroRadioButtons（RadioButton） | 外圈 ButtonText | 外圈 Highlight | 外圈 Highlight、圆芯 HighlightText、点 Highlight | GrayText | A L2135–2158 |
| MetroTextBox / TextField / PasswordBox（TextControl） | ButtonFace / ButtonText / ButtonText；占位 WindowText | 边 Highlight | 聚焦：边 Highlight；选区 Highlight | 底 ButtonFace、字边 GrayText | A L2604–2622 |
| MetroSelectorFlyout（ComboBox） | ButtonFace / ButtonText / ButtonText | 悬停底 Window、边 Highlight；按下底 ButtonFace、边 Highlight | 项：乙族；键盘焦点 Highlight / HighlightText | GrayText | A L2393–2448 |
| MetroDropdownMenu / ContextMenu（MenuFlyout） | 面板 ButtonFace + 边 ButtonText；项 Transparent / ButtonText | 乙 | 子菜单开：乙 | 项 GrayText | A L3504–3529、L2640–2655、L3860–3863 |
| MetroList（ListViewItem） | Transparent / ButtonText | 乙 | Highlight / HighlightText | 不透明度 0.55 | A L3729–3750 |
| MetroTabRow（Pivot） | Transparent / ButtonText | 乙 | Highlight / HighlightText，管道 HighlightText | GrayText | A L2677–2692 |
| MetroTabView | ButtonFace / WindowText | 乙 | 底 Window、字 Highlight | Window / GrayText | C TabView L171–186 |
| MetroMenuBar | Transparent / — / ButtonText | 底 ButtonFace、边 Highlight | 同悬停 | — | A L3627–3636；C 同值 |
| MetroDialog（ContentDialog） | Window / WindowText / ButtonText | — | — | — | A L2465–2467 |
| MetroSlider | 轨道 ButtonText、已选段 Highlight、拇指 ButtonText | 拇指 Highlight | — | GrayText | A L2094–2109 |
| MetroScrollView（ScrollBar） | 轨道 Window + 描边 ButtonText，拇指 ButtonText | 拇指 Highlight；箭头字 HighlightText | — | GrayText | A L2329–2362 |
| MetroProgressBar / Ring | 条：前景 Highlight、底 Window、边 WindowText；环：Highlight / ButtonFace | — | 暂停 WindowText、错误 Hotlight | — | C ProgressBar L18–24；C ProgressRing L19–20 |
| MetroInfoBar | 底 Window、图标底 Highlight + 字形 HighlightText、文字 WindowText、边 ButtonText | — | — | — | C InfoBar L59–79 |
| MetroInfoBadge | Highlight / HighlightText | — | — | — | C InfoBadge L42–43 |
| MetroExpander | 头 ButtonFace / ButtonText / ButtonText；内容 Window + 边 WindowText | 甲 | — | GrayText | C Expander L76–100 |
| MetroNavigationView | 窗格 Window；项 ButtonFace / ButtonText | 乙 | Highlight / HighlightText | GrayText | A L3556–3582 |
| MetroRatingControl | 未选星 ButtonText | 同 | 已选星 Highlight | GrayText | A L3547–3554 |
| ToolTip | ButtonFace / ButtonText / ButtonText | — | — | — | A L2529–2531 |
| 超链接 / 焦点框 / 页面 | Hotlight；外 ButtonText 内 ButtonFace；Window / WindowText | — | — | — | A L2018–2019、L2068–2083 |

其余控件（PipsPager / PersonPicture / DropDownButton / BreadcrumbBar / SplitButton / PagerControl / TitleBar / TeachingTip /
TreeView / ColorPicker / SwipeControl / NumberBox / AutoSuggestBox / CommandBarFlyout / SplitView）只列在 `mapping.md`；其中与两族规律
不一致或有冲突的见 §5。

## §4 结构差异（Default → HighContrast 的非颜色变化，脚本逐键比对）

1. **亚克力 → 实色**：A L3291–3324 的 34 个 `*Acrylic*Brush` 在高对比段全部是 `SolidColorBrush Color={SystemColorWindowColor}`。
2. **半透明 → 实色**：交互叠色 `HighlightListLow / Medium`（Default 为 `#19` / `#33` 叠色，`UWP_PRIMARY_SOURCES.md` §3.2）
   → Highlight 实色（L2064–2065）；选中叠色 `ListAccentLow / Medium / High`（0.6 / 0.8 / 0.9）→ Highlight 实色（L2061–2063）。
   不透明度键改为 1：`TextControlBackground/BorderThemeOpacity` 0.8 → 1（L2814–2815，Default L87–88）、
   `TextControlPointerOver…Opacity` 0.87 → 1（L2817–2818，Default L90–91）、`ProgressBarIndicatorPauseOpacity` 0.6 → 1（L2798，Default L71）、
   `PersonPictureEllipseBadgeStrokeOpacity` 0.8 → 1.0（L3619，Default L1661）、`AutoSuggestListBorderOpacity` 0 → 1（L2748，Default L21）。
   **高对比段里仅存的两处半透明**：轻量关闭遮罩 `PageBackgroundMediumAltMedium` Opacity 0.6（L2074）、列表行禁用不透明度 0.55（L3750，与 Default 相同）。
3. **边框：透明变可见，厚度大多不变**。按钮 / 下拉框 / 文本框 / 复选框边框三种主题都是 2（`ButtonBorderThemeThickness` L120 / L2847 / L4036；
   `ComboBoxBorderThemeThickness` L122 / L2849 / L4038；`TextControlBorderThemeThickness` L180 / L2907 / L4096；`CheckBoxBorderThemeThickness`
   L22 / L2749 / L3938）。变化在笔刷：`ButtonBorderBrush` Default → `SystemControlForegroundTransparentBrush` = Transparent（L361 → L279），
   高对比 → ButtonText（L2119 → L2039）；文本框 / 下拉框边框 Default 是 BaseMediumLow 40%（L854 / L675），高对比是 ButtonText 实色。
   - **Default 为 0、高对比改为 1 或 2 的 18 个键**——A：`CheckBoxCheckedStrokeThickness` 0→2（L2750）、`ToggleSwitchOnStrokeThickness` 0→2（L2833）、
     `MenuBarItemBorderThickness` 0→2（L3632）、`ListBoxBorderThemeThickness` 0→2（L3702）、`AppBarTopBorderThemeThickness` 0→0,0,0,2（L2840）、
     `AppBarBottomBorderThemeThickness` 0→0,2,0,0（L2838）、`ScrollBarTrackBorderThemeThickness` 0→1（L2801）、`ProgressBarBorderThemeThickness`
     0→1（L2893）、`SliderBorderThemeThickness` 0→1（L2903）、`PivotNavButtonBorderThemeThickness` 0→1（L2890）、`FlipViewButtonBorderThemeThickness`
     0→1（L2873）、`DateTimeFlyoutButtonBorderThickness` 0→1（L2869）、`PersonPictureEllipseStrokeThickness` 0→1（L3621）；
     C：`ExpanderChevronBorderThickness` 0→2（Expander L96）、`NumberBoxPopupSpinButtonBorderThickness` 0→2（NumberBox L51）、
     `TabViewButtonBorderThickness` 0→1（TabView L238）、`TabViewItemHeaderCloseButtonBorderThickness` 0→1（TabView L239）、
     `TreeViewItemBorderThemeThickness` 0→1（TreeView L138）。
   - **1 → 2 的 4 个键**（全在 C）：`InfoBarBorderThickness`（InfoBar L79）、`ExpanderHeaderBorderThickness`（Expander L85）、
     `BreadcrumbBarEllipsisFlyoutPresenterBorderThemeThickness`（BreadcrumbBar L123）、`TextControlBorderThemeThicknessFocused` 1,1,1,2 → 2
     （Common_themeresources.xaml L45，Default L17）。
4. **Reveal 关闭**：`AppBar(Ellipsis/Toggle)ButtonRevealBorderThemeThickness` 1 → 0（L3374–3376）；Reveal 笔刷键（L3348–3363 等）在高对比段全是实色。
5. **焦点框只换色，不加粗**：A 与 C 的高对比段都没有焦点厚度键；焦点相关只有 `SystemControlFocusVisualPrimary/SecondaryBrush`
   （L2018–2019）与各控件转引（如 ListViewItem L3738–3739）。A2 里的 `FocusVisualMargin`（如 L6251 `-3`）是不分主题的样式 setter。
   任务书举例的「焦点框加粗」**未在一手源中**，正典不写。
6. **布局尺寸**：A 只有 `AutoSuggestListViewItemMargin` 12,11,0,13 → 10,11,0,13（L2846，Default L119，左内边距 12 → 10），A 中再无其他尺寸变化；
   C 的 TreeView 在高对比段另给了一组项尺寸（L139–144：Margin 4,2 / Padding 0,3,0,5 / MinHeight 28 / ContentHeight 20），
   InfoBadge 图标高 8 → 9（InfoBadge L49，Default L19）。
7. **`HighContrastAdjustment`**：A2 里 9 处设为 `None`（抽查三处：L17602 属 `InkToolbarGlyphFontStyle`、L18434 属 `InkToolbarCustomPenButton` 模板、L19597 属 `GridViewItem` 模板），是运行时给文字自动加底板的开关，
   Kanesumi 无对应机制，只记事实。
8. **时长与缓动不变**：A 与 C 全部 HC 段的非颜色键逐键对 Default 比对（`tools/hc_resolve.py` 的 `parse` 结果），差异只有本节 2、3、4、6 列出的
   厚度 / 不透明度 / 尺寸，没有任何时长、KeyTime 或缓动键不同。

## §5 例外、冲突与未收（交用户裁定的在正典 §Ⅵ-6 再列一次）

1. **未收进表的键**：A 中 `*ThemeBrush` 后缀的 Win8 遗留键（集中在 L2932–3082）——此前已证明这类键定义了却不被样式引用
   （`UWP_PRIMARY_SOURCES.md` §Ⅱ 第 3 行）；Reveal 样式键（Kanesumi 不做 Reveal）。遗留键里有写死黑白的（L3015 / L3030–3031 / L3058–3073），一并不采。
2. **高对比段里写死的颜色**：`SystemBase*` / `SystemAlt*` / `SystemChrome*` / `SystemList*` 常量（L1963–1987）仍是暗色主题的字面值，
   `SystemErrorTextColor` = `#FFF000`（L1988，黄）。被语义层引用的只有 L2001–2002 与 `TransientBackground` → `#FF2B2B2B`（L2087）。
   这些不随用户主题变，`hcwhite` 下会出错——建议 Kanesumi 不采，按 R11 用 ButtonFace（待裁定）。
3. **强调色泄漏**：`SystemControlRevealFocusVisualBrush` → `SystemAccentColor`（L2020），仅 Reveal 焦点使用，不采。
4. **WinUI 2.8.7 TitleBar 的上游缺陷**：C TitleBar L52–59 的按钮颜色转引 `TextFillColorPrimary` 等，而这些键在高对比段被故意设成红色哨兵
   `#FF0000`（Common_themeresources_any.xaml L650–652，注释原文 “These are set to Red to notify that.”）。不得照抄；MetroTitleBar 待裁定（建议按乙族）。
5. **OS 与 WinUI 2 冲突**：
   - TreeView：A L3795–3821 是乙族（悬停 / 选中底 Highlight），C TreeView L102–136 是甲族（底保持 Window，字与边 Highlight，选中 + 悬停再换 ButtonText）。
   - RatingControl 说明文字：A L3554 ButtonText，C L39 WindowText。
   - SplitButton（只有 C）：悬停 / 按下底 HighlightText（L87–88）、选中 + 悬停底 ButtonText（L91），两族都不符。
   - TeachingTip 关闭钮（只有 C）：悬停底 HighlightText、字 Highlight（L62 / L66），同样反常。
6. **RadioMenuFlyoutItem**：C 文件无 `HighContrast` 段，未在一手源中。
7. **无 UWP 对应或无笔刷**：TwoPaneView / ParallaxView / AnimatedIcon / Grid / Repeater（纯布局或无模板笔刷）；StatusBar / TextEditor /
   SelectableText / RichTextBlock / SplitView 组合（Kanesumi 自有）。后四者正典按 R1–R11 归族，归法待裁定。

## §6 复现

```bash
# 1. WinUI 2.8.7 字典（固定 commit；放进空目录）
SHA=232a16e5ddfc22c9a1b79a2c51abeb9a39a94494
for p in Breadcrumb/BreadcrumbBar ColorPicker/ColorPicker CommandBarFlyout/CommandBarFlyout CommonStyles/Common \
  DropDownButton/DropDownButton Expander/Expander InfoBadge/InfoBadge InfoBar/InfoBar MenuBar/MenuBar \
  NavigationView/NavigationView_rs1 NumberBox/NumberBox PagerControl/PagerControl PersonPicture/PersonPicture \
  PipsPager/PipsPager ProgressBar/ProgressBar ProgressRing/ProgressRing RadioButtons/RadioButtons \
  RadioMenuFlyoutItem/RadioMenuFlyoutItem RatingControl/RatingControl ScrollView/ScrollView_rs1 SplitButton/SplitButton \
  SwipeControl/SwipeControl TabView/TabView TeachingTip/TeachingTip_rs1 TitleBar/TitleBar TreeView/TreeView \
  AutoSuggestBox/AutoSuggestBox SplitView/SplitView; do
  curl -sSo "$(basename $p)_themeresources.xaml" "https://raw.githubusercontent.com/microsoft/microsoft-ui-xaml/$SHA/dev/${p}_themeresources.xaml"; done
curl -sSO "https://raw.githubusercontent.com/microsoft/microsoft-ui-xaml/$SHA/dev/CommonStyles/Common_themeresources_any.xaml"
# 2. 解析 + 出表（Python 3，只读 XAML）
python -I tools/hc_resolve.py "<A 的路径>" <上一步目录> hc.json
python -I tools/hc_table.py hc.json mapping.body.md
```

`hc_resolve.py` 只认单行或以 `/>` 收尾的元素、按 `ResourceDictionary x:Key` 分段；解析顺序：本文件 HC 段 → 本文件无主题段 →
C 令牌字典 HC 段 → A 的 HC 段。重跑结果与本次一致（键数 A 1956、C 28 个文件共 465；`mapping.md` = 文件头 + `mapping.body.md`）。
