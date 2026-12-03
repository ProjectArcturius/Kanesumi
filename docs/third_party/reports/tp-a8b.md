# tp-a8b：发布前整套实机门复跑（2026-12-03）

> 基于 `main` `47054e8`（tp-g2b 已合入），独立检出 `/home/rain/kt/l3c`，分支 `tp/a8b`。
> 机器 Arch Linux x86_64，rustc 1.95.0，sway 1.12 / weston 15.0.1 / KWin 6.8.3 / GNOME Shell 51.2。
> 本机有在用的 Plasma Wayland 会话，**全程未碰**：合成器一律无头，应用进程 `env -i`，
> 未用 ydotool，未接管 DRM / seat。产物目录（`<OUT>`）：
> `~/.local/state/kanesumi-live/a8b-20261203/`（持久路径）。

## 1. 结论

**a7 门结构上通过（退出码 0）；a8 的 3 条旧 ❌ 全部转 ✅；同时出现 2 条新 ❌，其中 1 条可稳定复现（DnD 协议错误），1 条随负载 / 运行上下文抖动。帧耗时本次不可与 12-02 比，原因见 §4。**

1. `cross_de_gate.sh` + `cross_de_gate.py` 退出码均 0：4 个合成器 × 5 个案例全 `ok`，18 张截图，
   4 条已声明跳过（3 家「悬停关闭键」+ mutter 无截图通道），阈值项照旧 `skipped: Ether 基线未测`。
2. `run_all.sh` 退出码 1：**7 项 ✅ / 4 项 ⚠️ / 2 项 ❌**（12-02 为 6 ✅ / 4 ⚠️ / 3 ❌；
   旧报告 §1 写 7/3/3，与它自己的 `results.tsv` 不符，本文一律以 `results.tsv` 为准）。
3. 旧 ❌ 三条全修好并在本机复验：`a2-resize`（960×600 → 1020×640）、`a2-resize-after-drag`
   （→ 1020×640）、`b1-primary-second-write`（读回 `GTK外部文本AQ`）。
4. 新 ❌ 两条：
   - `b2-gallery-to-gtk`：sway 下 Gallery 作出拖放源时 `wl_data_source` 报
     `Protocol error 0`（`invalid_action_mask`），4/4 次复现；日志见 §6.1。
   - `b1-primary-into-gallery`：外部 GTK 主选区没能在脚本窗口内接管，5 败 / 2 过；
     同样的产品动作在隔离复现里能通过，判为测试时序 / 环境相关，见 §6.2。
5. 按任务书：两条新 ❌ **未修**；本次只写证据。无头结果全部是「在 sway / weston / KWin / mutter
   无头模式下」，不含真会话结论。

## 2. 构建

```text
commit 47054e8e40ea8887550e1665609a8760a0aa3bb8
$ export CARGO_TARGET_DIR=/home/rain/kt/target-l3c
$ cargo build --release -p kanesumi-gallery
   Finished `release` profile [optimized] target(s) in 1m 36s
$ ls -la /home/rain/kt/target-l3c/release/kanesumi-gallery
   22169976 字节，2026-12-03 20:33
```

构建告警是既有的（`kanesumi-harness` 的 `layer_shell` / `appmenu` 未读、`kanesumi-platform`
2 条），本次未新增。`scripts/` 本次**未改**；分支里用的是 `main` 已合入的脚本版本
（12-02 之后有 `11f6ede` 标题栏坐标、`ff67789` sway/weston 私有会话总线、`c31a4ad` 整窗内按下点
三次改动），对照 a2 项时以这三条为前提。

## 3. 验收命令与结果

```text
export CARGO_TARGET_DIR=/home/rain/kt/target-l3c
bash scripts/cross_de_gate.sh ~/.local/state/kanesumi-live/a8b-20261203/a7
python3 scripts/cross_de_gate.py ~/.local/state/kanesumi-live/a8b-20261203/a7
bash scripts/field/run_all.sh ~/.local/state/kanesumi-live/a8b-20261203/a8
```

| 命令 | 退出码 | 汇总行 / 产物 |
|---|---|---|
| `bash scripts/cross_de_gate.sh <OUT>/a7` | **0** | `[gate] 完成；判门：python3 scripts/cross_de_gate.py …`；20 个案例目录（4×5） |
| `python3 scripts/cross_de_gate.py <OUT>/a7` | **0** | `[1] sway/weston/kwin/mutter 各 ok（5 个案例）`；`[4] ✓ 通过（含上面逐条列出的已声明跳过项）` |
| `bash scripts/field/run_all.sh <OUT>/a8` | **1** | `❌ 2 项 / ⚠️ 4 项；产物目录 …/a8`；13 条判据 |

