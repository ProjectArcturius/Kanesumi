# tb-1 · 内容延伸进标题栏（交付）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §八「完整性判据」第 4 条。
分支 `oc/tb-1`；机器 RAIN-THINKPAD / Arch（headless sway 1.12 / pixman，隔离会话）。
对应 WinUI 2 的 `CoreApplicationViewTitleBar.ExtendViewIntoTitleBar` + `Window.SetTitleBar(element)`：
外壳保留右上角三枚标题按钮，内容从外框内缘顶边开始；应用把返回键、应用名、搜索框放进自绘标题栏行。

## 一、API 一览

| API | 位置 | 语义 |
|---|---|---|
| `AppConfig::with_extends_content_into_titlebar(self) -> Self` | `kanesumi-harness/src/app.rs` | 声明延伸意图。`AppConfig` 为 `#[non_exhaustive]`，新字段 `extends_content_into_titlebar` 缺省 `false`，不破坏旧应用。 |
| `TreeApp::title_bar(&self) -> Option<WidgetId>` | `kanesumi-harness/src/tree_host.rs` | 标成标题栏的元素（WinUI `SetTitleBar`）：其矩形 = 拖动区。缺省 `None`。 |
| `TreeApp::on_title_bar_insets(&mut self, &mut Tree, TitleBarInsets)` | 同上 | 外壳回报系统标题栏覆盖区；窗口尺寸 / 外观包 / 最大化状态变化时调用。缺省空实现。 |
| `TitleBarInsets { left, right, height, extended }` | `kanesumi-harness/src/app.rs` | `#[non_exhaustive]`。`right` = 三枚标题按钮总宽（Win10 3×44 = 132，Win11 3×46 = 138）；`height` = 标题栏高（Win10 28 / Win11 32）；`extended` = 本次是否真的延伸。附 `TitleBarInsets::NONE`。 |

旧 `App` trait **没有**新增应用 API：延伸只给 `TreeApp`。外壳只持有 `&mut dyn App`，为了在**同一次**
指针事件里问清「空白拖动 vs 交互元素」，加了一条 `#[doc(hidden)]` 的内部桥
`App::tree_chrome_bridge() -> Option<&mut dyn TreeChromeBridge>`（`TreeChromeBridge` 同样
`#[doc(hidden)]`，由 `TreeHost<A>` 实现）。它不是应用 API，旧 `App` 的缺省实现返回 `None`，
行为与 tb-1 之前完全一致。

## 二、命中顺序（延伸时）

`kanesumi-harness/src/client_chrome.rs::resolve_hit` 是最后一环；`platform/csd.rs::chrome_pointer`
把元素树的 `Tree::interactive_at` 结果传进来。顺序固定：

| 顺序 | 命中 | 归属 | 行为 |
|---|---|---|---|
| 1 | 三枚标题按钮（实际可见矩形） | 外壳 | 悬停 / 按下 / 关闭；延伸时常态底透明，只画符号 |
| 2 | 框内侧缩放带（8 pt；最大化 / 全屏关） | 外壳 | `xdg_toplevel.resize` |
| 3 | 元素树命中链上有可聚焦 / 有视觉状态 / 可拖元素 | 应用 | 按钮、搜索框照常收输入；外壳**不**发起 move |
| 4 | `title_bar()` 元素矩形内的空白 | 外壳 | `ChromeHit::Caption`：按下 `xdg_toplevel.move`，双击最大化，右键窗口菜单 |
| 5 | 其余区域 | 应用 | 普通内容 |

要点：

- 按钮与缩放边是系统层，应用元素盖不住（WinUI 2 同：交互控件只盖拖动区）。
- `interactive_at` 用 `Tree::hit` 的同一套覆盖层 / 裁剪 / 可见性判定，沿命中链找第一个可交互祖先
  （按钮内的文字也算按钮）；不另造命中规则。
- 未声明 `title_bar()` 时，延伸后退回「顶部条整幅可拖」，否则窗口挪不动。
- `extended` 的来源只在**外壳一处**判定：`platform/csd.rs::wants_extended_content`
  （CSD 且应用请求）。tb-2 的合成器协议延伸将来在同一函数加分支，`TitleBarInsets` 与
  `resolve_hit` 原样复用；拖动空白仍统一走 `xdg_toplevel.move`。

## 三、外壳几何与绘制

