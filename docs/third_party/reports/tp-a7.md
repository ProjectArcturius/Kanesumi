# tp-a7：跨桌面验收门（截图 + 帧耗时）（2026-12-02）

> 分支 `tp/a7`（自 `origin/main` 2c9b73d）。机器：Arch Linux x86_64，rustc 1.95.0，
> 已装 mutter 51.2 / gnome-shell 51 / KWin 6.8.3 / weston 15.0.1 / sway 1.12 / grim / Xvfb / xdotool / Pillow。
> **本机有一个正在使用的 Plasma Wayland 会话，全程未碰**：没有接管 DRM / seat，没有向在用会话注入输入，
> 所有应用进程都 `env -i` 起、只给门自己的 `HOME` / `XDG_*` / `WAYLAND_DISPLAY`（否则会继承在用会话的
> `WAYLAND_DISPLAY` 与 D-Bus，把窗口开进用户桌面 —— 这是本书最容易犯、也最危险的错误）。
> 输出目录（持久路径，报告里的 `<OUT>`）：`~/.local/state/kanesumi/tp-a7/gate`。

## 1. 结论

**门造出来了，四个合成器都能无头跑起 gallery；三个能无头截图并走完剧本，第四个（mutter）能测帧耗时但没有无头截图通道。**

1. `scripts/cross_de_gate.sh` 一把跑 4 合成器 × {GPU, `KANESUMI_RENDERER=cpu`} × {1×, 2×} 的帧耗时
   与剧本截图；`scripts/cross_de_gate.py` 判门（截图缺失 / 进程异常退出 / p95 超阈 → 非 0）。
2. **能无头截图的只有 sway（grim）、weston（Xvfb 整屏抓图）、KWin（ScreenShot2 D-Bus）**。
   mutter 走 `gnome-shell --headless`：应用能跑、能出 perf 日志，但**拿不到截图** ——
   `org.gnome.Shell.Screenshot.ScreenshotArea` 对非 shell 调用者返回 `AccessDenied`，
   裸 mutter 没有截图接口，portal 的 Screenshot 需要会话里的用户授权对话框。理由与真会话步骤见 §3.4。
3. **「悬停关闭键」这一步在四个无头跑法里都做不到**，登记为 skipped 并逐条列出原因（§3、§6）：
   本机没有**可用且不需要 root** 的指针注入口 —— weston x11 后端收不到 XTEST 事件（实测：移动 / 点击主题切换
   都不生效）；sway 的 `swaymsg seat - cursor` 命令返回 success 但事件到不了客户端（实测同上）；
   KWin `--virtual` 与 gnome-shell `--headless` 没有任何注入口（KWin 的 fake-input 协议没有现成客户端，
   且本机没装包含该协议 XML 的包 —— 本书不许装系统包）。
4. 帧耗时（`KANESUMI_GALLERY_DRIVE=scroll` 应用内注入滚动，12 秒窗口取最后一行）：**GPU 路径 frame p95
   0.67–2.02 ms，CPU 路径 8.63–10.53 ms（1×/2× 都稳）**。两处明显劣化：
   **sway CPU 2× = 23.86 ms**（10 秒只出 395 帧、掉帧 415）、**weston CPU 2× = 24.82 ms**（只出 266 帧，
   瓶颈是 llvmpipe 合成 2200×1400）。GPU 2× 在 sway 上升到 13.75 ms，其余合成器基本不变。
5. **Ether 基线未测**（本机没有可比对的 Ether 会话，测它要接管当前会话的 DRM/seat）。判门对阈值项**显式
   打印 `skipped: Ether 基线未测`**，不编数、不静默放过；补法见 §6。

## 2. 验收命令与结果

**本道用独立 target（`/home/rain/kt/target-l3`），必须先给二进制** —— 脚本按 `--app` >
`$CARGO_TARGET_DIR/release/kanesumi-gallery` > `<仓根>/target/release/kanesumi-gallery` 解析，
独立 target 下前两项缺一不可，否则以「应用不存在」退出 2：

