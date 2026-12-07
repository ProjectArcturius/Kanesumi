# dg-9 · Gallery 目录与首页改照 XCG 1.1.1.0 真机（交付）

上位：Ether `docs/DECISIONS_2026-12-06.md` §4；真机采样 `docs/research/xcg_1.1.1.0/SAMPLING_2026-12-07.md`
（以它为准，同目录 `README.md` 的源码结论已被真机推翻）。分支 `oc/dg-9`，基线 `main`。

**结论：目录 / 侧栏 / 落地页 / What's New / 分类页 / 卡片六块按真机重做完毕**，三段式首页
（New / Updated / Preview）与状态徽标已删。验收三条全绿（见 §六）。**两处与真机仍有可见差异**
（侧栏返回键 / 汉堡高 40 而非 44；页面内容起点仍让出导航 Header Margin 56/44），另有
**横幅照片替身**与**窄档卡片不拉满宽**两处按任务书取值，均登记在 §五与 `CANON_VS_TEMPORARY`。
控件页正文未动。

## 一、目录：9 组 + Kanesumi

`catalog.rs::Category::ALL` 现为 10 项：真机 9 组（json 原序，非字母序）+ 末尾 `Kanesumi`。
`Category` 枚举、slug、i18n 键、组图标全部改写；13 组时代的 8 个分类删除。

### 1.1 真机 60 项逐项对照

`ia_store.tsv` 的 60 个控件项（不含 All controls / What's New 两个外壳页）。「在册」= 本仓
`CONTROLS` 有同名项并按本表归组；「未建」= 本仓没有该控件页。N / U / P = 真机的
New / Updated / Preview 标记，本仓的 `Status` 口径沿用 dg-5 记录，未按真机改。

| 真机组 | 真机项 | 本仓 slug | 状态 |
|---|---|---|---|
| Commanding | AppBarButton | `app-bar-button` | 在册 |
| Commanding | AppBarSeparator | —（未建） | 未建 |
| Commanding | AppBarToggleButton | —（未建） | 未建 |
| Commanding | Button | `button` | 在册 |
| Commanding | CommandBar | —（未建） | 未建 |
| Commanding | ContentDialog | `content-dialog` | 在册 |
| Commanding | HyperlinkButton | —（未建） | 未建 |
| Commanding | MenuFlyout | `menu-flyout` | 在册 |
| Commanding | RepeatButton | —（未建） | 未建 |
| Commanding | SwipeControl | `swipe-control` | 在册（N） |
| Commanding | ToggleButton | —（未建） | 未建 |
| Collections | ComboBox | `combo-box` | 在册 |
| Collections | FlipView | —（未建） | 未建 |
| Collections | GridView | `grid-view` | 在册 |
| Collections | ListBox | `list` | 在册 |
| Collections | ListView | `list-view` | 在册 |
| Collections | PullToRefresh | —（未建） | 未建（N） |
| Collections | TreeView | `tree-view` | 在册（N） |
| Collections | SemanticZoom | —（未建） | 未建 |
| Data Input | CalendarDatePicker | `calendar-date-picker` | 在册 |
| Data Input | CalendarView | `calendar-view` | 在册 |
| Data Input | CheckBox | `check-box` | 在册 |
| Data Input | ColorPicker | `color-picker` | 在册（N） |
| Data Input | DatePicker | —（未建） | 未建 |
| Data Input | RadioButton | `radio-buttons` | 在册 |
| Data Input | RatingControl | `rating-control` | 在册（N） |
| Data Input | Slider | `slider` | 在册 |
| Data Input | TimePicker | —（未建） | 未建 |
| Data Input | ToggleSwitch | `toggle-switch` | 在册 |
| Indicators | ProgressBar | `progress-bar` | 在册 |
| Indicators | ProgressRing | `progress-ring` | 在册 |
| Layout controls | Border | `border` | 在册 |
| Layout controls | Canvas | —（未建） | 未建 |
| Layout controls | Flyout | —（未建） | 未建 |
| Layout controls | Grid | `grid` | 在册 |
| Layout controls | ParallaxView | `parallax-view` | 在册（N） |
| Layout controls | RelativePanel | —（未建） | 未建 |
| Layout controls | ScrollViewer | `scroll-view` | 在册 |
| Layout controls | SplitView | `split-view` | 在册 |
| Layout controls | StackPanel | `stack-panel` | 在册 |
| Layout controls | ToolTip | `tooltip` | 在册 |
| Layout controls | VariableSizedWrapGrid | `variable-sized-wrap-grid` | 在册 |
| Layout controls | ViewBox | —（未建） | 未建 |
| Navigation | Hub | —（未建） | 未建 |
| Navigation | NavigationView | `navigation-view` | 在册（N） |
| Navigation | Pivot | `pivot` | 在册 |
| Rich Content | Image | `image` | 在册 |
| Rich Content | InkCanvas | —（未建） | 未建 |
| Rich Content | MediaElement | —（未建） | 未建 |
| Rich Content | MediaPlayerElement | —（未建） | 未建 |
| Rich Content | PersonPicture | `person-picture` | 在册（N） |
| Styles | Acrylic | `acrylic` | 在册（N） |
| Styles | Reveal | —（未建） | 未建（N） |
| Styles | RevealFocus | —（未建） | 未建（N） |
| Text controls | AutoSuggestBox | `auto-suggest-box` | 在册 |
| Text controls | PasswordBox | `password-box` | 在册 |
| Text controls | RichEditBox | —（未建） | 未建 |
| Text controls | RichTextBlock | `rich-text-block` | 在册 |
| Text controls | TextBlock | `text-block` | 在册 |
| Text controls | TextBox | `text-box` | 在册 |

