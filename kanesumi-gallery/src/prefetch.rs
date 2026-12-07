// prefetch.rs —— 运行时预热（pf-4）：把「下一批可能进入的页」的冷成本挪到后台线程。
//
// 为什么需要：导航转场是**图层动画**（合成器推进，动画期间树不重画），所以「点侧栏 →
// 新页首帧」就是**唯一**一帧：它要现排整页文字、现查现光栅整页图标。12-06 真机判门里
// 这一帧 36.80 ms（paint 25.81 + arrange 7.37），而转场本身并没有逐帧成本。
//
// 两条冷成本、两种预热：
// 1. **图标**：`SymbolIcon` 首次绘制要走 freedesktop 主题查找（`hicolor` 有 649 个子目录，
//    一次 miss 实测 25~50 ms）再光栅化。`prefetch_icon` 把结果放进进程级缓存。
// 2. **文字**：`Label` / `SummaryText` 的换行是逐折行点量前缀（O(n²) 次塑形），冷缓存
//    一段 30 字说明 1.1~1.5 ms（参 `cards::prewarm_text`）。预热后同一调用 0.02 ms。
//
// 时机：首帧后一次性起线程，**不 join、不阻塞任何帧**。之所以等到首帧后：pf-3 的
// `prewarm` 在首帧前汇合，那里只留「首帧必须就绪」的侧栏图标；页级预热属于「下一批
// 可能进入的页」，晚一点没有关系，早一点会拖慢冷启动。
//
// 边界（诚实记录）：只覆盖**与窗口宽度无关**的卡片文字，加上按「布局完成时的内容宽」
// 算一次的页标题 / 说明。窗口随后改变宽度时，页头说明段仍可能付一次冷排版。

use kanesumi_canvas::text::TextEngine;
use kanesumi_core::MetroTheme;

/// 起后台预热线程：卡片文字 + 页头文字（与窗口宽度无关 / 只算一次的冷排版）。
///
/// `content_width` 是布局后的内容区宽（根矩形减侧栏）。图标另有 [`spawn_icons`]：
/// 表面缩放在拿到 configure 之前是 1.0，图标缓存键是物理像素，必须按真实缩放另起一次。
pub fn spawn_text(
    engine: TextEngine,
    theme: MetroTheme,
    content_width: f32,
) -> std::thread::JoinHandle<()> {
    let spawned = std::thread::Builder::new()
        .name("kanesumi-prefetch-text".into())
        .spawn(move || {
            crate::cards::prewarm_text(&engine, &theme);
            crate::page::prewarm_text(&engine, &theme, content_width);
        });
    match spawned {
        Ok(handle) => handle,
        Err(e) => {
            // 预热只是优化：起不了线程不算错误，首帧照旧付冷成本（给一个已结束的句柄）。
            log::warn!("文字预热线程启动失败（首帧将付冷成本）：{e}");
            std::thread::spawn(|| {})
        }
    }
}

/// 起后台图标预热线程（`scale` = 表面缩放；缩放变化时由外壳再调一次）。
pub fn spawn_icons(scale: f32) {
    let spawned = std::thread::Builder::new()
        .name("kanesumi-prefetch-icon".into())
        .spawn(move || warm_icons(scale));
    if let Err(e) = spawned {
        log::warn!("图标预热线程启动失败（首帧将付冷成本）：{e}");
    }
}

/// 图标预热：目录里每张卡 / 每个分类 / 侧栏用到的 Symbol，按卡片尺寸与侧栏尺寸各光栅一次。
///
/// `scale` 取表面缩放：`Symbol::prefetch_icon(size_pt, scale)` 的缓存键是物理像素，
/// 档位错了真实绘制仍会 miss（参 `symbol::icon_for`）。
fn warm_icons(scale: f32) {
    for info in crate::catalog::CONTROLS {
        let _ = info.symbol.prefetch_icon(crate::cards::ICON_SIZE, scale);
    }
    for cat in crate::catalog::Category::ALL {
        let _ = cat.symbol().prefetch_icon(crate::cards::ICON_SIZE, scale);
        // 侧栏：`NavigationView` 的图标是 16pt（pf-3 的 `prewarm` 已在首帧前覆盖 1.0/2.0
        // 两档；这里按真实缩放再补一次，分数倍率也能命中）。
        let _ = cat.symbol().prefetch_icon(16.0, scale);
    }
}
