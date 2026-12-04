# de-ap2f · 外观包接线返修（装饰协商 / TreeApp / 运行时换包）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §九（de-ap2 / de-ap3 审查）；`docs/APPEARANCE.md` §三。
工作树：Arch `~/kt/gallery-win10`（分支 `codex/gallery-win10`，de-ap2 / de-ap3 的改动**未提交**）。

## 第 0 步：先落地、再变基

1. 在本工作树把 de-ap2、de-ap3 的现有改动按两张卡各提交一次（不改内容，报告与任务书一起提交）。
2. `git rebase main`（main 已合入 de-a5 与本树此前的四个提交）。`docs/API_SURFACE.txt` 冲突时用
   `cargo run -q -p kanesumi-element --example api_surface > docs/API_SURFACE.txt` 重生成，不手拼。
3. 之后的返修各自单独提交。

## 要修的事

### F1 阻塞：`Auto` 下不得因缺省包主动申请客户端装饰

现状：`kanesumi-harness/src/platform/chrome.rs` `requests_client_decoration(Auto, Client)` 返回 true，
`App::appearance()` 缺省 Win10（装饰 = Client），`KANESUMI_CSD` 未设 = `Auto` → **每个应用**都向合成器申请 CSD。
Ether 合成器照给（`Ether/compositor/src/state/xdg_shell.rs:471`，裁定 §239），Settings / Librarian 等因此丢掉 Ether SSD；
KDE 上丢掉 Breeze 标题栏。

改法：`requests_client_decoration(Auto, _)` = **false**（恢复 de-ap2 之前的行为：`Auto` 由合成器决定）。
`Client` 策略照旧申请，`Off` 照旧不申请。

### F2 阻塞：合成器要求客户端装饰时必须画外框

现状：`wants_client_chrome(Auto, compositor_client = true, Server)` = false。GNOME（无服务端装饰）上 Adwaita / Breeze 包
的窗口**没有任何标题栏**，挪不动、关不掉；现有测试断言了这一错误行为。

改法：`wants_client_chrome(Auto, c, _) = c`。包的 `DecorationMode` 在 `Auto` 下不再参与「画不画」，只作数据保留
（谁来装饰 Ether 窗口另有设计，不在本卡）。改 `appearance_decoration_gates_client_chrome` 测试里**这两条**断言为新语义，
其余断言不动；报告逐条写「旧断言 → 新断言 → 理由（本卡 F1 / F2）」。

### F3：`TreeApp` 拿不到外观包

- `kanesumi-harness/src/tree_host.rs` 的 `TreeApp` 增加 `fn appearance(&self) -> AppearancePack`，缺省与 `App` 相同（见 F4）；
  `impl<A: TreeApp> App for TreeHost<A>`（约 L1235）转发它。
- 模板 `templates/kanesumi-app` 不改（用缺省）。

### F4：缺省外观包按 `APPEARANCE.md` §三的优先级

`App::appearance()` 与 `TreeApp::appearance()` 的缺省改为 `kanesumi_platform::appearance::current()`
（`KANESUMI_APPEARANCE` > 桌面环境 > Win10）。F1 / F2 修完后，这只影响外框几何与背板，不影响谁画装饰。
Gallery 仍覆盖为 Win10（截图钉死），行为不变。

### F5：运行时换包要生效

`platform/csd.rs` `sync_chrome` 现在只在首次创建 `ClientChrome` 时取一次几何（`get_or_insert_with`）。
改为每次同步时比较 `SsdChromeMetrics::from_window(&appearance.window)` 与现值，不同则更新并重排外框
（dg-4 设置页要在运行中切 Win10 / Win11）。`set_icon_source` 同理：外观包的 `icon_source` 变化时重设一次，不变不调。

### F6：图标来源全局状态的测试隔离

`kanesumi-controls/src/symbol.rs` 的 `icon_source_switches_bundled_preference` 在并行测试里改全局 `BUNDLED_FIRST`，
会扰动同进程里其它取图测试。给涉及该全局的测试加同一把测试锁（本仓已有先例就沿用，没有就在 `symbol.rs` 的
`#[cfg(test)]` 里放一个 `static Mutex<()>`），测试结束复位为 `HostTheme`。

## 测试（新增）

- `auto_never_requests_client_decoration`：`requests_client_decoration(Auto, Client / Server)` 皆 false。
- `auto_follows_compositor_for_any_pack`：`wants_client_chrome(Auto, true, Server)` 为 true、`(Auto, false, Client)` 为 false。
- `tree_host_forwards_appearance`：一个覆盖 `appearance()` 返回 Win11 的 `TreeApp`，经 `TreeHost` 取到 Win11。
- `chrome_metrics_follow_runtime_pack_change`：同一 `ClientChrome` 先 Win10 后 Win11，insets.top 28 → 32。

## 验收（原样执行，exit 0）

```bash
export CARGO_TARGET_DIR=~/kt/targets/gallery-win10 CARGO_INCREMENTAL=0
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
cargo test -p kanesumi-element --test api_surface
```

真实 Wayland（`~/.local/state/kanesumi/gallery-win10-qa/capture.py`）**新增两例**，不钉 `KANESUMI_CSD`：
`--appearance win10`（期望：sway 给 SSD 时不画客户端标题栏；`WAYLAND_DEBUG` 里**没有** `set_mode(client_side)`）、
`--appearance adwaita` 在不支持 xdg-decoration 的配置下（sway 关 `xdg_decoration` 或用 weston）期望画出客户端标题栏。
做不到的配置写清卡在哪，不写「通过」。

## 禁止

- 不改 Ether 合成器；不改 `settings::Appearance` 五级偏好；不新增依赖；不推送。
- 除 F2 点名的两条断言外，已有测试红了就停下列出。

## 交件

`docs/elegance/reports/de-ap2f.md`：F1–F6 四态、断言改动表、两例实拍的 manifest 与 `WAYLAND_DEBUG` 摘录路径。
