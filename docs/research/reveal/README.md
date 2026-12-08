# Reveal 取证（R0）—— 悬停光 / 按下光 / 边框光 / 效果链 / 主题刷

> 任务 rl-1 §二。下游 rl-2（控件默认样式接线 + Gallery Reveal 页）把本文当输入。
> **本文的数值只来自一手源**；源里查不到的一律写「未在源中」，推断项单列 §九并登记
> `docs/CANON_VS_TEMPORARY.md`。实测值不写在本文（写进 `docs/elegance/reports/rl-1.md`）。

## 〇、源与口径

| 项 | 值 | 源 | 说明 |
|---|---|---|---|
| 参考仓 | `microsoft-ui-xaml`，commit `ac13413`（2024-09-12） | `reference/microsoft-ui-xaml/dev`（只读，未复制进本仓） | 路径按任务书 `$R` |
| 分派宏 | `BUILD_WINDOWS` | `Lights/RevealHoverLight.cpp:178`、`:215`、`:231` | WinUI 2 独立包走 `#else`（`PolicyChanged` 本地光）；Windows 内置走共享光。本文两套都记，标注分支 |
| 行号口径 | 相对 `$R` | — | 下文 `RevealHoverLight.cpp:L` 均指 `$R/Lights/RevealHoverLight.cpp` 第 L 行 |
| 「源中无」 | 写作「未在源中」 | — | 不等于不存在，只表示本仓可读的一手源里没有 |

## 一、悬停光（RevealHoverLight）—— 常量

| 名称 | 值 | 源文件:行号 | 原文 |
|---|---|---|---|
| 常量衰减 `ConstantAttenuation` | 2 | `Lights/RevealHoverLight.cpp:147`（DBG）、`:154`（retail） | `float RevealHoverLight::s_constantAttenuation{ 2.f };` |
| 线性衰减 `LinearAttenuation` | 0.5 | `Lights/RevealHoverLight.cpp:148`、`:155` | `float RevealHoverLight::s_linearAttenuation{ 0.5f };` |
| 二次衰减 | 未在源中（从不赋值，取 Composition 默认值；默认值不在本仓源中） | — | — |
| 光源高度 `SpotlightHeight` | 256 | `Lights/RevealHoverLight.cpp:146`、`:156` | `float RevealHoverLight::s_spotlightHeight{ 256.f };` / `Vector3(0, 0, 256)` |
| 内锥角 | 0° | `Lights/RevealHoverLight.cpp:257` | `m_compositionSpotLight.InnerConeAngleInDegrees(0);` |
| 外锥角初值 | 0°（随后每帧由表达式动画改写） | `Lights/RevealHoverLight.cpp:258` | `m_compositionSpotLight.OuterConeAngleInDegrees(0);` |
| 外锥角表达式（悬停） | `ATan((Clamp(Max(w,h) + 12, 16, 512) * OuterAngleScale) / 256)` | `Lights/RevealHoverLight.cpp:158` | `L"ATan((Clamp(Max(visual.Size.X, visual.Size.Y) + 12, 16, 512) * props.OuterAngleScale) / 256)"` |
| 外锥角表达式（按下） | `ATan((47.25 * OuterAngleScale) / 256)` | `Lights/RevealHoverLight.cpp:159` | `L"ATan(((47.25) * props.OuterAngleScale) / 256)"` |
| 尺寸下限 `MinSize` | 16 | `Lights/RevealHoverLight.cpp:140`、`:263` | `float RevealHoverLight::s_lightMinSize{ 16.0f };` |
| 尺寸上限 `MaxSize` | 512 | `Lights/RevealHoverLight.cpp:141`、`:264` | `float RevealHoverLight::s_lightMaxSize{ 512.0f };` |
| 尺寸调整 `SizeAdjustment` | 12 | `Lights/RevealHoverLight.cpp:142`、`:265` | `float RevealHoverLight::s_sizeAdjustment{ 12.0f };` |
| 按下外径 `PressOuterSize` | 47.25 | `Lights/RevealHoverLight.cpp:143`、`:266` | `float RevealHoverLight::s_pressOuterSize{ 47.25f };` |
| 光源位置（指针跟随时） | `pointer.Position + Vector3(0, 0, SpotlightHeight)` | `Lights/RevealHoverLight.cpp:149`（DBG）、`:156`（retail） | `L"pointer.Position + Vector3(0, 0, 256)"` |
| 光源位置（键盘居中时） | `Vector3(visual.Size.X / 2, visual.Size.Y / 2, SpotlightHeight)` | `Lights/RevealHoverLight.cpp:150`、`:157` | `L"Vector3((visual.Size.X / 2), (visual.Size.Y / 2), 256)"` |
| 内 / 外锥颜色 | 白 `{255,255,255,255}`（由状态表切换） | `Lights/RevealHoverLight.cpp:42-43`、`:105-106` | `{ ... InnerConeColor ..., 1ms, { 255, 255, 255, 255 } }` |
| 光强属性 `LightIntensity` | 0（关）/ 1（开），乘在锥色上 | `Lights/SpotLightStateHelper.cpp:196`、`RevealHoverLight.cpp:757` | `InsertScalar(L"LightIntensity", 0)` / `InsertScalar(L"LightIntensity", turnOn ? 1.f : 0.f)` |

> 外锥角是**半角**：`ATan(半径 / 高度)`。半径 = `Clamp(Max(w,h)+12, 16, 512) * OuterAngleScale`，
> 高度 = 256。即元素越大，光圈越大（最大 512 + 12 → 上限被 Clamp 到 512）。

## 二、悬停光 —— 状态表 `sc_revealHoverSpotlightStates`

> 源：`Lights/RevealHoverLight.cpp:28-79`。五个状态按枚举序：`AnimToOff(0) / AnimToHover(1) /
> Pressing(2) / FastRelease(3) / SlowRelease(4)`（`Lights/SpotLightStateHelper.h:73-82`）。
> 每格五条属性：`InnerConeColor / OuterConeColor / InnerConeIntensity / OuterConeIntensity / OuterAngleScale`。
> Default 缓动 = `InsertKeyFrame` 不给 easing（`Lights/AnimationUtility.h:88`）——Composition 缺省线性。

