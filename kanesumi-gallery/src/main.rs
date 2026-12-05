// Gallery 入口。
//
// Linux：加载字体 → GalleryApp → harness Wayland+wgpu 外壳（daily driver，参 PLAN.md §4.4）。
// 非 Linux：纯逻辑 smoke（页树 + tokens + 控件 Scene 统计），保持跨平台可测。

/// 非 Linux 平台的字体查找（Windows / macOS smoke test 用）。
/// Linux 侧一律走 `kanesumi_harness::platform::find_font`，避免
/// Gallery 预加载字体与外壳实际加载字体不同源（V18 直接根因：
/// Gallery 用 DejaVu 量按钮宽度、外壳用 SourceHan 光栅化 → CJK 溢出 box）。
#[cfg(not(target_os = "linux"))]
fn find_font() -> Option<std::path::PathBuf> {
    if let Ok(p) = std::env::var("KANESUMI_TEST_FONT") {
        let p = std::path::PathBuf::from(p);
        if p.exists() {
            return Some(p);
        }
    }
    for p in [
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

#[cfg(target_os = "linux")]
fn main() {
    // V18：Gallery 预加载字体必须与 harness 外壳同源。旧代码 main.rs 自己
    // find_font 只查 DejaVu，harness 优先查 SourceHan —— 两处不一致时按钮
    // 用 DejaVu 量宽（CJK 走 .notdef 极窄）、harness 用 SourceHan 光栅化（CJK 正常宽），
    // 结果 "打开对话框" 溢出 box。此处直接委派 harness 的查找顺序。
    let font_path = kanesumi_harness::platform::find_font()
        .expect("未找到字体：设 KANESUMI_TEST_FONT");
    // 新外壳缺省关闭（dg-3 才翻缺省）：`KANESUMI_GALLERY_V2=1` 走 TreeApp 版。
    if kanesumi_gallery::env::v2_enabled() {
        let app = kanesumi_gallery::GalleryV2::new(
            kanesumi_gallery::GalleryV2::initial_from_env(),
            &kanesumi_gallery::env::theme_name(),
        );
        kanesumi_harness::platform::run(Box::leak(Box::new(kanesumi_harness::TreeHost::new(app))));
        return;
    }
    let app = kanesumi_gallery::GalleryApp::new(font_path);
    // tp-a7 帧负载驱动：`KANESUMI_GALLERY_DRIVE=scroll` 时，由应用自己向**同一条
    // `App::handle_input` 通路**发串行滚轮事件（参 testing::AppDriver 的注入方式）。
    // 为什么不在门外注指针：sway headless / KWin `--virtual` / mutter headless 都没有可用的
    // 无权限指针注入口（见 docs/third_party/reports/tp-a7.md §3），跨合成器可比要求输入源一致。
    // 缺省不设 → 行为与旧版完全一致。
    if std::env::var("KANESUMI_GALLERY_DRIVE").as_deref() == Ok("scroll") {
        let secs = std::env::var("KANESUMI_GALLERY_DRIVE_SECS")
            .ok()
            .and_then(|v| v.trim().parse::<f64>().ok())
            .filter(|v| *v > 0.0)
            .unwrap_or(10.0);
        let driven = drive::ScrollDriveApp::new(app, secs);
        kanesumi_harness::platform::run(Box::leak(Box::new(driven)));
    }
    // Box::leak → &'static mut GalleryApp → &mut dyn App（run 永不返回，生命周期合法）。
    kanesumi_harness::platform::run(Box::leak(Box::new(app)));
}

/// 帧负载驱动器（tp-a7 §3）：把 gallery 包一层，在固定时长内往 Input 页的长虚拟列表
/// 持续投滚轮事件，供门外脚本采集 render / raster / commit 的 p50 / p95 / max。
///
/// 转发面为什么这么大：`App` 是胖 trait，外壳只认 `&mut dyn App`；要保住 gallery 的全部
/// 现有行为，凡是 gallery 实现了的方法都得转发（本模块只加转发，不改实现）。
#[cfg(target_os = "linux")]
#[allow(deprecated)] // gallery 仍是旧 `App` 模型（参 kanesumi-gallery/src/app.rs 顶部豁免说明）。
mod drive {
    use kanesumi_canvas::Scene;
    use kanesumi_canvas::text::TextEngine;
    use kanesumi_controls::MenuItem;
    use kanesumi_core::{MetroTheme, Point, Size};
    use kanesumi_gallery::GalleryApp;
    use kanesumi_harness::element::DragStart;
    use kanesumi_harness::{
        App, AppConfig, AppMenuHandle, CursorKind, InputEvent, ImeContext, MenuTree, Modifiers,
        WindowState, WindowStateRequest,
    };
    use kanesumi_platform::app::lifecycle::PlatformData;

    /// 滚动时长（秒）之外再等这么久才退出：保证 perf 的 10 秒落盘点已经过。
    const EXIT_GRACE: f64 = 1.5;
    /// 每帧滚轮增量（逻辑像素）：48 一格，按 60 Hz 投递 ≈ 2880 px/s。
    const SCROLL_PER_FRAME: f32 = 48.0;
    /// 指针落点（相对窗口宽高的比例）：Input 页「虚拟列表 · 滚动浏览」卡片内。
    const POINTER_FRAC: (f32, f32) = (0.22, 0.82);

    pub struct ScrollDriveApp {
        inner: GalleryApp,
        started: std::time::Instant,
        secs: f64,
        size: Size,
        entered: bool,
    }

    impl ScrollDriveApp {
        pub fn new(inner: GalleryApp, secs: f64) -> Self {
            Self { inner, started: std::time::Instant::now(), secs, size: Size::new(960.0, 600.0), entered: false }
        }

        /// 推进：先让 gallery 自己 update，再按时间注入指针 / 滚轮，到点退出。
        fn tick_drive(&mut self) {
            let t = self.started.elapsed().as_secs_f64();
            if !self.entered && t > 0.3 {
                let p = Point::new(self.size.width * POINTER_FRAC.0, self.size.height * POINTER_FRAC.1);
                self.inner.handle_input(InputEvent::PointerMoved { x: p.x, y: p.y });
                self.entered = true;
            }
            if self.entered && t <= self.secs {
                self.inner.handle_input(InputEvent::Scroll {
                    x: 0.0,
                    y: SCROLL_PER_FRAME,
                    modifiers: Modifiers::NONE,
                });
            }
            if t > self.secs + EXIT_GRACE {
                // perf 每 10 秒落一行；到点硬退出即可（外壳的 flush 已在 10 秒点写过）。
                std::process::exit(0);
            }
        }
    }

    impl App for ScrollDriveApp {
        fn config(&self) -> &AppConfig { self.inner.config() }
        fn clipboard_text(&self) -> Option<String> { self.inner.clipboard_text() }
        fn on_clipboard_text(&mut self, text: String) { self.inner.on_clipboard_text(text) }
        fn take_clipboard_copy(&mut self) -> Option<String> { self.inner.take_clipboard_copy() }
        fn primary_text(&self) -> Option<String> { self.inner.primary_text() }
        fn on_primary_text(&mut self, text: String) { self.inner.on_primary_text(text) }
        fn take_primary_copy(&mut self) -> Option<String> { self.inner.take_primary_copy() }
        fn take_drag_start(&mut self) -> Option<DragStart> { self.inner.take_drag_start() }
        fn dnd_enter(&mut self, pos: Point, mimes: Vec<String>, actions: kanesumi_harness::element::DndActions) -> kanesumi_harness::element::DndActions {
            self.inner.dnd_enter(pos, mimes, actions)
        }
        fn dnd_over(&mut self, pos: Point, mimes: Vec<String>, actions: kanesumi_harness::element::DndActions) -> kanesumi_harness::element::DndActions {
            self.inner.dnd_over(pos, mimes, actions)
        }
        fn dnd_leave(&mut self) { self.inner.dnd_leave() }
        fn dnd_drop(&mut self, pos: Point, mimes: Vec<String>) -> Option<String> { self.inner.dnd_drop(pos, mimes) }
        fn dnd_data(&mut self, mime: String, bytes: Vec<u8>) { self.inner.dnd_data(mime, bytes) }
        fn on_activate(&mut self, data: PlatformData) { self.inner.on_activate(data) }
        fn on_open(&mut self, uris: Vec<String>, data: PlatformData) { self.inner.on_open(uris, data) }
        fn cursor_kind(&self, pos: Point) -> CursorKind { self.inner.cursor_kind(pos) }
        fn window_state_request(&self) -> Option<WindowStateRequest> { self.inner.window_state_request() }
        fn take_minimize_request(&mut self) -> bool { self.inner.take_minimize_request() }
        fn on_window_state(&mut self, state: WindowState) { self.inner.on_window_state(state) }
        fn theme(&self) -> MetroTheme { self.inner.theme() }
        fn font_path(&self) -> Option<std::path::PathBuf> { self.inner.font_path() }
        fn hover_signature(&self) -> Option<u64> { self.inner.hover_signature() }
        fn next_wake_hint(&self) -> Option<f64> { self.inner.next_wake_hint() }
        fn needs_redraw(&self) -> bool { self.inner.needs_redraw() }
        fn ime_focus(&self) -> Option<ImeContext> { self.inner.ime_focus() }
        fn app_menu(&self) -> Option<MenuTree> { self.inner.app_menu() }
        fn set_appmenu_handle(&mut self, handle: AppMenuHandle) { self.inner.set_appmenu_handle(handle) }
        fn on_menu_command(&mut self, id: i32) { self.inner.on_menu_command(id) }
        fn context_menu(&mut self, x: f32, y: f32) -> Option<Vec<MenuItem>> { self.inner.context_menu(x, y) }
        fn on_context_command(&mut self, path: &[usize]) { self.inner.on_context_command(path) }
        fn advance_clock(&mut self, dt: f64) { self.inner.advance_clock(dt) }
        fn handle_input(&mut self, event: InputEvent) { self.inner.handle_input(event) }

        fn update(&mut self, dt: f64) {
            self.inner.update(dt);
            self.tick_drive();
        }

        fn render(&mut self, engine: &TextEngine, size: Size) -> Scene {
            self.size = size;
            self.inner.render(engine, size)
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn main() {
    use kanesumi_canvas::text::TextEngine;
    use kanesumi_core::{MetroTheme, Size};
    use kanesumi_gallery::{command_summary, page_tree, palette, render_demo_scene};

    let theme = MetroTheme::ether_dark();
    println!("Kanesumi Gallery — 页树");
    for page in page_tree() {
        println!("  {}: {}", page as usize, page.title());
    }

    println!("\n设计 tokens");
    for entry in palette(&theme) {
        let (r, g, b) = (
            (entry.color.r * 255.0) as u8,
            (entry.color.g * 255.0) as u8,
            (entry.color.b * 255.0) as u8,
        );
        println!("  #{:<16} #{r:02X}{g:02X}{b:02X}", entry.name);
    }

    let Some(font_path) = find_font() else {
        println!("\n未找到测试字体（设 KANESUMI_TEST_FONT 可指定），跳过控件演示。");
        return;
    };
    let engine = TextEngine::load(font_path).expect("加载字体失败");
    let scene = render_demo_scene(&theme, &engine, Size::new(800.0, 600.0));
    let (fill, stroke, text, arc, image) = command_summary(&scene);
    println!(
        "\n控件演示 Scene —— FillRect: {fill}, StrokeRect: {stroke}, Text: {text}, Arc: {arc}, Image: {image}"
    );
}
