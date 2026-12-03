# tp-c3b：富文本样式补全 + GPU 路径出图（2026-12-02）

> 分支 `tp/c3b`（基于 origin/main `2c9b73d`）。机器：Arch Linux · Plasma Wayland ·
> Intel ARL 集显（Mesa 26.3，Vulkan/GL 可用）。只做本张书，未续 tp-c3c。

## 1. 结论

富文本补齐斜体 / 删除线 / 背景高亮 / 行内代码四种样式，CPU 光栅、GPU v1（MSAA 4）与
CanvasV2 三条路径消费同一条 `layout_rich_text` 结果并各自出图；CanvasV2 新增富文本布局
缓存（内容指纹 + 约束宽度），命中不重排。三张图已亲自看图确认四种样式都在。

## 2. 验收命令与结果

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `cargo test -p kanesumi-canvas --lib` | 0 | `test result: ok. 148 passed; 0 failed`（原 143，新增 5 条） |
| `cargo test -p kanesumi-controls --lib` | 0 | `test result: ok. 1076 passed; 0 failed`（原 1072，新增 1 条） |
| `cargo test -p kanesumi-render --lib` | 0 | `test result: ok. 56 passed; 0 failed`（原 55，新增 1 条） |
| `cargo test -p kanesumi-element --test api_surface` | 0 | `test result: ok. 1 passed; 0 failed` |
| `cargo clippy -p kanesumi-canvas -p kanesumi-controls -p kanesumi-render -p kanesumi-harness --all-targets` | 0 | 117 条既有告警；本次改动文件仅剩 `cpu_raster.rs:1946` 的既有 `identity_op`，无新增 |

新增单测对应任务书三条要求：

- **高亮跨行断开**：`highlight_breaks_per_visual_line`（窄框换行后 `backgrounds` 行数 ≥ 2，
  且每行只有一块：纵向起点去重后条数相等）。
- **删除线 / 下划线几何同源**：`strikeout_and_underline_share_geometry`（同粗、同 x、同宽；
  删除线中心在基线上方、下划线顶边在下方）。两条线都经 `rule_geometry` + `rule_rect` 产出。
- **缓存命中不重排**：`rich_cache_hit_does_not_relayout`（同内容同约束第二次调用
  `misses() == 1`、`hits() == 1`；改约束宽度后 `misses() == 2`）。
- 另加：合成斜切（无斜体面时位图变宽、缓存键置位）、真斜体面优先、等宽链与代码内衬。

未跑 `cargo test -p kanesumi-harness`：`BRANCHES.md` §五要求同机多道不同时跑该包测试
（诊断日志路径共享，已知并行互踩）；本张书的门也不含它。

## 3. 改动文件与新增公共项

**公共 API**（`docs/API_SURFACE.txt` 已重新生成，diff 纯新增 17 行）：

- `kanesumi_canvas::TextRun`：字段 `italic` / `strikethrough` / `highlight` / `code`，
  构造 `with_italic` / `with_strikethrough` / `with_highlight` / `with_code`；
  `TextRun` 加 `#[non_exhaustive]`（行内样式还会长，下游走构造函数）。
- `kanesumi_canvas::FontStyle`（`plain` / `with_italic` / `with_monospace`）。
- `TextEngine`：`shape_line_styled`、`measure_with_spacing_styled`、`face_is_italic`、
  `face_is_monospace`、`has_italic_face`、`has_monospace_face`、`strikeout_position`。
- `kanesumi_canvas::RichTextLayout`：新字段 `strikeouts`、`backgrounds`；
  新类型 `RichStrikeout`、`RichBackground`。

**文件**：

- 排版：`kanesumi-canvas/src/{scene,text,rich_text}.rs`、`lib.rs`（导出 `FontStyle`）
- 渲染：`kanesumi-render/src/{cpu_raster,canvas_v2}.rs`、`kanesumi-harness/src/render.rs`
- 控件：`kanesumi-controls/src/rich_text.rs`（注释 + 量测用例）
- 演示：`kanesumi-gallery/examples/rich_text.rs`（第四张卡 + `--canvas-v2` 离屏出图）
- 文档：`docs/CANON_VS_TEMPORARY.md`（T50–T52）、`docs/API_SURFACE.txt`、本报告

## 4. 三张图

同一段示例（Gallery `examples/rich_text.rs`，第四张卡覆盖四种样式），逻辑 640×560、scale 1：

