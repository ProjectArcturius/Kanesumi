# dg-5b · 集合与导航八页（交付）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §1.2、§三 D9/D10；任务书
`docs/elegance/tasks/dg-5-coverage-pages.md`。分支 `oc/dg-5b`。

**结论：八页完成**（`list-view` / `grid-view` / `tree-view` / `tab-view` / `breadcrumb-bar` /
`pips-pager` / `pager-control` / `navigation-view`）。每页都有基本用法、可调选项（改后立即生效）、
§ 列出的主要变体与源码标记；`catalog.rs` 补了 `list-view` / `grid-view` 两个新目录项（de-a5）。
发现 5 条控件问题（V34–V38），未改控件；其中 V34 让 ListView / GridView 的离屏首帧为空，
页面按公开开关关掉 Entrance 出图，缺陷态截图留在 `.oc/out/dg-5b/`。

## 一、逐页四态

| 页（SPEC） | 基本用法 | 可调选项（立即生效） | 主要变体 | 测试 | 截图 |
|---|---|---|---|---|---|
| `list-view`（§7） | 6 个最近文件，Symbol 图标 + 文件名 | 「只显示 3 项」→ `set_count(3/6)`，`item_count` 与实现区随之变化 | 两行项（行高 56）、多选联系人 | 2 条 | ✅ 亮/暗 |
| `grid-view`（§7） | 6 个应用磁贴，cell 120×88 | 「只显示 4 项」→ `set_count(4/6)` | 多选照片墙（spacing 8）、大磁贴 160×112 | 2 条 | ✅ 亮/暗 |
| `tree-view`（§27） | 工作 / 个人 / 归档，默认只展开「工作」（5 行） | 「全部展开」→ 递归改 `root.expanded`，可见行 5→12 | 预展开项目树（选中「设计稿」）、带选中项的个人目录 | 2 条 | ✅ 亮/暗 |
| `tab-view`（§25） | 3 个文档页签 | 「允许关闭」→ `closable`；「显示新增按钮」→ `add_enabled` | 8 页签溢出、只读页签 | 2 条 | ✅ 亮/暗 |
| `breadcrumb-bar`（§18） | 文档 / 项目 / Kanesumi / 设计稿 | 「窄容器（180 px）」→ 宽度 520↔180，`layout().ellipsis` 翻转 | 10 级长路径（420 宽折叠）、两级短路径 | 2 条 | ✅ 亮/暗 |
| `pips-pager`（§15） | 6 页、选中第 3 页、翻页按钮常显 | 「常显翻页按钮」→ `show_nav`，`prev_rect`/`next_rect` 显隐 | 12 页窗口（MaxVisiblePips=5）、纵向 8 页 | 2 条 | ✅ 亮/暗 |
| `pager-control`（§20） | 12 页、选中第 6 页（9 项数字窗口） | 「总是显示首末页」→ 窗口 7↔3 项 | 5 页全数字、20 页末页 | 2 条 | ✅ 亮/暗 |
| `navigation-view`（§28） | 页内 560×360 小号实例，Left、4 项 + 设置 | 「显示模式」单选：Left / LeftCompact / Top，`display_mode()` 立即变 | 两级子项、返回键 + 页脚 | 2 条 | ✅ 亮/暗 |

截图一览（16 张，`<页>-<light|dark>-2x.png`）见 §七；缺陷态两张见 `.oc/out/dg-5b/`。

## 二、每页示例清单与 SPEC 章节

页源文件顶部都写了 `参 CONTROL_SPEC §<n>`；每个示例用 `// [example:<id>]` 包住，
「源代码」块由 `source::snippet` + `include_str!` 截取。

### list-view（§7，含 de-a5「元素树 ListView / GridView」）

1. `list-view-basic` —— 基本用法：`ListView::new(6, …)`，Symbol + 文件名；选项「只显示 3 项」；
   输出「已打开：<文件名>」。
2. `list-view-two-line` —— 两行项：`with_item_height(56)`，标题 + 「今天 14:26 · 12 KB」。
3. `list-view-multiple` —— 多选：`SelectionMode::Multiple`，4 位联系人（姓名 + 邮箱）。

### grid-view（§7）

