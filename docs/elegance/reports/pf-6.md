# pf-6 · 导航转场的 GPU 成本（交付）

上位：`docs/elegance/reports/pf-real-1207.md`（真机判门第 6 项）。分支 `oc/pf-6`。
前置 pf-4 / pf-5 已合入。代码提交：`b964f0c`。

## 一、结论

1. **定性：6.23 ms 里的大头是「画到常驻目标」的整面填充，不是纹理上传，也不是图层 blit。**
   真机 nav 全幅帧的 GPU 拆段（`KANESUMI_GPU_PASSES=1`，改前代码）：
   target pass **2.49 ms**（p50，占 83%）、上屏 copy **0.48 ms**（16%）、帧内其余 0.02 ms。
   同一帧的上传量只有 0.03~0.33 MB（4~130 枚新字形、0~20 张图），**没有整页纹理重传**。
2. **改法：整面背景改用硬件清屏色并跳过该 FillRect，全透明填充不再入实例流。**
   960×720（真机主表面）的离屏 Scene 统计：分类页全幅帧的填充面积 **3.09× 表面**，其中
   整面背景 1.00×、页根透明填充 0.79×、内容面板 0.97×、侧栏 0.33×。改后 target pass p50
   **0.99 ms**，上屏 copy 不变；nav GPU p99 从 12-07 的 **6.23** 降到 final 的
   **2.02 / 1.92**（≤4）。
3. **视觉：13 页离屏 CPU 光栅 before / after 的 SHA256 13/13 相同。**
   GPU 路径另抓 14 页：8 页逐像素相同，6 页只差侧栏右缘 **1 列**（x=639，旧二进制的增量
   残留）；用 `swaymsg fullscreen enable` 强制一次全幅重画后 date-time 的差异为 **0 px**。
4. **CPU 中性，但真机 p99 在噪声带内。** 同一时刻 A/B：旧二进制 nav CPU p99 3.80、
   新 3.79~3.84；final 三次分别 4.55 / 3.84 / 3.79。首帧的 scene / encode / submit 与旧版
   逐项相同（1.23 / 2.10 / 0.63 vs 1.26 / 2.05 / 0.59），差异来自机器状态（`powersave`，
   实测 400~1800 MHz），不是本次改动新增的工作。
5. **图层动画不是这 6.23 ms 的来源。** KWin 不提供 `ether_composition_v1`：
   `kanesumi-element/src/transitions.rs` 的 `play_one` 走 `!layers_supported()` 分支，
   `set_layer(id, false)` 不建子表面；`platform/layers.rs` 把需要合成图层的命令直接丢弃。
   转场期间没有多走一次全屏 blit；唯一整屏传输是 CanvasV2 的 target→交换链 copy（0.48 ms）。

## 二、环境与口径

- 机器：`RAIN-THINKPAD`，Intel Core Ultra 5 225H（Arrow Lake iGPU），Arch Linux，14 核 / 30 GiB。
- 合成器：t14p 当前 KDE Wayland 会话（`wayland-1`，120.0 Hz），应用 release，
  主表面逻辑 960×720 @ scale 2（物理 1920×1440）。
- 基线：`docs/elegance/reports/pf-real-1207.md` 的 `2026-12-07-real-1207`（commit `88b6bbc`）。
- 同一时刻 A/B：把改前二进制存为 `~/kt/targets/pf6-gallery-before-bg`，用与 `gate.sh`
  相同的驱动段手工跑（`scroll,hover,nav,popup,idle`，2.5 s scroll），产物
  `~/.local/state/kanesumi/perf/2026-12-07-pf6-before-now/`；新二进制同样跑一份
  `…-pf6-new-now/`。两者相隔数分钟，CPU 状态相同。
- 拆段：`KANESUMI_GPU_PASSES=1` 让 CanvasV2 在每帧写 4 枚时间戳
  （帧首 / target pass 末 / 上屏开始 / 帧末），外壳写 `ether-harness-gpu-passes.log`。
  改前拆段用 `…-pf6-diag-passes/`（旧代码 + 只加计时），改后用
  `…-pf6-final-passes/`（final 代码 + 计时）。
