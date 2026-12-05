# de-a3 · NavigationView 补齐到 WinUI 2（交付）

上位：`docs/DEFAULT_ELEGANCE_PLAN.md` §三-3；任务书 `docs/elegance/tasks/de-a3-navigation-view.md`。
分支 `oc/de-a3`。

## 一、做了什么

`MetroNavigationView` 从「Left / Top 手拼」补成 WinUI 2 `NavigationView` 的可用子集：

1. **`Auto` 三档**（默认）：按自身宽度解析 `Left` 展开 / `LeftCompact` 收起 / `LeftMinimal` 收起；
   断点复用 `sizes::breakpoints::{COMPACT, EXPANDED}`（641 / 1008）。首帧直接落位，跨档走既有
   250 ms pane 动画；动画在 `arrange` 内启动时用新增的 `ArrangeCtx::request_anim_frame` 登记下一帧。
2. **公开尺寸 / 阈值**：`compact_mode_threshold_width`、`expanded_mode_threshold_width`、
   `open_pane_length`、`compact_pane_length`，替换写死的 320 / 48；链式构造 `with_*`。
3. **项种类**：`NavigationViewItem::header()` / `separator()`（`NavigationItemKind`）。
   Header 不可选、无 icon、pane 收起时文字隐藏并缩成 20 高占位；Separator 展开态 1 px 横线
   （左右缩进 16、上下 10），收起态 1×20 竖线。点击不发 `NavigationItemInvoked`，↑/↓ 跳过；
   索引语义不变（仍是 `items` 下标，含 header / separator）。
4. **`IsSettingsVisible`**：`settings_visible` 默认 true，footer 末尾画「设置」项（i18n
   `nav-settings`），点击发 `NavigationSettingsInvoked`（元素树动作）。
5. **`PaneSearch` 槽**：`LayoutRole` 新变体，`MetroNavigationView::arrange` 把它排进 pane 顶部
   汉堡键行之下（`NavigationViewAutoSuggestBoxMargin = 10,0,16,0`）；pane 收起时子节点零宽、
   不命中，LeftCompact 下改画放大镜按钮，点它展开 pane。
6. 选中指示条、悬停 / 选中底色、Top 模式保持原值。

## 二、数值出处

| 值 | 取值 | 出处 |
|---|---|---|
| Item 高 / icon / 字 | 40 / 16 / 14 | `CONTROL_SPEC.md` §28（既有） |
| 选中指示条 | 3×16 | 同上 |
| Expanded / Compact Pane | 320 / 48 | WinUI `OpenPaneLength` / `CompactPaneLength` 缺省 |
| Auto 断点 | 641 / 1008 | `CompactModeThresholdWidth` / `ExpandedModeThresholdWidth`；代码引用 `sizes::breakpoints` |
| ItemHeader 行高 / 文字左距 | 40 / 10 | generic.xaml L20254；`NavigationViewItemInnerHeaderMargin = 10,0,0,0`（themeresources L6044） |
| Header 收起占位高 | 20 | `InnerHeaderGrid.Height=20`，generic.xaml L20247 |
| Separator | 1 px 线，`Margin=16,10` → 行高 21 | generic.xaml L20296 |
| Separator 收起态 | 1×20 竖线，`Margin=10,0` | generic.xaml L20286–20288 |
| PaneSearch 行高 / 水平边距 | 40 / `10,0,16,0` | `NavigationViewAutoSuggestBoxMargin`（themeresources L6045） |
| Footer 底部留白 | 8 | NavigationView 模板级 `Padding=0,8`，generic.xaml L19956 |
| 设置项 | footer 末尾、默认可见 | WinUI `IsSettingsVisible` 缺省 true |

## 三、缺值 / 临时值

- **T80** 收起态放大镜按钮尺寸：一手源只有 AutoSuggestBox 边距与 `TopPaneAutoSuggestBoxPresenter
  MinWidth=48`，未给按钮模板尺寸；取 `CompactPaneLength × 搜索行高`（48×40）。
- **T81** 设置项图标：L0 字形集只有 16 枚，无设置字形；暂用文本 `⚙`（16 px），待字形集补
  Settings 后替换。两条均登记 `docs/CANON_VS_TEMPORARY.md`。

## 四、改动文件

