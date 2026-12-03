# tp-b3：动作注册表与快捷键

公共规矩见 `README.md`；分支 `tp/b3`。L1 平台道（接在 tp-b5 之后，复用同一输入路由）。
依据：`LATER.md`「已裁定、待成书」、`THIRD_PARTY_PLAN.md` §〇-2。

## 为什么

菜单项只带一个显示用的 `shortcut: Option<String>`，没有统一注册与冲突检测；应用各自解析快捷键，
Alt 助记符也没有进元素树。第三方应用无法声明「这个命令绑定 Ctrl+S」并让菜单、快捷键、无障碍动作共用同一份真相。

## 做什么

1. 在 `kanesumi-element` 新增动作注册表：`ActionId`（稳定字符串或整数）、命令回调 / 事件、显示名、
   快捷键（用现有 `ether_types::shortcuts` 语法）、Alt 助记符。
2. 菜单 / 命令条从注册表取快捷键文本，不再各自保存显示串；同一个快捷键注册两次时返回明确错误并给出冲突项。
3. 键盘路由：`TreeHost` 收到按键后先查注册表，命中就派发；未命中按原路径走。Alt 按下时把助记符下划线
   状态发布给元素树（仅视觉，不新增布局）。
4. 注册表的动作与无障碍 `ActionRequest` 共用同一派发入口（g1 的入口）。
5. 单测：注册 / 注销 / 冲突 / 快捷键命中 / Alt 助记符 / 不改原有键盘行为。
6. 报告给出第三方最小用法示例（注册一个 Ctrl+S 并挂菜单项）。

## 不做什么

- 不做全局跨进程快捷键（合成器侧），只做应用内注册表。
- 不改现有 `MenuFlyout` / `CommandBar` 的布局与视觉，除快捷键文本来源与助记符下划线。
- 不新增依赖。

## 允许改动

`kanesumi-element/src/**`、`kanesumi-controls/src/{dropdown_menu.rs,menu_bar.rs,menu_flyout.rs,command_bar*.rs}`、
`kanesumi-harness/src/tree_host.rs`、`kanesumi-harness/src/platform.rs`（只接键盘路由）、
`docs/API_SURFACE.txt`、`docs/third_party/reports/tp-b3.md`。

## 验收

```text
cargo test -p kanesumi-element
cargo test -p kanesumi-controls
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo run -p kanesumi-element --example api_surface
cargo clippy -p kanesumi-element -p kanesumi-controls -p kanesumi-harness --all-targets
```

报告 `docs/third_party/reports/tp-b3.md`：结论、命令原样 + 退出码、冲突与命中用例、四态。本分支提交，不推送。
