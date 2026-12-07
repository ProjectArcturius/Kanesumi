# dc-6 · V34：ListView / GridView 的 Entrance 首帧空白

分支 `oc/dc-6`。代码提交：

- `ba4328a` `fix(harness): 图层完成回报回树并让离屏快照结算入场。`
- `12e6708` `test(controls): 钉住 ListView 入场首批项的稳态可见性。`
- `a4cfa99` `fix(gallery): list-view / grid-view 恢复默认入场。`

证据目录：`.oc/out/dc-6/`（未入库，按守则 13）。快照：`~/.local/state/kanesumi/dc-6/*.png`。

## 一、结论

**V34 的根因不在 `list_view_control.rs` 的 realize / invalidate。** realize 插入的新壳
既登记了损坏、也进了主 Scene；真正的丢失发生在 **Entrance 的合成图层**：

1. `ListView::realize` 对每个新壳调 `ctx.play_transition(.., Entrance, ..)`；
2. 元素树把壳标成合成图层（`Tree::set_layer(id, true)`），按设计**图层子树不进主 Scene**，
   内容只经 `LayerOp::Content` 交给合成器；
3. `TreeHost::on_layer_event` 把图层 id 还原成了节点 id，却只把滚动器事件交给树；
   `Done` / `Cancelled` 只转给 App，Gallery 的 App 回调只处理背板事件 —— 树等不到这次
   转场的完成回报，静止项的图层不会撤销；
4. 离屏快照没有合成器：不消费图层命令、也不会有人发 `Done`。于是 20 帧后主 Scene 里
   仍然没有这批项，PNG 卡片空白。

`with_entrance(false)` 之所以能规避：它跳过 `play_transition`，壳留在主 Scene，不建图层。

修复落在 `kanesumi-harness`（转场生命周期）与 `kanesumi-harness::snapshot`（离屏合成器
替身），并把两个页面的 `with_entrance(false)` 去掉。**`kanesumi-controls/src/list_view_control.rs`
一行未改** —— 没有发现该文件需要修的缺陷，硬改只会掩盖真因（判据见 §二、§三）。

## 二、损坏追踪证据

### 2.1 增量插入、Entrance 关闭：新壳确实登记了损坏

夹具：先出一帧空树，再插入 6 行 `ListView`（400×240），`entrance=false`，插入后逐帧读
`FrameOutput.damage / full / painted / scene`（日志 `.oc/out/dc-6/incremental-insert.log`）。

| 帧 | full | damage | 主 Scene 命令 | 项文字 | painted |
|---|---|---|---|---|---|
| 插入帧 | false | `Some(12, 9, 26.685×222)` | 34 | **6** | 6 |
| 下一帧 | false | `None` | 34 | 6 | 0 |

即使把 `set_damage_cull(true)`（线上 CPU 局部帧的剔除口径）打开，结果仍是 34 条命令 /
6 条项文字。damage 宽度只有 26.685 逻辑像素，因为新壳本身不画底、只有可见内容（图标 / 文字）有墨；
空白行宽不产生像素，不需要更大损伤。**「realize 插入新壳时未登记损坏」不成立。**

### 2.2 增量插入、Entrance 开启：full 帧里主 Scene 仍然没有项

同一夹具、`entrance=true`：

| 帧 | full | damage | 主 Scene 命令 | 项文字 | 图层 Create / Content / Animate |
|---|---|---|---|---|---|
| 插入帧 | **true** | `None` | 4 | **0** | 6 / 6 / 6 |
| 下一帧 | false | `None` | 4 | 0 | 0 / 0 / 0 |

`set_layer` 自己请求了整幅重绘（`full=true`），所以也不是「登记了但被后续重排覆盖」。
项文字在 6 条 `LayerOp::Content` 的 Scene 里，主 Scene 按图层规则剔除了整棵子树。

### 2.3 Gallery 页首帧：15 个图层、主 Scene 0 条项文字

`KANESUMI_PAINT_TRACE=1` + 逐帧打印（`probe-list-view-defect.log`；该页三个示例共 15 项）：

```
frame=01 damage=None cmds=84 main_hits=0 layer_hits=6 layer(create=15 destroy=0 anim=15)
frame=02 damage=Some(0,0 320x630) main_hits=0 layer_hits=0 layer(create=0 destroy=0 anim=0)
frame=20 damage=Some(0,0 0x0)    main_hits=0 layer_hits=0 layer(create=0 destroy=0 anim=0)
```

