# tp-c4：文字栅格化质量对拍（2026-12-02）

> 基于 tp/a8（未合入）。分支 `tp/c4`。机器：Arch Linux x86_64（Linux 7.3.6-arch1-2），
> rustc 1.95.0，GTK 4.24.2 / Pango 1.58.2 / Cairo 1.18.6、Qt 6.12.1、fontconfig 2.18.4、
> sway 1.12 / grim 1.5.0、Noto Sans CJK 20240730 + Noto Sans 2026.12.01。
> 本机有一个正在使用的 Plasma Wayland 会话，全程未碰：合成器无头起、应用 `env -i`，
> 只给自己案例的 `HOME` / `XDG_*` / `WAYLAND_DISPLAY`（同 tp-a7 §1 的纪律）。
> 输出（报告里的 `<OUT>`）：`~/.local/state/kanesumi/tp-c4/2026-12-02/`。

## 1. 结论

**三方字号、字面与行宽一致，但 Kanesumi 的屏幕字形明显偏淡；根因不是 hinting，而是覆盖率做了
线性光混合再 sRGB 编码。** 1× 下 9–12 pt 的墨量只有 GTK 的 54–72%、Qt 的 47–74%，
20 pt 收敛到 79–82%；2×（离屏快照）9 pt 已到 76–83%。把 GTK/Qt 强制成 `hintstyle=none`
只让墨量变 4–10%，说明 hinting 不是主因。

- 1× 9 pt：Kanesumi vs GTK 差异 31.4–52.1%（其中通道差 >64 的「显著差异」13.7–28.0%），
  vs Qt 34.0–57.1%（显著 14.3–30.0%）；GTK vs Qt 的显著差异只有 1.9–6.1%。
- 1× 20 pt：Kanesumi vs GTK 显著差异降到 8.3–13.8%，墨量比 0.79–0.82。
- 2× 9 pt：Kanesumi vs GTK 显著差异 8.9–16.4%，墨量比 0.76–0.83；20 pt 墨量比 0.90–0.91。
- 行宽差：1× 下绝大多数 ≤2 px；唯一较大的是 20 pt 英文 Qt 比 Kanesumi 宽 6 px（1.2%，
  2× 同行为 10 px / 1.0%），来自 hinted advance 取整，不是字体或字号错。
- **三方都是灰度抗锯齿、都没有开亚像素**（截图逐像素 R=G=B，最大通道间差 0）。

**2× 轮有一个阻塞**：无头 sway `scale=2` 时，Kanesumi harness 仍按 `scale=1` 光栅，
合成器把 1× 缓冲放大（截图上每个 2×2 块 100% 完全同色，`kanesumi-screen-2x.png`）；
GTK/Qt 是真 2×。2× 的 Kanesumi 数字因此改用**同一引擎的离屏快照**（`snapshot` 按 scale 光栅），
1× 处已核对快照与屏幕逐行墨量相同（9 pt 中文行 281 vs 280 px²）。这是产品侧缺陷，
记在 §8，本卡不改产品代码。

## 2. 验收命令与结果

```text
export CARGO_TARGET_DIR=/home/rain/kt/target-l3c
bash scripts/field/raster_compare/run.sh ~/.local/state/kanesumi/tp-c4/2026-12-02   # 退出码 0
cargo test -p kanesumi-element --test api_surface                                  # 1 passed
```

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `bash scripts/field/raster_compare/run.sh <OUT>` | 0 | 1×/2× 各 3 方 + 1× 两条 hintnone 对照；`[analyze] 完成` |
| `cargo test -p kanesumi-element --test api_surface` | 0 | `1 passed`（没有新增公共项，快照未变） |

脚本可重复跑：`run.sh` 会重编参照程序、重起无头 sway、重截 8 张图并重算全部指标；
同一输入下指标逐行可复现（本卡连续跑 4 次，文字带数量恒为 10/10）。

## 3. 方法与口径

