# tp-a3：窗口状态 API（最大化 / 最小化 / 全屏 / 标题 / 尺寸约束）

公共规矩见 `README.md`。依赖 tp-a2 合入。Linux。**本书新增公共项，过接口闸门。**

## 为什么

普查 D9 / D10：普通窗口只能在启动时设标题与 app_id，没有最大化 / 全屏接口、拿不到窗口状态。
第三方应用（视频播放、编辑器）离不开这些；Qt 是 `QWindow::showMaximized` / `windowStateChanged`，
WinUI 是 `AppWindow.Presenter` + `AppWindow.Changed`。

## 契约（照做；改动先问）

形态遵守架构 §4、§6「句柄 + 属性 + 事件」：

- 属性（应用写、外壳在下一帧前下发）：`title: String`、`min_size` / `max_size: Option<Size>`、
  `requested_state: WindowStateRequest`（`Normal` / `Maximized` / `Fullscreen`，`#[non_exhaustive]`）。
- 动作：`minimize()`（xdg 没有「取消最小化」，只给单向动作；文档写明）。
- 事件：`WindowStateChanged { maximized, fullscreen, activated, tiled, size }`（结构 `#[non_exhaustive]`），
  由合成器 configure 驱动，**状态以合成器回报为准**，不以应用请求为准（请求可能被拒）。
- 落点：`TreeApp` 增默认空实现的回调 `on_window_state(&mut self, tree, state)`；写属性的入口放在
  harness 现有「应用改窗口」通道上（先读 `tree_host.rs` 与 `app.rs` 里 `preferred_height` 的做法，沿用同一模式，
  不另起机制）。旧 `App` trait 同步加默认方法，`TreeHost` 转发。
- 服务端装饰与自绘外框两条路径都要生效；自绘时同步 `ClientChrome` 的最大化 / 全屏态。

## 做什么

1. 按契约加 API 与 xdg 请求下发（`set_title` / `set_min_size` / `set_max_size` / `set_maximized` /
   `unset_maximized` / `set_fullscreen` / `unset_fullscreen` / `set_minimized`）。
2. configure → 事件；同一状态不重复发。
3. gallery 加一页「窗口」演示四个操作与当前状态读数。
4. 单测：属性变更只下发一次；事件去重；未知状态位不 panic。

## 允许改动

`kanesumi-harness/src/{app.rs,tree_host.rs,platform.rs,platform/chrome.rs}`、`kanesumi-gallery/src/`、
`docs/API_SURFACE.txt`（重新生成）、`docs/DEV_GUIDE.md`（加一节用法）。

## 验收

```text
cargo test -p kanesumi-harness
cargo test -p kanesumi-gallery
cargo clippy -p kanesumi-harness -p kanesumi-gallery --all-targets
cargo test -p kanesumi-element --test api_surface
```

实机：weston 与 Ether（真会话或无头）各跑 gallery「窗口」页，四个操作各截一张图，记录合成器回报的状态。
报告附新增公共项清单（架构 §6）与 `API_SURFACE.txt` 的 diff。
