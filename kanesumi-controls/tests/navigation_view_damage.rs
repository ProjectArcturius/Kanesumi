// navigation_view_damage —— 侧栏行内悬停的损伤必须收窄到那一行。
//
// 背景（2026-12-09 性能）：侧栏是**一个**自绘节点（项列表 + 页脚 + chrome 都由
// `MetroNavigationView::paint` 一笔笔画），元素树默认按命令外接框计损伤 —— 于是行内悬停
// 会被算成整块（真机 960×720 窗口实测 324×939 = 整窗 20.56%），切页时叠加指示条动画直接
// 把整窗撑成 100%。控件改为用 `PaintCtx::damage` 声明实际变化的行；本测试钉住这条契约。

use kanesumi_controls::{MetroNavigationView, NavigationViewItem};
use kanesumi_core::Point;
use kanesumi_element::testing::TestHarness;
use kanesumi_element::LayoutProps;

const W: f32 = 960.0;
const H: f32 = 720.0;

fn harness() -> (TestHarness, kanesumi_element::WidgetId) {
    let mut h = TestHarness::new(W, H);
    let nav = MetroNavigationView::new(vec![
        NavigationViewItem::new("一"),
        NavigationViewItem::new("二"),
        NavigationViewItem::new("三"),
        NavigationViewItem::new("四"),
        NavigationViewItem::new("五"),
    ]);
    let id = h.tree.insert_with(
        h.root(),
        nav,
        LayoutProps::default()
            .with_width(Some(W))
            .with_height(Some(H)),
    );
    (h, id)
}

/// 行内悬停：损伤只覆盖那一行（宽 ≤ 紧凑栏 + 阴影，高 ≈ 一行），绝不是整块。
#[test]
fn pane_hover_damages_one_row_not_the_whole_pane() {
    let (mut h, _nav) = harness();
    h.frame();
    // 960 宽 → Auto 落在 LeftCompact（48 图标栏）；项区首行 40..80，取行心。
    h.move_to(Point::new(24.0, 60.0));
    let first = h.frame().clone();
    let d1 = first.damage.expect("行内悬停应产出局部损伤");
    assert!(
        d1.size.width <= 56.0,
        "损伤宽度应只覆盖紧凑栏（含 2px 阴影），实际 {d1:?}"
    );
    assert!(
        d1.size.height <= 48.0,
        "损伤高度应只覆盖被悬停的那一行，实际 {d1:?}"
    );
    // 换到下一行：旧行 ∪ 新行，仍然远小于整块。
    h.move_to(Point::new(24.0, 100.0));
    let second = h.frame().clone();
    let d2 = second.damage.expect("换行悬停应产出局部损伤");
    assert!(
        d2.size.height <= 96.0,
        "旧行 ∪ 新行也应收在两条行高内，实际 {d2:?}"
    );
}
