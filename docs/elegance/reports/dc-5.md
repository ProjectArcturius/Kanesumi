# dc-5 · V39 / V40 / V41 三处控件缺陷（交付）

上位：`docs/VISUAL_ISSUES.md` V39–V41；任务书 `docs/elegance/tasks/dc-5-v39-41-control-fixes.md`。
分支 `oc/dc-5`，基线 `04a9fda`。

**结论：三项均已修，各一个提交、各带回归测试。** 改前红、改后绿的实录见下；尺寸数字与
快照像素断言见 §五。三个提交：

| # | 提交 | 范围 | 文件 |
|---|---|---|---|
| V39 | `8507f63` | Expander 收起态内容子树 Collapsed | `kanesumi-controls/src/expander.rs` |
| V40 | `6d4e958` | InfoBadge Icon 态 12×8 图标槽 | `kanesumi-controls/src/info_badge.rs` |
| V41 | `49a2038` | InfoBar 操作键动作 + Gallery 状态行 | `info_bar.rs`、`lib.rs`、`pages/info_bar.rs`、`gallery.ftl`、`API_SURFACE.txt`、`examples/offscreen_infobar_action.rs` |

---

## 一、V41 · InfoBar 元素树路径的 Action 没有事件（🟠）

### 根因

`Widget::event` 的 `PointerUp` 分支只匹配关闭区，`InfoBarClick::Action` 只存在于旧
`handle_click` 路径；页面摆的「查看更新 / 重试」点了没有动作，宿主拿不到回调。

### 改法

- 新增 `InfoBarAction(pub InfoBarClick)`（与 `TitleBarAction(pub TitleBarClick)` 同型）。
- `PointerUp` 统一走 `hit`：Close → `InfoBarClosed` + 收起；Action → `InfoBarAction(Action)`；
  两支互斥，操作键不关闭横幅。`handle_click` 语义不变。
- 新增 `MetroInfoBar::action_rect`，宿主 / 测试与 `hit` 消费同一份布局结果。
- Gallery `info-bar` 页把 `InfoBarAction` 接到同页状态行，新增文案
  `info-bar-output-action = 已执行：查看更新。`。
- API 表面快照随新增两个公开项重生成。

### 改前跑红（基线 + 动作类型 / `action_rect`，仅为让测试编译）

```
test info_bar::tree_tests::action_click_emits_action_without_closing ... FAILED
assertion `left == right` failed
  left: []
 right: [(WidgetId { index: 2, generation: 0 }, InfoBarAction(Action))]
```

### 改后跑绿

```
cargo test -p kanesumi-controls --lib info_bar
test result: ok. 20 passed; 0 failed; 0 ignored
cargo test -p kanesumi-gallery --lib pages::info_bar
test result: ok. 2 passed; 0 failed; 0 ignored
```

新增测试：`action_click_emits_action_without_closing`（发动作、不关闭）、
`close_click_emits_only_closed`（关闭只发关闭）、
`action_click_reports_and_close_still_closes`（Gallery：状态行变「已执行：查看更新。」且横幅
仍开；再点 × → 横幅收起、状态行变「已关闭提示条。」）。

### 交互轨迹（Gallery 页测试）

1. 初始：状态行 `visible=false`（`ExampleBuilder::output` 的约定），基本横幅 open。
2. `PointerMoved` 到操作键中心 → `action_hovered=true`，仅按钮 hover 底重画。
3. `PointerPressed` + `PointerReleased` → `InfoBarAction(InfoBarClick::Action)` →
   `on_action` 调 `set_output`，Label 文本写为「已执行：查看更新。」；横幅 `open` 仍为 true。
4. 点 × → `InfoBarClosed` → `open=false`，量测高 0；状态行写「已关闭提示条。」。

---

## 二、V39 · Expander 收起态内容子树排进零高槽（🟡）

### 根因

`arrange` 在收起稳态把直接子节点排进 `Rect::new(..., 0.0)`；直接子节点被夹到零高，
但它自身的 padding / spacing 仍生效：内容 `Border` padding 16 把孙节点排到 y+16，
`assert_contained()` 报「Label ⊄ Border」，框架 debug 几何断言也每帧记错误日志。

### 改法

零高槽只能约束直接子节点，无法约束后代。框架没有「折叠子树」的布局标志，但
`LayoutProps::visible = false` 正是 XAML `Collapsed`：不量测、不绘制、不命中、不可聚焦。
`MetroExpander` 实现 `wants_realize()` + `realize`，在收起稳态把**自己藏过的**直接子节点
设为不可见，展开 / 动画期恢复；动画期保持可见，让 `content_clip` 可见窗照常出画。
藏过的 id 记在 `content_hidden`，应用自己隐藏的子节点不在列，不会被误开。

