# tp-e1：拿现成的 Gallery 对照元件完整性（2026-12-03）

> 分支 `tp/e1`，自 `origin/main`（`2241d96`）拉出。机器 **t14p / Arch（当前分区）**、x86_64
> （DMI `ThinkPad T14p Gen 3`）。**不改产品代码、不改 gallery。**
> 产物：本报告 + `docs/third_party/reports/tp-e1/index.tsv`（截图索引）+
> `scripts/field/gallery_parity/run.sh`（启动与截图脚本）。截图本体在
> `~/.local/state/kanesumi/tp-e1/`（持久路径，不入仓）。

## 1. 结论

**对照做完了：GTK4（`gtk4-demo` 114 页 + `gtk4-widget-factory` 3 页）与 Kirigami（25 页）
逐页截图，共 144 张；Qt6 两个 Gallery 本机没有可执行文件，只按包内示例源码列名，标为源码推断。**

控件面结论按参照 Gallery 的重要度（**同一控件 ≥3 家参照 Gallery 里出现 = 高**）排，
参照共五家：GTK4 demo、GTK4 widget factory、Qt Widgets Gallery、Qt Quick Controls Gallery、Kirigami Gallery：

| 重要度 | 缺口 | 出现在几家 | 备注 |
|---|---|---|---|
| 高 | **通用工具栏容器**（`QToolBar` / `ToolBar` / `ActionToolBar`） | 4 | Kanesumi 只能用 `MetroIconButton` 手拼，无溢出折叠 |
| 高 | **按钮变体**：可勾选 / 扁平（文字）/ 独立链接按钮 | 4 | `MetroButton` 只有 `Standard` 与 `Accent` 两种 |
| 高 | **分组框 / 卡片容器**（`QGroupBox` / `GtkFrame` / `Frame` / Kirigami `Card`） | 4 | `Form` 的分区标题只是排版原语 |
| 高 | **页栈 / 推送导航**（`GtkStack` / `StackView` / Kirigami `PageRow`） | 3 | 无 push/pop 与返回栈 |
| 高 | **旋钮 `Dial`** | 3 | 按「≥3 家」算高，但产品优先级低（见 §5） |
| 中 | `RangeSlider`（双拇指） | 2 | Qt Quick、Kirigami |
| 中 | 抽屉 `Drawer` / 浮层页 `OverlaySheet` | 1 / 1 | 仅 Kirigami 有专门页面 |
| 中 | `Chip`、`GtkFlowBox` 流式换行 | 各 1 | 但会连带标签云、卡片墙 |
| 低 | `GtkLevelBar`、`ScrollIndicator`、`DelayButton`、`Tumbler`、`GtkShortcutsWindow`、`GtkAssistant`、媒体控件 | 1–2 | 遇具体应用再评估 |

**故意不做**（与 `KANESUMI_DESIGN.md` 冲突，不是缺）：参照 Gallery 里的大圆角、渐变 / 模糊背景、
平层阴影、涟漪；Kanesumi 按 §Ⅲ-1（直角）、§Ⅲ-3（纯色无渐变）、§Ⅳ-6（平面无阴影、无 ripple）执行。

## 2. 机器、包名与任务书的差异

任务书按 t14p = Debian 写。t14p 是**双系统**：Arch 在 `nvme0n1p3`（本次会话所在分区），
Debian 在 `nvme0n1p4`（**本次未切换、未挂载**）。因此：

- 机器口径写「t14p / Arch（当前分区）」，不提「t14p 不是 Debian」。
- 包名用 Arch 的 `gtk4-demos` / `kirigami-gallery` / `qt6-examples`；「`apt-cache search` 查 Debian 包名」
  这一步在 Arch 上不适用，也**没有为此切分区**。
- 三个包当前**本来就装着**，本轮**没有安装任何包、没有加第三方源、没有从源码编**。

核实命令与输出：

```text
$ cat /sys/class/dmi/id/product_version     → ThinkPad T14p Gen 3
$ head -2 /etc/os-release                   → NAME="Arch Linux" / ID=arch
$ findmnt -no SOURCE /                        → /dev/nvme0n1p3[/@]
```

```text
$ pacman -Q gtk4-demos kirigami-gallery qt6-examples
gtk4-demos 1:4.24.2-1
kirigami-gallery 26.08.3-1
qt6-examples 6.12.1-1
$ command -v gtk4-demo gtk4-widget-factory kirigami2gallery
/usr/bin/gtk4-demo
/usr/bin/gtk4-widget-factory
/usr/bin/kirigami2gallery
```

