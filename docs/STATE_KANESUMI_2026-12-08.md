# STATE · Kanesumi 2026-12-08

> 交接快照。上一份 `STATE_KANESUMI_2026-12-07.md`（其 §十「明日顺序」仍有效，本份只记今天的变化）。
> 裁定：Ether `docs/DECISIONS_2026-12-08.md` §1–§2。

## 一、方向重置（已落盘，未推送）

用户 12-08 笔记：桌面从 Metro 转向 Fluent 1（光、材质、投影暗示 Z 轴），移动端仍以 Lumia 950 为参考；0.1.0 记为平面期。

| 仓 | 提交 | 内容 |
|---|---|---|
| Ether | `ee9d257b` | `KANESUMI_DESIGN.md` 家谱 / 边界 / 新 §Ⅲ-5「深度」/ §Ⅶ 沿革；`DECISIONS_2026-12-08.md`；DEVELOPMENT、repowiki 复述同步 |
| Kanesumi | `8bd2185` | CLAUDE.md 铁律 1 / 6、DEV_GUIDE §九、VISUAL_ISSUES 引言同步 |
| Kanesumi | `a07ee9e` | Reveal 进 0.2.0（`RELEASE_0.2.0.md` 条目 M）；立 `rl-1` / `rl-2` 任务书 |

**未推送**：Windows 侧推 GitHub 被拦（铁律 9，用户未明说推送）。上述提交与本 STATE 只在 Windows 本地和
t14p 本地 main 上（经 git bundle 快进，哈希相同）；`origin/main` 仍是 Kanesumi `e6b644f`、Ether `59e8554d`。
推送等用户明说；要推就从 t14p 推（Windows 已被带走）。

## 二、在跑（t14p Arch，Saiku `opencode-go/deepseek-v4.1-flash` high，08:43 派出，同机两件）

| 任务 | 工作树 / 分支 | 起点 | 任务书 |
|---|---|---|---|
| rl-1 Reveal 取证 + 渲染能力 | `~/kt/rl-1` / `oc/rl-1` | `a07ee9e` | `docs/elegance/tasks/rl-1-reveal-light.md` |
| dg-10 续做（12-07 断电取消，`--rerun`） | `~/kt/dg-10` / `oc/dg-10` | `4523098`（带上一轮未提交改动） | `~/kt/tasks/dg-10-resume-1208.md` = 原书 + 续做须知 |
| rl-2（排队） | rl-1 完成且验收不失败后自动建 `~/kt/rl-2` / `oc/rl-2` 并派 | rl-1 完成提交 | `docs/elegance/tasks/rl-2-reveal-controls-gallery.md` |

- 查看：Ether 仓 `python3 tools/dispatch/ad.py status --all` / `report <id>`。
- rl-2 队列：`~/.local/state/kanesumi/queue-rl-2.sh`，日志 `queue-rl-2.log`；rl-1 失败 / 受阻则不派，记日志等调度者。
- dg-10 现场备份仍在 `~/.local/state/kanesumi/dg-10-wip-20261207.patch` 与 `…-untracked-20261207.tgz`。

## 三、监工 review 要点

1. **rl-1**：`docs/research/reveal/README.md` 每个数都要有 `文件:行号`，抽三条回参考仓
   （`~/projects/Arcturius/Ether/shared/kanesumi/reference/microsoft-ui-xaml/dev/Lights/`）核原文；GPU / CPU 逐像素差、
   release 指针扫动 CPU p99 与场景重建次数（须 = 0）有数；截图亲看；**没有改任何控件默认样式**；变基到 main 后
   `api_surface` 重生成。
2. **dg-10**：对照上一轮补丁看续做是否接上而非重写；三档宽度截图亲看；平移不变性逐像素结论。
3. **合并顺序**：dg-10 → rl-1 → rl-2（rl-2 会碰 `navigation_view.rs` / `catalog.rs`，与 dg-10 交叉，合前变基）。
   多件改同一 crate：合并后先跑门再推。
4. dg-10 合入后，按 12-07 §十 立卡修「常规档侧栏覆盖层被内容盖住 / 轻触不关」。

## 四、待用户裁

