# tp-a2c：CSD 尺寸语义与连续缩放（2026-12-03）

> 分支 `tp/a2c`，自 `origin/main` `349d4e9`。任务书 `docs/third_party/tasks/tp-a2c-csd-size-semantics.md`。
> 机器 Arch Linux x86_64（rustc 1.95.0 / sway 1.12 / wlroots headless，`WLR_BACKENDS=headless`、
> `WLR_RENDERER=pixman`）。独立检出 `/home/rain/kt/l1d`，独立 target `/home/rain/kt/target-l1d`。
> 本机在用的 Plasma 会话全程未碰：所有合成器与应用都 `env -i`、各自 `HOME` / `XDG_RUNTIME_DIR` /
> `WAYLAND_DISPLAY`，注入只连门自己起的 socket。产物在 `~/.local/state/kanesumi/tp-a2c/`。

## 1. 结论

**定性结论：`xdg_toplevel.configure` 的宽高是合成器要「主表面 wl_surface」成为的尺寸，不是含外框的
窗口几何。** 据此把 CSD 路径改成「内容尺寸 = configure、窗口几何 = 主表面框（原点 0,0）」后，
sway 上 `a2-resize` 与 `a2-resize-after-drag` 转 ✅（960×600 → 1020×640，恰为 +60/+40）；
`a2-drag` 因为标题栏现在落在窗口盒**上方** 28 px、L3 脚本按旧几何写死 `rect + 14` 而 ❌，
功能本身实测仍然有效（按真实位置抓标题栏，位移 +120/+80）。

## 2. 验收命令与结果

| 命令（原样，`CARGO_TARGET_DIR=/home/rain/kt/target-l1d`） | 退出码 | 汇总行 |
|---|---|---|
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 0 | `290 passed; 0 failed; 1 ignored`（ignored 是既有 `client_chrome::tests::chrome_snapshots`） |
| `cargo clippy -p kanesumi-harness --all-targets` | 0 | `warning` 开头 64 行（含各 target 的汇总行），逐条均为既有告警；改动文件与改动行零告警 |
| `bash scripts/field/run_all.sh ~/.local/state/kanesumi/tp-a2c/after --only a2-sway` | **1** | 3 项：`a2-resize` ✅、`a2-resize-after-drag` ✅、`a2-drag` ❌（§5.4） |

单测（`platform::chrome::tests`，4 条全过）：

- `window_geometry_round_trips_to_content_size`（重写）：内容 → 几何 → 内容往返不漂移，几何原点恒为 (0,0)。
- `two_consecutive_resizes_do_not_accumulate_frame_gap`（新增）：连续两次 +60/+40，最终 960×600 → 1080×680，缺口不累积。
- `echoed_surface_size_is_a_fixpoint`（新增）：wlroots 回弹的 configure 再映射三次仍是 1020×640（原缺陷每轮缩一层外框）。
- `never_returns_negative_content_size`（保留，改为锁新函数）。

## 3. 定性：`WindowConfigure::new_size` 到底是什么

### 3.1 上游与规范的说法

- sctk `0.19.2`（本仓 `Cargo.lock` 锁定）`src/shell/xdg/window/mod.rs:75` 的文档写
  `new_size: (Option<NonZeroU32>, Option<NonZeroU32>)` 是 *"new size of the window in window geometry
  coordinates"*，措辞与 xdg-shell 规范一致（`xdg-shell.xml` §xdg_toplevel.configure：*"how its surface
  should be resized in window geometry coordinates"*）。
- 但 sctk 自己的例子（`examples/simple_window.rs:248`）直接把 `new_size` 当作**主表面尺寸**用，且
  不设窗口几何。
- 规范原文还写明窗口几何「可以超出 wl_surface 本身，用来把子表面树纳入窗口」（`set_window_geometry`
  描述），所以「外框画在主表面之外」在协议上是允许的——**能不能被合成器正确记账，要看合成器实现**。

### 3.2 实测（sway 1.12 / wlroots）：它按主表面尺寸记账

