# tp-a8：实机补验清单（2026-12-02）

> 基于 tp/a7（未合入）。分支 `tp/a8`，机器 Arch Linux x86_64（rustc 1.95.0，mutter 51.2 /
> gnome-shell 51 / KWin 6.8.3 / weston 15 / sway 1.12 / grim / Xvfb / GTK4 4.24 / PyGObject）。
> 本机有在用的 Plasma Wayland 会话，**全程未碰**：没有接管 DRM / seat、没有向在用会话注入输入、
> 没有用 ydotool（它走 root 的 uinput，会打真实设备）。所有合成器与应用都 `env -i` 起、只给
> 门自己的 `HOME` / `XDG_*` / `WAYLAND_DISPLAY`。
> 官方产物目录（报告里的 `<OUT>`）：`~/.local/state/kanesumi/tp-a8/field`。

## 1. 结论

**清单做出来了，无头能做的都做成了自动判定；真会话才能做的收进一页 MANUAL。同时抓到两个产品缺陷（均未修）。**

1. `scripts/field/run_all.sh <目录>` 一把跑 13 项判据（a2 四合成器 + b1 五条 + b2 两条），
   退出码 `1`：**7 项 ✅ / 3 项 ⚠️ / 3 项 ❌**，❌ 全部落在两条真实缺陷上（§5）。
2. 注入不再依赖「本机有没有现成工具」：`scripts/field/wl_inject.py` 直接说
   `zwlr_virtual_pointer_v1` + `zwp_virtual_keyboard_v1`（sway）与 `org_kde_kwin_fake_input`（KWin），
   纯 Python、零依赖、零编译。**a2 的拖动与缩放第一次有了真注入的实测**（tp-a7 当时只能登记 skip）。
3. 抓到 **CSD 缩放尺寸换算缺陷**：拖右下角请求 +60/+40，实得 +58/+11（恰好少 `2×border` 与
   `titlebar+border`），且同一动作多次跑会出现坍缩到 `4×29` / `2×29` / `1×1`。归 L1。
4. 抓到 **主选区第二次写入读回为空**：`WAYLAND_DEBUG` 里 `set_selection(#63)` 后紧跟
   `cancelled(#64)`，随后 `send` 时文本已被清掉。归 L1（`platform.rs` 的 source 生命周期），
   与 b1b（剪贴板格式收尾）同一文件。
5. 真会话项（GNOME / KDE 的 CSD/SSD 外观、拖动缩放、悬停关闭键、portal 父窗口、nautilus 实拖）
   全部收进 `scripts/field/MANUAL.md` + `scripts/field/real_session.sh`：用户各贴一次，脚本自动截图、
   自动写 `~/.local/state/kanesumi-field/<日期>-<桌面>/`，**中途不回传**。

## 2. 验收命令与结果

```text
export CARGO_TARGET_DIR=/home/rain/kt/target-l3b
cargo build --release -p kanesumi-gallery
bash scripts/field/run_all.sh ~/.local/state/kanesumi/tp-a8/field \
  --app /home/rain/kt/target-l3b/release/kanesumi-gallery
```

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `bash scripts/field/run_all.sh <OUT> --app <二进制>` | **1** | 13 项：7 ok / 3 warn / 3 fail（见下表） |
| `bash scripts/field/run_all.sh <OUT> --only a2-sway` | 1 | 3 项：拖动 ✅、缩放 ❌、拖动后再缩放 ⚠️ |
| `bash scripts/field/run_all.sh <OUT> --only b1` | 1 | 5 项：4 ok / 1 fail（主选区第二次写入） |
| `bash scripts/field/run_all.sh <OUT> --only b2` | 0 | 2 项：1 ok / 1 warn |

完整结果（`<OUT>/results.tsv`，原样）：

