# pf-3 · 模糊只给侧栏、增量重画、冷启动（交付）

上位：`docs/elegance/reports/perf-1206.md` §三-2/3/4。分支 `oc/pf-3`，前置 pf-1（闸门）已合入。
用户裁定 2026-12-06：一律 release；需要强效优化。

## 一、结论

1. **模糊只给侧栏（已完成，协议级验证）**：背板模糊区域从「整窗」收到 NavigationView pane 的实际
   矩形，并随 Auto 三档 / 展开收窄动画 / 窗口尺寸更新；主表面新增 `wl_surface.set_opaque_region`
   声明，内容区（侧栏以右）声明为不透明。KWin 虚拟后端抓到的协议请求：改前
   `set_blur_region = (0,0,960,720) → (0,0,6144,3840)`（整表面）、**没有**不透明区域；改后
   模糊 `(0,0,320,720) → … → (0,0,320,3840)`（只侧栏）、不透明 `(320,0,640,720) → … →
   (320,0,5824,3840)`（内容区）。两项都只在区域变化时发一次。
2. **增量重画（已完成，悬停 `dmg_pct` 中位数 7.39%）**：12-06 的「所有窗口 100%」定位到两处
   把整窗容器标脏的路径 —— `MetroNavigationView` 对每次 `PointerMove` 无条件
   `invalidate_paint`，以及 `MetroFrame` / `MetroNavigationView` 的 `has_visual_states()`
   缺省跟随 `focusable` 为真（指针进出即重画整页容器）。两者都是**整窗节点**，重画范围再加
   焦点视觉外扩 2 px → 损伤恒为整表面。修掉后同一闸门 hover 段 `dmg_pct` 中位数
   **7.39%**（改前 100.00%），hover 段 total p50 **39.80 → 18.41 ms**。
3. **冷启动（scene 段已解决，total 未达 16 ms）**：首帧 `scene` 从 **195.68 → 2.93 ms**
   （KWin 路径 219.88 → 1.44 ms）。来源是 13 个侧栏 Symbol 的 freedesktop 主题图标查找：
   冷缓存单次探针合计 **110.37 ms**（空 HOME），热缓存 40.35 ms，全落在首帧 paint 段。
   改为 `Symbol::prefetch_icon` + `TreeApp::prewarm`（首帧前、帧计时外）+ Gallery 起后台线程
   预热。**首帧 total 未达 ≤16 ms**：KWin 路径 254.91 → 32.70 ms，剩余
   `encode 16.18 + submit 15.03`（与 12-06 t14p 报的 16 / 15 同量级），是 GPU 侧成本，
   不在「预热」能挪走的范围（见 §四）。
4. **视觉不变（两种测法都逐像素一致）**：headless sway 3072×1920@2x 全屏截图（grim，
   动画稳态后）改前/改后 **sha256 相同**；离屏 CPU 光栅（`offscreen_pages`，1536×960@2x，
   4 个页面 20 帧）同样 **逐字节相同**。截图见 `docs/elegance/reports/pf-3/`。

## 二、环境与口径

- 机器：Intel Core Ultra 5 225H（Arrow Lake iGPU），Arch Linux，14 核 / 30 GiB。
- 两种合成器，都是 headless：
  - **sway 1.12 headless**（`--headless` 闸门用）：3072×1920 @ scale 2，`WLR_RENDERER=pixmap`；
    客户端 wgpu 先拿 Vulkan 适配器、`ERROR_SURFACE_LOST_KHR` 后退到 **GL llvmpipe**。
    这是**软件路径**，`submit` 段被放大到 90~100 ms，不能当硬件判据。
  - **kwin_wayland 虚拟后端**（`--virtual --width 3072 --height 1920 --scale 2`）：有
    `ext_background_effect_manager_v1`，客户端走 **Vulkan / lavapipe**，首帧分段
    （encode 16 / submit 15）与 12-06 t14p 真机报告几乎一致 —— 本报告用它判断「硬件量级」。
