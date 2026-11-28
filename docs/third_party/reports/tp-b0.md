# tp-b0：新建 `kanesumi-platform` 骨架（2026-11-28）

> 分支 `tp/b0`（自 main `65d99fa`）。Windows 完成全部验收；Linux clippy 交本会话后续 Linux 书顺带补跑（见四态）。

## 结论

`kanesumi-platform` 骨架落地：请求-事件-不可用三件事按架构 §1/§4/§5 定死，4 条骨架单测、TreeHost/TreeApp 接线、接口闸门扩到 7 crate 全部过。

## 验收命令与结果

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-platform` | 0 | `4 passed; 0 failed`（按序唤醒 / 假后端不可用 / Drop 有界退出 / 非 Linux 立刻 Unavailable——Windows 实测） |
| `CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-harness --lib tree_host` | 0 | `20 passed; 0 failed` |
| `CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-element --test api_surface` | 0 | `public_api_surface_matches_snapshot ... ok`（快照已重新生成，含 kanesumi-platform 分节） |

另有 `cargo clippy -p kanesumi-platform -p kanesumi-harness`（Windows）：两 crate 新代码零告警；harness 既有告警全部位于本分支未触碰文件（renderer_policy / errors / key_repeat / 弃用 App 的旧测试）。任务书要求的 Linux clippy 已在 e495 真机补跑，见下节。

## Linux 真机验收补记（2026-11-28，e495 / Debian 13 · rustc 1.95.0）

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `cargo test -p kanesumi-platform` | 0 | 14 单测 + 18 icons（b4）+ 7 settings_store（b8）全绿 |
| `cargo clippy -p kanesumi-platform --all-targets` | 0 | 零错误；既有告警为 Linux 下 `UnsupportedBackend` 等非 Linux 兜底项的死代码提示（预期：Linux 编不到兜底） |

另发现并修复：`linux_backend.rs` 缺 `use crate::PlatformError;`（Linux 独有文件，Windows 门编不到）→ 修复提交 `9decef2`。这正是「platform.rs 只在 Linux 编译」类任务必须过 Linux 门的原因，后续 a2/a3/a6/b1/b3 同此约束。

## 改了哪些文件

- 新增 `kanesumi-platform/`：`Cargo.toml`（自包含 manifest；zbus 5 只挂 Linux target）、`src/lib.rs`、`src/linux_backend.rs`。
- `Cargo.toml`：workspace members 增 `kanesumi-platform`。
- `kanesumi-harness/Cargo.toml`：增 `kanesumi-platform` 依赖（platform 不依赖 harness）。
- `kanesumi-harness/src/lib.rs`：`pub use kanesumi_platform;` 重导出。
- `kanesumi-harness/src/tree_host.rs`：`TreeHost` 增 `platform` 字段 + 固有 `set_platform`（存一份 + 经 `TreeApp::set_platform` 推给 App）+ `update` 开头 poll 后逐条交给 `TreeApp::on_platform_event`；`TreeApp` 增两个默认空方法。
- `kanesumi-element/tests/api_surface_scan.rs`：`CRATES` 增 `kanesumi-platform`（controls 与 harness 之间，与依赖方向一致）。
- `docs/API_SURFACE.txt`：重新生成。
- `docs/DEV_GUIDE.md`：§四 crate 地图补行；新增 §5.7「平台服务：请求、事件、不可用」。
- `docs/third_party/reports/tp-b0.md`（本件）。

## 新增公共项清单（kanesumi-platform，闸门快照已含）

| 公共项 | 谁消费、怎么用 | 失败怎么表现 |
|---|---|---|
| `Platform`（Clone，非 Send） | UI 线程持有；`new(waker)` 起服务线程；`poll_events()` 每轮取事件；`ping()` 发请求 | 服务线程死 → 请求立刻本地回 `RequestFailed`，不 panic |
| `RequestId(u64)` | 应用对照请求与结果事件 | — |
| `PlatformEvent`（non_exhaustive） | `Pong`（示例服务）与 `RequestFailed`；后续任务书逐服务加变体 | — |
| `PlatformError`（non_exhaustive） | `Unavailable{reason}` / `Cancelled` / `Failed{message}`；`Display` 可直接进诊断 | 应用据此降级 UI |

另有 crate 内私有项：`Backend` trait（假后端注入口 `Platform::with_backend_factory`）、`LinuxBackend`（懒连接 zbus，连失败记档复用、写一次诊断）、`UnsupportedBackend`（非 Linux 兜底）。`ping` 为 `#[doc(hidden)]` 示例服务，不承诺保留。

## 接线形态说明（任务书 §3 要求写明）

沿用 `set_appmenu_handle` 的**推送**模式：外壳建 `Platform` → `TreeHost::set_platform(p)` 固有方法把一份存进 host（每轮 `update` 开头 poll）、一份经 `TreeApp::set_platform` 推给 App（App 存字段后自行封装取句柄助手）。事件交付方向相反：host poll 后调 `TreeApp::on_platform_event(tree, event)`。`TreeHost` 不实现 `TreeApp`（只实现外壳侧 `App`），故无 trait 转发层；`App` trait 未动。

## 四态

- ✅ 实测通过：三验收命令（上表）、Windows 上非 Linux 分支实测 `Unavailable { reason: "unsupported platform" }`、克隆保活与最后句柄有界退出；Linux 真机（e495）全量测试 + clippy 见「Linux 真机验收补记」。
- ⚠️ 只编译或没测：`LinuxBackend` 的 zbus 真连接路径（Linux 编译与 clippy 已过；真连总线的行为归后续各服务书在 Linux 验）。
- ❌ 没做：无。
- 🚫 已知不做：订阅型事件（设置变化）的具体服务与变体——归 tp-a4 / tp-b4~b8，骨架只保证同队列同顺序。
