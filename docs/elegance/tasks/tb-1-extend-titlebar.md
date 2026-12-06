# tb-1 · 内容延伸进标题栏（ExtendsContentIntoTitleBar 对应物）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §八「完整性判据」第 4 条。分支 `oc/tb-1`。前置：de-ap2f（本卡从 `codex/gallery-win10` 上 de-ap2f 的完成提交起分支，合入时由调度者变基到 main）。

## 目标

WinUI 应用常把返回键、应用名、搜索框放进标题栏，侧栏从窗口顶边开始（`CoreApplicationViewTitleBar.ExtendViewIntoTitleBar`
+ `Window.SetTitleBar(element)`，系统只保留右上角三个标题按钮）。Kanesumi 现在只有「独立一条标题栏 + 下面的内容」。
本卡给**客户端装饰（CSD）路径**加这项能力。
将来 Office 套件的起始页也靠这项能力（参 `docs/DEFAULT_ELEGANCE_PLAN.md` §七第 1、2 条）。
**2026-12-06 用户裁定（Ether `docs/DECISIONS_2026-12-06.md` §3）**：服务端装饰下，Ether 用合成器协议延伸（tb-2，本卡不做），KWin 等其他桌面不延伸、不改用客户端装饰。所以本卡的 `TitleBarInsets` 与命中逻辑要能被 tb-2 复用：`extended` 的来源（CSD 外框 / 合成器协议）收在外壳一处判定，拖动空白处统一走 `xdg_toplevel.move`。

服务端装饰（Ether / KDE 由合成器画标题栏）下**不延伸**：内容照常从标题栏下方开始，应用标成标题栏的那行元素当普通行显示。
这是有意的降级（WinUI 在不支持的平台上也如此），报告写明；让 Ether SSD 也支持延伸属于合成器协议，另议。

## API（照 WinUI 2 的名字）

1. `AppConfig::with_extends_content_into_titlebar(self) -> Self`（`AppConfig` 是 `#[non_exhaustive]`，加字段不破坏 API）。
2. `TreeApp` 增加：
   - `fn title_bar(&self) -> Option<WidgetId> { None }`：标成标题栏的元素（WinUI `SetTitleBar`）；它的矩形 = 拖动区。
     其内的可交互子元素（按钮、搜索框）照常收输入，**不**算拖动区（WinUI 2 行为相同：交互控件盖住拖动）。
   - `fn on_title_bar_insets(&mut self, _tree: &mut Tree, _insets: TitleBarInsets) {}`。
3. `pub struct TitleBarInsets { pub left: f32, pub right: f32, pub height: f32, pub extended: bool }`（`#[non_exhaustive]`）：
   `right` = 三个标题按钮总宽（Win10 包 3 × 44），`height` = 标题栏高（Win10 28 / Win11 32），`extended` = 本次是否真的延伸
   （SSD 下为 false，此时 left / right 为 0）。对应 WinUI `CoreApplicationViewTitleBar.SystemOverlayRightInset / Height`。
   窗口尺寸、外观包、最大化状态变化时重新回报。
4. 旧 `App` trait 不加（新功能只给 `TreeApp`）。

## 外壳实现（`kanesumi-harness/src/client_chrome.rs`、`platform/csd.rs`）

- 延伸时：内容区从外框内缘顶边开始（不再减标题栏高）；外壳**只画**三个标题按钮（叠在内容之上，背景透明，悬停 / 按下色照旧）
  和外框；不画标题栏底与标题文字。
- 命中顺序：标题按钮 > 缩放边 > 应用元素树（交互元素） > `title_bar()` 元素矩形内的空白 = `ChromeHit::Caption`（拖动、双击最大化）。
  「交互元素」的判定用元素树已有的命中结果：命中到可聚焦 / 可点元素就交给应用，否则落拖动。
- 最大化与全屏：全屏时三按钮隐藏、`insets.right = 0`；最大化时外框为 0，其余同常态。
- 未激活窗口：三按钮按现有 `INACTIVE_ALPHA` 规则变淡。

## 测试（新增）

- `extended_content_starts_at_top`：延伸时内容矩形 y = 外框厚度，三按钮矩形在右上角、宽 44、高 28。
- `title_bar_blank_area_is_caption`、`interactive_child_in_title_bar_gets_input`、`caption_buttons_win_over_app`。
- `ssd_reports_not_extended`：SSD 时 `TitleBarInsets.extended == false` 且内容照常下移。
- `insets_follow_appearance`：Win11 包 → height 32、right 3 × 46。

## 验收（原样执行，exit 0）

```bash
export CARGO_TARGET_DIR=~/kt/targets/tb-1 CARGO_INCREMENTAL=0
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
cargo run -q -p kanesumi-element --example api_surface > docs/API_SURFACE.txt && cargo test -p kanesumi-element --test api_surface
```

示例：`kanesumi-harness/examples/titlebar_extend.rs`（侧栏贴顶、标题栏行含返回键与应用名）。真实 Wayland 用 `KANESUMI_CSD=client`
在 sway 实拍 1× / 2× 各一张，再用 `wl_inject.py` 拖动标题栏空白处、点返回键各一次，截图证明窗口移动与返回键生效。

## 禁止

- 不改 Ether 合成器、不改 SSD 路径的视觉；不新增依赖；不推送；只在 `oc/tb-1` 提交。

## 交件

`docs/elegance/reports/tb-1.md`：API 一览、命中顺序表、截图与注入步骤路径、SSD 降级说明。
