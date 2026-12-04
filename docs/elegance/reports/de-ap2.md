# de-ap2 · 外壳接外观包 · 交付报告

> 上位：`docs/APPEARANCE.md` §三 / §五；任务书 `docs/elegance/tasks/de-ap2-shell.md`。
> 工作树：Arch `RAIN-TUF` 的 `~/kt/gallery-win10`，分支 `codex/gallery-win10`。
> de-ap1 已提交（本地 `051631a`，相对 `origin/main` ahead 26）；de-ap2 改动在本批提交中。

## 一、做了什么

| 文件 | 改动 |
|---|---|
| `kanesumi-harness/src/app.rs` | `App` trait 增加 `appearance()`，默认 `AppearancePack::win10()`；既有实现零改动。 |
| `kanesumi-gallery/src/app.rs` | `new()` 读 `KANESUMI_APPEARANCE`，未知 / 缺省回落 Win10；`impl App` 返回自身包；补 `resolve_appearance` 单测。 |
| `kanesumi-harness/src/client_chrome.rs` | 新增 `ClientChrome::with_metrics`，`new` 委托默认 metrics；补 Win10 28 / Win11 32 内缩测试。 |
| `kanesumi-harness/src/platform/chrome.rs` | 新增 `wants_client_chrome` / `requests_client_decoration`：`Auto` 按包 + 合成器答复决定 CSD，`Server` 包不画客户端外框。 |
| `kanesumi-harness/src/platform/csd.rs` | `sync_chrome` 用 `SsdChromeMetrics::from_window(&app.appearance().window)` 生成外框；按包决定 CSD / SSD。 |
| `kanesumi-harness/src/platform.rs` | 在 `Auto` 下按包的 `DecorationMode` 请求 `xdg-decoration`；`Client` 包不再依赖 `KANESUMI_CSD=client`。 |
| `~/.local/state/kanesumi/gallery-win10-qa/capture.py` | 钉 `KANESUMI_APPEARANCE` / `KANESUMI_ICON_THEME` / `KANESUMI_CSD`；manifest 写三项；`grab` 抓 PPM + 拒全黑帧 + 编码 PNG。 |
| `docs/APPEARANCE.md` | §五 迁移顺序：de-ap2 已接外壳 / SSD / 截图；`Bundled` 另立 de-ap2b。 |

## 二、行为

- **Gallery 默认仍是 Win10**：`with_engine` / `with_theme` 不读环境，离屏样张保持确定性；
  只有 `new()` 读 `KANESUMI_APPEARANCE`，所以实拍 / CI 能显式换包。
- **CSD / SSD 优先级**：`KANESUMI_CSD=client|off` 是显式调试覆盖；`auto` 时由包决定：
  `Win10` / `Win11`（Client）在合成器答复 Client 时画 CSD；`Adwaita` / `Breeze`（Server）
  不画，交给宿主。`platform.rs` 同步在 `auto + Client` 时请求 `DecorationMode::Client`。
- **外框几何来自包**：Win10 28 / 44×28 / 12，Win11 32 / 46×32 / 16；
  `ClientChrome` 不再固定 `SsdChromeMetrics::default()`。
- **截图可复现**：manifest 固定写 `appearance`、`icon_theme`、`csd`；`icon_theme` 钉
  `Adwaita`，不再读 ambient 会话。2× 先抓 PPM，全黑帧不参与稳定判定，再转 PNG。

## 三、门

| 命令 | 结果 |
|---|---|
| `cargo test -p kanesumi-harness --lib client_chrome::tests` | 18 passed |
| `cargo test -p kanesumi-harness --lib platform::chrome` | 9 passed |
| `cargo test -p kanesumi-gallery --lib appearance` | 2 passed |
| `cargo test --workspace -- --test-threads=1` | **EXIT 0，全绿** |
| `cargo clippy --workspace --all-targets` | **EXIT 0**；本卡文件无告警 |
| `cargo test -p kanesumi-element --test api_surface` | 通过（无公共 API 变化） |

日志：`~/.local/state/kanesumi/gallery-win10/final/ap2/test.log`、`clippy.log`。

## 四、真实 Wayland 实拍

用更新后的 `capture.py` 在 headless sway 里跑：

| 用例 | 结果 | 产物 |
|---|---|---|
| `dark-1x` 960×630 @1× | 960×630 PNG，136358 B | `ap2-final/dark-1x/first.png` |
| `dark-2x` 960×630 @2× | 1920×1260 PNG，379946 B | `ap2-final/dark-2x/first.png` |
| `light-2x` 960×630 @2× | 1920×1260 PNG，357599 B | `ap2-final/light-2x/first.png` |
| `narrow-1x` 540×630 @1× | 540×630 PNG，55303 B | `ap2-final/narrow-1x/first.png` |
| `breeze` 960×630 @1×，`--csd auto` | 960×630 PNG，139260 B，无客户端标题栏 | `ap2-breeze/single/first.png` |

四张 Win10 样张标题栏跟随 App 主题；全部导航图标（含设计令牌）正常。Breeze 用例
确认 `Server` 包在 `auto` 下不画 CSD。产物落盘：
`~/.local/state/kanesumi/gallery-win10/final/ap2/`（含每例 `manifest.json`）。

## 五、边界与未做

- **`border` / `Backdrop` 已在 de-ap3 接上**：Win11 的 32 / 0 边线 / Mica 可切换；
  窗口 `corner_radius` 的圆角裁剪归 de-ap3b。
- **`IconSource::Bundled` 已在 de-ap3 接 controls 自带 28 枚**；其余缺失名仍回落宿主。
- **Breeze 用例无可见标题栏**：headless sway 没有 SSD；真 KWin / Mutter 会话由宿主画。
- **`KANESUMI_CSD=client` 优先于包**：截图默认仍用它；验证 `Server` 包需 `--csd auto`。
- **真实会话未跑**：本卡用 headless sway；KWin / Mutter 的 xdg-decoration 实机验收待 de-ap3b。

## 六、后续

- `de-ap2b`（已随 de-ap3 落）：`Bundled` 接 controls 自带 28 枚；`NamedTheme` 由
  `set_icon_source` 推送。
- `de-ap3`（已落）：边框 / 背板 / 图标来源；窗口圆角与 Adwaita / Breeze 控件模板留 de-ap3b。
- `de-ap4`：`Density::Compact` 与 NavigationView 断点。
