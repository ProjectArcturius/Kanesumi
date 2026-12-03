# tp-a2d：CSD 主表面整窗化（2026-12-03）

> 分支 `tp/a2d`，基于 `main` `bd3bb51`（已含 tp-a9）。任务书
> `docs/third_party/tasks/tp-a2d-csd-whole-window.md`。依据：`THIRD_PARTY_PLAN.md` §〇-2 第 7 条、
> `reports/tp-a2c.md` §3.2–3.3。
> 机器 Arch Linux x86_64（rustc 1.95.0 / sway 1.12 / KWin 6.8 / gnome-shell 51 / weston）。
> 独立检出 `/home/rain/kt/l1b`，独立 target `/home/rain/kt/target-l1b`。
> **本机在用的 Plasma 会话全程未碰**：所有合成器与应用都 `env -i`，各自 `HOME` / `XDG_RUNTIME_DIR` /
> `WAYLAND_DISPLAY`；KWin / gnome-shell 另起**私有 dbus-daemon**（不连在用的会话总线）。
> 产物在 `~/.local/state/kanesumi/tp-a2d/`。

## 1. 结论

主表面现在是整窗：缓冲尺寸 = configure 尺寸，`set_window_geometry(0, 0, W, H)`，外框与内容画在
同一块缓冲里，内容区按外框内缩（`ChromeInsets`），坐标换算只在 `client_chrome` / `platform/chrome.rs`
定义一次。sway 上贴上沿的浮动窗口、铺满瓦片与全屏，以及 KWin（客户端装饰）上的最大化与全屏，
标题栏都完整可见；右下角缩放 960×600 → 1020×640，全程 **28 次 configure**（与 tp-a2c 相同，无自缩）。
SSD 路径内缩为 0，内容尺寸仍是 956×571（与 tp-a2c §5.3 一致）。IME 光标矩形实测带上 +1/+28
（SSD 对照组 121,184 → CSD 122,212）。

## 2. 验收命令与结果

（`CARGO_TARGET_DIR=/home/rain/kt/target-l1b`；`--app` 显式给本次构建的 release gallery）

| 命令（原样） | 退出码 | 汇总行 |
|---|---|---|
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 0 | `294 passed; 0 failed; 1 ignored`（ignored 是既有 `chrome_snapshots`） |
| `cargo test -p kanesumi-a11y` | 0 | `1 passed`（src 单测，新增偏移用例）+ `8 passed`（`tests/tree_mapping.rs`） |
| `cargo clippy -p kanesumi-harness --all-targets` | 0 | 64 行 `warning`（与 tp-a2c 同一批既有告警）；**改动文件与改动行零告警** |
| `bash scripts/field/run_all.sh ~/.local/state/kanesumi/tp-a2d/gate --only a2-sway --app /home/rain/kt/target-l1b/release/kanesumi-gallery` | 1 | 3 项：`a2-drag` ❌、`a2-resize` ❌、`a2-resize-after-drag` ⚠️（原因见 §5.1，**全部是脚本按下点**） |
| `bash scripts/cross_de_gate.sh ~/.local/state/kanesumi/tp-a2d/a7-kwin --only kwin --renderers cpu --scales 1 --no-perf --app …/kanesumi-gallery` | 0 | kwin 1 案例 ok；6 步截图 ok，`05-hover-close` 按既有理由 skipped |
| `python3 scripts/cross_de_gate.py ~/.local/state/kanesumi/tp-a2d/a7-kwin` | 0 | `✓ 通过（含上面逐条列出的已声明跳过项）` |
| `bash scripts/cross_de_gate.sh ~/.local/state/kanesumi/tp-a2d/a7-mutter --only mutter --renderers cpu --scales 1 --no-perf --app …/kanesumi-gallery` | 0 | mutter `unavailable`（gnome-shell 无头无截图通道，tp-a7 §3.4 已登记） |
| `python3 scripts/cross_de_gate.py ~/.local/state/kanesumi/tp-a2d/a7-mutter` | 0 | `✓ 通过`；mutter 七个截图步骤全部 `skipped`（同上） |

单测（`platform::chrome::tests` / `platform::csd::tests` / `client_chrome::tests`）：

- `window_and_content_round_trip_through_insets`：整窗 → 内容 → 整窗往返不漂移，几何原点恒 (0,0)。
- `zero_insets_are_identity`：SSD 内缩 0 时内容 = 主表面（逐像素不变）。
- `maximized_keeps_titlebar_but_drops_border_and_resize_band` / `fullscreen_drops_all_chrome_and_insets`：
  最大化只去边线与缩放带、保留 28 pt 标题栏；全屏外框全去、内容 = 整窗。
