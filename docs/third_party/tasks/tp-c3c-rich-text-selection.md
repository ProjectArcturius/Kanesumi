# tp-c3c：富文本跨片段选区、复制与链接键盘焦点

公共规矩见 `README.md`；分支与独占见 `BRANCHES.md`（L2 第 2 张，分支 `tp/c3c`）。Linux。**新增公共项。**
依赖 tp-c3b（同一份布局结果）。

## 为什么

`reports/tp-c3.md` §没做：富文本不能选中复制（`MetroSelectableText` 能，富文本不能），帮助页 / 聊天记录里
复制一段带链接的文字做不到；链接只能鼠标点，Tab 到不了，违反交互正典的键盘可达。

## 做什么

1. `MetroRichTextBlock` 可选开启选区（缺省关，与 `MetroSelectableText` 同一开关语义）：拖动选、Shift 扩选、
   双击选词、Ctrl+A；选区跨 run、跨视觉行，高亮用 `MetroIndication` 选区令牌。
2. 复制：发元素树现有的复制动作（与 `MetroSelectableText` 的 `CopyRequested` 同路，宿主落剪贴板），
   内容为纯文本（链接只取显示文字）。富文本格式复制不做。
3. 链接键盘焦点：Tab / Shift+Tab 在链接间移动，焦点框照交互正典；Enter 触发链接动作。
4. 选区模型复用 `MetroSelectableText` 的实现，不另写一套；需要抽公共部分时抽到 controls 内部模块。

## 允许改动

`kanesumi-controls/src/rich_text.rs` 及 `MetroSelectableText` 所在文件（仅抽公共选区逻辑）；`kanesumi-canvas/src/rich_text.rs`（命中查询）；
`kanesumi-gallery/examples/rich_text.rs`。**不改 harness**——复制走元素树已有动作。

## 验收

```text
cargo test -p kanesumi-controls --lib
cargo test -p kanesumi-canvas --lib
cargo test -p kanesumi-element --test api_surface
cargo clippy -p kanesumi-controls -p kanesumi-canvas --all-targets
```

- `AppDriver` 用例：跨两个 run 拖选 → Ctrl+C → 复制动作内容等于期望纯文本；Tab 两次焦点落第二个链接，Enter 触发其动作。
- 离屏快照一张：跨行跨 run 选区高亮。**调度者亲自看图。**
