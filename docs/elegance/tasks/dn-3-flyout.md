# dn-3 · 通用 Flyout

上位：`docs/RELEASE_0.2.0.md` 判据 A / B；缺口表 `docs/elegance/COVERAGE_2026-12-07.md` §一「通用浮层」。
分支 `oc/dn-3`。**前置：rl-2 已合入**。可与 dn-1 并行（不碰同一控件文件；两件都改 `catalog.rs` / i18n，后合者变基）。

## 一、控件

`MetroFlyout`：挂在任意触发控件上的通用浮层，内容是任意子树（不是菜单项）。

- 外观照 `reference/microsoft-ui-xaml/dev/CommonStyles/FlyoutPresenter_themeresources_v1.xaml`（底色、边框、内边距、
  最小 / 最大宽高）；投影走现有 `Elevation`（浮出层档，正典 §Ⅲ-5），不另造阴影。
- `Placement`（Top / Bottom / Left / Right / Full 及 *Edge 对齐变体，取 Win10 有的那几种）；空间不足按现有
  `place_popup` 翻转规则。
- 轻触外部 / Esc 关闭（light dismiss），焦点进入浮层、关闭后回到触发控件；`ShowAt(target)` / `Hide()`；
  发 `Opened` / `Closed`。
- **复用** `TeachingTip` / `MenuFlyout` 已有的弹层基建（harness 弹层表面、命中、焦点陷阱），不新建弹层通路；
  若要抽公共部分，只抽不改，原控件缺省行为与测试不变。
- `docs/CONTROL_SPEC.md` 加一节，`api_surface` 同步；v1 没有的值登记 `CANON_VS_TEMPORARY`。

## 二、Gallery 页

Flyout 2 例（基准表），内容照 `WinUI-Gallery` `winui2@820a8e9` `ControlPages/FlyoutPage.xaml`（只读参考）；
归组照 dg-9（Dialogs and flyouts 对应的组，以 `catalog.rs` 现有分组为准），`english()` 补 `Flyout`。

## 三、验收

```
cargo test -p kanesumi-controls --lib
cargo test -p kanesumi-gallery
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo clippy --workspace --all-targets
cargo test -p kanesumi-element --test api_surface
```

报告 `docs/elegance/reports/dn-3.md`：行为转录（打开 → 焦点在浮层 → 外部点击关闭 → 焦点回触发控件；Esc 同理；
四个方向的翻转各一条）；暗 / 亮 × 2× 截图存 `~/.local/state/kanesumi/dn-3/`；release 下打开首帧时间。

## 四、禁止 / 止损

不新增依赖；不删、不放宽测试；不给 Flyout 加 Reveal（Win10 FlyoutPresenter 默认不是 Reveal，以 rl-1 §9 为准）；
同一错误三次停手写报告。
