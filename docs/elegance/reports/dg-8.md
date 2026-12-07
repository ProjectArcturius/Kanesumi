# dg-8 · 布局四页（Border / Grid / StackPanel / VariableSizedWrapGrid）交付

上位：`docs/elegance/COVERAGE_2026-12-07.md`（26 页缺口里最便宜的一档）；基准
`docs/elegance/winui2_gallery.tsv`（各 1 例，行 51 / 55 / 59 / 60）。分支 `oc/dg-8`，
基线 `14d25e5`（`main` 现为 `fde1648`，只多一个图标归属文档提交；未自行 rebase，
按工人守则留给调度者合入前处理）。

**结论：四个目录项 + 四个示例页完成，`Layout` 分类 3 → 7 项。**
五条验收命令全绿（见 §五）；无库控件、无新依赖、无公共 API 变更。
两处框架缺口按任务书只登记、不在本卡修：`Border` 无 `CornerRadius`（V46）、
元素树没有换行容器（V47）。

## 一、目录与页

| 基准页（tsv） | 目录 id | 分类 | 示例数 | 页面文件 | 选项 |
|---|---|---|---:|---|---|
| Border（L51） | `border` | Layout | 1 | `kanesumi-gallery/src/pages/border.rs` | 描边加粗 3 px / 内边距加倍 24 px |
| Grid（L55） | `grid` | Layout | 1 | `kanesumi-gallery/src/pages/grid.rs` | 单元格间距 8 / 0；侧栏跨 2 / 1 行 |
| StackPanel（L59） | `stack-panel` | Layout | 1 | `kanesumi-gallery/src/pages/stack_panel.rs` | 首行横排 / 竖排；间距 8 / 16 |
| VariableSizedWrapGrid（L60） | `variable-sized-wrap-grid` | Layout | 1 | `kanesumi-gallery/src/pages/variable_sized_wrap_grid.rs` | 宽瓷砖 168 / 240 px；间距 8 / 16 |

- `catalog.rs:281 / 289 / 294 / 302` 四个 `control!` 项；`page_fn` 四条 `match` 分支。
  四项 `Status` 均为 `None`（口径待用户裁）。
- `Layout` 分类顺序：border / expander / grid / split-view / stack-panel / two-pane-view /
  variable-sized-wrap-grid，共 **7** 项（原 3 项）。分类页计数取自 `in_category`，
  没有第二份手写计数，新增目录项后自动变 7。
- 文案进 `kanesumi-gallery/i18n/zh-CN/gallery.ftl:477-529`（`control-*` 与示例 / 选项 /
  输出键）；其余三语仍是 dg-1 留下的空占位文件，与既有页一致。

## 二、四个示例

### 2.1 Border（`pages/border.rs`）

一个示例横排三块 180×120 的容器，对照三种组合：

1. 仅内边距 12（无背景 / 无描边）；
2. `ControlFill` 背景 + `Divider` 1 px 描边 + 内边距 12（选项改这一块）；
3. `SelectionTint` 背景 + `Primary` 2 px 描边 + 内边距 16。

选项把第二块的描边在 1 / 3 px、内边距在 12 / 24 px 之间切换，输出行报
`当前：描边 N px · 内边距 N px`。`Border` 没有 `CornerRadius` 字段（V46），页面用
`border-note` 如实写明「圆角尚未提供，本页只对照背景 / 描边 / 内边距」，不画假圆角。

测试（2 条）：`options_change_stroke_and_padding`（两个选项真的改控件字段并回写输出）、
`samples_sit_in_one_row`（三块同排；内容列随内边距从 12 移到 24）。

### 2.2 Grid（`pages/grid.rs`）

一个 200 高网格：行 `Fixed(40) / 1* / Fixed(40)`、列 `Fixed(120) / 1* / 2*`，
间距 8。四块子项挂 `LayoutProps::grid_cell`：

| 子项 | 单元 | 对应 XAML |
|---|---|---|
| 页头 | `at(0,0).with_span(1,3)` | `Grid.Row=0 ColumnSpan=3` |
| 侧栏 | `at(1,0).with_span(2,1)` | `Grid.Row=1 RowSpan=2` |
| 内容 | `at(1,1).with_span(1,2)` | `Grid.Row=1 Column=1 ColumnSpan=2` |
| 页脚 | `at(2,0).with_span(1,3)` | `Grid.Row=2 ColumnSpan=3` |

选项：间距在 8 / 0 之间切换（`Grid.grid.gap` + `invalidate_measure`）；侧栏跨度在
2 / 1 行之间切换（`update_props` 改 `grid_cell`）。输出报 `间距 N px · 侧栏跨 N 行`。
说明行标出四件对应关系。测试（2 条）：`spans_and_star_columns_layout`（页头吃满
三列、侧栏到页脚行底、内容从固定列 120 + 间距 8 之后起）、`options_change_gap_and_span`。

### 2.3 StackPanel（`pages/stack_panel.rs`）

