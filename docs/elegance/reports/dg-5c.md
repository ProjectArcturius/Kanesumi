# dg-5c · 对话框与状态八页（交付）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §1.2、§三 D9/D10；任务书
`docs/elegance/tasks/dg-5-coverage-pages.md`。分支 `oc/dg-5c`（基线 `1ce8788`，dg-5b 合入后）。

**结论：八页完成**（`teaching-tip` / `info-bar` / `info-badge` / `tooltip` / `menu-flyout` /
`menu-bar` / `command-bar-flyout` / `expander`）。每页都有基本用法、可调选项（改后控件状态确实变）、
§ 列出的主要变体与源码标记；补了 `tooltip` 目录项（原先没有），`command-bar-flyout` 从
`migrated::command_bar` 换成新页。发现 5 条控件问题（V39–V43），未改控件。

## 一、逐页四态

| 页（SPEC） | 基本用法 | 可调选项（立即生效） | 主要变体 | 测试 | 截图 |
|---|---|---|---|---|---|
| `teaching-tip`（§26） | 「打开教学提示」→ 标题 / 副标题 / 正文 / 操作键气泡 | 「可关闭（× 键）」「显示操作按钮」→ 改触发键里的气泡定义，下一次打开生效 | 无关闭键（轻触关闭）、长正文（320 换行） | 2 条 | ✅ 亮/暗 |
| `info-bar`（§12） | 提示横幅 + 操作键 + × | 严重级别单选（4 档）、「可关闭」→ 改 `severity` / `closable`，高度与图标随之变 | 四种严重级别、窄容器纵排（260 宽 → 108 高） | 1 条 | ✅ 亮/暗 |
| `info-badge`（§14） | 收件箱数字徽标 `8` | 「数值 120（99+）」「圆点形态」→ `value` 8↔120↔-1，宽度 14→26，圆点 4×4 | 圆点 / 图标、四种语义色（注意 / 成功 / 警告 / 错误） | 1 条 | ✅ 亮/暗 |
| `tooltip`（§48） | 三颗工具按钮，悬停 500 ms 出气泡 | 「第三颗按钮用长文本提示」→ `set_tooltip` 改写，气泡 320 封顶换行 | 键盘焦点触发、气泡本体（320×60 实物） | 2 条 | ✅ 亮/暗 |
| `menu-flyout`（§8 / §39） | 「更多操作」菜单（快捷键 + 分隔线） | 「禁用『删除』项」→ 菜单项变灰，点击无动作且菜单不关 | 子菜单 + 单选 / 勾选、禁用项 | 2 条 | ✅ 亮/暗 |
| `menu-bar`（MenuBar 节 / §8） | 文件 / 编辑 / 查看三标题 | 「禁用『新建』项」→ `items[0].items[0].enabled` 翻转，点它不关菜单 | 子菜单 + 勾选项、禁用项 | 2 条 | ✅ 亮/暗 |
| `command-bar-flyout`（§40） | 「显示命令条」→ 文本四命令（复制 / 剪切 / 粘贴 / 全选） | 「改用格式命令（3 个）」→ 下一次打开面板 162→122 宽 | 选区上方居中、自定义命令（B / I / U） | 2 条 | ✅ 亮/暗 |
| `expander`（§13） | 「高级设置」折叠组（3 行内容） | 「默认展开」→ `set_expanded` + 高度 48↔132；「向上展开」→ Header 移到底部 | 向上展开、多个扩展器 | 2 条 | ✅ 亮/暗 |

截图 16 张（`<页>-<light|dark>-2x.png`）见 §七。

## 二、每页示例清单与 SPEC 章节

页源文件顶部都写了 `参 CONTROL_SPEC §<n>`；每个示例用 `// [example:<id>]` 包住，
「源代码」块由 `source::snippet` + `include_str!` 截取 —— 展示的代码就是页面跑的代码。

### teaching-tip（§26）

1. `teaching-tip-basic` —— 标题「欢迎使用 Kanesumi」、副标题「元素树 Gallery」、正文一句、
   操作键「查看新功能」+ ×；选项「可关闭（× 键）」「显示操作按钮」；输出「已关闭教学提示。」/
   「已执行：查看新功能」。
2. `teaching-tip-light-dismiss` —— `closable = false`：没有 ×，点外部关闭（light dismiss）。
3. `teaching-tip-long` —— 长正文：按 320 宽换行，面板高夹在 40..520。