- 同一合成器、同一倍率：每个倍率起一次 sway（`WLR_BACKENDS=headless WLR_RENDERER=pixman`），
  三方向**同一个 sway 会话**依次全屏（`fullscreen enable`），`grim -o HEADLESS-1` 抓整屏。
  1× 输出 1000×760、2× 输出 2000×1520 / `scale 2`。
- 文字：中文行「跨桌面字体栅格质量对拍」、英文行「Quick brown fox jumps over 13 lazy dogs.」；
  字号 9 / 10.5 / 12 / 15 / 20 pt，每字号中文、英文各一行（共 10 行）。
- 字体：三方都固定 `Noto Sans CJK SC`（拉丁也取该字面的拉丁字形，与 Kanesumi 默认字体链同源）；
  实际文件 `NotoSansCJK-Regular.ttc`（SC 集合）。底白字黑，不继承桌面主题。
- 字号换算：GTK/Qt 用 pt；Kanesumi 的 `TextStyle::size` 是逻辑 px，按 96 dpi 取
  `pt × 4/3`（9→12、10.5→14、12→16、15→20、20→26.67 px），截图行宽验证一致（见 §1）。
- 判读（`analyze.py`）：按行投影切出 10 条墨迹带 → 每方按自身墨迹包围盒紧裁 → 在 ±3 px 内
  做整数平移配准（最小化墨迹平均绝对差）→ 计通道差。
  「差异」= 任一 RGB 通道差 > 8，「显著差异」= > 64；分母分别给并集矩形与并集墨迹。
  配准量本身也记录在 `summary.txt`，它是「基线/步进相位差」的可读来源。
- 直方图：墨迹像素（灰度 < 245）的 16 bin 灰度分布，逐行逐方写在 `histograms.csv`。

## 4. 逐字号数字

差异/显著差异是中文行与英文行的区间（`summary.txt` 有逐行全表）。墨量 = Σ(255−灰度)，
与裁切框大小无关。

| 倍率 | pt | K vs GTK 差异 / 显著 | K vs Qt 差异 / 显著 | GTK vs Qt 显著 | 墨量 K/G, K/Q |
|---|---|---|---|---|---|
| 1× | 9 | 31.4–52.1% / 13.7–28.0% | 34.0–57.1% / 14.3–30.0% | 1.9–6.1% | 0.54–0.62, 0.47–0.62 |
| 1× | 10.5 | 30.4–63.1% / 14.5–27.6% | 31.5–59.1% / 15.3–34.5% | 12.7–28.4% | 0.59–0.64, 0.51–0.65 |
| 1× | 12 | 27.7–55.1% / 13.0–30.2% | 26.5–52.9% / 12.4–19.3% | 14.1–26.1% | 0.63–0.72, 0.61–0.74 |
| 1× | 15 | 22.2–43.1% / 10.0–22.0% | 22.1–44.9% / 9.0–26.2% | 8.0–13.0% | 0.70–0.78, 0.73–0.83 |
| 1× | 20 | 17.7–30.9% / 8.3–13.8% | 29.7–44.0% / 21.6–28.5% | 21.9–28.2% | 0.79–0.82, 0.80–0.91 |
| 2× | 9 | 20.2–38.1% / 8.9–16.4% | 23.7–43.6% / 12.8–24.0% | 9.7–11.8% | 0.76–0.83, 0.65–0.71 |
| 2× | 10.5 | 16.9–33.7% / 9.2–18.0% | 20.3–38.4% / 11.2–19.4% | 11.4–22.5% | 0.79–0.86, 0.69–0.76 |
| 2× | 12 | 15.5–28.4% / 7.2–15.6% | 16.0–34.0% / 8.4–17.2% | 8.8–11.2% | 0.80–0.90, 0.74–0.80 |
| 2× | 15 | 13.0–26.9% / 7.0–14.2% | 13.8–25.4% / 7.0–7.9% | 8.5–15.2% | 0.85–0.86, 0.86–0.86 |
| 2× | 20 | 9.3–20.9% / 4.3–9.7% | 24.3–32.4% / 20.1–22.7% | 20.5–20.6% | 0.90–0.91, 0.89–0.94 |

