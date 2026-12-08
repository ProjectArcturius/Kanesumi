//! sizes.rs —— Ether / Kanesumi **唯一尺寸表**（盘点 N18；裁定 `DECISIONS_2026-11-03.md`
//! §253 C2 第一步：把现值原样搬入，像素零变化）。
//!
//! 规则：
//! - 每个令牌的注释必须写值来源（`文件:行` 或裁定号）；无来源的值标「临时值」并登记
//!   `docs/CANON_VS_TEMPORARY.md`，本表现状无临时值。
//! - 本表只收**几何尺寸**：壳层高度、Dock 族、列表行高、图标尺寸档、间距档、圆角枚举。
//!   颜色走 `ThemeColor`，字号走 `typography`，交互阈值（拖动 / 滚轮步距 / 闪烁）走
//!   `interaction`，动画时长走各动画规格 —— 均不入本表。
//! - 各控件 / 应用保留自己的**语义名**，取值一律引用本表（如 `CHECKBOX_SIZE = ICON_20`）；
//!   禁止再新写裸尺寸常量（`kanesumi-controls/tests/size_discipline.rs` 静态守住）。
//! - 第二步整体 ×1.2（§159）另书执行：只有本表允许被整体缩放，前提就是生产段只引用这里。
//!   **本文件内所有值在迁移后必须与原硬编码逐字节相等**（回归 `moved_values_are_verbatim`）。

/// 顶栏逻辑高。来源：`settings/src/topbar/mod.rs:87`（`pub const BAR_H: f32 = 30.0`，
/// 盘点 `docs/research/refactor_census/REPORT_2026-11-03.md` N18 点名的第一处）。
pub const TOPBAR_HEIGHT: f32 = 30.0;
/// 多行编辑框最小高度（三行正文）。来源：`kanesumi-controls/src/text_editor.rs:26`
/// （语义名保留在控件侧，取值统一引用本表；参 size_discipline 闸门）。
pub const TEXT_EDITOR_MIN_HEIGHT: f32 = 120.0;
/// 多行编辑框内容内距（左右）。来源：`kanesumi-controls/src/text_editor.rs:28`。
pub const TEXT_EDITOR_PAD_X: f32 = 10.0;
/// 多行编辑框内容内距（上下）。来源：`kanesumi-controls/src/text_editor.rs:29`。
pub const TEXT_EDITOR_PAD_Y: f32 = 6.0;
/// 多行编辑框滚动条宽。来源：`kanesumi-controls/src/text_editor.rs:31`。
pub const TEXT_EDITOR_SCROLLBAR_W: f32 = 4.0;


/// 顶栏 layer-shell 排他区。与顶栏高是**同一个 30 的两份硬编码**（盘点 N18：
/// `compositor/src/state/layer_shell.rs:55` `set_external_top_exclusion(30)`），
/// 故随顶栏走，不独立取值；合成器侧迁移排在 TopBar 迁移卡（settings/src/topbar
/// 在 K3 / `rf1-i18n-topbar` 合入之后）。
pub const TOPBAR_EXCLUSIVE_ZONE: f32 = TOPBAR_HEIGHT;

/// 顶栏 OSD 旧卡片宽。参 Ether `docs/OSD_DESIGN.md` §Ⅲ。
pub const OSD_OVERLAY_WIDTH: f32 = 320.0;
/// 顶栏 OSD 标题行之前的内距。参 Ether `docs/OSD_DESIGN.md` §Ⅲ。
pub const OSD_OVERLAY_PAD_TOP: f32 = 14.0;
/// 顶栏 OSD 标题行高。参 Ether `1044d8d0:settings/src/topbar/osd.rs` 的 `HEADER_H`。
pub const OSD_OVERLAY_HEADER_HEIGHT: f32 = 28.0;
/// 顶栏 OSD 数值列宽。参 Ether 同文件 `VALUE_W`。
pub const OSD_OVERLAY_VALUE_WIDTH: f32 = 100.0;
/// 顶栏 OSD 媒体封面宽高。参 Ether `docs/OSD_DESIGN.md` §Ⅲ。
pub const OSD_OVERLAY_ART_SIZE: f32 = 40.0;
/// 顶栏 OSD 媒体文字与相邻控件的间距。参 Ether 同文件 `media_text_rect`。
pub const OSD_OVERLAY_MEDIA_TEXT_GAP: f32 = 10.0;

/// 时钟弹层几何，来源为 Ether `1044d8d0:settings/src/topbar/calendar.rs` 的原尺寸。
/// 参 Ether 裁定 §182、§183 及 Kanesumi CONTROL_SPEC §45。
pub mod calendar_flyout {
    pub const WIDTH: f32 = 360.0;
    pub const PAD: f32 = 16.0;
    pub const CLOCK_TOP: f32 = 16.0;
    pub const DATE_GAP: f32 = 4.0;
    pub const DATE_H: f32 = 18.0;
    pub const MONTH_TOP: f32 = 16.0;
    pub const MONTH_H: f32 = 20.0;
    pub const MONTH_BOTTOM: f32 = 4.0;
    pub const WEEK_H: f32 = 28.0;
    pub const NAV_W: f32 = 28.0;
    pub const GRID_PAD: f32 = 12.0;
    pub const CELL_H: f32 = 40.0;
    pub const GRID_BOTTOM: f32 = 8.0;
    pub const LINK_H: f32 = 44.0;
}

