# tb-2 · Ether 服务端装饰下的内容延伸（`ether_titlebar_v1`）

上位：Ether `docs/DECISIONS_2026-12-06.md` §3（用户选 b：Ether 走合成器协议，其他桌面不延伸）。
前置：tb-1 合入（`TitleBarInsets` / `title_bar()` 接口）。跨两个仓：Ether 合成器 + Kanesumi harness。**状态：待派**
（需要 Ether 侧工作树与能编合成器的机器，调度者 review tb-1 后再派）。

## 为什么不复用客户端装饰

在 Ether 上 SSD 是系统外观（裁定 §258「不可换窗口外观」）；三个标题按钮应仍由合成器画，与其他窗口一致。
应用只需要「内容顶到上沿」，拖动与最大化本来就有标准请求可用。

## 协议草案（先定稿再实现：spec 先行）

真源 `Ether/compositor/protocol/ether-titlebar-v1.xml`，harness 放同名副本（同 `ether-composition-v1.xml` 的做法）。

- 全局 `ether_titlebar_manager_v1`：`get_titlebar(id: new_id<ether_titlebar_v1>, toplevel: xdg_toplevel)`；
  同一 toplevel 重复获取 = 协议错误 `already_exists`。
- `ether_titlebar_v1` 请求：
  - `set_extended(enabled: uint)`：双缓冲，随下一次 `wl_surface.commit` 生效；
  - `destroy`：撤销延伸，回到常态 SSD。
- 事件 `insets(left: int, right: int, height: int)`：合成器标题按钮占用的区域（表面局部逻辑坐标）。
  绑定后、外观或最大化 / 全屏状态变化时重发；全屏时 `right = 0`。
- 拖动 / 双击最大化 / 右键窗口菜单：客户端在自己判定的空白处调 `xdg_toplevel.move / set_maximized / show_window_menu`，
  协议不另设拖动区。

## 合成器侧（Ether `compositor/src/wm/ssd.rs` 等）

- 延伸时：窗口几何上沿 = 表面上沿；不画标题栏底与标题文字；三个按钮照原样画在表面右上角之上（悬停 / 按下 / 未激活规则不变）；
  按钮区内的指针事件归合成器，其余全给客户端。
- 不延伸 / 未绑定：行为一字不变。

## harness 侧（Kanesumi）

- 有 `ether_titlebar_manager_v1` 且应用 `with_extends_content_into_titlebar()` → 绑定并 `set_extended(1)`；
  `insets` → `TreeApp::on_title_bar_insets(TitleBarInsets { extended: true, .. })`。
- `title_bar()` 元素内空白处按下 → `xdg_toplevel.move`；双击 → 切换最大化；右键 → `show_window_menu`（命中规则同 tb-1）。
- 没有该全局（KWin 等）：`extended = false`，内容照常在合成器标题栏下方（裁定 §3-3，不改用客户端装饰）。

## 验收（调度者 2026-12-06 补全命令）

工作树：Ether 仓 `~/kt/tb-2`（分支 `oc/tb-2`），子模块 `shared/kanesumi` 单独开 `oc/tb-2` 分支并在那里提交；
Ether 仓只提交指针与合成器侧改动。协议 XML 先写、再写实现。

合成器（在 Ether 仓根原样执行，逐条 exit 0）：

```bash
export CARGO_TARGET_DIR=~/kt/targets/tb-2-ether CARGO_INCREMENTAL=0
cargo test -p ether --lib
```

harness（在 `shared/kanesumi` 原样执行，逐条 exit 0）：

```bash
export CARGO_TARGET_DIR=~/kt/targets/tb-2-kanesumi CARGO_INCREMENTAL=0
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo test -p kanesumi-element --test api_surface
cargo clippy -p kanesumi-harness --all-targets
```

- 合成器：协议单测（重复获取报错、双缓冲生效、insets 随最大化重发）；Ether 真会话截图：延伸窗口顶边无标题栏底、三按钮在右上角，
  拖动空白处窗口移动、点返回键生效。
- harness：有 / 无全局两种情况的单测；KWin 真会话截图证明照常不延伸。
- 真会话截图做不到的写清卡在哪，不写「通过」；`api_surface` 快照变了就重生成并逐行核对。