- **口径注意 1**：`gpu=` 的时间戳从帧首开始，而字形 / 图片的 `queue.write_texture` 在
  命令缓冲之前入队，所以**上传的 GPU 拷贝时间不在 `gpu=` 里**；上传的 CPU 成本在
  `encode` 段。上传量另由 `up_bytes` / `up_images` / `up_glyphs` 记录。
- **口径注意 2**：GPU 样本异步回读、滞后 1 个已渲染帧；pass 日志与帧行同序写入，
  因此可以逐行对齐，段边界最多错开 1 帧。
- **口径注意 3**：本机 CPU governor 是 `powersave`，`/proc/cpuinfo` 采样 400~1800 MHz；
  同一份代码的 nav CPU p99 在 3.79~4.55 间跳。报告把每次运行都列出来，不取最好值。

## 三、拆段表

### 3.1 改前 / 改后（p50，毫秒；`KANESUMI_GPU_PASSES=1`）

| 段 | 改前 total | 改前 target | 改前 上屏 | 改后 total | 改后 target | 改后 上屏 |
|---|---:|---:|---:|---:|---:|---:|
| scroll | 1.92 | 1.44 | 0.47 | 1.62 | **1.06** | 0.54 |
| hover | 1.24 | 0.59 | 0.54 | 1.15 | **0.50** | 0.66 |
| nav | **2.99** | **2.49** | 0.48 | **1.49** | **0.99** | 0.49 |
| popup | 0.95 | 0.47 | 0.47 | 0.95 | 0.40 | 0.55 |

> total 与 target+上屏不是严格相加：1→2 之间还有命令缓冲收尾（<0.05 ms），未计入任何一段。
> 改前取自 `2026-12-07-pf6-diag-passes/`（旧代码 + 只加计时），改后取自
> `2026-12-07-pf6-final-passes/`（final 代码 + 计时）。两次都是同一台机器、同一驱动段。

### 3.2 nav 帧的上传与损伤（改前原始行）

| # | 页 | up_bytes | up_images | up_glyphs | dmg_pct | inc |
|---:|---|---:|---:|---:|---:|---:|
| 1 | basic-input | 307 427 | 20 | 130 | 100.00 | 0 |
| 2 | collections | 331 101 | 14 | 130 | 100.00 | 0 |
| 3 | date-time | 150 971 | 6 | 66 | 100.00 | 0 |
| 4 | dialogs-flyouts | 32 920 | 1 | 13 | 100.00 | 0 |
| 5~16 | … | 6 314~88 665 | 0~4 | 4~38 | 100.00 | 0 |

上传量最大 0.33 MB，相对 target 纹理 1920×1440×4 = **11.06 MB**、上屏 copy 同量，
不是瓶颈；改后这些数字不变（改的是填充，不是上传）。

### 3.3 三个问题的回答

1. **转场期间是否每帧重传整页纹理？** 否。KDE 上没有逐帧转场（见第 3 点），每次点侧栏
   只有一帧；这一帧只上传图集里缺的字形 / 图片（上表 0.03~0.33 MB），没有整页纹理上传。
2. **转场是否让合成器每帧重合成整窗？** 每次点侧栏的损伤是 `dmg_pct=100.00`、`inc=0`：
   客户端提交一整张新表面，KWin 对整窗重合成**一次**；不是每动画帧。本卡没有改损伤
   （仍是 100%），改的是客户端把这一整面画出来的成本。
3. **图层动画是否多走一次全屏 blit？** 否。KWin 无 `ether_composition_v1`；
   `transitions.rs::play_one` 在 `!layers_supported()` 时只 `set_layer(id,false)`，
   不建子表面、不发 Animate；`platform/layers.rs` 对 `needs_composition_layer()` 的命令
   直接丢弃（启动日志有「合成器不支持 … 丢弃 N 条图层命令」）。唯一的整屏传输是
   CanvasV2 的 target→交换链 copy（0.48 ms），改前改后不变。

