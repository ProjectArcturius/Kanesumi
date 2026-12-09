# 正典 vs 临时 —— 登记表

> **存在理由**：2026-09-22 出现过一个真实事故 —— 某个 agent 看到「黑底 + 橙色元件」，
> 认定那就是 Kanesumi 风格并据此扩散。事实是：**橙色是因为 accent 机制没做**、
> **黑底是因为浅色主题没做**，两者都是临时方案。
> 临时方案本身不可耻，**被当成设计**才致命。
>
> 本文件是临时方案的**唯一登记处**。规则：
> 1. 任何「因为机制没做所以先写死 / 先只做一半」的值，必须在此登记。
> 2. 登记项**不得**被任何文档、注释、对话引用为「Kanesumi 的既定外观 / 正典」。
> 3. 取到权威值、或机制补齐后，更新本表并删除该行，同时在提交信息里点名。
> 4. 正典是 `Ether/docs/KANESUMI_DESIGN.md`；权威数值来源见 `docs/REFERENCE.md` §Ⅱ。

---

## 〇、采纳口径（非临时值）

> 与「临时项」相反：这些值已经定稿，是 Kanesumi 的既定尺度，**不是**「机制没做所以先写死」。
> 它们不入下表、不需要「等权威值」；改动要走正式评审。

| 项 | 口径 | 位置 | 权威来源 | 备注 |
|---|---|---|---|---|
| 尺度令牌（间距 / 字级 / 最小命中 / 控件内边距） | 间距 2/4/8/12/16/24/32；字级 caption 13/18、body 15/22、subtitle 20/28、title 22/28、display 46/56；最小命中指针 32、触控 44；控件内边距 8/5/8/6、文本行高 20 | `kanesumi-core/src/metrics.rs` | `docs/CONTROL_SPEC.md` §1/§7/§8/§18、`Ether/docs/INTERACTION_CANON.md` §Ⅱ「最小命中区」 | **采纳口径，不是临时值**。若与 `CONTROL_SPEC` 冲突，**以 SPEC 为准**并同步改本模块；字级与 `MetroTypography::metro()` 由单测钉死相等。 |
| 单行文字盒内光学居中 | 按字形轮廓实测包围盒（`ttf_parser` bbox）算墨迹中线，不写手调 dy 常量 | `kanesumi-canvas/src/text.rs` `LineBox::optical_center_offset` | 字形轮廓（字体文件本身）；判门 `tools/perf/topbar_align.py` | **采纳口径**。原先的 −1.0pt 手调常量已删除；中 / 数字 / 带下伸部的字符串各自按实测盒居中。 |

## 一、当前登记在案的临时项

