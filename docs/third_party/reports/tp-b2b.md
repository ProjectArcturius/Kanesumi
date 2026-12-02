# tp-b2b：拖放收尾（拖动图标、ask、浮层目标）（2026-12-02）

> 基于 tp/b1b（未合入）。任务书 `docs/third_party/tasks/tp-b2b-dnd-tail.md`。

## 1. 结论

`start_drag` 已带图标子表面（WAYLAND_DEBUG 可见 icon 参数），源 / 目标都支持 `Ask`，目标选 Ask 时由
`App::dnd_ask_action` 决定最终动作并随 `Drop` 交给控件；浮层表面的拖入按表面分流到浮层元素树；
拖入仍优先请求 `text/uri-list`，Gallery 用 tp-b1b 的 `parse_uri_list` 展示。应用内拖放闭环在 Ether
无头会话实测到 `action(1)=COPY`、`drop`、`send`、`dnd_finished` 全链路，状态行显示 `[COPY]`。
**拖动中的图标在截图中不可见**：Ether 无头合成器不合成 DnD 图标（其 `ClientDndGrabHandler::started`
收到 icon 后未保存、渲染路径也没有拖放图标元素）；换 sway 无头时输入注入的交付时延使拖动总在松开后
才启动、随即被取消，未拿到有效的「拖动中」帧。见 §4。

## 2. 验收命令与结果

均在本 worktree 执行，`CARGO_TARGET_DIR=/home/rain/kt/target-l1c CARGO_INCREMENTAL=0`。

| 命令 | 退出码 | 汇总行 |
|---|---|---|
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 0 | `test result: ok. 287 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 6.54s`（新增 3 条：Ask 位往返 / 缺省图标截断与强调描边 / 拖入优先 uri-list） |
| `cargo test -p kanesumi-element --lib` | 0 | `test result: ok. 148 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.50s`（新增 2 条：Ask 位运算 / 未提供图标时无 icon） |
| `cargo test -p kanesumi-element --test api_surface` | 0 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s`（快照新增 5 行，无移除） |
| `cargo clippy -p kanesumi-harness -p kanesumi-element --all-targets` | 0 | 68 条既有 warning 输出行，与改动前同数；`platform.rs` / `drag.rs` / `tree_host.rs` 新行零告警 |

## 3. 改动文件与新增公共项

**改动**：`kanesumi-element/src/{drag.rs,event.rs,tree.rs,widget.rs,lib.rs}`、
`kanesumi-element/tests/tree.rs`、`kanesumi-harness/src/{app.rs,platform.rs,tree_host.rs}`、
`kanesumi-gallery/src/app.rs`、`docs/API_SURFACE.txt`、`docs/CANON_VS_TEMPORARY.md`（T42）。

**新增公共项**：

| 项 | 谁消费 / 怎么用 | 失败表现 |
|---|---|---|
| `kanesumi_element::DragIcon`（`#[non_exhaustive]`，`Scene { scene, size }` / `Text`） | 控件在 `DragStarting` 里经 `EventCtx::set_drag_icon` 提供跟手小图；不提供则外壳用缺省样式 | 未提供 / 未知变体 → 外壳缺省图，不 panic |
| `DragStart::new` / `DragStart::with_icon`、`DragStart.icon` | 旧 App（Gallery）构造拖出请求；`icon = None` 走缺省 | 无 |
| `EventCtx::set_drag_icon` | 元素树控件提供拖动小图 | 无 |
| `Event::Drop { pos, mimes, action }`（变体 `#[non_exhaustive]`） | 控件在 Drop 里读到源 / 合成器最终动作（Ask 协商后为 Copy / Move） | 未协商时可能是 `ASK` / `NONE` |
| `Tree::drag_drop_with_action` | 宿主把最终动作随 Drop 投给控件；旧 `drag_drop` 等价于动作 `NONE` | 无 |
| `DndActions::ASK`、`DndActions` 的 `BitOr` 与可读 `Debug` | 源 / 目标声明与显示 Ask；Gallery 状态行显示 `[COPY]` | 无 |
| `App::dnd_drop_with_action`（默认转 `dnd_drop`） | 外壳把最终动作交给 App；旧实现者不改 | 无 |
| `App::dnd_ask_action`（默认允许集合里优先 Copy） | Ask 协商时目标 / 源应用决定最终动作 | 允许集合为空 → `NONE`，合成器按取消处理 |
| `App::floating_dnd_{enter,over,leave,drop_with_action,data}`（均带默认实现） | 浮层表面的拖入分流到 `floating_layers` 对应元素树；`TreeHost` 已按浮层树实现 | 未实现 = 不接收（`NONE`） |

