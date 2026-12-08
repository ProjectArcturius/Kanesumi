# rl-1 · Reveal：取证 + 渲染能力

> 任务书：`docs/elegance/tasks/rl-1-reveal-light.md`。上位：Ether `docs/DECISIONS_2026-12-08.md`
> §1–§2、`docs/KANESUMI_DESIGN.md` §Ⅲ-5。下游：rl-2（控件默认样式 + Gallery Reveal 页）。
> 本卡只做能力：**没有改任何控件的默认外观，也没有改 Gallery 页面**。

## 结论

- **R0 已交**：`docs/research/reveal/README.md` 按「名称 | 值 | 源文件:行号 | 原文」逐行取证，
  覆盖悬停 / 按下 / 边框光的全部状态参数、效果链、五种无光条件、暗 / 亮 / 高对比三套刷值、
  Win10 默认控件映射、Reveal Focus 事实，以及 TestUI 五个示例页。源里没有的数写「未在源中」
  并登记 `docs/CANON_VS_TEMPORARY.md` T89–T91。
- **R1 已落**：`SceneCommand::RevealBorder/RevealFill` + CPU / GPU 同公式聚光、Sokuou 状态机、
  指针类型、区域损伤、主题令牌、harness 指针注入夹具。光源参数不进 Scene；指针移动不重建 Scene。
- **验收集**：6 条命令全绿；release 6×8 扫动 p99 **0.262 ms**、`dmg_pct` 中位数 **0.46%**、
  场景重建 **0**（见 §五）。GPU/CPU 内部逐像素最大通道差 **1**，边缘最大 **34**（超阈像素 0.025%，见 §四）。
- **未验证 / 未做**：Windows OS 侧 `themeresources.xaml` 映射、真机观感、on-screen wgpu 表面、
  完整 shell 的性能与真实悬停基线（本卡只有 CPU 光栅合成夹具）。逐条见 §八。

## 一、R0 取证（`docs/research/reveal/README.md`）

源：`reference/microsoft-ui-xaml/dev`，commit `ac13413`（2024-09-12，只读，未复制进仓）。
本轮对关键表逐条回源抽查：`Lights/RevealHoverLight.cpp:20,28-131,140-159`、
`Lights/RevealBorderLight.cpp:18-56,268-322,325-416`、
`Lights/MaterialHelper.cpp:231-246,329-331,512-525,906-926`、
`Materials/Reveal/RevealBrush.cpp:22-80,486-596,650-706,1013-1024`、
`Materials/Reveal/RevealBrush_rs2_themeresources_v1.xaml:32-49,381-398`、
`CommonStyles/MenuFlyout_themeresources_v1.xaml:64-91`。行号与原文一致；本轮修正了
触摸按下行的行号、§六 的实现公式描述，并补了 §十一 TestUI 五页与 §四 的 ScopedBatch 完成语义。

**必须答清的六条（摘要；逐数见 README）**：

1. **状态参数**：悬停光 h=256、常量 / 线性衰减 2 / 0.5、内锥 0°、外锥
   `ATan(Clamp(Max(w,h)+12,16,512)·OuterAngleScale/256)`；按下光外锥
   `ATan(47.25·OuterAngleScale/256)`；`c_HalfDuration=166 ms`、按下 66 ms、
   FastRelease 200/266 ms、SlowRelease 1000/1500 ms、释放 `OuterAngleScale→4.44`。
   边框光常规 h=128 / 外锥 16.94532°（半径 39.0）/ 衰减 1+3；宽 h=256 / 16.7403°（77.0）/ 1+0.5；
   开关 250 ms 线性。缓动：悬停表缺省线性，按下 `(0.5,0)(0.6,1)`，释放 `(0.33,0)(0.67,1)`。
2. **效果链**：SLE（Ambient 0、Diffuse 0.2、Specular 0）→ 亮度转 alpha（边框 ×2、悬停含噪声）
   → 边框 `SourceOver` 底色 / 悬停 `ArithmeticComposite(2,2,−2,−1)`。暗主题提亮、亮主题边框反相。
   本仓按 `source-over(light_color × 强度, base_color)` 实现（README §六 的取舍）。
