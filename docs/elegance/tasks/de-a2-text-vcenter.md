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

## 追加：单行控件统一高度 32（2026-12-04 晚补，Ether `docs/DECISIONS_2026-12-04.md` §6）

现状四种高度并存：按钮 / 下拉按钮 / 拆分按钮 `line_height + 11` = 33；文本框 / NumberBox `line_height + 13` = 35；
日期选择器 `line_height + 12` = 34；ComboBox 触发器 32。同一行里高低不齐，且 33 / 35 在 1.5× 下落半像素。

1. **先改规格**：`docs/CONTROL_SPEC.md` 里 Button（§1，Padding 8/5/8/6 → 8/5/8/5）与文本框 / NumberBox / 日期选择器
   各章的高度写成「单行控件统一 32，参 DECISIONS_2026-12-04 §6」；`kanesumi-core/src/sizes.rs` 新增
   `pub const CONTROL_HEIGHT: f32 = 32.0;`（文档注释写出处），`BUTTON_PAD_BOTTOM` 改 5。
2. 以下控件的 `measure` 高度改为 `CONTROL_HEIGHT.max(style.line_height + 10.0)`（字号变大时仍可长高，body 15/22 时正好 32）：
   `MetroButton`、`MetroDropDownButton`、`MetroSplitButton`、`MetroTextBox`（不含 header 部分）、`MetroPasswordBox`、
   `MetroNumberBox`、`MetroCalendarDatePicker`；`MetroAutoSuggestBox` 的输入框若自算高度同样改。ComboBox 触发器已是 32，
   改成引用常量。用 `rg -n "line_height \+ 1[0-9]\.0" kanesumi-controls/src` 核对没有漏网的单行控件，逐条进报告。
3. 文字在 32 高内的竖向放置走本书上面的光学中线口径。
4. **测试口径**：已有测试里**只写死这些控件旧高度**（33 / 34 / 35 或由旧内边距推出的坐标）的断言，按 §6 改成新值，
   报告逐条列「测试名 / 旧值 → 新值」；其它任何测试变红都停下列出，不改。金样规则同下文「禁止 / 注意」。
5. 新增测试 `single_line_controls_share_height`：上述控件以 body 样式 measure，高度全部 == 32。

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
