# tp-c4：文字栅格化质量对拍（只交报告）

公共规矩见 `README.md`；分支与独占见 `BRANCHES.md`（L3 第 3 张，分支 `tp/c4`）。Linux。**不改产品代码。**
依赖 tp-a7。参照应用（GTK4、Qt6 的最小示例）要装包时**先问用户**。成书来源 `LATER.md` tp-c4。

## 为什么

P2 验收要求「与 GTK/Qt 同字号同字体的像素差」，至今没有数字。是否做 hinting / 亚像素由用户裁定，
裁定要数据。

## 做什么

1. 三个最小程序在同一合成器、同一倍率（1× 与 2× 各一轮）下渲染同一段文字：Kanesumi（`examples/rich_text.rs` 或新示例）、
   GTK4（`GtkLabel`）、Qt6（`QLabel`）。字体固定 Noto Sans CJK SC + Noto Sans，字号 9 / 10.5 / 12 / 15 / 20 pt，中英混排各一行。
2. 截图对齐裁切后给：逐字号像素差占比、最大通道差、笔画灰度直方图；小字号（≤ 10.5 pt）放大 400% 的并排图。
3. 记录三方各自的 hinting / 抗锯齿 / gamma 设置（fontconfig、GTK、Qt 的实际生效值），不猜，取不到写「未取到」。
4. 结论段给两到三个可选方案与代价，**不替用户选**。

## 允许改动

`scripts/field/raster_compare/`（新增：参照程序源码 + 对拍脚本）、`docs/third_party/reports/tp-c4.md`。
参照程序不进 workspace、不加依赖到 Kanesumi crate。

## 验收

```text
bash scripts/field/raster_compare/run.sh <持久输出目录>
```

报告附：数字表、并排图路径、三方设置表、方案对比。**调度者亲自看图。**