| 状态 | 属性 | 时长 | 目标值 | 缓动 | 源行 |
|---|---|---|---|---|---|
| AnimToOff | InnerConeColor | 1 ms | `{255,0,0,0}` | 缺省（线性） | `RevealHoverLight.cpp:32` |
| AnimToOff | OuterConeColor | 1 ms | `{255,0,0,0}` | 缺省 | `:33` |
| AnimToOff | InnerConeIntensity | 166 ms | 0 | 缺省 | `:34` |
| AnimToOff | OuterConeIntensity | 166 ms | 0 | 缺省 | `:35` |
| AnimToOff | OuterAngleScale | 166 ms | 1 | 缺省 | `:36` |
| AnimToHover | InnerConeColor | 1 ms | `{255,255,255,255}` | 缺省 | `:42` |
| AnimToHover | OuterConeColor | 1 ms | `{255,255,255,255}` | 缺省 | `:43` |
| AnimToHover | InnerConeIntensity | 166 ms | 1 | 缺省 | `:44` |
| AnimToHover | OuterConeIntensity | 166 ms | 1 | 缺省 | `:45` |
| AnimToHover | OuterAngleScale | 166 ms | 1 | 缺省 | `:46` |
| Pressing | 全部五行 | — | `Ignore`（不改） | — | `:51-57` |
| FastRelease | 全部五行 | — | `Ignore` | — | `:61-67` |
| SlowRelease | 全部五行 | — | `Ignore` | — | `:71-77` |
| `c_HalfDuration` | 166 ms | — | — | — | `RevealHoverLight.cpp:20` |

## 三、按下光 —— 状态表 `sc_pressSpotLightStates`

> 源：`Lights/RevealHoverLight.cpp:81-131`。按下光与悬停光共用同一状态机，只是状态表不同
> （`RevealHoverLight.cpp:45-47` 按 `m_isPressLight` 选表）。

| 状态 | 属性 | 时长 | 目标值 | 缓动 | 源行 |
|---|---|---|---|---|---|
| AnimToOff | InnerConeColor | 1 ms | `{255,0,0,0}` | `CubicBezier(0.5,0)(0.6,1)` | `:85` |
| AnimToOff | OuterConeColor | 1 ms | `{255,0,0,0}` | 同上 | `:86` |
| AnimToOff | InnerConeIntensity | 166 ms | 0 | 同上 | `:87` |
| AnimToOff | OuterConeIntensity | 166 ms | 0 | 同上 | `:88` |
| AnimToOff | OuterAngleScale | 166 ms | 1 | 同上 | `:89` |
| AnimToHover | InnerConeColor | 1 ms | `{255,0,0,0}` | `CubicBezier(0.5,0)(0.6,1)` | `:95` |
| AnimToHover | OuterConeColor | 1 ms | `{255,0,0,0}` | 同上 | `:96` |
| AnimToHover | InnerConeIntensity | 166 ms | 0 | 同上 | `:97` |
| AnimToHover | OuterConeIntensity | 166 ms | 0 | 同上 | `:98` |
| AnimToHover | OuterAngleScale | 166 ms | 1 | 同上 | `:99` |
| Pressing | InnerConeColor | 66 ms | `{255,255,255,255}` | 线性 | `:105` |
| Pressing | OuterConeColor | 66 ms | `{255,255,255,255}` | 线性 | `:106` |
| Pressing | InnerConeIntensity | 66 ms | 1 | 线性 | `:107` |
| Pressing | OuterConeIntensity | 66 ms | 1 | `CubicBezier(0.5,0)(0.6,1)` | `:108` |
| Pressing | OuterAngleScale | 66 ms | 1 | 线性 | `:109` |
| FastRelease | InnerConeColor | 200 ms | `{255,0,0,0}` | `CubicBezier(0.33,0)(0.67,1)` | `:115` |
| FastRelease | OuterConeColor | 266 ms | `{255,0,0,0}` | 同上 | `:116` |
| FastRelease | InnerConeIntensity | 200 ms | 0 | 同上 | `:117` |
| FastRelease | OuterConeIntensity | 266 ms | 0 | 同上 | `:118` |
| FastRelease | OuterAngleScale | 266 ms | 4.44 | 同上 | `:119` |
| SlowRelease | InnerConeColor | 1000 ms | `{255,0,0,0}` | `CubicBezier(0.33,0)(0.67,1)` | `:125` |
| SlowRelease | OuterConeColor | 1500 ms | `{255,0,0,0}` | 同上 | `:126` |
| SlowRelease | InnerConeIntensity | 1000 ms | 0 | 同上 | `:127` |
| SlowRelease | OuterConeIntensity | 1500 ms | 0 | 同上 | `:128` |
| SlowRelease | OuterAngleScale | 1500 ms | 4.44 | 同上 | `:129` |
| 缓动常量 | `c_CubicEasing1 = (0.5,0)(0.6,1)`；`c_CubicEasingRelease = (0.33,0)(0.67,1)`；`c_LinearEasing` | — | — | — | `RevealHoverLight.cpp:17-19` |

## 四、悬停 / 按下光 —— 状态机

> 源：`Lights/RevealHoverLight.cpp:133-560`（`GotoLightState` / `GotoLightStateHelper`）。
> 状态：`Off / AnimToHover / AnimToOff / Hover / Pressing / FastRelease / SlowRelease`
> （`RevealHoverLight.h:66`）；事件：`GotoNormal / GotoPointerOver / GotoPressed / AnimationComplete`
> （`RevealHoverLight.h:67`）。

| 当前状态 | 事件 | 下一状态 | 源行 |
|---|---|---|---|
| Off | GotoNormal | Off | `RevealHoverLight.cpp:173-176` |
| Off | GotoPointerOver | AnimToHover | `:177-179` |
| Off | GotoPressed | Pressing | `:180-182` |
| AnimToHover | GotoNormal | AnimToOff | `:188-192` |
| AnimToHover | GotoPointerOver | 不变 | `:193-195` |
| AnimToHover | GotoPressed | Pressing | `:196-198` |
| AnimToHover | AnimationComplete | Hover | `:199-201` |
| AnimToOff | GotoNormal | 不变 | `:205-209` |
| AnimToOff | GotoPointerOver | AnimToHover | `:210-212` |
| AnimToOff | GotoPressed | Pressing | `:213-215` |
| AnimToOff | AnimationComplete | Off | `:216-218` |
| Hover | GotoNormal | AnimToOff | `:222-226` |
| Hover | GotoPointerOver | 不变 | `:227-229` |
| Hover | GotoPressed | Pressing | `:230-232` |
| Pressing | GotoNormal | AnimToOff | `:247-251` |
| Pressing | GotoPointerOver | 不变（等待按下动画完成） | `:252-254` |
| Pressing | GotoPressed（重按） | AnimToHover(skip) → Pressing | `:255-259` |
| Pressing | AnimationComplete | `m_isPressed` ? SlowRelease : FastRelease | `:261-271` |
| FastRelease | GotoNormal | AnimToOff | `:277-281` |
| FastRelease | GotoPointerOver | 不变 | `:282-284` |
| FastRelease | GotoPressed（重按） | AnimToHover(skip) → Pressing | `:285-289` |
| FastRelease | AnimationComplete | `!pressed && pointerOver` ? AnimToHover(skip) : 不变 | `:290-295` |
| SlowRelease | GotoNormal | AnimToOff | `:299-303` |
| SlowRelease | GotoPointerOver（半长按松手） | FastRelease | `:304-308` |
| SlowRelease | GotoPressed（重按） | AnimToHover(skip) → Pressing | `:309-313` |
| SlowRelease | AnimationComplete | `!pressed && pointerOver` ? AnimToHover(skip) : 不变 | `:314-319` |

