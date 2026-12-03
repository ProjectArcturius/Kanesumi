# tp-c4b：文字覆盖率 sRGB 等效补偿（2026-12-03）

> 分支 `tp/c4b`，自 `main` `2241d96` 拉出。机器：Arch Linux x86_64（Linux 7.3.6-arch1-2），
> rustc 1.95.0，GTK 4.24.2 / Pango 1.58.2 / Cairo 1.18.6、Qt 6.12.1、fontconfig 2.18.4、
> sway 1.12、grim 1.5.0。本机在用 Plasma（`wayland-1`）全程未碰：对拍脚本无头起 sway、
> 应用 `env -i`，只给自己的 `HOME` / `XDG_*`。独立 target `CARGO_TARGET_DIR=/home/rain/kt/target-l2d`。

## 1. 结论

**小字号达标，20 pt 与 Ether 裁定 §112 互斥，显著差异 ≤8% 未达。** 补偿只改文字覆盖率、
发生在进混合之前；CPU 与 GPU 共用 `glyph_layout.rs` 的公式，GPU 逐字形携带已收敛的强度。

- 1× 9 / 10.5 / 12 pt 中文与英文对 GTK 的行墨量比：**0.536–0.718 → 1.036–1.078**，
  全部落在 0.90–1.10 带内（对 Qt 只有 10.5 pt 英文 1.106，超上界 0.006）。
- 1× 20 pt 仍是 **0.788 / 0.824**（未变），低于 0.95 目标带。不是实现没接上，而是曲线在
  物理 24 px 归零；该归零点由 §112 的 fw1 六行表（最小行 = 2× 12 pt = 24 px）钉死。
  **任何单调的「物理 em 越大越弱」曲线都无法同时满足 1× 20 pt 与 §112**，证明见 §4。
- 「显著差异（通道差 >64）」1× 9 pt 为 12.2–18.2%（原 13.7–28.0%），**未达 ≤8%**。
  残余来自 hinting / 亚像素相位，不是墨量：对 GTK `hintstyle=none` 时 9 pt 中文显著差异
  只有 2.5%（英文 9.3%），而任务书明确不做 hinting。
- §112 的 2× 六行**输出逐字节不变**（补偿强度在 24–68 px 恒为 0；开关补偿的六个 PNG 相同），
  旧偏差原样保留。曲线换成全字号满量时六行墨量会 **+7.0%…+25.9%**，必然推翻 §112。

## 2. 验收命令与结果

环境注记：本机网络不可达（crates.io 超时），所有 cargo 命令带 `CARGO_NET_OFFLINE=true`；
对拍脚本未改，只是继承这个环境变量。

| 命令（原样） | 退出码 | 汇总 |
|---|---|---|
| `CARGO_TARGET_DIR=/home/rain/kt/target-l2d cargo test -p kanesumi-canvas -p kanesumi-render -- --test-threads=1` | 0 | canvas 154 / 55 / 3，render 56 / 2 / 13 全过 |
| `… cargo test -p kanesumi-harness --lib -- --test-threads=1` | 0 | `290 passed; 1 ignored`（既有 font_mmap） |
| `… cargo test -p kanesumi-controls -- --test-threads=1` | 0 | `1202 passed; 4 ignored` |
| `… cargo test -p kanesumi-render --test golden_offscreen -- --test-threads=1` | 0 | 13 全过；文字场景 CPU/GPU 坏像素 1× `0.027%`、2× `0.006%`（阈值 0.5%） |
| `CARGO_TARGET_DIR=… bash scripts/field/raster_compare/run.sh ~/.local/state/kanesumi/tp-c4b/2026-12-03` | 0 | `[analyze] 完成`，见 `summary.txt` |
| `… cargo run -p kanesumi-element --example api_surface`（输出重定向到 `docs/API_SURFACE.txt`） | 0 | 见 §6 的 5 行 diff |
| `… cargo test -p kanesumi-element --test api_surface` | 0 | `1 passed` |
| `… cargo clippy -p kanesumi-canvas -p kanesumi-render -p kanesumi-harness --all-targets` | 0 | 本轮改动文件无新增告警（`cpu_raster.rs:1949` 的 `1 * 4` 是既有） |

对拍产物：`~/.local/state/kanesumi/tp-c4b/2026-12-03/`（曲线 A，本分支默认）；
`~/.local/state/kanesumi/tp-c4b/2026-12-03-curveB/`（§4 的全量满补对照，只用于取数，未提交）。