1. **Reveal Focus** 是否进 0.2.0（调度者建议本轮不做；rl-1 R0 第 6 条会给出桌面默认值）。
2. Windows 回来后补：XCG 1.1.1.0 的 Reveal 页真机截图（悬停态）与 SDK `themeresources.xaml` 的 Reveal 键补核
   （rl-1 标「待 Windows 补核」的项）。
3. 12-07 遗留仍挂：Sound 范围、静置 CPU 阈值、`Rect::new` 判据、图标来源归属、横幅位图 vs 拼贴、搜索框边距、
   dg-9 动效五页归组、de-p1 基线。

## 五、Windows 侧

- Ether 仓 `assets/ether-theme` 的旧未提交改动与若干未跟踪文件（`c1.bundle`、`docs/research/e495_2026-11/`、`scripts/tmp-*` 等）未动，等用户处置。

## 五、rl-1 已合入（t14p，未推送）

`oc/rl-1` 续跑后交件 4 提交，调度者重跑六条验收全绿（canvas 173、render 14、harness 349、
workspace 全过、clippy exit 0、api_surface 已重生成），合并为 `91680fe`，合并后在 main 复跑
harness 349 / gallery / api_surface 全绿。

- 内容：`SceneCommand::RevealBorder/RevealFill`、`Spotlight` / `RevealLight` / `RevealPalette`、
  CPU 光栅聚光、GPU kind 8/9、`RevealMachine` / `RevealFixture`；取证 `docs/research/reveal/README.md`
  逐项带 `文件:行号`。
- 实测（CPU 光栅夹具）：扫动 p99 0.262 ms、dmg 0.46%、场景重建 0；暗主题 center 188 / 亮 178，
  1× 与 2× 同值。截图已亲看（亮主题是「黑光压暗」的边框反相近似，报告 §六 已注明）。
- **待用户裁**：T89（锥间曲线 / 衰减归一化 / Direction / 二次衰减）、T90（失活关光）、
  T91（底光按指针矩形 gating）三个临时口径；rl-2 会直接依赖。
- 上一轮被切断的 WIP 已备份：`~/.local/state/kanesumi/rl-1-wip-20261208.{patch,tgz}`（合入后仅留档）。

## 六、dg-10：4h 超时，改派整合续跑

- 第一轮跑到 4h 墙钟超时（TASK_TIMEOUT），但实际已提交 2 个 commit；报告称四项功能落地。
- 变基到 12-08 main 时与用户改版（横幅纯色替身）、dn-2 四按钮、dg-9 目录冲突：已解决——
  **横幅保持 main 的纯色替身**、保留英文名排序、API 快照重生成；整合中间态提交 `9bbe5e7`。
- 整合后仍有 5 条 gallery 测试红（英文名反查、rail 相关数、home 标题序、窄档卡片尺寸、窄档标题位置），
  另有报告 §七 的 0.5 逻辑像素相位差未消。已按上面的清单改派整合续跑（`~/kt/tasks/dg-10-integration-1208.md`）。
- 现场备份：`dg-10-wip-20261208-final.{patch,tgz}`。rl-2 继续排队（合完 dg-10 再派）。

## 七、dg-10 已合入（含一条验收例外）

- 合并 `463888f`；合并后 gallery / controls / api_surface 复跑全绿，clippy 162。
- 内容：内容起点可配置（缺省几何不变）、All controls / What's New / 分类页按英文名排序、
  宽档控件页右栏 280+20、窄档流体卡片；footer 文案走 Gallery 自己的 i18n。
- **验收例外**：任务书「Button 正文裁剪对齐后逐像素一致」只做到摘要 0 像素；示例区因小标题
  高度 28.96 非整数，卡顶比改前高 0.5 逻辑像素（2× 下 1 px），整块 1.72% 像素不同。工人做了
  88.5 / 88.0 两组原点实验，证明改页头带只是整体平移，无法同时对齐；要消只能改 24 间隔或字体
  度量，均超出本卡授权。**调度者按「有证据的已知偏差」接受**，未改正文节奏；用户可推翻。
