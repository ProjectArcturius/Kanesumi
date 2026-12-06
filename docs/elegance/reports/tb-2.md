# tb-2 · Ether 服务端装饰下的内容延伸（交付）

上位：Ether `docs/DECISIONS_2026-12-06.md` §3（用户选 b：Ether 走合成器协议，其他桌面不延伸）。
前置 tb-1（`TitleBarInsets` / `title_bar()`）已合入。两仓改动：

- Ether `oc/tb-2`：协议真源 + 合成器实现（另有一个验收门前置提交，见 §五）。
- Kanesumi `shared/kanesumi` `oc/tb-2`：协议副本 + harness 客户端。

## 一、协议

真源 `Ether/compositor/protocol/ether-titlebar-v1.xml`；harness 同名副本
`kanesumi-harness/protocol/ether-titlebar-v1.xml`（md5 均为 `e3e3efcbbca751f9c187ee65ba10c3a4`）。

| 对象 | 成员 | 语义 |
|---|---|---|
| `ether_titlebar_manager_v1` | `get_titlebar(id, toplevel)` | 每个 xdg_toplevel 至多一个对象；重复获取 = `already_exists`（error 0）。destroy 后允许重建。 |
| | `destroy` | 销毁 manager。 |
| `ether_titlebar_v1` | `set_extended(enabled: uint)` | 双缓冲，随下一次 wl_surface.commit 生效；同一周期后到者覆盖。 |
| | `destroy` | 立即撤销延伸（含未 commit 的 set_extended），回到常态 SSD；窗口尺寸 / 位置不变。 |
| | `insets(left, right, height)` | 表面局部逻辑坐标的按钮区：right = 三按钮总宽（≤ 表面宽），height = 标题栏高，left 预留为 0。 |

事件时机：get_titlebar 后立即发一次；set_extended 生效后；最大化 / 还原 / 全屏 / 退全屏；
窗口宽度变化导致 right 夹紧值变化时（每次 commit 去重后发）。Ether 的最大化是融合态、没有
标题按钮，因此最大化 `right = 0`（草案只写了全屏；这是按现有 SSD 语义补齐的）。全屏同样 0。

拖动 / 双击最大化 / 右键窗口菜单不另设协议：客户端在自己判定的空白处调
`xdg_toplevel.move / set_maximized / show_window_menu`。

## 二、合成器实现

- `ManagedWindow.extended`（缺省 false）记录已生效状态；未绑定 / 未调 set_extended 时所有
  路径与旧行为一字不差。`has_ssd_titlebar` 不变（最大化 / 全屏仍无装饰）。
- 几何：`ssd::chrome_geometry(..., extended)` 是命中与渲染共用的唯一入口。延伸态把
  `MetroSsdChrome::geometry` 的 origin 下移一个标题栏高，使标题栏矩形落进表面顶部；
  外框改回表面矩形。三按钮仍在右上角、44×28，关闭最右。
- 绘制：不画标题栏底、不画图标 / 应用名 / 分隔线 / 标题；按钮常态底 transparent（内容透上来），
  悬停 / 按下 / 关闭红底与未激活 alpha 规则不变；外框与激活定位线照常按表面外框画。
- 命中：三按钮 > 8 pt 缩放边 > 表面内容；延伸态不再有表面外的 `Titlebar` 区域。
  合成器按钮区内的指针事件不转发给客户端。
- 状态：最大化 / 全屏 / 还原 / 装饰模式切换时重发 insets；关闭快照不再向上含标题栏；
  拖动下限、半屏吸附、从最大化拖出还原都按「窗口上沿 = 表面上沿」处理。

## 三、harness 实现

- Shell 启动时可选绑定 `ether_titlebar_manager_v1`；只有「合成器有全局 + 应用
  `with_extends_content_into_titlebar()`」才为 toplevel 建对象（`platform/titlebar.rs`）。
- `sync_chrome` 判定为服务端装饰后发 `set_extended(1)` 并 commit；判定为 CSD（显式
  `KANESUMI_CSD=client` 或合成器要求客户端装饰）时发 `set_extended(0)`，由 tb-1 自绘路径接管，
  两种延伸不叠加。
- `insets` → `TitleBarInsets { extended: true, .. }`；`extended` 只在真的发过 set_extended(1)
  后为 true —— 绑定后合成器先发的那次按钮区（此时内容还没延伸）必须报 false，否则应用会在
  合成器标题栏下面再排一条自绘标题栏。值变了才经 `on_title_bar_insets` 回调应用。
- 指针：`title_bar()` 矩形内、且元素树判定为空白 → 左键 `move` / 双击切换最大化 / 右键
  `show_window_menu`；命中交互子元素（返回键等）原样交给应用。未声明 `title_bar()` 时退回
  顶部条整幅可拖（与 tb-1 同规则）。合成器三按钮由合成器消费，客户端收不到。
- 没有该全局（KWin / GNOME 等）：`extended = false`，内容照常从合成器标题栏下方开始，
  不改用客户端装饰（裁定 §3-3）。

## 四、验证

在 `~/kt/tb-2` 与 `~/kt/tb-2/shared/kanesumi` 原样执行：

