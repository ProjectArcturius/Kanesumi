// drive.rs —— Gallery 性能驱动（pf-1）。参 docs/elegance/tasks/pf-1-perf-gate.md §做什么 1。
//
// 为什么在应用内驱动：无头合成器没有可用且不需要 root 的指针注入口（tp-a7 §3）。这里只向
// 元素树公开的输入 API 投事件，和真人操作走同一条命中 / 动作路径；所有等待都由 `tick` 的
// 帧时钟推进，不用墙钟 sleep。驱动期间 `next_wake_hint` 保证空闲也会醒来推进，结束后
// `EXIT_GRACE_SECS` 秒退出 0。
//
// 驱动段边界写成 frames 日志里的 `# drive=<段名> begin/end` 标记行；frames 日志由 harness
// 写，gallery 只追加标记，不改 harness 的日志格式。静置段（pf-5）的 `end` 行追加
// `frames=` / `cpu_pct=` 等统计，汇总器据此判「静置 10 s：0 帧 / 0%」。

use std::io::Write;
use std::time::{Duration, Instant};

use kanesumi_controls::{ItemsRepeater, MetroFrame, MetroNavigationView, MetroScrollView};
use kanesumi_core::{Point, Rect};
use kanesumi_harness::element::access::AccessNode;
use kanesumi_harness::element::{AccessRole, Key, Modifiers, PointerButton, Tree, WidgetId};

use crate::catalog::Category;
use crate::env::{DriveConfig, DriveSegment};
use crate::frame::PageId;

/// 每段开始前等布局 / 转场落定（帧时钟；含 300 ms 导航转场余量）。
const PREPARE_SECS: f64 = 0.40;
/// 悬停每项停留 120 ms。
const HOVER_DWELL: f64 = 0.120;
/// 导航每页停 400 ms（含转场）。
const NAV_DWELL: f64 = 0.400;
/// 弹层打开 / 关闭后的落定时间。
const POPUP_OPEN_WAIT: f64 = 0.40;
const POPUP_CLOSE_WAIT: f64 = 0.30;
/// 滚动速度（逻辑像素/秒）：旧驱动 48 px @60 Hz = 2880 px/s。
const SCROLL_PX_PER_SEC: f32 = 2880.0;
/// 驱动结束后的退出宽限。
pub const EXIT_GRACE_SECS: f64 = 1.5;
/// hover 目标页：示例控件最多的真页。
const HOVER_PAGE: &str = "button";
/// 滚动兜底页。
const SCROLL_PAGE: &str = "items-repeater";
/// 弹层目标：ComboBox / 菜单（下拉按钮）/ 浮出控件（内容对话框）。
const POPUP_PAGES: [&str; 3] = ["combo-box", "drop-down-button", "content-dialog"];
/// 静置段时长（pf-1 硬指标：静置 10 s）。
pub const IDLE_SECS: f64 = 10.0;
/// 进入静置段后先等动画落定：连续这么久没有出帧请求才开始计时。
/// 弹层 / 导航的收尾动画约 0.25 s，0.5 s 留一倍余量。
const IDLE_SETTLE_SECS: f64 = 0.5;
/// 落定等待上限：等不到静止也开测（标记行写 `settle_cap=1`），不无限挂住闸门。
const IDLE_SETTLE_MAX_SECS: f64 = 3.0;
/// `/proc/self/stat` 的 utime / stime 单位是 USER_HZ：Linux 固定 100，与内核 CONFIG_HZ 无关。
const USER_HZ: f64 = 100.0;

/// 外壳每帧交给驱动的树句柄（frame 与 nav 在 `GalleryV2::build` 后固定）。
#[derive(Debug, Clone, Copy)]
pub struct DriveView {
    pub frame: Option<WidgetId>,
    pub nav: Option<WidgetId>,
}

/// 驱动对 App 的请求（导航 / 返回由外壳执行；驱动不自己改页栈）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriveRequest {
    Navigate(PageId),
    Back,
}

/// 当前页（`MetroFrame` 的 current）。
fn current_page(tree: &Tree, view: DriveView) -> Option<PageId> {
    let frame = view.frame?;
    tree.get::<MetroFrame<PageId>>(frame)
        .and_then(|f| f.current().copied())
}

fn page_root(tree: &Tree, view: DriveView) -> Option<WidgetId> {
    let frame = view.frame?;
    tree.children(frame).first().copied()
}

/// 当前页第一个可滚动容器（DFS 先序）：`MetroScrollView` 或 `ItemsRepeater`。
///
/// 为什么不止页根：items-repeater 页在 1536x960 下页根只有 504 高、不可滚，真正的
/// 滚动器是示例里的 `ItemsRepeater`（240 高、40 行）；只认页根会把「短页」误判成
/// 不可滚并反复切页。
pub(crate) fn first_scrollable(tree: &Tree, page: WidgetId) -> Option<WidgetId> {
    let mut stack = vec![page];
    while let Some(id) = stack.pop() {
        if tree
            .get::<MetroScrollView>(id)
            .is_some_and(|s| s.max_offset() > 1.0)
        {
            return Some(id);
        }
        if tree
            .get::<ItemsRepeater>(id)
            .is_some_and(|r| r.max_offset() > 1.0)
        {
            return Some(id);
        }
        stack.extend(tree.children(id).iter().rev().copied());
    }
    None
}