1. `grid-view-basic` —— 基本用法：`GridView::new(6, 120×88, …)`，应用图标 + 名称；
   选项「只显示 4 项」；输出「已打开：<应用名>」。
2. `grid-view-multiple` —— 多选照片墙：8 张照片、`with_spacing(8)`、Multiple。
3. `grid-view-large` —— 大磁贴：cell 160×112，4 个文档模板。

### tree-view（§27）

1. `tree-view-basic` —— 基本用法：工作（展开）/ 个人 / 归档；选项「全部展开」；
   输出「已选择：<行标签>」。
2. `tree-view-project` —— 预展开的项目树：项目 Kanesumi → 设计稿 / 源码 / 需求.md，选中「设计稿」。
3. `tree-view-selected` —— 带选中项：个人 → 照片 / 简历 / 阅读清单，选中「简历」。

### tab-view（§25）

1. `tab-view-basic` —— 基本用法：会议纪要.md / 路线图.md / 预算.xlsx；两个选项；
   输出「已切换到 / 已关闭 / 已新增」。
2. `tab-view-overflow` —— 页签溢出：8 个文档页签，宽 520 时横向滚动。
3. `tab-view-readonly` —— 只读页签：`closable = false`、`add_enabled = false`。

### breadcrumb-bar（§18）

1. `breadcrumb-bar-basic` —— 基本用法：四级路径；选项「窄容器（180 px）」；
   输出「已返回：<层级>（第 N 级）」。
2. `breadcrumb-bar-long` —— 长路径折叠：10 级、容器 420，前缀折进「…」。
3. `breadcrumb-bar-current` —— 仅当前层级：设置 / 外观，容器 260。

### pips-pager（§15）

1. `pips-pager-basic` —— 基本用法：6 页、选中第 3 页、`show_nav = true`；
   选项「常显翻页按钮」；输出「第 N 页 / 共 M 页」。
2. `pips-pager-many` —— 多页窗口：12 页、`max_visible_pips = 5`。
3. `pips-pager-vertical` —— 纵向排列：8 页、最多 5 个圆点、60×160。

### pager-control（§20）

1. `pager-control-basic` —— 基本用法：12 页、选中第 6 页；选项「总是显示首末页」；
   输出「第 N 页 / 共 M 页」。
2. `pager-control-short` —— 少页数：5 页全部数字。
3. `pager-control-edge` —— 末页：20 页、选中第 20 页，Next / Last 隐藏。

### navigation-view（§28）

1. `navigation-view-basic` —— 基本用法：560×360 小号实例，Left、首页 / 库 / 收藏 / 账户 + 设置；
   选项单选 Left / 图标栏 / 顶栏；输出「已打开：<项>」。
2. `navigation-view-hierarchy` —— 两级子项：项目 Kanesumi（设计稿 / 源码，展开）+ 项目 Ether + 归档。
3. `navigation-view-back` —— 返回键 + 页脚：`back_visible`、footer「帮助」；输出「已请求返回上一页。」

## 三、目录表与 status

- `catalog.rs` 的 `CONTROLS` 补了两项 `list-view` / `grid-view`（Collections，`status = New`），
  并把八项的 `page` 字段指向各自页面；`page_fn` 同步加了八个分支（`page` 是目录表契约，
  `page_fn` 是 `frame.rs` 的实际取页入口，只填一处会漂移）。
- `status` 依据 `git log`：

  ```
  8a77094 2026-12-04 feat(controls): 新增 ListView / GridView 与 ItemTemplate 虚拟化。
  f5df58f 2026-08-12 feat(tree_view): 移植 WinUI 2 TreeView —— 层级树
  69771d0 2026-08-12 feat(tab_view): 移植 WinUI 2 TabView —— Chrome 式标签页
  1fc0ab8 2026-08-12 feat(breadcrumb): 移植 WinUI 2 BreadcrumbBar —— 面包屑导航 + 超宽折叠
  d39ccfe 2026-08-12 feat(controls): 移植 WinUI 2 自足开源控件第一批 —— … PipsPager …
  855300a 2026-08-12 feat(pager_control): 移植 WinUI 2 PagerControl（NumberPanel 模式）
  195f4ca 2026-08-12 feat(navigation_view): 移植 WinUI 2 NavigationView —— 侧边导航
  ```

  所以只有 `list-view` / `grid-view` 标 `New`（de-a5），其余六项保持 `None`。