- `kanesumi-controls/src/navigation_view.rs`：枚举 / 字段 / 几何 / 渲染 / 键盘 / 动作 / 测试。
- `kanesumi-element/src/props.rs`：`LayoutRole::PaneSearch`。
- `kanesumi-element/src/widget.rs`：`ArrangeCtx::request_anim_frame`。
- `kanesumi-core/src/sizes.rs`：`navigation_view` 子几何（Header / Separator / 搜索 / Footer）。
- `kanesumi-i18n/i18n/{en-US,ja-JP,zh-CN,zh-TW}/common.ftl`：`nav-settings`。
- `kanesumi-gallery/examples/nav_pane_demo.rs`：三档截图示例。
- `docs/CONTROL_SPEC.md` §28、`docs/CANON_VS_TEMPORARY.md`、`docs/API_SURFACE.txt`。

## 五、新测试

| 测试 | 钉住的契约 |
|---|---|
| `auto_resolves_three_tiers_by_width` | 1200 / 800 / 500 → Left / LeftCompact / LeftMinimal；内容区左缘 = 推挤宽 + 56 |
| `auto_crossing_tier_animates_then_settles` | 1200→800 跨档真的跑动画并收口（arrange 内启动的动画必须续帧） |
| `header_and_separator_are_not_selectable` | 点 header / separator 不发动作；↓ 从甲直达乙、再直达丙 |
| `pane_search_sits_in_pane_and_hides_when_collapsed` | 展开时落在 pane 内；收起零宽；点放大镜展开 |
| `settings_item_at_footer_emits_action` | footer 末尾设置项贴底，点击发 `NavigationSettingsInvoked` |

## 六、旧测试变动（断言未放宽）

- **默认模式变 Auto 的夹具**：`tree_tests::harness()`、`access_items_include_children_when_pane_expanded`、
  `text_optical_center::representative_controls_use_optical_center` 显式钉 `Left` —— 这些用例验的是
  Left 语义或纵向居中，800/320 宽在 Auto 下会解析成 LeftCompact / LeftMinimal。断言原样。
- `compact_hides_labels`：文本条数 2 → 3。原因不是放宽，而是 `settings_visible` 默认 true（同 WinUI），
  收起态多画一枚设置图标；label 仍全部隐藏。
- `toggle_glyph_pixels_match_measured_32pt_box`：夹具 `.with_settings_visible(false)`，避免 footer
  图标混进汉堡墨迹包围盒；期望包围盒未改。
- 金样 `golden_offscreen.rs` 全绿，未更新任何金图。

## 七、验收

```
cargo test -q -p kanesumi-element                      ok
cargo test -q -p kanesumi-controls                     ok
cargo test -q -p kanesumi-gallery                      ok
cargo test -q -p kanesumi-element --test api_surface   ok
cargo clippy -q -p kanesumi-element -p kanesumi-controls --all-targets   0 error
cargo test --workspace -- --test-threads=1             ok
```

## 八、截图

`~/.local/state/kanesumi/de-a3/nav-{1200,800,500}.png`（深色、2×）。

- 1200：pane 320 展开，ItemHeader「我的音乐 / 收藏」、分隔横线、搜索框、footer「設定」齐备；
  内容区从 320+56 起算。
- 800：LeftCompact 48 图标栏，只留图标 + 放大镜；Header 文字隐藏（占位 20）；分隔为竖线；
  设置项只留齿轮。
- 500：LeftMinimal 只剩汉堡键，内容区占满（左缘 56）。

已逐张看图确认。

## 九、四态

- ✅ 实测通过：上述测试、clippy、三档截图（亲自看过）。
- ⚠️ 只是编译 / 逻辑通过：Auto 跨档动画只在离屏帧循环里确认收口，未在真实 Wayland 会话里手动拖窗。
- ❌ 没做：Top 模式下的 Settings / 搜索槽（WinUI 走 overflow，另卡）；子项级联 / flyout（原有暂略）。
- 🚫 已知不做：Gallery 尚无 NavigationView 正式页（dg-1 建骨架后补）；本卡截图用
  `kanesumi-gallery/examples/nav_pane_demo.rs`。

## 十、偏离说明

1. i18n 键名用 `nav-settings` 而非任务书写的 `nav.settings`：Fluent 消息标识符不允许点号，
   带点号会被解析器丢弃（首版截图确实回落成键名，已改）。
2. Header 收起态按 WinUI 保留 20 高占位，而不是零高：一手源 `HeaderTextCollapsed` 明确设
   `InnerHeaderGrid.Height=20`。