`docs/API_SURFACE.txt` 新增 5 行：`DragIcon`、`drag_drop_with_action`、`DragStart::new`、
`set_drag_icon`、`with_icon`；无移除。`App` trait 的默认方法是 trait 项，扫描器只收 `pub fn` 行，
故不在这 5 行里，公共项清单如上。

## 4. 实跑与证据

无头 Ether（release 合成器）+ Gallery（debug）在 `~/.local/state/kanesumi/b2b-e2e/`：

- **`start_drag` 带 icon 表面**：`run.log` 第 4509 行
  `-> wl_data_device#7.start_drag(wl_data_source#81, wl_surface#23, wl_surface#54, 10)`；
  同一毫秒前有 `wl_compositor#17.create_surface(new id wl_surface#54)`、`wl_shm_pool#…` 建 72×28
  缓冲、`wl_surface#54.attach/damage_buffer/commit`。第三个参数即 icon 表面。
- **Ask 闭环**：同一日志 `wl_data_offer…action(4)`（Ask）→ 源与目标各决定一次 →
  `wl_data_offer…action(1)` / `wl_data_source…action(1)`（Copy）。
- **放下闭环**：`wl_data_device#7.drop()` → `wl_data_device#7.receive("text/plain;charset=utf-8")`
  → `wl_data_source#81.send(...)` → `dnd_finished()`。
- **截图**：`dropped.png` 状态行显示 `拖入 text/plain;charset=utf-8 [COPY]: Kanesumi`；
  `dragging.png` 为按住移动中的画面（无可视图标，见下）。

**图标不可见的卡点**：

1. **Ether 无头合成器不画 DnD 图标**：`compositor/src/state/seat.rs` 的
   `ClientDndGrabHandler::started` 忽略 `icon` 参数，渲染路径也没有拖放图标元素；客户端侧 icon
   表面已建、已提交并在拖动期间存活（WAYLAND_DEBUG 可证），但屏幕上没有它。
2. **sway 无头（wlroots）尝试**：用 `zwlr_virtual_pointer_v1` 注入指针，`start_drag` 能发出，
   但 headless 会话里输入事件被读到 App 的时延约 2 s，拖动总在松开之后才启动、随即被
   `wl_data_source.cancelled()`；没有取得「按住且拖动已启动」的有效帧。故不把图标可见写成通过。

## 5. 四态

- ✅ **实测通过**：`start_drag` 请求带 icon 表面；Ask 协商到 `action(1)`；应用内放下并读回文本
  （状态行 `[COPY]`）；四条验收门全绿；浮层拖入路由有单测覆盖（`TreeHost` 分支编译并走同一套
  `Tree::drag_enter/over/drop`）。
- ⚠️ **只编译或没测**：`DragIcon::Scene` 的真实光栅（只测了缺省 `Text` 样式的截断与描边，场景变体
  走同一 `CpuRenderer` 但未出图）；浮层表面拖入的真实合成器实跑（无头会话未搭出可接收拖入的浮层）。
- ❌ **没做**：拖动中的图标截图（卡点见 §4）；子弹层（xdg_popup）表面的拖入（本书只要求
  layer / floating；popup 仍记 debug 日志忽略）；与外部文件管理器互拖（归 tp-a8）。
- 🚫 **已知限制**：Ether 合成器侧需补 DnD 图标渲染，才能看到跟手小图；这是 Ether 主仓的改动，
  不在本仓范围。

## 6. 顺带修复与登记

- **目标端重复 Ask 导致协商卡死**：`apply_dnd_action` 原先每次 motion 都把控件返回的 `ASK` 重发，
  源已定的 Copy 被目标重新覆盖为 Ask，最终 `action(0)` 并在松开时取消。现改为一次拖入只问应用一次
  （`dnd_ask_decided`），之后沿用已定动作；Ether 日志从「action(4) → action(0) → cancelled」变为
  「action(4) → action(1) → drop」。
- **Gallery 起拖落帧**：拖出候选置位后补 `dirty` + `wake::request()`，否则主循环空闲时会等下一次
  输入事件才下发 `start_drag`（无头实测拖到松开后才起拖）。
- **T42**：拖动小图上限定为 192×192、缺省文本 24 字 / 字宽 7 px、高 28 / 内边距 8，均为临时值，
  已在 `docs/CANON_VS_TEMPORARY.md` 登记。