- 新文案 `control-list-view` / `control-grid-view`（含 summary）加在 `i18n/zh-CN/gallery.ftl`；
  `catalog::tests::title_and_summary_keys_exist_in_source_locale` 覆盖。

## 四、逻辑像素（960×630@1×，整壳，元素树量测）

用临时集成测试（`support` 同款夹具，量完即删，未进提交）读元素树矩形：

| 页 | 控件 | 矩形（逻辑 px） |
|---|---|---|
| `list-view` | 三个 `ListView` | 520×240 @ (140, 264.2)；520×280 @ (140, 649.2)；520×224 @ (140, 1074.1) |
| `grid-view` | 三个 `GridView` | 520×184 @ (140, 264.2)；520×208 @ (140, 593.2)；520×232 @ (140, 946.1) |
| `tree-view` | 三个 `MetroTreeView` | 520×160 @ (140, 264.2)；520×200 @ (140, 569.2)；520×140 @ (140, 939.5) |
| `tab-view` | 三个 `MetroTabView` | 520×40 @ (140, 264.2) / (140, 489.2) / (140, 674.1) |
| `breadcrumb-bar` | 三个 `MetroBreadcrumbBar` | 520×26 @ (140, 264.2)；420×26 @ (140, 449.2)；260×26 @ (140, 620.1) |
| `pips-pager` | 三个 `MetroPipsPager` | 160×24 @ (140, 264.2) / (140, 449.2)；60×160 @ (140, 618.1) |
| `pager-control` | 三个 `MetroPagerControl` | 520×40 @ (140, 264.2)；420×40 @ (140, 449.2)；520×40 @ (140, 634.1) |
| `navigation-view` | 三个 `MetroNavigationView` | 560×360 @ (140, 264.2) / (140, 794.5) / (140, 1299.5) |

页内容左缘 140 与 dg-2 的按钮页一致；三张卡片的第一张都在 y=264.2。
`h.assert_contained()` 对八页全部通过（无越界）。

## 五、测试与验收

新增 16 条（8 条行为 + 8 条源码标记）：

| 页 | 行为测试 | 断言 |
|---|---|---|
| `list-view` | `short_option_recounts_and_click_reports` | 选项 → `item_count 6→3`；点首行 → `selected_indices == [0]`、输出「已打开：季度预算.xlsx」 |
| `grid-view` | `short_option_recounts_and_click_reports` | 选项 → `item_count 6→4`；点首格 → `[0]`、输出「已打开：文件」 |
| `tree-view` | `expand_all_option_changes_visible_rows_and_click_reports` | 选项 → 可见行 5→12；点第 3 行 → `selected == [0,1]`、输出「已选择：项目 Ether」 |
| `tab-view` | `closable_option_and_tab_actions` | 关「允许关闭」→ `closable == false`、`close_rect` 为 None；恢复后关闭首签 → 剩 2 项、输出；＋ 新增 → 「新文档 3」并选中 |
| `breadcrumb-bar` | `narrow_option_folds_path_and_click_reports` | 窄容器 → 宽 180、`layout().ellipsis == true`；点首项 → 「已返回：文档（第 1 级）」 |
| `pips-pager` | `nav_option_changes_visibility_and_pip_click_reports` | 取消常显 → `show_nav == false`、`prev_rect` 为 None；点第 5 个圆点 → `selected_index == 4`、输出「第 5 页 / 共 6 页」 |
| `pager-control` | `first_last_option_changes_window_and_next_reports` | 默认窗口 7 项；扫出 Next 命中点并点击 → `selected_index 5→6`、输出「第 7 页 / 共 12 页」；选项关 → 窗口 3 项 |
| `navigation-view` | `mode_option_switches_display_mode_and_settings_reports` | 单选图标栏 → `display_mode == LeftCompact`；顶栏 → Top；回 Left 后点设置项 → 输出「已打开：设置」 |

验收命令（原样执行，均 exit 0）：