| 名称 | 值 | 源文件:行号 | 原文 |
|---|---|---|---|
| 关光判定 `SwitchLight` | 有动画在跑且要关时忽略；否则 `LightIntensity=0` + `IsEnabled=false` | `RevealHoverLight.cpp:749-767` | `if (m_compositionSpotLight && (!m_cancelCurrentPressStateContinuation \|\| turnOn))` |
| 键盘按下居中条件 | `FocusState == Keyboard && m_centerLight` | `RevealHoverLight.cpp:650-658` | `if (focusState == winrt::FocusState::Keyboard && m_centerLight)` |
| 指针按下清居中 | `OnPointerPressed` 置 `m_centerLight = false` | `RevealHoverLight.cpp:727-738` | `m_centerLight = false;` |
| 状态切换入口 | `GoToState(RevealBrushState::{Normal,PointerOver,Pressed})` | `RevealHoverLight.cpp:356-371` | `GotoLightState(LightEvents::GotoPointerOver)` |
| 状态应用 | `PlaySpotLightStateAnimation`：动画态用 ScopedBatch，**最长一条**动画结束才回调 `onComplete`；非动画态立即回调 | `Lights/SpotLightStateHelper.cpp:47-119` | `scopedBatch.Completed([onComplete...])` |
| 状态表选表 | `m_isPressLight ? sc_pressSpotLightStates : sc_revealHoverSpotlightStates` | `RevealHoverLight.cpp:284-290` | `m_spotLightStates = m_isPressLight ? ...` |

## 五、边框光（RevealBorderLight）

> 源：`Lights/RevealBorderLight.cpp:18-44`（两份状态）、`:160-188`（本地光建立）、
> `:268-322`（开关灯）、`:325-416`（窗口指针事件）。

| 名称 | 值 | 源文件:行号 | 原文 |
|---|---|---|---|
| 常规边框光 常量衰减 | 1 | `Lights/RevealBorderLight.cpp:21` | `{ SpotlightProperty::ConstantAttenuation, L"ConstantAttenuation", 1.f }` |
| 常规边框光 线性衰减 | 3 | `Lights/RevealBorderLight.cpp:22` | `{ SpotlightProperty::LinearAttenuation, L"LinearAttenuation", 3.f }` |
| 常规边框光 内锥角 | 0° | `Lights/RevealBorderLight.cpp:23` | `{ ... InnerConeAngleInDegrees, 0.f }` |
| 常规边框光 内锥色 | `{255,255,255,255}` | `Lights/RevealBorderLight.cpp:24` | `{ ... InnerConeColor, { 255, 255, 255, 255 } }` |
| 常规边框光 外锥角 | 16.94532° | `Lights/RevealBorderLight.cpp:25` | `{ ... OuterConeAngleInDegrees, 16.94532f }` |
| 常规边框光 外锥色 | `{255,255,255,255}` | `Lights/RevealBorderLight.cpp:26` | `{ ... OuterConeColor, { 255, 255, 255, 255 } }` |
| 常规边框光 光源高度 | 128 | `Lights/RevealBorderLight.cpp:27` | `{ ... Height, 128.f }` |
| 常规边框光 外锥缩放 | 1 | `Lights/RevealBorderLight.cpp:28` | `{ ... OuterAngleScale, 1.f }` |
| 宽边框光 常量衰减 | 1 | `Lights/RevealBorderLight.cpp:34` | `{ ... ConstantAttenuation, 1.f }` |
| 宽边框光 线性衰减 | 0.5 | `Lights/RevealBorderLight.cpp:35` | `{ ... LinearAttenuation, 0.5f }` |
| 宽边框光 内锥角 | 0° | `Lights/RevealBorderLight.cpp:36` | `{ ... InnerConeAngleInDegrees, 0.f }` |
| 宽边框光 内锥色 | `{255,255,255,255}` | `Lights/RevealBorderLight.cpp:37` | — |
| 宽边框光 外锥角 | 16.7403° | `Lights/RevealBorderLight.cpp:38` | `{ ... OuterConeAngleInDegrees, 16.7403f }` |
| 宽边框光 外锥色 | `{255,255,255,255}` | `Lights/RevealBorderLight.cpp:39` | — |
| 宽边框光 光源高度 | 256 | `Lights/RevealBorderLight.cpp:40` | `{ ... Height, 256.f }` |
| 宽边框光 外锥缩放 | 1 | `Lights/RevealBorderLight.cpp:41` | `{ ... OuterAngleScale, 1.f }` |
| 光源位置 | `pointer.Position + Vector3(0,0,SpotlightHeight)` | `Lights/RevealBorderLight.cpp:44` | `L"pointer.Position + Vector3(0,0,props.SpotlightHeight)"` |
| 开关灯时长 | 250 ms | `Lights/RevealBorderLight.cpp:284` | `animation.Duration(250ms);` |
| 开关灯曲线 | 缺省（`CreateScalarKeyFrameAnimation` + `InsertKeyFrame(1, …)`，线性） | `RevealBorderLight.cpp:282-286` | `InsertKeyFrame(1, turnOn ? 1.f : 0.f)` |
| 关灯时序 | `LightIntensity` 动画完成后才 `IsEnabled(false)`（ScopedBatch） | `RevealBorderLight.cpp:296-320` | `scopedBatch.Completed(...)` |
| 宽 / 常规光选择 | `m_isWideLight` 选表 | `RevealBorderLight.cpp:171-172` | `m_isWideLight ? s_revealBorderSpotlightStateWide : s_revealBorderSpotlightState` |
| 共享光 id | `RevealBorderLight_LightTheme` / `RevealBorderLight_DarkTheme` | `RevealBorderLight.cpp:46-56` | `GetLightThemeIdStatic` / `GetDarkThemeIdStatic` |
| 外锥半径推导 | 常规：128·tan(16.94532°) = **39.0 px**；宽：256·tan(16.7403°) = **77.0 px** | 由 `:25/:27`、`:38/:40` 的数值推导 | — |

