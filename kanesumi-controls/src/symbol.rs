// symbol.rs —— WinUI 2 `Symbol` 枚举与 `SymbolIcon`（de-a4 / ic-1a）。
//
// 为什么（参 docs/DEFAULT_ELEGANCE_PLAN.md §三-4）：WinUI 应用写 `<SymbolIcon Symbol="Play"/>`
// 就有图标；Kanesumi 应用此前只能自己找 freedesktop 图标名，移植者干脆不放图标，界面全是
// 文字按钮（Ncrust 实证）。本文件只做「名字映射」。
//
// 图标真源是 ether-theme `icons/ether/`（`tools/icons/set_*.py` 生成）；本仓的
// `symbol_icons/` 是逐字节副本，`BUNDLED` 与 `docs/elegance/symbol_coverage.tsv` 由
// `scripts/sync_symbol_icons.py <ether-theme 根>` 同步，**不在本仓画或改 SVG**。
// 运行时默认宿主主题优先；外观包声明 `IconSource::Bundled` 时自带图优先（Gallery 用它钉一致性）。
// 缺图留在 coverage 的 missing，仍可退回宿主主题。层界参 docs/GLYPH_ASSETS.md §Ⅰ。
//
// 真源提交：22ed653（脚本同步，勿手改）。
//
// 映射规则：候选名一律取 freedesktop Icon Naming Specification 的名字，且必须在 Arch 本机
// `/usr/share/icons/Adwaita` 或 `/usr/share/icons/breeze` 里真实存在（`symbol_names_exist`
// 逐个校验）。查不到合适名字的返回空切片，**不编造**；宁可不画，也不拿一张语义不对的图充数。

use kanesumi_canvas::Scene;
use kanesumi_canvas::icon::Icon;
use kanesumi_core::{Brush, Color, IconSource, Rect, Size, ThemeColor};
use kanesumi_element::Align;

/// `SymbolIcon` 默认尺寸（WinUI 2 `SymbolIcon` 的 `FontSize` 20）。
pub const SYMBOL_ICON_DEFAULT_SIZE: f32 = kanesumi_core::sizes::ICON_20;

/// 一张表同时生成枚举、`ALL`、`name` / `mdl2` / `freedesktop_names` —— 变体顺序只有一处真源，
/// 避免「枚举加了、映射表忘了」这类只能靠人眼发现的漂移。
macro_rules! define_symbols {
    ($( $variant:ident => ($mdl2:literal, $name:literal, [$($icon:literal),* $(,)?]) ),* $(,)?) => {
        /// WinUI 2 `Windows.UI.Xaml.Controls.Symbol` 的同名枚举（197 个变体）。
        ///
        /// 名字与顺序逐一取自 `docs/elegance/winui_symbols.tsv`；`symbol_table_matches_winui`
        /// 逐行比对，改表不改枚举（或反之）会红。
        #[non_exhaustive]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Symbol {
            $( $variant, )*
        }

        impl Symbol {
            /// TSV 顺序的全部变体（遍历与覆盖率统计用）。
            pub const ALL: &[Symbol] = &[
                $( Symbol::$variant, )*
            ];

            /// WinUI 名（TSV 第一列）。
            pub fn name(self) -> &'static str {
                match self {
                    $( Symbol::$variant => $name, )*
                }
            }

            /// Segoe MDL2 码位（TSV 第二列）—— 仅作对照与测试，**不用于绘制**。
            pub fn mdl2(self) -> char {
                match self {
                    $( Symbol::$variant => $mdl2, )*
                }
            }

            /// 候选 freedesktop 图标基名，按优先级排列；空切片 = 没有合适名字。
            ///
            /// 基名不带 `-symbolic` 后缀：查找时先试 `-symbolic`（`IconLookup::find_ex(.., true)`），
            /// 因为 symbolic 图标在深浅主题下都能靠染色读出来（参 [`SymbolIcon`]）。
            pub fn freedesktop_names(self) -> &'static [&'static str] {
                match self {
                    $( Symbol::$variant => &[$($icon),*], )*
                }
            }
        }
    };
}

impl Symbol {
    /// 预热：按 `size_pt × scale` 把该 Symbol 的图标光栅进缓存（后台线程用）。
    ///
    /// 为什么需要（pf-3 冷启动）：主题图标查找是**逐候选名扫盘**，冷缓存下单个 Symbol
    /// 5~10 ms，侧栏 13 项 = 首帧 paint 段一百多毫秒。外壳在首帧前 join 预热线程后，
    /// 首帧只查缓存。返回是否拿到图标（与 `SymbolIcon` 的可见性判定同源）。
    ///
    /// 只读缓存、幂等；重复调用零成本。
    pub fn prefetch_icon(self, size_pt: f32, scale: f32) -> bool {
        icon_for(self, size_pt, scale).is_some()
    }
}

