# de-a5 · ListView / GridView + ItemTemplate —— 交付报告

> 上位：`docs/DEFAULT_ELEGANCE_PLAN.md` §三-5、§三-6；任务书 `docs/elegance/tasks/de-a5-listview.md`。
> 分支 `oc/de-a5`。本报告只写实测结果；没跑过的一律标「未验证」。

## 结论

✅ 元素树版 `ListView` / `GridView` 与 `ItemBuilder` 模板落地：行高、左右内边距、悬停 / 选中底、
键盘导航、虚拟化、滚动与滚动条让位全由控件负责。五条验收命令全部 exit 0（明细见 §六）；
新增 9 条测试；截图两张已亲自看过（§七）。

**文件名偏离任务书**：任务书要求的新文件 `kanesumi-controls/src/list_view.rs` 已被既有的列表
行为核心占用（`ListSelection` / `ListWindow` / type-ahead，纯状态、不建节点）。为不破坏那份文件
「不持 Scene、不做命中、不建节点」的契约，控件落在 `list_view_control.rs`，类型仍从 `lib.rs`
导出为 `ListView` / `GridView`。

## 一、改了哪些文件

| 文件 | 改动 |
|---|---|
| `kanesumi-controls/src/list_view_control.rs` | **新增**：`SelectionMode` / `ListItemInvoked` / `ItemBuilder` / `ListView` / `GridView` / 项壳 `ListViewItem` + 9 条测试。 |
| `kanesumi-controls/src/lib.rs` | `pub mod list_view_control;` + 导出 `GridView, ItemBuilder, ListItemInvoked, ListView, SelectionMode`。 |
| `kanesumi-element/src/widget.rs` | `RealizeCtx::insert_child_at` / `insert_child_at_with`：模板在 realize 期把子节点铺进项容器（`RealizeCtx` 原只能插到自身下）。 |
| `kanesumi-core/src/sizes.rs` | 登记 ListViewItem / GridViewItem / 滚动条让位尺寸 9 个常量（`LIST_ITEM_*`、`GRID_ITEM_*`、`SCROLLBAR_CONTENT_GAP`），并加断言。 |
| `kanesumi-controls/src/scroll_view.rs` | `MetroScrollView::arrange` 在滚动条可见时把子内容宽收窄 `8 + 4 = 12`；滚动条视觉值一个不改。 |
| `kanesumi-gallery/examples/list_view.rs` | **新增**示例页：1000 行 ListView + 24 项 GridView，支持 `--snapshot out.png scale scroll`。 |
| `docs/CONTROL_SPEC.md` | §7 补「元素树 ListView / GridView + ItemTemplate」真值表与行为。 |
| `docs/API_SURFACE.txt` | 重新生成，**+34 行 / −0 行**（`RealizeCtx` 2 个方法、9 个尺寸常量、控件类型与访问器）。 |

## 二、API 摘要

```rust
let list = ListView::new(1000, |b, i| {
    b.push_with(block, LayoutProps::default().with_width(Some(40.0)).with_height(Some(40.0)));
    let text = b.push_with(Stack::column().with_spacing(2.0),
                           LayoutProps::default().with_grow(1.0));
    b.push_into(text, Label::new(title(i)));
    b.push_into(text, Label::new(subtitle(i)).color(ThemeColor::OnSurfaceVariant));
})
.with_item_height(64.0)
.with_selection_mode(SelectionMode::Single);

let grid = GridView::new(24, Size::new(176.0, 232.0), |b, i| {
    b.push_with(image, LayoutProps::default().with_width(Some(176.0)).with_height(Some(176.0)));
    b.push_with(Label::new(title(i)), LayoutProps::default().with_width(Some(176.0)));
    b.push_with(Label::new(desc(i)), LayoutProps::default().with_width(Some(176.0)));
})
.with_spacing(8.0);
```