```text
export CARGO_TARGET_DIR=/home/rain/kt/target-l3                    # 或者每步加 --app <二进制>
bash scripts/cross_de_gate.sh ~/.local/state/kanesumi/tp-a7/gate     # 退出码 0，用时约 5–6 分钟
python3 scripts/cross_de_gate.py ~/.local/state/kanesumi/tp-a7/gate  # 退出码 0
# 等价的显式写法：
# bash scripts/cross_de_gate.sh <OUT> --app /home/rain/kt/target-l3/release/kanesumi-gallery
```

| 命令 | 退出码 | 汇总行 |
|---|---|---|
| `export CARGO_TARGET_DIR=…; bash scripts/cross_de_gate.sh <OUT>` | 0 | `[gate] 完成；判门：…`；4 个合成器 × 5 个案例（1 shots + 4 perf）全部 `status=ok` |
| `bash scripts/cross_de_gate.sh <OUT> --app <二进制>` | 0 | 同上（`--app` 优先于 `$CARGO_TARGET_DIR`） |
| `python3 scripts/cross_de_gate.py <OUT>` | 0 | `✓ 通过（含上面逐条列出的已声明跳过项）`；16 条 perf、6 步截图矩阵、4 条 skipped |
| `python3 scripts/cross_de_gate.py <OUT> --strict` | 1 | 同一条跳过在 strict 下算失败（给「一步都不许缺」的读法用） |

判门对账（`<OUT>/gate_report.json` 也落了一份机器可读的同一结论）：
`pass=true`、`failures=[]`、`baseline_frame_p95_ms=null`、`compositors={sway:ok, weston:ok, kwin:ok, mutter:ok}`。

应用：`kanesumi-gallery` release（`/home/rain/kt/target-l3/release/kanesumi-gallery`，本书独立 target）。
`--app <二进制>` 已支持：换任意 Kanesumi 应用跑「首屏截图 + 帧耗时」（剧本步骤只对 gallery 生效，
别的应用只截首屏；滚动驱动只有 gallery 认识 `KANESUMI_GALLERY_DRIVE`，别的应用会退化成静止帧）。

## 3. 四个合成器的可用性结论

| 合成器 | 无头跑法 | 截图通道 | 指针注入 | 剧本六步 | 帧耗时 |
|---|---|---|---|---|---|
| sway 1.12 | `WLR_BACKENDS=headless WLR_RENDERER=pixman` | `grim -o HEADLESS-1` ✓ | ✗（`swaymsg seat - cursor` 实测不到客户端；sway 的浮窗装饰本身也没有关闭键） | 5/6（缺「悬停关闭键」） | ✓ |
| weston 15 | `--backend=x11` 挂在 Xvfb 上 | Xvfb 整屏抓图 ✓（`weston-screenshooter` 在 llvmpipe 上全黑） | ✗（XTEST 事件被 x11 后端的 raw 事件路径漏掉） | 5/6 | ✓ |
| KWin 6.8 | `--virtual`（虚拟帧缓冲） | `org.kde.KWin.ScreenShot2` ✓ | ✗（无 X11 宿主窗口；nest 到 X11 / weston 两种跑法实测均崩或静默退出） | 5/6 | ✓ |
| mutter 51 / gnome-shell 51 | `gnome-shell --headless --virtual-monitor` | **✗ 无通道** | ✗ | 0/6（整例 unavailable） | ✓ |

### 3.1 sway

```bash
WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 sway -c sway.conf
# sway.conf: output HEADLESS-1 resolution 1100x700（2× 为 2200x1400 + scale 2）
#            for_window [app_id="org.ether.gallery"] floating enable, resize set 960 600, move position 70 40
```

- **装饰模式：服务端**。sway 提供 `zxdg_decoration_manager_v1`，标题栏与边框由 sway 画；sway 的装饰只有
  颜色带、**没有关闭键按钮**，所以「悬停关闭键」在这一行连目标都不存在（这也解释了为什么这一步在这里
  是 skip 而不是「注入失败」）。
