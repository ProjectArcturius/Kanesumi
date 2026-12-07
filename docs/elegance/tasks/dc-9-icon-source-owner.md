# dc-9 · 图标来源的归属：应用钉的 `Bundled` 被外壳覆盖

状态：**待裁，未派**。发现于 pf-4 复核（`docs/elegance/reports/pf-4.md` §八-3）。

## 现象

- `GalleryV2::new` 明确钉 `set_icon_source(env::icon_source())`（默认 `Bundled`），注释写
  「宿主 Breeze / Adwaita 的实心与描边混用不进 Gallery」。
- 但 `kanesumi_harness::platform::run` 在应用构造之后执行
  `set_icon_source(app.appearance().icon_source)`，而 `AppearancePack::win10()/ether_*()` 的
  `icon_source` 都是 `HostTheme`；`platform/csd.rs::sync_icon_source` 在装饰协商时还会再落一次。
- 结果：真实会话里 Gallery 的图标来源是 **HostTheme**，离屏截图（不走 `platform::run`）是
  **Bundled** —— 两条路径看到的图标不一样。0.2.0 判据 D「Gallery 截图里没有宿主主题图标」
  在真机上没有保证。

## 可选做法（推荐 1）

1. **应用钉住的来源优先**：`symbol.rs` 记一个「被显式设置过」的原子位；外壳的启动 / 外观同步
   改用 `set_icon_source_unless_pinned`。应用没钉过时外观包照旧生效，第三方应用不受影响。
   代价：`kanesumi-controls` 多一个内部状态位；`api_surface` 可能加一个函数。
2. **`AppConfig` 加 `icon_source_override: Option<IconSource>`**：Gallery 显式传 `Bundled`，
   外壳优先读 override。语义最直白，但 `AppConfig` 是公开结构，要动所有构造点。
3. Gallery 首帧后再钉一次：最省事，但「外壳改外观时又被覆盖」的问题还在，不推荐。

## 验收（无论选哪条）

- 真机（非离屏）Gallery 截图与离屏截图逐像素一致（同页、同主题）。
- `KANESUMI_ICON_TRACE=1` 的日志里，Gallery 进程的 `source=` 恒为 `bundle`；`KANESUMI_GALLERY_ICON_SOURCE=host` 时才是 `theme`。
- 其他应用（settings / launcher）默认仍是外观包给的来源。
- 回归测试：钉过 `Bundled` 后外壳同步 `HostTheme` 不改变来源；未钉过时照旧跟随外观。

## 为什么没有当场修

它改的是「外壳与应用谁拥有图标来源」的公共语义，影响所有宿主；属于裁定级问题，等用户点头再派。