修前代码（内容 = configure − 标题栏 − 边线，窗口几何 = `(-1,-28,configure)`），`WAYLAND_DEBUG=1`
抓到一次 +60/+40 的右下角拖动（`~/.local/state/kanesumi/tp-a2c/probe-default/`）：

```text
[03:13:32.521826] xdg_toplevel#30.configure(960, 600, array[4])     ← 初始
[03:13:32.521852]  -> xdg_surface#29.set_window_geometry(-1, -28, 960, 600)
…拖动开始…
[03:13:36.131244] xdg_toplevel#30.configure(965, 603, array[8])     ← 指针驱动
[03:13:36.139919] xdg_toplevel#30.configure(963, 574, array[8])     ← 恰是 965−2 / 603−29
[03:13:36.161008] xdg_toplevel#30.configure(970, 606, array[8])
[03:13:36.169162] xdg_toplevel#30.configure(968, 577, array[8])     ← 970−2 / 606−29
…
[03:13:36.462910] xdg_toplevel#30.configure(1020, 640, array[8])    ← 本次请求的目标
[03:13:36.469287] xdg_toplevel#30.configure(1018, 611, array[8])    ← 1020−2 / 640−29
```

同一次运行共 **467** 次 configure，最终 `get_tree` 报 `rect = 148×29`（坍缩）。把 `-2/-29`
与 `set_window_geometry(-1,-28,…)` 对上就清楚：**每次客户端把内容缩掉一层外框、提交一块更小的主表面，
合成器就把这块主表面尺寸当成新窗口尺寸再 configure 一次**，如此往复。这也是 tp-a8 一次跑里出现的
`1018×611`（松手早于环收敛）与 `1×1`（环收敛到底）两种结果。

### 3.3 控制变量（同一注入、同一构建，只换映射）

| 变体：内容 / 窗口几何 | `rect`（初始 → 拖动后） | configure 次数 | 说明 |
|---|---|---|---|
| 修前：`C−(2,29)` / `(-1,-28,C)` | 960×600 → 148×29 | 467 | 自激自缩 |
| `C−(2,29)` / `(0,0,C)` | 960×580 → 960×580 | 3 | 几何被裁到表面树底边 580，拖动没命中热区 |
| `C−(2,29)` / `(0,0,C−(2,29))` | 958×571 → 958×571 | 3 | 同上，拖动没命中 |
| `C` / `(0,-28,C+2,C+29)` | 962×629 → 1104×2398 | 124 | 每轮几何比主表面大一层外框 → 反向膨胀 |
| **`C` / `(0,0,C)`（采用）** | **960×600 → 1020×640** | **28** | 内容与主表面同尺寸，不动点 |

`C` = configure 尺寸。可判定：wlroots 把窗口几何裁到**表面树**（第 2 行 580 = 表面树底边，
即 571 + 9 的下边线块），随后按**主表面尺寸**记账；几何比主表面大时按主表面裁剪，比主表面小则直接
采用更小的那个。因此「外框占内容尺寸」这套映射在 wlroots 上不可能闭合。

修后（`~/.local/state/kanesumi/tp-a2c/probe-fixed-final/`）：初始 configure 960×600 →
`set_window_geometry(0, 0, 960, 600)`，拖动后 `set_window_geometry(0, 0, 1020, 640)`，
全程 28 次 configure，`get_tree` 三项字段一致：

```text
初始  rect 960×600  window_rect 960×600  geometry 960×600
拖动后 rect 1020×640 window_rect 1020×640 geometry 1020×640
```

## 4. 修法

- `platform/chrome.rs`：`content_size_from_geometry(几何, chrome)`（减标题栏与边线）替换为
  `content_size_from_configure(configure)`（原样采用）与 `geometry_from_content(内容)`（主表面框，
  原点 0,0）。两函数都带 why 注释与实测出处。