最大通道差：绝大多数组合都是 255；没到 255 的只有 1× 15 pt 中文对 GTK（231）、
1× 20 pt 中文对 GTK（238）、2× 10.5 pt 中文对 GTK（250）（个别像素在平移残差里一边全黑
一边全白）。这项在亚像素相位差下会饱和，读差异趋势请看「显著差异」与墨量比。

笔画灰度（1× 中文行；`>=160` 为浅边、`<32` 为近黑）：

| pt | 渲染 | 墨迹像素 | 平均灰度 | <32 | >=160 |
|---|---|---|---|---|---|
| 9 | Kanesumi | 834 | 169.8 | 3.7% | 65.5% |
| 9 | GTK | 931 | 112.1 | 9.7% | 30.9% |
| 9 | Qt | 1110 | 119.0 | 25.3% | 41.2% |
| 20 | Kanesumi | 3238 | 100.9 | 42.4% | 37.9% |
| 20 | GTK | 3421 | 69.7 | 52.0% | 19.4% |
| 20 | Qt | 3629 | 82.8 | 42.8% | 25.4% |

## 5. 三方实际生效的设置

| 项 | fontconfig | GTK4 / Pango | Qt6 | Kanesumi |
|---|---|---|---|---|
| 字体匹配 | `Noto Sans CJK SC` → `NotoSansCJK-Regular.ttc`，Regular | 同左 | 同左（`QFontInfo.family=Noto Sans CJK SC`） | 同左（主字面 + SC 集合标签） |
| hinting | pattern `hintstyle=1`（slight） | `gtk-xft-hinting=-1`、`hintstyle=0` = **未覆盖，继承 fontconfig（slight）** | `QFont::hintingPreference=0`（PreferDefaultHinting）；`styleStrategy=0x1` = 继承 fontconfig（slight） | **无**：`ab_glyph_rasterizer` 轮廓覆盖率光栅 |
| 抗锯齿 | `antialias=True` | 继承 fontconfig；GSK 走 cairo | 继承 fontconfig | 灰度覆盖率（无子像素） |
| 亚像素 | `rgba` 键不存在 → **未取到** | 截图实测 R=G=B（无子像素） | 截图实测 R=G=B（无子像素） | 无 |
| gamma / 覆盖率 | —（fontconfig 无此旋钮） | 无显式设置；**未取到** | 无显式设置；**未取到** | `TextRenderTuning::default`：contrast 0.2、gamma 1.0；黑字 luma=0 时 `gamma_eff=0.85`；stem/outline 加粗均关 |
| 混合语义 | — | sRGB 空间直接混合（GTK hintnone 墨量 500 ≈ 原始覆盖率 501） | sRGB 空间混合 + 额外加黑（hintnone 仍 537，见 §6） | **线性光混合再 sRGB 编码**（见 §6） |
| DPI / 倍率 | pattern 里 `dpi=75`、`size=12`、`pixelsize=12.5` | Pango resolution 96；Qt logical dpi 96、9 pt → 12 px | 同左；DPR 1×=1.000、2×=2.000 | 9 pt→12 px；1× 屏幕 1×、2× 见 §1 的缺陷 |
| GtkSettings 其他 | — | `gtk-font-name=Adwaita Sans 11`（页面不消费）、xft-* 全未设 | — | — |

**未取到**（不猜）：`pango_cairo.font_options`（PangoContext 返回 NULL）、fontconfig 的
`rgba`（pattern 无该键）、GTK/Qt 的显式 gamma 旋钮（两者不暴露）、Qt 在 hintnone 之上仍多出
7% 墨量的具体来源（FreeType stem darkening 与 hint 档位之外的差异，本轮未定位）。
`fc-match` 的 `dpi=75` 是 pattern 默认值；实际字形像素由 96 dpi 换算，已由 Qt
`pixel_size=12` 与截图字宽交叉验证。