/// Dock 图标 48。来源：§158「悬浮，图标48，模糊30」；§159 明确 48 是 **200% 输出下的
/// 最终值，不随 Ether 尺寸系数二次放大**。现值 `launcher/src/shell/dock_rail.rs:31`。
pub const DOCK_ICON: f32 = 48.0;

/// Dock 槽宽 60（图标居中、槽间无缝）。来源：§158「间距 12（槽 60）」。
/// 现值 `launcher/src/shell/dock_rail.rs:32`。
pub const DOCK_SLOT: f32 = 60.0;

/// Dock 板高 68 = 图标 48 + 板内上下各 10。来源：§158「板内上下 10（板高 68）」。
/// 现值 `launcher/src/shell/dock_rail.rs:34`。
pub const DOCK_PLATE_HEIGHT: f32 = 68.0;

/// Dock 底板左右内边距 12。来源：§158「左右 12」。现值 `launcher/src/shell/dock_rail.rs:41`。
pub const DOCK_PLATE_PAD: f32 = 12.0;

/// Dock 悬浮间隙 8（板底距屏底；命中仍延伸到屏幕底边）。来源：§158「距屏底 8」。
/// 现值 `launcher/src/shell/dock_rail.rs:36`。
pub const DOCK_FLOAT_GAP: f32 = 8.0;

/// Dock 主表面高 = 板 68 + 悬浮 8 = 76。现值 `launcher/src/shell/dock_rail.rs:38`
///（复合常量）；与合成器 `compositor/src/shell/dock_visibility.rs:20` 的
/// `DOCK_HEIGHT: f64 = 76.0` 同值（合成器侧迁移随 TopBar 之后的批次）。
pub const DOCK_HEIGHT: f32 = DOCK_PLATE_HEIGHT + DOCK_FLOAT_GAP;

/// Dock 定位线高 3。来源：§158「定位线 3」。现值 `launcher/src/shell/dock_rail.rs:39`。
pub const DOCK_LINE: f32 = 3.0;

/// Dock 启动中图标轻跳幅度 3（§185 只定幅度，周期由调用方的启动相位给）。
/// 现值 `launcher/src/shell/dock_rail.rs:64`（`START_HOP`）。
pub const DOCK_START_HOP: f32 = 3.0;

/// Dock 亚克力底板壁纸模糊半径 30。来源：§158「模糊30」（另参 §156）。
/// 现值 `launcher/src/shell/dock_rail.rs:43`。与 `TOPBAR_HEIGHT` 的 30 **同值不同义**，
/// 独立令牌，不得互相替代。
pub const DOCK_ACRYLIC_BLUR: f32 = 30.0;

/// Dock 溢出判定的屏幕左右留白 72（可用宽 = 输出逻辑宽 − 2 × 72）。来源：§186；
/// 现值 `kanesumi-controls/src/navigation/dock_rail.rs`（`DOCK_SIDE_MARGIN`）。
pub const DOCK_SIDE_MARGIN: f32 = 72.0;

/// Dock 计数格宽 36（§186「‹ N」/「N ›」）。现值同上（`DOCK_CHIP_WIDTH`）。
pub const DOCK_CHIP_WIDTH: f32 = 36.0;

/// 文件列表名称列最小宽 120：再窄就丢弃右侧次要列（多列自适应）。
/// 现值 `kanesumi-controls/src/navigation/file_views.rs`（`FILE_MIN_NAME_W`）。
pub const FILE_MIN_NAME_W: f32 = 120.0;

/// 文件侧栏行高 32 / 表头高 32。现值 `file_views.rs`（`SIDEBAR_ROW_H` / `SIDEBAR_HEADER_H`）。
pub const SIDEBAR_ROW_H: f32 = 32.0;
pub const SIDEBAR_HEADER_H: f32 = 32.0;

/// 文件侧栏左内边距 16。现值 `file_views.rs`（`SIDEBAR_PAD_L`）。
pub const SIDEBAR_PAD_L: f32 = 16.0;

/// 文件侧栏图文间距 12。现值 `file_views.rs`（`SIDEBAR_GAP`）。
pub const SIDEBAR_GAP: f32 = 12.0;

/// 文件侧栏选中条：宽 4 / 高 16 / 距顶 8。现值 `file_views.rs`（`SIDEBAR_SEL_BAR_*`）。
pub const SIDEBAR_SEL_BAR_W: f32 = 4.0;
pub const SIDEBAR_SEL_BAR_H: f32 = 16.0;
pub const SIDEBAR_SEL_BAR_TOP: f32 = 8.0;

/// 文件侧栏弹出钮：宽 24 / 右内边距 8。现值 `file_views.rs`（`SIDEBAR_EJECT_*`）。
pub const SIDEBAR_EJECT_W: f32 = 24.0;
pub const SIDEBAR_EJECT_PAD_R: f32 = 8.0;

