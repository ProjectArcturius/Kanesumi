# tp-b5：应用生命周期（单实例、D-Bus 激活、打开文件、xdg-activation）

公共规矩见 `README.md`。依赖 tp-b0。Linux。**新增公共项。**

## 为什么

普查 D1：没有单实例、没有激活、拿不到「用这个程序打开」传进来的文件。第三方应用（播放器、编辑器）
双击第二个文件会再开一个进程；从启动器拉起的窗口拿不到焦点。参照 GTK `GApplication`
（`org.freedesktop.Application`）、Qt `QGuiApplication` + `KDBusService`。

## 契约

- **开关**：`AppConfig` 增 `single_instance: bool`，**缺省 false**（Ether 现有应用行为不变）。
- **单实例**：开启时以 `app_id` 为 D-Bus 名，`request_name(DoNotQueue)`：
  - 拿到 → 首实例，导出 `org.freedesktop.Application`（`Activate` / `Open` / `ActivateAction`，签名照
    Desktop Entry Specification「D-Bus Activation」一节原文，报告贴规范版本）；
  - 拿不到 → 把本次参数转成 `Open(uris)`（有文件）或 `Activate`，调完**以退出码 0 退出**，不建窗口。
  - 会话总线不可用 → 退化为不单实例，写一次诊断。
- **事件**：首实例收到调用后，`TreeApp` 收 `on_activate(platform_data)` / `on_open(uris, platform_data)`
  （默认空实现）。命令行首启参数也以 `on_open` 投递一次，保证「首启」与「后续」走同一入口。
- **xdg-activation**：启动时读并**清除** `XDG_ACTIVATION_TOKEN` 环境变量；`platform_data["activation-token"]`
  有值时同样处理；首帧提交后对主表面 `xdg_activation_v1.activate(token, surface)`。拉起别的程序时申请令牌的 API 本书不做，
  列进报告待办。
- `.desktop` 里的 `DBusActivatable=true` 与 D-Bus service 文件属于打包，写进 `docs/DEV_GUIDE.md` 的说明，不在本书生成。

## 做什么

1. 上述契约。2. gallery 开启单实例做演示：再次启动 gallery 带一个文件参数，首实例显示收到的 URI。
3. 单测（假后端）：拿名成功 / 失败两条路径；参数到 `Open` / `Activate` 的转换（相对路径转 `file://` 绝对 URI）；
   令牌读取后环境变量被清除。

## 允许改动

`kanesumi-platform/src/app/`、`kanesumi-harness/src/{app.rs,tree_host.rs,platform.rs}`、`kanesumi-gallery`、
`docs/API_SURFACE.txt`、`docs/DEV_GUIDE.md`。

## 验收

```text
cargo test -p kanesumi-platform
cargo test -p kanesumi-harness
cargo clippy -p kanesumi-platform -p kanesumi-harness -p kanesumi-gallery --all-targets
cargo test -p kanesumi-element --test api_surface
```

实机：在 `dbus-run-session` 里起 gallery，再执行 `kanesumi-gallery <某文件>`，确认第二个进程退出码 0、首实例收到 URI；
`gdbus call --session --dest <app_id> --object-path <路径> --method org.freedesktop.Application.Activate {}` 一次；命令与输出贴进报告。
