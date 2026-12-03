# tp-c4b：文字覆盖率 sRGB 等效补偿

公共规矩见 `README.md`；分支 `tp/c4b`，自 `origin/main` 拉出。L2 文本道，Linux（要 GPU）。
依据：`THIRD_PARTY_PLAN.md` §〇-2 第 6 条（用户 2026-12-03 选 tp-c4 §7 方案 2），根因与数字见 `reports/tp-c4.md` §1 / §6。

## 为什么

1× 下 9–12 pt 的文字墨量只有 GTK 的 54–72%、Qt 的 47–74%。原因是 CPU 路径的 `blend_px`
（`kanesumi-render/src/cpu_raster.rs:102`）和 GPU 文字 shader 都在线性光空间混合覆盖率，抗锯齿边缘的中间值因此偏亮；
小字号的笔画大部分是边缘像素，所以显得淡。用户选的修法是**只补偿文字覆盖率**，半透明遮罩和非文字图元的线性光语义不变。

## 设计约束

1. 补偿发生在覆盖率**进混合之前**，与 `TextRenderTuning` 的 contrast / gamma 在同一个位置
   （CPU：`cpu_raster::blit_coverage` 的 `coverage_lut`；GPU：`TEXT_SHADER` 的 `tune_coverage`）。两条路径用同一条公式，
   公式只写一处（`kanesumi-canvas/src/glyph_layout.rs`），GPU 那边由同一组常量生成或逐项对齐，
   并加一条测试比对两边的查表结果。
2. 补偿量按**物理像素 em 尺寸**收敛：1× 小字号补偿最强，物理 em 越大越弱，大到一定程度归零。
   这样 2× 会自然少补，不会把大字压得过黑。曲线形状由实测标定，不拍脑袋取值。
3. **不得推翻 Ether 裁定 §112**：contrast 0.2 是对着 `docs/research/fw1/TUNE.md` 的六行字重表（2×）标定的，
   当时偏差在 ±2% 以内。重新标定后 2× 这六行的偏差仍要在 ±2% 以内。做不到 → 停下，在报告里给出两组数字，
   由用户裁定，不要自己取舍。
4. 文字颜色与背景的组合要覆盖：深字浅底、浅字深底、强调色字。浅字深底在线性光下本来就不亮，
   补偿不能让它变粗变糊；浅字的补偿方向要单独验证（必要时按文字亮度分档，参考现有 `gamma_eff` 按 luma 的做法）。

## 做什么

1. 在 `glyph_layout.rs` 实现补偿函数与参数（并入 `TextRenderTuning`，或新增字段，`Default` 为新生产值），
   CPU 与 GPU 两条路径都接上。
2. 用 L3 现成的对拍脚本标定：`bash scripts/field/raster_compare/run.sh <OUT>`，**只读用**，不改脚本。
   目标带：1× 下 9 / 10 / 11 / 12 pt 中英文行墨量比（对 GTK）落在 0.90–1.10；20 pt 在 0.95–1.10；
   1× 下与 GTK 的「显著差异」（通道差 > 64）≤ 8%。达不到要写明差多少、卡在哪。
3. 复跑 fw1 六行表的度量，给出新旧两组偏差。
4. 重取仓内受影响的文字像素基线（`tests/` 下的快照或 golden）。每一张基线替换都在报告里列出旧值 / 新值的墨量，
   **只允许因补偿而变**；有基线因为别的原因变化 → 停下，查清楚再说。
5. `docs/CANON_VS_TEMPORARY.md` 在 L2 段（T50–T59）登记补偿曲线的取值和来源。

## 不做什么

- 不改非文字的混合（矩形、圆角、遮罩、亚克力仍走线性光）。
- 不做 hinting，不做亚像素（c4 §7 已排除）。
- 不修 harness 不采纳整数输出倍率的问题（另立 L1 书 tp-a9）；2× 数字沿用 c4 的离屏快照口径。
- 不改 `scripts/field/`（L3 独占）。

## 允许改动

`kanesumi-canvas/src/glyph_layout.rs`、`kanesumi-render/src/{cpu_raster.rs,canvas_v2/**}`、`kanesumi-harness/src/render.rs`、
受影响的测试基线文件、`docs/CANON_VS_TEMPORARY.md`（T50–T59）、`docs/API_SURFACE.txt`、`docs/third_party/reports/tp-c4b.md`。

## 验收

```text
cargo test -p kanesumi-canvas -p kanesumi-render -- --test-threads=1
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo test -p kanesumi-controls -- --test-threads=1
bash scripts/field/raster_compare/run.sh ~/.local/state/kanesumi/tp-c4b/<日期>    # 退出码 0，附 summary.txt 关键行
cargo run -p kanesumi-element --example api_surface
cargo clippy -p kanesumi-canvas -p kanesumi-render -p kanesumi-harness --all-targets
```

报告：给出补偿前后逐字号墨量比的对照表（1× / 2×，中 / 英，对 GTK 和 Qt）；fw1 六行偏差的新旧对照；
深字浅底、浅字深底、强调色三组的截图路径，**亲自看过**并写下观感；四态分开写。
