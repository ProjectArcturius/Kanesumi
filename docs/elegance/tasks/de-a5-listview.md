# de-a5 · ListView / GridView + ItemTemplate（含滚动条让位）

上位：`docs/DEFAULT_ELEGANCE_PLAN.md` §三-5、§三-6。分支 `oc/de-a5`，**基于已合入 de-a1 的 main**。

## 目标

C# 写 `<ListView ItemsSource="{x:Bind Songs}"><ListView.ItemTemplate>…</ListView.ItemTemplate></ListView>`，
行高、内边距、悬停 / 选中底色、键盘导航、虚拟化、滚动全由控件负责。Kanesumi 只有工厂式 `ItemsRepeater` 与
字符串行的 `MetroList`，Ncrust 移植只好逐行手拼（封面相贴、文字高低不齐、末行截断、按钮压滚动条）。

## 真值（Windows SDK 10.0.26100 `generic.xaml` / `themeresources.xaml`）

| 项 | ListViewItem | GridViewItem |
|---|---|---|
| Padding | `12,0,12,0` | 0 |
| Margin | 0 | `0,0,4,4` |
| 内容对齐（横 / 竖） | Left / Center | Center / Center |
| MinWidth / MinHeight | 88 / 40 | （GridViewItemMinWidth）/ 44 |
| 选中边框厚 | 4（`ListViewItemSelectedBorderThemeThickness`，Kanesumi 用左侧强调条表达，取现有 `MetroList` 选中视觉，不改值） | 同左 |

悬停 / 按下 / 选中底色：沿用 `kanesumi-controls/src/list.rs` 现有取值（已按 UWP 取过），不另定。

## 要做的事（新文件 `kanesumi-controls/src/list_view.rs`，`lib.rs` 导出）

1. `ListView`（元素控件，容器）：
   - 构造：`ListView::new(count: usize, template: impl FnMut(&mut ItemBuilder, usize) + 'static)`。
     `ItemBuilder` 提供在**该项的容器节点**下插入子元素的方法（内部转发到 `Tree::insert*`）。
     模板只在项被实现（realize）时调用；`set_count(n)` / `items_changed()` 让控件重建实现区。
   - 虚拟化：复用 `ItemsRepeater` 的实现与滚动（`ItemLayout::stack`），只实现可视区 + overscan 的项。
     项高 = 模板内容量测高与 MinHeight 40 取大（不要求定高；若 ItemsRepeater 只支持定高，则本书提供
     `with_item_height(h)` 并默认 40，报告里写明「变高项未做」）。
   - 每项外面包一层 `ListViewItem` 壳：Padding 12,0,12,0；内容竖向居中；绘制悬停 / 选中底与选中条；命中整行。
   - 选择：`SelectionMode::{None, Single, Multiple}`，默认 Single；点击 / Space / Enter 选中，上下键移动焦点，
     Home / End；发 `ListSelectionChanged`（复用 `list.rs` 现有动作类型）与新动作 `ListItemInvoked(usize)`（点击）。
2. `GridView`：同上，布局用 `ItemLayout::grid(cell, spacing)`，项壳按 GridViewItem 真值（Margin 0,0,4,4、内容居中）。
   `GridView::new(count, cell: Size, template)`。
3. 滚动条让位：`MetroScrollView`（元素树版）与 ListView / GridView 的滚动条**不压内容**——采用 WinUI 2 的悬浮细条
   行为：静止 / 未悬停时只画细指示条（现有拇指细态），内容区右侧预留等于**细条宽 + 现有间距**的空白；
   若现有实现已是悬浮覆盖式，则只给内容加右侧内边距 = 细条宽，不改滚动条视觉值。报告写清选了哪条、为什么。
4. gallery 加一个示例页（`kanesumi-gallery/examples/list_view.rs`）：1000 行 ListView（每行：40×40 色块 + 两行文字 + 右侧时长），
   与 24 项 GridView（176×232 磁贴：方图 + 标题 + 说明）。

## 测试（新增）

- 1000 项 ListView 在 400 高视口里，实现的项数 ≤ 视口可容项数 + overscan 余量（证明虚拟化）。
- 模板调用次数：首帧只对可见项调用；滚动后新进入的项才调用。
- 键盘：Down 三次后焦点在第 3 项；Enter 发 `ListItemInvoked(3)`；Single 模式下选中唯一。
- 行壳几何：项内容矩形 = 行矩形去掉左右 12；内容竖向居中（`|内容中线 − 行中线| ≤ 0.5`）。
- 滚动条让位：滚动条可见时，项内容矩形右缘 ≤ 滚动条左缘。

## 验收（原样执行，exit 0）

```
cargo test -q -p kanesumi-element
cargo test -q -p kanesumi-controls
cargo test -q -p kanesumi-gallery
cargo test -q -p kanesumi-element --test api_surface
cargo clippy -q -p kanesumi-element -p kanesumi-controls --all-targets
```

截图（亲自看过）：示例页深色 2× 一张、滚动到中段一张，持久目录 `~/.local/state/kanesumi/de-a5/`。

## 禁止

- 不改 `MetroList` / `ItemsRepeater` 的既有公开行为（可加方法）；旧测试红 → 停下列出。
- 不新增依赖；不推送；只在 `oc/de-a5` 提交（Conventional Commits，中文正文，每句句号）。

## 交件

`docs/elegance/reports/de-a5.md`：API 摘要、虚拟化实测数字、滚动条方案、截图路径、四态。