### 改前跑红

```
test expander::tree_tests::collapsed_padded_content_is_collapsed_and_expands_identically ... FAILED
矩形越出父矩形：
label Rect { origin: (16, 64), size: 368×0 } ⊄ border Rect { origin: (0, 48), size: 400×0 }
```

### 改后跑绿

```
cargo test -p kanesumi-controls --lib expander
test result: ok. 27 passed; 0 failed; 0 ignored
```

### 尺寸数字（400×300 夹具，DejaVu Sans）

| 状态 | Expander | 内容 Border | Label |
|---|---|---|---|
| 收起 | 400×48 @ (0,0) | 0×0 @ (0,0)，不可见 | 0×0 @ (0,0)，不可见 |
| 展开 | 400×102 @ (0,0) | 400×54 @ (0,48) | 368×22 @ (16,64) |

展开→收起→再展开后 Expander 仍 400×102、Border 仍 400×54；测试逐步 `assert_contained()`。

---

## 三、V40 · InfoBadge Icon 态尺寸不合 §14（🟡）

### 根因

`measure()` 对 Icon 态也按 11 px 文本行高算：14 + Padding 4+4 = **19×22**，超过
`InfoBadgeMaxHeight` 16，比数值徽标高 6 px，行内基线因此下跳；`render` 也按 11 px 文字
画字形，不是图标尺寸。

### 改法

- Icon 态（Value<0 且 `icon` 是单个**非字母数字**字符，如 ★ / ✓ / !）按上游
  `InfoBadgeIconWidth` / `Height` 的 Default 档取 **12×8 图标槽**，Padding `4,4,4,4`，
  总高恰为 **16**（= MaxHeight）；字形按 **8 px** 画在槽心。
- 数值态不变：11 px 行高 14 + 下 Padding 2 = **16**，宽 = 字宽 + 8。
- 多字符 / 字母数字 `icon` 仍是 11 px 文本标（Gallery 卡片 `New / Updated / Preview`，
  以及可能被译成一个字的状态文字），尺寸不变。

### 尺寸数字（DejaVu Sans 实测）

| 形态 | 改前 | 改后 | §14 |
|---|---|---|---|
| 数值 `8` | 15.0×16 | **15.0×16** | 11 px + `4,0,4,2` |
| 数值 `120`（99+） | 31.2×16 | **31.2×16** | 同上 |
| 图标 `★` | 19×22 | **20×16** | 12×8 槽 + `4,4,4,4`，高 ≤16 |
| 图标 `New`（文本标） | 32.0×22 | **32.0×22** | 既有文本用法，不变 |
| 圆点 | 4×4 | **4×4** | 最小 4×4 |

### 改前跑红

```
test info_badge::tests::icon_glyph_measures_icon_slot_not_text_line ... FAILED
assertion `left == right` failed: 12×8 槽 + 上下 4 = 16 = MaxHeight
  left: 22.0
 right: 16.0
test info_badge::tests::icon_glyph_draws_at_icon_size_inside_slot ... FAILED
  left: 11.0
 right: 8.0
```

### 改后跑绿

```
cargo test -p kanesumi-controls --lib info_badge
test result: ok. 14 passed; 0 failed; 0 ignored
```

新增测试：Icon 态 20×16、数值态原公式、多字符 / 单字母数字走文本标、8 px 绘制框、
Icon 与数值并排同高 16 且中心 y 相同（基线不跳）。

> **12×8 / 9×9 的取舍**：上游 `InfoBadge_themeresources.xaml` 的 `InfoBadgeIconWidth` 恒
> **12**，`InfoBadgeIconHeight` Default **8** / Light 与 HighContrast **9**（即 12×8 / 12×9；
> 一手源：microsoft-ui-xaml v2.8.7 `dev/InfoBadge/InfoBadge_themeresources.xaml:19-20,34-35,49-50`，
> 本机 reference 快照）。任务书与 §14 写的「9×9」与一手源不符。
> `measure(&engine)` 没有主题参数，按主题改高会让量测随主题漂移；且 9 + 8 = 17 会被
> MaxHeight 夹到 16（可绘制高反而只剩 8）。故统一取 **12×8** 档、总高 16；9 px 档未做
> 主题选择，属实现取舍，见 §六-2。

---

## 四、验收命令与结果

均按任务书原样执行（从仓根，`CARGO_TARGET_DIR=~/kt/targets/dc-5`）。

### 4.1 `cargo test -p kanesumi-controls`

