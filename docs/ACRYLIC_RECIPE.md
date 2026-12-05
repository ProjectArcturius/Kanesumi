# 亚克力配方（Win10 参考实现）

> 目标：真的亚克力（背后内容 / 壁纸被模糊透过），不是「拼三块主题色再糊一下」的假底纹。
> 实现：`kanesumi-canvas/src/acrylic.rs`、`kanesumi-gallery/src/acrylic_pane.rs`、
> `kanesumi-gallery/src/shell.rs`（`ether_backdrop_v1`）。

## 一、Win10 的两条路径

| Win10 `AcrylicBrush.BackgroundSource` | 取什么 | 我们对应 |
|---|---|---|
| `Backdrop` | 应用**背后**的壁纸（静态） | 客户端烘焙壁纸：`backdrop_at` |
| `HostBackdrop` | 应用背后**所有窗口 / 内容**（实时） | 合成器 `ether_backdrop_v1`（`Source::Behind` / `Wallpaper`） |

Wayland 客户端读不到身后的像素；实时那张只能由合成器画。客户端能无条件做到的是
`Backdrop` 版（壁纸），这也是 Win10 的缺省观感来源。

## 二、层序（从下到上）

Win10 亚克力不是「模糊 + 纯色」两层，而是：

1. **裁切**：按目标宽高比封面裁切背景。
2. **模糊**：降采样后做大半径高斯（我们的 1/4 分辨率 + 三遍盒式 ≈ 高斯）。
3. **饱和度**：略提饱和（约 1.1–1.15），避免模糊后发灰。
4. **亮度层（TintLuminosityOpacity）**：把亮度拉向主题目标，**保色相**。这一层是
   暗色主题在亮壁纸上仍能保住白字可读性的关键；WinUI `MicaController.h` 的常量是
   暗 0.8 / 亮 0.5（`reference/microsoft-ui-xaml/dev/Materials/Backdrop/MicaController.h`）。
5. **着色（TintColor / TintOpacity）**：Win10 旧亚克力默认暗 `#2C2C2C @ 0.15`、
   亮 `#FCFCFC @ 0.0`（`reference/.../CommonStyles/Deprecated_themeresources_any.xaml`）——
   调色相为主，压暗主要靠第 4 层，而不是把 tint 调到 0.8。
6. **噪点（noise）**：192×192 纹理平铺、约 2% 透明度。必须在**最终分辨率**叠；
   在模糊域叠会被一起糊成斑块。

Kanesumi 的实现对应：

| 层 | 实现 | 位置 |
|---|---|---|
| 裁切 + 1/4 降采样 + 3×盒式模糊 | 已有 | `backdrop_at` |
| 饱和度 | `Acrylic::saturation`（`with_saturation`） | 同上 |
| 亮度层 | `Acrylic::luminosity / luminosity_opacity`（`with_luminosity`） | 模糊域，保色相缩放 |
| 着色 | `tint / tint_opacity`（既有） | 模糊域 |
| 颗粒 | `Acrylic::grain`（`with_grain`） | 升采样后，排除混合 + 确定性哈希噪声 |

亮度层用「按 luma 比例缩放 RGB」近似 HSL 亮度混合：保色相与饱和，计算只有几个乘加。

## 三、成本

| 路径 | 每次重算的代价 | 何时重算 |
|---|---|---|
| 好客户端烘焙（320×630 @2×） | 模糊域 160×315（≈5 万像素）× 3 遍 H/V + 80 万像素升采样/颗粒 | 尺寸 / 缩放 / 主题 / 壁纸变化；结果按 key 缓存 |
| 合成器背板 | 应用侧 0；合成器离屏模糊壁纸并缓存，内容不变零重算 | 材质参数 / 区域变化 |
| 纯色兜底 | 一次 `fill_rect` | 无壁纸 / 高对比 / 关闭透明 |

关键点：**模糊只在 1/4 域做**（盒式模糊每像素 O(1)，与半径无关），升采样只做一次；
噪点用整数哈希按像素生成，不需要读资源。

## 四、Gallery V2 的接线

- 首帧前 `initial_backdrop_probe()` 探测 `ether_backdrop_v1`；可用时：
  - `take_layer_commands()` 下发 `SetBackdrop { target: Main, material }`（模糊取自
    `theme.toml` 的 `acrylic_blur` / `acrylic_tint`）；
  - 根部背景改透明，侧栏控件只叠 2% 颗粒，模糊与 tint 由合成器画。
- 不可用（KWin / sway / 离屏）时：`AcrylicPane` 客户端烘焙壁纸，配方见上表；
- 没有壁纸 / 高对比：`SurfaceVariant` 纯色。

## 五、已知偏离

- 亮度层是 luma 缩放近似，不是 Win10 的 HSL 亮度混合；色相保持好，极端高光会轻微削顶。
- 噪点是程序化哈希，不是微软的 192×192 noise 资源；幅度可调（Gallery 用 0.06）。
- 非 Ether 合成器没有 HostBackdrop（协议不存在），只能做壁纸 `Backdrop` 版。
- 合成器路径的材质目前只有 blur + tint（协议没有亮度层 / 噪点）；颗粒由客户端叠。