> 边框光是**整窗一盏**（`CoreWindow` 级指针事件，`:333-416`），不是逐控件；照亮的是所有挂
> `RevealBorderBrush` 的控件边框。Kanesumi 没有共享光，按「每帧一盏全局光 + 逐命令边框图元」实现。

## 六、效果链（RevealBrush）

> 源：`Materials/Reveal/RevealBrush.cpp:24-80`（常量 / 矩阵）、`:486-596`（悬停效果）、
> `:598-650`（边框效果）、`:652-706`（建刷）、`:1018-1024`（回退判定）。

| 名称 | 值 | 源文件:行号 | 原文 |
|---|---|---|---|
| 默认 `Color` | `{0,255,255,255}`（A=0 透明白） | `Materials/Reveal/RevealBrush.cpp:22` | `const winrt::Color RevealBrush::sc_defaultColor{ 0, 255, 255, 255 };` |
| 环境光贡献色 | `{255,127,127,127}`（中灰 0.5） | `RevealBrush.cpp:24` | `const winrt::Color RevealBrush::sc_ambientContributionColor{ 255, 127, 127, 127 };` |
| 悬停漫反射 `DiffuseAmount` | 0.2 | `RevealBrush.cpp:25` | `const float RevealBrush::sc_diffuseAmount{ 0.2f };` |
| 悬停镜面 `SpecularAmount` / `SpecularShine` | 0 / 0 | `RevealBrush.cpp:26-27` | — |
| 边框漫反射 / 镜面 | 0.2 / 0 / 0 | `RevealBrush.cpp:29-31` | — |
| 噪声 → alpha 矩阵 | 行 `[1,0,0,0.15] [0,1,0,0] [0,0,1,0] [0,0,0,0] [0,0,0,0.85]` | `RevealBrush.cpp:33-38` | `sc_colorToAlphaMatrix` |
| 亮度 → alpha 矩阵 | alpha = `0.2125R + 0.7154G + 0.0721B` | `RevealBrush.cpp:40-46` | `sc_luminanceToAlphaMatrix` |
| 边框矩阵（暗） | RGB ×2；alpha = 2×亮度 | `RevealBrush.cpp:66-72` | `sc_revealBorderColorMatrix` |
| 边框矩阵（亮，反相） | RGB ×−2；alpha = 2×亮度 | `RevealBrush.cpp:74-80` | `sc_revealInvertedBorderColorMatrix` |
| 悬停合成 | `ArithmeticComposite(Source1=colorMatrix, Source2=baseColor, S1Amount=2, S2Amount=2, Multiply=−2, Offset=−1)` | `RevealBrush.cpp:587-595` | `arithmeticCompositeEffect->Offset(-1.0f);` |
| 悬停环境光 | SLE `AmbientAmount(0)`，环境色由独立 `ColorSourceEffect` 加在 SLE 之上 | `RevealBrush.cpp:537-540`、`:565-573` | `sceneLightingEffect.AmbientAmount(0);` / `compositeEffect->Mode(CanvasComposite::Add)` |
| 边框合成 | `ColorMatrixEffect(SLE)` → `CompositeStep(SourceOver, baseColor)`（有底色时） | `RevealBrush.cpp:626-648` | `compositeEffect->Mode(winrt::CanvasComposite::SourceOver);` |
| 亮主题反相条件 | `m_isBorder && TargetTheme() == Light` | `RevealBrush.cpp:684` | `const bool isInverted = m_isBorder && (TargetTheme() == ApplicationTheme::Light);` |
| 回退模式 | `disabledByPolicy \|\| AlwaysUseFallback \|\| XboxNotMouse \|\| interIsland` | `RevealBrush.cpp:1018-1024` | `m_isInFallbackMode = m_isDisabledByMaterialPolicy \|\| AlwaysUseFallback() ...` |
| 回退时画什么 | `FallbackColor` 纯色刷；`A==0` → 不画 | `RevealBrush.cpp:687-701` | `m_brush = compositor.CreateColorBrush(fallbackColor);` |
| 噪声 | 只给**悬停**刷；边框不贴噪声 | `RevealBrush.cpp:676-682`、`:501-505` | `if (!m_isBorder) { ... SetSourceParameter(L"Noise", ...) }` |
| 边框无底色版本 | `hasBaseColor == false` 时直接返回颜色矩阵 | `RevealBrush.cpp:643-648` | `// No base color, just return the color matrix effect.` |

**读法（逐像素语义）**：
1. `SceneLightingEffect` 用一盏 SpotLight 算漫反射：`光色 × 衰减 × 锥形`（镜面 0，环境 0）。
2. 边框：光 → 亮度转 alpha（×2）→ 以该 alpha 把光色 source-over 到底色上。暗主题光把边框**提亮**，
   亮主题 RGB 取负 → 把边框**压暗**（同一条 alpha）。
3. 悬停底：光 + 环境灰 0.5 → 亮度转 alpha → `2·L − 1`（`ArithmeticComposite` + `Offset −1`）。
   环境 0.5 映射到 0，光越亮结果越大；即「光减去环境基线后线性放大 2 倍」，等价于叠加光。
4. 边框刷不贴噪声；悬停刷用噪声 alpha（`0.85 + 0.15·noise`）遮 SLE，抑制色带。

> **Kanesumi 的实现取舍**：不搬 Win2D 效果图，按上表语义在着色器里直接算
> `out = source-over(light_color × (intensity × cone × attenuation), base_color)`
> （`kanesumi-canvas/src/reveal.rs` 出几何，`cpu_raster.rs` 的 `fill_reveal` 与
> `canvas_v2/shaders.wgsl.rs` 的 kind 8/9 同一条公式）。暗主题 `light_color` 取白
> （提亮），亮主题取黑（压暗，等价于源里只对边框生效的反相矩阵）；锥间曲线与衰减
> 归一化的临时口径见 §十二 第 1–2 条（T89）。

## 七、什么时候**没有**光（逐条给源码行）