- 延伸时内容区顶边 = 外框厚度（Win10 1 / Win11 0），不再减标题栏高；元素树收到的是
  「整窗 − 外框」的内容尺寸，`set_content_origin` 照常把内容坐标补到主表面坐标。
- 外壳只画三枚按钮符号与外框：不铺标题栏底、不画标题文字。按钮常态底透明；悬停 / 按下色
  与既有规则一致；关闭键红底规则不变。
- 未激活：普通标题栏沿用「与标题栏底混合」的 `INACTIVE_ALPHA`；延伸时按钮底透明，改为
  `on_surface.with_alpha(0.45)`，同一规则、不会在任意内容上变成一块不透明色。
- 最大化：外框为 0，其余同常态。全屏：三按钮隐藏、`insets.right = 0`、外框不画不命中。
- `TitleBarInsets` 在 configure（窗尺寸 / 最大化 / 全屏变化）与运行中换外观包
  （`sync_appearance → sync_chrome`）时重算；值变了才回调，避免每次 configure 让应用重排。
  `title_bar()` 矩形在每次指针事件前按当前树布局刷新（切页 / 宽度档切换后不用等 configure）。
- 布局 / 命中 / 绘制消费同一份 `ClientChrome::layout()` 产物：内容矩形、按钮矩形、拖动区都从它派生。

## 四、SSD 降级（有意）

服务端装饰（Ether / KDE 由合成器画标题栏）下**不延伸**：

- `wants_extended_content(app_requests, client_chrome = false) == false`，即使应用声明了意图。
- 外壳回报 `TitleBarInsets { left: 0, right: 0, height: 外观包标题栏高, extended: false }`，
  然后走原有 SSD 路径：内容占满主表面，偏移 0，视觉与 tb-1 之前逐像素一致。
- 应用据 `extended == false` 把标题栏那行当普通行显示（示例里返回键 / 应用名就在内容第一行）。
- 这是有意的降级（WinUI 在不支持的平台上也如此）。让 Ether SSD 也延伸属于合成器协议
  （tb-2）；KWin 等其他桌面按 2026-12-06 裁定不延伸、也不改用客户端装饰。

## 五、示例与实拍

示例：`kanesumi-harness/examples/titlebar_extend.rs`（侧栏贴顶；标题栏行 = 返回键 + 应用名；
`title_bar()` 指向该行，`on_title_bar_insets` 用 `right` 给系统按钮留位）。运行：

```bash
KANESUMI_CSD=client KANESUMI_APPEARANCE=win10 \
  cargo run -p kanesumi-harness --example titlebar_extend
```

实拍环境：headless sway 1.12 + pixman，隔离的 `XDG_RUNTIME_DIR` / `HOME`，不碰在用会话。
脚本与全部产物在 `.oc/out/tb-1/`（不进 git）：

| 项 | 路径 / 值 |
|---|---|
| 启动脚本 | `.oc/out/tb-1/capture.sh`（`1x` / `2x` / `all`） |
| 1× 原始产物 | `.oc/out/tb-1/1x/{01-before,02-after-drag,03-after-back}.png`、`geometry.txt`、`app.log` |
| 2× 原始产物 | `.oc/out/tb-1/2x/…`（同上） |
| 入库截图（2 张） | `docs/elegance/reports/tb-1/1x-after-back.png`、`docs/elegance/reports/tb-1/2x-before.png` |

注入步骤（`scripts/field/wl_inject.py`，只连脚本自起的 socket）：

```bash
# 拖动标题栏空白处：窗口 (70,60) → (390,140)，几何由 swaymsg 记录。
python3 scripts/field/wl_inject.py --socket wayland-1 --runtime-dir <rt> --extent 1400x900 \
  drag 623 83 943 163 --steps 20
# 点返回键（新窗口位置 + 内容坐标 (253,23)）。
python3 scripts/field/wl_inject.py --socket wayland-1 --runtime-dir <rt> --extent 1400x900 \
  click 643 163
```

证据：

- `geometry.txt`：`1x/2x geo(before)=70 60 960 640`、`geo(after-drag)=390 140 960 640`。
- 像素断言（PIL，未新增依赖）：1× 截图 1400×900，非黑 bbox = `(70,60)-(1030,700)`；
  2× 截图 2800×1800，非黑 bbox = `(140,120)-(2060,1400)`，宽 1920 物理 = 960 逻辑；
  `2x/app.log`：`逻辑 958x638，scale 2，buffer 物理 1916x1276`。
