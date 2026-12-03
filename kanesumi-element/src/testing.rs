// testing.rs —— 无外壳测试夹具。参 ELEMENT_TREE §Ⅹ E1。
//
// 在没有 Wayland 会话的环境（Windows、CI、Arch 终端）里驱动整棵树：出帧、指针、键盘、IME，
// 并提供控件迁移时**每个控件都必须通过**的三条通用保险断言（ROADMAP M2-5）：
//   1. `assert_contained`       —— 所有可见节点矩形 ⊆ 父矩形；
//   2. `assert_no_hit_outside`  —— 控件矩形外 1px 不命中该控件（及其子树）；
//   3. `assert_paint_within`    —— 控件绘制命令 ⊆ rect ⊕ paint_overflow ⊕ 焦点视觉。
//
// 字体找不到时 **panic 并说明**，不静默跳过（静默跳过的测试比没有测试更危险，审计 §Ⅴ-5）。

use std::path::PathBuf;

use kanesumi_canvas::SceneCommand;
use kanesumi_canvas::text::TextEngine;
use kanesumi_core::{MetroTheme, Point, Rect, Size};

use crate::event::{Key, Modifiers, PointerButton};
use crate::id::WidgetId;
use crate::tree::{Action, FrameOutput, Tree};

/// 测试字体查找：`KANESUMI_TEST_FONT` → Linux 常见 CJK / 拉丁字体 → Windows 雅黑 / Segoe UI。
pub fn find_test_font() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("KANESUMI_TEST_FONT") {
        let p = PathBuf::from(p);
        if p.exists() {
            return Some(p);
        }
    }
    [
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/local/share/fonts/s/SourceHanSansSC_Bold.otf",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "C:/Windows/Fonts/msyh.ttc",
        "C:/Windows/Fonts/segoeui.ttf",
    ]
    .into_iter()
    .map(PathBuf::from)
    .find(|p| p.exists())
}

/// 测试用 `TextEngine`。找不到字体直接 panic（带修复提示）。
pub fn test_engine() -> TextEngine {
    let path = find_test_font().expect("测试字体缺失：请设置 KANESUMI_TEST_FONT=<字体路径>");
    TextEngine::load(&path).unwrap_or_else(|e| panic!("测试字体加载失败 {path:?}: {e:?}"))
}

/// 测试夹具：树 + 字体 + 表面尺寸。
#[non_exhaustive]
pub struct TestHarness {
    pub tree: Tree,
    pub engine: TextEngine,
    pub size: Size,
    pub last: FrameOutput,
}

impl TestHarness {
    pub fn new(width: f32, height: f32) -> Self {
        Self::with_theme(width, height, MetroTheme::ether_dark())
    }

    pub fn with_theme(width: f32, height: f32, theme: MetroTheme) -> Self {
        Self {
            tree: Tree::new(theme),
            engine: test_engine(),
            size: Size::new(width, height),
            last: FrameOutput::default(),
        }
    }

    pub fn root(&self) -> WidgetId {
        self.tree.root()
    }

    /// 出一帧（dt = 1/60s）。出帧即视为外壳提交本帧，随即汇报内容就绪。
    pub fn frame(&mut self) -> &FrameOutput {
        self.frame_with_layout(|_| {})
    }

    /// 同生产 TreeHost 在本帧布局后同步依赖几何的视觉属性。
    pub fn frame_with_layout(&mut self, after_layout: impl FnOnce(&mut Tree)) -> &FrameOutput {
        self.tree.tick_timers(1.0 / 60.0);
        self.last = self.tree.frame_with_layout(&self.engine, self.size, 1.0 / 60.0, after_layout);
        let painted = std::mem::take(&mut self.last.painted);
        self.tree.report_content_committed(&painted);
        self.last.painted = painted;
        &self.last
    }

    /// 连续出帧直到动画停止（最多 10 秒模拟时间，防死循环）。
    pub fn settle(&mut self) {
        self.frame();
        for _ in 0..600 {
            if !self.last.animating && !self.tree.needs_frame() {
                return;
            }
            self.frame();
        }
        panic!("动画 10 秒内未到稳态");
    }

    /// 模拟空闲流逝 `secs` 秒（外壳空闲兜底唤醒的等价物）：推进定时器，有到期者再出一帧。
    pub fn idle(&mut self, secs: f64) {
        self.tree.tick_timers(secs);
        if self.tree.needs_frame() {
            self.last = self.tree.frame(&self.engine, self.size, secs);
            let painted = std::mem::take(&mut self.last.painted);
            self.tree.report_content_committed(&painted);
            self.last.painted = painted;
        }
    }

