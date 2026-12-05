# ac-1 · 亚克力进渲染器（AcrylicBrush，in-app 优先）

> 上位：用户 2026-12-05「我需要真的亚克力效果，参考 win10 的做法，低成本合成」与同日复核
> 「我们其实需要亚克力渲染效果」。前一版交付 `reports/acrylic.md`（`oc/acrylic` 3b43b9c）。
> **状态：待用户确认，未派。**

## 一、为什么要重做（对 3b43b9c 的复核）

1. **不是渲染效果**：模糊发生在 `kanesumi-gallery/src/acrylic_pane.rs`，CPU 读壁纸文件烘焙成位图。
   渲染器（`kanesumi-render`）没有任何「取下方内容再模糊」的能力；控件不消费亚克力。
   别的应用想要亚克力只能抄 Gallery 的私有代码——违背「默认即优雅」。
2. **来源搞反**：`ACRYLIC_RECIPE.md` §一把 `Backdrop` 写成「应用背后的壁纸」。Win10 语义是：
   `Backdrop` = **in-app**（同一窗口内、元素下方的内容）；`HostBackdrop` = 窗口背后（桌面 / 其他窗口）。
   现实现两者都不是：读壁纸文件是对 HostBackdrop 的静态冒充；in-app 完全缺失，而 in-app 恰恰是
   客户端自己就能做、Win10 用得最多的那条。
3. **数值没取 OS 一手源**：用了 WinUI2 `Deprecated_themeresources` 的 `#FCFCFC @ 0.0`，
   亮色侧栏因此是饱和青色（截图 `~/.local/state/kanesumi/dg-3/acrylic-light-2x.png`）。
4. **Acrylic 页「示例待补」**。

## 二、真值（Windows SDK 10.0.26100 `Generic/themeresources.xaml`）

| 用途 | 资源 | Source | Tint | TintOpacity | Fallback |
|---|---|---|---|---|---|
| NavigationView 默认 / Top 窗格 | `SystemControlChromeMediumLowAcrylicElementMediumBrush`（行 1344、1598、1601） | Backdrop | ChromeAltHigh | 0.6 | ChromeMediumLow |
| NavigationView 展开内联窗格 | `NavigationViewExpandedPaneBackground`（行 1599） | —（纯色） | ChromeMedium | — | — |
| Flyout / MenuFlyout / Picker | `SystemControlTransientBackgroundBrush`（行 329、4245） | HostBackdrop | ChromeAltHigh | 0.8 | ChromeMediumLow |
| 通用 Element / Window | `SystemControlAcrylicElementBrush` / `…WindowBrush`（行 1333–1334） | Backdrop / HostBackdrop | ChromeAltHigh | 0.8 | ChromeMedium |

色值：暗 ChromeAltHigh `#1C1C1C`（亚克力段覆盖值，行 1332）、ChromeMedium `#1F1F1F`、ChromeMediumLow `#2B2B2B`；
亮 `#FFFFFF` / `#E6E6E6` / `#F2F2F2`。高对比字典里全部换成纯色（行 2087、3291 起）。
注意：**展开内联窗格是纯色，不是亚克力**；现 Gallery 在展开侧栏上铺亚克力与 Win10 不符。

## 三、要做的

1. **canvas**：`AcrylicBrush { source: Backdrop | HostBackdrop, tint, tint_opacity, luminosity_opacity: Option<f32>, fallback }`
   + `SceneCommand::Backdrop { rect, corner, brush }` + `Scene::acrylic(..)`。语义：「把本命令之前已画在
   `rect` 下方的像素模糊后，按配方合成」。主题出上表四个画刷，取值只引 §二。
2. **GPU（`canvas_v2.rs`）**：在 Backdrop 命令处切开 target pass——前段画完 → 拷 `rect` 外扩 3σ 的区域 →
   1/4 降采样 + 分离高斯（或 dual-kawase）→ 合成着色器一次完成饱和 / 亮度层 / tint / 颗粒（颗粒在最终分辨率）
   → 续画后段。损伤：下方区域（外扩 3σ）被损伤才重算模糊，否则复用上一帧模糊纹理；损伤矩形要按 3σ 外扩。
3. **CPU（`cpu_raster.rs`）**：同语义软件实现（1/4 域三遍盒式），保证候选窗等恒 CPU 路径与快照测试一致。
4. **HostBackdrop**：Ether → 现有 `ether_backdrop_v1`（只支持整面 surface；弹层是独立 surface，正好够用）；
   不可用 → 画 fallback 纯色（Win10 关透明 / 不支持时也是纯色）。**不再读壁纸文件。**
5. **控件默认**：NavigationView 关闭态 Compact、浮层展开、Top 窗格 = in-app 亚克力；展开内联 = ChromeMedium 纯色；
   Flyout / MenuFlyout / ComboBox 弹层 = Transient 画刷。「关闭透明效果」与高对比 → fallback。
6. **Gallery**：删 `acrylic_pane.rs` 与 V2 外壳的壁纸烘焙接线（旧 `gallery_acrylic.rs` 随 dg-3b）；Acrylic 页补
   in-app 示例（色块 / 图片上方叠亚克力矩形）与 Transient 示例。`ACRYLIC_RECIPE.md` 按本卡改写 §一、§四。

## 四、验收

- 单测：下方纯色 → 输出等于配方解析值（±1/255）；下方内容变化 → 模糊重算（计数器 +1），无关区域损伤 → 不重算；
  高对比 / 关透明 → fallback；GPU 与 CPU 对拍（沿用 `k-render-crate` 的逐像素测试，阈值不放宽）。
- 截图（亲自看）：Compact 浮层展开压在页面内容上、Top 窗格、MenuFlyout，亮 / 暗 × 1× / 2×；
  与 Windows 上 XAML Controls Gallery 同页对照图并排。
- 性能（t14p iGPU，2×）：320×1260 区域一次模糊重算的 GPU 耗时；静止时额外开销 = 0 次重算（计数器）。

## 五、禁止 / 止损

- 不改 `ether_backdrop_v1` 协议（若需按区域，先在 Ether 侧改 spec，另开卡）；不新增依赖；不碰旧 `App`。
- 2× 下一次重算 > 2 ms 或静止帧有重算 → 停手报告，不靠降半径凑数。
- 三次对拍不过停手写清差在哪。