define_symbols! {
    Previous => ('\u{E100}', "Previous", ["media-skip-backward", "go-previous"]),
    Next => ('\u{E101}', "Next", ["media-skip-forward", "go-next"]),
    Play => ('\u{E102}', "Play", ["media-playback-start"]),
    Pause => ('\u{E103}', "Pause", ["media-playback-pause"]),
    Edit => ('\u{E104}', "Edit", ["document-edit"]),
    Save => ('\u{E105}', "Save", ["document-save"]),
    Clear => ('\u{E106}', "Clear", ["edit-clear"]),
    Delete => ('\u{E107}', "Delete", ["edit-delete", "user-trash"]),
    Remove => ('\u{E108}', "Remove", ["list-remove"]),
    Add => ('\u{E109}', "Add", ["list-add"]),
    Cancel => ('\u{E10A}', "Cancel", ["process-stop", "window-close"]),
    Accept => ('\u{E10B}', "Accept", ["dialog-ok"]),
    More => ('\u{E10C}', "More", ["view-more-horizontal", "view-more"]),
    Redo => ('\u{E10D}', "Redo", ["edit-redo"]),
    Undo => ('\u{E10E}', "Undo", ["edit-undo"]),
    Home => ('\u{E10F}', "Home", ["go-home"]),
    Up => ('\u{E110}', "Up", ["go-up"]),
    Forward => ('\u{E111}', "Forward", ["go-next"]),
    Back => ('\u{E112}', "Back", ["go-previous"]),
    Favorite => ('\u{E113}', "Favorite", ["starred", "emblem-favorite"]),
    Camera => ('\u{E114}', "Camera", ["camera-photo"]),
    Setting => ('\u{E115}', "Setting", ["preferences-system"]),
    Video => ('\u{E116}', "Video", ["camera-video", "video-x-generic"]),
    Sync => ('\u{E117}', "Sync", ["emblem-synchronizing", "view-refresh"]),
    Download => ('\u{E118}', "Download", ["folder-download"]),
    Mail => ('\u{E119}', "Mail", ["mail-message", "mail-unread"]),
    Find => ('\u{E11A}', "Find", ["edit-find", "system-search"]),
    Help => ('\u{E11B}', "Help", ["help-browser", "help-about"]),
    Upload => ('\u{E11C}', "Upload", ["document-upload"]),
    Emoji => ('\u{E11D}', "Emoji", ["face-smile"]),
    TwoPage => ('\u{E11E}', "TwoPage", ["view-pages-facing"]),
    LeaveChat => ('\u{E11F}', "LeaveChat", ["chat-leave"]),
    MailForward => ('\u{E120}', "MailForward", ["mail-forward"]),
    Clock => ('\u{E121}', "Clock", ["preferences-system-time"]),
    Send => ('\u{E122}', "Send", ["document-send", "mail-send"]),
    Crop => ('\u{E123}', "Crop", ["image-crop"]),
    RotateCamera => ('\u{E124}', "RotateCamera", ["camera-rotate"]),
    People => ('\u{E125}', "People", ["system-users"]),
    OpenPane => ('\u{E126}', "OpenPane", ["view-left-new"]),
    ClosePane => ('\u{E127}', "ClosePane", ["view-left-close"]),
    World => ('\u{E128}', "World", ["applications-internet"]),
    Flag => ('\u{E129}', "Flag", ["flag"]),
    PreviewLink => ('\u{E12A}', "PreviewLink", ["document-preview"]),
    Globe => ('\u{E12B}', "Globe", ["applications-internet"]),
    Trim => ('\u{E12C}', "Trim", ["edit-cut"]),
    AttachCamera => ('\u{E12D}', "AttachCamera", ["camera-attach"]),
    ZoomIn => ('\u{E12E}', "ZoomIn", ["zoom-in"]),
    Bookmarks => ('\u{E12F}', "Bookmarks", ["user-bookmarks"]),
    Document => ('\u{E130}', "Document", ["text-x-generic", "x-office-document"]),
    ProtectedDocument => ('\u{E131}', "ProtectedDocument", ["document-encrypted"]),
    Page => ('\u{E132}', "Page", ["x-office-document"]),
    Bullets => ('\u{E133}', "Bullets", ["view-list-bullet"]),
    Comment => ('\u{E134}', "Comment", ["edit-comment"]),
    MailFilled => ('\u{E135}', "MailFilled", ["mail-unread"]),
    ContactInfo => ('\u{E136}', "ContactInfo", ["x-office-contact"]),
    HangUp => ('\u{E137}', "HangUp", ["call-stop"]),
    ViewAll => ('\u{E138}', "ViewAll", ["view-grid"]),
    MapPin => ('\u{E139}', "MapPin", ["mark-location"]),
    Phone => ('\u{E13A}', "Phone", ["call-start", "phone"]),
    VideoChat => ('\u{E13B}', "VideoChat", ["camera-web"]),
    Switch => ('\u{E13C}', "Switch", ["edit-swap"]),
    Contact => ('\u{E13D}', "Contact", ["avatar-default"]),
    Rename => ('\u{E13E}', "Rename", ["edit-rename"]),
    Pin => ('\u{E141}', "Pin", ["view-pin"]),
    MusicInfo => ('\u{E142}', "MusicInfo", ["audio-x-generic", "media-album-cover"]),
    Go => ('\u{E143}', "Go", ["go-next"]),
    Keyboard => ('\u{E144}', "Keyboard", ["input-keyboard"]),
    DockLeft => ('\u{E145}', "DockLeft", ["view-left-new"]),
    DockRight => ('\u{E146}', "DockRight", ["view-right-new"]),
    DockBottom => ('\u{E147}', "DockBottom", ["view-dock-bottom"]),
    Remote => ('\u{E148}', "Remote", ["input-remote"]),
    Refresh => ('\u{E149}', "Refresh", ["view-refresh"]),
    Rotate => ('\u{E14A}', "Rotate", ["object-rotate-right"]),
    Shuffle => ('\u{E14B}', "Shuffle", ["media-playlist-shuffle"]),
    List => ('\u{E14C}', "List", ["view-list", "view-list-text"]),
    Shop => ('\u{E14D}', "Shop", ["shopping-bag"]),
    SelectAll => ('\u{E14E}', "SelectAll", ["edit-select-all"]),
    Orientation => ('\u{E14F}', "Orientation", ["display-rotate"]),
    Import => ('\u{E150}', "Import", ["document-import"]),
    ImportAll => ('\u{E151}', "ImportAll", ["document-import"]),
    BrowsePhotos => ('\u{E155}', "BrowsePhotos", ["folder-pictures", "image-x-generic"]),
    WebCam => ('\u{E156}', "WebCam", ["camera-web"]),
    Pictures => ('\u{E158}', "Pictures", ["folder-pictures"]),
    SaveLocal => ('\u{E159}', "SaveLocal", ["document-save"]),
    Caption => ('\u{E15A}', "Caption", ["media-view-subtitles"]),
    Stop => ('\u{E15B}', "Stop", ["media-playback-stop"]),
    ShowResults => ('\u{E15C}', "ShowResults", ["view-list"]),
    Volume => ('\u{E15D}', "Volume", ["audio-volume-high"]),
    Repair => ('\u{E15E}', "Repair", ["tool-wrench"]),
    Message => ('\u{E15F}', "Message", ["mail-message"]),
    Page2 => ('\u{E160}', "Page2", ["x-office-document"]),
    CalendarDay => ('\u{E161}', "CalendarDay", ["view-calendar-day"]),
    CalendarWeek => ('\u{E162}', "CalendarWeek", ["view-calendar-week"]),
    Calendar => ('\u{E163}', "Calendar", ["x-office-calendar"]),
    Character => ('\u{E164}', "Character", ["format-text-symbol"]),
    MailReplyAll => ('\u{E165}', "MailReplyAll", ["mail-reply-all"]),
    Read => ('\u{E166}', "Read", ["mail-mark-read", "mail-read"]),
    Link => ('\u{E167}', "Link", ["insert-link"]),
    Account => ('\u{E168}', "Account", ["avatar-default"]),
    ShowBcc => ('\u{E169}', "ShowBcc", ["mail-bcc-show"]),
    HideBcc => ('\u{E16A}', "HideBcc", ["mail-bcc-hide"]),
    Cut => ('\u{E16B}', "Cut", ["edit-cut"]),
    Attach => ('\u{E16C}', "Attach", ["mail-attachment"]),
    Paste => ('\u{E16D}', "Paste", ["edit-paste"]),
    Filter => ('\u{E16E}', "Filter", ["view-filter"]),
    Copy => ('\u{E16F}', "Copy", ["edit-copy"]),
    Emoji2 => ('\u{E170}', "Emoji2", ["face-smile"]),
    Important => ('\u{E171}', "Important", ["emblem-important"]),
    MailReply => ('\u{E172}', "MailReply", ["mail-reply-sender"]),
    SlideShow => ('\u{E173}', "SlideShow", ["view-presentation"]),
    Sort => ('\u{E174}', "Sort", ["view-sort-ascending"]),
    Manage => ('\u{E178}', "Manage", ["preferences-system"]),
    AllApps => ('\u{E179}', "AllApps", ["view-grid", "view-list-icons"]),
    DisconnectDrive => ('\u{E17A}', "DisconnectDrive", ["drive-harddisk-disconnected"]),
    MapDrive => ('\u{E17B}', "MapDrive", ["folder-network"]),
    NewWindow => ('\u{E17C}', "NewWindow", ["window-new"]),
    OpenWith => ('\u{E17D}', "OpenWith", ["document-open-with"]),
    ContactPresence => ('\u{E181}', "ContactPresence", ["user-available"]),
    Priority => ('\u{E182}', "Priority", ["emblem-important"]),
    GoToToday => ('\u{E184}', "GoToToday", ["go-jump-today"]),
    Font => ('\u{E185}', "Font", ["font-x-generic"]),
    FontColor => ('\u{E186}', "FontColor", ["format-text-color"]),
    Contact2 => ('\u{E187}', "Contact2", ["x-office-contact"]),
    Folder => ('\u{E188}', "Folder", ["folder"]),
    Audio => ('\u{E189}', "Audio", ["audio-x-generic"]),
    Placeholder => ('\u{E18A}', "Placeholder", ["view-placeholder"]),
    View => ('\u{E18B}', "View", ["view-visible", "view-reveal"]),
    SetLockScreen => ('\u{E18C}', "SetLockScreen", ["system-lock-screen"]),
    SetTile => ('\u{E18D}', "SetTile", ["view-tile-set"]),
    ClosedCaption => ('\u{E190}', "ClosedCaption", ["media-view-subtitles"]),
    StopSlideShow => ('\u{E191}', "StopSlideShow", ["slideshow-stop"]),
    Permissions => ('\u{E192}', "Permissions", ["preferences-system-privacy"]),
    Highlight => ('\u{E193}', "Highlight", ["draw-highlight", "applications-graphics"]),
    DisableUpdates => ('\u{E194}', "DisableUpdates", ["system-software-update-disabled"]),
    UnFavorite => ('\u{E195}', "UnFavorite", ["non-starred"]),
    UnPin => ('\u{E196}', "UnPin", ["view-unpin"]),
    OpenLocal => ('\u{E197}', "OpenLocal", ["document-open"]),
    Mute => ('\u{E198}', "Mute", ["audio-volume-muted"]),
    Italic => ('\u{E199}', "Italic", ["format-text-italic"]),
    Underline => ('\u{E19A}', "Underline", ["format-text-underline"]),
    Bold => ('\u{E19B}', "Bold", ["format-text-bold"]),
    MoveToFolder => ('\u{E19C}', "MoveToFolder", ["edit-move"]),
    LikeDislike => ('\u{E19D}', "LikeDislike", ["thumbs-up-down"]),
    Dislike => ('\u{E19E}', "Dislike", ["thumb-down"]),
    Like => ('\u{E19F}', "Like", ["thumb-up"]),
    AlignRight => ('\u{E1A0}', "AlignRight", ["format-justify-right"]),
    AlignCenter => ('\u{E1A1}', "AlignCenter", ["format-justify-center"]),
    AlignLeft => ('\u{E1A2}', "AlignLeft", ["format-justify-left"]),
    Zoom => ('\u{E1A3}', "Zoom", ["zoom-fit-best", "zoom-in"]),
    ZoomOut => ('\u{E1A4}', "ZoomOut", ["zoom-out"]),
    OpenFile => ('\u{E1A5}', "OpenFile", ["document-open"]),
    OtherUser => ('\u{E1A6}', "OtherUser", ["system-switch-user"]),
    Admin => ('\u{E1A7}', "Admin", ["preferences-system-user-sudo", "dialog-password"]),
    Street => ('\u{E1C3}', "Street", ["map"]),
    Map => ('\u{E1C4}', "Map", ["map"]),
    ClearSelection => ('\u{E1C5}', "ClearSelection", ["edit-select-none"]),
    FontDecrease => ('\u{E1C6}', "FontDecrease", ["format-font-size-less"]),
    FontIncrease => ('\u{E1C7}', "FontIncrease", ["format-font-size-more"]),
    FontSize => ('\u{E1C8}', "FontSize", ["preferences-desktop-font"]),
    CellPhone => ('\u{E1C9}', "CellPhone", ["phone", "smartphone"]),
    ReShare => ('\u{E1CA}', "ReShare", ["mail-forward"]),
    Tag => ('\u{E1CB}', "Tag", ["tag"]),
    RepeatOne => ('\u{E1CC}', "RepeatOne", ["media-playlist-repeat-song"]),
    RepeatAll => ('\u{E1CD}', "RepeatAll", ["media-playlist-repeat"]),
    OutlineStar => ('\u{E1CE}', "OutlineStar", ["non-starred"]),
    SolidStar => ('\u{E1CF}', "SolidStar", ["starred"]),
    Calculator => ('\u{E1D0}', "Calculator", ["accessories-calculator"]),
    Directions => ('\u{E1D1}', "Directions", ["navigation-directions"]),
    Target => ('\u{E1D2}', "Target", ["crosshairs"]),
    Library => ('\u{E1D3}', "Library", ["folder-library"]),
    PhoneBook => ('\u{E1D4}', "PhoneBook", ["x-office-address-book"]),
    Memo => ('\u{E1D5}', "Memo", ["text-x-generic", "accessories-text-editor"]),
    Microphone => ('\u{E1D6}', "Microphone", ["audio-input-microphone"]),
    PostUpdate => ('\u{E1D7}', "PostUpdate", ["mail-send"]),
    BackToWindow => ('\u{E1D8}', "BackToWindow", ["view-restore"]),
    FullScreen => ('\u{E1D9}', "FullScreen", ["view-fullscreen"]),
    NewFolder => ('\u{E1DA}', "NewFolder", ["folder-new"]),
    CalendarReply => ('\u{E1DB}', "CalendarReply", ["calendar-reply"]),
    UnSyncFolder => ('\u{E1DD}', "UnSyncFolder", ["folder-sync-disabled"]),
    ReportHacked => ('\u{E1DE}', "ReportHacked", ["dialog-warning", "emblem-warning"]),
    SyncFolder => ('\u{E1DF}', "SyncFolder", ["folder-sync"]),
    BlockContact => ('\u{E1E0}', "BlockContact", ["contact-block"]),
    SwitchApps => ('\u{E1E1}', "SwitchApps", ["view-task"]),
    AddFriend => ('\u{E1E2}', "AddFriend", ["contact-new"]),
    TouchPointer => ('\u{E1E3}', "TouchPointer", ["input-mouse"]),
    GoToStart => ('\u{E1E4}', "GoToStart", ["go-first"]),
    ZeroBars => ('\u{E1E5}', "ZeroBars", ["network-wireless-signal-none"]),
    OneBar => ('\u{E1E6}', "OneBar", ["network-wireless-signal-weak"]),
    TwoBars => ('\u{E1E7}', "TwoBars", ["network-wireless-signal-ok"]),
    ThreeBars => ('\u{E1E8}', "ThreeBars", ["network-wireless-signal-good"]),
    FourBars => ('\u{E1E9}', "FourBars", ["network-wireless-signal-excellent"]),
    Scan => ('\u{E294}', "Scan", ["scanner", "document-scan"]),
    Preview => ('\u{E295}', "Preview", ["document-preview"]),
    GlobalNavigationButton => ('\u{E700}', "GlobalNavigationButton", ["open-menu"]),
    Share => ('\u{E72D}', "Share", ["document-share", "emblem-shared"]),
    Print => ('\u{E749}', "Print", ["document-print"]),
    XboxOneConsole => ('\u{E990}', "XboxOneConsole", ["video-game-console"]),
}

