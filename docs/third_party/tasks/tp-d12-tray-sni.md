# tp-d12：托盘 SNI 客户端

公共规矩见 `README.md`；分支 `tp/d12`。L5 平台服务道（x3 已合入，platform 公共面规则已定型）。
依据：`LATER.md`「已裁定、待成书」、`THIRD_PARTY_PLAN.md` §〇-2。

## 为什么

第三方应用要放托盘图标，现在只能依赖 Ether 私有实现；Kanesumi 的 `kanesumi-platform` 没有 SNI 客户端。
菜单协议已经由 `kanesumi-appmenu` 的 dbusmenu 解析器覆盖，缺的是 StatusNotifierWatcher / Item 这一层。

## 做什么

1. 在 `kanesumi-platform` 新增 `tray` 模块：连接会话总线，注册 `StatusNotifierWatcher`（若没有则按
   spec 自行提供 watcher），枚举 `RegisteredStatusNotifierItems`，订阅 Item 的
   `NewIcon` / `NewToolTip` / `NewStatus` / `NewTitle` / `NewMenu` 与 `Activate` / `SecondaryActivate` /
   `ContextMenu`。
2. 图标走现有图标解码链（`kanesumi-canvas::decode`），菜单走 `kanesumi-appmenu` 的 dbusmenu；
   不新造菜单协议。
3. 定义平台事件（ItemAdded / ItemRemoved / ItemChanged / MenuRequested / ActivateRequested），
   由应用壳订阅；无会话总线时返回 `Unavailable`，不 panic、不阻塞启动。
4. 单测：watcher 注册、Item 增删、属性变化、菜单路径解析、总线缺失降级；可用的 mock bus 就接，
   没有就测纯解析层并写明边界。
5. 报告给出真实会话里跑过哪一步（有 SNI 应用就放一个图标并截图；没有就写「协议层与单测通过，真机未测」）。

## 不做什么

- 不自绘托盘 UI，不做图标主题查找的新规则。
- 不改 Ether 的现有托盘实现，不改 `kanesumi-appmenu` 的 dbusmenu 语义。
- 不新增依赖（`zbus` 已在 `kanesumi-platform`）。

## 允许改动

`kanesumi-platform/src/**`、`kanesumi-platform/tests/**`、`kanesumi-platform/Cargo.toml`（仅 feature / 模块）、
`kanesumi-appmenu/src/**`（只读适配需要的公开入口）、`docs/API_SURFACE.txt`、
`docs/third_party/reports/tp-d12.md`。

## 验收

```text
cargo test -p kanesumi-platform
cargo test -p kanesumi-appmenu
cargo run -p kanesumi-element --example api_surface
cargo clippy -p kanesumi-platform -p kanesumi-appmenu --all-targets
```

报告 `docs/third_party/reports/tp-d12.md`：结论、命令原样 + 退出码、事件表、四态。本分支提交，不推送。