一个示例上下两段：横排三块 72×48、竖排三块（吃满内容宽、高 36），间距均 8。
选项把首行改成竖排、把首行间距改成 16，输出报 `当前：首行横排 / 竖排 · 间距 N px`。
测试 1 条 `options_switch_axis_and_spacing`：断轴、断间距、断输出。

### 2.4 VariableSizedWrapGrid（`pages/variable_sized_wrap_grid.rs`）

七块宽高不等的瓷砖：96×64、144×64、96×96、120×64、96×64、168×96、96×64。
960 宽快照下第一行 5 块、第二行 2 块（设置 / 相机）；行高取该行最高子项，所以
各行底边不齐。选项把「设置」从 168 加宽到 240、把间距从 8 改到 16，改了立即重排；
输出报 `当前：7 块 · 间距 N px`。测试 1 条 `uneven_tiles_wrap_and_options_reflow`：
不等宽 / 不等高、第六块换行、两个选项生效。

**这一页为什么不是 `AdaptiveGrid` / `tile_grid`**：两者都是等宽单元（`AdaptiveGrid`
按最小单元宽求解列数、`tile_grid` 等分格），表达不了「宽高不一的子项」。任务书允许
「不行就用 `Wrap` 类容器并在报告说明」，故在 Gallery 内补了最小 `wrap::Wrap`（§三），
没有动 `kanesumi-element` / `kanesumi-controls`。

## 三、`wrap::Wrap` 兜底（不是库控件）

- **位置**：`kanesumi-gallery/src/wrap.rs`，`lib.rs` 里 `mod wrap;`（私有，不导出公共 API）。
  选在 `src/` 而不是 `src/pages/`，因为它是通用布局代码、要构造 `Rect`，而验收禁止
  `pages/` 下出现 `Rect::new`；页面只声明尺寸与间距，不自己算坐标。
- **语义**：只排可见子项；行主序从左到右，放不下换行；子项槽位取自身量测尺寸
  （固定 `width` / `height` 照常生效），行高取该行最高子项；行 / 列间距可改。
  不绘制、不命中，空白穿透（与 `Stack` 同契约）。
- **行父容器的 ∞ 宽**：`PageBuilder` 的示例卡是横排 `AdaptiveStack`，量测主轴给 ∞。
  第一版 `Wrap::measure` 拿 ∞ 当单行算，量出 1 行高，`arrange` 却按有限宽排成 2 行 ——
  第二行被卡片裁掉。快照里表现为「只出 5 块、说明文字被切」。修法是记
  `last_width`（`wrap.rs:23`）：量测拿 ∞ 时用上一次排列的有限宽（`:117-122`），
  `arrange` 拿到新宽时写回并 `invalidate_measure`（`:138-142`），父链随失效重排。
  回归测试 `infinite_row_measure_uses_last_finite_width`（`:236`）钉住这条。
- **已知代价**：首帧量测还没有有限宽，按子项自然宽报单行高；第二帧才追上真实行数。
  离屏快照固定跑 20 帧，出图稳定；线上页面首次打开 / 改窗口宽时可能有一帧
  （~16 ms）高度跳变。这一点**没有在合成器里实测**（本机只做了离屏），登记为未验证。
- 3 条单测：换行判定、改间距重排、∞ 宽回退。它不进 `kanesumi-element` 的理由与
  V47 一起登记；若用户要库级 wrap，应另立卡并补 `CONTROL_SPEC`，不在本卡做。

## 四、截图清单

全部 `960×630 @2×`（实际 PNG 1920×1260），亮 / 暗各四页，共 8 张；
目录 `/home/rain/.local/state/kanesumi/dg-8`（未入库）。

| 文件 | 字节 | sha256 前 16 位 | 尺寸 |
|---|---:|---|---|
| `border-light-2x.png` | 225321 | `043ac4ad61d96662` | 1920×1260 |
| `border-dark-2x.png` | 215920 | `8d0bea569e5ef495` | 1920×1260 |
| `grid-light-2x.png` | 222128 | `0a4d696844d97ae1` | 1920×1260 |
| `grid-dark-2x.png` | 216346 | `fa5e679e5a9e0724` | 1920×1260 |
| `stack-panel-light-2x.png` | 172121 | `c06a12305d54c9c8` | 1920×1260 |
| `stack-panel-dark-2x.png` | 167909 | `1ad05d7f2ed94c68` | 1920×1260 |
| `variable-sized-wrap-grid-light-2x.png` | 221655 | `b1e10113f1072d01` | 1920×1260 |
| `variable-sized-wrap-grid-dark-2x.png` | 215566 | `b69f37b46b161c7d` | 1920×1260 |

读图核对过的：`border-light`、`grid-light`、`stack-panel-light`、
`variable-sized-wrap-grid-light`、`variable-sized-wrap-grid-dark`（后者确认暗色下
瓷砖与两行仍在）。`border-dark` / `grid-dark` / `stack-panel-dark` 没有逐张用眼睛看，
只做了像素统计：八张均非空白，distinct colors 469–799，暗色底为 `#000`、亮色底为
`#FFF`。它们与亮色同布局、只换主题，风险低；仍属「只能由人眼最终判断」的部分。

