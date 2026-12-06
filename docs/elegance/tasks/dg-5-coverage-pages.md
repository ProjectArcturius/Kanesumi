# dg-5 · 补齐已有控件的 Gallery 页（四批，只写页面）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §1.2、§三 D9/D10。每批一个分支 `oc/dg-5a` … `oc/dg-5d`，
可在 dg-3a 合入后依次派（同一时间只派一批）。

## 批次

| 批 | 页（目录表 id） |
|---|---|
| a 基本输入 | `split-button`、`radio-buttons`、`rating-control`、`color-picker`（`drop-down-button` 若 dg-3 未做则并入） |
| b 集合与导航 | `list-view`、`grid-view`、`tree-view`、`tab-view`、`breadcrumb-bar`、`pips-pager`、`pager-control`、`navigation-view`（页内嵌一个小号实例，演示 Left / LeftCompact / Top 切换） |
| c 对话框与状态 | `teaching-tip`、`info-bar`、`info-badge`、`tooltip`、`menu-flyout`、`menu-bar`、`command-bar-flyout`、`expander` |
| d 日期、媒体、动效、布局 | `calendar-view`、`calendar-date-picker`、`person-picture`、`animated-icon`、`parallax-view`、`two-pane-view`、`swipe-control`、`table`、`acrylic`（样式页，用 `kanesumi-canvas` 现有亚克力） |

## 每页的要求

1. 照 dg-2 报告里的「怎么写一页」写，每个示例有源码标记。
2. 示例从该控件在 `docs/CONTROL_SPEC.md` 里的章节取：**至少**「基本用法」+「一个可调选项」（禁用、模式、方向、选中模式之类，
   放选项栏，改了立即生效）+ 章节里列出的主要变体各一个。章节号写在页源文件顶部注释（`参 CONTROL_SPEC §<n>`）。
3. 示例数据用中性、真实感的中文内容（文件名、联系人、日期），不用 `Item 1 / foo`；不用灰方块占位图——要图标用 `Symbol`。
4. 页面只用控件的公开 API。用不了的（缺 API、默认值不对、看起来不对）**不绕、不修**，记进报告「控件问题」表
   （现象 / 页 / 截图路径 / 逻辑像素 / 怀疑的控件文件），并追加到 `docs/VISUAL_ISSUES.md`。
5. 每页至少一条测试：选项栏的选项改动后，控件的对应状态确实改变（用元素树测试驱动）。
6. 目录表对应项 `page` 填上；做完的项若控件是近期新增，`status` 设 `New`（以 `git log` 为据，报告写依据）。
   **b 批补充（调度者 2026-12-06）**：`catalog.rs` 目前没有 `list-view` / `grid-view` 两项（只有旧的 `list`），
   de-a5 的 ListView / GridView 无处挂页。b 批按 de-a5 控件补这两项目录项（`status = New`，依据 de-a5 合入），
   不把新控件塞进旧的 `list` 项；其余缺项同法处理并在报告列明。

## 验收（每批原样执行，exit 0）

```bash
export CARGO_TARGET_DIR=~/kt/targets/dg-5 CARGO_INCREMENTAL=0
cargo test -p kanesumi-gallery -- --test-threads=1
cargo clippy --workspace --all-targets
KANESUMI_SNAPSHOT_DIR=~/.local/state/kanesumi/dg-5<批> KANESUMI_SNAPSHOT_SCALES=2 \
  KANESUMI_SNAPSHOT_THEMES=light,dark KANESUMI_SNAPSHOT_SIZE=960x630 \
  KANESUMI_SNAPSHOT_PAGES=<本批页 id，逗号分隔> \
  cargo run -p kanesumi-gallery --example offscreen_pages
rg -c "Rect::new" kanesumi-gallery/src/pages
```

最后一条期望无输出。

## 禁止

- 不改 `kanesumi-controls` / `kanesumi-element` / `kanesumi-canvas`；不新增依赖；不推送；只在本批分支提交。
- 一页做不出来（控件根本不可用）就标「未实现」并写原因，不留空页冒充完成。

## 交件

`docs/elegance/reports/dg-5<批>.md`：逐页四态、每页示例清单与 SPEC 章节、控件问题表、截图目录。