| # | 项 | 现取值 | 位置 | 目标 / 正典 | 权威来源 | 状态 |
|---|---|---|---|---|---|---|
| T1 | 暗色背景 | `#1A1A1A` | `kanesumi-core/src/colors.rs` `MetroColors::dark` | **正典已修正（2026-09-22）**：不再规定「OLED 纯黑」，改为「深浅两套并列方案，取值属实现决策」 | `KANESUMI_DESIGN.md` §Ⅲ.3（已改） | **解除登记**：取值本身是方案内选择，不再是正典冲突；若仍想改纯黑，属视觉调优 |
| T2 | 强调色基色来源 | 代码内默认 `#2D6FE0`（暮蓝，裁定 Ether `docs/DECISIONS_2026-10-04.md` §M-87、88；旧占位 `#E57812` 已撤出） | `kanesumi-core/src/accent.rs` `Accent::DEFAULT_HEX` | 应**始终来自 Chorus** 的 `~/.config/ether/theme.toml` 的 `accent` | `Ether/chorus/src/theme.rs` | 机制已建（accent 派生 + 双态 + harness 读取 + App 跟随）；默认值已按 §M-87 裁定为暮蓝 |
| T3 | 亮色中性色 | `#FFFFFF` / `#F2F2F2` / `#F0F0F0` / `#CCCCCC` / `#1A1A1A` / `#5A5F66` | `kanesumi-core/src/colors.rs` `MetroColors::light` | WinUI 3 `SolidBackgroundFillColorBase/Secondary/Tertiary` + `TextFillColorPrimary` | **一手源已取到**（2026-09-22）：`main/controls/dev/CommonStyles/Common_themeresources_any.xaml`（字典边界 暗 L4-207 / 亮 L208-414），并与发布版 `Microsoft.WindowsAppSDK.WinUI/1.8.250906003` 的 `Themes/generic.xaml` **249 个 Color 键逐字节交叉验证（差异 0）** | **已按 Win10 SDK 落地（dc-3，2026-12-05）**：`background #FFFFFF`（`ApplicationPageBackgroundThemeBrush`，themeresources L4902）、`surface #F2F2F2`（`SystemChromeLowColor`，L4139）、`divider #CCCCCC`（白底 `SystemBaseLowColor` `#33000000`，L4127）。暗色方案已逐值等于 Win10 同名资源。`surface_variant #F0F0F0` 与 `on_surface_variant #5A5F66` **仍是临时值**，待对拍定稿。WinUI 3 的 `#F3F3F3` / `#F9F9F9` / `#DADADA` 候选作废（属 Win11 Fluent，非本次目标），仅留历史。 |
| T21 | 字号阶梯 + 字重 | `body 15` / `caption 13` / `label 11` / `title 22` / `subheader 34`；字重 `Light`(标题) / `Normal`(正文) / `ExtraBold`(Base) | `kanesumi-core/src/typography.rs` | UWP TypeRamp = **12/14/20/24/34/46**（WinUI 3 = 12/14/18/20/28/40/46/68）；UWP 字重阶梯 `Header/Subheader=Light`、`Title=SemiLight`、`Base=SemiBold` | 一手源 `themeresources.xaml`（`ControlContentThemeFontSize = 14`，L28）+ `generic.xaml` L15120-15156 的 7 个 `*TextBlockStyle`；字重参 `docs/DECISIONS_2026-10-05.md` §112（实测对标微软雅黑） | **字重已按 §112 落地**：`header/subheader/title*` = Light、`subtitle/body*/caption/label` = Normal、`base` = ExtraBold（可变字体 wght 800，静态回落 Bold），取代 §G-67 的「标题 Bold / 正文 Medium」。`subheader 34` = UWP Subheader ✓；`title 22` vs UWP 24、`body 15`/`caption 13`/`label 11` 仍属 CJK 可读性自定（字号校准归 `sz1`）；TypeRamp **没有行高资源**，本仓行高**不得声称来自 UWP** |
| T23 | 焦点框内圈对比色 | 深色主题黑 / 浅色主题白 | `kanesumi-core/src/interaction.rs` `focus_inner_color` | 正典 §Ⅳ 焦点框 = 外 2px + 内 1px 对比色；「对比色」的**具体取值与方向无一手源**（UWP 双层焦点视觉待核） | — | 临时：先随主题翻转（深黑 / 浅白），备选是取 `on_accent` 反色；等真机核对后转正式或改登记 |
| T22 | 控件笔刷三字段的**暗色档** | `control_fill #333333` / `control_stroke #333333` / `control_stroke_strong #9AA0A6` | `kanesumi-core/src/colors.rs` `MetroColors::dark` | UWP 暗色真值 = BaseLow `#33FFFFFF` / BaseMediumLow `#66FFFFFF` / BaseMediumHigh `#CCFFFFFF`（`ButtonBackground` L4269、`TextControlBorderBrush` L854、`CheckBoxCheckBackgroundStrokeUnchecked` L437） | **演变**：2026-10-01 用户裁定「不采用整体提亮」保留旧观感（Wave A4）；2026-10-04 用户裁定 K-79「Lumia 方案」改 `control_fill`/`control_stroke` = `#333333`（控件第二层表面 / 随 divider）、`control_stroke_strong` 随 `on_surface_variant` 保持 `#9AA0A6` —— 仍低于 UWP 真值提亮幅度，属 Kanesumi 取值。详见 `docs/research/2026-10-01_light_palette_audit.md` §Ⅲ/§Ⅵ 与 Ether `docs/research/lumia/ANALYSIS.md` |
| T25 | **暗色方案取值（Lumia 方案，K-79）** | `background #000000` / `surface #171717` / `surface_variant #333333` / `divider #333333` / `on_background`、`on_surface #FFFFFF` / `on_surface_variant #9AA0A6`（对黑 7.95:1 ≥ 7，按规格保持） | `kanesumi-core/src/colors.rs` `MetroColors::dark` | Lumia 950 实测：内容 `#000000`、标题带/状态栏 `#171717`、正文 `#FFFFFF`（21:1） | Ether `docs/DECISIONS_2026-10-04.md` §K-79 + `docs/research/lumia/ANALYSIS.md`（用户裁定 2026-10-04） | **已落地 2026-10-04**。规格中两项无对应令牌一对一：滑块未填充轨道 `#666666`（= UWP BaseMediumLow 40% 叠黑）现取 `surface_variant`（#333333），拆分建议 = 改 `slider.rs` 轨道用 `on_surface × base_medium_low`；禁用前景 `#999999`（= 白 60% 叠黑）现走 `disabled_opacity` 0.38（黑底约 `#616161`），拆分建议 = `indicator.rs` 加独立禁用前景档。二者均在任务允许改动之外，未动 |
| T26 | 菜单面板高度上限 | **504**（逻辑 pt，超出则内部滚动） | `kanesumi-controls/src/dropdown_menu.rs` `MENU_MAX_HEIGHT` | `MenuFlyoutPresenter` 模板里**零 MaxHeight 声明**（闭源控件主体 + 可读模板都查不到）；同族 ComboBox 下拉 `MaxDropDownHeight` = **504**（`CONTROL_SPEC.md` §8 一手源） | — | 临时：504 是从 ComboBox 借的值，**未在菜单上取到一手源**。待真机对照 MenuFlyout 实际封顶（或 WinUI 3 源码）后转正式 |
| T27 | 列表 type-ahead 超时窗口 | **1000 ms**（自前缀首字符起算） | `kanesumi-controls/src/list_view.rs` `TYPE_AHEAD_TIMEOUT_MS` | INTERACTION_CANON 未规定；Windows 列表框按「最后一次按键」续期，本仓树定时器只有 `min` 语义，暂按首字符起算 | — | 临时：待正典补条或树定时器支持续期后转正式 |
| T24 | IconButton 紧凑尺寸 | 纯图标 **32×32** / 带标签 **40×40** | `kanesumi-controls/src/icon_button.rs` `IconButtonSize::Compact` | UWP `AppBarButton` 紧凑模式固有尺寸 | **未取到一手值**（`themeresources.xaml` / `generic.xaml` 快照内 `AppBarButton` 紧凑态只有「隐藏标签」行为，无明确宽高；`docs/research/2026-09-30_control_geometry_inventory.md` 亦无） | 临时：取 32 / 40 供 40px 工具栏使用；默认 `Normal`（48/68×56）不变。待 WinRT / 真机量测后转正式 |
| ~~T4~~ | ~~亮色禁用不透明度~~ | 两方案同取 `0.38` | `kanesumi-core/src/indicator.rs` | — | **一手源已查证**：OS UWP 无通用禁用不透明度档（`SystemControlDisabled*` 是纯字面转发），唯一明写的是列表行 `ListViewItemDisabledThemeOpacity` = **0.55**（`themeresources.xaml` L1772） | **结案为 Kanesumi 取值**：0.38 属自定，不再是「待取数」；若要向 UWP 靠，只需把列表行单独提到 0.55 |
| T28 | CSD 缩放热区宽 | **8 pt**（透明、画在整窗缓冲内；tp-a2d 后不再画在几何之外） | `kanesumi-harness/src/client_chrome.rs` `RESIZE_MARGIN` | 与 Ether 合成器 SSD 热区一致即可换窗口尺寸时同步 | 量级参照 GTK4 CSD 阴影可抓区；无一手源 | 临时（2026-11-28 tp-a1 登记；2026-12-03 tp-a2d 改框内热区）：跨桌面验收（tp-a7）后转正式或调值 |
| T29 | CSD 角热区沿边延伸 | **16 pt**（角上 16 pt 内按斜向缩放） | `kanesumi-harness/src/client_chrome.rs` `CORNER_REACH` | 与缩放热区同源定稿 | 量级参照 Win10 角热区；无一手源 | 临时（2026-11-28 tp-a1 登记）：同 T28，跨桌面验收后定稿 |
| T30 | 图标查询 LRU 容量 | **256** 条 | `kanesumi-platform/src/icons/mod.rs` `ICON_QUERY_CACHE_CAPACITY` | 单应用热集内几十个量级，真机内存画像后定稿 | 量级估算（一帧图标查询数十个）；无一手源 | 临时（2026-11-28 tp-b4 登记）：随真机内存画像定稿 |
| T31 | 「是否在 Ether 上」的探测判据 | **`~/.config/ether/theme.toml` 存在**即读四级（Ether 配置） | `kanesumi-harness/src/system_theme.rs` `ether_appearance()` | 架构 §2：按 Wayland 全局与 D-Bus 服务判能力，不猜桌面名；正式判据 = 注册表里有 `ether_composition_v1`（tp-a6 的 `Capabilities`） | `docs/third_party/ARCHITECTURE.md` §2/§3 | **已收回（2026-11-30 tp-a6）**：改用 `Capabilities.ether`（注册表有 `ether_composition_manager_v1`）；`appearance_with(portal, ether=false)` 不读 `theme.toml` |
| T32 | 富文本链接下划线几何 | 粗细 `max(1.0, size × 0.06)`；基线下方 `max(1.0, descent × 0.55)` | `kanesumi-canvas/src/rich_text.rs` `place` | 应由字体下划线度量或排版令牌给出，与 GTK/Pango、Qt 同字号对拍后定稿 | 无一手源（先按视觉可读性取值） | 临时（2026-12-02 tp-c3 登记）：对拍数字出来前不当正典 |
| ~~T5~~ | ~~亮色悬停 / 按下 tint~~ | 黑 **10% / 20%** | `kanesumi-core/src/indicator.rs` | UWP 亮色 `SystemListLowColor` / `SystemListMediumColor` | **一手源已取到**：`#19000000` / `#33000000`（`themeresources.xaml` L4144/L4145） | ✅ 2026-09-22 结案（旧值 5%/10% 无依据；UWP 两方案强度对称） |
| T6 | `on_accent` 判据 | 黑 / 白取对比度大者 | `kanesumi-core/src/accent.rs` | 与 Chorus `derive_accent()` **有意不一致**（Chorus 用亮度 0.5 阈值，青绿上白字仅 4.36:1） | 本表 §二·D1 | **有意偏离**：Chorus 侧应对齐 |
| ~~T7~~ | ~~字重~~ | ~~`FontWeight` 是死字段~~ | **已结案 2026-10-03**：引擎按 OS/2 `usWeightClass` 选字面（精确 → 最近且不轻于 → 最近），多字面栈经 `TextEngine::load_stack`（Noto CJK TTC 选 SC，裁定 N-40）；映射 = 声明即所得，正文 Normal / 标题 Bold（裁定 §N-41；**2026-10-04 用户据 tx2 1:1 样张修订 N-41 → 正文 Medium，裁定 §G-67**）；**2026-10-05 §112 再修订为 标题 Light / 正文 Normal / Base ExtraBold（与微软雅黑等粗）**；Semibold→Bold（思源无 Semibold 字面，就重回落） | — | ✅ 结案（`docs/TYPE_ENGINE_PLAN.md` P0；量测一致性同批修复） |
| ~~T8~~ | ~~两个 `press_tint` 同名不同义~~ | — | — | **已消除**：按角色拆为 `MetroIndication::press_tint`（**20%**，控件按压）与 `press_subtle_tint`（10%，大面积 / 次要按压），`MetroColors::press_tint` 删除 | `ROADMAP.md` §Ⅴ-4 | ✅ 2026-09-22（20% 为 2026-09-22 一手源更正後的值） |
| T9 | 焦点描边取值 | 由 accent 派生（暗色 = Light2），**原值 `#FFA626` 借自合成器 Dock 聚焦指示线** | `kanesumi-core/src/accent.rs` `focus_for` | 由 accent 派生的正典机制 | 本表 §二·D2 | 机制已换；取值变化需一次视觉确认 |
| T10 | xdg-shell 角色不吃损伤重绘 | 全量重绘 | `kanesumi-harness/src/platform.rs` | 与 CPU 路径同等的损伤重绘 | — | 未开工（审计 §Ⅳ） |
| ~~T11~~ | ~~亮色 `list_hover_tint`~~ | — | — | **已消除**：一手源证明 UWP 列表行悬停就是 `HighlightListLow` = 10%（`themeresources.xaml` L1783→L228/L4144），故该令牌与 `hover_tint` 同值同义，已整体删除 | `UWP_PRIMARY_SOURCES.md` §Ⅱ | ✅ 2026-09-22 |
| ~~T12~~ | ~~ProgressBar 错误态指示条色~~ | `#E81123`（`StatusColors::error_fill`） | `kanesumi-core/src/status.rs` | — | **一手源查证**：UWP 的 `Error` 视觉状态**不换色**，只把指示条 `Opacity` 归零（`generic.xaml` L12228-12235） | **改判为有意偏离**（D8）：桌面上「消失」比「变色」更不可读；数值仍属 Kanesumi |
| ~~T13~~ | ~~SwipeControl Danger 项底色~~ | `#E5534A`（`StatusColors::danger_fill`） | `kanesumi-core/src/status.rs` | — | **一手源查证**：UWP 的 `SwipeItem` **没有**危险底色（危险语义靠调用方自赋 `Background`），其 `PointerOver` 是空状态、`Pressed` = 中性 40% | **改判为有意偏离**（D9）：本库提供内置 Danger 色与鼠标悬停反馈；**已知缺口**：它是文字底，与 `on_surface` 对比度仅约 3.2:1，待真机定夺换值或改用自动前景 |
| ~~T14~~ | ~~`accent_low_tint` 强度~~ | — | — | **已消除**：一手源给出 `HighlightListAccentLow` = accent **0.6 暗 / 0.4 亮**，与列表行选中共用同一笔刷，故令牌删除、选中底统一走 `selection_tint` | `UWP_PRIMARY_SOURCES.md` §Ⅱ | ✅ 2026-09-22 |
| T15 | ProgressBar 轨道底 | `surface_variant` 60%（`MetroColors::track_subtle`） | `kanesumi-core/src/colors.rs` | 亮色轨道与指示条的对比度应 ≥3.0（非文本阈值） | — | **已知缺口**：亮色实测仅 2.7~2.8（轨道本就浅灰再叠白），属亮色中性色待打磨（T3 家族）；`colors.rs` 的自检已钉住「不得更差」的下界。UWP 的轨道笔刷名仍待取（`ProgressBar` 模板内是模板局部） |
| T16 | 前景强度档 0.5 / 0.7 | `inactive_opacity` / `placeholder_focused_opacity` | `kanesumi-core/src/indicator.rs` | UWP `TextFillColorDisabled` / `TextControlPlaceholderForegroundFocused` | **一手源**：Focused 占位 = `SystemChromeBlackMediumLowColor` `#66000000`（黑 40%），但它建立在「暗色聚焦文本框变纯白底」之上（`TextControlBackgroundFocused` = `#FFFFFFFF`）——本库不采用白纸行为，故该值不可直接移植 | 待裁定：**要么接受白纸行为并照抄，要么明确登记为有意偏离**；`secondary_opacity` 0.8 同理（UWP 无独立 0.8 档） |
| T17 | 自定义的「Y 下沉」按压反馈（M6-1 计划） | 计划 100ms Y 下沉 | `kanesumi-anim`（未落地） | UWP 桌面语义是**缩小 + 倾斜**（写 `Projection`/`RenderTransform`），时长与幅度 OS 预置、XAML 读不到 | `UWP_PRIMARY_SOURCES.md` §Ⅲ.5 | **不得写成 UWP 规格**：若实现下沉，须在此登记为 Kanesumi 自定 |
| T18 | ProgressRing 时长与角度 | 2.0s 循环 / 0→900° | `kanesumi-controls/src/progress.rs`（Ring 部分） | **UWP OS 一手值：3.47s / −110°→585°（净 +695°）/ 6 点 stagger 0.167s**（`generic.xaml` L12406-12506） | 同上 | 待裁定：现值为已丢弃快照的遗产，与其留一个来源不明的值，不如二选一后按 UWP 重定 |
| T19 | 文本选区高亮 35% | `MetroColors::text_selection_tint` | `kanesumi-core/src/colors.rs` | UWP `TextControlSelectionHighlightColor` = `SystemControlHighlightAccentBrush` = **accent 100% 不透明**（`themeresources.xaml` L864→L282） | 同上 | **有意偏离候选**：accent 100% 叠在字形之下会压字，35% 是可读性与「看得出选中」的折中 —— 需一次真机确认后转 §二 正式登记 |
| T20 | ~~强调色档位派生与 OS 不一致~~ **已解决（2026-10-07）** | 旧：RGB 向白 lerp `[0.25,0.45,0.65]` / 向黑 lerp `[0.20,0.35,0.50]`；新：**HSV 明度缩放** Light1/2/3 = V×1.17 / ×1.56 / ×1.925、Dark1/2/3 = V×0.905 / ×0.689 / ×0.49；越界（V>1）取 **S′ = S×(2−V′)** | `kanesumi-core/src/accent.rs`（`LIGHT_FACTORS` / `DARK_FACTORS` / `scale_value`）+ `colors.rs` + `theme.rs` | OS 真算法为 HSV 明度缩放、越界后饱和度下降；暗色主强调色取派生亮档 | **本机 WinRT 真值**（`UISettings.GetColorValue`，见 `WINDOWS_RESEARCH_BACKLOG.md` §B4）：以 `#0078D4` 为例 OS = `#0091F8` / `#4CC2FF` / `#99EBFF` / `#0067C0` / `#003E92` / `#001A68` | **已落地 ①**：越界规则 `S′ = S×(2−V′)` 由 Light2 R=76、Light3 R=153 两点反推（精确命中）；`#0078D4` 六档的**明度 / 下限分量**与 OS 逐档吻合（回归 `uwp_value_tiers_match_os_on_0078d4`）。暗色主档改取 **Light1**（暮蓝 Light1 `#3982FF` 最大通道误差 17，优于 Light2 `#7FAEFF` 的 53，更近期望图 `#4A86F0`）；库级缺省同步改浅（`ColorScheme::default() = Light`、`MetroTheme::default()`）。**残留已知边界**：OS 生成色阶时还会调整**色相**（微软声明算法闭源），本实现保持色相，故中间分量（蓝档 G）最大偏差 33 —— 属有意接受的近似 |
| T27 | 滚动物理的三个时间量 | 起甩门限 **50 px/s**、单拍截断 **100 ms**、松手速度上限 **6000 px/s**（衰减 τ 0.3338 s 与停止阈值 30 px/s 有 WinUI 一手源，不属本项） | 起甩门限 `kanesumi-core/src/interaction.rs` `INERTIA_MIN_START_VELOCITY`；截断与上限 `kanesumi-element/src/scroll.rs` `MAX_TICK_MS` / `MAX_VELOCITY_PX_S` | 真机逐帧 offset 量测后改 `kanesumi-core/src/interaction.rs`；量法见 `docs/SCROLL_PHYSICS.md` §四 | 起甩门限：任务书取值（`w-comp-ref` 只给停止阈值 30）；截断：Qt 用丢帧、GTK 按真实时间积分，无等价口径；上限：Qt 2.5 mm/ms 伪输入门限换算后取整 | 临时：三个数都还没在真机上校准，不得当成设计口径 |
| T40 | 门户 `Response` 信号泵的积压上限 | **64** 条（`MessageIterator::for_match_rule` 的 `max_queued`） | `kanesumi-platform/src/linux_backend.rs` `ensure_portal_pump` | 同一进程同时挂着的门户请求数远超 64 时再评估；泵线程持续排空，上限只防「泵卡住时无限积压」 | 无一手源（zbus 参数，语义 = 队列上限） | 临时（2026-12-02 tp-b6b 登记）：真机并发开多个对话框后再定稿 |
| T41 | 老 X11 文本原子 `TEXT` / `STRING` 的字节编码 | 与 `text/plain;charset=utf-8` 同一份 **UTF-8** 字节 | `kanesumi-harness/src/clipboard.rs` `TEXT_MIMES`、`platform.rs` `send_request` | 按 ICCCM，`STRING` 语义是 ISO Latin-1、`TEXT` 是本地编码；目标要么按请求的原子转码，要么只保留 `UTF8_STRING` 并撤掉这两档 | ICCCM §2「TEXT/STRING 目标」（X.Org 规范原文） | 临时（2026-12-02 tp-b1b 登记）：本切片只求「老程序认得确有文本可读」；与 Xwayland 老程序互测后定稿 |
| T42 | 拖出跟手小图的上限与缺省样式 | 逻辑尺寸上限 **192×192**；缺省高 28、内边距 8；文本取首个文本项前 **24 字**；字宽按 7 px 估 | `kanesumi-harness/src/platform.rs` `DND_ICON_MAX_LOGICAL` / `DND_ICON_TEXT_CHARS` / `drag_icon_default` | 真机对比拖放图标在不同 DPI / 长文本下的可读性与遮挡面积后定稿；应用自绘 `DragIcon::Scene` 同样受 192 上限裁剪 | 无一手源（任务书只要求「大小上限登记临时值」） | 临时（2026-12-02 tp-b2b 登记）：缺省图只求「看得出在拖什么」，描边 / 底色取当前 MetroTheme，不做图标主题化 |
| T50 | 富文本合成斜切斜率 | `tan θ = 0.21`（≈12°），位图绕基线剪切 | `kanesumi-canvas/src/rich_text.rs` `OBLIQUE_SHEAR` | 字体栈自带斜体面时不用合成（`TextEngine::shape_line_styled` 优先真面）；合成斜率应与 GTK/Pango、Qt 的 oblique 对拍后定稿 | 无一手源（GTK/Qt 合成 oblique 同量级）；字体面事实取 ttf-parser `is_italic()` | 临时（2026-12-02 tp-c3b 登记）：对拍数字出来前不当正典 |
| T51 | 富文本删除线线位 | 优先 OS/2 `yStrikeoutPosition`；表缺失按 x-height 一半；x-height 也缺则 `0.35 × 字号` | `kanesumi-canvas/src/text.rs` `strikeout_position` | 线粗不在本项：下划线与删除线共用 `size × 0.06` 一条曲线（T32 口径）；线位最终以同字号 GTK/Qt 对拍定稿 | 字体文件自身的 strikeout 度量；末档 fallback 为视觉取值 | 临时（2026-12-02 tp-c3b 登记）：末档 fallback 无一手源 |
| T52 | 行内代码内衬与底色 | 左右内衬 **2 px**；底色 = 文字色 **12%** 不透明度 | `kanesumi-canvas/src/rich_text.rs` `CODE_PADDING` / `CODE_BG_ALPHA` | 内衬应对齐正典的间距令牌或正文调色板（淡色底令牌），而不是由文字色派生 | 无一手源（先按可读性取值；等宽面与底色应由主题令牌给出） | 临时（2026-12-02 tp-c3b 登记）：等主题提供「代码底」令牌后替换 |
| T53 | 文字覆盖率 sRGB 等效补偿的公式与背景假设 | `eq = (decode(bg·(1−c)+l·c) − decode(bg)) / (decode(l) − decode(bg))`，`bg = 1 − l`；`c′ = c + k·(eq − c)`；顺序 = 补偿 → gamma（按 luma 取 `gamma_eff`）→ contrast | `kanesumi-canvas/src/glyph_layout.rs` `srgb_equivalent_coverage` / `tune_coverage`；GPU 转写见 `kanesumi-harness/src/render.rs` `TEXT_SHADER`、`kanesumi-render/src/canvas_v2/shaders.wgsl.rs` | 片元里拿不到真实背景色，按 `1 − luma` 估（深字浅底 / 浅字深底两个方向自动相反）；若日后能拿到背景色或主题极性，应改按真实背景求 `eq` | Skia `SkScalerContext` luminance preblend 思路 + `docs/third_party/reports/tp-c4.md` §6 的线性光混合根因；数值由 tp-c4b 实测标定 | 临时（2026-12-03 tp-c4b 登记）：色块上（非纯浅 / 纯深底）的文字尚未单独对拍 |
| T54 | 补偿强度随物理 em 的收敛曲线 | 物理 em ≤ **16 px** 满量；**24 px** 起归零；中间 `1 − t²(3−2t)`（`t = (em−16)/8`） | `kanesumi-canvas/src/glyph_layout.rs` `srgb_compensation_for_size` | 24 px = 2× 下 12 pt，是 §112 fw1 六行表最小行；实测满量补偿让该行墨量 **+25.9%**，远超 ±2% 预算，故曲线只能在该行前归零 | 实测（tp-c4b）：1× 9 / 10.5 / 12 pt 墨量比 0.54–0.72 → 1.04–1.08；2× 六行输出逐字节不变 | 临时（2026-12-03 tp-c4b 登记，同日用户裁定守 §112）：与「1× 20 pt 墨量比 0.95–1.10」互斥 —— 归零点上移即破 §112；1× 20 pt 维持 0.788 / 0.824 记作已知缺口，两组数字见 `reports/tp-c4b.md` §3 / §4 |
| T55 | 高对比色板的唯一选择入口 | 环境变量 `KANESUMI_HC_PALETTE`：`black`（缺省）/ `white` / `1` / `2`，未知值回退 `black` | `kanesumi-harness/src/system_theme.rs` `theme_from_with_palette`；色板常量在 `kanesumi-core/src/high_contrast.rs` | GNOME / portal 只暴露 `contrast` 开关、不提供色板选择；正典 §Ⅵ-6 第 6 条定为「预置四套 Windows 色板，默认高对比黑，用户自定义暂不做」。等出现真实色板来源（系统主题文件 / 设置页）后改为常规优先级链 | 取证 §2.2（四套 `.theme` 原值）；正典 §Ⅵ-2 / §Ⅵ-6 | 临时（2026-12-03 tp-g2b 登记）：Override 入口只用于实机切色板验证与截图，**不是**面向用户的设置项 |
| T60 | 跨桌面性能门的判门阈值 | **frame p95 ≤ 同机 Ether 基线 × 2** | `scripts/cross_de_gate.py` `THRESHOLD_FACTOR` | 用户裁定（tp-a7 任务书原文「p95 超过同机 Ether 的 2 倍」）；本机没有可比对的 Ether 会话，基线未测 | 任务书 `docs/third_party/tasks/tp-a7-cross-de-gate.md` §4 | 临时：阈值仅登记，**本次未执行比较**（judge 显式打印 `skipped: Ether 基线未测`）；基线以 `<输出目录>/ether-baseline.json` 的 `frame_p95_ms` 提供 |
| T61 | 帧负载的注入方式（滚动长列表） | 由 gallery 的 `KANESUMI_GALLERY_DRIVE=scroll` 每帧向 `App::handle_input` 投 48 px 的 `Scroll`，12 秒后退出 | `kanesumi-gallery/src/main.rs` `drive::ScrollDriveApp` | 无头合成器里没有可用的无权限指针注入口（sway / KWin `--virtual` / mutter headless 无协议客户端；weston x11 后端的 XTEST 事件到不了客户端） | `docs/third_party/reports/tp-a7.md` §3 | 临时：门外的统一指针注入一旦可用，应改回门外注入以测「真输入路径」 |
| T62 | 跨桌面门的窗口与输出几何 | 应用起始 960×600（设置存档写入）；输出 1100×700 逻辑，2× 档为 2200×1400 物理 | `scripts/cross_de_gate.sh` `PHYS_W1`/`PHYS_H1`、`seed_settings` | 与 gallery 缺省窗口一致；加倍率只影响光栅化像素数 | — | 临时：真机矩阵定稿时按各桌面实际工作区重取 |
| T63 | 每个合成器的截图通道 | sway=grim（wlr-screencopy）、weston=Xvfb 整屏抓图（`weston-screenshooter` 在 llvmpipe 上全黑）、KWin=ScreenShot2 D-Bus、mutter=无通道 | `scripts/cross_de_shot.py`、`scripts/cross_de_gate.sh` `shot_*` | 无头跑法下各合成器能拿图的接口不同，没有统一协议（xdg-desktop-portal 的 Screenshot 需要会话与授权对话框） | 实测，见 `docs/third_party/reports/tp-a7.md` §3 | 临时：mutter 若要无头截图，需在 gnome-shell 侧放行或走 Screencast(pipewire)，另立任务 |
| T64 | 实机补验的指针 / 键盘注入通道 | sway/wlroots 用 `zwlr_virtual_pointer_v1` + `zwp_virtual_keyboard_v1`；KWin 用 `org_kde_kwin_fake_input`（含 `authenticate`）；两家都不用 ydotool | `scripts/field/wl_inject.py`（手写 Wayland 线协议，无外部依赖） | — | 实测：sway 头less 广告这两个协议；KWin `--virtual` 广告 fake_input v6；ydotool 要走 root 的 `/dev/uinput` 与 ydotoold，会打到在用会话，本书禁用 | `docs/third_party/reports/tp-a8.md` §二 | 临时：这是**测试专用**通道，不进产品路径；若日后有统一输入注入方案应改用它 |
| T65 | 无头 sway 的 seat 能力 | 必须由脚本常驻一个虚拟键盘（`wl_inject.py hold`），seat 才有 `KEYBOARD` 能力 | `scripts/field/run_all.sh` `kbd_hold` | — | 实测：`WLR_LIBINPUT_NO_DEVICES=1` 下 `wl_seat.capabilities(0)`，客户端没有键盘焦点 → 收不到 `wl_data_device.selection`，GTK4 读剪贴板恒为空 | `docs/third_party/reports/tp-a8.md` §二.3 | 临时：真会话里由桌面提供 seat，不需要这一步 |
| T66 | GTK4 探针的选择读写时序 | 读选择前等 1.2 s；写选择每秒重试，直到收到一次真实输入事件（serial 有效） | `scripts/field/gtk_probe.py` | — | 实测：`read_text_async` 在 selection 事件到达前直接报 `Cannot read from empty clipboard`；wlroots 拒收 `set_selection(serial=0)`（源码 `wlr_data_device.c` 校验「serial was never given to client」） | `docs/third_party/reports/tp-a8.md` §二.3 | 临时：只是测试脚本的等待策略，不是产品约定 |
| T67 | Gallery 文本框的注入坐标 | 窗口几何 + 边线 1 + 标题栏 28 + 内容 (16, 166) + 文本框半高 30 | `scripts/field/run_all.sh` `textbox_point` | — | 布局常量来自 `kanesumi-gallery/src/app.rs`（`PAD`/`CTRL_Y0`）与 `kanesumi-harness/src/client_chrome.rs`（`titlebar_h 28`、边线 ≥1px） | 实测坐标与截图一致（Input 页文本框中心） | 临时：gallery 布局一改就失效，届时按新常量重取 |
| T68 | 拖放对拍的 GTK4 源内容 | uri-list = `file:///tmp/kanesumi-field.txt`、纯文本 = `GTK拖出文本`；窗口 520×260、源卡在左、目标卡在右 | `scripts/field/gtk_probe.py dnd`、`scripts/field/run_all.sh` `item_b2` | — | 用自写 GTK4 客户端代替 nautilus：nautilus 的图标位置不稳、无法稳定脚本化；uri-list 的协议路径与文件管理器一致 | `docs/third_party/reports/tp-a8.md` §三 b2 | 临时：真机用 nautilus 实拖归 MANUAL |
| T69 | 组合动作（先拖标题栏、再拖右下角）的坍缩判据 | 结果宽 < 500 或高 < 100 记为「坍缩」 | `scripts/field/run_all.sh` `item_a2_sway` | — | 实测：干净状态下同一缩放请求得 1018×611；先拖动一次后再缩放会掉到 1×1（sway 无头、真实注入） | `docs/third_party/reports/tp-a8.md` §三 a2 | 临时：判据是本轮观测取的阈值，缺陷定性归 L1（`platform/csd.rs` + configure 尺寸换算） |
| T70 | 运行时资源查找顺序（L4） | `KANESUMI_I18N_DIR`｜`ETHER_I18N_DIR`（别名）→ `/usr/share/kanesumi/i18n` → `/usr/share/ether/i18n` → crate 内置资源 | `kanesumi-i18n/src/lib.rs` `RUNTIME_ROOT` / `RUNTIME_DIR` / `SYSTEM_DIR` | 用户 2026-12-02 裁定；Ether 根是兼容层 | 用户裁定 + 架构 §3 来源优先级 | 临时（tp-d2 登记）：Ether 侧迁到 `/usr/share/kanesumi/` 后可删兼容根，删前须有跨仓确认 |
| T71 | 资源包 `VERSION` 校验粒度（L4） | 只比 `major.minor`；`/usr/share/kanesumi/VERSION` = crate 版本（现 `0.1.0`），补丁号漂移不告警 | `kanesumi-i18n/src/lib.rs` `version_diag_at`；`packaging/kanesumi-runtime/*` | 资源是数据、格式由主次版本界定；不匹配只写诊断、照常加载 | 任务书 tp-d2 第 3 条 | 临时（tp-d2 登记）：资源格式定型（0.2 起）后复核是否改为精确匹配 |
| T72 | 字体依赖只声明不打包（L4） | Arch `noto-fonts` + `noto-fonts-cjk`；deb `fonts-noto-core` + `fonts-noto-cjk`；包内不含任何字体文件 | `packaging/kanesumi-runtime/PKGBUILD`、`debian/control` | 字体是发行版职责，运行时包只声明依赖 | 任务书 tp-d2 第 1 条；普查 B2-9 / E5-1 | 临时（tp-d2 登记）：硬依赖是否改 `Recommends`，待 Debian/Arch 打包策略确认 |
| T73 | 资源包版本与 crate 同号（L4） | PKGBUILD `pkgver` = deb changelog 版本 = `kanesumi-i18n` crate 版本（`0.1.0`），Arch 构建时校验不一致即失败 | `packaging/kanesumi-runtime/PKGBUILD` `_check_version` | 包与库同版发布，避免资源与代码错配 | 任务书 tp-d2 第 3 条 | 临时（tp-d2 登记）：首次正式发布前确认资源包是否独立版本线 |
| T74 | deb 配方未实跑（L4） | `debian/{control,install,rules,changelog,copyright,source/format}` 已写，未在本机执行 `dpkg-buildpackage` | `packaging/kanesumi-runtime/debian/` | 在 Debian 13 上跑 `dpkg-buildpackage -us -uc -b` 并用 `dpkg -c` 核对清单 | 任务书 tp-d2 验收 | 未验证（tp-d2 登记）：Arch 机无 dpkg 工具，须 Debian 机器补跑 |
| T75 | 大字号区（物理 em ≥ 24 px）文字浓度 | `gamma_large = 1.37`、亮度系数 `−0.64`（`gamma_eff = 1.37 · (1 − 0.64 · (luma − 0.5))`），contrast 沿用 0.2；16–24 px 与小字号档按 T54 同一条 smoothstep 过渡 | `kanesumi-canvas/src/glyph_layout.rs` `TextRenderTuning::default` / `gamma_for`；GPU 逐顶点（harness `TextVertex.tune.y`）/ 逐实例（canvas_v2 `p.y`）携带 CPU 预算值 | 只对拍了 Noto Sans SC 六行 × 深字浅底 / 浅字深底两种纯色底；色块底、其他字体、其他字号未单独量 | Windows DirectWrite（D2D 192 DPI、灰度抗锯齿、默认渲染参数，wght 轴取值）六行对拍 + contrast 0.2 下 gamma × 系数联合扫描；Ether `DECISIONS_2026-12-04` §1 | 实测标定（2026-12-04）：浅色六行 0.988–1.006、深色 0.978–1.021；数据与复现 `docs/research/dwrite_ink_2026-12-04.md` |
| T76 | 浅字深底的覆盖率减薄量（方案 B） | sRGB 等效补偿差值为负时乘 0.4，再按 T54 的字号权重应用。物理 em ≤ 16 px 用全权重，16–24 px 衰减，≥ 24 px 补偿归零 | `kanesumi-canvas/src/glyph_layout.rs` `COMP_THINNING_SCALE`；harness 与 canvas_v2 的 WGSL 同步使用 | 标定取 Noto Sans SC 与纯黑底；其他字体、色块底未单独量 | 96 DPI DirectWrite 灰度样张；Ether `DECISIONS_2026-12-04` §2 | 实测标定（2026-12-04）：15 / 14 / 12 px 墨量比分别为 1.001 / 1.000 / 0.984。参 `docs/research/dwrite_ink_2026-12-04.md` §方案 B |
| T77 | ListView / GridView 未完全复用 ItemsRepeater（de-a5） | ListView 复用底层 `MetroRepeater` 与 `MetroScrollView`，但有自己的实现窗口与项生命周期；GridView 的实现窗口单独计算；项离开视口即销毁、滚回时重建模板；只支持定高项 | `kanesumi-controls/src/list_view_control.rs` | 与 `ItemsRepeater` 共用一套虚拟化窗口与项回收（WinUI 2 ListView 建在 ItemsStackPanel 上，Kanesumi 的对应物是 ItemsRepeater） | de-a5 任务书「复用 ItemsRepeater 的实现与滚动」；复核记录 `docs/elegance/reports/de-a5.md` §十二 | **按现状合入**（Ether `docs/DECISIONS_2026-12-04.md` §7）；收敛时机待定，项回收与变高项一并做 |
| T80 | 导航 pane 收起态放大镜按钮尺寸 | 宽 = `CompactPaneLength`（48）、高 = 搜索行高 40 | `kanesumi-controls/src/navigation_view.rs` `search_button_rect` | 取 `NavigationView` 收起态搜索按钮模板的实际尺寸 | 一手源只给 `NavigationViewAutoSuggestBoxMargin = 10,0,16,0` 与 `TopPaneAutoSuggestBoxPresenter MinWidth=48`（themeresources L6045、generic.xaml L19982），未见收起态按钮模板尺寸 | 临时（de-a3 登记）：按图标栏列宽 × 行高放行，待真机 / 模板取数后转正式 |
| T81 | 导航「设置」项图标 | 文本字形 `⚙`（16 px） | `kanesumi-controls/src/navigation_view.rs` render footer | WinUI `Settings` 项用 Segoe MDL2 `E713` 设置字形 | WinUI `NavigationView` SettingsItem 模板（`E713`）；本库 L0 字形集尚无该枚（`GlyphName` 只有 16 枚） | 临时（de-a3 登记）：字形集补 Settings 后替换；不得把 `⚙` 当成 Kanesumi 图标正典 |
| T82 | 导航返回键图标 | L0 `ChevronLeft`（16 px） | WinUI `NavigationBackButton` 的 `E72B`（Back 箭头，FontSize 16） | `NavigationBackButton_rs1_themeresources_v1.xaml`：40×40、FontSize 16、Content `E72B`；本库 L0 字形集无返回箭头 | 临时（de-a3b 登记）：字形集补 Back 后替换 |
| T83 | 导航展开箭头的旋转动画 | 收起 `ChevronDown` / 展开 `ChevronUp` 状态切换，无过渡 | rs1 L568–574：100 ms，角度 0→180° | `NavigationView_rs1_themeresources_v1.xaml`：`ExpandCollapseRotateExpandedStoryboard` Duration 0:0:0.1；`Scene` 无旋转变换，几何 glyph 只能整枚切换 | 临时（de-a3b 登记）：补 Scene 旋转或按角度自绘三角后照抄 100 ms |
| T84 | Gallery 页边距 | 宽 / 中档左右 24（`PAGE_PAD` / `PAGE_PAD_WIDE`）；窄档 14（`PAGE_PAD_NARROW`） | `kanesumi-gallery/src/page.rs` | XCG 1.1.1.0 真机：宽 / 中档 24、窄档 ≈ 14（125% 下 UIA 18 物理 ÷ 1.25） | 2026-12-07 真机采样 `docs/research/xcg_1.1.1.0/SAMPLING_2026-12-07.md` §二；UIA 盒子见同目录 `L-wide-cat-commanding.uia.tsv` / `L-mid-allcontrols.uia.tsv` | **真机采样值**（dg-9 改写出处）：原值「宽档 56」来自 Win11 一代 WinUI Gallery，作废；采样只有 125% 一档缩放 |

