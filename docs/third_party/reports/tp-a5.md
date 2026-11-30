# tp-a5：普通窗口 GPU 初始化失败时退到 CPU（2026-11-30）

> 分支 `tp/a5`（自 `origin/main` `86f99ea`）。Linux x86_64（Arch）实测；
> 窗口证据在**无头嵌套合成器**（labwc headless + pixman）里取，不占用户桌面。
> 本卡不新增公共项；`api_surface` 不变。

## 1. 结论

xdg 普通窗口不再「wgpu 失败就退出」：共享上下文或渲染器初始化失败时，落到**与 layer 主表面
同一条 CPU 路径**（`CpuRenderer` + damage 局部重画；xdg 固定 SHM 提交，layer 仍可 dmabuf），进程继续跑。
另加显式开关 `KANESUMI_RENDERER=cpu`，可在有 GPU 的机器上直接验 CPU 路径；缺省行为不变
（GPU 优先，失败回落）。无 GPU / 软件渲染的机器上，应用第一次能打开。

## 2. 做了什么

- `ensure_renderer` 的 xdg 分支：`KANESUMI_RENDERER=cpu` → 跳过 wgpu，直接 CPU；
  否则先建共享上下文/`SurfaceRenderer`，任一失败 → `fallback_to_cpu(reason)`，
  **不再** `self.running = false`。
- `fallback_to_cpu`：建 `CpuRenderer`、置 `set_damage_cull(true)`、写一次
  `~/.local/state/ether/ether-renderer-error.log`（`write_diag` 覆盖写，不会每帧刷）。
- 预载也一起收敛：`KANESUMI_RENDERER=cpu` 与 `KANESUMI_GPU_INIT_FAIL=1` 时不预建 GPU 上下文，
  避免「明明要走 CPU，启动日志里先冒一串 wgpu 报错」。
- CPU 分支在 `render_and_commit` 里 `self.cpu` 优先；xdg 走 `commit_shm`（本卡契约的
  `commit_shm_buffers`），layer 主表面仍走 `commit` 的 dmabuf 快路径。2026-11-30 KDE 实测
  发现 xdg CPU 写 dmabuf 会收不到 frame callback，主循环只能 100 ms 兜底（约 10 fps），
  故 xdg 回退固定 SHM；详见 §4.1。
- 合成图层：`platform/layers.rs` 一直用 `CpuRenderer` + 子表面提交，
  与主表面选择无关；`ether_composition_v1` 的回落语义未改。

## 3. 验收命令与结果

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 1 | **250 passed / 1 failed / 1 ignored**；唯一失败是既有 `font_mmap`（缺 `/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc`，Arch 路径不同） |
| `cargo test -p kanesumi-harness`（并行） | 1 | 249 passed / 2 failed：上述 font_mmap + `errors::tests::consecutive_identical_failures_fold_into_one_line`（既有共享日志竞态，`--test-threads=1` 即绿） |
| `cargo test -p kanesumi-element --test api_surface` | 0 | 1 passed（本卡无公共项，快照未变） |
| `cargo clippy -p kanesumi-harness --all-targets` | 0 | 本卡新增行 0 告警；既有告警仍是 deprecated App / loop / unwrap 等，未触碰 |
| `cargo build --release -p kanesumi-gallery --example tree_minimal` | 0 | 用于下面的实机数字 |

## 4. 实机证据

环境：`labwc` 无头嵌套合成器（`WLR_BACKENDS=headless WLR_RENDERER=pixman`，
`XDG_RUNTIME_DIR=/tmp/opencode/lab-rt`），输出 1280×720；应用 `tree_minimal`。
证据目录：`~/.local/state/ether/a5-2026-11-30/`。

- **显式 CPU 路径**：`KANESUMI_RENDERER=cpu` 启动，进程 12 s 内保持存活（`timeout` 124），
  诊断一行：`KANESUMI_RENDERER=cpu（显式指定）；已回退 CPU 光栅（xdg 窗口）`。
  截图 `a5-cpu-window.png`（1280×720，窗口内容与 CSD 正常）。
- **失败回落**：`KANESUMI_GPU_INIT_FAIL=1`（既有故障注入）启动，同样保持存活，
  诊断：`wgpu 共享上下文不可用；已回退 CPU 光栅（xdg 窗口）`；日志里 0 条 `wgpu_hal` 错误。
