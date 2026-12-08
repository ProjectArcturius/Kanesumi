// rail_data.rs —— 控件页右栏数据（从 XCG 1.1.1.0 的 ControlInfoData.json 摘录）。
//
// 只取两项：控件自己的 API 文档（Docs 里 Title == UniqueId 那条）与 Guidelines；
// 其余同类 API（AppBarToggleButton、ComboBoxItem…）不展示 —— 任务书 §三 只要
// 「控件文档 / 设计指南」两条。RelatedControls 照录 XCG 原名，运行时用
// `catalog::by_english` 反查本仓页面，没有的项不显示。
//
// 生成方式：从真机包内 `ControlInfoData.json` 按下面的 slug → UniqueId 映射摘出；
// 原始文件在 `~/.local/state/kanesumi/xcg-1110-20261207/ControlInfoData.json`。

/// 一个控件页的右栏数据。
#[derive(Debug, Clone, Copy)]
pub struct RailData {
    /// 本仓目录 slug。
    pub slug: &'static str,
    /// 控件自己的 API 文档 URI。
    pub doc: &'static str,
    /// 设计指南 URI（XCG 的 `Guidelines` 项；缺则 None）。
    pub guidelines: Option<&'static str>,
    /// XCG `RelatedControls`（英文原名；运行时反查本仓页面）。
    pub related: &'static [&'static str],
}

