# XAML Controls Gallery 1.1.1.0：信息架构（源核对，2026-12-07）

> **2026-12-07 晚 · 已被真机推翻**：Store 包 1.1.1.0 的目录是 9 组（Commanding / Collections / Data Input / Indicators /
> Layout controls / Navigation / Rich Content / Styles / Text controls），落地页是 All controls；本文 §〇~§二、§四 的
> 源码结论（13 组、字母序、分隔线、首页三段）不适用于真机版本。以 `SAMPLING_2026-12-07.md` 与 `ia_store.tsv` 为准。

上位：Ether `docs/DECISIONS_2026-12-06.md` §4「Kanesumi Gallery 以 XAML Controls Gallery 1.1.1.0 为标准」。

## 〇、为什么是源核对，不是截图

Windows 侧今天不可达：本机在 `10.175.0.0/15` 无线网，Windows 的静态 `10.77.0.2/24` 在另一网段、无路由，
本机也没有 `ether` 这个 ssh 别名。截图核对等 Windows 上线再补（§五）。

替代证据：微软开源仓 `microsoft/WinUI-Gallery`（原 XAML-Controls-Gallery）commit `dcab2d0`
（2019-02-28）的源码，`XamlControlsGallery/Package.appxmanifest` 写 `Version="1.1.1.0"` —— 与真机同版本。
仓史自 2018-11-01 起，1.1.1.0 是最早发行版本，`git log` 里没有更早的目录形态。

证据分级：目录、外壳结构、页面组织是**源码实读** ✅；亚克力 / Reveal / 字重等**观感未核** ⚠️，等截图。

## 一、目录：13 个分类 + 两个外壳页

全量（含每项 `unique_id`）见同目录 `ia.tsv`。

| 分类 | 项数 | 条目 |
|---|---|---|
| Menus and Toolbars | 9 | XamlUICommand、AppBarButton、AppBarSeparator、AppBarToggleButton、CommandBar、MenuBar、CommandBarFlyout、MenuFlyout、SwipeControl |
| Collections | 7 | FlipView、GridView、ListBox、ListView、PullToRefresh、TreeView、DataGrid |
| Date and Time | 4 | CalendarDatePicker、CalendarView、DatePicker、TimePicker |
| Basic Input | 14 | Button、DropDownButton、HyperlinkButton、RepeatButton、ToggleButton、SplitButton、ToggleSplitButton、CheckBox、ColorPicker、ComboBox、RadioButton、RatingControl、Slider、ToggleSwitch |
| Status and Info | 3 | ProgressBar、ProgressRing、ToolTip |
| Dialogs and Flyouts | 2 | ContentDialog、Flyout |
| Scrolling | 2 | ScrollViewer、SemanticZoom |
| Layout | 9 | Border、Canvas、ItemsRepeater、Grid、RelativePanel、SplitView、StackPanel、VariableSizedWrapGrid、ViewBox |
| Navigation | 3 | Hub、NavigationView、Pivot |
| Media | 8 | AnimatedVisualPlayer、Image、InkCanvas、MediaElement、MediaPlayerElement、PersonPicture、Sound、WebView |
| Styles | 5 | Acrylic、Reveal、Reveal Focus、ColorPaletteResources、Compact Sizing |
| Text | 6 | AutoSuggestBox、PasswordBox、RichEditBox、RichTextBlock、TextBlock、TextBox |
| Motion | 7 | Connected Animation、Easing Functions、Page Transitions、Theme Transitions、Animation interop、Implicit Transitions、ParallaxView |

外壳页：`What's New`（`NewControls`）、`All controls`（`AllControls`），各自 0 项、不是分类。

侧栏顺序由 `NavigationRootPage.xaml.cs::AddNavigationMenuItems` 决定：先放 What's New、All controls，
再插一条分隔线，其余 13 组按**组标题字母序**排（`OrderBy(i => i.Title)`），Settings 在 footer。
按此，实际顺序是 Basic Input → Collections → Date and Time → Dialogs and Flyouts → Layout → Media →
Menus and Toolbars → Motion → Navigation → Scrolling → Status and Info → Styles → Text。