## 6. 根因：线性光混合，不是 hinting

9 pt 中文行的墨量可以逐项对上（单位 px²，`mass/255`）：

| 环节 | 墨量 | 说明 |
|---|---|---|
| Kanesumi 引擎原始覆盖率 | 501 | `TextEngine::rasterize_glyph` 位图字节直接加总 |
| 过 Kanesumi 覆盖率表（contrast 0.2） | 449 | 黑字 luma=0 → `gamma_eff=0.85`，再 ×1.2 对比 |
| **Kanesumi 线性光混合模型** | **280** | `decode(白) × (1−cov)` → `encode`；**屏幕实测 280、快照 281** |
| GTK，hintnone | 500 | 与原始覆盖率相同 → sRGB 空间直接混合 |
| GTK，slight hinting（默认） | 523 | hinting 只加 4.4% |
| Qt，hintnone | 537 | Qt 在 hintnone 上仍比原始覆盖率多 7% |
| Qt，slight hinting（默认） | 594 | 比 GTK 默认多 18% |

即：Kanesumi CPU 路径对**非不透明覆盖率**走 `srgb_decode → 线性混合 → srgb_encode`
（`kanesumi-render/src/cpu_raster.rs` `blend_px`，注释写明复刻 GPU shader 语义），
GTK/Cairo 与 Qt 在 sRGB 空间直接 lerp。线性光混合在 AA 边缘给出更亮的中间值，
小字号笔画大部分是边缘像素，于是整行看起来淡一半；字号越大、内部满覆盖像素越多，差距越小。
把 GTK/Qt 的 hinting 关掉几乎不改变这个结论，所以「给 Kanesumi 加 hinting」不是对症的杠杆。

## 7. 可选方案与代价（不替用户选）

1. **不改，保留线性光混合。** 代价 0；事实是 9–12 pt 的中英文比 GTK/Qt 淡 30–50%，
   与原生应用同屏并排可见。若接受「Kanesumi 文字更轻」作为风格，这是最省的一条。
2. **只对文字覆盖率做 sRGB 等效补偿。** 在覆盖率进混合前按 γ≈1/2.2 反演（或对小字号走
   一条随字号衰减的补偿曲线），让 AA 边缘的中间值与 GTK/Qt 对齐。代价：CPU 与 GPU 两条
   渲染路径都要改、`TextRenderTuning` 的 contrast 旋钮要重标定（现有 0.2 是按旧混合语义调的），
   全部文字截图基线要重取；20 pt 已接近 GTK，补偿必须按字号收敛，否则大字会过黑。
3. **把文字混合改成 sRGB 空间直接混合（放弃线性光正确的语义）。** 与 GTK/Qt 同语义、
   最省心地贴近；代价与 2 相同，且会改变所有半透明文字/遮罩的观感，影响面比 2 大。

**亚像素不是一条可选项**：本轮三方实测都是灰度 AA（R=G=B），Wayland 会话也没有子像素
几何信息；引入亚像素要另做 RGB 条纹与合成器侧配合，收益在本机不存在。

## 8. 未做 / 边界

**✅ 实测通过**

- 1× 三方同合成器同倍率截图；2× 的 GTK/Qt 同合成器真 2×；10 条文字带每次都能稳定切出。
- 逐字号差异 / 显著差异 / 最大通道差 / 墨量 / 灰度直方图；≤10.5 pt 的 400% 三方并排图。
- 三方设置实取（fontconfig / GtkSettings / QFont + fontconfig pattern），缺失项逐条写「未取到」。
- 根因闭环：引擎覆盖率 → 覆盖率表 → 线性混合模型 = 280，与屏幕 280、快照 281 三方吻合。

**⚠️ 只做到「可解释的替代」**

