# de-a3b · NavigationView 层级项、返回键与 Symbol 图标

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §三 D3。**接在 de-a3 合入之后**，分支 `oc/de-a3b`。
用途：Gallery 侧栏「分类 → 控件」两级（WinUI 2 Gallery 同款），以及任何有子页的应用。

## 现状

`kanesumi-controls/src/navigation_view.rs`：`NavigationViewItem` 已有 `children`，但**pane 展开时
所有子项一律铺开**（L303、L346、L592），没有逐项展开 / 收起；动作 `NavigationItemInvoked(pub usize)`
只带顶层下标；图标只收字符串或 `Icon`，不收 `Symbol`；没有返回键。

## 真值（只许从这里取；报告逐条写出处）

仓内快照 `reference/microsoft-ui-xaml/dev/NavigationView/`（Arch 上可直接 `rg`）：

| 项 | 值 | 出处 |
|---|---|---|
| 每层缩进 | 31 | `NavigationViewItemBase.h:61` `c_itemIndentation`；用法 `NavigationViewItem.cpp:845` |
| 项最小高（v1 / Win10） | 40 | `NavigationView_rs1_themeresources_v1.xaml:248` |
| 展开箭头字形 / 字号 | `E70D`（ChevronDown）/ 12 | 同文件 L286–287 |
| 箭头角度 | 收起 0°，展开 180° | 同文件 L654 / L660；动画见 L568–574（时长照抄） |
| 汉堡键 / 返回键 | 40 × 40 | 同文件 L240–241；返回键样式 `NavigationBackButton_rs1_themeresources_v1.xaml` |
| 子项选中而父项收起 | 选中指示条画在**最近的可见祖先**上 | `NavigationView.cpp` `FindLowestLevelContainerToDisplaySelectionIndicator`（L2492）、`UpdateIsChildSelected`（L2514） |

## 要做的事

1. `NavigationViewItem` 加 `expanded: bool`（默认 false）与 `with_symbol(label, Symbol)`；`Symbol` 图标
   经现有 Symbol 取图链（`symbol.rs`，按当前缩放取图），取不到时退回文本 `icon`。
2. 选中与命中改用路径：新类型 `NavPath { top: usize, child: Option<usize> }`（只支持两级，文档注释写明）。
   新动作 `NavigationPathInvoked(pub NavPath)`；**保留** `NavigationItemInvoked(usize)` 并在顶层项被点时照旧发
   （老调用方不受影响），子项被点只发新动作。
3. 有子项的顶层项：右侧画箭头（字号 12，距右缘 12）；点项本身 = 切换展开（不改选中，WinUI 默认
   `SelectsOnInvoked` 对有子项的父项为 true，但 Gallery 与多数应用需要「点父项只展开」——**本书取只展开**，
   报告里注明这条取舍）。子项缩进 31，行高 40。
4. 选中项在收起的父项下时，指示条与选中底色画在父项上。
5. LeftCompact（48 图标栏）下点有子项的父项：在其右侧弹出子项浮层（复用本仓弹层基建，参
   `menu_flyout.rs` 的锚点与关闭语义），点子项发 `NavigationPathInvoked` 并关浮层。
6. 返回键：`with_back_button(enabled: bool)`，汉堡键左侧 / 上方（照 WinUI Left 模式布局），点击发
   `NavigationBackRequested`；`set_back_enabled(bool)` 控制可用态（禁用 = GrayText 色、不命中）。
7. 键盘：上下键跨层遍历可见项；右键展开 / 左键收起（或跳回父项）；Enter / Space 激活。

## 测试（新增，放 `tree_tests`）

- `children_hidden_until_expanded`：父项未展开时子项不占行；展开后子项 y 依次 +40、x 缩进 31。
- `click_parent_toggles_expand_not_selection`。
- `child_invoke_emits_path`：点第 2 个父项的第 1 个子项 → `NavigationPathInvoked(NavPath{top:1, child:Some(0)})`，不发 `NavigationItemInvoked`。
- `indicator_moves_to_parent_when_collapsed`：选中子项后收起父项，指示条矩形落在父项行内。
- `compact_parent_opens_flyout`。
- `back_button_disabled_not_hit` 与 `back_button_emits_request`。
- `keyboard_right_expands_left_collapses`。
- `symbol_icon_resolves`：`with_symbol(.., Symbol::Home)` 出图像图标命令。

## 验收（原样执行，exit 0）

```bash
export CARGO_TARGET_DIR=~/kt/targets/de-a3b CARGO_INCREMENTAL=0
cargo test -p kanesumi-controls --lib navigation_view -- --test-threads=1
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
cargo run -p kanesumi-element --example api_surface && git diff --stat docs/API_SURFACE.txt
```

并出一张离屏图：两级、一个父项展开、选中其子项，亮色 2×（在测试里用 `kanesumi_harness::snapshot::render_png`
写到 `~/.local/state/kanesumi/de-a3b/`）。

## 禁止

- 已有测试红了：停下列出，不改断言。不改 de-a3 定下的视觉值（选中条、底色、Auto 阈值）。
- 只支持两级，不做任意深度。
- 不新增依赖；不碰 `kanesumi-harness/src/platform*`、`kanesumi-render`。
- 不推送；只在 `oc/de-a3b` 提交（Conventional Commits，中文正文，每句句号）。

## 交件

`docs/elegance/reports/de-a3b.md`：逐条出处、「点父项只展开」的取舍说明、测试汇总行、截图路径。