/// 路径栏高 28 / 左右内边距 12 / 段间距 4。现值 `file_views.rs`（`PATH_BAR_*`）。
pub const PATH_BAR_H: f32 = 28.0;
pub const PATH_BAR_PAD_H: f32 = 12.0;
pub const PATH_BAR_GAP: f32 = 4.0;

/// 路径栏段最小宽 24（再窄就折叠成省略号）/ 省略号宽 12。
pub const PATH_BAR_MIN_SEGMENT_W: f32 = 24.0;
pub const PATH_BAR_ELLIPSIS_W: f32 = 12.0;

/// 列表行高下限 40。来源：UWP `ListViewItem` MinHeight（一手源，参
/// `docs/UWP_PRIMARY_SOURCES.md`）。现值 `kanesumi-controls/src/list.rs:63` 的
/// `.max(40.0)`。注意 Launcher「所有应用」行高 56 是该页自定的行高（`all_apps.rs:19`），
/// 不走本令牌 —— 不把两处不同语义的值强行归一。
pub const LIST_ROW_MIN_HEIGHT: f32 = 40.0;

/// ListViewItem 左右内边距 12（Windows SDK 26100 `generic.xaml`：`Padding` = `12,0,12,0`）。
/// 与 `LIST_ROW_MIN_HEIGHT` 同属列表项真值；行壳在左右各让出本值，内容不得画进内边距。
pub const LIST_ITEM_PAD_X: f32 = 12.0;

/// ListViewItem 最小宽 88（同上 `MinWidth`）。窄于此值的视口里行仍按 88 建，
/// 超出部分由列表裁剪。
pub const LIST_ITEM_MIN_WIDTH: f32 = 88.0;

/// ListViewItem 选中边框厚 4（`ListViewItemSelectedBorderThemeThickness`）。
/// Kanesumi 用左侧强调条表达同一条真值，条宽取本值。
pub const LIST_ITEM_SELECTED_BAR: f32 = 4.0;

/// ListView 行内容的主轴间距 12：色块 / 文本列 / 时长之间同一档，模板不再手填。
pub const LIST_ITEM_CONTENT_GAP: f32 = 12.0;

/// GridViewItem 外边距 4（`generic.xaml`：`Margin` = `0,0,4,4`；右、下各 4）。
pub const GRID_ITEM_MARGIN: f32 = 4.0;

/// GridViewItem 最小高 44（同上 `MinHeight`；宽度由 `GridView::new` 的 cell 决定）。
pub const GRID_ITEM_MIN_HEIGHT: f32 = 44.0;

/// GridView 磁贴内容的纵向间距 8：方图 / 标题 / 说明之间同一档。
pub const GRID_ITEM_CONTENT_GAP: f32 = 8.0;

/// PipsPager 翻页按钮与圆点段之间的间距 4。来源：`docs/CONTROL_SPEC.md` §15
/// 的按钮几何（`nav_rect_for` 在圆点段两侧各让 20 按钮 + 4 间距）。
pub const PIPS_NAV_GAP: f32 = 4.0;

/// 滚动条让位间距 4：滚动条轨道宽 8 之外再留 4，内容右缘与拇指之间不贴死。
/// 消费方：`MetroScrollView` 的 arrange 与 `ListView` / `GridView` 的行宽收窄。
pub const SCROLLBAR_CONTENT_GAP: f32 = 4.0;

/// 图标尺寸档 —— 现用档位 12 / 16 / 20 / 24 / 32 / 48（盘点 N18「图标尺寸档」，搬现值）。
/// 各档来源见各自注释；档位取值不随用途改，新图标只准落在档位上。
///
/// 12 —— 面板内 chevron 小字形。现值 `kanesumi-controls/src/dropdown_menu.rs:490` 等
/// 7+ 处 `12×12`。
pub const ICON_12: f32 = 12.0;

/// 16 —— 常规图标 / 图标槽。现值 `kanesumi-controls/src/animated_icon.rs:26`、
/// `text_box.rs:547`、`title_bar.rs:181` 等；锁屏电源 / 删除图标
/// `apps/lock/src/app.rs:426/508`。
pub const ICON_16: f32 = 16.0;

/// 20 —— 复选框方框 / 单选圆圈类 20px 图形。现值 `kanesumi-controls/src/check_box.rs:20`
/// `CHECKBOX_SIZE`、`radio_buttons.rs:14` `RADIO_CIRCLE`。
pub const ICON_20: f32 = 20.0;

/// 24 —— 评分星等 24px 图形。现值 `kanesumi-controls/src/rating_control.rs:14`
/// `RATING_ITEM_SIZE`。
pub const ICON_24: f32 = 24.0;

/// 32 —— 次级图标。现值：Dock 入口格（§187，`launcher/src/shell/dock_rail.rs:79`）、
/// 应用列表行图标（`launcher/src/shell/all_apps.rs:21`）、Expander chevron
/// （`kanesumi-controls/src/expander.rs:30`）。
pub const ICON_32: f32 = 32.0;

/// 48 —— 主图标档，与 Dock 图标同值（§158）。独立名列出以保持档位表完整。
pub const ICON_48: f32 = DOCK_ICON;

