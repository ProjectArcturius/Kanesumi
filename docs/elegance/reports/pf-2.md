# pf-2 · 非 Ether 合成器上不再 CPU 光栅整页图层（交付）

上位：`docs/elegance/reports/perf-1206.md` §二、§三-1。分支 `oc/pf-2`。
机器：RAIN-THINKPAD，Intel Core Ultra 5 225H，Arch Linux；KWin 6.8.3 在跑。
所有性能数字均为 **release**。

## 一、结论

1. **能力前置已落地**：外壳在首帧前把「有没有 `ether_composition_v1`」交给每棵元素树
   （`Tree::set_layers_supported(bool)`）。非 Ether 上转场直接到终值、合成滚动器一开始就不建，
   树此后不产出任何 `LayerOp::Create / ScrollerCreate`。
2. **外壳兜底已落地**：`manager.is_none()` 时 `process_layer_commands` 丢弃
   `Create / CreateScroller / SetContent / RealizeScroller`，记一次 warn，不建子表面、不光栅；
   `SetBackdrop` 照常执行。
3. **真机 release A/B 复现并消除了原缺陷**（headless sway 1.12，3072×1920@2x，非 Ether）：
   改前一次页面导航产出 2 帧 `surface=layer2147483648`（31.52 ms / 15.08 ms，各上传
   16,258,560 B）；改后同操作 **0 帧 layer、0 条 Unsupported warn**，25 帧主表面正常。
4. **弹层三项的结论与任务书前提不同**：`KANESUMI_ONE_CANVAS` 自 2026-10-11（f063dbe）起
   **缺省开启**，弹层缺省已经走 GPU 画布。CPU 回退确实超阈值（首帧 11.9~22.4 ms，悬停
   最多 8.2 ms），GPU 默认按 `ether-harness-frames.log` 的 `total_ms` 全部达标（首帧 ≤1.39 ms，
   悬停 ≤0.60 ms）。本次**不改弹层行为**，只修正了两处「恒为 CPU」的过期注释；GPU 渲染器
   创建 13 ms/次在 `total_ms` 之外，是本报告暴露的新问题（见 §六）。

## 二、改了什么

### 2.1 元素树：能力前置

- `kanesumi-element/src/tree.rs`
  - `Tree` 新增 `layers_supported: bool`（缺省 `true`，Ether 路径逐字不变）。
  - `set_layers_supported(false)`：按 `on_layer_unsupported` 的终态撤掉进行中转场
    （节点回主场景自然位置、保持可见），作废挂起起始命令，撤掉全部手工图层与滚动器，
    并通知控件 `on_scroller_disabled` 回自绘。
  - `set_layer(_, true)` / `set_scroller(_, true)` 在能力为假时直接拒绝；`sync_layers`
    早退，保证任何路径都不再产出建层命令。
- `kanesumi-element/src/transitions.rs`
  - `play_one` 在能力为假时不 `set_layer`、不挂动画，返回 `serial = 0` 的句柄；
    节点留在主场景，视觉终值 = 原位、完全不透明（与 `on_layer_unsupported` 一致）。
- `kanesumi-harness/src/tree_host.rs`
  - `on_capabilities` 把 `caps.composition_layers` 下发给主树与全部浮层树。
- `kanesumi-harness/src/platform.rs`
  - `Shell::new` 用**实际绑定结果** `comp.manager.is_some()` 修正
    `caps.composition_layers`（全局在但 bind 失败也按无管理器回落）。
- `kanesumi-harness/src/capabilities.rs`
  - 同步字段说明：这一位表示「可用」，不再只是「全局在」。

### 2.2 外壳兜底

- `kanesumi-harness/src/layers.rs`
  - 新增 crate 内 `LayerCommand::needs_composition_layer()`，只认
    `Create / CreateScroller / SetContent / RealizeScroller` 四类。
- `kanesumi-harness/src/platform/layers.rs`
  - 无管理器时先过滤再执行；只有真的丢弃了命令才记一次 warn 并回报
    `LayerEvent::Unsupported`。背板命令不受影响。
  - 行为差异：仅有 `SetBackdrop` 的批次不再误报「不支持图层」。这是有意收紧，
    与「背板走 `ext_background_effect`、与合成图层无关」一致。