| 路径 | 背面 | 尺寸 |
|---|---|---|
| `~/.local/state/kanesumi/tp-c3b/cpu.png` | `snapshot::render_png`（CPU 光栅） | 640×560 |
| `~/.local/state/kanesumi/tp-c3b/gpu_v1.png` | 真机 wgpu v1 `Renderer`（日志 `msaa=4`） | 640×560 |
| `~/.local/state/kanesumi/tp-c3b/canvas_v2.png` | `CanvasV2::offscreen` + `read_back`（`KANESUMI_CANVAS` 缺省即 v2） | 640×560 |

出图方式（可复现）：

- CPU：`cargo run -p kanesumi-gallery --example rich_text -- --snapshot <path> 1`
- CanvasV2：`cargo run -p kanesumi-gallery --example rich_text -- --canvas-v2 <path> 1`
- GPU v1：`WLR_BACKENDS=headless WLR_RENDERER=pixman labwc`（headless 输出）→
  `KANESUMI_CANVAS=1 KANESUMI_ONE_CANVAS=0 KANESUMI_CSD=off` 运行同一 example →
  `grim -o HEADLESS-1` 整屏截取。labwc 服务端装饰在窗口顶部占 27 px、左缘 1 px，
  按内容起点裁剪到 640×560（脚本检测第一行纯黑内容行，见会话命令）。
  v1 走 GPU 由启动日志确认：`renderer: format=Rgba8UnormSrgb … msaa=4 gpu_timer=on`；
  v2 由 `renderer: CanvasV2` 与离屏 `read_back` 确认。

两两像素差（RGB 三通道，逐像素最大通道差）：

| 对比 | 任意差异像素 | 差异 > 8 | 最大通道差 |
|---|---|---|---|
| cpu vs gpu_v1 | 30566 / 358400（8.528%） | 22101（6.167%） | 255 |
| cpu vs canvas_v2 | 10961 / 358400（3.058%） | 376（0.105%） | 81 |
| gpu_v1 vs canvas_v2 | 32607 / 358400（9.098%） | 22052（6.153%） | 255 |

差异全部落在字形边缘与 1 px 卡片描边上（差异图逐点看过）：v1 是 MSAA 4 的几何 / 覆盖
抗锯齿，CPU 与 CanvasV2 是解析覆盖 / SDF 抗锯齿；版式、断行、四处样式的位置完全一致。
CPU 与 v2 有 3% 的 1–2 级舍入差、`>8` 仅 0.105%，属同一类边缘差。

## 5. 四态

- ✅ **实测通过**：四种样式的排版与装饰几何（单测）；三条路径各出图并看图，斜体可见倾斜、
  删除线在基线上方、高亮块随换行断开、行内代码有底色与左右内衬；CanvasV2 缓存命中计数；
  API 闸门；`clippy --all-targets` 无新增告警。
- ⚠️ **只编译或没测**：
  - 真实斜体面路径只有单测（DejaVu Sans Oblique 入栈），未进三张图：现场字体栈
    （Noto CJK 主字面 + 字重 + 脚本回退）不含斜体面，图里的斜体是**合成斜切**。
  - 等宽链同样只有单测（DejaVu Sans Mono 入栈）；默认栈不含等宽面，图里的行内代码
    底色正确但字形回落主字面（报告与 T52 均写明）。测试字体栈加载器可直接加载等宽面，
    已由 `code_uses_monospace_chain_and_padded_background` 覆盖。
  - CanvasV2 缓存只验证了「命中不重排」与像素一致，未做长会话内存 / 逐帧耗时对照。
- ❌ **没做**：RTL 段落；跨 run 选区与富文本复制（tp-c3c）；Tab 聚焦链接；与 GTK/Qt 的
  同字号对拍数字。
- 🚫 **已知不做**：富文本编辑（本期只读）。

## 6. 风险与临时值

- `docs/CANON_VS_TEMPORARY.md` 新增 T50（合成斜切 `tan θ = 0.21`）、T51（删除线线位：
  OS/2 度量 → x-height 一半 → `0.35 × 字号`）、T52（行内代码内衬 2 px、底色 = 文字色 12%）。
- 合成斜切在缓存键上用 `font_id` 最高位区分（`SYNTHETIC_ITALIC_BIT`），位图在排版期
  剪切一次进字形缓存，三条渲染路径同源；渲染端不据此回查字体。`census` 记录里合成字形
  的 `font_id` 会带高位，属可接受的诊断口径。
- GPU v1 出图依赖 headless 合成器与截屏工具（labwc + grim），不是产品路径；产品路径
  （真桌面窗口）未在本轮实拍。
- 行内代码内衬不参与推进量（不改变断行），只在视觉上左右各扩 2 px，极端窄容器下可能
  与相邻 run 底色重叠 —— 属临时取值的已知边界。
