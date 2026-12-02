基于 tp/c3b（未合入）

# tp-c3c：富文本跨片段选区、复制与链接键盘焦点（2026-12-02）

分支 `tp/c3c`，机器 Arch Linux / Plasma Wayland / Intel 集显。
依赖 tp-c3b 的同一份布局结果：选区几何与 `layout_rich_text` 共用 `build_layout`。

## 1. 结论

`MetroRichTextBlock` 可选开启选区（缺省关），拖动 / Shift 扩选 / 双击选词 / Ctrl+A 均可用，
选区跨 run、跨视觉行；Ctrl+C 发元素树既有的 `CopyRequested`，内容为各 run 的显示文字
（链接只取文字）。链接可 Tab / Shift+Tab 在链接之间移动，Enter 触发 `LinkActivated`；
走到最后一条链接后 Tab 放行，不把键盘困在块里。选区模型与 `MetroSelectableText` 是同一份
`TextSelection`（新内部模块 `text_selection.rs`），没有第二套实现。

## 2. 验收命令与结果

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `cargo test -p kanesumi-controls --lib` | 0 | 1088 passed；含富文本选区 / 复制 / 链接焦点共 10 条 |
| `cargo test -p kanesumi-canvas --lib` | 0 | 151 passed；含选区几何 3 条（跨 run 下标、逐视觉行切片、垂直移动） |
| `cargo test -p kanesumi-element --test api_surface` | 0 | 1 passed（快照纯新增 13 行） |
| `cargo clippy -p kanesumi-controls -p kanesumi-canvas --all-targets` | 0 | 无新增告警；改动文件零告警（其余为既有项） |
| `cargo run -q -p kanesumi-gallery --example rich_text -- --snapshot ~/.local/state/kanesumi/tp-c3c/rich-text-selection.png 2` | 0 | 1280×1120 PNG 已出并看图 |

构建环境：`CARGO_TARGET_DIR=/home/rain/kt/target-l2c CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=5`。

**快照**：`/home/rain/.local/state/kanesumi/tp-c3c/rich-text-selection.png`
（2× 缩放；第二张卡预选一段从 CJK 正文、越过灰字西文、到链接之前的文字，可见高亮在第一行
末尾断开、第二行接着覆盖，跨 run 与跨视觉行同时成立。）

## 3. 改动与新增公共项

**新增公共项**（已并入 `docs/API_SURFACE.txt`，diff 纯新增）：

- `kanesumi_canvas::rich_text::RichCaretMap`（`hit` / `caret_point` / `line_of` /
  `move_vertical` / `selection_rects`）与 `RichLineCarets`
- `kanesumi_canvas::rich_text::rich_text_carets`
- `MetroRichTextBlock`：`with_selectable` / `with_selection` / `select_range` /
  `selection` / `selected_text` / `select_all` / `clear_selection` / `plain_text` /
  `focused_link`

**内部项**：`kanesumi_controls::text_selection`（私有模块）承载 `TextSelection` 状态机、
`CopyRequested`（原公开路径 `kanesumi_controls::CopyRequested` 不变）与双击选词
`word_range`；`MetroSelectableText` 改用同一份实现，行为不变。

**文件**：

- `kanesumi-canvas/src/rich_text.rs`：选区几何与命中查询（与排版同一次 `build_layout`）
- `kanesumi-controls/src/rich_text.rs`：可选选区、高亮切片、复制动作、链接 Tab 焦点与 Enter
- `kanesumi-controls/src/selectable_text.rs`：改接公共 `TextSelection`（仅抽取，不改行为）
- `kanesumi-controls/src/text_selection.rs`（新）
- `kanesumi-controls/src/lib.rs`：登记内部模块
- `kanesumi-gallery/examples/rich_text.rs`：第二张卡开启选区并预选跨行跨 run 一段
- `docs/API_SURFACE.txt`

## 4. 四态

- ✅ **实测通过**：跨 run 拖选后 Ctrl+C 得期望纯文本；双击选词；Shift 点击扩选；
  Ctrl+A 全选复制（链接只取显示文字）；Tab 两次焦点落到第二个链接、Enter 触发其动作；
  Shift+Tab 退回；末条链接后 Tab 放行；选区缺省关闭时拖动、Ctrl+C 均无动作；
  选区几何的单行 / 跨行切片与垂直移动；CPU 光栅快照已出图并看图。
- ⚠️ **只编译或没测**：GPU v1 与 CanvasV2 的富文本高亮走同一份 `RichCaretMap` 切片，
  但本轮只在 CPU 光栅出图，未在真机 GPU 会话截图；指针拖动沿未做自动滚动。
- ❌ **没做**：富文本格式复制（HTML / RTF）；RTL 段落选区；三元（区间）跨段撤销语义；
  与 GTK/Qt 的选区像素对拍。
- 🚫 **已知不做**：富文本编辑（本期仍只读）。

## 5. 边界与取舍

- **高亮令牌**：用 `theme.colors.text_selection_tint`（`CONTROL_SPEC` §34 的强调色 35%
  选区令牌）。`MetroSelectableText` 里现用的是 `selection_tint × indication.base_medium`
  旧算式，本轮只抽逻辑、不动它的视觉，故两个控件的高亮强度不同；是否统一待调度者定。
- **AppDriver 用例**：任务书写「`AppDriver` 用例」，但 `AppDriver` 在 `kanesumi-harness`
  且本张书禁止改 harness。改用 `kanesumi-element::testing::TestHarness` 走同一条元素树
  输入路径（指针按下 / 移动 / 释放、`key_down`、双击、Tab 焦点与动作收集），断言等价。
- **链接 Tab 与元素树焦点顺序**：本块只在内部还有链接时消费 Tab；最后一条之后放行，
  由 `Tree::key_down` 的 `focus_next` 接手，避免 Tab 陷阱。焦点环用正典双层
  `draw_focus_ring`：落在链接上框链接，落在块上框整块；`focus_visual()` 返回 false 防框架叠画。
- **临时值**：未引入新的设计数值（边距、线宽、透明度均取既有令牌），故
  `docs/CANON_VS_TEMPORARY.md` 未追加 T50–T59 条目。

## 6. 阻塞

无。未推送、未合入 main。