- 2× 的 Kanesumi 用离屏快照代替合成器截图（原因与证据见 §1/§8 的 scale 缺陷）。
  1× 处已验证快照与屏幕同墨量，但严格说 2× 不是「同一合成器」那一轮。
- Kanesumi 用 CPU 渲染路径（`KANESUMI_RENDERER=cpu`）；GPU 路径没有实拍。CPU/GPU 的
  文字覆盖率与混合语义按代码同源（`blend_px` 注释声明复刻 shader），但未做 GPU 截图验证。

**❌ 没做**

- 20 pt 以上、字重（Light/Bold）、CJK 标点 / 假名 / 阿拉伯等脚本族的对拍。
- 逐字形轮廓对比（本轮是整行像素，含步进相位；配准只到整行整数平移）。
- Qt 额外加黑来源的定位（见 §5 未取到）。

**🚫 范围外发现（只记录，未动）**

- **harness 未采纳整数输出倍率**：无头 sway `scale=2` 时日志为
  `harness 主表面：逻辑 1000x760，scale 1，buffer 物理 1000x760`，截图 `kanesumi-screen-2x.png`
  的 2×2 块同色率 = 100%（`metrics.json` → `scale_probe`）。GTK/Qt 同会话 DPR=2。
  属 L1 `kanesumi-harness/src/platform.rs` 的 scale 事件路径，本卡不改。
- Qt 在 `hintstyle=none` 下仍比原始覆盖率多 7%、默认档多 18%，与 GTK 的 0%/4% 不同；
  像 FreeType stem darkening 一类的差异，未深挖。

## 9. 改动文件与产物

新增（只此一处，加本报告）：

| 文件 | 性质 |
|---|---|
| `scripts/field/raster_compare/run.sh` | 无头 sway 编排、三方全屏截图、hintnone 对照、倍率缺陷探针 |
| `scripts/field/raster_compare/analyze.py` | 切行 / 配准 / 差异 / 直方图 / 400% 并排图 |
| `scripts/field/raster_compare/gtk_ref.c` | GTK4 `GtkLabel` 参照程序（含 `--settings`） |
| `scripts/field/raster_compare/qt_ref.cpp` | Qt6 `QLabel` 参照程序（含 `--settings`） |
| `scripts/field/raster_compare/kanesumi_ref/{Cargo.toml,src/main.rs}` | 独立 crate（`[workspace]` 空表，不进主 workspace；path 依赖本仓 crate，不给产品加依赖）。含 `--settings`、`--snapshot`、`--glyph-check` |
| `docs/third_party/reports/tp-c4.md` | 本报告 |

**新增公共项：无。** `cargo test -p kanesumi-element --test api_surface` 1 passed，
`docs/API_SURFACE.txt` 未变。未改任何产品代码、STATE / ROADMAP / BRANCHES / tasks/README。

≤10.5 pt 的 400% 并排图（调度者看图用）：

```text
<OUT>/compare/zoom-9pt-zh-1x.png      <OUT>/compare/zoom-9pt-en-1x.png
<OUT>/compare/zoom-10.5pt-zh-1x.png   <OUT>/compare/zoom-10.5pt-en-1x.png
<OUT>/compare/zoom-9pt-zh-2x.png      <OUT>/compare/zoom-9pt-en-2x.png
<OUT>/compare/zoom-10.5pt-zh-2x.png   <OUT>/compare/zoom-10.5pt-en-2x.png
```

其余产物：`<OUT>/summary.txt`（逐行全表）、`metrics.json`（机器可读，含配准量与
`scale_probe`）、`histograms.csv`、`crops/{1x,2x}/`（每行逐方紧裁）、`shots/`（8 张主截图 +
`kanesumi-screen-2x.png` 缺陷证据 + `kanesumi-snap-1x.png` 代理校验）、`settings/`（三方原始设置）、
`logs/`（sway / 应用 / grim）。
