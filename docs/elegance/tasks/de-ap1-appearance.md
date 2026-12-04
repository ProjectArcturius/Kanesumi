# de-ap1 · 外观层骨架（WindowAppearance / AppearancePack / IconSource）

上位：`docs/APPEARANCE.md`；`docs/DEFAULT_ELEGANCE_PLAN.md` §三；
构图契约 `docs/COMPOSITION.md` §强制契约。2026-12-04 用户裁定「可行，开始这样做」。

## 目标

把「控件怎么长」与「窗口怎么长」从环境里拆出来，先落**可声明、可测试、可钉住**的骨架：

- `kanesumi-core::appearance`：`AppearanceId` / `DecorationMode` / `Backdrop` /
  `IconSource` / `WindowAppearance` / `AppearancePack` 与四个预设。
- `SsdChromeMetrics::from_window`：窗口外观 → 现有 SSD 几何，Win10 与 Win11 两档可区分。
- `kanesumi-platform::appearance::{detect, pack}`：宿主探测，纯函数可测。
- Gallery 钉 `AppearancePack::win10()`，并通过 `apply` 消费 `control_radius_px`。

## 参考与真值

- Win10 标题栏 / 按钮几何：Ether `compositor/src/config.rs`、`docs/CONTROL_SPEC.md §56`。
- WinUI 2 `ControlsResourcesVersion`：应用级资源字典，系统只给默认（`docs/APPEARANCE.md §〇`）。
- 图标来源失败实证：`docs/APPEARANCE.md §〇` 与 `kanesumi-platform/src/icons/mod.rs` 的
  「声明主题失效 → 本机回退」。
- Win11 数值是**参考**，实机量到后改 `AppearancePack::win11` 并登记。

## 分工与验收

- **core**：类型与预设；测试断言四个包的字段。
- **controls**：`SsdChromeMetrics::from_window` 只取外框几何，其余分栏线沿用默认；
  测试 Win10 = 28 / 44×28 / 12，Win11 = 32 / 46×32 / 16。
- **platform**：`detect_from_desktop` 纯函数；测试 KDE / Plasma → Breeze，
  GNOME / Unity → Adwaita，未知 → Win10，覆盖变量优先。
- **gallery**：`GalleryApp` 持 `AppearancePack`，默认 Win10；`win11` 包下
  `theme.tokens.corner_radius == Rounded(4)`；默认包下与改动前逐像素一致。
- **门**：`cargo test --workspace -- --test-threads=1` 与
  `cargo clippy --workspace --all-targets`。截图旁注含 appearance / icon theme。

## 边界

- 不改控件模板、不改资产真源、不改 CSD / SSD 协议接线、不改 `settings::Appearance` 的
  五级偏好。
- `Bundled` 只落枚举与「缺失回落宿主」语义；导航字形是否进资产仓另立任务。
- `Density` 只落字段，不在本卡缩行高 / 间距。
- `Server` 模式只落数据；外壳真正走 SSD 路径另立任务。

## 交付

- 代码 + 测试 + `docs/APPEARANCE.md`。
- 变更说明写进 `docs/elegance/reports/de-ap1.md`，含每个包的字段表与门结果。
