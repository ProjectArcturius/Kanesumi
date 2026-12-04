// GalleryApp —— 三层测试阶梯的 daily driver（参 Ether-main PLAN.md §4.4）。
//
// 实现 `App` trait：状态驱动渲染 + 输入路由（参 HANDOVER §2 输入层）。
// 事件路由：顶层弹层优先（Dialog/DropdownMenu/SelectorFlyout）→ 常规控件。
// 控件状态切换：set_state / set_checked / hovered / show / hide / toggle。
//
// 旧应用模型（`App`）自 K4 起标记弃用（参 docs/PIPELINE_PLAN.md §Ⅳ-K4）：Gallery 是控件
// 展示台，迁移是另一件事 —— 本文件整体豁免弃用告警（内部大量 `App::*` 调用点），
// **Gallery 暂留旧模型，迁移另立任务**。
#![allow(deprecated)]

use kanesumi_canvas::icon::Icon;
use kanesumi_canvas::layout::{CrossAlign, LaidTree, LayoutLeaf, LayoutNode, layout};
use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign, TextOverflow, TextRun};
use kanesumi_controls::{
    CommandBarAction, ControlState, MenuItem, MetroAutoSuggestBox, MetroButton, MetroCheckBox,
    MetroCommandBarFlyout, MetroDialog, MetroDropdownMenu, MetroIconButton, MetroList,
    MetroNumberBox, MetroPasswordBox, MetroProgressBar, MetroProgressRing, MetroRepeater,
    ListRowMeta, MetroScrollView, MetroSelectorFlyout, MetroSlider, MetroSplitView, MetroStatusBar,
    MetroSwitch, MetroTab, MetroTabRow, StatusItem, TabIndicator,
    MetroSelectableText, MetroTextBox, MetroTextEditor, MetroTile, TextInputKey, TileSize,
};
use kanesumi_core::{
    AppearanceId, AppearancePack, Color, IconSource, MetroTheme, Point, Rect, Size, TextStyle,
};
use kanesumi_harness::{CursorKind, WindowState, WindowStateRequest, 
    App, AppConfig, AppMenuHandle, EtherRole, InputEvent, PointerButton, ScrollInput,
};
use kanesumi_structure::TileWall;

use crate::gallery_acrylic::GalleryAcrylic;
use crate::pages::{GalleryPage, page_tree, palette};

#[path = "gallery_shell.rs"]
mod gallery_shell;

use gallery_shell::{Destination, GalleryShell, NavHover};

/// 一组矩形的最小包围盒（分组卡片用）。空组返回 `None`。
fn union_rects(rects: &[Rect]) -> Option<Rect> {
    let mut it = rects.iter().filter(|r| !r.is_empty());
    let first = *it.next()?;
    let (mut x0, mut y0) = (first.origin.x, first.origin.y);
    let (mut x1, mut y1) = (first.right(), first.bottom());
    for r in it {
        x0 = x0.min(r.origin.x);
        y0 = y0.min(r.origin.y);
        x1 = x1.max(r.right());
        y1 = y1.max(r.bottom());
    }
    Some(Rect::new(x0, y0, x1 - x0, y1 - y0))
}

// ── Tiles 页常量（TILES_DESIGN §2/§3） ───────────────────────────────────

/// 磁贴单元边长。
const TILE_CELL: f32 = 64.0;
/// 磁贴单元间隔。
const TILE_GAP: f32 = 8.0;
/// 磁贴墙每页列数。
const TILE_COLS: usize = 8;

// ── 全局应用菜单（AppMenu 演示）菜单项 id ─────────────────────────────────
// 段号 × 100 + 项序，稳定且全局唯一（命令路由 / 勾选定位）。参 harness appmenu。

const MENU_FILE: i32 = 100;
const MENU_FILE_ABOUT: i32 = 101;
const MENU_FILE_SEP: i32 = 102;
const MENU_FILE_QUIT: i32 = 103;
const MENU_VIEW: i32 = 200;
const MENU_VIEW_DEMO: i32 = 201;
const MENU_HELP: i32 = 300;
const MENU_HELP_DOCS: i32 = 301;

/// 磁贴墙页数上限。
const TILE_MAX_PAGE: usize = 1;

/// 演示磁贴（三档尺寸 + Live 内容，TILES_DESIGN §4）。
/// 多行编辑演示初值：显式换行 + 一条超宽行（验证软换行）。
fn demo_editor() -> MetroTextEditor {
    let long = "超长行：".to_string() + &"自动换行与光标定位 ".repeat(14);
    MetroTextEditor::new().with_text(format!(
        "第一行：Kanesumi 多行编辑。\n第二行会自动换行，长文本超过宽度时折到下一行；\n上下键按视觉行移动，Home / End 到行首行尾，回车插入换行。\n{long}"
    ))
}

fn demo_tiles() -> Vec<MetroTile> {
    use kanesumi_controls::TileLive;
    let share = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icons/share.svg");
    let mut tiles = vec![
        MetroTile::new("音乐", TileSize::Mini, Color::from_hex(0x4C_A0_5E)),
        MetroTile::new("日历", TileSize::Mini, Color::from_hex(0xD2_A1_3B)),
        MetroTile::new("邮件", TileSize::Standard, Color::from_hex(0xC8_42_3B)),
        MetroTile::new("相册", TileSize::Large, Color::from_hex(0x3B_8F_C8)),
        MetroTile::new("笔记", TileSize::Mini, Color::from_hex(0x7A_4C_A8)),
        MetroTile::new("天气", TileSize::Standard, Color::from_hex(0x3B_A8_A8)),
        MetroTile::new("时钟", TileSize::Mini, Color::from_hex(0x6E_7A_8A)),
        MetroTile::new("设置", TileSize::Mini, Color::from_hex(0x3A_4A_6B)),
    ];
    tiles[0].live = TileLive::Badge(3);
    tiles[2].live = TileLive::Preview("季度账单已生成".into());
    tiles[2].icon = Icon::load_svg(share, 40);
    tiles[3].live = TileLive::Lines(vec![
        "海边黄昏".into(),
        "城市夜景".into(),
        "周末野餐".into(),
    ]);
    tiles[3].icon = Icon::load_svg(share, 48);
    tiles[5].live = TileLive::Preview("多云 24°".into());
    tiles
}

/// 磁贴布局槽位：(page, row, col)，与 `demo_tiles()` 索引一一对应。
/// 页 0 展示三档 + 填充；页 1 演示翻页。
fn demo_tile_slots() -> Vec<(usize, usize, usize)> {
    vec![
        (0, 0, 0), // 音乐 Mini
        (0, 1, 0), // 日历 Mini
        (0, 0, 1), // 邮件 Standard（2×2 → 行 0-1 列 1-2）
        (0, 0, 3), // 相册 Large（4×2 → 行 0-1 列 3-6）
        (0, 1, 7), // 笔记 Mini
        (1, 0, 0), // 天气 Standard
        (1, 0, 2), // 时钟 Mini
        (1, 1, 2), // 设置 Mini
    ]
}

/// `GalleryPage` → `page_tree()` 索引。用于 nav.select 同步。
fn page_index(p: GalleryPage) -> usize {
    page_tree().iter().position(|&x| x == p).unwrap_or(0)
}

/// 索引 → `GalleryPage`。用于 nav 点击 → page 切换。
fn page_from_index(i: usize) -> GalleryPage {
    page_tree()[i.min(page_tree().len() - 1)]
}

/// 交互目标 —— 常规控件命中标识。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Target {
    /// 抬起和按下必须位于同一入口，避免横跨侧栏与目录时误触发。
    Nav(Destination),
    Catalog(Destination),
    /// 侧栏底部设置行（当前动作：切换深浅主题）。
    Theme,
    Button,
    Accent,
    Icon,
    Switch,
    Tabs,
    List,
    Dropdown,
    Selector,
    // ── Input 页 ──
    TextBox,
    PasswordBox,
    CheckBox,
    NumberUp,
    NumberDown,
    AutoSuggest,
    /// Slider（连续数值，参 CONTROL_SPEC §43）。
    Slider,
    /// CommandBarFlyout 命令按钮（命中时按按钮映射动作）。
    CommandBar,
    /// 虚拟化长列表（MetroRepeater 引擎演示）。
    VirtualList,
}

/// 聚焦的输入控件（键盘路由）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FocusedInput {
    None,
    TextBox,
    Password,
    Number,
    AutoSuggest,
}

/// 控件槽位身份（引擎叶子）。布局矩形由引擎 LaidTree 产出，本枚举是渲染/命中共用索引。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slot {
    Button,
    Accent,
    Icon,
    Switch,
    Tabs,
    List,
    Dropdown,
    Selector,
    TextBox,
    Password,
    CheckBox,
    Number,
    Suggest,
    Slider,
    VirtualList,
}

/// 引擎叶子：槽位 + 预量测尺寸（`LayoutLeaf::measure` 直接返回）。
/// `render` 为空操作 —— 控件实际绘制由 Gallery 按槽位分派（控件带状态）。
#[derive(Debug, Clone, PartialEq)]
struct SizedSlot {
    slot: Slot,
    size: Size,
}

impl LayoutLeaf for SizedSlot {
    fn measure(&self, _engine: &TextEngine, _available: Size) -> Size {
        self.size
    }
    fn render(&self, _theme: &MetroTheme, _engine: &TextEngine, _rect: Rect, _scene: &mut Scene) {
        // Gallery 自行渲染控件（带状态），这里不产生命令。
    }
}

/// Gallery 应用状态。
pub struct GalleryApp {
    theme: MetroTheme,
    /// 结构外观包（docs/APPEARANCE.md）。Gallery 默认钉 Win10；截图 / CI 可显式换包。
    appearance: AppearancePack,
    engine: TextEngine,
    config: AppConfig,
    /// 应用设置存档（tp-b8 演示：记住窗口宽高与主题选择）。`None` = 打开失败，降级为
    /// 不持久化（diagnostic 已由 platform 侧写一次）。
    settings: Option<kanesumi_platform::settings_store::SettingsStore>,
    /// 已持久化的视口尺寸（变化才写，避免每帧 set）。
    persisted_size: Option<Size>,
    /// 当前视口尺寸（render 每帧以实际 `size` 更新）。布局矩形一律以此为根约束，
    /// 不再读固定 `config.width/height` —— resize 后内容/命中/弹层自动跟随
    /// （参 canvas/layout.rs「布局 = 约束的函数」）。
    viewport: Size,

    /// 当前页（UWP NavigationView 选中项的等价）。
    page: GalleryPage,
    nav: MetroTabRow,
    catalog_open: bool,
    nav_scroll: f32,
    body_scroll: f32,
    gallery_acrylic: GalleryAcrylic,

    // 控件
    button: MetroButton,
    accent: MetroButton,
    icon: MetroIconButton,
    switch: MetroSwitch,
    bar: MetroProgressBar,
    ring: MetroProgressRing,
    tabs: MetroTabRow,
    list: MetroList,
    /// Structure 页的两栏演示（可拖拽分隔条）。
    split: MetroSplitView,
    /// Structure 页底部状态条。
    status: MetroStatusBar,
    dropdown: MetroDropdownMenu,
    selector: MetroSelectorFlyout,
    dialog: MetroDialog,

    // ── Input 页控件 ──
    /// 文本输入框。
    textbox: MetroTextBox,
    /// 密码框。
    password: MetroPasswordBox,
    /// 复选框（三态）。
    checkbox: MetroCheckBox,
    /// 数字输入框。
    number: MetroNumberBox,
    /// 自动建议框。
    suggest: MetroAutoSuggestBox,
    /// 滑杆（音量演示，参 CONTROL_SPEC §43）。
    slider: MetroSlider,
    /// Slider 最近值回显。
    slider_value: String,
    /// 选中文本浮出命令条（TextBox 内选中时显示）。
    command_bar: MetroCommandBarFlyout,
    /// 命令条是否打开（供命中路由）。
    command_bar_open: bool,
    /// CommandBar 最近动作（演示文本操作）。
    command_result: Option<String>,

    // ── 长列表虚拟化演示（MetroRepeater + MetroScrollView，参 CONTROL_SPEC §41/§42） ──
    /// 虚拟化长列表滚动容器。
    virtual_list: MetroScrollView,
    /// 虚拟化列表选中项。
    virtual_selected: Option<usize>,

    // ── 按需重绘（S3：needs_redraw 默认 false，App 自报脏） ──
    /// App 脏标记：update/handle_input 置位，`render()` 末尾清除（与 commit 一一对应）。
    dirty: bool,
    /// 动画驱动截止时刻：交互后一段时间内强制逐帧渲染（开关/滑行/弹出等
    /// 0.25~0.38s 动画），到期自动停（配合门控后静止零提交）。
    animate_until: Option<std::time::Instant>,
    /// 外壳注入的真实经过时间（`App::advance_clock`，未限幅）—— 动画按真实时钟推进，
    /// 掉帧不拉长总时长。测试直接调 `update(dt)` 时为 `None`，回退用传入 dt。
    anim_dt: Option<f64>,

    /// 系统剪贴板最近文本（外壳 selection 事件异步送来）。
    system_clipboard: Option<String>,
    /// 待写入系统剪贴板的文本（外壳下一帧取走）。
    pending_copy: Option<String>,
    /// 最近一次主选区文本（外壳异步送来；中键粘贴用）。
    system_primary: Option<String>,
    /// 待写入主选区的文本（外壳下一帧取走）。
    pending_primary: Option<String>,
    /// 拖出：按下点与候选文本（移动超过阈值才启动）。
    drag_arm: Option<(Point, String)>,
    /// 待外壳取走的拖出请求。
    pending_drag: Option<kanesumi_harness::element::DragStart>,
    /// 本次拖入的最终动作（Ask 协商后随 Drop 到达，tp-b2b）。
    dnd_action: Option<kanesumi_harness::element::DndActions>,

    // 输入状态
    hovered: Option<Target>,
    pressed: Option<Target>,
    /// 最近一次指针位置（滚轮路由需要，因为 Scroll 不带坐标）。
    pointer: Point,
    /// App 内局部剪贴板（演示 Ctrl+C/V；跨应用剪贴板待 harness data_device）。
    clipboard: String,
    /// 最近一次对话框按钮动作（Primary/Secondary/Close），供应用响应。
    dialog_result: Option<kanesumi_controls::DialogButton>,

    // ── Tiles 页（MetroTile + TileWall 演示） ──
    /// 磁贴集合（TILES_DESIGN 三档尺寸 + Live 内容）。
    tiles: Vec<MetroTile>,
    /// 磁贴布局槽位：(page, row, col)，与 `tiles` 索引一一对应。
    tile_slots: Vec<(usize, usize, usize)>,
    /// 当前磁贴页（0 起）。
    tile_page: usize,
    /// 上一帧当前页磁贴矩形（输入路由用）。
    tile_rects: Vec<Rect>,
    /// 磁贴 hover / pressed 索引。
    tile_hovered: Option<usize>,
    tile_pressed: Option<usize>,
    /// 页导航按钮 pressed（None=无，Some(true)=上一页，Some(false)=下一页）。
    tile_nav_pressed: Option<bool>,

    // 声明式 footer（view! + render_decl 驱动的真实 UI 区域，参 decl.rs）
    /// 声明式按钮点击计数（演示 DSL 驱动状态）。
    decl_count: u32,
    /// 上一帧声明式命中表（输入路由用）。
    decl_hits: Vec<kanesumi_controls::DeclHit>,
    /// 声明式 footer 区域。
    decl_rect: Rect,
    /// retained 渲染器（增量：只重建变化元素命令，PLAN §4.1 不变量 1）。
    decl_retained: kanesumi_controls::RetainedScene,

    // ── 全局应用菜单（AppMenu 演示，参 harness appmenu 模块） ──
    /// 运行时菜单句柄（外壳安装后注入；用于更新勾选状态）。
    appmenu: Option<AppMenuHandle>,
    /// 演示勾选状态（View → 显示全局菜单演示）。初始开启。
    appmenu_checked: bool,

    // ── 右键菜单（ContextMenu 演示，参 CONTEXT_MENU_SPEC §Ⅵ） ──
    // 路由已由 harness 接管（context_menu / on_context_command 钩子）；本 App 不再持状态机。
    /// 最近一次右键命令结果回显（演示 on_context_command 回调）。
    ctx_result: Option<String>,

    // ── 窗口状态（M2 / tp-a3）──
    /// 当前请求（None = 不请求）。点击按钮后更新，外壳去重下发。
    window_request: Option<WindowStateRequest>,
    /// 合成器回报的窗口状态（状态读数与按钮文案用）。
    window_state: WindowState,
    /// 单向最小化请求。
    window_minimize: bool,

    // ── 多行编辑（M3）──
    /// 多行文本编辑框（Editor 页）。
    editor: MetroTextEditor,
    /// 只读可选文字（Editor 页下半）。
    selectable: MetroSelectableText,
}

impl GalleryApp {
    /// 从字体路径构造。字体与外壳同源（App::font_path + 外壳 TextEngine）。
    pub fn new(font_path: impl AsRef<std::path::Path>) -> Self {
        let engine = TextEngine::load(font_path).expect("Gallery 字体加载失败");
        let mut app = Self::with_engine_and_appearance(engine, Self::appearance_from_env());
        let initial = std::env::var("KANESUMI_GALLERY_PAGE").unwrap_or_default();
        if initial.trim().is_empty() || initial.eq_ignore_ascii_case("home") {
            app.show_catalog();
        }
        app
    }

    /// 直接注入 TextEngine（外壳已加载同源字体）。
    /// 指定主题构造（`"light"` / 其它=暗色），不读 `KANESUMI_GALLERY_THEME` 之外的环境。
    /// 离屏快照按主题批量出图用；构造后直属覆盖主题，不再碰设置存档。
    pub fn with_theme(engine: TextEngine, theme: &str) -> Self {
        let mut app = Self::with_engine(engine);
        app.theme = Self::styled_theme(app.appearance, Self::resolve_theme(theme));
        app
    }

    /// 主题名（`light` / 其它=暗色）→ 具体主题；圆角由外观包或实拍开关决定。
    fn resolve_theme(theme: &str) -> MetroTheme {
        match theme {
            "light" => MetroTheme::ether_light(),
            _ => MetroTheme::ether_dark(),
        }
    }

    /// 外观包 + 实拍圆角覆盖。`KANESUMI_GALLERY_RADIUS` 存在时优先（逻辑 px），
    /// 否则消费 `AppearancePack::control_radius_px`。参 docs/APPEARANCE.md §四。
    fn styled_theme(appearance: AppearancePack, base: MetroTheme) -> MetroTheme {
        match std::env::var("KANESUMI_GALLERY_RADIUS")
            .ok()
            .and_then(|s| s.trim().parse::<u16>().ok())
        {
            Some(radius) => base.with_corner_radius(radius),
            None => appearance.apply(base),
        }
    }

    /// 切到指定页（同步顶部导航选中态）。宿主 / 离屏快照用。
    pub fn set_page(&mut self, page: GalleryPage) {
        self.page = page;
        self.catalog_open = false;
        self.nav.select(page_index(page));
        self.reset_page_view();
    }

    /// 打开 Gallery 首启总览。
    pub fn show_catalog(&mut self) {
        self.catalog_open = true;
        self.reset_page_view();
    }

    fn open_destination(&mut self, destination: Destination) {
        match destination {
            Destination::Overview => self.show_catalog(),
            Destination::Page(index) => self.set_page(page_from_index(index)),
        }
        let shell = self.shell();
        self.nav_scroll = shell.reveal_destination(destination, self.nav_scroll);
    }

    fn reset_page_view(&mut self) {
        self.body_scroll = 0.0;
        self.dropdown.close();
        self.selector.close();
        self.textbox.blur();
        self.password.blur();
        self.number.blur();
        self.suggest.blur();
        self.editor.focused = false;
        self.selectable.focused = false;
        self.editor.pointer_up();
        self.selectable.pointer_up();
        self.split.dragging = false;
        self.command_bar.close();
        self.command_bar_open = false;
        self.dirty = true;
    }

    /// 深浅主题切换 —— 侧栏设置行与旧 footer 按钮共用同一条路径。
    fn toggle_theme(&mut self) {
        let name = if self.theme == MetroTheme::ether_light() { "dark" } else { "light" };
        let base = if name == "light" {
            MetroTheme::ether_light()
        } else {
            MetroTheme::ether_dark()
        };
        self.theme = Self::styled_theme(self.appearance, base);
        if let Some(s) = &self.settings {
            s.set_string("appearance.theme", name);
        }
        self.dirty = true;
    }

    pub fn with_engine(engine: TextEngine) -> Self {
        Self::with_engine_and_appearance(engine, AppearancePack::win10())
    }

    /// 外观包：`KANESUMI_APPEARANCE` 优先；缺省 / 未知回落 Win10。参 docs/APPEARANCE.md §三。
    fn appearance_from_env() -> AppearancePack {
        Self::resolve_appearance(
            std::env::var(kanesumi_platform::appearance::ENV_APPEARANCE)
                .ok()
                .as_deref(),
        )
    }

    fn resolve_appearance(raw: Option<&str>) -> AppearancePack {
        raw.and_then(AppearanceId::parse)
            .map(AppearancePack::for_id)
            .unwrap_or_else(AppearancePack::win10)
    }