/// `MetroButton::with_symbol` 的图标 14 —— 不是新档位，是 WinUI `FontIcon FontSize="14"`。
///
/// 来源：Ncrust「全部播放」按钮的
/// `<StackPanel Orientation="Horizontal" Spacing="8"><FontIcon FontSize="14"/><TextBlock/></StackPanel>`
/// （参 `docs/elegance/tasks/de-a4-symbol.md` §要做的事 4）。12/16 档是**图标美术**尺寸，
/// 这里是**字体字号**语义，故另立名字而不往图标档里塞第 7 档。
pub const SYMBOL_BUTTON_ICON: f32 = 14.0;

/// Symbol 图标与按钮文字的间距 8（WinUI `StackPanel Spacing="8"`）。来源同
/// [`SYMBOL_BUTTON_ICON`]。
pub const SYMBOL_TEXT_GAP: f32 = 8.0;

// ── 页面语法族（form）────────────────────────────────────────────────────────
//
// 来源统一为 `settings/src/window/grammar.rs`（这套版式的原始实现：36 个页面逐项照抄
// 预览页 CSS 得到的现值）。本族把「分区标题 / 行标签 / 控件 / 说明」四层间距与内容列宽
// 收进尺寸表，页面语法层（`kanesumi-controls::form`）只引用本族，不再自带常量。
// 参 `kanesumi-controls/src/form.rs`、`docs/CONTROL_SPEC.md` §49。

/// 内容列设计宽 600。来源：`settings/src/window/grammar.rs:63`（`COL_W`）。
/// 是**设计宽**不是硬宽：窄窗时由外层按可用宽收窄。
pub const FORM_COL_WIDTH: f32 = 600.0;

/// 「相关设置」栏宽 240。来源：`settings/src/window/grammar.rs:64`（`RELATED_W`）。
pub const FORM_RELATED_WIDTH: f32 = 240.0;

/// 内容列与相关设置栏的间隔 48。来源：`settings/src/window/grammar.rs:65`（`CONTENT_GAP`）。
pub const FORM_CONTENT_GAP: f32 = 48.0;

/// 相关设置栏上内边距 56。来源：`settings/src/window/grammar.rs:66`（`RELATED_PT`）。
pub const FORM_RELATED_TOP: f32 = 56.0;

/// 页标题下距 20。来源：`settings/src/window/grammar.rs:68`（`PTITLE_MB`）。
pub const FORM_PAGE_TITLE_MB: f32 = 20.0;

/// 分区标题上距 36。来源：`settings/src/window/grammar.rs:69`（`SEC_MT`）。
pub const FORM_SECTION_MT: f32 = 36.0;

/// 分区标题下距 12。来源：`settings/src/window/grammar.rs:70`（`SEC_MB`）。
pub const FORM_SECTION_MB: f32 = 12.0;

/// 首节分区标题上距 4（页标题已给出的间隔不再叠加）。来源：
/// `settings/src/window/grammar.rs:71`（`SEC_FIRST_MT`）。
pub const FORM_SECTION_FIRST_MT: f32 = 4.0;

/// 行标签下距 6。来源：`settings/src/window/grammar.rs:73`（`LABEL_MB`）。
pub const FORM_LABEL_MB: f32 = 6.0;

/// 说明文字上距 6。来源：`settings/src/window/grammar.rs:74`（`DESC_MT`）。
pub const FORM_DESC_MT: f32 = 6.0;

/// 行与行之间距 20。来源：`settings/src/window/grammar.rs:75`（`ITEM_MB`）。
pub const FORM_ITEM_MB: f32 = 20.0;

/// 链接行下距 10。来源：`settings/src/window/grammar.rs:90`（`LINK_MB`）。
pub const FORM_LINK_MB: f32 = 10.0;

/// 全宽列表行高 48（标题 14、左侧字形 16、右侧次要信息同行）。
/// 来源：`settings/src/window/grammar.rs:94`（`LIST_ROW_H`）。
/// 与 [`LIST_ROW_MIN_HEIGHT`]（UWP `ListViewItem` 下限 40）**同族不同义**，不互相替代。
pub const FORM_LIST_ROW_H: f32 = 48.0;

/// 表单内滑杆行高 32。来源：`settings/src/window/grammar.rs:800`（`height: Some(32.0)`）。
pub const FORM_SLIDER_H: f32 = 32.0;

/// 表单内按钮最小宽 120。来源：`settings/src/window/grammar.rs:88`（`BTN_MIN_W`，页面语法
/// 自定的最小可点宽度）。这是**页面级**约束而非控件规格 —— `CONTROL_SPEC.md` §1 明确
/// `MetroButton` 无 MinWidth，尺寸 = 内容 + 内边距；设置页的按钮行另需一个最小宽，
/// 否则「打开」「重置」这种两字按钮只有 44 宽，点不准。故约束落在页面语法层。
pub const FORM_BUTTON_MIN_W: f32 = 120.0;