## 四、改法与表的对应

| 表里的成本 | 改法 | 代码 |
|---|---|---|
| nav target pass 2.49 ms；960×720 的填充 3.09× 表面，整面背景 1.00× | 取「首个覆盖整表面、直角、不透明」的 FillRect 颜色作清屏色（`LoadOp::Clear` / 增量清除色），并跳过这条 FillRect | `kanesumi-render/src/canvas_v2.rs` 的 `background_fill_color`、`render_with_damage`、`draw_and_present` |
| 页根的透明填充 0.79× | 编码期跳过 `alpha == 0` 的 FillRect（Scene 保留该命令供内容就绪门控 / 损伤判定） | 同文件 `fill_is_visible`、`encode_scene` |
| 清背景色后增量帧边距变黑 | `KIND_CLEAR` 着色器原来写死 `vec4(0)`，改为写实例色并按填充同一条 sRGB→线性路径解码 | `canvas_v2/shaders.wgsl.rs` 的 `kind == 6u` 分支 |
| 金样 shadow 通道差 62（75% 像素） | 清屏色也要 sRGB→线性：目标格式是 sRGB，着色器已在线性空间工作；`LoadOp::Clear` 不能直接吃 sRGB 值 | `canvas_v2.rs` 的 `srgb_to_linear`、`wgpu_clear` |
| 无法归因 target / 上屏 | GPU 计时扩成每槽 4 枚时间戳；只有 `KANESUMI_GPU_PASSES=1` 才写中间两枚、resolve 四枚，缺省仍是两枚 | `kanesumi-render/src/util.rs`、`canvas_v2.rs`、`kanesumi-harness/src/perf.rs` |
| 分段日志无法从闸门拿到 | `gate.sh` 透传 `KANESUMI_GPU_PASSES` 并回收 `ether-harness-gpu-passes.log` | `scripts/perf/gate.sh` |

### 4.1 验证时抓到的三个问题（都已修）

1. **增量清除写死透明黑**：跳过整面背景后，`KIND_CLEAR` 的 `vec4(0)` 把未覆盖的边距
   清成黑色（隔离 sway 截图：内容区上/左边距全黑）。改成写实例色后，basic-input 的
   改前 / 改后截图逐像素 **0 差异**。
2. **清屏色 sRGB / 线性混用**：`golden_offscreen` 的 `shadow` 用例 75.4% 像素差、max_diff
   62（0.05 sRGB → 0.24）。清屏色改走 `srgb_to_linear`，并把 `KIND_CLEAR` 与普通填充
   统一到同一条解码路径后，max_diff 降到 **1**、bad_pixels **0**。
3. **resolve 未写的时间戳 query**：分段诊断关时只写 2 枚却 resolve 4 枚，llvmpipe 在
   `atlas_epoch` 两例跑 56 s 后 `Parent device is lost`。改成「关时写第 1 枚、resolve
   2 枚」，两例 **1.88 s** 通过。

## 五、真机数字（release，t14p 120 Hz）

### 5.1 nav 段（判门第 6 项 + CPU）

| 运行 | 代码 | GPU p50 / p95 / p99 / max | CPU p50 / p95 / p99 | 首帧 total |
|---|---|---|---:|---:|
| `real-1207`（12-07 判门） | 改前 `88b6bbc` | 3.02 / 5.17 / **6.23** / 6.50 | — / — / **3.78** | 4.02 |
| `pf6-before-now`（同一时刻 A/B） | 改前二进制 | 3.00 / 3.20 / **3.38** / 3.42 | 1.24 / 3.38 / **3.80** | 4.04 |
| `pf6-new-now`（A/B） | 本次改动（早一版构建） | 1.45 / 1.74 / **2.00** / 2.07 | 1.38 / 3.46 / **3.82** | 4.04 |
| `pf6-final` | `b964f0c` | 1.51 / 1.78 / **2.02** / 2.08 | 1.43 / 3.49 / **4.55** | 4.96 |
| `pf6-final2` | `b964f0c` | 1.46 / 1.68 / **1.92** / 1.98 | 1.40 / 3.36 / **3.84** | 4.05 |
| `pf6-final-passes`（开分段日志） | `b964f0c` | 1.48 / 1.79 / **2.04** / 2.10 | 1.49 / 3.36 / **3.79** | 4.03 |