    /// 指定结构外观包的构造器。Gallery 默认 Win10；截图 / CI 可显式换包并写进旁注。
    pub fn with_engine_and_appearance(engine: TextEngine, mut appearance: AppearancePack) -> Self {
        // 截图专项：`KANESUMI_GALLERY_ICON_SOURCE=bundled` 走自带字形，缺名仍回落宿主。
        if std::env::var("KANESUMI_GALLERY_ICON_SOURCE")
            .map(|v| v.eq_ignore_ascii_case("bundled"))
            .unwrap_or(false)
        {
            appearance.icon_source = IconSource::Bundled;
        }
        kanesumi_controls::set_icon_source(appearance.icon_source);
        // tp-b8 演示：记住窗口宽高与主题选择。打开失败 → 不持久化（降级不致命）。
        let settings = match kanesumi_platform::settings_store::SettingsStore::open("org.ether.gallery") {
            Ok(s) => Some(s),
            Err(e) => {
                log::warn!("kanesumi-gallery：设置存档打开失败，降级为不持久化：{e}");
                None
            }
        };
        let persisted = settings.as_ref();
        let (w, h) = (
            (persisted.map_or(960.0, |s| s.get_f64("window.width", 960.0)).max(320.0)) as f32,
            (persisted.map_or(600.0, |s| s.get_f64("window.height", 600.0)).max(240.0)) as f32,
        );
        // `KANESUMI_GALLERY_THEME` 优先：离屏快照 / 实拍要稳定复现某一主题时用，
        // 不受用户设置存档影响（其它情况仍读存档，缺省暗色）。
        let theme_name = std::env::var("KANESUMI_GALLERY_THEME").unwrap_or_else(|_| {
            persisted
                .map(|s| s.get_string("appearance.theme", "dark"))
                .unwrap_or_default()
        });
        let theme = Self::styled_theme(appearance, Self::resolve_theme(&theme_name));
        // 首启页 = Controls（含所有控件示范）。`KANESUMI_GALLERY_PAGE` 可指定其他页，
        // 供无头 / 实拍验收逐页截图（免得为看一页改代码重编）。
        let initial_page = match std::env::var("KANESUMI_GALLERY_PAGE")
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str()
        {
            "design" | "tokens" => GalleryPage::DesignTokens,
            "animation" => GalleryPage::Animation,
            "input" => GalleryPage::Input,
            "structure" => GalleryPage::Structure,
            "tiles" => GalleryPage::Tiles,
            "window" => GalleryPage::Window,
            "editor" => GalleryPage::Editor,
            _ => GalleryPage::Controls,
        };
        // 页导航（UWP NavigationView Top）—— 4 页与 pages::page_tree 对齐。
        let mut nav = MetroTabRow::new(
            page_tree()
                .iter()
                .map(|p| MetroTab::new(p.title()))
                .collect(),
        );
        // nav 选中态与 page 同步（避免"标题选中 Controls 但视觉选中 Tokens"漂移）。
        nav.select(page_index(initial_page));
        Self {
            theme,
            appearance,
            engine,
            settings,
            persisted_size: None,
            config: AppConfig::new(
                "org.ether.gallery",
                "Kanesumi Gallery",
                EtherRole::Browser,
                w,
                h,
            )
            // tp-b5 演示：第二次启动带文件参数 → 首实例收 Open，第二个进程退出。
            .with_single_instance(),
            viewport: Size::new(w, h),
            page: initial_page,
            nav,
            catalog_open: false,
            nav_scroll: 0.0,
            body_scroll: 0.0,
            gallery_acrylic: GalleryAcrylic::default(),
            button: MetroButton::new("Standard"),
            accent: MetroButton::accent("打开对话框"),
            icon: MetroIconButton::with_svg(
                concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icons/share.svg"),
                16,
                "Share",
            )
            // SVG 缺失时回退为纯标签（避免依赖 MDL2 codepoint 存在，参 V7）
            .unwrap_or_else(|| MetroIconButton::with_label("", "Share")),
            // A1 重做：Switch 用 header + state text（Lumia 布局），不再是左 label
            switch: MetroSwitch::with_header("飞行模式").with_state_text("开", "关"),
            bar: MetroProgressBar::indeterminate(),
            ring: MetroProgressRing::indeterminate(),
            // 应用页签形态（等宽 + 顶部指示条）：多文档 / 设置分栏常用。
            // 顶部 nav 仍是 Pivot，两形态同页可对照。
            tabs: MetroTabRow::new(vec![
                MetroTab::new("邮件"),
                MetroTab::new("日历"),
                MetroTab::new("人脉"),
            ])
            .with_app_tabs(TabIndicator::Bottom),
            // Structure 页底部状态条：办公类应用的常驻信息行。
            status: MetroStatusBar::new("已选择 3 项 · 共 42 项").with_items(vec![
                StatusItem::new("UTF-8"),
                StatusItem::new("行 12, 列 4"),
                StatusItem::active("已保存"),
            ]),
            // 两行列表：标题 + 说明（邮件 / 文件 / 联系人常用形态，对照 GTK4 邮件列表）。
            list: MetroList::with_meta(
                [
                    "季度账单已生成",
                    "周末团建安排",
                    "Kanesumi 渲染评审",
                    "构建失败告警",
                    "字体子集评审",
                    "发布清单草案",
                ]
                .iter()
                .map(|s| s.to_string())
                .collect(),
                vec![
                    ListRowMeta::default().subtitle("财务 · 09:12"),
                    ListRowMeta::default().subtitle("人事 · 昨天"),
                    ListRowMeta::default().subtitle("设计 · 周一"),
                    ListRowMeta::default().subtitle("CI · 周一"),
                    ListRowMeta::default().subtitle("设计 · 上周"),
                    ListRowMeta::default().subtitle("工程 · 上周"),
                ],
            )
            .two_line(true),
            split: MetroSplitView::new(kanesumi_controls::SplitOrientation::Horizontal)
                .with_ratio(0.28)
                .with_min_sizes(160.0, 260.0),
            dropdown: MetroDropdownMenu::new(vec![
                // Metro 时代 MenuFlyout 项常无图标（Fluent 时代才普遍带 MDL2 图标）；
                // 我们既然选思源黑体而非 Segoe MDL2，就不假设 MDL2 codepoint 存在。参 V7。
                MenuItem::new("新建"),
                MenuItem::new("打开"),
                MenuItem::new("保存"),
                // 二级级联 + 单选组（RadioMenuFlyoutItem，参 CONTROL_SPEC §39）
                MenuItem::new("缩放").with_submenu(vec![
                    MenuItem::new("放大").radio("zoom"),
                    MenuItem::new("缩小").radio("zoom"),
                    MenuItem::new("重置").radio("zoom"),
                ]),
                MenuItem::new("另存为...").separator(),
                MenuItem::new("退出"),
            ]),
            selector: {
                let mut s = MetroSelectorFlyout::new(
                    ["紧凑", "舒适", "宽松"]
                        .iter()
                        .map(|s| s.to_string())
                        .collect(),
                );
                // selector.render 内部会绘触发器；placeholder 是未选时的占位文字。
                s.placeholder = "选择".into();
                s
            },
            dialog: {
                let mut d = MetroDialog::new("保存工作？", "是否保存对当前文件的更改？");
                d.buttons.primary = Some("保存".into());
                d.buttons.secondary = Some("不保存".into());
                d.buttons.close = Some("取消".into());
                d.buttons.default_button = kanesumi_controls::DialogDefaultButton::Primary;
                d
            },
            textbox: MetroTextBox::with_placeholder("输入文本…")
                .with_text("Kanesumi")
                .with_leading_icon(kanesumi_canvas::icon::Icon::load_svg(
                    concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icons/search.svg"),
                    32,
                )),
            password: MetroPasswordBox::with_placeholder("••••••"),
            checkbox: MetroCheckBox::new("启用 Wi-Fi").with_checked(true),
            number: MetroNumberBox::with_header("音量")
                .with_min(0.0)
                .with_max(100.0)
                .with_step(5.0),
            suggest: MetroAutoSuggestBox::with_placeholder("搜索水果…").with_suggestions(
                [
                    "苹果",
                    "香蕉",
                    "菠萝",
                    "橙子",
                    "西瓜",
                    "火龙果",
                    "百香果",
                    "芒果",
                    "葡萄",
                    "樱桃",
                ]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            ),
            slider: MetroSlider::new()
                .with_header("亮度")
                .with_range(0.0, 100.0)
                .with_step(5.0),
            slider_value: "50".into(),
            command_bar: MetroCommandBarFlyout::text_commands(),
            command_bar_open: false,
            command_result: None,
            virtual_list: MetroScrollView::default(),
            virtual_selected: None,
            hovered: None,
            pressed: None,
            pointer: Point::ORIGIN,
            clipboard: String::new(),
            system_clipboard: None,
            pending_copy: None,
            system_primary: None,
            pending_primary: None,
            drag_arm: None,
            pending_drag: None,
            dnd_action: None,
            dialog_result: None,
            tiles: demo_tiles(),
            tile_slots: demo_tile_slots(),
            tile_page: 0,
            tile_rects: Vec::new(),
            tile_hovered: None,
            tile_pressed: None,
            tile_nav_pressed: None,
            decl_count: 0,
            decl_hits: Vec::new(),
            decl_rect: Rect::new(0.0, 0.0, 0.0, 0.0),
            decl_retained: kanesumi_controls::RetainedScene::new(),
            appmenu: None,
            appmenu_checked: true,
            ctx_result: None,
            window_request: match std::env::var("KANESUMI_GALLERY_WINDOW")
                .unwrap_or_default()
                .as_str()
            {
                "maximized" => Some(WindowStateRequest::Maximized),
                "fullscreen" => Some(WindowStateRequest::Fullscreen),
                _ => None,
            },
            window_state: WindowState::default(),
            window_minimize: false,
            editor: demo_editor(),
            selectable: MetroSelectableText::new(
                "只读日志示例（可拖动选中、Ctrl+A 全选、Ctrl+C 复制）\n\
                 [12:00:01] renderer: CanvasV2 960x600@2x\n\
                 [12:00:01] theme: ether_dark accent=E57812\n\
                 [12:00:02] present: copy interval=16.7ms drops=0\n\
                 [12:00:03] ime: focus=textbox preedit=\"\"\n\
                 [12:00:04] editor: lines=3 wrapped=1",
            ),
            dirty: true,
            animate_until: None,
            anim_dt: None,
        }
        .apply_visual_audit_state()
        .apply_editor_focus_state()
        .apply_clipboard_start_state()
    }

    /// 实拍钩子：`KANESUMI_GALLERY_COPY_AT_START=<text>` 启动后请求写入系统剪贴板。
    fn apply_clipboard_start_state(mut self) -> Self {
        if let Ok(text) = std::env::var("KANESUMI_GALLERY_COPY_AT_START")
            && !text.is_empty()
        {
            self.pending_copy = Some(text);
        }
        self
    }

    /// 实拍钩子：`KANESUMI_GALLERY_EDITOR_FOCUS=1` 时聚焦多行编辑框（无法注入指针时验光标 / 聚焦边框）。
    fn apply_editor_focus_state(mut self) -> Self {
        if self.page == GalleryPage::Editor
            && std::env::var_os("KANESUMI_GALLERY_EDITOR_FOCUS").is_some()
        {
            let rect = self.editor_rect(self.content_rect());
            let style = MetroTextEditor::style(&self.theme);
            let inner = MetroTextEditor::body_rect(&self.theme, rect);
            self.editor
                .ensure_layout(&self.engine, inner.size.width, style.size, style.line_height);
            self.editor.focus();
        }
        self
    }

    /// 视觉审计工具 —— 读 `KANESUMI_DEMO_STATE` 环境变量把 App 打到指定初态，
    /// 供 `docs/VISUAL_ISSUES.md` 逐项截图核对（无输入自动化环境的替代）。
    /// 支持：dialog / dropdown / selector / list-selected / switch-on /
    /// hover-button / focused / tab-1 / disabled。未设或值不匹配 → 默认初态。
    fn apply_visual_audit_state(mut self) -> Self {
        let Ok(state) = std::env::var("KANESUMI_DEMO_STATE") else {
            return self;
        };
        match state.as_str() {
            "dialog" => self.dialog.show(),
            "dropdown" => self.dropdown.toggle(self.dropdown_panel()),
            "selector" => self.selector.toggle(self.selector_panel()),
            "list-selected" => {
                // 走 `select()`：`selected` 只是 lead 的镜像，选中集合才是绘制依据。
                self.list.select(Some(2));
                self.list.hovered = Some(5);
            }
            "switch-on" => {
                self.switch.set_checked(true);
                for _ in 0..30 {
                    self.switch.update(1.0 / 60.0);
                }
            }
            "hover-button" => {
                self.button.set_state(ControlState::Hovered);
                self.accent.set_state(ControlState::Pressed);
                self.icon.set_state(ControlState::Hovered);
            }
            "focused" => {
                self.button.set_state(ControlState::Focused);
            }
            "tab-1" => {
                self.tabs.select(1);
            }
            "disabled" => {
                self.button.set_state(ControlState::Disabled);
                self.switch.state = ControlState::Disabled;
                self.list.disabled = true;
            }
            _ => {}
        }
        self
    }

    // ── 布局（引擎 LaidTree 驱动）───────────────────────────────────────
    //
    // Controls/Input 页的控件矩形全部由 Measure/Arrange 引擎（canvas/layout.rs）
    // 产出：`build_controls_tree` / `build_input_tree` 声明 Row/Column/Spacer，
    // `layout()` 一次算好，`slot_rect` 按身份取矩形。**渲染与命中读同一棵树** ——
    // 画在哪里，点就得在哪里（UWP 布局唯一真源）。

    fn leaf(&self, slot: Slot, w: f32, h: f32) -> LayoutNode<SizedSlot> {
        LayoutNode::Leaf(SizedSlot {
            slot,
            size: Size::new(w, h),
        })
    }

    /// 宽栏并排，窄栏按阅读顺序上下衔接；两种布局共用一套控件槽位。
    fn controls_columns(&self) -> (Rect, Rect) {
        let c = self.content_rect();
        if !self.has_demo_columns() {
            return (c, c);
        }
        let gap = self.theme.tokens.spacing.s32;
        let left_w = (c.size.width - gap) * 0.46;
        let right_w = c.size.width - gap - left_w;
        (
            Rect::new(c.origin.x, c.origin.y, left_w, c.size.height),
            Rect::new(c.origin.x + left_w + gap, c.origin.y, right_w, c.size.height),
        )
    }

    fn demo_layout(
        &self,
        first: Vec<LayoutNode<SizedSlot>>,
        second: Vec<LayoutNode<SizedSlot>>,
    ) -> LayoutNode<SizedSlot> {
        let group_spacing = self.theme.tokens.spacing.s32 + self.theme.tokens.spacing.s24;
        if self.has_demo_columns() {
            LayoutNode::row_with(
                self.theme.tokens.spacing.s32,
                CrossAlign::Start,
                vec![
                    LayoutNode::column_with(group_spacing, CrossAlign::Start, first),
                    LayoutNode::column_with(group_spacing, CrossAlign::Start, second),
                ],
            )
        } else {
            LayoutNode::column_with(group_spacing, CrossAlign::Start, first.into_iter().chain(second).collect())
        }
    }

    fn build_controls_tree(&self) -> LayoutNode<SizedSlot> {
        let body = self.theme.typography.body;
        let spacing = self.theme.tokens.spacing;
        let button_w = self.button.measure(&self.engine, body).width;
        let accent_w = self.accent.measure(&self.engine, body).width;
        let (left, right) = self.controls_columns();
        let left_w = left.size.width;
        let right_w = right.size.width;
        let icon_w = self.icon.measure().width.min(left_w / 5.0);
        let button_area = (left_w - icon_w - spacing.s8 * 2.0).max(0.0);
        let button_w = button_w.min(button_area / 2.0);
        let accent_w = accent_w.min(button_area - button_w);
        let dropdown_w = left_w.min(260.0) / 2.0;
        self.demo_layout(
            vec![
                LayoutNode::row_with(spacing.s8, CrossAlign::Center, vec![
                    self.leaf(Slot::Button, button_w, 38.0),
                    self.leaf(Slot::Accent, accent_w, 38.0),
                    self.leaf(Slot::Icon, icon_w, self.icon.measure().height),
                ]),
                self.leaf(Slot::Switch, left_w, 60.0),
                LayoutNode::row_with(spacing.s8, CrossAlign::Start, vec![
                    self.leaf(Slot::Dropdown, dropdown_w, 32.0),
                    self.leaf(Slot::Selector, (left_w - dropdown_w - spacing.s8).max(0.0), 32.0),
                ]),
            ],
            vec![self.leaf(Slot::Tabs, right_w, 48.0), self.leaf(Slot::List, right_w, 224.0)],
        )
    }

    fn build_input_tree(&self) -> LayoutNode<SizedSlot> {
        let (left, right) = self.controls_columns();
        let left_w = left.size.width;
        let right_w = right.size.width;
        let spacing = self.theme.tokens.spacing;
        let half = ((right_w - spacing.s8 - 56.0).max(0.0)) / 2.0;
        self.demo_layout(
            vec![
                LayoutNode::column_with(spacing.s16, CrossAlign::Start, vec![
                    self.leaf(Slot::TextBox, left_w, 48.0), self.leaf(Slot::Password, left_w, 48.0),
                ]),
                self.leaf(Slot::VirtualList, left_w, 150.0),
            ],
            vec![
                LayoutNode::column_with(spacing.s16, CrossAlign::Start, vec![
                    self.leaf(Slot::Number, right_w, 60.0), self.leaf(Slot::Suggest, right_w, 60.0),
                ]),
                LayoutNode::row_with(spacing.s8, CrossAlign::Center, vec![
                    self.leaf(Slot::CheckBox, half, 40.0),
                    self.leaf(Slot::Slider, half, 56.0),
                ]),
            ],
        )
    }

    /// 控件页布局树产物（在内容区内展开）。
    fn controls_layout(&self) -> LaidTree<SizedSlot> {
        layout(
            &self.build_controls_tree(),
            &self.engine,
            self.content_rect(),
        )
    }

    /// Input 页布局树产物（在内容区内展开）。
    fn input_layout(&self) -> LaidTree<SizedSlot> {
        layout(&self.build_input_tree(), &self.engine, self.content_rect())
    }

    /// 从布局树按身份取矩形（渲染与命中共用同一棵树）。
    fn slot_rect(&self, tree: &LaidTree<SizedSlot>, slot: Slot) -> Rect {
        tree.leaves()
            .find(|(_, l)| l.slot == slot)
            .map(|(r, _)| r)
            .unwrap_or(Rect::new(0.0, 0.0, 0.0, 0.0))
    }

    fn shell(&self) -> GalleryShell {
        GalleryShell::new(self.viewport, &self.theme, !self.catalog_open)
    }

    #[cfg(test)]
    fn nav_rect(&self) -> Rect {
        self.shell().first_page_row()
    }

    fn destination(&self) -> Destination {
        if self.catalog_open {
            Destination::Overview
        } else {
            Destination::Page(page_index(self.page))
        }
    }

    fn navigation_target_at(&self, point: Point) -> Option<Target> {
        let shell = self.shell();
        if shell.settings_contains(point) {
            return Some(Target::Theme);
        }
        if let Some(destination) = shell.nav_at(point, self.nav_scroll) {
            return Some(Target::Nav(destination));
        }
        if self.catalog_open {
            return shell.catalog_at(point, self.body_scroll).map(Target::Catalog);
        }
        None
    }

    fn content_height(&self, shell: &GalleryShell) -> f32 {
        if self.catalog_open {
            return shell.catalog_height();
        }
        let minimum: f32 = match self.page {
            GalleryPage::Controls if !self.has_demo_columns() => 704.0,
            GalleryPage::Input if !self.has_demo_columns() => 672.0,
            GalleryPage::DesignTokens => 466.0,
            GalleryPage::Animation | GalleryPage::Tiles => 316.0,
            GalleryPage::Controls => 408.0,
            GalleryPage::Input => 392.0,
            GalleryPage::Structure | GalleryPage::Editor => 324.0,
            GalleryPage::Window => 180.0,
        };
        minimum.max(shell.body.size.height)
    }

    /// 布局原点随滚动平移，视口保持固定。绘制、命中和弹层锚点都使用平移后的矩形。
    fn content_rect(&self) -> Rect {
        let shell = self.shell();
        let body = shell.body;
        let heading_space = if !self.catalog_open && matches!(self.page, GalleryPage::Controls | GalleryPage::Input) {
            self.theme.tokens.spacing.s32 + self.theme.tokens.spacing.s8
        } else {
            0.0
        };
        Rect::new(body.origin.x, body.origin.y + heading_space - self.body_scroll, body.size.width, self.content_height(&shell) - heading_space)
    }

    fn has_demo_columns(&self) -> bool {
        self.shell().body.size.width >= 616.0
    }

    /// 按钮宽度由内容驱动（CONTROL_SPEC §1「无 MinWidth，尺寸 = 内容 + Padding」）。
    /// 高度仍固定 38（Gallery 视觉一致），只让宽度跟随 `measure` —— 参 V6。
    fn button_rect(&self) -> Rect {
        self.slot_rect(&self.controls_layout(), Slot::Button)
    }
    fn accent_rect(&self) -> Rect {
        self.slot_rect(&self.controls_layout(), Slot::Accent)
    }
    fn icon_rect(&self) -> Rect {
        self.slot_rect(&self.controls_layout(), Slot::Icon)
    }
    /// Switch 需装下 Header（body.line_height 22）+ 8 gap + Track 行高 22 = 52，
    /// 上下各 4px 边距 → 60 —— 参 A1 重做（switch.rs 新布局）。
    fn switch_rect(&self) -> Rect {
        self.slot_rect(&self.controls_layout(), Slot::Switch)
    }
    fn tabs_rect(&self) -> Rect {
        self.slot_rect(&self.controls_layout(), Slot::Tabs)
    }
    fn list_rect(&self) -> Rect {
        self.slot_rect(&self.controls_layout(), Slot::List)
    }
    fn dropdown_trigger(&self) -> Rect {
        self.slot_rect(&self.controls_layout(), Slot::Dropdown)
    }
    fn selector_trigger(&self) -> Rect {
        self.slot_rect(&self.controls_layout(), Slot::Selector)
    }

    /// 控件类别用一行标题和分隔线定位，交互状态仍由各个原生控件绘制。
    fn demo_section(&self, scene: &mut Scene, title: &str, rects: &[Rect], column: Rect) {
        let Some(bounds) = union_rects(rects) else {
            return;
        };
        let spacing = self.theme.tokens.spacing;
        let style = self.theme.typography.base;
        let y = bounds.origin.y - style.line_height - spacing.s8;
        scene.label(title.into(), Rect::new(column.origin.x, y, column.size.width, style.line_height), self.theme.colors.on_surface, style, TextAlign::Left);
        scene.fill_rect(self.theme.colors.divider, Rect::new(column.origin.x, y - spacing.s8, column.size.width, 1.0));
    }

    /// 弹层面板锚点（方向自适应：下方空间不足时上翻，参 CONTROL_SPEC §8）。
    fn dropdown_panel(&self) -> Rect {
        let t = self.dropdown_trigger();
        let size = self.dropdown.panel_size(&self.engine);
        kanesumi_controls::place_popup(t, size, self.screen(), kanesumi_controls::popup_gap()).rect
    }
    fn selector_panel(&self) -> Rect {
        let t = self.selector_trigger();
        let size = kanesumi_core::Size::new(t.size.width, self.selector.panel_height());
        kanesumi_controls::place_popup(t, size, self.screen(), kanesumi_controls::popup_gap()).rect
    }

    /// Gallery 全屏窗口（供弹层方向自适应用）。
    fn screen(&self) -> Rect {
        Rect::new(0.0, 0.0, self.viewport.width, self.viewport.height)
    }