## 二、更正 12-06 的记录

`docs/STATE_KANESUMI_2026-12-06.md` §八 写「Win10 一代（XCG 1.1.1.0）分类是 Commanding / Collections /
Data Input / Indicators / Layout controls / Navigation / Rich Content / Styles / Text controls」「首页无横幅」。
与同版本源码不符：

1. 1.1.1.0 的分类是上表 13 个；`git grep Commanding` 在仓史全部检出里零命中，那 9 个名字不是这一代的语言。
2. 首页 `NewControlsPage.xaml` 有 **250 px 的视差横幅**（`ParallaxView` + `Image`，`VerticalShift=350`），
   下面才是 New / Updated / Preview 三段 GridView —— 首页是有横幅的。

以本文件为准；截图到位后再复核一次（可能出现观感层面的差异，但目录与结构不会有第二种答案）。

## 三、外壳结构（源码事实）

- **标题栏**：`App.xaml.cs::OnLaunched` 设 `ExtendViewIntoTitleBar = true`，三个标题按钮底色透明，
  应用名「XAML Controls Gallery」写在标题栏里（`NavigationRootPage.xaml` 的 `AppTitleBar`）。
- **导航**：一个 `mux:NavigationView`，`AlwaysShowHeader=true`，header 模板是 `PageHeader`（24 px 标题）；
  `AutoSuggestBox` 搜索在 pane 内、`QueryIcon=Find`；Settings 走 footer。
- **首页**：视差横幅 + 页头（标题 / 摘要 / 文档链接）+ New / Updated / Preview 三段卡片。
- **分类页**（`SectionPage`）：页头 + 该类控件卡网格。
- **控件页**（`ItemPage`）：`PageHeader`（标题 24、摘要、文档链接 + 复制字形）+
  若干 `ControlExample`：小标题 `SubtitleTextBlockStyle`、卡 1 px 描边 `SystemControlBackgroundListLowBrush`、
  卡底 `SystemControlBackgroundAltHighBrush`、右侧选项列底 `SystemControlPageBackgroundChromeLowBrush`、
  底部可展开源码。

## 四、与当前 Kanesumi Gallery 的差异

1. **Media 分类缺失**：基准 `winui2_gallery.tsv` 在范围内的 `Image`（4 示例）、`Sound`（3 示例）没有页面；
   `PersonPicture` 在 1.1.1.0 属 Media，我们在 Basic Input（`catalog.rs`）。
2. **侧栏顶部**：1.1.1.0 是 What's New / All controls 两项 + 分隔线；我们只有 13 个分类，
   首页靠返回键（`shell.rs::page_for_item`「侧栏只有 13 个分类」）。
3. **首页**：1.1.1.0 = 视差横幅 + New / Updated / Preview 三段；我们 = 标题 + 版本 + 全部控件链接 +
   最近 + 分类网格（`pages/home.rs`）。
4. **分类顺序**：两边都是字母序，差异只在 Media 缺失与末尾的 Kanesumi 自留分类（后者不在 0.2.0 分母）。
5. **控件页版式**：`dg-2` 的范式与上面第三段的数值需要逐项对数，本文件只给出参考侧取值。
6. **标题栏**：1.1.1.0 扩展进标题栏并写应用名；我们 tb-1 / tb-2 已做延伸，标题文字与高度待对。

## 五、待 Windows 截图核对

- 侧栏：亚克力是否生效、浅 / 深两套的底色与描边、折叠态宽度、分类是否可展开（源码里不可展开）。
- 卡片与页头：底色、描边、间距、标题字重与字号的实际观感。
- 首页横幅图的内容与裁切、三段的排列与卡片尺寸。
- 三档宽度下的 pane 模式与页边距。

## 六、下一步

- `pf-4` 合入后再写重建卡：`catalog.rs` / `shell.rs` / `home.rs` 与其有交叉（参 STATE §九-1）。
- 卡的范围：Media 分类与 Image / Sound 两页、侧栏顶部两项 + 分隔线、首页三段与横幅、页头 / 卡片对数；
  控件页本身不动（DECISIONS_2026-12-06 §4 第 3 条）。
