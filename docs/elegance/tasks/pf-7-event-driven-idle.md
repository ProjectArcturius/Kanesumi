# pf-7 · 空闲改为事件唤醒：静置 CPU 归零

上位：pf-1 硬指标第 14 项「静置 10 s CPU」；12-08 真机闸门 `~/.local/state/kanesumi/perf/2026-12-08-real-1208/summary.md`
实测 **0.20 %**（12-07 0.116 %），帧数 0。分支 `oc/pf-7`。**前置：rl-2 已合入**（不碰 Reveal，但同改 `platform.rs`）。

## 一、根因（调度者 12-08 已读码）

`kanesumi-harness/src/idle.rs:17` `IDLE_MAX = 50ms`：无事可做时主循环仍每 50 ms 醒一次跑 `step`，
理由是应用在 `update` 里轮询的非 Wayland 通道（Launcher 的 Super 开合套接字、sysstate / D-Bus 线程、
后台文件操作结果）没有事件唤醒（`idle.rs:14–16`）。另有系统主题 `theme.toml` 每 500 ms 查一次 mtime
（`THEME_POLL`，`platform.rs:448`、`:759`）。Gallery 两样都不需要。

## 二、要做的

1. **唤醒句柄**：harness 提供 `AppWaker`（基于 calloop 的 `ping` 源，已在依赖树中），`Clone + Send`，
   应用把它交给后台线程，数据到达时 `wake()` 让主循环立刻跑一次 `step`。经 `App` / `TreeApp` 的一个新钩子
   注入（形如 `set_waker(AppWaker)`，默认空实现），`api_surface` 同步。
2. **轮询改为声明**：新增 `App::idle_poll() -> Option<Duration>`（`TreeApp` 同义），**缺省返回 `Some(IDLE_MAX)`**，
   保持 Launcher / Settings / Librarian 等现有消费方的行为一字不变；Gallery 返回 `None`。
   `next_wake` 在 `None` 时只受「控件定时器」「`next_wake_hint`」「主题检测」约束，可以无限阻塞。
3. **主题检测**：能用 inotify（经已有的 `libc` 依赖，仅限已经有 `unsafe` 的平台外壳模块，作为 calloop fd 源）
   就改成文件变更唤醒，并保留 mtime 比较作兜底；做不到就保持 500 ms 轮询并在报告里写明原因。**不新增依赖。**
4. 消费方迁移**不在本卡**：报告里列出 Ether 仓内依赖 50 ms 轮询的位置（`ceyboard/src/app.rs` 等，用 `rg next_wake_hint`
   与 `update` 里的 `try_recv` 定位），作为后续 Ether 卡的输入。

## 三、验收

```
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo test -p kanesumi-gallery
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
cargo test -p kanesumi-element --test api_surface
```

- 单测：`next_wake` 在 `idle_poll = None` 且无定时器 / 主题检测改为事件时返回 `None`；`AppWaker::wake()` 从另一线程唤醒
  后一次 `step` 内被处理（有界等待，**不许 `sleep` 同步**）。
- 真机：调度者在 t14p KDE 会话跑 `bash scripts/perf/gate.sh pf-7 --judge`，第 14 项 **≤ 0.1 %** 且其余 13 项不退；
  另跑一次静置 60 s，用 `/proc/<pid>/schedstat` 给出唤醒次数（目标：主题改为事件时 ≈ 0，保留轮询时 ≈ 120 次 / 60 s）。
- 报告 `docs/elegance/reports/pf-7.md` 写清上面数字与消费方清单。

## 四、禁止 / 止损

不改 `IDLE_MAX` 的数值、不改闸门判据或阈值（判据政策等用户裁）；现有消费方缺省行为不变；不新增依赖；
不删、不放宽测试；同一错误三次停手写报告。