| T89 | HyperlinkButton 的前景档 | 常态 `colors.primary`、悬停 `colors.primary_hover`、按下 `colors.primary_pressed` | `kanesumi-controls/src/hyperlink_button.rs` `foreground` | Win10 `HyperlinkButtonForeground*` 的 OS 字典真值 | `docs/UWP_PRIMARY_SOURCES.md` 的 OS 字典表只有 `HyperlinkButtonBorderThemeThickness = 0` 与 `HyperlinkButtonPadding = 0,6,0,7`，无前景键；WinUI 2 仓内只有非 v1（Win11 一代）字典 | 临时（dn-2 登记）：按 Button v1 状态逻辑取 accent 派生档；取到 Win10 字典后复核或转正 |

> **已消除的临时项**（保留在此作为历史，避免再次被误认）：
> - 「省略号未启用、超长文本硬裁切」——2026-09-22 已改默认 `Ellipsis` 并补 `label/paragraph`。
> - 「强调色无法派生 Light/Dark 档、控件 hover 不变色」——2026-09-22 已由 `Accent` 补齐。
> - 「只有一套暗色常量、无亮色」——2026-09-22 已由 `MetroColors::{dark,light}` 补齐结构（数值见 T3~T5）。
> - 「InfoBar / InfoBadge 内联四个状态色（且只有暗色版）」——2026-09-22 已由 `StatusColors` 令牌化，
>   数值取自 WinUI 3 开源仓；语义色随方案变、不随 accent 变。
> - 「控件里散着颜色字面量与魔法 alpha」——2026-09-22 已全部迁到令牌（M1-2），并由
>   `kanesumi-controls/tests/token_discipline.rs` 静态守住（M1-3）；无源取值转为 T12~T16 登记。
> - 「InfoBar 图标方块写死白字」——2026-09-22 改为 `Color::most_readable_on`（恒 ≥4.58:1），
>   白字画在暗色成功绿上只有 1.9:1 的问题不复存在。
> - 「浅叠族 15% / 25%」——2026-09-22 一手源证明是「笔刷名对、百分比错」（真值 Secondary 5.9%、
>   Tertiary 3.9%，且按下比悬停更淡），两个令牌删除、消费者改用 `hover_tint`/`press_tint`/`subtle_tint`。
> - 「列表行悬停 30%」——一手源证明 UWP 用 `ListLow`（10%）；30% 出自一个**从未被引用的** Win8 遗留键。
> - 「按下 tint 22%」「BaseMediumHigh 90%」「BaseMediumLow 35%」「ComboBox 聚焦衬底 24% + 边框」
>   「输入框悬停边框 ×90%」「弹窗收起 0.26s」——均于 2026-09-22 被一手源更正，见 `UWP_PRIMARY_SOURCES.md` §Ⅱ。
> - 「强调色档位派生与 OS 不一致」（T20）——2026-10-07 改按 Win10 HSV 明度缩放模型，
>   `#0078D4` 六档的明度 / 下限分量与 OS 真值对齐；同时库级缺省方案改浅色。