小计：真机 60 项里本仓有 38 项（按真机归组），22 项未建；Groups 的项数：
Commanding 5 / 11、Collections 5 / 8、Data Input 8 / 10、Indicators 2 / 2、
Layout 8 / 12、Navigation 2 / 3、Rich Content 2 / 5、Styles 1 / 3、Text 5 / 6。

### 1.2 基准外项（真机没有、按任务书 §一-2 归组）

`docs/elegance/winui2_gallery.tsv`（0.2.0 基准，源 XCG 1.2.26）里有、真机 1.1.1.0 没有的项。
带 `*` 的是本仓自己的页面（基准里也没有同名页），仍按语义就近归组。

| 归入 | 本仓 slug | 依据 |
|---|---|---|
| Commanding | `menu-bar` | 任务书 §一-2 裁量表（基准 Menus and Toolbars） |
| Commanding | `command-bar-flyout` | 同上 |
| Commanding | `drop-down-button` | 同上（基准 Basic Input，真机并入 Commanding 的按钮族） |
| Commanding | `split-button` | 同上 |
| Commanding | `context-menu`* | 本仓菜单页，跟随 MenuFlyout |
| Commanding | `dropdown-menu`* | 本仓菜单页，跟随 MenuFlyout |
| Collections | `table` | 基准 DataGrid 的最近对应物（多列行 + 表头） |
| Collections | `items-repeater` | 任务书 §一-2 裁量表 |
| Indicators | `info-badge` | 任务书 §一-2 裁量表（原 Status and Info） |
| Indicators | `info-bar` | 同上 |
| Layout controls | `teaching-tip` | 任务书 §一-2 裁量表（原 Dialogs and Flyouts） |
| Layout controls | `pips-pager` | 任务书 §一-2 裁量表（原 Scrolling） |
| Layout controls | `expander` | 任务书 §一-2 裁量表 |
| Layout controls | `two-pane-view`* | 本仓分栏容器，随 SplitView |
| Navigation | `breadcrumb-bar` | 任务书 §一-2 裁量表 |
| Navigation | `tab-view` | 任务书 §一-2 裁量表 |
| Navigation | `pager-control`* | 本仓页面件 |
| Navigation | `frame`* | 本仓页面导航件 |
| Styles | `animated-icon` | 任务书 §一-2 裁量表（动效五项进 Styles，不新开 Motion） |
| Styles | `easing` | 同上（基准 EasingFunction） |
| Styles | `typography`* | 本仓样式演示页 |
| Styles | `color`* | 本仓样式演示页 |
| Text controls | `number-box` | 任务书 §一-2 裁量表 |
| Text controls | `text-editor`* | 本仓文本页 |
| Text controls | `selectable-text`* | 本仓文本页 |