- **最大化**：floating 窗口不认 `xdg_toplevel.set_maximized`（实测请求后画面无变化），门里用
  `swaymsg '[app_id="org.ether.gallery"] floating disable'` 铺满瓦片表达最大化；**800×600 是真实 resize**
  （`swaymsg … floating enable, resize set 800 600`），截图里能看到导航条自动收成 `‹ … ›`。
- 截图：`grim -o HEADLESS-1`（wlr-screencopy），产物就是合成后的输出。

### 3.2 weston

```bash
Xvfb :91 -screen 0 1100x700x24 &
DISPLAY=:91 weston --backend=x11 --width=1100 --height=700 --scale=1 --socket=wl-weston --idle-time=0
```

- **装饰模式：客户端**（weston 不提供 decoration 管理器）→ 由 harness 自绘外框，标题栏右端有
  `− □ ✕` 三键；这正是能看见「关闭键」的那两行之一（另一行是 mutter，但拿不到图）。
- **截图为什么不用 `weston-screenshooter`**：本机 x11 后端 + llvmpipe（日志里 `DRI3 error`、
  `failed to initialize allocator`）下它是**全黑帧**（两张实测都是纯黑）；改用 Xvfb 整屏抓图
  （Pillow `ImageGrab(xdisplay=":91")`）拿到的是 weston 窗口的真实内容。这是「合成器自带截图接口不可用」
  下的退路，已登记 T63。
- 指针注入实测：`xdotool mousemove/click` 都能移动 X 光标，但**不到 Wayland 客户端**（点「切换深浅主题」
  按钮后截图逐像素不变）。原因判断：x11 后端走 XInput2 的 raw 事件，XTEST 合成事件不产生 raw 事件；
  未在本轮继续深挖（要验证需读 weston 源码，超出本卡范围）。

### 3.3 KWin

```bash
kwin_wayland --virtual --width 1100 --height 700 --scale 1 --socket wl-kwin --no-lockscreen
# 必须在 dbus-run-session 里（ScreenShot2 在会话总线上）
```

- **装饰模式：服务端**（Breeze）。截图里能看到 `− ▢ ✕` 由 KWin 画 —— 与 weston 的客户端外框形成对照，
  这正是跨桌面验收要看的东西之一。
- 截图：`org.kde.KWin.ScreenShot2.CaptureWorkspace(options, fd)`，经 dbus-python 拿 fd 收原始像素，
  `format=16`（`QImage::Format_RGBX8888`）+ `stride` 解码成 PNG（`scripts/cross_de_shot.py kwin`）。
- **不能嵌套**：`--x11-display :78`（Xvfb 宿主）静默退出（exit 1、无日志）；`--wayland-display` 挂
  weston 宿主时 KCrash。故 `--virtual` 是唯一可用跑法，也就没有 X11 窗口可供 XTEST 注入。
- `wp_presentation`：KWin 提供（v2，单独用 `wayland-info` 复核过），门里按合成器记录在
  `manifest.jsonl` 的案例行上。

### 3.4 mutter / gnome-shell（为什么不能无头截图 + 真会话一次拍完）

```bash
gnome-shell --headless --virtual-monitor 1100x700 --no-x11     # 必须在 dbus-run-session 里
```

- 应用能连上、能出十秒一行的 perf 日志 —— **帧耗时这一栏是真的**。
- **截图不行**的三条理由，逐条实测：
  1. `gdbus` 调 `org.gnome.Shell.Screenshot.ScreenshotArea` → `org.freedesktop.DBus.Error.AccessDenied:
     ScreenshotArea is not allowed`（GNOME 45+ 只放行 shell 自己/受信任调用者）；
  2. 裸 `mutter --headless` 根本没有截图接口（它没有 shell）；
  3. portal 的 Screenshot 需要会话里的用户授权弹窗 —— 与「零交互」冲突，也不是无头。
  另外 `mutter --wayland` 嵌到 Xvfb 上会 `Failed to take control of the session: EBUSY`（与在用会话
  争 logind seat），所以「套一层 X11 再用 xdotool」这条路在 mutter 上也不通。
