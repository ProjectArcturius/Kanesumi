# de-a2 · 单行文字光学中线 + 单行控件统一 32（交付）

上位：`docs/DEFAULT_ELEGANCE_PLAN.md` §三-2；Ether `DECISIONS_2026-12-04` §6。
分支 `oc/de-a2`。

## 一、光学中线（canvas）

- `TextEngine::optical_center(style)`：参照串 `"中H"` 的墨迹中线距行盒顶，按
  `(字体栈 identity, 字号, 字距, 字重)` 缓存（`OpticalKey`），与要画的字符串无关。
- `glyph_layout::text_rect_with_valign` 新增 `engine` 参数：`Center` 的偏移由
  `(rect.h − line_height)/2` 改为 `rect.h/2 − optical_center`；`Top` / `Bottom` 不变。
  三条渲染调用点（CPU / CanvasV2 / harness）传引擎。
- 测试：`optical_center_is_string_independent`（"Ag"/"AB"/"中文"/"123" 基线差 ≤0.01）、
  `optical_center_puts_reference_ink_mid`（40 高矩形墨迹中线 ≤0.5）。

## 二、控件迁移（29 处）

`rg "(.*height - .*line_height) / 2" kanesumi-controls/src` 命中 29 处，逐处处理：

| 文件 | 迁移 | 说明 |
|---|---|---|
| switch / check_box / expander / person_picture ×2 / navigation_view ×2 / pager_control / metro_tile / color_picker | 是 | 整块容器矩形 + `TextVAlign::Center` |
| panel_row ×2（标题 / 次文本） | 是 | 行高矩形，次文本同高 |
| teaching_tip / swipe_control ×2 / tile_grid / calendar_view/flyout ×2 | 是 | 同上 |
| status_bar（消息 / 状态项） | 是 | 状态项保留 `item_rects` 供命中，绘制另取整条高 |
| list.rs | 是 | 单行行（`!two_line` 或无副标题）居中；有副标题的两行行保持 y+8 |
| tab_row | 是（仅应用页签） | Pivot 顶部对齐是既有形态，不改（避免改静态视觉） |
| breadcrumb_bar | 是（省略号 / 项文本） | `item_rect` / `ellipsis_rect` 仍管背景与命中，不动 |
| text_box 共用行盒 | 是 | `text_input_line_rect` 改收 `engine + style`，行盒顶 = 内侧矩形中线 − 光学中线；光标 / 选区 / 下划线随行盒同移（TextBox / PasswordBox / NumberBox / AutoSuggest 共 8 个调用点） |
| osd/overlay | 是 | `line_rect` 改为整块区域，三处标签用 Center |

代表用例：`representative_controls_use_optical_center` 覆盖按钮 / 复选框 / 列表行 / 应用页签 /
NavigationView 项 / 状态栏消息与状态项，断言 Text 命令 `v_align == Center` 且行矩形高 = 对应内容矩形高。

## 三、统一高度 32

`kanesumi-core/src/sizes.rs` 新增 `CONTROL_HEIGHT = 32.0`；`BUTTON_PAD_BOTTOM` 6 → 5。
以下 `measure` 改为 `CONTROL_HEIGHT.max(line_height + 10)`：

| 控件 | 旧高（body 15/22） | 新高 |
|---|---|---|
| MetroButton / DropDownButton / SplitButton | 33 | 32 |
| MetroTextBox / PasswordBox | 35（含 2 px 边框） | 32 |
| MetroNumberBox | 35 | 32 |
| MetroAutoSuggestBox | 35 | 32 |
| MetroCalendarDatePicker | 34 | 32 |

新增 `single_line_controls_share_height`：七类控件在 body 样式下高度全部 32。
`CONTROL_SPEC` §1 / §34 / §37 / §38 / §46 补高度行，§1 Padding 改 `8,5,8,5`。

## 四、测试变动（按 §6 / 本书口径）

- 改期望值（旧垂直契约）：`valign_center_and_bottom_place_line_box`（行盒中线 → 墨迹中线）、
  `textbox_vcenter::contract_line`（按 `optical_center` 计算）、TextBox / PasswordBox /
  NumberBox / AutoSuggestBox 的 `line_box_centers_in_inner_rect` 族（行框中心 → 墨迹中线 ≤0.5）。
- 金样：`kanesumi-render/tests/golden_offscreen.rs` 全部通过，**无红金样**；未更新任何金图。
- 其它测试：无新增红色。

## 五、验收

```
cargo test -q -p kanesumi-canvas                   159 passed
cargo test -q -p kanesumi-controls                 全部 ok（含 2 条新集成测试）
cargo test -q -p kanesumi-render                   全部 ok
cargo test -q -p kanesumi-gallery                  全部 ok
cargo test --workspace -- --test-threads=1         全部 ok
cargo clippy --workspace --all-targets             EXIT=0
cargo test -p kanesumi-element --test api_surface  ok（API_SURFACE 已重生成）
```

## 六、截图与数字

离屏（1× / 2×、亮 / 暗，controls + input）：

- 改前：`~/.local/state/kanesumi/de-a2/before/`
- 改后：`~/.local/state/kanesumi/de-a2/after/`

已亲自看过 input 亮色 2×：文本框由 35 降为 32，文字上移约 1 px，同一行按钮 / 文本框顶底对齐。
**偏离**：任务书要求「脚本量 6 个代表控件的墨迹中线 − 控件中线像素差」。本卡用
`representative_controls_use_optical_center` 断言 6 类控件的 Text 命令已走 Center + 内容矩形，
并用 `textbox_vcenter` 的像素门复核：光标 / 选区 / 下划线与契约行盒偏差 ≤1 物理 px
（`rel=0.00`）；未另写逐控件像素扫描脚本。`optical_center_*` 两条测试把「墨迹中线 = 矩形中线」
钉在 ≤0.5 逻辑 px。