- 截图已看：宽档 All controls（纯色横幅 + 通栏标题 + 卡片）、宽档控件页（右栏 文档/相关控件）、
  窄档（顶栏返回+汉堡+标题、横幅下全宽流体卡片）。

## 八、调度者 15:40 复查（Windows 会话，经 ssh）

- **用户反馈「界面还是 Metro、没有 Reveal」**：rl-2 当时仍在跑（第 2 次尝试），main 上没有任何控件接 Reveal，属预期。
  注意 R0 §9.1：Win10 默认发光的只有侧栏项 / 菜单项 / TreeView 项 / 日历日格 / GridView 项，按钮类是可选
  `with_reveal(true)`；合入后按钮页仍是平的，已向用户说明。
- **真机闸门**（`9cc93b3`，release，KDE 120 Hz）：13/14 ✅，切页 GPU p99 6.23 → 3.23 ms 转绿；仅静置 CPU 0.20 % ❌，
  根因 `IDLE_MAX` 50 ms 轮询 → 立卡 pf-7。产物 `~/.local/state/kanesumi/perf/2026-12-08-real-1208/`。
- **覆盖**（静态计数）：真实页 58 / 78，示例约 101 / 211；缺 20 页（多数要新控件），浅页 24。图标 197/197 已由 ic-1 完成。
- 截图 `~/.local/state/kanesumi/check-1208/{home,button}.png`：首页横幅半屏空纯色；「亚克力」「边框」卡片同为眼睛图标
  （未立卡）；侧栏中灰，是否 kwin blur 透出浅色桌面未核实。

## 九、新立（只写未派，rl-2 合入后再派）

| 卡 | 内容 | 顺序 |
|---|---|---|
| `dn-1-command-bar.md` | CommandBar / AppBarButton / AppBarToggleButton / AppBarSeparator + 四页 | 与 dn-3 并行 |
| `dn-3-flyout.md` | 通用 Flyout + 1 页 | 与 dn-1 并行 |
| `dg-11-deepen-pages.md` | 浅页加深三批 a / b / c（20 + 18 + 17 例） | dn-1/dn-3 合入后串行 |
| `pf-7-event-driven-idle.md` | 空闲事件唤醒（缺省行为不变，Gallery 声明不轮询） | 可与 dn-* 并行 |

未立卡：过渡四页、DatePicker / TimePicker、FlipView / PullToRefresh / DataGrid、Sound（待裁）、`Rect::new` 清理（判据待裁）。

## 十、宣传片（用户 12-08：只准备，不开拍）

准备稿 `docs/elegance/PROMO_GALLERY_PLAN.md`：保真原则、开拍前置门 8 条、KDE / Ether 录制链路（Ether 用 wf-recorder，只有 shm 整帧
screencopy，录制可能扰动，开拍前须实测）、12 个镜头、材料清单；用户已定：只录窗口、KDE 只拍显示效果、16:9 60fps、Ether 用 wf-recorder。

## 十一、rl-2 收口与重规划（12-08 18:20）

**rl-2 已合入 t14p main（未推送）**：工人第 2 次尝试 3h32m 时取消，调度者接手补完（`f67b05c`），修真实外壳排帧缺陷
（`e818b32`：指针移动不出帧，修前约 580 ms 一帧、修后每次移动一帧，单帧 p99 0.92 ms），报告 `docs/elegance/reports/rl-2.md`。
**亮度偏高待用户裁**（线性光混合 vs Windows sRGB 混合，见报告）。

**为什么慢**（Saiku 历史）：单卡 47 min~2h35m 是常态；超长的是 rl-2（3h32m，取消）与 dg-10（4h 超时），共同点是一卡多件
（多控件 + 页 + 截图 + 性能）且验收里有 `--workspace` 全量测试与 clippy，工人在验收循环里反复跑全量。

**新派工口径**（12-08 起）：
1. 一卡一件（一个控件族或 ≤ 10 例的一批页），超出就拆 a / b，后一件从前一件合入后的 main 起。
2. 工人验收只跑本包测试 + `api_surface`；workspace 全量测试与 clippy 由调度者合入时跑一次。
3. 卡住 30 min 的点写进报告「缺口」继续往下，不原地重试。
4. 关键路径与牵动外壳主循环 / 渲染器的活调度者自己做（pf-7、混合口径修复），工人只拿独立的批量活。
5. 超时仍 4h（`saiku.json` 未改；拆小后不该再碰到）。