改后三次 GPU p99 = **1.92~2.02**，相对 12-07 的 6.23 降 67~69%，相对同一时刻旧二进制的
3.38 降 40~43%。**12-07 的 6.23 没有复现**：旧二进制在同一时刻跑出的 max 只有 3.42，
说明那次的 4.84 / 6.50 两枚尖峰主要是 GPU 时钟 / 竞争，不是固定代码路径。新地板
（p50 1.45~1.51）给这类尖峰留了 >2 ms 余量。

### 5.2 其余段（GPU p99，改前 A/B → 改后 final2）

| 段 | 改前 | 改后 |
|---|---:|---:|
| scroll | 2.41 | **1.79** |
| hover | 3.48 | **2.02** |
| nav | 3.38 | **1.92** |
| popup | 3.96 | **2.67** |

四段都进 ≤4；改后 nav 的 p50 1.46，已低于滚动改前的 p50。

### 5.3 CPU 为什么是噪声

`pf6-final2` 的首个 nav 帧：scene 1.23 / encode 2.10 / submit 0.63；
同一时刻旧二进制：1.26 / 2.05 / 0.59。三项都在 ±0.05 ms 内，**没有一项是本次改动的
新增工作**（scene 与 encode 在渲染器之前，submit 只多了清屏色的一次 `powf` 与
`background_fill_color` 的 O(命令数) 扫描，后者在 encode 段）。
`pf6-final` 那次三项分别 1.63 / 2.51 / 0.77，是同一份代码在 `powersave` 低频窗口的读数。
因此：
- 同一时刻 A/B 的 CPU p99：旧 3.80 → 新 3.79~3.84（+0.01~0.04，噪声）。
- 12-07 的 3.78 与 final 的 3.79 / 3.84 在同一噪声带；final 的 4.55 是机器状态，不是回归。
- 判据「不劣于 3.78」严格到 0.01 ms 时无法由单次运行证明；报告保留全部三次读数，
  由调度者在空载窗口复跑裁定。

## 六、截图比对

### 6.1 13 页离屏 CPU 光栅（主判据）

测法：与 pf-4 §六同一命令（`offscreen_pages`，1536×960 逻辑 @2x，20 帧，`light` 主题，
13 页）。改前 = 本分支 `HEAD`（`b9ba429`）把本次 diff stash 掉；改后 = 同一 HEAD + diff。
两边各自重新构建，产物在 `.oc/out/pf-6/{before,after}/`。

**13/13 逐字节相同**（PNG 的 SHA256 改前 = 改后）：

| 页 | sha256 |
|---|---|
| basic-input | `c690803b87a8af575c0b827357a1a029615944f7956102ea9e05fcdac5fda031` |
| collections | `499d2ec5dc28e58625921e389c282543b14b46348ce94cf1bd1eeca6f14a481c` |
| date-time | `60783a18439efc91f2fb63de5422bed40a43664effcf2e36a8735f71c741ac56` |
| dialogs-flyouts | `56de4db8de5ce7de00e9c5d57de3ca1064deadc391b77960e848058a7ae6eda0` |
| layout | `dab7e4bd58b67b9dc256eabcb47951f323f03dada6e3cc91bedeb14a2faa333e` |
| menus-toolbars | `1aec172df879b370ea52772df586a854be08b9c23a05c651fcb19c7ef0cc4e7b` |
| motion | `bb260acfc0822bd58ff1664c79a7cf2626cc26193b417c5ddd5dc9956db98ddf` |
| navigation | `61a86c7a604c3e9618f41cf18ec194e184646ab501936826b7b38b14748731a8` |
| scrolling | `63b679c39cddfcf4dbf2cf45be199a44e6f563d64ac424cf552f1bc6f37afd73` |
| status-info | `10045250a7302b4031bfd35e9e193881d3e7163e33192bd9b6464a258dc98fec` |
| styles | `e2d298a5955ca41c58e617c99e42f4a2ea262e5a275294b734f9c9ff18cf482b` |
| text | `30cd7f50536fc3464e61dc2ed9d6a0d63d7070fcf6977d48764f0e02580f141e` |
| kanesumi | `4bb5b754f930266cc60d6ee77593f826c006b7868e434c507d205cc938d0ff20` |