- 所有数字均 release。改前 / 改后同一台机器、同一闸门、同一驱动段（`scroll,hover,nav,popup`）。
- 改前基线：commit `4f7ca0e`（本分支起点，即 `main`），闸门 `bash scripts/perf/gate.sh
  pf-3-before --headless` → `~/.local/state/kanesumi/perf/2026-12-06-pf-3-before/`。
- 改后：本分支工作树，闸门 `bash scripts/perf/gate.sh pf-3 --headless` →
  `~/.local/state/kanesumi/perf/2026-12-06-pf-3/`。

> 注意：本机 `/home` 在本次施工期间被其它工作树的目标目录占满（`targets/*` 17~45 GB，
> 合计 100%）。因此两个测试命令是在 `CARGO_TARGET_DIR=/tmp/pf3/test-target`（tmpfs）下
> 跑的，**命令行本身未改**；闸门用的是默认目标目录（release 产物已在，增量构建）。
> 这是环境限制，不是工程改动。

## 三、三项的改前 / 改后

### 3.1 模糊只给侧栏

**改前**（`kanesumi-gallery/src/shell.rs` 旧 `take_layer_commands`）：

```rust
let material = BackdropMaterial::new(self.blur, 0, 0.0, None)  // ← region: None = 整窗
    .with_source(...::Behind);
```

KWin 虚拟后端 + `WAYLAND_DEBUG=1` 抓到的请求（改前二进制，同一驱动）：

```
-> wl_compositor#7.create_region(new id wl_region#..)
-> wl_region#...add(0, 0, 960, 720)             ← 960x720 窗口：整表面
-> ext_background_effect_surface_v1#..set_blur_region(wl_region#..)
...
-> wl_region#...add(0, 0, 6144, 3840)           ← 全屏后：整表面
-> wl_surface#20.set_opaque_region(...)          ← 没有这条请求（0 次）
```

**改后**：

- 背板：`BackdropMaterial::new(self.blur, 0, 0.0, self.pane_rect)` —— `pane_rect` 是
  `NavigationView` 底下那块 `Border` 的实际矩形，`after_layout` 每帧同步（内容坐标）。
- 不透明区域：新命令 `LayerCommand::SetOpaqueRegion`；区域 = 根矩形减侧栏
  （背板可用时），或整个内容区（背板不可用 / 侧栏收到 0 宽）。

同一抓包（改后二进制）：

```
blur   11 次：(0,0,960,720) → (0,0,320,720) → (0,0,48,3840) → (0,0,146,3840) → …
              → (0,0,318,3840) → (0,0,320,3840)
opaque 10 次：(320,0,640,720) → (48,0,6096,3840) → … → (320,0,5824,3840)
```

读法：

- 第一条 `(0,0,960,720)` 是首帧布局前的兜底（`pane_rect` 还没有值），下一帧就收到侧栏；
  这一帧内容区是不透明底，模糊在它背后不可见，**不改观感**。
- `48 → 146 → … → 320` 是 Auto 档从图标栏（48）展开到 320 的动画；模糊与不透明区域
  都跟着 pane 宽度逐帧更新。
- 稳态后两项都不再发：外壳按值比较（`applied_opaque_region` / `last_backdrop`），
  不会每帧重建 `wl_region`。抓包里每次变化只有一组
  `create_region → add → set_* → destroy`。

### 3.2 增量重画

**改前**（`dmg_pct` 用本卡新加的逐帧字段量；该次运行只加了日志字段，渲染行为仍是改前）：

| 场景 | 帧数 | `inc` | `dmg_pct` |
|---|---:|---|---|
| `hover` 段（`KANESUMI_GALLERY_DRIVE=hover`） | 20 | 全 1 | **20/20 帧 = 100.00** |

定位链（三条日志互相咬合）：

1. `KANESUMI_PAINT_TRACE=1`：hover 帧里 `MetroNavigationView` 每次都在待绘集合里
   （稳态单帧 0.02 ms，冷启动 158~171 ms）。