判门器原样输出存 `<OUT>/a7-report.log`，门进程输出存 `<OUT>/a7-console.log`，
`run_all` 输出存 `<OUT>/a8-console.log`；完整清单 `<OUT>/a7/manifest.jsonl`、
`<OUT>/a8/results.tsv`。

## 4. a7 对照 12-02

| 项 | 12-02（`tp-a7.md`） | 本次 | 判定 |
|---|---|---|---|
| 合成器案例 | sway / weston / kwin / mutter 各 ok(5) | 同左，4 家全 ok(5) | ✅ 不变 |
| 剧本截图 | 18 张（3 家 × 6 步） | 18 张，PNG 头与尺寸均有效 | ✅ 不变 |
| `05-hover-close` | 3 家声明 skipped，逐条原因 | 同左，原因一字不差 | ✅ 不变（已知缺口） |
| mutter 截图 | 整例 unavailable（`ScreenshotArea` 拒绝非 shell） | 同左 | ✅ 不变（已知缺口） |
| 阈值 | `skipped —— Ether 基线未测` | 同左 | ✅ 不变 |
| 判门结论 | `pass=true`、`failures=[]` | `exit 0`、`✓ 通过` | ✅ 不变 |

**帧耗时不可比（⚠️）**：本次 16 条 perf 全部有 `surface=main` 行、退出码 0，但数字整体是
12-02 的 2–5 倍，且**同一份应用代码在四家合成器上同步变慢**。抓到的环境原因：

- `powerprofilesctl get` → `power-saver`（`scaling_governor=powersave`，采样时 CPU 约 26% 标称频率）；
- 本轮 a7 与另一会话的 `cargo publish --dry-run` 构建重叠（`uptime` 5 分钟负载 4.14）。

| 合成器 | 渲染 | 倍率 | 12-02 frame p95 | 本次 frame p95 | 倍数 |
|---|---|---|---|---|---|
| kwin | CPU | 1× | 9.58 | 19.27 | 2.01× |
| kwin | CPU | 2× | 9.49 | 22.97 | 2.42× |
| kwin | GPU | 1× | 1.12 | 5.39 | 4.81× |
| kwin | GPU | 2× | 1.15 | 5.31 | 4.62× |
| mutter | CPU | 1× | 8.63 | 28.61 | 3.32× |
| mutter | CPU | 2× | 10.53 | 28.04 | 2.66× |
| mutter | GPU | 1× | 1.48 | 3.99 | 2.70× |
| mutter | GPU | 2× | 1.41 | 3.99 | 2.83× |
| sway | CPU | 1× | 10.08 | 32.77 | 3.25× |
| sway | CPU | 2× | 23.86 | 57.29 | 2.40× |
| sway | GPU | 1× | 5.79 | 25.96 | 4.48× |
| sway | GPU | 2× | 13.75 | 68.80 | 5.00× |
| weston | CPU | 1× | 9.78 | 34.27 | 3.50× |
| weston | CPU | 2× | 24.82 | 81.76 | 3.29× |
| weston | GPU | 1× | 1.22 | 2.08 | 1.70× |
| weston | GPU | 2× | 2.02 | 15.39 | 7.62× |

结论：**这次不能据此判性能回归**。12-02 跑时的电源档位没有记录，本轮也没有在
`performance` 档复测（改电源档会动用户当前会话的设置，本书未擅自改）。发布前若要性能门，
应在同机 `performance` 档、无并行构建时重跑一次 a7，数字才有比对意义；本次只交「能跑、有数、
判门结构通过」。

诊断性复跑（非验收命令）：`<OUT>/a7-perf-rerun/`（`--no-shots`）在负载降到 1 分钟 0.44 后重跑，
kwin/mutter/weston 仍为 12-02 的 2–5 倍（weston GPU 1× 2.33 ms 最接近旧值 1.22 ms），
没有回到基线；sway 四例因**目录名过长**触发 sway IPC socket 路径上限（`Socket path won't fit
into ipc_sockaddr->sun_path`）后段错误，属我给的临时目录名太长，不在验收路径上（验收用的
`<OUT>/a7` 长度正常，sway 正常）。这提示脚本对 `OUT` 路径长度敏感，可留给 L3 决定是否加护栏。