```
test result: ok. 1183 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out
（另有 dock_api_compat 3、dock_control 27、form_grammar 9、idioms_enforce 7、
  label_wrap_discipline 2、list_row_model 8、osd 11、panel_row 12、single_line_height 1、
  size_discipline 2、spellcheck_visual 1、table_row 11、text_optical_center 1、
  textbox_vcenter 1、tile_wall_control 14、token_discipline 2、deprecated_names 等全部 ok；
  doctest 2 passed / 4 ignored）
```

### 4.2 `cargo test -p kanesumi-gallery`

```
121 passed（lib）+ 18（behavior_controls）+ 17（behavior_input）+ 1（nav_hierarchy_snapshot）
failed 0；doctest 0
```

其中 `pages::info_bar::tests::action_click_reports_and_close_still_closes ... ok`。

### 4.3 `cargo clippy --workspace --all-targets`

```
Finished `dev` profile ...（exit 0）
warning 行数：163（与任务书上限一致，未新增）
```

改前后逐文件核对：`expander.rs` / `info_badge.rs` / `info_bar.rs` 的告警均为既有的
`find_engine` 嵌套 if 与测试变量，新增代码零告警；新 example 零告警（快照夹具的旧 `App`
frame 入口用 `#[allow(deprecated)]` 局部豁免，与 `offscreen_pages` 同路径）。

### 4.4 快照命令

```
KANESUMI_SNAPSHOT_DIR=/home/rain/.local/state/kanesumi/dc-5 KANESUMI_SNAPSHOT_SCALES=2 \
KANESUMI_SNAPSHOT_THEMES=light,dark KANESUMI_SNAPSHOT_SIZE=960x630 \
KANESUMI_SNAPSHOT_PAGES=expander,info-badge,info-bar \
cargo run -p kanesumi-gallery --example offscreen_pages
```

输出 6 张：`expander-{light,dark}-2x.png`、`info-badge-{light,dark}-2x.png`、
`info-bar-{light,dark}-2x.png`，均 **1920×1260**（960×630 @2×）。

交互态另跑：

```
KANESUMI_SNAPSHOT_DIR=/home/rain/.local/state/kanesumi/dc-5 KANESUMI_SNAPSHOT_SCALES=2 \
KANESUMI_SNAPSHOT_THEMES=light,dark KANESUMI_SNAPSHOT_SIZE=960x630 \
cargo run -p kanesumi-gallery --example offscreen_infobar_action
```

输出 `info-bar-action-{light,dark}-2x.png`（1920×1260）。

### 4.5 API 表面门（仓规，非任务书验收）

```
cargo test -p kanesumi-element --test api_surface
test result: ok. 1 passed; 0 failed; 0 ignored
```

`docs/API_SURFACE.txt` 只新增 `pub fn action_rect(&self, engine, rect)`、
`pub struct InfoBarAction(pub InfoBarClick)` 与 `pub use info_bar::{InfoBarAction, …}` 三行。

---

## 五、快照与像素断言

目录：`/home/rain/.local/state/kanesumi/dc-5/`。**没有读图**（守则 12 / 14），以下均为
PIL 像素统计；只能人眼判断的项见 §六。

| 文件 | 尺寸 | 内容列墨迹（x≥200） |
|---|---|---|
| `expander-light-2x.png` | 1920×1260 | 16 326 |
| `expander-dark-2x.png` | 1920×1260 | 19 155 |
| `info-badge-light-2x.png` | 1920×1260 | 16 236 |
| `info-badge-dark-2x.png` | 1920×1260 | 18 722 |
| `info-bar-light-2x.png` | 1920×1260 | 21 373 |
| `info-bar-dark-2x.png` | 1920×1260 | 26 008 |
| `info-bar-action-light-2x.png` | 1920×1260 | 19 861 |
| `info-bar-action-dark-2x.png` | 1920×1260 | 22 524 |

墨迹判据：亮色主题数内容列 `L<96`，暗色数 `L>160`；八张都远非空白页。

### 与改前基线（dg-5c 同尺寸同页）逐像素比对

只比内容列 `x≥200`（dg-6 改了侧栏，`x<96` 的差异与本批无关）：

| 页 | 亮色 | 暗色 | 结论 |
|---|---|---|---|
| `expander` | 0 px 差 | 0 px 差 | **像素完全不变**（收起内容本来就被裁掉，Collapsed 不改可见像素） |
| `info-bar` | 0 px 差 | 0 px 差 | **像素完全不变**（补动作不改造型） |
| `info-badge` | 370 px 差，bbox (224,1041)-(264,1080) | 375 px 差，同 bbox | 差异只在图标徽标一处：40×39 @2× ≈ 逻辑 20×19.5，正是 `★` 徽标从 19×22 变 20×16 |