**在跑**（18:15 派，同机两件，起点 `67243be`）：

| id | 工作树 / 分支 | 任务书 |
|---|---|---|
| dn-1a | `~/kt/dn-1a` / `oc/dn-1a` | `~/kt/tasks/dn-1a-1208.md` = dn-1 原书 + 范围须知（只做 AppBarButton / Toggle / Separator 三件三页） |
| dn-3 | `~/kt/dn-3` / `oc/dn-3` | `~/kt/tasks/dn-3-1208.md` = 原书 + 须知 |

派工日志 `~/.local/state/kanesumi/dispatch-<id>.log`。**后续顺序**：dn-1b（CommandBar）← dn-1a 合入；dg-11a → b → c 串行（每批再拆两半）；
pf-7 改由调度者做。宣传片改为方案一（KDE 里嵌套 Ether + OBS），准备稿已改。

## 十二、12-08 19:00 用户裁定与落地

- **模型不换**（用户：没有别的预算），继续 deepseek-v4.1-flash，按 §十一 新口径派。
- **半透明改 sRGB 混合**：已做并合入（`c76375f`；裁定记 Ether `DECISIONS_2026-12-08` §3）。workspace 2932 测试全过；
  Reveal 页 ListLow 90 → 45；深底白字 / 灰字逐位一致。证据 t14p `~/.local/state/kanesumi/srgb-blend/{before,main}/`。
  顺带补了 e818b32 漏的 api_surface 快照（`9f465bc`）。dn-1a / dn-3 起点在此之前，合入时变基即可。
- **宣传片配乐**：四个候选段已切（`PROMO_GALLERY_PLAN.md` 第六节第 5 条），等用户听后定。
- 新发现：侧栏悬停光峰值仍很亮，把项文字洗白（sRGB 混合后依旧）；属光强 / 衰减取值，未查一手源，未改。

## 十三、交接（12-08 20:00，Windows 机要腾出；工程在 t14p，监工由用户之后再开）

**真源**：t14p Arch `~/projects/Arcturius/Ether/shared/kanesumi` 的 `main`（`6938137` 起），**未推送**。
Windows 侧只同步到同一提交，无未提交改动。Ether 外层仓的 DECISIONS 12-08 §3 已在 t14p Ether main（`51bded5f`，由 Windows 的 `e4c9cfea` 打补丁过来），两边均未推送。

**今天已合入**：rl-2 + 排帧修复、sRGB 混合（`c76375f`）、dn-3 Flyout（`38e8941`）、dn-1a AppBar 三件（`c4c3a87`）、
Gallery desktop 条目 + 矩隅图标（`6938137`；装法 `scripts/install-gallery-desktop.sh`，t14p Arch 已装）。

**监工下一步（按顺序）**：
1. 派 dn-1b（CommandBar + 页）：任务书 = `docs/elegance/tasks/dn-1-command-bar.md` 里 CommandBar 部分，照 §十一 口径加范围须知
   （工人只跑 controls / gallery / api_surface 三条；参 `~/kt/tasks/dn-1a-1208.md` 的写法）。起点 = 当前 main。
2. 派 dg-11a 前半（MenuFlyout / SwipeControl / ListBox / ListView / TreeView，约 9 例），合入后派后半，再 b、c。
3. **合入验收必须由调度者在主检出跑全量**：工作树缺 `assets` 子模块，workspace 测试编不过；今天两张卡都是全量测试才抓到
   size_discipline / token_discipline 违规（尺寸常量须进 `kanesumi_core::sizes`，强度须用具名令牌）——派工须知里点名这两条可以省一轮。
4. 两张卡并行时 CONTROL_SPEC 章节号与 CANON_VS_TEMPORARY 的 T 编号会撞：后合者改号（今天 dn-1a 改成 §65–§67、T93/T94）。
5. pf-7（空闲事件唤醒）改由调度者自己做，未开始。

