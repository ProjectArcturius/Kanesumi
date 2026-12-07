# pf-5 · 闸门补量：GPU、静置与判门模式（2026-12-07）

上位：`docs/elegance/reports/pf-real-1206.md`（两项「未量」）、
`docs/elegance/tasks/pf-1-perf-gate.md` §硬指标。分支 `oc/pf-5`。

## 结论

- **GPU 计时已进逐帧日志**：`ether-harness-frames.log` 每行行尾追加 `gpu=<ms>`（只追加，既有字段名 /
  顺序不变；无样本写 `gpu=n/a`）。本机 headless 实测 160 帧里 159 帧有数值，首帧 `n/a`。
  样本与帧的实测关系是**滞后 1 个已渲染帧**（第 N 行 ≈ 第 N-1 帧的提交），不是先前估的 1~2 帧。
- **静置段 `idle` 已进驱动与闸门**：本次 0 帧（达标）；CPU 0.200%（2 tick，❌；pf-1 目标
  0%，`/proc/self/stat` 量化步长 0.1%，四次实测在 0.1~0.3% 之间跳，见 §2.2）。
- **判门模式可用**：`summarize.py --judge pf1` 输出 pf-1 全表 14 行（✅ / ❌ / ⚠️未量），
  任一 ❌ 退出 1；`gate.sh --judge` 透传。本次 headless 判门 3 ✅ / 11 ❌ / 0 未量，退出码 1，
  与表一致。
- **真机（t14p）判门未在本机执行**：本文全部数字来自 headless（隔离 sway 3072×1920@2 +
  pixman / 软件 Vulkan），摘要首行已钉「headless，不作真机结论」。

## 1. GPU 计时进帧日志

### 1.1 实现

- `kanesumi-harness/src/perf.rs`：
  - `spike_line(..., gpu_ms)` 在行尾追加 `gpu=<ms>`；`None` / 非有限值 → `gpu=n/a`。
  - `maybe_spike_with_gpu(...)` 是带样本的写入口；`maybe_spike(...)` 委托它并传 `None`
    （弹层 / 图层等未接线路径照样有 `gpu=n/a` 字段，「没有量」与「0 ms」可区分）。
  - `GpuSampleQueue`：一拍 `drain_gpu_samples()` 可能回读到 0 枚或数枚样本 —— 一帧取一枚，
    多枚排队到后续帧，NaN（映射失败）丢弃。只取第一枚会把后到的样本丢掉、压低 p99 / max。
- `kanesumi-harness/src/platform.rs`：主表面、各浮层（`floating{i}`）、候选窗 `im_popup`
  三处排干并把样本交给逐帧行。弹层（`popup`）与图层（`layer*` / `scroller*`）行保持
  `gpu=n/a`：前者多弹层共用一份 `perf_popup`、后者是 CPU 光栅，本卡未接线，不编数。
- `scripts/perf/summarize.py` 读 `gpu=` 出 p50/p95/p99/max；旧日志没有该字段时照常出表，
  GPU 列写「未量」。

### 1.2 样本与帧的对应（实测）

headless 跑出来的前 8 帧（`2026-12-07-pf-5/ether-harness-frames.log`，surface=main）：

| 帧号 | submit (ms) | total (ms) | 本行 `gpu=` | 第 N-1 帧的 submit |
|---:|---:|---:|---:|---:|
| 0 | 90.51 | 125.60 | n/a | — |
| 1 | 28.17 | 56.67 | 88.33 | 90.51 |
| 2 | 79.48 | 93.51 | 27.58 | 28.17 |
| 3 | 28.38 | 36.28 | 78.44 | 79.48 |
| 4 | 28.07 | 36.01 | 27.60 | 28.38 |
| 5 | 28.22 | 36.46 | 27.38 | 28.07 |
| 6 | 28.27 | 36.68 | 27.51 | 28.22 |
| 7 | 29.04 | 37.15 | 27.67 | 28.27 |

第 1 行拿到 88.33 ≈ 第 0 帧的 submit 90.51（而本帧 submit 只有 28.17），第 2 行 27.58 ≈
第 1 帧 28.17，依此类推：**第 N 行写的是第 N-1 帧的 GPU 提交**。原因在
`kanesumi-render/src/util.rs`：`GpuTimer::end()` 先 `self.frame += 1`，再
`readback_slot_for(frame, SLOTS, TIMESTAMP_LAG=2)` 取 `frame-2` 槽 —— 自增后的 `frame-2`
正是上一个已渲染帧；`drain()` 在当帧 `render` 之后调用，于是样本落在下一行。首帧回读未就绪，
写 `n/a`。

口径影响（也写进了摘要的「口径」节）：

