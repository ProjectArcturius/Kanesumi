# dn-3 · 通用 Flyout（MetroFlyout）

> 分支 `oc/dn-3`，基点 `67243be`（rl-2 已合入）；2026-12-08。
> 上位：`docs/RELEASE_0.2.0.md` 判据 A / B；缺口表 `docs/elegance/COVERAGE_2026-12-07.md` §一「通用浮层」。

## 结论

- `MetroFlyout` + `FlyoutPlacement` 落地：内容是**任意子树**；13 个显式方位（Win10 1809+ 的
  `FlyoutPlacementMode` 去掉 `Auto`）；轻触外部 / Esc 关闭；焦点进入浮层、关闭后回触发控件；
  发 `FlyoutOpened` / `FlyoutClosed`。
- Gallery 新增 Flyout 页（**2 例**，照 `winui2@820a8e9` 的 `FlyoutPage.xaml`；第二例的 ShowMode 换成
  Placement，见 T92），归 **Layout**（dg-9 §一-1 真机组表：原 Dialogs and Flyouts 的 Flyout →
  Layout controls），`english()` 补 `Flyout`。
- 三条验收命令全绿：controls **1241 passed**、gallery **190 + 18 + 17 + 1 passed**、api_surface **1 passed**。
- 截图：暗 / 亮 × 2× 两张（1920×1200）+ 两张「关闭」基线（仅用于像素核对，不进 git）。
- release 打开首帧：**median 0.022 ms / p95 0.029 ms**（n=30，含输入派发；30/30 首帧已排到面板）。
- 临时登记 **T92**（亚克力底 / 内容滚动 / 触摸最小宽 / 普通四向居中 / `Auto`）。

## 一、控件

### 1.1 规格真值

`docs/CONTROL_SPEC.md` §64（本次新增）。真值来自两处：

- `reference/microsoft-ui-xaml/dev/CommonStyles/FlyoutPresenter_themeresources_v1.xaml`：
  `BorderThickness = 1`、`Padding = FlyoutContentThemePadding`、四向 Min/Max、内容外包 `ScrollViewer`、
  `CornerRadius = OverlayCornerRadius`（本机快照路径
  `/home/rain/projects/Arcturius/Ether/shared/kanesumi/reference/…`，工作树内无 `reference/`）；
- OS UWP `themeresources.xaml` 常量（转录 `docs/research/2026-09-22_uwp_constants.md` §2.12、
  「FlyoutContentThemePadding」一行；原行 L42–L45 / L148）：
  MinW **96** / MinH **40** / MaxW **456** / MaxH **758** / Padding **12,11,12,12** /
  TouchMinW **240**（未接，T92）。

实现：`kanesumi-controls/src/flyout.rs:26` 起的常量；`measure` 先扣 Padding、内容可用宽高封顶到
Max 再量内容，最后夹到 Min/Max 与放置区（`:236`）；`arrange` 内容按 Padding 内缩（`:262`）；
`paint` 直接复用 `popup::render_panel_base`（surface 底 + divider 1px + `Elevation::FLYOUT`，
高对比自动撤投影、描边转 `ButtonText`；`:275`）。不另造阴影、不另造面板底座。

`Full` 的量测直接返回放置区尺寸（尺寸约束让位于「铺满」语义），放置走 `PopupSide::Center`。

### 1.2 方位

枚举 `FlyoutPlacement`（`flyout.rs:44`）13 项，映射到框架唯一的定位实现
`kanesumi_element::placement::place`（经 `PopupSpec` 的 side + align + gap）：

| `FlyoutPlacement` | `PopupSide` | `Align` |
|---|---|---|
| `Top` / `Bottom`（缺省）/ `Left` / `Right` | 对应四向 | `Center` |
| `Full` | `Center` | —（铺满放置区） |
| `TopEdgeAlignedLeft` / `BottomEdgeAlignedLeft` / `LeftEdgeAlignedTop` / `RightEdgeAlignedTop` | 对应四向 | `Start` |
| `TopEdgeAlignedRight` / `BottomEdgeAlignedRight` / `LeftEdgeAlignedBottom` / `RightEdgeAlignedBottom` | 对应四向 | `End` |