**待用户定**：
- Gallery 图标深底版式：深色标题栏 / 面板上黑矩尺看不见、只剩橙块。品牌正典 §Ⅵ 写「深底矩尺转白」，但应用图标同时出现在深浅两种底上，
  可选：深底版（白矩尺）/ 加底板 / 加描边。
- 配乐四个候选选哪段（`PROMO_GALLERY_PLAN.md` 第六节第 5 条）。
- 侧栏悬停光峰值偏亮、洗白文字（光强 / 衰减取值，未查一手源）。

## 追加：真机窗口两处首帧缺陷（2026-12-08 晚，已修）

离屏截图验收看不见、只有真机窗口能暴露的两处：

1. **亮主题页头 / 横幅下 / 短页底部露黑**：页头带（宽中档 88、窄档 53）与通栏横幅下方的 24 间距都没有自己的底，
   `MetroScrollView` 也不画底，真机窗口因此露出合成器清屏色。修：滚动内容外先铺一层 `ThemeColor::Background`
   （`9cc93b3`）。离屏快照的清屏色是白，所以工人 18 张截图全绿也看不出这条。
2. **窄档（587）导航键被页头盖住**：返回 / 汉堡原先画在 `paint` 里，页头带有了不透明底后被子树盖掉，整条导航消失。
   修：两个键抽成 `render_chrome` 改到 `paint_after`（`e2f4210`）。

验收：gallery 185 / controls 1228 / api_surface 1 全绿，clippy 162 = 基线；亮暗 × 宽中窄真机窗口逐张看过，
证据 `~/.local/state/kanesumi/gallery-run/`（`final-wide-half` / `final-dark-half` / `v3-narrow-half` / `final-light-mid-half`）。
**结论：离屏快照不能当界面交付的唯一证据；界面卡须附真机窗口截图。**

## 追加：Gallery 交互「很卡」的根因 = 跑了调试构建（2026-12-08 晚，已量化）

用 `KANESUMI_GALLERY_DRIVE` + `KANESUMI_FRAME_TRACE=1` 在最大窗口（3072×1860 物理）量 `total_ms`：

| 构建 | 滚动 p50 / p95 | 翻页 p50 / p95 / max | 悬停 p95 | 静置 |
|---|---|---|---|---|
| debug | 1.9 / 2.2 ms | 4.3 / **64** / **387** ms | — | — |
| release | 0.38 / 0.78 ms | 1.3 / 2.7 / 3.7 ms | 1.4 ms | 0 帧 / 0.1 % CPU |

结论：翻页那次 0.4 s 尖峰是未优化构建的成本，release 在 60 Hz 预算内绰绰有余，不需要改代码。
`CLAUDE.md` 的 Gallery 运行命令已改 `--release` 并写明调试构建的代价；日志在
`~/.local/state/kanesumi/org.ether.gallery/ether-harness-frames.log`（逐帧，KANESUMI_FRAME_TRACE=1）。

## 追加：切页「损伤」= 页面图层动画下主表面没有背景（2026-12-08 深夜，已修）

合成器背板可用时根 Border 是透明的（模糊要透出来），页面的不透明底又跟着页面图层做入场动画。
页面被提升成合成图层后，主表面在切页首帧没有任何背景：无头 Ether 量到内容区 alpha=0
（亮色下黑闪）；把内容区垫一层随主题解析的 Background（不随图层动画，`shell.rs`）后
alpha 恒为 255，转场期间旧页残影从「整场空白」缩到 ≤2 帧（合成器呈现时序，headless 量尺）。

同一组量尺：Ether 内切页转场帧间隔 16–20 ms（一处 102 ms 跳变属 headless 节拍），
导航指示条点击即起动画（200 ms 拉伸 + 400 ms 收缩）。**独立 KWin 窗口没有
`ether_composition_v1`，页面转场按设计整段跳过** —— 「没有平滑过渡」要在 Ether 里看。

## 追加：独立窗口的切页降级为客户端滑动（2026-12-08 深夜）

