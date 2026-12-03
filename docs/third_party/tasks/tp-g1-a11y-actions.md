# tp-g1：无障碍动作回灌

公共规矩见 `README.md`；分支 `tp/g1`，自 `origin/main` 拉出。L1 平台道（排在 tp-a2d 之后）。
依据：`LATER.md`「已裁定、待成书」、`THIRD_PARTY_PLAN.md` §〇-2。

## 为什么

`kanesumi-a11y/src/lib.rs` 开头已注明：树里声明了 AccessKit 的 `Click` / `Focus` 等动作，但读屏发出的
`ActionRequest` 还没有回灌到元素树。结果是 AT-SPI / Orca 能读出控件，点按钮却没有反应——无障碍只剩「朗读」。

## 做什么

1. 在 `kanesumi-a11y` 增加「动作请求 → 元素树事件」的纯映射：按 `ActionRequest.action` 与目标节点已声明的
   动作，产出 `ElementEvent`（Click / Invoke / Focus / Expand / Collapse / SetValue 等按现有事件表能表达的）。
2. 接到 `accesskit_unix` 的 action handler（AT-SPI 适配器）：收到请求后转给外壳的 `TreeHost`，走与真实输入
   相同的路由；焦点动作调用 `Tree::focus`，Click 走现有的合成点击路径。
3. a2d 之后树坐标已是整窗内容坐标，动作路径不得再叠 `ChromeInsets`；测试里明确这一点。
4. 纯映射函数加单测：Click / Focus / Expand / Collapse / 未知动作 / 陈旧 NodeId / 不支持的动作不 panic。
5. 报告写明 AT-SPI 实测到哪一步（能否用 pyatspi 触发动作）；没有读屏环境就写「协议层与单测通过，Orca 未测」。

## 不做什么

- 不改控件自身的动作语义，不改命中算法，不做 Windows UIA 实测。
- 不新增依赖（`accesskit` / `accesskit_unix` 已在依赖树）。
- 不动 tp-b5 的触摸路由。

## 允许改动

`kanesumi-a11y/src/**`、`kanesumi-a11y/tests/**`、`kanesumi-harness/src/tree_host.rs`、
`kanesumi-harness/src/platform.rs`（只加动作入口）、`docs/API_SURFACE.txt`、
`docs/third_party/reports/tp-g1.md`。

## 验收

```text
cargo test -p kanesumi-a11y
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo run -p kanesumi-element --example api_surface
cargo clippy -p kanesumi-a11y -p kanesumi-harness --all-targets
```

报告 `docs/third_party/reports/tp-g1.md`：结论、命令原样 + 退出码、动作映射表、四态。本分支提交，不推送。