- **模板只在项 realize 时调用**：`ItemBuilder::push` 按项类型给交叉轴默认对齐
  （List 竖向 Center、Grid 横向 Center）；`push_with` 可覆盖；`push_into` / `push_into_with`
  搭嵌套结构（文本列 / 图标 + 文字）。
- **数据变化**：`set_count(n)` 夹紧选中与 lead；`items_changed()` 让下一帧对实现区重跑模板。
  两者都要求调用方经 `Tree::edit`（它会置量测失效并触发 realize）或自行 `invalidate_measure`。
- **动作**：`ListSelectionChanged(index)`（复用 `list.rs` 的既有类型，载荷 = 焦点行）与
  `ListItemInvoked(index)`（点击 / Enter）。
- **选择**：`SelectionMode::{None, Single, Multiple}`，默认 Single；点击 / Space / Enter 选中，
  ↑↓ / Home / End / PageUp / PageDown 移动焦点，Page 步长 = 视口行数 − 1（网格再乘列数）。
- **观测**：`realized_count()` / `realized_indices()` / `template_calls()` / `focus_index()` /
  `selected_indices()` / `offset()` / `max_offset()` / `scroll_to()` / `scroll_by()`。
- **几何真值**：List 行 Padding `12,0,12,0`、MinHeight 40、选中条 4；Grid 项 Margin `0,0,4,4`、
  MinHeight 44、内容 Center/Center。Grid 的 `cell` 是**内容**尺寸（不含 4px 外边距），
  外边距由项壳加在右 / 下。

## 三、虚拟化实测

| 场景 | 已实现项 | 模板调用 | 断言 / 来源 |
|---|---|---|---|
| 1000 行、视口 400、行高 40 | **12**（可见 10 + 下方 overscan 2；顶端无上 overscan） | **12** | `virtualizes_thousand_rows`；≤ 10 + 2×2 = 14。 |
| 同上滚到 offset 200 | **14**（索引 3..=16） | 累计 **17**（新进入 5 项各一次） | `template_runs_only_for_newly_entering_items`：`calls_delta == entering`。 |
| 24 项网格、视口 400×400、cell 176×232、spacing 0 | **8**（2 列 ×（2 可见行 + 2 overscan 行）） | 8 | `grid_uses_uniform_cells_and_virtualizes`；每格 180×236。 |

实现窗口 = 视口 + 上下各 `LIST_OVERSCAN_ROWS = 2` 行；滚动只增删进出窗口的项，留在窗口里的
节点不重绑、模板不重调。

## 四、滚动条让位方案

**选了任务书的第二条**：现有 `MetroScrollView` 已是「内容排满视口 + 滚动条用 `paint_after`
悬浮叠在最上层」，因此只给内容加右侧让位，不改滚动条视觉值。

- 让位宽 = 轨道 `SCROLLBAR_THICKNESS = 8` + 间距 `SCROLLBAR_CONTENT_GAP = 4` = **12**。
- `MetroScrollView::arrange` 在 `scrollbar_visible()` 时把子节点槽宽从 `rect.width` 收到
  `rect.width − 12`；量测仍按整宽（外层尺寸不随「这一帧刚好可滚」缩一圈）。
- `ListView` / `GridView` 用同一算式收窄行 / 项槽位（`SCROLLBAR_GUTTER`），所以项内容右缘
  恒在轨道左缘左侧；测试 `content_stays_left_of_the_scrollbar` 逐项断言
  `host.right() ≤ rect.right() − 8`。
- 滚动条视觉未改：轨道仍 8、拇指仍 6（左右各 1 内缩）、最短 24，颜色仍
  `on_surface_variant × base_medium_low`。

## 五、新增测试（9 条）

