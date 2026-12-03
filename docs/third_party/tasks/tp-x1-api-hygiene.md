# tp-x1：冻结前 API 卫生（NE / Debug / 注入点）

公共规矩见 `README.md`；分支 `tp/x1`，自 `origin/main` 拉出。Linux。**只做属性与文档级收敛，不改契约形态。**

## 为什么

`reports/tp-d4-final.md` 的 P0 / 新增项里，有一批是零设计争议、纯属性级的问题：

- F5 `kanesumi_element::Event` 没有枚举级 `#[non_exhaustive]`，tp-b2b 已给 `Drop` 变体加字段实证它还在长。
- F6 `InputEvent` / `LockEvent` / `ImeAction` / `LayerCommand` / `LayerEvent` 均未标 NE。
- F7 `LifecycleEvent` / `AcquireOutcome` 未标 NE；`AcquireOutcome` 无 `Debug`。tp-b5b 已给
  `LifecycleEvent` 加 `ActionInvoked` 实证破坏路径。
- N1 新增的 `ActionParam` 也未标 NE。
- N2 `Platform::publish` / `selection::set_reader` / `portal::set_default_parent_window` 等外壳注入点
  进了公共快照，应用不应调用。
- F2 `docs/third_party/ARCHITECTURE.md` §7 仍把 render / structure 列为发布项，与 `Cargo.toml` 矛盾。

## 做什么

1. 给下列枚举加 `#[non_exhaustive]`：`kanesumi_element::Event`；`InputEvent`、`LockEvent`、`ImeAction`、
   `LayerCommand`、`LayerEvent`；`LifecycleEvent`、`AcquireOutcome`、`ActionParam`。
2. 给 `AcquireOutcome` 实现 `Debug`（`LifecycleHandle` 手写 `Debug`，只打印惰性 / 活跃与是否有接收端，
   不泄漏闭包或通道内容）。
3. 给 N2 列出的外壳注入点加 `#[doc(hidden)]`，并在注释写「外壳注入点，应用不应调用」；只加属性，
   不改签名、不删项。
4. 同步 `ARCHITECTURE.md` §7 发布名单：render / structure 标为不发布（与 `Cargo.toml` 一致）。
5. `cargo test -p kanesumi-element --test api_surface` 重新生成快照并把 diff 贴进报告；确认属性级改动
   没有把不该藏的项藏掉。

## 不做什么

- 不动 `RequestId(pub u64)`、`LayerId(pub u32)`、`CanvasV2(pub …)` 等字段私有化（F10–F12）——
  那是契约形态变更，另立书。
- 不改 `Action = Box<dyn Any>`、`update_props(impl FnOnce)`（F8 / F9）。
- 不改任何行为、不加新公共 API、不改 `Cargo.toml`。

## 允许改动

`kanesumi-element/src/event.rs`、`kanesumi-harness/src/app.rs`、`kanesumi-harness/src/layers.rs`、
`kanesumi-platform/src/app/lifecycle.rs`、`kanesumi-platform/src/lib.rs`、
`kanesumi-platform/src/selection.rs`、`kanesumi-platform/src/portal/mod.rs`、
`docs/third_party/ARCHITECTURE.md`、`docs/API_SURFACE.txt`、`docs/third_party/reports/tp-x1.md`。

## 验收

```text
cargo test -p kanesumi-element --lib
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo test -p kanesumi-platform --lib
cargo test -p kanesumi-element --test api_surface
cargo clippy -p kanesumi-element -p kanesumi-harness -p kanesumi-platform --all-targets
```

报告：新增属性逐项列 `文件:行`；API 快照 diff 原样；四态分开；若某个枚举加 NE 后本仓测试红，
先修调用方再交，不许删测试或加 `#[allow]` 掩盖。