- `ime_caret_and_popup_anchor_carry_the_inset`：IME 光标矩形与 xdg_popup 锚点各加内缩量，且往返一致。
- `insets_round_trip_between_window_and_content`、`hit_maps_parts_in_window_space`、`narrow_window_drops_buttons_that_do_not_fit` 等
  按新坐标系重写（原断言锁的是「标题栏在负 y」的旧结构）。
- `kanesumi-a11y::tests::offset_shifts_every_bound_by_the_content_origin`：无障碍 bounds 整体平移。

`docs/API_SURFACE.txt` 重新生成，diff 只有两行（a11y 新增）：

```text
> pub fn update_for_tree_offset(tree: &ElementTree, origin: kanesumi_core::Point) -> TreeUpdate {
> pub fn update_with_offset(
```

`cargo test -p kanesumi-element --test api_surface` → 1 passed。

## 3. 改动

| 文件 | 改动 |
|---|---|
| `kanesumi-harness/src/client_chrome.rs` | 外框模型改为主表面空间：`ClientChrome` 持整窗尺寸，`layout()` 给出 `content` / 整窗 `geometry`，新增 `ChromeInsets`（唯一的坐标换算）与 `hit` 的框内缩放带 |
| `kanesumi-harness/src/platform/chrome.rs` | `content_size_from_window` / `window_size_from_content` / `window_geometry`（整窗）替换 a2c 的 configure↔内容语义；补 6 条单测 |
| `kanesumi-harness/src/platform/csd.rs` | 删掉四块子表面、viewporter 分数倍率分支、strip 命中与 `render_chrome`；`sync_chrome` 只设整窗尺寸 / 内容尺寸 / 几何 |
| `kanesumi-harness/src/platform.rs` | 内容坐标 ↔ 主表面坐标的 4 个助手；渲染前平移场景、同一缓冲上画外框；指针 / 滚轮 / 光标 / 悬停按外框优先；IME 光标矩形、DnD 落点、尺寸约束加内缩；渲染器按整窗尺寸 |
| `kanesumi-harness/src/platform/popups.rs` | 挂在主表面上的 xdg_popup 锚点加内缩 |
| `kanesumi-harness/src/platform/layers.rs` | 主表面图层的子表面位置 / 滚动器视口 / realized 坐标加内缩，配置变化后重放 |
| `kanesumi-harness/src/app.rs` | `App::set_content_origin`（默认空实现） |
| `kanesumi-harness/src/tree_host.rs` | 记下内缩，无障碍快照发布时补偏移 |
| `kanesumi-a11y/src/lib.rs` | `update_for_tree_offset` / `update_with_offset` + 偏移单测 |
| `docs/API_SURFACE.txt` | 重新生成（上面两行） |

**新增公共项清单**：`kanesumi_a11y::update_for_tree_offset`、`kanesumi_a11y::update_with_offset`。
`App::set_content_origin` 是带默认实现的 trait 方法，扫描器未收进快照（`App` 的其它方法同样不在）。

## 4. 三项封套与 configure 次数（sway 1×）

`swaymsg -t get_tree`（gallery 节点）：

| 状态 | `rect` | `window_rect` | `geometry` |
|---|---|---|---|
| 初始 960×600 浮动 | 960×600 | 960×600 | 960×600 |
| 标题栏拖动后（70,40 → 190,120） | 960×600 | 960×600 | 960×600 |
| 右下角缩放后 | **1020×640** | **1020×640** | 960×600（见下） |
| 全屏 | 1100×700 | 1100×700 | 960×600（见下） |
| SSD（`KANESUMI_CSD=off`） | 960×573 | 956×571 | 960×600 |

- **`geometry` 是 sway 的陈旧读数**：`WAYLAND_DEBUG` 里每次 configure 后都发了
  `set_window_geometry(0,0,W,H)`（缩放后 1020×640、全屏 1100×700），`rect` / `window_rect` 同步；
  但 `get_tree` 的 `geometry` 停在初次映射的 960×600。实测**不影响命中**：在「新长出来的」
  x>960 区域（缩放到 1020 后）点「切换深浅主题」按钮，整屏 84.7% 像素翻转（主题切换生效），
  说明 sway 的窗口盒与输入都按主表面尺寸。tp-a2c 读到的 geometry=1020×640 可能是抓取时机不同，
  本报告以协议帧为准。
- **configure 次数**：右下角一次 +60/+40 拖动（sway 1×）共 28 次（与 tp-a2c 的 28 相同，无自缩）；
  标题栏移动全程 0 次新增（事前 2、事后 2）。1.5× 同一次拖拽 20 次（步进合并较多）。