/// 滚动状态 `(offset, max_offset)`；未知类型 → None。
fn scroll_state(tree: &Tree, id: WidgetId) -> Option<(f32, f32)> {
    if let Some(s) = tree.get::<MetroScrollView>(id) {
        return Some((s.offset, s.max_offset()));
    }
    tree.get::<ItemsRepeater>(id)
        .map(|r| (r.offset(), r.max_offset()))
}

fn access_node(node: &AccessNode, id: WidgetId) -> Option<&AccessNode> {
    if node.id == id {
        return Some(node);
    }
    node.children.iter().find_map(|c| access_node(c, id))
}

/// 侧栏各项的中心点（合成项几何来自 NavigationView 的 `access_items`）。
pub(crate) fn nav_item_points(tree: &Tree, nav: WidgetId) -> Vec<Point> {
    let snap = tree.access_snapshot();
    let Some(node) = access_node(&snap, nav) else {
        return Vec::new();
    };
    node.items
        .iter()
        .filter(|item| item.role == AccessRole::ListItem && !item.disabled)
        .map(|item| item.bounds.center())
        .collect()
}

fn focusable_point(node: &AccessNode, skip: WidgetId, viewport: Rect) -> Option<Point> {
    if node.id == skip || !node.focusable || node.role == Some(AccessRole::Page) {
        return None;
    }
    let bounds = node.bounds;
    let center = bounds.center();
    let fills_view = bounds.size.width >= viewport.size.width * 0.98
        && bounds.size.height >= viewport.size.height * 0.98;
    (bounds.size.width >= 4.0
        && bounds.size.height >= 4.0
        && viewport.contains(center)
        && !fills_view)
        .then_some(center)
}

/// 内容区可悬停控件的中心点（先序，跳过页根与铺满视口的容器）。
pub(crate) fn content_points(tree: &Tree, page: WidgetId, viewport: Rect) -> Vec<Point> {
    let snap = tree.access_snapshot();
    let Some(root) = access_node(&snap, page) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    fn walk(node: &AccessNode, skip: WidgetId, viewport: Rect, out: &mut Vec<Point>) {
        if let Some(p) = focusable_point(node, skip, viewport)
            && !out
                .iter()
                .any(|q| (q.x - p.x).abs() < 2.0 && (q.y - p.y).abs() < 2.0)
        {
            out.push(p);
        }
        for child in &node.children {
            walk(child, skip, viewport, out);
        }
    }
    walk(root, page, viewport, &mut out);
    out
}

/// 内容区第一个可交互控件中心（弹层触发点）。
pub(crate) fn first_focusable(tree: &Tree, page: WidgetId, viewport: Rect) -> Option<Point> {
    let snap = tree.access_snapshot();
    let root = access_node(&snap, page)?;
    fn walk(node: &AccessNode, skip: WidgetId, viewport: Rect) -> Option<Point> {
        if let Some(p) = focusable_point(node, skip, viewport) {
            return Some(p);
        }
        node.children
            .iter()
            .find_map(|child| walk(child, skip, viewport))
    }
    walk(root, page, viewport)
}

/// NavigationView 返回键中心（`back_rect` 与绘制同源）。
pub(crate) fn back_point(tree: &Tree, nav: WidgetId) -> Option<Point> {
    let rect = tree.rect(nav)?;
    tree.get::<MetroNavigationView>(nav)?
        .back_rect(rect)
        .map(|r| r.center())
}

fn click(tree: &mut Tree, pos: Point) {
    tree.pointer_move(pos);
    tree.pointer_down(pos, PointerButton::Left, Modifiers::NONE);
    tree.pointer_up(pos, PointerButton::Left, Modifiers::NONE);
}

fn press_escape(tree: &mut Tree) {
    tree.key_down(Key::Escape, Modifiers::NONE);
}