2. `KANESUMI_DAMAGE_TRACE=1`（本卡新增）：悬停帧的损伤矩形是
   `(-2,-2) 1540x964` —— 1536×960 表面**四周各外扩 2 px**，即整表面 + 焦点视觉外扩。
3. 归因：整窗节点被标脏 → `paint_node` 里 `bounds = focus_visual.inflate(rect)` 取
   `Insets::all(FOCUS_OUTER_PX)`；`add_damage(old ∪ new)` 后即整表面。两个标脏来源：
   - `MetroNavigationView::event` 的 `Event::PointerMove` **无条件** `invalidate_paint`
     （它只按 `toggle_hovered` 自绘，指针在内容区移动时其实什么都没变）；
   - 框架 `set_state`（`tree.rs`）对 `has_visual_states()` 为真的节点在悬停 / 按下态变化时
     重画；`MetroFrame` / `MetroNavigationView` 都 `focusable() == true`，缺省即
     「有视觉状态」→ 指针进出整页容器就整幅重画。

   分步实测（1 s `hover` 探针，同一台机器）：
   - 只修 nav 的 `PointerMove`：整幅帧从「每一帧」降到 **1 帧**（仍出现同一条
     `(-2,-2) 1540x964` 矩形）；
   - 再把两个容器的 `has_visual_states` 置 false：同一探针 **0 帧**整幅，剩下
     `0.17 / 2.93 / 7.39 / 7.69 / 12.92 %` 这些真内容区损伤。
   两条都修掉才归零，所以两条都保留。

**改动**：

| 文件 | 改动 |
|---|---|
| `kanesumi-controls/src/navigation_view.rs` | `PointerMove` 只在 `toggle_hovered` **变化**时重画；`PointerLeave` 同；`has_visual_states() → false`（它不读 `ctx.state`）。 |
| `kanesumi-controls/src/frame.rs` | `MetroFrame::has_visual_states() → false`（`paint` 只有一条透明命令）。 |
| `kanesumi-harness/src/perf.rs` / `platform.rs` | 逐帧日志补 `inc=` / `dmg_pct=`（GPU 取 CanvasV2 实际剔除面积；CPU 取 damage 矩形 ÷ 表面）。 |

点击不受影响：`PointerUp` 投给按下时的命中节点（`captured`），与 `has_visual_states` 无关；
导航栏本来就不画悬停 / 按下态（只有 Toggle 悬停与选中态）。

**改后**（同一闸门、同一驱动、`hover` 段）：

| 指标 | 改前 | 改后 |
|---|---:|---:|
| `hover` 帧数 | 20 | **7** |
| `dmg_pct` 中位数 | 100.00% | **7.39%** |
| `hover` total p50 / p99 | 39.80 / 42.44 | **18.41 / 18.82** |
| `hover` submit p50 | 31.41 | **10.37** |

帧数从 20 掉到 7 是**预期**：侧栏项悬停本来就没有视觉变化，改后这些位置报零面积损伤，
外壳按既有 `damage_skips_frame` 直接跳过光栅与提交 —— 不画、不提交，比「画一遍整幅、
再发现没变」更省。剩下的 7 帧是内容区真有悬停反馈的控件。

其它段（同一闸门）：

| 段 | 帧数 | total p50/p99 | dmg_pct 中位数 | 判读 |
|---|---:|---|---:|---|
| scroll | 95 | 25.21 / 29.69 | 35.45% | 列表整体滚动，内容区大面积位移，属合理 |
| hover | 7 | 18.41 / 18.82 | **7.39%** | 判据项，达标 |
| nav | 14 | 31.04 / 33.80 | 100.00% | 换页整页重画，预期 |
| popup | 50 | 16.51 / 38.77 | 4.84% | 弹层局部 |

### 3.3 冷启动

首帧（闸门内第一条 `surface=main`）：