## 3. 逐字号墨量比（对 GTK / Qt，1× 与 2×）

「前」= `tp-c4` 的 2026-12-02 输出（contrast 0.2、无补偿）；「后」= 本分支。
2× 的 Kanesumi 数据沿用 c4 的离屏快照口径（屏幕 2× 的整数倍率缺陷归 tp-a9，本书不改）。

| 倍率 | pt | 行 | 前 K/G | 后 K/G | 前 K/Q | 后 K/Q |
|---|---|---|---|---|---|---|
| 1× | 9 | zh | 0.536 | **1.053** | 0.471 | **0.927** |
| 1× | 9 | en | 0.620 | **1.036** | 0.625 | **1.045** |
| 1× | 10.5 | zh | 0.586 | **1.065** | 0.508 | **0.923** |
| 1× | 10.5 | en | 0.636 | **1.078** | 0.653 | **1.106** |
| 1× | 12 | zh | 0.627 | **1.062** | 0.609 | **1.032** |
| 1× | 12 | en | 0.718 | **1.062** | 0.736 | **1.089** |
| 1× | 15 | zh | 0.701 | 0.848 | 0.726 | 0.879 |
| 1× | 15 | en | 0.781 | 0.904 | 0.831 | 0.963 |
| 1× | 20 | zh | 0.788 | 0.788 | 0.799 | 0.799 |
| 1× | 20 | en | 0.824 | 0.824 | 0.908 | 0.908 |
| 2× | 9 | zh | 0.765 | 0.765 | 0.650 | 0.650 |
| 2× | 9 | en | 0.826 | 0.826 | 0.713 | 0.713 |
| 2× | 10.5 | zh | 0.793 | 0.793 | 0.690 | 0.690 |
| 2× | 10.5 | en | 0.864 | 0.864 | 0.759 | 0.759 |
| 2× | 12 | zh | 0.802 | 0.802 | 0.735 | 0.735 |
| 2× | 12 | en | 0.900 | 0.900 | 0.799 | 0.799 |
| 2× | 15 | zh | 0.850 | 0.850 | 0.855 | 0.855 |
| 2× | 15 | en | 0.864 | 0.864 | 0.862 | 0.862 |
| 2× | 20 | zh | 0.896 | 0.896 | 0.887 | 0.887 |
| 2× | 20 | en | 0.909 | 0.909 | 0.944 | 0.944 |

显著差异（对 GTK，1×；目标 ≤8%）：

| pt | 行 | 前 | 后 |
|---|---|---|---|
| 9 | zh / en | 27.98% / 13.72% | **18.24% / 12.16%** |
| 10.5 | zh / en | 27.58% / 14.54% | **22.31% / 10.18%** |
| 12 | zh / en | 30.18% / 13.04% | **25.11% / 13.22%** |
| 20 | zh / en | 13.76% / 8.34% | 13.76% / 8.34% |

## 4. 两组数字：20 pt 与 §112 不能同时满足

曲线 A（本分支 `Default`）：物理 em ≤ 16 px 满量，24 px 起归零，中间 smoothstep。
曲线 B（临时把归零点推到 10000 px 测的，未提交）：全字号满量。

| 指标 | 曲线 A（已提交） | 曲线 B（满量） | 目标 |
|---|---|---|---|
| 1× 9–12 pt 墨量比（对 GTK） | 1.036–1.078 | 1.036–1.082 | 0.90–1.10 ✅ |
| 1× 20 pt 墨量比（对 GTK） | **0.788 / 0.824** ❌ | **1.047 / 1.046** ✅ | 0.95–1.10 |
| 1× 20 pt 墨量比（对 Qt） | 0.799 / 0.908 | 1.061 / **1.152** ❌ | 0.95–1.10 |
| fw1 六行墨量变化（补偿开关） | **0（逐字节不变）** ✅ | **+7.0% / +12.1% / +14.7% / +18.4% / +18.7% / +25.9%** ❌ | 偏差仍 ≤ ±2% |

曲线 B 的六行数字（静态 NotoSansSC-Regular，同一字体开关补偿对比，行序 header→caption）：

| 行 | 补偿关 | 补偿满量 | 变化 |
|---|---|---|---|
| Header 34 Light | 0.2091 | 0.2239 | +7.0% |
| Title 28 Light | 0.1947 | 0.2183 | +12.1% |
| Subtitle 20 Regular | 0.2025 | 0.2324 | +14.7% |
| Base 15 ExtraBold | 0.1817 | 0.2151 | +18.4% |
| Body 14 Regular | 0.1309 | 0.1553 | +18.7% |
| Caption 12 Regular | 0.1285 | 0.1617 | **+25.9%** |

