# dg-8 · 布局四页（Border / Grid / StackPanel / VariableSizedWrapGrid）

上位：`docs/elegance/COVERAGE_2026-12-07.md`（26 页缺口里最便宜的一档），基准
`docs/elegance/winui2_gallery.tsv`（各 1 例）。分支 `oc/dg-8`。前置：dg-6 已合入。

## 范围

四个目录里还没有的布局页，全部用**已有**元素树控件，不新增库控件：

| 目录 id | 基准页 | 示例 |
|---|---|---|
| `border` | Border | 1：内容 + 边框 / 圆角 / 内边距的对照 |
| `grid` | Grid | 1：行列定义 + 跨行跨列（对应 XAML `Grid.Row/Column/RowSpan/ColumnSpan`） |
| `stack-panel` | StackPanel | 1：横排 / 竖排与间距 |
| `variable-sized-wrap-grid` | VariableSizedWrapGrid | 1：不等尺寸子项的换行排布（用 `AdaptiveGrid` / `tile_grid` 的现有能力，不行就用 `Wrap` 类容器并在报告说明） |

每页放在 `Layout` 分类，保留基准示例数（≥ 1），页面带说明与可操作选项（有可变属性就给）。

## 做法

1. `catalog.rs`：四个 `control!` 项 + `page_fn` 接页面；`Layout` 分类计数自动更新。
2. `pages/` 新文件；`PageBuilder` 写法；文案进 `gallery.ftl`，不硬编码中文。
3. 暴露控件缺陷 → 登记 `VISUAL_ISSUES.md`，不在本卡修。
4. `Status` 一律 `None`（口径待用户裁）。

## 验收

- `cargo test -p kanesumi-gallery`
- `cargo test -p kanesumi-element --test api_surface`（不改公共 API）
- `cargo clippy --workspace --all-targets` 告警数不高于 163
- `rg 'Rect::new' kanesumi-gallery/src/pages` 零命中
- 快照（960×630 @2×，亮/暗）：`border`、`grid`、`stack-panel`、`variable-sized-wrap-grid`
- 报告 `docs/elegance/reports/dg-8.md`：四页示例说明、截图清单、与基准页的对应。

## 禁止

- 不为做页新增库控件或依赖；不改已有页；不为过门改断言。
