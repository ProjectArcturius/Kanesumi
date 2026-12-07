# dc-7 · V35–V38 与 V44：控件侧五处小缺陷

上位：`docs/VISUAL_ISSUES.md` V35 / V36 / V37 / V38 / V44。分支 `oc/dc-7`。
五项互相独立，**各自一个提交**，每项带能抓住原缺陷的回归测试。

## V35 ListView / GridView 运行时选择模式

`list_view_control.rs` 的 `selection_mode` 私有，只能构造期 `with_selection_mode`。
补运行时 setter（`set_selection_mode`），语义与构造期一致：切到 None 清选中、切到 Single 收窄到
一项、切到 Multiple 保留。Gallery 页的「选中模式」选项改为现场切换。

## V36 NavigationView 模式与 pane 展开态同步

`navigation_view.rs::with_mode` 只写 `mode`，不展开 / 收起 pane：`with_mode(LeftCompact)` 初始
`pane_expanded` 仍 true、`pane_width()` 给 320，内容被推走。让 `with_mode` 同时设置展开态
（LeftCompact 收起、LeftExpanded 展开、Auto 交给 resolve_auto），并补测试。

## V37 PipsPager 自然宽度不含翻页按钮

`pips_pager.rs::measure` 只算圆点段，不含两侧 20×20 按钮，宿主按自然宽排版时按钮被自裁剪切掉。
把两侧按钮计入 measure 宽度（无按钮态不变），并补测试：6 页的自然宽 = 圆点段 + 两侧按钮。

## V38 TreeView 编程式展开

`tree_view.rs::toggle_node` 私有，调用方只能改 `root` 再自行递归。补公开 API（如
`expand_path(&[usize])` / `expand_all()` / `collapse_all()`），语义与点击展开一致，并补测试。

## V44 ParallaxView 不同步 viewport

`parallax_view.rs` 的 `arrange` 从不把自身 rect 写回 `viewport`，`shift()` 的夹紧上限
`max_shift_ratio × viewport` 恒为 0；宿主只调 `set_scroll_offset` 时位移无效。让 `arrange`
同步 viewport，页面去掉手写 viewport 的绕行；加测试：520 宽宿主、set_scroll_offset 后位移非 0 且
不超过夹紧上限。

## 验收

- `cargo test -p kanesumi-controls`
- `cargo test -p kanesumi-gallery`
- `cargo clippy --workspace --all-targets` 告警数不高于 163
- 快照（960×630 @2×，亮/暗）：`list-view`、`grid-view`、`navigation-view`、`pips-pager`、
  `tree-view`、`parallax-view`
- 报告 `docs/elegance/reports/dc-7.md`：五项各自的「改前红 / 改后绿」、API 形状、页面去绕行的位置。

## 禁止

- 不改既有测试断言求绿；不顺手改 V39–V43 / V45；不新增依赖。