| 参照 Gallery | 可执行文件 | 本轮覆盖 |
|---|---|---|
| GTK4 Demo（`gtk4-demos`） | `/usr/bin/gtk4-demo` | ✅ 114 页 + 首屏，逐页截图 |
| GTK4 Widget Factory（`gtk4-demos`） | `/usr/bin/gtk4-widget-factory` | ✅ 3 页（GtkStack） |
| Kirigami Gallery（`kirigami-gallery`） | `/usr/bin/kirigami2gallery` | ✅ 25 页 + 首屏 |
| Qt Widgets Gallery（`qt6-examples`） | **无**：包内只有 `/usr/share/doc/qt6/examples/widgets/gallery/` 源码 | ❌ Qt 未覆盖（Arch 包内无可执行 Gallery），按源码列名 |
| Qt Quick Controls Gallery（`qt6-examples`） | **无**：同上 `quickcontrols/gallery/` 源码 | ❌ Qt 未覆盖（Arch 包内无可执行 Gallery），按源码列名 |

`qt6-examples` 在 Arch 上是「示例源码 + 文档」包（`pacman -Ql qt6-examples | rg '/usr/bin/'` 为空），
没有预编译的 Widgets / Quick Gallery 可执行文件；按任务书不从源码编，故 Qt 两列**只有源码级名称**，
逐控件表里注明「源码推断」，不冒充截图实测。

## 3. 跑法、命令与产出

### 3.1 为什么这样跑（承 tp-a7 / tp-a8 定型的无头跑法）

- 合成器**无头**起：`WLR_BACKENDS=headless` + `WLR_RENDERER=pixman`，独立 `XDG_RUNTIME_DIR`，
  不接管 DRM / seat，**全程没碰本机在用的 Plasma 会话**。
- 应用一律 `env -i`，只给本次跑法自己的 `HOME` / `XDG_RUNTIME_DIR` / `WAYLAND_DISPLAY=wayland-1`；
  Qt 侧加 `QT_QPA_PLATFORM=wayland QT_QUICK_BACKEND=software`，GTK 侧 `GSK_RENDERER=cairo`（无 GPU）。
- 截图用 `grim -o HEADLESS-1`；翻页用 `scripts/field/wl_inject.py`（虚拟指针 / 键盘，只连本次起的 socket）。
- gtk4-demo 每个示例一次 `gtk4-demo --run=<示例>`（`--list` 在无头里枚举 114 个）；
  widget-factory 点头部 `Page 1/2/3`；Kirigami **每页重开一次进程**再「搜索框过滤 → 点卡片」，
  避免上一页的抽屉 / 浮层残留干扰（第一版脚本在页内连续翻页时，`Drawers` 页的内联抽屉会挡住搜索框，
  截图会错位；已改成每页重开，见脚本注释）。

### 3.2 命令与退出码

```text
# 枚举 gtk4-demo 示例（无头 sway 里跑，用于脚本遍历）
env -i PATH=/usr/bin:/bin HOME=<case>/home XDG_RUNTIME_DIR=<case>/rt \
  WAYLAND_DISPLAY=wayland-1 GSK_RENDERER=cairo gtk4-demo --list

# 验收命令（全量：三组参照 Gallery）
bash scripts/field/gallery_parity/run.sh ~/.local/state/kanesumi/tp-e1
```

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `bash scripts/field/gallery_parity/run.sh <OUT>` | 0 | 144 张截图：gtk4-demo 115（114 示例 + 首屏）、widget-factory 3、kirigami 26（25 页 + 首屏） |
| `bash scripts/field/gallery_parity/run.sh <OUT> --only kirigami` | 0 | 修坐标后单跑 Kirigami 一节，26 张 |
| `bash -n scripts/field/gallery_parity/run.sh` | 0 | 语法检查 |

重跑产出**同一组文件名**（`<示例名>.png` / `pageN.png` / `<页面名>.png`），清单写在 `manifest.tsv`。
widget-factory 的 `Page 2` 与 `Page 3` 实拍几乎一样（都是「一个应用窗口」的拼装演示，只在个别控件状态上不同），
逐控件表按两页合并计，不重复列。

### 3.3 截图路径

| 组 | 路径 | 张数 |
|---|---|---|
| GTK4 Demo | `~/.local/state/kanesumi/tp-e1/gtk4-demo/shots/` | 115 |
| GTK4 Widget Factory | `~/.local/state/kanesumi/tp-e1/gtk4-widget-factory/shots/` | 3 |
| Kirigami Gallery | `~/.local/state/kanesumi/tp-e1/kirigami/shots/` | 26 |
| 索引 | `~/.local/state/kanesumi/tp-e1/manifest.tsv`、仓内 `docs/third_party/reports/tp-e1/index.tsv` | — |

