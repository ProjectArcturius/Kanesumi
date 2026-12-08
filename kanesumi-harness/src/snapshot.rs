// snapshot.rs —— 无窗口快照：把任意 `App` 的一帧经真实 CPU 光栅器渲染成 PNG。
//
// 用途：视觉核对与回归（字体光栅、布局、主题）而**不在任何桌面上开窗** —— 调度者 / 工人
// 可在 Arch 终端或 CI 里直接产出图片查看，不打扰正在使用该机器的人。
// 与线上路径同源：`App::update` → `App::render_into` → `CpuRenderer::render`（TopBar 等
// layer-shell 表面的线上光栅器就是它）。

use std::path::Path;
use std::time::{Duration, Instant};

use kanesumi_canvas::Scene;
use kanesumi_canvas::text::TextEngine;
use kanesumi_core::Size;

use crate::app::App;
use crate::cpu_raster::CpuRenderer;
use crate::layers::{LayerCommand, LayerEvent, LayerId};

/// 离屏等待图层动画的上限：防止异常长动画把快照挂死。本仓最长入场（Entrance 300 ms +
/// 错位 270 ms = 570 ms）远低于此，不会缩短正常动画。
const LAYER_SETTLE_CAP: Duration = Duration::from_secs(2);

/// 渲染 `frames` 帧（让动画 / 定时器走几步），把最后一帧写成 PNG。返回物理像素尺寸。
///
/// 离屏宿主没有合成器，但元素树的 Entrance / Content 转场会建合成图层：图层内容不进主
/// Scene，完成回报也永远等不到。本函数因此兼作**最小合成器**：每帧取走图层命令，记录
/// `Animate` 的时长；帧循环结束后按真实时长等满（不缩短动画），回报 `Done`，再出一帧
/// 整幅重建的主 Scene —— 终态与未建图层时逐像素一致（V34）。
pub fn render_png(
    app: &mut dyn App,
    engine: &TextEngine,
    size: Size,
    scale: f32,
    frames: u32,
    out: &Path,
) -> Result<(u32, u32), String> {
    // 快照缩放即被测表面的缩放：注入全局，应用侧图标光栅按它出物理像素。
    kanesumi_canvas::set_surface_scale(scale);
    let mut scene = Scene::default();
    let mut cpu = CpuRenderer::new(size.width, size.height, scale);
    let mut rgba = Vec::new();
    // 进行中的图层动画：`(图层, 序号, 预计完成时刻)`。序号原样带回 Done，树按它匹配转场。
    let mut layer_anims: Vec<(LayerId, u32, Instant)> = Vec::new();
    // 逐帧按各帧 damage 增量光栅进同一缓冲：元素树 compose 会剔除与 damage 不相交的
    // 节点（k-perf），故不能只把最后一帧的局部 Scene 当全量重绘 —— 会丢静态内容。
    // 帧 1 全量、后续局部，累积得到最终完整图像（与线上「渲染后提交」语义同构）。
    for _ in 0..frames.max(1) {
        // 与线上主循环同构：真实时钟给动画，限幅 dt 给逻辑。
        app.advance_clock(1.0 / 60.0);
        app.update(1.0 / 60.0);
        app.render_into(engine, size, &mut scene);
        // 图层命令由外壳消费：这里记下动画时长，其余（Create / Content / …）离屏不需要。
        for op in app.take_layer_commands() {
            match op {
                LayerCommand::Animate { id, anim } => {
                    layer_anims.retain(|(other, ..)| *other != id);
                    let total = Duration::from_millis(
                        u64::from(anim.delay_ms) + u64::from(anim.duration_ms),
                    );
                    layer_anims.push((id, anim.serial, Instant::now() + total));
                }
                LayerCommand::Destroy { id } => {
                    layer_anims.retain(|(other, ..)| *other != id);
                }
                _ => {}
            }
        }
        let damage = app.damage_hint();
        // 本帧无变化（0 面积 damage）：保留上一帧缓冲。
        // CPU 光栅把「裁剪 ∩ 空 damage = 空」误当作「无裁剪」，会让被裁剪的内容整幅重绘、
        // 盖掉无裁剪的覆盖层（如工具提示弹层）—— 线上主循环已跳过，这里补齐同款守卫。
        if damage.is_some_and(|d| d.size.width <= 0.0 || d.size.height <= 0.0) {
            continue;
        }
        rgba = cpu.render(engine, &scene, damage).to_vec();
    }
    // 合成器替身：等所有图层动画走完（真实时长，不缩短），回报完成后树会撤层并整幅重拼。
    if !layer_anims.is_empty() {
        let deadline = layer_anims
            .iter()
            .map(|(_, _, at)| *at)
            .max()
            .unwrap_or_else(Instant::now);
        let wait = deadline
            .saturating_duration_since(Instant::now())
            .min(LAYER_SETTLE_CAP);
        if !wait.is_zero() {
            std::thread::sleep(wait);
        }
        for (id, serial, _) in layer_anims {
            app.on_layer_event(LayerEvent::Done { id, serial });
        }
        app.render_into(engine, size, &mut scene);
        let damage = app.damage_hint();
        if !damage.is_some_and(|d| d.size.width <= 0.0 || d.size.height <= 0.0) {
            rgba = cpu.render(engine, &scene, damage).to_vec();
        }
    }
    let (w, h) = cpu.physical_size();
    save_rgba_png(rgba, w, h, out)
}

