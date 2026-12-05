# ac-1 · 亚克力：窗口背后实时模糊（HostBackdrop）为主，in-app 为辅

> 上位：用户 2026-12-05「我需要真的亚克力效果，参考 win10 的做法，低成本合成」；同日复核：
> 「看 Win10 设置的结构，左侧是亚克力，后面有窗口也会模糊化，不是仅壁纸预渲染；估计是瞬时切片采样」
> 「KWin 按 KWin 自己的走法，我们按 Ether 自己的方案」。前一版交付 `reports/acrylic.md`（3b43b9c）。
> **状态：已完成（2026-12-05；t14p 2× 性能 / 锁屏 / Settings 形态待真机）。**
> 两条 HostBackdrop 路径：Ether `behind`（`oc/ac-1b`）与 KWin `ext_background_effect_v1`
> （`oc/ac-1k`；`org_kde_kwin_blur` 已被 KWin 6.8 移除，任务书旧名仅作历史）。
> in-app 亚克力（§三-4）按任务书允许拆出，未在本卡实施。报道见 `docs/elegance/reports/ac-1.md`。

## 一、对 3b43b9c 的复核

1. 模糊只在 Gallery 私有的 `acrylic_pane.rs` 里，CPU 读壁纸文件烘焙；窗口背后有别的窗口时看不到——
   这正是用户指出的问题。渲染器与控件都不具备亚克力能力。
2. 合成器路径同样只有壁纸：Ether `compositor/src/render/backdrop.rs:323`「behind 源仍按 wallpaper 画」
   （`docs/research/backdrop_m3/PROTOCOL.md` A 段的限制，B 段未做）；harness `BackdropMaterial`
   没有 `source` 字段，从不发 `set_source(behind)`。
3. 数值取自 WinUI2 `Deprecated_themeresources`，亮色侧栏成饱和青色（`~/.local/state/kanesumi/dg-3/acrylic-light-2x.png`）。
4. Acrylic 页「示例待补」。

## 二、目标形态（对齐 Win10 设置）

左侧窗格 = **HostBackdrop**：模糊的是窗口身后**此刻已合成的一切**（壁纸 + 其他窗口 + Dock），身后窗口移动 /
变化时跟着变。做法即「瞬时切片采样」：合成到该窗口之前，把下方已合成内容的窗格区域切下来 → 降采样 → 模糊 →
着色 → 垫在窗格下面；下方区域没有损伤就复用上一帧结果，静止时零重算。

| 合成器 | 走法 |
|---|---|
| Ether | `ether_backdrop_v1`：`set_source(behind)` + `set_region(窗格)` + `set_material`；合成器补 **B 段**（下文 §三-1） |
| KWin | KWin 自己的 `org_kde_kwin_blur`：对窗格区域 `set_region` + `commit`，KWin 负责模糊身后；客户端在窗格上画半透明 tint |
| 其他（sway / GNOME / 无协议） | 画 fallback 纯色（Win10 关闭透明效果时就是纯色）。**不再读壁纸文件烘焙。** |

## 三、要做的

1. **Ether 合成器 B 段**（Ether 仓，合成器渲染属调度者专属，参 Ether `docs/DISPATCHER.md`；协议不改，
   spec 已有 `source = behind`）：录到带 `behind` 背板的表面时，把已录元素前缀中与 region（外扩 3σ）相交的部分
   渲进离屏纹理 → 1/4 降采样 → 现有盒式 / 高斯 pass → 着色 → 作为该表面下方元素。损伤联动：前缀元素在区域内
   有损伤才重算；锁屏一律按 wallpaper（协议已规定）。实施位置 `compositor/src/render/backdrop.rs`，
   开放问题见 PROTOCOL.md §三（是否单独 `OutputDamageTracker`）。
