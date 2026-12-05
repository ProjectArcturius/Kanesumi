# Gallery 对照 WinUI 2 Gallery · 差距、难点与分期（2026-12-04）

> 上位：`docs/DEFAULT_ELEGANCE_PLAN.md`。本文是调度者（Claude）的规划稿：对照证据、根因分层、难点、
> 分期与任务书索引。实现由用户手动派工（Saiku）。改结论要用户点头。

## 〇、结论

**Gallery 本身是最大的短板，控件库反而不是。** 元素树里已有 97 个 Widget（含 NavigationView、
Expander、InfoBar、TeachingTip、TreeView、TabView 等），Gallery 只展示了约 18 个；而且 Gallery
**没有用元素树**：`kanesumi-gallery/src/app.rs` 4756 行，是旧即时模式 `App` + `Scene`，
手写 `Rect::new` 80 处（app.rs 59 + gallery_shell.rs 21）。这带来两个后果：

1. de-a1（默认样式层）、de-a5（ListView）这些「默认即优雅」的成果**在 Gallery 上一处都不生效**，
   Gallery 看起来廉价的原因与 Ncrust 一样：处处手摆。
2. Gallery 没有在用第三方开发者要用的 API（`TreeApp` + 元素树），起不到 WinUI Gallery
   「照着抄就对」的作用。

所以主线是：**把 Gallery 按 WinUI 2 Gallery 的信息架构重建在 `TreeApp` 上**，重建过程中暴露的
控件缺陷另立修复卡；控件库缺口按真实应用的需要补。

## 一、对照证据

同一逻辑窗口 960×630。Kanesumi = 离屏 2×（gallery-win10 工作树，含今天 codex 的新侧栏）；
WinUI = 本机 XAML Controls Gallery 1.2.26（标题「WinUI 2 Gallery」，SDK 2.8，Windows 125%），
用 `winui2gallery:/item/<控件名>` 协议直跳控件页后截窗。

- 截图（持久）：t14p Arch `~/.local/state/kanesumi/cmp-20261204/`（Kanesumi 9 页亮色 2×）；
  WinUI 四张与取图脚本见 `docs/research/gallery_gap_2026-12-04/`。
- **注意**：本机 WinUI 2 Gallery 跑的是 Version2（Win11 Fluent，圆角）资源，**只能拿来比结构、
  尺寸、间距、密度**；Win10 的颜色 / 圆角 / 边框真值仍以 Windows SDK 10.0.26100
  `generic.xaml` / `themeresources.xaml`（OS 字典）为准。

### 1.1 信息架构

| | WinUI 2 Gallery | Kanesumi Gallery |
|---|---|---|
| 侧栏 | 汉堡键 + 返回键 + 搜索框（AutoSuggestBox）；Home / All controls；13 个分类，**可展开**到约 80 个控件项，每项有图标；Settings 在底 | 8 个平铺分类；无搜索、无返回、无汉堡键；pane 顶部重复品牌字「Kanesumi」（标题栏已有） |
| 粒度 | **一个控件一页** | 一个分类一页，页内手拼几个控件 |
| 控件页 | 标题 + 说明 + 文档链接；若干 **ControlExample**：小标题、示例卡（底色 + 描边）、右侧选项 / 输出区（如「Disable button」勾选）、可展开的 **Source code** | 分节标题 + 分隔线，控件直接摆，无示例卡、无可调选项、无源码 |
| 首页 | Hero + 快捷链接 + What's New（带 New / Updated 徽标的卡片网格） | 8 张分类卡 |
| 全局 | 无 | 每页底部都有「计数 0 · 右键任意位置试试 / 点我 +1」演示残留 |

### 1.2 覆盖

- 库里有、Gallery 没展示（约 30 个）：Expander、InfoBar、InfoBadge、TeachingTip、ToolTip、TreeView、
  TabView、BreadcrumbBar、PipsPager、PagerControl、RatingControl、PersonPicture、ColorPicker、
  CalendarView、CalendarDatePicker、SplitButton、DropDownButton、RadioButtons、MenuBar、MenuFlyout、
  ContextMenu、CommandBarFlyout、SwipeControl、ParallaxView、AnimatedIcon、TwoPaneView、
  RichTextBlock、SelectableText、Table、ContentDialog（只在按钮里间接出现）、NavigationView（壳自己都没用它）。