3. **没有光**：触摸 move 不开边框（`RevealBorderLight.cpp:372-376`）；触摸 release 关
   （`:391-399`）；透明效果 Opaque / 省电 / 高级效果关（`MaterialHelper.cpp:329-331,906-926`）；
   高对比把 Reveal 刷换成纯色（XAML HC 段）；指针离窗 250 ms 渐隐（`RevealBorderLight.cpp:349-355`）；
   **窗口失活未在源中**（Reveal 不监听 `Activated`），本仓按任务书要求关光并登记 T90。
4. **三套刷值**：README §八 列出 17 个刷键的暗 / 亮 `Color`+`FallbackColor` 与 HC 纯色替身；
   亮色是黑系（`#2E000000` 等）而非暗色同值。
5. **控件映射**：README §九 分两层。9.1 默认样式就用 Reveal：MenuFlyout / NavigationView /
   TreeView / CalendarView / MediaTransportControls / RadioMenuFlyoutItem / GridViewItem，逐控件
   列「状态 → 背景刷 / 边框刷」。9.2 仅可选 `*RevealStyle`、默认不用：Button / RepeatButton /
   ToggleButton / AppBar* / ListViewItem / ComboBoxItem / CommandBar。OS 闭源
   `themeresources.xaml` 的逐键核对标「待 Windows 补核」。
6. **Reveal Focus**：`IsApplicationFocusVisualKindReveal=False`（`2026-09-22_uwp_constants.md:1098`），
   桌面默认不是 Reveal 焦点；只记事实，未实现。

另外把 §九 从「一张混排表」改成 **9.1 默认样式 / 9.2 仅可选 `*RevealStyle` / 9.3 OS 待补核**：
Button / ListViewItem / ComboBoxItem / CommandBar 的**默认**样式不用 Reveal，Reveal 刷只挂在
同名可选样式里；WinUI 2.x 的 GridViewItem 默认 `BasedOn` RevealStyle（OS 侧待补核）。
这是 rl-2「只给默认用 Reveal 的控件接线、可选样式另做开关」的直接输入。

## 二、R1 实现

| 层 | 文件 | 内容 |
|---|---|---|
| 场景原语 | `kanesumi-canvas/src/scene.rs`、`src/reveal.rs` | `SceneCommand::RevealBorder { rect, corner_radius, thickness, base_color, light_color }`、`RevealFill { rect, corner_radius, base_color, light_color }`；`Scene::reveal_border/reveal_fill/reveal_damage`；`Spotlight` / `RevealLight` |
| 主题令牌 | `kanesumi-core/src/reveal.rs` | `RevealPalette::{DARK,LIGHT,HIGH_CONTRAST}`、`for_theme`；HC `enabled=false` |
| GPU | `kanesumi-render/src/canvas_v2.rs`、`canvas_v2/shaders.wgsl.rs` | kind 8/9；`Inst` 增 light / params / lq；每帧 uniform（指针、强度、OuterAngleScale、表面缩放、press）；不走 Scene |
| CPU | `kanesumi-render/src/cpu_raster.rs` | `fill_reveal` 同语义（圆角 SDF × 锥形 × 衰减 × source-over） |
| 状态机 | `kanesumi-harness/src/reveal.rs` | `RevealMachine`（7 状态 / 4 事件 / Sokuou `FlyoutTrack`）；`PointerKind`；边框光 250 ms、悬停 / 按下 166 / 66 ms、释放两档 |
| 外壳接线 | `kanesumi-harness/src/platform.rs` | 指针 / 按下 / 离开 / 触摸 / 失活 / 透明效果 / 高对比；损伤合并；窗口坐标 |
| 损伤外框 | `platform/layers.rs`、`tree_host.rs`、`testing.rs` | Reveal 命令的 bounds / same_command / shift |
| 夹具 | `kanesumi-harness/src/testing.rs` | `RevealFixture`：注入位置 / 类型 / 按下 / 离开 / 策略，输出逐行转录 |
| 诊断 | `kanesumi-element/src/diagnostics.rs` | `command_is_finite` 补 Reveal 两分支 |