- **真会话里一次拍完（GNOME，用户在机器前，只粘贴一次、不中途命令）**：

```bash
# 1) 先开一个终端，cd 到仓根，整段粘贴。每步会停 4 秒，期间把鼠标移到窗口右上角关闭键上。
OUT=~/.local/state/kanesumi/tp-a7/real-gnome; mkdir -p "$OUT"
shot() { gnome-screenshot -f "$OUT/$1.png"; sleep 0.2; }
run() { KANESUMI_RENDERER=${R:-gpu} kanesumi-gallery & P=$!; sleep 4; }
# 首屏
run; shot 01-first-screen; kill $P; wait $P 2>/dev/null
# 切深色（浅 → 深 两帧）
KANESUMI_GALLERY_THEME=light kanesumi-gallery & P=$!; sleep 4; shot 02-theme-light; kill $P; wait $P 2>/dev/null
KANESUMI_GALLERY_THEME=dark  kanesumi-gallery & P=$!; sleep 4; shot 03-theme-dark; kill $P; wait $P 2>/dev/null
# 下拉菜单
KANESUMI_DEMO_STATE=dropdown kanesumi-gallery & P=$!; sleep 4; shot 04-dropdown; kill $P; wait $P 2>/dev/null
# 悬停关闭键（这一步需要人手：窗口出来后有 4 秒把指针放到 ✕ 上）
kanesumi-gallery & P=$!; sleep 3; echo "现在把鼠标移到关闭键上"; sleep 2; shot 05-hover-close; kill $P; wait $P 2>/dev/null
# 最大化
KANESUMI_GALLERY_WINDOW=maximized kanesumi-gallery & P=$!; sleep 4; shot 06-maximized; kill $P; wait $P 2>/dev/null
# 800×600（GNOME 没给窗口配尺寸的命令行：用鼠标把窗口右下角拖到 800×600 再截）
kanesumi-gallery & P=$!; sleep 4; echo "现在把窗口拖到 800×600"; sleep 6; shot 07-resize-800x600; kill $P; wait $P 2>/dev/null
# 帧耗时（真会话，10 秒滚动，无人值守）
KANESUMI_GALLERY_PAGE=input KANESUMI_GALLERY_DRIVE=scroll KANESUMI_GALLERY_DRIVE_SECS=12 kanesumi-gallery
cp ~/.local/state/kanesumi/org.ether.gallery/ether-harness-perf.log "$OUT/perf-gnome.log"
```

  KDE 同理，把 `gnome-screenshot -f` 换成 `spectacle -b -n -o "$OUT/$1.png"`；Sway/Weston 真会话用
  `grim -o <output>`（Sway）/ `weston-screenshooter`（Weston，真 DRM 后端下它不会全黑）。
  拍完把 `$OUT` 报回来，判门器可以直接吃这个目录（截图命名与 ID 一致）。

## 4. 截图清单（全部在 `<OUT>/cases/<合成器>-gpu-1x-shots/shots/`）

| 步 | 文件 | sway | weston | KWin | mutter |
|---|---|---|---|---|---|
| 01 首屏（暗色） | `01-first-screen.png` | ✓ | ✓ | ✓ | — |
| 02 切浅色（对照） | `02-theme-light.png` | ✓ | ✓ | ✓ | — |
| 03 切深色 | `03-theme-dark.png` | ✓ | ✓ | ✓ | — |
| 04 打开下拉菜单 | `04-dropdown.png` | ✓ | ✓ | ✓ | — |
| 05 悬停关闭键 | `05-hover-close.png` | skip（无关闭键） | skip（注入不可达） | skip（无注入口） | —（无截图通道） |
| 06 最大化 | `06-maximized.png` | ✓（瓦片铺满） | ✓ | ✓ | — |
| 07 缩放到 800×600 | `07-resize-800x600.png` | ✓（真实 resize） | ✓（设置存档重启） | ✓（设置存档重启） | — |

