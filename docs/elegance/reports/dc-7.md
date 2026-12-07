# dc-7 · V35 / V36 / V37 / V38 / V44：控件侧五处小缺陷

分支 `oc/dc-7`。五项互相独立，各自一个代码提交：

- `d9931ae` `feat(list_view): 补运行时选择模式 setter，Gallery 现场切换三档。`（V35）
- `4785797` `fix(navigation_view): with_mode 同步 pane 展开态，LeftCompact 不再初始 320 宽。`（V36）
- `2b68489` `fix(pips_pager): 自然宽计入两侧翻页按钮，按钮不再被自裁剪切掉。`（V37）
- `7544fb9` `feat(tree_view): 补编程式展开 API（expand_path / expand_all / collapse_all）。`（V38）
- `3521a15` `fix(parallax_view): arrange 同步 viewport，set_scroll_offset 不再被夹成 0。`（V44）

证据目录 `.oc/out/dc-7/`（未入库，按守则 13）。快照目录
`~/.local/state/kanesumi/dc-7/`。

## 一、结论

| 项 | 原缺陷 | 修法 | 回归测试 |
|---|---|---|---|
| V35 | `selection_mode` 私有，只能构造期设置；壳高亮不会随运行时改选同步 | 新增 `set_selection_mode`，按 None 清空 / Single 收窄 / Multiple 保留改集合；realize 时对已实现项壳对账 | `runtime_selection_mode_clears_narrows_and_preserves` 等 4 条 |
| V36 | `with_mode` 只写 `mode`，`pane_expanded` 仍为缺省 true，LeftCompact 初始 `pane_width()` = 320 | 链式设置时同步展开态与进度：Left 展开、Compact / Minimal 收起、Auto 交给 `resolve_auto` | `with_mode_syncs_pane_expansion` |
| V37 | `measure` 只算圆点段，两侧 20×20 翻页按钮在自然宽下被自身裁剪切掉 | `measure` 在常显时预留两侧；按钮定位 / 圆点居中改用纯圆点段 `pips_size()` | `measure_includes_nav_buttons`、`natural_width_reserves_nav_buttons` |
| V38 | `toggle_node` 私有，调用方改 `root` 自行递归 | 公开 `expand_path` / `expand_all` / `collapse_all`，路径先核验、失败不留半截副作用 | `programmatic_expand_path_and_all` |
| V44 | `arrange` 不写回 `viewport`，`max_shift = ratio × 0`，位移恒 0 | arrange 先把自身矩形宽写进 `viewport`，再算位移与夹紧 | `arrange_syncs_viewport_for_clamping` |

验收摘要：`kanesumi-controls` lib 1193 passed / 0 failed，`kanesumi-gallery`
156 + 18 + 17 + 1 passed / 0 failed；clippy 精确命令 exit 0、**163** 条 warning
行（与改前一致，改动文件零新增）；12 张快照 1920×1260。

## 二、V35 · ListView / GridView 运行时选择模式

### 2.1 改前红

先只加测试、不实现 API：`error[E0599]: no method named 'set_selection_mode'`
（`ListView` 4 处、`GridView` 1 处），日志 `.oc/out/dc-7/v35-red.log`。这是
**类型级红**：缺陷本身是「没有运行时入口」，无法用旧 API 写出语义断言。

### 2.2 修法

`ListView::set_selection_mode(&mut self, mode: SelectionMode)`：

- `None` → `ListSelection::clear()`（焦点行 `lead` 保留：焦点 ≠ 选中）；
- `Single` → 收窄到一项：优先 `lead` 若它在选中集合里，否则取最小选中项；
  本来就是空集合则保持空（不凭空造选中项）；
- `Multiple` → 保留现有集合（从 None 回来时保持「没有选中」）；
- 模式未变直接返回，不做归一化。

壳的选中底是控件**子节点**自己的 `selected` 字段，不会自动重读父状态。因此
`realize` 末尾对全部已实现壳做一次幂等对账（只在状态不同时
`edit.invalidate_paint`）；`Tree::edit` 默认置量测失效并触发 realize，Gallery
回调因此只需调用 setter。`GridView::set_selection_mode` 转发给内部 `ListView`。