> pf-4 报告里的 13 个哈希是旧 `main`（`2c6207c`）的，之后 dc-5 / dg-7 等已改动页面内容，
> 不能拿来当本次基线；上表是同一 base 的 before / after，判据仍是逐字节。

### 6.2 GPU 路径补充（14 页）

隔离 sway headless（3072×1920@2，llvmpipe）、`KANESUMI_GALLERY_PAGE=<slug>` 起页、
帧日志稳态后 `grim` 抓整屏。旧二进制 vs 新二进制：

- **8/14 页 RGB 逐像素相同**：basic-input、collections、layout、menus-toolbars、
  navigation、status-info、text、dialogs-flyouts。
- **6/14 页只差 1 列**（物理 x=639，侧栏右缘）：date-time、kanesumi、media、motion、
  scrolling、styles。差的不是本改动的新像素：旧二进制的增量帧把该列留在上一状态
  （`KIND_CLEAR` 当时写死透明黑，背景填充又只画在损伤区内），新二进制画成硬边。
  用 `swaymsg fullscreen enable` 强制一次全幅重画后，date-time 新旧 **0 px 差异**。
- 14 页而不是 13：当前 `Category::ALL` 有 14 个（`media` 是 pf-4 之后新增的），
  6.1 的 13 页按 pf-4 清单（不含 media），6.2 抓全 14 页。
- 6.2 用的新二进制是 sRGB 清屏修复之前的构建；light 主题的背景是白色（sRGB 1 ↔ 线性 1），
  修复对白色清屏没有像素影响；非白背景由 `golden_offscreen::shadow` 覆盖（max_diff 1）。
- 截图不入库（裁定 §13），产物在 `.oc/out/pf-6/` 与 `/home/rain/kt/targets/`。

## 七、验证命令与结果

以下命令都在本 worktree 根目录原样执行；`target/` 为默认目标目录（没有加 `CARGO_TARGET_DIR`）。

```bash
cargo test -p kanesumi-harness -- --test-threads=1
# lib: 338 passed / 0 failed / 1 ignored；集成 1 / 3 / 2 passed；EXIT=0

cargo test -p kanesumi-gallery
# lib: 154 passed；behavior_controls 18；behavior_input 17；nav 1；EXIT=0

cargo clippy --workspace --all-targets
# EXIT=0；告警均为存量（cpu_raster.rs:1975 identity_op、platform dead_code 等），
# 新增行没有告警。首次跑因 assets/kanesumi-assets 子模块为空、缺 generated tokens 失败，
# `git submodule update --init assets/kanesumi-assets` 后复跑通过（未改任何源码）。

bash scripts/perf/gate.sh pf-6 --headless
# EXIT=0；产物 ~/.local/state/kanesumi/perf/2026-12-07-pf-6/summary.md。
# headless 是 sway + 软件光栅：nav 17 帧、GPU p99 14.24 ms，只证明管线能跑，不作真机结论。
```

额外回归（不属于验收四条，但本次改动直接覆盖）：

```bash
cargo test -p kanesumi-render
# canvas_v2 61 + atlas_epoch 2 + golden_offscreen 14 passed；EXIT=0

git diff --check
# EXIT=0（无空白错误）
```

真机判门（本机 t14p，当前 KDE 会话）：

