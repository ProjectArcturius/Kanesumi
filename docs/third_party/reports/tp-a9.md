# tp-a9：harness 采纳整数输出倍率（2026-12-03）

> 分支 `tp/a9`，自 `origin/main` `2241d96` 拉出。机器 Arch Linux x86_64（rustc 1.95.0 / sway 1.12 /
> wlroots headless，`WLR_BACKENDS=headless`、`WLR_RENDERER=pixman`），独立检出 `/home/rain/kt/l1a`、
> 独立 target `/home/rain/kt/target-l1a`。本机在用的 Plasma 会话全程未碰：合成器与应用都 `env -i`，
> 各有自己的 `HOME` / `XDG_RUNTIME_DIR` / `WAYLAND_DISPLAY`，不向在用的 socket 注入任何输入。
> 产物在 `~/.local/state/kanesumi/tp-a9/`。

## 1. 结论

**无头 sway `scale 2` 在当前 main 上已经是真 2×，c4 §8 记的「仍按 1× 光栅」在 a2c 合入后不复现。**
协议层证据：同一会话里客户端在收到 `wp_fractional_scale_v1.preferred_scale(240)` 后提交
`wl_shm` 缓冲 2000×1520、`set_buffer_scale(1)`、`viewport.set_destination(1000,760)`，随后每帧都
attach 2000×1520 的缓冲（§3.2 原样日志）。像素层证据：2× 整屏的 2×2 块同色率 0.967，GTK/Qt 同机
同合成器的真 2× 基线是 0.976/0.976，而 c4 当时的 1× 放大样本是 **1.000**（§3.3）。

c4 误判的来源是 harness 的首帧诊断行：它只在首帧输出一次，而启动时倍率事件尚未到达，于是永远写
`scale 1`、`buffer 物理 960x600`；热切换后也不更新。本卡因此只做两件事，**不改倍率与光栅路径的
语义**（光栅路径在 main 上已经正确）：

1. 诊断行在倍率变化 / 首次 configure 后追加重发，让热切换后的 `buffer 物理` 可直接从日志读。
2. 把倍率来源抽成纯函数 `select_scale`：分数倍率优先，整数通告（`preferred_buffer_scale` 或
   sctk 由 `wl_output.scale` + `enter` 合成的同一通道）为退路；原代码在 `viewport.is_none()` 时才
   采纳整数通道，等于拿到 viewporter 后整条整数退路被关掉。

## 2. 验收命令与结果

| 命令（原样，前缀 `CARGO_TARGET_DIR=/home/rain/kt/target-l1a`） | 退出码 | 汇总行 |
|---|---|---|
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 0 | `test result: ok. 293 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out` |
| `cargo clippy -p kanesumi-harness --all-targets` | 0 | 64 条 `warning` 行，全部为既有告警；改动文件与改动行零告警 |
| `bash ~/.local/state/kanesumi/tp-a9/run-probe.sh 1 final1` | 0 | 960×600 整屏 + 日志 |
| `bash ~/.local/state/kanesumi/tp-a9/run-probe.sh 2 final2` | 0 | 1920×1200 整屏 + 日志 |
| `bash ~/.local/state/kanesumi/tp-a9/run-probe.sh 1.5 final1.5` | 0 | 1440×900 整屏 + 日志 |
| `HOT_TAG=hotfull bash ~/.local/state/kanesumi/tp-a9/run-hot.sh`（同一会话 1→2→1.5→1，全屏） | 0 | 四张整屏 + 四行倍率日志 |
| `HOT_TAG=hotwin HOT_FULLSCREEN=0 bash ~/.local/state/kanesumi/tp-a9/run-hot.sh`（窗口模式） | 0 | 四张整屏 + 四行倍率日志 |

ignored 的一条是既有的 `client_chrome::tests::chrome_snapshots`。新增单测三条：

- `integer_scale_from_either_output_or_surface_is_adopted`：只有 `wl_output.scale` / 有
  `preferred_buffer_scale` 两条整数来源都能单独生效。
- `fractional_scale_beats_integer_announcement`：1.5 压过整数 2；全无来源返回 `None`（维持现值）；
  0 / NaN / 负数不参与。
- `scale_source_follows_hot_switch_sequence`：1 → 2 → 1.5 → 1 的序列每步选到新值。

没有新增公共项，`cargo test -p kanesumi-element --test api_surface` 未跑（无 API 变化）。

## 3. 证据

### 3.1 复现口径