## 5. a8 对照 12-02

### 5.1 原 ❌ → 现

| 项 | 12-02 | 本次 | 判定 |
|---|---|---|---|
| `a2-resize`（sway） | 960×600 → 1018×611（+58/+11） | 960×600 → 1020×640（+60/+40） | ✅ 修复确认（tp-a2c） |
| `a2-resize-after-drag`（sway） | 960×600 → 393×29 坍缩 | 960×600 → 1020×640 | ✅ 修复确认（tp-a2c） |
| `b1-primary-second-write`（sway） | `clip=[GTK外部文本AQ] primary=[]` | `primary=GTK外部文本AQ` | ✅ 修复确认（tp-b1b） |

### 5.2 原 ✅ → 现

| 项 | 12-02 | 本次 | 判定 |
|---|---|---|---|
| `a2-drag`（sway） | ✅ (70,40)→(190,120) | ✅ 同值 | ✅ 保持 |
| `b1-gtk-to-system` | ✅ | ✅ | ✅ 保持 |
| `b1-primary-out` | ✅ `Kanesumi` | ✅ `Kanesumi` | ✅ 保持 |
| `b1-paste-into-gallery` | ✅ `GTK外部文本AQ` | ✅ 同值 | ✅ 保持 |
| `b1-primary-into-gallery` | ✅ `GTK外部文本外部主选区BAQ` | **❌ 抖动，见 §6.2** | ❌ 新问题 |
| `b2-gallery-to-gtk` | ✅ `DROP\|str\|Kanesumi` | **❌ 稳定失败，见 §6.1** | ❌ 新问题 |

### 5.3 原 ⚠️ → 现（无变化）

| 项 | 本次 | 说明 |
|---|---|---|
| `a2-drag`（kwin） | ⚠️ 截图差异 0.2854 | KWin `--virtual` 无窗口几何通道，只能看截图 |
| `a2-csd`（weston） | ⚠️ 自绘外框截图在 | XTEST 到不了 weston x11 后端，拖动 / 缩放留 MANUAL |
| `a2-csd`（mutter） | ⚠️ 应用稳定不崩 | mutter 无头无截图通道（`tp-a7` §3.4） |
| `b2-gtk-to-gallery` | ⚠️ 画面差异 0.0149 | 状态行文字需人眼，截图 `cases/b2/shots/02-gallery-window.png` |

### 5.4 `b1-primary-second-write` 单独结论

**已修好，本次 7 次运行（含全量 2 次、`--only b1` 5 次）每次都读回 `GTK外部文本AQ`。**
证据：`<OUT>/a8/results.tsv`、`<OUT>/a8-idle/results.tsv`、`<OUT>/a8-rerun-b1*/results.tsv` 的同名行；
对应修复 `4bf60b8`（`SelectionSource` 按 source id 匹配取消）与 `dce19c9`（同分支守卫改写）。
STATE 12-03 §四「合入后还没复跑确认」这一条可以收口。

## 6. 新 ❌ 清单（均未修，交调度者开修复书）

### 6.1 `b2-gallery-to-gtk`：Gallery 作拖放源时 `wl_data_source` 协议错误（稳定复现）

- **现象**：GTK4 → Gallery 方向正常（⚠️ 画面差异 0.0149）；Gallery → GTK4 方向 GTK 目标
  收不到任何 `DROP`，`probe-events.log` 只有第一步的 `DRAG-START|text/uri-list|…`。
- **复现**（4/4 失败）：

```text
export CARGO_TARGET_DIR=/home/rain/kt/target-l3c
bash scripts/field/run_all.sh ~/.local/state/kanesumi-live/a8b-20261203/a8-rerun-b2-idle1 --only b2
# 退出码 1；b2-gallery-to-gtk fail
```

- **证据**：
  - `cases/b2/app.log` 里紧跟拖出动作出现 **8356–8530 行** `Protocol error 0 on object wl_data_source@51`
    （`wayland.xml` 里 `wl_data_source` 的 error 0 = `invalid_action_mask`）；
  - `cases/b2/shots/03-gallery-to-gtk.png` 只有 11 KB（同目录其它帧 42–53 KB），与协议错误后
    连接被合成器断开、画面停更一致；
  - 日志路径：`<OUT>/a8/cases/b2/`、`<OUT>/a8-rerun-b2-idle{1,2}/cases/b2/`、
    `<OUT>/a8-idle/cases/b2/`。