`main_hits` = 主 Scene 中首批文件名 / 应用名的文字条数；`layer_hits` = 本帧
`LayerCommand::SetContent` 里的同类文字条数。第 1 帧 6 条全在图层内容里，主 Scene 一条也没有；
之后主表面 damage 归零（动画由合成器推进，客户端主表面不动），所以 20 帧后仍是空白。

`KANESUMI_PAINT_TRACE=1` 本身没有输出（没有单节点 ≥1 ms），逐帧数据来自
`FrameOutput`，不是环境变量的输出。

### 2.4 真机 `KANESUMI_DAMAGE_TRACE=1`

在现有 Wayland 会话跑 `KANESUMI_GALLERY_PAGE=list-view KANESUMI_DAMAGE_TRACE=1` 7 秒
（`platform-damage-trace.log`），只有 3 条损伤记录：

```
damage_trace rect=None chrome_dirty=false target_valid=false size=960x720
damage_trace rect=Some(0,0 960x720) chrome_dirty=false target_valid=true  size=960x720
damage_trace rect=Some(0,0 960x720) chrome_dirty=false target_valid=true  size=960x720
```

首帧目标未就绪 → 整幅；随后两帧也是整幅。**没有出现「卡片区域外」的局部损伤**，也就没有
「新壳被漏掉」的 damage 矩形。主表面随后停更，与「无图层回退下 Entrance 首帧即到终值、
之后没有变化」一致。

本机合成器（`WAYLAND_DISPLAY=wayland-1 wayland-info`，487 个 global）**没有
`ether_composition_manager_v1`**：真机生产路径由 `on_capabilities` 把
`layers_supported` 置 false，Entrance 按框架回退直接到终值、不建图层 —— 所以真机 trace
只有整幅帧，也不会出现空白。离屏 `TreeHost` 从不接收 capabilities，`Tree::new` 默认
`layers_supported=true`，于是快照里建了没人合成的图层。**V34 的可见形态因此只在离屏出现；
真机在支持图层的合成器（Ether）上则表现为图层不结算、静态项长期留在子表面。**

### 2.5 三个假设的裁决

| 假设 | 裁决 | 证据 |
|---|---|---|
| realize 插入新壳时未登记损坏 | **否** | §2.1 插入帧 damage 非空、Scene 有 6 条项文字 |
| 登记了但被后续重排覆盖 | **否** | §2.2 插入帧 full=true 仍无项；§2.4 真机全幅 |
| 项在合成图层、离屏无人合成 / 无人回报 Done | **是** | §2.3 图层内容 6 条、主 Scene 0 条；§三 |

## 三、根因

### 3.1 图层是 Entrance 的设计实现，不是意外

`Tree::play_transition` → `play_one` 在 `layers_supported` 时调 `set_layer(id, true)`，随后
发 `LayerOp::Create` / `Content` / `Animate`。`Tree::compose` 对图层根直接 `return`，图层
内容只在 `sync_layers_inner` 里组进自己的 Scene。因此「节点级 `painted` 有 6 条文字命令，
合成 Scene 里没有它们」是**预期行为**：那 6 条在图层内容里。

### 3.2 `TreeHost` 没有把 `Done` / `Cancelled` 交给树

`TreeHost::on_layer_event` 的注释写「树图层的事件交给所在那棵树、并带上节点 id」，实际
`match` 只处理 `ScrollerOffset` / `ScrollerState`；`Done` / `Cancelled` 落到 `_ => {}`，
之后只调 `self.app.on_layer_event(..)`。Gallery 的 `on_layer_event` 只认背板事件，其余
直接 `return`。于是这批静止项的 `Tree::transitions` 没有结算路径，`set_layer(id, false)` 不会发生
（节点被删除 / 滚出可视区时 `sync_layers_inner` 会移除图层，但入场后不动的项不会）。

这不是 V34 才出现的：在线合成器上这些图层会一直留着（视觉上仍被合成器显示，但节点已不在
主表面，且图层泄漏）；离屏则直接表现为空白。

### 3.3 离屏快照没有合成器

`snapshot::render_png` 只做 `App::update` → `render_into` → `CpuRenderer::render`：
不取 `App::take_layer_commands`，不模拟 `Done`，也没有图层合成。所以即使 3.2 修好，
离屏仍然等不到完成回报 —— 两个缺口都要补。

## 四、修复

### 4.1 `kanesumi-harness/src/tree_host.rs`