1.5× 缩放的数字（`manual-15x`）：默认 12 步注入得 960×600 → 1014×636；把注入步数加到 30 / 60
后为 1018×638、再 +59/+39 —— 差额是注入取样（合成器每帧只处理一次 resize 步进），不是产品语义。

## 5. 实测与看图

### 5.0 调度者修正按下点后的复跑（2026-12-03，`main` `c31a4ad`）

a2-drag 起点由「窗口顶 −14」改为「顶 +14」，a2-resize 由框外 `(右+2, 下+2)` 改为框内
`(右−3, 下−3)`，组合段硬编码点同步。用 `main` 构建的 release gallery 复跑：

```text
a2-drag [sway] ok —— (70,40) → (190,120)
a2-resize [sway] ok —— 960x600 → 1020x640
a2-resize-after-drag [sway] ok —— 1020x640
```

产物 `~/.local/state/kanesumi/tp-a2d/gate-fixed`。**3/3 通过**，证明此前失败是脚本坐标而非产品行为。

### 5.1 原 a2-sway 门 ❌/⚠️ 的量测原因

字段脚本的按下点还按 tp-a2c 的「外框在主表面之外」写死：

- `a2-drag`：按 `(gx+150, gy−14)`（窗口盒**上方** 28 px）。整窗化后标题栏在盒内 `[gy, gy+28)`，
  盒外的主表面收不到事件 → 不动。
- `a2-resize` / 组合段：按 `(rx+rw+2, ry+rh+2)`（盒子外 2 px）。整窗化后热区收进框内 → 不动。

按真实位置手工复核（脚本 `~/.local/state/kanesumi/tp-a2d/check.sh`，不入仓）：

```text
标题栏拖动（按 gy+14）：(70,40) → (190,120)   dx=120 dy=80   ✅
右下角缩放（按 rx+rw−3, ry+rh−3）：960×600 → 1020×640        ✅（28 次 configure）
```

### 5.2 三种窗口状态（亲自看图）

- `manual-1x/shots/03-floating-top.png`：浮动窗口贴屏幕上沿（y=0），标题栏 28 px 完整可见，
  三个按钮与激活线都在。
- `manual-1x/shots/05b-tiled.png`：铺满瓦片（sway 的 floating 不认 xdg maximize，与 a7 门同法），
  瓦片边框下面是完整标题栏。
- `manual-1x/shots/05-fullscreen.png`：全屏无标题栏、内容贴四边。
- `kwin/shots/02-maximized.png`：**KWin 客户端装饰 + 最大化**，标题栏贴在屏幕上沿完整可见，
  最大化按钮显示「还原」图形（状态已生效）。
- `kwin/shots/01-normal.png` / `03-fullscreen.png`：普通 / 全屏对照。
- `manual-15x/shots/03-floating-top.png`：1.5× 同状态，外框与内容都按 1.5 光栅，无漏缝。

### 5.3 弹层与 IME

- 下拉框（`manual-1x/shots/08-dropdown-open.png`）：菜单紧贴「菜单」触发器上方展开（靠底翻转），
  与内容一起被平移，位置正确。
- IME 光标矩形（协议帧，同一相对内容位置）：

  ```text
  CSD 开：zwp_text_input_v3.set_cursor_rectangle(122, 212, 1, 22)
  SSD（KANESUMI_CSD=off 对照组）：set_cursor_rectangle(121, 184, 1, 22)
  → 恰为 +1 / +28（边线 / 标题栏）
  ```

- 真正的 IME 候选窗没跑：sway 广告 `zwp_input_method_manager_v2`，但本仓没有 IME 引擎二进制
  （Ceyboard 在 Ether 仓），无头会话里没有可产生候选窗的引擎。候选窗的落点由上面这条
  `set_cursor_rectangle` 决定，本报告以它作为直接证据。

### 5.4 SSD 对照

`ssd-and-drag/shots/01-ssd.png`：`KANESUMI_CSD=off`，sway 自绘装饰（蓝条），内容 956×571，
布局与 CSD 内容区逐像素同构（仅差 sway 自己的 4 px 边框）。窗口内缩为 0 的路径无变化。

## 6. 四态

- ✅ **实测通过**：主表面整窗（缓冲 = configure、几何 = 整窗）；浮动贴上沿 / 铺满 / 全屏标题栏完整；
  KWin 客户端装饰最大化 / 全屏出图；右下角缩放 960×600 → 1020×640（28 次 configure，无自缩）；
  标题栏拖动 (70,40) → (190,120)；IME 光标矩形 +1/+28（SSD 对照组）；下拉弹层位置；SSD 内容 956×571；
  294 条 lib 单测；a11y 9 条；clippy 改动行零告警；`api_surface` 闸门。
