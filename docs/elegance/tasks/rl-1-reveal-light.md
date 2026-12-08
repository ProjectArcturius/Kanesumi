# rl-1 · Reveal：取证 + 渲染能力（指针光源照亮边框与底）

> 上位：Ether `docs/DECISIONS_2026-12-08.md` §1–§2（桌面转 Fluent 1；Reveal 进 0.2.0）；正典 Ether
> `docs/KANESUMI_DESIGN.md` §Ⅲ-5「深度：以光与材质暗示 Z」。下游：rl-2（控件默认样式接线 + Gallery Reveal 页）。
> **本卡只做能力，不改任何控件的默认外观。**

## 一、是什么

Reveal 是 Win10 1709 起的 Fluent 1「光」：一盏悬在平面上方、跟着鼠标走的聚光灯，照亮附近控件的边框（border light）
与指针下控件的底（hover light）；按下时光收拢再放开（press light）。平片本身不变，Z 由光源高度暗示。
一手源里光源位置就是 `pointer.Position + Vector3(0, 0, SpotlightHeight)`（`RevealHoverLight.cpp:149`）。

## 二、R0 取证（先做，写完再动代码）

产出 `docs/research/reveal/README.md`：每个数一行，`名称 | 值 | 源文件:行号 | 原文`。**不凭记忆补数**，源里找不到写「未在源中」。
源（t14p 上，参考仓 commit `ac13413`，2024-09-12；只读，不复制进仓）：

```
R=/home/rain/projects/Arcturius/Ether/shared/kanesumi/reference/microsoft-ui-xaml/dev
$R/Lights/RevealHoverLight.cpp / .h      悬停光、按下光状态表（sc_revealHoverSpotlightStates / sc_pressSpotLightStates）、
                                          c_HalfDuration、外锥角表达式（含 Clamp 16..512、+12、高度 256 的那一版）
$R/Lights/RevealBorderLight.cpp / .h     边框光状态（s_revealBorderSpotlightState / …Wide）
$R/Lights/SpotLightStateHelper.h         状态切换与过渡
$R/Lights/MaterialHelper.cpp             光与刷的挂接、何时启用（指针类型、透明效果开关、高对比）
$R/Materials/Reveal/RevealBrush.cpp      合成效果链（SceneLightingEffect、ArithmeticComposite、Ambient 取值）
$R/Materials/Reveal/RevealBrush_rs*_themeresources*.xaml   RevealBorderBrush / RevealBackgroundBrush 各键的颜色、不透明度、Fallback
$R/Materials/Reveal/TestUI/*.xaml        五个示例页（Basic / Color / Fallback / List / Markup），rl-2 的 Gallery 页照它
```

必须答清：
1. 悬停光、按下光、边框光的全部状态参数（强度、颜色、内外锥角或其表达式、光源高度、衰减）与状态间时长、缓动。
2. 效果链怎样把光叠到底色上（加法 / 乘法 / 环境光多少），边框与底分别怎样。
3. 什么时候**没有**光：触摸指针、关闭透明效果、高对比、窗口失活、指针离开窗口。逐条给源码行。
4. 暗 / 亮 / 高对比三套里 Reveal 刷的取值（颜色 + 不透明度 + Fallback）。
5. **哪些 Win10 默认控件样式用了 Reveal 刷**：在 `$R` 里 grep `*_v1.xaml` 与 `*_rs*_themeresources*.xaml` 中引用
   `Reveal` 的键（已知有 MenuFlyout / NavigationView / TreeView / CalendarView / MediaTransportControls /
   RadioMenuFlyoutItem），逐控件列「状态 → 刷」。ListViewItem / Button 等 OS 控件的映射在 Windows SDK
   `themeresources.xaml`（本卡期间 Windows 不在），先查 `docs/research/2026-09-22_uwp_constants.md` 与
   `docs/CONTROL_SPEC.md` 已摘的 `*Reveal*` 键，查不到的标「待 Windows 补核」。这一节是 rl-2 的输入。
6. Reveal Focus（焦点光）在桌面是否默认开启（`FocusVisualKind` 缺省值），只记事实，不实现。

## 三、R1 渲染能力

1. **场景原语**（`kanesumi-canvas`）：新增 Reveal 命令（边框与底两种，形参由 R0 定：矩形、厚度、底色、光色等），
   **光源参数不进命令**——指针位置与光状态是每帧的独立输入，指针移动不得重建 Scene。接线照 `SceneCommand::Shadow`
   的全路径（`elevation.rs` / `scene.rs` / `kanesumi-render/src/canvas_v2.rs` + `shaders.wgsl.rs` / `cpu_raster.rs` /
   `kanesumi-harness/src/platform/layers.rs` / `tree_host.rs` / `testing.rs`）。
2. **光照计算**（`kanesumi-render`）：GPU 着色器按 R0 公式逐像素算聚光（光源在平面上方高度 h、内外锥角、衰减）；
   `cpu_raster.rs` 同语义实现。两者同一夹具逐像素对比，差异写进报告。
3. **光状态机**（harness）：`platform.rs` 已有 `pointer_pos`；补指针类型（鼠标 / 笔 / 触摸）。悬停进出、按下松开的
   过渡用 Sokuou（`kanesumi-anim`），时长与曲线取 R0；触摸、失活、指针离窗、透明效果关闭、高对比按 R0 第 3 条关光。
4. **损伤**：只有指针在动时，损伤 = （旧光圈 ∪ 新光圈）∩ 带 Reveal 命令的矩形；走 pf-3 的区域损伤，不触发布局、不重建场景。
5. 主题：`kanesumi-core` 主题出 Reveal 的颜色令牌（暗 / 亮 / 高对比，取 R0 第 4 条）。
6. 测试夹具：harness `testing.rs` 能注入指针位置与类型，供 rl-2 写行为转录。

## 四、验收

```
cargo test -p kanesumi-canvas --lib
cargo test -p kanesumi-render
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
cargo test -p kanesumi-element --test api_surface
```

另需（写进报告 `docs/elegance/reports/rl-1.md`，给数字）：
- 光照公式单测：光心、内锥边、外锥边（强度 = 0）三点数值与 R0 推导值一致。
- GPU 与 CPU 光栅同一夹具的逐像素差（最大通道差 / 超阈像素占比）。
- **release 构建**，t14p：指针扫过 6×8 个带 Reveal 边框的格子，给 CPU p99、`dmg_pct`、场景重建次数（必须 = 0），
  与当前悬停基线（p99 1.45 ms、`dmg_pct` 7.39%，`reports/pf-real-1206.md`）同口径对比。
- 截图：暗 / 亮 × 1× / 2×，指针停在格子中间，存 `~/.local/state/kanesumi/rl-1/`，报告里写路径与采样点数值。
- `api_surface` 快照按新增公开 API 重生成（照既有流程）。

## 五、禁止 / 止损

- 不改任何控件默认样式与 Gallery 页面（rl-2 的事）；不碰 Ether 合成器。
- 不新增依赖；不放宽、不删任何既有测试与断言。
- 数值只来自 R0；源里没有的数登记 `docs/CANON_VS_TEMPORARY.md` 后用临时值，并在报告列出。
- release 下指针扫动 CPU p99 > 4 ms，或指针移动触发场景重建 → 停手报告，不靠缩小光圈凑数。
- 同一错误三次停手写报告。
