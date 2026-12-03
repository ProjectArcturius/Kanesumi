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
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 0 | `test result: ok. 284 passed; 0 failed; 1 ignored`（8 条剪贴板格式用例 + 2 条 a8 回归用例；未见与其他道日志串扰） |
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


## 6. tp-a8 实机缺陷修复（2026-12-02）

### 6.1 根因

合成器在新 `set_selection` 之后才把**旧** source 的 `cancelled` 发给客户端。原实现里
`impl Dispatch<ZwpPrimarySelectionSourceV1>` 的 `Cancelled` 分支无条件
`primary_source = None; primary_data = None;`（修复前字段名 `primary_copy_text`），旧 source 的
取消事件把刚写入的新文本清掉，紧随其后的 `send` 于是写出 0 字节。a8 的 `WAYLAND_DEBUG`
（`reports/tp-a8.md` §5.2）就是这条时序：`set_selection(#63)` → 旧 `#64.cancelled()` → `#63.send` 空。

### 6.2 改动（`kanesumi-harness/src/platform.rs`）

- 新增 `SelectionSource<K, D>`：登记「当前 source 的对象 id + 数据」，`cancelled(key)` 只在
  id 对得上时清数据并返回 true。剪贴板与主选区各持一份（`copy_owner` / `primary_owner`），
  `send` 与去重比较都从它取数据。
- `ZwpPrimarySelectionSourceV1::Cancelled`：先比 `_proxy.id()` 是否为当前 source，是才清保活句柄与数据。
- `wl_data_source::Cancelled`（普通剪贴板）：原先只比了拖放源，之后无条件清 copy source；
  现在同样经 `copy_owner.cancelled(&source.id())` 判定，旧 copy source 的取消不再动新内容。
- 保活句柄 `copy_source` / `primary_source` 也只在当前 source 被取消时置空。

### 6.3 回归用例

- `platform::tests::stale_primary_source_cancelled_keeps_second_write`：A 写入 → B 写入新文本 →
  投递 A 的 `Cancelled` → 断言读回仍是 B 的文本；再投递 B 的取消才清空。
- `platform::tests::stale_clipboard_source_cancelled_keeps_new_payload`：剪贴板同款路径
  （旧 source 提供文本、新 source 提供 `image/png`，旧取消后仍取得到新字节）。
- 两条用例走生产同款 `SelectionSource::cancelled`，既有断言未删未改。

### 6.4 修复后实跑（Ether headless + wl-clipboard）

探针在 t≈6 s 写第一次、t≈9 s 写第二次（剪贴板与主选区同时），外部 `wl-paste` 各读一次：

| 时点 | 主选区 | 剪贴板 |
|---|---|---|
| 第一次写后 | `Kanesumi b1b 主选区` | `Kanesumi b1b 剪贴板` |
| 第二次写后 | `Kanesumi b1b 主选区二` | `Kanesumi b1b 剪贴板二` |

证据：`~/.local/state/kanesumi/b1b-e2e/second-write/`（`probe.log`、`primary-first.txt`、
`primary-second.txt`、`clipboard-first.txt`、`clipboard-second.txt`、`run.log`、`ether.log`）；
脚本 `/tmp/opencode/b1b-second.sh`，探针源码 `/tmp/opencode/b1b-probe/`，均不入仓。

反向对照：临时把两处 `Cancelled` 改回「无条件清数据」重跑同一场景（不改任何测试），
主选区第二次读回空串、剪贴板仍可读（与 a8 §3.4 的现象一致）；恢复修复后两条都读到第二次内容。
`scripts/field/run_all.sh <dir> --only b1` 未运行 —— 该脚本在 `tp/a8` 分支，本分支没有；
本节的探针实跑等价覆盖 `b1-primary-second-write` 的判据（第二次写后读回必须非空且等于新内容）。

### 6.5 修复后门

| 命令 | 退出码 | 汇总行 |
|---|---|---|
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 0 | `test result: ok. 284 passed; 0 failed; 1 ignored` |
| `cargo test -p kanesumi-platform --lib` | 0 | `test result: ok. 63 passed; 0 failed; 1 ignored` |
| `cargo test -p kanesumi-element --test api_surface` | 0 | `test result: ok. 1 passed; 0 failed`（公共表面未变） |
| `cargo clippy -p kanesumi-harness -p kanesumi-platform --all-targets` | 0 | 既有 warning 输出行不变；本次修改行零告警 |
