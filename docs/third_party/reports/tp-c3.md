# tp-c3：富文本片段（2026-12-02）

> 用户 2026-12-02 裁定「富文本本期做，按默认」；本期切片按 `THIRD_PARTY_PLAN.md` §Ⅲ P2 的
> 「一段文字多种字号 / 字重 / 颜色 / 链接」落地。只读，不做富文本编辑。

## 1. 结论

富文本从场景命令到三个渲染后端、控件与快照全链路打通：多 run 字号 / 字重 / 颜色混排、
跨 run 换行、行高取该行最大字号、对齐、`max_lines` 省略号、链接下划线 + 点击动作。
CPU 光栅已出图并亲自看图；GPU v1 与 CanvasV2 只到编译与单测，未在真机 GPU 会话截图。

## 2. 验收命令与结果

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `cargo test -p kanesumi-canvas --lib` | 0 | 143 passed；含 6 条富文本排版测试 |
| `cargo test -p kanesumi-render --lib` | 0 | 55 passed；含 CPU 逐 run 颜色 + 下划线像素测试 |
| `cargo test -p kanesumi-controls --lib` | 0 | 1068 passed；含量测 / 链接命中 2 条 |
| `cargo test -p kanesumi-element --lib` | 0 | 146 passed |
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 1 | 271 passed / 1 failed（既有 `font_mmap`，与本次无关） |
| `cargo test -p kanesumi-element --test api_surface` | 0 | 1 passed（快照纯新增 16 行） |
| `cargo clippy -p kanesumi-canvas -p kanesumi-render -p kanesumi-controls --all-targets` | 0 | 本次新增行无告警；既有 `identity_op` 不计 |
| `cargo run -p kanesumi-gallery --example rich_text -- --snapshot … 1` | 0 | 640×420 PNG 已出并看图 |

截图：`/home/rain/.local/state/kanesumi-rich-text.png`（深色）。图里可见蓝色副标题、白色正文、
两条链接下划线、跨行换行，以及第三张卡两行后的「…」。

## 3. 改动与新增公共项

**新增公共项**（已并入 `docs/API_SURFACE.txt`）：

- `kanesumi_canvas::TextRun`（`new` / `with_underline` / `with_link`）
- `SceneCommand::RichText { runs, rect, align, wrap, max_lines, overflow }` 与 `Scene::rich_text`
- `layout_rich_text` / `measure_rich_text`（含 `RichTextMetrics`）
- `RichGlyph` / `RichUnderline` / `RichLinkSpan` / `RichTextLayout`
- `kanesumi_controls::MetroRichTextBlock`（`new` / `with_align` / `single_line` / `with_max_lines` /
  `with_overflow` / `links`）与 `LinkActivated`

**文件**：

- 排版：`kanesumi-canvas/src/rich_text.rs`（新）、`scene.rs`、`glyph_layout.rs`、`word_wrap.rs`、`lib.rs`
- 渲染：`kanesumi-render/src/cpu_raster.rs`、`canvas_v2.rs`、`kanesumi-harness/src/render.rs`
- 几何 / 平移：`element/src/tree.rs`、`element/src/testing.rs`、`harness/src/tree_host.rs`、
  `harness/src/testing.rs`、`harness/src/client_chrome.rs`、`harness/src/platform/layers.rs`
- 控件：`kanesumi-controls/src/rich_text.rs`（新）、`lib.rs`
- 演示：`kanesumi-gallery/examples/rich_text.rs`（新）、`kanesumi-gallery/src/app.rs` Animation 页富文本段
- 文档：`docs/API_SURFACE.txt`、`docs/ROADMAP_ACTIVE_2026-12-01.md`、`docs/CANON_VS_TEMPORARY.md`（T32）

## 4. 四态

- ✅ **实测通过**：排版（颜色 / 行高 / 链接合并 / 省略 / 硬断 / 右对齐）、CPU 光栅逐 run 颜色与
  下划线像素、控件量测与链接点击、API 闸门。
- ⚠️ **只编译或没测**：GPU v1（`render.rs`）与 CanvasV2 的富文本分支只过 `cargo check`/`clippy`，
  未在真机 GPU 会话截图；Gallery Animation 页已有富文本段（同批加入），另有独立
  `examples/rich_text.rs` 用于无头快照。
- ❌ **没做**：斜体 / 删除线 / 背景高亮 / 行内代码；跨 run 选区与富文本复制；Tab 聚焦链接；
  RTL 段落；与 GTK/Pango、Qt 的像素对拍数字；下划线几何仍按视觉取值（T32）。
- 🚫 **已知不做**：富文本编辑（本期只读）。

## 5. 风险与后续

- 下划线粗细与基线偏移是临时值（`size × 0.06`、`descent × 0.55`），已登记 T32。
- 链接命中区用 token 量测宽度，与塑形 advance 有亚像素差；当前误差 < 1 px，后续可统一到
  `layout_rich_text` 的塑形结果。
- CanvasV2 本期未做富文本布局缓存；大段富文本走该后端会每帧重排。