---

## 二、有意偏离正典 / UWP 的登记

偏离**不是错误**，但必须写明理由，否则半年后会被当成笔误改回去（`PORT_ROADMAP.md` §Ⅰ 已提出此风险）。

| # | 偏离 | 理由 |
|---|---|---|
| D1 | `on_accent` 不用「相对亮度 > 0.5」阈值，改取黑/白对比度大者 | 固定阈值在中等亮度 accent 上不达 WCAG 4.5:1（青绿 `#00897B` 白字仅 4.36:1）。取大者已证明覆盖全部亮度恒 ≥4.5。 |
| D2 | 焦点描边由 accent 派生，而非固定的 Dock 指示线色 | 单一强调色是正典 §Ⅲ.3 的支柱；焦点色若独立于 accent，换 accent 就会「一屏两色」。 |
| D3 | 暗色遮罩用黑 70%，而非 UWP dark 的白 60% | Ether 的 `surface` 与 `background` 只差一档，白洗会让背景比对话框更亮，层次倒挂（参 `CONTROL_SPEC.md` §9 + `VISUAL_ISSUES.md` V9）。 |
| D4 | 圆角默认 `Square`，不用 UWP 的 `ControlCornerRadius=4px` | 正典 §Ⅲ.1「直角」；UWP 默认圆角属 Fluent 残留。 |
| D5 | 不搬「依赖属性 / 附加属性」体系 | Rust 侧代价大于收益；只借其「失效传播」语义（参 `docs/REFERENCE.md` §Ⅴ）。 |
| D6 | 正典不再规定「OLED 纯黑底」，改为「深浅两套并列方案」 | 原表述把**暗色方案的一个取值**写成了语言级规则 —— 纯黑是暗色模式的说法，浅色模式另有其道。文档局限已修正（`KANESUMI_DESIGN.md` §Ⅲ.3，2026-09-22）。 |
| D7 | 「单一强调色」限定为**非语义**配色；语义状态色另成一组 | 维护者裁定（方案 B）。语义色与强调色是两类东西：InfoBar 用强调色表达「错误」，才是真正的不成熟。WinUI 的 `SystemFillColorAttention` 亦绑定 accent —— attention 归 accent，success/caution/critical 归语义色。 |
| D8 | ProgressBar 错误态**保留错误色指示条**，而非 UWP 的「把指示条 Opacity 归零」 | 一手源：UWP 的 `Error` 状态只隐藏指示条（`generic.xaml` L12228-12235），在桌面上「进度条突然消失」比「变红」更难判断。取值 `StatusColors::error_fill`（Kanesumi）。 |
| D9 | SwipeControl 提供内置 Danger 色与**鼠标悬停**反馈 | 一手源：UWP `SwipeItem` 无危险底色（靠调用方自赋 `Background`）、`PointerOver` 是空状态、`Pressed` = 中性 40%。本库面向桌面鼠标：需要可点的危险色与悬停可辨性。**遗留**：Danger 底与 `on_surface` 对比度仅 3.2:1，待真机定夺。 |
| D10 | 暗色下**不采用**「聚焦文本框变纯白底」 | 一手源：UWP 暗色 `TextControlBackgroundFocused` = `#FFFFFFFF`（并把 `RequestedTheme` 切 Light），其占位笔刷随之用「黑 40%」。这与 Kanesumi 的深底空间语言冲突（参 SD §II/§III），故保留暗底暗字，`placeholder_focused_opacity` 亦不照抄（T16）。 |

