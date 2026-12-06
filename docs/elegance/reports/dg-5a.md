# dg-5a · 基本输入四页（交付）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §1.2、§三 D9/D10；任务书
`docs/elegance/tasks/dg-5-coverage-pages.md`。分支 `oc/dg-5a`。

**结论：四页完成**（`split-button` / `radio-buttons` / `rating-control` / `color-picker`）。
`drop-down-button` 已由 dg-3a 迁移（`catalog.rs` 里 `page_fn` 指向 `migrated::drop_down_button`），
按任务书「dg-3 未做则并入」的条件不成立，本批不重做。

## 一、逐页四态

| 页 | 基本用法 | 可调选项（改了立即生效） | 主要变体 | 测试 | 截图（亮/暗） |
|---|---|---|---|---|---|
| `split-button` | 保存 + 2 个菜单项 | 「禁用按钮」→ `set_enabled`，主命令与下拉都不响应 | 级联菜单项（发布 → 测试 / 生产 → 全量 / 灰度） | 3 条 | ✅ |
| `radio-buttons` | 排序方式 3 项 | 「两列布局」→ `max_columns` 1↔2，公开 `layout()` 重排 | 带分组标题、MaxColumns=3 网格 | 1 条 | ✅ |
| `rating-control` | 5 星、值 3 | 「只读」→ `is_read_only`；「允许清除」→ `is_clear_enabled` | 小数 3.5、只读 4.2、十星 8/10 | 1 条 | ✅ |
| `color-picker` | 色板 + 四滑轨，默认强调色 | 「显示色板」→ `show_spectrum`，量测高度 406↔206 | 仅滑轨（预览 44 高）、半透明 60% | 2 条 | ✅ |

四页的选项都由页的 `on_action` 转成 `tree.edit` / `set_enabled`，没有刷新整页、没有重建控件。

## 二、每页示例清单与 SPEC 章节

页源文件顶部注释各写 `参 CONTROL_SPEC §<n>`；示例代码用 `// [example:<id>]` 包住，
页面「源代码」块由 `source::snippet` + `include_str!` 截取（示例即展示，不会走样）。

### split-button（§19，契约见 §8 的 MenuFlyout）

1. `split-button-basic` —— 主命令「保存」+「另存为…」/「导出为 PDF…」（带快捷键）。
   选项「禁用按钮」；输出行显示「已保存 N 次」/「已执行：<菜单项>」/ 禁用提示。
2. `split-button-submenu` —— 主命令「发布」+ 子菜单「发布到生产环境 → 全量发布 / 灰度 10%」，
   下方一行说明级联路径。

### radio-buttons（§21）

1. `radio-buttons-basic` —— 排序方式（按名称 / 按修改时间 / 按大小），选中第 1 项；
   选项「两列布局」；输出「当前选择：<项>」。
2. `radio-buttons-header` —— Header「同步频率」+ 实时同步 / 每小时 / 每天 / 仅手动（选中第 2 项）。
3. `radio-buttons-grid` —— Header「导出格式」+ 6 项、`max_columns = 3`。

### rating-control（§24）

1. `rating-control-basic` —— 值 3；选项「只读」「允许清除」；输出「当前评分：<值>」。
2. `rating-control-half` —— 值 3.5（末星按 `fill_frac` 裁剪）。
3. `rating-control-readonly` —— 值 4.2、`is_read_only`，附「平均 4.2 分 · 128 人评价」。
4. `rating-control-max` —— `max_rating = 10`、值 8。

### color-picker（§29）

1. `color-picker-basic` —— 默认强调色、含色板；选项「显示色板」；输出「当前颜色：#RRGGBB」。
2. `color-picker-sliders` —— `show_spectrum = false`（预览块按规范 44 高）。
3. `color-picker-alpha` —— 品牌蓝 60% 不透明度，附说明行。

## 三、目录表与 status

- 四个目录项的 `page` 字段都填了（`catalog.rs`），`page_fn` 同步加了分支 —— 两处都在用：
  `page` 是目录表契约，`page_fn` 是 `frame.rs` 的实际取页入口，只填一处会出现「表里有页、
  打开是占位」的漂移。
- `status` **保持 `None`（不标 New）**。依据：

  ```
  git log --diff-filter=A --date=short -- kanesumi-controls/src/{split_button,radio_buttons,rating_control,color_picker}.rs
  → 0e44604 2026-08-12 / 40703d5 2026-08-12 / 36998e2 2026-08-12 / 4ea3963 2026-08-12
  ```

  四个控件都是 2026-08-12 移植（元素树接入 2026-09-30，`b2abf15` / `f1f3536` / `a7a85a2` / `fcdf091`），
  距本批 2026-12-06 约 3 个月，不算「近期新增」。
  **若「近期新增」的口径是「首次出现在 Gallery」，四页都该标 `New`** —— 这条判据需要你定，
  我按字面（控件新增时间）处理。