### 2.3 API 形状

```rust
// list_view_control.rs
pub fn set_selection_mode(&mut self, mode: SelectionMode);
// GridView 同名转发
pub fn set_selection_mode(&mut self, mode: SelectionMode);
```

### 2.4 改后绿

- `list_view_control::tree_tests::runtime_selection_mode_clears_narrows_and_preserves`：
  Multiple 下点 [0, 2] → 再设 Multiple 保留 → Single 收窄到 lead 2 且壳 0 灭、
  壳 2 亮 → None 清空且焦点仍为 2 → Multiple 保留空集合。
- `list_view_control::tree_tests::grid_view_forwards_runtime_selection_mode`。
- Gallery：list-view / grid-view 选项栏新增「选中模式」单选组（i18n 只补 zh-CN
  源，其余语言走既有 fallback），页面测试
  `pages::list_view::tests::selection_mode_option_switches_live`、
  `pages::grid_view::tests::selection_mode_option_switches_live` 覆盖
  「单选 → 多选加选 → 单选收窄 → 无清空」的现场切换链。

## 三、V36 · NavigationView 模式与 pane 展开态同步

### 3.1 改前红

先加测试：`with_mode(LeftCompact)` 后 `assert!(!compact.pane_expanded)` 当场失败
（`LeftCompact 初始应收起`），`pane_width()` 仍给 320。日志
`.oc/out/dc-7/v36-red.log`。

### 3.2 修法

`with_mode`（`navigation_view.rs:430`）在写 `mode` 的同时落位初始态：

| 模式 | `pane_expanded` | 进度 |
|---|---|---|
| `Left` | true | `jump_to(1.0)` |
| `LeftCompact` | false | `jump_to(0.0)` |
| `LeftMinimal` | false | `jump_to(0.0)`（无图标栏，`pane_width()` = 0） |
| `Auto` | 不动 | 不动，交给 `resolve_auto` 首次 arrange |
| `Top` | 不动 | 无左侧 pane |

用 `jump_to` 而不是 `set_pane_expanded`：这是构造期初始态，不该先画 320 再动画收到 48。
`Auto` 保持缺省（展开进度 1.0、`auto_initialized = false`），首帧
`resolve_auto` 直接按宽度落位。

### 3.3 API 形状

```rust
// navigation_view.rs
pub fn with_mode(mut self, mode: NavigationPaneMode) -> Self; // 行为变更，签名不变
```

### 3.4 改后绿

`navigation_view::tests::with_mode_syncs_pane_expansion` 覆盖 Left / LeftCompact /
LeftMinimal / Auto 四档：Compact 宽度 = 48、Minimal = 0、Left = 320，Auto 保留缺省
交给 `resolve_auto`。

## 四、V37 · PipsPager 自然宽不含翻页按钮

### 4.1 改前红

`measure()` 对 6 页返回 `(72, 20)`；测试期望 `(120, 20)`（72 圆点 + 两侧各
20 按钮 + 4 间距）。元素树夹具同样：自然宽 72，Prev 落在 `x = -24`，被 paint 的
自身裁剪切掉。日志 `.oc/out/dc-7/v37-red.log`。

### 4.2 修法

`pips_pager.rs:140` 的 `measure()` 在 `show_nav && number_of_pages > 0` 时预留
`2 × (NAV_SIZE + NAV_GAP)`；首 / 尾只显示单侧按钮也按两侧预留，翻页时宽度不跳。
hover-only（`show_nav = false`）不预留 —— 指针进入就改布局会违反「动画只动视觉属性」，
此限制保留并写进注释。

新增私有 `pips_size()`（`pips_pager.rs:154`）只算圆点段：`pip_rects` 与
`nav_rect_for` 必须按纯圆点段居中，否则 `measure` 含按钮后再居中一次会把 Prev
推到左缘外（本次实现时实际踩到，测试 `natural_width_reserves_nav_buttons` 抓住）。
纵排时按钮 20 宽、圆点段仅 12 宽，交叉轴也让到 20。