- **可能涉及的提交**：`b9ff143`（tp-b2b：Gallery 拖出动作从 `COPY` 改为 `COPY | ASK`，
  `kanesumi-gallery/src/app.rs:2983`）与 `2bf7dcf`（tp-b2b：`start_drag` 把该掩码交给 SCTK
  `create_drag_and_drop_source`，`kanesumi-harness/src/platform.rs`）。12-02 出报告时 tp-b2b
  尚未合入（提交时间 22:15，晚于当次实跑），与「原 ✅ → 现 ❌」的时间线吻合。
- **边界**：只在 sway 1.12 无头下复现；KWin / weston / mutter 的拖出未测，不能据此说别家也坏。

### 6.2 `b1-primary-into-gallery`：外部主选区接管抖动（非稳定复现）

- **现象**：`wl-paste --primary` 在脚本 5 次轮询窗口内仍是 Gallery 自己的 `GTK外部文本AQ`，
  随后中键粘贴把旧文本又插了一遍（`GTK外部文本GTK外部文本AQAQ`）；GTK 侧却已打印
  `SET|primary|ok|外部主选区B`。
- **复现**（同一命令，成败混合；本次 2 过 / 5 败）：

```text
export CARGO_TARGET_DIR=/home/rain/kt/target-l3c
bash scripts/field/run_all.sh ~/.local/state/kanesumi-live/a8b-20261203/a8-rerun-b1-idle --only b1
```

- **证据**：
  - `<OUT>/a8-debug-b1/cases/b1/app.log`（`WAYLAND_DEBUG=1`）：26.3 / 27.7 / 28.99 s 三次
    `zwp_primary_selection_source_v1#45.send(…)` 说明 `wl-paste` 读到的仍是 Gallery 的源；
    29.9 s Gallery 才收到 offer 并 `receive`；34.09 s 是脚本自己的 `ctrl+a` 重写主选区。
  - `<OUT>/a8-rerun-b1-idle{1,2}/results.tsv` 同项为 ✅；`a8`、`a8-idle`、`a8-rerun-b1`、
    `a8-debug-b1`、`a8-rerun-b1-idle3` 为 ❌。
  - 隔离复现（诊断脚本 `/tmp/opencode/a8b/diag_primary.sh`，不入仓）：Gallery 先持有主选区 →
    GTK 写入 → `wl-paste --primary` 立刻读到 `外部主选区X`，中键粘贴也正确；
    两个探针窗同位置的情形同样通过。
- **可能涉及的提交**：主选区源生命周期只有 `4bf60b8`（tp-b1b）与 `dce19c9` 动过；
  机制上「Gallery 的源现在能存活」会让外部接管更晚可见，但隔离复现又通过，**不能据此定性为产品回归**。
  交给调度者：要么给 `run_all.sh` 的 b1 步加「探针 `SET|primary|ok` 后再轮询」的稳定判据，
  要么在低负载 + `performance` 档复跑确认。
- **已修（同日，调度者直接改门）**：根因是探针 `SET|primary|ok` 为本地假象——`cb.set()` 在没有
  有效 serial 时失败，`is_local()` 仍为 true，探针据此停止重试；合成器其实还没换主。改两处：
  `gtk_probe.py` 在 primary-set 成功后仍补 3 次 set（等门里注入的点击补上 serial），
  `run_all.sh` 先等 `SET|primary|ok` 再轮询并放宽到 10×1 s。复跑 4/4 全过
  （`~/.local/state/kanesumi/tp-b1c-test{2,3,4,5}`），读回 `GTK外部文本AQ外部主选区B`。
  产品代码未改，判为**门的时序缺陷**，不是回归。
- **边界**：仅 sway 无头；GNOME / KDE 真会话未测。

## 7. 截图清单

`<OUT> = ~/.local/state/kanesumi-live/a8b-20261203`

a7 门（18 张，`python3 scripts/cross_de_gate.py` 已逐张校验 PNG 头与 >2 KiB）：

```text
a7/cases/sway-gpu-1x-shots/shots/{01-first-screen,02-theme-light,03-theme-dark,04-dropdown,06-maximized,07-resize-800x600}.png
a7/cases/weston-gpu-1x-shots/shots/{同上 6 张}.png
a7/cases/kwin-gpu-1x-shots/shots/{同上 6 张}.png
# a7/cases/mutter-gpu-1x-shots/ 无 PNG：整例 unavailable（无无头截图通道）
```

a8 实机补验（12 张）：

