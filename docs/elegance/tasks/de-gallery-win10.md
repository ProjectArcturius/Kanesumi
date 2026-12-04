# Linux Gallery · Win10 版式与应用内亚克力

上位：`docs/DEFAULT_ELEGANCE_PLAN.md` §三；Kanesumi 设计正典 §Ⅲ、§Ⅵ；构图契约见 `docs/COMPOSITION.md`。
2026-12-04 用户要求以 Linux Gallery 的实际效果验收，并把亚克力纳入 Gallery。

## 目标

启动进入控件目录。左侧常驻导航，右侧显示当前示例，颜色、字级、边框和强调色沿用 Kanesumi 主题。
窗口收窄时内容与导航均可达，已有示例继续能从正常入口操作。

## 参考与真值

- 微软 WinUI 2 Gallery 的目录、侧栏和控件页组织，参 `microsoft/WinUI-Gallery` 的 `winui2`
  分支 `820a8e9`。Gallery 该版使用 Version2 资源，Kanesumi 版式按 Win10 直角语言落实。
- 亚克力只用于 Gallery 的导航区域。用画布已有模糊与着色构成应用内材质，保留清晰的导航文字。
  高对比场景用实色，参 Kanesumi 设计正典 §Ⅵ-5。范围为 Gallery 自有的应用内背板。
- 既有布局槽给出绘制和命中几何。窄屏文字与内容按构图契约裁剪或滚动。

## 分工与验收

- 导航和示例页：目录可点、选中可见、窗口变窄仍可切页。保留已经展示的控件及交互。
- 亚克力：深浅色均在 Linux 图上可核对，缓存按主题失效，高对比纯色。
- 集成：干净冷启动进入目录，点击进示例后可切回。离屏核对大小、主题和倍率，Wayland 合成器
  内另测启动和点击。保留截图、命令和测试结果，先看图再判定视觉验收。
- 测试门：`cargo test --workspace -- --test-threads=1` 与 `cargo clippy --workspace --all-targets`。
  预置测试保持可执行。如合成器无法实测，则报告实际做到的验证层并暂挂视觉验收。

## 边界

本卡限 Linux Gallery。各应用的默认样式、资产真源、已经挂起的 ListView/GridView 分支和 Ether 子模块指针分属既有任务。