裁量表里**本仓没有目录项**的基准项（没有为它们造页）：XamlUICommand、StandardUICommand、
ToggleSplitButton、DataGrid（用 `table` 顶替语义，不是同一控件）、AutomationProperties、
Sound、IconElement、ColorPaletteResources、ConnectedAnimation、PageTransition、ThemeTransition、
ImplicitTransition。它们仍留在 `winui2_gallery.tsv` 的分母里，未从基准表删除。

### 1.3 删除的 13 组时代分类

`BasicInput` / `DateTime` / `DialogsFlyouts` / `Media` / `MenusToolbars` / `Motion` /
`Scrolling` / `StatusInfo` 从 `Category` 枚举、`ALL`、slug 表与 i18n 里一并删除；
`catalog` 测试 `thirteen_group_categories_are_gone` 钉住它们不会从 slug 复活。
`KANESUMI_GALLERY_PAGE` 的旧别名按语义落到新组：`animation` → Styles、`controls` → Commanding；
`design` / `tokens` / `input` / `structure` / `tiles` / `window` / `editor` / `catalog` 语义不变。

## 二、组图标映射（`L-wide-allcontrols.png` 侧栏）

用最接近的现有 `Symbol`（下表的「醚图」是本仓 bundled 图源的实际形状），不新画图标。

| 侧栏项 | 真机图形 | 本仓 `Symbol` | 醚图 | 判定 |
|---|---|---|---|---|
| All controls | 两枚叠放方块 | `Copy` | 单页 + 折角 | 近似（形状最近） |
| What's New | 时钟 | `Clock` | 时钟 | 一致 |
| Commanding | 软盘（保存） | `Save` | 软盘 | 一致 |
| Collections | 项目符号列表 | `Bullets` | 三行带点 | 一致 |
| Data Input | 带勾方框 | `Accept` | 圆圈勾 | 近似（本库无 CheckBox 图形） |
| Indicators | 点状圆环 | `Sync` | 循环箭头 | 近似（本库无 ProgressRing 图形） |
| Layout controls | 3×3 网格 | `ViewAll` | 2×2 网格 | 近似 |
| Navigation | 汉堡三线 | `GlobalNavigationButton` | 汉堡三线 | 一致 |
| Rich Content | 播放三角 | `Play` | 播放三角 | 一致 |
| Styles | 调色板 | `FontColor` | 三行 + 墨滴 | 近似（本库无调色板；Styles 含排版 / 颜色） |
| Text controls | 「Aa」 | `FontSize` | 单个 A | 近似（`Character` 的醚图是「#」，更差） |
| Kanesumi | —（本仓自留） | `Library` | 书库文件夹 | 自留组，无真机对照 |

## 三、侧栏数值（改前 / 改后）