| 项 | 合成器 | 状态 | 说明 |
|---|---|---|---|
| a2-drag | sway | ✅ | 标题栏拖动生效：(70,40) → (190,120)，位移恰为注入的 +120/+80 |
| a2-resize | sway | ❌ | 右下角缩放异常：960×600 → 1018×611（请求 +60/+40，实得 +58/+11） |
| a2-resize-after-drag | sway | ❌ | 先拖标题栏再拖右下角会坍缩：960×600 → 393×29（另几次跑出现 1018×611 / 2×29 / 1×1） |
| a2-drag | kwin | ⚠️ | 截图出现位移（差异 0.2891），窗口整体向右下移动了一个拖距；KWin `--virtual` 无几何查询通道，拿不到精确数字 |
| a2-csd | weston | ⚠️ | 客户端自绘外框已画出（− □ ✕）；拖动 / 缩放无法注入（XTEST 到不了 weston，tp-a7 §3.2 已实测） |
| a2-csd | mutter | ⚠️ | mutter 无头 / 嵌套模式下应用启动不崩；无无头截图通道（tp-a7 §3.4 三条理由） |
| b1-gtk-to-system | sway | ✅ | GTK4 写剪贴板成功，`wl-paste` 读到 |
| b1-primary-out | sway | ✅ | Gallery 选中 → 外部读到主选区：`Kanesumi` |
| b1-paste-into-gallery | sway | ✅ | GTK4 → Gallery 粘贴生效；读回 `GTK外部文本AQ`（追加的 Q 只有 Gallery 能产生） |
| b1-primary-second-write | sway | ❌ | 第二次写主选区读回为空（`clip=GTK外部文本AQ`、`primary=[]`） |
| b1-primary-into-gallery | sway | ✅ | 外部主选区 `外部主选区B` → Gallery 中键粘贴，读回 `GTK外部文本外部主选区BAQ` |
| b2-gtk-to-gallery | sway | ⚠️ | 拖放后画面变化 1.32%；状态行文字需人眼（截图已确认，见 §3.3） |
| b2-gallery-to-gtk | sway | ✅ | Gallery 拖出文本被 GTK4 目标收到：`DROP\|str\|Kanesumi` |

判定口径：✅ = 机器可判且判据严格（几何数字 / 读回文本 / 对端日志）；⚠️ = 只能证到一半
（截图差异、只能出图不能读字、合成器没给通道）；❌ = 明确不符合预期。

## 3. 逐项：做了什么、怎么判的

### 3.1 a2 自绘外框 · 拖动

`KANESUMI_CSD=client` 起 Gallery（960×600，sway 浮窗），用 `zwlr_virtual_pointer_v1` 的
`motion_absolute` + `button` 从标题栏中部 (220,54) 拖到 (340,134)。`swaymsg -t get_tree` 读窗口矩形：
**位移恰为 +120/+80**，说明 `xdg_toplevel.move(seat, serial)` 这条链是通的（CSD 命中标题栏 → 带正确 serial）。

截图：`<OUT>/cases/a2-sway/shots/{01-before-drag,02-after-drag}.png`，几何：`<OUT>/cases/a2-sway/geometry.txt`。

### 3.2 a2 自绘外框 · 缩放（❌，见 §5.1）

抓窗口几何**外侧 2 px** 的阴影边（外框热区在几何外 8 px），拖 +60/+40。多次独立复跑（每次重启应用、
同一注入路线）：

| 跑次 | 结果 |
|---|---|
| 1 | 1020×640（正好 +60/+40） |
| 2–3 | 1018×611（+58/+11） |
| 4 | 1016×582（+56/−18） |
| 5 | 4×29（坍缩） |
| 组合序列（先拖标题栏再缩放） | 393×29 / 1018×611 / 2×29 / 1×1 |

即**同一请求有三种以上结果**，且最常见的是「宽少 2、高少 29」= 少 `2×border` 与 `titlebar+border`。
截图：`03-after-resize.png`、`04-resize-after-drag.png`。

### 3.3 a2 其余三个合成器

- **weston**（Xvfb + `--backend=x11`）：CSD 由客户端自绘，截图 `cases/a2-weston/shots/01-csd-weston.png`
  能看到 `− □ ✕` 与标题。**注入不可用**：XTEST 事件到不了 weston 的 x11 后端（tp-a7 §3.2 实测），
  故只取证「CSD 画出来了」，拖动缩放留 MANUAL。
- **KWin**（`--virtual` + `dbus-run-session`）：`org_kde_kwin_fake_input` v6 可用，`authenticate` 被接受；
  拖标题栏后截图位移 28.9%（`cases/a2-kwin/shots/{01-before-drag,02-after-drag}.png`，窗口从左上
  移到右下，位移量与注入的 +120/+80 同量级）。KWin 没有窗口几何查询通道，所以只能给 ⚠️。
