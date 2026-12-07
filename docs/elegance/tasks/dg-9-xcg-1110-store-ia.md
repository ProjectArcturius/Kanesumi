# dg-9 · Gallery 目录与首页改照 XCG 1.1.1.0 真机（返工 dg-6）

上位：Ether `docs/DECISIONS_2026-12-06.md` §4；真机采样 `docs/research/xcg_1.1.1.0/SAMPLING_2026-12-07.md`
（**以它为准**；同目录 `README.md` 的源码结论已被真机推翻）。真值表 `docs/research/xcg_1.1.1.0/ia_store.tsv`。
截图在 `~/.local/state/kanesumi/xcg-1110-20261207/`（`L-*` 浅 / `D-*` 深；`wide` / `mid` / `narrow`），**动手前逐张看**。
分支 `oc/dg-9`。只改 Gallery 的目录、侧栏、首页、What's New、分类页与卡片；控件页正文不动。

## 一、目录：9 组 + Kanesumi 自留组

`catalog.rs` 的 `Category` 改为真机 9 组，侧栏顺序 = 下表顺序（**不是字母序**），`Kanesumi` 照旧排最后：

`Commanding` / `Collections` / `DataInput` / `Indicators` / `Layout`（标题「Layout controls」）/ `Navigation` /
`RichContent`（「Rich Content」）/ `Styles` / `Text`（「Text controls」）/ `Kanesumi`。

1. 真机 60 项里我们有的，**一律照 `ia_store.tsv` 归组**（例：ComboBox → Collections，Flyout / ToolTip /
   ScrollViewer / ParallaxView → Layout，ContentDialog / HyperlinkButton / RepeatButton / ToggleButton → Commanding，
   PersonPicture / Image → Rich Content）。
2. 真机没有、但在 0.2.0 基准（`docs/elegance/winui2_gallery.tsv`）里的项，归到最近的真机组（调度者裁，见 §六-1）：

   | 归入 | 项 |
   |---|---|
   | Commanding | XamlUICommand、StandardUICommand、MenuBar、CommandBarFlyout、DropDownButton、SplitButton、ToggleSplitButton |
   | Collections | DataGrid、ItemsRepeater |
   | Data Input | RadioButtons |
   | Indicators | InfoBadge、InfoBar、AutomationProperties |
   | Layout controls | TeachingTip、PipsPager、Expander |
   | Navigation | BreadcrumbBar、TabView |
   | Rich Content | Sound |
   | Styles | AnimatedIcon、IconElement、ColorPaletteResources、ConnectedAnimation、EasingFunction、PageTransition、ThemeTransition、ImplicitTransition |
   | Text controls | NumberBox |

3. 删掉 13 组时代的 `BasicInput` / `DateTime` / `DialogsFlyouts` / `Media` / `MenusToolbars` / `Motion` /
   `Scrolling` / `StatusInfo`；i18n 键随之增删（四种语言文件同步，新文案走字符串表）。
4. 组图标照截图（`L-wide-allcontrols.png` 侧栏），用最接近的现有 `Symbol`，对应关系写进报告；没有合适的就用
   现有通用符号并登记，不在本卡画新图标。

## 二、侧栏

1. 顶部两项顺序：**All controls → What's New**，之后**直接**接 9 组，**没有分隔线**。Settings 仍在 footer。
2. 数值照 SAMPLING §二：展开宽 320、项高 40、图标 16 在 48 列、文字起于 48、搜索框 288 × 32；
   与现值不同的逐项改，并在报告里列「改前 / 改后」。

## 三、落地页 = All controls

1. 启动落地页改为 **All controls**（不再有 `Home` 三段页）：250 高横幅 + 页标题「All controls」压在横幅左上
   （白色、细体、Header 级），下面是**全部目录项**按标题字母序的卡片网格。横幅内容沿用 dg-6 的元素树拼贴。
2. 删掉 New / Updated / Preview 三段（`Status::SECTIONS` 等只服务三段的代码一并删；`Status` 本身若仍用于
   What's New 过滤可保留）。
3. 返回键、`KANESUMI_GALLERY_*` 环境钩子（`cross_de_gate.sh` 在用）语义不变；原 `home` 页 id 若被钩子或
   离屏快照引用，保留为 All controls 的别名，不许让钩子失效。

## 四、What's New 与分类页

1. **What's New**：横幅 + 标题「What's New」+ 所有 `status != None` 项的卡片网格，**不分段**。
2. **分类页**：页标题（Title 级，左 24）+ 该组卡片网格，**无横幅**。

## 五、卡片与页边距

1. 卡片 **345 × 140**，横纵间距 20；底色浅 `#F4F4F4` / 深 `#1D1D1D`（先查 `MetroColors` 有无同值 token，有就用
   token；没有就加并登记 CANON_VS_TEMPORARY），无描边；图标 36 内边 12；标题强调色，起于 x 64；摘要最多 4 行、
   末行省略号。原右上状态徽标去掉（真机没有）。
2. 页边距：宽、中档左右 **24**，窄档 **14**；更新 `PAGE_PAD_WIDE` 并改写 CANON_VS_TEMPORARY T84 的出处
   （来源 = 本次真机采样）。

## 六、待裁（不阻塞，按表先做）

1. §一-2 的归组是调度者的裁量（动效五项进 Styles 而不新开 Motion 组）；用户可推翻。
2. 控件页右栏（Documentation / Related controls，宽档 280）不在本卡，另开 dg-10。

## 七、验收

- `cargo test -p kanesumi-gallery`
- `cargo test -p kanesumi-element --test api_surface`
- `cargo clippy --workspace --all-targets` 告警数不高于 163
- 截图（1387×992 与 887×992 两档，2×，亮 / 暗；`KANESUMI_SNAPSHOT_*` 离屏）：All controls、What's New、
  Commanding 分类页、侧栏收起态；落 `~/.local/state/kanesumi/dg-9/`，与 XCG 同名截图并排写进报告，
  **由调度者亲自看图**。
- 报告 `docs/elegance/reports/dg-9.md`：目录逐项对照（60 项真机 + 基准外项）、图标映射、数值改前 / 改后、截图清单。

## 八、禁止

- 不改控件页正文与示例数；不删测试（迁移改名的测试要保留断言意图）、不放宽断言。
- 不引入 Fluent 取值（圆角、Mica、Reveal 高光）；不新增依赖。
- `Rect::new` 不得新增（0.2.0 判据 C）。