| 项 | 改前 | 改后 | 出处 / 说明 |
|---|---|---|---|
| 顶部两项顺序 | What's New → All controls | **All controls → What's New** | SAMPLING §二；真机 All controls 在前 |
| 两项与分组之间 | 一条 `Separator` | **无分隔线** | 同上 |
| 分类数 | 13 + Kanesumi | **9 + Kanesumi** | 真机 9 组（§一） |
| 展开宽 | 320 | 320（未变） | `NAV_PANE_EXPANDED` |
| 项高 | 40 | 40（未变） | `NAV_ITEM_H` |
| 图标 | 16 | 16（未变） | 项内边 16 |
| 文字起点 | **44**（16 + 16 + 12） | **48**（16 + 16 + 16） | 新 `sizes::navigation_view::ICON_LABEL_GAP = 16`；XCG 真机 48 |
| 搜索框宽 | **294**（320 − 10 − 16） | **288**（320 − 16 − 16） | `NAV_SEARCH_MARGIN` (10,16) → (16,16) |
| 搜索框高 / 左缘 | 32 / 16 | 32 / 16（未变） | — |
| 选中态 | 左缘 3×16 强调条 + 选中底 | 未变 | `NAV_INDICATOR` |
| Settings | footer | 未变 | — |

侧栏图标改动落在共享控件 `kanesumi-controls/src/navigation_view.rs` 与
`kanesumi-core/src/sizes.rs`（新常量收进 sizes，避免生产段裸尺寸常量检查报警）；
`docs/CONTROL_SPEC.md` §28 的 Item / PaneSearch 两行已同步改写出处。
**未改**：返回键 / 汉堡键 40×40（真机 48×44）、搜索行顶（ours 80 / 真机 94）—— 不在任务书
§二-2 的数值清单内，见 §七。

## 四、页面结构（落地页 / What's New / 分类页）

### 4.1 落地页 = All controls

- `PageId::AllControls`（缺省启动页）与 `PageId::Home`（别名）都建 `pages::home::all_controls`：
  **250 高通栏横幅**（左缘 = 内容区左缘、不吃页边距）+ 白色 46 pt 细体标题压在横幅左上
  （内边 16 / 8）+ 全部 69 个目录项按 i18n 标题排序的卡片网格。
- 横幅内容沿用 dg-6 的元素树拼贴（4 张控件示例卡 + 3×3 分类符号格）；**底改成中性深灰
  `#262626`，拼贴整体下移 56** —— 白色标题若压在原 dg-6 的浅灰底 / 白卡上会看不见
  （首次截图实测）。登记 T88。
- 删除：`Status::SECTIONS` / `Status::index` / `Status::heading_key`、`catalog::by_status`、
  `catalog::sections`、`PageShared::home_sections`、`pages::home::home()`、`cards::category_card`
  与 `category_count_text`。`Status` 只剩 What's New 过滤一个用途。

### 4.2 What's New

- 新 `PageId::WhatsNew`（slug `whats-new`）：同款横幅 + 标题「新增功能」+ 所有
  `status != None` 的 11 项卡片网格，**不分段、无段标题**。
- 数据源是 `catalog::recent_controls()`（保持目录顺序）；网格 id 存 `PageShared::whats_new_grid`，
  点击 → 控件页（外壳 `grid_target`）。
- 当前 11 项 = New 9 + Updated 1（window）+ Preview 1（status-bar）。

### 4.3 分类页

- 页标题 **Title 级（24 / 行高 32 / Light，左 24）** + 间距 32 + 该组卡片网格；**无横幅、无摘要**
  （原来的 `header()` 会带 8 + 摘要 + 24，已不再用于分类页）。
- 组内顺序 = `CONTROLS` 的目录顺序（真机 json 原序的近似；不是字母序）。

### 4.4 兼容与钩子

- `KANESUMI_GALLERY_PAGE=home`、`KANESUMI_SNAPSHOT_PAGES=home` 语义不变：`home` 仍是可解析的
  `PageId::Home`，只是内容变成 All controls；`all-controls` 与 `whats-new` 是两个新 slug。
- 返回键语义未动（`back_visible = can_go_back()`，启动时无栈）。`FormLinkClicked("all-controls")`
  的转发保留（旧首页链接已随三段页删除，外部仍可发这个动作），用真 `MetroFormLink` 点击的
  测试钉住。
- `KANESUMI_GALLERY_DRIVE=nav` 的导航标记按新索引改写（0 = all-controls、1 = whats-new、
  ≥2 = `Category::ALL[index-2]`）。
