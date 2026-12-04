# de-ap2 · 外壳接外观包（AppearancePack → ClientChrome / SSD / 截图）

上位：`docs/APPEARANCE.md` §三 / §五；`docs/elegance/reports/de-ap1.md`。
2026-12-04 de-ap1 合入后继续。

## 目标

把 de-ap1 落下的外观包真正接进外壳，并让截图可复现：

- `App` trait 增加 `appearance()`，默认 `AppearancePack::win10()`；`GalleryApp` 覆盖它，
  并在 `new()` 里读 `KANESUMI_APPEARANCE`（未知 / 缺省回落 Win10）。
- `ClientChrome` 用 `SsdChromeMetrics::from_window(pack.window)` 生成标题栏几何；
  `csd::sync_chrome` 按包里的 `DecorationMode` 决定 CSD / SSD。
- `platform.rs` 在 `KANESUMI_CSD=auto` 下按包请求 `xdg-decoration`：`Client` 包请求
  客户端装饰，`Server` 包保持服务端装饰。
- `capture.py` 钉 `KANESUMI_APPEARANCE` / `KANESUMI_ICON_THEME` / `KANESUMI_CSD`，
  `manifest.json` 写三项；`grab` 改抓 PPM，拒全黑帧，再编码为 PNG。

## 参考与真值

- 装饰优先级：`docs/APPEARANCE.md` §三「应用覆盖 > 用户配置 > 宿主检测 > Win10 兜底」。
- `KANESUMI_CSD` 的现有语义：`kanesumi-harness/src/platform/chrome.rs`。
- 全黑 2× 实拍：de-ap1 报告 §六第 4 条（QA 稳定帧问题，不是应用回归）。

## 验收

- `cargo test --workspace -- --test-threads=1` 全绿；`cargo clippy --workspace --all-targets` 无新增告警。
- `ClientChrome` 测试：Win10 内缩 top = 28，Win11 = 32。
- `chrome.rs` 测试：`Auto + Client + compositor_client` 才画 CSD；`Auto + Server` 不画；
  显式 `Client` / `Off` 保持调试语义。
- Gallery 测试：`KANESUMI_APPEARANCE` 选择包，未知回落 Win10。
- 真实 Wayland：Win10 四用例正常；`--appearance breeze --csd auto` 不画客户端标题栏；
  manifest 含 `appearance` / `icon_theme` / `csd`；2× 不再抓全黑首帧。

## 边界

- `Backdrop` / `corner_radius` / `border` 的**消费**不在本卡：Win11 的 Mica、圆角裁剪与
  0 边线归 de-ap3；本卡只把标题栏几何与 CSD / SSD 决策接上。
- `IconSource::Bundled` 接 `Kanesumi-assets` 字形另立 de-ap2b；本卡只钉宿主主题名。
- `KANESUMI_CSD=client` 仍是显式测试覆盖，优先于包；截图默认仍用它保持 Win10 样张。
- 不改控件模板、不改资产真源、不改 `settings::Appearance` 的五级偏好。

## 交付

- 代码 + 测试 + `docs/APPEARANCE.md` 的迁移顺序更新。
- 变更与证据写进 `docs/elegance/reports/de-ap2.md`。
