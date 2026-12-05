# de-a3 · NavigationView 补齐到 WinUI 2

上位：`docs/DEFAULT_ELEGANCE_PLAN.md` §三-3。分支 `oc/de-a3`，**基于已合入 de-a1 的 main**（调度者建好）。

## 目标

C# Ncrust 的整个外壳是一个 `muxc:NavigationView`（`PaneDisplayMode="Auto"`、顶部 `AutoSuggestBox`、
`NavigationViewItemHeader`「我的音乐」、`FooterMenuItems`、`IsSettingsVisible`、`OpenPaneLength="240"`）。
Rust 版因 `MetroNavigationView` 缺这些能力，只能用 Border + Stack + 按钮手拼 80 行、宽度手填、不会自适应。
本书让「照抄 XAML 属性」在 Kanesumi 里成立。

## 数值真源（只许从这里取，报告逐条写出处）

1. `docs/CONTROL_SPEC.md` §28（已有：Item 高 40、icon 16、字 14、选中条 3×16、Compact 48、Expanded 320）。
2. `docs/research/2026-09-22_uwp_constants.md` 中 `NavigationView*` 各节（§5.5x–5.6x，取自 OS `generic.xaml`，
   带行号）——ItemHeader、ItemSeparator、AutoSuggestBox 区、PaneToggle 的尺寸 / 边距从这里取。
3. WinUI 2 公开属性默认值：`CompactModeThresholdWidth = 641`、`ExpandedModeThresholdWidth = 1008`、
   `OpenPaneLength = 320`、`CompactPaneLength = 48`、`PaneDisplayMode = Auto`。
   （2026-12-04 补：dv-1 合入后，641 / 1008 一律引用 `kanesumi_core::sizes::breakpoints::{COMPACT, EXPANDED}`，不写字面量。）
4. 上面三处都没有的数值：**不许自定**，在报告「缺值」节列出，代码里用最近的已有常量并加注释
   `// 临时值：<原因>`，同时追加登记到 `docs/CANON_VS_TEMPORARY.md`（编号用 T80–T89）。

## 要做的事（`kanesumi-controls/src/navigation_view.rs`，必要时 `kanesumi-element/src/props.rs`）

1. `NavigationPaneMode::Auto`：每次 arrange 按自身宽度解析 —— `≥ expanded_threshold` → `Left` 且展开；
   `≥ compact_threshold` → `LeftCompact` 收起；否则 `LeftMinimal` 收起。跨档时 pane 宽走现有动画路径，
   不重量测内容（铁律：动画只动视觉）。`MetroNavigationView::new()` 的默认模式改为 `Auto`。
   公开字段 / 链式设置：`compact_mode_threshold_width`、`expanded_mode_threshold_width`、`open_pane_length`
   （替换写死的 320；`Left` 展开宽、覆盖式展开宽都取它）、`compact_pane_length`（默认 48）。
2. 项种类：`NavigationViewItem::header(label)`（= `NavigationViewItemHeader`：不可选、不可聚焦、无 icon，
   收起成图标栏时整项隐藏）与 `NavigationViewItem::separator()`。点击 / 键盘导航跳过这两类。
   `NavigationItemInvoked` 的索引语义不变（仍是 `items` 里的下标，含 header / separator 的位置）。
3. `IsSettingsVisible`：字段 `settings_visible: bool`（默认 true，同 WinUI），为 true 时在 footer 末尾画
   「设置」项（label 经 i18n：`kanesumi-i18n` 现有字符串表有就用，没有就新增键 `nav.settings`，中英两份）。
   点它发新动作 `NavigationSettingsInvoked`。
4. `AutoSuggestBox` 槽：`kanesumi-element` 的 `LayoutRole` 新增变体 `PaneSearch`（文档：对应
   `NavigationView.AutoSuggestBox`）。`MetroNavigationView::arrange` 把 role 为 `PaneSearch` 的子节点排进 pane
   顶部（汉堡键行之下）的搜索区，其余子节点照旧排进内容区。pane 收起（Compact / Minimal）时搜索区子节点
   不可见、不命中（WinUI 收起时显示放大镜按钮，点它展开 pane；本书做这个按钮，图标用 L0 字形 `Search`）。
5. 选中指示条、悬停 / 选中底色已存在，不改值。

## 测试（新增）

- Auto 三档：同一控件在宽 1200 / 800 / 500 下 arrange，分别断言模式解析为 Left 展开 / LeftCompact / LeftMinimal，
  内容区左缘分别 = `open_pane_length` / 48 / 0（按现有内容区公式，若公式另有 Header Margin 偏移就按公式断言）。
- header / separator 不可选：点击其行不发 `NavigationItemInvoked`；Down 键从其上一项直接跳到下一可选项。
- PaneSearch：插入一个 `MetroAutoSuggestBox`（`LayoutProps` 的 role = PaneSearch），展开时其 rect 在 pane 内、
  宽 ≤ `open_pane_length`；收起时不可命中。
- `settings_visible = true` 时 footer 多一项，点它发 `NavigationSettingsInvoked`。

## 验收（原样执行，exit 0）

```
cargo test -q -p kanesumi-element
cargo test -q -p kanesumi-controls
cargo test -q -p kanesumi-gallery
cargo test -q -p kanesumi-element --test api_surface
cargo clippy -q -p kanesumi-element -p kanesumi-controls --all-targets
```

另交截图（亲自看过再交）：gallery 的 NavigationView 示例在 1200 / 800 / 500 宽各一张，深色主题，
路径写进报告（持久目录 `~/.local/state/kanesumi/de-a3/`，不写 `/tmp`）。

## 禁止

- 旧测试因默认模式改为 Auto 而红：**停下**列出，不改断言。不改选中条 / 底色等既有视觉值。
- 不新增依赖；不碰 `kanesumi-harness/src/platform*`、`kanesumi-render`。
- 不推送；只在 `oc/de-a3` 提交（Conventional Commits，中文正文，每句句号）。

## 交件

`docs/elegance/reports/de-a3.md`：改动文件、数值出处表、缺值 / 临时值清单、新测试名、验收汇总、截图路径、四态。

## 附注（dv-1，2026-12-05）

`breakpoints::COMPACT` = 641 / `breakpoints::EXPANDED` = 1008 已由 dv-1 收进
`kanesumi_core::sizes::breakpoints`。Auto 三档断点直接引用这两个常量，不要再写字面量。
`TreeApp::on_width_class` / `WidthStates<T>` 同批提供，导航壳自己的档位切换仍按本卡实现。
