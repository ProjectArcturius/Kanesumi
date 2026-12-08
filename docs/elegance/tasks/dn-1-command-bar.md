# dn-1 · 命令栏四件：CommandBar / AppBarButton / AppBarToggleButton / AppBarSeparator

上位：`docs/RELEASE_0.2.0.md` 判据 A / B；缺口表 `docs/elegance/COVERAGE_2026-12-07.md` §一「命令栏四件」。
分支 `oc/dn-1`。**前置：rl-2 已合入**（从合入后的 main 起分支；rl-2 给按钮类加了可选 Reveal，本卡沿用）。

## 一、控件（`kanesumi-controls`）

照 `MetroSplitButton` / dn-2 四按钮的结构（元素树 Widget + 事件 + 无障碍），每个控件一个提交：

| 控件 | 行为要点 | 真值来源（只读 `_v1`，非 v1 是 Win11 一代） |
|---|---|---|
| `MetroAppBarButton` | 图标（Symbol）+ 标签；`LabelPosition` 默认（图标上、标签下）/ 折叠；悬停 / 按下 / 禁用状态；发 `Click` | `reference/microsoft-ui-xaml/dev/CommonStyles/AppBarButton_themeresources_v1.xaml` |
| `MetroAppBarToggleButton` | 同上 + `IsChecked`（三态可选），选中态照 v1 表 | `AppBarToggleButton_themeresources_v1.xaml` |
| `MetroAppBarSeparator` | 竖线分隔，尺寸照 v1 | `AppBarSeparator_themeresources_v1.xaml` |
| `MetroCommandBar` | 主命令区 + 「…」溢出按钮 + 次命令溢出菜单；`IsOpen` 展开显示标签；`ClosedDisplayMode`（Compact / Minimal / Hidden）；宽度不足时主命令按序挪进溢出区（`IsDynamicOverflowEnabled`） | `CommandBar_themeresources_v1.xaml`；溢出菜单复用 `MetroCommandBarFlyout` 的溢出逻辑与 `MetroDropdownMenu`，不另写弹层 |

- 现有 `MetroIconButton` 不改名、不删；AppBarButton 是新控件，不是给 IconButton 换皮。旧页
  `migrated::app_bar_button`（只有一个 `MetroIconButton`）由本卡的新页取代。
- 按钮类 Reveal 照 rl-2：默认关，提供 `with_reveal(true)`（`AppBarButtonRevealStyle` 等，以
  `docs/research/reveal/README.md` §9 为准）。
- 尺寸：按 v1 取值，**不套**单行控件 32 规则（AppBarButton 宽 68，`AppBarButton_themeresources_v1.xaml:112`；
  高度引用 `AppBarThemeCompactHeight` 等主题键，文件内无值——先查 `docs/UWP_PRIMARY_SOURCES.md`，查不到登记临时值）；圆角 `Square`。
- 每个控件在 `docs/CONTROL_SPEC.md` 加一节，`api_surface` 快照同步。v1 里找不到的值登记 `docs/CANON_VS_TEMPORARY.md`。

## 二、Gallery 页

示例数对齐基准表：AppBarButton 5、AppBarToggleButton 4、AppBarSeparator 1、CommandBar 1。示例内容照
`microsoft/WinUI-Gallery` `winui2@820a8e9` 的 `WinUIGallery/ControlPages/<Id>Page.xaml`（t14p 可直连 GitHub，只读参考，
不引入任何文件）；每例带源码块。归组照 dg-9：四页都在 **Commanding**，`english()` 补四个英文名。

## 三、验收

```
cargo test -p kanesumi-controls --lib
cargo test -p kanesumi-gallery
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
cargo test -p kanesumi-element --test api_surface
```

另需报告 `docs/elegance/reports/dn-1.md`：每个控件至少一个行为测试（溢出挪移按宽度逐档转录、Toggle 切换、
`IsOpen` 展开）；四页暗 / 亮 × 2× 截图存 `~/.local/state/kanesumi/dn-1/` 并写路径；CommandBar 溢出菜单开合在
release 下的首帧时间。

## 四、禁止 / 止损

不改 `MetroCommandBarFlyout` 现有行为（只抽共用逻辑，缺省行为与测试不变）；不新增依赖；不删、不放宽测试；
同一错误三次停手写报告。
