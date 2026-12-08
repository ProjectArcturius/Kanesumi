# Kanesumi 视觉审计问题清单（Metro / WinUI 2 复刻）

> 本文件是 2026-08-10 视觉审计的产出。**参考目标严格限定 Metro / WinUI 2（Windows 8 – 10 时代）**，
> 具体锚点 = `microsoft-ui-xaml v2.8.7` + WinUI-Gallery `winui2` 分支。
> ~~Fluent（Win10 后期外观 / Win11 UI）仅作反面教材~~ —— 2026-12-08 起桌面参考改为 Fluent 1（Win10 1709–21H2），
> 只有 Win11 Fluent 仍是反面教材（Ether `docs/DECISIONS_2026-12-08.md` §1）。下文是 08-10 审计原文，按当时口径。
> 规格自足档见 `docs/CONTROL_SPEC.md` / `docs/CONTROL_MATRIX.md`，本文件只列**实现与规格 / 视觉的偏离**。

审计方法：Gallery 在 Plasma Wayland 上以 `KANESUMI_DEMO_STATE=<state>` 打十种交互态，截图 + 代码交叉核对。
截图归档：`/tmp/audit-01…10-*.png`（临时）。

## 严重度

| 记号 | 含义 |
|---|---|
| 🔴 | **阻塞**：视觉完全崩坏，不能作为 daily driver |
| 🟠 | **高**：明显规格偏离，一眼能看出不对 |
| 🟡 | **中**：细节漂移，需要对照 SPEC 才发现 |
| 🟢 | **低**：结构/未来债务，不影响当前视觉 |

## 状态

| 记号 | 含义 |
|---|---|
| ⬜ | 未处理 |
| 🔧 | 进行中 |
| ✅ | 已修（含 commit 短 hash） |

---

## 🔴 阻塞级

### V1 · DropdownMenu 面板文字逐字换行 ✅ `e6f65e0`
**位置：** `kanesumi-controls/src/dropdown_menu.rs:190`

```rust
let text_rect = Rect::new(
    x,
    y + (self.item_height - style.line_height) / 2.0,
    self.panel_rect.size.width - x,   // ← bug：x 是绝对坐标（几百 px），减 panel 相对宽（约 150）= 巨大负值
    style.line_height,
);
```

传入 `engine.layout(text, size, max_width=负数)` 触发 CJK 硬断路径，每字都被推到新行。菜单变成 "新/建/[icon]/打/开/..." 字塔。

**修法：** `((self.panel_rect.right() - RIGHT_PAD) - x).max(0.0)`。

**证据：** `/tmp/audit-03-dropdown.png`。

---

### V2 · Dialog 标题与正文上下重叠 ✅ `c7d8b1e`
**位置：** `kanesumi-controls/src/dialog.rs:262-266`

```rust
let title_gap = if self.title.is_empty() { 0.0 } else { 12.0 };
let content_rect = Rect::new(
    inner.origin.x,
    inner.origin.y + title_gap,   // ← 少加了 title 的 line_height (26)
    ...
);
```

CONTROL_SPEC §9 「TitleMargin 下 12」= 标题下**沿**再向下 12。

**修法：** `inner.origin.y + title_style.line_height + title_gap`。

**证据：** `/tmp/audit-02-dialog.png` —— "保存工作？" 与 "是否保存对当前文件的更改？" 直接压在一起。

---

### V3 · Dialog 缩放从 0 起而不是 1.05 ✅ `9d909e0`
**位置：** `kanesumi-controls/src/dialog.rs:78, 111, 123`

```rust
scale.jump_to(0.0);                       // 初值 0
// show(): self.scale = MetroAnim::new(...);   // 重建，value 又是 0
//         self.scale.set_target(1.0);          // 0→1 暴力放大
// hide(): self.scale = MetroAnim::new(...);    // 又重建
//         self.scale.set_target(1.05);         // 0→1.05
```

CONTROL_SPEC §9 要求 `1.05→1.0`（轻微收缩，让 opacity 淡入承担出现感）。当前是"从无到有暴力放大 + 退场重置回 0 再涨到 1.05"，视觉不对。

**修法：** show 前 `scale.jump_to(1.05); scale.set_target(1.0);`；hide 前保留当前 value（1.0），`set_target(1.05)`。不能新建 MetroAnim，会丢当前 value。

---

### V4 · SelectorFlyout 触发器双画（右侧幽灵箭头方框） ✅ 本 commit
**位置：** `kanesumi-gallery/src/app.rs:522-546` + `kanesumi-controls/src/selector_flyout.rs::render`

Gallery 手绘一遍 (fill + 文本 `"选择 ▾"`)，然后 `selector.render(trigger=st, ...)` 内部又画一遍 (fill + selected/placeholder + arrow glyph)。两个 chevron glyph 位置不同，都是缺字导致的方框，就变成两个方框。

**修法：** 让 `selector.render` 独占触发器 + 面板绘制，删除 Gallery 侧的手工重复；Gallery 通过 `selector.placeholder = "选择"` 传占位文本。DropdownMenu 侧现状是 `render()` 只画面板（Gallery 手绘触发器），两个控件 API 契约不一致——本次至少统一 Selector；DropdownMenu 的 API 契约留 V7 一并处理。