- ⚠️ **只编译或没测**：mutter 只有协议帧与日志证据（最大化 configure 1100×668、全屏 1100×700），
  **没有截图**（gnome-shell 无头无截图通道，tp-a7 §3.4）；`xdg_popup` 挂 toplevel 的锚点只在单测里
  （宿主对 toplevel 不启用 detached popups，画廊下拉是主表面内覆盖层）；合成图层 / 滚动器子表面位置
  只有代码路径与算术（Ether 私有协议，本机无消费方）；`show_window_menu` 坐标只经单测；
  1.25× / 1.75× 未真机重拍。
- ❌ **没做**：IME 候选窗截图（本仓无 IME 引擎）；mutter 截图。
- 🚫 **已知限制（结构性）**：缩放热区只能收在框内（框外热区在 wlroots 上不闭合，tp-a2c §3），
  所以窗口最外圈 8 pt（内容区的左右 / 底部与标题栏顶沿）归缩放，不再交给应用 ——
  `CANON_VS_TEMPORARY` T28 的「画在窗口几何之外」描述已过期，需重新登记（该文件不在本书允许改动内）。

## 7. 范围外发现（不顺手修）

1. **`b2-gallery-to-gtk` ❌ 是既有缺陷**：`wl_data_source#51: error 0: cannot set actions more than once`
   反复出现（19k 行），拖出在 GTK4 目标上收不到 DROP。用 Ether 子模块里的 main 构建
   （`/home/rain/projects/Arcturius/Ether/target/release/kanesumi-gallery`）跑同一案例同样 ❌，
   与本分支无关（疑似 tp-b2b 的 Ask 回写路径对 `wl_data_source.set_actions` 二次调用）。
   `b2-gtk-to-gallery` 仍是 ⚠️（差异 0.0153，状态行文字已看图确认为
   `拖入 text/uri-list [COPY]: file:///tmp/kanesumi-field.txt`，落点正确）。
2. `run_all.sh` 的 `a2-drag` / `a2-resize` 按下点需要改（见 §8）。
3. a7 门的 `launch_app` 不传 `KANESUMI_CSD=client`，所以在 KWin 上跑的是**服务端装饰**
   （`a7-kwin/.../06-maximized.png` 里是 KWin 自己的标题栏）——KWin 的 CSD 案例需要本书 §5.2 里
   那份手工运行（私有 dbus + `KANESUMI_CSD=client`）。

## 8. 需要调度者决定

1. **`scripts/field/run_all.sh` 的 a2 按下点**（L3 独占，本书未改）：
   - `a2-drag`：`inj drag $((gx+150)) $((gy−14)) …` → `$((gy+14))`（标题栏中部回盒内）；
     组合动作段的 `inj drag 220 26 340 106` → `220 54 340 134`。
   - `a2-resize` / 组合段：`$((rx+rw+2)) $((ry+rh+2))` → `$((rx+rw−3)) $((ry+rh−3))`；
     `inj drag 1032 642 1092 682` → `1027 637 1087 677`。
   `textbox_point` 的 `+1 +28` 仍正确，不用改。
2. `docs/CANON_VS_TEMPORARY.md` T28（8 pt 热区「画在窗口几何之外」）需要按 §6 的已知限制重登记。
3. 是否把 a7 门的 `launch_app` 增加 `KANESUMI_CSD` 透传，让 KWin 案例能跑客户端装饰（L3 文件）。

## 9. 截图与日志

- sway 1×：`~/.local/state/kanesumi/tp-a2d/manual-1x/shots/{01-floating,02-after-drag,03-floating-top,04-textbox-focus,05-fullscreen,05b-tiled,06-maximized,07-after-resize,08-dropdown-open}.png`
- sway 1.5×：`~/.local/state/kanesumi/tp-a2d/manual-15x/shots/`（同名）
- KWin CSD：`~/.local/state/kanesumi/tp-a2d/kwin/shots/{01-normal,02-maximized,03-fullscreen}.png`
- a7 门 kwin：`~/.local/state/kanesumi/tp-a2d/a7-kwin/cases/kwin-gpu-1x-shots/shots/{01-first-screen,02-theme-light,03-theme-dark,04-dropdown,06-maximized,07-resize-800x600}.png`
- SSD 对照：`~/.local/state/kanesumi/tp-a2d/ssd-and-drag/shots/01-ssd.png`
- 协议帧与诊断：`manual-1x/protocol.txt`、`manual-1x/app{1..4}.log`、`mutter-probe/app-*.log`、
  `gate/results.tsv`、`gate-b2*/results.tsv`、`ssd-caret/app.log`
- 手工复核脚本（不入仓）：`~/.local/state/kanesumi/tp-a2d/check.sh`
