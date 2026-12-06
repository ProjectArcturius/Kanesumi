# pf-1 性能闸门与 headless 基线（2026-12-06）

分支 `oc/pf-1`，上位 `docs/elegance/reports/perf-1206.md`。与 pf-2 并行。
用户裁定 2026-12-06：一律按 release 量，debug 不作任何性能结论；本卡只建闸门与基线，
不要求达标。

## 一、结论

1. **驱动修好了**：`KANESUMI_GALLERY_DRIVE` 支持 `scroll,hover,nav,popup` 逗号组合。
   驱动按 `tick` 帧时钟推进，空闲时用 `next_wake_hint` 唤醒；四段跑完 + 1.5 s 进程
   自行退出 0。12-06 的「指针落点不在可滚区域、空闲不 tick、进程不退出」三点都已消除。
2. **汇总与一键闸门落地**：`scripts/perf/summarize.py`（只用标准库）按
   `# drive=<段> begin/end` 切段，输出 total / scene / encode / submit / cpu / gpu
   的 p50/p95/p99/max、漏帧率、`dmg_pct` 中位数和含 `layer*` 的表面表；
   `scripts/perf/gate.sh` 做 release 构建、全屏启动、四段驱动和汇总。
3. **headless 基线四段都有帧**，但它是 **sway headless + GL llvmpipe** 软件路径
   （Vulkan surface 创建失败后退到 GL），不是 t14p 真机的 Intel GPU 判据；
   本次所有数字只证明闸门连通与可复现，不作为达标/不达标结论。
4. **headless 基线不达标**（按表面值）：交互段 CPU p99 26.86~30.85 ms，远高于 4 ms；
   `layer*` 仍有 30 帧 CPU 光栅；点侧栏首帧 24.03~32.90 ms。主要热点见 §五。
5. **两项硬指标未量**：当前 harness 的 `ether-harness-frames.log` 行没有 `gpu=` /
   `dmg_pct=` 字段（只读格式，本卡禁止改 harness），所以分段 GPU p99 与悬停
   `dmg_pct` 中位数写「未量」；汇总器已支持这两个字段，等 harness 补字段即可出数。
6. **12-06 的 items-repeater「整块黑、没有行」不是驱动问题**：树层面探针证明页根只有
   504 高（不可滚），但示例里的 `ItemsRepeater` 可滚、有 40 行、场景里确实有
   `Row 1..` 文本；运行时标记也记到 `realized=12 pool=12`。该视觉问题单列在 §六，本卡不修。

## 二、做了什么

| 文件 | 内容 |
|---|---|
| `kanesumi-gallery/src/env.rs` | `DriveSegment` / `DriveConfig`：逗号组合、去重、未知值告警；保留 `scroll_drive()` 兼容旧调用。 |
| `kanesumi-gallery/src/drive.rs` | 帧时钟状态机：选可滚容器、侧栏/内容区悬停点、13 分类点击 + 返回、三页弹层开关、段标记、1.5 s 退出。 |
| `kanesumi-gallery/src/shell.rs` | `GalleryV2` 持有 `Driver`；每帧 tick 后落标记、执行导航请求；`next_wake_hint` 保证驱动期空闲唤醒。 |
| `scripts/perf/summarize.py` | frames 日志解析、驱动段分组、分位/漏帧/dmg/表面表；内置 `--self-test` 样本断言。 |
| `scripts/perf/gate.sh` | release 构建 → 全屏启动 → `scroll,hover,nav,popup` → 汇总；`--headless` 隔离 HOME / XDG_RUNTIME_DIR / D-Bus。 |
| `kanesumi-gallery/src/drive.rs` 测试 | items-repeater 的滚动目标是示例里的 `ItemsRepeater`（不是 504 高的页根）、场景有 `Row` 文本；按钮页悬停点都在页内。 |

驱动段的约定：

- `scroll`：当前页第一个可滚动容器中心；`MetroScrollView` 与 `ItemsRepeater` 都算。
  页内容不足一屏且没有可滚子容器时，先切到 `items-repeater` 页。