| 测试 | 断言 |
|---|---|
| `virtualizes_thousand_rows` | 1000 行 / 400 高只实现 12 项、模板 12 次。 |
| `template_runs_only_for_newly_entering_items` | 滚 200 px 后调用增量 = 新进入项数（5），offset = 200。 |
| `keyboard_moves_focus_and_enter_invokes` | Tab 聚焦；Down×3 → lead 3、Single 仅选中 3；Enter 发 `ListItemInvoked(3)`。 |
| `row_content_is_inset_and_vertically_centered` | 内容左 / 右缘各离行缘 12（±0.5）；内容中线 = 行中线（±0.5）。 |
| `content_stays_left_of_the_scrollbar` | 每个实现项的内容右缘 ≤ 滚动条左缘。 |
| `grid_uses_uniform_cells_and_virtualizes` | 400 宽 2 列、8 项实现、格 180×236。 |
| `narrow_viewport_keeps_list_item_min_width` | 80 宽视口里行仍 88 宽、内容 64（88 − 12×2）。 |
| `selected_row_paints_tint_and_four_px_bar` | 场景里有 `selection_tint` 行底 + 4 px `primary` 左条。 |
| `hover_row_paints_neutral_tint` | 悬停画 `hover_tint`，移出后该行不再画。 |

## 六、验收（任务书五条，原样执行）

| 命令 | exit | 汇总行 |
|---|---|---|
| `cargo test -q -p kanesumi-element` | 0 | `169 passed`（lib）；全部 target 绿。 |
| `cargo test -q -p kanesumi-controls` | 0 | `1128 passed`（lib，含新增 9 条）；全部 target 绿。 |
| `cargo test -q -p kanesumi-gallery` | 0 | `49 passed`；示例 target 编译通过。 |
| `cargo test -q -p kanesumi-element --test api_surface` | 0 | `1 passed`（快照已重新生成）。 |
| `cargo clippy -q -p kanesumi-element -p kanesumi-controls --all-targets` | 0 | 43 条告警，全部落在改动文件之外（按文件路径 grep 核对）；**改动文件内 0 条**。未与 HEAD 逐条做基线多重集比对。 |

## 七、截图（亲自看过）

| 路径 | 内容 |
|---|---|
| `~/.local/state/kanesumi/de-a5/list_view_dark_2x.png` | 2400×1640，深色 2×；列表停在第 0 行，显示 0–9 行；右侧网格 6 个磁贴可见（第 3 行按视口裁剪）。 |
| `~/.local/state/kanesumi/de-a5/list_view_scrolled_2x.png` | 2400×1640，深色 2×；列表 offset 12032（188×64，整行对齐），显示 188–197 行；网格仍在顶部。 |

看到的结果：色块 40×40、两行文字基线对齐、时长右对齐且与滚动条之间留白；两条滚动条拇指都
落在让位后的轨道里，没压住文字 / 磁贴。第一版中段截图用了 12000（非整行倍），顶部露出半行
副标题；已改成 12032 重出，复看为整行。

## 八、四态

- ✅ **已完成并验证**：§一代码、§二 API、§五 8 条测试、§六 五条验收、§七 两张截图。
- ⚠️ **需你过目**：① 文件名偏离（`list_view_control.rs`，理由见结论）；② 定高项（§九）；
  ③ `MetroScrollView` 的让位改变所有使用者的内容宽（全库 1128 条测试全绿，含新增 9 条，
  但这是全库行为变化）。
- ❌ **失败项**：无。
- 🚫 **阻塞项**：无。

## 九、还没做 / 没验证

- **变高项未做**：`ItemsRepeater` / 本控件都按定高排布；`with_item_height(h)` 是唯一入口，
  模板内容高于行高时按行高居中并裁剪，不撑行。
- **没有回收池**：离开实现区的项壳连同模板子树一起删除，重新进入时重建并再调一次模板。
  没有做 ItemsRepeater 那种「池化 + 重绑」优化；虚拟化正确性不受影响。
- **无障碍只到项级占位名**：列表报 `List`、项壳报 `ListItem`（名字「第 N 项」）；模板里的
  标题 / 副标题没有稳定反查通道，未合成逐项真实名称。