- 离屏快照默认页表加了 `all-controls` / `whats-new`；`home` 仍可显式指定。

## 五、卡片与页边距

### 5.1 数值改前 / 改后

| 项 | 改前 | 改后 | 出处 |
|---|---|---|---|
| 卡尺寸 | 320 × 96 | **345 × 140** | SAMPLING §二（UIA 431×175 物理 ÷1.25） |
| 卡内边距 | 12 | 12（未变） | — |
| 图标 | 32，无固定内边 | **36，内边 12** | 真机 45 物理 ÷1.25 |
| 图标与文字列间距 | 12（标题 x 44） | **16（标题 x 64 = 12+36+16）** | 真机 titleText x=511 − 卡 x=431 = 80 物理 = 64 |
| 标题 | `base` 15/22 ExtraBold / `OnSurface` | **`body` 15/22 Normal / `Primary`（强调色）** | 真机标题是强调色、非粗体 |
| 摘要 | `caption` 13/18，最多 2 行 | **`body` 15/22，最多 4 行、末行省略** | 真机 UIA 文本块高 100 物理 = 80 = 4 × 20 |
| 状态徽标 | 右上 `MetroInfoBadge` | **删除**（真机没有） | 截图 / UIA 无徽标节点 |
| 卡底 | 透明（项壳 tint） | **浅 `#F4F4F4` / 深 `#1D1D1D`**（新 `MetroColors::card_fill`） | SAMPLING §二；T87 |
| 描边 | 无 | 无 | — |
| 卡间距 | 8（项壳 4 → 步进 332 / 108） | **16（项壳 4 → 视觉 20，步进 365 / 160）** | 真机 431+24=456 物理 = 365 |
| 页边距（宽 / 中 / 窄） | 24 / **56** / 24 | **24 / 24 / 14** | SAMPLING §二；T84 |

卡底由 **GridView 项壳**画（新 `GridView::with_item_fill`），不是卡模板：项壳先画底色、
再叠悬停 / 选中 tint，模板子树最后画；若卡模板自画实心底，悬停反馈会被整块盖掉。
回归测试 `item_fill_sits_under_hover_tint` 钉住「底色先于 hover_tint」的绘制顺序。

### 5.2 与真机仍有差异（如实记录）

1. **页面内容起点**：外壳仍走 `MetroNavigationView` 的 Header Margin（左 = pane + 56、上 = 44，
   内容从 y = 84 起）。XCG 1.1.1.0 的横幅 / 网格从 pane 右缘与窗口顶开始。改这一层会同时
   平移所有控件页（任务书禁改控件页），故本卡不动；截图里表现为横幅上方 84 px、左侧 56 px
   的空白。归后续外壳卡。
2. **窄档卡片**：真机窄档单列卡拉满可用宽（697×150 物理 ≈ 558×120）；本卡按任务书 §五-1
   固定 345×140，窄档只有一列、右侧留白。
3. **返回键 / 汉堡键**：控件仍是 40×40（真机 48×44），搜索行顶因此是 80（真机 94）。
   不在任务书 §二-2 的数值清单内（清单只列了展开宽、项高、图标列、文字起点、搜索框），未改。
4. **横幅不是照片**：真机是位图照片；本仓无授权资产，用「深底 + 元素树拼贴」替身（T88）。
5. **摘要行高**：本仓 `body` 行高 22（4 行 88），真机 20（4 行 80）；字号 15 一致。
6. 强调色取本仓主题默认（暮蓝 `#2D6FE0`，T2），不是 XCG 的 `#0078D7`；本卡不换主题色。

## 六、验证记录（逐条实际执行）

