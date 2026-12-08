// Kanesumi（矩隅）· 标准控件库
//
// 对应 Kanesumi-sec-a 的 `:kanesumi-controls`。**控件清单以下方 `pub use` 为准** ——
// 此处曾列过一份 12 项的「Phase 3 已完成 / 计划」名单，其中 4 项（MetroListRow /
// MetroProgressIndicator / MetroDivider / MetroBottomSheet）**从未实现**，另几项名字也
// 与真实控件不符（MetroListRow vs `MetroList`、MetroProgressIndicator vs `MetroProgressBar`/`Ring`）。
// 2026-09-22 跨扇区侦察发现「同文件里的 ControlKind 枚举声明了它们却无实现、无 pub use」
// 后一并删除：**声明了却没用上，比没实现更危险**（文档与代码双处失准，读的人会以为有）。
// 状态驱动渲染：控件持有状态，`render(theme, engine, rect, scene)` 把当前状态解析为 Scene 命令。

pub mod animated_icon;
pub mod app_bar_button;
pub mod app_bar_separator;
pub mod app_bar_toggle_button;
pub mod auto_suggest_box;
pub mod breadcrumb_bar;
pub mod button;
pub mod calendar_date_picker;
pub mod calendar_view;
pub mod candidate_window;
pub mod check_box;
pub mod color_picker;
pub mod command_bar_flyout;
pub mod context_menu;
pub mod decl;
pub mod dialog;
pub mod dialog_button;
pub mod drop_down_button;
pub mod dropdown_menu;
pub mod expander;
pub mod frame;
pub mod flyout;
pub mod focus;
pub mod form;
mod hc;
mod reveal_style;
pub mod hyperlink_button;
pub mod icon_button;
pub mod icon_slot;
pub mod ime;
pub mod info_badge;
pub mod info_bar;
pub mod items_repeater;
pub mod list;
pub mod list_view;
pub mod list_view_control;
pub mod menu_bar;
pub mod menu_flyout;
pub mod metro_tile;
pub mod navigation;
pub mod navigation_view;
pub mod notice_row;
pub mod notification;
pub mod notification_card;
pub mod number_box;
pub mod pager_control;
pub mod parallax_view;
pub mod osd;
pub mod panel_row;
pub mod password_box;
pub mod person_picture;
pub mod pips_pager;
pub mod popup;
pub mod progress;
pub mod radio_buttons;
pub mod rating_control;
pub mod repeat_button;
pub mod repeater;
pub mod retained;
pub mod rich_text;
pub mod scroll_view;
pub mod section_header;

/// fp4b 手感量尺（验收专用）：`KANESUMI_SCROLL_METER=1` 时滚动路径向 stderr 打
/// `client-scroll …` 行（轴事件 / 松手 / 每帧 offset），供 `tools/perf/fp4b_scroll.sh`
/// 画「旧自绘 vs 合成模式」对照曲线。缺省零成本（OnceLock 读一次）。
pub fn scroll_meter_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("KANESUMI_SCROLL_METER").is_ok_and(|v| v == "1"))
}

pub(crate) fn scroll_meter_line(kind: &str, off: f32, extra: &str) {
    if scroll_meter_on() {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        eprintln!("client-scroll {kind} t={t} off={off:.2}{extra}");
    }
}
pub mod selector_flyout;
pub mod slider;
pub mod spellcheck;
pub mod split_view;
pub mod status_bar;
pub mod split_button;
pub mod ssd_chrome;
pub mod state;
pub mod style;
pub mod surface;
pub mod swipe_control;
pub mod switch;
pub mod symbol;
pub mod tab_row;
pub mod tab_view;
pub mod table;
pub mod teaching_tip;
pub mod text;
pub mod text_box;
pub mod text_editor;
pub mod selectable_text;
pub mod text_field;
mod text_selection;
pub mod tile_grid;
pub mod title_bar;
pub mod toggle_button;
pub mod toggle_split_button;
pub mod tooltip;
pub mod tree_view;
pub mod two_pane_view;

