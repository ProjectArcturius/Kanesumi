# de-ap2f · 外观包接线返修（交付）

上位：`docs/elegance/tasks/de-ap2f-appearance-fix.md`、`docs/APPEARANCE.md` §三。
分支 `oc/de-ap2f`。机器 RAIN-THINKPAD / Arch（headless sway 1.12、weston 15、sway 关装饰等隔离会话）。

> **本报告由调度者代补**：工人跑到 2h19m、写完 11 个提交后在补跑验收时被模型侧
> `HTTP/2 stream timeout` 中断（Saiku 终态 `failed / MODEL_NETWORK`），任务书要求的
> `reports/de-ap2f.md` 没有写出，四条验收也均未记录。以下事实取自提交、diff 与实拍产物；
> 「未验证」项按实际写，不补数。

## 一、F1–F6

| 项 | 改动 | 落地位置 |
|---|---|---|
| F1 | `Auto` 不再主动申请客户端装饰（`requests_client_decoration(Auto, _) = false`）；`Client` / `Off` 不变 | `kanesumi-harness/src/platform/chrome.rs` |
| F2 | `Auto` 下「画不画」只跟随合成器答复（`wants_client_chrome(Auto, c, _) = c`），包的 `DecorationMode` 只作数据保留 | 同上 |
| F3 | `TreeApp::appearance()` 新增，`impl App for TreeHost<A>` 转发；模板不动 | `kanesumi-harness/src/tree_host.rs` |
| F4 | `App` / `TreeApp` 缺省外观包改为 `kanesumi_platform::appearance::current()`（`KANESUMI_APPEARANCE` > 桌面环境 > Win10）；Gallery 显式钉 Win10 | `kanesumi-harness/src/app.rs`、`kanesumi-gallery/src/shell.rs` |
| F5 | `sync_chrome` 每次比较 `SsdChromeMetrics::from_window`，变化则更新并重排；图标来源变化才重设 | `kanesumi-harness/src/platform/csd.rs`、`client_chrome.rs` |
| F6 | 改全局 `BUNDLED_FIRST` 的测试共用一把测试锁，结束复位 `HostTheme` | `kanesumi-controls/src/symbol.rs` |

新增测试：`auto_never_requests_client_decoration`、`auto_follows_compositor_for_any_pack`、
`tree_host_forwards_appearance`、`chrome_metrics_follow_runtime_pack_change`、
`gallery_appearance_defaults_win10_and_honors_override`；F2 点名的两条旧断言按新语义改写，
其余断言未动。

## 二、验收（调度者在变基后的分支上重跑）

变基到 main `6107e25` 时 git 自动合并了 `kanesumi-gallery/src/shell.rs` 末尾两个
`#[cfg(test)] mod tests`（pf-3 与 de-ap2f 各加一个），编译报 E0428；已把两份测试并入同一模块
（断言不改），单独提交。

| 命令 | 结果 |
|---|---|
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | exit 0；316 passed、1 ignored |
| `cargo test -p kanesumi-element --test api_surface` | exit 0；1 passed |
| `cargo test --workspace -- --test-threads=1` | exit 0；无 FAILED、无 error |
| `cargo clippy --workspace --all-targets` | exit 0；改动包（controls / harness / gallery / element）逐 crate 告警数与 main 完全相同（`diff` 无差异），无新增告警 |

## 三、真实 Wayland 两例

产物目录 `~/.local/state/kanesumi/gallery-win10-qa/de-ap2f/`。

1. **`--appearance win10`（sway，支持 xdg-decoration）**：`win10-sway/single/gallery.log`
   的 `WAYLAND_DEBUG` 里只有 `zxdg_toplevel_decoration_v1.set_mode(2)`（server_side），
   **没有** `set_mode(1)`；manifest `csd: auto`、截图 `first.png` 37,471 B。符合 F1。
2. **`--appearance adwaita` + 合成器无 xdg-decoration（weston）**：`adwaita-weston-csd/`
   manifest 记 `xdg_decoration_manager: false`，主表面 958×691；但截图只有 2,107 B，
   内容为空，**不能算「画出客户端标题栏」的通过证据**。`adwaita-weston-nodec/` 的
   `screenshot_blocker` 也写明 weston 15 的截图只授权 shell 启动的客户端。
   同目录另有 `adwaita-sway-client`（显式 `csd=client`）：日志先 `set_mode(2)` 再
   `set_mode(1)`，截图 37,550 B，只能证明「显式 Client 会申请」，不能替代无服务端装饰一例。

**结论：第 2 例未取得可判读的截图**，留给 Ether 侧 / t14p 的三种装饰协商实拍（0.2.0 验收 E）。
