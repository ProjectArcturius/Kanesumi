// InfoBar 交互态离屏快照 —— V41 的证据夹具。
//
// `offscreen_pages` 只出初始帧；本示例先用真实的指针事件点击 info-bar 页基本示例的
// 操作键（页面把结果写进同页状态行），再走同一条 CPU 光栅路径出图。
//
// 用法：
//   KANESUMI_SNAPSHOT_DIR=/path KANESUMI_SNAPSHOT_THEMES=light,dark \
//   KANESUMI_SNAPSHOT_SCALES=2 KANESUMI_SNAPSHOT_SIZE=960x630 \
//   cargo run -p kanesumi-gallery --example offscreen_infobar_action
//
// 产物：`<dir>/info-bar-action-<theme>-<scale>x.png`。

#[cfg(target_os = "linux")]
#[allow(deprecated)] // 快照夹具走旧 App 的 frame 入口（与 offscreen_pages / render_png 同一条路径）。
fn main() {
    use kanesumi_canvas::text::TextEngine;
    use kanesumi_controls::MetroInfoBar;
    use kanesumi_core::Size;
    use kanesumi_harness::app::{App, Modifiers, PointerButton};
    use kanesumi_harness::{TreeApp, TreeHost};

    let font = kanesumi_harness::platform::find_font()
        .expect("未找到字体：设 KANESUMI_TEST_FONT 指向 .ttf");
    let engine = TextEngine::load(&font).expect("字体加载失败");

    let dir = std::env::var("KANESUMI_SNAPSHOT_DIR").unwrap_or_else(|_| {
        format!(
            "{}/.local/state/kanesumi-static",
            std::env::var("HOME").unwrap_or_default()
        )
    });
    std::fs::create_dir_all(&dir).expect("创建快照目录失败");

    let themes: Vec<String> = std::env::var("KANESUMI_SNAPSHOT_THEMES")
        .unwrap_or_else(|_| "dark".into())
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let scales: Vec<f32> = std::env::var("KANESUMI_SNAPSHOT_SCALES")
        .unwrap_or_else(|_| "2".into())
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    let size_arg = std::env::var("KANESUMI_SNAPSHOT_SIZE").unwrap_or_else(|_| "960x630".into());
    let (w, h) = size_arg
        .split_once('x')
        .expect("尺寸格式应为宽x高，例如 960x630");
    let w: std::num::NonZeroU16 = w.parse().expect("无效的截图宽度");
    let h: std::num::NonZeroU16 = h.parse().expect("无效的截图高度");
    let size = Size::new(f32::from(w.get()), f32::from(h.get()));

    let Some(page) = kanesumi_gallery::env::parse_page("info-bar") else {
        eprintln!("未知 Gallery 页：info-bar");
        std::process::exit(1);
    };

    let mut failed = false;
    for theme in &themes {
        for &scale in &scales {
            // 与 render_png 同源：先钉住表面缩放，预帧的图标 / 文字缓存才与出图一致。
            kanesumi_canvas::set_surface_scale(scale);
            let mut host = TreeHost::new(kanesumi_gallery::GalleryV2::new(page, theme));
            // 先出一帧，让页面建好树并获得元素矩形（操作键 rect 由布局给出）。
            let mut scene = kanesumi_canvas::Scene::default();
            host.advance_clock(1.0 / 60.0);
            host.update(1.0 / 60.0);
            host.render_into(&engine, size, &mut scene);

            let click = {
                let (_, tree) = host.parts_mut();
                let bar = tree
                    .all_ids()
                    .into_iter()
                    .find(|id| {
                        tree.get::<MetroInfoBar>(*id)
                            .is_some_and(|b| b.action_label.is_some())
                    })
                    .expect("info-bar 页应有带操作键的横幅");
                let rect = tree.rect(bar).expect("横幅已布局");
                tree.get::<MetroInfoBar>(bar)
                    .unwrap()
                    .action_rect(&engine, rect)
                    .expect("操作键 rect")
                    .center()
            };
            // 走元素树的公开指针入口（外壳旧 `App::handle_input` 已弃用）；动作与
            // TreeHost 的 `drain_actions` 同语义：取出后直接交给页面的 `on_action`。
            {
                let (app, tree) = host.parts_mut();
                tree.pointer_move(click);
                tree.pointer_down(click, PointerButton::Left, Modifiers::NONE);
                tree.pointer_up(click, PointerButton::Left, Modifiers::NONE);
                for (from, action) in tree.take_actions() {
                    app.on_action(tree, from, action);
                }
                // 预帧已经把 damage 消费过一次；出图第一帧必须是全幅，否则 render_png
                // 的增量光栅只在局部 buffer 上落笔，静态内容会缺。
                tree.request_full_repaint();
            }

            let out =
                std::path::Path::new(&dir).join(format!("info-bar-action-{theme}-{scale}x.png"));
            match kanesumi_harness::snapshot::render_png(&mut host, &engine, size, scale, 20, &out)
            {
                Ok((w, h)) => {
                    println!(
                        "info-bar action/{theme} @{scale}x → {} ({w}x{h})",
                        out.display()
                    )
                }
                Err(e) => {
                    eprintln!("info-bar action/{theme} @{scale}x 失败：{e}");
                    failed = true;
                }
            }
        }
    }
    if failed {
        std::process::exit(1);
    }
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("离屏快照目前只在 Linux 上提供（依赖 harness 的字体查找）");
}