间距 4 收进 `kanesumi_core::sizes::PIPS_NAV_GAP`（`sizes.rs:174`）—— 生产段新增
裸尺寸常量会被 `size_discipline` 闸门拒绝；控件保留语义名 `NAV_GAP` 引用该令牌。

### 4.3 API 形状

```rust
// pips_pager.rs
pub fn measure(&self) -> (f32, f32);          // 行为变更，签名不变
fn pips_size(&self) -> (f32, f32);            // 私有：纯圆点段
// kanesumi-core/src/sizes.rs
pub const PIPS_NAV_GAP: f32 = 4.0;
```

### 4.4 改后绿

- `pips_pager::tests::measure_includes_nav_buttons`：6 页无按钮 72×20；常显
  120×20；首 / 尾仍 120；纵排 20×168、无按钮 12×120。
- `pips_pager::tree_tests::natural_width_reserves_nav_buttons`：自然宽 120，
  Prev / Next 中心都落在控件矩形内，`assert_paint_within` 通过。

## 五、V38 · TreeView 编程式展开

### 5.1 改前红

先加测试、不实现 API：`error[E0599]: no method named 'expand_path' /
'collapse_all' / 'expand_all'`。同样是类型级红（缺陷是「没有公开入口」）。日志
`.oc/out/dc-7/v38-red.log`。

### 5.2 修法

`tree_view.rs` 新增三个入口（`expand_path` :260、`expand_all` :292、
`collapse_all` :297）：

- `expand_path(&[usize])`：先整条路径核验，越界直接返回 false、**不做半截展开**；
  然后逐级把祖先与目标置 `expanded = true`（等价于依次点开各层 chevron）。叶子
  没有展开态，只展开祖先。有变化时记 `toggled` 并重启 chevron 翻转动画（复用
  `restart_toggle_anim`，点击路径 `toggle_node` 同源）。
- `expand_all` / `collapse_all`：递归改「有子节点」节点的展开态；全量操作不是一个
  节点的翻转，有变化时清 `toggled`，免得旧 chevron 动画继续指向某一行。
- 三者返回「是否有变化」，调用方可据此决定失效；展开会改可见行数，仍须经
  `Tree::edit` 置量测失效（与 `set_count` 同一契约）。

### 5.3 API 形状

```rust
// tree_view.rs
pub fn expand_path(&mut self, path: &[usize]) -> bool;
pub fn expand_all(&mut self) -> bool;
pub fn collapse_all(&mut self) -> bool;
```

### 5.4 改后绿

`tree_view::tests::programmatic_expand_path_and_all`：坏路径 `[0, 9]` 拒绝且祖先
不动；`[0, 0]` 展开祖先与目标（标签序列 `文档/项目/源码/图片`）；重复调用幂等；
`collapse_all` 后 2 行、`expand_all` 后 4 行，各自再调幂等。

Gallery `pages::tree_view` 的「全部展开」选项改为调用
`view.expand_all() / view.collapse_all()`（`tree_view.rs:190-193`），删掉手写递归
`set_all_expanded`；页面测试追加「再点一次全部收起 → 3 行」的往返断言。

## 六、V44 · ParallaxView 不同步 viewport

### 6.1 改前红

520 宽宿主、`set_scroll_offset(240)` 后 `viewport` 仍为 0（测试首断言
`left: 0.0 / right: 520.0`），`shift = 240 × 0.5` 被 `max_shift = 1.0 × 0`
夹成 0，子节点不动。日志 `.oc/out/dc-7/v44-red.log`。

### 6.2 修法

`parallax_view.rs:125` 的 `arrange` 在算 `content_rect` **之前**写
`self.viewport = rect.size.width.max(0.0)`，同帧的 `shift()` / `max_shift()` 即
使用真实视口宽，宿主只调 `set_scroll_offset` 也生效。页面不再需要手写 `viewport`。