三档都用同一份固定逻辑尺寸（960×600）：`output HEADLESS-1 resolution <960×scale>x<600×scale>` +
`scale <s>`，应用 `env -i`、`KANESUMI_RENDERER=cpu`、`RUST_LOG=info`，`grim -o HEADLESS-1` 抓整屏。
1.5× 时物理 1440×900、逻辑 960×600。

### 3.2 协议层：main 上就已经是真 2×

修复前（分支起点 `2241d96`，`WAYLAND_DEBUG=1`，scale 2）：

```text
[07:03:15.145782] wp_fractional_scale_v1#17.preferred_scale(240)
[07:03:15.145799] wl_surface#9.preferred_buffer_scale(2)
[07:03:15.470704]  -> wl_shm#27.create_pool(new id wl_shm_pool#35, fd 12, 24320000)
[07:03:15.470722]  -> wl_shm_pool#35.create_buffer(new id wl_buffer#36, 0, 2000, 1520, 8000, 0)
[07:03:15.536745]  -> wl_surface#9.attach(wl_buffer#36, 0, 0)
[07:03:15.536765]  -> wl_surface#9.damage_buffer(0, 0, 2000, 1520)
```

同一次运行的首帧诊断行仍是 `scale 1，buffer 物理 960x600`（倍率事件在首帧之后才到），这正是 c4
据此下结论的那一行。

### 3.3 像素层：2×2 块同色率（c4 `analyze.py` → `scale_probe` 同一算法）

| 样本 | 尺寸 | `uniform_2x2_blocks` |
|---|---|---|
| c4 的 `kanesumi-screen-2x.png`（a2c 之前，1× 被合成器放大） | 2000×1520 | **1.000000** |
| 本卡复现：main `2241d96`，scale 2 | 2000×1520 | 0.973747（标题带 0.8581） |
| 本卡修复后：scale 2 | 1920×1200 | 0.967052（标题带 0.9095） |
| GTK 4.24.2，同机同合成器 scale 2（c4 基线） | 2000×1520 | 0.975637 |
| Qt 6.12.1，同机同合成器 scale 2（c4 基线） | 2000×1520 | 0.975537 |

1.0 是「每个 2×2 块内四像素逐字节相同」＝整幅放大；0.96–0.98 是原生 2× 的字形边缘。Kanesumi 与
GTK/Qt 同量级。scale 1 的样本是 0.929（同算法只作对照，倍率 1 时该指标无判据意义）。

### 3.4 修复后的日志（原样）

三档 fresh（`gallery-final1.log` / `gallery-final2.log` / `gallery-final1.5.log`）：

```text
# gallery-final1.log
[2026-12-03T07:22:22Z INFO  kanesumi_harness::platform] harness 主表面：逻辑 960x600，scale 1，buffer 物理 960x600
# gallery-final2.log
[2026-12-03T07:22:26Z INFO  kanesumi_harness::platform] harness 主表面：逻辑 960x600，scale 1，buffer 物理 960x600
[2026-12-03T07:22:27Z INFO  kanesumi_harness::platform] harness 主表面：逻辑 960x600，scale 2，buffer 物理 1920x1200
# gallery-final1.5.log
[2026-12-03T07:22:31Z INFO  kanesumi_harness::platform] harness 主表面：逻辑 960x600，scale 1，buffer 物理 960x600
[2026-12-03T07:22:32Z INFO  kanesumi_harness::platform] harness 主表面：逻辑 960x600，scale 1.5，buffer 物理 1440x900
```

热切换 1 → 2 → 1.5 → 1，全屏（`gallery-hotfull.log`；全屏时逻辑尺寸随输出逻辑尺寸变，物理缓冲跟
倍率走）：

```text
[2026-12-03T07:26:56Z INFO  kanesumi_harness::platform] harness 主表面：逻辑 960x600，scale 1，buffer 物理 960x600
[2026-12-03T07:26:59Z INFO  kanesumi_harness::platform] harness 主表面：逻辑 1000x760，scale 2，buffer 物理 2000x1520
[2026-12-03T07:27:02Z INFO  kanesumi_harness::platform] harness 主表面：逻辑 1333x1013，scale 1.5，buffer 物理 2000x1520
[2026-12-03T07:27:05Z INFO  kanesumi_harness::platform] harness 主表面：逻辑 2000x1520，scale 1，buffer 物理 2000x1520
```

同一序列的窗口模式（`gallery-hotwin.log`）下窗口近似铺满输出，逻辑尺寸随倍率变化、物理尺寸按
「逻辑 × 倍率」重算，每一步都重新分配缓冲（`gallery-hotwin.log` 的 `wl_shm_pool.create_buffer`）：