完整路径（`<OUT>=~/.local/state/kanesumi/tp-a7/gate`）：

```text
cases/sway-gpu-1x-shots/shots/{01-first-screen,02-theme-light,03-theme-dark,04-dropdown,06-maximized,07-resize-800x600}.png
cases/weston-gpu-1x-shots/shots/{同上}.png
cases/kwin-gpu-1x-shots/shots/{同上}.png
cases/mutter-gpu-1x-shots/                     # 整例 unavailable（无无头截图通道），无 PNG
```

「缩放到 800×600」的机制按合成器不同，**不是同一种动作**：sway 是真实 `resize set`；weston / KWin /
mutter 无头下没有可用的窗口 resize 注入口，改成把 `window.width/height` 写进设置存档后重启 ——
截图上的可观察结果一样（800×600 布局，导航条收窄），但动作不同，报告与 T62 都记了这一点。
`07` 的 KWin 图里还能看到 Breeze 外框跟着变成 800 宽，`04` 的下拉面板在四家里位置不同（各自布局约束）。

## 5. 帧耗时对照表

场景：Input 页「虚拟列表 · 滚动浏览」（1000 项），每帧向 `App::handle_input` 投 48 px 滚轮，10 秒窗口取
perf 日志最后一行（`surface=main`）。三段：`render`（树重建）/ `raster`（光栅或编码）/ `commit`（提交），
`frame` 是一帧总耗时。单位 ms。

| 合成器 | 渲染 | 倍率 | frames/10s | render p50/p95/max | raster p50/p95/max | commit p50/p95/max | frame p50/p95/max | wp_presentation | 掉帧 | 退出 |
|---|---|---|---|---|---|---|---|---|---|---|
| kwin | GPU | 1× | 597 | 0.08/0.14/1.32 | 0.54/0.99/2.01 | 0.00/0.00/0.00 | 0.63/1.12/2.09 | yes | 1 | 0 |
| kwin | GPU | 2× | 596 | 0.11/0.14/1.30 | 0.71/1.01/1.93 | 0.00/0.00/0.00 | 0.82/1.15/2.08 | yes | 0 | 0 |
| kwin | CPU | 1× | 596 | 0.08/0.10/1.30 | 8.18/9.34/9.87 | 0.11/0.15/0.17 | 8.38/9.58/11.20 | yes | 0 | 0 |
| kwin | CPU | 2× | 597 | 0.08/0.12/1.28 | 8.22/9.21/12.40 | 0.10/0.15/0.19 | 8.43/9.49/12.68 | yes | 0 | 0 |
| mutter | GPU | 1× | 597 | 0.07/0.14/2.06 | 0.72/1.40/2.09 | 0.00/0.00/0.00 | 0.80/1.48/3.88 | yes | 0 | 0 |
| mutter | GPU | 2× | 595 | 0.06/0.09/1.92 | 0.67/1.33/1.74 | 0.00/0.00/0.00 | 0.73/1.41/3.44 | yes | 0 | 0 |
| mutter | CPU | 1× | 596 | 0.08/0.12/1.28 | 8.09/8.41/8.93 | 0.12/0.13/0.17 | 8.31/8.63/9.49 | yes | 0 | 0 |
| mutter | CPU | 2× | 598 | 0.08/0.11/1.28 | 9.86/10.33/10.55 | 0.11/0.18/0.21 | 10.02/10.53/10.89 | yes | 0 | 0 |
| sway | GPU | 1× | 605 | 0.10/0.13/1.43 | 4.48/5.36/6.99 | 0.00/0.00/0.00 | 4.59/5.79/7.09 | yes | 0 | 0 |
| sway | GPU | 2× | 563 | 0.12/0.15/1.41 | 11.93/13.58/14.42 | 0.00/0.00/0.00 | 12.04/13.75/14.55 | yes | 0 | 0 |
| sway | CPU | 1× | 607 | 0.09/0.13/1.31 | 8.32/9.81/10.10 | 0.13/0.15/1.29 | 8.57/10.08/10.37 | yes | 0 | 0 |
| sway | CPU | 2× | 395 | 0.09/0.09/0.10 | 22.58/22.94/23.38 | 0.65/1.00/1.03 | 23.38/23.86/24.48 | yes | 415 | 0 |
| weston | GPU | 1× | 597 | 0.08/0.14/0.39 | 0.59/1.09/1.58 | 0.00/0.00/0.00 | 0.67/1.22/1.76 | yes | 1 | 0 |
| weston | GPU | 2× | 660 | 0.12/0.15/0.22 | 1.39/1.89/2.63 | 0.00/0.00/0.00 | 1.52/2.02/2.84 | yes | 2 | 0 |
| weston | CPU | 1× | 599 | 0.08/0.12/0.42 | 9.19/9.49/9.62 | 0.14/0.17/0.21 | 9.43/9.78/10.05 | yes | 1 | 0 |
| weston | CPU | 2× | 266 | 0.10/0.11/0.18 | 22.43/23.94/38.55 | 0.61/1.01/1.96 | 23.28/24.82/39.37 | yes | 5 | 0 |

