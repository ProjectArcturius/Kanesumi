# rl-2 · Reveal：控件默认样式接线 + Gallery Reveal 页

> 上位：Ether `docs/DECISIONS_2026-12-08.md` §2；正典 §Ⅲ-5。**前置：rl-1 验收通过**（从 rl-1 的完成提交起分支，
> 合入时调度者变基到 main）。输入：rl-1 的 `docs/research/reveal/README.md` 第 5 节（哪些 Win10 默认样式用 Reveal）。

## 一、要做的

1. **控件默认样式**：只给 R0 第 5 节列出的、Win10 默认样式里用了 Reveal 刷的控件接上 rl-1 的 Reveal 命令，
   「状态 → 刷」逐条照 R0 表；表里没有的控件一律不加（Win10 的 Button 默认样式不是 Reveal，`ButtonRevealStyle`
   是可选样式——以 R0 核实结果为准）。标「待 Windows 补核」的映射先按 R0 已有的源实现，并在报告里列出。
2. **可选样式**：Win10 有 `*RevealStyle` 可选样式的控件（按钮类等，以 R0 为准），提供同名的显式开关
   （如 `with_reveal(true)`），默认关闭。
3. **Gallery Reveal 页**：放在 Styles 组，位置照真机目录（Styles 组 = Acrylic / Reveal / RevealFocus，
   `docs/research/xcg_1.1.1.0/ia_store.tsv:58`、`SAMPLING_2026-12-07.md` §10；RevealFocus 本卡不做），
   示例照参考仓 `dev/Materials/Reveal/TestUI/` 五页（Basic / Color / Fallback / List / Markup）里适用于桌面的部分；
   每个示例带源码，文案走 i18n（四种语言同步）。在 `docs/elegance/winui2_gallery.tsv` 加 `Reveal` 一行
   （`scope = in`，示例数写本页实际个数，注明来源是 XCG 1.1.1.0 / TestUI）；`RevealFocus` 行保持 `out`。
4. 触摸路径：用 rl-1 的夹具注入触摸指针，确认无光。

## 二、验收

```
cargo test -p kanesumi-controls --lib
cargo test -p kanesumi-gallery
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
cargo test -p kanesumi-element --test api_surface
```

另需（报告 `docs/elegance/reports/rl-2.md`）：
- 每个接线控件一条行为转录测试（照 `kanesumi-element/src/interaction.rs` 的转录格式）：鼠标悬停 → 有光；按下 → 按下光；
  触摸 → 无光；高对比 / 关闭透明效果 → 按 R0。
- 截图：Gallery Reveal 页与 NavigationView、MenuFlyout、TreeView 三处，暗 / 亮 × 2×，指针停在项上；存
  `~/.local/state/kanesumi/rl-2/`，报告写路径。
- release，t14p：Gallery 首页指针扫过导航栏与列表，CPU p99 与场景重建次数（= 0），与 rl-1 同口径。
- 现有快照测试若因接线变化而变，逐张说明变了什么、为什么是对的；不许只重生成了事。

## 三、禁止 / 止损

- 不改 rl-1 的渲染与公式；发现 rl-1 有缺陷 → 写进报告，不在本卡顺手改。
- 不给 R0 表外的控件加 Reveal；不新增依赖；不删、不放宽测试。
- 同一错误三次停手写报告。