实现取舍（全部有登记）：

- **衰减距离归一化**、**锥间角度线性插值**、`Direction=(0,0,−1)`、二次衰减 0 —— 源里没有，
  登记 **T89**；按此实现后灯是可见的（直接拿逻辑像素代 `1/(1+3·128)` 会得到 0.0026）。
- **窗口失活关光** —— 源里没有，登记 **T90**。
- **底光只照指针所在控件** —— 一手源是逐控件 `RevealHoverLight`，本仓没有逐控件光对象，
  用「指针在命令矩形内」近似；嵌套控件会同时亮、按下拖出即断，登记 **T91**。
- 按下 / 释放时的锥切换：`RevealLight.press` 进每帧输入，GPU 用 `p.z` 里预存的按下基准角，
  CPU 用 `Spotlight::fill`，命令本身不随指针变化。

## 三、光照公式单测（与 R0 推导值）

命令：`cargo test -p kanesumi-canvas --lib reveal`（12 个 Reveal 单测全绿）、
`cargo test -p kanesumi-render --lib reveal`（9 个全绿）。

| 测点 | 构造 | 实测 | R0 推导 |
|---|---|---|---|
| 光心（边框） | h=128、内锥 0°、外锥 16.94532°、衰减 1+3 | `1.000000` | `1/(1+0)=1` |
| 光心（悬停） | h=256、元素 120×40、衰减 2+0.5 | `0.500000` | `1/(2+0)=0.5` |
| 光心（宽边框） | h=256、外锥 16.7403°、衰减 1+0.5 | `1.000000` | `1/(1+0)=1` |
| 内锥边 | h=100、内锥 10°、外锥 20°、衰减 1+1 | `0.673611` | `t=tan10°/tan20°=0.48451` → `1/(1+t)=0.67361` |
| 外锥边 | 同上 | `0.0` | 锥形系数 0 → 0 |
| 边框外锥半径 | h=128、16.94532° | `39.00 px` | `128·tan(16.94532°)=39.0` |
| 宽边框外锥半径 | h=256、16.7403° | `77.00 px` | `256·tan(16.7403°)=77.0` |
| 按下光半径 | h=256、47.25、scale=1 | `47.25 px` | `atan(47.25/256)` 反算 |
| 按下光释放半径 | scale=4.44 | `209.79 px` | `47.25×4.44` |

> 内锥边测试用虚构灯（内锥 10°）—— 两盏真实灯的内锥都是 0°，内锥边与光心重合，
> 无法区分「锥内保持 1」与「锥间插值」。另有一条 `three_points_match_r0_derivation_with_inner_cone`
> 守住这三点。

## 四、GPU 与 CPU 逐像素差

夹具：`kanesumi-render/src/canvas_v2.rs::reveal_gpu_tests::gpu_reveal_matches_cpu_raster`。
同一 `Scene`（一块 60×30 悬停底 + 一条 40×60 / 2 px 边框带）+ 同一 `RevealLight`，
GPU 离屏读回 vs `CpuRenderer`，覆盖 1× / 2× 表面缩放 × `OuterAngleScale` 1 / 4.44 ×
`press` false / true 共 8 组。命令：`cargo test -p kanesumi-render --lib reveal -- --nocapture`。

