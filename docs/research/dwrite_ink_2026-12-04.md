# 2× 文字浓度改以 DirectWrite 为基准（2026-12-04）

上位：Ether `docs/DECISIONS_2026-12-04.md` §1（用户同意把 2× 标定基准由 Chrome 期望图换成 DirectWrite）。
前作：`docs/research/dark_ink_2026-12-04.md`（字迹偏淡根因）、`docs/third_party/reports/tp-c4b.md`（1× 补偿）。

## 结论

1. 改前 Kanesumi 2× 的墨量只有 DirectWrite（同字体）的 **0.83–0.90**（浅色），深色为 1.01–1.08。
2. DirectWrite 下 Noto Sans SC 与微软雅黑 UI 六行墨量相差 ≤ 6%（雅黑略重），§112「字重与雅黑 UI 等同」
   与「渲染贴近 DirectWrite」指向同一处。雅黑与 Noto 的差来自字形设计，不该由光栅参数吸收，
   故标定对象取 **DirectWrite 渲染的同一个 Noto**，雅黑只作旁证。
3. 新档：大字号区（物理 em ≥ 24 px）`gamma_large = 1.37`、亮度系数 **−0.64**（旧 +0.30），contrast 0.2；
   小字号区（≤ 16 px）原样，中间按 tp-c4b 补偿同一条曲线过渡。登记 `CANON_VS_TEMPORARY.md` T75。
4. 验收（Kanesumi / DirectWrite Noto 墨量比，行序 Header 34 / Title 28 / Subtitle 20 / Base 15 / Body 14 / Caption 12）：

| 场景 | 改前 | 改后 |
|---|---|---|
| 2× 浅 | 0.898 0.873 0.897 0.904 0.858 0.830 | **1.001 0.999 1.003 0.988 0.997 1.006**（±1.2%） |
| 2× 深 | 1.032 1.060 1.027 1.011 1.062 1.080 | **1.011 1.017 0.985 0.978 1.011 1.021** |
| 1× 浅 | 0.817 0.749 0.920 0.986 0.919 1.042 | 1.007 0.974 0.987 0.986 0.919 1.042 |
| 1× 深 | 1.088 1.067 0.983 0.857 0.776 0.726 | 1.030 0.981 0.964 0.857 0.776 0.726 |

   1× 的 Base / Body / Caption（物理 ≤ 16 px）按设计逐值不变；1× 深色小字仍偏淡（0.73–0.86），
   即 dark_ink 待拍板 B（1× 小字浅字「减薄」方向），本次未动。

## 为什么亮度系数要翻号

只调 gamma（系数仍 +0.30）时，能让 2× 浅色贴上 DirectWrite 的 gamma ≈ 2.0 会让深色重到 1.10–1.21：
旧系数让浅字深底得到更大的 gamma，而 DirectWrite 恰好相反（深字浅底更浓）。对浅、深 12 行联合扫描
`gamma_large × 系数`，最优点 1.37 / −0.64：浅字有效 gamma ≈ 0.93、深字（#1A1A1A）≈ 1.72。
深色六行之间本身有约 4% 的离散（Subtitle / Base 偏低、Title / Caption 偏高），最大偏差下限约 2%。

## 方法

- **DirectWrite 基准**：`dwrite_ink_2026-12-04/probe/`（C# + Vortice.Direct2D1 3.8.3，Windows 上 `dotnet run -- <out> [dpi]`）。
  D2D WIC 渲染目标、192 DPI（1× 对照 96 DPI）、`TextAntialiasMode.Grayscale`、默认渲染参数 —— UWP XAML
  TextBlock 的文字路径。六行与颜色同 Ether `docs/research/fw1/ramp.py` / fw1 标定（#1A1A1A on #FFFFFF；深色
  #FFFFFF on #000000）。
- **wght 800 陷阱**：本机 `NotoSansSC-VF.ttf` 命名实例只有 100/300/350/400/500/700/900，按字重匹配时 800 落到
  900（Base 行因此多出 7%）。探针对 Noto 用 `IDWriteTextLayout4.SetFontAxisValues` 直接取 wght 轴值，与
  Kanesumi / Chrome 的连续实例化同口径。雅黑用真实 Light / Regular / Bold 字面。
- **Kanesumi 侧**：`kanesumi-harness/examples/fw1_ramp.rs`（CPU 光栅；`FW1_SCALE=1` 出 1×，`FW1_DARK=1` 出深色，
  `FW1_GAMMA_LARGE` / `FW1_SLOPE_LARGE` 覆盖大字号档，设 `FW1_GAMMA` 走分档前公式），字体用与 Windows 同一个
  `NotoSansSC-VF.ttf`。GPU 两条管线由 `gpu_formula_matches_cpu_lut` 与 `golden_offscreen` CPU/GPU 对拍守住同值。
- **墨量口径**：`dwrite_ink_2026-12-04/dw_compare.py`，与 fw1 `tune_compare.py` 的 `measure_ours` 相同；深色先反相。
- 基准图入库：`dwrite_ink_2026-12-04/dw/`（2×）、`dw1x/`（1×），各四组 `{noto,yahei}-{light,dark}`。

## 复现

```bash
# Windows（探针）
dotnet run --project docs/research/dwrite_ink_2026-12-04/probe -- out 192
# Arch（Kanesumi 六行 + 比较）
KANESUMI_TEST_FONT=<NotoSansSC-VF.ttf> cargo run --release -p kanesumi-harness --example fw1_ramp -- out/k-light
python3 docs/research/dwrite_ink_2026-12-04/dw_compare.py docs/research/dwrite_ink_2026-12-04/dw out/k-light
```

全部中间产物（扫描各档、验收矩阵、对照图 `compare-2x.png`）：t14p Arch `~/.local/state/kanesumi/dwrite-ink-20261204/`。

## 未覆盖

- 色块底（非纯黑白底）上的文字、Noto 以外的字体、六行以外的字号未单独对拍。
- 探针用默认渲染参数；XAML 实际取显示器的 ClearType 调谐参数，在调过 ClearType 的机器上会有差异。