翻边 / 滑移 / 夹紧全部由 `place` 负责（与菜单、下拉、右键菜单同一套规则），本控件不写第二份定位。
普通四向的「居中」是推断（文档只写方位，*EdgeAligned 变体的存在说明普通变体不贴边），登记 T92 待真机核对。

### 1.3 交互

- **打开**：`show_at` 以 `target` 为锚点、`gap = POPUP_GAP`（4，复用菜单族常量）、
  `light_dismiss = true`、`modal = false`。模态会禁掉「点外部关闭」，与 light dismiss 互斥，故不选。
  打开后发 `FlyoutOpened { target, popup }`（来源 id = 打开者）。
- **焦点进入**：`build` 返回首焦点控件则聚焦它；否则聚焦面板自身。面板 `focusable = true`、
  `focus_visual = false`（不画焦点框，视觉等同 v1 `IsTabStop=False`，代价是 Tab 序多一个无视觉停靠位）。
- **Esc**：内容控件先拿 Esc（未消费才冒泡）；浮层在 `event` 里发 `FlyoutClosed { popup }`、
  `close_popup(ctx.id())`、`set_handled`（`flyout.rs:282`）。
- **轻触外部**：框架 light dismiss（整次点击被吞掉），焦点由 `Tree::close_popup` 交还锚点，
  并给锚点投 `Event::PopupClosed`；关闭信号是框架动作 `PopupDismissed`（来源 id = 弹层 id）。
  **这条路径不发 `FlyoutClosed`** —— 框架的关闭通知只投给锚点，弹层本体收不到；要不要让弹层也收，
  是框架接口决策（见「未完成 / 不确定」）。
- **`hide(ctx, popup)`**：程序化关闭，先发 `FlyoutClosed { popup }`（`flyout.rs:229`）。
- **无障碍**：`AccessRole::Group`，名字默认「浮层」、可 `with_accessible_name` 覆盖。

### 1.4 API

| 项 | 位置 |
|---|---|
| `MetroFlyout::new()` / `.with_placement` / `.with_gap` / `.with_accessible_name` | `flyout.rs:151` 起 |
| `show_at(ctx, target, build)`（指针）/ `show_at_keyboard(...)` / `show_at_with(ctx, target, keyboard, build)` | `flyout.rs:175` |
| `hide(ctx, popup)` | `flyout.rs:229` |
| `FlyoutOpened { target, popup }` / `FlyoutClosed { popup }` | `flyout.rs:104` / `:117` |
| 常量 `FLYOUT_MIN|MAX_WIDTH|HEIGHT` / `FLYOUT_PADDING` / `FLYOUT_TOUCH_MIN_WIDTH` | `flyout.rs:26` 起 |

`build: FnOnce(&mut EventCtx, WidgetId) -> Option<WidgetId>`：拿到面板 id 往里插任意子树，
返回首焦点控件（`None` = 面板）。

### 1.5 测试（16 个，`flyout.rs:323` 起）

- 生命周期：打开（下方 + 4px 间隙 + 交叉轴居中 + 焦点在面板）、Esc 关闭并回焦点、点外部 light dismiss
  并回焦点（并核对框架 `PopupDismissed` 的来源 id）、内容按钮 `hide()`、首焦点在内容里时 Esc 仍关；
- 方位：四向翻转各一条、三个 edge 对齐变体、Full 铺满、空内容最小尺寸、Padding 内缩、
  超宽内容封顶 456；
- 内容：任意子树（Stack + 两行 Label）原样承载、测量撑高面板；
- 转录：`transcript_lifecycle_and_four_flips`（输出见 §三-2，断言整段字符串）。

## 二、Gallery 页

`kanesumi-gallery/src/pages/flyout.rs`：

- **例 1「带确认按钮的浮层」**（对应 `FlyoutPage.xaml` 的 A button with a flyout）：
  触发按钮「清空购物车」→ 浮层内一段说明 + 「是，清空购物车」按钮（`MetroFlyout::hide` 关闭）。
- **例 2「可切换方位的浮层」**（对应 Flyout with different ShowMode）：触发按钮「打开浮层」，
  选项栏 5 个方位（上 / 下 / 左 / 右 / 铺满）改的是**下一次**打开的 Placement；Win10 的
  `FlyoutBase.ShowMode` 本库未实现（T92），故以方位演示同一件事。
