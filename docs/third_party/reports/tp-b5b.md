# tp-b5b：生命周期收尾（动作分发、发起方令牌、入口文件生成）（2026-12-03）

> 分支 `tp/b5b`，自 `origin/main` `083bde7`。任务书 `docs/third_party/tasks/tp-b5b-lifecycle-tail.md`。
> 规范：Desktop Entry Specification 1.5 §8（`DBusActivatable` / `org.freedesktop.Application`）。

## 1. 结论

`ActivateAction` 现在转成 `LifecycleEvent::ActionInvoked` 并由应用决定是否处理；应用可主动申请
`xdg_activation_v1` 令牌，`open_uri` 会自动带上环境里的令牌；`kanesumi entry` 生成
`DBusActivatable=true` 的 `.desktop` 与 D-Bus service 文件。多窗口按请求激活指定表面**未做**
（§4），令牌申请只到编译与协议接线，未做运行期演示。

## 2. 验收命令与结果

| 命令（原样） | 退出码 | 汇总行 |
|---|---|---|
| `cargo test -p kanesumi-platform --lib` | 0 | 64 passed / 1 ignored |
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 0 | 287 passed / 1 ignored |
| `cargo test -p kanesumi-cli` | 0 | 9 passed |
| `cargo test -p kanesumi-element --test api_surface` | 0 | 1 passed |
| `cargo clippy -p kanesumi-platform -p kanesumi-harness -p kanesumi-cli --all-targets` | 0 | 本次新增行无告警 |

实跑（Ether 无头 + `dbus-run-session`）：

```text
gdbus call --session --dest org.ether.gallery \
  --object-path /org/freedesktop/Application \
  --method org.freedesktop.Application.ActivateAction echo "[<'hello'>, <true>, <7>]" '{}'
→ Application.ActivateAction action=echo parameter=3 项
→ 生命周期事件：ActionInvoked { name: "echo", params: [String("hello"), Bool(true), Int(7)] }
→ Gallery Input 页状态行：动作 echo: hello, true, 7
```

无总线（`DBUS_SESSION_BUS_ADDRESS=unix:path=/nonexistent-bus`）：Gallery 正常起窗口，日志一行
`会话总线不可用，单实例退化：Failed to connect ...`，退出码 0。

入口文件：

```text
kanesumi entry org.ether.gallery --exec /usr/bin/kanesumi-gallery \
  --name "Kanesumi Gallery" --dir /tmp/opencode/entry
desktop-file-validate /tmp/opencode/entry/org.ether.gallery.desktop   # 退出码 0
```

截图：`~/.local/state/ether/tp-b5b-life-2026-12-03/action.png`、`nobus.png`。

## 3. 改动与新增公共项

| 文件 | 改动 |
|---|---|
| `kanesumi-platform/src/app/lifecycle.rs` | `ActionParam`、`LifecycleEvent::ActionInvoked`、`activate_action` 参数转换与单测 |
| `kanesumi-platform/src/lib.rs` | `open_uri` 在选项未带令牌时采用 `XDG_ACTIVATION_TOKEN` |
| `kanesumi-platform/src/portal/mod.rs` | `OpenUriOptions::activation_token` / `with_activation_token` |
| `kanesumi-platform/src/linux_backend.rs` | 门户 `OpenURI` 选项带 `activation_token` |
| `kanesumi-harness/src/app.rs`、`tree_host.rs` | `on_activate_action` / `wants_activation_token` / `on_activation_token` |
| `kanesumi-harness/src/platform.rs` | 分发 ActionInvoked；`xdg_activation_token_v1` 申请与 `Done` 回收 |
| `kanesumi-cli/src/main.rs` | `kanesumi entry` 子命令与入口文件内容单测 |
| `kanesumi-gallery/src/app.rs` | `echo` 动作演示（状态行回显参数） |
| `docs/DEV_GUIDE.md` | §5.12 补动作、令牌与入口文件 |

新增公共项：`ActionParam`、`LifecycleEvent::ActionInvoked`、`OpenUriOptions::activation_token` /
`with_activation_token`、`App/TreeApp::{on_activate_action, wants_activation_token,
on_activation_token}`、`kanesumi entry`。API 快照 diff 见本节提交。

## 4. 四态

- ✅ **实测通过**：动作分发（含三种参数）、无总线退化、入口文件生成与 `desktop-file-validate`、
  API 快照闸门。
- ⚠️ **只编译或没测**：主动申请令牌的 `Done` 回调只接了协议与代码路径，没有应用实际申请并拿到
  令牌的端到端记录；`OpenURI` 的 `activation_token` 只写进选项字典，未用门户真机确认被拉起窗口
  取得焦点。
- ❌ **没做**：激活请求指向指定窗口（多表面）。`Activate` / `ActivateAction` 的 `platform_data`
  没有规范定义的窗口标识，本轮不发明键；仍只激活主表面。
- 🚫 **已知限制**：`kanesumi entry` 不安装到系统，只写指定目录；`.desktop` 的 `Exec` 由调用方给。