/// 全部右栏数据（按目录 slug）。
pub static RAIL: &[RailData] = &[
    RailData {
        slug: "app-bar-button",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.appbarbutton.aspx",
        guidelines: Some("https://docs.microsoft.com/windows/uwp/controls-and-patterns/app-bars"),
        related: &["AppBarToggleButton", "AppBarSeparator", "CommandBar"],
    },
    RailData {
        slug: "button",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.button.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/buttons",
        ),
        related: &[
            "ToggleButton",
            "RepeatButton",
            "HyperlinkButton",
            "AppBarButton",
        ],
    },
    RailData {
        slug: "menu-flyout",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.menuflyout.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/dialogs",
        ),
        related: &["Flyout", "ContentDialog", "Button", "AppBarButton"],
    },
    RailData {
        slug: "swipe-control",
        doc: "https://docs.microsoft.com/en-us/uwp/api/windows.ui.xaml.controls.swipecontrol",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/swipe",
        ),
        related: &["GridView", "ListView"],
    },
    RailData {
        slug: "content-dialog",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.contentdialog.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/dialogs",
        ),
        related: &["Flyout", "MenuFlyout", "ToolTip"],
    },
    RailData {
        slug: "combo-box",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.combobox.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/lists",
        ),
        related: &[
            "ListBox",
            "RadioButton",
            "CheckBox",
            "ListView",
            "AutoSuggestBox",
            "RatingControl",
        ],
    },
    RailData {
        slug: "grid-view",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.gridview.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/lists",
        ),
        related: &["ListView", "FlipView", "SemanticZoom", "Hub"],
    },
    RailData {
        slug: "list",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.listbox.aspx",
        guidelines: None,
        related: &["ComboBox", "RadioButton", "CheckBox", "AutoSuggestBox"],
    },
    RailData {
        slug: "list-view",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.listview.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/lists",
        ),
        related: &["GridView", "FlipView", "SemanticZoom", "Hub"],
    },
    RailData {
        slug: "tree-view",
        doc: "https://docs.microsoft.com/en-us/uwp/api/Windows.UI.Xaml.Controls.TreeView",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/tree-view",
        ),
        related: &[],
    },
    RailData {
        slug: "calendar-date-picker",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.calendardatepicker.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/calendar-date-picker",
        ),
        related: &["DatePicker", "CalendarView"],
    },
    RailData {
        slug: "calendar-view",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.calendarview.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/calendar-view",
        ),
        related: &["CalendarDatePicker", "DatePicker", "TimePicker"],
    },
    RailData {
        slug: "check-box",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.checkbox.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/checkbox",
        ),
        related: &["RadioButton", "ToggleSwitch", "ToggleButton"],
    },
    RailData {
        slug: "color-picker",
        doc: "https://docs.microsoft.com/uwp/api/Windows.UI.Xaml.Controls.ColorPicker",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/color-picker",
        ),
        related: &["ComboBox"],
    },
    RailData {
        slug: "radio-buttons",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.radiobutton.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/radio-button",
        ),
        related: &["CheckBox", "ToggleSwitch", "ToggleButton"],
    },
    RailData {
        slug: "rating-control",
        doc: "https://docs.microsoft.com/uwp/api/Windows.UI.Xaml.Controls.RatingControl",
        guidelines: Some(
            "https://docs.microsoft.com/uwp/api/Windows.UI.Xaml.Controls.RatingControl",
        ),
        related: &["Slider", "ComboBox"],
    },
    RailData {
        slug: "slider",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.slider.aspx",
        guidelines: Some(
            "http://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/slider",
        ),
        related: &["ComboBox", "ListBox", "RatingControl"],
    },
    RailData {
        slug: "toggle-switch",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.toggleswitch.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/toggles",
        ),
        related: &[
            "ToggleButton",
            "RadioButton",
            "CheckBox",
            "AppBarToggleButton",
        ],
    },
    RailData {
        slug: "progress-bar",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.button.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/progress-controls",
        ),
        related: &["ProgressRing"],
    },
    RailData {
        slug: "progress-ring",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.progressring.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/progress-controls",
        ),
        related: &["ProgressBar"],
    },
    RailData {
        slug: "border",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.border.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/layout/grid-tutorial",
        ),
        related: &[
            "Canvas",
            "Grid",
            "StackPanel",
            "VariableSizedWrapGrid",
            "RelativePanel",
        ],
    },
    RailData {
        slug: "grid",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.grid.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/layout/grid-tutorial",
        ),
        related: &[
            "Border",
            "Canvas",
            "StackPanel",
            "VariableSizedWrapGrid",
            "RelativePanel",
        ],
    },
    RailData {
        slug: "parallax-view",
        doc: "https://docs.microsoft.com/uwp/api/Windows.UI.Xaml.Controls.Parallaxview",
        guidelines: Some("https://docs.microsoft.com/en-us/windows/uwp/design/motion/parallax"),
        related: &["ScrollViewer"],
    },
    RailData {
        slug: "scroll-view",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.scrollviewer.aspx",
        guidelines: None,
        related: &[
            "ViewBox",
            "Canvas",
            "Grid",
            "StackPanel",
            "RelativePanel",
            "ParallaxView",
        ],
    },
    RailData {
        slug: "split-view",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.splitview.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/split-view",
        ),
        related: &[
            "StackPanel",
            "ListView",
            "GridView",
            "Grid",
            "RelativePanel",
        ],
    },
    RailData {
        slug: "stack-panel",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.stackpanel.aspx",
        guidelines: None,
        related: &[
            "Border",
            "Canvas",
            "Grid",
            "VariableSizedWrapGrid",
            "RelativePanel",
        ],
    },
    RailData {
        slug: "tooltip",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.tooltip.aspx",
        guidelines: None,
        related: &["Flyout", "ContentDialog"],
    },
    RailData {
        slug: "variable-sized-wrap-grid",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.variablesizedwrapgrid.aspx",
        guidelines: None,
        related: &["Border", "Canvas", "Grid", "StackPanel", "RelativePanel"],
    },
    RailData {
        slug: "image",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.image.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/images-imagebrushes",
        ),
        related: &["MediaElement", "PersonPicture"],
    },
    RailData {
        slug: "person-picture",
        doc: "https://docs.microsoft.com/en-us/uwp/api/Windows.UI.Xaml.Controls.PersonPicture",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/person-picture",
        ),
        related: &["Image"],
    },
    RailData {
        slug: "acrylic",
        doc: "https://docs.microsoft.com/en-us/uwp/api/windows.ui.xaml.media.acrylicbrush",
        guidelines: Some("https://docs.microsoft.com/en-us/windows/uwp/design/style/acrylic"),
        related: &["Reveal"],
    },
    RailData {
        slug: "navigation-view",
        doc: "https://docs.microsoft.com/uwp/api/Windows.UI.Xaml.Controls.NavigationView",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/navigationview",
        ),
        related: &["SplitView", "Pivot"],
    },
    RailData {
        slug: "pivot",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.pivot.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/tabs-pivot",
        ),
        related: &["Hub", "SemanticZoom", "ListView", "GridView"],
    },
    RailData {
        slug: "auto-suggest-box",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.autosuggestbox.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/auto-suggest-box",
        ),
        related: &["ListBox", "ComboBox", "TextBox"],
    },
    RailData {
        slug: "password-box",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.passwordbox.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/text-controls",
        ),
        related: &["TextBox", "TextBlock", "RichTextBlock", "RichEditBox"],
    },
    RailData {
        slug: "rich-text-block",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.richtextblock.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/text-controls",
        ),
        related: &[
            "TextBlock",
            "TextBox",
            "PasswordBox",
            "RichEditBox",
            "WebView",
        ],
    },
    RailData {
        slug: "text-block",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.textblock.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/text-controls",
        ),
        related: &["TextBox", "RichTextBlock", "PasswordBox", "RichEditBox"],
    },
    RailData {
        slug: "text-box",
        doc: "http://msdn.microsoft.com/library/windows/apps/windows.ui.xaml.controls.textbox.aspx",
        guidelines: Some(
            "https://docs.microsoft.com/en-us/windows/uwp/design/controls-and-patterns/text-controls",
        ),
        related: &[
            "TextBlock",
            "RichTextBlock",
            "PasswordBox",
            "RichEditBox",
            "AutoSuggestBox",
        ],
    },
];

/// 按目录 slug 找右栏数据。
pub fn rail(slug: &str) -> Option<&'static RailData> {
    RAIL.iter().find(|r| r.slug == slug)
}