/// 往 frames 日志追加一行驱动标记。**不用** `perf::write_log`：它在 1 MB 时整文件
/// 重写，标记行会把前面的驱动段冲掉；这里只追加，日志尺寸由 gate 的驱动时长控制。
pub fn append_marker(text: &str) {
    let Some(path) = kanesumi_harness::perf::state_log_path("ether-harness-frames.log") else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let line = format!("# drive={text}\n");
        let _ = file.write_all(line.as_bytes());
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    Prepare { requested: bool },
    Scroll,
    Hover,
    Nav,
    Popup,
    /// 静置前等动画落定：`since` = 进入时刻，`quiet_since` = 连续无出帧请求的起点。
    IdleSettle {
        since: Instant,
        quiet_since: Option<Instant>,
    },
    /// 静置计时中（用单调时钟，不用帧时钟 —— 静置期本来就不该出帧）。
    Idle {
        began: Instant,
        cpu_at_begin: Option<f64>,
        settle_ms: f64,
        settle_cap: bool,
        busy_ticks: u32,
    },
    Next,
    Grace,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PopupStage {
    Open,
    WaitOpen,
    WaitClose,
    WaitNext,
}

/// 帧时钟驱动的状态机。外壳每帧调 [`Self::tick`]，取走 [`Self::take_markers`] 落盘。
pub struct Driver {
    cfg: DriveConfig,
    seg: usize,
    phase: Phase,
    wait: f64,
    markers: Vec<String>,
    /// hover / nav 的目标点（先侧栏、后内容）。
    points: Vec<Point>,
    idx: usize,
    hold: f64,
    back: Option<Point>,
    back_done: bool,
    scroll_target: Option<WidgetId>,
    scroll_dir: f32,
    scroll_t: f64,
    popup_i: usize,
    popup_stage: PopupStage,
    grace: f64,
    exit: bool,
}

impl Driver {
    pub fn new(cfg: DriveConfig) -> Self {
        Self {
            cfg,
            seg: 0,
            phase: Phase::Prepare { requested: false },
            wait: PREPARE_SECS,
            markers: Vec::new(),
            points: Vec::new(),
            idx: 0,
            hold: 0.0,
            back: None,
            back_done: false,
            scroll_target: None,
            scroll_dir: 1.0,
            scroll_t: 0.0,
            popup_i: 0,
            popup_stage: PopupStage::Open,
            grace: 0.0,
            exit: false,
        }
    }

    /// 驱动期间的空闲唤醒：按刷新周期唤醒，保证没有新帧时 `tick` 仍能推进。
    /// 静置计时中返回剩余时长（外壳会再夹到自己的空闲上限），不做无谓的按帧唤醒。
    pub fn next_wake(&self) -> Option<f64> {
        match self.phase {
            Phase::Done => None,
            Phase::Idle { began, .. } => {
                let elapsed = began.elapsed().as_secs_f64();
                Some((IDLE_SECS - elapsed).max(0.004))
            }
            _ => {
                let period = (kanesumi_harness::perf::refresh_period_ms() as f64 / 1000.0)
                    .clamp(0.004, 0.05);
                Some(if matches!(self.phase, Phase::Grace) {
                    0.05
                } else {
                    period
                })
            }
        }
    }

    pub fn exit_now(&self) -> bool {
        self.exit
    }

    pub fn take_markers(&mut self) -> Vec<String> {
        std::mem::take(&mut self.markers)
    }

    fn segment(&self) -> DriveSegment {
        self.cfg.segments[self.seg]
    }

    pub fn tick(&mut self, tree: &mut Tree, dt: f64, view: DriveView) -> Option<DriveRequest> {
        if self.exit {
            return None;
        }
        let dt = dt.clamp(0.0, 0.05);
        match self.phase {
            Phase::Prepare { requested } => self.tick_prepare(tree, dt, view, requested),
            Phase::Scroll => {
                self.tick_scroll(tree, dt);
                None
            }
            Phase::Hover => {
                self.tick_hover(tree, dt);
                None
            }
            Phase::Nav => self.tick_nav(tree, dt, view),
            Phase::Popup => self.tick_popup(tree, dt, view),
            Phase::IdleSettle {
                since,
                quiet_since,
            } => {
                self.tick_idle_settle(tree, since, quiet_since);
                None
            }
            Phase::Idle {
                began,
                cpu_at_begin,
                settle_ms,
                settle_cap,
                busy_ticks,
            } => {
                self.tick_idle(
                    tree,
                    began,
                    cpu_at_begin,
                    settle_ms,
                    settle_cap,
                    busy_ticks,
                );
                None
            }
            Phase::Next => {
                self.wait -= dt;
                if self.wait <= 0.0 {
                    self.advance_segment();
                }
                None
            }
            Phase::Grace => {
                self.grace += dt;
                if self.grace >= EXIT_GRACE_SECS {
                    self.exit = true;
                    self.phase = Phase::Done;
                }
                None
            }
            Phase::Done => None,
        }
    }

    fn tick_prepare(
        &mut self,
        tree: &mut Tree,
        dt: f64,
        view: DriveView,
        requested: bool,
    ) -> Option<DriveRequest> {
        self.wait -= dt;
        if self.wait > 0.0 {
            return None;
        }
        let segment = self.segment();
        if !requested && let Some(request) = self.prepare_request(tree, view, segment) {
            self.phase = Phase::Prepare { requested: true };
            self.wait = PREPARE_SECS;
            return Some(request);
        }
        self.begin_segment(tree, view, segment);
        None
    }

    fn prepare_request(
        &self,
        tree: &Tree,
        view: DriveView,
        segment: DriveSegment,
    ) -> Option<DriveRequest> {
        let current = current_page(tree, view);
        match segment {
            DriveSegment::Scroll => {
                let page = page_root(tree, view)?;
                if first_scrollable(tree, page).is_some() {
                    return None;
                }
                let fallback = PageId::Control(SCROLL_PAGE);
                (current != Some(fallback)).then_some(DriveRequest::Navigate(fallback))
            }
            DriveSegment::Hover => {
                let target = PageId::Control(HOVER_PAGE);
                (current != Some(target)).then_some(DriveRequest::Navigate(target))
            }
            DriveSegment::Nav => None,
            DriveSegment::Popup => {
                let target = PageId::Control(POPUP_PAGES[0]);
                (current != Some(target)).then_some(DriveRequest::Navigate(target))
            }
            // 静置段不导航：停在当前页，等动画落定即可。
            DriveSegment::Idle => None,
        }
    }

    fn viewport(&self, tree: &Tree, view: DriveView) -> Option<Rect> {
        page_root(tree, view).and_then(|page| tree.rect(page))
    }

    fn begin_segment(&mut self, tree: &mut Tree, view: DriveView, segment: DriveSegment) {
        // 静置段的 begin 标记要等动画落定后才写（否则 settle 期的帧会被算进静置）。
        if segment != DriveSegment::Idle {
            self.markers.push(format!("{} begin", segment.name()));
        }
        self.phase = match segment {
            DriveSegment::Scroll => Phase::Scroll,
            DriveSegment::Hover => Phase::Hover,
            DriveSegment::Nav => Phase::Nav,
            DriveSegment::Popup => Phase::Popup,
            DriveSegment::Idle => Phase::IdleSettle {
                since: Instant::now(),
                quiet_since: None,
            },
        };
        self.idx = 0;
        self.hold = 0.0;
        self.points.clear();
        self.back = None;
        self.back_done = false;
        self.scroll_t = 0.0;
        self.scroll_dir = 1.0;
        self.popup_i = 0;
        self.popup_stage = PopupStage::Open;

        match segment {
            DriveSegment::Scroll => {
                self.scroll_target = page_root(tree, view).and_then(|p| first_scrollable(tree, p));
                match self.scroll_target {
                    Some(target) if tree.get::<ItemsRepeater>(target).is_some() => {
                        let r = tree.get::<ItemsRepeater>(target).expect("刚判过");
                        self.markers.push(format!(
                            "scroll note=items-repeater realized={} pool={}",
                            r.realized_count(),
                            r.pool_len()
                        ));
                    }
                    Some(_) => self.markers.push("scroll note=scroll-view".into()),
                    None => self.markers.push("scroll note=no-scrollable".into()),
                }
            }
            DriveSegment::Hover => {
                if let Some(nav) = view.nav {
                    self.points.extend(nav_item_points(tree, nav));
                }
                if let Some(page) = page_root(tree, view) {
                    let viewport = tree
                        .rect(page)
                        .unwrap_or_else(|| Rect::new(0.0, 0.0, 0.0, 0.0));
                    self.points.extend(content_points(tree, page, viewport));
                }
                self.markers
                    .push(format!("hover targets={}", self.points.len()));
            }
            DriveSegment::Nav => {
                if let Some(nav) = view.nav {
                    self.points = nav_item_points(tree, nav);
                    self.back = back_point(tree, nav);
                }
                // 没有侧栏项时不要再点返回（那会把一个空段伪装成导航）。
                if self.points.is_empty() {
                    self.back_done = true;
                }
                self.markers.push(format!(
                    "nav targets={} back={}",
                    self.points.len(),
                    self.back.is_some()
                ));
            }
            DriveSegment::Popup | DriveSegment::Idle => {}
        }
    }

    fn advance_segment(&mut self) {
        if self.seg + 1 >= self.cfg.segments.len() {
            self.phase = Phase::Grace;
            self.grace = 0.0;
            return;
        }
        self.seg += 1;
        self.phase = Phase::Prepare { requested: false };
        self.wait = PREPARE_SECS;
        self.points.clear();
        self.idx = 0;
        self.hold = 0.0;
        self.back = None;
        self.back_done = false;
        self.scroll_target = None;
        self.scroll_t = 0.0;
        self.popup_i = 0;
        self.popup_stage = PopupStage::Open;
    }

    fn finish_segment(&mut self) {
        self.markers.push(format!("{} end", self.segment().name()));
        self.advance_after_segment();
    }

    /// 收段后的共同去向：最后一段 → 退出宽限；否则 80 ms 后进下一段。
    fn advance_after_segment(&mut self) {
        if self.seg + 1 >= self.cfg.segments.len() {
            self.phase = Phase::Grace;
            self.grace = 0.0;
        } else {
            self.phase = Phase::Next;
            self.wait = 0.08;
        }
    }

    /// 等动画落定：连续 `IDLE_SETTLE_SECS` 没有出帧请求才开始静置计时。
    ///
    /// 为什么先落定：弹层关闭 / 导航收尾还有约 0.25 s 动画，直接计时会把收尾帧算进静置。
    fn tick_idle_settle(&mut self, tree: &Tree, since: Instant, quiet_since: Option<Instant>) {
        let now = Instant::now();
        let quiet_since = if tree.needs_frame() {
            None
        } else {
            Some(quiet_since.unwrap_or(now))
        };
        let quiet = quiet_since.is_some_and(|q| {
            now.saturating_duration_since(q) >= Duration::from_secs_f64(IDLE_SETTLE_SECS)
        });
        let capped =
            now.saturating_duration_since(since) >= Duration::from_secs_f64(IDLE_SETTLE_MAX_SECS);
        if !quiet && !capped {
            self.phase = Phase::IdleSettle { since, quiet_since };
            return;
        }
        self.markers.push("idle begin".into());
        self.phase = Phase::Idle {
            began: now,
            cpu_at_begin: proc_cpu_secs(),
            settle_ms: now.saturating_duration_since(since).as_secs_f64() * 1000.0,
            settle_cap: capped && !quiet,
            busy_ticks: 0,
        };
    }

    /// 静置计时：单调时钟走满 [`IDLE_SECS`] 后写带统计的 `idle end` 行。
    ///
    /// 出帧数取 frames 日志里 `idle begin` 之后的帧行数（与汇总器同一份事实）；
    /// CPU = `/proc/self/stat` utime+stime 差值 ÷ 墙钟。读不到就写 `n/a`，不编数。
    fn tick_idle(
        &mut self,
        tree: &Tree,
        began: Instant,
        cpu_at_begin: Option<f64>,
        settle_ms: f64,
        settle_cap: bool,
        mut busy_ticks: u32,
    ) {
        if tree.needs_frame() {
            busy_ticks = busy_ticks.saturating_add(1);
        }
        let now = Instant::now();
        let elapsed = now.saturating_duration_since(began);
        if elapsed.as_secs_f64() < IDLE_SECS {
            self.phase = Phase::Idle {
                began,
                cpu_at_begin,
                settle_ms,
                settle_cap,
                busy_ticks,
            };
            return;
        }
        let wall_ms = elapsed.as_secs_f64() * 1000.0;
        let cpu_ms = match (cpu_at_begin, proc_cpu_secs()) {
            (Some(a), Some(b)) => Some((b - a).max(0.0) * 1000.0),
            _ => None,
        };
        let cpu_pct = cpu_ms.map(|ms| ms / wall_ms * 100.0);
        let frames = frames_in_idle_segment();
        self.markers.push(format!(
            "idle end frames={} wall_ms={wall_ms:.0} cpu_ms={} cpu_pct={} busy={busy_ticks} settle_ms={settle_ms:.0} settle_cap={}",
            frames.map_or_else(|| "n/a".to_string(), |n| n.to_string()),
            cpu_ms.map_or_else(|| "n/a".to_string(), |ms| format!("{ms:.2}")),
            cpu_pct.map_or_else(|| "n/a".to_string(), |pct| format!("{pct:.3}")),
            settle_cap as u8,
        ));
        self.advance_after_segment();
    }

    fn tick_scroll(&mut self, tree: &mut Tree, dt: f64) {
        self.scroll_t += dt;
        if self.scroll_t >= self.cfg.scroll_secs {
            self.finish_segment();
            return;
        }
        let Some(target) = self.scroll_target else {
            // 没有可滚容器时不能编造滚动帧：立刻收段，summary 会显示 0 帧。
            self.finish_segment();
            return;
        };
        let Some((offset, max)) = scroll_state(tree, target) else {
            self.finish_segment();
            return;
        };
        if max <= 0.0 {
            self.finish_segment();
            return;
        }
        if offset >= max - 1.0 {
            self.scroll_dir = -1.0;
        } else if offset <= 1.0 {
            self.scroll_dir = 1.0;
        }
        let Some(rect) = tree.rect(target) else {
            return;
        };
        let step = SCROLL_PX_PER_SEC * dt.max(0.001) as f32 * self.scroll_dir;
        tree.scroll(rect.center(), 0.0, step, Modifiers::NONE);
    }

    fn tick_hover(&mut self, tree: &mut Tree, dt: f64) {
        if self.hold > 0.0 {
            self.hold -= dt;
            return;
        }
        if self.idx >= self.points.len() {
            self.finish_segment();
            return;
        }
        let point = self.points[self.idx];
        self.idx += 1;
        self.hold = HOVER_DWELL;
        tree.pointer_move(point);
    }

    fn tick_nav(&mut self, tree: &mut Tree, dt: f64, view: DriveView) -> Option<DriveRequest> {
        if self.hold > 0.0 {
            self.hold -= dt;
            return None;
        }
        if self.idx < self.points.len() {
            let index = self.idx;
            let point = self.points[index];
            // 侧栏前两项是外壳页（All controls / What's New），其后才是分组（dg-9 的 9+1 组）。
            let slug = match index {
                0 => "all-controls",
                1 => "whats-new",
                _ => Category::ALL
                    .get(index - 2)
                    .map_or("?", |category| category.id()),
            };
            self.markers
                .push(format!("nav click={} page={slug}", index + 1));
            click(tree, point);
            self.idx += 1;
            self.hold = NAV_DWELL;
            return None;
        }
        if !self.back_done {
            if self.back.is_none() {
                self.back = view.nav.and_then(|nav| back_point(tree, nav));
            }
            self.markers
                .push(format!("nav back page=back rect={}", self.back.is_some()));
            if let Some(point) = self.back {
                click(tree, point);
            } else {
                // 返回键不可见时退到 Alt+←（与 shell 的 `on_key` 同一条路径）。
                tree.key_down(Key::Left, Modifiers::NONE.with_alt(true));
            }
            self.back_done = true;
            self.hold = NAV_DWELL;
            return None;
        }
        self.finish_segment();
        None
    }

    fn tick_popup(&mut self, tree: &mut Tree, dt: f64, view: DriveView) -> Option<DriveRequest> {
        match self.popup_stage {
            PopupStage::Open => {
                let slug = POPUP_PAGES[self.popup_i];
                let page = page_root(tree, view);
                let viewport = self.viewport(tree, view);
                if let (Some(page), Some(viewport)) = (page, viewport)
                    && let Some(point) = first_focusable(tree, page, viewport)
                {
                    self.markers.push(format!("popup open={slug}"));
                    click(tree, point);
                    self.popup_stage = PopupStage::WaitOpen;
                    self.hold = POPUP_OPEN_WAIT;
                    return None;
                }
                self.markers
                    .push(format!("popup open-failed={slug} reason=no-focusable"));
                self.advance_popup()
            }
            PopupStage::WaitOpen => {
                self.hold -= dt;
                if self.hold > 0.0 {
                    return None;
                }
                let slug = POPUP_PAGES[self.popup_i];
                if tree.popups().next().is_none() {
                    self.markers.push(format!("popup open-missed={slug}"));
                }
                self.markers.push(format!("popup close={slug}"));
                press_escape(tree);
                self.popup_stage = PopupStage::WaitClose;
                self.hold = POPUP_CLOSE_WAIT;
                None
            }
            PopupStage::WaitClose => {
                self.hold -= dt;
                if self.hold > 0.0 {
                    return None;
                }
                if tree.popups().next().is_some() {
                    // Esc 没关掉（焦点不在弹层）再按一次；仍开着就在 summary 里留痕。
                    press_escape(tree);
                }
                self.advance_popup()
            }
            PopupStage::WaitNext => {
                self.hold -= dt;
                if self.hold > 0.0 {
                    return None;
                }
                self.popup_i += 1;
                self.popup_stage = PopupStage::Open;
                None
            }
        }
    }

    /// 切到下一个弹层目标页；已是最后一个就收段。
    fn advance_popup(&mut self) -> Option<DriveRequest> {
        let next = self.popup_i + 1;
        if next >= POPUP_PAGES.len() {
            self.finish_segment();
            return None;
        }
        self.popup_stage = PopupStage::WaitNext;
        self.hold = PREPARE_SECS;
        Some(DriveRequest::Navigate(PageId::Control(POPUP_PAGES[next])))
    }
}

/// 进程 CPU 时间（秒）。
///
/// 优先 `/proc/self/task/*/schedstat` 的 run_time 纳秒和：那是线程级精确计数，
/// 各线程相加即进程总量。`/proc/self/stat` 的 utime/stime 以 USER_HZ=100 量化，
/// 10 s 静置里 1 tick 就是 0.1%，同一份代码会在 ✅/❌ 之间翻转（pf-5 复核实测
/// 0.300 / 0.100 / 0.100 / 0.200%）——判门不能建在量化步长上。
/// schedstat 读不到（内核未开 / 权限）时退回 stat 口径，并在调用处照常写数。
fn proc_cpu_secs() -> Option<f64> {
    if let Some(secs) = proc_cpu_secs_schedstat() {
        return Some(secs);
    }
    let text = std::fs::read_to_string("/proc/self/stat").ok()?;
    let (utime, stime) = parse_proc_stat_cpu(&text)?;
    Some((utime + stime) as f64 / USER_HZ)
}

/// 全部线程 `schedstat` 的 run_time（ns）之和 ÷ 1e9。
///
/// `/proc/self/task/<tid>/schedstat` 三个字段：run_time(ns)、run_delay(ns)、
/// 被调度次数。读不到任何线程 → None（不把「读不到」当成 0）。
fn proc_cpu_secs_schedstat() -> Option<f64> {
    let mut total_ns = 0u64;
    let mut threads = 0usize;
    for entry in std::fs::read_dir("/proc/self/task").ok()? {
        let Ok(entry) = entry else { continue };
        let path = entry.path().join("schedstat");
        let Ok(text) = std::fs::read_to_string(path) else {
            continue;
        };
        if let Some(ns) = parse_schedstat_run_ns(&text) {
            total_ns = total_ns.saturating_add(ns);
            threads += 1;
        }
    }
    (threads > 0).then_some(total_ns as f64 / 1e9)
}

/// `schedstat` 行首字段 = run_time（ns）。
fn parse_schedstat_run_ns(line: &str) -> Option<u64> {
    line.split_whitespace().next()?.parse().ok()
}

/// 从一行 `/proc/self/stat` 取 `(utime, stime)`（单位 tick）。
///
/// comm（字段 2）可含空格与括号，故先找**最后**一个 `)` 再按空白切：其后第 0 项是
/// state（字段 3），utime 是字段 14 → 索引 11，stime 字段 15 → 索引 12。
fn parse_proc_stat_cpu(line: &str) -> Option<(u64, u64)> {
    let close = line.rfind(')')?;
    let fields: Vec<&str> = line.get(close + 1..)?.split_whitespace().collect();
    Some((
        fields.get(11)?.parse().ok()?,
        fields.get(12)?.parse().ok()?,
    ))
}

/// 静置段出帧数：frames 日志里最近一条 `# drive=idle begin` 之后的帧行数。
///
/// 为什么读日志而不是驱动自己数：出帧由外壳决定（节流 / 帧回调），驱动只拿到 tick；
/// 自己数会把「tick 了但没出帧」算进去。日志行是同一份事实，汇总器也按它分组。
fn frames_in_idle_segment() -> Option<usize> {
    let path = kanesumi_harness::perf::state_log_path("ether-harness-frames.log")?;
    let text = std::fs::read_to_string(path).ok()?;
    count_frames_after_marker(&text, "idle")
}

/// 数 `# drive=<name> begin` 之后的帧行；没有 begin 标记 → None（不编 0）。
fn count_frames_after_marker(text: &str, name: &str) -> Option<usize> {
    let begin = format!("# drive={name} begin");
    let mut seen = false;
    let mut frames = 0;
    for line in text.lines() {
        if !seen {
            seen = line.trim_end() == begin;
            continue;
        }
        // 帧行与 `summarize.py` 同口径：t= 开头且带 proc= / surface=。
        if line.starts_with("t=") && line.contains(" proc=") && line.contains(" surface=") {
            frames += 1;
        }
    }
    seen.then_some(frames)
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::PageFactory;
    use kanesumi_core::MetroTheme;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Border;

    use super::*;
    use crate::frame::GalleryPages;
    use crate::page::SharedPage;

    fn page(id: &'static str) -> (TestHarness, WidgetId) {
        kanesumi_i18n::register(crate::GALLERY);
        let theme = MetroTheme::ether_dark();
        let mut h = TestHarness::new(1536.0, 960.0);
        let host = h.tree.insert(h.root(), Border::new());
        let mut pages = GalleryPages {
            theme: std::rc::Rc::new(std::cell::RefCell::new(theme)),
            shared: SharedPage::default(),
        };
        let root = pages.build(&PageId::Control(id), &mut h.tree, host);
        h.frame();
        (h, root)
    }

    /// 滚动段的前提：items-repeater 页的页根不可滚，但示例里的 ItemsRepeater 可滚。
    /// 只认页根会把短页误判成「没有可滚容器」。
    #[test]
    fn scroll_target_is_nested_items_repeater() {
        let (mut h, root) = page(SCROLL_PAGE);
        // 12-06 截图里示例区整块黑：树层面的反证是场景里确实有 Row 文本。
        let row_texts = {
            let frame = h.frame();
            frame
                .scene
                .commands
                .iter()
                .filter(|command| {
                    matches!(
                        command,
                        kanesumi_harness::SceneCommand::Text { content, .. }
                            if content.starts_with("Row ")
                    )
                })
                .count()
        };
        assert!(row_texts > 0, "场景里应有 Row 文本");
        let viewport = h.rect(root);
        assert_eq!(
            h.tree.get::<MetroScrollView>(root).unwrap().max_offset(),
            0.0,
            "页根在 1536x960 下不足一屏"
        );
        let target = first_scrollable(&h.tree, root).expect("应找到 ItemsRepeater");
        let repeater = h
            .tree
            .get::<ItemsRepeater>(target)
            .expect("滚动器是 ItemsRepeater");
        assert!(repeater.max_offset() > 0.0);
        assert!(repeater.realized_count() > 0, "示例应有行");
        assert!(viewport.size.height > 0.0);
    }

    /// 悬停段的几何来自无障碍快照：按钮页至少三个可交互控件，且点都在页内。
    #[test]
    fn hover_targets_are_inside_page() {
        let (h, root) = page(HOVER_PAGE);
        let viewport = h.rect(root);
        let points = content_points(&h.tree, root, viewport);
        assert!(points.len() >= 3, "按钮页应有多個可悬停控件：{points:?}");
        for point in &points {
            assert!(viewport.contains(*point), "{point:?} 在页外 {viewport:?}");
        }
        assert!(first_focusable(&h.tree, root, viewport).is_some());
    }

    // ── pf-5：静置段 ──────────────────────────────────────────────────────

    fn idle_driver() -> Driver {
        Driver::new(DriveConfig {
            segments: vec![DriveSegment::Idle],
            scroll_secs: 1.0,
        })
    }

    /// `/proc/self/stat` 的 comm 可含空格 / 括号；utime/stime 是字段 14/15。
    #[test]
    fn proc_stat_parser_handles_comm_with_spaces_and_parens() {
        let line = "4242 (kanesumi (gallery)) S 1 4242 4242 0 -1 4194304 100 0 0 0 7 9 0 0 20 0 1 0 12345 0 0";
        assert_eq!(parse_proc_stat_cpu(line), Some((7, 9)));
        assert_eq!(parse_proc_stat_cpu("no parens"), None);
        assert_eq!(parse_proc_stat_cpu("1 (x) S 1"), None, "字段不足 → None");
        assert_eq!(parse_proc_stat_cpu("1 (x) S 1 2 3 4 5 6 7 8 9 10 nope 11"), None);
    }

    /// `schedstat` 行首 = run_time（ns）；解析失败返回 None 而不是 0。
    #[test]
    fn schedstat_parser_takes_run_time_nanoseconds() {
        assert_eq!(
            parse_schedstat_run_ns("123456789 42 7\n"),
            Some(123_456_789)
        );
        assert_eq!(parse_schedstat_run_ns(""), None);
        assert_eq!(parse_schedstat_run_ns("n/a 1 2"), None);
    }

    /// USER_HZ=100 的实证：`/proc/thread-self` 里同一线程的 stat（tick）与 schedstat（ns）
    /// 应换算一致。用同一线程比较 —— `/proc/self/stat` 是整进程（含并行测试线程），
    /// 拿它跟单线程 schedstat 比会差出几倍。
    #[cfg(target_os = "linux")]
    #[test]
    fn user_hz_matches_procfs_thread_cpu_clock() {
        let read = |path: &str| std::fs::read_to_string(path).ok();
        let Some(stat0) = read("/proc/thread-self/stat") else {
            return; // 老内核没有 thread-self：跳过，不假装配对。
        };
        let Some(sched0) = read("/proc/thread-self/schedstat") else {
            return;
        };
        let t = Instant::now();
        while t.elapsed() < Duration::from_millis(30) {
            std::hint::spin_loop();
        }
        let stat1 = read("/proc/thread-self/stat").expect("stat 应可读");
        let sched1 = read("/proc/thread-self/schedstat").expect("schedstat 应可读");
        let Some((u0, s0)) = parse_proc_stat_cpu(&stat0) else {
            panic!("stat 解析失败：{stat0}");
        };
        let Some((u1, s1)) = parse_proc_stat_cpu(&stat1) else {
            panic!("stat 解析失败：{stat1}");
        };
        let ns = |text: &str| -> Option<f64> {
            text.split_whitespace()
                .next()
                .and_then(|v| v.parse::<f64>().ok())
        };
        let (Some(ns0), Some(ns1)) = (ns(&sched0), ns(&sched1)) else {
            return;
        };
        let stat_ms = ((u1 + s1).saturating_sub(u0 + s0)) as f64 / USER_HZ * 1000.0;
        let sched_ms = (ns1 - ns0) / 1e6;
        assert!(stat_ms > 0.0, "忙等 30 ms 应有 CPU 时间增量");
        // stat 量化 1 tick = 10 ms；只比同一量级。
        assert!(
            (stat_ms - sched_ms).abs() < 25.0,
            "stat({stat_ms:.1} ms) 与 schedstat({sched_ms:.1} ms) 差太多，USER_HZ 可能写错"
        );
    }

    /// 帧行统计只数 begin 之后的行；没有 begin 标记 → None（不编 0）。
    #[test]
    fn frame_count_after_marker_stops_at_begin() {
        let text = "\
# kanesumi-harness proc=kanesumi-gallery t=1 msaa=1 gpu=ts canvas=2 one_canvas=on
t=900 proc=kanesumi-gallery role=Browser surface=main total_ms=1.00 tick=0.00 scene=0.00 encode=0.00 acquire=0.00 submit=0.00 present=0.00 gpu=n/a
t=901 proc=kanesumi-gallery role=Browser surface=main total_ms=1.00 tick=0.00 scene=0.00 encode=0.00 acquire=0.00 submit=0.00 present=0.00 gpu=1.00
# drive=idle begin
# drive=idle end frames=0 wall_ms=10001 cpu_ms=10.00 cpu_pct=0.100 busy=0 settle_ms=500 settle_cap=0
";
        assert_eq!(count_frames_after_marker(text, "idle"), Some(0));
        let appended = format!(
            "{text}{}",
            "t=902 proc=kanesumi-gallery role=Browser surface=main total_ms=1.00 tick=0.00 scene=0.00 encode=0.00 acquire=0.00 submit=0.00 present=0.00 gpu=n/a\n"
        );
        assert_eq!(count_frames_after_marker(&appended, "idle"), Some(1));
        assert_eq!(count_frames_after_marker(text, "hover"), None);
    }

    /// 静置满 10 s：标记行带 frames / wall / cpu / busy / settle 字段，且进入收段。
    #[test]
    fn idle_end_marker_records_frames_and_cpu() {
        let mut h = TestHarness::new(1536.0, 960.0);
        let mut driver = idle_driver();
        let view = DriveView {
            frame: None,
            nav: None,
        };
        driver.begin_segment(&mut h.tree, view, DriveSegment::Idle);
        assert!(
            driver.take_markers().is_empty(),
            "静置段在落定前不写 begin（否则 settle 帧会被算进静置）"
        );
        // 直接把计时起点拨到 10 s 之前：不靠真实 sleep 等满一段。
        driver.phase = Phase::Idle {
            began: Instant::now() - Duration::from_secs_f64(IDLE_SECS + 0.5),
            cpu_at_begin: proc_cpu_secs(),
            settle_ms: 500.0,
            settle_cap: false,
            busy_ticks: 0,
        };
        driver.tick(&mut h.tree, 0.016, view);
        let markers = driver.take_markers();
        let end = markers
            .iter()
            .find(|m| m.starts_with("idle end "))
            .unwrap_or_else(|| panic!("应写 idle end 统计行：{markers:?}"));
        for key in [
            "frames=",
            "wall_ms=",
            "cpu_ms=",
            "cpu_pct=",
            "busy=",
            "settle_ms=500",
            "settle_cap=0",
        ] {
            assert!(end.contains(key), "缺 {key}: {end}");
        }
        assert!(!driver.exit_now());
    }

    /// 落定等待有上限：等不到静止也开测并记 `settle_cap=1`，不无限挂住闸门。
    #[test]
    fn idle_settle_caps_instead_of_hanging() {
        let h = TestHarness::new(1536.0, 960.0);
        let mut driver = idle_driver();
        driver.phase = Phase::IdleSettle {
            since: Instant::now() - Duration::from_secs_f64(IDLE_SETTLE_MAX_SECS + 1.0),
            quiet_since: None,
        };
        driver.tick_idle_settle(&h.tree, Instant::now() - Duration::from_secs(4), None);
        assert_eq!(
            driver.take_markers(),
            vec!["idle begin".to_string()],
            "到上限也要写 begin 标记"
        );
        match driver.phase {
            Phase::Idle { settle_cap, .. } => assert!(settle_cap, "应记 settle_cap"),
            other => panic!("应进入静置计时：{other:?}"),
        }
        // 静置期间按剩余时长安排唤醒，不按帧唤醒。
        let wake = driver.next_wake().expect("静置中仍有唤醒");
        assert!(wake <= IDLE_SECS && wake > 0.0, "唤醒时长 {wake}");
    }
}