### 3.4 亲自看过的页面

不只跑脚本，下面这些图**逐张打开看过**（其余页是脚本产物，未逐张看）：

- GTK4 demo：`_overview`、`listbox`、`password_entry`、`tabs`、`expander`、`badapple`。
- GTK4 widget factory：`page1`、`page2`、`page3`。
- Kirigami：`_overview`、`badge`、`buttons`、`cards_layout`、`multiple_columns`、`misc_widgets`、
  `action_tool_bar`、`drawers`、`overlay_sheets`、`tab_bar`、`list_view`。

看图的直接收获：`password_entry` 页坐实了 GTK4 密码框的「显示明文」眼睛按钮（Kanesumi 缺）；
`tabs` / `expander` 页确认两个参照控件与 Kanesumi `MetroTabRow`/`MetroTabView`、`MetroExpander` 对应；
`badapple`（Effect Paintable）在本机无视频解码，截图是黑屏，属本机播放能力，不是控件缺失。

## 4. 逐控件对照

读法：**GTK4 / Qt Widgets / Qt Quick / Kirigami 列是参照侧的名字**（GTK4、Kirigami 两列有截图佐证；
Qt 两列来自包内示例源码，见 §2）；**Kanesumi 列以 `kanesumi-controls/src/` 的公开类型为准**，
没有就写「缺」。结论四选一：**有** / **缺** / **行为不同** / **故意不做**。

### 4.1 窗口、导览与容器

| 参照控件（GTK4 名） | Qt Widgets | Qt Quick | Kirigami | Kanesumi（模块 + 类型） | 行为差异 | 结论 |
|---|---|---|---|---|---|---|
| `GtkHeaderBar` + `GtkWindow`（CSD） | `QMainWindow` | `ApplicationWindow`（header） | `Page`（globalToolBar） | `title_bar.rs` `MetroTitleBar`、`ssd_chrome.rs` `MetroSsdChrome` | 自绘标题栏；无系统双标题栏 | 有 |
| `GtkPopoverMenuBar` | `QMenuBar` | `MenuBar` | —（用 ActionToolBar） | `menu_bar.rs` `MetroMenuBar` | Alt 加速键 / 方向键遍历未接（CONTROL_MATRIX §8.5 记 🔶） | 有 |
| 无独立控件（按钮塞进 headerbar） | `QToolBar` | `ToolBar` | `ActionToolBar` | 缺（只能用 `MetroIconButton` 手拼） | 无容器、无溢出折叠、无末尾「更多」 | 缺 |
| `GtkStackSidebar` | `QDockWidget` | — | `GlobalSidebar` | `navigation_view.rs` `MetroNavigationView` | Left/Compact/Top 三模式；无停靠/浮动 | 有 |
| `GtkStack`（换页） | `QStackedWidget` | `StackView`（push/pop） | `PageRow` | 缺回退栈容器（`MetroNavigationView` 只按索引换内容） | 无 push/pop、无返回栈、无转场 | 缺 |
| `GtkNotebook` / `GtkStackSwitcher` | `QTabWidget` / `QTabBar` | `TabBar` | `TabBar` | `tab_row.rs` `MetroTabRow`、`tab_view.rs` `MetroTabView` | 应用页签另有「等宽铺满」形态（`with_app_tabs`） | 有 |
| `GtkPaned` | `QSplitter` | `SplitView` | — | `split_view.rs` `MetroSplitView`、`two_pane_view.rs` `MetroTwoPaneView` | 分隔条 6px 命中 / 1px 视觉；双击复位 50% | 有 |
| — | `QDockWidget`（浮动） | `Drawer` | `GlobalDrawer` | 缺（`MetroNavigationView` 的 Compact 仅近似） | 无遮罩式抽屉、无边缘拖出 | 缺 |
| — | — | `Popup`（模态浮层） | `OverlaySheet` | 缺（`MetroDialog` / `MetroTeachingTip` 形态近似） | 无「贴边浮出页」形态 | 缺 |
| — | `QStatusBar` | — | — | `status_bar.rs` `MetroStatusBar` | 参照侧无对应控件，Kanesumi 为超集 | 有（超集） |
| `GtkFlowBox`（换行流式布局） | —（无内建 FlowLayout） | — | —（页面用 RowLayout / GridLayout） | 缺（`repeater.rs` 只有 Stack / UniformGrid，UniformGrid 格子等宽等高） | 无按内容尺寸换行的流式布局 | 缺 |
| `GtkSizeGroup` | — | — | — | 缺 | 无「多控件同宽对齐」辅助 | 缺 |
| `GtkSeparator` | `QFrame::HLine` | — | `Separator` | 无常驻控件；`ThemeColor::Divider` 由各控件自绘 | 分隔线不是控件，不能单独摆放 | 行为不同 |