    /// 等 Kanesumi 统一解码服务空闲，随后出一帧让就绪的节点重画。
    ///
    /// 解码在后台线程（参 docs/CANVAS_PLAN.md §Ⅳ C3），元素树在 paint 时只查缓存并登记
    /// 定时器；本方法把「后台完成 → 定时器到期 → `update` 失效 → 重画」这条链一次跑完，
    /// 供断言图像命令的测试使用。超时即 panic（静默跳过比没有测试更危险）。
    pub fn wait_decodes(&mut self) {
        let svc = kanesumi_canvas::decode::global();
        // 先出一帧：让「查缓存 → 提交请求」这一步发生（首次调用尤其必要，此时还没有任何请求）。
        self.frame();
        assert!(
            svc.wait_idle(std::time::Duration::from_secs(10)),
            "后台解码 10 秒内未完成"
        );
        // 再出一帧：定时器到期 → `update` 见就绪 → 失效重画。
        self.frame();
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        self.size = Size::new(width, height);
    }

    pub fn rect(&self, id: WidgetId) -> Rect {
        self.tree.rect(id).expect("节点不存在")
    }

    pub fn center(&self, id: WidgetId) -> Point {
        self.rect(id).center()
    }

    pub fn move_to(&mut self, pos: Point) {
        self.tree.pointer_move(pos);
    }

    pub fn press_at(&mut self, pos: Point, button: PointerButton) {
        self.tree.pointer_move(pos);
        self.tree.pointer_down(pos, button, Modifiers::NONE);
    }

    pub fn release_at(&mut self, pos: Point, button: PointerButton) {
        self.tree.pointer_up(pos, button, Modifiers::NONE);
    }

    /// 左键点击一个坐标（移动 → 按下 → 释放），随后出一帧。
    pub fn click_at(&mut self, pos: Point) {
        self.press_at(pos, PointerButton::Left);
        self.release_at(pos, PointerButton::Left);
        self.frame();
    }

    /// 左键点击控件中心。
    pub fn click(&mut self, id: WidgetId) {
        let c = self.center(id);
        self.click_at(c);
    }

    /// 双击一个坐标（移动 → 按下 → 双击 → 释放），随后出一帧。
    ///
    /// 次序照外壳：双击是**第二次按下之后**追加的一投，单击语义不丢（参 `event.rs` 的
    /// `DoubleTapped` 注释）。测试里不必真的排两次按下，故直接投合成事件。
    pub fn double_click_at(&mut self, pos: Point) {
        self.press_at(pos, PointerButton::Left);
        self.tree.pointer_double(pos, PointerButton::Left);
        self.release_at(pos, PointerButton::Left);
        self.frame();
    }

    pub fn right_click(&mut self, id: WidgetId) {
        let c = self.center(id);
        self.press_at(c, PointerButton::Right);
        self.release_at(c, PointerButton::Right);
        self.frame();
    }

    /// 按键；返回是否被消费。随后出一帧。
    pub fn key(&mut self, key: Key) -> bool {
        self.key_with(key, Modifiers::NONE)
    }

    pub fn key_with(&mut self, key: Key, modifiers: Modifiers) -> bool {
        let handled = self.tree.key_down(key, modifiers);
        self.frame();
        handled
    }

    pub fn tab(&mut self) {
        self.key(Key::Tab);
    }

    pub fn shift_tab(&mut self) {
        self.key_with(
            Key::Tab,
            Modifiers {
                shift: true,
                ..Modifiers::NONE
            },
        );
    }

    /// 以 IME 提交的方式输入文本（与外壳文本输入同路径）。
    pub fn type_text(&mut self, text: &str) {
        self.tree.commit(text.to_string());
        self.frame();
    }

    pub fn take_actions(&mut self) -> Vec<(WidgetId, Action)> {
        self.tree.take_actions()
    }

