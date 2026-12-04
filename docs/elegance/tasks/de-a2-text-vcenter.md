# de-a2 · 单行文字统一竖向居中（字体级光学中线）

上位：`docs/DEFAULT_ELEGANCE_PLAN.md` §三-2。分支 `oc/de-a2`，**基于已合入 de-a1 的 main**（调度者建好）。

## 目标

同一行里按钮、复选框、列表项、标签的文字高低不一。原因：控件内有约 30 处各自手算
`(h − style.line_height) / 2` 的**行盒**居中，按钮走 `TextVAlign::Center`（同样是行盒居中），而行盒居中会让
汉字 / 数字 / 大写偏下（`kanesumi-canvas/src/text.rs` 约 266 行的注释已写明）。本书把所有单行文字的竖向放置
收敛到**一个**口径。

## 设计（调度者定，照做）

- **字体级、与字符串无关**的光学中线：对同一（字体栈, 字号, 字重）取参照串 `"中H"` 的墨迹盒
  （`TextEngine::line_box`），算出「墨迹中线距行盒顶」`c`；单行居中时让 `c` 落在目标矩形竖向中线上。
  **不许按每个字符串各自的墨迹居中**——那会让同一行里 "Ag" 与 "AB" 的基线不齐。
- 结果按（font stack id, size bits, weight）缓存在 `TextEngine` 内，不得每帧重算。
- 新 API（`kanesumi-canvas`）：`TextEngine::optical_center(style: TextStyle) -> f32`（返回上面的 `c`，逻辑 pt）。
- `glyph_layout.rs::text_rect_with_valign`：`TextVAlign::Center` 的偏移由 `(rect.h − lh) / 2` 改为
  `rect.h / 2 − c`（需要引擎时改签名或新增带引擎的版本，调用方一并改）；`Top` 不变；`Bottom` 不变。
- 控件迁移：用 `rg -n "\(.*height - .*line_height\) / 2" kanesumi-controls/src` 找出全部手算处（2026-12-04 计 30 处，
  以命令实际输出为准，逐条进报告），逐处改为把**整块容器矩形**交给 Scene 并在样式上 `with_v_align(TextVAlign::Center)`。
  迁移只改竖向放置，不改横向、字号、颜色、裁剪范围。

## 测试（新增）

- `optical_center_is_string_independent`：同样式下，`"Ag"`、`"AB"`、`"中文"`、`"123"` 四串经 Center 放进同一矩形，
  四者**基线 y 相同**（差 ≤ 0.01）。
- `optical_center_puts_reference_ink_mid`：参照串 `"中H"` 放进 40 高矩形，墨迹中线距矩形中线 ≤ 0.5。
- 对迁移的每个控件选 1 个代表用例（按钮、复选框、列表行、Tab、NavigationView 项、状态栏），断言其 Scene 里
  文字命令的 `v_align == Center` 且矩形 = 控件内容矩形（证明已走统一口径）。

## 验收（原样执行，exit 0）

```
cargo test -q -p kanesumi-canvas
cargo test -q -p kanesumi-controls
cargo test -q -p kanesumi-render
cargo test -q -p kanesumi-gallery
cargo test -q -p kanesumi-element --test api_surface
```

截图（亲自看过再交）：gallery 改前 / 改后各一张（深色、1× 与 2× 各一），并用脚本量 6 个代表控件的
「文字墨迹中线 − 控件中线」像素差，改前 / 改后两列数字进报告。持久目录 `~/.local/state/kanesumi/de-a2/`。

## 禁止 / 注意

- `kanesumi-render/tests/golden_offscreen.rs` 等像素金样**预期会变**（文字竖向位置移动）。**不许自行更新金样**：
  红了就停下，报告列出每个红的金样名与最大位移像素数，由调度者审后更新。
- 不改字体、字号、字重、覆盖率补偿（`TextRenderTuning`）——那是 §112 / c4b 的范围。
- 不新增依赖；不推送；只在 `oc/de-a2` 提交（Conventional Commits，中文正文，每句句号）。

## 交件

`docs/elegance/reports/de-a2.md`：迁移清单（文件:行 → 已迁移 / 未迁移及原因）、新测试名、验收汇总、
金样变化清单、截图路径与位移数字表、四态。