- 库里没有（对照 WinUI 2 Gallery 目录）：ToggleButton、HyperlinkButton、RepeatButton（只在 NumberBox
  内部）、ToggleSplitButton、AppBarButton / AppBarToggleButton / AppBarSeparator / **CommandBar**、
  DatePicker / TimePicker、FlipView、通用 Flyout、ListBox、SemanticZoom、RelativePanel / Canvas /
  VariableSizedWrapGrid / Viewbox；GridView 在 `oc/de-a5` 待合。
  媒体 / 墨迹 / WebView / Lottie 不在 Kanesumi 范围（浏览器另有 `BROWSER_PLAN`）。

### 1.3 视觉缺陷（逐条带位置）

| # | 现象 | 根因 | 层 |
|---|---|---|---|
| V1 | 亮色下 ToggleSwitch 关态**看不见滑块**（白点落在白底上） | `kanesumi-controls/src/switch.rs:415` 滑块四态恒 `Color::WHITE`；UWP 关态 `ToggleSwitchKnobFillOff` = BaseMediumHigh（`themeresources.xaml` L521），开态才是 ChromeWhite（L525） | 控件 bug |
| V2 | ComboBox / 下拉按钮触发器在 #F9F9F9 页底上几乎不可见；同页 TextBox 却有边框 | `dropdown_menu.rs` 注释「Kanesumi 铁律：无边框，故无 border 命令」；UWP `ComboBoxBorderThemeThickness` = 2、`ComboBoxBorderBrush` = BaseMediumLow（L122 / L675） | **待裁定**（见 §六-3） |
| V3 | 同页按钮高 38、下拉框高 32，一行里高低不齐 | Gallery 手写槽高；框架 `MetroButton::measure` = 行高 22 + 11 = 33（WinUI 32） | Gallery 手摆 + 字号口径（§六-4） |
| V4 | 「邮件 / 日历 / 人脉」三等分居中 + 下划线，不像 Pivot | Gallery 用了 `MetroTabRow::with_app_tabs`；库里有 `TabRowKind::Pivot`（24 Light、按内容定宽、左对齐） | Gallery 选错形态 |
| V5 | 结构页列表是灰方块占位图标；磁贴页「下一页」左边一个空白按钮；进度环过小；NumberBox 值为空 | Gallery 演示数据 / 手摆 | Gallery |
| V6 | 左缘不齐：控件页列表比分节标题缩进 24；编辑器页标签缩进 32；窗口页按钮是白底描边、别处是灰底 | Gallery 手摆 | Gallery |
| V7 | 分类卡箭头用实心三角（像播放键）；卡内图标 16、卡高 64，无悬停 | Gallery | Gallery |
| V8 | 图标语义错（「输入」用 ⌘；结构与磁贴同图；设置图标随宿主主题在「工具」与「齿轮」间变） | Gallery 选名 + 宿主图标主题不一致 | Gallery + de-ap1 `IconSource` |

## 二、根因分层

1. **结构性（最大杠杆）**：Gallery 不在元素树上 → 所有默认值失效、所有几何手摆、难以扩页。
2. **内容模型**：按分类拼页 → 新控件只能挤进已有页，覆盖率上不去，也没有「示例 + 选项 + 源码」的范式。
3. **控件缺陷**：V1（及重建中会陆续暴露的）是框架 bug，所有应用都受影响。
4. **控件缺口**：§1.2 第二条。

## 三、难点分析

