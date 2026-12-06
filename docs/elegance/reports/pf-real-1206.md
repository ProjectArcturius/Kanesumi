# 真机性能判门 · 2026-12-06（pf-1 硬指标）

调度者复核时补做的真机判门（STATE 12-06 §三-2 原排定、未执行）。pf-2 / pf-3 合入时的「验收」只是
闸门 exit 0 与 headless 数字；**闸门本身不含阈值**（pf-1 任务书：判门由调度者在真机做），本文是第一次真机判。

## 环境

- t14p · Arch · KWin（Plasma Wayland 会话 `wayland-1`），eDP-1 3072×1920 @ 120 Hz，缩放 2。
- release，`8e4efbe`；跑时无编译负载（opencode 服务空闲）。全屏已核：内容区 1536×960 逻辑
  （`main_surface` 的 960×720 是首个 configure 之前的初值）。
- 命令：`WAYLAND_DISPLAY=wayland-1 XDG_RUNTIME_DIR=/run/user/1000 bash scripts/perf/gate.sh real-1206`
- 原始日志：t14p `~/.local/state/kanesumi/perf/2026-12-06-real-1206/`（frames / pacing / app 日志与 summary 同目录）。

## 判门结论（对照 `docs/elegance/tasks/pf-1-perf-gate.md` 硬指标表）

| 指标 | 目标 | 实测 | 结论 |
|---|---|---|---|
| 滚动 每帧 CPU p99 | ≤ 4 ms | 0.74 ms | ✅ |
| 悬停 每帧 CPU p99 | ≤ 4 ms | 1.45 ms | ✅ |
| 导航转场 每帧 CPU p99 | ≤ 4 ms | **33.53 ms** | ❌ |
| 漏帧率（> 8.33 ms） | < 1% | 滚动 0% / 悬停 0% / 导航 **35.71%（5/14）** | ❌ |
| 悬停 `dmg_pct` 中位数 | < 10% | 7.39% | ✅（仅 7 帧，样本偏少） |
| 点侧栏 → 新页首帧 total | ≤ 8.3 ms | 13 次中 8 次达标；超标 basic-input 36.80 / dialogs 13.45 / layout 12.40 / motion 9.00 / date-time 8.34 | ❌ → pf-4 |
| 非 Ether 合成器上 CPU 光栅 `layer*` 子表面 | 0 | 0 | ✅（pf-2 在真 KWin 成立） |
| GPU p99 | ≤ 4 ms | 未量（frames 行无 `gpu=`） | ⚠️ → pf-5 |
| 静置 10 s 出帧数 / CPU | 0 / 0% | 未量（闸门无此段） | ⚠️ → pf-5 |

另：弹层段 CPU p99 2.93 ms、漏帧 0%；冷启动首帧 total 46.68 ms（encode 20.58 + submit 21.25，
不在硬指标表，与 pf-3 报告「scene 已解决、total 未达」一致）。

## 导航慢帧拆段（frames 日志，scene > 8 ms 的三帧）

| 目标页 | total | scene | arrange | paint | 本帧上传图片 / 字形 | cmds |
|---|---|---|---|---|---|---|
| basic-input（首次导航） | 36.80 | 33.51 | 7.37 | 25.81 | 10 / 137 | 225 |
| dialogs-flyouts | 13.45 | 11.70 | 2.62 | 9.03 | 3 / 45 | 108 |
| layout | 12.40 | 10.78 | 2.02 | 8.72 | 2 / 27 | 106 |

encode / submit 均 ≤ 2.4 ms：瓶颈在 scene，主要是 paint。推断（未逐节点验证）：新页的文字整形 / 字形光栅
与图标在首帧冷做，首次导航叠加冷缓存；pf-3 的预热只覆盖首页与侧栏。逐节点定性见 pf-4 §做什么-1。

---

## 闸门原始摘要（`summary.md` 原文）

### Kanesumi Gallery 性能闸门摘要

- 帧日志：`/home/rain/.local/state/kanesumi/perf/2026-12-06-real-1206/ether-harness-frames.log`
- pacing：`/home/rain/.local/state/kanesumi/perf/2026-12-06-real-1206/ether-harness-pacing.log`
- 帧数：331（驱动段内 312）
- 刷新率：120.0 Hz（pacing 最大值）
- 漏帧阈值：8.33 ms