| 命令 | 结果 |
|---|---|
| `CARGO_TARGET_DIR=/home/rain/kt/targets/tb-2-ether cargo test -p ether --lib` | 603 passed；0 failed |
| `CARGO_TARGET_DIR=/home/rain/kt/targets/tb-2-kanesumi cargo test -p kanesumi-harness --lib -- --test-threads=1` | 329 passed；1 ignored；0 failed |
| `CARGO_TARGET_DIR=/home/rain/kt/targets/tb-2-kanesumi cargo test -p kanesumi-element --test api_surface` | 1 passed（快照未变，未重生成） |
| `CARGO_TARGET_DIR=/home/rain/kt/targets/tb-2-kanesumi cargo clippy -p kanesumi-harness --all-targets` | exit 0；新增文件无告警（既有告警未清理） |

协议级测试（真 Display + 真客户端，`compositor/src/titlebar_test.rs`）：重复 get_titlebar 报
`already_exists`（code 0）；set_extended 在 commit 前不生效、commit 后生效、destroy 立即撤销；
insets 初始 132×28，最大化后重发为 0×28。另有延伸几何（按钮贴表面右上角、外框 = 表面矩形）与
「延伸态常态底 alpha = 0」单测。

Ether 无头会话（`ETHER_BACKEND=headless`，最终二进制，默认装饰策略 Auto）：

- 示例 `kanesumi-harness/examples/titlebar_extend.rs`；`[windows] #0 … csd=false`。
- 延伸窗口顶边就是内容顶边（侧栏从窗口上沿开始），三按钮在右上角，按钮后无标题栏色带
  （像素采样 `(940,90)/(1000,90)/(1050,90)` 与内容同为 `(0,0,0)`）。
- 返回键：点击后文案 `返回键：0 次` → `返回键：1 次`。
- 拖动空白处：`[xdg] move_request：窗口 #0 开始拖动`，loc `(100,80)` → `(200,142)`。
- 双击空白处：`[xdg] maximize_request：窗口 #0 最大化（工作区 1280×724）`，state=`Maximized`。

入库截图（3 张，其余产物在 `.oc/out/tb-2/`，不进 git）：

| 文件 | 内容 |
|---|---|
| `docs/elegance/reports/tb-2/ether-extended.png` | Ether 延伸态：内容顶到上沿、三按钮在右上角、无标题栏底 |
| `docs/elegance/reports/tb-2/ether-drag.png` | 同一窗口拖动后（`(200,142)`），返回键计数为 1 |
| `docs/elegance/reports/tb-2/kwin-ssd.png` | KWin 真会话：KWin 自己画标题栏（含窗口按钮），应用内容在标题栏下方，未延伸 |

KWin 日志同时自证：`窗口装饰模式：Server（策略 Auto，沿用服务端装饰）`。

## 五、未完成 / 限制

- **未跑真 DRM Ether 会话**：本机有活动 KDE 会话，验收用无头后端（同一条 GLES 渲染路径）
  避免抢占 DRM master；真机会话截图仍需在部署机补一次。KWin 截图是真会话。
- **右键窗口菜单未做视觉验收**：代码走 `xdg_toplevel.show_window_menu`，合成器的菜单外观
  未截图。
- **未激活窗口的三按钮**未做视觉验收；alpha 仍走既有 `WIN_INACTIVE_ALPHA` 规则。
- **窗口锚定**：延伸切换只改装饰几何，不主动移动窗口；顶边从「标题栏顶」变成「表面顶」。
  无头实测有一次 80→72 的 8 px 落定（原因未查），不影响拖动/按钮验收。
- `insets.left` 目前恒 0（预留给未来左侧系统覆盖区）；最大化 `right = 0` 是按 Ether 融合态
  补的草案外语义。
- 协议额外加了 `invalid_toplevel`（error 1）：传给 get_titlebar 的对象不是已知 xdg_toplevel
  时报错；草案只定义了 `already_exists`。
- **验收门前置**：main 的 `ether` 包只有 bin，`cargo test -p ether --lib` 原本报
  `no library targets found`。本次先 cherry-pick 了 `635d7b57`（纯结构：模块树与 run() 搬进
  `compositor/src/lib.rs`，main.rs 只剩一次调用），否则任务书的三条验收命令第一条无法执行。
- Kanesumi 的 `oc/tb-2` 基于 worktree 检出的 `ed85c13`（含 dg-4 / dg-5a 等主线工作），
  Ether 指针提交会一并带入这些提交，不是只含 tb-2。

## 六、改动文件

Ether：

- `compositor/protocol/ether-titlebar-v1.xml`（新）
- `compositor/src/titlebar.rs`、`compositor/src/titlebar_test.rs`（新）
- `compositor/src/lib.rs`、`state/mod.rs`、`state/compositor.rs`
- `compositor/src/wm/mod.rs`、`wm/ssd.rs`、`wm/ssd_bridge.rs`、`wm/shell/hit_test.rs`、`wm/shell/drag.rs`
- `compositor/src/shell/window_motion.rs`、`compositor/src/xwayland/xwm.rs`

Kanesumi：

- `kanesumi-harness/protocol/ether-titlebar-v1.xml`（新）
- `kanesumi-harness/src/platform/titlebar.rs`（新）
- `kanesumi-harness/src/platform.rs`、`kanesumi-harness/src/platform/csd.rs`