| 条件 | 行为 | 源文件:行号 | 原文 |
|---|---|---|---|
| **触摸指针**（边框光，移动） | `PointerMoved` 只在 `PointerDeviceType::Mouse` 时开灯 | `Lights/RevealBorderLight.cpp:372-376` | `if (...PointerDeviceType() == ...::Mouse && !m_gotPointerCaptureLostDueToDManip) { SwitchLight(true); }` |
| 触摸按下（边框光） | `PointerEntered` / `PointerPressed` **不限指针类型**开灯（触摸按下也会亮） | `Lights/RevealBorderLight.cpp:340-345`、`:382-387` | `strongThis->SwitchLight(true);` |
| 触摸松手（边框光） | `PointerReleased` 且 Touch → 关灯 | `Lights/RevealBorderLight.cpp:391-399` | `if (...PointerDeviceType() == ...::Touch) { SwitchLight(false); }` |
| 笔 / 触摸失去捕获（边框光） | `PointerCaptureLost` → 关灯，并置 DManip 标记 | `Lights/RevealBorderLight.cpp:403-414` | `SwitchLight(false); ... Pen \|\| Touch → m_gotPointerCaptureLostDueToDManip = true` |
| 触摸悬停光 | 触摸走「模拟触摸」路径；RS2 用 1ms 颜色动画兜底，RS3+ 直接开关（源注释） | `Lights/RevealHoverLight.cpp:22-27` | `For RS2 ... we use a 1ms color animation ... For RS3+, we directly switch light on/off` |
| **关闭透明效果**（光） | `InAppTransparencyPolicy() == Opaque` → 光被策略禁用 | `Lights/MaterialHelper.cpp:329-331` | `isDisabledByMaterialPolicy = (materialProperties.InAppTransparencyPolicy() == TransparencyPolicy::Opaque && !IgnoreAreEffectsFast()) \|\| SimulateDisabledByPolicy()` |
| 关闭透明效果（刷） | 同上 + `RevealBorderLightUnavailable()`；刷回退成纯色 | `Lights/MaterialHelper.cpp:512-525`、`Materials/Reveal/RevealBrush.cpp:1018-1024` | `IsDisabledByInAppTransparencyPolicy(...)` / `IsInFallbackMode()` |
| 省电模式 / 合成能力不足 / 高级效果关闭 | `UpdatePolicyStatus` 置 `m_isDisabledByMaterialPolicy`，所有光跟随 | `Lights/MaterialHelper.cpp:906-926` | `isDisabledByPolicy = m_simulateDisabledByPolicy \|\| (isEnergySaverMode \|\| !areEffectsFast \|\| !advancedEffectsEnabled)` |
| 策略变化时关光 | `LightPolicyChangedHelper`：禁用时释放合成资源 | `Lights/MaterialHelper.cpp:231-246` | `if (instance->m_isDisabledByMaterialPolicy) { instance->ReleaseCompositionResources(); ... }` |
| **高对比** | Reveal 刷在 HighContrast 主题字典里被替换成 `SolidColorBrush`（系统色），因此没有 `RevealBrush`、没有光 | `Materials/Reveal/RevealBrush_rs2_themeresources_v1.xaml:710-909`（背景刷 `:749-750` 起，边框刷 `:800` 起） | `<SolidColorBrush x:Key="SystemControlBackgroundBaseLowRevealBackgroundBrush" Color="{ThemeResource SystemColorButtonFaceColor}" />` |
| 高对比（边框） | 同上，边框键全部 `SolidColorBrush`；透明键保持 `Transparent` | `RevealBrush_rs2_themeresources_v1.xaml:763-800` | `<SolidColorBrush x:Key="SystemControlBackgroundBaseHighRevealBorderBrush" Color="{ThemeResource SystemColorButtonFaceColor}" />` |
| 回退模式（Xbox 非鼠标 / inter-island / AlwaysUseFallback） | 回退纯色刷，不建效果链 | `Materials/Reveal/RevealBrush.cpp:1013-1024` | `IsOnXboxAndNotMouseMode() \|\| m_isInterIsland` |
| **窗口失活** | **未在源中**：`RevealHoverLight` / `RevealBorderLight` / `RevealBrush` 都不监听窗口 `Activated`。同一参考仓里只有 `AcrylicBrush` 监听（`Materials/Acrylic/AcrylicBrush.cpp:163`、`:525`）。WINUI 共享光路径由 OS 合成器管理，不在本仓 | `Materials/Acrylic/AcrylicBrush.cpp:163`（反例） | `m_windowActivatedToken = currentWindow.Activated({ this, &AcrylicBrush::OnCurrentWindowActivated });` |
| **指针离开窗口** | `CoreWindow.PointerExited` → 边框光关灯（250ms 渐隐） | `Lights/RevealBorderLight.cpp:349-355` | `strongThis->SwitchLight(false);` |
| 指针离开控件 | 控件 VSM 回 `Normal` → 刷的 `RevealBrush.State = Normal` → 悬停光 `AnimToOff` | `Materials/Reveal/RevealBrush.cpp:1089-1125`、`Lights/RevealHoverLight.cpp:356-371` | `internalHoverLight->GoToState(targetState);` / `case RevealBrushState::Normal: GotoLightState(LightEvents::GotoNormal);` |

## 八、暗 / 亮 / 高对比三套的 Reveal 刷取值

> 源：`Materials/Reveal/RevealBrush_rs2_themeresources_v1.xaml`（暗 = `Default` `:12-359`，
> 亮 = `Light` `:361-708`，高对比 = `HighContrast` `:710-909`）。每刷三元组
> `Color`（光叠的底色）/ `FallbackColor`（回退纯色）/ `TargetTheme`。
> **不透明度**写在颜色的 alpha 里（`#AARRGGBB`）。

**Reveal 基础色（暗 / 亮 / 高对比三套，**亮色不是同值**）**

| 令牌 | 暗值 | 亮值 | 高对比值 | 源行（暗 / 亮 / HC） |
|---|---|---|---|---|
| `SystemRevealBaseHighColor` | `#F2FFFFFF` | `#E6000000` | `#FFFFFFFF` | `:32` / `:381` / `:730` |
| `SystemRevealBaseLowColor` | `#30FFFFFF`（白 18.8%） | `#2E000000`（黑 18%） | `#33FFFFFF` | `:33` / `:382` / `:731` |
| `SystemRevealBaseMediumColor` | `#91FFFFFF` | `#8A000000` | `#99FFFFFF` | `:34` / `:383` / `:732` |
| `SystemRevealBaseMediumHighColor` | `#C2FFFFFF` | `#B8000000` | `#CCFFFFFF` | `:35` / `:384` / `:733` |
| `SystemRevealBaseMediumLowColor` | `#61FFFFFF`（白 38%） | `#61000000` | `#66FFFFFF` | `:36` / `:385` / `:734` |
| `SystemRevealListLowColor` | `#18FFFFFF`（白 9.4%） | `#17000000` | `#19FFFFFF` | `:48` / `:397` / `:746` |
| `SystemRevealListMediumColor` | `#30FFFFFF`（白 18.8%） | `#2E000000` | `#33FFFFFF` | `:49` / `:398` / `:747` |

> **亮色主题的 Reveal 色是「黑 + 更小的 alpha」**（`#2E000000` 等，源注释「copied from
> generic.xaml and adjusted by 10%」）；暗色是「白 + 略大的 alpha」。**不能把暗值当两套共用**
> ——这是本文件第一版的错误，已按源逐行更正。