```
cargo test -p kanesumi-gallery -- --test-threads=1
  73 passed（lib）+ 18 + 17 + 1（集成）+ 0 doctest；failed 0
cargo clippy --workspace --all-targets
  Finished dev profile；exit 0（仓内既有警告，未新增我们文件的告警）
KANESUMI_SNAPSHOT_DIR=/home/rain/.local/state/kanesumi/dg-5b KANESUMI_SNAPSHOT_SCALES=2 \
  KANESUMI_SNAPSHOT_THEMES=light,dark KANESUMI_SNAPSHOT_SIZE=960x630 \
  KANESUMI_SNAPSHOT_PAGES=list-view,grid-view,tree-view,tab-view,breadcrumb-bar,pips-pager,pager-control,navigation-view \
  cargo run -p kanesumi-gallery --example offscreen_pages
  16 张 1920×1260，exit 0
! rg -q 'Rect::new' kanesumi-gallery/src/pages
  exit 0（无输出）
```

## 六、控件问题（未修，已登记 `docs/VISUAL_ISSUES.md` V34–V38）

| # | 现象 | 页 | 截图 | 逻辑像素 | 怀疑的控件文件 |
|---|---|---|---|---|---|
| V34 | ListView / GridView 的 Entrance 与 realize 在增量合成下丢首批项：节点级 `painted` 有 6 条文字命令，合成 Scene / PNG 卡片为空；`with_entrance(false)` 后同页出现 6 行文字与图标。页面按公开开关关掉 Entrance 出图，未改控件 | `list-view`、`grid-view` | `.oc/out/dg-5b/defect-{list,grid}-view-blank-light-2x.png`；修复后 `dg-5b/list-view-*-2x.png`、`grid-view-*-2x.png` | 卡片 520×240 / 520×184 @ (140,264) | `kanesumi-controls/src/list_view_control.rs:939`（realize）、`:1001`（只 invalidate_measure） |
| V35 | `ListView` / `GridView` 没有运行时 `set_selection_mode`：字段私有，唯一入口是构造期 `with_selection_mode`；页面只能把 Single / Multiple 做成静态变体，选项栏改用数据条数 | `list-view`、`grid-view` | `dg-5b/list-view-*-2x.png` | 三例 520×240 / 280 / 224 | `kanesumi-controls/src/list_view_control.rs:160`（字段）、`:233`（builder） |
| V36 | `MetroNavigationView::with_mode` 不同步 pane 展开态：`with_mode(LeftCompact)` 仍 `pane_expanded = true`，`pane_width()` 给 320；页面换档时补 `set_pane_expanded(mode == Left)` | `navigation-view` | `dg-5b/navigation-view-*-2x.png` | 560×360 @ (140,264) | `kanesumi-controls/src/navigation_view.rs:426`、`:485`、`:370` |
| V37 | `MetroPipsPager::measure()` 只算圆点段（6 页 72×20），两侧 20×20 翻页按钮画在 `center±24`，宿主按自然宽排版时被自身裁剪切掉；页面显式给 160×24 | `pips-pager` | `dg-5b/pips-pager-*-2x.png` | 160×24 @ (140,264) | `kanesumi-controls/src/pips_pager.rs:134`、`:234`、`:390` |
| V38 | `MetroTreeView` 没有按路径展开 / 全部展开的公开 API（`toggle_node` 私有）；页面只能改公开 `root` 再递归 | `tree-view` | `dg-5b/tree-view-*-2x.png` | 520×160 @ (140,264) | `kanesumi-controls/src/tree_view.rs:235`、`:78` |

## 七、截图目录与像素断言

- 正式图：`/home/rain/.local/state/kanesumi/dg-5b/`，共 16 张
  （`<页>-<light|dark>-2x.png`，每张 1920×1260）。
- 缺陷态证据：`.oc/out/dg-5b/defect-list-view-blank-light-2x.png`、
  `defect-grid-view-blank-light-2x.png`（未进 git，按守则 13 放 `.oc/out`）。

**没有读图**（守则 12 / 14），只做像素断言：

