# tp-b5 · 触摸事件 API

> **文件名说明**：任务书写「报告 `docs/third_party/reports/tp-b5.md`」，但该路径已被
> 2026-12-02 的 **tp-b5 应用生命周期**报告占用（任务书 `tp-b5-app-lifecycle.md`）。
> 为不覆盖既有交件，本件写到 `tp-b5-touch-input.md`；生命周期报告原样保留。

分支 `tp/b5`，自 `origin/main` `ffaa617`（tp-g1 已合入）拉出。Linux，独立
`CARGO_TARGET_DIR=/home/rain/kt/target-l1h`；日志在 `~/.local/state/kanesumi/tp-b5/`。

## 结论

`wl_touch` 已接到元素树：down / up / motion / cancel 经主表面整窗坐标扣 `ChromeInsets`
投给 `TreeHost`，元素树派生点按 / 长按 / 拖动三种语义，多指按 Wayland 触点 id 分记，cancel
清状态。触摸与指针共用命中、焦点与交互祖先的按下态，但不碰悬停链；长按只发
`TouchLongPress`，不转右键菜单。四条验收命令全绿（见 §二）。

## 一、手势判定表

| 手势 | 判定 | 产出事件（按投递次序） | 投递目标 |
|---|---|---|---|
| 点按 | 按下到抬起未拖动（位移 < 10 px）、未到长按时长、抬起仍在原命中目标上 | `TouchDown` → `TouchUp` → `TouchTap` → `Click`（无人消费 `TouchTap` 时补发） | 命中目标；`Click` 投交互祖先（与指针一致） |
| 长按 | 按住 ≥ 500 ms 且未拖动；每指只发一次 | `TouchDown` → `TouchLongPress` → `TouchUp` | 命中目标 |
| 拖动 | 位移 ≥ 10 px（`DRAG_THRESHOLD_TOUCH_PX`）；每指只发一次 | `TouchDown` → `TouchDragStart` → `TouchMove`… → `TouchUp` | 按下时命中的目标（整段捕获） |
| 取消 | `wl_touch.cancel` / 触点目标被删 / 设备消失 | `TouchCancel`，随后该指不再产生任何语义 | 命中目标 |

- 长按阈值 `LONG_PRESS_MS = kanesumi_core::interaction::DOUBLE_CLICK_MS`（500 ms，沿用正典 §Ⅱ
  在册值；`CONTEXT_MENU_SPEC.md` §Ⅱ 记「长按（触摸，≈500ms）」），未拍新数。
- 拖动阈值直接用既有 `DRAG_THRESHOLD_TOUCH_PX = 10.0`。
- 触摸**不**更新悬停链、不写 `Tree::pointer`，因此不产生 `PointerEnter` / `PointerLeave`。
- `TouchTap` 若被控件消费则不再补 `Click`（防一次点按激活两次）；未消费时补 `Click`，
  既有按钮等只认 `Click` 的控件无需改动即可被触摸激活。
- 长按与拖动互斥：先越过拖动阈值的手指不再派发长按。

## 二、验收（命令原样 + 退出码 + 汇总行）

```text
CARGO_TARGET_DIR=/home/rain/kt/target-l1h cargo test -p kanesumi-element
退出码 0
test result: ok. 161 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
（另 integration：api_surface 1、例 2+2+5+2+1+4+11+12 全过）

CARGO_TARGET_DIR=/home/rain/kt/target-l1h cargo test -p kanesumi-harness --lib -- --test-threads=1
退出码 0
test result: ok. 295 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out

CARGO_TARGET_DIR=/home/rain/kt/target-l1h cargo run -q -p kanesumi-element --example api_surface
退出码 0；输出与 docs/API_SURFACE.txt 逐字节一致（diff 为空）

CARGO_TARGET_DIR=/home/rain/kt/target-l1h cargo clippy -p kanesumi-element -p kanesumi-harness --all-targets
退出码 0；改动文件无新增告警（余下告警均为本分支之前既有：deprecated App 系列、
popup_* 测试、platform.rs 既有 collapsible/too_many_arguments 等）
```

单测覆盖（`kanesumi-element/src/interaction.rs`，均为实测通过）：

| 用例 | 断言 |
|---|---|
| `touch_down_up_is_tap_without_hover` | down+up = Tap + Click；无悬停；不改指针位置；焦点入控件且非键盘焦点 |
| `touch_hold_past_threshold_is_long_press_once` | 490 ms 不发；510 ms 发一次；再 tick 不重复；长按后抬起无 Tap |
| `touch_move_past_threshold_is_drag` | 9 px 只算 Move；10 px 起发一次 DragStart；之后仍投 Move；拖动后抬起无 Tap |
| `touch_cancel_clears_state` | cancel 清按下态与长按等待；之后 tick / up 无任何语义 |
| `touch_multi_pointer_ids_do_not_cross` | 两指同按、各自 up：事件 id 不串 |
| `touch_cancel_one_finger_keeps_other` | 取消 4 号不影响 6 号的长按 |
| `touch_tap_activates_button_once_but_long_press_does_not`（harness） | 经 `TreeHost` 的 `InputEvent` 触摸点按把 `MetroButton` 激活一次；长按不激活 |