pub use animated_icon::{IconDirection, MetroAnimatedIcon};
pub use app_bar_button::{
    AppBarButtonClicked, AppBarIcon, AppBarLabelPosition, AppBarShortcut, MetroAppBarButton,
};
pub use app_bar_toggle_button::{AppBarToggleChanged, MetroAppBarToggleButton};
pub use app_bar_separator::MetroAppBarSeparator;
pub use auto_suggest_box::{AutoSuggestAction, MetroAutoSuggestBox, QuerySubmitted, SuggestionChosen};
pub use breadcrumb_bar::{BreadcrumbClick, BreadcrumbClicked, MetroBreadcrumbBar};
pub use button::{ButtonClicked, ButtonKind, MetroButton};
pub use calendar_date_picker::{
    DatePicked, MetroCalendarDatePicker, PICKER_PLACEHOLDER,
};
pub use calendar_view::{
    CalendarDisplayMode, CalendarResponse, Date, DateSelected, MetroCalendarView,
};
 pub use candidate_window::{
    CandidateChosen, MetroCandidateWindow, CANDIDATES_PER_PAGE, CANDIDATE_HL_PAD, CANDIDATE_ITEM_GAP, CANDIDATE_MAX_W,
    CANDIDATE_PAD_X, CANDIDATE_PAD_Y, CANDIDATE_ROW_H,
};
pub use check_box::{CheckState, CheckToggled, MetroCheckBox};
pub use color_picker::{ALL_CHANNELS, COLOR_BELOW_SPECTRUM_H, COLOR_HEX_ROW_H, ColorChanged, ColorChannel, MetroColorPicker};
pub use command_bar_flyout::{
    CommandInvoked,
    COMMANDBAR_BORDER, COMMANDBAR_BUTTON_SIZE, COMMANDBAR_ICON_SIZE, TEXT_COMMANDS, CommandBarAction,
    CommandButton, MetroCommandBarFlyout,
};
pub use context_menu::MetroContextMenu;
pub use decl::{
    Decl, DeclAction, DeclChange, DeclHit, DeclPath, collect_hits, diff_decl, render_decl,
};
pub use dialog::{
    DialogButton, DialogButtons, DialogDefaultButton, DialogResult, DialogState, MetroDialog,
};
pub use dialog_button::{
    DIALOG_BUTTON_H, DIALOG_BUTTON_W, MetroDialogButton,
};
pub use drop_down_button::MetroDropDownButton;
pub use form::{Form, FormLinkClicked, MetroFormLink, MetroRowButton, RowButtonClicked};
pub use dropdown_menu::{MenuItem, MenuPath, MenuInteractionSignature, MetroDropdownMenu, SubmenuState};
pub use expander::{ExpandDirection, ExpanderToggled, MetroExpander};
pub use flyout::{
    FLYOUT_MAX_HEIGHT, FLYOUT_MAX_WIDTH, FLYOUT_MIN_HEIGHT, FLYOUT_MIN_WIDTH, FLYOUT_PADDING,
    FLYOUT_TOUCH_MIN_WIDTH, FlyoutClosed, FlyoutOpened, FlyoutPlacement, MetroFlyout,
};
pub use frame::{
    FrameNavigated, MetroFrame, NavigationTransition, PageFactory, go_back, navigate,
};
pub use hyperlink_button::{HyperlinkInvoked, MetroHyperlinkButton};
pub use icon_button::{IconButtonClicked, MetroIconButton};
pub use ime::{ImeContentHint, ImeContext};
pub use info_badge::{InfoBadgeKind, MetroInfoBadge};
pub use info_bar::{InfoBarAction, InfoBarClosed, InfoBarClick, InfoBarSeverity, MetroInfoBar};
pub use items_repeater::{ItemFactory, ItemLayout, ItemsRepeater};
pub use list::{ListRowMeta, ListSelectionChanged, MetroList};
pub use list_view::{
    KeyOutcome, LIST_OVERSCAN_ROWS, ListSelection, ListWindow, MeasureCounter, ScrollAnchor,
    TypeAhead,
};
pub use list_view_control::{GridView, ItemBuilder, ListItemInvoked, ListView, SelectionMode};
pub use menu_bar::{MenuBarItem, MetroMenuBar};
pub use menu_flyout::{MenuFlyout, MenuInvoked};
pub use metro_tile::{MetroTile, TileClicked, TileLive, TileSize};
pub use navigation::{
    DockChipDirection, DockChipLayout, DockDirection, DockHit, DockIndicatorKind, DockLayout,
    DockMetrics, DockRail, DockRailEntry, DockRailInput, DockSlotLayout, DockZone, DockZoneLayout,
};
pub use navigation_view::{
    MetroNavigationView, NavPath, NavigationAction, NavigationBackRequested, NavigationItemInvoked,
    NavigationItemKind, NavigationPaneMode, NavigationPathInvoked, NavigationSettingsInvoked,
    NavigationViewItem,
};
pub use notification_card::{
    MetroNotificationCard, NotificationContent, NotifyCardGeometry, NotifyHit,
};
pub use number_box::{MetroNumberBox, NumberValueChanged, SpinButton, SpinPlacement};
pub use pager_control::{MetroPagerControl, PagerPageChanged, PagerAction, PagerHover, PagerItem};
pub use parallax_view::MetroParallaxView;
pub use password_box::{MetroPasswordBox, PASSWORD_MASK_CHAR};
pub use person_picture::{MetroPersonPicture, initials_from_display_name};
pub use pips_pager::{MetroPipsPager, PipsPageChanged, PipsAction, PipsOrientation};
pub use popup::{
    POPUP_GAP, PopupAnim, PopupDirection, PopupPlacement, PopupState, place_popup, popup_gap,
    render_overlay,
};
pub use progress::{MetroProgressBar, MetroProgressRing, ProgressMode};
pub use radio_buttons::{MetroRadioButtons, RadioSelectionChanged};
pub use rating_control::{MetroRatingControl, RatingValueChanged};
pub use repeat_button::{MetroRepeatButton, RepeatClick};
pub use repeater::{MetroRepeater, RepeaterLayout, RepeaterOrientation};
pub use retained::RetainedScene;
pub use scroll_view::{
    SCROLLBAR_MIN_THUMB, SCROLLBAR_THICKNESS, SCROLL_WHEEL_STEP, MetroScrollView, ScrollBarVisibility, ScrollOffsetChanged,
    ScrollMode,
};
pub use selector_flyout::{MetroSelectorFlyout, SelectorSelectionChanged};
pub use split_view::{MetroSplitView, SplitOrientation, SPLIT_DIVIDER_PX};
pub use status_bar::{MetroStatusBar, StatusItem, STATUS_BAR_HEIGHT};
pub use slider::{MetroSlider, SliderValueChanged, SLIDER_HEADER_MARGIN, SLIDER_MIN_H, SLIDER_MIN_W, SLIDER_THUMB_H, SLIDER_THUMB_W, SLIDER_TRACK_ALPHA, SLIDER_TRACK_H, SLIDER_TRACK_HOVER_ALPHA};
pub use split_button::{MetroSplitButton, SplitButtonInvoked, SplitButtonClick, SplitButtonPart};
pub use ssd_chrome::{MetroSsdChrome, SsdChromeMetrics, SsdGeometry, SsdTitleRow};
pub use state::{ButtonState, ControlState, control_state};
pub use style::{
    BrushSlot, ControlStyle, Paint, STATE_DISABLED, STATE_FOCUSED, STATE_NORMAL, STATE_POINTER_OVER,
    STATE_PRESSED, StateProperties, StyleBrush, VisualStateDecl, VisualStates, missing_brush_fallbacks,
    resolve, state_for, state_name, unknown_state_fallbacks,
};
pub use surface::MetroSurface;
pub use swipe_control::{MetroSwipeControl, SwipeAction, SwipeInvoked, SwipeItem, SwipeItemAction, SwipeMode};
pub use switch::{MetroSwitch, SwitchToggled};
pub use symbol::{set_icon_source, Symbol, SymbolIcon};
pub use tab_row::{
    MetroTab, MetroTabRow, TabIndicator, TabRowVariant, TabSelectionChanged,
};
pub use tab_view::{
    MetroTabView, TabAddRequested, TabCloseRequested, TabHover, TabSelected, TabViewAction,
};
pub use table::{
    Column, ColumnAlign, ColumnSet, ColumnWidth, DRAG_THRESHOLD, MetroTableHeader, MetroTableRow,
    RowLook, SortRequested, TableRowActivated, TableRowClicked, TableRowContextRequested,
    TableRowDragged, TableRowToggled, column_at, column_rects, paint_row,
};
pub use teaching_tip::{
    MetroTeachingTip, TeachingTipAction, TeachingTipClick, TeachingTipClosed, TeachingTipPlacement,
    TeachingTipSide,
};
pub use text::MetroText;
pub use rich_text::{LinkActivated, MetroRichTextBlock};
pub use selectable_text::{CopyRequested, MetroSelectableText, SelectionChanged};
pub use spellcheck::{
    HUNSPELL_DIR, SPELLCHECK_DEBOUNCE_SECS, SpellCheck, SpellChecker, SpellIssue, SpellSession,
    SpellUnavailable, system_language,
};
pub use text_editor::MetroTextEditor;
pub use text_box::{MetroTextBox, TextChanged, TextSubmitted};
pub use text_field::{TextInputKey, TextField};
pub use title_bar::{MetroTitleBar, TitleBarAction, TitleBarClick};
pub use toggle_button::{MetroToggleButton, ToggleChanged};
pub use toggle_split_button::{MetroToggleSplitButton, ToggleSplitButtonToggled};
pub use tooltip::{
    MetroToolTip, TOOLTIP_DELAY_MS, TOOLTIP_GAP, TOOLTIP_HIDE_MS, TOOLTIP_MAX_WIDTH,
    TOOLTIP_RESHOW_MS, tooltip_style,
};
pub use tree_view::{MetroTreeView, TreeAction, TreeItemInvoked, TreeRow, TreeViewNode};
pub use two_pane_view::{
    MetroTwoPaneView, TwoPaneMode, TwoPanePriority, TwoPaneTallConfig, TwoPaneWideConfig,
};
