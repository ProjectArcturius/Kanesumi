# de-ap3 · 外观包消费 · 交付报告

> 上位：`docs/APPEARANCE.md` §二 / §五；任务书 `docs/elegance/tasks/de-ap3-appearance.md`。
> 工作树：Arch `RAIN-TUF` 的 `~/kt/gallery-win10`，分支 `codex/gallery-win10`。
> de-ap1 已提交（本地 `051631a`）；de-ap2 / de-ap3 改动在本批提交中。

## 一、做了什么

| 文件 | 改动 |
|---|---|
| `kanesumi-controls/src/ssd_chrome.rs` | `SsdChromeMetrics` 增加 `border`；`from_window` 取 `WindowAppearance.border`；`border_thickness` 在 0 时保持 0。 |
| `kanesumi-harness/src/client_chrome.rs` | `layout` / `paint` 用 `MetroSsdChrome::with_metrics(self.metrics)`；Win11 32 / 0 外框生效。 |
| `kanesumi-gallery/src/gallery_acrylic.rs` | `GalleryAcrylic::paint` 增加 `Backdrop`：Solid 实色、Acrylic 全模糊 + 颗粒、Mica 轻模糊无颗粒。 |
| `kanesumi-gallery/src/app.rs` | 侧栏材质传 `self.appearance.window.backdrop`；`KANESUMI_GALLERY_ICON_SOURCE=bundled`；构造时 `set_icon_source`。 |
| `kanesumi-controls/src/symbol.rs` | 新增 `set_icon_source`：`Bundled` 先查自带 28 枚、`NamedTheme` 推给 `IconLookup`、`HostTheme` 复位；缓存按来源代换代。 |
| `kanesumi-controls/src/lib.rs` | 导出 `set_icon_source`。 |
| `kanesumi-harness/src/platform.rs` | 外壳启动时落一次外观包的图标来源；`KANESUMI_ICON_THEME` 仍更高。 |
| `~/.local/state/kanesumi/gallery-win10-qa/capture.py` | 增 `--icon-source`；manifest 写 `icon_source`。 |
| `docs/API_SURFACE.txt` | 重新生成（新增 `set_icon_source`）。 |
| `docs/APPEARANCE.md` | §五：de-ap3 已接外框 / 背板 / 图标来源；窗口圆角与控件模板留 de-ap3b。 |

## 二、行为

- **外框**：Win10 仍 1 逻辑 pt；Win11 包 `border = 0`，`ClientChrome::layout` 不再画四条边线，
  `border_thickness` 在 0 时不被 `.max(1)` 抬回。
- **背板**：`GalleryAcrylic` 的缓存键加入 `Backdrop`；Solid 直接 `FillRect(surface)`，
  Mica 用 8 pt 模糊且不加颗粒，Acrylic 保持 24 pt + 固定种子颗粒。高对比路径不变。
- **图标来源**：`Bundled` 只对自带 28 枚优先；其余仍回落宿主主题。`NamedTheme` 走
  `IconLookup::set_theme`，`HostTheme` 复位。切换来源时代递增，旧位图缓存不复活。
- **Gallery**：默认 Win10 / HostTheme；`KANESUMI_GALLERY_ICON_SOURCE=bundled` 只影响
  图标来源，不改装饰。

## 三、门

| 命令 | 结果 |
|---|---|
| `cargo test -p kanesumi-controls --lib symbol` | 7 passed |
| `cargo test -p kanesumi-controls --lib ssd_chrome` | 13 passed |
| `cargo test -p kanesumi-gallery --lib gallery_acrylic` | 5 passed |
| `cargo test -p kanesumi-harness --lib client_chrome` | 19 passed / 1 ignored |
| `cargo test --workspace -- --test-threads=1` | **EXIT 0，全绿** |
| `cargo clippy --workspace --all-targets` | **EXIT 0**；本卡文件无告警 |
| `cargo run -q -p kanesumi-element --example api_surface > docs/API_SURFACE.txt` | 快照已更新（+3/-1 行） |
| `cargo test -p kanesumi-element --test api_surface` | 1 passed |

日志：`~/.local/state/kanesumi/gallery-win10/final/ap3/test.log`、`clippy.log`。

## 四、真实 Wayland 实拍

| 用例 | 结果 | 产物 |
|---|---|---|
| Win10 `dark-1x` / `dark-2x` / `light-2x` / `narrow-1x` | 与 de-ap2 **逐像素一致**（sha256 相同） | `ap3-final/<case>/first.png` |
| `win11` 960×630 @1× | 49446 B；标题栏 32、外框 0、Mica 侧栏 | `ap3-win11/single/first.png` |
| `breeze` 960×630 @1×，`--csd auto` | 38334 B；无客户端标题栏、Solid 侧栏 | `ap3-breeze/single/first.png` |
| `bundled` 960×630 @1× | 136358 B；manifest `icon_source=bundled` | `ap3-bundled/single/first.png` |

Win10 四例的 sha256 与 `ap2-final` 完全一致，证明外框 / 背板重构没有视觉回归。
产物落盘：`~/.local/state/kanesumi/gallery-win10/final/ap3/`（含每例 `manifest.json`）。

## 五、边界与未做

- **窗口 `corner_radius` 仍未视觉消费**：`Win11` 包的 `Rounded(8)` 是数据；真正的窗口圆角
  需要圆角裁剪 / alpha mask，归 de-ap3b。当前 Win11 标题栏与内容仍是直角。
- **Adwaita / Breeze 控件模板未做**：本卡只换装饰模式、背板与图标来源；完整模板按
  `APPEARANCE.md` §2.1 另立。
- **Win11 Mica 真机标定待 Windows 实机**；当前 32 / 46×32 / Rounded(8) / Mica 是参考值。
- **Bundled 视觉与 HostTheme 相同**：当前导航图标不在自带 28 枚里，实际仍回落宿主；
  单元测试证明切换逻辑生效。

## 六、后续

- `de-ap3b`：窗口圆角裁剪 / alpha mask；Win11 Mica 实机标定；Adwaita / Breeze 控件模板。
- `de-ap4`：`Density::Compact` 与 NavigationView 断点。
