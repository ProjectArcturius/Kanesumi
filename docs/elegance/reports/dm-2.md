# dm-2 · 动效接线（交付）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §八 第 5 条。任务书 `tasks/dm-2-motion-wiring.md`。
分支 `oc/dm-2`。

## 一、NavigationView 选中指示条

`kanesumi-controls/src/navigation_view.rs`：

- 新增 `IndicatorAnim { from: Option<Rect>, to: usize, elapsed_ms }`；总时长 600 ms，
  前 200 ms 沿竖轴拉伸到覆盖新旧两处的并集，后 400 ms 收缩到新项。
- 曲线取任务书给的 WinUI `PlayIndicatorAnimations` 值：拉伸段 `(0.9,0.1,1.0,0.2)`、
  收缩段 `(0.1,0.9,0.2,1.0)`，用 `kanesumi_anim::bezier_y` 求值，不新增动画原语。
- 中断：`begin_indicator` 在已有动画时以**当时的呈现矩形**作为新起点。
- `kanesumi_anim::motion::reduced_motion()` 为真时直接跳到终点（不启动动画）。
- 动画期只 `invalidate_paint` + `request_anim_frame`，不重量测 / 重排。
- 静态条在动画期间不画，避免两条叠加；动画结束回到静态条。
- 直接赋值 `selected`（应用切换页）保持旧行为（不播动画）；点击 / `handle_click` 才播。
  Top 模式的静态指示条仍是既有 3×16 竖条（本卡不改静态视觉值）。

新增 `indicator_rect_for(engine, rect)` 供诊断 / 测试取当前矩形。

验收帧（2×，`~/.local/state/kanesumi/dm-2/`，已亲自看过 100 / 200 ms 两张）：

| 时刻 | 指示条矩形（x, y, w, h） |
|---|---|
| 0 ms | 0, 52, 3, 16（旧项） |
| 100 ms | 0, 52, 3, 19.08（拉伸中） |
| 200 ms | 0, 52, 3, 56（覆盖两项并集） |
| 400 ms | 0, 90.65, 3, 17.35（收缩中） |
| 600 ms | 0, 92, 3, 16（新项） |

测试：`indicator_stretches_then_settles`、`indicator_interrupt_restarts_from_current`、
`indicator_idle_requests_no_frames`。

## 二、ListView / GridView 首次入场

`kanesumi-controls/src/list_view_control.rs`：

- 新增 `entrance_pending` / `entrance` 字段；首次 realize、`items_changed()`（整体替换）
  与 `set_count(0 → N)` 置位。realize 插入新项壳时对每个可见项播
  `Transition::Entrance { stagger: false }`，`delay = min(i, 9) × 30 ms`（上限第 10 项）。
- 滚动带出的新项不播（pending 已消费）；`with_entrance(false)` 关闭；reduced motion 不播。
- `GridView` 转发 `with_entrance`。

支持 API：`RealizeCtx::play_transition`（realize 期给项壳起转场）、
`TransitionParams::with_delay`（错位参数，不改缺省常量）。

**测试夹具调整**：`paint_tests::harness()` 改用 `with_entrance(false)`。入场会把项壳移进独立
图层表面，静态绘制断言（选中底 / 悬停底 / 焦点框）读的是主场景，不再包含这些命令。
入场本身由 `first_appearance_plays_staggered_entrance`、`scrolling_does_not_replay_entrance`、
`items_changed_replays_entrance` 三条单独覆盖；没有放宽任何断言。

## 三、弹层开合机制核实

| 控件 | 机制 | 结论 |
|---|---|---|
| `menu_flyout.rs` | 包 `MetroDropdownMenu`，`anim.open()` | 已有 `PopupAnim`，不改 |
| `dropdown_menu.rs` | `PopupAnim`（遮罩 + 面板两轨） | 已有，不改 |
| `selector_flyout.rs` | `PopupAnim` | 已有，不改 |
| `context_menu.rs` | 委托 `MetroDropdownMenu` | 已有，不改 |
| `command_bar_flyout.rs` | `PopupAnim` | 已有，不改 |
| `tooltip.rs` | 框架 chrome `Tooltip`，`PopupMotion::None` | **有意不动画**：`popup_motion.rs::tooltip_defaults_to_no_motion` 钉住“提示是即时反馈” |

弹层用元素树自动画通道（PopOut + 保留节点到 Done），不是图层转场；这正是任务书允许的
“控件内 `MetroAnim` 等价开合”。关闭动画期间不接收输入已由框架保证：
`Tree::top_popup` 跳过 `popup_closing` 的弹层（`tree.rs` L3786），退场节点只画不收事件。

## 验收

```
cargo test -p kanesumi-controls --lib navigation_view -- --test-threads=1   31 passed
cargo test -p kanesumi-controls --lib list_view_control -- --test-threads=1 13 passed
cargo test -p kanesumi-controls --lib menu_flyout -- --test-threads=1        6 passed
cargo test -p kanesumi-element --test popup_motion                           11 passed
cargo test --workspace -- --test-threads=1                                   全部 ok
cargo clippy --workspace --all-targets                                       EXIT=0
cargo run -q -p kanesumi-element --example api_surface > docs/API_SURFACE.txt
cargo test -p kanesumi-element --test api_surface                            ok
```

`API_SURFACE.txt` 增量：`RealizeCtx::play_transition`、`TransitionParams::with_delay`。