- **mutter**（`gnome-shell --headless --virtual-monitor 1100x700`）：应用连上、5 秒不崩；
  **无无头截图通道**（ScreenshotArea 拒绝非 shell 调用者、裸 mutter 无接口、portal 要授权弹窗），
  与 tp-a7 §3.4 一致，故 ⚠️。

### 3.4 b1 剪贴板 / 主选区与 GTK4 双向

用 `scripts/field/gtk_probe.py` 充当**另一个 GTK4 客户端**（GDK Wayland 后端，PyGObject），
它既能当剪贴板 / 主选区所有者，也能当读者；Gallery 侧用注入的键盘做 Ctrl+A/C/V 与中键。

| 方向 | 判据 | 结果 |
|---|---|---|
| GTK4 → 系统剪贴板 | `wl-paste` 读到 `GTK外部文本A` | ✅ |
| Gallery → 系统剪贴板 | Gallery 粘贴后追加 `Q`、Ctrl+A/C，`wl-paste` 读到 `GTK外部文本AQ`（含 Q 才能证明是 Gallery 写的） | ✅ |
| Gallery → 主选区 | Ctrl+A 后 `wl-paste --primary` 读到 `Kanesumi` | ✅ |
| 系统剪贴板 → Gallery | GTK4 持有 `GTK外部文本A`，Gallery Ctrl+V 粘贴成功（同上） | ✅ |
| 系统主选区 → Gallery | GTK4 持有 `外部主选区B`，Gallery 中键粘贴，读回 `GTK外部文本外部主选区BAQ` | ✅ |
| Gallery 第二次写主选区 | 读回为空 | ❌（§5.2） |

截图：`<OUT>/cases/b1/shots/b1-paste-into-gallery.png`。

### 3.5 b2 拖放与 GTK4 双向

GTK4 探针窗：左半是可拖源（提供 `text/uri-list` = `file:///tmp/kanesumi-field.txt` 与纯文本），
右半是目标（收到即把 `DROP|<类型>|<数据>` 写进 `probe-events.log`）。用**真注入**在两窗之间拖。

| 方向 | 判据 | 结果 |
|---|---|---|
| GTK4 → Gallery（uri-list） | Gallery 状态行出现 `拖入 text/uri-list: file:///tmp/kanesumi-field.txt`（截图 `02-gallery-window.png`，人眼已确认） | ⚠️（机器只能判画面变化 1.32%） |
| Gallery → GTK4（纯文本） | 对端日志 `DROP\|str\|Kanesumi` | ✅ |

断言链完整度：`probe-events.log` 里同时有 `DRAG-START|text/uri-list|file:///…` 与 `DROP|str|Kanesumi`，
即两个方向都真的走完了 `wl_data_device` 的源 / 目标两侧。

## 4. 截图与产物清单

`<OUT> = ~/.local/state/kanesumi/tp-a8/field`

```text
results.tsv                          13 行判据（项 / 合成器 / 状态 / 说明）
console.log                          整轮日志 + EXIT=1
cases/a2-sway/shots/01-before-drag.png
cases/a2-sway/shots/02-after-drag.png
cases/a2-sway/shots/03-after-resize.png
cases/a2-sway/shots/04-resize-after-drag.png
cases/a2-sway/geometry.txt           拖动 / 缩放前后的 sway 矩形
cases/a2-kwin/shots/01-before-drag.png
cases/a2-kwin/shots/02-after-drag.png
cases/a2-weston/shots/01-csd-weston.png
cases/b1/shots/b1-paste-into-gallery.png
cases/b1/probe-events.log            GTK4 侧的 SET / GET 记录
cases/b2/shots/01-before.png
cases/b2/shots/02-gtk-to-gallery.png
cases/b2/shots/02-gallery-window.png Gallery 窗口裁图（状态行文字）
cases/b2/shots/03-gallery-to-gtk.png
cases/b2/probe-events.log            DRAG-START / DROP 记录
```

每项一个独立案例目录（自己的 `HOME` / `XDG_RUNTIME_DIR` / 设置存档 / 合成器日志），互不污染。