- 段内分位数不受影响；段边界最多错开 1 帧（例如 `# drive=nav begin` 前一帧的样本可能落在段首行）。
- 不跨帧平均、不回写历史行：日志是追加写的，回写会与 gallery 的 `# drive=` 标记行抢顺序。
- `TIMESTAMP_LAG` 常量本身是 2（相对自增后的帧号）；报告与摘要统一按「1 个已渲染帧」表述。

### 1.3 headless 的 GPU 数值不代表真机

隔离 sway 用 `WLR_RENDERER=pixman`，wgpu 侧走软件 Vulkan（llvmpipe）但**支持时间戳查询**，
所以本次能出数：滚动 GPU p99 22.48 ms、悬停 115.33 ms、导航 255.88 ms。同一份代码多次
headless 跑，这些数会在十几到几百毫秒间跳（软件光栅 + 共享机器负载）；只证明「字段接通、
汇总能吃」，不能当 t14p 的 GPU 结论 —— 真机判门须在 t14p 会话里重跑。

## 2. 静置段 `idle`

### 2.1 实现

- `kanesumi-gallery/src/env.rs`：`DriveSegment::Idle`（`idle`），可与其他段组合。
- `kanesumi-gallery/src/drive.rs`：
  - 进入段后先等动画落定：连续 `IDLE_SETTLE_SECS=0.5 s` 没有出帧请求（`Tree::needs_frame()`）
    才开始计时；最多等 `IDLE_SETTLE_MAX_SECS=3 s`，到上限也开测并记 `settle_cap=1`（不无限挂闸门）。
  - 计时用单调时钟（`Instant`），不用帧时钟也不 `sleep`：静置期本来就不该出帧。
  - 结束时往 frames 日志追加一行统计标记（`append_marker`）：

    ```
    # drive=idle end frames=0 wall_ms=10000 cpu_ms=20.00 cpu_pct=0.200 busy=0 settle_ms=517 settle_cap=0
    ```

    - `frames=`：frames 日志里 `idle begin` 之后的帧行数（与汇总器同一份事实；读不到写 `n/a`）。
    - `cpu_ms` / `cpu_pct`：线程 `schedstat` 的 run_time 纳秒和 ÷ 墙钟（复核补记改为该口径；
      读不到时退回 `/proc/self/stat` 的 utime+stime，USER_HZ=100）。
    - `busy=`：静置窗口内 `needs_frame()` 为真的 tick 数（>0 = 动画未完全静止，判读要留意）。
- `gate.sh` 缺省段改为 `scroll,hover,nav,popup,idle`；`idle` 用 `--require-segment` 校验
  （目标就是 0 帧，不能用 `--require` 的「必须有帧」）。

### 2.2 实测（headless，2026-12-07）

标记行（`2026-12-07-pf-5/ether-harness-frames.log`）：

```
# drive=idle begin
# drive=idle end frames=0 wall_ms=10000 cpu_ms=20.00 cpu_pct=0.200 busy=0 settle_ms=517 settle_cap=0
```

| 项 | 实测 | 判读 |
|---|---|---|
| 出帧数 | 0（日志行数与驱动自记一致） | ✅ pf-1「0 帧」 |
| 墙钟 | 10000 ms | 10 s 由单调时钟走满，不是 `sleep` |
| 进程 CPU | 20.00 ms / 0.200% | 2 tick（USER_HZ=100 的量化步长） |
| 动画 tick | 0 | 窗口内没有出帧请求，静置前提成立 |
| 落定 | 517 ms（未到 3 s 上限） | 弹层收尾动画在 0.5 s 内静止 |

**同一份代码连跑四次，CPU 读数是 0.300% / 0.100% / 0.100% / 0.200%（1~3 tick）** —— 10 s
窗口的量化步长就是 0.1%，四次都贴着量化底噪；第一次与最后一次判 ❌、中间两次判 ✅。这不是
代码差异，是测量粒度问题，真机必须实测后再定论（见 §5）。

CPU 未能严格 0 的原因不在驱动：harness 的空闲唤醒上限 `IDLE_MAX = 50 ms`
（`kanesumi-harness/src/idle.rs`）让主循环每秒仍醒 20 次，即使没有任何帧。10 s 内 200 次
`step` 的固定开销就是 1~3 tick。pf-1 报告的手工探针（不设驱动）同样测到 0.10%（1 tick），
与本闸门同量级。改 `IDLE_MAX` 会影响 Launcher / 所有应用的唤醒延迟，不在本卡范围。

## 3. 判门模式

### 3.1 用法

