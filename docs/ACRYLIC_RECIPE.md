# 亚克力配方（Win10 HostBackdrop 参考实现）

> 目标：真的亚克力 —— 模糊的是窗口背后**此刻已合成的一切**（壁纸 + 桌面 + 其他窗口），
> 不是「拼三块主题色再糊一下」的假底纹。
> 实现：`kanesumi-core`（画刷取值）、`kanesumi-harness`（背板协议 / KWin blur）、
> `kanesumi-gallery/src/shell.rs`（侧栏接线）；上游协议说明见 Ether
> `docs/research/backdrop_m3/PROTOCOL.md`。

## 一、两条路径

| Win10 `AcrylicBrush.BackgroundSource` | 取什么 | 我们对应 |
|---|---|---|
| `HostBackdrop` | 应用背后**所有窗口 / 内容**（实时） | Ether `ether_backdrop_v1` 的 `source = behind`；KWin 系用 `ext_background_effect_v1` |
| `Backdrop` | 应用自己的内容背后（in-app 浮层） | 计划中：`SceneCommand::Backdrop`（尚未实现） |

Wayland 客户端读不到身后的像素；实时那张只能由合成器画。Kanesumi 不再做「客户端把壁纸
预渲染成亚克力」的 `Backdrop` 替代品——那不是 HostBackdrop，身后有窗口时不会变。

## 二、取值（Windows SDK 10.0.26100 `Generic/themeresources.xaml`）

| 资源 | Source | Tint | TintOpacity | Fallback |
|---|---|---|---|---|
| `SystemControlAcrylicWindowBrush`（行 1333） | HostBackdrop | ChromeAltHigh | 0.6 → **0.8** | ChromeMedium |
| `SystemControlTransientBackgroundBrush`（弹层，行 329 / 4245） | HostBackdrop | ChromeAltHigh | 0.8 | ChromeMediumLow |
| `SystemControlChromeMediumLowAcrylicElementMediumBrush`（NavView 浮层，行 1344） | Backdrop | ChromeAltHigh | 0.6 | ChromeMediumLow |

暗：ChromeAltHigh `#1C1C1C`、ChromeMedium `#1F1F1F`、ChromeMediumLow `#2B2B2B`；
亮：`#FFFFFF` / `#E6E6E6` / `#F2F2F2`。
**定值（Ether `DECISIONS_2026-12-05` §2）**：窗口取第二行，`tint_opacity = 0.8`。
理由：身后纯白时暗色白字约 9:1；0.6 只有约 4.5:1。代码在
`MetroTheme::host_backdrop_brush()`。

## 三、层序与分工

```
合成器 / KWin：  壁纸 + 桌面 + 窗口 → 模糊（半径 = acrylic_blur）
客户端：         半透明 tint（ChromeAltHigh @ 0.8）+ 前景控件
```

- **模糊只在合成器做**：Ether 在 1/4 域跑三遍盒式（与半径无关的 O(1)），KWin 用自家模糊。
- **tint 在客户端画**：保证 Ether 与 KWin 两条路同观感，也避免协议没有 tint 时变透明。
- **fallback**：能力不可用 / 关闭透明效果 / 高对比 → 纯色 ChromeMedium，不画半透明层。
- 颗粒（noise）目前未实现；Win10 的 2% 噪点属观感细节，登记为偏离。

## 四、Gallery 接线

- `GalleryV2::take_layer_commands()` 下发
  `SetBackdrop { target: Main, material: blur + source = Behind, tint = 0 }`；
  tint 由侧栏 `Border` 画（`host_backdrop_brush()`）。
- 能力可用：根部与侧栏透明，模糊 + tint 透出窗口背后内容；
- 能力不可用：侧栏画 fallback 纯色，根部用主题 `Background`。
- 每页建页不再解码壁纸（旧 `acrylic_pane` 已删），离屏快照也走 fallback。

## 五、已知偏离

- 颗粒未做。
- in-app（浮层压在本窗口内容上）未做；弹层仍走独立 surface 的 behind。
- KWin 未开模糊特效时客户端无法探测，会呈现 tint + 不模糊的背景；见 `reports/ac-1k.md`。
- `org_kde_kwin_blur` 已被 KWin 6.8 移除（commit `7f9e0aa1`），改接标准 staging 的 `ext_background_effect_v1`；任务书旧名保留为历史。
- Ether 路径的 tint 语义是 sRGB 直接混合，与 Win10 的线性混合可能有 1–2 级色差（未逐像素对拍）。
