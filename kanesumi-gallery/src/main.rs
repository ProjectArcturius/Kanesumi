// Gallery 入口：元素树外壳 `GalleryV2` 是唯一路径（dg-3b 起）。
//
// Linux：harness 的 Wayland/wgpu 外壳驱动 `TreeHost<GalleryV2>`。
// 非 Linux：纯逻辑 smoke（控件 Scene 统计），保持跨平台可测。

/// 非 Linux 平台的字体查找（Windows / macOS smoke test 用）。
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
    let app = kanesumi_gallery::GalleryV2::new(
        kanesumi_gallery::GalleryV2::initial_from_env(),
        &kanesumi_gallery::env::theme_name(),
    );
    kanesumi_harness::platform::run(Box::leak(Box::new(kanesumi_harness::TreeHost::new(app))));
}

#[cfg(not(target_os = "linux"))]
fn main() {
    use kanesumi_canvas::text::TextEngine;
    use kanesumi_core::{MetroTheme, Size};

    let theme = MetroTheme::ether_dark();
    let Some(font_path) = find_font() else {
        println!("未找到测试字体（设 KANESUMI_TEST_FONT 可指定），跳过控件演示。");
        return;
    };
    let engine = TextEngine::load(font_path).expect("加载字体失败");
    let scene = kanesumi_gallery::render_demo_scene(&theme, &engine, Size::new(800.0, 600.0));
    let (fill, stroke, text, arc, image) = kanesumi_gallery::command_summary(&scene);
    println!(
        "控件演示 Scene —— FillRect: {fill}, StrokeRect: {stroke}, Text: {text}, Arc: {arc}, Image: {image}"
    );
}
