// list_view_entrance_visible —— V34 回归：Entrance 开启时首批项必须在稳态主 Scene 中可见，
// 且与 `with_entrance(false)` 的终态逐像素一致。
//
// 为什么测试要亲手回报 `LayerOutcome::Done`：Entrance 由元素树的合成图层承载（图层内容不进
// 主 Scene），终态要等合成器回报完成、树撤层并整幅重拼后才回到主 Scene。测试里没有合成器，
// 因此在拿到 `Animate` 命令（证明动画按时长 / 错位发起）后立即回报完成 —— 只模拟完成时刻，
// 不改动画参数；真实时长由 `snapshot::render_png` 的合成器替身覆盖。

use kanesumi_canvas::{Scene, SceneCommand};
use kanesumi_controls::ListView;
use kanesumi_element::testing::TestHarness;
use kanesumi_element::widgets::Label;
use kanesumi_element::{LayerOp, LayerOutcome, LayoutProps, TransitionParams, WidgetId};
use kanesumi_render::CpuRenderer;
use kanesumi_render::TextRenderTuning;

const WIDTH: f32 = 420.0;
const HEIGHT: f32 = 240.0;
const ROWS: usize = 6;

fn build(entrance: bool) -> (TestHarness, WidgetId) {
    let mut h = TestHarness::new(WIDTH, HEIGHT);
    let list = ListView::new(ROWS, |b, i| {
        b.push(Label::new(format!("行 {i}")));
    })
    .with_entrance(entrance);
    let id = h.tree.insert_with(
        h.root(),
        list,
        LayoutProps::default()
            .with_width(Some(WIDTH))
            .with_height(Some(HEIGHT)),
    );
    (h, id)
}

/// 主 / 图层 Scene 里的项文字（模板只放这一条 Label）。
fn item_texts(scene: &Scene) -> Vec<String> {
    scene
        .commands
        .iter()
        .filter_map(|c| match c {
            SceneCommand::Text { content, .. } if content.starts_with("行 ") => {
                Some(content.clone())
            }
            _ => None,
        })
        .collect()
}

fn raster(h: &TestHarness) -> Vec<u8> {
    let mut cpu = CpuRenderer::new(WIDTH, HEIGHT, 1.0);
    cpu.set_text_tuning(TextRenderTuning::identity());
    cpu.render(&h.engine, &h.last.scene, None).to_vec()
}

fn ink_pixels(rgba: &[u8]) -> usize {
    rgba.chunks_exact(4).filter(|p| p[3] > 0).count()
}

#[test]
fn entrance_keeps_first_batch_visible_and_matches_no_entrance_terminal() {
    // ── Entrance 开启：首帧项在合成图层里，主 Scene 不含它们（V34 的可见症状）。
    let (mut on, list) = build(true);
    let mut ops = on.tree.take_layer_ops();
    let mut frames = 1;
    if !ops.iter().any(|o| matches!(o, LayerOp::Animate { .. })) {
        on.frame();
        frames += 1;
        ops.extend(on.tree.take_layer_ops());
    }
    let realized = on.tree.get::<ListView>(list).unwrap().realized_count();
    assert_eq!(realized, ROWS);

    let creates = ops
        .iter()
        .filter(|o| matches!(o, LayerOp::Create { .. }))
        .count();
    assert_eq!(
        creates, ROWS,
        "每个可见项各建一个合成图层（Entrance 未被跳过）"
    );

    let mut delays: Vec<u32> = ops
        .iter()
        .filter_map(|o| match o {
            LayerOp::Animate { spec, .. } => Some(spec.delay_ms),
            _ => None,
        })
        .collect();
    delays.sort_unstable();
    assert_eq!(
        delays,
        (0..ROWS as u32).map(|i| i * 30).collect::<Vec<_>>(),
        "逐项错位 30 ms 必须保留（动画未被缩短）"
    );
    let duration = ops.iter().find_map(|o| match o {
        LayerOp::Animate { spec, .. } => Some(spec.duration_ms),
        _ => None,
    });
    assert_eq!(
        duration,
        Some(TransitionParams::ENTRANCE.duration_ms),
        "Entrance 时长不得改动"
    );

    // 图层内容里确实有这 6 条文字 —— 证明不是「没画」，只是不在主 Scene。
    let layer_items: usize = ops
        .iter()
        .filter_map(|o| match o {
            LayerOp::Content { scene, .. } => Some(item_texts(scene).len()),
            _ => None,
        })
        .sum();
    assert_eq!(layer_items, ROWS, "图层内容应包含全部首批项");
    assert!(
        item_texts(&on.last.scene).is_empty(),
        "未回报完成前，主 Scene 不应假装已有这些项（V34 原状）"
    );

    // 合成器回报完成 → 树撤层；再跑满 20 帧取稳态。
    let done: Vec<(WidgetId, u32)> = ops
        .iter()
        .filter_map(|o| match o {
            LayerOp::Animate { id, spec } => Some((*id, spec.serial)),
            _ => None,
        })
        .collect();
    for (shell, serial) in &done {
        on.tree.on_layer_event(*shell, *serial, LayerOutcome::Done);
        assert!(!on.tree.is_layer(*shell), "Done 后图层必须撤下");
    }
    for _ in frames..20 {
        on.frame();
    }
    let on_items = item_texts(&on.last.scene);
    assert_eq!(
        on_items.len(),
        ROWS,
        "20 帧稳态主 Scene 应包含全部首批项，实际 {on_items:?}"
    );
    let on_pixels = raster(&on);
    assert!(
        ink_pixels(&on_pixels) > 500,
        "首批项应有可见墨迹，实际 {} 像素",
        ink_pixels(&on_pixels)
    );

    // ── Entrance 关闭：同一份数据跑满 20 帧，终态逐像素对比。
    let (mut off, _) = build(false);
    for _ in 0..20 {
        off.frame();
    }
    assert_eq!(item_texts(&off.last.scene).len(), ROWS);
    let off_pixels = raster(&off);
    assert_eq!(
        on_pixels, off_pixels,
        "Entrance 开启的终态必须与 with_entrance(false) 逐像素一致"
    );
}
