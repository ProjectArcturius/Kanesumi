# ac-1 · 亚克力：窗口背后实时模糊（进行中）

上位：`docs/elegance/tasks/ac-1-acrylic-brush.md`；用户 2026-12-05「需要真的亚克力」。
分支 `oc/ac-1`。**状态：客户端声明部分已落；合成器 B 段、KWin 绑定、主题画刷与 Gallery 收尾未做。**

## 一、已做（本提交）

- `BackdropMaterial` 新增 `source: BackdropSource`（`Wallpaper` 缺省 / `Behind`）与 `with_source`；
  协议 `set_source` 字段早有，客户端此前从不发。
- `platform/backdrop.rs` 每次重设材质时先下发 `set_source`，再发模糊 / tint / region；
  能力探测的零区域材质显式用 `Wallpaper`。
- Gallery 侧栏声明 `Behind`：合成器补 B 段后即实时取窗口背后内容；未支持时行为不变
  （协议把 behind 按 wallpaper 画，非 Ether 合成器仍走 `AcrylicPane` 回退）。
- 单测：`BackdropMaterial` 缺省 Wallpaper、`with_source(Behind)` 保留其余参数。

## 二、未做（按任务书）

1. **Ether 合成器 B 段**：录到 behind 材质时把前缀元素渲进离屏纹理 → 降采样 → 模糊 → 着色；
   损伤联动只重算区域内变化。实施位置 `compositor/src/render/backdrop.rs`，验收在 t14p。
2. **KWin 路径**：`org_kde_kwin_blur` 绑定；KWin 未开模糊特效时回纯色。
3. **主题 / 控件**：HostBackdrop 窗口画刷（tint ChromeAltHigh @0.8、fallback ChromeMedium）；
   NavigationView 窗格背景属性与区域下发。
4. **Gallery 收尾**：删 `acrylic_pane.rs` 与壁纸烘焙接线、Acrylic 页补示例、
   `ACRYLIC_RECIPE.md` 改 HostBackdrop / in-app 两层。

## 三、已知限制

- 当前只声明源，无视觉变化：Ether 合成器 A 段仍把 behind 按 wallpaper 画。
- 真实效果必须 t14p / Arch Plasma 真机验收，本机（Plasma/KWin）不满足 Ether 路径条件。
