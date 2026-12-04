# de-p1 · 性能基线（WinUI「高效能」判据的第一组数字）

上位：`docs/DEFAULT_ELEGANCE_PLAN.md` §五。由调度者亲自量或派；**判门时同机不得有别的工人负载**。

## 量什么

| # | 场景 | 指标 | 现有工具 |
|---|---|---|---|
| 1 | `frame_bench`（长列表 2000 行 / 设置页 40 控件） | tree / raster p50 p95 max | `cargo run --release -p kanesumi-harness --example frame_bench` |
| 2 | gallery 与 Ncrust 外壳，真会话（KWin，2×，120 Hz） | 每帧 `update / scene(measure·arrange·paint·compose) / render / present`；漏帧率（> 8.33 ms 的帧占比）；p99 | `KANESUMI_FRAME_PHASES=1`、`KANESUMI_FRAME_TRACE=1`（`kanesumi-harness/src/perf.rs`） |
| 3 | 同上 | 冷启动到首帧（exec → 首个 commit） | `KANESUMI_FRAME_TRACE` 首行时间戳 − 启动时间戳 |
| 4 | 同上，静置 10 s | CPU%（应为 0）、RSS | `pidstat -u -r -p <pid> 1 10` |
| 5 | de-a5 合入后：1000 行 ListView 滚动 | 同 #2 | 同上 |

滚动输入用合成器侧注入，不靠人手：无头 sway 用 `swaymsg seat - cursor` + `wtype` 不支持滚轮时，退回 harness 测试钩子
（若无则本项写「未量」，不编数）。

## 产物

`~/.local/state/kanesumi/de-p1/<日期>/`：原始 trace、汇总表、机器状态（`uptime`、CPU 频率档、电源模式、
同机进程负载快照）。报告 `docs/elegance/reports/de-p1.md`：表格 + 与 §五 目标的差距 + 前三名热点（带 trace 证据）。

## Windows 对照（之后补）

WinUI 版 Ncrust 同界面的首帧、滚动漏帧、RSS：在 Windows 侧用 PresentMon / WPA 量，量法另写。