## 四、逻辑像素（960×630@1×，整壳，离屏量测）

用临时集成测试（`support::gallery`，量完即删，未进提交）读元素树矩形；页内容左缘 140，
与 dg-2 的按钮页一致。

| 控件 | 矩形（逻辑 px） | 说明 |
|---|---|---|
| `MetroSplitButton`（例 1） | 82×32 @ (140, 264.2) | 标签「保存」+ Primary/Secondary/1 px 分隔线 |
| `MetroSplitButton`（例 2） | 82×32 @ (140, 449.2) | 「发布」+ 说明行 |
| `MetroRadioButtons`（例 1） | 572×82 @ (140, 264.2) | 3 项 × 22 行高 + 2 × 8 行距；宽被 Auto→Stretch 拉满槽 |
| `MetroRadioButtons`（例 2） | 772×142 @ (140, 491.2) | Header 30 + 4 行（同页无选项栏，槽更宽） |
| `MetroRadioButtons`（例 3） | 772×82 @ (140, 778.1) | 3 列 2 行 |
| `MetroRatingControl`（例 1） | 572×24 @ (140, 264.2) | 星区自然宽 136（5 × 24 + 4 × 4），其余是 Stretch 槽 |
| `MetroColorPicker`（例 1） | 312×406 @ (140, 264.2) | 色板 200 + 四滑轨 128 + 预览 44−4 + 间距/Hex |
| `MetroColorPicker`（例 2、3） | 312×206 @ (140, 815.2) / (140, 1166.1) | 色板关闭 |

页内控件左缘一致（140）；卡片与选项栏几何由 dg-2 的 `PageBuilder` 统一给出，本批未改。

## 五、测试

新增 7 条（全部在页文件的 `#[cfg(test)]` 里，用元素树驱动）：

| 测试 | 断言 |
|---|---|
| `split_button::disable_option_gates_primary_command` | 勾选 → `is_enabled == false`、点主命令不再发 `SplitButtonInvoked`、输出提示；取消 → 恢复并计数 |
| `split_button::menu_selection_reports_into_output` | 点 chevron 开菜单 → 点首项 → `MenuInvoked.owner` 命中按钮 → 输出「已执行：另存为…」 |
| `split_button::both_examples_have_source_markers` | 两个 `[example:]` 都能被 `snippet` 截到且含控件构造 |
| `radio_buttons::two_column_option_reflows_group_and_selection_reports` | 选项 → `max_columns == 2`、`layout()` 里第 2 项回到第 1 行、第 3 项换行；点第 2 项 → `selected_index == Some(1)` + 输出 |
| `rating_control::readonly_and_clear_options_change_rating_behavior` | 只读 → 点星不改值；取消只读 → 点 4 星 = 4 + 输出；允许清除 → 再点当前星 = 0 |
| `color_picker::spectrum_option_changes_height_and_state` | 选项 → `show_spectrum` 翻转、高度差 200（色板 200 见方）、宽度恒 312 |
| `color_picker::dragging_a_slider_reports_hex` | 点 R 滑轨 80% → `ColorChanged` → 输出行「当前颜色：#…」且颜色确实变了 |

验收原样执行（均 exit 0，`CARGO_TARGET_DIR=~/kt/targets/dg-5`、`CARGO_INCREMENTAL=0`）：

```
cargo test -p kanesumi-gallery -- --test-threads=1
  37 passed（lib）+ 18 + 17 + 1（集成）+ 0 doctest；failed 0
cargo clippy --workspace --all-targets
  Finished，EXIT=0（仓内既有 warning 未新增）
KANESUMI_SNAPSHOT_* cargo run -p kanesumi-gallery --example offscreen_pages
  8 张 1920×1260，EXIT=0
! rg -q 'Rect::new' kanesumi-gallery/src/pages
  EXIT=0（无输出）
```

截图目录：`~/.local/state/kanesumi/dg-5a/`（`<页>-<light|dark>-2x.png`，共 8 张）。

**像素断言**（没读图，按守则 12 用 PIL 断言）：

- 8 张均 1920×1260，单图 400+ 种颜色（非空白）。
- `rating-control`：强调色墨迹包围盒 (282,531)-(437,572)（2×）≈ 3 颗星（星区逻辑 140..220）。
- `radio-buttons`：强调色圆点包围盒 (290,540)-(309,560) = 10×10.5 逻辑 px，落在第 1 项圆心。
- `color-picker`：色板包围盒 (280,528)-(679,926) = 200×199 逻辑 px，裁剪区 60 种颜色（阶梯色带在）。
- `split-button`（亮）：按钮填充 `#DBDBDB`、卡片 `#F2F2F2` —— 控件在卡片上可见。

## 六、控件问题（未修，已登记 `docs/VISUAL_ISSUES.md` V30–V33）

