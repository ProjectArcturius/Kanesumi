# tp-b7：系统通知客户端（2026-12-02）

> 规范：freedesktop Desktop Notifications 1.2，`org.freedesktop.Notifications`
> （本机接口 `/usr/share/dbus-1/interfaces/org.freedesktop.Notifications.xml`）。

## 1. 结论

`kanesumi-platform` 已有完整的通知请求-事件通路：发通知、读能力、关闭、订阅动作 / 关闭信号；
只转发本进程发出的 `server_id`，正文默认纯文本并在服务端声明 `body-markup` 时转义。
Plasma 真机走通「发 → Shown → 关闭 → Closed(ClosedByCall)」。

## 2. 验收命令与结果

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `cargo test -p kanesumi-platform --lib` | 0 | 40 passed / 1 ignored；含 4 条通知单测 |
| `cargo test -p kanesumi-platform --test settings_store -- --test-threads=1` | 0 | 15 passed |
| `cargo test -p kanesumi-element --test api_surface` | 0 | 1 passed（快照纯新增 27 行） |
| `cargo clippy -p kanesumi-platform -p kanesumi-gallery --all-targets` | 0 | 本次新增行无告警（既有 `Point` 未用导入、`bool_comparison` 不计） |
| `cargo run -p kanesumi-gallery --example notify` | 0 | 真机事件见下 |

真机（Plasma，服务 `org.freedesktop.Notifications`，plasmashell PID 1216）：

```text
已发请求 RequestId(3)，等待事件…
事件：NotificationWatchStarted { id: RequestId(1) }
事件：NotificationCapabilities { id: RequestId(2), capabilities: ["body", "body-hyperlinks",
  "body-markup", "body-images", "icon-static", "actions", "persistence", "inline-reply",
  "sound", "x-kde-urls", "x-kde-origin-name", "x-kde-display-appname", "inhibitions"] }
事件：NotificationShown { id: RequestId(3), server_id: 8 }
事件：NotificationClosed { server_id: 8, reason: ClosedByCall }
```

> 注：`cargo test -p kanesumi-platform` 不带 `--test-threads=1` 时 `settings_store` 的
> 环境变量串行锁会被并行用例毒化（既有问题，与本次无关）；串行即全绿。

## 3. 新增公共项

- `notify::Notification`（`new` 与 `with_*` 链式构造）、`NotificationAction`、`Urgency`、`CloseReason`、`escape_body`
- `Platform::notify` / `close_notification` / `notification_capabilities` / `watch_notifications`
- `PlatformEvent`：`NotificationShown`、`NotificationCapabilities`、`NotificationAction`、
  `NotificationClosed`、`NotificationWatchStarted`、`RequestSucceeded`

## 4. 文件

- `kanesumi-platform/src/notify/mod.rs`（新）
- `kanesumi-platform/src/lib.rs`（事件、Backend 默认方法、请求类型、Platform 方法、单测）
- `kanesumi-platform/src/linux_backend.rs`（zbus 实现、能力缓存、信号监听线程）
- `kanesumi-gallery/examples/notify.rs`（新，手工验收）
- `docs/API_SURFACE.txt`、`docs/DEV_GUIDE.md` §5.11、`docs/ROADMAP_ACTIVE_2026-12-01.md`

## 5. 四态

- ✅ **实测通过**：发通知、能力读取、关闭、Closed 信号筛选；单测覆盖 `replaces` / actions 透传、
  动作 / 关闭事件映射、不可用退化、正文转义。
- ⚠️ **只编译或没测**：动作按钮的真实点击（本次自动走关闭路径，没有手动点「打开」）；
  正文含 `<` 时的服务端显示效果只过单测；Gallery 页按钮未接（独立 example 代替）。
- ❌ **没做**：`inline-reply`、超时策略调优、通知分组 / 抑制；这些未在任务书范围内。
- 🚫 **不做**：自己实现通知服务端（Ether 合成器已有）。