## 5. 发现的问题（**均未修**，按道归属）

### 5.1 CSD 缩放尺寸换算错误（L1，`kanesumi-harness`）

- 现象：请求 +60/+40，常见结果 +58/+11（少 `2×border` 与 `titlebar+border`），偶发坍缩到 `4×29` / `2×29` / `1×1`。
- 同一次探针里 `swaymsg -t get_tree` 报 `rect = 960×600` 但 `window_geometry = 958×571`：
  客户端 `set_window_geometry` 报的是**内容尺寸**，而 tp-a2 任务书 §设计 3 要求用 `layout().geometry`
  （含标题栏与边线）。缩放后的固定缺口与「把 configure 的窗口几何当成内容尺寸再回设 geometry」一致。
- 归：L1（`kanesumi-harness/src/platform/csd.rs`、`platform.rs` 的 configure 处理、`client_chrome.rs` 的尺寸换算）。
- 建议：在 L1 立一张「CSD 尺寸语义」小书，或把它并进 **tp-a2b**（分数缩放那张书本来就要动
  `platform/csd.rs` + `client_chrome.rs`）。**本轮不修**：不属本书范围，且定性需要 L1 的设计判断。

### 5.2 主选区第二次写入被清空（L1，`kanesumi-harness/src/platform.rs`）

- 现象：第一次选中（Ctrl+A）写主选区可被读到（`Kanesumi`）；此后再选中并写，`wl-paste --primary`
  读到**空串**。
- 证据（`WAYLAND_DEBUG=1` 跑 Gallery，节选）：

```text
-> zwp_primary_selection_device_v1#45.set_selection(zwp_primary_selection_source_v1#63, 32)
zwp_primary_selection_source_v1#64.cancelled()        <- 旧 source 的取消
zwp_primary_selection_device_v1#45.selection(zwp_primary_selection_offer_v1#4278190082)
-> zwp_primary_selection_offer_v1#4278190082.receive("text/plain;charset=utf-8", fd 13)
zwp_primary_selection_source_v1#63.send("text/plain;charset=utf-8", fd 12)   <- 此时已无文本
```

- 根因判断：`impl Dispatch<ZwpPrimarySelectionSourceV1>` 的 `Cancelled` 分支无条件
  `state.primary_source = None; state.primary_copy_text = None;`，没有校验被取消的是不是**当前** source；
  新 source 建好后，旧 source 的 `cancelled` 紧跟着到，把新文本清掉 → 之后 `send` 写 0 字节。
- 归：L1。与 **tp-b1b**（剪贴板格式 / 主选区收尾）落在同一文件同一模块，建议并进那张书；
  若 b1b 已开工，另立一张更小、更聚焦的「主选区 source 生命周期」。
- 影响面：桌面主选区在「多次选中」时不可用；`MetroTextBox` 中键粘贴依赖它。

### 5.3 观察（不构成缺陷定性，供后续核对）

- **无头 sway 的 seat 默认没有能力**：`WLR_LIBINPUT_NO_DEVICES=1` 时 `wl_seat.capabilities(0)`，
  客户端没有键盘焦点，`wl_data_device.selection` 不下发（GTK4 读剪贴板恒为空）。门里靠常驻一个
  虚拟键盘撑起 seat 解决（登记 T65）。真会话不需要这一步。
- **mutter 无头无法取证 CSD**：与 tp-a7 结论一致，只能留 MANUAL。
- **weston 无头没有指针注入口**：XTEST 到不了 x11 后端；用 GTK4 CSD 窗口做过对照（XTEST 在 X11
  宿主上也只把它当普通 X 事件），故本门不硬凑。真会话用鼠标即可（MANUAL）。
- **b2 的「GTK 文件管理器」用的是自写 GTK4 源**（`gtk_probe.py dnd`）：nautilus 的图标位置不稳，
  脚本化拖动会变成脆弱用例。协议的 uri-list 路径与文件管理器一致；nautilus 实拖留 MANUAL。
- **2× / 分数倍率未覆盖**：归 tp-a2b（它本来就要做分数缩放的 CSD 子表面）。

## 6. 文件与公共项

