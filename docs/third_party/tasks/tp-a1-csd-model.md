# tp-a1：自绘外框模型——编过、补测、出快照

公共规矩见 `README.md`。分支从 `wip/p0-csd-model`（提交 `81295ff`）拉出。Windows 可做（需先放行权限），Linux 亦可。

## 为什么

GNOME（mutter）不提供服务端装饰，Kanesumi 窗口在那里没有标题栏、拖不动、不能缩放
（`kanesumi-harness/src/platform.rs:1390` 只请求 `WindowDecorations::RequestServer`，没有自绘后备）。
调度者已写出与平台无关的模型 `kanesumi-harness/src/client_chrome.rs`，**从未编译过**。本书把它变成可信的交件。

## 现有初稿的契约（以此为准，发现不合理写进报告，不擅改语义）

- 坐标为「框架空间」：原点 = 内容左上，标题栏 y ∈ [-28, 0)，边线在内容外，缩放热区再外 8 pt。
- 外观与 Ether SSD 同源：度量取 `kanesumi_controls::MetroSsdChrome`，配色规则对应 Ether
  `compositor/src/wm/ssd.rs` 的 `titlebar_fills` / `border_fills`（裁定 §258：不可换窗口外观）。
- 指针：标题栏按下 → `Move`（按下即发）；500 ms / ±2 px 内双击 → `ToggleMaximize`；
  按钮按下与松开同一按钮才执行；右键标题栏 → `WindowMenu`；边线 / 热区按下 → `Resize(方向)`。
- 最大化去边线与热区；全屏整个外框不画、不命中。

## 做什么

1. 编过：修编译错误与 clippy 告警，不改上述契约。初稿已带 11 条单测，全部要过；失败时先判断是测试写错
   还是实现错，**测试期望错了要在报告里逐条说明依据**（这是初稿，不是既有夹具，允许修正期望，但要有出处）。
2. 补测：分数缩放 1.25 / 1.75 下边线落整物理像素；标题为空不画文字；极窄窗口（内容宽 < 3 个按钮）不越界、
   不 panic；`pointer_leave` 后再按不残留按下态。
3. 快照：在本模块加一个 `#[ignore]` 测试，输出目录取环境变量 `KANESUMI_CHROME_SNAPSHOT_DIR`，未设时取
   `<CARGO_TARGET_DIR 或 target>/chrome-snapshots/`（持久路径，不用系统临时目录），用
   `kanesumi_render::cpu_raster::CpuRenderer` 把外框画成 PNG。组合：浅 / 深 × 激活 / 失焦 × 普通 /
   关闭悬停 / 最大化 × 1× / 2×（共 24 张以内，可挑代表组合）。字体按 `context_menu.rs` 测试里的查找顺序取。
4. 登记临时值：缩放热区 8 pt、角延伸 16 pt 进 `docs/CANON_VS_TEMPORARY.md`。
5. 若发现符号笔画与 `window-*.svg` 有半笔画以上的偏差（初稿对开放路径两端多延了 t/2），修正并在报告里写明。

## 允许改动

`kanesumi-harness/src/client_chrome.rs`、`kanesumi-harness/src/lib.rs`（仅模块声明一行）、
`docs/CANON_VS_TEMPORARY.md`、报告。模块保持 `pub(crate)`，**不新增公共项**。

## 验收

```text
CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-harness --lib client_chrome
CARGO_TARGET_DIR=D:/kanesumi-target cargo clippy -p kanesumi-harness --all-targets
CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-harness --lib client_chrome -- --ignored
CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-element --test api_surface
```

（Linux 上去掉 `CARGO_TARGET_DIR` 前缀，改用独立 target。）
交件判据：前两条退出 0 且无新增告警；快照目录与张数写进报告。**调度者会亲自看图**，工人只描述画了什么，
不写「外观正确」。