### 2.3 弹层注释纠偏（无行为变更）

- `platform/popups.rs`：`ensure_popup_renderer` 的注释原写「缺省（开关关）维持 CPU」，
  与 2026-10-11 起的缺省相反；改为「一张画布缺省开 → GPU；显式 0 或 GPU 不可用才 CPU」。
- `tree_host.rs`：`FloatingTree` 的「恒为 CPU 光栅 + 局部提交」同样过期；改为
  「按 `choose_renderer` 选 GPU/CPU，两条路径都按 damage 局部提交」。

## 三、release A/B：原缺陷消失

场景：非 Ether 合成器（headless sway 1.12，输出 3072×1920、scale 2），
`KANESUMI_GALLERY_PAGE=combo-box`，点击侧栏「集合」触发 `MetroFrame` 导航转场，
`KANESUMI_FRAME_TRACE=1` 落 `ether-harness-frames.log`。

| 二进制 | `surface=layer*` 帧 | 首帧 total | up_bytes | Unsupported warn |
|---|---:|---:|---:|---:|
| 改前（`kanesumi-gallery-baseline`，本卡改动前构建的 release） | 2 | 31.52 / 15.08 ms | 16,258,560 / 帧 | 1 |
| 改后（本分支 release） | **0** | — | — | **0** |

改后主表面日志仍有 25 帧（与改前同量级），说明不是「把导航关掉」；只是不再建
`wl_subsurface`、不再 CPU 光栅整页、不再上传 16 MB。

## 四、弹层三项（release，2x）

口径：`ether-harness-frames.log` 的 `surface=popup` 行 `total_ms`；首帧 = 弹层打开后第一行，
悬停帧 = 指针移入各行后的后续行。CPU 列用 `KANESUMI_ONE_CANVAS=0` 强制旧路径；
GPU 列用当前缺省（一张画布开）。

| 弹层（Gallery 页 / 控件） | 首帧 CPU | 悬停 CPU | 首帧 GPU | 悬停 GPU |
|---|---:|---|---:|---|
| ComboBox 下拉（`combo-box` / `MetroSelectorFlyout`） | 20.87 ms | 4.75、8.22 ms | 0.50 ms | 0.21、0.08 ms |
| 菜单（`drop-down-button` / `MetroDropDownButton → MenuFlyout`） | 11.86 ms | 0.91、1.57、1.47、1.15、5.16、1.96 ms | 0.41 ms | 0.08、0.09、0.09、0.60 ms |
| 浮出类弹层（`content-dialog` / `MetroDialog` 模态弹层） | 22.43 ms | 1.19~1.90 ms | 1.39 ms | 0.08~0.10 ms |

判定与动作：

- CPU 路径首帧三项全部 >4 ms；ComboBox 与菜单的部分悬停帧 >2 ms。按任务书阈值，
  应走 GPU —— 而当前缺省已经是 GPU，不需要再改代码。
- GPU 路径按同一 `total_ms` 口径全部满足（首帧最大 1.39 ms、悬停最大 0.60 ms）。
- 未把 `KANESUMI_ONE_CANVAS=0` 的显式 CPU 回退强行改回 GPU：那是用户/排障显式选择，
  且 GPU 初始化失败时也只能回退 CPU。

**首帧口径的缺口（必须说清）**：`ensure_popup_renderer` 的创建/预热耗时不在
`total_ms` 内。实测每次弹层打开都会重新创建 renderer：

| 路径 | renderer 创建 | 首个 `total_ms` | 含创建的首开 |
|---|---:|---:|---:|
| GPU（缺省，ComboBox 首开 / 重开） | 13.47 / 13.67 / 13.09 ms | 0.50 / 0.34 / 0.34 ms | 13.43~14.01 ms |
| CPU（`ONE_CANVAS=0`，ComboBox） | 0.01 ms | 18.23~20.87 ms | 18.24~20.88 ms |
| GPU（菜单 / 对话框，只记帧） | 未单独计时 | 0.41 / 1.39 ms | 未计 |