| 段（ms） | sway/llvmpipe 改前 | sway/llvmpipe 改后 | KWin/Vulkan 改前 | KWin/Vulkan 改后 |
|---|---:|---:|---:|---:|
| total | 327.48 | **119.55** | 254.91 | **32.70** |
| scene | 195.68 | **2.93** | 219.88 | **1.44** |
| ├ scene_paint | 193.84 | **1.23** | — | — |
| encode | 1.67 | 1.48 | 18.87 | 16.18 |
| submit | 100.60 | 89.19 | 16.05 | 15.03 |
| present | 29.52 | 25.94 | 0.04 | 0.04 |

每段来源（实测，不是推断）：

1. **图标光栅（已挪走，−190 ms 量级）**：首帧 paint 段几乎全是
   `MetroNavigationView::render` 里的 13 个 `Symbol` → `symbol::icon_for` →
   `IconLookup::find_ex`（freedesktop 主题，逐候选名扫盘）。
   - 证据：`KANESUMI_PAINT_TRACE=1` 只报出这一个节点（`rect=0,0 1536x960 ms=158.61` /
     `960x720 ms=171.11`），其余节点全部 < 1 ms。
   - 单次探针（release，13 个侧栏 Symbol）：**空 HOME（= 闸门的隔离 HOME）110.37 ms**，
     热缓存 40.35 ms。热缓存那次的分项：`CalendarDay 8.03 / Library 7.12 / Message 5.48 /
     View 5.50 / FontColor 5.33 / Character 5.40 ms`，其余 0.1~1.7 ms；空 HOME 那次分项
     波动更大（`List 73.74 / Bullets 25.54 / Keyboard 6.23 ms`），说明成本主要在
     「按候选名扫主题目录」，与具体图标无关。
   - 修法：`Symbol::prefetch_icon(size_pt, scale)`（controls）+ `TreeApp::prewarm`
     （外壳在首帧前、**帧计时之外**调一次）+ Gallery 在 `new()` 起后台线程预热 1.0 / 2.0
     两档。线程与外壳的 GPU 预载 / 字体加载并行，`prewarm` 只做确定性汇合
     （实测 `prewarm_start → prewarm_done = 0.004 ms`，线程早已跑完）。
2. **字形（encode 段）**：首帧 `up_glyphs=132`，`encode=16~21 ms`；第 3 帧只有 47 个新字形、
   `encode=1.43 ms` —— 不是按字形线性，首帧有约 12~14 ms **一次性**成本（图集纹理在
   `with_surface` 已建，故不是建纹理；怀疑首次 `write_texture` / 绑定组 / Vulkan 暂存
   分配）。**未拆到底，也未挪走。**
3. **管线**：`renderer_ready`（建渲染器 / 管线，自身 13~18 ms）发生在
   `first_frame_rendered` **之前**，首帧不再付这笔。
4. **首帧上传**：`up_bytes=37764`（10 张图 + 132 字形），字节量很小，不是瓶颈。
5. **交换链 / submit**：KWin 路径首帧 `submit 15.03`、第 2 帧 `58.21`（第 2 帧是换成
   全屏尺寸后的第一帧；是否含交换链重建没有单独拆，属**推测**）。`present` 在 KWin 下
   0.04 ms，成本在 submit 里。

结论：scene 段（图标）已从首帧路径挪走；**首帧 total 32.70 ms（KWin 路径）仍高于 16 ms**，
剩余 `encode 16.18 + submit 15.03`。这两项与 12-06 t14p 真机报的 `encode 16 / submit 15`
同量级，属 GPU 侧；`submit` 在**第 2 帧**仍是同量级（11~12 ms @t14p），不是「首帧预热」
能消掉的东西。

## 四、截图对比（视觉不变）

两种测法，都是 2×、同页：

| 测法 | 产物 | 结果 |
|---|---|---|
| headless sway 3072×1920@2x 全屏截图（grim，6 s 稳态） | `docs/elegance/reports/pf-3/home-2x-{before,after}.png` | 两张 **sha256 相同**（`079bf9c6…6c5b`），像素逐点相等 |
| 离屏 CPU 光栅（`cargo run --example offscreen_pages`，1536×960@2x，20 帧） | 未入库，sha256 见下 | home / basic-input / items-repeater / settings **四页全部逐字节相同** |