| 缩放 | OuterAngleScale | press | 内部最大通道差 | 边缘最大通道差 | 平均通道差 | 超 8 像素 |
|---:|---:|---|---:|---:|---:|---:|
| 1× | 1.00 | 否 | 1 | 25 | 0.228 | 4/16000（0.025%） |
| 2× | 1.00 | 否 | 1 | 24 | 0.227 | 16/64000（0.025%） |
| 1× | 4.44 | 否 | 1 | 34 | 0.231 | 4/16000（0.025%） |
| 2× | 4.44 | 否 | 1 | 34 | 0.229 | 16/64000（0.025%） |
| 1× | 1.00 | 是 | 1 | 16 | 0.228 | 4/16000（0.025%） |
| 2× | 1.00 | 是 | 1 | 15 | 0.226 | 16/64000（0.025%） |
| 1× | 4.44 | 是 | 1 | 33 | 0.233 | 4/16000（0.025%） |
| 2× | 4.44 | 是 | 1 | 33 | 0.230 | 16/64000（0.025%） |

**读法**：内部（距命令边界 > 2 px）逐像素最大差 **1**，即两条实现是同一公式，只剩 8 bit 舍入。
边缘（含拐角 / 2 px 边框带）最大 **34**：CPU 的覆盖率在 sRGB 空间 lerp（`blend_px`），
GPU 把覆盖率乘进线性 alpha；这是既有光栅器的口径差，不是 Reveal 公式差。超阈像素 0.025% < 0.1%。

> 测试对「把表面缩放写成 OuterAngleScale」做过灵敏度检查：临时把 `b.y` 改成 `scale×2`，
> 1× 组立刻 max=91 / 超阈 1.65%，测试失败；恢复后为 1。说明这组夹具能抓住坐标空间错误。

## 五、release 6×8 指针扫动

命令：`cargo test --release -p kanesumi-harness --lib reveal_pointer_sweep_6x8 -- --ignored --nocapture`

夹具：1536×960 逻辑 × 2（物理 3072×1920，与 pf-real-1206 同内容尺寸），6 列 × 8 行、每格 2 px
Reveal 边框；指针蛇形每帧 4 px 穿过 48 个格心，共 **4651 帧**。每帧只改 `RevealLight`；
损伤 =（旧光圈 ∪ 新光圈）∩ 各 Reveal 命令矩形，只重绘损伤区。

| 指标 | 实测 | 闸门 |
|---|---:|---|
| CPU 光栅 p50 / p95 / p99 / max | 0.159 / 0.225 / **0.262** / 0.443 ms | p99 ≤ 4 ms ✅ |
| 稳态（去掉首帧）p99 | 0.259 ms | — |
| `dmg_pct` 中位数 | **0.46%** | — |
| 场景重建次数 | **0**（`scene_builds=1` 是扫动前建的那一次） | 必须 = 0 ✅ |

与 `reports/pf-real-1206.md` 的悬停基线（p99 **1.45 ms**、`dmg_pct` **7.39%**）对比：
单位与定义同（每帧 CPU 光栅毫秒；损伤面积 / 整幅），但**工件不同** —— 基线是完整 Gallery 外壳
（331 帧，悬停段仅 7 帧，含场景构建 / 编码 / 提交），本表是纯 CPU 光栅合成夹具（4651 帧、只重绘损伤区、
无外壳开销）。所以 0.262 ms **不能**当成「比基线快 5.5 倍」；能说的是：在 3072×1920 物理像素、
48 个 Reveal 边框格子的合成负载下，指针扫动没有超过 4 ms 闸门，也没有触发场景重建。

## 六、截图与采样

命令：`cargo test --release -p kanesumi-harness --lib reveal_screenshots -- --ignored --nocapture`
目录：`~/.local/state/kanesumi/rl-1/`（4 张，未进 git）。夹具：8×12 格（每格 2 px 边框 + 悬停底光），
指针停在第 19 格中心；1× = 1536×960，2× = 3072×1920。

| 图 | 尺寸 | center（底光） | border_top（边框带） | border_left（底光衰减） | neighbor（无光） |
|---|---:|---|---|---|---|
| `reveal-dark-1x.png` | 1536×960 | (188,188,188) | (174,174,174) | (132,132,132) | (23,23,23) |
| `reveal-dark-2x.png` | 3072×1920 | (188,188,188) | (174,174,174) | (131,131,131) | (23,23,23) |
| `reveal-light-1x.png` | 1536×960 | (178,178,178) | (191,191,191) | (216,216,216) | (242,242,242) |
| `reveal-light-2x.png` | 3072×1920 | (178,178,178) | (191,191,191) | (217,217,217) | (242,242,242) |