- `platform/csd.rs`：`sync_chrome` 用上面两个函数；删掉「窗口几何 = `layout().geometry`（含负原点）」
  的写法。外框子表面、命中、绘制、分数倍率全部不变。
- `platform.rs`：configure 分支的注释更新；`sync_window_props` 不再把外框增量加进
  `set_min_size` / `set_max_size`（外框不占内容尺寸，tp-a2c §3）。
- `client_chrome.rs`：`ChromeLayout.geometry` 的文档改为「可见外框外接矩形」，并注明它**不是**
  `set_window_geometry` 的值，避免后人再按旧约定接回去。

没有给缩放请求加任何偏移量，也没有动请求侧的数值。

## 5. 修复前后原始数字

### 5.1 `a2-sway` 结果行

修前（`~/.local/state/kanesumi/tp-a2c/before/results.tsv`）：

```text
a2-drag               sway  ok    标题栏拖动生效：(70,40) → (190,120)
a2-resize             sway  fail  右下角缩放异常：960x600 → 211x29（期望 +60/+40）
a2-resize-after-drag  sway  warn  拖动后再缩放只到位一半：1018x611（请求 +60/+40，实得 58/11）
```

修后（`~/.local/state/kanesumi/tp-a2c/after/results.tsv`）：

```text
a2-drag               sway  fail  标题栏拖动无效果：(70,40) → (70,40)
a2-resize             sway  ok    右下角缩放生效：960x600 → 1020x640
a2-resize-after-drag  sway  ok    拖动后再缩放：1020x640
```

`geometry.txt`（修前 → 修后）：

```text
drag:  70 40 960 600 -> 190 120 960 600 (dx=120 dy=80)   │ drag:  70 40 960 600 -> 70 40 960 600 (dx=0 dy=0)
resize: 70 40 960 600 -> 70 40 211 29 (dw=-749 dh=-571)  │ resize: 70 40 960 600 -> 70 40 1020 640 (dw=60 dh=40)
resize_after_drag: 70 40 1018 611                        │ resize_after_drag: 70 40 1020 640
```

### 5.2 `get_tree` 字段（修前 / 修后）

修前初始：`rect 960×600`、`window_rect 960×600`、`geometry 958×571`——客户端申报的几何
（`(-1,-28,960,600)`）被裁成主表面尺寸，这正是 tp-a8 §5.1 读到「window_geometry = 958×571」的原因。
修后初始：三项都是 960×600。

### 5.3 CSD 关（`KANESUMI_CSD=off`，服务端装饰）

`~/.local/state/kanesumi/tp-a2c/probe-off/`：sway 自绘 SSD，`border normal`、`deco_rect 960×27`，
窗口内容 `window_rect 956×571`，3 次 configure、无自缩。该路径的代码这次未改语义
（内容 = configure、几何 = `(0,0,configure)`），与 CSD 开的新语义一致。

### 5.4 `a2-drag` ❌ 的量测原因

修后窗口盒 = 主表面框，标题栏画在盒**上方** 28 px（`rect y=40`，标题栏占 12..40）。L3 脚本按
`inject(gx+150, gy+14)` 抓标题栏，现在落在内容区 → 不动。按真实位置抓（`gy − 14`，脚本
`~/.local/state/kanesumi/tp-a2c/drag_check.sh`）实测：

```text
drag: 70 40 960 600 -> 190 120 960 600 (dx=120 dy=80)
```

即标题栏拖动功能未坏，是坐标随几何改变。截图：`tp-a2c/drag-after/shots/{01-before,02-after}.png`。

## 6. 改动与公共项

| 文件 | 改动 |
|---|---|
| `kanesumi-harness/src/platform/chrome.rs` | 尺寸语义两函数 + 4 条单测 |
| `kanesumi-harness/src/platform/csd.rs` | `sync_chrome` 用新语义设窗口几何 |
| `kanesumi-harness/src/platform.rs` | configure 注释；尺寸约束不再加外框增量 |
| `kanesumi-harness/src/client_chrome.rs` | `ChromeLayout.geometry` 文档纠正 |