在 `on_layer_event` 的节点分支把 `Done` / `Cancelled` 转成
`Tree::on_layer_event(wid, serial, LayerOutcome::{Done,Cancelled})`。树据此撤层、置
`full_repaint`，下一帧整幅重拼把内容送回主 Scene。滚动器事件路径不变。

### 4.2 `kanesumi-harness/src/snapshot.rs`

`render_png` 兼作最小合成器：

- 每帧 `app.take_layer_commands()`，记录 `Animate` 的 `(LayerId, serial, now + delay + duration)`；
- 帧循环结束后等到最晚的完成时刻（上限 2 s，防止异常长动画挂死；Entrance 570 ms 远低于上限），
  逐个回报 `LayerEvent::Done { id, serial }`；
- 再出一帧：树撤层后整幅重建主 Scene，CPU 光栅写进同一缓冲。

**没有改 Entrance 参数**：时长仍是 300 ms、逐项错位仍是 30 ms（回归测试钉住，见 §五）。
离屏只取终态，不合成动画中间帧 —— 这点在 §八明说。

### 4.3 Gallery 两页

`list-view` / `grid-view` 删除全部 `with_entrance(false)`，恢复控件默认入场；页头注释改成
「默认 Entrance + 离屏由 `render_png` 结算」。项数、内容、布局未动。

### 4.4 为什么没改 `list_view_control.rs`

- realize 的 `ctx.insert_child` 会 `invalidate_measure(parent)` + `invalidate_paint(parent)`，
  新节点自身 `needs_paint=true` 入待绘队列；绘制时 `paint_node` 把新 `painted_bounds` 计入
  damage（§2.1 实测）。
- Entrance 开启时 `set_layer` 主动请求整幅重绘（§2.2 实测），damage 更不可能漏。
- 在该文件里加「额外 invalidate」只会增加重绘，不能改变图层子树不进主 Scene 的事实。

## 五、回归测试（红 / 绿）

新增：

| 测试 | 位置 | 断言 |
|---|---|---|
| `entrance_keeps_first_batch_visible_and_matches_no_entrance_terminal` | `kanesumi-controls/tests/list_view_entrance_visible.rs` | Entrance 开启：6 个图层、时长 300 ms、错位 0/30/…/150 ms；图层内容 6 条项文字；模拟 Done 后跑满 20 帧，主 Scene 6 条项文字；与 `with_entrance(false)` 终态**逐像素相等**（`CpuRenderer`，420×240@1x） |
| `compositor_done_releases_transition_layer` | `kanesumi-harness/src/tree_host.rs`（tests） | `Done` 前节点是图层、主 Scene 无单块；`Done` 后 `is_layer=false`，下一帧主 Scene 恢复单块 |
| `entrance_layer_settles_before_png` | `kanesumi-harness/src/snapshot.rs`（tests） | `render_png` 20 帧后 PNG 中心像素 alpha>0；App 收到 Done |

红（临时删掉 `Done` 转发，`.oc/out/dc-6/red-*.log`）：

```
snapshot_test_exit=101
thread 'snapshot::tests::entrance_layer_settles_before_png' panicked:
终态主场景应有入场项（修复前此像素为透明，V34）
tree_host_test_exit=101
thread 'tree_host::tests::compositor_done_releases_transition_layer' panicked:
Done 必须撤层
```

绿（恢复后，`.oc/out/dc-6/green-*.log`）：

```
test result: ok. 1 passed; 0 failed; ... finished in 0.54s   # snapshot
test result: ok. 1 passed; 0 failed; ... finished in 0.24s   # tree_host
```

说明：controls 那条测试在修复前也会绿（它直接调 `Tree::on_layer_event`，不经过
`TreeHost`），所以它守的是「控件参数 + 终态像素」，**不是** V34 的红绿判据；真正的红绿
是 harness 两条测试与 §七的端到端快照命令。

## 六、终态像素对比

方法：临时给两页加回 `with_entrance(false)` 另存基线（不入库），恢复后用同一命令重拍；
`Pillow` 逐像素比较 `dc-6` 与基线。card 区域逻辑 520×240（list）/ 520×184（grid）@ (140,264)。

| 图 | 差异像素 | 墨迹像素（card 区域） | 背景 |
|---|---|---|---|
| `list-view/light` | **0** / 2 419 200 | 9 234 | (242,242,242) |
| `list-view/dark` | **0** / 2 419 200 | 10 836 | (23,23,23) |
| `grid-view/light` | **0** / 2 419 200 | 5 477 | (242,242,242) |
| `grid-view/dark` | **0** / 2 419 200 | 3 352 | (23,23,23) |