离屏四页的像素 sha256（改前 = 改后）：

```
home            b148c179b69c6723…
basic-input     086f0d0cefd02d36…
items-repeater  015ab0a7ff46f4f5…
settings        59d79844a149daa0…
```

**为什么给两种**：合成器截图是「用户真看到的」，但 pane 展开动画的停点受墙钟影响 —— 2.5 s /
4 s 抓图时会停在 `p=0.998` 附近，侧栏右缘只差 1 个像素列（实测 254 / 245，稳态 230）。
6 s 稳态后连跑两次（改前 ×2 / 改后 ×2）四张图**完全一致**，证明那 1 px 是抓图时机，不是改动。
离屏快照没有合成器与动画时机，是「渲染结果」的确定性判据，所以两种都留。

acrylic 区域在无头会话里走 fallback 纯色（本机没有 Ether 合成器，sway 也没有
`ext_background_effect`），截图里侧栏就是 fallback 色 `#E6E6E6`（light）/ `#1F1F1F`（dark）——
与任务书「以 fallback 纯色比」一致。

> 截图固定 `KANESUMI_GALLERY_THEME=light`：默认（不设）时 Gallery 自持暗色、而外壳
> `apply_system_theme` 推给树的是亮色（无 Ether 配置），于是侧栏按暗色回退色画、页面按
> 亮色画，整窗不是同一主题。这是**既有**问题（见 §七），固定 light 只是让对比不受它干扰。

## 五、改动清单

| 文件 | 内容 |
|---|---|
| `kanesumi-harness/src/layers.rs` | 新命令 `LayerCommand::SetOpaqueRegion { region: Option<Rect> }`（内容坐标；`None` = 撤销）；`needs_composition_layer` 不含它；单测断言无合成图层管理器时也必须执行。 |
| `kanesumi-harness/src/platform/layers.rs` | 命令记账 + `apply_main_opaque_region`（出帧前、commit 之前下发；按值比较只重建一次 `wl_region`；内容坐标 + 外框内缩 → 表面坐标）。 |
| `kanesumi-harness/src/platform.rs` | 调用点；逐帧 `inc=` / `dmg_pct=` 采集；`KANESUMI_DAMAGE_TRACE=1` 损伤归因；`prewarm` 调用（帧计时之外）。 |
| `kanesumi-harness/src/perf.rs` | `FrameTiming.inc` / `dmg_pct` 字段与 `spike_line` 输出（`n/a` = 该路径不统计）。 |
| `kanesumi-harness/src/app.rs` / `tree_host.rs` | `App::prewarm` / `TreeApp::prewarm`（首帧前一次性预热钩子，默认空实现）。 |
| `kanesumi-harness/src/{testing,session_lock}.rs` | 新命令在两个非主表面宿主的兜底（不碰协议）。 |
| `kanesumi-controls/src/symbol.rs` | `Symbol::prefetch_icon(size_pt, scale)`：把该 Symbol 的图标光栅进缓存（后台线程用，幂等）。 |
| `kanesumi-controls/src/navigation_view.rs` | `PointerMove` 只在 Toggle 悬停态变化时重画；`has_visual_states() → false`。 |
| `kanesumi-controls/src/frame.rs` | `MetroFrame::has_visual_states() → false`。 |
| `kanesumi-element/src/tree.rs` | `KANESUMI_PAINT_TRACE=1`：单节点绘制 ≥1 ms 的归因行（`type_name` + 矩形 + 命令数）。 |
| `kanesumi-gallery/src/shell.rs` | 背板区域 = pane 实际矩形；不透明区域 = 内容区减侧栏（纯函数 `opaque_region` + 4 个单测）；`after_layout` 同步两个矩形；图标预热线程 + `prewarm` 汇合。 |
| `docs/API_SURFACE.txt` | 重新生成（新增 3 行：`Symbol::prefetch_icon`、`FrameTiming.inc`、`FrameTiming.dmg_pct`）。 |
| `docs/elegance/reports/pf-3/` | 截图两张（改前 / 改后，同为 468 KB，sha256 相同）。 |

