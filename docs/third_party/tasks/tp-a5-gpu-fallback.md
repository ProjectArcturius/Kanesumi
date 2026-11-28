# tp-a5：普通窗口 GPU 初始化失败时退到 CPU

公共规矩见 `README.md`。无依赖。Linux。

## 为什么

xdg 窗口只走 wgpu：共享上下文或渲染器初始化失败就写诊断并**退出进程**
（`kanesumi-harness/src/platform.rs` `ensure_renderer`，约 2306~2340 行）。没有 GPU 驱动的虚拟机、
远程桌面、驱动坏掉的机器上，第三方应用直接打不开。layer-shell 表面早有 CPU 光栅 + SHM 路径
（同函数 2344 行起的 `choose_renderer` 与 `self.cpu`），普通窗口没有用上。

## 做什么

1. xdg 窗口在 wgpu 失败时改用现有 CPU 光栅器 + `commit_shm_buffers` 提交，**不退出**。
   失败原因写一次诊断（沿用现有 `write_diag` 文件名，tp-a6 再统一路径）。
2. 增加显式开关 `KANESUMI_RENDERER=cpu`（强制 CPU，便于在有 GPU 的机器上验收这条路径）；
   缺省行为不变（GPU 优先）。开关名登记进 `docs/DEV_GUIDE.md` 的环境变量表（没有就新建一节）。
3. CPU 路径下损伤局部重画要生效（读 `damage_hint` 的现有用法，与 layer 表面一致），不得每帧整幅。
4. 合成图层（`ether_composition_v1`）在 CPU 路径下的行为照现有 layer 表面 CPU 路径的做法，报告写明。

## 允许改动

`kanesumi-harness/src/platform.rs`（`ensure_renderer` 及其直接调用点）、`kanesumi-harness/src/renderer_policy.rs`
（若选择逻辑在这里）、`docs/DEV_GUIDE.md`。不新增公共项。

## 验收

```text
cargo test -p kanesumi-harness
cargo clippy -p kanesumi-harness --all-targets
cargo test -p kanesumi-element --test api_surface
```

实机（任一合成器，Ether 无头后端亦可）：`KANESUMI_RENDERER=cpu cargo run --release -p kanesumi-gallery`，
截图一张；记录 `~/.local/state/ether/ether-harness-perf.log` 里该表面的 render / raster / commit p50 与 p95，
与同场景 GPU 路径对照写进报告（这是第三方「在弱机器上能不能用」的第一组数字）。
再用 `WGPU_BACKEND` 指向不存在的后端（或等价办法）模拟 GPU 初始化失败，确认进程不退出且诊断写了一次。
