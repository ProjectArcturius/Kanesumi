# tp-b5 应用生命周期报告（2026-12-02）

> 任务书：`docs/third_party/tasks/tp-b5-app-lifecycle.md`。
> 规范：freedesktop.org **Desktop Entry Specification Version 1.5**（2020-04-27）
> §8「D-Bus Activation」——`org.freedesktop.Application`，对象路径
> `/org/freedesktop/Application`，方法 `Activate(a{sv})` / `Open(as, a{sv})` /
> `ActivateAction(s, av, a{sv})`。

## 一、结论

单实例、D-Bus 激活、打开文件与 `xdg-activation` 接通，缺省关（`AppConfig::with_single_instance`
显式开启，Ether 现有应用行为不变）。Gallery 双开实跑：第二进程退出 0，首实例收到
`Open(file:///…)` 并显示；`gdbus call … Activate` 同样到达。

## 二、交付

| 层 | 改动 |
|---|---|
| `AppConfig` | 新增 `single_instance: bool`（缺省 false）与 `with_single_instance()` |
| `kanesumi-platform` | 新增 `app/lifecycle.rs`：`acquire_single_instance`（`request_name(DoNotQueue)` + 对象服务器）、`LifecycleEvent` / `LifecycleHandle`、`args_to_uris`（相对路径 → 绝对 `file://`，最小百分号编码）、`take_activation_token`（读取并清除）、`initial_open` |
| 事件 | `App` / `TreeApp` 新增 `on_activate(platform_data)` / `on_open(uris, platform_data)`；`TreeHost` 转发 |
| harness | `run_inner` 在建表面前占名；拿不到名 → 转发 `Open`/`Activate` 后 `exit(0)`；`poll_lifecycle` 每轮交付；绑定 `xdg_activation_v1`，首帧提交后 `activate(token, surface)` |
| Gallery | 开启单实例；`on_open` / `on_activate` 在状态行显示结果 |

### 新增公共项

- `AppConfig::single_instance` / `AppConfig::with_single_instance`
- `kanesumi_platform::app::lifecycle::{AcquireOutcome, LifecycleEvent, LifecycleHandle, PlatformData, acquire_single_instance, args_to_uris, initial_open, take_activation_token}`
- `App::{on_activate, on_open}` / `TreeApp::{on_activate, on_open}`（默认空实现）

## 三、验收

```text
cargo test -p kanesumi-platform --lib      52 passed（新增 3 条：相对路径 URI / 已有 URI 与开关过滤 / 空令牌）
cargo test -p kanesumi-element --test api_surface   1 passed
cargo test --workspace -- --test-threads=1          全绿
cargo clippy -p kanesumi-platform -p kanesumi-harness -p kanesumi-gallery --all-targets
  新增行无告警（余为既有）
```

实机（Ether 无头 / `dbus-run-session`）：

```text
# 第二实例带文件参数
spawn …/kanesumi-gallery /tmp/opencode/g1b-life/doc.txt
→ 日志：Application.Open uris=["file:///tmp/opencode/g1b-life/doc.txt"]
→ 日志：生命周期事件：Opened { … }
→ 日志：已有实例在运行，参数已转发，本次退出
→ 首实例截图状态行：打开: file:///tmp/opencode/g1b-life/doc.txt

# 直接调用 Activate
gdbus call --session --dest org.ether.gallery \
  --object-path /org/freedesktop/Application \
  --method org.freedesktop.Application.Activate '{}'
→ 日志：Application.Activate / 生命周期事件：Activated
→ 首实例状态行：激活（Activate）

# xdg-activation
XDG_ACTIVATION_TOKEN=dummy-token 启动
→ 日志：xdg-activation：已对主表面提交激活令牌
```

截图：`~/.local/state/ether/tp-b5-life-2026-12-02/`（Open 后 / Activate 后）。

## 四、未做 / 已知缺口

- `ActivateAction` 只记录日志并转 `on_activate`，没有动作分发。
- 拉起**别的**程序时申请令牌的 API（`get_activation_token` 的发起方一侧）未做。
- 浮层 / 多窗口只激活主表面；每个窗口各自的激活令牌未做。
- `.desktop` 的 `DBusActivatable=true` 与 D-Bus service 文件只写进 `DEV_GUIDE`，未生成。
- 会话总线不可用路径只有单测级代码，没有在无总线环境实跑。