2. **harness**：`BackdropMaterial` 加 `source: Wallpaper | Behind`（缺省 Wallpaper，保持 Dock / 锁屏现状），
   `platform/backdrop.rs` 发 `set_source`；新增 `org_kde_kwin_blur` 绑定（只在 KWin 广播该全局时启用），与
   `ether_backdrop_v1` 同一个能力探测出口，应用不分辨合成器。
3. **controls / 主题**：主题出 HostBackdrop 窗口画刷（tint、tint_opacity、fallback 取 SDK，见 §四）；
   NavigationView 加窗格背景属性（缺省 = 该画刷，与 Win10 设置一致），由控件自己下发区域，应用零代码。
   「关闭透明效果」/ 高对比 / 能力不可用 → fallback 纯色。
4. **in-app 亚克力（第二步，可拆卡）**：Compact 浮层展开压在本窗口页面上时，身后是本应用自己的内容，合成器看不到；
   这一块由 `kanesumi-render` 做（`SceneCommand::Backdrop`：在命令处切开 target pass，拷下方区域 → 降采样模糊 →
   合成），CPU 光栅同语义。弹层（Flyout / Menu）是独立 surface，直接走第 1–2 条的 `behind`。
5. **Gallery**：删 `acrylic_pane.rs` 与壁纸烘焙接线（旧 `gallery_acrylic.rs` 随 dg-3b）；Acrylic 页补示例；
   `ACRYLIC_RECIPE.md` 改写 §一（Backdrop = in-app、HostBackdrop = 窗口背后）与 §四。

## 四、数值（Windows SDK 10.0.26100 `Generic/themeresources.xaml`）

| 资源 | Source | Tint | TintOpacity | Fallback |
|---|---|---|---|---|
| `SystemControlChromeMediumLowAcrylicWindowMediumBrush`（行 1343） | HostBackdrop | ChromeAltHigh | 0.6 | ChromeMediumLow |
| `SystemControlAcrylicWindowBrush`（行 1333） | HostBackdrop | ChromeAltHigh | 0.8 | ChromeMedium |
| `SystemControlTransientBackgroundBrush`（弹层，行 329 / 4245） | HostBackdrop | ChromeAltHigh | 0.8 | ChromeMediumLow |
| `SystemControlChromeMediumLowAcrylicElementMediumBrush`（NavView 浮层，行 1344） | Backdrop | ChromeAltHigh | 0.6 | ChromeMediumLow |

暗：ChromeAltHigh `#1C1C1C`、ChromeMedium `#1F1F1F`、ChromeMediumLow `#2B2B2B`；亮：`#FFFFFF` / `#E6E6E6` / `#F2F2F2`。
**定值（Ether `docs/DECISIONS_2026-12-05.md` §2）**：窗格取第二行 `SystemControlAcrylicWindowBrush`
（tint ChromeAltHigh @ **0.8**，fallback ChromeMedium）；弹层取第三行。理由：身后纯白时暗色白字约 9:1（0.6 只有约 4.5:1）。

## 五、验收

- Ether（t14p 真机或无头）：窗格身后放一个彩色窗口并移动，连拍 ≥3 帧，窗格内对应位置颜色随之变化（采样点数字）；
  静止 60 帧背板重算计数 = 0；2× 下一次重算耗时（GPU 计时）；关掉身后窗口 → 窗格只剩壁纸模糊。
- KWin（Arch Plasma）：同样的身后窗口场景截图；KWin 未开模糊特效时退回纯色。
- sway：纯色 fallback 截图。
- 单测：harness 能力探测三分支；`source` 双缓冲随 commit 生效；主题画刷取值与 §四逐项一致。
- 截图亲自看；与 Win10 设置的对照图（如有）并排。

## 六、禁止 / 止损

- 不改 `ether_backdrop_v1` 协议；不新增 crate 依赖（`org_kde_kwin_blur` 用现有 `wayland-scanner` 生成，XML 入仓）。
- B 段在 t14p 2× 下一次重算 > 2 ms 或静止帧有重算 → 停手报告，不靠降半径凑数。
- 锁屏不得出现 `behind` 内容。三次同错停手。