### 4.2 按钮族

| 参照控件（GTK4 名） | Qt Widgets | Qt Quick | Kirigami | Kanesumi（模块 + 类型） | 行为差异 | 结论 |
|---|---|---|---|---|---|---|
| `GtkButton` | `QPushButton` | `Button` | `Button` | `button.rs` `MetroButton`（`Standard`/`Accent`） | 直角、四态硬切、按压微下沉 100ms | 有 |
| `GtkToggleButton` | `QPushButton(checkable)` | `Button(checkable)` | — | 缺（`MetroCheckBox` / `MetroSwitch` 可替代，但无「按钮外形 + 选中底」） | 无 toggle 按钮形态 | 缺 |
| `GtkButton(flat)` | `QPushButton(setFlat)` | `FlatButton` | `Button(flat)` | 缺（`MetroButton` 只有底/强调两种 `ButtonKind`） | 无扁平/文字按钮 | 缺 |
| `GtkLinkButton` | `QLabel` 富文本链接 | — | `LinkButton` | `rich_text.rs` `MetroRichTextBlock` 链接、`form.rs` `MetroFormLink` | 不是独立按钮；链接是文本 run 或表单行 | 行为不同 |
| — | `QCommandLinkButton`（标题 + 描述） | — | — | `form.rs` `MetroRowButton`（整行可点 + 两列文本） | 行形态、带行号载荷；不是对话框按钮 | 行为不同 |
| `GtkButton`（图标） | `QToolButton` | `ToolButton` | — | `icon_button.rs` `MetroIconButton` | 68×56 / 纯图标 48，图标 16 + 标签 12 | 有 |
| `GtkMenuButton` | `QToolButton(InstantPopup)` | `ToolButton(menu)` | — | `drop_down_button.rs` `MetroDropDownButton` | 按钮 + 右侧 chevron，点外关闭 | 有 |
| — | `QToolButton(MenuButtonPopup)` | — | — | `split_button.rs` `MetroSplitButton` | Primary/Secondary 两区 + 分隔线 | 有（超集） |
| `GtkDialog`（`add_button`） | `QDialogButtonBox` | `DialogButtonBox` | — | `dialog_button.rs` `MetroDialogButton`、`command_bar_flyout.rs` `MetroCommandBarFlyout` | 命令条是贴选区的浮层（无遮罩） | 有 |
| — | — | `DelayButton`（按住确认） | — | 缺 | 无「按住 N 秒才触发」按钮 | 缺 |

### 4.3 选择、开关与数值

| 参照控件（GTK4 名） | Qt Widgets | Qt Quick | Kirigami | Kanesumi（模块 + 类型） | 行为差异 | 结论 |
|---|---|---|---|---|---|---|
| `GtkCheckButton` | `QCheckBox`（含 `PartiallyChecked`） | `CheckBox` | `CheckBox` | `check_box.rs` `MetroCheckBox`（两态 / 三态循环） | 三态需显式 `allow_three_state`；默认两态 | 有 |
| `GtkCheckButton`（同组单选） | `QRadioButton` + `QButtonGroup` | `RadioButton` | `RadioButton` | `radio_buttons.rs` `MetroRadioButtons` | 参照侧「一个个单选控件」；Kanesumi 是**成组控件**（索引 + 网格排列） | 行为不同 |
| `GtkSwitch` | —（Qt Widgets 无开关） | `Switch` | `Switch` | `switch.rs` `MetroSwitch` | 矩形轨道 40×20、0.15s 滑动 | 有 |
| `GtkScale` | `QSlider` | `Slider` | `Slider` | `slider.rs` `MetroSlider` | 无刻度 marks / 无 tick 标签（Kirigami、GTK 都有 marks 页） | 行为不同 |
| — | — | `RangeSlider`（双拇指） | `RangeSlider` | 缺（`MetroSlider` 单值） | 无区间选择 | 缺 |
| — | `QDial` | `Dial` | — | 缺 | 无旋钮 | 缺 |
| — | — | `Tumbler`（滚轮选择） | — | 缺 | 无滚轮式选择器 | 缺 |
| `GtkSpinButton` | `QSpinBox` / `QDoubleSpinBox` | `SpinBox` | `SpinBox` | `number_box.rs` `MetroNumberBox` | 步进区 72px 两按钮；Enter/失焦提交 | 有 |
| `GtkDropDown` | `QComboBox` | `ComboBox` | `ComboBox` | `selector_flyout.rs` `MetroSelectorFlyout` | 遮罩 + 面板动画；不是系统弹层 | 有 |
| `GtkEntry` + `GtkEntryCompletion` | `QComboBox(editable)` + `QCompleter` | — | — | `auto_suggest_box.rs` `MetroAutoSuggestBox` | 独立「输入框 + 建议列表」控件，不是组合框内编辑 | 行为不同 |
| `GtkFlowBox` 里的 toggle（chips） | — | — | `Chip` | 缺（`info_badge.rs` `MetroInfoBadge` 只做徽标，不可点） | 无可选中/可删除的 chip | 缺 |
| `GtkSearchEntry` | `QLineEdit` + clear action | `SearchField` | `SearchField` | `text_box.rs` `MetroTextBox::with_leading_icon` | 行为不同：无内建「搜索」语义与延迟触发，只是前置图标 + 删除按钮 | 行为不同 |
| `GtkCalendar` | `QCalendarWidget` | `MonthGrid` | — | `calendar_view.rs` `MetroCalendarView` | 有 | 有 |
| `GtkCalendar`（弹层选日） | `QDateTimeEdit` | — | — | `calendar_date_picker.rs` `MetroCalendarDatePicker` | 有 | 有 |
| `GtkColorDialogButton`（GTK 4.10+） | `QColorDialog` | — | — | `color_picker.rs` `MetroColorPicker` | Kanesumi 是内嵌四滑轨 + 预览，不是模态对话框 | 有（形态不同） |
| `GtkFileDialog` | `QFileDialog` | `FileDialog` | — | 控件层缺；走 portal（tp-b6） | 选择器由桌面门户提供，不在控件库 | 行为不同 |
| — | — | `PageIndicator` | — | `pips_pager.rs` `MetroPipsPager` | 胶囊 pip、选中加高 6px | 有 |
| — | — | — | — | `pager_control.rs` `MetroPagerControl`、`rating_control.rs` `MetroRatingControl` | 参照侧无对应控件，超集 | 有（超集） |