- 返回键生效：拖后 / 点后两图的差异 bbox 恰好是状态行数字（1× `(699,260)-(707,273)`，
  2× `(1399,522)-(1414,546)` 物理），即「返回键：0 次」→「1 次」。

## 六、测试

新增（全部通过）：

| 测试 | 位置 | 断言 |
|---|---|---|
| `extended_content_starts_at_top` | `client_chrome.rs` | 内容 y = 外框 1；三按钮 44×28 在右上 |
| `title_bar_blank_area_is_caption` | 同上 | 拖动区 = `title_bar` 矩形，左闭右开；未声明时整条可拖 |
| `interactive_child_in_title_bar_gets_input` | 同上 | 矩形内交互元素不发起 move、不消费 |
| `caption_buttons_win_over_app` | 同上 | 三按钮 / 缩放边压过应用元素 |
| `insets_follow_appearance` | 同上 | Win10 28/132；Win11 32/138；最大化 / 全屏 |
| `extended_paints_no_titlebar_fill_or_text` | 同上 | 不铺标题栏底、不画标题文字，三符号仍在 |
| `extended_inactive_buttons_fade` | 同上 | 未激活符号按 `INACTIVE_ALPHA` 降 alpha |
| `ssd_reports_not_extended` | `platform/csd.rs` | SSD 决策 false；内容下移；`left/right=0` |
| `title_bar_bridge_round_trips_rect_and_insets` | `tree_host.rs` | `title_bar()` 矩形与 `on_title_bar_insets` 经桥往返，应用可改树 |
| `interactive_at_follows_interactive_ancestor` | `kanesumi-element/tests/tree.rs` | 按钮内文字算交互，容器空白不算 |

## 七、验收（原样执行）

```bash
export CARGO_TARGET_DIR=~/kt/targets/tb-1 CARGO_INCREMENTAL=0
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
cargo run -q -p kanesumi-element --example api_surface > docs/API_SURFACE.txt && \
  cargo test -p kanesumi-element --test api_surface
```

| 命令 | 结果 |
|---|---|
| harness lib 测试 | **exit 0**：`325 passed; 0 failed; 1 ignored` |
| workspace 测试 | **exit 0**：全部 suite 通过（含 doctests），无 FAILED |
| clippy（workspace / all-targets） | **exit 0**；改动文件（`client_chrome.rs` / `platform/csd.rs` / `tree_host.rs` / `titlebar_extend.rs`）无告警 |
| api surface | **exit 0**：`1 passed`；`docs/API_SURFACE.txt` 新增 10 行（`interactive_at`、`AppConfig` 字段、`TitleBarInsets` 字段、`NONE`） |

说明：本 worktree 起初未初始化 `assets/kanesumi-assets` 子模块，首次 workspace 测试在
`kanesumi-anim/tests/tokens_match_assets.rs` 以「读不到 `tokens_generated.rs`」失败（exit 101）；
从主检出（同一 pinned commit `b05370d`）取来该子模块内容后重跑通过。这不是代码改动引起的。

## 八、未完成 / 不确定 / 范围外

- **Ether SSD 延伸未做**（按任务书属 tb-2）：服务端装饰下本卡只保证「不延伸 + 内容照常」。
  本轮没有在 Ether 合成器里实拍 SSD；`ssd_reports_not_extended` 是行为证据，不是截图证据。
- **真会话未验**：1× / 2× 都在 headless sway（pixman、虚拟指针注入）里完成；GNOME / KDE
  真会话的装饰协商与真实输入设备不在本轮（与 de-ap2f 的分工一致）。
- **`App` 上的内部桥**：为让只持有 `&mut dyn App` 的外壳同步问树，加了 `#[doc(hidden)]`
  的 `App::tree_chrome_bridge`。它不是应用 API（`TreeChromeBridge` 也未在文档中暴露）；
  若评审认为「旧 `App` 一个字都不该加」，需要把桥改成 `run` 入口的显式参数，属另一次接线。
- **未提交 `.oc/out` 的完整连拍 / 日志**：按裁定 §124 只入库 2 张截图，其余留在本机路径。
- 范围外发现：`cargo fmt --all --check` 对仓内大量既有文件报格式差异（本次未改动它们）；
  `kanesumi-element/tests/tree.rs:1544` 的 `unused_variables`、`platform.rs` / `transitions.rs`
  里两处既有的 `{        let` 同行格式问题均非本卡引入，未顺手修。
