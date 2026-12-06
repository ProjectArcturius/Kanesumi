# de-ap3 · 外观包消费（外框 / 背板 / 图标来源）

上位：`docs/APPEARANCE.md` §二 / §五；`docs/elegance/reports/de-ap2.md`。
2026-12-04 de-ap2 之后继续；本卡把 de-ap1 落下的字段真正消费掉。

## 目标

- **外框**：`SsdChromeMetrics` 增加 `border`，`from_window` 取 `WindowAppearance.border`；
  `ClientChrome` 用包的外框（Win10 = 1，Win11 = 0；0 时不画自绘边线）。
- **背板**：`GalleryAcrylic` 消费 `WindowAppearance.backdrop`：
  `Solid` 实色、`Acrylic` 全模糊 + 细颗粒、`Mica` 轻模糊无颗粒；高对比仍回退实色。
- **图标来源**：`IconSource` 进入控件层：`Bundled` 先查自带 28 枚、缺名回落宿主；
  `NamedTheme` 推给 `IconLookup`；`HostTheme` 复位。Gallery 支持
  `KANESUMI_GALLERY_ICON_SOURCE=bundled`；外壳在启动时落一次。
- **截图**：manifest 增 `icon_source`；`capture.py` 增 `--icon-source`。

## 验收

- `SsdChromeMetrics`：Win10 border 1，Win11 border 0；`border_thickness` 在 0 时保持 0。
- `ClientChrome`：Win11 标题栏 32、外框 0；Win10 保持 28 / 1。
- `GalleryAcrylic`：Solid 只出一条 `FillRect(surface)`；Mica 与 Acrylic 纹理不同；
  高对比仍只出 `FillRect(background)`。
- `IconSource`：`set_icon_source(Bundled)` 后 `bundled_first()` 为真，复位后为假。
- 门：`cargo test --workspace -- --test-threads=1` 与
  `cargo clippy --workspace --all-targets`；`API_SURFACE.txt` 因新增
  `set_icon_source` 重新生成。
- 真实 Wayland：Win10 四例与 de-ap2 逐像素一致；Win11 32 / 0 / Mica；Breeze Solid 且
  不画客户端标题栏；Bundled 用例 manifest 为 `bundled`。

## 边界

- **窗口 `corner_radius` 仍是数据**：真正的圆角需要圆角裁剪 / alpha mask；归 de-ap3b，
  不在本卡。
- **Adwaita / Breeze 控件模板不在本卡**：`docs/APPEARANCE.md` §2.1 已定「第一阶段只改变
  装饰与图标来源，控件几何仍按 Win10 口径」；完整模板另立。
- **Win11 Mica 真机标定待 Windows 实机**；当前 32 / 46×32 / Rounded(8) / Mica 是参考值。
- 不改控件模板、不改资产真源、不改 `settings::Appearance` 的五级偏好。

## 交付

- 代码 + 测试 + 截图。
- 变更与证据写进 `docs/elegance/reports/de-ap3.md`。