### 4.4 文本与输入

| 参照控件（GTK4 名） | Qt Widgets | Qt Quick | Kirigami | Kanesumi（模块 + 类型） | 行为差异 | 结论 |
|---|---|---|---|---|---|---|
| `GtkEntry` | `QLineEdit` | `TextField` | `TextField` | `text_box.rs` `MetroTextBox` | 光标 530ms 闪烁、聚焦全选、删除按钮 34px | 有 |
| `GtkPasswordEntry` | `QLineEdit(Password)` | `TextField(echoMode)` | — | `password_box.rs` `MetroPasswordBox` | **无「显示明文」眼睛按钮**（GTK/Qt 都可加）；掩码 `●` | 行为不同 |
| `GtkTextView` | `QTextEdit` / `QPlainTextEdit` | `TextArea` | `TextArea` | `text_editor.rs` `MetroTextEditor` | 显式换行 + 软换行、视觉行上下键；富文本编辑未在其中 | 有 |
| `GtkLabel`（markup）/ `GtkTextView`（富文本） | `QTextBrowser` | `TextArea(textFormat)` | `RichText` | `rich_text.rs` `MetroRichTextBlock` | 多 run 样式 + 链接 + 省略号；只读 | 有 |
| `GtkEntry`（tagged entry 示例） | — | — | — | 缺（无 tag/chip 输入） | 无「输入框内标签块」 | 缺 |
| `GtkLabel(selectable)` | `QLabel(textInteraction)` | `TextArea(readOnly)` | — | `selectable_text.rs` `MetroSelectableText` | 拖动选区、Shift 扩选、Ctrl+A/C | 有 |
| `GtkGrid`（表单） | `QFormLayout` | `FormLayout` | `FormLayout` | `form.rs` `Form` / `FormExpander` / `MetroRowButton` | 行文法是「标签在左、控件贴行右」（2026-11-09 裁定） | 有 |
| `GtkEntry` 错误态（`error` 样式类） | `QLineEdit` + validator | — | — | 缺（`MetroTextBox` 无 error/invalid 态） | 无输入校验反馈外观 | 缺 |

### 4.5 集合、列表与表格