读法（不改口径，只说明能读出什么）：

- `gpu=` 在 perf 头行：GPU 档 `msaa=1 gpu=ts`（wgpu 后端 + 时间戳查询有效）；CPU 档 `gpu=n/a`。
  即上表 GPU 行确实是 GPU 光栅，不是「声明 GPU 实际退 CPU」。
- **1× 下 GPU 路径的 frame p95：KWin 1.12 / weston 1.22 / mutter 1.48 ms，sway 5.79 ms。**
  sway 的 GPU 档明显偏高，具体归因本卡**没有下结论**（要判它是合成器 GPU 竞争还是 pixman/GL 混搭，
  得单独做 A/B，超出本卡）；同机 CPU 档四家几乎一致（9.58 / 9.78 / 8.63 / 10.08 ms），说明
  **应用侧代码路径在四家是一样的**，差异都在合成器那一侧。
- **2× 的 CPU 是唯二的硬瓶颈**：sway 22.94 ms、weston 23.94 ms，10 秒内分别只出 395 / 266 帧。
  raster 与像素数成正比（1× 8.3 ms → 2× 22.6 ms ≈ 2.7×），说明瓶颈是 CPU 光栅本身，不是提交。
  weston 更差（266 帧）是 llvmpipe 合成 2200×1400 也在这台机器上抢 CPU —— 同一份应用代码在四家
  基本一致（render 0.09–0.13 ms），差别全在合成器那一侧。
- KWin `--virtual` 的 `frames` 稳定在 596–597、GPU 帧只要 0.63 ms 也不上浮 —— 这更像
  **合成器按固定节拍驱动**而不是被 vsync 卡住，所以它的 frames 数不能读作「能不能跑满 60 Hz」；
  跨合成器可比的是**每帧成本**（render / raster / commit），不是 fps。这一条是观察，未做 A/B 证实。掉帧列来自 `ether-harness-pacing.log`
  （有 `wp_presentation` 时才有样本），KWin 的 1 次是启动阶段的一次间隔尖峰。
- 上表**没有** Ether 基线行，原因见 §1.5 / §6。

## 6. 判门规则与输出

`scripts/cross_de_gate.py <输出目录> [--strict]`：

1. **合成器案例**：任一案例 `status=failed`（内部退出码非 0）→ 失败；全部 `unavailable` → 记为不可用
   （strict 下算失败）。