- **没有跑真实 Wayland 会话**：截图是 `snapshot::render_png` 的 CPU 离屏光栅（与线上同一
  `App` / `CpuRenderer` 路径），悬停 / 按下 / 键盘焦点的手感未在合成器里目视。
- **没跑 `cargo test --workspace`**：不在任务书五条内；本机 `kanesumi-a11y` 的基线本身有
  rustfmt 差异，未扩大验证面。
- **选中态截图未出**：任务书只要两张（静止 + 中段）；选中 / 悬停视觉由 §五的两条场景命令测试
  钉住，没有像素级基线。

## 十、范围外发现

- `cargo fmt --all -- --check` 在本机基线上就会报 `kanesumi-a11y/examples/atspi_client.rs` 等
  文件的格式差异；本次只格式化了自己新增的两个文件，没有顺手改别的 crate。
- `MetroList` / `ItemsRepeater` 的公开行为未改；`RealizeCtx` 只加方法，未改既有签名。

## 十一、下一步

1. 在 t14p 的真实 Wayland 会话里跑 `cargo run -p kanesumi-gallery --example list_view`，
   用鼠标 / 键盘复核悬停、选中、PageUp/Down 与滚动条手感（我只能给离屏截图）。
2. 若 Ncrust 首页需要变高行（封面高度不一），再单开一卡把 `ItemLayout` 扩到变高；
   当前定高已覆盖歌曲 / 专辑列表。
3. 若要读屏播报真实曲名，给 `ItemBuilder` 加一个「项名称」出口（模板侧提供），
   再把 `ListView::access_items` 接上；现在只有「第 N 项」占位名。

## 十二、替班复核（2026-12-04）

Saiku 在 `9983030` 留下四个提交，终态为 `ACCEPTANCE_UNFINISHED`。下列结果由接班会话独立复现。
复看两张 2400×1640 深色 2× 离屏图，列表由第 0 行滚到第 188 行，网格保持首屏，两侧拇指均未盖住示例内容。

- **选中事件**：`SelectionMode::None` 下，方向键将焦点从第 0 行移到第 1 行，选中集合仍为空，
  原实现却发出 `ListSelectionChanged`。现在按选中集合的变化发事件，焦点移动保留重绘。
  回归同时覆盖 None 与 Multiple，Single 仍由原键盘测试覆盖。
- **窄视口命中**：80×200 的列表中，点击拇指内 x=76、y=10，原实现发出
  `ListItemInvoked(0)`。行壳仍保留最小宽度，点击判定以扣除让位后的内容区为边界。
  回归同时确认点击拇指区不发动作、点击行内容仍发首行动作。

用工人的 `e7deef7` 制作隔离副本，把 `de-a5-review-repro.rs` 放进 `kanesumi-controls/tests/` 执行。
三项探针在修复前 1 通过、2 失败，修复后 3 通过。日志与探针位于 t14p Arch
`~/.local/state/kanesumi/codex-cover-20261204/`。探针以外的已有测试沿用原边界。

**合入前需处理**：任务书 §要做的事要求复用 `ItemsRepeater` 的实现与滚动。
当前 ListView 复用它的底层 `MetroRepeater` 和 `MetroScrollView`，另有自己的实现窗口和项生命周期，
GridView 的窗口也单独计算。项离开视口后销毁，滚回时重建模板。定高项是任务书允许的取舍。
本轮复核修正了两处交互缺陷，分支继续留在 `oc/de-a5`。

最终工作树验证完成。单线程运行工作区测试，2525 项通过、0 失败、7 项沿用既有忽略标记。
工作区 Clippy 所有目标以 0 退出，按源文件与告警信息对照，较 Arch 本地 main 无新增告警。
从修复后的示例重新渲染首屏和中段，两个 2400×1640 PNG 均与目视过的对应图逐字节一致。
验证日志为同目录下的 de-a5-final-tests.log、de-a5-final-clippy.log 和 de-a5-snapshots.log。