/// 设置行内「标签列 ↔ 控件列」的横向间隔 12。
///
/// 2026-11-09 起页面语法改 Win10 行文法（标签在左、控件贴行右端），需要这一道间隔把
/// 左列文本与右列开关 / 数值分开；取 UWP `SettingsFlyout` 与 Win10 设置页实测的 12pt 档。
pub const FORM_ROW_GAP: f32 = 12.0;

// ── 表格族（table）──────────────────────────────────────────────────────────
//
// 来源 `librarian/src/window/spec.rs`（文件列表的实测值，CSS 对照见该文件注释）与
// `CONTROL_SPEC.md` §51。表格行比设置页的列表行矮一档（28 vs 48），两者**不可互换**：
// 28 是密集列表（一屏几十行），48 是设置页的一行两列文本。

/// 表格行高 28。来源：`librarian/src/window/spec.rs:50`（`ROW_H`）。
pub const TABLE_ROW_H: f32 = 28.0;

/// 表格表头高 28。来源：`librarian/src/window/spec.rs:49`（`LIST_HEADER_H`）。
pub const TABLE_HEADER_H: f32 = 28.0;

/// 表格左右内边距 12。来源：`librarian/src/window/spec.rs:51`（`ROW_PAD_H`）。
pub const TABLE_PAD_H: f32 = 12.0;

/// 行首三角 / 图标 / 文本之间的间距 8。来源：`librarian/src/window/spec.rs:55`（`ROW_GAP`）。
pub const TABLE_GAP: f32 = 8.0;

/// 展开三角框宽 12。来源：`librarian/src/window/spec.rs:56`（`TRI_W`）。
pub const TABLE_TRI_W: f32 = 12.0;

/// 行首图标档 16。来源：`librarian/src/window/spec.rs:57`（`ROW_ICON`）。
pub const TABLE_ICON: f32 = 16.0;

/// 子项每层缩进 20。来源：`librarian/src/window/spec.rs:58`（`INDENT`）。
pub const TABLE_INDENT: f32 = 20.0;

/// 表头排序小三角 10。来源：`librarian/src/window/spec.rs:72`（`SORT_TRI`）。
pub const TABLE_SORT_TRI: f32 = 10.0;

// ── 对话框族（dialog）────────────────────────────────────────────────────────
//
// 来源 `CONTROL_SPEC.md` §9（UWP ContentDialog）。此前散在 `kanesumi-controls/src/dialog.rs`
// 与 `dialog_button.rs` 的裸常量里，`size_discipline` 白名单只减不增，故收进本表。

/// 标题与内容之间距 12。来源：`CONTROL_SPEC.md` §9。
pub const DIALOG_TITLE_GAP: f32 = 12.0;

/// 内容与命令区之间距 8。来源：`CONTROL_SPEC.md` §9。
pub const DIALOG_CONTENT_GAP: f32 = 8.0;

/// 命令区行高（= 命令按钮高）32。来源：`CONTROL_SPEC.md` §9（按钮高 32）。
pub const DIALOG_BUTTON_HEIGHT: f32 = 32.0;

/// 对话框最小高 184。来源：`CONTROL_SPEC.md` §9（Min 184）。
pub const DIALOG_MIN_HEIGHT: f32 = 184.0;

/// 对话框最大高 756。来源：`CONTROL_SPEC.md` §9（Max 756）。
pub const DIALOG_MAX_HEIGHT: f32 = 756.0;

/// 命令区内相邻按钮的水平间距 2。来源：`CONTROL_SPEC.md` §9。
pub const DIALOG_BUTTON_GAP: f32 = 2.0;

/// 命令区按钮宽 130。来源：`CONTROL_SPEC.md` §9。
pub const DIALOG_BUTTON_WIDTH: f32 = 130.0;

/// 对话框盒体左右内边距 24。来源：`CONTROL_SPEC.md` §9（Padding `24,18,24,24`）。
pub const DIALOG_PAD_X: f32 = 24.0;

/// 对话框盒体上内边距 18。来源：`CONTROL_SPEC.md` §9。
pub const DIALOG_PAD_TOP: f32 = 18.0;

/// 对话框盒体下内边距 24。来源：`CONTROL_SPEC.md` §9。
pub const DIALOG_PAD_BOTTOM: f32 = 24.0;

// ── 按钮族（button）──────────────────────────────────────────────────────────

/// 按钮上下内边距（UWP `Button` Padding `8,5,8,6` 的纵向两档）。
/// 来源：`CONTROL_SPEC.md` §1；现值在 `kanesumi-controls/src/button.rs`。
/// 上下不对称是规格值，不是笔误 —— 文字基线偏上，视觉才居中。
pub const BUTTON_PAD_TOP: f32 = 5.0;
/// 见 [`BUTTON_PAD_TOP`]。
/// 单行控件统一高度 32（Ether `DECISIONS_2026-12-04` §6；按钮 / 下拉 / 文本框 / 数字框 /
/// 日期选择器同一行时等高，1.5× 下也不再落半像素）。
pub const CONTROL_HEIGHT: f32 = 32.0;
/// 按钮下内边距。§6 把 8/5/8/6 改为 8/5/8/5，配合 `CONTROL_HEIGHT`。
pub const BUTTON_PAD_BOTTOM: f32 = 5.0;

