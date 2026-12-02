# tp-c3b：富文本样式补全 + GPU 路径出图

公共规矩见 `README.md`；分支与独占见 `BRANCHES.md`（L2 第 1 张，分支 `tp/c3b`）。Linux（要 GPU）。**新增公共项。**

## 为什么

`reports/tp-c3.md`：富文本只支持字号 / 字重 / 颜色 / 链接；斜体、删除线、背景高亮、行内代码没做——
办公 / 聊天 / 帮助页最常用的四种。GPU v1（`kanesumi-harness/src/render.rs`）与 CanvasV2 的富文本分支
只过了 `cargo check`，一次都没出过图；CanvasV2 每帧重排大段富文本。

## 做什么

1. `TextRun` 新增四种样式（字段或样式枚举，`#[non_exhaustive]` + 链式构造，照现有 `TextRun` 风格）：
   - **斜体**：字体有 italic 面就用，没有用合成斜切（斜率登记临时值）。
   - **删除线**：几何与下划线同一来源（T32 的取法），线位取字体 strikeout 度量，缺失时按 x-height 一半。
   - **背景高亮**：按每个视觉行上该 run 的塑形范围画底色，跨行断开；先画底色再画字。
   - **行内代码**：等宽字体链 + 浅底色 + 左右各 2 px 内衬（临时值），与周围文字基线对齐。
2. 三条渲染路径（CPU 光栅 / GPU v1 / CanvasV2）同源：同一 `layout_rich_text` 结果，不各自量。
3. CanvasV2 加富文本布局缓存：内容与宽度不变时不重排（键 = 内容指纹 + 约束宽度）。
4. `examples/rich_text.rs`（gallery）补一段覆盖四种样式的示例文字。

## 允许改动

`kanesumi-canvas/src/rich_text.rs`、`scene.rs`、`text.rs`（仅斜体面 / 等宽链查找）；`kanesumi-controls/src/rich_text.rs`；
`kanesumi-render/src/cpu_raster.rs`、`canvas_v2.rs`；`kanesumi-harness/src/render.rs`、`canvas_v2.rs`（仅富文本分支）；
`kanesumi-gallery/examples/rich_text.rs`。

## 验收

```text
cargo test -p kanesumi-canvas --lib
cargo test -p kanesumi-controls --lib
cargo test -p kanesumi-render --lib
cargo test -p kanesumi-element --test api_surface
cargo clippy -p kanesumi-canvas -p kanesumi-controls -p kanesumi-render -p kanesumi-harness --all-targets
```

- 单测：高亮跨行断开的矩形数；删除线 / 下划线几何同源；缓存命中时不重排（计数断言）。
- **三张图**：同一段示例文字分别用 CPU、GPU v1、CanvasV2 出图（`KANESUMI_RENDERER` 或现有开关），
  报告贴三张路径 + 两两像素差（差异像素占比与最大通道差）。GPU 路径出不了图就写清卡在哪，不得写通过。
  **调度者亲自看图。**
