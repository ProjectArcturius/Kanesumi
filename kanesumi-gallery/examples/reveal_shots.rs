// reveal_shots.rs —— rl-2 截图夹具：Reveal 页与 NavigationView / MenuFlyout / TreeView 三处。
//
// 为什么不用 `offscreen_pages`：它不注入指针，Reveal 光不会出现在项上。本夹具在帧之间
// 调 `App::handle_input(PointerMoved)`，再把最终整幅 Scene 交给 CPU 光栅器。
// 指针事件注入后，`RevealLight` 每帧由外壳状态机推进，控件命令本身不随指针变化
//（rl-1 的「指针移动不重建 Scene」）。
//
// 用法：
//   cargo run --release -p kanesumi-gallery --example reveal_shots
// 产物：`~/.local/state/kanesumi/rl-2/<page>-<theme>-2x.png`（960×600 逻辑，2×）。
//
// TreeHost 的离屏帧驱动目前只经旧 `App` trait 暴露（K4 迁移前没有 TreeApp 入口），
// 与 `menu_states_snapshot` 等快照夹具同样整文件放行 deprecated。
#![allow(deprecated)]

#[cfg(target_os = "linux")]
fn main() {
    use kanesumi_canvas::text::TextEngine;
    use kanesumi_controls::{MetroButton, MetroNavigationView, MetroTreeView};
    use kanesumi_core::{Point, Size};
    use kanesumi_harness::app::{App, InputEvent, Modifiers, PointerButton};
    use kanesumi_harness::{CpuRenderer, TreeHost};
    use kanesumi_harness::element::{Tree, WidgetId};

    fn find(
        tree: &Tree,
        id: WidgetId,
        pred: &mut impl FnMut(&Tree, WidgetId) -> bool,
    ) -> Option<WidgetId> {
        if pred(tree, id) {
            return Some(id);
        }
        for child in tree.children(id) {
            if let Some(hit) = find(tree, *child, pred) {
                return Some(hit);
            }
        }
        None
    }

    fn pump(host: &mut TreeHost<kanesumi_gallery::GalleryV2>, engine: &TextEngine, size: Size) {
        for _ in 0..8 {
            host.update(1.0 / 60.0);
            let _ = host.render(engine, size);
        }
    }

    fn shot(
        host: &mut TreeHost<kanesumi_gallery::GalleryV2>,
        engine: &TextEngine,
        size: Size,
        scale: f32,
        pointer: Point,
        out: &std::path::Path,
    ) -> Result<(), String> {
        // 尺寸变一次再变回来：树判定 size 变化 → 整幅重绘，避免拿到局部 Scene。
        let _ = host.render(engine, Size::new(size.width + 1.0, size.height));
        let scene = host.render(engine, size);
        let mut cpu = CpuRenderer::new(size.width, size.height, scale);
        // TreeHost 不含外壳的 RevealMachine；截图取悬停稳态（强度 1 / 边框 1）交给光栅器。
        cpu.set_reveal_light(kanesumi_canvas::RevealLight::at(pointer));
        let rgba = cpu.render(engine, &scene, None).to_vec();
        let (w, h) = cpu.physical_size();
        kanesumi_harness::snapshot::save_rgba_png(rgba, w, h, out).map(|_| ())
    }

    let font = kanesumi_harness::platform::find_font().expect("未找到字体");
    let engine = TextEngine::load(&font).expect("字体加载失败");
    let dir = format!(
        "{}/.local/state/kanesumi/rl-2",
        std::env::var("HOME").unwrap_or_default()
    );
    std::fs::create_dir_all(&dir).expect("创建截图目录失败");
    let size = Size::new(960.0, 600.0);

    for theme in ["dark", "light"] {
        for slug in ["reveal", "navigation-view", "tree-view", "menu-flyout"] {
            let page = kanesumi_gallery::env::parse_page(slug).expect("页 id");
            let mut host =
                TreeHost::new(kanesumi_gallery::GalleryV2::new(page, theme));
            pump(&mut host, &engine, size);
            let tree = host.tree();
            let target = match slug {
                "reveal" => find(tree, tree.root(), &mut |t, id| {
                    t.get::<MetroButton>(id)
                        .is_some_and(|b| b.reveal)
                })
                .and_then(|id| tree.rect(id))
                .map(|r| r.center()),
                "navigation-view" => find(tree, tree.root(), &mut |t, id| {
                    t.get::<MetroNavigationView>(id).is_some()
                })
                .and_then(|id| {
                    let nav = tree.get::<MetroNavigationView>(id)?;
                    let rows = nav.top_item_rects(&engine, tree.rect(id)?);
                    rows.first().map(|r| r.center())
                }),
                "tree-view" => find(tree, tree.root(), &mut |t, id| {
                    t.get::<MetroTreeView>(id).is_some()
                })
                .and_then(|id| tree.rect(id))
                .map(|r| Point::new(r.origin.x + 60.0, r.origin.y + 16.0)),
                _ => find(tree, tree.root(), &mut |t, id| {
                    t.get::<MetroButton>(id)
                        .is_some_and(|b| b.label.contains("更多操作"))
                })
                .and_then(|id| tree.rect(id))
                .map(|r| r.center()),
            };
            let Some(target) = target else {
                eprintln!("{slug}/{theme}: 找不到目标控件");
                continue;
            };
            if slug == "menu-flyout" {
                // 先点开触发器；菜单面板落在触发器下缘，指针放到第一项中心。
                host.handle_input(InputEvent::PointerMoved {
                    x: target.x,
                    y: target.y,
                });
                for pressed in [true, false] {
                    host.handle_input(if pressed {
                        InputEvent::PointerPressed {
                            x: target.x,
                            y: target.y,
                            button: PointerButton::Left,
                            modifiers: Modifiers::NONE,
                        }
                    } else {
                        InputEvent::PointerReleased {
                            x: target.x,
                            y: target.y,
                            button: PointerButton::Left,
                            modifiers: Modifiers::NONE,
                        }
                    });
                }
                pump(&mut host, &engine, size);
            }
            let point = if slug == "menu-flyout" {
                let trigger = host
                    .tree()
                    .rect(
                        find(host.tree(), host.tree().root(), &mut |t, id| {
                            t.get::<MetroButton>(id)
                                .is_some_and(|b| b.label.contains("更多操作"))
                        })
                        .expect("触发器仍在"),
                    )
                    .expect("触发器有矩形");
                Point::new(trigger.origin.x + 60.0, trigger.bottom() + 3.0 + 16.0)
            } else {
                target
            };
            host.handle_input(InputEvent::PointerMoved { x: point.x, y: point.y });
            pump(&mut host, &engine, size);
            let out = std::path::Path::new(&dir)
                .join(format!("{slug}-{theme}-2x.png"));
            match shot(&mut host, &engine, size, 2.0, point, &out) {
                Ok(()) => println!("{slug}/{theme} → {} (指针 {:.0},{:.0})", out.display(), point.x, point.y),
                Err(e) => eprintln!("{slug}/{theme} 失败：{e}"),
            }
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("Reveal 截图夹具只在 Linux 上提供");
}