    // ── Input 页布局 ──────────────────────────────────────────────

    /// TextBox（含标题）。
    fn textbox_rect(&self) -> Rect {
        self.slot_rect(&self.input_layout(), Slot::TextBox)
    }
    fn password_rect(&self) -> Rect {
        self.slot_rect(&self.input_layout(), Slot::Password)
    }
    fn checkbox_rect(&self) -> Rect {
        self.slot_rect(&self.input_layout(), Slot::CheckBox)
    }
    fn number_rect(&self) -> Rect {
        self.slot_rect(&self.input_layout(), Slot::Number)
    }
    fn suggest_rect(&self) -> Rect {
        self.slot_rect(&self.input_layout(), Slot::Suggest)
    }
    /// Slider（滑杆）—— Suggest 下方。
    fn slider_rect(&self) -> Rect {
        self.slot_rect(&self.input_layout(), Slot::Slider)
    }
    /// 命令条触发点 —— 放在 TextBox 下方 50px 处的隐形一线。UWP 契约：命令条画在
    /// **选中区域上方**；`CommandBarFlyout::place` 会把 bar 摆到 anchor 上方（带 4px 间隙）。
    ///
    /// V22 迭代：
    /// - 原方案：anchor 在 tb 底缘（`tb.bottom - 8`）→ bar 上翻后落回 tb 内部，click 判定为
    ///   「点面板内」→ 早退，选区永远清不掉，反应式命令条反复弹起。
    /// - 二版：anchor 在 tb 顶缘 → bar 上翻反而顶到 NAV 区（NAV 处理优先），点击被 NAV 吞掉。
    /// - 终版：anchor 放在 tb 下方 `bar.h + 2*gap` 处。bar 上翻后自然贴着 tb 下沿显示，
    ///   完全落在 tb 之外，也远离 NAV。gallery demo 视觉链依然清楚（bar 就在文本下方）。
    fn command_bar_anchor(&self) -> Rect {
        let tb = self.textbox_rect();
        let bar_h =
            kanesumi_controls::COMMANDBAR_BUTTON_SIZE + 2.0 * kanesumi_controls::COMMANDBAR_BORDER;
        // bar_y_after_flip_up = anchor.y - gap(4) - bar_h → 要求 ≥ tb.bottom + 4 →
        // anchor.y ≥ tb.bottom + 4 + 4 + bar_h。
        let anchor_y = tb.bottom() + 8.0 + bar_h;
        Rect::new(tb.origin.x, anchor_y, tb.size.width, 1.0)
    }
    /// 命令条面板（由 place 定位）。
    fn command_bar_rect(&self) -> Rect {
        self.command_bar
            .place(self.command_bar_anchor(), self.screen())
    }
    /// 命令结果提示（CommandBar 动作回显）—— 锚定右列 Suggest 下方。
    fn command_result_rect(&self) -> Rect {
        let s = self.suggest_rect();
        Rect::new(
            s.origin.x,
            s.origin.y + s.size.height + 8.0,
            s.size.width,
            40.0,
        )
    }

    /// 虚拟化长列表视口（Input 页下方）。
    fn virtual_list_rect(&self) -> Rect {
        self.slot_rect(&self.input_layout(), Slot::VirtualList)
    }

    /// 虚拟化长列表布局器（1000 项 × 40px）。
    fn virtual_repeater(&self) -> MetroRepeater {
        MetroRepeater::stack_vertical(1000, 40.0)
    }

    /// TextBox 主体矩形（含 header 扣除）。Gallery 层无 header，直接返回内容区。
    fn textbox_body_rect(&self) -> Rect {
        let r = self.textbox_rect();
        // MetroTextBox::body_rect 是私有；Gallery 用无 header 构造，主体 = 整个矩形
        r
    }

    // ── IME 路由（阶段 C，参 IME_WIRING_PLAN） ───────────────────

    /// 聚焦的输入控件（键盘 / IME 共用判定）。
    fn focused_input(&self) -> FocusedInput {
        if self.textbox.focused {
            FocusedInput::TextBox
        } else if self.password.focused() {
            FocusedInput::Password
        } else if self.number.focused {
            FocusedInput::Number
        } else if self.suggest.focused {
            FocusedInput::AutoSuggest
        } else {
            FocusedInput::None
        }
    }

    /// 聚焦文本编辑控件的 TextField 引用（TextBox/PasswordBox；其余返回 None）。
    fn focused_field(&self) -> Option<&kanesumi_controls::TextField> {
        match self.focused_input() {
            FocusedInput::TextBox => Some(&self.textbox.field),
            FocusedInput::Password => Some(self.password.field()),
            _ => None,
        }
    }

    /// 聚焦文本编辑控件的 TextField 可变引用（TextBox/PasswordBox；其余返回 None）。
    fn focused_field_mut(&mut self) -> Option<&mut kanesumi_controls::TextField> {
        match self.focused_input() {
            FocusedInput::TextBox => Some(&mut self.textbox.field),
            FocusedInput::Password => Some(self.password.field_mut()),
            _ => None,
        }
    }

    /// 组合态路由到聚焦控件（TextBox/PasswordBox 支持；Number/AutoSuggest 暂不接 IME）。
    fn route_ime_preedit(&mut self, text: String, cursor_byte: Option<usize>) {
        match self.focused_input() {
            FocusedInput::TextBox => self.textbox.field.set_preedit(&text, cursor_byte),
            FocusedInput::Password => self.password.field_mut().set_preedit(&text, cursor_byte),
            _ => {}
        }
    }

    /// 提交路由（原子编辑：删选区 + 插入 + 清组合态）。
    fn route_ime_commit(&mut self, text: String) {
        match self.focused_input() {
            FocusedInput::TextBox => {
                self.textbox.field.commit_ime(&text);
            }
            FocusedInput::Password => {
                self.password.field_mut().commit_ime(&text);
            }
            _ => {}
        }
    }

    /// 周边删除路由（UTF-8 边界夹紧在控件层）。
    fn route_ime_delete(&mut self, before_bytes: u32, after_bytes: u32) {
        match self.focused_input() {
            FocusedInput::TextBox => {
                self.textbox
                    .field
                    .delete_surrounding(before_bytes, after_bytes);
            }
            FocusedInput::Password => {
                self.password
                    .field_mut()
                    .delete_surrounding(before_bytes, after_bytes);
            }
            _ => {}
        }
    }

    /// 执行 CommandBar 动作（演示文本操作）。
    fn apply_command(&mut self, action: CommandBarAction) {
        use kanesumi_controls::TextField;
        let cur = self.textbox.field.text();
        self.command_result = match action {
            CommandBarAction::Copy => Some("已复制".into()),
            CommandBarAction::Cut => {
                if let Some((lo, hi)) = self.textbox.field.selection() {
                    let mut f = TextField::with_text(&cur);
                    f.set_cursor(lo);
                    for _ in lo..hi {
                        f.delete();
                    }
                    self.textbox.field = f;
                }
                Some("已剪切".into())
            }
            CommandBarAction::Paste => Some("已粘贴".into()),
            CommandBarAction::SelectAll => {
                self.textbox.field.select_all();
                Some("已全选".into())
            }
            CommandBarAction::Custom(_) => None,
            // 未知命令不产生结果（行为不变）。
            _ => None,
        };
    }

    // ── Tiles 页布局（TileWall 演示） ───────────────────────────────────

    fn tile_wall(&self) -> TileWall {
        TileWall::new(TILE_CELL, TILE_GAP).with_columns_per_page(TILE_COLS)
    }

    /// 当前页磁贴矩形列表（顺序 = 页内槽位顺序）。
    fn tile_rects_for_page(&self, page: usize, origin: Rect) -> Vec<Rect> {
        let wall = self.tile_wall();
        self.tile_slots
            .iter()
            .enumerate()
            .filter(|(_, (p, _, _))| *p == page)
            .map(|(i, (_, row, col))| {
                wall.tile_rect(origin, 0, *row, *col, self.tiles[i].size.cells())
            })
            .collect()
    }

    /// 命中当前页磁贴：返回 tiles 索引。
    fn tile_at(&self, p: Point) -> Option<usize> {
        self.tile_rects.iter().position(|r| r.contains(p))
    }

    /// 上一页按钮矩形。
    fn tile_nav_prev_rect(&self, content: Rect) -> Rect {
        Rect::new(
            content.origin.x,
            content.origin.y + self.tile_wall().page_height() + 16.0,
            96.0,
            32.0,
        )
    }

    /// 下一页按钮矩形。
    fn tile_nav_next_rect(&self, content: Rect) -> Rect {
        Rect::new(
            content.origin.x + 104.0,
            content.origin.y + self.tile_wall().page_height() + 16.0,
            96.0,
            32.0,
        )
    }

    /// 每帧同步磁贴状态（hover/pressed → Normal）。
    fn sync_tile_states(&mut self) {
        for (i, t) in self.tiles.iter_mut().enumerate() {
            t.state = if self.tile_pressed == Some(i) {
                ControlState::Pressed
            } else if self.tile_hovered == Some(i) {
                ControlState::Hovered
            } else {
                ControlState::Normal
            };
        }
    }

    /// 声明式 footer 元素树 —— 状态文本 + Spacer + 计数按钮
    /// （演示 view! 驱动真实 UI）。Spacer 把按钮推到右端，文字与按钮各按内在宽度渲染。
    /// 参 V8：原本 Row 强制等分导致按钮撑到半屏。
    fn decl_footer(&self) -> kanesumi_controls::Decl {
        use kanesumi_controls::{Decl, DeclAction};
        let ctx = self
            .ctx_result
            .as_deref()
            .unwrap_or("右键任意位置试试");
        let mut row = Vec::new();
        if !self.catalog_open && self.decl_rect.size.width >= 600.0 {
            row.push(Decl::text(format!("计数 {} · {ctx}", self.decl_count)));
        }
        row.push(Decl::spacer(1.0));
        if !self.catalog_open {
            row.push(Decl::button("点我 +1", DeclAction::Custom(9001)));
        }
        Decl::row(row)
    }

    /// Tiles 页：MetroTile + TileWall 磁贴墙演示（TILES_DESIGN §2/§3/§4/§6）。
    /// 页 0 展示三档尺寸 + Live 内容；页 1 演示整页翻页；下方翻页按钮。
    fn render_page_tiles(&mut self, engine: &TextEngine, content: Rect, scene: &mut Scene) {
        let origin = Rect::new(
            content.origin.x,
            content.origin.y,
            content.size.width,
            content.size.height,
        );

        // 当前页磁贴矩形 + 状态同步
        self.tile_rects = self.tile_rects_for_page(self.tile_page, origin);
        self.sync_tile_states();

        let page_tile_indices: Vec<usize> = self
            .tile_slots
            .iter()
            .enumerate()
            .filter(|(_, (p, _, _))| *p == self.tile_page)
            .map(|(i, _)| i)
            .collect();
        for (i, rect) in page_tile_indices.iter().zip(self.tile_rects.iter()) {
            self.tiles[*i].render(&self.theme, engine, *rect, scene);
        }

        // 翻页按钮
        let prev = self.tile_nav_prev_rect(content);
        let next = self.tile_nav_next_rect(content);
        let style = self.theme.typography.body;
        for (rect, label, is_prev, enabled) in [
            (prev, "‹ 上一页", true, self.tile_page > 0),
            (next, "下一页 ›", false, self.tile_page < TILE_MAX_PAGE),
        ] {
            scene.fill_rounded_rect(
                self.theme.colors.surface,
                rect,
                self.theme.tokens.corner_radius,
            );
            if enabled {
                if self.tile_nav_pressed == Some(is_prev) {
                    scene.fill_rect(self.theme.indication.press_tint, rect);
                }
                scene.text(
                    label.into(),
                    Rect::new(
                        rect.origin.x + 12.0,
                        rect.origin.y + (rect.size.height - style.line_height) / 2.0,
                        rect.size.width - 24.0,
                        style.line_height,
                    ),
                    self.theme.colors.on_surface,
                    style,
                    TextAlign::Left,
                );
            }
        }
    }