**为什么不是「曲线再调调」**：§112 的最小行 Caption 是 2× 12 pt = **24 px 物理 em**，原偏差
−1.4%（`TUNE.md`）。±2% 只给它 +3.4% 的余量，而满量补偿在该行是 +25.9%，故
`k(24 px) ≤ 3.4 / 25.9 ≈ 0.131`。1× 20 pt = **26.67 px**，任何单调不增的 `k(em)` 都有
`k(26.67) ≤ k(24) ≤ 0.131`；按曲线 B 的实测斜率，20 pt 最多从 0.788 抬到约 0.822，
仍低于 0.95。**所以「20 pt 0.95–1.10」与「§112 六行 ±2%」在物理 em 维度上互斥**，
不是参数没调好。按任务书约束 3，本分支取守 §112 的曲线 A，20 pt 的缺口与曲线 B 的数字
一并交出，由用户裁定。

## 5. fw1 六行（§112）

- `TUNE.md` 的旧六行偏差（2×、NotoSansSC-VF、期望图 Chrome）：−1.9% / +1.4% / −0.7% /
  +1.9% / −1.8% / −1.4%，最大 |偏差| 1.9%。
- 新偏差：**与旧值相同**。本机没有 `NotoSansSC-VF.ttf`（`find /` 无结果，网络不可达无法取），
  无法复跑绝对偏差。改用三条等价证据：
  1. 六个物理字号（24 / 28 / 30 / 40 / 56 / 68 px）的 `srgb_compensation_for_size` 恒为 0，
     单测 `fw1_2x_rows_are_byte_equivalent_to_legacy_lut` 逐值比对「只有 contrast/gamma」的旧公式；
  2. 用静态 `NotoSansSC-Regular.ttf` 跑 `fw1_ramp`，`FW1_COMP=1` 与 `FW1_COMP=0` 的六个 PNG
     **逐字节相同**（`cmp` 全过）；
  3. 曲线 B 的对照给出「若补偿真的落到这些字号，会变多少」的上界（§4）。
- 因此 §112 的标定结果没有被本分支改动；这是「可解释的替代」，不是用 VF 字体复跑出来的。

## 6. 基线变更清单

**仓内没有受影响的文字像素基线。** `tests/` 下无 golden / snapshot 图片；
`kanesumi-render/tests/golden_offscreen.rs` 是现场 CPU/GPU 对拍（不存图、不落盘），
它在本分支仍全过（文字场景坏像素 0.027% / 0.006%），故无旧值 / 新值可列。
其余门（canvas / render / harness / controls / api_surface）无文字像素断言。

公共 API 变更（`docs/API_SURFACE.txt` 的完整 diff）：

```text
-pub fn coverage_lut(&self, color: [f32; 4]) -> Option<[u8; 256]> {
+pub fn coverage_lut(&self, color: [f32; 4], size_px: f32) -> Option<[u8; 256]> {
+pub fn srgb_compensation_for_size(&self, size_px: f32) -> f32 {
-pub fn tune_coverage(&self, cov: f32, color: [f32; 4]) -> f32 {
+pub fn tune_coverage(&self, cov: f32, color: [f32; 4], size_px: f32) -> f32 {
```

新增公共项：`TextRenderTuning::srgb_compensation`（字段，`Default` = 1.0）、
`TextRenderTuning::srgb_compensation_for_size`；`coverage_lut` / `tune_coverage` 增参数
（破坏性，按 `API_STABILITY.md` §四 重生成快照）。无新增 crate、无新依赖。

## 7. 三组颜色截图（亲自看过）

截图：`~/.local/state/kanesumi/tp-c4b/colors/{dark_on_light,light_on_dark,accent_on_light}-{old,new}.png`，
每张四行字号 12 / 16 / 20 / 26.67 px，中文与英文各一行；`old` = 补偿关 + contrast 0.2，
`new` = 本分支默认。

- **深字浅底**（`#1A1A1A` on white）：`new` 的 12 / 16 px 明显变实、笔画边缘不再发灰；
  20 px 变化较小，26.67 px 几乎一致。字形轮廓、字间距没有变化，没有加粗后的“糊边”。