| # | 难点 | 为什么难 | 对策 |
|---|---|---|---|
| D1 | **实机门依赖 Gallery** | `scripts/cross_de_gate.sh`、`scripts/no_ether_env_check.sh` 以 Gallery 为被测应用，靠 8 个环境钩子：`KANESUMI_GALLERY_{THEME,DRIVE,DRIVE_SECS,PAGE,WINDOW,EDITOR_FOCUS,COPY_AT_START,SCROLL_SNAPSHOT}`。重建一断，0.1.0 的发布门就废 | dg-1 把这 8 个钩子列为**契约**，逐个保留语义；`PAGE` 的取值做旧名 → 新页 id 的映射表；dg-3 交件前原样跑一遍两个门 |
| D2 | **旧测试 49 个**（app.rs 47、pages.rs 2） | 测的是被删掉的手摆页面；铁律 2 不许为绿删测试 | 逐条分类：①行为（开关切换、对话框按钮命中等）→ 在新页上用 `kanesumi_harness::testing` 重写同一断言；②只测旧手摆几何 → 随旧代码退役，**清单交调度者批准**（§六-2） |
| D3 | **NavigationView 不支持层级项** | 现 `MetroNavigationView` 是平铺 `Vec<NavigationViewItem>`、按下标发 `NavigationItemInvoked(usize)`；de-a3 补 header / footer / settings / 搜索 / Auto 三档，但**不含**可展开子项与返回键。WinUI 2.5+ 的层级行为不简单：子项选中而父项收起时指示条落在父项；Compact 下点父项弹出子项浮层；方向键要跨层走 | 新开 de-a3b（接在 de-a3 后）；dg-1 先用平铺分类跑通，de-a3b 合入后再切层级，二者不互等 |
| D4 | **页面数量上到 80** | 模板 `templates/kanesumi-app` 用「预建全部页、切 `visible`」，80 页全建会拖慢冷启动、吃内存，与性能线（首帧 ≤150 ms）冲突 | Frame 按需建页：`Tree::insert` / `Tree::remove`（tree.rs L1064 / L1109）已具备；导航时建新页子树、移除旧页；返回栈只存页 id 与滚动位置。de-p1 的首帧量测把 Gallery 冷启动列为一项 |
| D5 | **源码展示与示例同步** | WinUI 用单独 .txt 文件，会和代码走样 | 每个示例写成独立函数，用 `// [example:<id>]` … `// [/example]` 包住；页面用 `include_str!` 读本文件、运行时截取标记区显示。代码即源码，不可能走样。语法高亮不做（等宽 + 主题色即可） |
| D6 | **每控件的图标** | WinUI Gallery 用彩色 ControlImages；Kanesumi 只有单色 Symbol，且 197 个 Symbol 不一定覆盖 80 个控件的语义 | 分类图标用 Symbol；控件项先复用分类图标或最接近的 Symbol，缺的列清单交 ether-theme（按 12-04 裁定走 freedesktop 名，缺则新画）。不在 Gallery 里自绘 |
| D7 | **与 gallery-win10 工作树冲突** | codex 今天在该树改了 Gallery 外壳（新 `gallery_shell.rs` 手绘侧栏 + 亚克力）和外观层 de-ap1，**均未提交**。dg-1 会整体取代手绘侧栏 | 先处理该树（§六-1）：外观层（core / platform / controls 部分）有独立价值应合入；手绘侧栏要么作过渡版合入、要么丢弃，dg-1 都会重写 |
| D8 | **对照口径** | WinUI 截图在 125%、Kanesumi 在 2×；Segoe UI 与 Noto CJK 的度量不同；本机 Gallery 是 Fluent 视觉 | 一律换算成逻辑像素再比；比结构 / 尺寸 / 间距 / 对齐，颜色圆角查 SDK 字典；每张卡的视觉验收附「逻辑像素表」（控件高、左缘、行距） |
| D9 | **派工吞吐** | 只有 t14p Arch 一台机器，`/home` 余量 15–30 GB，同时只能派一件；deepseek-v4.1-flash 适合边界清晰的小卡 | 卡切小、真值写死在卡里；dg-5 按分类拆成 4 张，每张 4–6 页，且只写页面、不改控件（发现的控件问题记进报告，另开 dc 卡） |
| D10 | **Gallery 演示会逼出控件缺陷** | 30 个从未在 Gallery 出现过的控件，一摆上来大概率暴露对齐 / 默认值 / 主题问题；如果页面卡顺手修，边界就乱了 | 页面卡**只写页面**；问题进 `docs/VISUAL_ISSUES.md` 新条目（带截图路径与逻辑像素），调度者攒批开 dc 卡 |

## 四、分期与依赖