- `hover`：先侧栏 13 项，再内容区可交互控件，各停 120 ms。
- `nav`：点侧栏 13 个分类，每页停 400 ms（含转场），最后点返回。
- `popup`：`combo-box` / `drop-down-button` / `content-dialog`（Dialog & Flyout 分类里的内容对话框）
  三页各开、关一次；独立 Flyout 页的偏离见 §七-8。
- 标记行：`# drive=<段> begin/end`；导航点选另写 `# drive=nav click=<n> page=<slug>`，
  供「点侧栏 → 新页首帧」判读。所有标记由 gallery 追加，harness 日志格式未改。

## 三、基线环境

- 日期：2026-12-06；分支 `oc/pf-1`。
- 机器：Intel Core Ultra（Arrow Lake iGPU），Mesa 26.3.1；与 t14p 同类，但本次是
  headless 合成器。
- 合成器：sway headless，`3072x1920`、scale 2；应用主表面 **1536x960 逻辑 / 3072x1920
  物理**（`app.log:24`），全屏请求生效。
- 刷新率：headless 为 **60 Hz**（pacing 日志），不是目标 120 Hz。
- 渲染路径：wgpu 先拿到 Intel Vulkan 适配器，但 `get_physical_device_surface_capabilities:
  ERROR_SURFACE_LOST_KHR` 后退到 **GL llvmpipe（CPU）**（`app.log:7`）。因此本次 GPU/CPU
  数字是软件光栅，不是 t14p 硬件判据。
- 基线运行 commit：`7b5d259`（`feat(perf)` 提交）。其后 `8018147` 只收掉 clippy
  告警，行为不变。
- 产物：`~/.local/state/kanesumi/perf/2026-12-06-baseline/`（summary、frames、pacing、
  perf、spike、app、meta 同目录）。frames 日志 83,947 字节，未触发 harness 1 MB 重写。

## 四、headless 基线

> 以下是 `bash scripts/perf/gate.sh baseline --headless` 的最终产物，单位 ms。
> 每格 `p50/p95/p99/max`；`CPU = scene + encode + submit`。60 Hz 软件路径，
> **不能代替 t14p 真机 120 Hz 判门**。

| 段 | 帧数 | total | scene | encode | submit | cpu | gpu | 漏帧率 | dmg_pct 中位数 |
|---|---:|---|---|---|---|---|---|---|---:|
| scroll | 74 | 33.23/37.72/38.44/39.24 | 0.09/0.14/0.15/0.16 | 0.14/0.25/0.27/0.29 | 22.90/25.50/26.65/27.76 | 23.16/25.79/26.86/27.98 | 未量 | 100.00% (74/74) | 未量 |
| hover | 27 | 29.85/34.79/36.77/37.08 | 0.05/0.07/0.08/0.09 | 0.13/21.77/21.94/21.98 | 20.89/22.65/26.21/27.43 | 21.73/25.33/27.25/27.63 | 未量 | 100.00% (27/27) | 未量 |
| nav | 28 | 24.70/32.90/33.85/34.20 | 0.04/1.24/1.33/1.33 | 5.18/14.84/26.43/30.57 | 8.83/18.96/20.41/20.93 | 16.50/21.29/30.85/34.19 | 未量 | 57.14% (16/28) | 未量 |
| popup | 43 | 18.26/29.44/35.14/37.59 | 0.04/0.16/2.26/2.56 | 0.13/14.00/14.72/15.23 | 8.97/18.76/24.72/27.21 | 9.75/20.96/25.93/28.98 | 未量 | 81.40% (35/43) | 未量 |

表面：

| 表面 | 帧数 | encode p50/p99 | submit p50/p99 | total p50/p99 | 类型 |
|---|---:|---|---|---|---|
| main | 155 | 0.14/1.66 | 21.61/62.27 | 31.71/154.83 | 主表面 |
| layer2147483648 | 30 | 13.98/42.02 | 1.44/5.78 | 15.38/47.34 | `layer*` |

- `layer*` 子表面合计 **30 帧 / 1 个表面**；CPU 光栅路径的 `encode` 就是光栅耗时。
- 导航点选 13 次的首帧 total：**24.03 / 27.15 / 32.90**（min / 中位数 / max），
  13 次全部 > 8.3 ms。

### 硬指标对照（headless 软件路径，不是真机判据）

