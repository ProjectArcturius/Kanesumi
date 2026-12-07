# dn-2 · 四个基础按钮：ToggleButton / HyperlinkButton / RepeatButton / ToggleSplitButton

上位：`docs/RELEASE_0.2.0.md` 判据 A；缺口表 `docs/elegance/COVERAGE_2026-12-07.md` §一「基础输入四件」、
`docs/elegance/GALLERY_GAP_2026-12-04.md` §五。分支 `oc/dn-2`。前置：dg-9 已合入（目录组以 dg-9 为准）。

## 一、控件（`kanesumi-controls`）

照 `MetroSplitButton` / `MetroDropDownButton` 的结构（元素树 Widget + 事件 + 无障碍），每个控件一个提交：

| 控件 | 行为要点 | 真值来源 |
|---|---|---|
| `MetroToggleButton` | `IsChecked`（三态可选 `IsThreeState`）；点击 / 空格切换并发 `ToggleChanged`；选中态底色 = 强调色、前景白 | `reference/microsoft-ui-xaml/dev/CommonStyles/ToggleButton_themeresources_v1.xaml` |
| `MetroHyperlinkButton` | 外观为链接文字（强调色前景、无底无框）；悬停 / 按下改前景；点击发 `HyperlinkInvoked`（带可选 URI，**打开 URI 由宿主处理**，控件不调外部程序） | 仓内只有非 v1 的 `HyperlinkButton_themeresources.xaml`（Win11 一代）：Win10 值先查 `docs/UWP_PRIMARY_SOURCES.md` 的 OS 字典表，查不到就照 Button v1 的状态逻辑并登记 CANON_VS_TEMPORARY |
| `MetroRepeatButton` | 按住后先等 `Delay` 再按 `Interval` 连发 `RepeatClick`；松开 / 移出停；键盘空格同理；时间用 Sokuou / harness 时钟，**不许 `sleep`** | `RepeatButton_themeresources_v1.xaml`；Delay / Interval 缺省值查 `UWP_PRIMARY_SOURCES.md`，查不到登记临时值 |
| `MetroToggleSplitButton` | `MetroSplitButton` 的主区改为可切换（`IsChecked`），次区仍弹菜单 | `reference/microsoft-ui-xaml/dev/SplitButton/`（`ToggleSplitButton.*`、`SplitButton.xaml` 的 v1 部分） |

- 尺寸统一单行高 32（de-a2 裁定），圆角 `Square`，不引入 Fluent 圆角。
- 每个控件在 `docs/CONTROL_SPEC.md` 加一节（尺寸 / 视觉状态表 / 事件），`api_surface` 快照同步。
- 每个控件至少一个行为测试（切换 / 连发计数 / 链接事件 / 主区切换与次区弹出互不干扰）。

## 二、Gallery 四页

照 dg-2 控件页范式，示例数对齐基准表 `docs/elegance/winui2_gallery.tsv`：ToggleButton 1、HyperlinkButton 2、
RepeatButton 1、ToggleSplitButton 1；每例带源码块（`// [example:<id>]` + `source::snippet`）。
归组照 dg-9：ToggleButton / HyperlinkButton / RepeatButton / ToggleSplitButton 都在 **Commanding**。

## 三、验收

- `cargo test -p kanesumi-controls`
- `cargo test -p kanesumi-gallery`
- `cargo test -p kanesumi-element --test api_surface`
- `cargo clippy --workspace --all-targets` 告警数不高于 163
- 快照（960×630，2×，亮 / 暗）：`toggle-button`、`hyperlink-button`、`repeat-button`、`toggle-split-button`，
  落 `~/.local/state/kanesumi/dn-2/`
- 报告 `docs/elegance/reports/dn-2.md`：每个控件的真值出处（文件 + 键名）、登记的临时值、截图清单。

## 四、禁止

- 不改既有控件行为与断言；不新增依赖；`Rect::new` 不得新增。
- 不在控件里打开 URI / 启动外部程序。