---

## 🟠 高优

### V5 · Gallery 标题压到按钮 ✅ 本 commit
`kanesumi-gallery/src/app.rs:19-20`。CTRL_Y0=44，但标题从 y=20、高 42 到 y=62。重叠 18 px。**根本解**是引入 box 布局器（V22），本条只是"当前 Gallery 硬编码常量错"。

### V6 · Accent 按钮 "打开对话框" 文字溢出 ✅ 本 commit
按钮 130 px 宽，`measure("打开对话框", 15)` 在思源黑体下约 90-100 px，本身能装下；但截图里文字左缘伸出到按钮外——原因是 `label_rect.origin.x = accent_rect.x + (130 - label_width) / 2` 允许负偏移。CONTROL_SPEC §1 明确"无 MinWidth，尺寸 = 内容 + Padding"，所以按钮宽度本应由内容驱动，而不是硬编码 130。
**位置：** `kanesumi-controls/src/button.rs:92-100` + Gallery `accent_rect()`。
**修法：** Gallery `button_rect()`/`accent_rect()` 调用 `button.measure()` 取内在宽（icon 位置随之右推）；button.rs `x_offset` 加 `.max(0.0)` 双保险。

### V7 · Menu / Selector 图标 glyph 全是方框 ✅ 本 commit
Menu items 用 `\u{E8E5}` `\u{E74E}` `\u{E792}` `\u{E7E8}`，Selector 触发器用 `\u{E70D}`。这些是 Segoe MDL2 / Fluent Icons 私有区编码，思源黑体没有 → 全 `.notdef` 方框。
**Metro 定位下这是致命选择**：Metro 时代（Win8-10 早期）UI 图标是 Segoe UI Symbol + Segoe MDL2；Ether 既然选思源黑体作正体，就必须自带图标资产（SVG 位图，走 Gallery 里 `share.svg` 同款 `MetroIconButton::with_svg` 管线），或至少 fallback 到 ASCII 几何符号（"▼" "▲" "+" "×"）。
**修法：** (a) Kanesumi 内置最小图标集（chevron_down / chevron_up / plus / close / file_open / …），走 SVG；(b) 移除代码里所有 Segoe MDL2 codepoint。

### V8 · Row / Column DSL 强制等分 ✅ 本 commit
`kanesumi-controls/src/decl.rs:174-194`。`spacing` 字段声明了但 `let _ = spacing;` 直接扔。Gallery footer `Row(Text, Button)` 两个子都拿 464 px，导致"点我 +1" 按钮撑到半屏。
**修法：** 加 `Decl::Spacer{ grow }` 变体 + `layout_children`（内在尺寸 Text/Button 走 `TextEngine.measure`、`spacing` 加进游标、剩余按 Spacer.grow 比例分配）；Gallery footer 插入 `Decl::spacer(1.0)` 把按钮推右端。`collect_hits` 保留旧等分行为（无 engine 环境），gallery 走 `render_decl → RetainedScene::hits()`。

### V9 · 深色主题下 Dialog 遮罩几乎不可见 ✅ 本 commit
`kanesumi-core/src/theme.rs:27` `overlay_color = Color::BLACK.with_alpha(0.45)`。在 #1E1E1E 深底上只暗 10%，遮罩形同虚设。Metro 原版 dark 主题也用**白色遮罩**（`ContentDialogDimmingThemeBrush = #99FFFFFF`）—— dark 底加白遮罩才有"上一层"的观感。
**修法：** 深色主题遮罩换 `Color::WHITE.with_alpha(0.15)` 附近的值（对齐 UWP 白 60% 的观感，Ether 空间桌面调低一档避免刺眼），或黑 0.7+。

### V10 · Focus 描边看不见 ✅ 本 commit
`indication.focus_stroke = 0xFFA626`（橙）但 `emit_stroke` 在 thickness=1 + 圆角 2 时环带面积退化到亚像素。1 逻辑 px 在 2× buffer 上只有 2 物理 px，抗锯齿再一模糊就没了。
**修法：** focus_stroke thickness ≥ 2；或按 UWP 惯例焦点框在控件**外侧** 3 px（FocusVisualMargin=-3）+ 2 px 宽双色（黑 + accent）。

---

## 🟡 中优

### V11 · Switch 标签视觉重心与轨道中心不齐 ✅ 本 commit（A1 重做副产品）
`switch.rs:83-92`。label 用 line_height 居中在 40 高的宿主矩形里，轨道也居中，但 label 的视觉重心在 line_height 内偏上，视觉上比 knob 中心略高。
**A1 重做已消解**：Switch 结构重构为 Header（上）+ Track + State text（右）。旧的"label 居左对齐轨道"格局不再存在。新布局中 State text 与 Track 同基线（track_row_h = max(track_h, body.line_height)），从设计上不会再有基线漂移。