| 场景 | 指标 | 目标 | headless 基线 | 判读 |
|---|---|---|---|---|
| 悬停 / 滚动 / 导航 | CPU（scene+encode+submit）p99 | ≤ 4 ms | scroll 26.86 / hover 27.25 / nav 30.85 | 未达标；软件路径 |
| 同上 | GPU p99 | ≤ 4 ms | 未量（frames 无 `gpu=`）；perf 窗口 main `gpu` p50/p95/max = 21.75/35.65/104.44 | 未量；perf 不是 p99、不是分段 |
| 同上 | 漏帧率（> 8.33 ms） | < 1% | 60 Hz 口径：scroll 100% / hover 100% / nav 57.14% / popup 81.40%（阈值 16.67 ms） | 不能按 8.33 ms 判；按 60 Hz 阈值已超 |
| 悬停 | `dmg_pct` 中位数 | < 10% | 未量；perf 窗口 main `dmg_pct` p50/p95/max = 36.67/100.00/100.00 | 未量；36.67 是整段窗口，不是 hover 段 |
| 点侧栏 → 新页首帧 | total | ≤ 8.3 ms | 24.03 / 27.15 / 32.90（min/median/max） | 未达标 |
| 任何非 Ether 合成器 | CPU 光栅的整页 `layer*` 子表面 | 0 次 | 30 帧 / 1 个表面 | 未达标；pf-2 范围 |
| 静置 10 s | 出帧数 / CPU | 0 / 0% | **0 帧 / CPU 0.10%**（1 tick / 10 s，CLK_TCK=100） | 帧数达标；CPU 在采样粒度内接近 0，未严格 0.00% |

> 说明：headless 只有 60 Hz，漏帧阈值是 16.67 ms，不是目标的 8.33 ms；上表的
> 100%/57.14%/81.40% 已经超过 60 Hz 阈值。120 Hz 的判门必须由调度者在 t14p 真机跑
> **不带 `--headless`** 的 `gate.sh`。

静置 10 s 的测法：同一隔离 sway + release 应用，不设 `KANESUMI_GALLERY_DRIVE`；
启动 4 s 后取 `/proc/<pid>/task/*/stat` 的 utime+stime 与 frames 日志时间戳，
10 s 后再取一次；窗口内 frames=0，CPU 1 tick。原始探针脚本在 `/tmp/pf1_idle_probe.sh`，
不属于仓库产物。

## 五、前三名热点（带日志行）

### 1. `layer2147483648` 整页 CPU 光栅（pf-2 范围，硬指标直接违例）

- 汇总：30 帧 / 1 个表面，`encode` p50 **13.98** / p99 **42.02**；每帧
  `up_bytes=16258560`（约 16.2 MB）。
- 全段最大：`ether-harness-frames.log:88`

  ```
  t=1796533634018 ... surface=layer2147483648 total_ms=52.70 ... encode=46.69
  ... submit=6.01 ... new_surface=1 ... up_bytes=16258560
  ```

- 导航段内的最大：`ether-harness-frames.log:162`

  ```
  t=1796533642933 ... surface=layer2147483648 total_ms=34.20 ... encode=30.57
  ... submit=3.62 ... up_bytes=16258560
  ```

- `ether-harness-perf.log:3` 的 10 s 窗口同向：`raster=18.10/21.98/46.69`，
  `frames=14`（窗口内只记内容变化次数；frames 日志整个 run 是 30 行）。
- 判读：这是非 Ether 合成器上「整页图层退成 CPU 光栅 + 全量上传」的路径，
  对应硬指标「`layer*` 子表面 0 次」。本卡只量，不修；归 pf-2。

### 2. 主表面 `submit` 的稳定高水位（layer 之外的剩余 CPU）

- 段内 p99：scroll **26.65** / hover **26.21** / nav **20.41** / popup **24.72** ms；
  scene 只有 0.04~1.33 ms，说明不是布局/绘制，而是 `submit` 段。
- 段内最大：`ether-harness-frames.log:41`（scroll）

  ```
  t=1796533631942 ... surface=main total_ms=37.78 ... scene=0.08 encode=0.14
  ... submit=27.76 present=9.79 ... cmds=89
  ```