| 参照控件（GTK4 名） | Qt Widgets | Qt Quick | Kirigami | Kanesumi（模块 + 类型） | 行为差异 | 结论 |
|---|---|---|---|---|---|---|
| `GtkListBox` | `QListWidget` | `ListView` | `ListView` | `list.rs` `MetroList` | 行文本 + 选中强调；自定义行内容能力弱于参照侧 | 有（行组合待补） |
| `GtkListView` + `GtkSelectionModel` | `QListView`（model） | `ListView` | `ListView` | `list_view.rs` `ListWindow`、`repeater.rs` `MetroRepeater` | 虚拟化 + 键盘 type-ahead + 滚动锚点 | 有 |
| `GtkColumnView`（树）/ 旧 `GtkTreeView` | `QTreeView` | `TreeView` | — | `tree_view.rs` `MetroTreeView` | 展平可见行、缩进 16/depth、chevron 翻转 | 有 |
| `GtkColumnView` / `GtkGridView` | `QTableWidget` | `TableView` | — | `table.rs` `MetroTableRow` / `MetroTableHeader` + `ColumnSet` | 列宽策略（Fixed/Star/Auto）与行事件齐；无内建排序 UI | 有 |
| `GtkGridView`（图标视图） | `QListView(IconMode)` | `GridView` | — | `tile_grid.rs` `MetroTileGrid`、`navigation/tile_wall.rs` | 磁贴墙另有分组 / 尺寸语义 | 有 |
| `GtkListBox`（自定义行） | `QStyledItemDelegate` | `ItemDelegate` | `BasicListItem` / `Delegate` | `panel_row.rs` `PanelRow`、`form.rs` `MetroRowButton` | 行模板是固定几种，不能任意组合子树 | 行为不同 |
| `GtkScrolledWindow` + `GtkScrollbar` | `QScrollArea` + `QScrollBar` | `ScrollView` + `ScrollBar` | `ScrollView` / `ScrollBar` | `scroll_view.rs` `MetroScrollView` | 弹簧平滑滚动、拇指最小尺寸、自动隐藏 | 有 |
| — | — | `ScrollIndicator`（悬浮指示条） | — | 缺 | 只有滚动条，无「滚动时闪现的指示条」 | 缺 |
| `GtkCarousel` | — | `SwipeView`（横向翻页） | — | 缺（`parallax_view.rs` 只做视差位移） | 无横向翻页容器 | 缺 |
| `GtkDragSource`/`GtkDropTarget` 列表 | `QListWidget` 内建 DnD | — | `SwipeListItem` | `swipe_control.rs` `MetroSwipeControl` | 滑出操作项 + 吸合；拖放走平台（tp-b2） | 有 |

### 4.6 反馈、浮层与状态

| 参照控件（GTK4 名） | Qt Widgets | Qt Quick | Kirigami | Kanesumi（模块 + 类型） | 行为差异 | 结论 |
|---|---|---|---|---|---|---|
| `GtkAlertDialog` / `GtkDialog` | `QDialog` / `QMessageBox` | `Dialog` | `Dialog` | `dialog.rs` `MetroDialog` | 遮罩 + 缩放 1.05→1.0 @0.5s；按钮 P→S→C | 有 |
| —（`GtkInfoBar` 已并入 libadwaita） | — | — | `InlineMessage` | `info_bar.rs` `MetroInfoBar`、`notice_row.rs` `MetroNoticeRow` | 四色 severity 深底面板，无开合动画 | 有 |
| `GtkTooltip` | `QToolTip` | `ToolTip` | `ToolTip` | `tooltip.rs` `MetroToolTip`（元素树 `Tooltip` 的再导出） | 有 | 有 |
| — | — | — | — | `teaching_tip.rs` `MetroTeachingTip` | 参照侧无对应控件，超集 | 有（超集） |
| `GtkRevealer` 组合出的提示条 | — | — | — | `notification_card.rs` `MetroNotificationCard` | 超集 | 有（超集） |
| `GtkProgressBar` | `QProgressBar` | `ProgressBar` | `ProgressBar` | `progress.rs` `MetroProgressBar` | 不确定态 2.0s 两波脉冲；Paused/Error 色 | 有 |
| `GtkLevelBar`（分段电平条） | — | — | — | 缺 | 无分段电平条 | 缺 |
| `GtkSpinner` | — | `BusyIndicator` | `BusyIndicator` | `progress.rs` `MetroProgressRing`（不确定态） | 环状扫掠 vs 弧段/点阵；语义等价 | 有（形态不同） |
| `GtkLabel` 样式组合出的徽标 | — | — | `Badge` | `info_badge.rs` `MetroInfoBadge` | 胶囊/方块、>99 记 99+ | 有 |
| `GtkExpander` | `QToolBox` | — | — | `expander.rs` `MetroExpander` | 展开 0.333s / 收起 0.167s；toolbox 式多页需多个 Expander 组合 | 有 |
| `GtkFrame` / `QGroupBox` | `QGroupBox`（可勾选） | `GroupBox` / `Frame` | `Card` | 缺（`Form` 的分区标题只是排版原语） | 无带边框/标题的分组容器，无卡片容器 | 缺 |

### 4.7 平台与系统级界面

