// 离屏逐页快照 —— 不开窗口、不碰桌面，直接用 CPU 光栅器把 Gallery 每页渲染成 PNG。
//
// 用途：静态渲染路径（`canvas::Scene` → `CpuRenderer`）的验收与视觉回归对照，
// 与线上 GPU / CPU(SHM) 路径同源（`kanesumi_harness::snapshot::render_png`）。
//
// 用法：
//   cargo run --release -p kanesumi-gallery --example offscreen_pages
//   KANESUMI_SNAPSHOT_DIR=/path KANESUMI_SNAPSHOT_SCALES=1,2 cargo run ...
//   KANESUMI_SNAPSHOT_THEMES=dark,light KANESUMI_SNAPSHOT_SIZE=480x320 cargo run ...
//   KANESUMI_SNAPSHOT_PAGES=catalog,controls cargo run ...
//
// 产物：`<dir>/<page>-<theme>-<scale>x.png`，默认 `~/.local/state/kanesumi-static`。

#[cfg(target_os = "linux")]
fn main() {
    use kanesumi_canvas::text::TextEngine;
    use kanesumi_core::Size;
    use kanesumi_gallery::{GalleryApp, GalleryPage};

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
        .unwrap_or_else(|_| "1,2".into())
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();

    let pages = [
        ("catalog", None),
        ("design", Some(GalleryPage::DesignTokens)),
        ("animation", Some(GalleryPage::Animation)),
        ("controls", Some(GalleryPage::Controls)),
        ("input", Some(GalleryPage::Input)),
        ("structure", Some(GalleryPage::Structure)),
        ("tiles", Some(GalleryPage::Tiles)),
        ("window", Some(GalleryPage::Window)),
        ("editor", Some(GalleryPage::Editor)),
    ];
    let v2 = kanesumi_gallery::env::v2_enabled();
    let selection = std::env::var("KANESUMI_SNAPSHOT_PAGES").ok();
    let pages = if v2 {
        // 新外壳按目录表出图，不使用旧 9 页清单。
        Vec::new()
    } else if let Some(selection) = &selection {
        selection
            .split(',')
            .map(|name| {
                let name = name.trim();
                pages
                    .iter()
                    .copied()
                    .find(|(id, _)| *id == name)
                    .unwrap_or_else(|| panic!("未知 Gallery 页：{name}"))
            })
            .collect::<Vec<_>>()
    } else {
        pages.to_vec()
    };

    let size_arg = std::env::var("KANESUMI_SNAPSHOT_SIZE").unwrap_or_else(|_| "960x600".into());
    let (w, h) = size_arg
        .split_once('x')
        .expect("尺寸格式应为宽x高，例如 480x320");
    let w: std::num::NonZeroU16 = w.parse().expect("无效的截图宽度");
    let h: std::num::NonZeroU16 = h.parse().expect("无效的截图高度");
    let size = Size::new(f32::from(w.get()), f32::from(h.get()));

    // Gallery V2：按目录表出图（不再写死 9 页）。`KANESUMI_SNAPSHOT_PAGES` 接受新 id
    // （home / 分类 slug / 控件 id / settings）与旧 `PAGE` 值。
    if v2 {
        let mut ids: Vec<&str> = vec!["home"];
        ids.extend(kanesumi_gallery::catalog::Category::ALL.iter().map(|c| c.id()));
        ids.extend(kanesumi_gallery::catalog::CONTROLS.iter().map(|c| c.id));
        ids.push("settings");
        let selection = std::env::var("KANESUMI_SNAPSHOT_PAGES").ok();
        let ids: Vec<&str> = if let Some(selection) = &selection {
            selection
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect()
        } else {
            ids
        };
        let mut failed = 0;
        for theme in &themes {
            for id in &ids {
                let Some(page) = kanesumi_gallery::env::parse_page(id) else {
                    eprintln!("未知 Gallery V2 页：{id}");
                    failed += 1;
                    continue;
                };
                for &scale in &scales {
                    let mut host = kanesumi_harness::TreeHost::new(kanesumi_gallery::GalleryV2::new(
                        page.clone(),
                        theme,
                    ));
                    let slug = page.slug();
                    let out = std::path::Path::new(&dir)
                        .join(format!("{slug}-{theme}-{scale}x.png"));
                    match kanesumi_harness::snapshot::render_png(
                        &mut host, &engine, size, scale, 20, &out,
                    ) {
                        Ok((w, h)) => {
                            println!("{slug}/{theme} @{scale}x → {} ({w}x{h})", out.display())
                        }
                        Err(e) => {
                            eprintln!("{slug}/{theme} @{scale}x 失败：{e}");
                            failed += 1;
                        }
                    }
                }
            }
        }
        if failed > 0 {
            std::process::exit(1);
        }
        return;
    }

    let mut failed = 0;
    for theme in &themes {
        for &(name, page) in &pages {
            for &scale in &scales {
                // 主题直接传给构造器：Rust 2024 里改进程环境变量是 unsafe，且并发不安全。
                let mut app = GalleryApp::with_theme(engine.clone(), theme);
                match page {
                    Some(page) => app.set_page(page),
                    None => app.show_catalog(),
                }
                let out = std::path::Path::new(&dir).join(format!("{name}-{theme}-{scale}x.png"));
                // 20 帧 ≈ 0.33 s：让 nav 选中管道（0.25 s）走完，静态图不落在动画中途；
                // 帧数固定，所以不确定动画的相位也是确定的（同输入同产物）。
                match kanesumi_harness::snapshot::render_png(
                    &mut app, &engine, size, scale, 20, &out,
                ) {
                    Ok((w, h)) => {
                        println!("{name}/{theme} @{scale}x → {} ({w}x{h})", out.display())
                    }
                    Err(e) => {
                        eprintln!("{name}/{theme} @{scale}x 失败：{e}");
                        failed += 1;
                    }
                }
            }
        }
    }
    if failed > 0 {
        std::process::exit(1);
    }
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("离屏逐页快照目前只在 Linux 上提供（依赖 harness 的字体查找）");
}