所以「按 frames log 判」GPU 达标；「按用户实际等首帧」ComboBox 首开约 13.4~14.0 ms，
仍超过 4 ms。菜单 / 对话框的 renderer 创建未单独计时，不能把 ComboBox 的 13 ms
外推到它们。这是本次**没有做**的优化（见 §六），不是把数字藏起来。

## 五、测试与验证

- `cargo test -p kanesumi-element` → exit 0；286 个测试通过（含新增 3 个转场能力测试、
  2 个滚动器能力测试；1 个 doctest ignored）。
- `cargo test -p kanesumi-harness -- --test-threads=1` → exit 0；315 个通过、1 ignored。
- `cargo test -p kanesumi-gallery` → exit 0；55 个通过。
- `cargo clippy -p kanesumi-element -p kanesumi-harness -p kanesumi-gallery --all-targets`
  → exit 0；告警均落在本次未改的既有行（树 / 平台旧代码），改动行无新增告警。
- 回归测试覆盖：
  - `set_layers_supported(false)` 后导航：本帧及后 3 帧无 `Create`，节点可见、矩形不变、
    图层视觉终值 `(0,0), 1.0`。
  - 连续两次导航：两次都无 `Create / ScrollerCreate`。
  - `set_layers_supported(true)`：仍照常建层（防「一律不建层」的假修复）。
  - 能力撤销时已有滚动器发 `Remove`，之后不再建。
- `docs/API_SURFACE.txt` 更新 2 行：本次新增的 `set_layers_supported`，以及基线里
  本来就漏记的 `damage_skips_frame`（见 §六 范围外）。

## 六、偏离与未做

1. **「浮出控件」的替代**：Gallery 没有 `menu-flyout` 页面；`command-bar-flyout` 是页内
   自绘节点（`tree.insert(slot, …)`），不产生弹层表面。故第三项改用同页可用的
   `content-dialog` 模态弹层。真正的 `MenuFlyout` / `CommandBarFlyout` 弹层表面未量。
2. **测量用的临时代码未入库**：为让 Gallery 在非 Ether 下开出真实 popup，测量时临时
   把顶条高度设为 900、放置区设为整表面，并用仓库外 C 程序
   （`zwlr_virtual_pointer_v1`）注入指针；测完已全部撤销。最终树中 grep 无
   `KANESUMI_GALLERY_LAYER_HEIGHT / KANESUMI_POPUP_FULL_BOUNDS / KANESUMI_POPUP_XDG`
   等测量钩子。
3. **Ether 真机路径未跑**：Ether 上 `layers_supported` 缺省 `true`，既有 true 路径测试
   全过；但没有在 Ether 合成器上实跑转场（本机没有 Ether 会话）。属「未验证」，
   不是「已验证行为不变」。
4. **GPU renderer 首开 13 ms 未优化**：要压到 4 ms 需要跨弹层复用/预建 renderer 或
   共享管线缓存，超出本卡「改走 GPU 画布」的范围；默认已走 GPU，故未动。
5. **KWin release 未直接量**：perf-1206 的 12-05 数字是 KWin debug；本次 A/B 在
   headless sway（同样没有 `ether_composition_v1`）取 release 数字。KWin 上 release
   的 layer 代价未复测。
6. **范围外发现**：`damage_skips_frame` 在基线 main 已存在但 API 快照未记，更新快照
   时一并带入；它不是本卡改动。

## 七、需要你做的

- 拍板是否值得为「弹层首开含 renderer 创建」做优化（目标 <4 ms）；若做，建议单开一卡，
  在 `ensure_popup_renderer` 做共享管线缓存或 renderer 池。
- 确认「浮出控件」是否必须指 `MenuFlyout` / `CommandBarFlyout` 的弹层表面；若是，
  Gallery 需要一个能真正 `open_popup` 的演示页，或改用 Ether TopBar 应用复测。
- 用 pf-1 的闸门在 t14p 取最终判门数字（本卡只负责非 Ether 路径的 release 证据）。

## 八、下一步

提交本分支（一个 `perf(element/harness)` 提交），交调度者审阅；合入前若接受
§七 第一条，再单独评估弹层 renderer 复用。