- 页内触发控件 `FlyoutLauncher`（`pages/flyout.rs:57`）：外观复用 `MetroButton`，点按 / Enter / Space
  以自身为锚点调 `show_at`，与 teaching_tip 页的 `TipLauncher` 同构（页动作拿不到 `EventCtx`）。
- 目录：`catalog.rs:331` 追加 `flyout`（Layout，`Symbol::Message`，`Status::New`）；
  `page_fn` / `english()` 各追加一行，未重排既有条目（方便与 dn-1a 变基）。
- i18n：`zh-CN` / `en-US` 的 `gallery.ftl` 各追加 20 条（`ja-JP` / `zh-TW` 维持仓库现状，
  缺译按 en-US → zh-CN 回落）。
- 页面测试 3 个（`pages/flyout.rs:315`）：打开→焦点在内容→点关闭→回焦点 + 输出行；
  Esc / 点外部两条关闭路径的输出差异；方位选项改下一次打开（Top 在上方、Full 铺满）。

## 三、验收

### 1. 三条命令（原样执行，工作树最终态）

| 命令 | 结果 |
|---|---|
| `cargo test -p kanesumi-controls --lib` | **1241 passed** / 0 failed / 1 ignored |
| `cargo test -p kanesumi-gallery` | lib **190**；behavior_controls **18**；behavior_input **17**；nav_hierarchy_snapshot **1**；main 0 —— 全 0 failed |
| `cargo test -p kanesumi-element --test api_surface` | **1 passed** |

派工须知写明 workspace 全量与 clippy 由调度者合入时跑，本卡未执行；额外跑过
`cargo check -p kanesumi-gallery --examples`（示例可编译）。

### 2. 行为转录

`transcript_lifecycle_and_four_flips` 的实际输出（断言整段字符串；数字取自 320×240 无头树的真实布局）：

```text
01 open bottom          popups=1 focus_inside=1 below_gap=4
02 click outside        popups=0 focus_trigger=1 dismissed=1
03 reopen Esc           popups=1 focus_inside=1
04 Esc                  popups=0 focus_trigger=1 closed=1
05 bottom->flip up    panel_bottom=196 trigger_top=200 gap=4
06 top->flip down     panel_top=36 trigger_bottom=32 gap=4
07 right->flip left   panel_right=176 trigger_left=180 gap=4
08 left->flip right   panel_left=124 trigger_right=120 gap=4
```

`focus_inside` = 焦点是被打开弹层的后代；`dismissed` = 框架 `PopupDismissed` 条数；
`closed` = `FlyoutClosed` 条数（Esc 路径）。

### 3. 截图

命令：`cargo run --release -p kanesumi-gallery --example flyout_shots`

| 文件（`~/.local/state/kanesumi/dn-3/`） | 尺寸 | 字节 |
|---|---|---|
| `flyout-dark-2x.png` | 1920×1200 | 325,203 |
| `flyout-light-2x.png` | 1920×1200 | 335,047 |
| `flyout-dark-closed-2x.png`（基线，仅核对用） | 1920×1200 | 309,164 |
| `flyout-light-closed-2x.png`（基线，仅核对用） | 1920×1200 | 316,887 |

像素核对（PIL，打开图 vs 关闭基线）：面板区（物理 0..770 × 445..625）差异
**49,861 px**（暗）/ **60,913 px**（亮），区内颜色 225 / 207 种（有文字与按钮，不是纯色块）。
面板逻辑矩形 `(0, 222.96) 383.19×89`，触发器 `(84, 186.96) 91.975×32` —— 面板在触发控件下方、
间隙 4，与转录一致。未做人工观感判断（本会话不读图）。

### 4. release 打开首帧

方法：同一夹具的计时段 —— 循环 30 次「指针点开 → `update` → `render`」；计时**含输入派发与
Scene 构建**。每次核对弹层已注册（30/30）且首帧已排到非零面板矩形（30/30）。

结果：**median 0.022 ms / p95 0.029 ms**（release，n=30）。

口径限制：这是**离屏 `TreeHost` 的 Scene 构建时间**，不含 CPU 光栅、也不含 Ether 合成器的
呈现 / vsync；不是真机首帧。真机首帧在本工作树内无法验证（无 Ether 会话）。