---

## 三、维护者待裁定

> 2026-09-22 复检：**T1 已随正典修正解除**（「纯黑」不再是语言级规则）；**T8 已消除**（按角色拆名）。
> 2026-09-22 M1 收官复检：新增 T12~T16 均为「机制已对、数值待权威值或实测」的类型，不阻塞路线。
> 2026-09-22 **一手源取证复检**（Windows 侧取到 OS UWP 字典与 WinUI 2.x 源码字典，见
> `UWP_PRIMARY_SOURCES.md`）：**T4/T5/T11/T12/T13/T14 六项结案**（两项改判为有意偏离 D8/D9、
> 两项因令牌删除而消失、T5 按权威值落地），**T16 拆出「白纸行为」这一前置裁定**，
> **新增 T17/T18/T19**（按压下沉无一手依据、ProgressRing 时长与角度、选区高亮 35%）。
> 仍属真缺口的只有 **T13 遗留（危险底对比度 3.2:1）与 T15（亮色轨道 2.7）**，各需一次真机确认。

1. **T2（已结）**：`theme.toml` 缺失时的回退强调色 —— 已由 Ether 裁定 §M-87 定为暮蓝 `#2D6FE0`（2026-10-06 落地，`Accent::DEFAULT_HEX` 与 Chorus `Theme::default()` 一致）。
2. **T9**：焦点描边改用 accent 派生档后，是否需要一次真机视觉确认再定稿？
3. **T13 / T15**：SwipeControl 危险项的文字可读性、亮色 ProgressBar 轨道与指示条的分辨度 ——
   两条都需要一次真机确认；`colors.rs` 与 `status.rs` 的自检已把下界钉住，改值时会立刻有测试反馈。
