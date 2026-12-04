# de-ap1 · 外观层骨架 · 交付报告

> 上位：`docs/APPEARANCE.md`；任务书 `docs/elegance/tasks/de-ap1-appearance.md`。
> 工作树：Arch `RAIN-TUF` 的 `~/kt/gallery-win10`，分支 `codex/gallery-win10`（未提交、未推送）。

## 一、做了什么

| 文件 | 改动 |
|---|---|
| `docs/APPEARANCE.md` | 新立外观层契约：三层模型、字段表、四个预设、优先级、确定性、迁移顺序。 |
| `docs/elegance/tasks/de-ap1-appearance.md` | 本卡任务书：目标、真值、分工、验收、边界。 |
| `kanesumi-core/src/appearance.rs` | 新增 `AppearanceId` / `DecorationMode` / `Backdrop` / `IconSource` / `Density` / `WindowAppearance` / `AppearancePack`；四个预设；`apply` / `theme_for`；6 条单测。 |
| `kanesumi-core/src/lib.rs` | 导出新模块与类型。 |
| `kanesumi-controls/src/ssd_chrome.rs` | `SsdChromeMetrics::from_window`：窗口外观 → 现有 SSD 几何；Win10 / Win11 断言。 |
| `kanesumi-controls/src/symbol.rs` | `Highlight` 增加 `applications-graphics` 兜底名：`draw-highlight` 只在 Breeze 有，Adwaita 回退时不再出方框。 |
| `kanesumi-platform/Cargo.toml` | 加 `kanesumi-core` 依赖（core 是数据，不带渲染）。 |
| `kanesumi-platform/src/appearance.rs` | `detect()` / `detect_from()` / `pack()` / `current()`；纯函数测试 KDE / GNOME / 未知 / 覆盖。 |
| `kanesumi-platform/src/lib.rs` | 挂 `pub mod appearance`。 |
| `kanesumi-gallery/src/app.rs` | `GalleryApp` 持 `AppearancePack`，默认 Win10；新增 `with_engine_and_appearance`；`styled_theme` 消费 `control_radius_px`，`KANESUMI_GALLERY_RADIUS` 仍可覆盖；一条回归测试。 |
| `docs/API_SURFACE.txt` | 重新生成（core 新增公共类型）。 |

## 二、四个包

| 字段 | Win10（定夺） | Win11（参考） | Adwaita / Breeze |
|---|---:|---:|---:|
| `decoration` | Client | Client | Server |
| `backdrop` | Acrylic | Mica | Solid |
| `titlebar_h` | 28 | 32 | 0 |
| `caption_w × h` | 44 × 28 | 46 × 32 | 0 × 0 |
| `title_pad_left` | 12 | 16 | 0 |
| `corner_radius` | Square | Rounded(8) | Square |
| `border` | 1 | 0 | 0 |
| `control_radius_px` | 0 | 4 | 0 |
| `icon_source` | HostTheme | HostTheme | HostTheme |

`apply(theme)` 只改控件圆角；高对比强制直角。颜色 / 排版 / 指示仍由 `MetroTheme` 与
`settings::Appearance` 决定，本层不重复解析。

## 三、门

| 命令 | 结果 |
|---|---|
| `cargo test -p kanesumi-core --lib appearance` | 6 passed |
| `cargo test -p kanesumi-controls --lib window_appearance_drives_titlebar_geometry` | 1 passed |
| `cargo test -p kanesumi-platform appearance` | 9 passed / 1 ignored（真总线） |
| `cargo test -p kanesumi-gallery appearance` | 1 passed |
| `cargo test -p kanesumi-controls --features theme-icons --lib symbol_names_exist` | 1 passed |
| `cargo test -p kanesumi-controls --features theme-icons --lib core_symbols_resolve` | 1 passed |
| `cargo test --workspace -- --test-threads=1` | **EXIT 0，全绿**（含图标兜底后复跑） |
| `cargo clippy --workspace --all-targets` | **EXIT 0**；本卡文件无告警（复跑） |
| `cargo run -p kanesumi-element --example api_surface` | 重生成 `docs/API_SURFACE.txt`（5138 行） |
| `cargo test -p kanesumi-element --test api_surface` | 1 passed |

日志：`~/.local/state/kanesumi/gallery-win10/final/ap1-test.log`、`ap1-clippy.log`。

## 四、边界与未做

- **外壳尚未接包**：`ClientChrome` 仍用 `SsdChromeMetrics::default()`；`from_window` 已
  可用并有测试，但 `AppClient` / harness 的注入点另立任务（de-ap2）。
- **`Server` 模式只落数据**：SSD 协议路径未在本卡接线；`titlebar_h = 0` 是契约值，
  不代表运行时已经走 SSD。
- **`Bundled` 只落枚举**：导航字形是否进 `Kanesumi-assets` 另立任务；当前缺失名回落宿主。
- **Win11 数值是参考**：32 / 46×32 / Rounded(8) / Mica 待实机标定。
- **`Density` 未消费**：只落字段，缩行高 / 间距另立任务。

## 五、真实 Wayland 实拍

用 `~/.local/state/kanesumi/gallery-win10-qa/capture.py` 在测试自有的 headless sway 会话里
跑完四个基线。最终采用的三张：

| 用例 | 结果 | 产物 |
|---|---|---|
| `dark-2x` 960×630 @2× | PNG 1920×1260，标题栏 `#171717` | `ap1-2x-dark/single/first.png` |
| `light-2x` 960×630 @2× | PNG 1920×1260，标题栏 `#FFFFFF` | `ap1-2x-light2/single/first.png` |
| `narrow-1x` 540×630 @1× | PNG 540×630 | `ap1-final2/narrow-1x/first.png` |

`dark-1x` 也在 `ap1-final2/dark-1x/first.png`。离屏 2× 样张：
`~/.local/state/kanesumi/gallery-win10/final/`。

## 六、实拍结论

1. **设计令牌图标方框：已修**。`Symbol::Highlight` 增加 `applications-graphics` 兜底名后，
   真实 2× 与窄窗都已显示图形图标；`symbol_names_exist` 与 `core_symbols_resolve` 均过。
2. **标题栏没有脱离 App 主题**。像素采样：深色标题栏 `#171717`、浅色 `#FFFFFF`；
   `ClientChrome::paint` 走的是 `self.app.theme()`，此前的「深色配浅标题栏」是看图误判，
   不是缺陷。
3. **截图 manifest 尚未写 `appearance` / `icon_theme` 旁注**；归 de-ap2。
4. **2× 截图偶发全黑**：`capture.py` 在部分 2× 运行里抓到的 `first.png` 是全黑
   （7126 B），单例重跑即恢复；这是 QA 脚本的稳定帧判定问题（可能把两帧黑屏当成稳定），
   后续给 `grab` 加「非空帧」判据。应用本身在窄窗与离屏 2× 都正常。

## 七、后续

- 下一张书建议：`de-ap2`（外壳接 `AppearancePack` + SSD 路径 + 截图旁注 + 稳定帧判据），
  然后 `de-ap3`（Adwaita / Breeze 控件模板与 Win11 实机标定）。