## 六、还没做的 / 没验证的

1. **首帧 total ≤ 16 ms 未达成**：KWin/Vulkan 路径实测 32.70 ms，剩余
   `encode 16.18 + submit 15.03`。`encode` 的首帧一次性成本只定性到「约 12~14 ms 不随字形数
   线性增长」（第 1 帧 132 字形 16.18 ms vs 第 3 帧 47 字形 1.43 ms），没拆到具体调用点；
   图集纹理在 `with_surface` 已建，故不是建纹理。候选：首批 `write_texture` 的 Vulkan 暂存
   分配 / 首次绑定组。**没有做**，也没做 A/B。
2. **t14p 真机未跑**：本机全程 headless。t14p 的判门要调度者用同一闸门
   （不带 `--headless`）跑；本报告的「硬件量级」是用 KWin 虚拟后端 + Vulkan/lavapipe 近似
   的（首帧 encode/submit 16/15 与 12-06 t14p 报的 16/15 同量级，可作旁证，不是判据）。
3. **真 KWin 会话的亚克力观感未验证**：只跑了 `kwin_wayland --virtual`（lavapipe），
   验证的是**协议请求正确**（区域矩形逐帧正确）。模糊半径、tint、颗粒在真实 KWin + Intel
   GPU 上是否与 ac-1 既定观感一致，只能由真机会话截图判断。
4. **不透明区域的实际合成收益未量化**：`set_opaque_region` 是提示，收益是「合成器跳过其后
   的采样 / 混合」。headless sway 与 KWin 虚拟后端都没有暴露「跳过次数 / 省下的合成时间」，
   本报告只能证明请求正确、像素不变，不能给出省了多少 ms。
5. **分数倍率未预热**：图标预热只做 1.0 / 2.0 两档；1.25 / 1.5 / 1.75 仍走原按需路径
   （首次仍会付一次查找）。
6. **区域滞后一帧**：`pane_rect` 在 `after_layout` 同步，命令在**下一次** `update` 之后才发。
   窗口 resize / pane 展开动画期间，模糊与不透明区域比布局晚一帧（约 8 ms @120 Hz）。
   实测动画期间区域是逐帧跟随的（48→146→…→320），只是相位晚一帧。
7. **首帧有一次整窗模糊兜底**：第一条 `SetBackdrop` 发生在布局之前（`pane_rect=None`），
   模糊区域是整表面；下一帧就收到侧栏。那一帧内容区不透明，模糊不可见，但严格说
   「首帧不是侧栏模糊」。
8. **视觉对拍只覆盖 5 个页面**（home + 4 页离屏）。其余页面没逐页对拍；`offscreen_pages`
   支持逐页跑，需要时可全量补。
9. **clippy 未跑**：本机 `/home` 被其它工作树目标目录占满（100%），clippy 需要另建一套
   artifacts，磁盘不够。`rustfmt --check` 跑过：我改的文件与改前**hunk 数完全一致**
   （frame 7 / navigation_view 36 / tree 47 / platform 197 / layers 42 / shell 6），
   即没有新增格式漂移；仓库本身存在既有的 rustfmt 漂移，未顺手修。

## 七、范围外发现

1. **Gallery 默认主题与外壳推的主题不一致（既有）**：`GalleryV2::new` 按
   `KANESUMI_GALLERY_THEME`（缺省 dark）建主题并把它烘焙进控件（如侧栏 fallback 色），
   而外壳 `apply_system_theme` 在无 Ether 配置时推给元素树的是**亮色**。结果：侧栏暗、
   页面亮（白底黑字），整窗不是同一主题。本卡截图固定 `KANESUMI_GALLERY_THEME=light`
   规避，没有修。
2. **`has_visual_states()` 缺省跟随 `focusable()`** 对「整窗容器」是个陷阱：任何全窗口
   `focusable` 容器只要不覆写，就会在指针进出时重画整页。本卡只修了
   `MetroFrame` / `MetroNavigationView`；其它容器（`SplitView` / `TabView` 等若铺满窗口）
   可能有同类问题，未逐一排查。