## 四、未完成 / 不确定

1. **`FlyoutClosed` 不覆盖「点外部」**：框架的关闭通知只投给锚点（`Tree::close_popup`），弹层
   本体收不到。当前映射 = 框架 `PopupDismissed`（来源 id = 弹层 id）+ 锚点收 `Event::PopupClosed`。
   若要求任何关闭原因都发 `FlyoutClosed`，需在框架里给弹层也投一次（或加关闭回调）——属接口变更，
   本卡按「不新建弹层通路、不改既有控件行为」未做。
2. **T92 五项**：亚克力底未接（纯色 surface）；无内建内容滚动（超高裁剪）；`FlyoutThemeTouchMinWidth
   240` 未接；`FlyoutPlacementMode.Auto` 未实现；普通四向「居中」是推断，待真机核对。
3. 截图走 CPU 离屏光栅（与 `offscreen_pages` 同源），不是 GPU 外壳；观感只能由人判断。
4. Gallery 第二例与 WinUI 原页不完全同构（ShowMode → Placement），原因见 T92。
5. 未在 Windows / 其它合成器上跑；未跑 workspace 全量与 clippy（派工须知明确由调度者跑）。

## 五、范围外发现

- `docs/CANON_VS_TEMPORARY.md` 有 **T89 重号**：dn-2 的 HyperlinkButton 前景档（L96）与 rl-1 的
  Reveal 聚光灯（L163）都占了 T89。本卡取 T92（当前最大 T91），未改既有编号。
- 基线 `cargo fmt --all -- --check` 不干净（`kanesumi-a11y` 等有既存差异）；本卡只格式化了新增的
  三个 `.rs` 文件，未动既有文件。
- `cargo check -p kanesumi-gallery --examples` 有其它既有示例的警告（如 context_menu_snapshot），
  与本卡无关。

## 六、需要你做的 / 下一步

1. 审阅并合入下列提交；与 dn-1a 合并时按「后合者变基」处理（两边都只追加 catalog / i18n）。
2. 裁定「点外部是否也要 `FlyoutClosed`」：要 → 另开框架卡改关闭通知；不要 → 以 `PopupDismissed`
   为准（CONTROL_SPEC §64 已写明）。
3. 裁定 T92 的五项是否进 0.2.0（亚克力 / 内容滚动 / 触摸最小宽 / `Auto` / 四向居中核对）。
4. 真机（Ether / KDE）看一次两张截图与打开手感 —— 这一步只能由人判断。

## 附：提交与改动文件

- `cd5d440` `feat(flyout): 通用浮层控件与 FlyoutPresenter 面板。`
- `243a248` `feat(gallery): Flyout 页、目录条目与 i18n 接线。`
- `7322386` `test(gallery): Flyout 截图与打开首帧计时夹具。`
- `8b5cbc8` `docs(api): 合入 Flyout 后重生成公开表面快照。`
- 报告同批的 `docs(flyout)` 提交：修正 `hide` 重复调用与 `Full` 量测的注释说明。
- 本报告：`docs/elegance/reports/dn-3.md`。

| 文件 | 改动 |
|---|---|
| `kanesumi-controls/src/flyout.rs` | 新增 809 行（控件 + 16 个测试） |
| `kanesumi-controls/src/lib.rs` | `pub mod flyout` + `pub use`（常量 / 类型 / 动作） |
| `docs/CONTROL_SPEC.md` | 新增 §64（99 行） |
| `docs/CANON_VS_TEMPORARY.md` | 新增 T92（1 行） |
| `kanesumi-gallery/src/pages/flyout.rs` | 新增 421 行（2 例 + 3 个测试） |
| `kanesumi-gallery/src/pages/mod.rs` | `pub mod flyout;` |
| `kanesumi-gallery/src/catalog.rs` | 目录项 / `page_fn` / `english()` 各追加（+7 行，未重排） |
| `kanesumi-gallery/i18n/{zh-CN,en-US}/gallery.ftl` | 各 +20 行 |
| `kanesumi-gallery/examples/flyout_shots.rs` | 新增 180 行（截图 + 首帧计时） |
| `docs/API_SURFACE.txt` | +27 行（Flyout 公开面） |