**刷三元组（rl-2 直接要用的键）**

| 键 | 暗 `Color` / `FallbackColor` | 亮 `Color` / `FallbackColor` | 高对比 | 源行（暗 / 亮） |
|---|---|---|---|---|
| `SystemControlBackgroundBaseLowRevealBackgroundBrush` | `#30FFFFFF` / `#33FFFFFF` | `#2E000000` / `#33000000` | `ButtonFace` 纯色 | `:52-56` / `:401-405` |
| `SystemControlBackgroundAltHighRevealBackgroundBrush` | `#F2000000` / 同 | `#FF000000` / 同 | `ButtonFace` | `:62-66` / `:411-415` |
| `SystemControlHighlightListLowRevealBackgroundBrush` | `#18FFFFFF` / `#19FFFFFF` | `#17000000` / `#19000000` | `Highlight` | `:87-91` / `:436-440` |
| `SystemControlHighlightListMediumRevealBackgroundBrush` | `#30FFFFFF` / `#33FFFFFF` | `#2E000000` / `#33000000` | `Highlight` | `:82-86` / `:431-435` |
| `SystemControlHighlightAccentRevealBackgroundBrush` | `SystemAccentColor` / 同 | 同 | `Highlight` | `:67-71` / `:416-420` |
| `SystemControlHighlightAccent3RevealBackgroundBrush` | `AccentDark3` / 同 | `AccentLight3` / 同 | `Highlight` | `:72-76` / `:421-425` |
| `SystemControlHighlightAccent2RevealBackgroundBrush` | `AccentDark2` / 同 | `AccentLight2` / 同 | `Highlight` | `:77-81` / `:426-430` |
| `SystemControlBackgroundBaseMediumLowRevealBaseLowBackgroundBrush` | `#30FFFFFF` / `#66FFFFFF` | `#2E000000` / `#66000000` | `ButtonFace` | `:92-96` / `:441-445` |
| `SystemControlHighlightBaseMediumLowRevealAccentBackgroundBrush` | `SystemAccentColor` / `#66FFFFFF` | 同 / `#66000000` | `Highlight` | `:97-101` / `:446-450` |
| `SystemControlHighlightListMediumRevealListLowBackgroundBrush` | `#18FFFFFF` / `#33FFFFFF` | `#17000000` / `#33000000` | `Highlight` | `:102-106` / `:451-455` |
| `SystemControlHighlightAccent3RevealAccent2BackgroundBrush` | `AccentDark2` / `AccentDark3` | `AccentLight2` / `AccentLight3` | `Highlight` | `:107-111` / `:456-460` |
| `SystemControlTransparentRevealBackgroundBrush` | `Transparent` / `Transparent` | 同 | `Transparent` | `:57-61` / `:406-410` |
| `SystemControlBackgroundTransparentRevealBorderBrush` | `Transparent` / `Transparent` | 同 | `ButtonText` | `:194-198` / `:543-547` |
| `SystemControlHighlightTransparentRevealBorderBrush` | `Transparent` / `Transparent` | 同 | `Highlight` | `:199-203` / `:548-552` |
| `SystemControlHighlightBaseMediumLowRevealBorderBrush` | `#61FFFFFF` / `#66FFFFFF` | `#61000000` / `#66000000` | `Highlight` | `:234-238` / `:583-587` |
| `SystemControlTransparentRevealListLowBorderBrush` | `#18FFFFFF` / `Transparent` | `#17000000` / `Transparent` | `Transparent` | `:169-173` / `:518-522` |
| `SystemControlBackgroundBaseHighRevealBorderBrush` | `#F2FFFFFF` / `#F2FFFFFF` | `#E6000000` / `#E6000000` | `ButtonFace` | `:119-123` / `:468-472` |

> Fallback 值取自 OS `themeresources.xaml` 的 `System*Color`（`docs/research/2026-09-22_controls.md:61`、
> `:379-381`、`:485`）；`SystemReveal*Color` 的 `Color` 一律取本表 §八 上半部分的 WinUI 2.x 值。

> **亮主题有两处差别**：① 颜色换成黑系（`#2E000000` 等，见上）；② 边框矩阵反相
> （`RevealBrush.cpp:74-80`、`:684`），同一 alpha 的边框在亮色下被算成「压暗」而不是「提亮」。
> HC 没有 Reveal 刷，因此没有光效；回退色 = 系统色（`SystemColorButtonFaceColor` /
> `HighlightColor` / `ButtonTextColor` / `HighlightTextColor`）。

## 九、Win10 / WinUI 2 控件样式里的 Reveal 刷（rl-2 输入）

> **先分清「默认样式」与「可选 `*RevealStyle`」**：Win10 里 Button / ListViewItem / ComboBoxItem /
> CommandBar 的**默认**样式**不用** Reveal；Reveal 刷只挂在同名的可选样式里（`ButtonRevealStyle` 等）。
> MenuFlyout / NavigationView / TreeView / CalendarView / MediaTransportControls / RadioMenuFlyoutItem
> 是**默认**样式就用；GridViewItem 在 WinUI 2.x 的默认样式也 `BasedOn` 了 RevealStyle（OS 闭源侧待补核）。
> rl-2 只给 9.1 的控件接线；9.2 的可选样式另做显式开关（rl-2 §一-2）。

### 9.1 默认样式就用 Reveal（rl-2 直接接线）