// ── 菜单族（menu）───────────────────────────────────────────────────────────

/// 菜单勾选列宽 16：有可勾选项时左缘固定留出这一列，勾选与否不改变文字起点。
/// 来源：`CONTROL_SPEC.md` §39「视觉」。
pub const MENU_CHECK_GUTTER: f32 = 16.0;

/// 菜单面板最大高（逻辑 pt）。临时值 T26：504 取自同族 ComboBox `MaxDropDownHeight`
/// （`CONTROL_SPEC.md` §8），**属推断值**、登记在 `docs/CANON_VS_TEMPORARY.md`。
///
/// 用访问器而不是 `pub const`：临时值不构成公共契约（冻结前机械项 F15），
/// 定稿后改值不需要走破例流程。
pub const fn menu_max_height() -> f32 {
    504.0
}

/// 菜单滚动条宽 3。来源：`kanesumi-controls/src/dropdown_menu.rs` 滚动提示条现值。
pub const MENU_SCROLLBAR_WIDTH: f32 = 3.0;

/// 菜单滚动条上下内缩 4。来源：同上。
pub const MENU_SCROLLBAR_INSET: f32 = 4.0;

/// 间距档：4px 基数网格（s4~s32），UWP 布局惯例。真源即 [`crate::tokens::Spacing`]，
/// 此处转出使「尺寸表」单一路径完整；取值改动须经 `tokens.rs`。
pub use crate::tokens::Spacing;

/// 圆角枚举：`Square`（默认，正典 §Ⅲ.1 直角）/ `Slight`（个案 opt-in）/
/// `Capsule`（仅结构性胶囊）。真源即 [`crate::geometry::CornerRadius`]。
pub use crate::geometry::CornerRadius;

// ── 应用外壳组合件（status bar / split view）─────────────────────────────────

/// 应用底部状态条高 32。来源：`docs/third_party/reports/tp-e1.md`（2026-12-01 状态栏规格）。
pub const STATUS_BAR_HEIGHT: f32 = 32.0;
/// 状态条左右内边距 12。来源同上。
pub const STATUS_BAR_PAD_X: f32 = 12.0;
/// 状态条右侧状态项间距 16。来源同上。
pub const STATUS_BAR_ITEM_GAP: f32 = 16.0;

/// 可拖拽分隔条命中宽 6（可见线 1 px，其余为容错热区）。
/// 来源：`kanesumi-controls/src/split_view.rs`（2026-11-30 首版现值）。
pub const SPLIT_DIVIDER_PX: f32 = 6.0;

// ── NavigationView 子几何（de-a3）────────────────────────────────────────────

/// `NavigationView` 的 ItemHeader / Separator / 搜索槽 / Footer 几何。
///
/// 一手源：Windows SDK 10.0.26100 `generic.xaml`（行号见各常量）与
/// `NavigationView_themeresources.xaml`；明细见 `docs/research/2026-09-22_uwp_constants.md`
/// §5.58–5.62 与 `docs/CONTROL_SPEC.md` §28。
pub mod navigation_view {
    /// ItemHeader 行高（`InnerHeaderGrid Height=40`，generic.xaml L20254）。
    pub const HEADER_H: f32 = 40.0;
    /// 子项相对父项的缩进（`NavigationViewItemBase.h:61` `c_itemIndentation = 31`）。
    pub const CHILD_INDENT: f32 = 31.0;
    /// ItemHeader 在 pane 收起态的占位高（`InnerHeaderGrid.Height=20`，generic.xaml L20247）。
    pub const HEADER_COLLAPSED_H: f32 = 20.0;
    /// ItemHeader 文字左内边距（`NavigationViewItemInnerHeaderMargin = 10,0,0,0`，themeresources L6044）。
    pub const HEADER_PAD_L: f32 = 10.0;
    /// Separator 行高 = 1 px 线 + 上下各 10（generic.xaml L20296 `Height=1 Margin=16,10`）。
    pub const SEPARATOR_H: f32 = 21.0;
    /// Separator 线左右缩进（同上 `Margin=16,10`）。
    pub const SEPARATOR_INSET: f32 = 16.0;
    /// 搜索槽行高：与项行高一致（`NavigationViewAutoSuggestBoxMargin` 只给水平边距）。
    pub const SEARCH_H: f32 = 40.0;
    /// 左 pane 图标列到文字的间距：图标 16 起、文字 48 起（XCG 1.1.1.0 真机侧栏实测）。
    ///
    /// WinUI 2 后期模板是 12（文字 44）；真机 1.1.1.0 量到 48，故取 16。
    /// 取样见 `docs/research/xcg_1.1.1.0/SAMPLING_2026-12-07.md` §二。
    pub const ICON_LABEL_GAP: f32 = 16.0;
    /// Footer / 设置区底部留白（模板级 `Padding=0,8`，generic.xaml L19956）。
    pub const FOOTER_PAD_BOTTOM: f32 = 8.0;
}

// ── Flyout 面板（dn-3）─────────────────────────────────────────────────────