> 打开方式：`MetroTeachingTip::show(ctx, target)` 需要 `EventCtx`，页动作拿不到；本页带一个
> `TipLauncher` Widget（外观复用 `MetroButton`）在点击 / Enter / Space 时调 `show`。见 V42。

### info-bar（§12）

1. `info-bar-basic` —— 提示级横幅「有新版本可用」+ 消息 + 操作键「查看更新」+ ×；
   选项「严重级别」四档单选、「可关闭」；输出「已关闭提示条。」。
2. `info-bar-severities` —— 提示 / 成功 / 警告 / 错误四条并列（不带 ×）。
3. `info-bar-narrow` —— 宽 260 的错误横幅：Title / Message / Action 纵排，高 108。

### info-badge（§14）

1. `info-badge-basic` —— 「收件箱」+ 数字徽标 8；选项「数值 120（99+）」「圆点形态」。
2. `info-badge-dot` —— 圆点（4×4）与图标态（★，Attention 底）。
3. `info-badge-kinds` —— 四种语义底色：注意 3 / 已完成 12 / 存储将满 1 / 连接失败 120。

### tooltip（§48）

1. `tooltip-basic` —— 全屏 / 固定到窗口 / 关闭标签页三颗按钮，各挂一条提示；
   选项「第三颗按钮用长文本提示」；悬停 500 ms 出气泡、移开消失。
2. `tooltip-body` —— 气泡本体 `MetroToolTip` 定宽 320（长文本换行）实物。
3. `tooltip-keyboard` —— Tab 聚焦按钮停留 500 ms 也出现（键盘触发）。

### menu-flyout（§8「MenuFlyout」/ §39）

1. `menu-flyout-basic` —— 「更多操作」：重命名（F2）/ 复制链接（Ctrl+C）/ 移动到…（分隔线）/
   删除（Del）；选项「禁用『删除』项」；输出「已选择：<项>」。
2. `menu-flyout-submenu` —— 「排序方式」子菜单（按名称 / 修改时间 / 大小，单选组，首项勾选）
   + 「显示隐藏文件」（勾选，Ctrl+H）+ 刷新（F5）。
3. `menu-flyout-disabled` —— 无选区时剪切 / 粘贴灰显，点击不关菜单、不发动作。

### menu-bar（CONTROL_SPEC「MenuBar 标题宽度与自然量测」/ §8）

1. `menu-bar-basic` —— 文件 / 编辑 / 查看三标题；文件菜单含快捷键与分隔线；
   选项「禁用『新建』项」；输出「已选择：<项>」。
2. `menu-bar-submenu` —— 查看（主题子菜单三选一 + 显示状态栏勾选）+ 帮助。
3. `menu-bar-disabled` —— 撤销 / 重做灰显（无历史）。

### command-bar-flyout（§40）

1. `command-bar-flyout-basic` —— 「显示命令条」→ TextCommandBarFlyout 四命令（C / X / V / A）；
   选项「改用格式命令（3 个）」；输出「已执行：<命令>」。
2. `command-bar-flyout-selection` —— 选中只读文字 → 命令条贴在选区上方居中（§40 默认位置）；
   选区清空即关闭。
3. `command-bar-flyout-custom` —— 自定义命令 B / I / U（`CommandButton::new` +
   `CommandBarAction::Custom(索引)`），点击写各自输出行。

### expander（§13）

1. `expander-basic` —— 「高级设置」三行内容；选项「默认展开」「向上展开」；
   点标题 / Enter / Space 切换并写输出「已展开 / 已收起：高级设置」。
2. `expander-up` —— Up 模式：Header 在底部、内容向上展开，边框 1,1,1,0。
3. `expander-multiple` —— 外观（展开）+ 网络（收起）两个扩展器并列。

## 三、目录表与 status

- 八项的 `page` 字段都填了（`catalog.rs`），`page_fn` 同步加了分支 —— `page` 是目录表契约，
  `page_fn` 是 `frame.rs` 的实际取页入口，只填一处会出现「表里有页、打开是占位」的漂移。
