# tp-d12：托盘 SNI 客户端 · 交件报告

**结论**：`kanesumi-platform` 新增 `tray` 模块，按 SNI 规范提供 watcher / Item 订阅、属性变化、激活与 dbusmenu 菜单读取；无 watcher 时自行提供 watcher，无会话总线时回 `Unavailable` 不 panic。四条验收命令全过（见 §二），协议行为在私有总线集成测试中实测通过；**真机会话未测**（按派工要求不碰本机在用的 Plasma 会话）。

## 一、做了什么

- 新文件 `kanesumi-platform/src/tray/mod.rs`（跨平台公共类型）与 `tray/linux.rs`（D-Bus 实现）。
- `Platform` 新增 `watch_tray()` / `activate_tray()` / `request_tray_menu()`；事件经
  `PlatformEvent::Tray` 与 `PlatformEvent::TrayWatchStarted` 推送。
- 自建 watcher：探测 `org.kde.StatusNotifierWatcher`；不存在时按规范在
  `/StatusNotifierWatcher` 导出接口并请求该名字，维护 `RegisteredStatusNotifierItems`、
  `IsStatusNotifierHostRegistered`、`ProtocolVersion`，发 `StatusNotifierItemRegistered` /
  `Unregistered` 信号。
- 客户端模式：读 `RegisteredStatusNotifierItems` 初始列表，订阅 watcher 增删、
  `org.freedesktop.DBus.NameOwnerChanged` 与 Item 的 `New*` 信号；属性变化整体重读后推
  `ItemChanged`。
- 图标：`IconPixmap` 的 ARGB32 网络字节序转直通 RGBA；主题名图标的查表沿用
  `icons::IconLookup`（tp-b4 规则），解码走 `kanesumi-canvas::decode` 全局缓存。
- 菜单：调用 Item 的 `com.canonical.dbusmenu.GetLayout`，解析成 `kanesumi_appmenu::MenuTree`；
  没有 `Menu` 路径时调用 `ContextMenu`（由 Item 自己弹菜单），未新造菜单协议。
- 激活：`Activate` / `SecondaryActivate` 先按规范带 `(x, y)` 调用，签名不匹配时退回无参版本。

## 二、验收命令（原样 + 退出码 + 汇总行）

日志目录：`~/.local/state/kanesumi/tp-d12/`；退出码汇总在 `exit-codes.txt`。

```text
CARGO_TARGET_DIR=/home/rain/kt/target-l5a cargo test -p kanesumi-platform
# exit 0
# lib:   77 passed; 0 failed; 1 ignored
# icons: 19 passed
# settings_store: 15 passed
# tray_busless: 1 passed
```

```text
CARGO_TARGET_DIR=/home/rain/kt/target-l5a cargo test -p kanesumi-appmenu
# exit 0；6 passed; 0 failed
```

```text
CARGO_TARGET_DIR=/home/rain/kt/target-l5a cargo test -p kanesumi-element --test api_surface
# exit 0；1 passed; 0 failed
```

```text
CARGO_TARGET_DIR=/home/rain/kt/target-l5a cargo clippy -p kanesumi-platform -p kanesumi-appmenu --all-targets
# exit 0；本轮改动文件无新增告警
# 剩余告警均为既有：kanesumi-core accent.rs、kanesumi-platform 的
# UnsupportedBackend / UNSUPPORTED_REASON（Linux 下不构造）与 tests/settings_store.rs 两条。
```

`docs/API_SURFACE.txt` 已重新生成；diff 只有 tray 新增项（见 §四），逐行复核无其他变化。

## 三、事件表

| 事件 | 来源 | 载荷 / 语义 |
|---|---|---|
| `TrayEvent::ItemAdded` | watcher 注册、初始枚举 | 完整 `TrayItem` 快照 |
| `TrayEvent::ItemRemoved` | watcher 注销、`NameOwnerChanged` 失主 | 项 id |
| `TrayEvent::ItemChanged` | Item 的 `New*` 信号后重读属性 | 完整 `TrayItem` 快照 |
| `TrayEvent::MenuRequested` | `Platform::request_tray_menu` 的回执 | 原请求 id、项 id、x/y，`Ok(Some(MenuTree))` 或 `Ok(None)`（已调 `ContextMenu`）或 `Err` |
| `TrayEvent::ActivateRequested` | `Platform::activate_tray` 的回执 | 原请求 id、项 id、主 / 次激活，`Result<(), PlatformError>` |

说明：任务书列出的 `MenuRequested` / `ActivateRequested` 是**应用壳发请求后的回执**（SNI 的
`Activate` / `ContextMenu` 是 host 调 Item 的方法，不是 Item 主动发的信号）；名称沿用任务书。

测试覆盖（均在本机私有 `dbus-daemon` 上跑，unset 环境总线，不碰 Plasma 会话）：