    /// 取走本批动作中类型为 `A` 的那些（其余丢弃）。
    pub fn take<A: 'static>(&mut self) -> Vec<(WidgetId, A)> {
        self.tree
            .take_actions()
            .into_iter()
            .filter_map(|(id, a)| a.downcast::<A>().ok().map(|a| (id, *a)))
            .collect()
    }

    // ── 保险断言 ────────────────────────────────────────────────────────────

    /// 所有可见节点矩形 ⊆ 父矩形。
    pub fn assert_contained(&self) {
        let mut bad = Vec::new();
        for id in self.tree.all_ids() {
            let (Some(r), Some(p)) = (self.tree.rect(id), self.tree.parent(id)) else {
                continue;
            };
            if !self.tree.is_visible(id) || self.tree.scrolls_children(p) {
                continue;
            }
            let pr = self.rect(p);
            if !within(r, pr, 0.01) {
                bad.push(format!("{} {r:?} ⊄ {} {pr:?}", self.tree.type_name(id), self.tree.type_name(p)));
            }
        }
        assert!(bad.is_empty(), "矩形越出父矩形：\n{}", bad.join("\n"));
    }

    /// 控件矩形外 1px（四边中点 + 四角）不命中该控件及其子树。
    pub fn assert_no_hit_outside(&self, id: WidgetId) {
        let r = self.rect(id);
        let (x0, y0, x1, y1) = (r.origin.x - 1.0, r.origin.y - 1.0, r.right() + 1.0, r.bottom() + 1.0);
        let (cx, cy) = (r.center().x, r.center().y);
        for p in [
            Point::new(x0, cy),
            Point::new(x1, cy),
            Point::new(cx, y0),
            Point::new(cx, y1),
            Point::new(x0, y0),
            Point::new(x1, y0),
            Point::new(x0, y1),
            Point::new(x1, y1),
        ] {
            if let Some(h) = self.tree.hit(p) {
                assert!(
                    !self.tree.is_ancestor_or_self(id, h),
                    "{} 矩形 {r:?} 外 1px 的点 {p:?} 仍命中其子树（{}）",
                    self.tree.type_name(id),
                    self.tree.type_name(h)
                );
            }
        }
    }

    /// 控件自绘命令的**可见范围** ⊆ rect ⊕ 焦点视觉（2px）⊕ `extra`（控件声明的 `paint_overflow`）。
    ///
    /// 可见范围 = 命令矩形 ∩ 控件自己压入的裁剪（如输入框把滚动中的长文本裁到内容区）。
    /// 完全被裁掉的命令不参与判定。
    pub fn assert_paint_within(&self, id: WidgetId, extra: crate::props::Insets) {
        let allowed = crate::props::Insets::all(2.0).inflate(extra.inflate(self.rect(id)));
        let mut clips: Vec<Option<Rect>> = Vec::new();
        for cmd in self.tree.painted(id) {
            let r = match cmd {
                SceneCommand::PushClip { rect } => {
                    let top = clips.last().copied().flatten();
                    let next = match (clips.is_empty(), top) {
                        (true, _) => Some(*rect),
                        (false, Some(t)) => t.intersect(*rect),
                        (false, None) => None,
                    };
                    clips.push(next);
                    continue;
                }
                SceneCommand::PopClip => {
                    clips.pop();
                    continue;
                }
                SceneCommand::FillRect { rect, .. }
                | SceneCommand::StrokeRect { rect, .. }
                | SceneCommand::Text { rect, .. }
                | SceneCommand::RichText { rect, .. }
                | SceneCommand::Image { rect, .. } => *rect,
                SceneCommand::Arc {
                    center,
                    radius,
                    thickness,
                    ..
                } => {
                    let e = radius + thickness / 2.0;
                    Rect::new(center.x - e, center.y - e, e * 2.0, e * 2.0)
                }
                SceneCommand::Triangle { p0, p1, p2, .. } => {
                    let x0 = p0.x.min(p1.x).min(p2.x);
                    let y0 = p0.y.min(p1.y).min(p2.y);
                    let x1 = p0.x.max(p1.x).max(p2.x);
                    let y1 = p0.y.max(p1.y).max(p2.y);
                    Rect::new(x0, y0, x1 - x0, y1 - y0)
                }
                // `SceneCommand` 是 `#[non_exhaustive]`：新图元在这里没有矩形可判，
                // 直接跳过——它们自己的越界约束应由新增图元时补的用例覆盖。
                _ => continue,
            };
            let r = match clips.last() {
                None => r,
                Some(None) => continue,
                Some(Some(c)) => match c.intersect(r) {
                    Some(v) => v,
                    None => continue,
                },
            };
            assert!(
                within(r, allowed, 0.5),
                "{} 绘制越界：{cmd:?} ⊄ {allowed:?}",
                self.tree.type_name(id)
            );
        }
    }
}

fn within(inner: Rect, outer: Rect, eps: f32) -> bool {
    inner.origin.x >= outer.origin.x - eps
        && inner.origin.y >= outer.origin.y - eps
        && inner.right() <= outer.right() + eps
        && inner.bottom() <= outer.bottom() + eps
}

// ── 无障碍契约（E3：access.rs 快照 + 契约的夹具入口。追加于文件末尾）──────────────

impl TestHarness {
    /// 无障碍快照（内容树的纯数据镜像，见 `access::AccessNode`）。
    pub fn access_snapshot(&self) -> crate::access::AccessNode {
        self.tree.access_snapshot()
    }

    /// 无障碍契约断言：可聚焦必有非空角色与名字、报告 bounds 与命中区一致、
    /// 禁用态与框架状态一致（隐藏元素不出现由快照走树保证，见 `hidden_subtree_absent_from_snapshot`）。
    /// 违例全量收集后一次性报出（消息带控件类型名，便于定位）。
    pub fn assert_access_contract(&self) {
        let snap = self.access_snapshot();
        let vs = crate::access::check_access_contract(&self.tree, &snap);
        if vs.is_empty() {
            return;
        }
        let lines: Vec<String> = vs
            .iter()
            .map(|v| {
                format!(
                    "  [{}] {} {}: {}",
                    v.id.to_u64(),
                    self.tree.type_name(v.id),
                    v.kind.label(),
                    v.detail
                )
            })
            .collect();
        panic!(
            "无障碍契约违例 {} 条：\n{}",
            vs.len(),
            lines.join("\n")
        );
    }
}