4. **T16 前置**：是否接受 UWP 的「聚焦文本框变纯白底」？接受则占位笔刷照抄「黑 40%」，
   不接受则把本库的暗底暗字与 0.7 档正式登记为有意偏离（D10 已先行记录）。
5. **T18**：ProgressRing 二选一 —— 沿用现存 2.0s/900°（已丢弃快照的遗产），
   还是改按 UWP OS 一手值 3.47s / −110°→585° / 6 点 stagger 0.167s。
   后者不只是调参，还要把「单弧旋转」改成「6 点」结构，属 M6 范畴。
6. **T17**：M6-1 的按压反馈是走 UWP 的**缩小+倾斜**，还是保留本库计划的「Y 下沉」？
   前者有语义依据、无时长；后者有观感预期、无任何依据 —— 无论选哪个都要登记。
| T85 | Gallery 命令条的位置 | 页内条（示例文本下方），随选区出现 / 收起 | `kanesumi-gallery/src/pages/migrated.rs` `command_bar` | WinUI `TextCommandBarFlyout` 浮在选区上方 | 浮层弹层会吞掉「点文本清选区」的那次点击（元素树外点整次吞掉），无法复现「点回文本即关」 | 临时（dg-3a2 登记）：行为等价、定位不等价；弹层定位待命令条进控件后按选区矩形摆放 |
| T86 | Gallery 控件卡尺寸与间距 | 卡 345 × 140；内边距 12；图标 36（内边 12）、标题起于 x 64；说明最多 4 行、末行省略；项壳外边距 4 + 间距 16 = **视觉 20**（步进 365 / 160）；无描边、无状态徽标 | `kanesumi-gallery/src/cards.rs` `CARD_W` / `CARD_H` / `CARD_GAP` | XCG 1.1.1.0 真机卡片（宽 / 中档两列、345 定宽） | 2026-12-07 真机采样 `docs/research/xcg_1.1.1.0/SAMPLING_2026-12-07.md` §二 + `L-wide-allcontrols.uia.tsv`（431 × 175 物理 ÷ 1.25 = 345 × 140） | **真机采样值**（dg-9 改写）：真机窄档单列卡会拉满可用宽（`L-narrow-allcontrols` 697 × 150 物理），本仓仍固定 345 × 140（任务书 §五-1 定值）；差异记在 `docs/elegance/reports/dg-9.md` §五 |
| T87 | 目录卡底色令牌 | 浅 `#F4F4F4` / 深 `#1D1D1D`；高对比取 `button_face`（`MetroColors::card_fill` / `ThemeColor::CardFill`） | `kanesumi-core/src/colors.rs`；消费点 `kanesumi-gallery/src/pages/home.rs` 的 `GridView::with_item_fill` | XCG 1.1.1.0 真机卡片底色 | 采样 §二（浅 / 深两套截图逐像素取样）；与既有令牌都不同值：`surface` #F2F2F2 / #171717、`surface_variant` #F0F0F0 / #333333 | **真机采样值**（dg-9 新增令牌）：只有 125% 一档缩放，未在 100% / 150% 复核 |
| T88 | Gallery 横幅底与标题色 | 横幅底固定 `#262626`；标题固定白 `#FFFFFF`（46 pt 细体）；拼贴整体下移 56 让出标题行 | `kanesumi-gallery/src/pages/home.rs` `banner_base` / `banner_title_color` | XCG 1.1.1.0 横幅是一张位图照片（电脑屏幕 / 人物合影），白色 Header 级标题压在左上 | 采样 §二 + 截图 `L-wide-allcontrols.png` / `L-wide-whatsnew.png`；本仓没有该照片的授权资产 | 临时（dg-9 登记）：照片替身为「中性深底 + dg-6 元素树拼贴」，白标题必须有深底才可读；待授权资产或用户裁定后替换 |

