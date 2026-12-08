// flyout_shots.rs —— dn-3 截图 + release 打开首帧计时夹具。
//
// 为什么单独一个夹具：`offscreen_pages` 只渲染「页面初始态」，看不到浮层打开后的样子。
// 本夹具走真实输入路径（PointerMoved / Pressed / Released）点开页面第一例的触发控件，
// 再把整幅 Scene 交给 CPU 光栅器（与 rl-2 的 reveal_shots 同一条路径）。
//
// 用法：
//   cargo run --release -p kanesumi-gallery --example flyout_shots
// 产物：`~/.local/state/kanesumi/dn-3/flyout-<theme>-2x.png`（960×600 逻辑，2×）。
// 计时：release 下重复「点开 → 首帧」，报中位数 / p95（毫秒）。
//
// TreeHost 的离屏帧驱动只经旧 `App` trait 暴露（与 reveal_shots / menu_states_snapshot 同），
// 故整文件放行 deprecated。
#![allow(deprecated)]

#[cfg(target_os = "linux")]
fn main() {
    use kanesumi_canvas::text::TextEngine;
    use kanesumi_core::{Point, Size};
    use kanesumi_harness::app::{App, InputEvent, Modifiers, PointerButton};
    use kanesumi_harness::element::{Tree, WidgetId};
    use kanesumi_harness::{CpuRenderer, TreeHost};

    fn find_launcher(tree: &Tree, id: WidgetId) -> Option<WidgetId> {
        if tree.type_name(id).contains("FlyoutLauncher") {
            return Some(id);
        }
        for child in tree.children(id) {
            if let Some(hit) = find_launcher(tree, *child) {
                return Some(hit);
            }
        }
        None
    }

    fn pump(host: &mut TreeHost<kanesumi_gallery::GalleryV2>, engine: &TextEngine, size: Size) {
        for _ in 0..6 {
            host.update(1.0 / 60.0);
            let _ = host.render(engine, size);
        }
    }

    fn click(host: &mut TreeHost<kanesumi_gallery::GalleryV2>, at: Point) {
        host.handle_input(InputEvent::PointerMoved { x: at.x, y: at.y });
        for pressed in [true, false] {
            host.handle_input(if pressed {
                InputEvent::PointerPressed {
                    x: at.x,
                    y: at.y,
                    button: PointerButton::Left,
                    modifiers: Modifiers::NONE,
                }
            } else {
                InputEvent::PointerReleased {
                    x: at.x,
                    y: at.y,
                    button: PointerButton::Left,
                    modifiers: Modifiers::NONE,
                }
            });
        }
    }

    fn shot(
        host: &mut TreeHost<kanesumi_gallery::GalleryV2>,
        engine: &TextEngine,
        size: Size,
        out: &std::path::Path,
    ) -> Result<(), String> {
        // 尺寸变一次再变回来：树判定尺寸变化 → 整幅重绘，避免拿到局部 Scene。
        let _ = host.render(engine, Size::new(size.width + 1.0, size.height));
        let scene = host.render(engine, size);
        let mut cpu = CpuRenderer::new(size.width, size.height, 2.0);
        let rgba = cpu.render(engine, &scene, None).to_vec();
        let (w, h) = cpu.physical_size();
        kanesumi_harness::snapshot::save_rgba_png(rgba, w, h, out).map(|_| ())
    }

    let font = kanesumi_harness::platform::find_font().expect("未找到字体");
    let engine = TextEngine::load(&font).expect("字体加载失败");
    let dir = format!(
        "{}/.local/state/kanesumi/dn-3",
        std::env::var("HOME").unwrap_or_default()
    );
    std::fs::create_dir_all(&dir).expect("创建截图目录失败");
    let size = Size::new(960.0, 600.0);
    let page = kanesumi_gallery::env::parse_page("flyout").expect("flyout 页");

    for theme in ["dark", "light"] {
        let mut host = TreeHost::new(kanesumi_gallery::GalleryV2::new(page, theme));
        pump(&mut host, &engine, size);
        let at = find_launcher(host.tree(), host.tree().root())
            .and_then(|id| host.tree().rect(id))
            .map(|r| r.center())
            .expect("找不到 FlyoutLauncher");
        // 关着的基线：仅供像素核对「打开后确实多了一块面板」，不是交付截图。
        let closed = std::path::Path::new(&dir).join(format!("flyout-{theme}-closed-2x.png"));
        if let Err(e) = shot(&mut host, &engine, size, &closed) {
            eprintln!("{theme} 基线失败：{e}");
        }
        click(&mut host, at);
        pump(&mut host, &engine, size);
        if let Some(p) = host.tree().popups().next() {
            println!(
                "{theme} trigger {:?} popup {:?}",
                host.tree()
                    .rect(find_launcher(host.tree(), host.tree().root()).unwrap()),
                host.tree().rect(p)
            );
        } else {
            eprintln!("{theme}: 点开后没有弹层！");
        }
        let out = std::path::Path::new(&dir).join(format!("flyout-{theme}-2x.png"));
        match shot(&mut host, &engine, size, &out) {
            Ok(()) => println!(
                "{theme} → {}（触发器 {:.0},{:.0}）",
                out.display(),
                at.x,
                at.y
            ),
            Err(e) => eprintln!("{theme} 失败：{e}"),
        }
    }

    // 打开首帧：点开 → update + render 一帧 → 停表；再 Esc 收起。重复 30 次取中位数 / p95。
    let mut host = TreeHost::new(kanesumi_gallery::GalleryV2::new(page, "dark"));
    pump(&mut host, &engine, size);
    let at = find_launcher(host.tree(), host.tree().root())
        .and_then(|id| host.tree().rect(id))
        .map(|r| r.center())
        .expect("找不到 FlyoutLauncher");
    let mut samples = Vec::new();
    let mut opened = 0;
    let mut laid_out = 0;
    for _ in 0..30 {
        // 计时含输入派发：从「点下去」到「带浮层的第一帧渲染完」。
        let t0 = std::time::Instant::now();
        click(&mut host, at);
        host.update(1.0 / 60.0);
        let _ = host.render(&engine, size);
        samples.push(t0.elapsed().as_secs_f64() * 1000.0);
        let popup = host.tree().popups().next();
        if popup.is_some() {
            opened += 1;
        }
        // 首帧真的排到了面板（rect 存在且非零）才算「打开首帧」。
        if popup
            .and_then(|p| host.tree().rect(p))
            .is_some_and(|r| r.size.width > 0.0 && r.size.height > 0.0)
        {
            laid_out += 1;
        }
        host.handle_input(InputEvent::KeyPressed {
            key: kanesumi_harness::element::Key::Escape,
            modifiers: Modifiers::NONE,
            repeat: false,
        });
        pump(&mut host, &engine, size);
    }
    if opened != samples.len() {
        eprintln!("警告：{}/{} 次采样真的打开了浮层", opened, samples.len());
    }
    samples.sort_by(|a, b| a.total_cmp(b));
    let median = samples[samples.len() / 2];
    let p95 = samples[(samples.len() * 95 / 100).min(samples.len() - 1)];
    println!(
        "打开首帧（{}）：median {median:.3} ms / p95 {p95:.3} ms / n={} / opened={opened} / laid_out={laid_out}",
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        },
        samples.len()
    );
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("Flyout 截图夹具只在 Linux 上提供");
}