/// `FlyoutPresenter` 面板尺寸约束。
///
/// 一手源：OS UWP `themeresources.xaml`（转录 `docs/research/2026-09-22_uwp_constants.md` §2.12）；
/// 明细见 `docs/CONTROL_SPEC.md` §64。
pub mod flyout {
    /// 面板最小宽（`FlyoutThemeMinWidth = 96`）。
    pub const MIN_WIDTH: f32 = 96.0;
    /// 面板最小高（`FlyoutThemeMinHeight = 40`）。
    pub const MIN_HEIGHT: f32 = 40.0;
    /// 面板最大宽（`FlyoutThemeMaxWidth = 456`）。
    pub const MAX_WIDTH: f32 = 456.0;
    /// 面板最大高（`FlyoutThemeMaxHeight = 758`）。
    pub const MAX_HEIGHT: f32 = 758.0;
    /// 触摸最小宽（`FlyoutThemeTouchMinWidth = 240`）—— 规格值，本版未接（T92）。
    pub const TOUCH_MIN_WIDTH: f32 = 240.0;
}

// ── AppBar 命令按钮（dn-1a）──────────────────────────────────────────────────

/// `AppBarButton` / `AppBarToggleButton` / `AppBarSeparator` 几何。
///
/// 一手源：`AppBarButton_themeresources_v1.xaml` / `AppBarSeparator_themeresources_v1.xaml`；
/// 主题尺寸档（MinHeight / CompactHeight / ContentHeight）为临时值 T93。明细见 `docs/CONTROL_SPEC.md` §65–§67。
pub mod app_bar {
    /// AppBarButton 宽（v1 `Width=68`，L112）。
    pub const WIDTH: f32 = 68.0;
    /// 带标签时的最小高（`AppBarThemeMinHeight`，v1 时代值 56）。
    pub const MIN_HEIGHT: f32 = 56.0;
    /// 标签折叠时的高（`AppBarThemeCompactHeight`，v1 时代值 40）。
    pub const COMPACT_HEIGHT: f32 = 40.0;
    /// 图标边长（`AppBarButtonContentHeight` = 16）。
    pub const ICON: f32 = 16.0;
    /// 图标上边距（`AppBarButtonContentViewboxCollapsedMargin` 0,12,0,4 的上边）。
    pub const ICON_TOP: f32 = 12.0;
    /// 图标与标签间的下边距（同上资源的下边 4）。
    pub const LABEL_GAP: f32 = 4.0;
    /// 标签左右内边距（`AppBarButtonTextLabelMargin` 2,0,2,8 的左右 2）。
    pub const LABEL_PAD: f32 = 2.0;
    /// 标签下边距（同上资源的下边 8）。
    pub const LABEL_BOTTOM: f32 = 8.0;
    /// 线宽（`AppBarSeparatorWidth = 1`）。
    pub const SEPARATOR_LINE: f32 = 1.0;
    /// 左边距（`AppBarSeparatorMargin` 左 16）。
    pub const SEPARATOR_LEFT: f32 = 16.0;
    /// 右边距（`AppBarSeparatorMargin` 右 15）。
    pub const SEPARATOR_RIGHT: f32 = 15.0;
    /// 上下边距（`AppBarSeparatorMargin` 上 / 下 12）。
    pub const SEPARATOR_VERTICAL: f32 = 12.0;
    /// 固有高（`AppBarThemeCompactHeight` 40；FullSize 下由宿主拉伸）。
    pub const SEPARATOR_HEIGHT: f32 = 40.0;
}

// ── 窗口宽度断点（WinUI 2 `AdaptiveTrigger` 对应物）──────────────────────────

/// WinUI 2 `NavigationView` 的窗口宽度断点。
///
/// 一手源：UWP `NavigationView` 的 `CompactModeThresholdWidth` 缺省 641、
/// `ExpandedModeThresholdWidth` 缺省 1008（`generic.xaml` / 文档同名属性）。
pub mod breakpoints {
    /// `CompactModeThresholdWidth` 缺省值。
    pub const COMPACT: f32 = 641.0;
    /// `ExpandedModeThresholdWidth` 缺省值。
    pub const EXPANDED: f32 = 1008.0;
}

/// 窗口宽度档位（对应 XAML `AdaptiveTrigger.MinWindowWidth`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidthClass {
    /// 窄窗口：`w < 641`。
    Minimal,
    /// 中窗口：`641 ≤ w < 1008`。
    Compact,
    /// 宽窗口：`w ≥ 1008`。
    Expanded,
}