展开态像素不变由 `expander` 的 0 px 差直接给出；数值态 / 文本标尺寸不变由 §三 的公式与
`info-badge` 只在一枚图标徽标处出现差异佐证。

### 交互态图与初始帧的差异

`info-bar-action-*` vs `info-bar-*`：bbox **(256,544)-(1918,1255)**，亮 384 716 px / 暗 383 668 px。
状态行初值 `visible=false`，点击后 `set_output` 显形（已验证：Gallery 测试断言 Label 文本）；
其下方内容随卡片高度增加下推（**结构推断**，未逐节点量测位移）；960×630 首屏底部有内容
被推出视口，所以**净墨迹反而少了**（亮 21 373→19 861、暗 26 008→22 524，实测）。这是
「操作键 → 同页可见结果」的预期回流，不是页面缺块；但观感需人眼确认。

另做一次**只 `PointerMoved` 不点击**的临时对照（未入库）：diff 只在
(1165,544)-(1277,585) 的 3 944 px，即操作键 hover 底；说明大范围差异来自点击后的状态行
显形与回流，不是渲染路径漂移。

---

## 六、还没做的 / 没验证的

1. **没读图**。八张图只做了尺寸 / 墨迹 / 差异区域断言；徽标观感、状态行位置、字距、
   卡片留白这类只能人眼判断，**需要你看图**。
2. **§14 的 9 px 档（任务书写 9×9，一手源为 12×9）没做主题选择**。`measure(&engine)` 无
   主题参数；统一 12×8、总高 16 是有意取舍（理由见 §三）。若要求 Light 下图标高 9，需要改
   量测接口或接受 17→16 的夹取，得由你拍板。
3. **交互态图没有裁切**。整页 960×630 首屏 + 状态行回流；没有单独裁出状态行区域。
4. **只验了离屏 CPU 光栅器**（`offscreen_pages` / `offscreen_infobar_action`）；
   Plasma / Wayland 实机、GPU 路径未跑（任务书只要求离屏）。
5. **V39 的 `visible` 投影有一个边界**：收起期间应用若把某个已被本控件藏起来的子节点
   改成 `visible=false`，展开时本控件会把它恢复成可见（只记「藏过的 id」，不记应用后续
   改写）。正常页面不会在收起态改内容可见性，未加测试。
6. **Windows 未跑**。DejaVu 下的尺寸数字与 Linux 测试；Segoe UI / 雅黑下的字宽会不同，
   但 12×8 图标槽、16 总高、20 宽是常量，不受字体影响。
7. **没有动 V42 / V43**（任务书禁止）。
8. `InfoBadge` 的单字符图标判据是「非字母数字」：`icon("i")` 会走文本标而不是图标。
   这是为保住「可能被译成一个字」的状态标；若将来要字母图标，需显式 API。

## 七、范围外发现

1. `assets/kanesumi-assets` 子模块在本工作树未初始化，`cargo clippy` 先在
   `tokens_match_assets` 上编译失败；已用 `git submodule update --init` 检出到
   `b05370d`（无网络、无代码改动、无提交）。
2. dg-6 已改侧栏（`x<96`），所以与 dg-5c 基线的整图差异包含侧栏；本报告所有比对都裁到
   内容列 `x≥200`。
3. 仓内既有 clippy 163 条告警未处理（任务书只要求不高于 163）；新 example 的旧 `App`
   frame 入口与 `context_menu_snapshot` 同类，用局部 `#[allow(deprecated)]` 豁免。
4. 为出「交互后状态」图新增 `kanesumi-gallery/examples/offscreen_infobar_action.rs`；
   它不在任务书验收命令里，但使这张图可复现（不是一次性脚本）。
5. `InfoBarAction` 载荷是 `InfoBarClick::Action`（当前只有一枚操作键，没有索引）；任务书
   写「按钮索引 / 动作标识」，这里取「动作标识」。将来多操作键时再扩载荷。
6. `docs/VISUAL_ISSUES.md` 的 V39–V41 行仍写「dg-5c 新发现（未修，登记备查）」；本报告与
   三个提交是修复记录，状态列留给调度者合入时统一改 ✅（不在本批范围内改审计清单）。

## 八、需要你做的 / 下一步

- 审阅三个提交 `8507f63`（V39）、`6d4e958`（V40）、`49a2038`（V41），决定是否接受
  §六-2 的 12×8 取舍；若要求 9×9 主题档，请给量测口径（主题参数或夹取策略）。
- 人眼看八张快照，尤其是 `info-badge-*-2x.png` 的 `★` 徽标与 `info-bar-action-*-2x.png`
  的状态行位置。
- 确认后由调度者推送；工人不推送。