- 16 张均 1920×1260，单图 417–645 种颜色；亮色内容区深色文字 2523–9630 px，暗色亮文字 1095–9249 px。
- `list-view`（亮）：6 条文字行带 y=556–982，间距 80 px = 逻辑 40；蓝色图标包围盒 (310,554)-(330,981)。
- `tree-view`（亮）：5 条行带 y=544–792，间距 56 px = 逻辑 28（5×28=140 + 20 余量）。
- `grid-view`（亮）：蓝色图标 4359 px，包围盒 (376,564)-(1167,794)，对应两行磁贴。
- `pips-pager`（亮）：强调色 1329 px；`pager-control` 1563 px；`navigation-view` 选中条 + 模式单选 358 px。
- 亮/暗两套都存在文字与强调色，不是空白页。

## 八、还没做的 / 没验证的

- **没读图**。按守则 12 / 14 未把 PNG 送进上下文，只做 §七 的像素断言；字距、基线、卡片内边距
  这类只能人眼判断的，**需要你看图**。
- **只验了离屏 CPU 光栅器**（`offscreen_pages`），Plasma / Wayland 实机未跑；任务书只要求离屏验收。
- **交互态没有截图**：菜单展开、页签关闭后的选中、导航 Compact / Top 档、分页器点 Next 后的图都没有；
  这些行为由元素树测试覆盖，不是图证。
- **ListView / GridView 的 Entrance 被页面关掉**（V34）：入场动画本身没有在页面里演示；
  V34 的证据是「合成 Scene 无文字 / PNG 空卡片」与「关掉后 8050 深色像素」，未在 GPU 实机复现。
- **ListView / GridView 的选中模式没有做成可调选项**（V35）：Single / Multiple 只在两个静态示例里；
  选项栏调的是数据条数。这是控件 API 缺口，页面没有另造开关。
- **`navigation-view` 的页内实例只截了初始 Left 档**；LeftCompact / Top 的像素图未出，测试断言了
  `display_mode()`，`h.idle(0.4)` 等过 pane 动画。
- **`breadcrumb-bar` 末项是否可点**未验证：规范说当前项不可点，页面不依赖该行为；未开卡。
- 亮/暗主题只断言「有文字 / 有强调色」，没有逐色对 SDK 真值；本批只写页面。

## 九、范围外发现

1. `assets/kanesumi-assets` 子模块在本工作树未初始化：`cargo clippy` 会先在 `kanesumi-anim`
   的 `tokens_match_assets` 上失败。已用本机对象 `git submodule update --init assets/kanesumi-assets`
   检出到钉住的 `b05370d`（无网络、无代码改动）；dg-5a 也踩过同一条。
2. 对 `pages/mod.rs` 跑 `rustfmt` 会递归格式化它声明的既有模块，曾把 `button.rs` / `migrated.rs` /
   `split_button.rs` 一并改动；已 `git checkout` 还原，只保留八个新页文件的格式。
3. 仓内既有 clippy 警告（controls 41、harness 22、canvas 11 等）与 rustfmt 漂移未处理；
   本批只保证新页无新增告警。
4. `catalog.rs` 既有测试的 `assert!` 换行与 rustfmt 不一致；为避免把无关格式带进提交，未跑整文件 rustfmt。

## 十、需要你做的

1. **看图**确认八页观感，尤其是：
   - list / grid 关掉 Entrance 后的首帧（V34 的取舍）；
   - `navigation-view` 560×360 小号实例与 Left 档；
   - `pager-control` 的 7 项数字窗口与 `pips-pager` 的 160×24 宽度。
2. 定 V34 是否开 dc 卡（建议优先：它让 realize 型控件在增量合成下首帧空白）；
   V35–V38 是否攒进下一批 dc。
3. 确认 `status` 口径：按 de-a5 新增时间，`list-view` / `grid-view` 标 `New`，其余六项 `None`。
4. 确认页面关 Entrance 可接受；若要求演示入场动画，需要先修 V34，再把 `with_entrance(false)` 去掉。

## 十一、下一步

- 合入后派 **dg-5c**（对话框与状态 8 页）。c 批注意 `MetroTooltip` / `MenuFlyout` 的弹出层在
  离屏快照里是否可见（本批未涉及弹层截图）。
- V34 修复后，b 批的 `list-view` / `grid-view` 页面可以去掉 `with_entrance(false)`，恢复默认入场。
