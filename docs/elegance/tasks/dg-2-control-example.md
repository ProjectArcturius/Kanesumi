# dg-2 · 控件页范式：ControlPage / ControlExample / 源码截取

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §1.1、§三 D5。接在 dg-1 之后，分支 `oc/dg-2`。

## 目标

WinUI 2 Gallery 的每个控件页都是同一个范式（对照图 `docs/research/gallery_gap_2026-12-04/winui-Button.png`）：

```
页标题                                         
一段说明
小标题（这个示例演示什么）
┌──────────────────────────────┬──────────────┐
│ 示例区（控件本身）             │ 选项 / 输出   │
├──────────────────────────────┴──────────────┤
│ ▸ 源代码                                     │  ← Expander，展开是等宽源码
└─────────────────────────────────────────────┘
小标题 …（下一个示例）
```

本书做这个范式，并用它把 **Button 页**做成样板，供 dg-3 / dg-5 照抄。

## 要做的事（`kanesumi-gallery/src/`）

1. `page.rs`：`PageBuilder`（目录表里 `page: fn(&mut PageBuilder)` 的参数）。
   - `header(title_key, summary_key)`：标题用 `theme.typography.subheader`，说明用 `body`，下距 24。
   - `example(id, heading_key, |ex: &mut ExampleBuilder| …)`：小标题用 `subtitle`，上距 32、下距 12。
   - `ExampleBuilder`：`content(widget) -> WidgetId`、`options(|o| …)`（往选项栏放控件）、
     `output(key) -> WidgetId`（返回一个 Label 的 id，页面逻辑往里写结果）、`source(&'static str)`。
   - 页动作回调：`PageBuilder::on_action(|tree, from, action| …)`，由 Frame 转发（只转发给当前页）。
2. `example.rs`：示例卡的组成，**只用现有 Widget**（`Stack` / `Grid` / `Border` / `Label` / `MetroExpander` /
   `MetroSelectableText`），不手算几何：
   - 卡：`Border`，底 `theme.colors.surface`，1 px 描边 `theme.colors.control_stroke`，直角（Kanesumi 正典），无投影。
   - 示例区内边距 12；选项栏宽 `Auto`、最小 200、内边距 16，与示例区之间 1 px 竖分隔（`divider`）。
   - 内容区宽 < 640 时选项栏移到示例区下方（横分隔），用元素树现有的自适应容器（`AdaptiveStack` / `AdaptiveGrid`，挑合适的），
     不在 Gallery 里写阈值判断代码。
   - 源代码：`MetroExpander`，标题「源代码」，默认收起；内容 `MetroSelectableText`，等宽（`TextStyle` 的 monospace 标志）、
     `body_small`，可选中复制。
3. `source.rs`：`snippet(file: &'static str, id: &str) -> &'static str`：截取 `// [example:<id>]` 与 `// [/example]`
   之间的行，去掉公共缩进。示例代码写在独立函数里并被标记包住，页面用 `include_str!("pages/button.rs")` 取源。
   找不到标记 = **编译期不可知，运行时 panic 不可接受**：返回固定提示串「（源码标记缺失：<id>）」，并有单测覆盖。
4. 页边距（临时值，登记进 `docs/CANON_VS_TEMPORARY.md` 新行）：内容区左右 24；内容区宽 ≥ 1008 时 56（dv-1 合入后改由 `on_width_class` + `WidthStates` 驱动，阈值用 `breakpoints::EXPANDED`，不写字面量）
   （WinUI 2 Gallery 实测约 54，取 8 的倍数）。最大内容宽不设。
5. `pages/button.rs`：Button 页样板，三个示例：
   - 「纯文字按钮」：`MetroButton`；选项栏一个 `MetroCheckBox`「禁用按钮」，勾上后按钮禁用；输出「已点击 N 次」。
   - 「强调色按钮」：`ButtonKind::Accent`。
   - 「带图标的按钮」：`with_symbol(Symbol::…)`。
   目录表里 `button` 项的 `page` 填上它。
6. 全部文案走 dg-1 建的 `gallery` i18n 域。

## 测试（新增）

- `snippet_extracts_marked_region` / `snippet_strips_common_indent` / `snippet_missing_marker_returns_hint`。
- `example_options_beside_when_wide`：内容宽 900 时选项栏在示例区右侧（同一行、x 更大）。
- `example_options_below_when_narrow`：内容宽 500 时选项栏在示例区下方。
- `button_page_disable_option`：用 `kanesumi_element` 的测试驱动点「禁用按钮」→ 按钮不可用；点按钮 → 输出变「已点击 1 次」（先取消禁用）。
- `source_expander_collapsed_by_default`。

## 验收（原样执行，exit 0）

```bash
export CARGO_TARGET_DIR=~/kt/targets/dg-2 CARGO_INCREMENTAL=0
cargo test -p kanesumi-gallery -- --test-threads=1
cargo clippy --workspace --all-targets
KANESUMI_GALLERY_V2=1 KANESUMI_SNAPSHOT_DIR=~/.local/state/kanesumi/dg-2 KANESUMI_SNAPSHOT_SCALES=2 \
  KANESUMI_SNAPSHOT_THEMES=light,dark KANESUMI_SNAPSHOT_SIZE=960x630 KANESUMI_SNAPSHOT_PAGES=button \
  cargo run -p kanesumi-gallery --example offscreen_pages
KANESUMI_GALLERY_V2=1 KANESUMI_SNAPSHOT_DIR=~/.local/state/kanesumi/dg-2/narrow KANESUMI_SNAPSHOT_SCALES=1 \
  KANESUMI_SNAPSHOT_THEMES=light KANESUMI_SNAPSHOT_SIZE=540x630 KANESUMI_SNAPSHOT_PAGES=button \
  cargo run -p kanesumi-gallery --example offscreen_pages
```

报告附逻辑像素表：页标题左缘、示例卡左缘、按钮左缘 / 高、选项栏宽、源代码行高；与 `winui-Button.png`
（125%，除以 1.25 换算）对应项并排列出。

## 禁止

- Gallery 内 `Rect::new` 0 处（测试除外）；不改 `kanesumi-controls` / `kanesumi-element`。缺能力写进报告。
- 不动旧 `app.rs`；不推送；只在 `oc/dg-2` 提交。

## 交件

`docs/elegance/reports/dg-2.md`：API 一览（给 dg-3 / dg-5 工人看的「怎么写一页」，≤ 40 行）、逻辑像素对照表、
测试汇总行、截图路径、发现的控件问题清单。