```bash
python3 scripts/perf/summarize.py <frames.log> --pacing <pacing.log> --judge pf1 [--headless]
bash scripts/perf/gate.sh <标签> [--headless] --judge
```

- 阈值集中在 `summarize.py` 的 `PF1` 字典一处，注释引用
  `docs/elegance/tasks/pf-1-perf-gate.md` §硬指标。漏帧阈值不写死：取 pacing 实测 hz 换算
  `1000/hz`（本次 headless 60 Hz → 16.67 ms；t14p 120 Hz → 8.33 ms）。
- 判门表 14 行：三场景 ×（CPU p99 / GPU p99 / 漏帧率）+ 悬停 dmg 中位数 + 导航首帧 +
  `layer*` 子表面 + 静置出帧数 + 静置 CPU。
- 退出码：`0` = 没有 ❌（含「部分未量」，表尾写明不作达标结论）；`1` = 任一 ❌；
  `2` = 用法 / 缺段 / 文件错误。
- `--headless`：摘要**首行**是
  `> **headless，不作真机结论**（隔离 sway + 软件光栅；数值仅用于回归与判门管线自检）`；
  判门表照出，❌ 照判。
- `gate.sh --judge` 把 `--judge pf1` 与（headless 时）`--headless` 透传给汇总器；汇总器退出 1
  时闸门仍写完 `summary.md` 与环境节，然后以 1 退出 —— **exit 0 只表示没有 ❌，不表示跑完**。

### 3.2 判门表样例（本次 headless，60 Hz）

| # | 指标 | 目标 | 实测 | 结论 |
|---:|---|---|---|---|
| 1 | 滚动 每帧 CPU p99 | ≤ 4.0 ms | 22.79 ms | ❌ |
| 2 | 悬停 每帧 CPU p99 | ≤ 4.0 ms | 117.12 ms | ❌ |
| 3 | 导航转场 每帧 CPU p99 | ≤ 4.0 ms | 287.68 ms | ❌ |
| 4 | 滚动 GPU p99 | ≤ 4.0 ms | 22.48 ms | ❌ |
| 5 | 悬停 GPU p99 | ≤ 4.0 ms | 115.33 ms | ❌ |
| 6 | 导航转场 GPU p99 | ≤ 4.0 ms | 255.88 ms | ❌ |
| 7 | 滚动 漏帧率 | < 1% | 100.00%（阈值 16.67 ms / 60.0 Hz 实测） | ❌ |
| 8 | 悬停 漏帧率 | < 1% | 100.00%（阈值 16.67 ms / 60.0 Hz 实测） | ❌ |
| 9 | 导航转场 漏帧率 | < 1% | 100.00%（阈值 16.67 ms / 60.0 Hz 实测） | ❌ |
| 10 | 悬停 dmg_pct 中位数 | < 10% | 7.39 % | ✅ |
| 11 | 点侧栏 → 新页首帧 total | ≤ 8.3 ms | 330.60 ms（13 次点选中最大；达标 0/13） | ❌ |
| 12 | CPU 光栅 layer* 子表面 | 0 次 | 0 帧 / 0 个表面（未出现） | ✅ |
| 13 | 静置 10 s 出帧数 | 0 帧 | 0 帧（日志）（驱动自记一致） | ✅ |
| 14 | 静置 10 s CPU | ≤ 0.1% | 0.20 %（量化 1 tick=0.1%） | ❌ |

**判门结果：不通过** — ✅ 3 / ❌ 11 / ⚠️未量 0；退出码 1。

`layer*` 子表面在真 KWin 与 headless sway 上都是 0（pf-2 的成果保持）；导航首帧 330.60 ms
与 pf-real-1206 真机的 36.80 ms 同向（首帧 basic-input 最慢），但 headless 的绝对量级
（软件光栅 submit 20+ ms）不能拿来判真机。

## 4. 验证

以下四条为本卡验收命令，均在 `oc/pf-5` 工作树按原样执行（2026-12-07）：

| # | 命令 | 结果 |
|---:|---|---|
| 1 | `cargo test -p kanesumi-harness -- --test-threads=1` | 331 passed / 0 failed / 1 ignored；集成 1 + 3 + 2 全过；退出 0 |
| 2 | `cargo test -p kanesumi-gallery` | 111 + 18 + 17 + 1 passed / 0 failed；退出 0 |
| 3 | `python3 scripts/perf/summarize.py --self-test` | `self-test: ok`；退出 0 |
| 4 | `bash scripts/perf/gate.sh pf-5 --headless --judge` | 160 帧，判门表 3 ✅ / 11 ❌；退出 1（与表一致，见 §3.2） |

补充自检：