- 悬停段最大：`ether-harness-frames.log:110`

  ```
  t=1796533636633 ... surface=main total_ms=37.08 ... scene=0.06 encode=0.14
  ... submit=27.43 present=9.41 ... cmds=42
  ```

- `ether-harness-perf.log:2` 主表面窗口：`submit=22.55/36.33/106.28`，
  `present=9.45/14.31/29.66`，`gpu=21.75/35.65/104.44`。
- 判读：移除 layer 光栅后，主表面仍有 20~28 ms 的 submit/present 底噪；当前是
  llvmpipe 软件 GL，不能直接归因到硬件驱动，但它是 headless 基线的第二大 CPU 项。
  真机 120 Hz 要用同一闸门复测，再决定归 pf-2（合成/提交路径）还是单独开卡。

### 3. 冷启动全屏首帧：scene 224 ms / total 361 ms（pf-3 范围）

- `ether-harness-frames.log:1`

  ```
  t=1796533630335 ... surface=main total_ms=361.56 ... scene=224.06
  ... scene_paint=222.22 ... encode=1.55 ... submit=106.28 present=29.66 ... cmds=75
  ```

- `ether-harness-perf.log:2` 主表面窗口：`render` max **224.06**，`frame` max **361.56**，
  `gpu` max **104.44**。
- 判读：首帧耗时几乎全在 `scene_paint`（222.22 ms），不是提交；属于冷启动/首帧
  绘制路径，归 pf-3。它不在四个驱动段内，不影响上面的段分位，但直接影响第一印象。

> 补充：本次 headless 的 `main` 表面 total p99 154.83 ms，主要被冷启动首帧拉高；
> 段内 total p99 是 34.20~38.44 ms。两者不要混读。

## 六、单列：items-repeater 示例区黑块（非驱动问题）

12-06 截图里「项重复器」页示例区整块黑、没有行。本卡按要求先查驱动，结论是**不是驱动**：

- `kanesumi-gallery/src/drive.rs` 的 `scroll_target_is_nested_items_repeater` 测试
  （1536x960）断言：
  - 页根 `MetroScrollView` 的 `max_offset() == 0.0`，内容高 504.19 < 视口 960；
  - 页内示例的 `ItemsRepeater` 的 `max_offset() == 1360`，`realized_count() > 0`；
  - 场景命令里确实有 `Row ` 开头的 `Text`（测试直接数 `SceneCommand::Text`）。
- 运行时 frames 日志第 11 行：

  ```
  # drive=scroll note=items-repeater realized=12 pool=12
  ```

  说明全屏下示例也实现了 12 行（6 可见 + overscan/回收池）。
- 旧驱动只把指针放到窗口比例坐标、发滚轮，不会删行；它没有能力造成「整块黑」。
  因此该黑块不是驱动问题。

**未复现的部分**：树层面只能证明「有行、有绘制命令、可滚」；12-06 那张全屏截图里的
黑块没有在本次 headless 里用截图复现。若真机仍黑，剩余可能是渲染器/合成器/截图路径，
需要真机截图与 `surface=main`/`layer*` 日志一起判；本卡不修视觉，只在此单列。

## 七、未完成 / 未验证

1. **分段 GPU p99 未量**：`ether-harness-frames.log` 的 `spike_line` 没有 `gpu=` 字段
   （`kanesumi-harness/src/perf.rs` 的格式），本卡禁止改 harness。汇总器已支持
   `gpu=` / `gpu_ms=`，harness 补字段后即可按段出 p99；本次不编数。
2. **悬停 `dmg_pct` 中位数未量**：同一原因，frames 行没有 `dmg_pct=`。`perf.log` 的
   `dmg_pct=36.67/100.00/100.00` 是整个 10 s 窗口主表面的 p50/p95/max，不是 hover 段，
   不能拿来判 <10%。
3. **120 Hz 未验证**：headless 合成器只有 60 Hz；漏帧阈值 16.67 ms，不是 8.33 ms。
   t14p 真机 120 Hz 必须另跑。
4. **真机 GPU 未验证**：headless wgpu 退到 GL llvmpipe，所有 GPU/CPU 数字是软件光栅；
   不能据此说真机达标或不达标。
5. **静置 CPU 未严格 0.00%**：10 s 窗口 0 帧，但 CPU 记到 1 tick（0.10%，CLK_TCK=100），
   在采样粒度内接近 0；要判「严格 0」需要更长的窗口或更高精度采样。