**新增公共项：无**（全部 `pub(crate)` 内部函数，`docs/API_SURFACE.txt` 未动）。
未改 `scripts/**`、未动 STATE / ROADMAP / BRANCHES。

## 7. 四态

- ✅ **实测通过**：`a2-resize` / `a2-resize-after-drag`（+60/+40，无自缩）；CSD 关路径不漂移；
  290 条 lib 单测；clippy 改动行零告警；标题栏拖动按真实位置实测有效。
- ⚠️ **只编译或没测**：mutter / KWin 上没有重跑本语义（无头拿不到几何查询与截图通道，
  与 tp-a7 §3.4、tp-a8 §3.3 同因）；分数倍率（tp-a2b）只跑了既有单测，没有 1.5× 重拍。
- ❌ **没做 / 已知失败**：`a2-drag` 在 L3 脚本的固定坐标下 ❌（§5.4）。
- 🚫 **已知限制（结构性，需调度者定）**：外框画在主表面之外，所以窗口盒里**不含**标题栏与边线：
  浮动窗口的可见标题栏在盒上方 28 px（放到屏幕最上沿会被裁掉），保留 CSD 的合成器在最大化时同理。
  真正的解法是把主表面做成整窗、内容内缩绘制（标题栏重新落进盒内），那要改渲染与输入坐标，
  超出本书「只动尺寸语义」的范围，也与 tp-a2 任务书 §设计 2「主表面坐标系完全不变」冲突，
  故未擅改（参 AGENTS.md §决策协议）。

## 8. 需要调度者决定

1. **`a2-drag` 脚本坐标**（L3 独占，我没改）：把按下点改为「标题栏实际位置」——`rect.y − 14`，
   或者干脆用 `window_rect`/`geometry` 推标题栏位置。改了 `--only a2-sway` 就三项全 ✅。
2. **是否立结构修法**（L1，后续书）：主表面 = 整窗 + 内容按外框内缩绘制，可同时满足
   「标题栏在盒内」与「configure = 主表面尺寸」，但要动 `render_and_commit` 的绘制原点、
   输入坐标换算、IME 光标矩形与弹层定位，属于 a2 §设计 2 的改动，需要你先点头。

## 9. 截图

- 修前：`~/.local/state/kanesumi/tp-a2c/before/cases/a2-sway/shots/{01-before-drag,02-after-drag,03-after-resize,04-resize-after-drag}.png`
- 修后：`~/.local/state/kanesumi/tp-a2c/after/cases/a2-sway/shots/{01-before-drag,02-after-drag,03-after-resize,04-resize-after-drag}.png`
- 标题栏拖动复核：`~/.local/state/kanesumi/tp-a2c/drag-after/shots/{01-before,02-after}.png`
- 我亲自看过修后 `01` 与 `03`：标题栏在内容之上、四边线连续、内容无重叠；
  修前 `01` 里内容被按 571 px 排版，底部「声明式区域」一行与列表压在一起，修后 `03` 消失。

## 10. 调度者补记（2026-12-03）

`a2-drag` 的 ❌ 是 L3 脚本按旧几何写死坐标，不是产品行为。调度者把
`scripts/field/run_all.sh` 的标题栏按下点改为「窗口盒顶 − 14」（组合动作段同步改为
`220 26`），重跑：

```text
bash scripts/field/run_all.sh ~/.local/state/kanesumi/tp-a2c-gate2 \
  --only a2-sway --app /home/rain/projects/Arcturius/Ether/target/release/kanesumi-gallery
→ a2-drag [sway] ok —— (70,40) → (190,120)
→ a2-resize [sway] ok —— 960x600 → 1020x640
→ a2-resize-after-drag [sway] ok —— 1020x640
```

产物：`~/.local/state/kanesumi/tp-a2c-gate2/`。注意 `run_all.sh` 缺省 `--app` 指向仓内
`target/release`，旧二进制会伪装成回归失败，复跑必须显式给 `--app`。
