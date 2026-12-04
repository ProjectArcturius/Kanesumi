# dg-4 · 首页、全部控件、分类页、搜索与设置页

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §1.1。分支 `oc/dg-4`。
前置：dg-3a、de-a3（pane 搜索槽）、de-a5（GridView）、de-ap1（`AppearancePack`）均已合入 main。

## 要做的事（`kanesumi-gallery/src/`）

1. **控件卡**（`cards.rs`）：GridView 的项模板，目录表一项一张卡。项尺寸 320 × 96（临时值，登记）。
   左 `SymbolIcon` 32、右侧标题（`base`）+ 一句说明（`caption`，最多 2 行省略）；`Status::New / Updated / Preview`
   时右上角 `MetroInfoBadge`（文字档）。悬停 / 按下 / 焦点用 GridView 自带的项状态，不自画。
2. **首页**（`pages/home.rs`）：页标题「Kanesumi Gallery」+ 版本号（取 `CARGO_PKG_VERSION`）；
   「最近新增与更新」= 状态非 None 的控件卡；「全部分类」= 每类一张卡（图标 + 类名 + 项数）。不放外链图片 hero。
3. **全部控件页**：全部控件卡，按标题排序。
4. **分类页**（替换 dg-1 的占位）：该类控件卡。
5. **搜索**：de-a3 的 pane 搜索槽放 `MetroAutoSuggestBox`，按标题与说明（i18n 后的文本）做子串匹配，不分大小写；
   建议列表最多 8 项，选中即导航；回车无选中 → 「搜索结果」页（控件卡网格，0 结果时一句「没有找到 “xxx”」）。
   匹配函数放 `search.rs` 并单测（中文、英文大小写、空串、无结果）。
6. **设置页**：
   - 主题：`MetroRadioButtons`「浅色 / 深色 / 跟随系统」，即时生效（Win10 即时生效模型）；
   - 外观包：「Win10 / Win11（参考）」切换 `AppearancePack`（de-ap1 的 `apply`），即时生效；
   - 关于：版本、仓库地址（`MetroFormLink`；HyperlinkButton 尚未实现，报告记一笔）。
   设置不落盘（报告写「未做：持久化」）。

## 测试（新增）

- `search_matches_cjk_and_ascii_case_insensitive` 等 `search.rs` 单测。
- `home_lists_new_and_updated_only`、`category_page_lists_its_controls`、`theme_radio_switches_theme`、
  `appearance_switch_changes_control_radius`（Win11 包下 `corner_radius == Rounded(4)`）。

## 验收（原样执行，exit 0）

```bash
export CARGO_TARGET_DIR=~/kt/targets/dg-4 CARGO_INCREMENTAL=0
cargo test -p kanesumi-gallery -- --test-threads=1
cargo clippy --workspace --all-targets
KANESUMI_SNAPSHOT_DIR=~/.local/state/kanesumi/dg-4 KANESUMI_SNAPSHOT_SCALES=1,2 \
  KANESUMI_SNAPSHOT_THEMES=light,dark KANESUMI_SNAPSHOT_SIZE=960x630 \
  KANESUMI_SNAPSHOT_PAGES=home,all-controls,category-basic-input,settings \
  cargo run -p kanesumi-gallery --example offscreen_pages
```

报告附逻辑像素表：卡尺寸与间距、图标与文字竖向居中偏差、首页各区块左缘。

## 禁止

- 不改控件库；GridView / AutoSuggestBox 用不顺的地方写进报告。
- Gallery 内 `Rect::new` 0 处；不新增依赖；不推送；只在 `oc/dg-4` 提交。

## 交件

`docs/elegance/reports/dg-4.md`。