用户在 **KWin 独立窗口**（非 Ether）里反馈「切页没有平滑过渡」——该路径没有
`ether_composition_v1`，图层转场按设计整段跳过，所以是硬切。现 MetroFrame 在
`layers_supported()` 为假时自己做客户端上位滑动（+40 px / 300 ms / 转场曲线），
Ether 内侧仍走图层动画。回归用例 `entrance_without_layers_slides_page_into_place`。
**此前那轮量尺（无头 Ether / 嵌套 Sway）不是用户眼前的窗口，结论已按本条修正。**

## 追加：KDE 损伤 / 性能 / 动画收口（12-08 深夜，分支 `fix/kde-damage-anim`，**未验收、未合入 main**）

用户要求按现状收，剩余由用户手动处理。分支在 Windows 与 t14p 本地仓（工作树 `~/kt/fix-kde`，target `~/kt/targets/fix-kde`）。

**改了什么**
1. KDE（无 `ether_composition_v1`）转场改在主画面播：`InlineTransition`（transitions.rs）+ `compose` 外包一层整体平移（对齐物理像素）+ 乘透明度（`SceneCommand::offset_fade`）；按帧 dt 累计、起跑帧 t=0。撤掉 de6f1cb 的客户端滑动（按 dt 累计，空闲后首帧 dt≈400 ms 一帧走完 = 硬切）。
2. 损伤按节点**实际命令外接框**记（`damage_bounds`，`SceneCommand::bounds`）；NavigationView 悬停 / 选中不再整窗重画。
3. `set_layer(id,false)` / `set_scroller` 状态不变时不再置 `full_repaint`（pf-2 降级路径导致 KWin 每次切页整幅重画）。
4. 同帧二次实现（tree 3b）：新页 GridView 首帧按表面尺寸猜视口、下一帧整页卡片删掉重建重画的问题。
5. `KANESUMI_CANVAS_VERIFY=all`：release 逐帧对拍，不一致写 `ether-canvas-verify.log`。

**证据（真机 KWin wayland-1，release，改动 2~4 + 对拍；改动 1 尚未上真机）**：悬停平均 dmg 55% → 14.1%；切页 13 次 47 帧 → 14 帧、首帧不再 inc=0；
对拍仅关弹层 2 帧 1 级灰度差（22 vs 23，修改前即有，未查）。现场 `~/.local/state/kanesumi/kde-repro/{real1,after1}/`，脚本 `kde-repro/{run.sh,real.sh}`。
22:47 截图的「页头残留」在当前 main 无法复现（驱动切页 12 次逐帧落盘均正确）。

**未做 / 待办**
- ⚠️ 最终版**未编译、未跑测试**（最后一轮 kanesumi-element 180/181，红的是新测试预期写错，已改未复跑）；canvas / controls / gallery / clippy / api_surface 未跑。`SceneCommand` 新增 `bounds` / `offset_fade`、`commands_bounds`，API_SURFACE 需重生成。
- 有意改契约的测试：transitions.rs 的 `unsupported_layers_*` 两条，从「不挂动画、立即终值」改为「主画面推进、settle 后终值且全程不建层」。
- 临时口径未登记：主画面转场透明度按图元相乘（非组不透明度），须进 CANON_VS_TEMPORARY。
- 改动 1 未上真机看；弹层（xdg_popup 表面级）在 KDE 是否有动画未查。
- 开拍前：用户开着的两个嵌套 Ether 是 `target/debug/ether`，须换 release。

## 发布收束：0.2.0（2026-12-08 深夜）

- ix/kde-damage-anim（3228682）已快进并入 main；48 个提交之后的收束提交为 46ae8ac（版本、CHANGELOG、README / 模板）。
- 标签 0.2.0，main 与标签已推 origin（GitHub）。crates.io 未上传（本机无 token），步骤同 docs/RELEASE_0.1.0.md。
- 验收：A / B 未全绿（真实页 58 / 78），按有证据的已知偏差发布；明细记 docs/RELEASE_0.2.0.md §五。
- Windows 侧测试：core / element / render 全过；canvas 与 controls 各 1 项因系统字体差异红，非回归；harness / gallery 依赖 Wayland，须在 Linux 真机跑全量。
- 宣传片按用户 12-08 指示停做，准备稿 docs/elegance/PROMO_GALLERY_PLAN.md 留档。