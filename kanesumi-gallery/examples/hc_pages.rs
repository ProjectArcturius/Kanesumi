// 高对比离线快照（tp-g2b）：不开窗口，用 CPU 光栅器把四类控件页渲染成 PNG。
//
// 用途：本机是 Plasma 会话，**不能**改 GNOME 的 `org.gnome.desktop.a11y.interface`
// 去开系统高对比（会改动用户会话），所以真机 GNOME 截图留给用户执行；
// 这里用同一套 Scene → CpuRenderer 路径产出可核对的高对比 / 普通对照图。
//
// 用法：
//   cargo run --release -p kanesumi-gallery --example hc_pages
// 产物：`~/.local/state/kanesumi-live/g2b/<page>-<theme>.png`
// 同时做结构断言：HC_BLACK 场景除遮罩 0.6 / 列表禁用 0.55 外 alpha=1，且无强调色。

#[cfg(target_os = "linux")]
fn main() {
    use kanesumi_canvas::{Scene, SceneCommand, text::TextEngine};
    use kanesumi_controls::{
        ControlState, MenuItem, MetroButton, MetroCheckBox, MetroDialog, MetroDropdownMenu,
        MetroIconButton, MetroList, MetroSelectorFlyout, MetroSwitch, MetroTab, MetroTabRow,
        MetroTextBox,
    };
    use kanesumi_core::{Accent, HighContrastPalette, MetroTheme, Rect, Size};
    use kanesumi_harness::CpuRenderer;

    let font = kanesumi_harness::platform::find_font()
        .expect("未找到字体：设 KANESUMI_TEST_FONT 指向 .ttf");
    let engine = TextEngine::load(&font).expect("字体加载失败");
    let size = Size::new(960.0, 600.0);
    let dir = std::env::var("KANESUMI_HC_SNAPSHOT_DIR").unwrap_or_else(|_| {
        format!(
            "{}/.local/state/kanesumi-live/g2b",
            std::env::var("HOME").unwrap_or_default()
        )
    });
    std::fs::create_dir_all(&dir).expect("创建快照目录失败");

    let hc = MetroTheme::high_contrast(HighContrastPalette::HC_BLACK);
    let normal = MetroTheme::ether_dark();

    let mut failed = 0;
    for (name, build) in [
        (
            "buttons",
            buttons_page as fn(&MetroTheme, &TextEngine) -> Scene,
        ),
        ("list", list_page),
        ("menu", menu_page),
        ("dialog", dialog_page),
        ("gallery-demo", gallery_demo_page),
    ] {
        for (tag, theme) in [("hc-black", &hc), ("dark", &normal)] {
            let scene = build(theme, &engine);
            if tag == "hc-black" {
                match scan(&scene, theme) {
                    Ok(n) => println!("{name}/{tag}: {n} 个颜色全部合格"),
                    Err(e) => {
                        eprintln!("{name}/{tag} 结构断言失败：{e}");
                        failed += 1;
                    }
                }
            }
            let out = std::path::Path::new(&dir).join(format!("{name}-{tag}.png"));
            match write_png(&engine, &scene, size, 2.0, &out) {
                Ok((w, h)) => println!("{name}/{tag} → {} ({w}×{h})", out.display()),
                Err(e) => {
                    eprintln!("{name}/{tag} 写图失败：{e}");
                    failed += 1;
                }
            }
        }
    }
    if failed > 0 {
        std::process::exit(1);
    }

    fn buttons_page(theme: &MetroTheme, engine: &TextEngine) -> Scene {
        let mut scene = Scene::default();
        scene.fill_rect(theme.colors.background, Rect::new(0.0, 0.0, 960.0, 600.0));
        let states = [
            ControlState::Normal,
            ControlState::Hovered,
            ControlState::Pressed,
            ControlState::Focused,
            ControlState::Disabled,
        ];
        for (i, state) in states.into_iter().enumerate() {
            let mut b = MetroButton::new("标准按钮");
            b.set_state(state);
            b.render(
                theme,
                engine,
                Rect::new(24.0, 24.0 + i as f32 * 48.0, 140.0, 36.0),
                &mut scene,
            );
            let mut a = MetroButton::accent("强调按钮");
            a.set_state(state);
            a.render(
                theme,
                engine,
                Rect::new(184.0, 24.0 + i as f32 * 48.0, 140.0, 36.0),
                &mut scene,
            );
            let mut ib = MetroIconButton::new("共");
            ib.set_state(state);
            ib.render(
                theme,
                engine,
                Rect::new(344.0, 24.0 + i as f32 * 48.0, 48.0, 40.0),
                &mut scene,
            );
        }
        let mut sw = MetroSwitch::with_header("飞行模式").with_state_text("开", "关");
        sw.checked = true;
        sw.state = ControlState::Normal;
        sw.render(
            theme,
            engine,
            Rect::new(430.0, 24.0, 220.0, 48.0),
            &mut scene,
        );
        let mut cb = MetroCheckBox::new("启用蓝牙").with_checked(true);
        cb.interact = ControlState::Normal;
        cb.render(
            theme,
            engine,
            Rect::new(430.0, 90.0, 220.0, 32.0),
            &mut scene,
        );
        let mut tb = MetroTextBox::from_text("Ether 高对比");
        tb.render(
            theme,
            engine,
            Rect::new(430.0, 140.0, 260.0, 36.0),
            &mut scene,
        );
        let tabs = MetroTabRow::new(vec![MetroTab::new("邮件"), MetroTab::new("日历")]);
        tabs.render(
            theme,
            engine,
            Rect::new(24.0, 300.0, 320.0, 48.0),
            &mut scene,
        );
        scene
    }

    fn list_page(theme: &MetroTheme, engine: &TextEngine) -> Scene {
        let mut scene = Scene::default();
        scene.fill_rect(theme.colors.background, Rect::new(0.0, 0.0, 960.0, 600.0));
        let rows: Vec<String> = ["Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let mut list = MetroList::new(rows.clone());
        list.select(Some(1));
        list.hovered = Some(3);
        list.render(
            theme,
            engine,
            Rect::new(24.0, 24.0, 300.0, 300.0),
            &mut scene,
        );
        let mut off = MetroList::new(rows);
        off.select(Some(0));
        off.disabled = true;
        off.render(
            theme,
            engine,
            Rect::new(344.0, 24.0, 300.0, 300.0),
            &mut scene,
        );
        scene
    }

    fn menu_page(theme: &MetroTheme, engine: &TextEngine) -> Scene {
        let mut scene = Scene::default();
        scene.fill_rect(theme.colors.background, Rect::new(0.0, 0.0, 960.0, 600.0));
        // 先画下拉（它带全屏遮罩，会把先画的东西压暗），再画菜单面板在最上层。
        let mut sel =
            MetroSelectorFlyout::new(vec!["选项 A".into(), "选项 B".into(), "选项 C".into()]);
        sel.selected = Some(0);
        sel.open(Rect::new(280.0, 24.0, 200.0, 96.0));
        sel.update(1.0);
        sel.render(
            theme,
            engine,
            Rect::new(280.0, -80.0, 200.0, 32.0),
            Rect::new(0.0, 0.0, 960.0, 600.0),
            &mut scene,
        );
        let mut menu = MetroDropdownMenu::new(vec![
            MenuItem::new("新建"),
            MenuItem::new("打开").with_shortcut("Ctrl+O"),
            MenuItem::new("保存").disabled(),
            MenuItem::new("退出"),
        ]);
        menu.hovered = Some(1);
        menu.panel_rect = Rect::new(24.0, 24.0, 220.0, 128.0);
        menu.anim.open();
        menu.update(1.0);
        menu.render_panel(theme, engine, &mut scene);
        scene
    }

    fn dialog_page(theme: &MetroTheme, engine: &TextEngine) -> Scene {
        let mut scene = Scene::default();
        scene.fill_rect(theme.colors.background, Rect::new(0.0, 0.0, 960.0, 600.0));
        let mut dialog = MetroDialog::new("删除文件", "此操作不可撤销，确定要继续吗？");
        dialog.show();
        dialog.update(1.0);
        dialog.render(theme, engine, Rect::new(0.0, 0.0, 960.0, 600.0), &mut scene);
        scene
    }

    fn gallery_demo_page(theme: &MetroTheme, engine: &TextEngine) -> Scene {
        let scene = kanesumi_gallery::render_demo_scene(theme, engine, Size::new(960.0, 600.0));
        // render_demo_scene 不铺页面底，补一层，PNG 才不会透明。
        let mut bg = Scene::default();
        bg.fill_rect(theme.colors.background, Rect::new(0.0, 0.0, 960.0, 600.0));
        bg.commands.extend(scene.commands);
        bg
    }

    /// HC 场景结构断言：alpha 白名单之外必须为 1；不得出现用户强调色。
    fn scan(scene: &Scene, theme: &MetroTheme) -> Result<usize, String> {
        let accent = Accent::default();
        let mut count = 0;
        let mut colors = Vec::new();
        for c in &scene.commands {
            match c {
                SceneCommand::FillRect { color, .. }
                | SceneCommand::StrokeRect { color, .. }
                | SceneCommand::Text { color, .. }
                | SceneCommand::Arc { color, .. }
                | SceneCommand::Triangle { color, .. } => colors.push(*color),
                SceneCommand::Image { tint, .. } => {
                    if let Some(c) = tint {
                        colors.push(*c);
                    }
                }
                SceneCommand::RichText { runs, .. } => {
                    colors.extend(runs.iter().map(|r| r.color));
                }
                _ => {}
            }
        }
        for c in colors {
            count += 1;
            let whitelisted = (c.a - 0.6).abs() < 0.01 || (c.a - 0.55).abs() < 0.01 || c.a == 0.0;
            if !whitelisted && c.a != 1.0 {
                return Err(format!("非白名单半透明色：{c:?}"));
            }
            for a in [accent.base, accent.dark1, accent.light1] {
                if c == a {
                    return Err(format!("出现强调色：{c:?}"));
                }
            }
        }
        let _ = theme;
        Ok(count)
    }

    fn write_png(
        engine: &TextEngine,
        scene: &Scene,
        size: Size,
        scale: f32,
        out: &std::path::Path,
    ) -> Result<(u32, u32), String> {
        let mut cpu = CpuRenderer::new(size.width, size.height, scale);
        let rgba = cpu.render(engine, scene, None).to_vec();
        let (w, h) = cpu.physical_size();
        let pixmap = resvg::tiny_skia::Pixmap::from_vec(
            rgba,
            resvg::tiny_skia::IntSize::from_wh(w, h).ok_or("尺寸为零")?,
        )
        .ok_or("像素缓冲尺寸不符")?;
        pixmap.save_png(out).map_err(|e| e.to_string())?;
        Ok((w, h))
    }
}

#[cfg(not(target_os = "linux"))]
fn main() {
    println!("hc_pages 只在 Linux 上出图（需要 harness 的 CpuRenderer 与字体查找）。");
}