/// `SymbolIcon` —— 装饰性图标（对应 WinUI 2 `SymbolIcon`）。
///
/// `measure` 恒为 `size × size`；查不到图标时**尺寸照占**、不画（避免布局随图标主题抖动）。
/// `accessibility()` 返回 `None`：图形本身是装饰，语义由所在按钮的 label 给
/// （参 docs/GLYPH_ASSETS.md §Ⅱ 的 a11y 约定）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SymbolIcon {
    pub symbol: Symbol,
    /// 逻辑尺寸（默认 20，同 WinUI `SymbolIcon` 默认 `FontSize`）。
    pub size: f32,
    /// `None` = 主题 `on_surface`（深浅主题跟随）。
    pub color: Option<Brush>,
}

impl SymbolIcon {
    pub fn new(symbol: Symbol) -> Self {
        Self {
            symbol,
            size: SYMBOL_ICON_DEFAULT_SIZE,
            color: None,
        }
    }

    /// 链式改尺寸（逻辑像素，等于 WinUI 的 `FontSize`）。
    pub fn with_size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// 链式改染色（`Color` / `ThemeColor` 都可传入；`None` = 主题 `on_surface`）。
    pub fn with_color(mut self, color: impl Into<Brush>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// 固有尺寸：`size × size`（负值按 0 收）。
    pub fn measure(&self) -> Size {
        let side = self.size.max(0.0);
        Size::new(side, side)
    }
}

impl kanesumi_element::Widget for SymbolIcon {
    /// 图标在行里靠左、竖向居中（与 `MetroIconButton` 的默认摆放一致）。
    fn default_align(&self) -> (Align, Align) {
        (Align::Start, Align::Center)
    }

    fn measure(&mut self, _ctx: &mut kanesumi_element::MeasureCtx, _available: Size) -> Size {
        SymbolIcon::measure(self)
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        let color = self
            .color
            .unwrap_or(Brush::Theme(ThemeColor::OnSurface))
            .resolve(ctx.theme());
        // 矩形容器若把图标拉大，仍按声明的 size 居中画 —— `size` 是控件的契约，
        // 不能因为父容器 Stretch 就变成另一张图。
        let rect = ctx.rect();
        let side = self
            .size
            .max(0.0)
            .min(rect.size.width)
            .min(rect.size.height);
        let icon_rect = Rect::new(
            rect.origin.x + (rect.size.width - side) / 2.0,
            rect.origin.y + (rect.size.height - side) / 2.0,
            side,
            side,
        );
        if !draw_symbol(scene, self.symbol, icon_rect, color, self.size) {
            warn_missing_once(self.symbol);
        }
    }

    /// 装饰：不进无障碍树。
    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        None
    }
}

/// 画一个 `Symbol`：取缓存位图并按 `color` 染色；查不到 / 未开 feature 返回 false。
///
/// `size_pt` 是逻辑尺寸（查找主题目录与物理像素都从它算），`rect` 是绘制目标。
pub(crate) fn draw_symbol(
    scene: &mut Scene,
    symbol: Symbol,
    rect: Rect,
    color: Color,
    size_pt: f32,
) -> bool {
    if let Some(icon) = icon_for(symbol, size_pt, kanesumi_canvas::surface_scale()) {
        scene.image(&icon, rect, Some(color));
        return true;
    }
    false
}

/// 进程级图标来源偏好。默认宿主优先；Gallery 在启动时钉 `Bundled`。
///
/// 偏好位只区分「自带优先 / 宿主优先」；`NamedTheme` 的主题名另记在
/// [`PUSHED_BY_SOURCE`]，用于切回宿主时只撤销本路径推过的名字。
/// 用原子量而不是 `Mutex`：每帧每个 Symbol 都可能读一次，取值本身没有复合状态。
static ICON_SOURCE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
const SOURCE_HOST: u8 = 0;
const SOURCE_BUNDLE: u8 = 1;

/// `set_icon_source` 上次推给 `IconLookup` 的具名主题（只记本路径推过的）。
///
/// 切回宿主时只撤销自己推过的名字：外壳 / portal 推送的主题名不归本路径管，
/// 无条件 `set_theme(None)` 会把它一并清掉（2026-12-06 复核 rv-1）。
static PUSHED_BY_SOURCE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// `set_icon_source` 对 `IconLookup` 主题名的动作。
#[derive(Debug, Clone, PartialEq, Eq)]
enum ThemePush {
    /// 不动：保留外壳 / portal 推送的主题名。
    Keep,
    /// 撤销本路径推过的名字。
    Clear,
    /// 推送具名主题。
    Set(String),
}

/// 按来源与「本路径上次推的名字」决定主题动作。
///
/// 宿主 = 不指定主题，但只有本路径推过名字时才有东西可撤；本路径没推过就保持不动，
/// 否则会把外壳 / portal 推送的主题名一并清掉（2026-12-06 复核 rv-1）。
fn plan_theme_push(source: &IconSource, pushed_by_source: Option<&str>) -> ThemePush {
    match source {
        IconSource::NamedTheme(name) => ThemePush::Set((*name).to_string()),
        IconSource::HostTheme if pushed_by_source.is_some() => ThemePush::Clear,
        _ => ThemePush::Keep,
    }
}

/// 应用一次主题动作；返回主题身份是否真的变了（变了要作废 `Symbol` 位图缓存）。
///
/// `sink` 是平台查找层的入口：`theme-icons` 关时没有查找层，测试里用记录闭包
/// 核对「到底发了什么」。
fn apply_theme_push(
    last: &mut Option<String>,
    source: &IconSource,
    sink: impl FnOnce(Option<String>),
) -> bool {
    match plan_theme_push(source, last.as_deref()) {
        ThemePush::Keep => false,
        ThemePush::Clear => {
            *last = None;
            sink(None);
            true
        }
        ThemePush::Set(name) => {
            let changed = last.as_deref() != Some(name.as_str());
            *last = Some(name.clone());
            sink(Some(name));
            changed
        }
    }
}

/// 把主题名交给平台查找层（`theme-icons` 关时没有查找层，只做记账）。
fn push_icon_theme(name: Option<String>) {
    #[cfg(feature = "theme-icons")]
    kanesumi_platform::icons::IconLookup::set_theme(name);
    #[cfg(not(feature = "theme-icons"))]
    drop(name);
}

/// 设置图标来源偏好。`Bundled` = 自带图优先；其余 = 宿主主题优先。
///
/// 只影响后续查找。缓存键含来源偏好，所以切回宿主不会拿到旧的自带位图；
/// 主题名不进键，主题身份变了（宿主 ↔ 具名、具名 a ↔ b）在这里作废缓存。
pub fn set_icon_source(source: IconSource) {
    let value = match source {
        IconSource::Bundled => SOURCE_BUNDLE,
        _ => SOURCE_HOST,
    };
    ICON_SOURCE.store(value, std::sync::atomic::Ordering::Relaxed);
    // 具名主题仍交给 IconLookup 解析；偏好位只区分「自带优先」与「宿主优先」。
    let changed = {
        let mut last = PUSHED_BY_SOURCE.lock().unwrap_or_else(|e| e.into_inner());
        apply_theme_push(&mut last, &source, push_icon_theme)
    };
    if changed {
        clear_icon_cache();
    }
}

/// 当前图标来源偏好。`NamedTheme` 不由此处读回，统一返回 `HostTheme`（主题名见
/// [`PUSHED_BY_SOURCE`]）。
pub fn icon_source() -> IconSource {
    match ICON_SOURCE.load(std::sync::atomic::Ordering::Relaxed) {
        SOURCE_BUNDLE => IconSource::Bundled,
        _ => IconSource::HostTheme,
    }
}

fn bundle_is_preferred() -> bool {
    ICON_SOURCE.load(std::sync::atomic::Ordering::Relaxed) == SOURCE_BUNDLE
}