### V12 · MetroSurface `shape.corner_radius` 从未使用 ✅ 本 commit
`surface.rs:49` 只 `fill_rect`，忽略 corner_radius。
**修法：** 底色 + tint 都改 `fill_rounded_rect(..., shape.corner_radius)`。

### V13 · ProgressBar `height` 公式恒等于 `min_height` ✅ 本 commit
`progress.rs:83` `min_height.max(rect.size.height.min(4.0))` 恒 = 4。表达冗余。
**修法：** 改 `rect.size.height.max(self.min_height)` —— 取传入高度，但不低于规格 MinHeight。

### V14 · Text layout `split_ascii_whitespace` 对 CJK 标点切分粗暴 ✅ 本 commit
`text.rs:97`。全角空格 U+3000、CJK 标点未识别为断行点，只靠硬断兜底。egui 用允许换行字符集是更合理的做法。
**修法：** 引入 `unicode-linebreak = "0.1"` crate（UAX #14）。`layout()` 用 `linebreaks(text)` 拿 (byte_idx, Allowed/Mandatory) 序列，贪心累加段宽超限即换行；单段本身超宽走原硬断兜底；`Mandatory`（`\n`）强制换行；Line.content 剥尾空白。CJK 行首禁则（"，" "。" "）" 等 CL 类）由 UAX #14 自动保证。

### V15 · ProgressRing 不确定态弧长呼吸公式错 ✅ 本 commit
`progress.rs:232-238` 后半段 sweep 恒 180°，只有旋转没有 TrimStart 前推 → 视觉是匀速转半圆，不是 Metro 呼吸感。
**修法：** 后半段 sweep `180 - 90 * ease((t-0.5)*2)` —— 90 ↔ 180 完整呼吸；rotation 保持 900°/2s（tail 前进即 TrimStart 效果）。

### V16 · TabRow 字距 −2.5% 未实现 ✅ 本 commit
`tab_row.rs:30` `header_spacing: 0.0` + 注释 "简单起见留空"。CONTROL_SPEC §6 明确 CharacterSpacing −25。
**修法：** `TextStyle` 新增 `letter_spacing_em: f32` 字段（默认 0）+ `.with_letter_spacing_em()` builder + `.letter_spacing_px()` helper；`TextEngine` 加 `measure_with_spacing(text, size, ls_em)`；harness render.rs `emit_text` 在每字符 pen 推进时加 `letter_spacing_em * size` 逻辑像素。TabRow.header_style 挂 `-0.025em`，measure/render 全走带字距路径。删掉 `header_spacing: f32` 冗余字段。

### V17 · ProgressBar Paused/Error 无淡出 / 换色动画 ✅ 本 commit
CONTROL_SPEC §4 要 0.25s 淡出到 0.6 / 0.25s 换错误色。当前布尔直接切换。
**修法：** 加 `paused_fade` / `error_blend` 两个 MetroAnim（0.25s Cubic/EaseOut）；`update()` 每帧根据 `paused`/`error` 布尔态 `set_target`（MetroAnim 幂等），render 用 `paused_fade.value()` 拉 alpha (1.0→0.6)，用 `error_blend.value()` 做 `primary.lerp(ERROR_COLOR, t)` 换色。反向恢复自然。

---

## 🟢 低优 / 未来债务

### V18 · Dialog `hide()` 用 Quadratic EaseIn 而非 SPEC 要求的 Linear ✅ `cc2d83a`
`dialog.rs:121`。
**修法：** sokuou 无 `Linear` 变体，`UwpEasing::Power(1.0)` = t^1 = t 是等价线性。dialog.rs hide 的 opacity anim 换成 `Power(1.0)/EaseOut`。

### V19 · `Color::from_hex` 分支阈值有坑 ✅ `cc2d83a`
`color.rs:21`。`0x00FFFFFF` 会被当纯 RGB（cyan），`0x01000000` 当 RGBA（几乎透明黑）。建议加 `from_rgba(u32)` 显式方法。
**修法：** 新 `Color::from_rgba(hex: u32)` 显式方法，全部 32 位按 RGBA 拆，无 alpha 推断；`from_hex` 文档补上 `⚠ 阈值坑` 提示，指向 `from_rgba` 作为消歧首选。

### V20 · `PopupAnim::default()` 的 `MetroAnim::default_metro()` 是浪费构造 ✅ `cc2d83a`
`popup.rs:83-86`。open() 立即又新建 overlay_open 覆盖，default 那次构造纯浪费。
**修法：** `Default` 用零时长 `MetroAnim::new(0.0, ...)` 占位（`open()`/`close()` 必替换），删掉两次 `default_metro()` + `jump_to(0.0)` 冗余构造。

### V21 · Gallery `dropdown_panel()` 每帧重复计算 panel_size / place_popup ✅ 本 commit
补记：实际排查后 `dropdown_panel()` 只在用户交互（toggle/click）时调，**非每帧**（前版交接措辞不准，以此为准）。但 `panel_size` 本身仍是 O(items × engine.measure)，加缓存对交互延迟与将来更大菜单都有意义。`MetroDropdownMenu` 内加 `Cell<Option<Size>>` + `invalidate_layout()` 显式失效。
`panel_size` 遍历所有 items × `engine.measure`。retained 层没利用。