3. **`kanesumi-gallery/src/frame.rs:6` 的 `MetroScrollView` 未使用导入**是既有告警，未顺手删。
4. **`SetOpaqueRegion` 目前只服务主表面**：数据结构上是「一条命令」，实现只对
   `self.surface` 生效；浮层 / 图层表面要支持时需要各自的 surface 句柄与坐标换算。

## 八、验收记录

| 命令 | 结果 |
|---|---|
| `cargo test -p kanesumi-harness -- --test-threads=1` | **EXIT=0**；`309 passed; 0 failed; 1 ignored` + 集成 1 / 3 / 2 全过。 |
| `cargo test -p kanesumi-gallery` | **EXIT=0**；lib 28（含本卡新增 4 个 `opaque_region` 单测）+ behavior_controls 18 + behavior_input 17 + nav 1。 |
| `bash scripts/perf/gate.sh pf-3 --headless` | **EXIT=0**；177 帧（驱动段内 166），四段 `scroll 95 / hover 7 / nav 14 / popup 50`；产物 `~/.local/state/kanesumi/perf/2026-12-06-pf-3/summary.md`。 |
| （加跑）`cargo test -p kanesumi-controls -p kanesumi-element` | **EXIT=0**；controls 1169 + element 各套件全过（含 `api_surface` 1 passed）。 |
| （加跑）`rustfmt --edition 2024 --check <改动文件>` | 改动文件的 hunk 数与改前一致（无新增漂移）。 |

改前基线（同一闸门，`main` = `4f7ca0e`）：`bash scripts/perf/gate.sh pf-3-before --headless`
→ `~/.local/state/kanesumi/perf/2026-12-06-pf-3-before/summary.md`，EXIT=0。

> 环境说明：两个 `cargo test` 是在 `CARGO_TARGET_DIR=/tmp/pf3/test-target` 下跑的
> （`/home` 当时 100% 满，链接器报 `ld terminated with signal 7 [Bus error]`）；gallery
> 那条另外加了 `CARGO_PROFILE_DEV_DEBUG=0`（tmpfs 只有 16 GiB，30 个 example + 测试
> 二进制的 debug info 放不下）。**命令行本身与任务书一致，没有改写、没有合并**，只是
> 环境变量指向了另一个目标目录、关掉调试符号。闸门用默认目标目录，release 增量构建。

## 九、需要你做的

1. **在 t14p 真机跑真门**（不带 `--headless`，120 Hz，KWin 会话）：

   ```bash
   bash scripts/perf/gate.sh t14p-pf3
   ```

   看三件事：hover 段 `dmg_pct` 中位数（判据 < 10%）、首帧 `scene` 是否也降到 1~3 ms、
   首帧 `encode` / `submit` 是否仍是 16 / 15 量级（决定下一步要不要动渲染器）。
2. **拍一张真机侧栏亚克力截图**：本卡只验证了模糊区域矩形，模糊观感要人眼确认
   （与 ac-1 的既有截图比）。重点看窗口右缘 / 内容区有没有被误糊。
3. **拍板是否继续追 ≤16 ms**：剩余成本在 `encode`（首帧一次性）与 `submit`（整幅 GPU 提交）。
   前者可以试「首帧前把图集绑定组 / 首批上传预热掉」，后者要减整幅提交或换呈现路径，
   都不是「挪出首帧」而是改渲染器，建议单独开卡。
4. **决定是否顺手修 §七-1 的主题不一致**（侧栏暗 / 页面亮）：它会让默认截图看起来「怪」，
   但与本卡三项无关，我没有扩大范围。

下一步：先在 t14p 跑 `gate.sh t14p-pf3` 并把 summary 回填 §三的同一张表；若首帧 `encode`
仍 ≥ 15 ms，再开「首帧图集预热」小卡（目标：把 12~14 ms 的一次性成本挪到
`renderer_ready` 之后、首帧之前）。