/// 按偏好顺序取第一个可用结果。拆出来是为了能用轻量哨兵测试顺序，
/// 不必为「到底来自哪张图」在像素上做文章。
fn pick_with_source<T>(
    prefer_bundle: bool,
    from_bundle: impl FnOnce() -> Option<T>,
    from_theme: impl FnOnce() -> Option<T>,
) -> Option<T> {
    if prefer_bundle {
        from_bundle().or_else(from_theme)
    } else {
        from_theme().or_else(from_bundle)
    }
}

/// （Symbol, 物理像素, 自带优先）→ 光栅位图。`None` 也缓存：查不到同样是稳定结果，
/// 不缓存会每帧重走一遍文件查找。
type IconCache = std::collections::HashMap<(Symbol, u32, bool), Option<Icon>>;

/// 进程级位图缓存。主题名不进键（见 [`clear_icon_cache`]）。
fn icon_cache() -> &'static std::sync::Mutex<IconCache> {
    static CACHE: std::sync::OnceLock<std::sync::Mutex<IconCache>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(IconCache::new()))
}

/// 主题身份变化后作废旧位图：缓存键只有「Symbol / 物理像素 / 是否自带优先」，
/// 不足以区分宿主主题、具名 a 与具名 b（2026-12-06 复核 rv-1）。
fn clear_icon_cache() {
    icon_cache().lock().expect("symbol icon cache").clear();
}

/// 图标查找诊断开关（`KANESUMI_ICON_TRACE=1`）。只报缓存 miss，命中不取时。
fn icon_trace_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("KANESUMI_ICON_TRACE").as_deref() == Ok("1"))
}

/// 诊断行时间戳（Unix 毫秒）：与 harness frames 日志的 `t=` 同源，便于把图标成本
/// 归到具体某一页的首帧（日志前缀只到秒，首帧间隔 300~400 ms 会串页）。
fn trace_now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
}

/// 按（Symbol, 物理像素, 来源偏好）缓存的光栅结果；查不到返回 None。
///
/// 缓存键含物理像素但不含逻辑 pt：同一张 32px 位图无论是 16pt@2× 还是 32pt@1× 都复用。
/// 来源偏好进键，运行时切 `Bundled` / 宿主不必清缓存；主题身份变化由
/// [`set_icon_source`] 清缓存。
/// 查找与光栅都在锁外完成（`IconLookup` 自己取锁，持锁递归会死锁）。
pub(crate) fn icon_for(symbol: Symbol, size_pt: f32, scale: f32) -> Option<Icon> {
    #[cfg(test)]
    if tests::forced_missing(symbol) {
        return None;
    }
    let size_pt = size_pt.max(1.0);
    let scale = scale.max(1.0);
    let px = (size_pt * scale).round().max(1.0) as u32;
    let prefer_bundle = bundle_is_preferred();
    let key = (symbol, px, prefer_bundle);
    let cache = icon_cache();
    if let Some(hit) = cache.lock().expect("symbol icon cache").get(&key) {
        return hit.clone();
    }
    let found = {
        let t0 = std::time::Instant::now();
        // 命中来源只用于诊断：`found.is_some()` 时 `source` 必是真正拿走结果的那一支
        //（`or_else` 只在上一支返回 `None` 时才试下一支）。
        let source = std::cell::Cell::new("bundle");
        let found = pick_with_source(
            prefer_bundle,
            || {
                source.set("bundle");
                icon_from_bundle(symbol, px)
            },
            || {
                source.set("theme");
                icon_from_theme(symbol, size_pt, scale, px)
            },
        );
        let source = source.get();
        // 诊断（`KANESUMI_ICON_TRACE=1`）：pf-4 定性时单枚图标 5~40 ms，必须分清是
        // 「自带表命中但光栅慢」还是「落到宿主主题逐候选名扫盘」——两者改法完全不同。
        // 本 crate 不引 `log`（只在 `eprintln!` 一侧做诊断），与 `warn_missing_once` 同款。
        if icon_trace_enabled() {
            eprintln!(
                "icon_trace t={} symbol={} px={px} prefer_bundle={} source={source} ok={} ms={:.2}",
                trace_now_ms(),
                symbol.name(),
                prefer_bundle,
                found.is_some(),
                t0.elapsed().as_secs_f32() * 1000.0,
            );
        }
        found
    };
    cache
        .lock()
        .expect("symbol icon cache")
        .insert(key, found.clone());
    found
}

/// 按候选名在当前 freedesktop 主题里查图。
#[cfg(feature = "theme-icons")]
fn icon_from_theme(symbol: Symbol, size_pt: f32, scale: f32, px: u32) -> Option<Icon> {
    symbol.freedesktop_names().iter().find_map(|name| {
        let file = kanesumi_platform::icons::IconLookup::find_ex(name, size_pt, scale, true)?;
        kanesumi_canvas::rasterize_image(&file.path, Some((px, px)))
    })
}

#[cfg(not(feature = "theme-icons"))]
fn icon_from_theme(_symbol: Symbol, _size_pt: f32, _scale: f32, _px: u32) -> Option<Icon> {
    None
}

/// 按候选顺序取自带图；没有自带图的名字跳过（可能落到后面的候选）。
fn icon_from_bundle(symbol: Symbol, px: u32) -> Option<Icon> {
    symbol
        .freedesktop_names()
        .iter()
        .find_map(|name| bundled_svg(name))
        .and_then(|svg| kanesumi_canvas::icon::rasterize_svg_bytes(svg, px))
}

