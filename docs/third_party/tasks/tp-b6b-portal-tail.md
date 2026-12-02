# tp-b6b：门户收尾（取消、不阻塞、父窗口导出）

公共规矩见 `README.md`；分支与独占见 `BRANCHES.md`（L1 第 1 张，分支 `tp/b6b`）。Linux。**可能新增公共项。**

## 为什么

tp-b6 报告（`reports/tp-b6.md` §未做）：文件选择期间平台服务线程被阻塞，外观 / 通知请求全部排队；
`cancel(id)` 没接；`parent_window` 全靠调用方给，缺省空串——GNOME / KDE 上选择框不会挂在应用窗口上，
可能落到别的窗口后面。

## 做什么

1. **不阻塞**：门户交互请求（FileChooser / OpenURI）不再在平台服务线程上同步等 `Response`。
   维护 `RequestId → Request 对象路径` 表，`Response` 信号到达时再发结果事件。期间其他平台请求照常处理。
2. **取消**：`Platform::cancel(id)` 对仍在等待的门户请求调 `org.freedesktop.portal.Request.Close`，
   结果事件为 `Err(PlatformError::Cancelled)`；对已结束或未知 id 静默忽略（写 debug 日志）。
3. **父窗口导出**：harness 侧经 `zxdg_exporter_v2`（xdg-foreign）导出主表面，得到 handle 后按门户约定
   填 `parent_window = "wayland:<handle>"`。合成器不支持 xdg-foreign → 保持空串（照常可用，只是不挂父窗口）。
   调用方显式给了 `with_parent_window` 时以调用方为准。
4. `current_folder` 按规范序列化（以 NUL 结尾的字节数组）。

## 允许改动

`kanesumi-platform/src/portal/`、`kanesumi-platform/src/linux_backend.rs`、`kanesumi-platform/src/lib.rs`；
`kanesumi-harness/src/platform.rs`（仅 xdg-foreign 导出与把 handle 交给平台服务）；`kanesumi-gallery/examples/portal.rs`。

## 验收

```text
cargo test -p kanesumi-platform --lib
cargo test -p kanesumi-platform -- --test-threads=1
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo test -p kanesumi-element --test api_surface
cargo clippy -p kanesumi-platform -p kanesumi-harness --all-targets
```

- 单测：假后端下「文件选择进行中，同时发外观查询，外观结果先到」；`cancel` 后收到 `Cancelled`。
- 实机（有 xdg-desktop-portal 的会话里）：`examples/portal.rs` 打开选择框 → 报告贴 `dbus-monitor` 摘录，
  证明 `parent_window` 以 `wayland:` 开头。没有可用会话就写「未运行」，不得写通过。