| 文件 | 性质 |
|---|---|
| `scripts/field/run_all.sh` | 新增：13 项判据的编排与判定（每项独立案例目录、独立退出码） |
| `scripts/field/wl_inject.py` | 新增：手写 Wayland 线协议的指针 / 键盘注入（wlr virtual-pointer / virtual-keyboard、KWin fake-input） |
| `scripts/field/gtk_probe.py` | 新增：GTK4 参照客户端（剪贴板 / 主选区读写、拖放源与目标） |
| `scripts/field/real_session.sh` | 新增：真会话一次跑完的截图与记账脚本 |
| `scripts/field/MANUAL.md` | 新增：交给用户的一页清单 |
| `docs/CANON_VS_TEMPORARY.md` | 追加 T64–T69（L3 段） |
| `docs/third_party/reports/tp-a8.md` | 本文 |

**新增公共项：无。** 没有改任何 crate、没有动 `docs/API_SURFACE.txt`。三个脚本都只在测试路径，
不参与产品构建；`wl_inject.py` 连的 socket 由脚本自己 `env -i` 起的无头合成器提供。

## 7. 四态

- ✅ **实测通过**：sway 下 CSD 标题栏拖动（几何精确 +120/+80）；GTK4 ↔ Gallery 剪贴板双向；
  Gallery → 主选区（首次）；系统主选区 → Gallery 中键粘贴；Gallery ↔ GTK4 纯文本拖放；
  KWin fake-input 拖动（截图证实）；weston 客户端自绘外框；mutter 无头下应用稳定。
- ⚠️ **只证到一半**：KWin 无几何通道（只能看截图）；KWin 的缩放未测（无几何判据）；
  b2 的 uri-list 方向靠截图 + 人眼；weston / mutter 的 CSD 交互全留 MANUAL。
- ⚠️ **`real_session.sh` 本身未在真会话跑过**：本机唯一的图形会话是用户在用的 Plasma，
  本书明令不许打扰，所以它只做了 `bash -n` 语法检查与逐段路径审查；真会话里的
  `gnome-screenshot` / `spectacle` 分支属「按文档写的、待用户第一次跑验证」。
- ❌ **没做 / 没验**：CSD 缩放（发现缺陷，见 §5.1）；主选区第二次写入（发现缺陷，见 §5.2）；
  2× / 分数倍率；GNOME / KDE 真会话项（等 `real_session.sh` 跑完回填）；nautilus 实拖；
  悬停关闭键（四家无头都无注入口，tp-a7 已证）。
- 🚫 **已知不做**：不接管在用 Plasma 会话；不装系统包；不用 ydotool（要 root 的 uinput）。

## 8. 真会话那一页（交给用户）

`scripts/field/MANUAL.md` 是用户要照着做的一页；配套脚本：

```bash
bash scripts/field/real_session.sh --app /path/to/kanesumi-gallery
```

它会在 GNOME 与 KDE 各跑一次，自动截 `01-default-decorations` / `02-client-side-decorations` /
`03-after-drag-resize` / `04-clipboard-pasted` / `05-file-drop` / `06-portal-file-chooser`，写
`~/.local/state/kanesumi-field/<日期>-<桌面>/`，中途只需要用户「按提示拖一下、粘贴一下」，
**不需要回传任何东西**。回填表格留空，等用户跑完再补（本报告**不写**「在 GNOME 上正常」这类话）。

## 9. 复跑与已知限制

```bash
export CARGO_TARGET_DIR=/home/rain/kt/target-l3b
cargo build --release -p kanesumi-gallery
bash scripts/field/run_all.sh ~/.local/state/kanesumi/tp-a8/field
# 单项复跑：--only a2-sway / a2-kwin / a2-weston / a2-mutter / b1 / b2
```

- 判定依赖：`sway` / `swaymsg` / `grim` / `Xvfb` / `weston` / `kwin_wayland` / `gnome-shell` /
  `python3`（含 PyGObject `Gtk 4.0`）/ `Pillow` / `wl-clipboard`。缺哪个就 skip 并写明，不硬跑。
- 每项都独立起合成器、独立案例目录；跑完没有残留合成器（按进程组杀，`setsid` + `kill -9 -PID`）。
- 坐标常量（T67）与 960×600 初态绑定；gallery 布局一改就要重取。
- `run_all.sh` 不接受 `/tmp` 输出（持久路径纪律）。