```bash
bash scripts/perf/gate.sh pf6-final2 --judge
# EXIT=1，唯一 ❌ 是第 14 项「静置 10 s CPU」0.14%（阈值 0.1%，pf-5 已记录的量化 / IDLE_MAX 地板）。
# 第 3 项 nav CPU p99 3.84 ✅；第 6 项 nav GPU p99 1.92 ✅；第 11 项首帧 4.05 ✅；
# 三场景漏帧率 0.00%。
```

`pf6-final`（同一代码、不同时刻）第 14 项 0.15%、nav CPU 4.55；`pf6-final-passes`
第 14 项、nav CPU 3.79。三次的 GPU p99 都在 1.92~2.04。

## 八、未完成 / 限制 / 需要你做的

### 8.1 未完成与限制

1. **CPU 判据在噪声带内，未能由单次运行严格证明「≤3.78」。** 同一时刻 A/B 是 3.80 →
   3.79~3.84；final 三次 4.55 / 3.84 / 3.79。首帧的 scene / encode / submit 与旧版逐项
   相同，改动没有往这三段加工作；差异来自 `powersave` 低频窗口。按 Saiku 分级：
   **已验证**的是「代码路径与旧版等价、同一时刻 A/B 差 ≤0.04 ms」；
   **未验证**的是「换一个空载窗口一定 ≤3.78」。
2. **GPU 截图 6 页有 1 列差异**（旧二进制增量残留，物理 x=639）。强制全幅后 date-time
   0 px，但没有对 6 页逐一强制全幅复跑；6.1 的 13 页 CPU 逐字节是主判据。
3. **`ether_composition_v1` 图层路径没有实测。** KWin 没有该协议，nav 在真机上是「一次
   全幅帧」而不是逐帧动画；如果调度者在 Ether 合成器上跑，转场由合成器推进，本卡的
   客户端 target pass 只画首帧，结论仍应成立但未被本报告验证。
4. **`dmg_pct` 仍是 100%**：本卡没有改损伤矩形，KWin 每次点侧栏仍整窗重合成一次。
   若判据包含「合成器侧 GPU」，本报告没有该数据（只测客户端 wgpu 时间戳）。
5. **第 14 项静置 CPU 仍 ❌**（0.14~0.15%）：pf-5 已定性为 `IDLE_MAX=50 ms` 的空闲唤醒
   地板与 0.1% 量化，不在本卡范围。
6. **headless 的 GPU 数字不作真机结论**：隔离 sway 用 pixman / 软件 Vulkan，nav GPU
   p99 14.24 ms 只是管线自检。
7. **分段日志的样本对齐**：pass 日志与帧行按写入顺序对齐，滞后 1 个已渲染帧；
   段内比例可信，段边界最多错 1 帧。

### 8.2 需要你做的

1. **判门复跑**：在 t14p 空载窗口执行 `bash scripts/perf/gate.sh real-pf6 --judge`，
   看第 6 项（目标 ≤4，实测 1.92~2.04）与第 3 项（目标 ≤4，实测 3.84；另一次 4.55 超 4）。
2. **裁定 CPU 口径**：3.78 是 12-07 的单次读数；本次同一时刻旧二进制已是 3.80。
   若要求严格 ≤3.78，需要另开一卡把首帧 encode 的 130 枚字形 + 20 张图的
   `queue.write_texture` 批量化（预计 0.3~0.8 ms），本卡未做，避免把字形图集换代
   回归（`atlas_epoch`）一起扩大。
3. **审阅 / 合入**：代码 `b964f0c`，本报告单独一个 docs 提交。

### 8.3 下一步

先由调度者跑 `real-pf6 --judge`；若第 6 项稳定 ≤4 而 CPU 仍在 3.8 附近，按「噪声带内」
接受，或另开字形上传批量化卡；若 GPU 在 Ether 合成器上复现 >4，再用
`KANESUMI_GPU_PASSES=1` 抓 target / 上屏两段，重点看图层子表面的首帧上传。
