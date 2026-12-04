# dm-2 · 动效接线：导航选中条、列表入场、弹层开合

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §八「完整性判据」第 5 条。分支 `oc/dm-2`。可立即派（与 dm-1 无依赖）。

## 现状（2026-12-04 统计）

12 个控件自带动效（开关、导航面板开合、TabRow 指示条、对话框、Expander、进度、树、TeachingTip、平滑滚动等）。
缺：NavigationView 选中条**跳变**；ListView / GridView 首次出现**无入场**；菜单、下拉面板、工具提示等弹层**无开合动画**
（`menu_flyout.rs`、`dropdown_menu.rs`、`selector_flyout.rs`、`tooltip.rs`、`context_menu.rs`、`command_bar_flyout.rs` 均无动画字段）。

## 一、NavigationView 选中条（控件内动画，不走图层——图层不支持缩放）

真值：仓内快照 `reference/microsoft-ui-xaml/dev/NavigationView/NavigationView.cpp`
`PlayIndicatorAnimations`（约 L2190–2230）与曲线常量 L2003–2006：

- 总时长 **600 ms**；前 1/3（0–200 ms）指示条从旧位置**拉伸**到覆盖新旧两处，曲线 cubic-bezier(0.9, 0.1, 1.0, 0.2)；
  后 2/3（200–600 ms）**收缩**到新位置，曲线 cubic-bezier(0.1, 0.9, 0.2, 1.0)。
- Left 模式沿竖轴（指示条长度 = 项内指示条高 16），Top 模式沿横轴（长度按项宽比例）。
- 用 `kanesumi-anim` 现有的贝塞尔求值（`bezier_y` 或同等现成函数），**不新增动画原语**；动画中 `request_anim_frame` +
  只重画 pane（`invalidate_paint`，不 `invalidate_measure`）。
- 中断：动画中再切选中，从当前呈现的起止位置重新起算。
- `kanesumi_anim::motion::reduced_motion()`（`kanesumi-anim/src/motion.rs:24`）为真时直接跳到终点；二、三两部分同样遵守。

测试：`indicator_stretches_then_settles`（t = 100 / 200 / 400 / 600 ms 处取指示条矩形，断言先变长后回到新项内）、
`indicator_interrupt_restarts_from_current`、`indicator_idle_requests_no_frames`。

## 二、ListView / GridView 首次入场

WinUI ListView 缺省 `ItemContainerTransitions` 含 `EntranceThemeTransition(IsStaggeringEnabled)`。
在 `kanesumi-controls/src/list_view_control.rs`：数据源**首次**有项、或整体替换数据源后的第一次 arrange，对可见项容器播
`Transition::Entrance { stagger: true }`（`TransitionParams::for_transition`，stagger 30 ms、上限 10 项）。滚动带出的新项**不**播。
可经 `with_entrance(false)` 关闭。测试：首次出现发一次带错位的入场命令；滚动不发；替换数据源再发一次。

## 三、弹层开合

对上面六个弹层控件：打开播 `Transition::PopIn { edge }`（edge = 弹层相对锚点的方位：下方弹出 = 自上而下），关闭播 `PopOut`。
**先核实机制**：弹层若是独立 Wayland 表面（`xdg_popup` / 分离弹层，`tree.rs` `detached_popups`），图层转场不一定适用于它。
- 适用 → 用转场库；
- 不适用 → 在控件内用 `MetroAnim` 做「透明 0→1 + 位移 24→0」的等价开合（时长 / 曲线取同一张 ANIMATION_SPEC §Ⅴ 表）；
- 两者都做不到 → 停下，报告写清卡在哪（文件:行），不硬做。
关闭动画结束前弹层不接收输入。测试：打开后有开合动画命令（或动画状态非稳态）、关闭动画结束后弹层移除。

## 验收（原样执行，exit 0）

```bash
export CARGO_TARGET_DIR=~/kt/targets/dm-2 CARGO_INCREMENTAL=0
cargo test -p kanesumi-controls --lib navigation_view list_view menu_flyout tooltip -- --test-threads=1
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
```

（多个过滤词不被接受时逐个跑。）选中条另出一组离屏帧（t = 0 / 100 / 200 / 400 / 600 ms，2×）放
`~/.local/state/kanesumi/dm-2/`，报告附帧路径与每帧指示条矩形数字。

## 禁止

- 不新增动画原语；不改转场参数常量与 `kanesumi-anim`；不改控件的静态视觉值；不新增依赖；不推送。
- 已有测试红了停下列出（若有测试断言「切换选中后指示条立即在新位置」，列出等调度者处理，不自改）。

## 交件

`docs/elegance/reports/dm-2.md`：三部分四态、弹层机制核实结论（每个控件一行）、帧数字表。
