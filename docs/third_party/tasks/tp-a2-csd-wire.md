# tp-a2：自绘外框接线（子表面 + xdg 请求）

公共规矩见 `README.md`。依赖 tp-a1 合入。**Linux 才能做**（`platform.rs` 只在 Linux 编译）。

## 为什么

tp-a1 交的是平台无关模型；本书把它接到 Wayland，让 Kanesumi 窗口在不给服务端装饰的合成器
（mutter、weston）上有标题栏、能拖、能缩放、能最小化 / 最大化 / 关闭。

## 设计（调度者定，照做；有更好的办法先写进报告问，不擅改）

1. **何时启用**：首个 `configure` 的 `decoration_mode` 为客户端装饰时启用；之后合成器切换模式
   （xdg-decoration 的 configure）要能双向切。服务端装饰时行为与现状逐字一致。
2. **表面结构**：外框画在**主表面之外的子表面**上，主表面坐标系完全不变——元素树、弹层定位、IME 光标矩形、
   无障碍坐标、合成图层都不用改。子表面四块：顶（标题栏 + 上热区）、左、右、下，各自按
   `ClientChrome::layout().extent` 切出，置于主表面**之下**（`place_below`），`set_sync`。
   用 `ClientChrome::paint` 产出整框 Scene，按每块原点 `translate` + `push_clip` 后交 CPU 光栅，
   走现有 `commit_shm_buffers`（外框面积小、改动稀疏，不值得占 GPU 交换链）。
   子表面创建复用 `kanesumi-harness/src/platform/layers.rs` 已持有的 `SubcompositorState`；没有 subcompositor 时
   不启用外框并写一次诊断（架构 §5）。
3. **窗口几何**：`set_window_geometry` 改用 `layout().geometry`（含标题栏与边线，可为负原点）。
   注意 `platform.rs` 现有那段关于「不设几何会被子表面撑大」的注释（约 1400 行）——几何必须显式设。
4. **尺寸**：合成器 configure 给的是**窗口几何尺寸**；内容尺寸 = 几何 − 标题栏 − 边线。最小尺寸同理加回外框。
5. **输入**：`pointer_frame` 里按表面分流（同 `popup_key` 的做法）。外框表面上的坐标先换算回框架空间再交
   `ClientChrome`。`ChromeRequest` 映射：`Move` → `xdg_toplevel.move(seat, serial)`；
   `Resize(e)` → `resize(seat, serial, edge)`；`ToggleMaximize` → `set_maximized` / `unset_maximized`；
   `Minimize` → `set_minimized`；`Close` → 走现有 `request_close` 同一路径；`WindowMenu(p)` →
   `show_window_menu(seat, serial, x, y)`（坐标换成主表面局部）。serial 用本次按下事件的 serial。
6. **状态同步**：configure 的 `state` 里 `MAXIMIZED` / `FULLSCREEN` / `ACTIVATED` 写回 `ClientChrome`；
   `TILED_*` 视同最大化去边线（报告里写明是否实现）。标题取 `AppConfig.title`，标题运行时可改由 tp-a3 接。
7. **缩放**：外框子表面跟主表面同一倍率（整数用 buffer_scale，分数用 viewporter），与主表面现有分支一致。
8. **光标**：本书不管（tp-b3）；悬停边线时光标不变是已知缺口，报告里列出。

## 允许改动

`kanesumi-harness/src/platform.rs`、`kanesumi-harness/src/platform/` 下新增一个 `chrome.rs`（把接线收在这里，
`platform.rs` 只留调用点）、`kanesumi-harness/src/client_chrome.rs`（仅为接线需要的小改，例如暴露尺寸换算函数）。
不新增公共项。

## 验收

```text
cargo test -p kanesumi-harness
cargo clippy -p kanesumi-harness --all-targets
cargo test -p kanesumi-element --test api_surface
```

实机：在**weston**（不支持 xdg-decoration，必走自绘）里跑 `cargo run -p kanesumi-gallery`。weston 若未安装，
先问用户。逐项记录：标题栏可见、拖动、四边四角缩放、双击最大化、三个按钮、右键菜单（weston 不支持时写明）。
截图存持久目录，路径写进报告。再在 Ether 会话（或 Ether 无头后端 `ETHER_BACKEND=headless`，
脚本 `spawn` gallery）确认服务端装饰路径**没有出现第二个标题栏**。
GNOME / KDE 的验收归 tp-a7，本书不声称。
