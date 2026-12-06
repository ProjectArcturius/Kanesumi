# pf-2 · 非 Ether 合成器上不再 CPU 光栅整页图层

上位：`docs/elegance/reports/perf-1206.md` §二、§三-1。分支 `oc/pf-2`。与 pf-1 并行；判门数字由调度者用 pf-1 的闸门在 t14p 取。
用户裁定 2026-12-06：一律 release；需要强效优化。

## 现状（已读代码确认）

- 转场（`kanesumi-element/src/transitions.rs` `play_one`）先 `set_layer(id, true)`，树随后发 `LayerOp::Create` + `Content`。
- 外壳 `platform/layers.rs` `process_layer_commands`：合成器没有 `ether_composition_v1` 时**先**回报一次
  `LayerEvent::Unsupported`，**然后照样执行本批命令**——建 `wl_subsurface`、用 CPU 光栅整页内容、上传。
  `unsupported_reported` 只防重复回报，树侧没有「图层不可用」的持久状态，所以**之后每次导航都再建一次**。
- 12-05 KWin 日志：`layer2147483648` 20 帧，每帧光栅 351~427 ms、提交 79~126 ms、约 16 MB 上传（debug）。
  release 代价未量，但它是整页 2x CPU 光栅，无论多少都不该存在。

## 做什么

1. **能力前置**：外壳在首帧之前（registry 首轮 roundtrip 后）就知道有没有 `ether_composition_v1`，把结论交给树：
   `Tree::set_layers_supported(bool)`（或等价、名字照现有风格）。不支持时：
   - 转场不建图层，直接到终值（与现有 `on_layer_unsupported` 的终态一致：节点回到主场景自然位置、可见）；
   - 合成滚动器一开始就不建（`disable_all_scrollers` 的效果前置），不是等第一次失败再撤；
   - `Tree` 不再产出任何 `LayerOp::Create / ScrollerCreate`。
2. **外壳兜底**：`manager.is_none()` 时 `process_layer_commands` 丢弃 `Create / CreateScroller / SetContent / RealizeScroller`
   （记一次 warn），不建子表面、不光栅。背板命令（`SetBackdrop`，走 `ext_background_effect`）不受影响。
3. **浮层 / 弹层光栅量一次**：`tree_host.rs` 里浮层树「恒为 CPU 光栅 + 局部提交」。用 release 在 2x 下量
   ComboBox 下拉、菜单、浮出控件三种弹层的首帧与悬停帧（`ether-harness-frames.log` 的 `surface=layer*` / `popup` 行）。
   首帧 > 4 ms 或悬停帧 > 2 ms 的，改走与主表面同一个 GPU 画布（`SurfaceRenderer::with_context`，弹层已有
   `renderer` 字段的路径照抄）；没超的在报告里给数字，不改。
4. Ether 上（有 manager）行为**一字不变**：转场仍走合成器图层动画。

## 回归测试（必须能抓住原缺陷）

- 元素树：`set_layers_supported(false)` 后播放导航转场 → 本帧及之后 `take_layer_ops()` 不含 `Create`；节点终值正确。
- 同上，连续两次导航 → 两次都不建层（原缺陷是第二次照建）。
- `set_layers_supported(true)` 的既有转场测试全部不改、照过。

## 禁止

- 不改转场时长 / 曲线 / 终值语义；不改 Ether 路径；不改既有测试断言（铁律 2）。
- 不新增依赖。不以「关掉转场」代替修复。

## 验收

- `cargo test -p kanesumi-element`
- `cargo test -p kanesumi-harness -- --test-threads=1`
- `cargo test -p kanesumi-gallery`
- 报告 `docs/elegance/reports/pf-2.md`：改了什么、弹层三项的 release 数字（改前 / 改后）、偏离与未做