### 6.3 API 形状

无签名变化；`arrange` 副作用新增「同步 `viewport`」。
`pub fn set_scroll_offset(&mut self, v: f32)` 仍是运行时入口。

### 6.4 改后绿

`parallax_view::tree_tests::arrange_syncs_viewport_for_clamping`：520 宽宿主
`viewport == 520`；偏移 240 → 位移 120（旧实现 0）且不超过 `max_shift`；偏移
10000 → 夹到 520（`max_shift_ratio × viewport`）。

Gallery `pages::parallax_view::tests::offset_and_ratio_options_change_shift` 追加
断言：`viewport == h.rect(view).width`、`max_shift == 520`；原有默认位移 60、
改档后 240 的断言保持通过。

## 七、页面去绕行位置

| 项 | 文件:行 | 去掉了什么 |
|---|---|---|
| V35 | `kanesumi-gallery/src/pages/list_view.rs:169`、`:195` | 选项栏加「选中模式」单选组，动作调 `set_selection_mode`（原先只能静态变体） |
| V35 | `kanesumi-gallery/src/pages/grid_view.rs:157`、`:183` | 同上（GridView 转发） |
| V37 | `kanesumi-gallery/src/pages/pips_pager.rs:44-50`、`:56-62` | 两个横排示例删 `with_width(160)` 的绕行，改 `with_h_align(Align::Start)` 按自然宽排版 |
| V38 | `kanesumi-gallery/src/pages/tree_view.rs:188-193` | 删 `set_all_expanded` 手写递归，改 `view.expand_all() / collapse_all()` |
| V44 | `kanesumi-gallery/src/pages/parallax_view.rs:72-77` | `viewport(offset, ratio)` 去掉 width 参数与 `view.viewport = width` 手写 |
| V44 | 同文件 `:100`、`:112`、`:140` | 三处调用点改为两参：`band` / `basic_example` / `clamped_example` |

V36 的 Gallery 页在**运行时**换档仍走 `view.mode = …` + `set_pane_expanded(…)`
（`kanesumi-gallery/src/pages/navigation_view.rs:180-184`）：`with_mode` 是构造期
入口，任务未要求新增 `set_mode`，此处未扩范围。

## 八、验收

### 8.1 `cargo test -p kanesumi-controls`

exit 0。lib **1193 passed / 0 failed / 1 ignored**；全部 integration 目标与
doctest 0 failed（日志 `.oc/out/dc-7/accept-controls.log`）。

### 8.2 `cargo test -p kanesumi-gallery`

exit 0。lib **156 passed / 0 failed**；`behavior_controls` 18、`behavior_input` 17、
`nav_hierarchy_snapshot` 1，均 0 failed（日志 `.oc/out/dc-7/accept-gallery.log`）。

### 8.3 `cargo clippy --workspace --all-targets`

精确命令 exit 0。`grep -c '^warning: '` = **163**（与 dc-5 / dc-6 记录的上限一致，
未新增）。为排除 cargo 缓存只回放部分诊断，另用全新 `CARGO_TARGET_DIR` 全量跑一次，
同为 exit 0 / 163 行（`.oc/out/dc-7/clippy-fresh.log`）。改动文件中的 warning 只有
既有的 collapsible-if（`navigation_view.rs:944/1544/1656/1680/2606`、
`tree_view.rs:918` 的 `find_engine`），新代码零告警。

### 8.4 快照（960×630 @2×，亮 / 暗）

```bash
KANESUMI_SNAPSHOT_DIR=/home/rain/.local/state/kanesumi/dc-7 KANESUMI_SNAPSHOT_SCALES=2 \
KANESUMI_SNAPSHOT_THEMES=light,dark KANESUMI_SNAPSHOT_SIZE=960x630 \
KANESUMI_SNAPSHOT_PAGES=list-view,grid-view,navigation-view,pips-pager,tree-view,parallax-view \
cargo run -p kanesumi-gallery --example offscreen_pages
```