读法：暗格底 `#171717`、亮格底 `#F2F2F2`；暗主题白光提亮（center 188 > 23），亮主题黑光压暗
（center 178 < 242，等价于 R0 亮主题边框反相矩阵的近似；底光同样用黑光）。`border_top` 距光心约 32 px，落在边框光
半径 39 px 内；`border_left` 距光心约 80 px，只受底光衰减影响；`neighbor` 是指针不在其矩形内的邻格，
只画底色（说明底光 gating 生效）。1× / 2× 的采样值一致，说明光几何按逻辑像素、不随表面缩放漂移。

> 截图夹具为了把「边框反相」也放进同一张图，亮主题的**边框**用黑光（R0 亮主题边框反相）；
> 底光在真实 R0 语义里更接近「主题深色底 + 白光」，rl-2 接控件时应按 §六 的取舍分别给
> `base_color` / `light_color`，不要照截图里的单色近似。

## 七、验收命令（原样执行）

| 命令 | 结果 |
|---|---|
| `cargo test -p kanesumi-canvas --lib` | ✅ 173 passed; 0 failed |
| `cargo test -p kanesumi-render` | ✅ 70 + 2 + 14 passed; 0 failed |
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | ✅ 349 passed; 0 failed; 3 ignored（release 扫动 / 截图 / 既有 `chrome_snapshots`） |
| `cargo test --workspace -- --test-threads=1` | ✅ 81 个 `test result: ok`，无 `FAILED`（日志 `.oc/out/rl-1/workspace.log`） |
| `cargo clippy --workspace --all-targets` | ✅ 退出码 0；Reveal 新代码无告警（其余为既有告警：platform 的 dead_code / too_many_arguments / `% 30`、测试辅助函数等） |
| `cargo test -p kanesumi-element --test api_surface` | ✅ 1 passed（快照已按新公开 API 重生成：`RevealPalette` / `RevealLight` / `Spotlight` / `RevealLightState` / `set_reveal_light` / `RevealFixture` 等） |

> 验收命令的完整 stdout 留在 `.oc/out/rl-1/*.log`（未进 git）。debug 与 release 两套都跑过；
> `cargo test --workspace` 第一次跑出过一次 `item_order` 失败（`RevealFixture` 被放在测试模块之后），
> 已按该测试的修法把生产代码整块移到测试模块之前，复跑全绿。

## 八、还没做的 / 没验证的

1. **OS 侧映射未补核**：Windows SDK 闭源 `themeresources.xaml` 的 Button / ListViewItem / ComboBoxItem /
   GridViewItem / AppBar* 默认样式映射没有核对（R0 §9.3）；「GridViewItem 默认用 Reveal」只有 WinUI 2.x
   源支撑，OS 侧未验。TabView 是否算「Win10 默认控件」也未定（它不是收件箱控件）。
2. **T89 全部是临时口径**：锥间曲线形状、衰减距离归一化、`Direction=(0,0,−1)`、二次衰减 0 —
   一手源没有，按可用的最小假设实现；没有 Windows 真机采样。
3. **T90**：窗口失活关光不在源中，是任务书要求的设计行为。
4. **T91**：底光用「指针在命令矩形内」近似逐控件 `RevealHoverLight`；嵌套 `RevealFill` 会同时亮，
   按下后拖出控件光即断。rl-2 若遇到嵌套列表 / 拖拽场景，可能要改成逐控件光 id。
5. **wide 边框光未接命令**：`Spotlight::border_wide()` 的参数在，但 `RevealBorder` 没有 wide 开关；
   源里只有 TestUI 显式用 wide，默认控件未发现使用。
6. **笔**：Wayland `wl_pointer` 不区分鼠标 / 笔，`PointerKind::Pen` 存在但平台按 Mouse 报；
   触摸已接（down/up/motion/cancel）。
