# tp-b2：拖放（应用内与跨应用）

公共规矩见 `README.md`。依赖 tp-b1（复用其数据提供 / 读取通路）。Linux。**新增公共项。**

## 为什么

普查 B7：没有拖放。文件管理、编辑器、媒体应用都要从外部拖进、往外拖出。参照 WinUI 的
`CanDrag` / `DragStarting` / `AllowDrop` / `DragOver` / `Drop` + `DataPackage`，Qt 的 `QDrag` / `dropEvent`。

## 契约

- **元素属性**：`can_drag: bool`、`allow_drop: bool`（默认 false，零开销）。
- **拖出**：指针按下后移动超过交互正典的拖动阈值（`kanesumi_core::interaction`，不另立数值）→ 控件收
  `DragStarting` 事件，往数据包里填 `mime → bytes` 与允许的动作（复制 / 移动）；不填即取消。
  harness 发 `wl_data_device.start_drag`，拖动图标用控件自绘的一张小图（子表面），没给就不带图标。
- **拖入**：`DragEnter` / `DragOver`（带位置与提供的 MIME 列表，控件回答接受的动作）/ `DragLeave` / `Drop`。
  `Drop` 后控件按需 `request(mime)` 异步读数据（与 tp-b1 同一通路与同一事件）。
- 动作协商照 `wl_data_offer.set_actions` / `wl_data_source.action` 语义；「询问」动作本书不做，报告列为缺口。
- 应用内拖放同样走协议，不做进程内捷径。磁贴墙已有的内部拖序（`tile_wall_control.rs`）不改。

## 做什么

1. 协议端（源与目标）+ 元素树事件 + 拖动阈值判定。2. gallery 演示：拖出一段文本、接收外部拖入的文件（显示 URI 列表）。
3. 单测：阈值前不启动拖动；未填数据包即取消；`DragOver` 回答拒绝时 `Drop` 不发生。

## 允许改动

`kanesumi-harness/src/{platform.rs,platform/clipboard.rs}`（及新增 `platform/dnd.rs`）、`kanesumi-element`、
`kanesumi-gallery`、`docs/API_SURFACE.txt`、`docs/DEV_GUIDE.md`。

## 验收

```text
cargo test --workspace
cargo clippy --workspace --all-targets
cargo test -p kanesumi-element --test api_surface
```

实机：从一个 GTK 或 Qt 文件管理器（机器上已有的，没有先问用户）拖文件进 gallery，再从 gallery 拖文本进一个 GTK 文本框；
两次都截图并贴协议日志（`WAYLAND_DEBUG=1` 摘录相关几行，不贴全量）。
