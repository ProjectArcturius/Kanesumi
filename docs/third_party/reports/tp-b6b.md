# tp-b6b：门户收尾（取消、不阻塞、父窗口导出）（2026-12-02）

## 1. 结论

门户交互请求不再占住平台服务线程（改为一条常驻 `Response` 信号泵按请求对象路径路由结果），
`Platform::cancel(id)` 经 `Request.Close` 交付 `Err(Cancelled)`，主表面经 `zxdg_exporter_v2`
导出后把 `parent_window = "wayland:<handle>"` 填进门户请求，`current_folder` 按规范序列化成
NUL 结尾的 `ay`。五道门全绿；本机 Plasma 6 / KWin / xdg-desktop-portal 1.22.1 实机跑通
（父窗口 handle 见于 `dbus-monitor`、取消收到 `Cancelled`、`Response=2` 经信号泵回事件）。

## 2. 验收命令与结果

| # | 命令（原样） | 退出码 | 汇总行 |
|---|---|---|---|
| 1 | `cargo test -p kanesumi-platform --lib` | 0 | `test result: ok. 60 passed; 0 failed; 1 ignored` |
| 2 | `cargo test -p kanesumi-platform -- --test-threads=1` | 0 | `test result: ok. 60 passed; 0 failed; 1 ignored` ＋ 集成 18 / 文档 15 全过 |
| 3 | `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 0 | `test result: ok. 276 passed; 0 failed; 1 ignored` |
| 4 | `cargo test -p kanesumi-element --test api_surface` | 0 | `test result: ok. 1 passed`（重生成后快照纯新增 5 行） |
| 5 | `cargo clippy -p kanesumi-platform -p kanesumi-harness --all-targets` | 0 | 68 行 `warning` 输出（含各 crate 汇总行），逐条核对 `-->` 位置后无一条落在本次改动行 |

门日志：`~/.local/state/kanesumi/tp-b6b/gates/{1-platform-lib,2-platform-all,3-harness,4-api,5-clippy}.log`。

`api_surface` 快照 diff（`docs/API_SURFACE.txt`，全部为新增、无移除）：

```text
+ pub fn cancel(&self, id: RequestId) {
+ pub fn clear_default_parent_window() {
+ pub fn default_parent_window() -> Option<String> {
+ pub fn set_default_parent_window(parent: impl Into<String>) {
+ pub fn with_current_folder(mut folder: impl Into<String>) -> Self {
```

clippy：改动文件的告警位置只有 `kanesumi-platform/src/lib.rs:229/237`（既有的
`UnsupportedBackend` / `UNSUPPORTED_REASON` 非 Linux 死代码）与
`kanesumi-harness/src/platform.rs:957`（既有的 `layer_shell`/`appmenu` 未读；本次新增字段已
`#[allow(dead_code)]`）。其余 `-->` 位置均在未改动行。

单测覆盖（新增 / 改写）：

- `portal_interaction_does_not_block_other_requests`：文件选择挂着时读外观，**外观结果先到**，
  文件结果只在 `Response` 到达后出事件（主验收点）；
- `portal_cancel_delivers_cancelled_and_ignores_stale_ids`：`cancel` 后原请求收到 `Cancelled`；
  对已结束 / 未知 id 再取消不产生事件；
- `portal_start_failure_is_reported_immediately`：后端根本没发出去 → 立刻回失败事件；
- `current_folder_encodes_path_bytes_without_trailing_nul_dup`（跨平台）：裸路径 / `file://` URI /
  已有 NUL 三种输入 → 路径字节 + 单个 NUL；
- `parent_window_prefers_explicit_then_process_default`：显式 > 进程默认（外壳导出）> 空串；
- `current_folder_is_nul_terminated_byte_array`：选项字典里 `current_folder` 签名 `ay`、内容
  `/tmp/a b\0`；
- `filters_without_rules_are_omitted`：只有名字的过滤器整条不发（见 §6 实机缺陷）。

## 3. 文件

- `kanesumi-platform/src/portal/mod.rs`：父窗口进程默认值（set / clear / get + 优先级解析）、
  `path_bytes`（`file://` 与百分号转义 → NUL 结尾字节）、`has_rules`、`with_current_folder`。
- `kanesumi-platform/src/lib.rs`：`Backend` 改为「启动即返回 + sink 回调」（`start_file_dialog` /
  `start_open_uri` / `cancel_request`）、`Msg::Cancel`、事件 sink、`Platform::cancel`、
  父窗口填充、单测。
- `kanesumi-platform/src/linux_backend.rs`：`Response` 信号泵（`MessageIterator` + 匹配规则，
  按对象路径路由）、`RequestId → 路径 + 回调` 表、`Request.Close` 取消、handle 校准、
  `current_folder` 序列化、空过滤器不发送、单测。
- `kanesumi-harness/src/platform.rs`：绑定 `zxdg_exporter_v2`、导出 xdg_toplevel 主表面、
  `handle` 事件写进平台服务的门户父窗口（仅此三处）。
- `kanesumi-gallery/examples/portal.rs`：新增 `window [open|save|uri|cancel]` 真机模式（建窗口 →
  等导出 handle → 自动发请求 → 打结果 → 退出）；CLI 三模式保留。
- `docs/API_SURFACE.txt`、`docs/CANON_VS_TEMPORARY.md`（T40）、本报告。

新增公共项清单（谁消费 / 怎么用 / 失败怎么表现）：

| 项 | 消费方 | 用法 | 失败表现 |
|---|---|---|---|
| `Platform::cancel(id)` | 发起门户请求的应用（关窗 / Esc 撤销） | 用 `open_file` 等返回的 id 调用 | 结果以**原 id** 的 `FileChosen`/`UriOpened { result: Err(Cancelled) }` 回来；未知 / 已结束 id 静默忽略（debug 日志、不出事件）；服务线程已退出时静默丢弃 |
| `portal::set_default_parent_window` / `clear_default_parent_window` / `default_parent_window` | harness 外壳（xdg-foreign `handle` 事件） | 导出成功后 `set(format!("wayland:{handle}"))` | 不设 / 空串 → `parent_window=""`，门户照常可用，只是对话框不挂父窗口；调用方 `with_parent_window` 优先 |
| `portal::FileDialogOptions::with_current_folder` | 需要初始目录的应用 | 裸路径或 `file://` URI | 序列化为 `ay`（NUL 结尾）；门户可忽略（规范允许）；非法 URI 不报错，按字面取字节 |

半破坏（行为变化，已登记）：只有名字、没有 glob / MIME 的 `FileFilter` 现在**不发**给门户 ——
KDE 后端对这种过滤器回 `InvalidArgument: invalid filter`，整个打开请求失败。按 `API_STABILITY`
§三「收紧参数校验」，宁可整条不发，也不让一个装饰性过滤器废掉对话框。

## 4. 三态

- ✅ **实测通过（本机 Plasma 6 / KWin Wayland / xdg-desktop-portal 1.22.1）**
  - 父窗口：`OpenFile` / `SaveFile` / `OpenURI` 的首参为 `wayland:<uuid>`（真 handle，来自
    KWin 的 `zxdg_exporter_v2`）；
  - 取消：对话框弹出后 `Platform::cancel` → `Request.Close` 到门户 → 应用收到
    `FileChosen { result: Err(Cancelled) }`；
  - `Response` 路由：`OpenURI(file:///tmp/tp-b6b-does-not-exist)` 的门户 `Response(2)` 经信号泵
    变成 `UriOpened { result: Err(Failed { message: "门户返回 2" }) }`；
  - `current_folder`：`array of bytes "/tmp" + \0`（`dbus-monitor` 原样），KDE 后端接受并弹出保存框；
  - 五道门（§2）。
- ⚠️ **只编译或没测**
  - 合成器**不支持** xdg-foreign 时的降级（本机 KWin 支持，无法构造）：代码路径为「不导出 →
    `parent_window` 保持空串」，未在真机跑过；
  - 门户不存在时 `OpenURI` 退 `xdg-open`（既有路径，本次改为经 sink 交付，未真机触发）；
  - `Cancel` 期间服务线程会阻塞在 `Request.Close` 的一次往返上（门户无响应时最长 25 s 连接
    超时）；正常门户是毫秒级，未做压力验证。
- ❌ **没做**
  - 真机**点击**文件选择框完成选文件（需要人手；`window save` 只验证到对话框弹出即被超时结束）；
  - GNOME / weston 上的同一套验收（本机只有 KDE）；
  - `LATER.md` 所列「门户不存在时自绘选择框」。

## 5. 实机证据

目录 `~/.local/state/kanesumi/tp-b6b/`（持久路径，不在 `/tmp`）：

| 文件 | 内容 |
|---|---|
| `dbus-monitor-cancel2.log` | `OpenFile` 带 `wayland:` 父窗口 + 1 s 后 `org.freedesktop.portal.Request.Close` |
| `window-cancel2.log` | `父窗口 = Some("wayland:…")` / `调用 Platform::cancel` / `事件：FileChosen { result: Err(Cancelled) }` |
| `dbus-monitor-uri.log` | `OpenURI` 带 `wayland:` 父窗口 + 门户 `Response(2)` 信号（发往本进程唯一名） |
| `window-uri2.log` | `事件：UriOpened { result: Err(Failed { message: "门户返回 2" }) }`（证明信号泵路由） |
| `dbus-monitor-save.log` | `SaveFile` 的 `current_folder` = `array of bytes "/tmp" + \0` |
| `dbus-monitor-cancel.log` / `window-cancel.log` | 首次实机跑：暴露「只有名字的过滤器」被 KDE 拒绝（`invalid filter: no filters`），修复前存档 |

摘录（`dbus-monitor-cancel2.log`）：

```text
method call … interface=org.freedesktop.portal.FileChooser; member=OpenFile
   string "wayland:802726e0-e9d3-44ac-9e9f-f8c1b2f24dbd"
   string "选择一个文件（父窗口验收）"
…
method call … path=/org/freedesktop/portal/desktop/request/1_652/kanesumi1; interface=org.freedesktop.portal.Request; member=Close
```

摘录（`dbus-monitor-uri.log`）：

```text
method call … interface=org.freedesktop.portal.OpenURI; member=OpenURI
   string "wayland:5d7d6ea7-12bc-41d8-8fe4-4e291aa3cadf"
   string "file:///tmp/tp-b6b-does-not-exist"
…
signal … path=/org/freedesktop/portal/desktop/request/1_665/kanesumi1; interface=org.freedesktop.portal.Request; member=Response
   uint32 2
```

## 6. 范围外发现

- **tp-b6 的过滤器用例在 KDE 上本来就打不开对话框**：`FileFilter::new("全部")`（只有名字）会让
  xdg-desktop-portal-kde 回 `InvalidArgument: invalid filter`。tp-b6 报告 §4 把真机弹窗记为
  「未运行」，所以一直没暴露。本次按任务「门户收尾」一并修掉（空规则过滤器不发），并补回归测试。
- `dbus-monitor` 显示门户把本进程的 app_id 解析成 `org.kde.konsole`（应是
  `org.ether.kanesumi.portal`）。与门户 app-id 推断（进程来源 / 激活令牌）有关，不影响本次三条
  验收，未改。
- 既有约定：外观 / 通知监听线程同样随进程结束、不做显式收尾；本次的门户信号泵沿用（不新增
  Drop 阻塞点）。