    /// 命中常规控件（弹层优先，由调用方处理）。
    /// 页导航栏永远可点；页内控件仅当当前页匹配时可点。
    ///
    /// Controls/Input 页走引擎 LaidTree 的 `hit_at` —— 与渲染共用同一棵树
    /// （画在哪里，点就得在哪里；容器裁剪自动生效）。子目标特判保留
    /// （Number 上下按钮、Slider 精确命中）。
    fn hit_regular(&self, p: Point) -> Option<Target> {
        if let Some(target) = self.navigation_target_at(p) {
            return Some(target);
        }
        // 命令条（Input 页浮出，任何位置之上）—— 弹层，不在布局树内。
        if self.command_bar_open && self.command_bar_rect().contains(p) {
            return Some(Target::CommandBar);
        }
        if self.catalog_open || !self.shell().body.contains(p) {
            return None;
        }
        match self.page {
            GalleryPage::Controls => {
                let tree = self.controls_layout();
                let slot = tree.hit_at(p).map(|l| l.slot)?;
                let target = match slot {
                    Slot::Button => Target::Button,
                    Slot::Accent => Target::Accent,
                    Slot::Icon => Target::Icon,
                    Slot::Switch => Target::Switch,
                    Slot::Tabs => Target::Tabs,
                    Slot::List => Target::List,
                    Slot::Dropdown => Target::Dropdown,
                    Slot::Selector => Target::Selector,
                    _ => return None,
                };
                Some(target)
            }
            GalleryPage::Input => {
                let tree = self.input_layout();
                let slot = tree.hit_at(p).map(|l| l.slot)?;
                match slot {
                    Slot::TextBox => Some(Target::TextBox),
                    Slot::Password => Some(Target::PasswordBox),
                    Slot::CheckBox => Some(Target::CheckBox),
                    Slot::Number => {
                        let theme = &self.theme;
                        let r = self.number_rect();
                        if self.number.up_button_rect(theme, r).contains(p) {
                            Some(Target::NumberUp)
                        } else if self.number.down_button_rect(theme, r).contains(p) {
                            Some(Target::NumberDown)
                        } else {
                            Some(Target::TextBox) // 数字文本区 → 聚焦编辑
                        }
                    }
                    Slot::Suggest => Some(Target::AutoSuggest),
                    Slot::Slider => {
                        if self.slider.hit_test(self.slider_rect(), p) {
                            Some(Target::Slider)
                        } else {
                            None
                        }
                    }
                    Slot::VirtualList => Some(Target::VirtualList),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// 更新悬停态（Motion / Enter）。
    fn update_hover(&mut self, p: Point) {
        self.pointer = p;
        if self.page == GalleryPage::Editor && self.editor.is_dragging() {
            let rect = self.editor_rect(self.content_rect());
            self.editor.pointer_move(rect, p);
            self.dirty = true;
            return;
        }
        if self.page == GalleryPage::Editor && self.selectable.is_dragging() {
            let rect = self.selectable_rect(self.content_rect());
            self.selectable.pointer_move(rect, p);
            self.dirty = true;
            return;
        }

        // Structure 页：分隔条拖拽 / 悬停优先（拖拽期间吞掉移动，避免其它 hover 抢状态）。
        if self.page == GalleryPage::Structure {
            let rect = self.structure_split_rect();
            if self.split.dragging {
                if self.split.drag_to(rect, p) {
                    self.dirty = true;
                }
                return;
            }
            let hovered = self.split.hit_divider(rect, p);
            if hovered != self.split.hovered {
                self.split.hovered = hovered;
                self.dirty = true;
            }
        }

        // 移动跨过页内裁剪后不保留磁贴悬停，侧栏走常规命中。
        if !self.catalog_open && self.page == GalleryPage::Tiles {
            let t = self.shell().body.contains(p).then(|| self.tile_at(p)).flatten();
            if t != self.tile_hovered {
                self.tile_hovered = t;
                self.sync_tile_states();
            }
        }

        // A1：Switch 拖动 —— pressed 在 switch 上时，motion 直接喂 drag_to（不走 hover）
        if self.pressed == Some(Target::Switch) {
            self.switch.drag_to(p);
            return;
        }
        // Slider 拖动 —— pressed 在 slider 上时，motion 喂 drag_to（连续更新）。
        if self.pressed == Some(Target::Slider) {
            if let Some(v) = self.slider.drag_to(self.slider_rect(), p) {
                self.slider_value = format!("{v:.0}");
            }
            return;
        }

        // 弹层悬停优先
        let target = if self.dropdown.anim.is_visible() && self.dropdown.item_at(p).is_some() {
            Some(Target::Dropdown)
        } else if self.selector.anim.is_visible() && self.selector.item_at(p).is_some() {
            Some(Target::Selector)
        } else {
            self.hit_regular(p)
        };

        // Dropdown 级联：即使 target 不变，移动指针也要刷新子菜单（hover-swap）。
        if self.dropdown.anim.is_visible() {
            let in_panel = self.dropdown.item_at(p).is_some();
            let in_sub = self
                .dropdown
                .submenu_state()
                .map(|s| s.panel.contains(p))
                .unwrap_or(false);
            if in_panel || in_sub {
                let screen = self.screen();
                self.dropdown.hover(&self.engine, screen, p);
                self.hovered = Some(Target::Dropdown);
                return;
            }
        }

        if target == self.hovered {
            return;
        }
        self.clear_hover();
        self.hovered = target;
        self.dirty = true;
        match target {
            Some(Target::Button) => self.button.set_state(ControlState::Hovered),
            Some(Target::Accent) => self.accent.set_state(ControlState::Hovered),
            Some(Target::Icon) => self.icon.set_state(ControlState::Hovered),
            Some(Target::List) => {
                let rh = self.list.row_height(&self.theme);
                let idx = ((p.y - self.list_rect().origin.y + self.list.scroll) / rh) as usize;
                self.list.hovered = Some(idx).filter(|i| *i < self.list.rows.len());
            }
            Some(Target::Dropdown) => {
                // 级联：hover 自动展开子菜单（子菜单项悬停由 path_at 命中）
                let screen = self.screen();
                self.dropdown.hover(&self.engine, screen, p);
            }
            Some(Target::Selector) => {
                self.selector.hovered = self.selector.item_at(p);
            }
            Some(Target::CheckBox) => {}
            Some(Target::CommandBar) => self.command_bar.hover(p),
            _ => {}
        }
    }

    /// 最近一次指针位置（逻辑坐标）。
    fn pointer_pos(&self) -> Point {
        self.pointer
    }

    // ── S3 按需重绘：脏标记 + 动画驱动窗口 ─────────────────────────────────

    /// 是否有弹层/悬浮项打开（needs_redraw 持续渲染源 —— 打开期间逐帧呈现动画）。
    fn any_popup_open(&self) -> bool {
        self.dropdown.anim.is_visible()
            || self.selector.anim.is_visible()
            || self.dialog.is_visible()
            || self.command_bar_open
            || self.suggest.popup_open
    }

    /// 交互事件到达：置脏 + 开动画驱动窗口（0.5s 覆盖 UWP 0.38s 上限）。
    fn mark_interactive(&mut self) {
        self.dirty = true;
        self.animate_until = Some(std::time::Instant::now() + std::time::Duration::from_millis(500));
    }

    /// 每帧推进：动画进行中持续置脏（配合 needs_redraw 逐帧渲染）。
    fn mark_animating(&mut self) {
        if self.any_popup_open() {
            self.dirty = true;
        }
    }

    fn clear_hover(&mut self) {
        self.hovered = None;
        self.button.set_state(ControlState::Normal);
        self.accent.set_state(ControlState::Normal);
        self.icon.set_state(ControlState::Normal);
        self.list.hovered = None;
        self.dropdown.hovered = None;
        self.dropdown.close_submenu();
        self.selector.hovered = None;
        self.slider.state = ControlState::Normal;
        self.command_bar.hovered = None;
        self.command_bar.hover(Point::new(-1000.0, -1000.0));
    }

    /// 按下（常规控件）。
    fn press(&mut self, p: Point) {
        // 磁贴等页面有自己的早退分支；先路由侧栏，才从任一页回得去。
        if !self.any_popup_open() && let Some(target) = self.navigation_target_at(p) {
            self.pressed = Some(target);
            return;
        }
        let in_body = !self.catalog_open && self.shell().body.contains(p);

        // Editor 页：点击编辑框 → 聚焦 + 定位光标；下半只读文字 → 选区。
        if in_body && self.page == GalleryPage::Editor {
            let content = self.content_rect();
            let rect = self.editor_rect(content);
            if rect.contains(p) {
                self.selectable.focused = false;
                self.editor.pointer_down(rect, &self.theme, &self.engine, p);
                self.dirty = true;
                return;
            }
            let sr = self.selectable_rect(content);
            if sr.contains(p) {
                self.editor.blur();
                self.selectable.pointer_down(sr, &self.theme, &self.engine, p);
                self.dirty = true;
                return;
            }
        }

        // Window 页：四个操作直接改请求；外壳在下一帧去重下发。
        if in_body && self.page == GalleryPage::Window {
            let rects = self.window_buttons_rects(self.content_rect());
            if rects[0].contains(p) {
                self.window_request = Some(if self.window_state.maximized {
                    WindowStateRequest::Normal
                } else {
                    WindowStateRequest::Maximized
                });
                self.mark_interactive();
                return;
            }
            if rects[1].contains(p) {
                self.window_request = Some(if self.window_state.fullscreen {
                    WindowStateRequest::Normal
                } else {
                    WindowStateRequest::Fullscreen
                });
                self.mark_interactive();
                return;
            }
            if rects[2].contains(p) {
                self.window_minimize = true;
                self.mark_interactive();
                return;
            }
        }

        // Structure 页：按下分隔条即开始拖拽。
        if in_body && self.page == GalleryPage::Structure
            && self.split.hit_divider(self.structure_split_rect(), p)
        {
            self.split.dragging = true;
            self.split.hovered = true;
            return;
        }

        // Tiles 页：磁贴 / 翻页按钮。
        if in_body && self.page == GalleryPage::Tiles {
            if let Some(i) = self.tile_at(p) {
                self.tile_pressed = Some(i);
                self.sync_tile_states();
            } else {
                let content = self.content_rect();
                self.tile_nav_pressed =
                    if self.tile_nav_prev_rect(content).contains(p) && self.tile_page > 0 {
                        Some(true)
                    } else if self.tile_nav_next_rect(content).contains(p)
                        && self.tile_page < TILE_MAX_PAGE
                    {
                        Some(false)
                    } else {
                        None
                    };
            }
            return;
        }

        // 弹层优先
        if self.dialog.is_visible() {
            // 按钮路由：命中按钮 → 记录身份并关闭；未命中（遮罩/空白）仅关闭（简化）。
            let screen = self.screen();
            self.dialog_result = self.dialog.hit_button(screen, p);
            self.dialog.hide();
            self.pressed = None;
            return;
        }
        if self.dropdown.anim.is_visible() {
            if let Some(path) = self.dropdown.try_path_at(p) {
                // 选中（RadioMenuFlyoutItem 单选组互斥）；普通项无副作用
                if path.parent.is_some() {
                    self.dropdown.select_submenu(path);
                } else if self.dropdown.items[path.index].radio_group.is_some() {
                    self.dropdown.select(path.index);
                }
                self.dropdown.close();
            } else {
                self.dropdown.close();
            }
            return;
        }
        if self.selector.anim.is_visible() {
            if let Some(i) = self.selector.item_at(p) {
                self.selector.selected = Some(i);
                self.selector.close();
            } else {
                self.selector.close();
            }
            return;
        }
        // 命令条（Input 页浮出）：命中命令按钮 → 执行；命中面板其它区域 → 关闭并消费点击；
        // 命中面板外 → 关闭命令条但**继续路由该点击**（让 TextBox 等控件正常接收，
        // 例如点 TextBox 空白处应清选区、放光标 —— 若在此处 early-return，
        // place_caret 不跑，选区不清，update() 反应式又立即把命令条弹回来）。
        if self.command_bar_open {
            if let Some(action) = self.command_bar.hit_command(p) {
                self.apply_command(action);
                self.command_bar.close();
                self.command_bar_open = false;
                return;
            }
            if self.command_bar_rect().contains(p) {
                self.command_bar.close();
                self.command_bar_open = false;
                return;
            }
            // 点面板外 —— 关闭命令条，继续走后续路由（不 early-return）。
            self.command_bar.close();
            self.command_bar_open = false;
        }

        // 声明式 footer 命中路由（render_decl 产出的命中表）
        if let Some(hit) = self.decl_hits.iter().find(|h| h.rect.contains(p)) {
            if hit.action == kanesumi_controls::DeclAction::Custom(9001) {
                self.decl_count += 1;
            }
            self.pressed = None;
            return;
        }

        let t = self.hit_regular(p);
        self.pressed = t;
        match t {
            Some(Target::Button) | Some(Target::Accent) | Some(Target::Icon) => {
                let state = ControlState::Pressed;
                if t == Some(Target::Button) {
                    self.button.set_state(state);
                } else if t == Some(Target::Accent) {
                    self.accent.set_state(state);
                } else {
                    self.icon.set_state(state);
                }
            }
            Some(Target::Switch) => {
                // A1：Switch 支持拖动 —— press 记录起点，motion → drag_to，release → 提交
                let rect = self.switch_rect();
                self.switch.press(rect, &self.theme, p);
            }
            Some(Target::TextBox) => {
                // 聚焦文本框（点击定位光标）—— 不 select_all，不弹命令条。
                // V22 fix：旧实现无条件 select_all + open command_bar，UX 上：
                //   1) 用户仅想聚焦 → 光标位置被抹掉；
                //   2) 命令条弹出遮挡输入区，第一眼就是四个功能键（还含 .notdef 方框）。
                // UWP TextCommandBarFlyout 契约：仅在**存在非空选区**时浮出
                // （drag-select / double-tap / Ctrl+A），单纯聚焦不触发。
                self.textbox.focus();
                self.password.blur();
                self.number.blur();
                self.suggest.blur();
                // place_caret_at 内部走 set_cursor → 自动清 anchor（无需单独 deselect）。
                let body = self.textbox_body_rect();
                self.textbox
                    .place_caret_at(&self.theme, &self.engine, body, p);
                if self.command_bar_open {
                    self.command_bar.close();
                    self.command_bar_open = false;
                }
            }
            Some(Target::PasswordBox) => {
                self.password.focus();
                self.textbox.blur();
                self.number.blur();
                self.suggest.blur();
            }
            Some(Target::NumberUp) => {
                self.number.focus();
                self.textbox.blur();
                self.password.blur();
                self.suggest.blur();
                self.number.step_up();
            }
            Some(Target::NumberDown) => {
                self.number.focus();
                self.textbox.blur();
                self.password.blur();
                self.suggest.blur();
                self.number.step_down();
            }
            Some(Target::AutoSuggest) => {
                self.suggest.focus();
                self.textbox.blur();
                self.password.blur();
                self.number.blur();
            }
            Some(Target::Slider) => {
                // 点/拖滑杆 → 置值（返回新值则刷新回显）。
                if let Some(v) = self.slider.press(self.slider_rect(), p) {
                    self.slider_value = format!("{v:.0}");
                }
            }
            Some(Target::CheckBox) => {
                self.checkbox.toggle();
            }
            Some(Target::VirtualList) => {
                // 点选虚拟化条目
                let vrect = self.virtual_list_rect();
                let repeater = self.virtual_repeater();
                let rel = Point::new(p.x - vrect.origin.x, p.y - vrect.origin.y);
                self.virtual_selected = repeater.item_at(vrect.size, self.virtual_list.offset, rel);
            }
            Some(Target::CommandBar) => {
                // release 处理
            }
            _ => {}
        }
    }

    /// 释放（触发动作）。
    fn release(&mut self, p: Point) {
        if self.page == GalleryPage::Editor {
            self.editor.pointer_up();
            self.selectable.pointer_up();
        }
        if self.split.dragging {
            self.split.dragging = false;
            return;
        }
        if self.pressed == Some(Target::Theme) {
            self.pressed = None;
            if self.shell().settings_contains(p) {
                self.toggle_theme();
            }
            return;
        }
        if let Some(target @ (Target::Nav(destination) | Target::Catalog(destination))) = self.pressed {
            self.pressed = None;
            if self.navigation_target_at(p) == Some(target) {
                self.open_destination(destination);
            }
            return;
        }

        // Tiles 页：磁贴按下反馈 + 翻页。
        if self.page == GalleryPage::Tiles {
            if let Some(i) = self.tile_pressed.take() {
                // 磁贴动作：暂无（Launcher 负责启动）；保持视觉反馈。
                let _ = self.tile_at(p) == Some(i);
            }
            if let Some(is_prev) = self.tile_nav_pressed.take() {
                let content = self.content_rect();
                let hit = if is_prev {
                    self.tile_nav_prev_rect(content).contains(p)
                } else {
                    self.tile_nav_next_rect(content).contains(p)
                };
                if hit {
                    if is_prev {
                        self.tile_page = self.tile_page.saturating_sub(1);
                    } else {
                        self.tile_page = (self.tile_page + 1).min(TILE_MAX_PAGE);
                    }
                }
            }
            self.sync_tile_states();
            self.update_hover(p);
            return;
        }

        let Some(t) = self.pressed else {
            return;
        };
        self.pressed = None;
        // 弹起位置仍在同一目标上才算触发
        let hit_now = match t {
            Target::Nav(_) | Target::Catalog(_) => self.navigation_target_at(p) == Some(t),
            Target::Theme => self.shell().settings_contains(p),
            Target::Button => self.button_rect().contains(p),
            Target::Accent => self.accent_rect().contains(p),
            Target::Icon => self.icon_rect().contains(p),
            Target::Switch => self.switch_rect().contains(p),
            Target::Tabs => self.tabs_rect().contains(p),
            Target::List => self.list_rect().contains(p),
            Target::Dropdown => self.dropdown_trigger().contains(p),
            Target::Selector => self.selector_trigger().contains(p),
            Target::TextBox => self.textbox_rect().contains(p),
            Target::PasswordBox => self.password_rect().contains(p),
            Target::CheckBox => self.checkbox_rect().contains(p),
            Target::NumberUp => self
                .number
                .up_button_rect(&self.theme, self.number_rect())
                .contains(p),
            Target::NumberDown => self
                .number
                .down_button_rect(&self.theme, self.number_rect())
                .contains(p),
            Target::AutoSuggest => self.suggest_rect().contains(p),
            Target::Slider => self.slider.hit_test(self.slider_rect(), p),
            Target::CommandBar => self.command_bar_rect().contains(p),
            Target::VirtualList => self.virtual_list_rect().contains(p),
        };
        if !hit_now {
            // A1：Switch 释放到轨道外 = 取消拖动（不 commit）
            if t == Target::Switch {
                self.switch.cancel();
            }
            // Slider 释放到命中区外 = 结束拖动
            if t == Target::Slider {
                self.slider.release();
            }
            self.update_hover(p);
            return;
        }

        match t {
            Target::Nav(_) | Target::Catalog(_) | Target::Theme => {}
            Target::Button | Target::Accent | Target::Icon => {
                // 还原悬停态（若仍在其上）
                self.clear_hover();
                self.update_hover(p);
                if t == Target::Accent {
                    self.dialog.show();
                }
            }
            Target::Switch => {
                // A1：release 提交拖动结果（未拖动 = 点动 toggle；拖动 = 按 knob 过半判）
                let _ = self.switch.release();
            }
            Target::Slider => {
                self.slider.release();
            }
            Target::Tabs => {
                if let Some(i) = self.tabs.tab_at(&self.engine, self.tabs_rect(), p) {
                    self.tabs.select(i);
                }
            }
            Target::List => {
                let rh = self.list.row_height(&self.theme);
                let idx = ((p.y - self.list_rect().origin.y + self.list.scroll) / rh) as usize;
                if idx < self.list.rows.len() {
                    self.list.select(Some(idx));
                }
            }
            Target::Dropdown => {
                self.dropdown.toggle(self.dropdown_panel());
            }
            Target::Selector => {
                self.selector.toggle(self.selector_panel());
            }
            Target::TextBox | Target::PasswordBox | Target::AutoSuggest => {
                // 已在 press 聚焦；release 无需动作
            }
            Target::CheckBox | Target::NumberUp | Target::NumberDown | Target::CommandBar => {}
            Target::VirtualList => {
                // press 已选中；release 无需额外动作
            }
        }
        self.update_hover(p);
    }

    // ── 分页渲染 ────────────────────────────────────────────────────────
    //
    // 参照 WinUI-Gallery / UWP NavigationView：Frame 内一次只渲染当前页内容，
    // 不同页承载不同关注点，避免"一屏塞满所有控件"的视觉混乱。
    //
    // Popups（Dropdown / Selector）触发器与弹层仅在 Controls 页画；Dialog 是
    // 应用级模态，独立于页栈，`render()` 顶层统一处理。

    /// DesignTokens 页：主题调色板 —— UWP DesignTokens 参考的最小可视化。
    /// 每个 token 一行：色块 + 名字 + hex。竖排，Ui 原语驱动。
    fn render_page_tokens(&self, _engine: &TextEngine, content: Rect, scene: &mut Scene) {
        let colors = &self.theme.colors;
        let entries = palette(&self.theme);
        let label_style = self.theme.typography.caption;
        let name_style = self.theme.typography.body;
        let gap = 24.0;
        let col_w = (content.size.width - gap) / 2.0;
        let row_h = 44.0;
        let rows = (entries.len() as f32 / 2.0).ceil();
        let card = Rect::new(
            content.origin.x - 16.0,
            content.origin.y - 40.0,
            content.size.width + 32.0,
            rows * row_h + 56.0,
        );
        scene.stroke_rounded_rect(colors.divider, card, 1.0, kanesumi_core::CornerRadius::Slight);
        scene.text(
            "颜色 · ThemeColor 令牌".into(),
            Rect::new(card.origin.x + 16.0, card.origin.y + 10.0, 320.0, label_style.line_height),
            colors.on_surface_variant,
            label_style,
            TextAlign::Left,
        );
        // 色块 + 名称 + 十六进制：两列排布，色块描边让纯黑 / 近黑的 background 也能看见。
        for (i, entry) in entries.iter().enumerate() {
            let col = (i % 2) as f32;
            let row = (i / 2) as f32;
            let x = content.origin.x + col * (col_w + gap);
            let y = content.origin.y + row * row_h;
            let swatch = Rect::new(x, y + 6.0, 32.0, 32.0);
            scene.fill_rect(entry.color, swatch);
            scene.stroke_rect(colors.divider, swatch, 1.0);
            scene.text(
                entry.name.into(),
                Rect::new(x + 44.0, y + 4.0, col_w - 44.0, name_style.line_height),
                colors.on_surface,
                name_style,
                TextAlign::Left,
            );
            let hex = format!(
                "#{:02X}{:02X}{:02X}",
                (entry.color.r * 255.0).round() as u8,
                (entry.color.g * 255.0).round() as u8,
                (entry.color.b * 255.0).round() as u8
            );
            scene.text(
                hex,
                Rect::new(x + 44.0, y + 24.0, col_w - 44.0, label_style.line_height),
                colors.on_surface_variant,
                label_style,
                TextAlign::Left,
            );
        }

        // 文字层级：三档真实样式各排一行，直观看到字号 / 行高 / 字重。
        let type_card = Rect::new(
            content.origin.x - 16.0,
            card.bottom() + 24.0,
            content.size.width + 32.0,
            56.0 + 28.0 + 22.0 + 18.0 + 24.0,
        );
        scene.stroke_rounded_rect(
            colors.divider,
            type_card,
            1.0,
            kanesumi_core::CornerRadius::Slight,
        );
        scene.text(
            "文字层级 · MetroTypography".into(),
            Rect::new(
                type_card.origin.x + 16.0,
                type_card.origin.y + 10.0,
                320.0,
                label_style.line_height,
            ),
            colors.on_surface_variant,
            label_style,
            TextAlign::Left,
        );
        let mut y = type_card.origin.y + 40.0;
        for (text, style) in [
            ("标题 22 / 28 · 页面级标题", self.theme.typography.title),
            ("正文 15 / 22 · 声明的界面在任意窗口尺寸下保持同一秩序", self.theme.typography.body),
            ("说明 13 / 18 · 颜色与字级全部走主题令牌", self.theme.typography.caption),
        ] {
            scene.text(
                text.into(),
                Rect::new(
                    type_card.origin.x + 16.0,
                    y,
                    type_card.size.width - 32.0,
                    style.line_height,
                ),
                colors.on_surface,
                style,
                TextAlign::Left,
            );
            y += style.line_height + 8.0;
        }

    }

    /// Animation 页：ProgressBar（不确定）+ ProgressRing（不确定）—— 两个
    /// UWP 时代运动的代表控件，各自演示 sokuou 时长与 UWP 缓动。
    fn render_page_animation(&self, engine: &TextEngine, content: Rect, scene: &mut Scene) {
        use kanesumi_structure::{LayoutDirection, Ui};
        let mut ui = Ui::new(content, LayoutDirection::Vertical).with_spacing(28.0);

        // Bar 段：标签 + Bar
        let label_style = self.theme.typography.body;
        let bar_label = ui.allocate(Size::new(content.size.width, label_style.line_height));
        scene.text(
            "ProgressBar · 不确定态".into(),
            bar_label,
            self.theme.colors.on_surface,
            label_style,
            TextAlign::Left,
        );
        let bar_rect = ui.allocate(Size::new(300.0, 4.0));
        self.bar.render(&self.theme, engine, bar_rect, scene);

        // Ring 段：标签 + Ring
        let ring_label = ui.allocate(Size::new(content.size.width, label_style.line_height));
        scene.text(
            "ProgressRing · 不确定态".into(),
            ring_label,
            self.theme.colors.on_surface,
            label_style,
            TextAlign::Left,
        );
        let ring_rect = ui.allocate(Size::new(32.0, 32.0));
        self.ring.render(&self.theme, ring_rect, scene);

        // 富文本：多 run 同行、各带样式 / 颜色 / 下划线，超宽自动换行。
        let colors = &self.theme.colors;
        let label = self.theme.typography.caption;
        let body = self.theme.typography.body;
        let bold = kanesumi_core::TextStyle::new(15.0, 22.0, kanesumi_core::FontWeight::Bold);
        let rich = Rect::new(
            content.origin.x,
            ring_rect.bottom() + 48.0,
            content.size.width,
            96.0,
        );
        scene.text(
            "富文本 · TextRun（样式 / 颜色 / 链接）".into(),
            Rect::new(rich.origin.x, rich.origin.y, 360.0, label.line_height),
            colors.on_surface_variant,
            label,
            TextAlign::Left,
        );
        let runs = vec![
            TextRun::new("Kanesumi", bold, colors.on_surface),
            TextRun::new(" 富文本：", body, colors.on_surface),
            TextRun::new("粗体片段", bold, colors.on_surface),
            TextRun::new("、普通正文与", body, colors.on_surface),
            TextRun::new("可点击链接", body, colors.primary).with_link(1),
            TextRun::new(
                " 在同一段落内连续排版，超过宽度自动换行；链接默认带下划线。",
                body,
                colors.on_surface,
            ),
        ];
        scene.rich_text(
            runs,
            Rect::new(
                rich.origin.x,
                rich.origin.y + 28.0,
                rich.size.width,
                64.0,
            ),
            TextAlign::Left,
            true,
            Some(3),
            TextOverflow::Ellipsis,
        );
    }

    /// Controls 页：所有交互控件的示范（按钮 / 开关 / Tabs / List / 菜单）。
    /// 使用现有的 rect helpers（button_rect / accent_rect / …）以保持既有测试有效。
    fn render_page_controls(&mut self, engine: &TextEngine, scene: &mut Scene) {
        let colors = &self.theme.colors;

        let actions = [self.button_rect(), self.accent_rect(), self.icon_rect()];
        let status = [self.switch_rect()];
        let menus = [self.dropdown_trigger(), self.selector_trigger()];
        let navigation = [self.tabs_rect()];
        let list = [self.list_rect()];
        let (left_col, right_col) = self.controls_columns();
        for (title, group, column) in [
            ("操作", &actions[..], left_col),
            ("状态", &status[..], left_col),
            ("菜单", &menus[..], left_col),
            ("导航", &navigation[..], right_col),
            ("列表", &list[..], right_col),
        ] {
            self.demo_section(scene, title, group, column);
        }

        self.button
            .render(&self.theme, engine, self.button_rect(), scene);
        self.accent
            .render(&self.theme, engine, self.accent_rect(), scene);
        self.icon
            .render(&self.theme, engine, self.icon_rect(), scene);
        self.switch
            .render(&self.theme, engine, self.switch_rect(), scene);
        self.tabs
            .render(&self.theme, engine, self.tabs_rect(), scene);
        self.list
            .render(&self.theme, engine, self.list_rect(), scene);

        // Dropdown 触发器（自绘）+ 弹层
        let dt = self.dropdown_trigger();
        scene.fill_rounded_rect(colors.surface, dt, self.theme.tokens.corner_radius);
        let style = TextStyle::new(14.0, 20.0, kanesumi_core::FontWeight::Normal);
        scene.text(
            "菜单".into(),
            Rect::new(
                dt.origin.x + 12.0,
                dt.origin.y + (dt.size.height - style.line_height) / 2.0,
                dt.size.width - 24.0 - 22.0,
                style.line_height,
            ),
            colors.on_surface,
            style,
            TextAlign::Left,
        );
        kanesumi_canvas::glyph::chevron_down(
            scene,
            Rect::new(
                dt.origin.x + dt.size.width - 22.0,
                dt.origin.y + (dt.size.height - 12.0) / 2.0,
                12.0,
                12.0,
            ),
            colors.on_surface,
        );
        if !self.selector.anim.is_visible() {
            self.selector.render(&self.theme, engine, self.selector_trigger(), self.screen(), scene);
        }
    }

    /// Input 页：文本输入控件全示范（TextBox / PasswordBox / CheckBox / NumberBox /
    /// AutoSuggestBox + CommandBarFlyout 浮出命令条）。参 CONTROL_SPEC §34–§38、§40。
    fn render_page_input(&mut self, engine: &TextEngine, scene: &mut Scene) {
        let style = self.theme.typography.body;
        let colors = &self.theme.colors;

        let text_group = [self.textbox_rect(), self.password_rect()];
        let value_group = [self.number_rect(), self.suggest_rect()];
        let choice_group = [self.checkbox_rect(), self.slider_rect()];
        let list_group = [self.virtual_list_rect()];
        let (left_col, right_col) = self.controls_columns();
        for (title, group, column) in [
            ("文本", &text_group[..], left_col),
            ("虚拟列表 · 滚轮浏览", &list_group[..], left_col),
            ("数值 / 建议", &value_group[..], right_col),
            ("选择", &choice_group[..], right_col),
        ] {
            self.demo_section(scene, title, group, column);
        }

        // TextBox
        self.textbox
            .render(&self.theme, engine, self.textbox_rect(), scene);

        // PasswordBox
        self.password
            .render(&self.theme, engine, self.password_rect(), scene);

        // CheckBox（右侧补充标签）
        self.checkbox
            .render(&self.theme, engine, self.checkbox_rect(), scene);
        // NumberBox
        self.number
            .render(&self.theme, engine, self.number_rect(), scene);

        // AutoSuggestBox
        self.suggest
            .render(&self.theme, engine, self.suggest_rect(), scene);

        // Slider（连续数值，参 CONTROL_SPEC §43）+ 值回显
        self.slider
            .render(&self.theme, engine, self.slider_rect(), scene);
        let sv = format!("{:.0}", self.slider.value);
        scene.text(
            sv,
            Rect::new(
                self.slider_rect().right() + 8.0,
                self.slider_rect().origin.y + self.slider_rect().size.height / 2.0
                    - style.line_height / 2.0,
                48.0,
                style.line_height,
            ),
            colors.on_surface_variant,
            style,
            TextAlign::Left,
        );

        // CommandBar 触发：选中文本框内容时，在选区下方浮出命令条
        let has_selection = self.textbox.focused && self.textbox.field.selection().is_some();
        if has_selection && !self.command_bar_open {
            // 提示：双击文本框全选后可看到命令条
        }
        // CommandBar 结果回显
        if let Some(msg) = &self.command_result {
            scene.text(
                msg.clone(),
                self.command_result_rect(),
                colors.on_surface,
                style,
                TextAlign::Left,
            );
        }

        // 虚拟化长列表（MetroRepeater + MetroScrollView 引擎演示）
        let vrect = self.virtual_list_rect();
        self.virtual_list.viewport_size = vrect.size;
        self.virtual_list.content_size =
            Size::new(vrect.size.width, self.virtual_repeater().content_length());
        self.virtual_list.update(0.0);

        // 边框 + 视口裁剪
        scene.stroke_rect(colors.divider, vrect, 1.0);
        scene.push_clip(vrect);
        let repeater = self.virtual_repeater();
        if let Some((first, last)) =
            repeater.visible_range(vrect.size.height, self.virtual_list.offset)
        {
            for i in first..=last {
                let mut row = repeater.item_rect(i, vrect.size, self.virtual_list.offset);
                row.origin.x += vrect.origin.x;
                row.origin.y += vrect.origin.y;
                let selected = self.virtual_selected == Some(i);
                if selected {
                    // 行选中底 = 令牌（与 MetroList 同款），不再重复书写 0.60。
                    scene.fill_rect(colors.selection_tint, row);
                }
                scene.text(
                    format!("项目 {i} · 虚拟化条目"),
                    Rect::new(
                        row.origin.x + 12.0,
                        row.origin.y + (40.0 - style.line_height) / 2.0,
                        row.size.width - 24.0,
                        style.line_height,
                    ),
                    colors.on_surface,
                    style,
                    TextAlign::Left,
                );
            }
        }
        scene.pop_clip();
        // 滚动条（可滚时显示）
        if self.virtual_list.scrollbar_visible() {
            let track = self.virtual_list.scrollbar_track_rect();
            let track = Rect::new(
                vrect.origin.x + track.origin.x,
                vrect.origin.y + track.origin.y,
                track.size.width,
                track.size.height,
            );
            scene.fill_rect(colors.surface_variant, track);
            let thumb = self.virtual_list.scrollbar_thumb_rect();
            let thumb = Rect::new(
                vrect.origin.x + thumb.origin.x,
                vrect.origin.y + thumb.origin.y,
                thumb.size.width,
                thumb.size.height,
            );
            scene.fill_rect(
                colors
                    .on_surface_variant
                    .with_alpha(self.theme.indication.base_medium),
                thumb,
            );
        }
    }

    /// Structure 页：MetroShell 微缩演示 —— 顶部 AppBar + 内容区。
    /// 用现成 `MetroShell::render` 在内容 rect 内画一个"页中页"。
    fn render_page_structure(&self, _engine: &TextEngine, _content: Rect, scene: &mut Scene) {
        let colors = &self.theme.colors;
        let inner = self.structure_split_rect();
        let (left, right) = self.split.panes(inner);

        // 左栏：文件树（选中行强调低透 + 图标占位块）。
        scene.fill_rect(colors.surface, left);
        let row_h = 36.0;
        let style = self.theme.typography.body;
        let caption = self.theme.typography.caption;
        for (i, name) in ["项目", "图片", "文档", "下载", "归档"].iter().enumerate() {
            let row = Rect::new(
                left.origin.x + 8.0,
                left.origin.y + 8.0 + i as f32 * row_h,
                (left.size.width - 16.0).max(0.0),
                row_h,
            );
            if i == 0 {
                scene.fill_rect(colors.selection_tint.with_alpha(0.35), row);
            }
            scene.fill_rect(
                colors.on_surface_variant.with_alpha(0.5),
                Rect::new(row.origin.x + 6.0, row.origin.y + 10.0, 16.0, 16.0),
            );
            scene.text(
                (*name).into(),
                Rect::new(
                    row.origin.x + 32.0,
                    row.origin.y + (row_h - style.line_height) / 2.0,
                    (row.size.width - 36.0).max(0.0),
                    style.line_height,
                ),
                colors.on_surface,
                style,
                TextAlign::Left,
            );
        }

        // 右栏：文档预览。
        scene.fill_rect(colors.background, right);
        let pad = 24.0;
        let title_style = self.theme.typography.title;
        scene.text(
            "季度账单已生成".into(),
            Rect::new(right.origin.x + pad, right.origin.y + pad, (right.size.width - pad * 2.0).max(0.0), title_style.line_height),
            colors.on_surface,
            title_style,
            TextAlign::Left,
        );
        scene.text(
            "拖动分隔条调整左栏宽度 · 双击分隔条回到 50%".into(),
            Rect::new(
                right.origin.x + pad,
                right.origin.y + pad + 36.0,
                (right.size.width - pad * 2.0).max(0.0),
                caption.line_height,
            ),
            colors.on_surface_variant,
            caption,
            TextAlign::Left,
        );
        scene.text(
            "这是 Structure 页的两栏骨架：左栏固定最小宽度，右栏吃掉剩余空间；\n分隔条只在自身命中区响应，空白处照常穿透给子节点。\n办公与浏览器类应用可以直接用它搭导航 / 内容、列表 / 预览。".into(),
            Rect::new(
                right.origin.x + pad,
                right.origin.y + pad + 66.0,
                (right.size.width - pad * 2.0).max(0.0),
                style.line_height * 3.0 + 8.0,
            ),
            colors.on_surface,
            style,
            TextAlign::Left,
        );

        // 分隔条 + 外框。
        self.split.render(&self.theme, inner, scene);
        scene.stroke_rect(colors.divider, inner, 1.0);

        // 底部状态条。
        self.status
            .render(&self.theme, _engine, self.status_rect(), scene);
    }

    /// Window 页按钮矩形：最大化/还原、全屏/退出、最小化。
    fn window_buttons_rects(&self, content: Rect) -> [Rect; 3] {
        let w = 200.0;
        let h = 40.0;
        let gap = 16.0;
        let y = content.origin.y + 32.0;
        [
            Rect::new(content.origin.x + 32.0, y, w, h),
            Rect::new(content.origin.x + 32.0 + w + gap, y, w, h),
            Rect::new(content.origin.x + 32.0 + (w + gap) * 2.0, y, w, h),
        ]
    }

    /// Window 页：四个窗口操作 + 合成器回报的状态读数（M2 / tp-a3）。
    fn render_page_window(&self, _engine: &TextEngine, content: Rect, scene: &mut Scene) {
        let colors = &self.theme.colors;
        let style = self.theme.typography.body;
        let rects = self.window_buttons_rects(content);
        let labels = [
            if self.window_state.maximized { "还原" } else { "最大化" },
            if self.window_state.fullscreen { "退出全屏" } else { "全屏" },
            "最小化",
        ];
        for (r, label) in rects.iter().zip(labels) {
            scene.fill_rounded_rect(colors.surface, *r, self.theme.tokens.corner_radius);
            scene.stroke_rect(colors.divider, *r, 1.0);
            scene.text(
                label.into(),
                Rect::new(
                    r.origin.x,
                    r.origin.y + (r.size.height - style.line_height) / 2.0,
                    r.size.width,
                    style.line_height,
                ),
                colors.on_surface,
                style,
                TextAlign::Center,
            );
        }
        let state = format!(
            "合成器回报：maximized={}  fullscreen={}  activated={}  tiled={}\n内容尺寸：{:.0} × {:.0}",
            self.window_state.maximized,
            self.window_state.fullscreen,
            self.window_state.activated,
            self.window_state.tiled,
            self.window_state.width,
            self.window_state.height
        );
        scene.text(
            state,
            Rect::new(
                content.origin.x + 32.0,
                rects[0].bottom() + 32.0,
                (content.size.width - 64.0).max(0.0),
                style.line_height * 2.0 + 8.0,
            ),
            colors.on_surface_variant,
            style,
            TextAlign::Left,
        );
        scene.text(
            "请求经核心去重后下发；状态以合成器 configure 为准（可能被拒）。".into(),
            Rect::new(
                content.origin.x + 32.0,
                rects[0].bottom() + 96.0,
                (content.size.width - 64.0).max(0.0),
                style.line_height,
            ),
            colors.on_surface_variant,
            self.theme.typography.caption,
            TextAlign::Left,
        );
    }

    /// Editor 页编辑框矩形。
    fn editor_rect(&self, content: Rect) -> Rect {
        Rect::new(
            content.origin.x + 32.0,
            content.origin.y + 56.0,
            (content.size.width - 64.0).max(120.0),
            ((content.size.height - 88.0) * 0.55).max(80.0),
        )
    }

    /// Editor 页只读可选文字矩形（编辑框下方）。
    fn selectable_rect(&self, content: Rect) -> Rect {
        let top = self.editor_rect(content).bottom() + 44.0;
        Rect::new(
            content.origin.x + 32.0,
            top,
            (content.size.width - 64.0).max(120.0),
            (content.bottom() - 16.0 - top).max(48.0),
        )
    }

    /// Editor 页：多行文本编辑（换行 / 自动换行 / 纵向滚动 / 鼠标选区）。
    fn render_page_editor(&mut self, engine: &TextEngine, content: Rect, scene: &mut Scene) {
        let colors = &self.theme.colors;
        let caption = self.theme.typography.caption;
        let clip: String = self
            .system_clipboard
            .as_deref()
            .map(|t| t.chars().take(24).collect())
            .unwrap_or_else(|| "（空）".into());
        scene.text(
            format!("多行文本 · 回车换行 · 超宽自动折行 · 系统剪贴板：{clip}"),
            Rect::new(
                content.origin.x + 32.0,
                content.origin.y + 20.0,
                content.size.width - 64.0,
                caption.line_height,
            ),
            colors.on_surface_variant,
            caption,
            TextAlign::Left,
        );
        let rect = self.editor_rect(content);
        let style = MetroTextEditor::style(&self.theme);
        let inner = MetroTextEditor::body_rect(&self.theme, rect);
        self.editor.set_viewport_height(inner.size.height);
        self.editor
            .ensure_layout(engine, inner.size.width, style.size, style.line_height);
        self.editor.render(&self.theme, engine, rect, scene);

        let sr = self.selectable_rect(content);
        scene.text(
            "只读文本 · 拖动选中 · Ctrl+A 全选 · Ctrl+C 复制".into(),
            Rect::new(sr.origin.x, sr.origin.y - 24.0, sr.size.width, caption.line_height),
            colors.on_surface_variant,
            caption,
            TextAlign::Left,
        );
        let sstyle = self.theme.typography.caption;
        self.selectable
            .ensure_layout(engine, sr.size.width, sstyle.size, sstyle.line_height);
        self.selectable.render(&self.theme, sr, scene);
    }

    /// Structure 页两栏演示的几何（渲染与命中共用）。底部让出状态条。
    fn structure_split_rect(&self) -> Rect {
        let content = self.content_rect();
        let h = (content.size.height - 16.0 - kanesumi_controls::STATUS_BAR_HEIGHT - 8.0).max(120.0);
        Rect::new(
            content.origin.x + 8.0,
            content.origin.y + 8.0,
            (content.size.width - 16.0).max(120.0),
            h,
        )
    }

    /// Structure 页状态条矩形（内容区底部）。
    fn status_rect(&self) -> Rect {
        let content = self.content_rect();
        Rect::new(
            content.origin.x,
            content.bottom() - kanesumi_controls::STATUS_BAR_HEIGHT,
            content.size.width,
            kanesumi_controls::STATUS_BAR_HEIGHT,
        )
    }
}

// Gallery 暂留旧模型，迁移另立任务。
#[allow(deprecated)]
impl GalleryApp {
    /// 旧 App 路径的「选中即写主选区」：控件事件不经 TreeHost，故在此统一同步。
    fn sync_primary_selection(&mut self) {
        let text = match self.page {
            GalleryPage::Input => self.textbox.field.selected_text(),
            GalleryPage::Editor if self.selectable.focused => self.selectable.selected_text(),
            GalleryPage::Editor if self.editor.focused => self.editor.field.selected_text(),
            _ => String::new(),
        };
        if !text.is_empty() {
            self.pending_primary = Some(text);
        }
    }
}

impl App for GalleryApp {
    fn config(&self) -> &AppConfig {
        &self.config
    }

    fn appearance(&self) -> AppearancePack {
        self.appearance
    }

    fn clipboard_text(&self) -> Option<String> {
        self.system_clipboard.clone()
    }

    fn on_clipboard_text(&mut self, text: String) {
        self.system_clipboard = Some(text);
    }

    fn take_clipboard_copy(&mut self) -> Option<String> {
        self.pending_copy.take()
    }

    fn primary_text(&self) -> Option<String> {
        self.system_primary.clone()
    }

    fn on_primary_text(&mut self, text: String) {
        self.system_primary = Some(text);
    }

    fn take_primary_copy(&mut self) -> Option<String> {
        self.pending_primary.take()
    }

    fn take_drag_start(&mut self) -> Option<kanesumi_harness::element::DragStart> {
        self.pending_drag.take()
    }

    fn dnd_enter(
        &mut self,
        _pos: Point,
        _mimes: Vec<String>,
        actions: kanesumi_harness::element::DndActions,
    ) -> kanesumi_harness::element::DndActions {
        // 演示：整个内容区都可接收。源允许 Ask 时交给源应用决定（tp-b2b）；
        // 否则按复制接收。
        let dnd = kanesumi_harness::element::DndActions::ASK;
        if actions.contains(dnd) {
            dnd
        } else if actions.contains(kanesumi_harness::element::DndActions::COPY) {
            kanesumi_harness::element::DndActions::COPY
        } else {
            kanesumi_harness::element::DndActions::NONE
        }
    }

    fn dnd_over(
        &mut self,
        pos: Point,
        mimes: Vec<String>,
        actions: kanesumi_harness::element::DndActions,
    ) -> kanesumi_harness::element::DndActions {
        self.dnd_enter(pos, mimes, actions)
    }

    fn dnd_leave(&mut self) {}

    fn dnd_drop(&mut self, _pos: Point, mimes: Vec<String>) -> Option<String> {
        for want in ["text/uri-list", "text/plain;charset=utf-8", "UTF8_STRING", "text/plain"] {
            if let Some(m) = mimes.iter().find(|m| m.eq_ignore_ascii_case(want)) {
                return Some(m.clone());
            }
        }
        mimes.first().cloned()
    }

    /// tp-b2b：Ask 协商后的最终动作随 Drop 到达；状态行同时显示动作。
    fn dnd_drop_with_action(
        &mut self,
        pos: Point,
        mimes: Vec<String>,
        action: kanesumi_harness::element::DndActions,
    ) -> Option<String> {
        self.dnd_action = Some(action);
        self.dnd_drop(pos, mimes)
    }

    fn dnd_data(&mut self, mime: String, bytes: Vec<u8>) {
        // tp-b1b 的 uri-list 解析复用：拖入文件列表时显示每条 URI，而不是原始字节。
        let shown = if mime.eq_ignore_ascii_case("text/uri-list") {
            let uris = kanesumi_harness::parse_uri_list(&bytes);
            if uris.is_empty() {
                "（空 uri-list）".to_string()
            } else {
                uris.join("、")
            }
        } else {
            let text = String::from_utf8_lossy(&bytes);
            text.chars().take(120).collect()
        };
        let action = self
            .dnd_action
            .filter(|a| !a.is_empty())
            .map(|a| format!(" [{a:?}]"))
            .unwrap_or_default();
        self.command_result = Some(format!("拖入 {mime}{action}: {shown}"));
        self.dnd_action = None;
        self.dirty = true;
    }

    fn on_activate(&mut self, _platform_data: kanesumi_platform::app::lifecycle::PlatformData) {
        self.command_result = Some("激活（Activate）".into());
        self.dirty = true;
    }

    fn on_open(
        &mut self,
        uris: Vec<String>,
        _platform_data: kanesumi_platform::app::lifecycle::PlatformData,
    ) {
        if let Some(first) = uris.first() {
            self.command_result = Some(format!("打开: {first}"));
            self.dirty = true;
        }
    }

    fn on_activate_action(
        &mut self,
        name: String,
        params: Vec<kanesumi_platform::app::lifecycle::ActionParam>,
        _platform_data: kanesumi_platform::app::lifecycle::PlatformData,
    ) -> bool {
        // 演示：`echo` 回显参数；其余动作交回外壳记「未处理」。
        if name != "echo" {
            return false;
        }
        use kanesumi_platform::app::lifecycle::ActionParam;
        let shown = params
            .iter()
            .map(|p| match p {
                ActionParam::String(s) => s.clone(),
                ActionParam::Bool(b) => b.to_string(),
                ActionParam::Int(i) => i.to_string(),
                // NE 兜底（tp-x1）：新参数类型先以调试格式回显，演示不至于整段失效。
                other => format!("{other:?}"),
            })
            .collect::<Vec<_>>()
            .join(", ");
        self.command_result = Some(format!("动作 {name}: {shown}"));
        self.dirty = true;
        true
    }

    fn cursor_kind(&self, pos: Point) -> CursorKind {
        if self.catalog_open || !self.shell().body.contains(pos) {
            return CursorKind::Default;
        }
        if self.page == GalleryPage::Editor {
            let content = self.content_rect();
            if self.editor_rect(content).contains(pos)
                || self.selectable_rect(content).contains(pos)
            {
                return CursorKind::Text;
            }
        }
        if self.page == GalleryPage::Input {
            for rect in [
                self.textbox_rect(),
                self.password_rect(),
                self.number_rect(),
                self.suggest_rect(),
            ] {
                if rect.contains(pos) {
                    return CursorKind::Text;
                }
            }
        }
        CursorKind::Default
    }

    fn window_state_request(&self) -> Option<WindowStateRequest> {
        self.window_request
    }

    fn take_minimize_request(&mut self) -> bool {
        std::mem::take(&mut self.window_minimize)
    }

    fn on_window_state(&mut self, state: WindowState) {
        self.window_state = state;
        self.dirty = true;
    }

    fn theme(&self) -> MetroTheme {
        self.theme
    }

    fn font_path(&self) -> Option<std::path::PathBuf> {
        // 外壳从 KANESUMI_TEST_FONT 或系统字体查找；此处无需指定。
        None
    }

    /// S1 输入门控：悬停语义签名。覆盖所有「Move 会改变视觉」的状态，
    /// 不含指针坐标本身（否则签名永远变化、门控失效）。
    fn hover_signature(&self) -> Option<u64> {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.destination().hash(&mut h);
        self.hovered.hash(&mut h);
        self.list.hovered.hash(&mut h);
        self.list.selected.hash(&mut h);
        self.dropdown.hovered.hash(&mut h);
        self.dropdown
            .submenu_state()
            .map(|s| (s.parent, s.menu.hovered))
            .hash(&mut h);
        self.selector.hovered.hash(&mut h);
        self.command_bar.hovered.hash(&mut h);
        self.tile_hovered.hash(&mut h);
        (self.tile_page, self.tabs.hovered).hash(&mut h);
        (self.slider.state as u8).hash(&mut h);
        Some(h.finish())
    }

    fn next_wake_hint(&self) -> Option<f64> {
        (self.page == GalleryPage::Editor && self.editor.focused)
            .then(|| self.editor.next_blink_secs())
    }

    /// S3 按需重绘：脏标记 / 动画驱动窗口 / 弹层打开 → 渲染；静止 → 零提交。
    fn needs_redraw(&self) -> bool {
        self.dirty
            || self
                .animate_until
                .map(|t| std::time::Instant::now() < t)
                .unwrap_or(false)
            || self.any_popup_open()
            // 动画页的不确定进度条 / 环是持续动画：只有它们可见时才要求逐帧重绘，
            // 其它页面保持「静止零提交」的按需渲染（旧实现漏了这条 → 进度环只动第一帧）。
            || (self.page == GalleryPage::Animation
                && (self.bar.is_animating() || self.ring.is_animating()))
            || self.tabs.is_animating()
    }

    fn ime_focus(&self) -> Option<kanesumi_harness::ImeContext> {
        // Editor 页：多行编辑框自己的 IME 上下文（含光标矩形与周边文本）。
        if self.page == GalleryPage::Editor && self.editor.focused {
            let rect = self.editor_rect(self.content_rect());
            return Some(self.editor.ime_context(rect, &self.theme, &self.engine));
        }
        // 复用聚焦级联：TextBox / PasswordBox 提供 IME 上下文（含光标矩形）。
        match self.focused_input() {
            FocusedInput::TextBox => Some(self.textbox.ime_context(
                &self.theme,
                &self.engine,
                self.textbox_body_rect(),
            )),
            FocusedInput::Password => Some(self.password.ime_context(
                &self.theme,
                &self.engine,
                self.password_rect(),
            )),
            _ => None,
        }
    }

    // ── 全局应用菜单演示（AppMenu，参 harness appmenu 模块）────────────────

    fn app_menu(&self) -> Option<kanesumi_harness::MenuTree> {
        use kanesumi_harness::{MenuItem, MenuTree};
        // 声明式菜单树：File / View / Help。外壳自动完成 D-Bus 服务 + Wayland 绑定。
        let mut tree = MenuTree::new();
        tree.push(
            MenuItem::submenu(MENU_FILE, "文件")
                .push(MenuItem::item(MENU_FILE_ABOUT, "关于 Kanesumi Gallery"))
                .push(MenuItem::separator(MENU_FILE_SEP))
                .push(MenuItem::item(MENU_FILE_QUIT, "退出")),
        );
        tree.push(MenuItem::submenu(MENU_VIEW, "视图").push(MenuItem::check(
            MENU_VIEW_DEMO,
            "显示全局菜单演示",
            self.appmenu_checked,
        )));
        tree.push(
            MenuItem::submenu(MENU_HELP, "帮助").push(MenuItem::item(MENU_HELP_DOCS, "使用文档")),
        );
        Some(tree)
    }

    fn set_appmenu_handle(&mut self, handle: AppMenuHandle) {
        self.appmenu = Some(handle);
    }

    fn on_menu_command(&mut self, id: i32) {
        match id {
            MENU_FILE_ABOUT => log::info!("appmenu: 关于 Kanesumi Gallery"),
            MENU_FILE_QUIT => log::info!("appmenu: 退出（演示，不真正退出）"),
            MENU_VIEW_DEMO => {
                // 切换演示勾选，并同步到菜单（set_check 发 dbusmenu 信号刷新勾选）。
                self.appmenu_checked = !self.appmenu_checked;
                log::info!("appmenu: 显示全局菜单演示 -> {}", self.appmenu_checked);
                if let Some(h) = &self.appmenu {
                    h.set_check(MENU_VIEW_DEMO, self.appmenu_checked);
                }
            }
            MENU_HELP_DOCS => log::info!("appmenu: 使用文档（演示）"),
            _ => log::warn!("appmenu: 未知命令 id={id}"),
        }
    }

    // ── 右键菜单（ContextMenu 演示，参 CONTEXT_MENU_SPEC §Ⅵ） ────────────

    fn context_menu(&mut self, x: f32, y: f32) -> Option<Vec<kanesumi_controls::MenuItem>> {
        let _ = (x, y);
        Some(vec![
            // 目标感知：本演示在任意位置右键都出同一套「画布」菜单（含级联 + 分隔线）。
            kanesumi_controls::MenuItem::with_icon("复制", "📋"),
            kanesumi_controls::MenuItem::with_icon("粘贴", "📌"),
            kanesumi_controls::MenuItem::new("全选").separator(),
            kanesumi_controls::MenuItem::new("插入").with_submenu(vec![
                kanesumi_controls::MenuItem::new("文本").radio("insert"),
                kanesumi_controls::MenuItem::new("图片").radio("insert"),
                kanesumi_controls::MenuItem::new("表格").radio("insert"),
            ]),
            kanesumi_controls::MenuItem::new("删除"),
        ])
    }

    fn on_context_command(&mut self, path: &[usize]) {
        let name = match path {
            [0] => "复制",
            [1] => "粘贴",
            [2] => "全选",
            [3, 0] => "插入 > 文本",
            [3, 1] => "插入 > 图片",
            [3, 2] => "插入 > 表格",
            [4] => "删除",
            _ => "未知",
        };
        self.ctx_result = Some(format!("右键: {name}"));
        log::info!("context menu: {name}（path {path:?}）");
    }

    fn advance_clock(&mut self, dt: f64) {
        // 真实（未限幅）经过时间：动画据此按墙钟推进（参 ELEMENT_TREE §帧调度）。
        self.anim_dt = Some(dt);
    }

    fn update(&mut self, dt: f64) {
        // 动画用外壳注入的真实 dt；测试 / 旧路径无注入时回退到传入 dt。
        let dt = self.anim_dt.take().unwrap_or(dt);
        // 右键菜单动画由 harness 推进（`Shell::ctx_menu.update`），App 无需自持。
        self.switch.update(dt);
        self.bar.update(dt);
        self.ring.update(dt);
        if self.editor.update(dt) && self.page == GalleryPage::Editor {
            self.dirty = true;
        }
        self.dropdown.update(dt);
        self.selector.update(dt);
        self.dialog.update(dt);
        // V17：TabRow 选中管道滑行 + 文字色 crossfade 需每帧推进
        self.nav.update(dt);
        self.tabs.update(dt);
        // 输入控件
        self.textbox.update(dt);
        self.password.update(dt);
        // TextCommandBarFlyout 反应式弹出：TextBox 有非空选区 → 打开；无选区 → 关闭。
        // 对齐 UWP 契约（drag-select / Ctrl+A 均可触发；单纯聚焦不触发）。
        let has_selection = self
            .textbox
            .field
            .selection()
            .map(|(lo, hi)| hi > lo)
            .unwrap_or(false);
        if has_selection && !self.command_bar_open {
            self.command_bar
                .open(self.command_bar_anchor(), self.screen());
            self.command_bar_open = true;
        } else if !has_selection && self.command_bar_open {
            self.command_bar.close();
            self.command_bar_open = false;
        }
        self.command_bar.update(dt);
        // 虚拟化长列表平滑滚动
        self.virtual_list.update(dt);
        // S3 按需重绘：弹层打开期间持续置脏（开/关动画逐帧呈现）。
        self.mark_animating();
        // 旧 App 路径的「选中即写主选区」：handle_input 有早退分支，放在每帧 update
        // 收口，任何路径的选区变化都能同步到系统 primary。
        self.sync_primary_selection();
    }

    fn handle_input(&mut self, event: InputEvent) {
        // 右键菜单路由已由 harness 接管（`App::context_menu` / `on_context_command`，
        // 参 CONTEXT_MENU_SPEC §Ⅵ.2）——本处不再处理右键，右键按下不会到达这里。
        // S3：除纯 Move 外皆为交互事件（按下/释放/滚轮/按键/IME）→ 置脏 + 动画窗口。
        let interactive = !matches!(&event, InputEvent::PointerMoved { .. });
        // 旧 Scroll 是即时像素增量；带来源的 ScrollInput 才交平滑滚动器。
        let legacy_scroll = matches!(&event, InputEvent::Scroll { .. });
        match event {
            InputEvent::PointerMoved { x, y } => {
                self.update_hover(Point::new(x, y));
                if let Some((start, text)) = self.drag_arm.take() {
                    let p = Point::new(x, y);
                    if (p.x - start.x).hypot(p.y - start.y)
                        >= kanesumi_core::interaction::DRAG_THRESHOLD_PX
                    {
                        let mut data = kanesumi_harness::element::DragData::new(
                            kanesumi_harness::element::DndActions::COPY
                                | kanesumi_harness::element::DndActions::ASK,
                        );
                        data.set("text/plain;charset=utf-8", text.into_bytes());
                        self.pending_drag = Some(kanesumi_harness::element::DragStart::new(data));
                        // 拖出请求要等下一轮 poll_dnd 下发；主循环空闲时阻塞在 dispatch，
                        // 不置脏 + 不唤醒就要等到下一次输入事件（无头验收实测卡在松开之后）。
                        log::debug!("拖出候选已就绪，等外壳下一轮取走");
                        self.dirty = true;
                        kanesumi_harness::wake::request();
                    } else {
                        self.drag_arm = Some((start, text));
                    }
                }
            }
            InputEvent::PointerPressed { x, y, button, .. } => {
                if button == PointerButton::Middle
                    && !self.catalog_open
                    && self.shell().body.contains(Point::new(x, y))
                    && self.page == GalleryPage::Input
                    && self.textbox_rect().contains(Point::new(x, y))
                    && let Some(text) = self.system_primary.clone()
                {
                    // Linux 惯例：中键把主选区插到当前光标。
                    self.textbox.field.insert_str(&text);
                    self.dirty = true;
                }
                if button == PointerButton::Left {
                    let p = Point::new(x, y);
                    self.press(p);
                    // 按下在文本框内且已有文本 → 记候选，移动超过阈值后拖出。
                    if !self.catalog_open
                        && self.shell().body.contains(p)
                        && self.page == GalleryPage::Input
                        && self.textbox_rect().contains(p)
                        && !self.textbox.field.text().is_empty()
                    {
                        self.drag_arm = Some((p, self.textbox.field.text()));
                    }
                }
            }
            InputEvent::PointerReleased { x, y, button, .. } => {
                if button == PointerButton::Left {
                    self.release(Point::new(x, y));
                    self.drag_arm = None;
                }
            }
            InputEvent::Scroll { y, .. } | InputEvent::ScrollInput(ScrollInput { dy: y, .. }) => {
                // 内部列表、编辑器与外层页面各消费所在视口的滚动。
                let p = self.pointer_pos();
                let shell = self.shell();
                if shell.nav_contains(p) {
                    self.nav_scroll = (self.nav_scroll + y).clamp(0.0, shell.nav_scroll_limit());
                    self.update_hover(p);
                    self.dirty = true;
                    return;
                }
                if !shell.body.contains(p) {
                    return;
                }
                let content = self.content_rect();
                if !self.catalog_open && self.page == GalleryPage::Editor && self.editor_rect(content).contains(p) {
                    self.editor.scroll_by(y);
                    self.dirty = true;
                } else if !self.catalog_open && self.page == GalleryPage::Editor && self.selectable_rect(content).contains(p) {
                    self.selectable.scroll_by(y);
                    self.dirty = true;
                } else if !self.catalog_open && self.page == GalleryPage::Input && self.virtual_list_rect().contains(p) {
                    self.virtual_list.viewport_size = self.virtual_list_rect().size;
                    self.virtual_list.content_size = Size::new(
                        self.virtual_list_rect().size.width,
                        self.virtual_repeater().content_length(),
                    );
                    if legacy_scroll {
                        self.virtual_list.scroll_to(self.virtual_list.offset + y, false);
                    } else {
                        self.virtual_list.scroll_wheel(y);
                    }
                } else if !self.catalog_open && self.page == GalleryPage::Controls && self.list_rect().contains(p) {
                    self.list.scroll_by(&self.theme, self.list_rect().size.height, y);
                } else if !self.any_popup_open() {
                    let limit = (self.content_height(&shell) - shell.body.size.height).max(0.0);
                    self.body_scroll = (self.body_scroll + y).clamp(0.0, limit);
                    self.update_hover(p);
                    self.dirty = true;
                }
            }
            InputEvent::KeyPressed { key, modifiers, .. } => {
                use kanesumi_harness::Key as HarnessKey;
                if modifiers.ctrl && !self.dialog.is_visible() {
                    let current = match self.destination() {
                        Destination::Overview => 0,
                        Destination::Page(i) => i + 1,
                    };
                    let next = match key {
                        HarnessKey::PageUp => Some(current.saturating_sub(1)),
                        HarnessKey::PageDown => Some((current + 1).min(page_tree().len())),
                        _ => None,
                    };
                    if let Some(next) = next {
                        let destination = if next == 0 { Destination::Overview } else { Destination::Page(next - 1) };
                        self.open_destination(destination);
                        return;
                    }
                }
                if self.catalog_open && !self.dialog.is_visible() {
                    return;
                }
                // 键盘路由：聚焦的输入控件优先（TextBox / PasswordBox / NumberBox / AutoSuggestBox）
                let focused = self.focused_input();

                // Editor 页：只读文字优先（选中复制），其次多行编辑框。
                if self.page == GalleryPage::Editor && self.selectable.focused {
                    if let Some(req) = self.selectable.handle_key(key, &modifiers) {
                        self.pending_copy = Some(req.0.clone());
                        self.clipboard = req.0;
                    }
                    self.dirty = true;
                    return;
                }
                if self.page == GalleryPage::Editor && self.editor.focused {
                    if modifiers.ctrl {
                        match key {
                            HarnessKey::Char('a') | HarnessKey::Char('A') => {
                                self.editor.field.select_all();
                                self.editor.after_edit();
                            }
                            HarnessKey::Char('z') | HarnessKey::Char('Z') => {
                                if self.editor.field.undo() {
                                    self.editor.after_edit();
                                }
                            }
                            HarnessKey::Char('c') | HarnessKey::Char('C') => {
                                if let Some((s0, e0)) = self.editor.field.selection() {
                                    let t = self.editor.field.text();
                                    let sel: String =
                                        t.chars().skip(s0).take(e0.saturating_sub(s0)).collect();
                                    self.pending_copy = Some(sel.clone());
                                    self.clipboard = sel;
                                }
                            }
                            HarnessKey::Char('v') | HarnessKey::Char('V') => {
                                let text = self
                                    .system_clipboard
                                    .clone()
                                    .unwrap_or_else(|| self.clipboard.clone());
                                if !text.is_empty() {
                                    self.editor.field.insert_str(&text);
                                    self.editor.after_edit();
                                }
                            }
                            HarnessKey::Home => {
                                self.editor.field.place_caret(0);
                                self.editor.after_edit();
                            }
                            HarnessKey::End => {
                                let n = self.editor.field.len();
                                self.editor.field.place_caret(n);
                                self.editor.after_edit();
                            }
                            _ => return,
                        }
                        self.dirty = true;
                        return;
                    }
                    let mapped = match key {
                        HarnessKey::Char(c) => Some(TextInputKey::Char(c)),
                        HarnessKey::Space => Some(TextInputKey::Char(' ')),
                        HarnessKey::Enter => Some(TextInputKey::Enter),
                        HarnessKey::Backspace => Some(TextInputKey::Backspace),
                        HarnessKey::Delete => Some(TextInputKey::Delete),
                        HarnessKey::Left => Some(TextInputKey::Left),
                        HarnessKey::Right => Some(TextInputKey::Right),
                        HarnessKey::Up => Some(TextInputKey::Up),
                        HarnessKey::Down => Some(TextInputKey::Down),
                        HarnessKey::Home => Some(TextInputKey::Home),
                        HarnessKey::End => Some(TextInputKey::End),
                        HarnessKey::Escape => Some(TextInputKey::Escape),
                        _ => None,
                    };
                    if let Some(k) = mapped {
                        self.editor.handle_key(k, modifiers.shift);
                        self.dirty = true;
                    }
                    return;
                }
                // Ctrl 组合（宿主组合修饰键，参 harness `key_to_text_input` 契约）：
                // Ctrl+A/C/V/Z → 全选/复制/粘贴/撤销（App 内剪贴板；跨应用待 data_device）。
                // 仅对文本编辑控件生效；Ctrl 之外的组合（Ctrl+Tab 等）留待应用层扩展。
                if modifiers.ctrl {
                    match key {
                        HarnessKey::Char('a') | HarnessKey::Char('A') => {
                            if let Some(f) = self.focused_field_mut() {
                                f.select_all();
                            }
                            return;
                        }
                        HarnessKey::Char('z') | HarnessKey::Char('Z') => {
                            if let Some(f) = self.focused_field_mut() {
                                f.undo();
                            }
                            return;
                        }
                        HarnessKey::Char('c') | HarnessKey::Char('C') => {
                            if let Some(f) = self.focused_field()
                                && let Some((s, e)) = f.selection()
                            {
                                let t = f.text();
                                let sel: String =
                                    t.chars().skip(s).take(e.saturating_sub(s)).collect();
                                self.pending_copy = Some(sel.clone());
                                self.clipboard = sel;
                            }
                            return;
                        }
                        HarnessKey::Char('v') | HarnessKey::Char('V') => {
                            let text = self
                                .system_clipboard
                                .clone()
                                .unwrap_or_else(|| self.clipboard.clone());
                            if let Some(f) = self.focused_field_mut()
                                && !text.is_empty()
                            {
                                f.insert_str(&text);
                            }
                            return;
                        }
                        _ => {}
                    }
                }
                // 统一转 TextInputKey；Up/Down 保留给 suggest 导航，其余交给文本编辑。
                let mapped = match key {
                    HarnessKey::Char(c) => Some(TextInputKey::Char(c)),
                    HarnessKey::Space => Some(TextInputKey::Char(' ')),
                    HarnessKey::Enter => Some(TextInputKey::Enter),
                    HarnessKey::Backspace => Some(TextInputKey::Backspace),
                    HarnessKey::Escape => Some(TextInputKey::Escape),
                    HarnessKey::Tab => Some(TextInputKey::Tab),
                    HarnessKey::Left => Some(TextInputKey::Left),
                    HarnessKey::Right => Some(TextInputKey::Right),
                    HarnessKey::Up => Some(TextInputKey::Up),
                    HarnessKey::Down => Some(TextInputKey::Down),
                    HarnessKey::Home => Some(TextInputKey::Home),
                    HarnessKey::End => Some(TextInputKey::End),
                    HarnessKey::Delete => Some(TextInputKey::Delete),
                    HarnessKey::Insert
                    | HarnessKey::PageUp
                    | HarnessKey::PageDown
                    | HarnessKey::F(_) => None,
                    HarnessKey::Unknown(_) => None,
                    // 未知键不映射为编辑命令（行为不变）。
                    _ => None,
                };
                let Some(mapped) = mapped else {
                    return;
                };
                // IME 组合态激活时，可打印键归输入法（组合被打断由控件层处理）。
                if matches!(mapped, TextInputKey::Char(_))
                    && matches!(focused, FocusedInput::TextBox | FocusedInput::Password)
                    && (self.textbox.field.has_preedit() || self.password.field().has_preedit())
                {
                    return;
                }

                match focused {
                    FocusedInput::TextBox => {
                        self.textbox.handle_key(mapped);
                    }
                    FocusedInput::Password => {
                        self.password.handle_key(mapped);
                    }
                    FocusedInput::Number => {
                        self.number.handle_key(mapped);
                    }
                    FocusedInput::AutoSuggest => {
                        if let Some(action) = self.suggest.handle_key(mapped) {
                            use kanesumi_controls::AutoSuggestAction;
                            match action {
                                AutoSuggestAction::Commit(s) => {
                                    self.command_result = Some(format!("建议: {s}"));
                                    self.suggest.blur();
                                }
                                AutoSuggestAction::Dismiss => {}
                                _ => {}
                            }
                        }
                    }
                    FocusedInput::None => {}
                }
            }
            // 双击：演示无特殊语义（按下已照常处理），忽略。
            InputEvent::DoubleClick { .. } => {}
            InputEvent::Preedit { text, cursor_byte } => self.route_ime_preedit(text, cursor_byte),
            InputEvent::Commit { text } => self.route_ime_commit(text),
            InputEvent::DeleteSurrounding {
                before_bytes,
                after_bytes,
            } => self.route_ime_delete(before_bytes, after_bytes),
            InputEvent::PointerLeft => {
                // A1：指针离开窗口时若 Switch 正被拖动，取消（避免 knob 悬在中间）
                if self.pressed == Some(Target::Switch) {
                    self.switch.cancel();
                }
                if self.pressed == Some(Target::Slider) {
                    self.slider.release();
                }
                self.clear_hover();
                self.pressed = None;
                self.tile_hovered = None;
                self.tile_pressed = None;
                self.tile_nav_pressed = None;
                self.sync_tile_states();
            }
            // NE 兜底（tp-x1）：新增输入事件暂不处理，只记调试日志，避免下游穷举
            // 把事件族增长变成演示程序的编译错误。
            other => log::debug!("gallery 未处理输入事件：{other:?}"),
        }
        if interactive {
            self.mark_interactive();
        }
    }

    fn render(&mut self, engine: &TextEngine, size: Size) -> Scene {
        // 以当前视口为布局根约束（resize 后这里最先更新，命中/弹层随之同步）。
        self.viewport = size;
        // tp-b8 演示：视口变化才写（外壳在退出 / 失焦时统一 sync_all）。
        if self.persisted_size != Some(size)
            && let Some(s) = &self.settings
        {
            s.set_f64("window.width", size.width as f64);
            s.set_f64("window.height", size.height as f64);
            self.persisted_size = Some(size);
        }
        let mut scene = Scene::default();
        let colors = &self.theme.colors;

        // 背景
        scene.fill_rect(
            colors.background,
            Rect::new(0.0, 0.0, size.width, size.height),
        );

        let shell = self.shell();
        let body_limit = (self.content_height(&shell) - shell.body.size.height).max(0.0);
        self.nav_scroll = self.nav_scroll.min(shell.nav_scroll_limit());
        self.body_scroll = self.body_scroll.min(body_limit);
        let destination = self.destination();
        let nav_hovered = match self.hovered {
            Some(Target::Nav(destination)) => Some(NavHover::Destination(destination)),
            Some(Target::Theme) => Some(NavHover::Settings),
            _ => None,
        };
        self.gallery_acrylic
            .paint(&mut scene, &self.theme, shell.pane, self.appearance.window.backdrop);
        shell.paint_nav(
            &mut scene,
            &self.theme,
            engine,
            destination,
            nav_hovered,
            self.nav_scroll,
        );
        shell.paint_header(&mut scene, &self.theme, destination);

        let content = self.content_rect();
        scene.push_clip(shell.body);
        if self.catalog_open {
            let catalog_hovered = match self.hovered {
                Some(Target::Catalog(destination)) => Some(destination),
                _ => None,
            };
            shell.paint_catalog(&mut scene, &self.theme, engine, catalog_hovered, self.body_scroll);
        } else {
            match self.page {
                GalleryPage::DesignTokens => self.render_page_tokens(engine, content, &mut scene),
                GalleryPage::Animation => self.render_page_animation(engine, content, &mut scene),
                GalleryPage::Controls => self.render_page_controls(engine, &mut scene),
                GalleryPage::Input => self.render_page_input(engine, &mut scene),
                GalleryPage::Structure => self.render_page_structure(engine, content, &mut scene),
                GalleryPage::Tiles => self.render_page_tiles(engine, content, &mut scene),
                GalleryPage::Window => self.render_page_window(engine, content, &mut scene),
                GalleryPage::Editor => self.render_page_editor(engine, content, &mut scene),
            }
        }
        scene.pop_clip();

        // 页脚和内容裁剪互不相交，弹层最后画，免得菜单被滚动视口截断。
        // 目录页不保留页脚，让目录铺到窗口底；主题切换已收进侧栏设置行。
        if !self.catalog_open {
            let footer = shell.footer;
            // 先铺回窗口底色，再用 1px 分隔线把演示条与滚动内容切开 —— 否则窄窗里
            // 页脚按钮会像浮在末张卡片上。
            scene.fill_rect(self.theme.colors.background, footer);
            scene.fill_rect(
                self.theme.colors.divider,
                Rect::new(footer.origin.x, footer.origin.y, footer.size.width, 1.0),
            );
            let inner = footer.inset(
                0.0,
                self.theme.tokens.spacing.s8,
                0.0,
                self.theme.tokens.spacing.s8,
            );
            self.decl_rect = inner;
            let tree = self.decl_footer();
            let commands = self.decl_retained.update(&self.theme, engine, &tree, inner).0.to_vec();
            self.decl_hits = self.decl_retained.hits().iter().copied().filter_map(|mut hit| {
                hit.rect = hit.rect.intersect(inner)?;
                Some(hit)
            }).collect();
            scene.push_clip(inner);
            scene.commands.extend(commands);
            scene.pop_clip();
        } else {
            self.decl_rect = Rect::new(0.0, 0.0, 0.0, 0.0);
            self.decl_hits.clear();
        }

        if !self.catalog_open && self.page == GalleryPage::Controls {
            self.dropdown.render(&self.theme, engine, self.screen(), &mut scene);
            self.dropdown.render_submenu(&self.theme, engine, &mut scene);
            if self.selector.anim.is_visible() {
                self.selector.render(&self.theme, engine, self.selector_trigger(), self.screen(), &mut scene);
            }
        }
        if !self.catalog_open && self.page == GalleryPage::Input && self.command_bar_open {
            self.command_bar.render(&self.theme, engine, &mut scene);
        }

        // 对话框（最上层）—— 任何页都可见。accent 按钮触发（Controls 页），
        // 但状态存活于页切换（若用户在 Controls 页打开 Dialog，切到其它页仍看得见，
        // 与 UWP `ContentDialog` 行为一致：Dialog 是应用级模态，独立于 Frame 页栈）。
        self.dialog.render(
            &self.theme,
            engine,
            Rect::new(0.0, 0.0, size.width, size.height),
            &mut scene,
        );

        // 右键菜单由 harness 叠加渲染（App 内容之上），App 不绘制。

        // S3 按需重绘契约：render 与 commit 一一对应，此处清除脏标记。
        self.dirty = false;

        scene
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn find_font() -> Option<std::path::PathBuf> {
        if let Ok(p) = std::env::var("KANESUMI_TEST_FONT") {
            let p = std::path::PathBuf::from(p);
            if p.exists() {
                return Some(p);
            }
        }
        for p in [
            // 缺 Windows 路径时 find_font() 返回 None → 下面的 `find_font().unwrap()` 直接 panic，
            // 33 个交互测试在 Windows 上一律「红」而非「跳过」——测试等于不存在。
            // 首选雅黑（含 CJK，最接近 Source Han Sans SC 的覆盖），再退 Segoe UI。
            "C:/Windows/Fonts/msyh.ttc",
            "C:/Windows/Fonts/segoeui.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ] {
            let p = std::path::PathBuf::from(p);
            if p.exists() {
                return Some(p);
            }
        }
        None
    }

    pub(super) fn app() -> GalleryApp {
        GalleryApp::with_engine(TextEngine::load(find_font().unwrap()).unwrap())
    }

    /// 点击矩形中心：press + release。
    fn click(app: &mut GalleryApp, rect: Rect) {
        let p = Point::new(
            rect.origin.x + rect.size.width / 2.0,
            rect.origin.y + rect.size.height / 2.0,
        );
        app.handle_input(InputEvent::PointerPressed {
            x: p.x,
            y: p.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        app.handle_input(InputEvent::PointerReleased {
            x: p.x,
            y: p.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
    }

    #[test]
    fn switch_toggles_on_click() {
        let mut g = app();
        assert!(!g.switch.checked);
        // A1：Switch 有 header 后 track 位于宿主 rect 顶部偏下，center 已不在 track 上
        // → 点击 track 的实际中心（switch.track_rect）
        let track = g.switch.track_rect(g.switch_rect(), &g.theme);
        click(&mut g, track);
        assert!(g.switch.checked, "点击开关应切换");
        let track = g.switch.track_rect(g.switch_rect(), &g.theme);
        click(&mut g, track);
        assert!(!g.switch.checked);
    }

    /// 回归：动画页的不确定进度条 / 环必须持续要求重绘，否则只动第一帧就冻住。
    /// 回归：磁贴基调色必须不透明。`Color::from_hex` 的 8 位形态是 RRGGBBAA，
    /// 旧 demo 数据写 `0xFF_RRGGBB` 实际得到 alpha≈0.23——暗色下变暗、亮色下洗成
    /// 白字不可读的粉彩（2026-12-01 亮色验收发现）。
    #[test]
    fn demo_tiles_are_opaque() {
        for t in demo_tiles() {
            assert!(
                (t.base_color.a - 1.0).abs() < 0.001,
                "磁贴「{}」基调色 alpha={}",
                t.label,
                t.base_color.a
            );
        }
    }

    /// 窗口页按钮只设请求，不直接改状态；状态以合成器回报为准。
    /// Editor 页：点击聚焦 + 打字 + 回车换行 + 上下键走视觉行。
    #[test]
    fn editor_page_types_and_wraps() {
        use kanesumi_harness::{Key as HarnessKey, Modifiers as HarnessModifiers};
        let mut g = app();
        g.set_page(crate::GalleryPage::Editor);
        let rect = g.editor_rect(g.content_rect());
        click(&mut g, rect);
        assert!(g.editor.focused, "点击应聚焦");
        g.editor.set_text("");
        g.editor.after_edit();
        for c in "abc".chars() {
            g.handle_input(InputEvent::KeyPressed {
                key: HarnessKey::Char(c),
                modifiers: HarnessModifiers::NONE,
                repeat: false,
            });
        }
        g.handle_input(InputEvent::KeyPressed {
            key: HarnessKey::Enter,
            modifiers: HarnessModifiers::NONE,
            repeat: false,
        });
        g.handle_input(InputEvent::KeyPressed {
            key: HarnessKey::Char('d'),
            modifiers: HarnessModifiers::NONE,
            repeat: false,
        });
        assert_eq!(g.editor.text(), "abc\nd");
        assert!(g.editor.layout().lines.len() >= 2, "回车应切出第二行");
    }

    /// Editor 页只读文字：点击聚焦 → Ctrl+A → Ctrl+C 进本地剪贴板。
    #[test]
    fn selectable_text_select_all_and_copy() {
        use kanesumi_harness::{Key as HarnessKey, Modifiers as HarnessModifiers};
        let mut g = app();
        g.set_page(crate::GalleryPage::Editor);
        let rect = g.selectable_rect(g.content_rect());
        click(&mut g, rect);
        assert!(g.selectable.focused, "点击应聚焦只读文字");
        for key in [HarnessKey::Char('a'), HarnessKey::Char('c')] {
            g.handle_input(InputEvent::KeyPressed {
                key,
                modifiers: HarnessModifiers {
                    ctrl: true,
                    ..HarnessModifiers::NONE
                },
                repeat: false,
            });
        }
        assert!(g.clipboard.contains("renderer"), "复制内容：{}", g.clipboard);
    }

    /// 内容区语义光标：编辑框 / 输入框上是 I 形，其余默认。
    #[test]
    fn cursor_is_text_over_input_areas() {
        let mut g = app();
        g.set_page(crate::GalleryPage::Editor);
        let p = g.editor_rect(g.content_rect()).center();
        assert_eq!(g.cursor_kind(p), CursorKind::Text);
        g.set_page(crate::GalleryPage::Input);
        assert_eq!(g.cursor_kind(g.textbox_rect().center()), CursorKind::Text);
        assert_eq!(g.cursor_kind(Point::new(2.0, 2.0)), CursorKind::Default);
    }

    /// 系统剪贴板：收到新文本后 Ctrl+V 插入；Ctrl+C 产生复制请求。
    #[test]
    fn clipboard_paste_and_copy_requests() {
        use kanesumi_harness::{Key as HarnessKey, Modifiers as HarnessModifiers};
        let mut g = app();
        g.set_page(crate::GalleryPage::Editor);
        let rect = g.editor_rect(g.content_rect());
        click(&mut g, rect);
        g.editor.set_text("");
        g.editor.after_edit();
        g.on_clipboard_text("系统文本".into());
        g.handle_input(InputEvent::KeyPressed {
            key: HarnessKey::Char('v'),
            modifiers: HarnessModifiers {
                ctrl: true,
                ..HarnessModifiers::NONE
            },
            repeat: false,
        });
        assert_eq!(g.editor.text(), "系统文本");
        g.handle_input(InputEvent::KeyPressed {
            key: HarnessKey::Char('a'),
            modifiers: HarnessModifiers {
                ctrl: true,
                ..HarnessModifiers::NONE
            },
            repeat: false,
        });
        g.handle_input(InputEvent::KeyPressed {
            key: HarnessKey::Char('c'),
            modifiers: HarnessModifiers {
                ctrl: true,
                ..HarnessModifiers::NONE
            },
            repeat: false,
        });
        assert_eq!(g.take_clipboard_copy().as_deref(), Some("系统文本"));
    }

    #[test]
    fn window_page_buttons_set_requests() {
        let mut g = app();
        g.set_page(crate::GalleryPage::Window);
        let rects = g.window_buttons_rects(g.content_rect());
        click(&mut g, rects[0]);
        assert_eq!(g.window_state_request(), Some(WindowStateRequest::Maximized));
        click(&mut g, rects[2]);
        assert!(g.take_minimize_request(), "最小化是一次性动作");
        assert!(!g.take_minimize_request(), "取走后清空");
    }

    #[test]
    fn animation_page_keeps_requesting_frames() {
        let mut g = app();
        g.set_page(GalleryPage::Animation);
        g.dirty = false;
        assert!(g.needs_redraw(), "动画页应逐帧重绘");
        g.set_page(GalleryPage::Controls);
        // 切页会启动导航管道动画：走到稳态后再判空闲。
        for _ in 0..30 {
            g.nav.update(1.0 / 60.0);
        }
        g.dirty = false;
        assert!(!g.needs_redraw(), "静止的控件页不应空转重绘");
    }

    #[test]
    fn tabs_select_on_click() {
        let mut g = app();
        assert_eq!(g.tabs.selected, 0);
        // Demo 页签是应用形态：等宽三等分，第二格中心 = 1/2 宽处。
        let rect = g.tabs_rect();
        let p = Point::new(
            rect.origin.x + rect.size.width / 3.0 * 1.5,
            rect.origin.y + 20.0,
        );
        g.handle_input(InputEvent::PointerPressed {
            x: p.x,
            y: p.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        g.handle_input(InputEvent::PointerReleased {
            x: p.x,
            y: p.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        assert_eq!(g.tabs.selected, 1, "点击第二 tab 应选中");
    }

    #[test]
    fn list_selects_on_click() {
        let mut g = app();
        let (origin, rh) = (g.list_rect().origin, g.list.row_height(&g.theme));
        // 点击第 3 行（index 2）
        let p = Point::new(origin.x + 20.0, origin.y + 2.5 * rh);
        g.handle_input(InputEvent::PointerPressed {
            x: p.x,
            y: p.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        g.handle_input(InputEvent::PointerReleased {
            x: p.x,
            y: p.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        assert_eq!(g.list.selected, Some(2));
    }

    #[test]
    fn accent_button_opens_dialog() {
        let mut g = app();
        assert!(!g.dialog.is_visible());
        let r = g.accent_rect();
        click(&mut g, r);
        g.update(1.0);
        assert!(g.dialog.is_visible(), "点击 accent 按钮应打开对话框");
        // 对话框打开时点击任意处关闭（hide 后动画走完转 Closed）
        let r = g.switch_rect();
        click(&mut g, r);
        g.update(1.0);
        assert!(!g.dialog.is_visible());
    }

    #[test]
    fn dropdown_toggles_and_selects() {
        let mut g = app();
        assert!(!g.dropdown.anim.is_visible());
        let tr = g.dropdown_trigger();
        click(&mut g, tr);
        g.update(1.0);
        assert!(g.dropdown.anim.is_visible(), "点击触发器应展开菜单");
        // 点击面板第一项：关闭菜单（close 后动画走完转 Closed）
        let panel = g.dropdown_panel();
        let item = Point::new(panel.origin.x + 20.0, panel.origin.y + 10.0);
        g.handle_input(InputEvent::PointerPressed {
            x: item.x,
            y: item.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        g.handle_input(InputEvent::PointerReleased {
            x: item.x,
            y: item.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        g.update(1.0);
        assert!(!g.dropdown.anim.is_visible(), "点选菜单项应关闭");
    }

    #[test]
    fn selector_selects_item() {
        let mut g = app();
        let tr = g.selector_trigger();
        click(&mut g, tr);
        g.update(1.0);
        assert!(g.selector.anim.is_visible());
        let panel = g.selector_panel();
        let item = Point::new(panel.origin.x + 20.0, panel.origin.y + 40.0); // 第 2 行
        g.handle_input(InputEvent::PointerPressed {
            x: item.x,
            y: item.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        g.handle_input(InputEvent::PointerReleased {
            x: item.x,
            y: item.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        g.update(1.0);
        assert_eq!(g.selector.selected, Some(1), "应选中第 2 项");
        assert!(!g.selector.anim.is_visible());
    }

    #[test]
    fn render_produces_scene_with_text() {
        let mut g = app();
        let engine = g.engine.clone();
        let scene = g.render(&engine, Size::new(960.0, 600.0));
        assert!(!scene.commands.is_empty());
        let texts = scene
            .commands
            .iter()
            .filter(|c| matches!(c, kanesumi_canvas::SceneCommand::Text { .. }))
            .count();
        assert!(texts >= 4, "标题 + 各控件文本");
        // 侧栏材料和导航各自也发出位图命令，Share 的 SVG 契约由自己的槽位独立验证。
        let share = g.icon_rect();
        let images = scene
            .commands
            .iter()
            .filter(|c| {
                matches!(c, kanesumi_canvas::SceneCommand::Image { rect, .. }
                    if share.intersect(*rect) == Some(*rect))
            })
            .count();
        assert_eq!(images, 1, "Share 图标应为 SVG 位图");
    }

    #[test]
    fn scroll_over_list_scrolls_it() {
        let mut g = app();
        let before = g.list.scroll;
        // 指针移到列表视口内，向下滚动 2 格（100px）
        let center = g.list_rect().center();
        g.handle_input(InputEvent::PointerMoved {
            x: center.x,
            y: center.y,
        });
        g.handle_input(InputEvent::Scroll {
            x: 0.0,
            y: 100.0,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        assert!(
            g.list.scroll > before,
            "滚轮应滚动列表，before={before} after={}",
            g.list.scroll
        );
    }

    #[test]
    fn list_hover_tracks_row() {
        let mut g = app();
        let (origin, rh) = (g.list_rect().origin, g.list.row_height(&g.theme));
        // 悬停第 2 行
        g.handle_input(InputEvent::PointerMoved {
            x: origin.x + 20.0,
            y: origin.y + 1.5 * rh,
        });
        assert_eq!(g.list.hovered, Some(1), "悬停应命中第 2 行");
        // 移到列表外 → 清除
        g.handle_input(InputEvent::PointerMoved { x: 5.0, y: 5.0 });
        assert_eq!(g.list.hovered, None, "离开列表应清除悬停");
    }

    #[test]
    fn scroll_outside_list_is_ignored() {
        let mut g = app();
        g.handle_input(InputEvent::Scroll {
            x: 0.0,
            y: 100.0,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        assert_eq!(g.list.scroll, 0.0, "指针不在列表上时滚动无效");
    }

    #[test]
    fn declarative_footer_routes_click() {
        let mut g = app();
        // 渲染一帧 → 填充命中表
        let engine = g.engine.clone();
        let _ = g.render(&engine, Size::new(960.0, 600.0));
        assert!(!g.decl_hits.is_empty(), "声明式 footer 应有命中项");
        // 找到计数按钮（Custom(9001)）
        let hit = g
            .decl_hits
            .iter()
            .find(|h| h.action == kanesumi_controls::DeclAction::Custom(9001))
            .expect("应有点我+1 按钮");
        let center = hit.rect.center();
        let before = g.decl_count;
        g.handle_input(InputEvent::PointerPressed {
            x: center.x,
            y: center.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        g.handle_input(InputEvent::PointerReleased {
            x: center.x,
            y: center.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        assert_eq!(g.decl_count, before + 1, "声明式按钮点击应计数");
    }

    #[test]
    fn tiles_page_renders_tile_fills() {
        let Some(p) = find_font() else { return };
        let engine = TextEngine::load(p).unwrap();
        let mut g = app();
        g.page = GalleryPage::Tiles;
        g.nav.select(page_index(GalleryPage::Tiles));
        let scene = g.render(&engine, Size::new(960.0, 600.0));
        // 页 0 有 5 个磁贴（含 mini/standard/large）+ 2 个翻页按钮
        let fills = scene
            .commands
            .iter()
            .filter(|c| matches!(c, kanesumi_canvas::SceneCommand::FillRect { .. }))
            .count();
        assert!(fills >= 7, "磁贴底色 + 翻页按钮，实际 {fills}");
        // 相册 Large 磁贴的 Live 行
        assert!(
            scene.commands.iter().any(|c| matches!(
                c,
                kanesumi_canvas::SceneCommand::Text { content, .. } if content == "海边黄昏"
            )),
            "4×2 磁贴应渲染 Live 内容行"
        );
    }

    #[test]
    fn tiles_page_nav_switches_page() {
        let Some(p) = find_font() else { return };
        let engine = TextEngine::load(p).unwrap();
        let mut g = app();
        g.page = GalleryPage::Tiles;
        g.nav.select(page_index(GalleryPage::Tiles));
        let _ = g.render(&engine, Size::new(960.0, 600.0));
        assert_eq!(g.tile_page, 0);
        // 点下一页按钮
        let next = g.tile_nav_next_rect(g.content_rect());
        let c = next.center();
        g.handle_input(InputEvent::PointerPressed {
            x: c.x,
            y: c.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        g.handle_input(InputEvent::PointerReleased {
            x: c.x,
            y: c.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        assert_eq!(g.tile_page, 1, "点下一页应翻到页 1");
    }

    #[test]
    fn tiles_hover_sets_tile_state() {
        let Some(p) = find_font() else { return };
        let engine = TextEngine::load(p).unwrap();
        let mut g = app();
        g.page = GalleryPage::Tiles;
        g.nav.select(page_index(GalleryPage::Tiles));
        let _ = g.render(&engine, Size::new(960.0, 600.0));
        assert_eq!(g.tile_hovered, None);
        let r = g.tile_rects[0];
        let c = r.center();
        g.handle_input(InputEvent::PointerMoved { x: c.x, y: c.y });
        assert_eq!(g.tile_hovered, Some(0));
        assert_eq!(g.tiles[0].state, ControlState::Hovered);
    }

    #[test]
    fn nav_click_switches_page_from_tiles() {
        // V18 回归：Tiles 页早期 return 挡住 nav 分支 → 一进 Tiles 就切不回其它页。
        let mut g = app();
        g.page = GalleryPage::Tiles;
        g.nav.select(page_index(GalleryPage::Tiles));
        // 点 nav 第一项（DesignTokens）应能切回
        let nav = g.nav_rect();
        let w0 = g.nav.header_width(&g.engine, 0);
        let p = Point::new(
            nav.origin.x + w0 / 2.0,
            nav.origin.y + nav.size.height / 2.0,
        );
        g.handle_input(InputEvent::PointerPressed {
            x: p.x,
            y: p.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        g.handle_input(InputEvent::PointerReleased {
            x: p.x,
            y: p.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        assert_eq!(
            g.page,
            GalleryPage::DesignTokens,
            "从 Tiles 应能切到 DesignTokens"
        );
    }

    #[test]
    fn nav_click_switches_page() {
        let mut g = app();
        assert_eq!(g.page, GalleryPage::Controls, "首启进 Controls 页");
        assert_eq!(g.nav.selected, page_index(GalleryPage::Controls));
        // 点击第一个 nav tab（DesignTokens）
        let nav = g.nav_rect();
        let w0 = g.nav.header_width(&g.engine, 0);
        let p = Point::new(
            nav.origin.x + w0 / 2.0,
            nav.origin.y + nav.size.height / 2.0,
        );
        g.handle_input(InputEvent::PointerPressed {
            x: p.x,
            y: p.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        g.handle_input(InputEvent::PointerReleased {
            x: p.x,
            y: p.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        assert_eq!(
            g.page,
            GalleryPage::DesignTokens,
            "点 nav 第一项应切到 Tokens"
        );
        assert_eq!(g.nav.selected, 0);
    }

    #[test]
    fn catalog_and_side_rail_share_visible_navigation_geometry() {
        let mut g = app();
        g.show_catalog();
        let engine = g.engine.clone();
        let scene = g.render(&engine, Size::new(960.0, 600.0));
        let shell = g.shell();
        let card = shell.catalog_rect(page_index(GalleryPage::Controls), 0.0);
        assert!(matches!(
            g.hit_regular(card.center()),
            Some(Target::Catalog(Destination::Page(2)))
        ));
        assert!(scene.commands.iter().any(|command| {
            matches!(command, kanesumi_canvas::SceneCommand::Image { rect, .. } if *rect == shell.pane)
        }));
        click(&mut g, card);
        assert!(!g.catalog_open);
        assert_eq!(g.page, GalleryPage::Controls);
        g.handle_input(InputEvent::KeyPressed {
            key: kanesumi_harness::Key::PageDown,
            modifiers: kanesumi_harness::Modifiers { ctrl: true, ..kanesumi_harness::Modifiers::NONE },
            repeat: false,
        });
        assert_eq!(g.page, GalleryPage::Input);
        let home = Rect::new(0.0, shell.first_page_row().origin.y - 40.0, shell.pane.size.width, 40.0);
        click(&mut g, home);
        assert!(g.catalog_open);
    }

    #[test]
    fn compact_catalog_scroll_keeps_footer_and_navigation_clicks_separate() {
        let mut g = app();
        g.show_catalog();
        let engine = g.engine.clone();
        let _ = g.render(&engine, Size::new(320.0, 240.0));
        let shell = g.shell();
        assert!(shell.pane.intersect(shell.body).is_none());
        assert!(shell.body.intersect(shell.footer).is_none());
        let body = shell.body.center();
        g.handle_input(InputEvent::PointerMoved { x: body.x, y: body.y });
        g.handle_input(InputEvent::Scroll {
            x: 0.0,
            y: 10_000.0,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        let last_page = page_tree().len() - 1;
        let last_card = shell.catalog_rect(last_page, g.body_scroll);
        assert!(shell.body.contains(last_card.center()));
        assert!(g.hit_regular(shell.footer.center()).is_none());
        assert_eq!(g.hit_regular(last_card.center()), Some(Target::Catalog(Destination::Page(last_page))));
        click(&mut g, last_card);
        assert_eq!(g.page, GalleryPage::Editor);
        assert_eq!(g.body_scroll, 0.0);
    }

    #[test]
    fn catalog_has_no_footer_and_side_settings_toggles_theme() {
        let mut g = app();
        g.show_catalog();
        assert_eq!(g.shell().footer.size.height, 0.0, "目录页不保留页脚");
        let settings = g.shell().settings;
        assert_eq!(g.hit_regular(settings.center()), Some(Target::Theme));
        let before = g.theme;
        click(&mut g, settings);
        assert_ne!(g.theme, before, "侧栏设置行应切换主题");
    }

    #[test]
    fn appearance_pack_is_pinned_and_drives_control_radius() {
        let engine = TextEngine::load(find_font().unwrap()).unwrap();
        let win10 = GalleryApp::with_engine_and_appearance(engine.clone(), AppearancePack::win10());
        assert_eq!(win10.appearance.id, kanesumi_core::AppearanceId::Win10);
        let win11 = GalleryApp::with_engine_and_appearance(engine, AppearancePack::win11());
        assert_eq!(win11.appearance.id, kanesumi_core::AppearanceId::Win11);
        if std::env::var_os("KANESUMI_GALLERY_RADIUS").is_none() {
            assert_eq!(
                win11.theme.tokens.corner_radius,
                kanesumi_core::CornerRadius::Rounded(4)
            );
        }
    }

    #[test]
    fn appearance_env_selects_pack_and_defaults_win10() {
        assert_eq!(GalleryApp::resolve_appearance(None).id, AppearanceId::Win10);
        assert_eq!(
            GalleryApp::resolve_appearance(Some("win11")).id,
            AppearanceId::Win11
        );
        assert_eq!(
            GalleryApp::resolve_appearance(Some("breeze")).id,
            AppearanceId::Breeze
        );
        assert_eq!(
            GalleryApp::resolve_appearance(Some("unknown")).id,
            AppearanceId::Win10
        );
    }

    #[test]
    fn non_controls_page_ignores_widget_clicks() {
        let mut g = app();
        g.page = GalleryPage::DesignTokens;
        g.nav.select(page_index(GalleryPage::DesignTokens));
        // Button rect 是 Controls 页的控件；在 Tokens 页点它应无效。
        let rect = g.button_rect();
        // button 初态 = Normal
        let before = g.button.state;
        click(&mut g, rect);
        assert_eq!(
            g.button.state, before,
            "非 Controls 页 button 点击应不改状态"
        );
    }

    // ── Input 页 ──────────────────────────────────────────────────

    fn input_page(g: &mut GalleryApp) {
        g.page = GalleryPage::Input;
        g.nav.select(page_index(GalleryPage::Input));
    }

    #[test]
    fn textbox_focus_and_type_via_keyboard() {
        let mut g = app();
        input_page(&mut g);
        // 点击 TextBox 聚焦
        let r = g.textbox_rect();
        click(&mut g, r);
        assert!(g.textbox.focused, "点击文本框应聚焦");
        // 键盘输入
        g.handle_input(InputEvent::KeyPressed {
            key: kanesumi_harness::Key::Char('X'),
            modifiers: kanesumi_harness::Modifiers::NONE,
            repeat: false,
        });
        g.handle_input(InputEvent::KeyPressed {
            key: kanesumi_harness::Key::Char('Y'),
            modifiers: kanesumi_harness::Modifiers::NONE,
            repeat: false,
        });
        // 聚焦全选 → 输入替换内容
        assert!(g.textbox.field.text().ends_with("XY"), "输入应生效");
    }

    #[test]
    fn textbox_ctrl_shortcuts_work() {
        use kanesumi_harness::{Key as HarnessKey, Modifiers as HarnessModifiers};
        let mut g = app();
        input_page(&mut g);
        let r = g.textbox_rect();
        click(&mut g, r);
        assert!(g.textbox.focused);
        // Ctrl+A 全选 → Ctrl+C 复制到 App 剪贴板 → 移动光标 → Ctrl+V 粘贴
        let ctrl = HarnessModifiers {
            ctrl: true,
            ..HarnessModifiers::NONE
        };
        g.handle_input(InputEvent::KeyPressed {
            key: HarnessKey::Char('a'),
            modifiers: ctrl,
            repeat: false,
        });
        let field = &g.textbox.field;
        let sel = field.selection();
        assert!(sel.is_some(), "Ctrl+A 应产生选区");
        assert_eq!(sel.unwrap(), (0, field.text().len()), "Ctrl+A 应全选");
        // Ctrl+C
        g.handle_input(InputEvent::KeyPressed {
            key: HarnessKey::Char('c'),
            modifiers: ctrl,
            repeat: false,
        });
        let copied = g.clipboard.clone();
        assert_eq!(copied, g.textbox.field.text(), "Ctrl+C 应复制全部文本");
        // 移动光标到文本中间后 Ctrl+V 粘贴（插入而非替换）
        g.textbox.field.move_left(false);
        g.textbox.field.move_left(false);
        g.handle_input(InputEvent::KeyPressed {
            key: HarnessKey::Char('v'),
            modifiers: ctrl,
            repeat: false,
        });
        let text = g.textbox.field.text();
        assert!(
            text.len() > copied.len(),
            "Ctrl+V 应插入剪贴板文本（长度增长）"
        );
        // Ctrl+Z 撤销粘贴
        g.handle_input(InputEvent::KeyPressed {
            key: HarnessKey::Char('z'),
            modifiers: ctrl,
            repeat: false,
        });
        assert_eq!(
            g.textbox.field.text().len(),
            copied.len(),
            "Ctrl+Z 应撤销粘贴，回到原长度"
        );
        // Ctrl+A/C/V 不带修饰键时是普通字符输入
        let before_len = g.textbox.field.text().len();
        g.handle_input(InputEvent::KeyPressed {
            key: HarnessKey::Char('a'),
            modifiers: HarnessModifiers::NONE,
            repeat: false,
        });
        assert!(
            g.textbox.field.text().len() == before_len + 1,
            "无修饰键的 'a' 应作为字符输入（长度 +1）"
        );
    }

    #[test]
    fn slider_click_sets_value() {
        let mut g = app();
        input_page(&mut g);
        let r = g.slider_rect();
        // 点轨道中点 → 值约 50（吸附到 5 的倍数）
        let mid = Point::new(
            r.origin.x + r.size.width / 2.0,
            r.origin.y + r.size.height / 2.0,
        );
        g.handle_input(InputEvent::PointerPressed {
            x: mid.x,
            y: mid.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        g.handle_input(InputEvent::PointerReleased {
            x: mid.x,
            y: mid.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        assert!(
            (g.slider.value - 50.0).abs() <= 5.0,
            "中点 → 约 50，got {}",
            g.slider.value
        );
        assert_eq!(g.slider_value, format!("{:.0}", g.slider.value), "回显同步");
    }

    #[test]
    fn slider_drag_continues_and_releases() {
        let mut g = app();
        input_page(&mut g);
        let r = g.slider_rect();
        let y = r.origin.y + r.size.height / 2.0;
        // 按下左侧（低值）
        let left = Point::new(r.origin.x + 20.0, y);
        g.handle_input(InputEvent::PointerPressed {
            x: left.x,
            y: left.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        let v0 = g.slider.value;
        assert!(v0 < 20.0, "左侧按下 → 低值，got {v0}");
        // 拖动到右侧（高值）
        let right = Point::new(r.origin.x + r.size.width - 20.0, y);
        g.handle_input(InputEvent::PointerMoved {
            x: right.x,
            y: right.y,
        });
        assert!(
            g.slider.value > 70.0,
            "拖动到右侧 → 高值，got {}",
            g.slider.value
        );
        // 释放 → 拖动结束（再次 drag 无效）
        g.handle_input(InputEvent::PointerReleased {
            x: right.x,
            y: right.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        let settled = g.slider.value;
        g.handle_input(InputEvent::PointerMoved {
            x: r.origin.x + 10.0,
            y,
        });
        assert_eq!(g.slider.value, settled, "释放后拖动不再影响值");
    }

    #[test]
    fn slider_outside_hit_ignored() {
        let mut g = app();
        input_page(&mut g);
        let before = g.slider.value;
        // 点 slider 命中区外（其下方）
        let p = Point::new(
            g.slider_rect().origin.x + 40.0,
            g.slider_rect().bottom() + 6.0,
        );
        g.handle_input(InputEvent::PointerPressed {
            x: p.x,
            y: p.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        g.handle_input(InputEvent::PointerReleased {
            x: p.x,
            y: p.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        assert_eq!(g.slider.value, before, "命中区外点击不应改变值");
    }

    #[test]
    fn password_typing_masks() {
        let mut g = app();
        input_page(&mut g);
        let r = g.password_rect();
        click(&mut g, r);
        assert!(g.password.focused());
        g.handle_input(InputEvent::KeyPressed {
            key: kanesumi_harness::Key::Char('a'),
            modifiers: kanesumi_harness::Modifiers::NONE,
            repeat: false,
        });
        g.handle_input(InputEvent::KeyPressed {
            key: kanesumi_harness::Key::Char('b'),
            modifiers: kanesumi_harness::Modifiers::NONE,
            repeat: false,
        });
        assert_eq!(g.password.password(), "ab");
        assert_eq!(g.password.boxed.field.display_text(), "●●");
    }

    #[test]
    fn checkbox_toggles() {
        let mut g = app();
        input_page(&mut g);
        let before = g.checkbox.state;
        let r = g.checkbox_rect();
        click(&mut g, r);
        assert_ne!(g.checkbox.state, before, "点击复选框应切换状态");
    }

    #[test]
    fn number_step_up_down() {
        let mut g = app();
        input_page(&mut g);
        g.number.set_value(50.0);
        let up = g.number.up_button_rect(&g.theme, g.number_rect());
        click(&mut g, up);
        assert_eq!(g.number.value(), Some(55.0), "步进 5");
        let down = g.number.down_button_rect(&g.theme, g.number_rect());
        click(&mut g, down);
        click(&mut g, down);
        assert_eq!(g.number.value(), Some(45.0), "两次步退");
    }

    #[test]
    fn suggest_filters_on_typing() {
        let mut g = app();
        input_page(&mut g);
        let r = g.suggest_rect();
        click(&mut g, r);
        assert!(g.suggest.focused);
        // 输入"苹"（聚焦全选 → 替换）
        g.handle_input(InputEvent::KeyPressed {
            key: kanesumi_harness::Key::Char('苹'),
            modifiers: kanesumi_harness::Modifiers::NONE,
            repeat: false,
        });
        assert_eq!(g.suggest.shown, vec!["苹果"], "过滤建议");
    }

    // ── IME 路由（阶段 C，参 IME_WIRING_PLAN） ───────────────────

    #[test]
    fn ime_preedit_commit_flow_updates_textbox() {
        let mut g = app();
        input_page(&mut g);
        let r = g.textbox_rect();
        click(&mut g, r);
        assert!(g.textbox.focused);
        assert_eq!(g.textbox.field.text(), "Kanesumi");
        // 制造选区（点击定位光标已清选区；直接模拟 Ctrl+A 全选）
        g.textbox.field.select_all();
        assert_eq!(g.textbox.field.selection(), Some((0, 8)));
        // 组合态：preedit 不入 text
        g.handle_input(InputEvent::Preedit {
            text: "nǐ".into(),
            cursor_byte: Some(2),
        });
        assert_eq!(g.textbox.field.text(), "Kanesumi", "preedit 不改文本");
        assert!(g.textbox.field.has_preedit());
        assert_eq!(g.textbox.field.preedit(), "nǐ");
        // 提交：替换选区
        g.handle_input(InputEvent::Commit {
            text: "你好".into(),
        });
        assert_eq!(g.textbox.field.text(), "你好");
        assert!(!g.textbox.field.has_preedit(), "提交清组合态");
        // 空 preedit 清除组合态
        g.handle_input(InputEvent::Preedit {
            text: "x".into(),
            cursor_byte: None,
        });
        assert!(g.textbox.field.has_preedit());
        g.handle_input(InputEvent::Preedit {
            text: String::new(),
            cursor_byte: None,
        });
        assert!(!g.textbox.field.has_preedit(), "空 preedit 清除组合");
    }

    #[test]
    fn ime_events_route_to_focused_control_only() {
        let mut g = app();
        input_page(&mut g);
        let r = g.password_rect();
        click(&mut g, r);
        assert!(g.password.focused());
        g.handle_input(InputEvent::Preedit {
            text: "pass".into(),
            cursor_byte: None,
        });
        assert!(g.password.field().has_preedit(), "组合态路由到密码框");
        assert!(!g.textbox.field.has_preedit(), "TextBox 不受影响");
        g.handle_input(InputEvent::Commit {
            text: "hunter2".into(),
        });
        assert_eq!(g.password.password(), "hunter2");
        // 失焦后 IME 事件被忽略
        g.textbox.blur();
        g.password.blur();
        g.handle_input(InputEvent::Preedit {
            text: "zzz".into(),
            cursor_byte: None,
        });
        assert_eq!(g.textbox.field.preedit(), "", "无 IME 焦点控件不收组合态");
    }

    #[test]
    fn ime_delete_surrounding_removes_bytes() {
        let mut g = app();
        input_page(&mut g);
        let r = g.textbox_rect();
        click(&mut g, r);
        // 聚焦全选 "Kanesumi" → 先移动光标避免选区影响
        g.textbox.field.set_cursor(2);
        g.handle_input(InputEvent::DeleteSurrounding {
            before_bytes: 1,
            after_bytes: 1,
        });
        assert_eq!(g.textbox.field.text(), "Kesumi", "光标前后各删 1 字符");
    }

    #[test]
    fn ime_focus_exposes_surrounding_and_caret() {
        let mut g = app();
        input_page(&mut g);
        assert_eq!(g.ime_focus(), None, "无聚焦输入控件时无 IME 上下文");
        let r = g.textbox_rect();
        click(&mut g, r);
        let ctx = g.ime_focus().expect("TextBox 聚焦应返回上下文");
        assert_eq!(ctx.surrounding_before, "Kanesumi");
        assert!(ctx.caret_rect.size.width > 0.0);
        assert_eq!(ctx.content_hint, kanesumi_harness::ImeContentHint::Normal);
        // PasswordBox 聚焦 → Password 提示 + 不外发周边文本
        let pr = g.password_rect();
        click(&mut g, pr);
        let ctx = g.ime_focus().expect("PasswordBox 聚焦应返回上下文");
        assert_eq!(ctx.content_hint, kanesumi_harness::ImeContentHint::Password);
        assert!(ctx.surrounding_before.is_empty(), "密码不外发周边文本");
    }

    /// V22 契约：仅聚焦不弹命令条；有非空选区才弹（UWP TextCommandBarFlyout 行为）。
    #[test]
    fn command_bar_opens_only_on_selection_and_routes() {
        let mut g = app();
        input_page(&mut g);
        assert!(!g.command_bar_open);
        let tb = g.textbox_rect();
        click(&mut g, tb);
        assert!(!g.command_bar_open, "单纯聚焦不应弹命令条（V22 修正）");
        // 制造选区（模拟 Ctrl+A / drag-select 结果）→ update 反应式弹出
        g.textbox.field.select_all();
        g.update(1.0 / 60.0);
        assert!(g.command_bar_open, "有非空选区应弹命令条");
        // 点击 Copy 按钮（index 0）→ 记录动作
        let r = g.command_bar_rect();
        let copy_btn = Point::new(
            r.origin.x + kanesumi_controls::COMMANDBAR_BORDER + 0.5 * 40.0,
            r.origin.y + 20.0,
        );
        g.handle_input(InputEvent::PointerPressed {
            x: copy_btn.x,
            y: copy_btn.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        g.handle_input(InputEvent::PointerReleased {
            x: copy_btn.x,
            y: copy_btn.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        assert_eq!(g.command_result.as_deref(), Some("已复制"));
        assert!(!g.command_bar_open, "点命令按钮后关闭命令条");
    }

    /// 选区消失（如 Delete 或 place_caret）→ update 反应式关闭命令条。
    #[test]
    fn command_bar_closes_when_selection_clears() {
        let mut g = app();
        input_page(&mut g);
        let tb = g.textbox_rect();
        click(&mut g, tb);
        g.textbox.field.select_all();
        g.update(1.0 / 60.0);
        assert!(g.command_bar_open);
        // 再次点击 TextBox → place_caret 清 anchor → selection() = None
        click(&mut g, tb);
        g.update(1.0 / 60.0);
        assert!(!g.command_bar_open, "选区清空应关闭命令条");
    }

    #[test]
    fn dropdown_cascade_opens_submenu_on_hover() {
        let mut g = app();
        // Controls 页首启
        let tr = g.dropdown_trigger();
        click(&mut g, tr);
        g.update(1.0);
        assert!(g.dropdown.anim.is_visible());
        // 悬停"缩放"（index 3）→ 展开子菜单
        let r3 = g.dropdown.item_rect(3);
        let p = Point::new(r3.origin.x + 10.0, r3.origin.y + 10.0);
        g.handle_input(InputEvent::PointerMoved { x: p.x, y: p.y });
        assert!(
            g.dropdown.submenu_state().is_some(),
            "悬停嵌套项应展开子菜单"
        );
    }

    #[test]
    fn virtual_list_scrolls_and_selects() {
        let mut g = app();
        input_page(&mut g);
        let vrect = g.virtual_list_rect();
        let before = g.virtual_list.offset;
        // 滚轮滚动
        let center = vrect.center();
        g.handle_input(InputEvent::PointerMoved {
            x: center.x,
            y: center.y,
        });
        g.handle_input(InputEvent::Scroll {
            x: 0.0,
            y: 100.0,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        assert!(g.virtual_list.offset > before, "虚拟列表应滚动");
        // 点击第一可见行 → 选中
        let rel = Point::new(20.0, 10.0);
        let p = Point::new(vrect.origin.x + rel.x, vrect.origin.y + rel.y);
        g.handle_input(InputEvent::PointerPressed {
            x: p.x,
            y: p.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        g.handle_input(InputEvent::PointerReleased {
            x: p.x,
            y: p.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        assert!(g.virtual_selected.is_some(), "点击应选中虚拟化条目");
        // 按需保存真实光栅快照，便于核对滚动后的条目与选中态。
        if let Some(path) = std::env::var_os("KANESUMI_GALLERY_SCROLL_SNAPSHOT") {
            let engine = g.engine.clone();
            let size = g.viewport;
            kanesumi_harness::snapshot::render_png(
                &mut g, &engine, size, 1.0, 1, std::path::Path::new(&path),
            ).expect("滚动快照失败");
        }
    }

    #[test]
    fn virtual_list_render_clips_to_viewport() {
        let mut g = app();
        input_page(&mut g);
        let engine = g.engine.clone();
        let scene = g.render(&engine, Size::new(960.0, 600.0));
        // 1000 项列表只渲染 ~5 行可见 → Text 命令数远小于 1000
        let texts = scene
            .commands
            .iter()
            .filter(|c| matches!(c, kanesumi_canvas::SceneCommand::Text { content, .. } if content.starts_with("项目 ")))
            .count();
        assert!(
            texts > 0 && texts < 20,
            "虚拟化只渲染可见行，实际 {texts}（应 ~5-10）"
        );
        // 滚动条出现（可滚）
        assert!(g.virtual_list.scrollbar_visible(), "1000 项应显示滚动条");
    }

    #[test]
    fn dialog_button_press_records_result() {
        let mut g = app();
        // 打开对话框
        let r = g.accent_rect();
        click(&mut g, r);
        g.update(1.0);
        assert!(g.dialog.is_visible());
        assert_eq!(g.dialog_result, None);

        // 点击 Close 按钮（右下角）
        let screen = Rect::new(0.0, 0.0, 960.0, 600.0);
        let box_rect = g.dialog.box_rect(screen);
        let right = box_rect.origin.x + box_rect.size.width - 24.0;
        let button_y = box_rect.origin.y + box_rect.size.height - 24.0 - 32.0 + 16.0;
        let close_pos = Point::new(right - 65.0, button_y);
        g.handle_input(InputEvent::PointerPressed {
            x: close_pos.x,
            y: close_pos.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        g.handle_input(InputEvent::PointerReleased {
            x: close_pos.x,
            y: close_pos.y,
            button: PointerButton::Left,
            modifiers: kanesumi_harness::Modifiers::NONE,
        });
        assert_eq!(
            g.dialog_result,
            Some(kanesumi_controls::DialogButton::Close),
            "点击 Close 按钮应记录身份"
        );
        g.update(1.0);
        assert!(!g.dialog.is_visible(), "按钮点击后对话框关闭");
    }
}

#[cfg(test)]
mod structure_integration {
    use super::*;
    use crate::pages::GalleryPage;
    use kanesumi_structure::{MetroShell, Navigation};
    #[test]
    fn navigation_drives_shell_pages() {
        let mut nav: Navigation<GalleryPage> = Navigation::new(GalleryPage::DesignTokens);
        assert_eq!(*nav.current(), GalleryPage::DesignTokens);

        nav.navigate_to(GalleryPage::Controls);
        assert!(nav.is_transitioning());
        nav.set_transition_progress(1.0);
        assert_eq!(*nav.current(), GalleryPage::Controls);
        assert!(!nav.is_transitioning());

        assert!(nav.go_back());
        nav.set_transition_progress(1.0);
        assert_eq!(*nav.current(), GalleryPage::DesignTokens);
    }

    #[test]
    fn metro_shell_renders_chrome_with_theme() {
        let Some(p) = super::tests::find_font() else {
            return;
        };
        let engine = TextEngine::load(p).unwrap();
        let shell: MetroShell<GalleryPage> = MetroShell::new(GalleryPage::DesignTokens, "Ether");
        let mut scene = Scene::default();
        let content = shell.render(&engine, Rect::new(0.0, 0.0, 960.0, 600.0), &mut scene);
        assert_eq!(content.origin.x, 0.0);
        assert!(content.size.width > 0.0 && content.size.height > 0.0);
        assert!(scene.commands.iter().any(|c| matches!(
            c,
            kanesumi_canvas::SceneCommand::Text { content, .. } if content == "Ether"
        )));
    }

}

#[cfg(test)]
mod decl_integration {
    use super::tests::find_font;
    use kanesumi_canvas::text::TextEngine;
    use kanesumi_controls::{Decl, DeclAction, view};
    use kanesumi_core::MetroTheme;

    /// 声明式 UI 端到端：view! → render_decl → 命中 → 动作。
    #[test]
    fn declarative_button_renders_and_hits() {
        let Some(p) = find_font() else {
            return;
        };
        let engine = TextEngine::load(p).unwrap();
        let theme = MetroTheme::ether_dark();

        let tree: Decl = view! {
            Column {
                view!(Button { label: "打开对话框".to_string(), accent: true, action: DeclAction::OpenDialog }),
                view!(Button { label: "取消".to_string(), accent: false, action: DeclAction::Custom(1) })
            }
        };

        let (scene, hits) = kanesumi_controls::render_decl(
            &theme,
            &engine,
            &tree,
            kanesumi_core::Rect::new(0.0, 0.0, 200.0, 80.0),
        );
        assert!(!scene.commands.is_empty(), "渲染出命令");
        assert_eq!(hits.len(), 2, "两个按钮都可命中");
        assert_eq!(hits[0].action, DeclAction::OpenDialog);
        assert_eq!(hits[1].action, DeclAction::Custom(1));
        // V8 修复后：按钮取内在高度（line_height + 11 = 22 + 11 = 33），
        // 相邻按钮间加 Column 默认 spacing=8 —— 不再等分 80/2=40。
        let intr_h = kanesumi_controls::MetroButton::accent("")
            .measure(&engine, theme.typography.body)
            .height;
        assert!(
            (hits[0].rect.size.height - intr_h).abs() < 0.5,
            "按钮内在高度，实际 {}",
            hits[0].rect.size.height
        );
        assert!(
            (hits[1].rect.origin.y - (intr_h + 8.0)).abs() < 0.5,
            "第二按钮起点 = 第一按钮高 + spacing 8，实际 {}",
            hits[1].rect.origin.y
        );
    }

    /// 动作路由：命中表 → 触发（验证声明式 UI 与 App 逻辑的接线）。
    #[test]
    fn action_routes_to_app_behavior() {
        let Some(p) = find_font() else {
            return;
        };
        let engine = TextEngine::load(p).unwrap();
        let theme = MetroTheme::ether_dark();
        let tree: Decl = view! {
            Row {
                view!(Button { label: "打开".to_string(), accent: true, action: DeclAction::OpenDialog })
            }
        };
        let (_, hits) = kanesumi_controls::render_decl(
            &theme,
            &engine,
            &tree,
            kanesumi_core::Rect::new(0.0, 0.0, 200.0, 40.0),
        );
        // 模拟点击第一个命中矩形中心 → 应路由到 OpenDialog
        let hit = &hits[0];
        let center = hit.rect.center();
        let triggered = hit.rect.contains(center);
        assert!(triggered, "命中矩形应包含其中心");
        assert_eq!(hit.action, DeclAction::OpenDialog);
    }

}