- **新增目录项 `tooltip`**（任务书 b 批补充口径：缺项同法处理并在这里列明）：原先 `catalog.rs`
  没有工具提示项，页面无处可挂。现加在「对话框和浮出控件」teaching-tip 之后
  （`DialogsFlyouts`，`Symbol::Comment`），`status = New`。
  依据 `git log`：

  ```
  1b4f1b2 2026-10-02 feat(element): 工具提示改为框架行为（Tree::set_tooltip）
  ```

  它是 c 批八件里最新的一件（其余为 2026-08-11/12 与 09-30），且**首次进 Gallery**，故标 `New`。
- `command-bar-flyout` 原先指向 `migrated::command_bar`（选区出现后把命令条插在页内）；
  本批换成 `pages::command_bar_flyout`。旧的 `migrated::command_bar` 函数与随之无用的
  `MetroCommandBarFlyout` / `CommandInvoked` / `SelectionChanged` 导入已删，`command-bar-text` /
  `command-bar-hint` 两条只属于旧页的文案也删了。旧的两条行为测试
  （`behavior_controls.rs` 的 `command_bar_opens_only_on_selection_and_routes` /
  `command_bar_closes_when_selection_clears`）仍原样通过：新页的选区示例文本含「选中这段」，
  Ctrl+A 后弹层结果与旧页同语义。
- 其余七项 `status` 保持 `None`（不标 New）。依据：

  ```
  teaching_tip       bb03017 2026-08-12       info_bar      d39ccfe 2026-08-12
  info_badge         d39ccfe 2026-08-12       menu_flyout   43d30e4 2026-09-30
  menu_bar           86ba394 2026-08-11       command_bar   f2ef7fe 2026-08-12
  expander           d39ccfe 2026-08-12
  ```

  都在 2–4 个月前，不算「近期新增」。口径若改成「首次出现在 Gallery」，则八项都该标 New ——
  这条判据与 dg-5a 报告 §三 同一个待你定的问题。

## 四、逻辑像素（960×630@1×，整壳，元素树量测）

量测方法：临时集成测试（`support::gallery` 同款夹具，960×630、暗色、出到稳态），读元素树矩形；
量完即删，未进提交。

| 页 | 控件 / 弹层 | 矩形（逻辑 px） |
|---|---|---|
| `expander` | 基本（收起） | 572×48 @ (140, 264.2) |
| | Up 变体（展开） | 772×132 @ (140, 489.2) |
| | 多个：外观 / 网络 | 772×132 @ (140, 766.1)；772×48 @ (140, 906.1) |
| `info-bar` | 基本横幅 | 572×48 @ (140, 264.2) |
| | 四种严重级别 | 772×48 @ (140, 599.2) / (140, 655.2) / (140, 711.2) / (140, 767.2) |
| | 窄容器（纵排） | 260×108 @ (140, 1072.1) |
| `info-badge` | 数字 8 / 圆点 / 图标 | 14.1×16 @ (197, 267.2)；4×4 @ (212, 498.2)；19×22 @ (212, 519.2) |
| | 四种语义色 | 14.1×16、20.2×16、14.1×16、26.3×16 @ x=197/212、y=689/719/749/779 |
| `tooltip` | 气泡本体（定宽 320） | 320×60 @ (140, 466.5) |
| `menu-bar` | 三例菜单栏 | 572×40 @ (140, 264.2)；772×40 @ (140, 449.2)；772×40 @ (140, 659.5) |
| | 文件菜单弹层 | 143.4×162 @ (140, 304.2)（首标题下缘） |
| `menu-flyout` | 三颗触发键 | 98×32 @ (140, 264.2)；113×32 @ (140, 466.5)；121×32 @ (140, 668.9) |
| | 基本菜单弹层 | 141.9×130 @ (140, 296.2)（触发键下缘，gap 0） |
| `command-bar-flyout` | 触发键 | 113×32 @ (140, 264.2)；46×32 @ (140, 732.9) |
| | 文本命令条 | 162×42 @ (115.5, 300.2)（触发键下缘 + 4，水平居中） |
| `teaching-tip` | 触发键 / 气泡 | 106×32 @ (140, 264.2)；320×132 @ (140, 304.2)（gap 8） |
| | 关闭键 / 操作键 | 40×40 @ (420, 304.2)；156×32 @ (152, 392.2) |

页内容左缘 140 与 dg-2/dg-5a/dg-5b 一致。`h.assert_contained()` 对其余七页通过；
`expander` 页不通过（V39，收起态内容子树零高但带 padding 偏移，控件行为，页面未绕）。
`menu-bar` / `menu-flyout` / `command-bar-flyout` / `teaching-tip` 的源码块 Expander 在 x=128、宽 796
（PageBuilder 的卡片列），属 dg-2 既有几何，本批未改。