/// 把 RGBA8 缓冲写成 PNG。夹具自己驱动帧（需要中途注入指针）时复用这一条，
/// 与 [`render_png`] 的编码路径完全一致。
pub fn save_rgba_png(
    rgba: Vec<u8>,
    width: u32,
    height: u32,
    out: &Path,
) -> Result<(u32, u32), String> {
    let pixmap = resvg::tiny_skia::Pixmap::from_vec(
        rgba,
        resvg::tiny_skia::IntSize::from_wh(width, height).ok_or("尺寸为零")?,
    )
    .ok_or("像素缓冲尺寸不符")?;
    pixmap.save_png(out).map_err(|e| e.to_string())?;
    Ok((width, height))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::role::EtherRole;
    use crate::tree_host::{TreeApp, TreeHost};
    use kanesumi_core::ThemeColor;
    use kanesumi_element::widgets::Border;
    use kanesumi_element::{Action, LayoutProps, Transition, TransitionParams, Tree, WidgetId};

    /// 启动即播 Entrance 的单块：修复前它会被困在合成图层里，PNG 全透明。
    struct EntranceApp {
        config: crate::app::AppConfig,
        done: usize,
    }

    impl TreeApp for EntranceApp {
        fn config(&self) -> &crate::app::AppConfig {
            &self.config
        }
        fn build(&mut self, tree: &mut Tree) {
            let id = tree.insert_with(
                tree.root(),
                Border::new().background(ThemeColor::Primary),
                LayoutProps::default()
                    .with_width(Some(120.0))
                    .with_height(Some(60.0)),
            );
            tree.play_transition(
                id,
                Transition::Entrance { stagger: false },
                TransitionParams::ENTRANCE,
            );
        }
        fn on_action(&mut self, _: &mut Tree, _: WidgetId, _: Action) {}
        fn on_layer_event(
            &mut self,
            _tree: &mut Tree,
            _widget: Option<WidgetId>,
            event: crate::layers::LayerEvent,
        ) {
            if matches!(event, crate::layers::LayerEvent::Done { .. }) {
                self.done += 1;
            }
        }
    }

    /// V34：离屏快照必须等图层动画走完、回报 Done 后再取稳态；否则 Entrance 项只在
    /// 合成图层里，主 Scene / PNG 永远是空白。
    #[test]
    fn entrance_layer_settles_before_png() {
        let engine = kanesumi_element::testing::test_engine();
        let mut host = TreeHost::new(EntranceApp {
            config: crate::app::AppConfig::new(
                "org.ether.test",
                "snapshot-entrance",
                EtherRole::Browser,
                200.0,
                120.0,
            ),
            done: 0,
        });
        let path =
            std::env::temp_dir().join(format!("kanesumi-dc6-snapshot-{}.png", std::process::id()));
        render_png(&mut host, &engine, Size::new(200.0, 120.0), 1.0, 20, &path)
            .expect("快照写出失败");
        assert!(host.app().done > 0, "快照宿主应回报图层动画完成");
        let pixmap = resvg::tiny_skia::Pixmap::load_png(&path).expect("快照 PNG 读取失败");
        let px = pixmap.pixel(60, 30).expect("像素越界");
        assert!(
            px.alpha() > 0,
            "终态主场景应有入场项（修复前此像素为透明，V34）"
        );
        let _ = std::fs::remove_file(&path);
    }
}