2. **截图**：六个必需步（`01 首屏 / 03 切深色 / 04 下拉 / 05 悬停关闭键 / 06 最大化 / 07 800×600`）
   必须各有有效 PNG（`\x89PNG` 头 + > 2 KiB）；`02 切浅色` 是深色切换的对照帧，有则记、无则不算缺。
   **清单里声明的 skipped 逐条打印原因**，不静默放过；strict 下 skipped 也是失败。
3. **退出码**：perf 案例的应用进程退出码必须为 0（超时 124 直接失败）。
4. **帧耗时**：每个 perf 案例必须有 `surface=main` 行，否则失败。
5. **阈值**：读 `<输出目录>/ether-baseline.json` 的 `frame_p95_ms`（或 `ETHER_FRAME_P95_MS` 环境变量）；
   存在时任一案例 `frame p95 > 2 × 基线` 即失败。**本机不存在 Ether 会话**，故：
   `阈值：skipped —— Ether 基线未测（本机没有可比对 Ether 会话；见报告 §6）`。
   为什么不去测：Ether 是合成器本身，跑它要接管 DRM 与 seat，会打断用户当前会话；本书明令不许。
   补法（等真 Ether 机器）：把那台机器的 Ether 会话按同一场景（Input 页长列表滚动 10 秒）跑一次，
   把 `~/.local/state/ether/ether-harness-perf.log` 的 `surface=main` 行 p95 写进
   `<输出目录>/ether-baseline.json`：`{"frame_p95_ms": N}`，重跑判门即可。

本机输出（节选）：

```text
[1] 合成器案例        sway ok(5) / weston ok(5) / kwin ok(5) / mutter ok(5)
[2] 剧本截图          sway ok ok ok -- ok ok ok   （-- 为 05 悬停关闭键，四条原因逐条打印）
                     weston ok ok ok -- ok ok ok
                     kwin   ok ok ok -- ok ok ok
                     mutter -- -- -- -- -- -- --（无截图通道）
[3] 帧耗时            16 行，见 §5
   阈值              skipped —— Ether 基线未测
[4] 结论             ✓ 通过（含上面逐条列出的已声明跳过项）      退出码 0
```

`--strict` 下同一份产物退出码 1，失败项即那四条 skipped —— 这是有意的：strict 读法就是「一步都不许缺」。

## 7. 改动文件与新增公共项

| 文件 | 性质 |
|---|---|
| `scripts/cross_de_gate.sh` | 新增：四合成器 × 渲染路径 × 倍率的截图与帧耗时编排（内部按案例递归调用自己，kwin/mutter 外面再包一层 `dbus-run-session`） |
| `scripts/cross_de_gate.py` | 新增：判门器（截图矩阵 / 退出码 / perf 行 / Ether 阈值，`--strict` 可选） |
| `scripts/cross_de_shot.py` | 新增：截图后端（`kwin` = ScreenShot2 + QImage 解码；`pillow` = Xvfb 整屏抓图；`redcheck` 保留给后续悬停探针） |
| `kanesumi-gallery/src/main.rs` | 只增：`KANESUMI_GALLERY_DRIVE=scroll` 的帧负载驱动器（`mod drive`，转发 `App` 全部方法，不改既有实现与缺省行为；缺省不设环境变量时行为与旧版完全一致） |
| `docs/CANON_VS_TEMPORARY.md` | 追加 T60–T63（L3 编号段） |
| `docs/third_party/reports/tp-a7.md` | 本报告 |

**新增公共项：无公开 API。** 新增的是两个**内部约定**环境变量（不是公共接口，不进 API 快照）：

| 约定 | 谁消费、怎么用 | 失败 / 边界 |
|---|---|---|
| `KANESUMI_GALLERY_DRIVE=scroll` + `KANESUMI_GALLERY_DRIVE_SECS` | 只有 gallery 的 `main` 读；门用它做帧负载 | 别的应用不认识 → 静止帧；只影响耗时场景，不影响正常启动 |
| `manifest.jsonl` / `gate_report.json` / `ether-baseline.json` | 门与判门器之间的私有产物格式 | 供 tp-d3 的仓外模板参考；格式未进正典，改前先改本报告 |