## 五、测试与验收

新增 14 条（全部在页文件的 `#[cfg(test)]` 里，用元素树驱动；`test_support::build` + `dispatch`）：

| 页 | 测试 | 断言 |
|---|---|---|
| `expander` | `expand_option_and_header_click_change_state` | 选项 → `expanded` true、高 48→>100；点标题 → 折叠回 48，输出「已收起：高级设置」 |
| | `up_option_moves_header_to_bottom` | 选项 → `direction == Up`、`header_rect` 贴底；再点恢复 Down 且 Header 回顶部 |
| `info-badge` | `options_change_value_and_shape` | 选项 → `display_text() == "99+"` 且更宽；圆点 → `is_dot()` + 4×4 |
| `info-bar` | `severity_and_closable_options_change_bar_state` | 单选第 4 项 → `severity == Error`；关可关闭 → 点 × 不关；恢复 → 点 × 关闭、高 0、输出 |
| `tooltip` | `hover_shows_tooltip_and_option_switches_to_wrapped_text` | 悬停 500 ms → 气泡文字「全屏 (F11)」；移开消失；选项 → 长文本、气泡宽 ≤ 320.5 |
| | `keyboard_focus_shows_tooltip` | `focus(btn, true)` + 500 ms → 气泡出现且文字正确 |
| `menu-flyout` | `menu_opens_and_selection_reports` | 点触发键 → 弹层是 `MenuFlyout`；点首项 → 输出「已选择：重命名」、弹层关 |
| | `disabled_delete_option_blocks_item_and_keeps_menu_open` | 选项禁用「删除」→ 点末项不发动作、菜单不关；Esc 关闭 |
| `menu-bar` | `menu_bar_opens_and_selection_reports` | 点「文件」→ 弹层；点首项 → 输出「已选择：新建」、弹层关 |
| | `disable_new_option_gates_item` | 选项 → `items[0].items[0].enabled == false`；点它无输出、菜单不关 |
| `command-bar-flyout` | `option_switches_command_set_and_click_reports` | 默认面板 162 宽；选项后 122 宽；点首键 → 输出「已执行：加粗」 |
| | `selection_opens_above_and_command_reports` | 聚焦不弹；Ctrl+A → 弹层在选区上方；点首键 → 「已执行：复制」 |
| `teaching-tip` | `tip_opens_with_content_and_close_reports` | 点触发键 → 气泡标题 / 操作键 / × 正确；点 × → 关闭、输出 |
| | `action_reports_and_options_apply_to_next_tip` | 点操作键 → 「已执行：查看新功能」；关两个选项 → 下次无 × / 无操作键；点外部关闭 |

验收命令（原样执行，均 exit 0；`CARGO_TARGET_DIR=~/kt/targets/dg-5`、`CARGO_INCREMENTAL=0`）：

```
cargo test -p kanesumi-gallery -- --test-threads=1
  87 passed（lib）+ 18 + 17 + 1（集成）+ 0 doctest；failed 0
cargo clippy --workspace --all-targets
  Finished，EXIT=0（仓内既有 warning 未新增；八个新页零告警）
KANESUMI_SNAPSHOT_DIR=/home/rain/.local/state/kanesumi/dg-5c KANESUMI_SNAPSHOT_SCALES=2 \
  KANESUMI_SNAPSHOT_THEMES=light,dark KANESUMI_SNAPSHOT_SIZE=960x630 \
  KANESUMI_SNAPSHOT_PAGES=teaching-tip,info-bar,info-badge,tooltip,menu-flyout,menu-bar,command-bar-flyout,expander \
  cargo run -p kanesumi-gallery --example offscreen_pages
  16 张 1920×1260，EXIT=0
! rg -q 'Rect::new' kanesumi-gallery/src/pages
  EXIT=0（无输出）
```

> 首次跑 `cargo clippy --workspace --all-targets` 会先在 `kanesumi-anim` 的 `tokens_match_assets`
> 上失败（`assets/kanesumi-assets` 子模块未检出）。已用本机对象
> `git submodule update --init assets/kanesumi-assets` 检出到钉住的 `b05370d`（无网络、无代码改动），
> 复跑 EXIT=0。dg-5a / dg-5b 报告也记过同一条。