## 五、验收记录（逐条实际执行，最终树）

| # | 命令 | 结果 |
|---|---|---|
| 1 | `cargo test -p kanesumi-gallery` | **exit 0**：lib 130 通过（基线 120 + 新增 10）、main 0、behavior_controls 18、behavior_input 17、nav_hierarchy_snapshot 1、doctest 0 |
| 2 | `cargo test -p kanesumi-element --test api_surface` | **exit 0**：1 通过（公共 API 未变） |
| 3 | `cargo clippy --workspace --all-targets` | **exit 0**：163 条 `^warning:`（基线 163，无新增）。三处 gallery 告警位置与基线相同：`env.rs:10`、`shell.rs:1067`、`pages/button.rs:89`；新文件 0 条 |
| 4 | `! rg -q 'Rect::new' kanesumi-gallery/src/pages` | **exit 0**（零命中） |
| 5 | `KANESUMI_SNAPSHOT_DIR=…/dg-8 KANESUMI_SNAPSHOT_SCALES=2 KANESUMI_SNAPSHOT_THEMES=light,dark KANESUMI_SNAPSHOT_SIZE=960x630 KANESUMI_SNAPSHOT_PAGES=border,grid,stack-panel,variable-sized-wrap-grid cargo run -p kanesumi-gallery --example offscreen_pages` | **exit 0**：8 张 1920×1260 |

新增测试 10 条：`wrap` 3、`border` 2、`grid` 2、`stack_panel` 1、
`variable_sized_wrap_grid` 1、`catalog` 1（`dg8_layout_pages_are_wired`）。

基线说明：工作树初始时子模块 `assets/kanesumi-assets` 为空，`cargo clippy --workspace
--all-targets` 在 `kanesumi-anim/tests/tokens_match_assets.rs` 报「读不到
`generated/rust/tokens_generated.rs`」（exit 101）。执行
`git submodule update --init assets/kanesumi-assets`（签出 `b05370d`）后重新取基线，
才是 163 条 / exit 0。子模块初始化不改跟踪文件。

## 六、未完成 / 不确定

1. **Border 圆角**：控件无 `CornerRadius`，页面只能标注未提供（V46）。要做需要改
   `Border` + 场景圆角命令，属库变更，本卡禁止。
2. **库级换行容器**：`AdaptiveGrid` / `tile_grid` 等宽，无法表达不等尺寸；本卡用
   Gallery 内 `Wrap` 兜底（V47）。若要正式能力，需另立卡进 `kanesumi-element` 并补规格。
3. **首帧高度跳变**：`Wrap` 首帧按自然宽报单行，第二帧才追上（§三）。离屏 20 帧稳定；
   合成器内实时表现未实测。
4. **暗色三页未读图**：border / grid / stack 的 dark 只做像素统计（§四）；亮色四页与
   wrap 的暗色已读图。
5. **`Layout` 计数**：以目录块实数为 7（`awk` 数 `control!`）+ `in_category` 派生为准；
   没有另外写死计数，也没有单独的「计数」测试（只钉了四项的接线）。
6. **Status**：四项均为 `None`，按任务书口径等用户裁定；没有擅自标 New。
7. 其余三语 ftl 仍是 dg-1 空占位，本卡只补 zh-CN 源语言（与既有页一致）。

## 七、范围外发现 / 过程说明

- 子模块为空是环境问题，不是代码问题；已在 §五 记录初始化命令，最终 `git status`
  无子模块改动。
- 过程中对 `pages/mod.rs` 跑 `rustfmt` 时，rustfmt 递归格式化了 4 个既有页
  （`button.rs` / `home.rs` / `migrated.rs` / `split_button.rs`）。已用
  `git restore --source=HEAD` 全部还原；最终 `git diff --stat` 只剩本卡文件，
  既有页 0 改动。教训：对带 `mod` 声明的文件跑 rustfmt 要加 `skip_children=true`。
- 基线 clippy 的 163 条告警一条没动（不作为本卡范围）。
- 没有新增依赖，没有改 `kanesumi-element` / `kanesumi-controls` / `Cargo.toml`。

## 八、改动文件

修改：`kanesumi-gallery/src/catalog.rs`、`kanesumi-gallery/src/lib.rs`、
`kanesumi-gallery/src/pages/mod.rs`、`kanesumi-gallery/i18n/zh-CN/gallery.ftl`、
`docs/VISUAL_ISSUES.md`。
新增：`kanesumi-gallery/src/pages/border.rs`、`grid.rs`、`stack_panel.rs`、
`variable_sized_wrap_grid.rs`、`kanesumi-gallery/src/wrap.rs`、本报告。

## 九、下一步

调度者审阅并 rebase 到当前 `main`（`fde1648`，只差一个文档提交）后合入。
若要把 V46 / V47 变成正式能力，另立两张卡：`Border.CornerRadius` 与元素树
`Wrap` 容器（含 `CONTROL_SPEC` 与库级测试）；本卡到此为止，不顺手改库。

