# rl-2 · Reveal：控件默认样式接线 + Gallery Reveal 页

> 任务书：`docs/elegance/tasks/rl-2-reveal-controls-gallery.md`。上位：rl-1（`docs/research/reveal/README.md`）。
> 工人（Saiku deepseek-v4.1-flash）第 2 次尝试跑到 3h32m 被调度者取消（进度过慢），已交 4 个提交；剩余部分由调度者
> 2026-12-08 接手补完并合入（`f67b05c`），随后修了真实外壳的排帧缺陷（`e818b32`）。WIP 备份
> `~/.local/state/kanesumi/rl-2-{wip,untracked}-20261208.*`。

## 结论

- ✅ 默认样式照 R0 §9.1 接线（菜单项四类、侧栏项、TreeView 项、日历日格、GridView 项）；按钮类可选 `with_reveal(true)`，默认关。
- ✅ Gallery Styles 组新增 Reveal 页（XCG 1.1.1.0 目录位置：Acrylic 之后）。
- ✅ 六条验收命令全绿（controls 1225、gallery 187+18+17+1、harness 349→350、workspace、clippy 净 −2 条、api_surface）。
- ✅ **真实路径缺陷已修**：指针移动只推进 `RevealMachine`、不置脏，主循环不出帧，光要等别的原因刷新才跟上。
  Ether 无头真实指针扫动（侧栏 120 次移动 / 5 s）：修前约 580 ms 一帧；修后 120 帧，单帧 total p50 0.65 / p99 0.92 ms，
  损伤中位数 12.9%。回归测试 `reveal::tests::wants_tick_until_enter_and_leave_animations_settle`。
- ✅ **亮度偏高 → 用户 12-08 裁定改 sRGB 混合，已修（`c76375f`，Ether `DECISIONS_2026-12-08` §3）**：Reveal 页 ListLow 色块 90 → 45。
  以下为当时的诊断原文。
- 诊断：渲染器在线性光空间混合（`kanesumi-render/src/cpu_raster.rs:9-12`），Windows 在 sRGB
  空间混合。同一 `SystemRevealListLowColor`（#18FFFFFF，值与一手源一致）在 #1a1a1a 上渲出 #5b（sRGB 混合应为 #30；原稿误写 #2e），
  悬停光也把侧栏文字洗白（`~/.local/state/kanesumi/rl-2/ether-sweep3/hover-rail.png`）。属渲染器混合口径问题，
  main 上已有的半透明选中底同样偏亮，不是本卡引入。
- ❌ KDE 真机悬停 CPU p99：没做（KDE 下无可用的指针注入；闸门 hover 段走 `tree.pointer_move`，绕过外壳光状态机，量不到 Reveal）。
  用上面的 Ether 无头真实指针扫动代替；闸门 hover 段改走外壳输入，留给后续性能卡。

## 处理记录

- 删除工人未提交的 `kanesumi-gallery/tests/reveal_perf.rs`：夹具里没有外壳的 `RevealMachine`，量不到光（p50 0.001 ms = 没画）。
- `reveal_shots` 夹具照既有快照夹具整文件放行 deprecated；Reveal 页单测 `len() > 0` → `is_empty()`。
- 合并后 `docs/API_SURFACE.txt` 漏 main 侧 e2f4210 的 `render_scaled`，重生成（`f3a0244`）。

## 截图

- CPU 光栅夹具：`~/.local/state/kanesumi/rl-2/{reveal,navigation-view,tree-view,menu-flyout}-{dark,light}-2x.png`
  （夹具用全局光，未做按指针矩形 gating，不代表真机观感）。
- 真实路径（Ether 无头 + 真实 wl_pointer）：`~/.local/state/kanesumi/rl-2/ether-sweep3/hover-rail.png`（侧栏悬停光，亚克力上）。

## 已知问题（范围外，只记）

- Ether SSD 标题栏把 Kanesumi Gallery 显示成「Kirigami Gallery | Kanesumi Gallery」：应用名查找命中了别的 desktop 项（Ether 侧）。
- 内嵌 NavigationView 示例的「Settings」未走 i18n。