exit 0，12 张 PNG 全部 1920×1260（6 页 × 2 主题）。像素断言（PIL，不读图）：
每张唯一色 424–650 种、非背景像素 ≥ 95.4%，亮 / 暗哈希不同 —— 非空白、主题确实
分开（`.oc/out/dc-7/snapshots.log`）。

## 九、未做 / 不确定 / 限制

- **V35 的壳对账发生在下一轮 realize**，依赖调用方经 `Tree::edit`（默认置量测失效）。
  若绕过 `Tree::edit` 直接持有 `&mut ListView` 改模式，屏上旧高亮会留一帧；这与
  `set_count` 的既有失效契约一致，已写进方法文档。顺带地，新建项壳现在也会在
  realize 对账时拿到当前选中态（原先 `ListViewItem::list` 初始化恒 false，滚动
  来回后可能丢高亮）；这条是代码推断，未单独加回归测试。
- **V36**：Gallery 运行时换档仍手动同步 `pane_expanded`（见 §七）；`with_mode(Top)`
  不动 pane 状态（Top 无左侧 pane），`Auto` 完全交给 `resolve_auto`。
- **V37**：hover-only（`show_nav = false`）仍不为按钮预留自然宽 —— 宿主按自然宽
  排版时 hover 按钮仍会被 paint 裁剪。这是为守住「hover 不改布局」的取舍，已在
  `measure` 文档写明。纵向圆点段本身 12 宽、按钮 20 宽，本次让交叉轴到 20。
- **V38**：`expand_path` 指向叶子时返回 false（叶子无展开态）；`expand_all` 会置
  `root.expanded`（空 label 根在展平时本来就忽略该位，非空 label 根则是有意展开）。
  `toggled` 在全量操作时清空，chevron 翻转动画不再指向旧行。
- **V44**：`viewport` 只在 `arrange` 后有效；首帧 arrange 前公开的
  `content_rect` / `shift` 仍按 0 视口算。运行时入口 `set_scroll_offset` 在布局后
  调用，不受影响。
- **快照只做了尺寸 / 非空白 / 主题分离断言**，没有逐页人眼比对（按守则 12 不主动
  读图）；像素级的「按钮是否露出」由控件几何测试（V37）和页面矩形断言承担。
- **验收环境**：本 worktree 的 `assets/kanesumi-assets` 子模块初始未初始化，
  `cargo clippy --all-targets` 会在 `kanesumi-anim/tests/tokens_match_assets.rs`
  的 `include!` 处失败（exit 101，不是告警数问题）。已用
  `git -c url."https://github.com/".insteadOf=git@github.com: submodule update --init`
  按 gitlink 取回 `b05370d` 后重跑；这是环境准备，不产生仓库改动。
- **分支基线**：本分支基于 `c30efb5`。写作时 `main` 已推进到 `060a71b`
  （dc-6 / pf-6 / dg-9 的后续收口）；两边重叠的文件只有
  `list_view_control.rs`（项壳底色 `item_fill`）、`navigation_view.rs`（搜索框边距）、
  `sizes.rs`（图标列间距）与 i18n，均不触碰本次五项改动的代码路径。按工人守则
  未 rebase、未 push，合入与最终基线由调度者处理。

## 十、范围外发现

- **PipsPager 纵排的轴序**：`pip_hit_size()` 纵排返回 `(20, 12)`，而 `pip_rects`
  纵排画成 12 宽 × 20 高，与 `CONTROL_SPEC §15` 的「纵排 20×12」字面相反。既有测试
  断言的就是当前值，本次未改；只把 measure 交叉轴让到 20 以免按钮越界。
- **NavigationView 缺运行时 `set_mode`**：页面换档仍需手写
  `mode = …` + `set_pane_expanded`。若后续要 V36 的运行时等价入口，可另立任务。
- 仓内 rustfmt 与当前工具链不一致：多处既有文件 `cargo fmt --check` 有 diff
  （`kanesumi-a11y` 等），本次只保证新增代码按 rustfmt 排版，未整体重排。