| 参照控件（GTK4 名） | Qt Widgets | Qt Quick | Kirigami | Kanesumi（模块 + 类型） | 行为差异 | 结论 |
|---|---|---|---|---|---|---|
| `GtkShortcutsWindow` | — | — | — | 缺 | 无快捷键总览窗口 | 缺 |
| `GtkAssistant`（向导） | `QWizard` | — | — | 缺 | 无多步向导容器 | 缺 |
| `GtkVideo` + `GtkMediaControls` | `QMediaPlayer` + `QVideoWidget` | `Video` | — | 缺 | 无媒体控件；视差/瓦片之外无播放器 | 缺 |
| `GtkPrintDialog` | `QPrintDialog` | — | — | 缺（不在产品范围） | — | 缺 |
| `GtkFontDialog` | `QFontDialog` | `FontDialog` | — | 缺（字体由主题令牌统一，不暴露选择器） | — | 行为不同 |
| `GtkGLArea` / shader / CSS 效果示例 | `QOpenGLWidget` | `ShaderEffect` | — | 不属于控件面（渲染后端能力，见 `KANESUMI_RUNTIME.md`） | — | 不在控件面 |

### 4.8 故意不做（与设计正典冲突，不是缺）

参照 Gallery 里这几类外观在 WIP 视觉里很显眼，但按 `KANESUMI_DESIGN.md` 一律不做：

| 参照侧表现 | 出现在 | 正典依据 | 处置 |
|---|---|---|---|
| 大圆角按钮 / 圆角卡片 / 圆形头像底 | GNOME Adwaita、Breeze、Kirigami 卡片 | §Ⅲ-1「默认无圆角；圆角是显式 opt-in」 | 不做；`MetroTheme::with_corner_radius` 供需要的应用显式开启 |
| 渐变、亚克力 / 模糊背景 | GTK「Background Blur」「CSS blend modes」页、Kirigami 卡片渐变 | §Ⅲ-3「颜色一律纯色无渐变」、§Ⅳ-6 | 不做 |
| 平层控件的阴影 / elevation 联动 | GTK「CSS shadows」页、Breeze 按钮 | §Ⅳ-6「平面控件无阴影」 | 不做；只有浮出层（菜单/对话框/提示）用 `elevation` 三档 |
| 涟漪（ripple） | Material 风格演示（Qt Quick Material、Kirigami 部分卡片） | §Ⅳ-6「无 ripple，直角闪切替代」 | 不做 |
| 三档以上密度 / 圆角半径滑杆式「外观设置」 | Kirigami「Metrics」「Color Sets」 | §Ⅳ-1「零配置即得外观」 | 不做；主题只暴露 dark/light + accent |

> 说明：「Metrics」「Layers」两页是 Kirigami 的**调试/度量**页（展示栅格与层级辅助线），
> Kanesumi 对应的能力在 `kanesumi-element` 的 `diagnostics.rs`（布局诊断），不是用户控件，
> 因此不进对照表。

## 5. 按第三方重要度排的缺口与建议落点

判据：**三个以上参照 Gallery 都有 = 高**（参照共五家：GTK4 demo、GTK4 widget factory、Qt Widgets、
Qt Quick Controls、Kirigami）。只给建议，不立书。

| 重要度 | 缺口 | 参照家数 | 一句落点建议 |
|---|---|---|---|
| 高 | 通用工具栏容器（含溢出折叠） | 4 | `kanesumi-controls` 新增 `MetroToolBar`（横向命令条 + 末尾「更多」折叠），而不是让每个应用手拼 `MetroIconButton` |
| 高 | 按钮变体：checkable / flat / link 三种独立形态 | 4 | 扩 `ButtonKind` 或新增 `MetroToggleButton` / `MetroLinkButton`；先补规格再实现（`CONTROL_SPEC.md` §1 分支） |
| 高 | 分组框 / 卡片容器 | 4 | 新增 `MetroCard`（直角 + 1px 分隔 + 可选标题），`Form` 的分区标题改由它承载 |
| 高 | 页栈 / 推送导航（push/pop + 返回栈） | 3 | 在 `navigation_view.rs` 旁新增 `MetroPageStack`（栈 + 返回键语义），复用 `MetroTitleBar` 的 Back |
| 高（按家数）/ 产品低 | `Dial` 旋钮 | 3 | 建议**不做**：旋钮命中与无障碍代价大，Kanesumi 有滑杆与数字框覆盖同一取值；除非出现仪表盘类应用 |
| 中 | `RangeSlider` | 2 | 只做双拇指区间滑杆（价格 / 时间区间常见），复用 `MetroSlider` 的轨道与拖动状态机 |
| 中 | 抽屉 `Drawer` / 浮层页 `OverlaySheet` | 1 / 1 | 先做 `MetroDrawer`（遮罩 + 边缘滑出）；`OverlaySheet` 等移动形态需求明确再立 |
| 中 | `Chip` + 流式换行布局 | 各 1 | 一起做：给 `RepeaterLayout` 加 `Flow`（按内容尺寸换行），再加 `MetroChip`（可选中 / 可删除） |
| 低 | `GtkLevelBar` / `ScrollIndicator` / `DelayButton` / `Tumbler` | 1–2 | 不做；进度条、滚动条、按钮已覆盖语义，遇具体需求再立 |
| 低 | `GtkShortcutsWindow` / `GtkAssistant` / 媒体控件 / 字体对话框 | 1–2 | 应用层需求，不进控件库；等模板（tp-d3）稳定后再评估 |