```text
[2026-12-03T07:27:09Z INFO  kanesumi_harness::platform] harness 主表面：逻辑 960x600，scale 1，buffer 物理 960x600
[2026-12-03T07:27:12Z INFO  kanesumi_harness::platform] harness 主表面：逻辑 1000x725，scale 2，buffer 物理 2000x1450
[2026-12-03T07:27:14Z INFO  kanesumi_harness::platform] harness 主表面：逻辑 1333x978，scale 1.5，buffer 物理 2000x1467
[2026-12-03T07:27:17Z INFO  kanesumi_harness::platform] harness 主表面：逻辑 2000x1485，scale 1，buffer 物理 2000x1485
```

对应的 `wl_shm_pool.create_buffer` 尺寸：`2000x1485 (起始) → 2000x1450 (2) → 2000x1467 (1.5) → 2000x1485 (回到 1)`。
起始的 2000×1485 来自首帧之后的首次 configure（倍率未变，诊断行按设计不重发）。

`2000×1467` 是 1.5× 的物理高度（1333×978 逻辑 × 1.5 = 1999.5×1467）；回到 1× 后重新分配回
2000×1485，没有沿用 1.5× 的缓冲。

## 4. 改动

| 文件 | 改动 |
|---|---|
| `kanesumi-harness/src/platform.rs` | `fractional_hint` / `buffer_hint` 记录两条倍率通道；`select_scale` 纯函数定优先级；`scale_factor_changed` 去掉 `viewport.is_none()` 门；诊断行在倍率变化 / 首次 configure 后重发；三条单测 |
| `docs/third_party/reports/tp-a9.md` | 本报告 |

新增公共项：无。CSD 子表面、文字光栅、`scripts/`、`API_SURFACE`、`STATE` / `ROADMAP` / `BRANCHES`
均未动。

## 5. 截图（均亲自看过）

- `~/.local/state/kanesumi/tp-a9/screen-final1.png`（960×600，scale 1）
- `~/.local/state/kanesumi/tp-a9/screen-final2.png`（1920×1200，scale 2）
- `~/.local/state/kanesumi/tp-a9/screen-final1.5.png`（1440×900，scale 1.5）
- `~/.local/state/kanesumi/tp-a9/screen-hotfull-{1a,2,1_5,1b}.png`（全屏热切换）
- `~/.local/state/kanesumi/tp-a9/screen-hotwin-{1a,2,1_5,1b}.png`（窗口模式热切换）
- 修复前基线：`screen-baseline1x.png`、`screen-baseline2x.png`（`2241d96` 原样）
- 日志：`gallery-final1.log`、`gallery-final2.log`、`gallery-final1.5.log`、`gallery-hotfull.log`、
  `gallery-hotwin.log`、`sway-*.log`；复现脚本 `run-probe.sh`、`run-hot.sh`

看图结论：2× 文字边缘是设备像素级抗锯齿（4× 最近邻放大可见 1 px 台阶），与 1× 截图放大后的 2 px
块状台阶不同；1.5× 无放大发糊或错位；三档布局一致。两档全屏图右缘有 1–2 px 内容被窗口外框裁去
（CSD 范围，与倍率无关）。

## 6. 四态

- ✅ **实测通过**：main 上 scale 2 的协议缓冲与像素同色率均为真 2×；修复后 1 / 2 / 1.5 三档整屏
  截图与日志；热切换 1→2→1.5→1 每一步重新分配缓冲、日志倍率跟随；293 条单测全过。
- ⚠️ **只编译 / 只有纯函数**：只有 `wl_output.scale`（无 `preferred_buffer_scale`、无分数协议）的
  老合成器现实路径没实跑（本机只跑了 sway，未找到只发该事件的合成器）；该来源由单测覆盖。
  1.25 / 1.75 未截图。
- ❌ **没做**：GTK/Qt 同会话对拍本轮未重跑（引用 c4 的同机 2× 基线）；mutter / KWin 真机；
  GPU 渲染路径（本轮固定 `KANESUMI_RENDERER=cpu`）。
- 🚫 **范围外发现**：窗口模式热切换回到 1× 后，CSD 标题栏区域与初始 1× 截图有差异（diff 只在
  顶部 34 px，主表面内容 y≥40 逐字节相同；全屏模式整幅逐字节相同）；属 tp-a2b / tp-a2d 的
  子表面范围，本卡按任务书不动。
