# pf-5 · 闸门补量：GPU、静置与判门模式

上位：`docs/elegance/reports/pf-real-1206.md`（两项「未量」）与 pf-1 硬指标表。分支 `oc/pf-5`。前置：无。
pf-1 禁止改 harness 日志格式；**本卡明确允许**在帧日志行追加字段（只追加，不改既有字段名与顺序）。

## 为什么

12-06 真机判门有两项量不到：GPU p99（frames 行没有 `gpu=`）、静置 10 s 出帧数 / CPU（闸门没有这一段）。
另外闸门 exit 0 只表示「跑完了」，pf-2 / pf-3 合入时被当成了验收通过 —— 需要一个能直接给出达标 / 不达标的模式。

## 做什么

1. **GPU 计时进帧日志**：harness 已有 `drain_gpu_samples()`（`kanesumi-harness/src/platform.rs`），但没写进
   `ether-harness-frames.log` 的逐帧行。按帧对齐追加 `gpu=<ms>`（没有时间戳查询能力时写 `n/a`，不编数）；
   `scripts/perf/summarize.py` 读它出 p50/p95/p99/max。先确认样本与帧的对应关系（GPU 时间戳是异步回读，
   可能滞后 1~2 帧），在报告里写清口径。
2. **静置段 `idle`**：Gallery 驱动加一段：所有驱动结束、无输入、无动画后静置 10 s，记该段出帧数与进程 CPU 时间
   （`/proc/self/stat` utime+stime 差值 ÷ 墙钟）作为标记行；`gate.sh` 默认段改为 `scroll,hover,nav,popup,idle`。
3. **判门模式**：`summarize.py --judge pf1` 按 pf-1 硬指标表逐项输出 ✅ / ❌ / ⚠️未量，任一 ❌ 退出码非 0；
   `gate.sh` 加 `--judge` 透传。阈值写在脚本里一处（引用 pf-1 任务书），刷新率取 pacing 实测，不写死 120。
   `--headless` 下仍可跑 `--judge`，但摘要首行必须标明「headless，不作真机结论」。

## 禁止

- 不改既有日志字段的名字、顺序与含义；旧日志（无 `gpu=` / 无 idle 段）汇总时照常出表，对应项写「未量」。
- 不用 `sleep` 当同步：静置段按帧时钟 / 单调时钟计时。不编数。
- 不新增依赖。

## 验收

- `cargo test -p kanesumi-harness -- --test-threads=1`
- `cargo test -p kanesumi-gallery`
- `python3 scripts/perf/summarize.py --self-test`（补：带 `gpu=` 与 idle 段的样本、`--judge` 达标 / 不达标各一例、旧格式日志兼容一例）
- `bash scripts/perf/gate.sh pf-5 --headless --judge` 跑完，摘要含判门表（headless 下 ❌ 可接受，但退出码须与表一致）
- 报告 `docs/elegance/reports/pf-5.md`：GPU 样本口径、idle 段实测、判门表样例。