/// 自带图：`Symbol` 的候选名在 ether-theme 里已有画稿的那些，逐字节副本。
///
/// 真源是 ether-theme `icons/ether/`（`tools/icons/set_*.py` 画、`build.py` 生成），
/// 由 `scripts/sync_symbol_icons.py` 按名字排序重写本表；覆盖清单见
/// `docs/elegance/symbol_coverage.tsv`。不在本仓直接改 SVG。
/// 宿主主题优先时它只是兜底（[`icon_for`]）；`IconSource::Bundled` 时它优先。
pub(crate) const BUNDLED: &[(&str, &[u8])] = &[
    ("accessories-calculator", include_bytes!("symbol_icons/accessories-calculator.svg")),
    ("applications-internet", include_bytes!("symbol_icons/applications-internet.svg")),
    ("audio-input-microphone", include_bytes!("symbol_icons/audio-input-microphone.svg")),
    ("audio-volume-high", include_bytes!("symbol_icons/audio-volume-high.svg")),
    ("audio-volume-muted", include_bytes!("symbol_icons/audio-volume-muted.svg")),
    ("audio-x-generic", include_bytes!("symbol_icons/audio-x-generic.svg")),
    ("avatar-default", include_bytes!("symbol_icons/avatar-default.svg")),
    ("calendar-reply", include_bytes!("symbol_icons/calendar-reply.svg")),
    ("call-start", include_bytes!("symbol_icons/call-start.svg")),
    ("call-stop", include_bytes!("symbol_icons/call-stop.svg")),
    ("camera-attach", include_bytes!("symbol_icons/camera-attach.svg")),
    ("camera-photo", include_bytes!("symbol_icons/camera-photo.svg")),
    ("camera-rotate", include_bytes!("symbol_icons/camera-rotate.svg")),
    ("camera-web", include_bytes!("symbol_icons/camera-web.svg")),
    ("chat-leave", include_bytes!("symbol_icons/chat-leave.svg")),
    ("contact-block", include_bytes!("symbol_icons/contact-block.svg")),
    ("contact-new", include_bytes!("symbol_icons/contact-new.svg")),
    ("crosshairs", include_bytes!("symbol_icons/crosshairs.svg")),
    ("dialog-ok", include_bytes!("symbol_icons/dialog-ok.svg")),
    ("dialog-warning", include_bytes!("symbol_icons/dialog-warning.svg")),
    ("display-rotate", include_bytes!("symbol_icons/display-rotate.svg")),
    ("document-edit", include_bytes!("symbol_icons/document-edit.svg")),
    ("document-encrypted", include_bytes!("symbol_icons/document-encrypted.svg")),
    ("document-import", include_bytes!("symbol_icons/document-import.svg")),
    ("document-open", include_bytes!("symbol_icons/document-open.svg")),
    ("document-open-with", include_bytes!("symbol_icons/document-open-with.svg")),
    ("document-preview", include_bytes!("symbol_icons/document-preview.svg")),
    ("document-print", include_bytes!("symbol_icons/document-print.svg")),
    ("document-save", include_bytes!("symbol_icons/document-save.svg")),
    ("document-send", include_bytes!("symbol_icons/document-send.svg")),
    ("document-share", include_bytes!("symbol_icons/document-share.svg")),
    ("document-upload", include_bytes!("symbol_icons/document-upload.svg")),
    ("draw-highlight", include_bytes!("symbol_icons/draw-highlight.svg")),
    ("drive-harddisk-disconnected", include_bytes!("symbol_icons/drive-harddisk-disconnected.svg")),
    ("edit-clear", include_bytes!("symbol_icons/edit-clear.svg")),
    ("edit-comment", include_bytes!("symbol_icons/edit-comment.svg")),
    ("edit-copy", include_bytes!("symbol_icons/edit-copy.svg")),
    ("edit-cut", include_bytes!("symbol_icons/edit-cut.svg")),
    ("edit-delete", include_bytes!("symbol_icons/edit-delete.svg")),
    ("edit-find", include_bytes!("symbol_icons/edit-find.svg")),
    ("edit-move", include_bytes!("symbol_icons/edit-move.svg")),
    ("edit-paste", include_bytes!("symbol_icons/edit-paste.svg")),
    ("edit-redo", include_bytes!("symbol_icons/edit-redo.svg")),
    ("edit-rename", include_bytes!("symbol_icons/edit-rename.svg")),
    ("edit-select-all", include_bytes!("symbol_icons/edit-select-all.svg")),
    ("edit-select-none", include_bytes!("symbol_icons/edit-select-none.svg")),
    ("edit-swap", include_bytes!("symbol_icons/edit-swap.svg")),
    ("edit-undo", include_bytes!("symbol_icons/edit-undo.svg")),
    ("emblem-important", include_bytes!("symbol_icons/emblem-important.svg")),
    ("face-smile", include_bytes!("symbol_icons/face-smile.svg")),
    ("flag", include_bytes!("symbol_icons/flag.svg")),
    ("folder", include_bytes!("symbol_icons/folder.svg")),
    ("folder-download", include_bytes!("symbol_icons/folder-download.svg")),
    ("folder-library", include_bytes!("symbol_icons/folder-library.svg")),
    ("folder-network", include_bytes!("symbol_icons/folder-network.svg")),
    ("folder-new", include_bytes!("symbol_icons/folder-new.svg")),
    ("folder-pictures", include_bytes!("symbol_icons/folder-pictures.svg")),
    ("folder-sync", include_bytes!("symbol_icons/folder-sync.svg")),
    ("folder-sync-disabled", include_bytes!("symbol_icons/folder-sync-disabled.svg")),
    ("font-x-generic", include_bytes!("symbol_icons/font-x-generic.svg")),
    ("format-font-size-less", include_bytes!("symbol_icons/format-font-size-less.svg")),
    ("format-font-size-more", include_bytes!("symbol_icons/format-font-size-more.svg")),
    ("format-justify-center", include_bytes!("symbol_icons/format-justify-center.svg")),
    ("format-justify-left", include_bytes!("symbol_icons/format-justify-left.svg")),
    ("format-justify-right", include_bytes!("symbol_icons/format-justify-right.svg")),
    ("format-text-bold", include_bytes!("symbol_icons/format-text-bold.svg")),
    ("format-text-color", include_bytes!("symbol_icons/format-text-color.svg")),
    ("format-text-italic", include_bytes!("symbol_icons/format-text-italic.svg")),
    ("format-text-symbol", include_bytes!("symbol_icons/format-text-symbol.svg")),
    ("format-text-underline", include_bytes!("symbol_icons/format-text-underline.svg")),
    ("go-first", include_bytes!("symbol_icons/go-first.svg")),
    ("go-home", include_bytes!("symbol_icons/go-home.svg")),
    ("go-jump-today", include_bytes!("symbol_icons/go-jump-today.svg")),
    ("go-next", include_bytes!("symbol_icons/go-next.svg")),
    ("go-previous", include_bytes!("symbol_icons/go-previous.svg")),
    ("go-up", include_bytes!("symbol_icons/go-up.svg")),
    ("help-about", include_bytes!("symbol_icons/help-about.svg")),
    ("image-crop", include_bytes!("symbol_icons/image-crop.svg")),
    ("input-keyboard", include_bytes!("symbol_icons/input-keyboard.svg")),
    ("input-mouse", include_bytes!("symbol_icons/input-mouse.svg")),
    ("input-remote", include_bytes!("symbol_icons/input-remote.svg")),
    ("insert-link", include_bytes!("symbol_icons/insert-link.svg")),
    ("list-add", include_bytes!("symbol_icons/list-add.svg")),
    ("list-remove", include_bytes!("symbol_icons/list-remove.svg")),
    ("mail-attachment", include_bytes!("symbol_icons/mail-attachment.svg")),
    ("mail-bcc-hide", include_bytes!("symbol_icons/mail-bcc-hide.svg")),
    ("mail-bcc-show", include_bytes!("symbol_icons/mail-bcc-show.svg")),
    ("mail-forward", include_bytes!("symbol_icons/mail-forward.svg")),
    ("mail-mark-read", include_bytes!("symbol_icons/mail-mark-read.svg")),
    ("mail-message", include_bytes!("symbol_icons/mail-message.svg")),
    ("mail-reply-all", include_bytes!("symbol_icons/mail-reply-all.svg")),
    ("mail-reply-sender", include_bytes!("symbol_icons/mail-reply-sender.svg")),
    ("mail-send", include_bytes!("symbol_icons/mail-send.svg")),
    ("mail-unread", include_bytes!("symbol_icons/mail-unread.svg")),
    ("map", include_bytes!("symbol_icons/map.svg")),
    ("mark-location", include_bytes!("symbol_icons/mark-location.svg")),
    ("media-playback-pause", include_bytes!("symbol_icons/media-playback-pause.svg")),
    ("media-playback-start", include_bytes!("symbol_icons/media-playback-start.svg")),
    ("media-playback-stop", include_bytes!("symbol_icons/media-playback-stop.svg")),
    ("media-playlist-repeat", include_bytes!("symbol_icons/media-playlist-repeat.svg")),
    ("media-playlist-repeat-song", include_bytes!("symbol_icons/media-playlist-repeat-song.svg")),
    ("media-playlist-shuffle", include_bytes!("symbol_icons/media-playlist-shuffle.svg")),
    ("media-skip-backward", include_bytes!("symbol_icons/media-skip-backward.svg")),
    ("media-skip-forward", include_bytes!("symbol_icons/media-skip-forward.svg")),
    ("media-view-subtitles", include_bytes!("symbol_icons/media-view-subtitles.svg")),
    ("navigation-directions", include_bytes!("symbol_icons/navigation-directions.svg")),
    ("network-wireless-signal-excellent", include_bytes!("symbol_icons/network-wireless-signal-excellent.svg")),
    ("network-wireless-signal-good", include_bytes!("symbol_icons/network-wireless-signal-good.svg")),
    ("network-wireless-signal-none", include_bytes!("symbol_icons/network-wireless-signal-none.svg")),
    ("network-wireless-signal-ok", include_bytes!("symbol_icons/network-wireless-signal-ok.svg")),
    ("network-wireless-signal-weak", include_bytes!("symbol_icons/network-wireless-signal-weak.svg")),
    ("non-starred", include_bytes!("symbol_icons/non-starred.svg")),
    ("object-rotate-right", include_bytes!("symbol_icons/object-rotate-right.svg")),
    ("open-menu", include_bytes!("symbol_icons/open-menu.svg")),
    ("phone", include_bytes!("symbol_icons/phone.svg")),
    ("preferences-desktop-font", include_bytes!("symbol_icons/preferences-desktop-font.svg")),
    ("preferences-system", include_bytes!("symbol_icons/preferences-system.svg")),
    ("preferences-system-privacy", include_bytes!("symbol_icons/preferences-system-privacy.svg")),
    ("preferences-system-time", include_bytes!("symbol_icons/preferences-system-time.svg")),
    ("preferences-system-user-sudo", include_bytes!("symbol_icons/preferences-system-user-sudo.svg")),
    ("scanner", include_bytes!("symbol_icons/scanner.svg")),
    ("shopping-bag", include_bytes!("symbol_icons/shopping-bag.svg")),
    ("slideshow-stop", include_bytes!("symbol_icons/slideshow-stop.svg")),
    ("starred", include_bytes!("symbol_icons/starred.svg")),
    ("system-lock-screen", include_bytes!("symbol_icons/system-lock-screen.svg")),
    ("system-software-update-disabled", include_bytes!("symbol_icons/system-software-update-disabled.svg")),
    ("system-switch-user", include_bytes!("symbol_icons/system-switch-user.svg")),
    ("system-users", include_bytes!("symbol_icons/system-users.svg")),
    ("tag", include_bytes!("symbol_icons/tag.svg")),
    ("text-x-generic", include_bytes!("symbol_icons/text-x-generic.svg")),
    ("thumb-down", include_bytes!("symbol_icons/thumb-down.svg")),
    ("thumb-up", include_bytes!("symbol_icons/thumb-up.svg")),
    ("thumbs-up-down", include_bytes!("symbol_icons/thumbs-up-down.svg")),
    ("tool-wrench", include_bytes!("symbol_icons/tool-wrench.svg")),
    ("user-available", include_bytes!("symbol_icons/user-available.svg")),
    ("user-bookmarks", include_bytes!("symbol_icons/user-bookmarks.svg")),
    ("video-game-console", include_bytes!("symbol_icons/video-game-console.svg")),
    ("video-x-generic", include_bytes!("symbol_icons/video-x-generic.svg")),
    ("view-calendar-day", include_bytes!("symbol_icons/view-calendar-day.svg")),
    ("view-calendar-week", include_bytes!("symbol_icons/view-calendar-week.svg")),
    ("view-dock-bottom", include_bytes!("symbol_icons/view-dock-bottom.svg")),
    ("view-filter", include_bytes!("symbol_icons/view-filter.svg")),
    ("view-fullscreen", include_bytes!("symbol_icons/view-fullscreen.svg")),
    ("view-grid", include_bytes!("symbol_icons/view-grid.svg")),
    ("view-left-close", include_bytes!("symbol_icons/view-left-close.svg")),
    ("view-left-new", include_bytes!("symbol_icons/view-left-new.svg")),
    ("view-list", include_bytes!("symbol_icons/view-list.svg")),
    ("view-list-bullet", include_bytes!("symbol_icons/view-list-bullet.svg")),
    ("view-more", include_bytes!("symbol_icons/view-more.svg")),
    ("view-pages-facing", include_bytes!("symbol_icons/view-pages-facing.svg")),
    ("view-pin", include_bytes!("symbol_icons/view-pin.svg")),
    ("view-placeholder", include_bytes!("symbol_icons/view-placeholder.svg")),
    ("view-presentation", include_bytes!("symbol_icons/view-presentation.svg")),
    ("view-refresh", include_bytes!("symbol_icons/view-refresh.svg")),
    ("view-restore", include_bytes!("symbol_icons/view-restore.svg")),
    ("view-right-new", include_bytes!("symbol_icons/view-right-new.svg")),
    ("view-sort-ascending", include_bytes!("symbol_icons/view-sort-ascending.svg")),
    ("view-task", include_bytes!("symbol_icons/view-task.svg")),
    ("view-tile-set", include_bytes!("symbol_icons/view-tile-set.svg")),
    ("view-unpin", include_bytes!("symbol_icons/view-unpin.svg")),
    ("view-visible", include_bytes!("symbol_icons/view-visible.svg")),
    ("window-close", include_bytes!("symbol_icons/window-close.svg")),
    ("window-new", include_bytes!("symbol_icons/window-new.svg")),
    ("x-office-address-book", include_bytes!("symbol_icons/x-office-address-book.svg")),
    ("x-office-calendar", include_bytes!("symbol_icons/x-office-calendar.svg")),
    ("x-office-contact", include_bytes!("symbol_icons/x-office-contact.svg")),
    ("x-office-document", include_bytes!("symbol_icons/x-office-document.svg")),
    ("zoom-fit-best", include_bytes!("symbol_icons/zoom-fit-best.svg")),
    ("zoom-in", include_bytes!("symbol_icons/zoom-in.svg")),
    ("zoom-out", include_bytes!("symbol_icons/zoom-out.svg")),
];