- `cargo clippy -p kanesumi-harness -p kanesumi-gallery --all-targets` 退出 0；改动文件里
  没有新增告警（`env.rs:10` 的 `unused import: crate::catalog` 是改动前就有的）。
- 自测样本覆盖：带 `gpu=` 与 idle 段的日志、`--judge` 达标 / 不达标各一例、
  旧格式（无 `gpu=` / 无 idle 段）兼容一例、`--require` 与 `--require-segment` 的语义差异
  （idle 0 帧只算「段标记存在」）。
- 原始产物：`~/.local/state/kanesumi/perf/2026-12-07-pf-5/`（summary.md、frames、pacing、
  app、compositor 日志同目录）。

## 5. 未完成 / 未验证

- **真机（t14p）没有在本机跑**：本工作树的机器只有 headless（隔离 sway + pixman / llvmpipe）。
  §3.2 的 ❌ 是软件光栅量级（submit 17~25 ms），不能作为 t14p 的判门结论。真机判门须在
  t14p 的 Wayland 会话里跑 `--judge`（不带 `--headless`）。
- **GPU 样本与帧差 1 帧**：本卡没有回写历史行（会与 `# drive=` 标记行抢顺序），只在日志与
  摘要口径里写明。段内分位数不受影响；若以后要严格逐帧对齐，需要把帧行与标记行放进同一个
  有序缓冲，属于改日志写入路径，超出本卡授权（本卡只允许追加字段）。
- **弹层 / 图层的 `gpu=` 恒为 `n/a`**：`popup` 表面有 GPU 路径但多弹层共用一份
  `perf_popup`，`layer*` / `scroller*` 是 CPU 光栅，本卡没有接线。判门只用到主表面三场景，
  不影响 pf-1 表；但 popup 段的 GPU 列仍是「未量」。
- **静置 CPU 的判读不稳定**：同一份代码四次实测 0.300% / 0.100% / 0.100% / 0.200%，量化步长 0.1%，
  阈值 0.1% 会让同一份代码在 ✅ / ❌ 之间翻转。复核时已把读取口径改为线程 schedstat 纳秒和
  （见文末「复核补记」），这组数字保留为 stat 口径的历史实测。
- `--judge` 目前只实现 `pf1`（`argparse choices`）；其它表未定义。
- `gate.sh` 的 `--duration` 只影响 scroll 段；idle 固定 10 s（pf-1 指标要求），没有做可调。

## 6. 范围外发现

- **本仓 `cargo fmt --all --check` 本来就不干净**（`kanesumi-a11y` 等有大量存量差异）。
  为不扩大审阅面，本次没有跑全仓 `cargo fmt`；改动文件也保持周边风格、未整文件重排。
- **harness 空闲唤醒上限 50 ms**（`kanesumi-harness/src/idle.rs` 的 `IDLE_MAX`）给静置 CPU
  设了一个 0.1~0.3% 的地板：即使 0 帧，主循环也每秒醒 20 次。改它会影响 Launcher / 所有应用
  的唤醒延迟，不在本卡范围，但它是「静置 CPU 不能严格 0」的直接原因。
- `kanesumi-gallery/src/env.rs` 的 `unused import: crate::catalog` 是存量告警（本次只加
  `Idle` 段，没有动 import）。

## 7. 需要你做的

1. **真机判门**：在 t14p 的 Plasma Wayland 会话里跑
   `bash scripts/perf/gate.sh real-1207 --judge`（不加 `--headless`），把 summary 的判门表
   贴回 `docs/elegance/reports/`；GPU 行若仍是 `n/a`，先看 frames 首行 `gpu=ts` 是否成立。
2. **定静置 CPU 口径**：pf-1 目标写「0%」，实测在 0.1~0.3% 之间跳。建议在 pf-1 表上补一句
   「≤ 1 tick（0.1%/10 s）算达标」，或接受 0.3% 的地板；两种都要改 `PF1["idle_cpu_pct"]`
   一处 —— 这是你的决定，我没有替你改。
3. 审阅合入。本分支只提交、未推送（工人规则）。

## 复核补记（调度者，2026-12-07 合入前）

静置 CPU 的原口径是 `/proc/self/stat` 的 utime+stime（USER_HZ=100），10 s 窗口里 1 tick 就是
0.1%，同一份代码能在 0.1~0.3% 之间翻转 —— 判门不能建在量化步长上。合入前改为读
`/proc/self/task/*/schedstat` 的 `run_time` 纳秒和（线程级精确计数，各线程相加即进程总量），
schedstat 不可读时退回原 stat 口径；汇总器只是读 `cpu_pct=`，不需要改判门代码。
`PF1["idle_cpu_pct"]` 仍为 0.1%，是否再放宽由用户裁（§7-2）。