| # | 命令 | 结果 |
|---|---|---|
| 1 | `cargo test -p kanesumi-gallery` | **exit 0**：lib 160 passed；`behavior_controls` 18；`behavior_input` 17；`nav_hierarchy_snapshot` 1；doc 0；0 failed（含窄档边距两条新回归） |
| 2 | `cargo test -p kanesumi-element --test api_surface` | **exit 0**：1 passed。API 快照已按新表面重生成（见下） |
| 3 | `cargo clippy --workspace --all-targets` | **exit 0**：161 条 `^warning:`（门槛 ≤163）。新增 / 改动行 0 条；dg-8 点名的两条 gallery 告警（`env.rs:10`、`shell.rs:1067`）已随本次清理消失 |
| 4 | `cargo test -p kanesumi-controls` | **exit 0**：lib 1187 passed（含新回归 `item_fill_sits_under_hover_tint`）+ 全部集成套件 0 failed |
| 5 | `cargo test --workspace` | 仅 `kanesumi-harness` 的 `errors::tests` 两条 **并行** 失败（全局日志路径竞态，见 §八-1）；`--test-threads=1` 下 5/5 通过。不是本卡引入 |
| 6 | `cargo fmt --check` | 仓库本来就不全绿（a11y / harness 等既有差异）；本卡改动文件里无新增折行问题，未做全仓格式化 |

### 6.1 API 表面变化（`docs/API_SURFACE.txt`）

按测试提示 `cargo run -q -p kanesumi-element --example api_surface > docs/API_SURFACE.txt` 重生成，
逐行 diff 只有本卡有意的 4 加 1 改：

```
+ MetroColors.card_fill: Color [NE]
+ pub const ICON_LABEL_GAP: f32 = 16.0;                 （sizes::navigation_view）
+ pub const NAV_ICON_LABEL_GAP: f32 = 16.0;             （navigation_view，转发 sizes）
+ pub fn with_item_fill(mut self, fill: Option<Color>) -> Self;   （ListView / GridView）
- pub const NAV_SEARCH_MARGIN: (f32, f32) = (10.0, 16.0);
+ pub const NAV_SEARCH_MARGIN: (f32, f32) = (16.0, 16.0);
```

### 6.2 截图清单（`~/.local/state/kanesumi/dg-9/`，2× 离屏）

命令（宽 / 中两档各一次；`offscreen_pages` 走 `GalleryV2` 全外壳，含侧栏）：

```
KANESUMI_SNAPSHOT_DIR=~/.local/state/kanesumi/dg-9/wide KANESUMI_SNAPSHOT_SCALES=2 \
  KANESUMI_SNAPSHOT_THEMES=light,dark KANESUMI_SNAPSHOT_SIZE=1387x992 \
  KANESUMI_SNAPSHOT_PAGES=all-controls,whats-new,commanding \
  cargo run -q -p kanesumi-gallery --example offscreen_pages
# 同上，DIR=…/mid、SIZE=887x992
```

| 本仓截图（`dg-9/`） | 像素 | XCG 同名对照（`xcg-1110-20261207/`） |
|---|---|---|
| `wide/all-controls-light-2x.png` | 2774×1984 | `L-wide-allcontrols.png`（1734×992） |
| `wide/all-controls-dark-2x.png` | 2774×1984 | `D-wide-allcontrols.png` |
| `wide/whats-new-light-2x.png` | 2774×1984 | `L-wide-whatsnew.png` |
| `wide/whats-new-dark-2x.png` | 2774×1984 | 真机没拍深色 What's New（无对照） |
| `wide/commanding-light-2x.png` | 2774×1984 | `L-wide-cat-commanding.png` |
| `wide/commanding-dark-2x.png` | 2774×1984 | `D-wide-cat-commanding.png` |
| `mid/all-controls-light-2x.png` | 1774×1984 | `L-mid-allcontrols.png`（**侧栏收起态**：48 图标栏） |
| `mid/all-controls-dark-2x.png` | 1774×1984 | 真机没拍深色中档（无对照） |
| `mid/whats-new-light-2x.png` | 1774×1984 | 无 mid 真机截图 |
| `mid/whats-new-dark-2x.png` | 1774×1984 | 无 |
| `mid/commanding-light-2x.png` | 1774×1984 | 无 mid 真机分类页截图 |
| `mid/commanding-dark-2x.png` | 1774×1984 | 无 |