```text
a8/cases/a2-sway/shots/{01-before-drag,02-after-drag,03-after-resize,04-resize-after-drag}.png
a8/cases/a2-kwin/shots/{01-before-drag,02-after-drag}.png
a8/cases/a2-weston/shots/01-csd-weston.png
a8/cases/b1/shots/b1-paste-into-gallery.png
a8/cases/b2/shots/{01-before,02-gtk-to-gallery,02-gallery-window,03-gallery-to-gtk}.png
```

同批复跑目录 `a8-idle/`、`a8-rerun-b2-idle{1,2}/` 有同名文件，作为稳定性证据，不另列。

## 8. 已知缺口（照旧 skip）

| 缺口 | 本次处理 | 原因 |
|---|---|---|
| mutter 截图通道 | 整例 skip，判门器打印原因 | `gnome-shell --headless` 的 `ScreenshotArea` 拒绝非 shell 调用者；裸 mutter 无接口；portal 要授权弹窗（`tp-a7` §3.4） |
| Qt Gallery 可执行文件 | 未跑，标 skip | 本机只装了 `qt6-examples 6.12.1` 的源码 / 文档，没有预编译 Gallery 可执行文件；本门不装包、不编示例（`tp-e1` 同款缺口） |

## 9. 四态

- ✅ **实测通过**：a7 四合成器案例与 18 张截图、判门退出码 0；sway 拖动（+120/+80）；
  右下角缩放与拖动后缩放（+60/+40，tp-a2c 修复确认）；主选区第二次写入（tp-b1b 修复确认）；
  剪贴板双向、主选区首次写出、GTK4 → Gallery 粘贴；KWin 无头拖动有位移（⚠️ 无几何数字）；
  weston 客户端自绘外框；mutter 无头下应用不崩。
- ⚠️ **只证到一半**：KWin 无几何通道；weston / mutter 的拖动缩放留 MANUAL；b2 的 uri-list 方向靠
  截图 + 人眼；a7 帧耗时本次受 `power-saver` 与并行构建影响，**不可与 12-02 比**。
- ❌ **没做 / 新发现**：`b2-gallery-to-gtk`（稳定复现，§6.1）；`b1-primary-into-gallery`（抖动，§6.2）；
  Ether 基线；悬停关闭键；真会话 GNOME / KDE 项（等用户跑 `MANUAL.md`）；Qt Gallery 对照。
- 🚫 **已知不做**：不接管在用 Plasma 会话；不装系统包；不用 ydotool；不改电源档位。

## 10. 文件

| 文件 | 性质 |
|---|---|
| `docs/third_party/reports/tp-a8b.md` | 本文（新增） |

`scripts/` 与产品代码**未改**。诊断脚本 `diag_primary*.sh`、`run_all_debug.sh` 都在
`/tmp/opencode/a8b/`（不入仓）；验收与诊断产物都在 `~/.local/state/kanesumi-live/a8b-20261203/`。
`<OUT>/build.log` 是 release 构建输出，`<OUT>/a7-report.log` 是判门器原文。

## 11. 最终代码上的全量复跑（2026-12-03 夜，`55ce556` + b1 门修复）

b1 门时序（`9676ce1`）与 b2 拖出协议（`55ce556`）修完后，在最终代码上用同一 release 二进制
（`/home/rain/kt/target-final/release/kanesumi-gallery`）重跑全套：

```text
bash scripts/field/run_all.sh ~/.local/state/kanesumi-live/a8-final --app /home/rain/kt/target-final/release/kanesumi-gallery
→ ❌ 0 项 / ⚠️ 4 项
```

- **9 ✅ / 4 ⚠️ / 0 ❌**：两条新 ❌ 全部消除；`b1-primary-into-gallery` 读回
  `GTK外部文本外部主选区BAQ`，`b2-gallery-to-gtk` 收到 `DROP|str|Kanesumi`。
- 4 条 ⚠️ 全是既有的无头通道限制，不是产品问题：KWin 无窗口几何通道、weston CSD 无法自动注入、
  mutter 无截图通道、`b2-gtk-to-gallery` 只能靠画面差异 + 人眼看状态行。
- 调度者已看 `a8-final/cases/b2/shots/02-gallery-window.png`：状态行显示
  `拖入 text/uri-list [COPY]: file:///tmp/kanesumi-field.txt`，GTK → Gallery 拖入成立。
- 帧耗时仍未按 release 口径比较（采样时 `power-saver`）；功能门结论不受影响。