### V22 · **无布局器** 🟡 核心原语落地（本 commit）
本 commit 落 `kanesumi-structure/src/ui.rs`：`Ui { max_rect, cursor, min_rect, direction, spacing }` + `allocate(size) -> Rect` + `horizontal`/`vertical` 子域 + `available_main`/`available_cross`。egui 风格最小模型，8 个单元测试覆盖 allocate/spacing/scope/min_rect/available。**未做**：控件迁移 + Gallery 硬编码常量退役（下 session 继续）。控件继续接 `Rect`，`Ui` 只在 App 层用来分配矩形。
所有控件的 render 拿一个 "给定 rect" 就画；控件间坐标由 App 硬编码。这是"构图混乱"的机制原因。**修完 V22 后 V5 V6 V8 V11 自然消解。**
**修法：** 搬 egui 的最小模型 —— `Ui { max_rect, cursor, min_rect }` + `allocate(size) -> Rect` 三样，足以承起当前所有控件；不用整套 egui。

### V23 · 无焦点管理器 ⬜
`ControlState::Focused` 是控件自身状态，没 Tab 遍历、没单实例保证。多个控件同时 Focused 会有多个焦点环。

### V24 · 无 Xdg Popup —— 弹层直接画在主 surface ⬜
DropdownMenu / SelectorFlyout / Dialog 全部合成到主 surface，`place_popup` 的 "屏幕" 其实是 window。TopBar / Dock 之类要弹到 window 外面时得改成真正的 wp-popup 或 layer-shell popup。

### V26 · Gallery 一屏塞所有控件 —— 视觉极其混乱、tab hit 错位、字体到处都是 ✅ 本 commit
用户 A1 验收：Plasma 2× 上 gallery "字体乱七八糟"、"邮件/日历/人脉 tab 点不到"、"整体极其混乱"。三个根因：
- **hit 错位**（前置 commit `7bb0e89` 已修）：`tab_at(engine, x)` 里 x 语义是相对，Gallery 传绝对 → 偏移 tabs_rect.origin.x；
- **一屏塞满**：Button/Switch/Bar/Ring/Tabs/List/Dropdown/Selector/Dialog 全部同框，字号从 12 到 32 跳来跳去、Bar 与 Ring 竖直位错开、Dropdown 与 List 塞同行 —— 无 UWP 那种 Frame/Page 的视觉分区；
- **`GalleryPage` enum 存在但未接线**：`pages.rs` 定义了 4 页，`Navigation` 结构在测试里跑，但主 App 完全没用。

本 commit：接线 UWP NavigationView Top 模式：顶部 `MetroTabRow` 作 nav（4 页：DesignTokens/Animation/Controls/Structure），点击切页；每页只画自己关注的内容。DesignTokens 用 V22/A2 的 `Ui` 原语画调色板行，Animation 画 Bar+Ring，Controls 保留所有控件示范（仍是"控件目录"页，接下来可继续细分子域），Structure 画 `MetroShell` 微缩卡片。Dialog 独立于页栈（UWP `ContentDialog` 惯例）。

### V25 · Capsule / 圆角矩形边缘锯齿严重（2× 缩放下明显） ✅ `c539b4e`
Switch 胶囊在 Plasma 2× 下边缘 staircase 明显。根因：`kanesumi-harness/render.rs` 的 wgpu 管线 `multisample.count = 1`（无 MSAA），且 `emit_fill`/`emit_stroke` 每角只 6 段 tessellation —— 40×20 track、radius 10（物理 20px）的 quarter-arc 每段跨 15°、chord ~5px，斜边像素锯齿肉眼可见。**修复**：三条 pipeline 全开 4× MSAA + segs 6→12。文本/图标覆盖纹理不受影响（额外成本仅一次 resolve pass）。

---

## 修复顺序

1. ~~本轮：V1 → V2 → V3 → V4~~（已完成，`e6f65e0` `c7d8b1e` `9d909e0` `92df519`）。
2. ~~下一轮：V7 Metro 图标资产~~（已完成 `5746c60`）。
3. **2026-08-11 会话**：V6 → V8 → V12 → V13 → V15 → A1 Switch 重做（Capsule + Square）→
   V17 → V14 → V16 → V18/V19/V20 一并完清。V11 由 A1 布局重构自然消解。
4. **剩余** ⬜：**V21**（dropdown_panel 每帧 measure，cache 化）+ **V22**（A2 布局器 —— egui-style
   `Ui { max_rect, cursor, min_rect }`，用户已拍板走渐进 A 方案）。
5. 中/低优随控件迭代逐步清（本轮已扫完 V11–V20 中优 + 低优段）。

## 修复日志