impl WidthClass {
    /// 按内容区逻辑宽判定，与 `AdaptiveTrigger` 的 `MinWindowWidth` 同口径，不加滞回。
    pub fn from_width(width: f32) -> Self {
        if width >= breakpoints::EXPANDED {
            Self::Expanded
        } else if width >= breakpoints::COMPACT {
            Self::Compact
        } else {
            Self::Minimal
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 迁移契约：本表值必须与被搬离的原硬编码逐字节相等（§253 C2「像素零变化」）。
    /// 改任何一个值都会先红在这里 —— 值变更必须走独立评审，不许顺手改。
    #[test]
    fn moved_values_are_verbatim() {
        assert_eq!(TOPBAR_HEIGHT, 30.0);
        assert_eq!(TOPBAR_EXCLUSIVE_ZONE, 30.0);
        assert_eq!(DOCK_ICON, 48.0);
        assert_eq!(DOCK_SLOT, 60.0);
        assert_eq!(DOCK_PLATE_HEIGHT, 68.0);
        assert_eq!(DOCK_PLATE_PAD, 12.0);
        assert_eq!(DOCK_FLOAT_GAP, 8.0);
        assert_eq!(DOCK_HEIGHT, 76.0);
        assert_eq!(DOCK_LINE, 3.0);
        assert_eq!(DOCK_START_HOP, 3.0);
        assert_eq!(DOCK_ACRYLIC_BLUR, 30.0);
        assert_eq!(LIST_ROW_MIN_HEIGHT, 40.0);
        assert_eq!(LIST_ITEM_PAD_X, 12.0);
        assert_eq!(LIST_ITEM_MIN_WIDTH, 88.0);
        assert_eq!(LIST_ITEM_SELECTED_BAR, 4.0);
        assert_eq!(LIST_ITEM_CONTENT_GAP, 12.0);
        assert_eq!(GRID_ITEM_MARGIN, 4.0);
        assert_eq!(GRID_ITEM_MIN_HEIGHT, 44.0);
        assert_eq!(GRID_ITEM_CONTENT_GAP, 8.0);
        assert_eq!(SCROLLBAR_CONTENT_GAP, 4.0);
        assert_eq!(ICON_12, 12.0);
        assert_eq!(ICON_16, 16.0);
        assert_eq!(ICON_20, 20.0);
        assert_eq!(ICON_24, 24.0);
        assert_eq!(ICON_32, 32.0);
        assert_eq!(ICON_48, 48.0);
        assert_eq!(FORM_COL_WIDTH, 600.0);
        assert_eq!(FORM_RELATED_WIDTH, 240.0);
        assert_eq!(FORM_CONTENT_GAP, 48.0);
        assert_eq!(FORM_RELATED_TOP, 56.0);
        assert_eq!(FORM_PAGE_TITLE_MB, 20.0);
        assert_eq!(FORM_SECTION_MT, 36.0);
        assert_eq!(FORM_SECTION_MB, 12.0);
        assert_eq!(FORM_SECTION_FIRST_MT, 4.0);
        assert_eq!(FORM_LABEL_MB, 6.0);
        assert_eq!(FORM_DESC_MT, 6.0);
        assert_eq!(FORM_ITEM_MB, 20.0);
        assert_eq!(FORM_LINK_MB, 10.0);
        assert_eq!(FORM_LIST_ROW_H, 48.0);
        assert_eq!(FORM_SLIDER_H, 32.0);
        assert_eq!(TABLE_ROW_H, 28.0);
        assert_eq!(TABLE_HEADER_H, 28.0);
        assert_eq!(TABLE_PAD_H, 12.0);
        assert_eq!(TABLE_GAP, 8.0);
        assert_eq!(TABLE_TRI_W, 12.0);
        assert_eq!(TABLE_ICON, 16.0);
        assert_eq!(TABLE_INDENT, 20.0);
        assert_eq!(TABLE_SORT_TRI, 10.0);
        assert_eq!(DOCK_SIDE_MARGIN, 72.0);
        assert_eq!(DOCK_CHIP_WIDTH, 36.0);
        assert_eq!(FILE_MIN_NAME_W, 120.0);
        assert_eq!((SIDEBAR_ROW_H, SIDEBAR_HEADER_H), (32.0, 32.0));
        assert_eq!((SIDEBAR_PAD_L, SIDEBAR_GAP), (16.0, 12.0));
        assert_eq!(
            (SIDEBAR_SEL_BAR_W, SIDEBAR_SEL_BAR_H, SIDEBAR_SEL_BAR_TOP),
            (4.0, 16.0, 8.0)
        );
        assert_eq!((SIDEBAR_EJECT_W, SIDEBAR_EJECT_PAD_R), (24.0, 8.0));
        assert_eq!((PATH_BAR_H, PATH_BAR_PAD_H, PATH_BAR_GAP), (28.0, 12.0, 4.0));
        assert_eq!((PATH_BAR_MIN_SEGMENT_W, PATH_BAR_ELLIPSIS_W), (24.0, 12.0));
        let s = Spacing::base4();
        assert_eq!((s.s4, s.s8, s.s12, s.s16, s.s24, s.s32), (4.0, 8.0, 12.0, 16.0, 24.0, 32.0));
    }

    /// dv-1：断点边界与 `AdaptiveTrigger.MinWindowWidth` 同口径（含等于即跨档）。
    #[test]
    fn width_class_boundaries() {
        assert_eq!(WidthClass::from_width(640.9), WidthClass::Minimal);
        assert_eq!(WidthClass::from_width(641.0), WidthClass::Compact);
        assert_eq!(WidthClass::from_width(1007.9), WidthClass::Compact);
        assert_eq!(WidthClass::from_width(1008.0), WidthClass::Expanded);
    }
}
