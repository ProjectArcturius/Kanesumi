# tp-b1b：剪贴板格式补全（兼容 MIME、uri-list、图片、选择事件）（2026-12-02）

> 基于 tp/b6b（未合入）。任务书 `docs/third_party/tasks/tp-b1b-clipboard-formats.md`。

## 1. 结论

文本写出现在一次 offer 五种 MIME（`text/plain;charset=utf-8` / `UTF8_STRING` / `text/plain` /
`TEXT` / `STRING`），剪贴板与主选区同款；`text/uri-list` 可按 MIME 读入并按 RFC 2483 解析；
`image/png` 原始字节读写都能往返；选择区变化与按 MIME 读取走
`PlatformEvent::SelectionChanged` / `SelectionData`，请求侧是
`Platform::read_selection -> RequestId`，没有新增同步阻塞读。Ether 无头会话 + `wl-clipboard`
双向实跑通过（五种文本 MIME、1 条 URI、PNG 三份 sha256 一致）。

## 2. 验收命令与结果

均在本 worktree 执行，`CARGO_TARGET_DIR=/home/rain/kt/target-l1b CARGO_INCREMENTAL=0`。

| 命令 | 退出码 | 汇总行 |
|---|---|---|
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 0 | `test result: ok. 282 passed; 0 failed; 1 ignored`（新增 8 条剪贴板用例；连跑两次同结果，未见与其他道日志串扰） |
| `cargo test -p kanesumi-platform --lib` | 0 | `test result: ok. 63 passed; 0 failed; 1 ignored`（新增 3 条选择区事件用例） |
| `cargo test -p kanesumi-element --test api_surface` | 0 | `test result: ok. 1 passed; 0 failed`（重新生成快照，新增 13 行 / 移除 0 行） |
| `cargo clippy -p kanesumi-harness -p kanesumi-platform --all-targets` | 0 | 57 条既有 warning 输出行（`UnsupportedBackend` 死码、`layer_shell`/`appmenu` 未读、dmabuf/errors 等既有 lint）；本次新增行零告警 |

无头实跑（`~/.local/state/kanesumi/b1b-e2e/`，Ether headless 合成器 + 探针应用 + `wl-clipboard 2.3.0`，
脚本 `/tmp/opencode/b1b-run.sh`，探针源码在 `/tmp/opencode/b1b-probe/`，均不入仓）：

| 验收点 | 证据 |
|---|---|
| `wl-paste --list-types` 五种文本 MIME | `list-types-clipboard.txt` / `list-types-primary.txt`：`text/plain;charset=utf-8`、`UTF8_STRING`、`text/plain`、`TEXT`、`STRING` 五行，剪贴板与主选区各一份 |
| `printf 'file:///etc/hosts\r\n' \| wl-copy -t text/uri-list` → 应用收到 1 条 URI | `probe.log`：`selection_data ... text/uri-list bytes=19`、`uri_list parsed count=1 uris=["file:///etc/hosts"]`；原始字节 `received-uri-list.bin` |
| `wl-copy -t image/png < x.png` → 应用读到的字节与文件一致 | `png-source.sha256` 与 `png-received.sha256` 两份均为 `c414cd0e204de974f73753c7e28d7638e7b3691bb8b1a2bab6b25bb7fed7ce77`（读入副本 + 应用写回后 `wl-paste` 取回副本，共三行同值） |
| 写回 `image/png` | 探针收到 PNG 后经 `take_clipboard_data` 写回；`list-types-after-image-write.txt` 为 `image/png` |

## 3. 改动文件与新增公共项

**改动**：`kanesumi-harness/src/{clipboard.rs,platform.rs,app.rs,tree_host.rs,lib.rs}`
（`lib.rs` 仅把 `clipboard` 设为 `pub` 并在根再导出类型，否则公共 trait 方法无法命名该类型）、
`kanesumi-platform/src/{lib.rs,selection.rs}`、`docs/API_SURFACE.txt`、`docs/CANON_VS_TEMPORARY.md`。

**新增公共项**（均带默认实现或可扩展标注，旧实现者不改代码）：

- `kanesumi_platform::SelectionKind`（`#[non_exhaustive]`，`Clipboard` / `Primary`）。
- `PlatformEvent::SelectionChanged { selection, mimes }`、`PlatformEvent::SelectionData { id, selection, mime, result }`。
  消费方：任何 `TreeApp`（经 `on_platform_event`）；失败表现：`result = Err(PlatformError)`，
  未接入外壳时立刻 `Unavailable`，不阻塞 UI。
- `Platform::read_selection(selection, mime) -> RequestId`：应用按 MIME 请求，结果走事件。
- `Platform::publish(event)`：外壳把协议侧事件注入同一队列（harness 用；应用不应调用）。
- `kanesumi_platform::selection::set_reader` / `clear_reader`：窗口壳注册「按 MIME 读」实现，
  进程内 last-wins（同 `settings_store::event_sink` / `portal::default_parent_window` 先例）。
- `kanesumi_harness::ClipboardData`（根再导出）及 `TEXT_MIMES`、`IMAGE_MIMES`、`URI_LIST_MIME`、
  `parse_uri_list`：数据包与 RFC 2483 解析；写侧原样 offer，读侧原样交回。
- `App::take_clipboard_data` / `App::take_primary_data`（写图片等多格式，优先于 `take_*_copy`）、
  `App::on_selection_changed` / `App::on_selection_data`（旧 `App` 路径直接收），
  `TreeApp::take_clipboard_data` / `TreeApp::take_primary_data`。

`docs/API_SURFACE.txt` 新增 13 行（`SelectionKind`、`ClipboardData` 及方法、`parse_uri_list`、
`publish`、`read_selection`、`set_reader` / `clear_reader`），无移除。

## 4. 四态

- ✅ **实测通过**：五种文本 MIME 的 offer（剪贴板 + 主选区）；uri-list 读入并解析出 1 条 URI；
  `image/png` 读入、写回与外部取回三份 sha256 一致；平台事件链路（单测 3 条 + 实跑日志）；四道门全绿。
- ⚠️ **只编译或没测**：主选区上按 MIME 读 uri-list / image 的实跑（实现与剪贴板共用一条 reader，
  仅单测与 MIME 列表实测覆盖）；GTK / Qt / Xwayland 老程序对 `TEXT` / `STRING` 的实际消费
  （见 T41 临时登记）；多行 `MetroTextEditor` 的图片粘贴 UI 未接。
- ❌ **没做**：`TEXT` / `STRING` 的 Latin-1 转码（现与 UTF-8 同字节，已登记 T41）；
  uri-list / 图片的控件级 UI（粘贴按钮是否可用只推 MIME 事件，未改控件）；拖放侧未动（tp-b2b）。
- 🚫 **已知限制**：`Platform::publish` 是外壳注入点，应用可调用但不应调用（文档已写）；
  同一进程多个窗口壳时 reader last-wins（与现有门户父窗口同款假设）。

## 5. 证据路径

- `~/.local/state/kanesumi/b1b-e2e/`：`run.log`、`probe.log`、`list-types-*.txt`、
  `received-uri-list.bin`、`received-image.png`、`received-image-writeback.png`、`png-*.sha256`、`ether.log`。
- 单测位置：`kanesumi-harness/src/clipboard.rs`（uri-list / MIME 优先级 / PNG 往返）、
  `kanesumi-platform/src/lib.rs`（选择区请求与事件）。