| 控件 | 状态 | 背景刷 | 边框刷 | 源行 |
|---|---|---|---|---|
| MenuFlyoutItem | Normal / PointerOver / Pressed / Disabled | `TransparentReveal` / `HighlightListLowReveal` / `HighlightListMediumReveal` / `Transparent` | `Transparent` / `TransparentRevealBorder` ×2 / `Transparent` | `MenuFlyout_themeresources_v1.xaml:64-71` |
| ToggleMenuFlyoutItem | 同上四态 | 同上 | 同上 | `MenuFlyout…v1.xaml:73-80` |
| MenuFlyoutSubItem | Normal / PointerOver / Pressed / SubMenuOpened / Disabled | `TransparentReveal` / `HighlightListLowReveal` / `HighlightAccentReveal` / `HighlightListLowReveal` / `Transparent` | `Transparent` / `TransparentRevealBorder` ×3 | `MenuFlyout…v1.xaml:82-91` |
| NavigationViewItem | Normal / PointerOver / Pressed / Selected / SelectedPointerOver / SelectedPressed | `TransparentReveal` / `HighlightListLowReveal` / `HighlightListMediumReveal` 循环 | `BackgroundTransparentRevealBorder` / `HighlightAltTransparentRevealBorder` ×2 | `NavigationView_rs2…v1.xaml:14-37`；默认态见 `NavigationView_v1.xaml:583-599` |
| TreeViewItem | Normal / PointerOver / Pressed | `TransparentReveal` / `HighlightListLowReveal` / `HighlightListMediumReveal` | `TreeViewItemBorderBrush*` 在 Over/Pressed 设 `HighlightAltTransparentRevealBorder` | `TreeView_themeresources_v1.xaml:10-31`；默认样式 `TreeViewItem_v1.xaml:11` `BasedOn ListViewItemRevealStyle` |
| TreeViewItem | Selected / SelectedPointerOver / SelectedPressed | `HighlightAccent3Reveal` / `HighlightAccent2Reveal` / `HighlightListMediumReveal` | `BackgroundTransparentRevealBorder` ×2 | `TreeView…v1.xaml:14-16,31-32` |
| CalendarView（日格） | Normal（暗 / 亮） | `CalendarViewCalendarItemRevealBackground` → `TransparentReveal` | `TransparentRevealBorder` | `CalendarView…v1.xaml:31-32,87-88`；默认样式 `:108-127` BasedOn `CalendarViewRevealStyle`；HC `:59` 用 `AltHigh`（无光） |
| MediaTransportControls（AppBar 子按钮） | Normal / PointerOver / Pressed | 基于 `AppBarButtonRevealStyle` 三态刷 | 同 AppBarButton | `MediaTransportControls…v1.xaml:41,47,326-329,446-461` |
| RadioMenuFlyoutItem | 同 ToggleMenuFlyoutItem（模板注释写明） | `ToggleMenuFlyoutItemRevealBackground*` | `ToggleMenuFlyoutItemRevealBorderBrush*` | `RadioMenuFlyoutItem_rs5…v1.xaml:10-14,42-73` |
| GridViewItem | Normal / PointerOver / Pressed / Selected / SelectedPointerOver / SelectedPressed | `TransparentReveal` / `HighlightListLowReveal` / `HighlightListMediumRevealListLow` / `HighlightAccentReveal` / `HighlightAccent2Reveal` / `HighlightAccent3RevealAccent2` | `TransparentRevealBorder` | 默认样式 `CommonStyles/GridViewItem_themeresources_v1.xaml:3-5`；刷 `RevealBrush_rs2…v1.xaml:329-336`（WinUI 2.x 默认，OS 侧待补核） |

> **TabView** 不是 Win10 收件箱控件；WinUI 2.6 的默认模板在滚动按钮上直接用了
> `RepeatButtonRevealStyle`（`TabView/TabView_v1.xaml:197,220`），状态刷同 9.2 的 RepeatButton。
> 若 rl-2 只按「Win10 默认控件」接线，TabView 可不算；要覆盖 WinUI 2 组件时再加。

### 9.2 仅可选 `*RevealStyle`（默认不用；rl-2 用 `with_reveal(true)` 开关）

> 刷键定义在 `Materials/Reveal/RevealBrush_rs2_themeresources_v1.xaml:241-355`；
> 可选样式定义在同文件 `:912+`（Button / RepeatButton / ToggleButton / AppBarButton / AppBarToggleButton /
> ListViewItem / GridViewItem / ComboBoxItem），`CommandBarRevealStyle` 在 `:1925`（空标记样式）。

| 可选样式 | 状态 → 背景刷 / 边框刷 | 源行 |
|---|---|---|
| `ButtonRevealStyle` | Normal `BaseLowReveal` / `BackgroundTransparentRevealBorder`；PointerOver 同背景 / `HighlightBaseMediumLowRevealBorder`；Pressed `BaseMediumLowRevealBaseLow` / `HighlightTransparentRevealBorder`；Disabled `BaseLowBrush`（非 Reveal）/ `DisabledTransparentBrush` | `RevealBrush_rs2…:241-248` |
| `RepeatButtonRevealStyle` | 同 Button 四态 | `:250-257` |
| `ToggleButtonRevealStyle` | Normal / PointerOver / Pressed 同 Button；Checked / CheckedPointerOver `HighlightAccentReveal` / `HighlightAltTransparentRevealBorder`；CheckedPressed `HighlightBaseMediumLowRevealAccent` / `HighlightTransparentRevealBorder`；Indeterminate 同 Normal 三态 | `:259-281` |
| `AppBarButtonRevealStyle` | Normal / PointerOver / Pressed：`TransparentReveal` / `HighlightListLowReveal` / `HighlightListMediumRevealListLow`；边框 `BackgroundTransparentRevealBorder` / `TransparentRevealListLowBorder` ×2 | `:293-299` |
| `AppBarToggleButtonRevealStyle` | 同 AppBarButton 背景；边框 `BackgroundTransparentRevealBorder` / `HighlightTransparentRevealBorder` ×2 | `:302-311` |
| `AppBarEllipsisButtonRevealStyle` | `TransparentReveal` / `HighlightListLowReveal` / `HighlightListMediumReveal`；边框 `BackgroundTransparentRevealBorder` ×3 | `:284-290` |
| `ListViewItemRevealStyle` | Normal / PointerOver / Pressed：`TransparentReveal` / `HighlightListLowReveal` / `HighlightListMediumRevealListLow`；Selected / SelectedPointerOver / SelectedPressed：`HighlightAccent3Reveal` / `HighlightAccent2Reveal` / `HighlightAccent3RevealAccent2`；边框 `Transparent` / `TransparentRevealBorder` ×2（选中透明） | `:318-327`；样式定义 `:1927+` |
| `GridViewItemRevealStyle` | 同 ListViewItem 六态（Selected 用 `HighlightAccentReveal` 而非 Accent3）；边框 `TransparentRevealBorder` | `:329-336`；样式定义 `:1982+` |
| `ComboBoxItemRevealStyle` | `TransparentReveal` / `HighlightListLowReveal` / `HighlightListMediumRevealListLow` / `HighlightAccent3Reveal` / `HighlightAccent2Reveal` / `HighlightAccent3RevealAccent2`；边框 `TransparentBrush` / `TransparentRevealBorder`（Over/Pressed） | `:338-355` |
| `CommandBarRevealStyle` | 空标记样式，本身没有状态刷；CommandBar 默认样式（`CommandBar_themeresources_v1.xaml:78`）不用 Reveal，`CommandBarWithoutRevealStyle` 在 `:969` | `RevealBrush_rs2…:1925` |

### 9.3 OS 闭源 `themeresources.xaml` 待补核

