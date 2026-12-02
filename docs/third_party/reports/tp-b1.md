# tp-b1：剪贴板与文本控件接入（2026-12-02）

> 协议端（`wl_data_device` 文本读写、App 钩子）在提交 `9293519`；本报告收口控件侧与
> 宿主拦截。主选区、图片 / 富文本 / `text/uri-list` 仍未做。

## 1. 结论

单行文本控件现在有真正的复制 / 剪切 / 粘贴：`MetroTextBox` 与 `MetroPasswordBox` 支持
Ctrl+C / Ctrl+X / Ctrl+V、Shift+Insert；密码框禁止复制与剪切。控件只发
`kanesumi_element::ClipboardWrite` / 读 `EventCtx::clipboard_text()`，宿主 `TreeHost` 拦截
写入并注入读取，应用不必自己接 Wayland。`MetroSelectableText` 的 `CopyRequested` 也统一
由宿主落剪贴板。

## 2. 验收命令与结果

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `cargo test -p kanesumi-controls --lib` | 0 | 1072 passed；含 4 条剪贴板用例 |
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 1 | 274 passed / 1 failed（既有 `font_mmap`） |
| `cargo test -p kanesumi-element --test api_surface` | 0 | 1 passed（新增 6 行公共项） |
| `cargo clippy -p kanesumi-controls -p kanesumi-harness -p kanesumi-element --all-targets` | 0 | 本次新增行无告警 |

端到端（无外壳）用例 `text_box_copy_paste_through_host`：TextBox 键入 `ab` → Ctrl+A/C →
`take_clipboard_copy() == Some("ab")`；注入 `"粘贴"` → Ctrl+V → 文本框内容为 `"粘贴"`。

## 3. 新增公共项

- `kanesumi_element::ClipboardWrite(pub String)`、`PrimarySelectionWrite(pub String)`
- `Tree::set_clipboard_text` / `Tree::clipboard_text`
- `EventCtx::clipboard_text`
- `TextField::selected_text` / `TextField::cut_selection`

## 4. 文件

- `kanesumi-element/src/clipboard.rs`（新）、`lib.rs`、`tree.rs`、`widget.rs`
- `kanesumi-controls/src/text_field.rs`、`text_box.rs`、`password_box.rs`
- `kanesumi-harness/src/tree_host.rs`（拦截 `ClipboardWrite` / `CopyRequested`、注入文本）
- `docs/API_SURFACE.txt`、`docs/DEV_GUIDE.md`、`docs/ROADMAP_ACTIVE_2026-12-01.md`

## 5. 四态

- ✅ **实测通过**：控件快捷键、密码框禁复制、宿主拦截与注入、端到端复制粘贴（无外壳）；
  协议端在 `9293519` 已用 `wl-copy` / `wl-paste` 与 Gallery 双向验证过。
- ⚠️ **只编译或没测**：带真实外壳的 Gallery 文本框复制粘贴手测未补（需要人工点按）。
- ❌ **没做**：主选区（`zwp_primary_selection_v1`、选中即写、中键粘贴）；写出只提供
  `text/plain;charset=utf-8`（`UTF8_STRING` / `text/plain` 兼容待补）；图片 / `text/uri-list` 透传；
  右键菜单剪切 / 复制 / 粘贴项接入；多行 `MetroTextEditor` 的剪贴板（目前只有单行控件）。
- 🚫 **已知限制**：粘贴只读宿主缓存的最近一次 selection 文本，不主动请求；应用自己实现
  `take_clipboard_copy` 时，控件写入优先。
