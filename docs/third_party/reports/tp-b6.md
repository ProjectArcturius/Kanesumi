# tp-b6：portal 文件选择与打开 URL（2026-12-02）

> 规范：xdg-desktop-portal 接口 `org.freedesktop.portal.FileChooser` /
> `org.freedesktop.portal.OpenURI`（接口版本 1），结果走 `Request.Response` 信号。

## 1. 结论

`kanesumi-platform` 已有 `open_file` / `save_file` / `open_uri` 三个门户请求与对应事件；
Linux 后端按规范先订阅 `Response` 再调用，过滤器序列化为 `a(sa(us))`，取消映射为
`PlatformError::Cancelled`，门户不可用时 `open_uri` 退到 `xdg-open`（参数单传，不经 shell）。
真机对话框 / 浏览器未实际拉起（会弹窗 / 开浏览器，留给用户手工验收）。

## 2. 验收命令与结果

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `cargo test -p kanesumi-platform --lib` | 0 | 49 passed / 1 ignored；含 5 条后端序列化 / 映射测试与 2 条事件映射测试 |
| `cargo test -p kanesumi-element --test api_surface` | 0 | 1 passed（快照纯新增 30 行） |
| `cargo clippy -p kanesumi-platform -p kanesumi-gallery --all-targets` | 0 | 本次新增行无告警（既有 `Point` 未用导入不计） |
| `cargo run -p kanesumi-gallery --example portal -- open` | 未运行 | 会真的弹系统文件选择框，留待用户手工验收 |

单测覆盖：

- 过滤器结构签名 `a(sa(us))`、`(us)` 规则数组；
- `handle_token` / `multiple` / `directory` / `filters` 进选项字典；
- `Response` 0/1/2 → `Ok` / `Cancelled` / `Failed`；
- 请求路径发送者段：`:1.42` → `1_42`；
- `xdg-open` 把 URI 作为**一个**参数（含 `;` `&` 也不拆）；
- `FileChosen` / `UriOpened` 事件映射与 `Unavailable` 原样回事件。

## 3. 新增公共项

- `portal::FileFilter`（`new` / `with_glob` / `with_mime`）
- `portal::FileDialogOptions`（`new` 与 `with_title` / `with_accept_label` / `with_filter` /
  `with_multiple` / `with_directory` / `with_suggested_name` / `with_parent_window`）
- `portal::OpenUriOptions`（`new` / `with_parent_window` / `writable`）
- `Platform::open_file` / `save_file` / `open_uri`
- `PlatformEvent::FileChosen` / `UriOpened`

## 4. 文件

- `kanesumi-platform/src/portal/mod.rs`（新）
- `kanesumi-platform/src/lib.rs`（事件、Backend 默认方法、请求类型、Platform 方法、单测）
- `kanesumi-platform/src/linux_backend.rs`（门户代理、Request.Response、过滤器序列化、xdg-open 退化）
- `kanesumi-gallery/examples/portal.rs`（新，手工验收）
- `docs/API_SURFACE.txt`、`docs/DEV_GUIDE.md` §5.12、`docs/ROADMAP_ACTIVE_2026-12-01.md`

## 5. 四态

- ✅ **实测通过**：请求-事件映射、过滤器 / 选项序列化、取消与失败映射、`xdg-open` 参数隔离；
  全部为单测 / 假后端。
- ⚠️ **只编译或没测**：真实门户对话框、真实 `xdg-open` 拉起；未在真机会话里点过。
- ❌ **没做**：`cancel(id)`（`Request.Close`）、xdg-foreign 父窗口导出（`parent_window` 由
  调用方给，缺省空串）、`current_folder` 序列化、portal 不存在时自绘选择框（`LATER.md` 已列）。
- 🚫 **已知限制**：带交互的请求在平台服务线程上阻塞到用户应答；文件选择期间其他平台请求
  （外观 / 通知）会排队。要彻底解决需把门户请求移到独立线程并维护 id → Request 路径表。
