# tp-b1：剪贴板与主选区，接入文本控件

公共规矩见 `README.md`。依赖 tp-a6（`Capabilities`）。Linux。**新增公共项。** 与其他改 `platform.rs` 的书错开。

## 为什么

普查 B8：Kanesumi 没有剪贴板。文本框不能复制粘贴，任何第三方应用都过不了最基本的使用；
Ether 的截图与设置各自用 `wlr-data-control` 自写了一份（那是特权协议，普通应用不该用）。

## 契约

- **协议端（harness）**：`wl_data_device_manager`（核心）+ `zwp_primary_selection_device_manager_v1`（有则用）。
  `set_selection` 必须带**触发它的输入事件的 serial**（键盘 Ctrl+C 或指针按下），用 harness 现有的
  `last_input_serial` 一类记录；没有有效 serial 时请求失败并回 `PlatformError::Failed`，不伪造。
- **读取是异步的**（经管道）：读管道放到事件循环的 fd 源或工作线程，**不得阻塞 UI 线程**。
- **元素树侧**：控件不认识 Wayland。控件经 `EventCtx` 发出剪贴板请求（写：`set(mime→bytes)`；读：`request(mime) -> RequestId`），
  请求进树级的出站队列，由 `TreeHost` 取走交 harness；结果以事件回到**发起请求的那个控件**。
  已有的出站模式先读 `kanesumi-element` 里弹层 / IME 请求怎么从树里出去，沿用，不另起。
- **MIME**：文本写出时同时提供 `text/plain;charset=utf-8`、`UTF8_STRING`、`text/plain`（兼容 X 程序经 Xwayland）；
  读入按此顺序挑。图片 `image/png`、文件 `text/uri-list` 只做透传（应用自己解析）。
- 应用级 API：`TreeApp` 可经同一通道读写剪贴板（例：「复制链接」按钮）；剪贴板内容变化（`selection` 事件）推
  `PlatformEvent` 的新变体，只带可用 MIME 列表，不主动读内容。
- 同一应用内复制粘贴也走协议（不做进程内捷径），保证与外部程序行为一致。

## 做什么

1. 协议端与读写通路。2. `TextField` / `TextBox` / `PasswordBox` 接入：Ctrl+C / Ctrl+X / Ctrl+V / Shift+Insert，
   选中即写主选区、中键粘贴主选区（Linux 惯例）。**密码框禁止复制与剪切、禁止写主选区**（Win10 `PasswordBox` 同此）。
3. 右键菜单里已有的「剪切 / 复制 / 粘贴」项（若有）接上真实动作，剪贴板无文本时「粘贴」禁用。
4. gallery 加剪贴板演示。

## 允许改动

`kanesumi-harness/src/{platform.rs,tree_host.rs,app.rs}` 及新增 `platform/clipboard.rs`；`kanesumi-element`（出站请求与回送事件）；
`kanesumi-controls/src/{text_field.rs,text_box.rs,password_box.rs,context_menu.rs}`；`kanesumi-platform`（新事件变体）；
`kanesumi-gallery`；`docs/API_SURFACE.txt`；`docs/DEV_GUIDE.md`。

## 验收

```text
cargo test --workspace
cargo clippy --workspace --all-targets
cargo test -p kanesumi-element --test api_surface
```

单测：文本控件快捷键产出正确的请求；密码框不产出写请求；读结果回到发起控件；无 serial 时失败。
实机（weston 或 Ether 无头）：gallery ↔ 外部程序（`wl-copy` / `wl-paste`，若未装先问用户）双向各复制一次中文 + emoji 文本，
主选区中键粘贴一次，命令与输出贴进报告。