- **release 性能（单帧，主表面 420×300 逻辑 / 420×300 物理）**：
  - CPU：`render=0.24 ms, raster=0.37 ms, commit=0.21 ms, frame=0.81 ms`，
    上传 `504000 B`（整幅首帧）。
  - GPU（本机无硬件 GPU，wgpu 落到 llvmpipe）：`raster=110.63 ms, frame=110.91 ms`，
    `dmg_pct=100`。
  - 两张 perf 原始行：`perf-cpu.log`、`perf-gpu-llvmpipe.log`。
  - **注意**：应用空闲只出首帧，p50 = p95 = 单样本；这不是负载下的分位数。
    软件 GPU 的 110 ms 也不代表真实硬件 GPU。

### 4.1 真实 KDE Wayland（2026-11-30）

本机 KDE Wayland（`XDG_CURRENT_DESKTOP=KDE`，`WAYLAND_DISPLAY=wayland-1`），gallery
960×600 逻辑、scale 2、物理 1920×1200。证据：`~/.local/state/kanesumi-live/`。

- **GPU（默认）**：`wgpu 渲染器已创建（960x600）`；117 帧，`render p50 0.06 / p95 0.10`、
  `raster 0.18 / 0.53`、`frame 0.24 / 0.61 ms`；无 error/panic。截图 `gallery-active.png`。
- **CPU（`KANESUMI_RENDERER=cpu`，修复前）**：窗口能开、内容正确，但 12 s 内 187 帧、
  每 100 ms 一条 `frame_cb_timeout`——xdg CPU 走 dmabuf 提交时 KWin 不回 frame callback，
  主循环靠超时兜底，约 10 fps。
- **CPU（修复后）**：xdg CPU 固定 SHM，`frame_cb_timeout` 计数 **0**；首帧
  `render 2.19 / raster 10.02 / commit 3.69 / frame 15.35 ms`，之后空闲（2 帧），
  不再空转。截图 `gallery-cpu2-active.png`。
- 窗口由 KWin 提供装饰，CSD 后备（a2）仍未接线；这不影响本卡。

## 5. 图形栈参照（本卡的依据）

只看语义，没有复制代码：

- **GTK 4**：`GSK_RENDERER` 可选 `gl` / `vulkan` / `cairo`（fallback），`GSK_RENDERER=help`
  列可用项；`GDK_DISABLE=gl,vulkan` 可整类关掉。→ 保留显式开关 + 自动回退。
- **Qt Quick**：scene graph 在 OpenGL / Vulkan / Metal / D3D 之上，另有 `software` adaptation；
  后端与渲染循环都可用环境变量诊断。→ 渲染器选择与「表面/场景」解耦，别把 CPU 写成另一套 UI。
- **Flutter Impeller**：设备不支持 Vulkan 时回退旧 OpenGL 渲染器，并提供
  `--no-enable-impeller`；回退对应用透明。→ 失败回落 + 显式 opt-out。
- **wgpu**：`Instance::request_adapter` 在无匹配适配器时返回 `Err`（不是 `None`），
  `create_surface` 也可失败。→ 把「没有适配器 / 表面创建失败」都当正常降级路径。
- 共同结论：**缺少 GPU 不是异常，是能力差异**；回退只写一次诊断、不每帧重试、
  不让应用层感知（应用仍只画 Scene）。

## 6. 未做 / 限制

- ⚠️ **CPU 持续动画的 p95 没测**：真实 KDE 的 GPU 路径已跑（§4.1），CPU 路径也已从
  「10 fps 兜底」修到「frame callback 正常、空闲零空转」；但无头会话没有输入设备，
  持续动画/滚动的 CPU p95 仍缺一组样本。
- ⚠️ **damage 局部重画没有交互态实测**：代码走的是 `self.cpu` 既有分支
  （`cpu.render(..., damage)` / `commit(..., damage)` / `set_damage_cull(true)`），
  与 layer 主表面同源；但本卡没造出「点一下只重画按钮」的输入证据（无头会话没有输入设备）。
- ⚠️ 截图取自无头嵌套合成器，不是用户真实桌面；窗口 CSD 由 labwc 提供。
- 合成图层的 CPU 行为只做了代码核对（`layers.rs` 恒 `CpuRenderer`），未重跑图层动画。
- 未改 Windows / macOS；`KANESUMI_RENDERER` 只在 Linux 外壳解析。

## 7. 范围外 / 顺手修

1. GPU 预载绕过故障注入：预载直接调 `GpuContext::new`，`KANESUMI_GPU_INIT_FAIL=1` 时仍会
   试一遍 GPU，制造误导性 wgpu 报错。本卡把「显式 CPU」与「故障注入」都排除出预载。
2. 既有 `font_mmap` 字体路径失败、`errors.rs` 并行竞态：与 tp-a2 报告同一发现，未修。
3. `KANESUMI_NO_GPU_PRELOAD` 既有开关保留，未改语义。
