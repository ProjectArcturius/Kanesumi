# tp-b0：新建 `kanesumi-platform` 骨架

公共规矩见 `README.md`。无依赖。Windows 可做（D-Bus 实连部分留给后续书在 Linux 验）。**本书新增公共项，过接口闸门。**

## 为什么

普查 H 组（平台服务）0 有 / 2 部分 / 10 无，是第三方应用缺得最多的一层。后续 tp-a4、b4~b8 都往这里加服务；
骨架必须先定死线程模型、请求 / 事件形态与失败语义，否则每张书各造一套（这正是 Ether 应用里
同一能力重复自写 3~4 份的原因，参 Ether `docs/PLATFORM_MAP.md` §Ⅵ）。

## 契约（架构 §1、§4、§5 的落地；照做）

```text
kanesumi-platform
├── Platform            // UI 线程持有的句柄；new(waker) 时起一个服务线程
│   ├── poll_events() -> Vec<PlatformEvent>   // 外壳每轮主循环调一次
│   └── <各服务的请求方法> -> RequestId        // 后续任务书各加一组
├── RequestId(u64)      // 句柄；Copy + Eq + Hash
├── PlatformEvent       // #[non_exhaustive] 枚举；每个服务加自己的变体
├── PlatformError       // #[non_exhaustive]：Unavailable { reason } / Cancelled / Failed { message }
└── (内部) Backend trait // 服务线程里跑的实现；测试用假后端注入
```

- `Platform::new(waker: Arc<dyn Fn() + Send + Sync>)`：不依赖 harness，由 harness 传入 `wake::request`。
- 服务线程持有**一条**懒连接的 zbus 5 阻塞会话总线连接；首次需要时才连，连不上则此后所有 D-Bus 服务返回
  `Unavailable { reason }`（原因写一次诊断，架构 §5）。
- 请求经 mpsc 进服务线程，结果经 mpsc 出来，每次出结果调一次 `waker`。
- 非 Linux 平台：编得过，所有服务立刻回 `Unavailable { reason: "unsupported platform" }`。
- 订阅型事件（设置变化等）也走 `poll_events`，与请求结果同一条队列、按到达顺序。
- `Platform` 不是 `Send`（只在 UI 线程用）；`Drop` 时通知服务线程退出并 join（有界等待 1 秒，超时则分离并写诊断）。

## 做什么

1. 建 crate（manifest 自包含 version / edition / license / authors，照工作区根 `Cargo.toml` 注释的要求），加入 workspace。
2. 实现上述骨架与假后端；加一个演示服务 `ping(payload) -> RequestId`（回 `PlatformEvent::Pong`），只为测通路，
   在文档里标「示例服务，不承诺」并加 `#[doc(hidden)]`。
3. harness 接线：`TreeHost` 持有 `Platform`，每轮把事件交给 `TreeApp` 新增的默认方法
   `on_platform_event(&mut self, tree, event)`；`TreeApp` 增 `platform(&mut self)` 取句柄的途径——
   **具体形态先读 `tree_host.rs` 现有的 `set_appmenu_handle` 做法，沿用同一模式**，报告写明。
4. 把新 crate 纳入接口闸门扫描（`kanesumi-element/tests/api_surface_scan.rs`）并重新生成 `docs/API_SURFACE.txt`。
5. `docs/DEV_GUIDE.md` 加一节「平台服务：请求、事件、不可用」。

## 允许改动

新 crate 目录；工作区 `Cargo.toml`；`kanesumi-harness/{Cargo.toml,src/tree_host.rs,src/app.rs}`；
`kanesumi-element/tests/api_surface_scan.rs`；`docs/API_SURFACE.txt`；`docs/DEV_GUIDE.md`。
允许依赖：`zbus = "5"`（Linux 目标，与 `kanesumi-appmenu` 同版本）。

## 验收

```text
CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-platform
CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-harness --lib tree_host
CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-element --test api_surface
```

单测必须覆盖：请求结果按序到达且每次唤醒一次；假后端报不可用时请求得到 `Unavailable`；
`Drop` 有界退出；非 Linux 分支返回 `Unavailable`（Windows 上实测）。
Linux 上补跑 `cargo clippy -p kanesumi-platform -p kanesumi-harness --all-targets`（或交下一张 Linux 书顺带跑，报告写明）。