| T89 | Reveal 聚光灯的锥形衰减曲线与距离归一化 | 内锥→外锥按**角度线性**插值；衰减距离按「横向半径 / 外锥半径」归一化（0 = 光心，1 = 外锥边），`SpotLight.Direction=(0,0,-1)`、二次衰减 0 | `kanesumi-canvas/src/reveal.rs` `Spotlight::intensity` | Windows.UI.Composition `SpotLight` 的公开语义：`1/(constant + linear·d + quadratic·d²)`，锥间颜色/强度插值；曲线与 `d` 的单位在闭源合成器里 | 一手源只给系数（`docs/research/reveal/README.md` §一/§五），**公式形状与归一化未在源中** | 临时（rl-1 登记）：按逻辑像素直算 `1/(1+3·128)≈0.0026` 会让光不可见，故归一化；待 Windows 真机采样后转正或改 |
| T90 | 窗口失活关 Reveal 光 | 失活（`WindowActive=false`）时状态机强制关光 | `kanesumi-harness/src/reveal.rs` | Reveal 在失活窗口里无光（设计预期） | **未在源中**：Reveal 三个组件都不监听 `Activated`（`docs/research/reveal/README.md` §七） | 临时（rl-1 登记）：任务书 §三-3 要求「失活关光」；待 Windows 真机确认后转正 |
| T91 | 悬停 / 按下底光的作用控件 | 只照亮指针所在的那条 `RevealFill` 命令（`rect.contains(pointer)`）；嵌套控件会同时亮，按下拖出控件光即断 | `kanesumi-render/src/cpu_raster.rs`、`kanesumi-render/src/canvas_v2/shaders.wgsl.rs`、`kanesumi-canvas/src/scene.rs` | 一手源每个 `RevealBrush` 自带一盏 `RevealHoverLight`（`RevealBrush.cpp` 的 `internalHoverLight`），只有被悬停的控件亮 | 源里没有「全窗一盏底光」的等价物；本仓没有逐控件光对象 | 临时（rl-1 登记）：用指针矩形包含近似，待 rl-2 接控件时若嵌套场景不成立再改逐控件光 id |
| T92 | Flyout 面板的材质 / 内容滚动 / 触摸最小宽 / 普通四向对齐 | 纯色 `surface` + `Elevation::FLYOUT`；内容超高裁剪（不内建滚动）；未接 `FlyoutThemeTouchMinWidth 240`；普通四向按交叉轴居中 | `kanesumi-controls/src/flyout.rs` `MetroFlyout` | v1 的 `FlyoutPresenterBackground`（contract7 = 亚克力 `AcrylicBackgroundFillColorDefaultBrush`，否则 `SystemControlBackgroundChromeMediumLowBrush`）、内容外包 `ScrollViewer`、`FlyoutThemeTouchMinWidth 240`；普通四向的对齐文档未写（*EdgeAligned 变体说明普通变体不贴边） | `FlyoutPresenter_themeresources_v1.xaml`；`docs/research/2026-09-22_uwp_constants.md` §2.12；`FlyoutPlacementMode` 文档只列方位 | 临时（dn-3 登记）：纯色沿用本库弹层底座（与菜单同底）；裁剪替代滚动；触摸最小宽与 `Auto` 方位未接；四向居中待真机核对 |
| T93 | AppBar 主题尺寸档 | `AppBarThemeMinHeight = 56`、`AppBarThemeCompactHeight = 40`、`AppBarButtonContentHeight = 16` | `kanesumi-controls/src/app_bar_button.rs` `APP_BAR_*`；`app_bar_separator.rs` 同 | Win10 OS 字典 `themeresources.xaml` 的 `AppBarTheme*` 三键 | `AppBarButton_themeresources_v1.xaml` 只引用不定义；`docs/UWP_PRIMARY_SOURCES.md` 未收这三键。现取值来自 v1 时代 RS1 主题字典 `Materials/Reveal/RevealBrush_rs1_themeresources_v1.xaml:623-625`（16 / 56 / 40），不是 AppBar 自身字典 | 临时（dn-1a 登记）：取到 Win10 OS 字典或 WinUI 2 v1 的 AppBar 字典后复核；若值不同，改 `APP_BAR_*` 并同步 §65–§67 |
| T94 | AppBar 按钮 Reveal 边框光色 | `RevealBrush::Transparent`（底透明 + 主题默认光色）近似 `TransparentRevealListLowBorder` / `HighlightTransparentRevealBorder` | `kanesumi-controls/src/app_bar_button.rs` `render_chrome`；`app_bar_toggle_button.rs` 同 | `Materials/Reveal/RevealBrush_rs2_themeresources_v1.xaml:293-311` 的 `SystemControlTransparentRevealListLowBorderBrush` / `SystemControlHighlightTransparentRevealBorderBrush` | `crate::reveal_style::border` 只吃统一主题光色，不能按刷指定 ListLow / Highlight 光色；`SceneCommand::RevealBorder` 的 `light_color` 是每命令一个 | 临时（dn-1a 登记）：待 reveal_style 支持逐刷光色后按 §9.2 表转正；当前只影响悬停 / 按下时边框光的色相，不影响底光 |
| T95 | 品牌标识的白色背板 | `assets/branding/kanesumi.svg` 画布最底层铺一块 64×64 纯白矩形，标识本体（`#1A1A1A` 矩隅 + `#E57812` 橙块）压在上面；`kanesumi.png` / `kanesumi-favicon.png` 由该 SVG 重出 | `assets/branding/kanesumi.svg`；`scripts/install-gallery-desktop.sh` 装到 `hicolor/scalable/apps/org.ether.gallery.svg` | 无（品牌资产不经 Windows 一手源；用户 2026-12-09 现场裁定） | 图标文件自身不带主题，宿主的任务栏 / 面板 / README 背景色不可知；标识本体近黑，暗底上不可辨 | 临时（用户裁定）：若日后拿到「暗底专用反色变体」再按主题出两版；当前单版白背板，浅底上背板与背景同色，视觉无副作用 |