| # | 现象 | 页 | 截图 | 逻辑像素 | 怀疑的控件文件 |
|---|---|---|---|---|---|
| V30 | 未覆写 `default_align`，Auto→Stretch：900 宽列 Stack 实测 900×406（自然 312×406）；色板恒 200 见方、滑轨/预览按槽宽铺开 | `color-picker` | `color-picker-*-2x.png`（页面按 §29 定宽 312，缺陷态未出图） | 自然 312×406；页面槽宽 572（有选项栏）→ 不设宽时 572×406 | `kanesumi-controls/src/color_picker.rs`；`kanesumi-element/src/widget.rs:186` |
| V31 | `measure()` 高 24（= 星格），§24 要求 Height 32；行内比按钮矮 8、热区 24 | `rating-control` | `rating-control-*-2x.png` | 572×24 @ (140,264) | `kanesumi-controls/src/rating_control.rs:66` |
| V32 | 禁用态无视觉差异：`paint` 不看 `ctx.state().disabled`，与可用态同图 | `split-button` | 无（快照只出初始态；交互态需实机） | 82×32 @ (140,264) | `kanesumi-controls/src/split_button.rs:314` |
| V33 | 色板不可点选：`channel_at` 只认四条滑轨，Spectrum 纯展示 | `color-picker` | `color-picker-*-2x.png` | 色板 200×200 @ (140,264) | `kanesumi-controls/src/color_picker.rs:367` |

**V32 的取舍**：页面的「禁用按钮」选项按任务书必须有，勾选后 `is_enabled` 与点击行为都正确，
只是画面上看不出变化。这是控件缺陷，页面没有绕（没有自己画灰度、没有替换成别的手段）。

## 七、还没做的 / 没验证的

- **没读图**。按守则 12 未把 PNG 送进上下文，只做了 §五 的像素断言。字距、基线、卡片间距这类
  只能人眼判断的，**需要你看图**。
- **禁用态与菜单展开态没有截图**：`offscreen_pages` 只渲染页面初始态，没有交互注入；
  V32 的证据是代码与元素树测试，不是图。
- `color-picker` 首屏在 960×630 下只到第 4 条滑轨，预览块与 hex 行在窗口下缘之外（滚动可见）；
  页面本身是 `MetroScrollView`，未改页边距去硬塞。
- 只在 Linux 离屏 CPU 光栅器上验过；Plasma / Wayland 实机未跑（任务书只要求离屏验收）。
- 明暗两套主题只断言了「有内容 / 控件可见」，没有逐色对 SDK 真值 —— 本批只写页面。

## 八、范围外发现

1. **`assets/kanesumi-assets` 子模块在本工作树未初始化**：`cargo clippy --workspace --all-targets`
   先在 `kanesumi-anim` 的 `tokens_match_assets` 上编译失败（`couldn't read
   .../generated/rust/tokens_generated.rs`），EXIT=101。已用本机已有对象
   `git submodule update --init assets/kanesumi-assets` 检出到钉住的 `b05370d`（无网络、无代码改动），
   复跑 EXIT=0。新工作树首次验收会踩到同一条。
2. `kanesumi-gallery/src/frame.rs:6`：`MetroScrollView` 只在测试里用，非测试构建报 unused import（既有）。
3. `kanesumi-gallery/src/page.rs:170`：`self.theme.clone()`（`MetroTheme: Copy`）触发 clippy
   `clone_on_copy`（既有，dg-2 代码）。
4. 目录文案 `control-color-picker-summary` 写「色板、滑杆与十六进制输入」，控件实际只有 hex
   **展示**、没有输入框 —— 文案与实现不符，本批未改（属目录文案）。
5. 全仓 rustfmt 不干净（`examples/access_snapshot.rs`、`pages/button.rs` 等既有漂移）；本批只格式化
   四个新文件与自己的改动块，没有跑全仓 `cargo fmt`。

## 九、需要你做的

1. **看图**确认四页观感，尤其是 `color-picker` 定宽 312 的取舍与 `radio-buttons` 多列网格的列宽。
2. 定 V30 / V32 是否开 dc 卡：V30 建议给 `MetroColorPicker` 覆写 `default_align = (Start, Start)`
   并把宽夹在 §29 的 312..392；V32 建议 `paint` 按 `ctx.state().disabled` 乘 `disabled_opacity`
   （与 `MetroButton` 同法）。
3. 定 `status` 口径（§三）：按控件新增时间 → 不标 New；按「首次进 Gallery」→ 四页标 New。
4. 是否改 `control-color-picker-summary` 的「十六进制输入」（§八-4）。

## 十、下一步

- 合入后派 **dg-5b**（集合与导航 8 页）。`drop-down-button` 已有页，b 批不用再列。
- b 批的第一个决策点：`catalog.rs` 目前**没有** `list-view` / `grid-view` 目录项（只有旧的 `list`，
  指 `MetroList`），而 de-a5 的 `ListView` / `GridView` 是另一组控件 —— 要么补目录项，要么把页挂到
  `list`，需要调度者先定。