## 六、控件问题（未修，已登记 `docs/VISUAL_ISSUES.md` V39–V43）

| # | 现象 | 页 | 截图 | 逻辑像素 | 怀疑的控件文件 |
|---|---|---|---|---|---|
| V39 | 收起态内容子树被排进零高槽但保留 padding / spacing 偏移：`assert_contained()` 报「矩形越出父矩形」（父 0 高、子 y+16）。§13 的 Content Padding 16 控件不提供，页面自加 Border padding 后必然触发；视觉不可见（零高槽） | `expander` | `expander-*-2x.png` | 572×48 @ (140,264.2)，子树 0 高 | `kanesumi-controls/src/expander.rs:399-413` |
| V40 | Icon 态徽标按文本行高算 19×22，§14 要求 Icon 12×8 / 9×9、MaxHeight 16；绘制也是 11 px 文字而非 8/9 px 图标 | `info-badge` | `info-badge-*-2x.png` | 19×22 @ (212,519.2) | `kanesumi-controls/src/info_badge.rs:125-145` |
| V41 | 元素树路径的 Action 按钮没有动作事件：`Widget::event` 只处理关闭键，`InfoBarClick::Action` 只在旧 `handle_click`。页面按 §12 摆的「查看更新 / 重试」点了没反应 | `info-bar` | `info-bar-*-2x.png` | 572×48 @ (140,264.2)，操作键在右端 | `kanesumi-controls/src/info_bar.rs:443-475` |
| V42 | 教学提示没有页面动作可打开的入口：`show` 要 `EventCtx`（外部不可构造），`open` 要 `TextEngine` + 屏幕矩形，`anim` 私有（直接 `open=true` 时 alpha=0）。页面只能带一个 `TipLauncher` Widget 调 `show` | `teaching-tip` | `teaching-tip-*-2x.png` | 触发键 106×32 @ (140,264.2)；气泡 320×132 @ (140,304.2) | `kanesumi-controls/src/teaching_tip.rs:472`、`:180`；`kanesumi-element/src/widget.rs:526` |
| V43 | 命令条经 `Tree::open_popup` 打开时 `tree_owner` 为 None，`CommandInvoked.owner` 退化为弹层自身；只有 `open_below` / `open_at`（要 `EventCtx`）才写 owner，宿主无法按锚点分派 | `command-bar-flyout` | `command-bar-flyout-*-2x.png` | 162×42 @ (115.5,300.2) | `kanesumi-controls/src/command_bar_flyout.rs:399`、`:315-345` |

**V42 的取舍**：`TipLauncher` 只用控件公开 API（`MetroTeachingTip::show`），外观委托
`MetroButton` 的 `Widget` 实现；没有改控件、没有伪造 alpha。这是元素树应用打开弹层的正常写法，
但它确实说明「页面范式」对教学提示多一层宿主代码，故登记。

## 七、截图目录与像素断言

- 正式图：`/home/rain/.local/state/kanesumi/dg-5c/`，共 16 张（`<页>-<light|dark>-2x.png`，
  每张 1920×1260）。`info-bar` 两套 967–994 色（四种严重级别底色），其余 427–510 色。
- **没有读图**（守则 12 / 14），只做像素断言（PIL）：
  - 16 张均 1920×1260；内容列（x 280–1840、y 520–1260）的墨迹像素：亮色深字 1970–4876、
    暗色亮字 2427–6537，无空白页。
  - `tooltip`：气泡带（2× y 933–1053）填充色亮 `#F0F0F0` / 暗 `#333333`，占比 0.803 / 0.856，
    文字墨迹 1472 / 17013 px —— 320×60 气泡确实画出。
  - `expander`：展开内容底 `#F2F2F2`（亮）/ `#333333`（暗），亮色带内 35320 个采样点。
  - `info-bar`：960×630 首屏只到「成功」绿条（y 1194–1258），信息 / 警告 / 错误条在滚动区
    （见 §八）。
  - `info-badge`：强调色像素 149（亮）/ 更大暗色计数；数学徽标与四种语义色可见。
- 交互态（菜单展开、命令条、教学提示、工具提示气泡）不在离屏图里：`offscreen_pages` 只出初始帧，
  这些行为由元素树测试覆盖，不是图证。

## 八、还没做的 / 没验证的