- 自建 watcher 占住规范名字、项注册 → `ItemAdded`；
- 改属性 + 发 `NewTitle` → `ItemChanged`；
- `Activate(5,7)` 实际到达假 Item；
- `GetLayout` → 解析出带子项 label 的 `MenuTree`；
- 断开 Item 连接 → `NameOwnerChanged` → `ItemRemoved`；
- 已有 watcher 模式：初始枚举 + `StatusNotifierItemUnregistered` → `ItemRemoved`；
- 无会话总线：`watch_tray` 有界时间内回 `RequestFailed { Unavailable }`；
- 主题名图标 PNG / SVG 两条路经 canvas 解码为 RGBA。

## 四、新增公共项清单

（`docs/API_SURFACE.txt` diff 的全部内容，均在 `kanesumi-platform`。）

| 项 | 谁消费 / 怎么用 | 失败怎么表现 |
|---|---|---|
| `Platform::watch_tray() -> RequestId` | 应用壳订阅托盘；一次进程一条订阅 | 无总线 / 不能自建 watcher → `RequestFailed { Unavailable }` |
| `Platform::activate_tray(item, TrayActivation, x, y) -> RequestId` | 壳点击图标后调用 | 未订阅 → `RequestFailed`；协议错误 → `ActivateRequested.result = Err` |
| `Platform::request_tray_menu(item, x, y) -> RequestId` | 壳右键图标后调用 | 未订阅 → `RequestFailed`；读菜单失败 → `MenuRequested.result = Err` |
| `PlatformEvent::TrayWatchStarted { id }` / `PlatformEvent::Tray(TrayEvent)` | 壳在 `poll_events` 中匹配 | 同平台事件队列语义 |
| `tray::TrayEvent`（5 个变体） | 壳渲染托盘 / 弹菜单 | 见 §三 |
| `tray::TrayItem`（字段：id / service / path / title / status / icon_name / icon_pixmap / attention_icon_name / menu_path / item_is_menu / tooltip） | 壳直接渲染数据 | 属性缺失用默认值，不报错 |
| `tray::TrayStatus`（Active / Passive / NeedsAttention / Unknown） | 壳决定视觉状态 | 未知值 → `Unknown` |
| `tray::TrayActivation`（Primary / Secondary） | 激活请求入参 | — |
| `tray::TrayPixmap` + `TrayPixmap::new` | 直通 RGBA 位图 | 尺寸/字节不合法时**不构造**（`IconPixmap` 解析层丢弃） |
| `tray::TrayTooltip` | 悬停提示 | `ToolTip` 缺失 → `None` |
| `tray::decode_icon_name(name, size_px)` / `TrayItem::decode_icon(size_px)` | 壳在 update 期取主题图标 RGBA | 查不到 / 解码失败 → `None`；同步入口，**禁止在 paint 里调** |

以上类型 / 枚举均按架构 §6 标 `#[non_exhaustive]`。

## 五、四态

- ✅ **实测通过**：`cargo test -p kanesumi-platform`（含 12 条 tray 单测 / 私有总线集成）与
  `cargo test -p kanesumi-appmenu`、`api_surface`、clippy 全绿；日志见 §二。
- ⚠️ **未做真机会话验收**：本机是用户正在使用的 Plasma 会话，派工要求不碰；没有放真实 SNI
  应用图标、没有截图。协议层与私有总线集成已实测，真机未测。
- ❌ **没做（任务书明确不做）**：不自绘托盘 UI；不加图标主题查找新规则；不改 Ether 现有托盘；
  不改 `kanesumi-appmenu` 的 dbusmenu 语义。

## 六、边界与说明

改动文件：

- 新增 `kanesumi-platform/src/tray/mod.rs`、`kanesumi-platform/src/tray/linux.rs`、
  `kanesumi-platform/tests/tray_busless.rs`；
- 修改 `kanesumi-platform/src/lib.rs`（模块、事件、方法、后端 trait、测试）、
  `kanesumi-platform/src/linux_backend.rs`（托盘句柄与三个后端方法）、
  `kanesumi-platform/Cargo.toml`、`Cargo.lock`、`kanesumi-platform/tests/icons.rs`（加一条
  canvas 解码测试）、`docs/API_SURFACE.txt`、本报告。

需要调度者知晓的两点：

1. **依赖**：`kanesumi-platform` 新依赖本工作区的 `kanesumi-appmenu`（菜单树模型）与
   `kanesumi-canvas`（统一解码链）。没有新增任何外部 crate（`zbus` 仍在），但这是对
   “不新增依赖”的边界解释：任务书第 2 条明确要求复用这两条链，不引工作区依赖就无法满足。
   若判定不可接受，请回退这两个依赖并重新裁定菜单 / 图标归属。
2. **appmenu 读取侧**：`kanesumi-appmenu` 的 dbusmenu 目前只有服务侧序列化，没有可复用的
   读取侧解析入口。本任务未改 appmenu（避免为单一消费方扩大其公共闸门），托盘客户端直接
   调 `GetLayout` 并按同一套 `(i32, a{sv}, av)` 字段语义解析成它的 `MenuTree`。若要求协议
   解析只存在于 appmenu，需另立一张小书把它提升为公开入口并重跑两侧闸门。
