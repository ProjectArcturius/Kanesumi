# tp-b6：portal 文件选择与打开 URL

公共规矩见 `README.md`。依赖 tp-b0。Linux。**新增公共项。**

## 为什么

普查 D5、H6：没有文件选择框、不能「用默认程序打开链接」。Ether 的 portal、Librarian、Settings 各自写了一份
文件选择拉起（4 份）。标准做法是 xdg-desktop-portal：GNOME 上弹 GTK 的选择框、KDE 上弹 KDE 的，
Ether 上由 Ether 的 portal 后端提供。参照 WinRT `FileOpenPicker` / `Launcher.LaunchUriAsync`。

## 契约

- `Platform::open_file(FileDialogOptions) -> RequestId`、`save_file(FileDialogOptions) -> RequestId`、
  `open_uri(uri, OpenUriOptions) -> RequestId`。选项结构 `#[non_exhaustive]` + `Default` + 链式构造：
  标题、接受按钮文字、过滤器（名称 + glob / MIME 列表）、当前过滤器、多选、选目录、当前目录、建议文件名。
- 结果事件：`FileChosen { id, result: Result<Vec<Uri>, PlatformError> }`、`UriOpened { id, result }`。
  用户取消 → `Err(PlatformError::Cancelled)`。
- 调用 `org.freedesktop.portal.FileChooser.OpenFile / SaveFile` 与 `org.freedesktop.portal.OpenURI.OpenURI`，
  经 `Request` 对象的 `Response` 信号拿结果（照规范：先按约定算出 handle token 与预期对象路径，**先订阅再调用**，避免丢信号）。
  报告贴所依据的规范版本。
- **父窗口标识**：有 `zxdg_exporter_v2` 时导出主表面得到 `wayland:<handle>` 传入（选择框才会模态在我们的窗口上）；
  没有则传空串。导出属 harness 协议端，经 `Capabilities` 判断。
- **退化**：没有 portal 时，`open_uri` 退到执行 `xdg-open <uri>`（不经 shell、参数单独传，防注入）；
  文件选择返回 `Unavailable`（**不在本书自绘选择框**——那是另一件事，列在 `LATER.md`）。
- 取消：`cancel(id)` 调 `Request.Close`。

## 做什么

1. 上述 API 与实现；2. gallery 加「打开文件 / 保存 / 打开链接」三个按钮显示结果；
3. 单测（假后端）：取消、过滤器序列化成 portal 的 `a(sa(us))` 结构、无 portal 时 `open_uri` 走 `xdg-open` 且参数未经 shell。

## 允许改动

`kanesumi-platform/src/portal/`、`kanesumi-harness`（仅 xdg-foreign 导出）、`kanesumi-gallery`、`docs/API_SURFACE.txt`、`docs/DEV_GUIDE.md`。

## 验收

```text
cargo test -p kanesumi-platform
cargo clippy -p kanesumi-platform -p kanesumi-harness -p kanesumi-gallery --all-targets
cargo test -p kanesumi-element --test api_surface
```

实机：在有 portal 后端的会话里各点一次三个按钮（含一次取消），截图 + 事件日志贴进报告；
写明是哪个 portal 后端弹的框（`/usr/share/xdg-desktop-portal/portals/` 与实际进程）。