`docs/research/2026-09-22_uwp_constants.md` 已摘的 `*Reveal*` 键是**尺寸与主题厚度**
（`ButtonRevealBorderThemeThickness` 2、`ListViewItemRevealBorderThemeThickness` 1 等，见该文 L618-989），
不是「状态 → 刷」映射；`docs/CONTROL_SPEC.md` L1061-1064 已摘 TreeViewItem 的 Over / Pressed / Selected 三态
（`ListLow` / `ListMedium` / `Accent3`），与 9.1 一致。**OS 侧 Button / ListViewItem / ComboBoxItem /
GridViewItem / AppBar\* 的默认样式到底用不用 Reveal、逐键怎么映射，标「待 Windows 补核」**；
本卡不把 WinUI 2.x 的可选样式当 OS 默认。

## 十、Reveal Focus（焦点光）—— 只记事实

| 名称 | 值 | 源文件:行号 | 原文 |
|---|---|---|---|
| 应用级焦点视觉类型（资源） | `False`（= 不用 Reveal 焦点） | `docs/research/2026-09-22_uwp_constants.md:1098`；源 `themeresources.xaml` L331(D) / L2089(HC) / L4247(L) | `<x:Boolean x:Key="IsApplicationFocusVisualKindReveal">False</x:Boolean>` |
| NavigationView 里的用法 | 仅当 `FocusVisualKind == Reveal` 才用 Reveal 焦点样式 | `NavigationView/NavigationViewItem.cpp:416`、`:429` | `if (SharedHelpers::IsRS4OrHigher() && winrt::Application::Current().FocusVisualKind() == winrt::FocusVisualKind::Reveal)` |
| `Application.FocusVisualKind` 的缺省值 | **未在源中**（`Application` 属 OS XAML，本参考仓只有消费点） | `NavigationView/NavigationViewItem.cpp:416` | — |

> 事实：桌面 Win10 默认由资源 `IsApplicationFocusVisualKindReveal=False` 决定为**非 Reveal**
> （高可见性焦点框）；Reveal 焦点是 RS4+ 的可选项。rl-1 不实现焦点光。

## 十一、TestUI 五个示例页（rl-2 的 Gallery Reveal 页输入）

> 源：`Materials/Reveal/TestUI/Reveal{Basic,Color,Fallback,List,Markup}Page.xaml`（任务书点名的五页）。
> 同目录还有 `RevealStatesPage` / `RevealScenario*` / `RevealRegressionTestsPage` 等辅助页，不逐页摘；
> 需要更多状态组合时按文件名回源。

| 页 | 展示什么 | 关键控件 / 资源 | 源行 |
|---|---|---|---|
| Basic | CommandBar + AppBar 按钮的 Reveal 三态，同屏放非 Reveal 对照；可切主题、切 `CommandBarDefaultLabelPosition` | `CommandBarRevealStyle`、`AppBarButtonRevealStyle`、`AppBarToggleButtonRevealStyle`；`OnBackgroundColorButtonClick`、`OnChangeDefaultPositionClick` | `RevealBasicPage.xaml:14-21,48,73-74` |
| Color | 逐刷键的色板：背景刷做成 200×36 色块、边框刷做成 3px 边框色块；`Check Brush Resources` 校验资源存在（Light/Dark × RS1/RS2 四个根） | `ButtonRevealStyle` 外包 `BackgroundBrushDataTemplate` / `BorderBrushDataTemplate`；`CheckBrushes` | `RevealColorPage.xaml:12-44,70-72,160-169` |
| Fallback | 本地覆写 `RevealBackgroundBrush` / `RevealBorderBrush` 的 `FallbackColor`（含 `Orange` 与系统色），`Force Fallback` 开关；极端尺寸（100×100 / MaxWidth 50×100） | `AlwaysUseFallbackButton`、`LargeButton`、`NarrowButton`；Button / RepeatButton / ToggleButton（三态） | `RevealFallbackPage.xaml:14-43,52-67` |
| List | ListView / GridView 的 Reveal 与非 Reveal 对照；可拖、普通、禁用、空行；多选 + 复选框；`GridViewItemRevealStyle` | `DefaultListViewItemStyle`、`GridViewItemRevealStyle`、`ListViewItem` 默认样式 | `RevealListPage.xaml:20-85` |
| Markup | 纯标记创建 Reveal 内容：`NavigationView` + `CommandBar` + `AppBarButton`，`Run Test` 检查 | `controls:NavigationView`、`CommandBar`、`AppBarButton` | `RevealMarkupPage.xaml:19-26` |

> rl-2 的 Gallery 页建议按 Basic（控件矩阵 + 主题切换）→ Color（刷键色板）→ Fallback（回退开关）
> → List（列表/网格状态）→ Markup（声明式创建）组织；每页的交互结果用 `testing::RevealFixture`
> 或元素树行为转录断言，不靠截图。

## 十二、未在源中 / 推断与登记

| # | 项 | 状态 | 处理 |
|---|---|---|---|
| 1 | Composition `SpotLight` 的锥形衰减**曲线形状**（内锥到外锥之间是线性、平滑还是别的） | 一手源只有内外锥角与强度，曲线在闭源合成器里 | 本仓取**线性角度插值**；登记 `CANON_VS_TEMPORARY.md` T89 |
| 2 | 衰减公式里距离 `d` 的**单位 / 归一化**（直接取逻辑像素会让 1/(1+3·128) ≈ 0.0026，光不可见） | 一手源只给 `Constant/Linear/QuadraticAttenuation` 系数，无归一化说明 | 本仓按「横向半径 / 外锥半径」归一化（0 = 光心，1 = 外锥边）；登记 T89 |
| 3 | 二次衰减系数 | 未在源中（从未赋值） | 取 0（Composition 默认值也不在源中） |
| 4 | 窗口失活关光 | 未在源中（Reveal 组件无 `Activated` 监听） | 本仓按「失活关光」实现（任务书第 3 条要求）；登记 T90 |
| 5 | `SpotLight.Direction` 缺省值 | 未在源中（Reveal 从不设 Direction） | 取 `(0,0,-1)`（垂直向下）；登记 T89 |
| 6 | OS `themeresources.xaml` 的逐控件状态映射 | 本卡期间无 Windows | 按 WinUI 2.x 同名键（§九），OS 侧「待 Windows 补核」 |
| 7 | `MediaTransportControls` 的独立 Reveal 刷 | 源中只见 `BasedOn="{StaticResource AppBarButtonRevealStyle}"` 与 AppBar 三态键 | 按 AppBarButton 记录（§九） |
| 8 | 底光只照「指针所在控件」的实现 | 一手源是**逐控件** `RevealHoverLight`（`RevealBrush.cpp` 的 `internalHoverLight`），本仓没有逐控件光对象 | 以「指针在命令矩形内」近似：嵌套控件会同时亮，按下拖出控件光即断；登记 `CANON_VS_TEMPORARY.md` T91 |