**「行为不同」里值得单独立项的**（不是缺，但要决定是否对齐）：

1. **`MetroPasswordBox` 无显示明文按钮** —— GTK `GtkPasswordEntry`、Qt `QLineEdit` 都可加；用户输密码时是刚需，建议加一个 `reveal` 开关（图标按钮复用 `MetroIconButton`）。
2. **`MetroSlider` 无刻度 marks** —— GTK `GtkScale`、Kirigami `Slider(tickmarks)` 都有；量表类应用（音量、档位）会要。
3. **`MetroTextBox` 无错误态** —— 参照侧用样式类 / validator；表单校验反馈目前只能靠外部提示行。
4. **单选是成组控件** —— `MetroRadioButtons` 语义上更强，但与 QML `RadioButton` 的「逐项声明 + 自动分组」写法不同；迁移指引里应写明。

## 6. 四态与边界

### 6.1 四态

| 项 | 状态 | 说明 |
|---|---|---|
| GTK4 demo 114 页逐页截图 | ✅ 实测通过 | 无头 sway 实跑，`gtk4-demo --list` 与 `shots/` 一一对应，无缺页 |
| GTK4 widget factory 3 页 | ✅ 实测通过 | 头部 Page 1/2/3 点击后截图 |
| Kirigami 25 页 + 首屏 | ✅ 实测通过 | 搜索过滤 + 点卡片进页；脚本每页重开进程 |
| Qt Widgets / Quick Gallery 截图 | ❌ 未做 | Arch `qt6-examples` 无可执行 Gallery；不装包、不编源码 |
| Qt 两列控件名 | ⚠️ 源码推断 | 取自包内 `widgetgallery.cpp` 与 `quickcontrols/gallery/gallery.qml`，非截图 |
| Kanesumi 侧「有 / 缺」判定 | ✅ 按源码核对 | 以 `kanesumi-controls/src/*.rs` 的公开类型为准 |
| Kanesumi 控件实拍对照 | ❌ 本轮未做 | 任务书允许用 `kanesumi-gallery` 佐证，但本轮只需命名与能力核对，未另跑产品 Gallery |
| 逐控件表全部行「亲自看图」 | ❌ 没做到 | 只看了 §3.4 列出的那些页；其余按控件名与源码归纳 |

### 6.2 边界

- 只读产品代码；**没改** `kanesumi-controls` / `kanesumi-element` / gallery 任何源码。
- **没装包**、没加第三方源、没从源码编 Qt 示例。
- 按任务书「允许改动」，本轮只写：本报告、`docs/third_party/reports/tp-e1/index.tsv`、
  `scripts/field/gallery_parity/run.sh`。**`docs/CONTROL_MATRIX.md` 不在允许改动清单里，未改。**
- 屏幕截图留在 `~/.local/state/kanesumi/tp-e1/`，不入仓（体积与可复现性考虑）。
- 发现的范围外问题（未修）：Kirigami `Drawers` 页启动即展开内联抽屉，属参照侧行为，不影响本仓。

### 6.3 给调度者的判断材料

1. **高优先四件**（工具栏容器、按钮变体、分组/卡片容器、页栈）都是「参照侧到处都有、Kanesumi 完全没有」，
   建议下一轮按 `CONTROL_SPEC.md` 先补规格再实现；四件互不依赖，可并行。
2. **`Dial` 虽然按「≥3 家」算高**，但它是旋钮形态，命中与无障碍代价大，建议不做（§5 已写理由）。
3. **「行为不同」四项**（密码明文按钮、滑杆刻度、输入框错误态、单选成组）改动面小、收益直接，
   适合塞进现有控件的增量任务。
4. Qt 两列目前只有源码级名称；等 t14p 切到 Debian 分区或另装 Qt 示例构建产物后，可补一轮 Qt 实拍
   （届时只需扩 `run.sh` 的 Qt 分支）。