/// 按候选名取自带兜底图。
pub(crate) fn bundled_svg(name: &str) -> Option<&'static [u8]> {
    BUNDLED.iter().find(|(n, _)| *n == name).map(|(_, svg)| *svg)
}

/// 当前图标主题里有没有这个 Symbol 的图（量测用；不取像素）。
pub(crate) fn is_available(symbol: Symbol, size_pt: f32) -> bool {
    icon_for(symbol, size_pt, kanesumi_canvas::surface_scale()).is_some()
}

/// 每个 Symbol 首次查不到时打一行说明；后续静默（避免每帧刷屏）。
pub(crate) fn warn_missing_once(symbol: Symbol) {
    use std::collections::HashSet;
    use std::sync::{Mutex, OnceLock};

    static WARNED: OnceLock<Mutex<HashSet<Symbol>>> = OnceLock::new();
    let mut warned = WARNED
        .get_or_init(|| Mutex::new(HashSet::new()))
        .lock()
        .expect("symbol warn set");
    if !warned.insert(symbol) {
        return;
    }
    #[cfg(feature = "theme-icons")]
    eprintln!(
        "kanesumi-controls: Symbol::{} 在 freedesktop 图标主题与自带兜底图中都查不到，不绘制（尺寸照占）",
        symbol.name()
    );
    #[cfg(not(feature = "theme-icons"))]
    eprintln!(
        "kanesumi-controls: Symbol::{} 需要 theme-icons feature 才能取图标，不绘制（尺寸照占）",
        symbol.name()
    );
}