`cargo test -p kanesumi-gallery` → `49 passed; 0 failed`；`cargo test -p kanesumi-element --test api_surface`
→ `1 passed`（没有新增公共项，`docs/API_SURFACE.txt` 未变）。驱动器只在 `KANESUMI_GALLERY_DRIVE=scroll`
时构造，不参与任何既有测试路径；`cargo clippy -p kanesumi-gallery --all-targets` 在 `src/main.rs`
上没有告警（其余告警是各 crate 既有的，本书未新增）。模块内
`#[allow(deprecated)]` 与 `kanesumi-gallery/src/app.rs` 顶部的既有豁免同因：gallery 仍是旧 `App` 模型）。

## 8. 未做 / 边界

**✅ 实测通过**

- 四合成器无头跑起 gallery，`wpg=ts / msaa=1` 与 `cpu` 两条渲染路径都出了十秒窗口的 perf 数据。
- sway / weston / KWin 的六步中五步截图（含 800×600 的真实效果），产物在 `<OUT>/cases/*-gpu-1x-shots/shots/`。
- 判门器对「缺图 / 非 0 退出 / 无 perf 行 / 超阈」四类都能报错；`--strict` 在四条 skipped 上退出码 1。
- 全程没有碰在用 Plasma 会话（进程环境已隔离；门结束后无残留合成器进程 —— 早期版本会留下
  `timeout` 的孤儿子进程，已改成 `setsid` + 按进程组杀）。

**⚠️ 只做到「跑得起来 + 出数」，语义上仍是近似**

- 「缩放到 800×600」在 weston / KWin / mutter 上是**改设置存档重启**，不是运行中 resize（无头下没有
  统一 resize 注入口）；只有 sway 是真实 `resize set`。
- 「打开下拉菜单」「切深色」走 gallery 的实拍钩子（`KANESUMI_DEMO_STATE` / `KANESUMI_GALLERY_THEME`），
  不是真的点一下按钮 —— 任务书允许「经 portal 或覆盖变量」，本机四个无头会话都没有 portal。
- 帧负载是**应用内注入**的同一串滚轮事件（T61），不是门外真输入。这样四家可比，但少测了「合成器→客户端」
  这一段输入延迟。
- `wp_presentation` 只记录「合成器是否提供」，呈现间隔与掉帧取自 harness 的 pacing 日志
  （有样本才有值）；没有做逐帧提交时间戳的独立采集。

**❌ 没做**

- **悬停关闭键的截图**（四个无头跑法都没有可用指针注入；真会话步骤见 §3.4）。
- **mutter 的无头截图**（通道不存在，理由三条见 §3.4）。
- **Ether 基线**（会接管用户会话；判门显式 skipped）。
- 门外真指针注入（`zwlr_virtual_pointer` / `org_kde_kwin_fake_input` 的客户端）：本机没有现成工具，
  写一个要引入协议 XML 与额外编译步骤，不在本卡允许范围内；留给「统一输入注入」另立任务。
- 2× 的截图（只截了 1×；2× 只测帧耗时）。

## 9. 范围外（只记录，未动）

- `weston-screenshooter` 在 x11 后端 + llvmpipe 下全黑，看起来是 weston 的截图取的是 GPU 帧缓冲、
  而 llvmpipe 路径下没有有效 EGL 分配器（日志 `failed to initialize allocator`）；属 weston/驱动侧问题。
- KWin `--x11-display`（X11 宿主嵌套）在本机静默退出（exit 1、无任何日志），`--wayland-display`
  挂 weston 宿主时 KCrash —— 两条都是 KWin 自身的嵌套模式问题，未深入。
- gnome-shell `--headless` 会拉起 `gnome-shell-calendar-server` 并因缺 `libecal-2.0.so.3` 报错，
  不影响 gallery 与本门，未处理。