四张图均有内容，不是空白页。`dc-6-off/`、`dc-6-off-dark/` 是基线目录（未入库）。

## 七、验收命令

全部在 `/home/rain/kt/dc-6` 原样执行：

| 命令 | 结果 |
|---|---|
| `cargo test -p kanesumi-controls` | exit 0；1292 passed / 0 failed（含新回归测试） |
| `cargo test -p kanesumi-gallery` | exit 0；156 passed / 0 failed |
| `cargo clippy --workspace --all-targets` | exit 0；**163** warnings / 0 errors；改动文件 0 warning |
| `KANESUMI_SNAPSHOT_DIR=... KANESUMI_SNAPSHOT_SCALES=2 ... offscreen_pages` | exit 0；4 张 1920×1260 |

日志：`.oc/out/dc-6/accept-{controls,gallery,clippy}.log`。

补充：`cargo test -p kanesumi-harness` exit 0（340 lib + 集成全绿），证明 `Done` 转发没有
破坏既有图层 / 滚动器测试。

## 八、没做的 / 没验证的

- **没改 `list_view_control.rs`**（理由 §4.4）。任务书指定的修改点与实测根因不符，这里
  按实测改；没有为了「看起来照做」而加无效失效。
- **离屏没有合成动画中间帧**：`render_png` 等动画走完再取终态，所以快照证明的是终态，
  不是入场过程每一帧的像素。入场参数由控件测试钉住（300 ms / 30 ms 错位）。
- **真机 Done 后的视觉未人眼确认**：只跑了 7 秒 `DAMAGE_TRACE`，没有在合成器上逐帧看
  「撤层 → 主表面重拼」是否有一帧闪烁。理论上同一提交周期内完成；未验证。
- **GridView 没有单独控件级回归测试**：它与 ListView 共用 `list_view_control.rs` 的
  realize / Entrance 路径，由端到端快照命令覆盖；没有另写 6 磁贴的像素对比测试。
- **`LayerEvent::Unsupported` 的运行期回退未动**：启动能力由 `on_capabilities` 落
  `set_layers_supported`；若合成器在运行期才回 Unsupported，`TreeHost` 仍不会把树切到
  无图层路径。属范围外，已登记在 §九。
- **clippy 依赖资产子模块**：本 worktree 的 `assets/kanesumi-assets` 未初始化，
  `kanesumi-anim/tests/tokens_match_assets.rs` 的 `include!` 直接编译失败。为跑通验收，
  从 Ether 检出的**同一 pinned commit** `b05370d` 复制了
  `generated/rust/tokens_generated.rs`（未改内容、未入库）。没有它 clippy 会在编译期
  失败而不是「告警 163」。

## 九、范围外发现

- `TreeHost::on_layer_event` 对 `LayerEvent::Unsupported` 仍只调 App，不调
  `tree.set_layers_supported(false)`；运行期失去图层能力时可能留下无法结算的图层。
- `kanesumi-gallery/src/pages/home.rs` 与 `cards.rs` 仍有 `with_entrance(false)`。快照路径
  修好后它们也可以恢复默认入场，但不在本任务范围。
- `assets/kanesumi-assets` 在本次 worktree 未初始化；CI / 新 worktree 跑
  `cargo clippy --workspace --all-targets` 前需要 `git submodule update --init`。
- 真机 7 秒只出了 3 帧主表面：Entrance 期间主表面停更是图层设计的正常表现，但意味着
  「主表面帧数」不能用来判断入场是否在跑。

## 十、需要你做的

- 审阅并合入三个提交；合入后把 `docs/VISUAL_ISSUES.md` V34 标 ✅ 并写 commit 短 hash
  （本次未改该表，避免工人越权改审计状态）。
- 若要人眼确认，查看 `~/.local/state/kanesumi/dc-6/` 四张 PNG；我只做了像素断言与计数。
- 决定是否另开卡处理 §九 的 `Unsupported` 回退与 home / cards 的入场恢复。
- 验收环境请先初始化 `assets/kanesumi-assets`，否则 clippy 会在生成物 `include!` 处失败。

## 下一步

先在合入前跑一次 `cargo test -p kanesumi-harness` 与四张快照的像素对比；合入后另开一张
小卡清掉 `home` / `cards` 的 `with_entrance(false)`，并补 `LayerEvent::Unsupported` 的
运行期回退测试。