几何抽检（对 2× PNG 逐像素）：横幅 500 高（=250 逻辑）、卡 690×280（=345×140）、
横向步进 730（=365，视觉间距 20 逻辑）、纵向步进 320（=160）；浅色卡底 `#F4F4F4`、
深色卡底 `#1D1D1D`、横幅底 `#262626`、页底 `#FFFFFF`/`#000000` 全部与取样值一致。
**看图结论只能由调度者给**：请把上表左右两列并排看（尤其横幅替身、图标近似、内容起点偏移）。

## 七、未完成 / 不确定

- **需要人眼判断**：横幅「深底 + 拼贴」替身是否可接受；`Copy` / `Accept` / `Sync` / `ViewAll` /
  `FontColor` / `FontSize` 六个近似图标的观感；卡片 4 行摘要的疏密。这些我都只能核到几何与色值。
- **窄档（587 逻辑宽）没有出图**：验收只要求 1387 / 887 两档。窄档的页边距 14 已接线且**首帧即生效**
  （`on_width_class` + `PageShared::page_pad`，回归 `narrow_page_padding_is_14` / `new_page_uses_carried_page_pad`）；
  窄档卡片仍 345 定宽（§5.2-2）。
- **DPI 只有 125% 一档**（真机采样条件）：100% / 150% 未对拍，卡底 token 与页边距的量化误差未核。
- **hover / 键盘焦点 / 滚动中**的卡片外观没有截图；只对「项壳底色先于 hover_tint」做了绘制顺序单测。
- **What's New / 分类页的中档与深色**没有真机同名截图，只能按宽档同源推断。
- **i18n 四语文件**：`en-US` / `ja-JP` / `zh-TW` 仍是 dg-1 的单行占位（「未翻译」注释），
  没有可翻译的文案；本次只改 `zh-CN` 源并按 `domain!` 编译四份（缺文件会编译失败）。
  若要求四份都列键，需要先有译文 —— 把中文抄进英 / 日文件不是「同步」。
- §一-2 的归组是调度者裁量（动效五项进 Styles），用户仍可推翻；推翻时只改 `Category` 字段。

## 八、范围外发现（未顺手修）

1. **`kanesumi-harness` 两条错误日志测试并行竞态**（既有）：`errors::tests::report_writes_one_json_line_with_all_fields`
   与 `consecutive_identical_failures_fold_into_one_line` 共用 `set_log_path_for_test` 的全局路径，
   并行时互相写进同一文件（失败输出里能看到另一测试的 `org.ether.launcher` 行）。
   `--test-threads=1` 全过。与 dg-9 无关，未改。
2. **clippy 基线漂移**（既有）：`scripts/clippy-baseline.txt` 记 `kanesumi-controls (lib) 2`，
   当前工具链对**既有代码**报 7 条（`navigation_view.rs:938/1538/1650/1674/2600` 等，均不在本卡
   改动行）。总数 161 仍低于任务门槛 163，但 `verify.sh` 的逐目标比对会红；属工具链升级后没
   重写基线，未在本卡处理。
3. **`assets/kanesumi-assets` 子模块在本工作树里是空的**：`cargo clippy --workspace --all-targets`
   会因 `kanesumi-anim/tests` 读不到 `generated/rust/tokens_generated.rs` 直接失败。我按
   `.gitmodules` 执行 `git submodule update --init assets/kanesumi-assets`，检出到钉住的
   `b05370d`，**未改任何跟踪文件**。后续工人若在同一 worktree 跑全量 clippy 无需重复。
4. 控件页右栏（Documentation / Related controls，宽档 280）仍缺 —— 任务书 §六-2 明确另开 dg-10。
5. `Category::summary_key` 现在只用于运行时文字预热（分类页不显示摘要），保留是为 API 对称；
   若后续确认无用可在 dg-10 一并清理。