### 驱动段

每格为 p50/p95/p99/max（毫秒）；CPU = scene + encode + submit。

| 段 | 帧数 | total | scene | encode | submit | cpu | gpu | 漏帧率 | dmg_pct 中位数 |
|---|---:|---|---|---|---|---|---|---|---:|
| scroll | 207 | 0.45/0.72/0.81/1.08 | 0.05/0.08/0.09/0.11 | 0.11/0.15/0.16/0.21 | 0.19/0.46/0.52/0.65 | 0.39/0.66/0.74/0.97 | 未量 | 0.00% (0/207) | 35.56 |
| hover | 7 | 1.30/1.58/1.65/1.67 | 0.04/0.09/0.10/0.10 | 0.17/0.23/0.23/0.23 | 0.87/1.07/1.13/1.14 | 1.12/1.38/1.45/1.47 | 未量 | 0.00% (0/7) | 7.39 |
| nav | 14 | 6.87/21.62/33.76/36.80 | 4.97/19.33/30.67/33.51 | 0.76/1.62/2.24/2.39 | 0.64/0.86/0.87/0.87 | 6.62/21.39/33.53/36.57 | 未量 | 35.71% (5/14) | 100.00 |
| popup | 84 | 0.24/1.20/3.24/3.51 | 0.01/0.06/1.34/2.50 | 0.10/0.23/0.84/1.99 | 0.10/0.62/0.81/0.86 | 0.21/1.01/2.93/3.37 | 未量 | 0.00% (0/84) | 4.84 |

### 表面

- `layer*` 子表面：0 帧 / 0 个表面（未出现）

| 表面 | 帧数 | encode p50/p99 | submit p50/p99 | total p50/p99 | 类型 |
|---|---:|---|---|---|---|
| main | 331 | 0.11/1.76 | 0.19/0.91 | 0.44/12.85 | 主/弹层/浮层 |

### 导航点选 → 首帧

| # | 目标页 | total | cpu | scene | encode | submit |
|---:|---|---|---|---|---|---|
| 1 | basic-input | 36.80 | 36.57 | 33.51 | 2.39 | 0.67 |
| 2 | collections | 7.30 | 7.08 | 5.35 | 1.04 | 0.69 |
| 3 | date-time | 8.34 | 8.11 | 6.96 | 0.54 | 0.61 |
| 4 | dialogs-flyouts | 13.45 | 13.22 | 11.70 | 0.90 | 0.62 |
| 5 | layout | 12.40 | 12.17 | 10.78 | 0.77 | 0.62 |
| 6 | menus-toolbars | 5.08 | 4.85 | 3.46 | 0.75 | 0.64 |
| 7 | motion | 9.00 | 8.83 | 7.52 | 0.70 | 0.61 |
| 8 | navigation | 6.35 | 6.13 | 4.60 | 0.90 | 0.63 |
| 9 | scrolling | 3.03 | 2.71 | 1.30 | 0.56 | 0.85 |
| 10 | status-info | 3.94 | 3.76 | 2.48 | 0.66 | 0.62 |
| 11 | styles | 3.59 | 3.35 | 2.15 | 0.59 | 0.61 |
| 12 | text | 7.32 | 7.09 | 5.54 | 0.89 | 0.66 |
| 13 | kanesumi | 6.44 | 6.15 | 4.12 | 1.21 | 0.82 |

### 口径

- 漏帧率 = `total_ms > 1000/hz` 的帧占比；hz 取 pacing 日志最大值（多行取最大）。
- CPU = `scene + encode + submit`，不含 `tick` / 等缓冲 / `present`。
- 当前 harness 的 frames 行没有 `gpu=` / `dmg_pct=` 字段时，对应列写「未量」；汇总器不编数，也没有改 harness 的日志格式。

### 运行环境

- 模式：current-session
- 合成器：current session
- 驱动：scroll,hover,nav,popup（scroll 2.5s）
- 应用：`/home/rain/projects/Arcturius/Ether/shared/kanesumi/target/release/kanesumi-gallery`
- git：8e4efbe
- frames 原始日志：154630 字节
- 应用退出码：0