```
G0 调度者：裁定 §六 → 处理 gallery-win10 树 → 合 de-a5   ← 2026-12-04 晚已完成
   │
   ├─ dc-1 ToggleSwitch 滑块色、dc-2 下拉框边框、de-a2 文字居中 + 统一高度（彼此独立，可立即派）
   ├─ de-a3 → de-a3b NavigationView 层级 + 返回键
   │
G1 dg-1 骨架（TreeApp + 目录表 + NavigationView 壳 + 按需建页 Frame + 8 钩子契约）
   └─ dg-2 页面范式（ControlPage / ControlExample / 源码截取）
        └─ dg-3 现有内容迁成单控件页，退役旧 app.rs 与演示残留，跑两个实机门
             ├─ dg-4 首页 / 全部控件（GridView）/ 搜索（需 de-a3）/ 设置页（需 de-ap1）
             └─ dg-5a~d 补齐约 30 个已有控件的页面（只写页面）
G3 dc-*：dg-3 / dg-5 报告里攒出的控件缺陷，按批开卡
G4 dn-*：库缺口，按 Ncrust 等真实应用的需要排序（见 §五）
```

收口判据（整条线做完时）：

1. Gallery 0 处手写 `Rect::new`（测试与离屏工具除外）；`app.rs` 不复存在或 < 500 行。
2. 元素树已有的控件，Gallery 覆盖率 ≥ 90%（按 `impl Widget for Metro*` 计，内部辅助件除外）。
3. 同尺寸窗口与 WinUI 2 Gallery 并排：侧栏行高 40、单行控件高 32±1、页左缘一致，逐页附逻辑像素表。
4. 两个实机门全过；冷启动首帧进 de-p1 基线表。

## 五、库缺口优先级（dn-*，先列不成书）

| 序 | 控件 | 理由 |
|---|---|---|
| 1 | CommandBar + AppBarButton / AppBarToggleButton / AppBarSeparator | 应用工具栏的标准件；Ncrust 播放栏、编辑器都要；有 `CommandBarFlyout` / `OverflowMenu` 可复用溢出逻辑 |
| 2 | HyperlinkButton、ToggleButton | 最常用的基础输入，实现量小 |
| 3 | 通用 Flyout（任意内容浮层） | TeachingTip / MenuFlyout 已有弹层基建，缺一个「放任意子树」的通用件 |
| 4 | DatePicker / TimePicker | 需要 LoopingSelector 式滚轮浮层，工作量最大，放最后 |
| — | RepeatButton、ToggleSplitButton、FlipView、ListBox | 有需求再做 |
| 🚫 | SemanticZoom、RelativePanel、Canvas、Viewbox、媒体 / 墨迹 / WebView / Lottie | 不做或另有归属 |

## 六、需要用户裁定

> **已裁定**（2026-12-04 晚，五条全部按建议）：落档为 Ether `docs/DECISIONS_2026-12-04.md` §3–§7。
> 执行结果：§六-1 gallery-win10 已提交并合入 main；§六-5 de-a5 已合入，偏离登记为 `CANON_VS_TEMPORARY.md` T77；
> §六-3 成书 dc-2；§六-4 补进 de-a2「统一高度」一节，**统一值改取 32**（不是下文的 33，原因见 DECISIONS §6）。

1. **gallery-win10 工作树**：外观层（`kanesumi-core/appearance.rs`、`kanesumi-platform/appearance.rs`、
   `SsdChromeMetrics::from_window`、Symbol 兜底名）建议合入；手绘侧栏 `gallery_shell.rs` +
   `gallery_acrylic.rs` 建议**作过渡版一起合入**（dg-1 落地前 Gallery 至少不退步），dg-1 再整体替换。
2. **旧测试退役口径**：同意 D2 的「行为测试在新页重写、几何测试随旧代码退役、清单交调度者批准」？
3. **下拉框边框（V2）**：建议按 UWP 加 2 px BaseMediumLow 边框（与 TextBox 同族同高、亮色下可见），
   并把 `dropdown_menu.rs` 里「Kanesumi 铁律：无边框」的注释更正——正典里的「无边框」指版式贴边，
   不是控件描边。若坚持无描边，则改用按钮的 BaseLow 底色。
4. **控件内字号（V3）**：WinUI 控件字号 14（`ControlContentThemeFontSize`），Kanesumi 用 body 15/22，
   单行控件高 33 而非 32。维持 15（CJK 可读性，T21）还是控件内改 14/20？建议维持 15、接受 33，
   但规定**所有单行控件统一同一高度**（按钮 / 下拉框 / 文本框），由 de-a2 落实。
5. **de-a5 合入**：复核报告留了一条「未完全复用 `ItemsRepeater`，GridView 窗口单独计算」。dg-4 的
   全部控件页需要 GridView，建议按现状合入、偏离登记进 `CANON_VS_TEMPORARY.md`。