7. **透明效果关闭没有设置入口**：用 `KANESUMI_TRANSPARENCY=off` 模拟；高对比走 `MetroTheme::high_contrast`。
8. **失活后恢复**：窗口重新激活要等下一次指针 enter/move 才重新亮；R0 没有失活路径可对照。
9. **浮层表面**：Reveal 状态机只在主表面（`target.is_none()`）推进；独立 wl_surface 的浮层 / 弹层不亮，
   主场景内由 TreeHost 画的弹层可以受光。Windows 的边框光是整窗一盏，这里没有跨表面共享。
10. **on-screen GPU 未验**：GPU 只在 headless offscreen 读回比对；真实 wgpu 表面的 present / damage
    路径、以及和合成器的交互没有跑。
11. **截图没人眼看**：只做了像素断言（有光 / 位置对 / 2× 不漂 / 邻格不亮）；观感与「像不像 Win10」
    只能由你判断。
12. **性能不是完整外壳**：§五 是 CPU 光栅合成夹具，不含场景构建 / 编码 / 提交；与 pf-real-1206
    基线只有「单位与定义」同口径，工件不同。
13. **R0 是抽查回源**，不是逐行 diff；所有数都抄自源文件，但未抽查的行号仍可能有 1–2 行偏差。
14. **主题令牌是子集**：`RevealPalette` 只有 4 个基础层（ListLow / ListMedium / BaseLow / BaseMediumLow）
    + 4 个 Fallback；§八 的 BaseHigh / BaseMedium / BaseMediumHigh 与 Accent* 没有进令牌
    （Accent* 从 `MetroTheme.accent` 取，Transparent 由调用方给）。rl-2 需要时可补，不影响已有层。
15. **Reveal Focus 未实现**（任务书只要求记事实）。

## 九、范围外发现

- `kanesumi-element/src/diagnostics.rs` 原实现对新增 `SceneCommand` 走 `_ => true`，Reveal 的非有限浮点
  不会被严格模式抓到；本卡补了两个分支（属于新命令接线的必要部分，不是顺手重构）。
- 仓库在当前 rustfmt 下**不是 clean**（大量既有文件有 diff）；没有跑全仓 `cargo fmt`，避免扩大审阅面。
  三个新 `reveal.rs` 只对自身跑了 rustfmt。
- 既有 clippy 告警（`platform.rs` 的 dead_code / too_many_arguments / `% 30`、测试辅助函数等）未动。
- 本卡新增代码自查修掉的三个缺陷，记录在此以免被当成「原本就有」：① GPU 把 `OuterAngleScale`
  当表面缩放（1× 掩盖，2× / 4.44 暴露）；② `RevealMachine::light().enabled` 把「指针在不在」混进
  策略位，导致离开时 166 ms 渐隐实际不画；③ 主表面有外框内缩时，Reveal 损伤被 `content_origin`
  二次平移（已改为先平移 App 损伤、再合并窗口坐标的 Reveal 损伤）。

## 十、需要你做的

1. **审阅并合入** `oc/rl-1`。重点看 T89（衰减 / 锥间曲线）、T90（失活）、T91（底光 gating）三个临时口径
   是否可接受；rl-2 会直接依赖它们。
2. **Windows 窗口**（若还有）：补 OS `themeresources.xaml` 的默认样式映射；采样衰减曲线与距离归一化，
   把 T89 转正或改。R0 §9.3 已列出待补清单。
3. **可选真机跑**：在 Plasma 会话跑一次 Gallery + `KANESUMI_TRANSPARENCY=off`，确认 on-screen GPU 路径
   与真实悬停 p99；本卡的 0.262 ms 只是 CPU 光栅合成值。
4. **rl-2 可以直接用**：`Scene::reveal_border/reveal_fill`、`RevealPalette::for_theme`、
   `RevealMachine` / `testing::RevealFixture`；控件状态映射看 R0 §9.1（默认接线）与 §9.2（可选样式）。