/// 测试字体（与 button.rs / icon_button.rs 同一套查找顺序）。
#[cfg(test)]
fn find_engine() -> Option<kanesumi_canvas::text::TextEngine> {
    if let Ok(p) = std::env::var("KANESUMI_TEST_FONT")
        && let Ok(e) = kanesumi_canvas::text::TextEngine::load(p)
    {
        return Some(e);
    }
    for p in [
        "C:/Windows/Fonts/segoeui.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        // 本班机器（Arch）没有 DejaVu；Noto Sans 是 fc-match sans 的默认结果。
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
    ] {
        if let Ok(e) = kanesumi_canvas::text::TextEngine::load(p) {
            return Some(e);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::sync::Mutex as StdMutex;

    /// 图标来源是进程级原子量（`ICON_SOURCE`），会改变同进程所有取图结果；
    /// 涉及它的用例共用这把锁串行，结束（含 panic）复位 `HostTheme`。
    /// 参 docs/elegance/tasks/de-ap2f-appearance-fix.md F6。
    static ICON_SOURCE_LOCK: StdMutex<()> = StdMutex::new(());

    fn serial_icon_source() -> std::sync::MutexGuard<'static, ()> {
        ICON_SOURCE_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// 用例结束复位为宿主主题：`Bundled` 会改变后续取图的优先序。
    struct IconSourceReset;

    impl Drop for IconSourceReset {
        fn drop(&mut self) {
            set_icon_source(IconSource::HostTheme);
        }
    }

    thread_local! {
        static FORCE_MISSING: std::cell::Cell<Option<Symbol>> = const { std::cell::Cell::new(None) };
    }

    /// 测试钩子：让某个 Symbol 在当前线程里「主题与自带图都查不到」。
    ///
    /// 自带兜底图补齐后 197 枚都有图，退化路径（用户主题缺图且无自带图）只能模拟；
    /// 退化测试原先依赖 XboxOneConsole 候选表为空，现改由本钩子提供同一前提。
    pub(super) fn forced_missing(symbol: Symbol) -> bool {
        FORCE_MISSING.with(|f| f.get()) == Some(symbol)
    }

    struct ForceMissing;

    impl ForceMissing {
        fn new(symbol: Symbol) -> Self {
            FORCE_MISSING.with(|f| f.set(Some(symbol)));
            ForceMissing
        }
    }

    impl Drop for ForceMissing {
        fn drop(&mut self) {
            FORCE_MISSING.with(|f| f.set(None));
        }
    }
    use kanesumi_core::typography::TextStyle;

    /// TSV 逐行比对：名字、码位、数量。改表不改枚举（或反之）必红。
    #[test]
    fn symbol_table_matches_winui() {
        const TSV: &str = include_str!("../../docs/elegance/winui_symbols.tsv");
        let rows: Vec<(&str, char)> = TSV
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
            .map(|l| {
                let (name, cp) = l.split_once('\t').expect("TSV 两列：名<TAB>U+XXXX");
                let hex = cp.trim().strip_prefix("U+").expect("码位形如 U+E100");
                let value = u32::from_str_radix(hex, 16).expect("码位是十六进制");
                (name.trim(), char::from_u32(value).expect("码位是合法 char"))
            })
            .collect();

        assert_eq!(rows.len(), 197, "WinUI Symbol 表应为 197 行");
        assert_eq!(Symbol::ALL.len(), 197, "Symbol::ALL 应为 197 项");
        for (symbol, (name, cp)) in Symbol::ALL.iter().zip(&rows) {
            assert_eq!(
                symbol.name(),
                *name,
                "第 {} 项名字与 TSV 不一致",
                symbol.mdl2() as u32
            );
            assert_eq!(
                symbol.mdl2(),
                *cp,
                "Symbol::{} 码位与 TSV 不一致",
                symbol.name()
            );
        }
    }

    #[test]
    fn symbol_icon_measures_size() {
        assert_eq!(
            SymbolIcon::new(Symbol::Play).measure(),
            Size::new(20.0, 20.0)
        );
        assert_eq!(
            SymbolIcon::new(Symbol::Play).with_size(32.0).measure(),
            Size::new(32.0, 32.0)
        );
        // 装饰控件不进无障碍树（参 docs/GLYPH_ASSETS.md §Ⅱ）。
        assert!(kanesumi_element::Widget::accessibility(&SymbolIcon::new(Symbol::Play)).is_none());
    }

    /// 按钮宽度：查得到 = 文字 + 14 + 8 + 原内边距；查不到 = 纯文字（不留空位）。
    #[test]
    fn button_with_symbol_measures_icon_plus_text() {
        let _serial = serial_icon_source();
        let Some(engine) = find_engine() else {
            eprintln!("skip: 本机无测试字体");
            return;
        };
        let style: TextStyle = kanesumi_core::MetroTheme::default().typography.body;
        let text = "全部播放";
        let plain = crate::button::MetroButton::new(text).measure(&engine, style);

        // 查不到（钩子模拟主题与自带图都没有），退化成纯文字。
        let _missing = ForceMissing::new(Symbol::XboxOneConsole);
        let degraded = crate::button::MetroButton::with_symbol(Symbol::XboxOneConsole, text)
            .measure(&engine, style);
        assert_eq!(degraded, plain, "无图标时不得留空位");

        let with_icon =
            crate::button::MetroButton::with_symbol(Symbol::Play, text).measure(&engine, style);
        #[cfg(feature = "theme-icons")]
        {
            if icon_theme_present() && is_available(Symbol::Play, 14.0) {
                assert!(
                    (with_icon.width - (plain.width + 22.0)).abs() < 0.01,
                    "有图标时应为 文字 + 14 + 8 + 内边距：plain={plain:?} with={with_icon:?}"
                );
                assert_eq!(with_icon.height, plain.height, "图标不改变按钮高度");
            } else {
                eprintln!("skip: 本机当前主题没有 Play，按退化宽度断言");
                assert_eq!(with_icon, plain);
            }
        }
        // 未开 theme-icons 时看不出宿主图，但 ic-1 已把 197 枚 Symbol 的内置图随包
        // 编入（BUNDLED），`Play` 一定查得到 —— 这里断言「有内置图就不退化」。
        // 旧断言「退化为纯文字」是 ic-1 之前的契约，留着会让本 crate 单独跑永远红。
        #[cfg(not(feature = "theme-icons"))]
        {
            assert!(
                with_icon.width > plain.width,
                "内置图存在时按钮应比纯文字宽：plain={plain:?} with={with_icon:?}"
            );
            assert_eq!(with_icon.height, plain.height, "图标不改变按钮高度");
        }
    }

    #[cfg(feature = "theme-icons")]
    fn icon_theme_present() -> bool {
        std::path::Path::new("/usr/share/icons/Adwaita").is_dir()
            || std::path::Path::new("/usr/share/icons/breeze").is_dir()
    }

    #[cfg(feature = "theme-icons")]
    fn collect_svg_names(dir: &std::path::Path, out: &mut std::collections::HashSet<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_svg_names(&path, out);
            } else if let Some(name) = path.file_name().and_then(|n| n.to_str())
                && name.ends_with(".svg")
            {
                out.insert(name.to_string());
            }
        }
    }

    /// 候选表里每个名字都必须在 Adwaita 或 breeze 里真实存在
    /// （`<名>.svg` 或 `<名>-symbolic.svg`，递归找）。
    #[cfg(feature = "theme-icons")]
    #[test]
    fn symbol_names_exist() {
        if !icon_theme_present() {
            eprintln!("skip: /usr/share/icons/Adwaita 与 /usr/share/icons/breeze 都不存在");
            return;
        }
        let mut files = std::collections::HashSet::new();
        for root in ["/usr/share/icons/Adwaita", "/usr/share/icons/breeze"] {
            collect_svg_names(std::path::Path::new(root), &mut files);
        }
        let missing: Vec<String> = Symbol::ALL
            .iter()
            .flat_map(|s| s.freedesktop_names().iter().map(move |n| (*s, *n)))
            .filter(|(_, name)| {
                !files.contains(&format!("{name}.svg"))
                    && !files.contains(&format!("{name}-symbolic.svg"))
                    && bundled_svg(name).is_none()
            })
            .map(|(s, name)| format!("{} -> {name}", s.name()))
            .collect();
        assert!(
            missing.is_empty(),
            "以下候选名在 Adwaita / breeze 与自带兜底图里都不存在（{} 条）：\n{}",
            missing.len(),
            missing.join("\n")
        );
    }

    /// 32 个核心图标必须能通过 `IconLookup`（当前系统主题）解析到文件。
    #[cfg(feature = "theme-icons")]
    #[test]
    fn core_symbols_resolve() {
        use kanesumi_platform::icons::IconLookup;
        if !icon_theme_present() {
            eprintln!("skip: /usr/share/icons/Adwaita 与 /usr/share/icons/breeze 都不存在");
            return;
        }
        let core = [
            Symbol::Play,
            Symbol::Pause,
            Symbol::Previous,
            Symbol::Next,
            Symbol::Volume,
            Symbol::Mute,
            Symbol::Shuffle,
            Symbol::RepeatAll,
            Symbol::Home,
            Symbol::Find,
            Symbol::Setting,
            Symbol::Contact,
            Symbol::Add,
            Symbol::Remove,
            Symbol::Delete,
            Symbol::Edit,
            Symbol::Save,
            Symbol::Refresh,
            Symbol::Back,
            Symbol::Forward,
            Symbol::More,
            Symbol::Favorite,
            Symbol::List,
            Symbol::Download,
            Symbol::Upload,
            Symbol::Share,
            Symbol::Cancel,
            Symbol::Accept,
            Symbol::GlobalNavigationButton,
            Symbol::FullScreen,
            Symbol::BackToWindow,
            Symbol::Library,
        ];
        let unresolved: Vec<&str> = core
            .iter()
            .filter(|s| {
                !s.freedesktop_names()
                    .iter()
                    .any(|name| IconLookup::find_ex(name, 20.0, 1.0, true).is_some())
            })
            .map(|s| s.name())
            .collect();
        assert!(
            unresolved.is_empty(),
            "以下核心 Symbol 在本机当前图标主题里查不到（候选见 freedesktop_names）：{unresolved:?}"
        );
    }

    /// 查得到时画 `Image` 且染色取主题 `on_surface`；查不到时尺寸照占、不画。
    #[cfg(feature = "theme-icons")]
    #[test]
    fn symbol_icon_paints_and_degrades() {
        let _serial = serial_icon_source();
        use kanesumi_canvas::SceneCommand;
        use kanesumi_element::testing::TestHarness;
        use kanesumi_element::{Align, LayoutProps};

        let mut h = TestHarness::new(200.0, 100.0);
        let found = h.tree.insert_with(
            h.root(),
            SymbolIcon::new(Symbol::Play),
            LayoutProps::default()
                .with_h_align(Align::Start)
                .with_v_align(Align::Start),
        );
        let _missing = ForceMissing::new(Symbol::XboxOneConsole);
        let missing = h.tree.insert_with(
            h.root(),
            SymbolIcon::new(Symbol::XboxOneConsole),
            LayoutProps::default()
                .with_h_align(Align::Start)
                .with_v_align(Align::Start),
        );
        h.frame();
        assert_eq!(h.rect(found).size, Size::new(20.0, 20.0));
        assert_eq!(
            h.rect(missing).size,
            Size::new(20.0, 20.0),
            "查不到也占尺寸"
        );

        if is_available(Symbol::Play, 20.0) {
            let tint = h.tree.painted(found).iter().find_map(|c| match c {
                SceneCommand::Image { tint, .. } => *tint,
                _ => None,
            });
            assert_eq!(
                tint,
                Some(h.tree.theme().colors.on_surface),
                "按主题 on_surface 染色"
            );
        } else {
            eprintln!("skip: Play 在本机当前主题不可用");
        }
        assert!(
            !h.tree
                .painted(missing)
                .iter()
                .any(|c| matches!(c, SceneCommand::Image { .. })),
            "查不到不得画占位图"
        );
    }

    /// MetroIconButton：染色取主题前景，深 / 浅主题下都正确且不同。
    #[cfg(feature = "theme-icons")]
    #[test]
    fn icon_button_symbol_tint_follows_theme() {
        let _serial = serial_icon_source();
        use kanesumi_canvas::SceneCommand;
        use kanesumi_core::{Accent, MetroTheme, Rect};

        if !icon_theme_present() || !is_available(Symbol::Play, kanesumi_core::sizes::ICON_16) {
            eprintln!("skip: 本机当前主题没有 Play");
            return;
        }
        let Some(engine) = find_engine() else {
            eprintln!("skip: 本机无测试字体");
            return;
        };
        let btn = crate::icon_button::MetroIconButton::with_symbol(Symbol::Play, "播放");
        assert!(btn.icon_bitmap.is_some(), "Symbol 图标应已光栅化为位图");

        let mut tints = Vec::new();
        for theme in [
            MetroTheme::dark(Accent::default()),
            MetroTheme::light(Accent::default()),
        ] {
            let mut scene = Scene::default();
            btn.render(&theme, &engine, Rect::new(0.0, 0.0, 68.0, 56.0), &mut scene);
            let tint = scene.commands.iter().find_map(|c| match c {
                SceneCommand::Image { tint, .. } => *tint,
                _ => None,
            });
            assert_eq!(
                tint,
                Some(theme.colors.on_surface),
                "染色应取主题前景"
            );
            tints.push(tint);
        }
        assert_ne!(tints[0], tints[1], "深 / 浅主题前景不同");
    }

    /// MetroButton：图标与文字竖向同中线，文字从图标右缘 + 8 开始。
    #[cfg(feature = "theme-icons")]
    #[test]
    fn button_with_symbol_centers_icon_and_text() {
        let _serial = serial_icon_source();
        use kanesumi_canvas::SceneCommand;
        use kanesumi_core::{Accent, MetroTheme, Rect};

        if !is_available(Symbol::Play, 14.0) {
            eprintln!("skip: 本机当前主题没有 Play");
            return;
        }
        let Some(engine) = find_engine() else {
            eprintln!("skip: 本机无测试字体");
            return;
        };
        let theme = MetroTheme::dark(Accent::default());
        let btn = crate::button::MetroButton::with_symbol(Symbol::Play, "全部播放");
        let mut scene = Scene::default();
        btn.render(
            &theme,
            &engine,
            Rect::new(0.0, 0.0, 200.0, 38.0),
            &mut scene,
        );

        let icon = scene
            .commands
            .iter()
            .find_map(|c| match c {
                SceneCommand::Image { rect, .. } => Some(*rect),
                _ => None,
            })
            .expect("应画图标");
        let text = scene
            .commands
            .iter()
            .find_map(|c| match c {
                SceneCommand::Text { rect, .. } => Some(*rect),
                _ => None,
            })
            .expect("应画文字");
        assert!(
            (icon.center().y - text.center().y).abs() < 0.01,
            "图标与文字同中线：icon={icon:?} text={text:?}"
        );
        assert!(
            (text.origin.x - (icon.right() + 8.0)).abs() < 0.01,
            "文字从图标右缘 + 8 开始：icon={icon:?} text={text:?}"
        );
        // 深色主题前景是纯白：渲染端只把 None 当原色，Some(纯白) 照常染白
        // （回归在 kanesumi-render `image_white_tint_recolors_dark_icon`）。
        let tint = scene
            .commands
            .iter()
            .find_map(|c| match c {
                SceneCommand::Image { tint, .. } => *tint,
                _ => None,
            })
            .expect("图标应带 tint");
        assert_eq!(tint, theme.colors.on_surface, "按主题前景染色");
    }

    /// 拉宽的「图标 + 文字」按钮：整组水平居中，不贴左（WinUI Button 内容默认居中）。
    #[cfg(feature = "theme-icons")]
    #[test]
    fn stretched_symbol_button_centers_group() {
        let _serial = serial_icon_source();
        use kanesumi_canvas::SceneCommand;
        use kanesumi_core::{Accent, MetroTheme, Rect};

        if !is_available(Symbol::Play, 14.0) {
            eprintln!("skip: 本机当前主题没有 Play");
            return;
        }
        let Some(engine) = find_engine() else {
            eprintln!("skip: 本机无测试字体");
            return;
        };
        let theme = MetroTheme::dark(Accent::default());
        let btn = crate::button::MetroButton::with_symbol(Symbol::Play, "全部播放");
        let body = theme.typography.body;
        let text_w = engine.measure_with_spacing_weighted("全部播放", body.size, body.letter_spacing_em, body.weight);
        let mut scene = Scene::default();
        btn.render(&theme, &engine, Rect::new(10.0, 0.0, 300.0, 32.0), &mut scene);
        let icon = scene
            .commands
            .iter()
            .find_map(|c| match c {
                SceneCommand::Image { rect, .. } => Some(*rect),
                _ => None,
            })
            .expect("应画图标");
        let group_center = icon.origin.x + (14.0 + 8.0 + text_w) / 2.0;
        assert!((group_center - 160.0).abs() < 0.01, "整组中心应在按钮中线：icon={icon:?}");
    }

    /// 197 枚候选名无空表；已有自带图的 Symbol 不依赖主题与 feature 也能光栅。
    #[test]
    fn every_symbol_has_a_design() {
        let empty: Vec<&str> = Symbol::ALL
            .iter()
            .filter(|s| s.freedesktop_names().is_empty())
            .map(|s| s.name())
            .collect();
        assert!(empty.is_empty(), "候选名为空：{empty:?}");
        let mut bundled_symbols = 0;
        for s in Symbol::ALL {
            if s.freedesktop_names().iter().any(|n| bundled_svg(n).is_some()) {
                bundled_symbols += 1;
                assert!(icon_from_bundle(*s, 32).is_some(), "{} 的自带图光栅失败", s.name());
            }
        }
        assert_eq!(
            bundled_symbols, 197,
            "197 个 Symbol 应全部有自带图；缺图先补 ether-theme 再跑同步脚本"
        );
    }

    /// 自带图每枚都有 Symbol 引用，且是 Ether 正典的 32 母版、2 单位描边单色图。
    #[test]
    fn bundled_icons_are_referenced_and_canonical() {
        assert!(!BUNDLED.is_empty(), "自带图不能是空表");
        for (name, svg) in BUNDLED {
            assert!(
                Symbol::ALL.iter().any(|s| s.freedesktop_names().contains(name)),
                "{name} 无 Symbol 引用"
            );
            let text = std::str::from_utf8(svg).expect("SVG 应为 UTF-8");
            assert!(
                text.contains(r#"viewBox="0 0 32 32""#) && text.contains(r#"stroke-width="2""#),
                "{name} 不是正典母版"
            );
        }
    }

    /// TSV 里每个标 ether 的 Symbol，自带表里都有命中名且能光栅。
    ///
    /// 不依赖宿主主题：直接查 [`BUNDLED`] / [`icon_from_bundle`]，并检查来源偏好能钉到
    /// `Bundled`。宿主上正好也有同名图不会让这条测试变绿或变红。
    #[test]
    fn bundled_covers_every_ether_drawn_symbol() {
        const COVERAGE: &str = include_str!("../../docs/elegance/symbol_coverage.tsv");
        let _serial = serial_icon_source();
        let _reset = IconSourceReset;
        set_icon_source(IconSource::Bundled);
        assert!(bundle_is_preferred(), "Bundled 应让自带图优先");

        let mut ether = 0;
        let mut missing = 0;
        for line in COVERAGE.lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let mut cols = line.split('\t');
            let winui = cols.next().expect("TSV 有 Symbol 列");
            let name = cols.next().expect("TSV 有 freedesktop 名列");
            let status = cols.next().expect("TSV 有状态列");
            let symbol = Symbol::ALL
                .iter()
                .find(|s| s.name() == winui)
                .unwrap_or_else(|| panic!("TSV 里的 {winui} 不是 Symbol"));
            match status {
                "ether" => {
                    ether += 1;
                    assert!(
                        symbol.freedesktop_names().contains(&name),
                        "{winui} 的 TSV 名字 {name} 不在候选表"
                    );
                    assert!(bundled_svg(name).is_some(), "{winui} 标 ether 但自带表无 {name}");
                    assert!(
                        icon_from_bundle(*symbol, 32).is_some(),
                        "{winui} 标 ether 但自带图光栅失败"
                    );
                }
                "missing" => missing += 1,
                other => panic!("未知 coverage 状态：{other}"),
            }
        }
        assert_eq!(ether + missing, 197, "覆盖清单应逐 Symbol 一行");
        assert!(ether >= 90, "ic-1a 同步后至少 90 个 ether，实际 {ether}");
    }

    /// 自带图与 ether-theme 真源逐字节一致；需显式给路径（`#[ignore]`）。
    ///
    /// 跑法：
    /// `KANESUMI_ETHER_THEME=~/projects/Arcturius/Ether/assets/ether-theme \
    ///  cargo test -p kanesumi-controls --features theme-icons --lib \
    ///  bundle_is_byte_identical_to_theme -- --ignored --test-threads=1`
    #[test]
    #[ignore = "需要 ether-theme 检出版本；用 KANESUMI_ETHER_THEME 指定"]
    fn bundle_is_byte_identical_to_theme() {
        use std::collections::HashMap;

        let root = std::env::var("KANESUMI_ETHER_THEME")
            .expect("设 KANESUMI_ETHER_THEME 指向 ether-theme 根");
        let icon_dir = std::path::Path::new(&root).join("icons").join("ether");
        let aliases_text = std::fs::read_to_string(icon_dir.join("ALIASES"))
            .expect("读 ether-theme icons/ether/ALIASES");
        let aliases: HashMap<&str, &str> = aliases_text
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.starts_with('#') && l.contains('='))
            .filter_map(|l| l.split_once('='))
            .map(|(a, b)| (a.trim(), b.trim()))
            .collect();

        for (name, svg) in BUNDLED {
            let mut canonical = *name;
            let mut seen = std::collections::HashSet::new();
            while let Some(next) = aliases.get(canonical) {
                assert!(seen.insert(canonical), "ALIASES 有环：{name}");
                canonical = *next;
            }
            let path = icon_dir.join(format!("{canonical}.svg"));
            let source = std::fs::read(&path)
                .unwrap_or_else(|e| panic!("读 {} 失败：{e}", path.display()));
            assert_eq!(*svg, source.as_slice(), "{name} 与真源 {canonical}.svg 不一致");
        }
    }

    /// 来源偏好切换 + 取图顺序：Bundled 先自带，宿主先主题。
    #[test]
    fn icon_source_switches_bundled_preference() {
        let _serial = serial_icon_source();
        let _reset = IconSourceReset;
        set_icon_source(IconSource::HostTheme);
        assert_eq!(icon_source(), IconSource::HostTheme);
        assert!(!bundle_is_preferred());

        set_icon_source(IconSource::Bundled);
        assert_eq!(icon_source(), IconSource::Bundled);
        assert!(bundle_is_preferred());

        set_icon_source(IconSource::NamedTheme("Adwaita"));
        assert_eq!(icon_source(), IconSource::HostTheme, "NamedTheme 仍由宿主解析");

        assert_eq!(
            pick_with_source(true, || Some("bundle"), || Some("theme")),
            Some("bundle")
        );
        assert_eq!(
            pick_with_source(false, || Some("bundle"), || Some("theme")),
            Some("theme")
        );
        assert_eq!(
            pick_with_source(true, || None, || Some("theme")),
            Some("theme"),
            "自带缺失时回落主题"
        );
    }

    /// 查不到时退回字体 glyph 路径（`icon` = MDL2 码位），位图为空。
    #[test]
    fn icon_button_symbol_falls_back_to_glyph() {
        let _serial = serial_icon_source();
        let _missing = ForceMissing::new(Symbol::XboxOneConsole);
        let btn = crate::icon_button::MetroIconButton::with_symbol(Symbol::XboxOneConsole, "主机");
        assert_eq!(btn.icon, Symbol::XboxOneConsole.mdl2().to_string());
        assert!(btn.icon_bitmap.is_none(), "无候选名时不得造位图");
    }

    /// 外壳 / portal 推送的主题名不归 `set_icon_source` 管：本路径没推过时切宿主不得清。
    #[test]
    fn host_switch_keeps_theme_pushed_by_others() {
        let mut last = None;
        let mut calls: Vec<Option<String>> = Vec::new();
        let changed = apply_theme_push(&mut last, &IconSource::HostTheme, |n| calls.push(n));
        assert!(!changed);
        assert!(
            calls.is_empty(),
            "切回宿主清掉了外壳 / portal 推送的主题名：{calls:?}"
        );
        assert_eq!(last, None);

        // 本路径推过的名字：切回宿主时才撤销。
        assert!(apply_theme_push(
            &mut last,
            &IconSource::NamedTheme("Adwaita"),
            |n| calls.push(n)
        ));
        assert_eq!(last.as_deref(), Some("Adwaita"));
        assert!(apply_theme_push(&mut last, &IconSource::HostTheme, |n| {
            calls.push(n)
        }));
        assert_eq!(calls, vec![Some("Adwaita".to_string()), None]);
        assert_eq!(last, None);
    }

    /// `set_icon_source` 只记住自己推过的具名主题，切回宿主后清空。
    #[test]
    fn set_icon_source_remembers_only_its_own_named_theme() {
        let _serial = serial_icon_source();
        let _reset = IconSourceReset;
        *PUSHED_BY_SOURCE.lock().unwrap_or_else(|e| e.into_inner()) = None;
        set_icon_source(IconSource::Bundled);
        assert_eq!(
            *PUSHED_BY_SOURCE.lock().unwrap_or_else(|e| e.into_inner()),
            None,
            "Bundled 不该动主题名"
        );
        set_icon_source(IconSource::NamedTheme("Adwaita"));
        assert_eq!(
            PUSHED_BY_SOURCE
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .as_deref(),
            Some("Adwaita")
        );
        set_icon_source(IconSource::HostTheme);
        assert_eq!(
            *PUSHED_BY_SOURCE.lock().unwrap_or_else(|e| e.into_inner()),
            None,
            "切回宿主后本路径推过的名字应撤销"
        );
    }

    /// 具名主题 a → b 不得复用 a 的位图：缓存键不含主题身份，换主题必须作废。
    #[test]
    fn named_theme_switch_does_not_reuse_cached_bitmap() {
        let _serial = serial_icon_source();
        let _reset = IconSourceReset;

        set_icon_source(IconSource::NamedTheme("Adwaita"));
        let a = icon_for(Symbol::Play, 20.0, 1.0).expect("Play 有自带图");
        set_icon_source(IconSource::NamedTheme("Breeze"));
        let b = icon_for(Symbol::Play, 20.0, 1.0).expect("Play 有自带图");
        assert!(
            !std::sync::Arc::ptr_eq(&a.rgba, &b.rgba),
            "换主题后命中了上一个主题的位图"
        );
    }
}