## 三、改动的文件与新增公共项

改动文件：

- `kanesumi-harness/src/platform.rs`：`Capability::Touch` → `wl_touch`；`TouchHandler` 的
  down / up / motion / cancel；主表面坐标经 `content_point` 扣 `ChromeInsets`；触点 id → 最近
  内容坐标表用于过滤浮层触点与还原 `up` 位置；`delegate_touch!`。
- `kanesumi-harness/src/app.rs`：`InputEvent` 增 `TouchDown / TouchMove / TouchUp / TouchCancel`
  及 `kind()` / `position()`。**任务书「允许改动」未列此文件**，但 `InputEvent` 定义在此、
  不在这里加变体就无法从平台层投递；`BRANCHES.md` 的 L1 独占文件清单包含 `app.rs`，
  故按 L1 道范围处理。
- `kanesumi-harness/src/tree_host.rs`：`InputEvent` → `Tree::touch_*`；`update` 里按真实经过
  时间 `touch_tick`；`next_wake_hint` 纳入长按到期时刻（空闲无帧回调也能唤醒）。
- `kanesumi-element/src/event.rs`：`TouchDown / TouchMove / TouchUp / TouchCancel /
  TouchTap / TouchLongPress / TouchDragStart`。
- `kanesumi-element/src/interaction.rs`：`LONG_PRESS_MS`（别名 500 ms）；触摸语义单测。
- `kanesumi-element/src/tree.rs`：`TouchPoint` 多指状态机、`touch_down / move / up / cancel /
  cancel_all / tick / next_wake`；目标删除时清理该指状态。
- `docs/API_SURFACE.txt`：重新生成。

新增公共项清单：

```text
kanesumi_element::Event::{TouchDown, TouchMove, TouchUp, TouchCancel, TouchTap,
                          TouchLongPress, TouchDragStart}
kanesumi_element::interaction::LONG_PRESS_MS
kanesumi_element::Tree::{touch_down, touch_move, touch_up, touch_cancel,
                         touch_cancel_all, touch_tick, touch_next_wake}
kanesumi_harness::InputEvent::{TouchDown, TouchMove, TouchUp, TouchCancel}
```

`docs/API_SURFACE.txt` 新增 8 行（逐行）：

```text
+ pub const LONG_PRESS_MS: u32 = kanesumi_core::interaction::DOUBLE_CLICK_MS;
+ pub fn touch_cancel(&mut self, id: u32) {
+ pub fn touch_cancel_all(&mut self) {
+ pub fn touch_down(&mut self, id: u32, pos: Point) {
+ pub fn touch_move(&mut self, id: u32, pos: Point) {
+ pub fn touch_next_wake(&self) -> Option<f64> {
+ pub fn touch_tick(&mut self, dt: f64) {
+ pub fn touch_up(&mut self, id: u32, pos: Point) {
```

无新增依赖。

## 四、四态

| 状态 | 内容 |
|---|---|
| ✅ 实测通过 | 四条验收命令；7 个触摸单测；`api_surface` 与快照一致；既有按钮经触摸点按激活一次、长按不激活 |
| ⚠️ 只编译 / 未测 | `platform.rs` 的 `wl_touch` 接线只在编译与既有单测门内验证；**没有真实触摸屏 / 真实合成器触摸设备**做过端到端（本机 Plasma 会话未碰），`frame` 由 SCTK 0.19 内部按 `wl_touch.frame` 成批派发，未单独实拍 |
| ❌ 未做 | 捏合 / 旋转；浮层 / 弹层表面上的触摸；标题栏（ChromeInsets 区域）的触摸拖动窗口；文本框光标 / 选区对触摸的适配（控件层只认 `PointerDown`，本次不在允许范围）；长按转右键菜单（任务书明确不做） |
| 🚫 已知不做 | 不改指针 / 滚轮 / 键盘路径行为，不模拟鼠标按下（会破坏「触摸不产生悬停」），不新增依赖 |

## 五、边界与说明

- 只路由主表面触点。`wl_touch.up` / `motion` 不带表面，故平台侧用 `(id, 最近内容坐标)`
  记录在按触点；不在表中的 id（浮层 / 弹层表面落下）直接忽略。
- 触摸落下时若命中弹层之外，按指针外点同语义轻量关闭顶层弹层并吞掉整次手势。
- 空闲唤醒：`next_wake_hint` 已把长按剩余时长算入；平台主循环在无帧回调时也会在该时刻
  醒来推进 `touch_tick`。
- 本仓 `cargo fmt --check` 在全仓本来就不干净（`kanesumi-a11y` 等既有差异），本次未跑全仓
  格式化，改动行沿用文件既有排版。
