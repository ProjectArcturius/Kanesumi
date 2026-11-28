# tp-b7：系统通知客户端

公共规矩见 `README.md`。依赖 tp-b0。Linux。**新增公共项。**

## 为什么

普查 D11：Kanesumi 有通知卡片控件，但没有「发系统通知」的客户端；Ether 的截图、Librarian、Settings 各写了一份
（3 份）。标准是 freedesktop Desktop Notifications 规范的 `org.freedesktop.Notifications`
（Ether 合成器自己就是这个服务端，`compositor/src/dbus_server.rs`，所以同一份客户端在 Ether 上也成立）。

## 契约

- `Platform::notify(Notification) -> RequestId`；`Notification` `#[non_exhaustive]` + `Default` + 链式构造：
  摘要、正文、图标（图标名或路径）、动作列表（键 + 文字）、紧急度、超时（缺省 = 服务端决定）、`replaces`（上一条的服务端 id）、
  类别、`desktop-entry` 提示（缺省填 `app_id`）。
- 结果：`NotificationShown { id, server_id }`；之后推 `NotificationAction { server_id, action_key }`、
  `NotificationClosed { server_id, reason }`（原因枚举照规范四种，`#[non_exhaustive]`）。
- `close_notification(server_id)`；`notification_capabilities() -> RequestId`（`GetCapabilities` 结果事件），
  应用据此决定要不要放动作按钮、正文是否支持 markup。正文 markup 本书**一律按纯文本发**（转义），
  需要 markup 时由应用显式选择且仅在服务端声明 `body-markup` 时生效。
- 只监听自己发出的那些 `server_id` 的信号，不处理别的程序的通知。
- 规范版本与提示键名以规范原文为准，报告贴版本。

## 做什么

1. 上述 API；2. gallery 加「发通知（带两个动作）」演示与事件读数；3. 单测（假后端）：动作与关闭事件只投递本进程的 id；
   正文转义；`replaces` 透传。

## 允许改动

`kanesumi-platform/src/notify/`、`kanesumi-gallery`、`docs/API_SURFACE.txt`、`docs/DEV_GUIDE.md`。

## 验收

```text
cargo test -p kanesumi-platform
cargo clippy -p kanesumi-platform -p kanesumi-gallery --all-targets
cargo test -p kanesumi-element --test api_surface
```

实机：在任一有通知服务的会话（Ether 无头后端也有）发一条带动作的通知，点动作、再发一条后等它超时；
`dbus-monitor` 摘录与应用事件日志贴进报告。