## 七、任务书索引

| ID | 书 | 依赖 | 体量 |
|---|---|---|---|
| dc-1 | `tasks/dc-1-toggleswitch-knob.md` | — | 小 |
| dc-2 | `tasks/dc-2-combobox-border.md` | — | 小 |
| de-a2（已补） | `tasks/de-a2-text-vcenter.md`「追加：单行控件统一高度 32」 | de-a1（已合） | 中 |
| de-a3b | `tasks/de-a3b-navigation-hierarchy.md` | de-a3 | 中 |
| dg-1 | `tasks/dg-1-gallery-tree-skeleton.md` | §六-1、dm-1 | 大 |
| dg-2 | `tasks/dg-2-control-example.md` | dg-1 | 中 |
| dg-3 | `tasks/dg-3-migrate-pages.md` | dg-2、§六-2 | 大 |
| dg-4 | `tasks/dg-4-home-search-settings.md` | dg-3、de-a3、de-a5、de-ap1 | 中 |
| dg-5 | `tasks/dg-5-coverage-pages.md`（a~d 四批） | dg-2（可与 dg-3 之后并行排队） | 每批中 |
| de-ap2f | `tasks/de-ap2f-appearance-fix.md` | de-ap2 / de-ap3（未提交，先落地再变基） | 中 |
| ic-1a | `tasks/ic-1-bundled-symbols.md`（Kanesumi 侧） | de-ap2f | 小 |
| ic-1b~e | 同上（ether-theme 侧，107 枚分四批） | — | 每批中 |
| tb-1 | `tasks/tb-1-extend-titlebar.md` | de-ap2f | 中 |
| dm-1 | `tasks/dm-1-frame-navigation.md` | — | 中 |
| dm-2 | `tasks/dm-2-motion-wiring.md` | — | 中 |
| dv-1 | `tasks/dv-1-width-states.md` | — | 小 |
| dc-3 | `tasks/dc-3-light-neutrals.md` | — | 小（金图另批） |

建议派工顺序：可立即并行的 dc-1、dc-2、dc-3、dm-1、dm-2、dv-1、ic-1b（互不碰同一文件；dm-2 与 dc-2 都碰
`dropdown_menu.rs`，先 dc-2 后 dm-2）→ de-ap2f → ic-1a、tb-1 → dg-1 …

## 八、完整性判据（2026-12-04 用户口径）

用户澄清：要的不是 Win11 Fluent 观感，而是 WinUI Gallery **那种完整**——目标仍是 **Win10 正典**
（Ether `docs/DECISIONS_2026-12-04.md` §8–§9）。「完整」拆成可验的六条，每条都有卡：

| # | 判据 | 现状 | 卡 |
|---|---|---|---|
| 1 | 外壳与页面都在元素树上，不手算矩形 | 手绘外壳 | dg-1~dg-3 |
| 2 | 一个界面只有一套图标风格（不混宿主主题） | 197 个 Symbol 中 107 个无 Ether 画稿 | ic-1 |
| 3 | 每个控件有示例页（示例卡 + 选项 + 源码） | 19 页、无示例卡 | dg-2、dg-5 |
| 4 | 窗口外壳完整：外观包随应用 / 桌面、可延伸进标题栏 | Auto 装饰协商有误、无延伸 | de-ap2f、tb-1 |
| 5 | 切页、选中、列表、弹层有动效 | 转场库零调用 | dm-1、dm-2 |
| 6 | 窄 / 中 / 宽三档窗口布局正确 | 自适应容器 0 使用者、无窗口断点 | dv-1、de-a3 |

配色（亮色中性色 T3）同属完整：暗色已逐值等于 Win10 SDK，亮色仍是临时值 → dc-3。

## 九、de-ap2 / de-ap3 审查（2026-12-04，静态审查，未重跑测试）

- **阻塞 1**：`KANESUMI_CSD` 未设（Auto）时，缺省 Win10 包令 `requests_client_decoration` 返回 true，所有应用向合成器申请 CSD，
  Ether / KDE 的服务端标题栏丢失。
