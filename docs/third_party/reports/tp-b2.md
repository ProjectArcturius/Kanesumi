# tp-b2 拖放报告（2026-12-02）

> 任务书：`docs/third_party/tasks/tp-b2-dnd.md`。前置：tp-b1（数据读取通路）。

## 一、结论

`wl_data_device` 拖放源 / 目标接通：控件可按 4 px 阈值拖出 `mime → bytes`，可接收拖入并在
`Drop` 后异步读数据。Gallery 应用内经同一协议完成一次拖放闭环（源与目标同一客户端），
屏幕显示读回的 MIME 与文本。

## 二、交付

| 层 | 改动 |
|---|---|
| 元素树 | 新增 `drag.rs`（`DndActions` / `DragData` / `DragStart`）；`Widget::can_drag` / `allow_drop`；`Event::{DragStarting, DragEnter, DragOver, DragLeave, Drop, DropData}`；`EventCtx::{begin_drag, set_drag_data, accept_drop, request_drop}`；`Tree` 的阈值判定、命中路由与 `take_drag_start` / `drag_enter` / `drag_over` / `drag_leave` / `drag_drop` / `drag_data` |
| 宿主 | `App` 默认方法 `take_drag_start` / `dnd_enter` / `dnd_over` / `dnd_leave` / `dnd_drop` / `dnd_data`；`TreeHost` 自动转给元素树 |
| 协议端 | `DataDeviceHandler` 的 enter / motion / leave / drop；`DataDeviceManagerState::create_drag_and_drop_source` + `start_drag`；`DataSourceHandler::send_request` 按 MIME 回写拖出数据；drop 后在后台线程读回，经 `poll_dnd` 送到 `DropData` |
| Gallery | Input 页文本框可拖出整段文本；窗口内容区可接收拖入，状态行显示读回的 MIME 与数据 |

### 新增公共项

- `kanesumi_element::drag::{DndActions, DragData, DragStart}`
- `Widget::can_drag` / `Widget::allow_drop`
- `Event` 的六个拖放变体；`EventCtx` 的四个拖放方法
- `Tree::{take_drag_start, drag_enter, drag_over, drag_leave, drag_drop, drag_data}`
- `App::{take_drag_start, dnd_enter, dnd_over, dnd_leave, dnd_drop, dnd_data}`（均带默认实现）

`docs/API_SURFACE.txt` 已重新生成并逐行复核。

## 三、验收

```text
cargo test --offline --workspace
  ✅ 全绿（harness 并行时既有 errors::tests 共享日志互踩，串行即绿；非本改动引入）。
cargo test --offline -p kanesumi-element
  56 passed（新增 3 条：阈值前不启动 / Drop 路由与读回 / leave 后不再投 Drop）。
cargo test --offline -p kanesumi-harness --lib -- --test-threads=1
  276 passed。
cargo test --offline -p kanesumi-gallery
  49 passed。
cargo test -p kanesumi-element --test api_surface
  1 passed。
```

端到端（Ether 无头 + Gallery，`size 1536x960`）：

```text
Input 页文本框按下 → 移动超过 4 px（日志：拖出已启动 mimes=["text/plain;charset=utf-8"]）
→ 在窗口内释放
状态行显示：拖入 text/plain;charset=utf-8: Kanesumi
```

截图：`~/.local/state/ether/tp-b2-dnd-2026-12-02/`（拖动中 / 放下后）。

## 四、未做 / 已知缺口

- **外部文件管理器实拖**：未跑；本机未启动 GTK/Qt 文件管理器做真拖入。目标端会优先请求
  `text/uri-list`，但没有真机证据。
- **浮层 / 子弹层拖入**：只接主表面；layer / floating 表面收到 enter 会忽略（写 debug 日志）。
- **拖动图标**：`start_drag` 传 `None`，没有自绘小图子表面。
- **`ask` 动作**：未实现；只协商 Copy / Move。
- **拖出光标**：未自定义；沿用合成器默认。
- 与 GTK/Qt 的互拖、`WAYLAND_DEBUG` 摘录未做。