6. **items-repeater 黑块未截图复现**：见 §六；树层面证据只能排除驱动。
7. **软件路径复跑波动**：llvmpipe 下同一闸门复跑的段分位有可见波动（冷缓存/调度）；
   本次表是单次产物。真机判门建议固定 release、连跑 3 次取中位数，并保留原始日志。
8. **浮出控件严格意义未覆盖**：gallery 的 `menu-flyout` / `teaching-tip` 页仍是占位，
   没有独立 Flyout 示例；`command-bar-flyout` 需要先在只读文本里建立选区才弹命令条。
   本次 `popup` 的第三类用 `content-dialog`（Dialog & Flyout 分类的内容对话框），
   满足「弹层开关」的帧采集，但**不是**一个独立 Flyout。若要严格覆盖，应另开小卡把
   `command-bar-flyout` 的选区驱动接进来（本次未做，避免扩大范围）。

## 八、范围外发现

- `layer2147483648` 的整页 CPU 光栅是 **pf-2** 的范围（非 Ether 合成器不建层/不光栅）；
  本卡只把它量出来，没有改 `kanesumi-element` / `kanesumi-harness`。
- 冷启动 `scene_paint=222.22 ms` 是 **pf-3** 的范围；本卡只记录。
- frames 日志缺 `gpu=` / `dmg_pct=` 是 harness 日志格式的缺口；补字段会改 harness 行为，
  本卡禁止，故未改。建议另开一张小卡，或在 pf-2/pf-3 里经调度者授权后补。
- `kanesumi-gallery/src/frame.rs` 的 `MetroScrollView` 未使用导入是既有告警；本卡没有
  顺手改它（避免扩大审阅面）。

## 九、验收记录

| 命令 | 结果 |
|---|---|
| `cargo test -p kanesumi-gallery` | **EXIT=0**；lib 24 + behavior_controls 18 + behavior_input 17 + nav 1 全过。 |
| `python3 scripts/perf/summarize.py --self-test` | **EXIT=0**，输出 `self-test: ok`；断言 p50/p95/p99、漏帧率、dmg 中位数、layer 表面、导航点选首帧。 |
| `bash scripts/perf/gate.sh baseline --headless` | **EXIT=0**；185 帧（驱动段内 172），四段 `scroll/hover/nav/popup` 都有帧；产物 `~/.local/state/kanesumi/perf/2026-12-06-baseline/summary.md`。 |
| `cargo clippy -p kanesumi-gallery --all-targets` | **EXIT=0**；`drive.rs` 无告警（新增的两条已在 `8018147` 收掉）；其余为既有 examples/tests 告警。 |
| `rustfmt --edition 2024 --check kanesumi-gallery/src/drive.rs` | **EXIT=0**。 |
| 静置 10 s 一次性探针 | 0 帧；CPU 0.10%（1 tick / 10 s，CLK_TCK=100）。 |

四段标记在 frames 日志的位置（最终基线）：

```
10:# drive=scroll begin      86:# drive=scroll end
89:# drive=hover begin      118:# drive=hover end
119:# drive=nav begin        163:# drive=nav end
166:# drive=popup begin      216:# drive=popup end
```

## 十、需要你做的

1. **在 t14p 真机跑真门**（不带 `--headless`，当前会话，120 Hz）：

   ```bash
   bash scripts/perf/gate.sh t14p-120
   ```

   用 `~/.local/state/kanesumi/perf/<日期>-t14p-120/summary.md` 对硬指标表判；
   建议连跑 3 次取中位数。
2. **决定是否给 harness frames 行补 `gpu=` / `dmg_pct=`**。不补则 GPU p99 与
   hover dmg 中位数永远只能写「未量」；补则要另开卡并授权改 harness 日志格式。
3. pf-2 拿 §五-1 的 `layer2147483648` 行做回归，pf-3 拿 §五-3 的冷启动行做回归。

下一步：调度者在 t14p 真机执行上面的 `gate.sh t14p-120`，把 summary 与三条热点日志
一起回填到本报告；若 GPU p99 / dmg 仍缺字段，先拍板是否开 harness 日志小卡。