- **浅字深底**（`#E8E8E8` on `#0F0F10`）：`new` 比 `old` **更细**（12 / 16 px 最明显），
  不是更粗 —— 补偿按 luma 翻成减薄方向，浅字没有被补成光晕或糊边。26.67 px 不变。
- **强调色字**（`#0078D4` on white）：`new` 的 12 / 16 px 略实，色相与饱和度不变，没有出现
  偏黑或彩边；26.67 px 不变。这组补的量比纯黑字小，符合「中间调对比低、补偿自动收敛」。

## 8. 改了哪些文件

- `kanesumi-canvas/src/glyph_layout.rs`：补偿公式、尺寸曲线、`coverage_lut`/`tune_coverage`
  增 `size_px`、单测（端点 / 单调 / 方向 / 尺寸收敛 / CPU→WGSL 逐值 / §112 守卫）。
- `kanesumi-render/src/cpu_raster.rs`：普通文本按 `style.size × scale`、富文本按
  `GlyphKey.size_bits` 取物理 em 建表（LUT 缓存键加字号）。
- `kanesumi-harness/src/render.rs`：`TextVertex` 增 `comp`（顶点属性 3）、`push_quad` 增参，
  `TEXT_SHADER` 加同一公式。
- `kanesumi-render/src/canvas_v2.rs` + `canvas_v2/shaders.wgsl.rs`：字形实例 `p.x` 携带有效强度，
  `CANVAS2_SHADER` 加同一公式。
- `kanesumi-harness/examples/{fw1_ramp,text_density,text_density_tx2}.rs`：**范围外但编译必需**
  —— 新字段使结构体字面量缺项；`fw1_ramp` 另加 `FW1_COMP` 便于开关对照，`text_density*`
  的实验臂显式 `srgb_compensation: 0.0` 保持旧行为。
- `docs/CANON_VS_TEMPORARY.md`：T53 / T54。
- `docs/API_SURFACE.txt`：按上表重生成。
- `docs/third_party/reports/tp-c4b.md`：本文件。

未改 `scripts/`（`kanesumi_ref/Cargo.lock` 被 cargo 顺带改写过，已 `git checkout` 还原，
最终 `git status` 无该路径）。

## 9. 四态

**✅ 实测通过**

- 1× 9 / 10.5 / 12 pt 中英文对 GTK 的墨量比进入 0.90–1.10（对 Qt 仅 10.5 en 1.106 略超）。
- CPU 与 GPU 同一公式：canvas 单测逐值对齐 CPU LUT 与 WGSL 转写；`golden_offscreen` 文字场景
  1× / 2× 的 CPU↔GPU 坏像素 0.027% / 0.006%。
- 2× 六行输出逐字节不变（静态字体开关补偿对照 + §112 守卫单测），fw1 标定不被改动。
- 浅字深底的补偿方向为「减薄」，三组颜色截图已亲自看过，无变粗 / 变糊。
- 全部验收命令退出码 0；触及文件无新增 clippy 告警。

**⚠️ 只做到「可解释的替代」**

- fw1 的绝对偏差没有用 NotoSansSC-VF 复跑（本机无此字体、网络不可达）；以「补偿恒为 0 →
  输出逐字节不变」论证，不是 VF 实测。
- 20 pt 的 0.95–1.10 与 §112 的冲突已定量证明，但**没有替用户取舍**；曲线 A 是守硬约束的解。

**❌ 没做**

- 1× 显著差异 ≤8% 未达（12.2–18.2%）。根因是 hinting / 相位：对 GTK `hintstyle=none`
  9 pt 中文只有 2.5%，但任务书明确不做 hinting，本卡不越界。
- 不做亚像素、不做 hinting（c4 §7 已排除）。

**🚫 已知不做**

- 半透明遮罩 / 矩形 / 圆角 / 亚克力仍走线性光（只补偿文字覆盖率）。
- 2× 屏幕整数倍率缺陷归 tp-a9，本书不改。

## 10. 需要用户裁定

1. **20 pt 与 §112 二选一**：要 1× 20 pt 进 0.95–1.10，必须把归零点推到 ≥ 27 px 附近
   （曲线 B 的六行 +7%…+26%），§112 的 ±2% 随即失效。本分支默认守 §112；若裁定改走
   曲线 B，只需改 `srgb_compensation_for_size` 的两个常量并重取六行标定。
2. **显著差异 ≤8% 的门**是否保留：它实际考的是 hinting / 亚像素相位，不做 hinting 就到不了；
   建议把该门改写成「对 GTK hintnone」或放宽，但这属验收门变更，不自行改。