| 编号 | 状态 | Commit | 备注 |
|---|---|---|---|
| ymin sign fix | ✅ | `922eaf7` | descender 上顶（本会话首个修）|
| V1 | ✅ | `e6f65e0` | dropdown 文字 rect 用 panel.right() 而非 panel.width - x |
| V2 | ✅ | `c7d8b1e` | content_rect.y 加 title.line_height |
| V3 | ✅ | `9d909e0` | jump_to 保 value 后再 set_target；default scale=1.05 |
| V4 | ✅ | `92df519` | 删 Gallery 侧手工触发器绘制，selector.render 独占 |
| V7 | ✅ | `5746c60` | Metro 自绘 chevron（Scene::triangle + canvas glyph 模块），移除 5 处 MDL2 codepoint |
| V9 | ✅ | `a27f90e` | overlay_color BLACK 0.45→0.7；补 alpha ≥ 0.6 断言；恢复 KANESUMI_DEMO_STATE 视觉审计钩子 |
| V10 | ✅ | `66c0dc5` | focus stroke 1→2px + 修 rounded_rect_polygon 点数一致（原本 r=2/inner_r=0 时 stroke 变 fill） |
| V5 | ✅ | `42bff56` | Gallery TITLE_H 36→42 对齐 line_height；CTRL_Y0 从常量 44 改为派生 = TITLE_Y+TITLE_H+12 |
| V6 | ✅ | `dcdc9fd` | button_rect/accent_rect 用 `button.measure().width`（内在宽驱动），icon 位置右推；button.rs `x_offset` 加 `.max(0.0)` 防负偏移双保险 |
| V8 | ✅ | `507282c` | `Decl::Spacer{grow}` 变体 + `layout_children`（内在尺寸 + spacing + Spacer 分配剩余）；Gallery footer 插入 `spacer(1.0)` |
| V12 | ✅ | `125e1ff` | Surface `render` 从 `fill_rect` 改 `fill_rounded_rect(..., shape.corner_radius)` |
| V13 | ✅ | `1794720` | ProgressBar height 从 `min_height.max(rect.h.min(4))` 改 `rect.h.max(min_height)` |
| V15 | ✅ | `3d38504` | Ring 不确定态 sweep 后半段改 `180 − 90*ease` 完整呼吸 90↔180；rotation 保持 900°/2s |
| A1 · Switch 重做 | ✅ | `32078c9` | 40×20 track + 10×10 knob（对齐 microsoft-ui-xaml v1 官方规格）；SwitchShape 枚举（Capsule / Square 占位）；Header 上 + State text 右；拖动 press/drag_to/release/cancel；Pressed 灰调（仅拖动中）—— 消解 V11 |
| A1 · Square 变体 | ✅ | `0a9eacb` | SwitchShape::Square 落到 Win8 真机规格 —— 10×20 瘦长 knob、margin 0、travel 30 |
| V17 | ✅ | `10b076e` | ProgressBar `paused_fade`/`error_blend` MetroAnim（0.25s）；update 幂等 set_target；alpha 与 primary.lerp(ERROR_COLOR) 由 anim 值驱动 |
| V14 | ✅ | `a973df7` | 引入 `unicode-linebreak` (UAX #14)；`layout` 用 (byte_idx, Allowed/Mandatory) 序列贪心；CJK 行首禁则自动生效；单段超宽走硬断兜底 |
| V16 | ✅ | `09da24f` | `TextStyle.letter_spacing_em` 字段 + builder + `measure_with_spacing`；harness render 每字符 pen 推进加字距；TabRow 挂 −0.025em；`header_spacing: f32` 冗余删除 |
| V18/V19/V20 | ✅ | `cc2d83a` | Dialog hide opacity 换 Power(1.0)=线性；Color::from_rgba(u32) 显式方法；PopupAnim::default 用零时长占位（省两次 default_metro） |
| V25 | ✅ | `c539b4e` | wgpu 三条 pipeline 开 4× MSAA + `create_msaa_view` + resize 重建；rounded_rect_polygon segs 6→12 —— 消除 Capsule/圆角矩形斜边锯齿 |
| V21 | ✅ | `e0402d4` | `MetroDropdownMenu` 加 `panel_size_cache: Cell<Option<Size>>` + `invalidate_layout()`；`PartialEq` derive 移除（未被使用）；补 `panel_size_is_cached_until_invalidate` 测试 |
| V22 · A2 核心 | 🟡 | `5be836b` | `kanesumi-structure/src/ui.rs` —— `Ui { max_rect, cursor, min_rect, direction, spacing }` + `allocate(size) -> Rect` + `horizontal`/`vertical` 子域；8 个单元测试。控件迁移待下 session |
| tab_at 签名 | ✅ | `7bb0e89` | `tab_at(engine, rect, pos)` —— 坐标系与 Switch/List 对齐；Gallery Target::Tabs 直传绝对点 |
| V26 · Gallery UWP 化 | ✅ | 本 commit | 接线 `GalleryPage` + `MetroTabRow` 顶部 nav（4 页）；按页分发 render；DesignTokens 用 `Ui` 原语列调色板；Animation 承接 Bar/Ring；Structure 画 `MetroShell` 微缩；Dialog 独立于页栈 —— 消除"一屏塞满"混乱 |

## dg-3a 新发现（未修，登记备查）

| 编号 | 状态 | 现象 | 位置 / 截图 |
|---|---|---|---|
| V27 | 🟡 | `StatusItem` 只有 label / active，没有图标字段；V5 要求的状态栏 `Symbol` 项无法实现 | `kanesumi-controls/src/status_bar.rs`；`~/.local/state/kanesumi/dg-3/status-bar-*-2x.png` |
| V28 | ✅（vi-1） | `MetroExpander` 展开箭头改为 12 px 线形 chevron（CONTROL_SPEC §13 glyph 12） | `kanesumi-canvas/src/glyph.rs` `expander_chevron`；`reports/vi-1.md` |
| V29 | 🟡 | `MetroDialog` 作为独立 Widget 只画标题 / 正文，按钮只在 `DialogButtons` + `show_modal` 路径生成 | `kanesumi-controls/src/dialog.rs`；`content-dialog-*-2x.png` |

## dg-5a 新发现（未修，登记备查）

| 编号 | 状态 | 现象 | 位置 / 截图 |
|---|---|---|---|
| V30 | 🟡 | `MetroColorPicker` 未覆写 `default_align`：Auto 解析为 Stretch，900 宽列 Stack 里被拉成 900×406（自然 312×406）。§29 的 Min 312 / Max 392 未实现；色板恒 200 见方，滑轨 / 预览按槽宽铺开，比例失衡。dg-5a 页面按 §29 显式定宽 312 出图 | `kanesumi-controls/src/color_picker.rs`（无 `default_align`）+ `kanesumi-element/src/widget.rs:186`；`~/.local/state/kanesumi/dg-5a/color-picker-*-2x.png` |
| V31 | 🟡 | `MetroRatingControl::measure()` 高 24（= 星格），§24 要求控件 Height 32：行内比按钮矮 8 px，点击热区也只有 24 高 | `kanesumi-controls/src/rating_control.rs:66`；`~/.local/state/kanesumi/dg-5a/rating-control-*-2x.png`（逻辑 572×24 @ 140,264） |
| V32 | 🟠 | `MetroSplitButton::paint` 不看 `ctx.state().disabled`：`tree.set_enabled(false)` 后外观与可用态完全相同（`MetroButton` 会乘 `indication.disabled_opacity`），用户看不出按钮已禁用 | `kanesumi-controls/src/split_button.rs:314`；截图无（离屏快照只出初始态） |
| V33 | 🟡 | `MetroColorPicker` 的 Spectrum 只是阶梯色带：`channel_at` 只认四条滑轨，点色板无命中、无取值（源码 367–368 行自述）。§29 把 Spectrum 列为可选色板，UWP 里可点选 | `kanesumi-controls/src/color_picker.rs:367`；`~/.local/state/kanesumi/dg-5a/color-picker-*-2x.png`（色板 200×200 @ 140,264） |

## dg-5b 新发现（未修，登记备查）

| 编号 | 状态 | 现象 | 位置 / 截图 |
|---|---|---|---|
| V34 | ✅ | ListView / GridView 的 Entrance 与 realize 在**增量合成**路径下丢首批项：项壳在 realize 里插入并播放 Entrance，但 damage 不含新壳；离屏快照 20 帧后卡片仍是空白（节点级 `painted` 有 6 条文字命令，合成 Scene 无它们）。`with_entrance(false)` 后同页首帧出现 6 行、8050 个深色像素（list）与 3011 个（grid）。页面已关 Entrance（公开开关）出图，控件未改。（dc-6 修复：根因在 harness 图层 Done 回报未回树与离屏快照不结算入场，`list_view_control.rs` 无缺陷；list / grid 已恢复默认入场） | `kanesumi-controls/src/list_view_control.rs:939`（realize）/`:1001`（只 invalidate_measure）；缺陷态图 `.oc/out/dg-5b/defect-list-view-blank-light-2x.png`、`defect-grid-view-blank-light-2x.png`（960×630@2x，卡片逻辑 520×240 / 520×184 @ 140,264） |
| V35 | 🟡 | `ListView` / `GridView` 没有运行时 `set_selection_mode`：字段 `selection_mode` 私有，唯一入口是构造期 `with_selection_mode`。页面的「选中模式」只能做成静态变体；选项栏改用数据条数（`set_count`）。§7 把 Single / Multiple / None 列为选择语义，Gallery 无法现场切换 | `kanesumi-controls/src/list_view_control.rs:160`（字段）、`:233`（builder）；`~/.local/state/kanesumi/dg-5b/list-view-*-2x.png` |
| V36 | 🟡 | `MetroNavigationView::with_mode` 只写 `mode`，不同步 pane 展开态：`with_mode(LeftCompact)` 的初始 `pane_expanded` 仍为 true，`pane_width()` 给 320（560 宽小号实例里内容被推到 320+56），直到调用方手动 `set_pane_expanded(false)`。页面在换档回调里补了这一步 | `kanesumi-controls/src/navigation_view.rs:426`（with_mode）、`:485`（resolve_auto 对显式模式直接 return）、`:370`（pane_expanded）；`~/.local/state/kanesumi/dg-5b/navigation-view-*-2x.png`（逻辑 560×360 @ 140,264） |
| V37 | 🟡 | `MetroPipsPager::measure()` 只算圆点段，不含两侧 20×20 翻页按钮：6 页横排自然尺寸 72×20，而 Prev 在 `center−24`、Next 在 `center+总宽+4`，宿主按自然宽排版时按钮整颗被 `Widget::paint` 的自身裁剪切掉。页面显式给 160×24 才露出按钮 | `kanesumi-controls/src/pips_pager.rs:134`（measure）、`:234`（nav_rect_for）、`:390`（paint 自裁）；`~/.local/state/kanesumi/dg-5b/pips-pager-*-2x.png`（逻辑 160×24 @ 140,264） |
| V38 | 🟡 | `MetroTreeView` 没有按路径展开 / 全部展开的公开 API：`toggle_node` 私有，调用方只能改公开的 `root` 字段再自行递归（Gallery 页即如此）。键盘 / 点击之外的编程式展开需要绕树结构 | `kanesumi-controls/src/tree_view.rs:235`（toggle_node）、`:78`（pub root）；`~/.local/state/kanesumi/dg-5b/tree-view-*-2x.png`（逻辑 520×160 @ 140,264） |

## dg-5c 新发现（未修，登记备查）

| 编号 | 状态 | 现象 | 位置 / 截图 |
|---|---|---|---|
| V39 | ✅ | `MetroExpander` 收起态把内容子树排进「内容原点上的零高槽」（`arrange` 的 `Rect::new(..., 0.0)`），但子树自身的 padding / spacing 仍生效：带 16 px 内边距的内容在 `assert_contained()` 里被判「矩形越出父矩形」（父 0 高、子 y+16）。§13 要求 Content Padding 16，控件又不提供内容内边距，页面只能自加 Border padding，于是收起态必然触发。视觉无异常（零高槽不可见），但元素树几何契约被破坏 | `kanesumi-controls/src/expander.rs:399-413`；`~/.local/state/kanesumi/dg-5c/expander-*-2x.png`（逻辑 572×48 @ 140,264；内容 subtree 0 高） |
| V40 | ✅ | `MetroInfoBadge` 的 Icon 态不按 §14：`measure()` 统一用文本行高（`style.line_height` 14 + 上下 Padding 4+4）得 **19×22**，而 §14 规定 Icon 12×8 / 9×9、MaxHeight **16**；绘制也按 11 px 文字画字形，不是 8/9 px 图标。「已加星标」徽标因此比数值徽标高 6 px，行内重心偏下 | `kanesumi-controls/src/info_badge.rs:125-145`（`h = style.line_height + pad_top + pad_bottom`）；`~/.local/state/kanesumi/dg-5c/info-badge-*-2x.png`（逻辑 19×22 @ 212,519） |
| V41 | ✅ | `MetroInfoBar` 元素树路径的 **Action 按钮没有动作事件**：`Widget::event` 只处理关闭键（`el.close` + `InfoBarClosed`），`InfoBarClick::Action` 仅存在于旧 `handle_click` 路径。页面按 §12 摆了「查看更新 / 重试」操作键，点击无任何反馈，也拿不到回调 | `kanesumi-controls/src/info_bar.rs:443-475`（event 仅 close 分支）；`~/.local/state/kanesumi/dg-5c/info-bar-*-2x.png`（逻辑 572×48 @ 140,264，操作键在横幅右端） |
| V42 | 🟡 | `MetroTeachingTip` 没有「页面动作可打开」的入口：`show(ctx, target)` 需要 `EventCtx`（外部不可构造，字段 `pub(crate)`），`open(engine, target, screen)` 需要 `TextEngine` 与屏幕矩形，`anim` 私有（直接 `open=true` 时 alpha=0 全透明）。Gallery 页只能带一个 30 行的 `TipLauncher` Widget（外观复用 `MetroButton`）在点击事件里调 `show`；控件本身没有缺陷，但页面范式被迫多一层宿主代码 | `kanesumi-controls/src/teaching_tip.rs:472`（show）、`:180`（open）；`kanesumi-element/src/widget.rs:526`（EventCtx 私有字段）；`~/.local/state/kanesumi/dg-5c/teaching-tip-*-2x.png`（逻辑 106×32 @ 140,264 触发键；弹层 320×132 @ 140,304） |
| V43 | 🟡 | `MetroCommandBarFlyout` 经 `Tree::open_popup` 打开时 `tree_owner` 为 None：`CommandInvoked.owner` 退化成弹层自身，宿主无法按锚点分派；只有 `open_below` / `open_at`（都要 `EventCtx`）才写 owner。页面只能自己记「这次弹层是哪颗按钮开的」 | `kanesumi-controls/src/command_bar_flyout.rs:399`（`tree_owner.unwrap_or(ctx.id())`）、`:315-345`（open_*）；`~/.local/state/kanesumi/dg-5c/command-bar-flyout-*-2x.png`（逻辑 162×42 @ 115.5,300） |


## dg-5d 新发现（未修，登记备查）

| 编号 | 状态 | 现象 | 位置 / 截图 |
|---|---|---|---|
| V44 | 🟡 | `MetroParallaxView` 元素树路径不同步 `viewport`：`shift()` 的夹紧上限是 `max_shift_ratio × viewport`，而 `viewport` 字段默认 0；`arrange` 只按 `scroll` 平移子节点，从不把自身 rect 写回 `viewport`。宿主只调公开的 `set_scroll_offset`（运行时入口）时位移恒为 0，必须额外手写 `viewport` 才生效 —— 页面按 520 / 240 手写；响应式宿主无法在页面构建期知道最终宽度 | `kanesumi-controls/src/parallax_view.rs:20`（字段）、`:55-63`（`shift` 夹紧）、`:121-127`（`arrange` 未同步）；`~/.local/state/kanesumi/dg-5d/parallax-view-*-2x.png`（逻辑 520×140 @ 140,264；内容行 x=200，即 shift 60） |
| V45 | ✅ | 一组固定尺寸控件未覆写 `default_align`：`MetroPersonPicture` / `MetroCalendarView` / `MetroAnimatedIcon` 的 `Widget` 实现都缺 `default_align`，Auto 按 Stretch 解析，放进 532 宽页列（960 窗的示例卡内容列）时节点分别被拉成 532×96 / 532×318 / 532×16（自然 96×96 / 280×318 / 16×16）。PersonPicture 的角标按 rect 右缘定位，拉伸后角标跑到 532 宽节点右端、远离头像圆；CalendarView 的日格仍按 40 px 画在左侧（7×40=280），右侧 252 px 空白，头部导航却按 rect/7=76 定位、与日格列错开；AnimatedIcon 的 chevron 落在整行中心（x=266）。页面统一用 `LayoutProps` 定宽规避 | `kanesumi-controls/src/person_picture.rs:320`、`calendar_view.rs:801`、`animated_icon.rs:200`；默认 Stretch 见 `kanesumi-element/src/widget.rs:186`；`~/.local/state/kanesumi/dg-5d/person-picture-*-2x.png`、`calendar-view-*-2x.png`、`animated-icon-*-2x.png` |

## dg-8 新发现（未修，登记备查）

| 编号 | 状态 | 现象 | 位置 / 截图 |
|---|---|---|---|
| V46 | 🟡 | 元素树 `Border` 没有圆角：只有 `background` / `stroke` / `padding` 三个字段，没有 UWP `Border.CornerRadius` 的对应物。Border 页的「圆角」对照无从做起，页面只能如实标注「尚未提供」并只对照背景 / 描边 / 内边距。框架已有 `CornerRadius` 枚举（`Square` / `Slight` / `Capsule`），但 `Border` 未接 | `kanesumi-element/src/widgets/border.rs:17-25`（结构体字段）、`kanesumi-core` 的 `CornerRadius`；`~/.local/state/kanesumi/dg-8/border-*-2x.png` |
| V47 | 🟡 | 元素树没有换行容器：`Stack` / `Grid` 不换行；`AdaptiveStack` 只能整行改纵向；`AdaptiveGrid` 单元格等宽且不支持跨格（最小单元宽 + 最大列数）。因此「不等尺寸子项按可用宽换行」在库内无法表达。dg-8 的 VariableSizedWrapGrid 页用 Gallery 内的 `wrap::Wrap` 兜底（`kanesumi-gallery/src/wrap.rs`，非库控件）；它还暴露了行父容器量测主轴为 ∞ 的问题 —— 首帧按自然宽报单行高、第二帧才追上真实行数 | `kanesumi-element/src/widgets/stack.rs`、`grid.rs`、`adaptive.rs:191`（AdaptiveGrid 等宽单元）；`kanesumi-gallery/src/wrap.rs`；`~/.local/state/kanesumi/dg-8/variable-sized-wrap-grid-*-2x.png` |


## dg-7 新发现（未修，登记备查）

| 编号 | 状态 | 现象 | 位置 / 截图 |
|---|---|---|---|
| V48 | 🟡 | `Label`（XAML TextBlock 对应物）只有整段一个 `style` / `color`，没有 XAML 的 `Inlines`（`Run` / `Bold` / `Italic` / `Underline` / `Hyperlink` / `LineBreak`），也没有独立的 `TextTrimming` 策略（不换行恒省略号、换行恒裁剪，只能靠 `max_lines` 限行）。TextBlock 页的「内联元素」示例改用 `MetroRichTextBlock` + `TextRun` 承载混排（公开能力规避，页面代码与源码块都写明）；「各种属性」示例只能演示对齐 / 换行 / 最多两行，无法演示 XAML 的四种 Trimming | `kanesumi-element/src/widgets/label.rs`（无 Inlines / trimming 字段）；页面规避见 `kanesumi-gallery/src/pages/text_block.rs` 例 4；`~/.local/state/kanesumi/dg-7/text-block-*-2x.png` |