- **阻塞 2**：`wants_client_chrome(Auto, true, Server)` = false，GNOME 上 Adwaita / Breeze 包的窗口没有标题栏；测试断言了该行为。
- **重要**：`TreeApp` 没有 `appearance()` 钩子；外框几何只在首次创建时取，运行中换包不生效；缺省包未按 `APPEARANCE.md` §三优先级。
- **细节**：图标来源是进程全局状态，测试互扰。
- 需变基到 main（`API_SURFACE.txt` 冲突）。返修全部写进 de-ap2f。

## 十、完成进度（2026-12-05）

五张可立即派的卡已完成、各自单独全量测试 + clippy 通过，合并到 `integration/elegance-1205`
后再跑全量测试与 clippy 均通过：

| 卡 | 分支 | 提交 | 报告 |
|---|---|---|---|
| dc-1 ToggleSwitch 滑块 | `oc/dc-1` | `512dbca` | `reports/dc-1.md` |
| dc-2 下拉框触发器边框 | `oc/dc-2` | `235d8c5` | `reports/dc-2.md` |
| dc-3 亮色中性色 | `oc/dc-3` | `1d2b6ce` | `reports/dc-3.md` |
| dv-1 宽度三档 | `oc/dv-1` | `005bf0a` | `reports/dv-1.md` |
| dm-1 MetroFrame | `oc/dm-1` | `fdb5ed4` | `reports/dm-1.md` |
| dm-2 动效接线 | `oc/dm-2` | `41598b4` | `reports/dm-2.md` |
| de-a2 文字光学中线 + 统一 32 | `oc/de-a2` | `3b51e98` | `reports/de-a2.md` |
| de-a3 NavigationView 补齐 | `oc/de-a3` | `5c7172d` | `reports/de-a3.md` |
| de-a3b 层级项 + 返回键 | `oc/de-a3b` | `3bf993e` | `reports/de-a3b.md` |
| dg-1 Gallery V2 骨架 | `oc/dg-1` | `b5d8706` | `reports/dg-1.md` |
| de-a2b 单行 label 审计 | `oc/de-a2b` | `fe88102` | `reports/de-a2b.md` |
| acrylic 真亚克力 | `oc/acrylic` | `3b43b9c` | `reports/acrylic.md`、`ACRYLIC_RECIPE.md` |
| dg-2 控件页范式 + Button | `oc/dg-2` | 915fbb3 | `reports/dg-2.md` |
| dg-3a 旧页迁移 + 翻缺省 | `oc/dg-3a` | 1bf9e1e | `reports/dg-3a.md` |
| dg-3a2 行为测试收口 | `oc/dg-3a2` | 6f89e0c | `reports/dg-3a2.md` |
| dg-3b 删旧外壳 | `oc/dg-3b` | 5c2c2e9 | `reports/dg-3b.md` |
| vi-1 截图小问题 | `oc/vi-1` | 1fd6377 | `reports/vi-1.md` |
| ac-1 亚克力 | `oc/ac-1g` / `oc/ac-1b` / `oc/ac-1k` | `d511b9d` / Ether `ef8cc95b` | `reports/ac-1.md`、`reports/ac-1k.md` |

两处需知悉的偏离：

- **dc-2**：`MetroDropdownMenu` 是纯弹层，没有触发器；Gallery 上「菜单」触发器是 `app.rs` 手绘的，
  随 dg-3 退役。本卡只改了 `MetroSelectorFlyout` 的触发器。
- **dm-1**：转场打在稳定的 `MetroFrame` 节点而不是每次新建的页根（页根换 id 后无法从当前呈现值
  接续，快速连点会跳变）；`MetroFrame::paint` 画透明矩形以满足内容就绪门控；新增
  `AccessRole::Page` 与 `Tree::emit_action`。详见 `reports/dm-1.md`。

下一批（用户 2026-12-05 批准，Ether DECISIONS_2026-12-05 §3；0.2.0 验收见 `docs/RELEASE_0.2.0.md`）：
1. dg-3a 补行为测试（报告 §四）→ dg-3b 删旧代码；
2. ac-1 亚克力（`tasks/ac-1-acrylic-brush.md`）；vi-1 截图三处小问题可并行；
3. ic-1 Symbol 补画（4 批），de-ap2f、tb-1 与之并行；
4. dg-5 分批补页（基准 `winui2_gallery.tsv`：78 页 / 211 个示例），缺的库控件（GAP §五 dn-*）穿插。