- **没读图**。字距、基线、卡片内边距、弹层与锚点的观感这类只能人眼判断的，**需要你看图**。
- **只验了离屏 CPU 光栅器**（`offscreen_pages`），Plasma / Wayland 实机未跑；任务书只要求离屏验收。
- **交互态没有截图**：菜单展开、命令条弹出、教学提示气泡、工具提示气泡、Expander 展开后的
  中间帧都没有。测试断言了状态与几何，不是图。
- **`info-bar` 的四种严重级别在 960×630 首屏只露出「成功」一条**（第二例从 y=599 开始，
  四条 48 高 + 8 间距超出 630）。要看全需滚动。这是页面纵向节奏（dg-2 的 32 gap + 选项栏）与
  单屏高度冲突，不是控件问题。
- **`teaching-tip` 的两个选项对下一次打开生效**，不是当场改变已开气泡（弹层是克隆）。测试按
  「改选项 → 重新打开 → 断言新气泡」验；若要求「已开气泡当场变」，需要控件提供编辑弹层的 API。
- **`menu-flyout` / `menu-bar` 的键盘打开路径未测**：菜单栏有 Left/Right/Enter 实现，菜单浮层
  用 `Tree::open_popup` 打开时不会主动把焦点移入（`MenuFlyout::open` 才会），测试只覆盖鼠标。
- **`expander` 页没做 `assert_contained()`**：V39 让收起态必失败；其余七页通过。
- 亮 / 暗主题只断言「有墨迹 / 有强调色 / 气泡底色对」，没有逐色对 SDK 真值 —— 本批只写页面。

## 九、范围外发现

1. `assets/kanesumi-assets` 子模块在本工作树未初始化：`cargo clippy` 先在 `kanesumi-anim` 的
   `tokens_match_assets` 上编译失败。已用本机对象检出到 `b05370d`（无网络、无代码改动）。
   dg-5a / dg-5b 也踩过同一条。
2. 删了 `migrated::command_bar`（被新页取代）及其专属文案 `command-bar-text` /
   `command-bar-hint`；`command-bar-copied/cut/pasted/selected` 仍被外壳使用，保留。
3. 仓内既有 clippy 告警（controls 41、harness 22、canvas 11 等）与 rustfmt 漂移未处理；
   本批只保证八个新页零告警，且只对八个新文件跑了 `rustfmt --edition 2024`。
4. 对 `pages/mod.rs` 跑 rustfmt 会递归格式化它声明的既有模块（dg-5b 记过），故未格式化
   `mod.rs` / `catalog.rs` / `migrated.rs` 的整文件。
5. `info-badge` 的 Icon 态用「★」字形、菜单图标用字形串：这两个控件的公开 API 只收
   `impl Into<String>` 字形，不收 `Symbol`；与「要图标用 Symbol」的要求在 API 层冲突，
   页面用了控件允许的字形（非灰方块）。
6. `tooltip` 页把框架 chrome `MetroToolTip` 当普通子节点插入做实物展示（它实现 `Widget`）；
   这是 Gallery 的展示选择，不是控件用法推荐。

## 十、需要你做的

1. **看图**确认八页观感，优先看：
   - `expander` 的 Up 变体（Header 贴底）；
   - `info-badge` 的 Icon 态高度（V40）与四种语义色；
   - `tooltip` 的 320 宽气泡实物；
   - `menu-bar` / `menu-flyout` 的标题 / 触发键排布。
2. 定 V39–V43 是否开 dc 卡。建议优先级：**V41**（InfoBar 操作键完全没事件，功能缺失）>
   **V39**（收起态几何契约）> **V40**（徽标 Icon 超 MaxHeight）> V42 / V43（API 人机工学）。
3. 确认 `tooltip` 标 `New`、其余七项 `None` 的 status 口径（§三）。
4. 确认删旧 `migrated::command_bar` 可接受（新页已覆盖同一行为测试）。

## 十一、下一步

- 合入后派 **dg-5d**（日期、媒体、动效、布局九页）；`acrylic` 是样式页，沿用 `migrated::acrylic`
  的现有画法。
- 若先开 dc：V41 给 `MetroInfoBar` 补 `InfoBarAction` 动作（`Widget::event` 里 Action 子区命中即发），
  V39 在收起态把内容子树排到与父同原点的零高槽（或直接不 arrange 子节点），V40 让 Icon 态按
  8/9 px 图标 + Padding 4 计算并夹到 16。

