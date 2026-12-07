# STATE · Kanesumi 2026-12-07

> 交接快照。取最新一份；上一份是 `STATE_KANESUMI_2026-12-06.md`。
> 今日全部合入已推送：Kanesumi `d90f7c6`、Ether `ceb74f47`（子模块指针指向 Kanesumi `d90f7c6`）。

## 一、今日合入

| 卡 | 合入 | 验收（调度者复跑） |
|---|---|---|
| rv-1 | `ba0883a` | harness 336、controls exit 0、clippy 163；三处缺陷各有新单测（标题栏配对 / 不透明区内收 / 主题名与缓存） |
| （跨卡修复） | `63071a5` | controls 陈旧断言：ic-1a 后 `Play` 自带图生效，旧「退化为纯文字」断言让 `main` 常红 |
| pf-4 | `b6eccc5` | element / harness / gallery 全过；`gate.sh pf-4` exit 0：nav scene p99 **151.37 → 0.23 ms**，13 页截图逐字节一致；真机未判 |
| pf-5 | `17c819d` + `148358f` | harness 331、gallery、`summarize --self-test` 全过；`--judge` headless 3 ✅ / 11 ❌、退出码与表一致；api_surface 快照补 `GpuSampleQueue` |
| dg-6 | `d90f7c6` | gallery 120+36、element 177、api_surface、clippy 163；home / image / media / wide-nav 截图已亲看 |
| dc-4 | `8e8971b` 前 | controls / gallery / clippy 163、6 张快照；PersonPicture 角标回圆缘、AnimatedIcon 居中 |
| dg-8 | `8e8971b` | gallery / api_surface / clippy 163、8 张快照；Border 页已亲看 |

- **dg-6 内容**：目录加 Media（Image 页四例：本地文件 / 按渲染尺寸解码 / Stretch 四值 / NineGrid），
  PersonPicture 迁入 Media；侧栏顶部 What's New / All controls + 分隔线；首页 250 px 元素树横幅 +
  New / Updated / Preview 三段；首页页头 24 pt。框架层新增 `Image.nine_grid`（`NineGrid` 四边）。
- **Cross-card 修复**：`63071a5`（controls 断言）、`148358f`（api_surface 快照）都不是工人自述能覆盖的，
  是合并后门才暴露的。

## 二、XCG 1.1.1.0 对照（更正 12-06 记录）

按裁定 §4 用同版本源码核对（`docs/research/xcg_1.1.1.0/`，源 `WinUI-Gallery dcab2d0`，
`Package.appxmanifest` 标注 `Version="1.1.1.0"`）：

- 1.1.1.0 实际是 **13 个分类**（Menus and Toolbars / Collections / Date and Time / Basic Input /
  Status and Info / Dialogs and Flyouts / Scrolling / Layout / Navigation / Media / Styles / Text /
  Motion），侧栏按组标题字母序，What's New / All controls 置顶 + 分隔线，Settings 在 footer。
- 12-06 §八 记的「Commanding / Collections / Data Input / Indicators / Layout controls / Navigation /
  Rich Content / Styles / Text controls」在仓史零命中；**首页有 250 px 视差横幅**，不是「无横幅」。
- dg-6 按更正后的表落地；横幅取元素树拼贴（A 案），位图方案待裁。

## 三、发现与遗留

1. **`Rect::new` 闸门基线红**：全 `kanesumi-gallery/src` 19 处 —— `demo.rs` 7（dg-3b 明确保留给
   `hc_pages` 与非 Linux smoke）、`drive.rs` 1（兜底）、`shell.rs` 11（1 处生产布局 + 10 处测试）。
   0.2.0 判据 C 写的是 `rg = 0`，dg-6 新增 0。要么清理生产那几处并把判据收窄到「页面 + 测试除外」，
   要么保留判据另立清理卡；改判据要用户点头。
2. **Sound 页**（Media 组，基准 3 例、scope=in）未做：需要音频栈，本仓没有。待裁定移出 0.2.0
   或另立音频卡；dg-6 只在 Media 里建了 Image / PersonPicture。
3. **静置 CPU 判读**：pf-5 改为线程 schedstat 纳秒和（不再被 USER_HZ=100 的 0.1% 量化放大），
   headless 实测 0.113%，仍超 pf-1 的 0.1% —— 地板来自 harness `IDLE_MAX = 50 ms`。
   是放宽判据（推荐 ≤ 1 tick 算 0）还是动唤醒上限，待裁。
4. **真机判门未跑**：pf-4 的 `p99 ≤ 4 ms`、pf-5 的 GPU 行、13 次首帧 ≤ 8.3 ms 都只能在真会话判；
   本机（t14p，KDE Wayland）可跑，但会全屏抢焦点约 40 s，等用户点头。
5. **0.2.0 的 A 项（78 页全覆盖）仍差库控件**：目录 65 个控件里 7 个没有独立页
   （`dropdown-menu` / `frame` / `scroll-view` / `text-block` / `title-bar` / `surface` /
   `candidate-window`），另有基准表里的页依赖 GAP §五 `dn-*` 的库控件。进度真源仍是
   `docs/elegance/GALLERY_GAP_2026-12-04.md` §十。
6. **12-06 §六 的七项待裁全部仍挂着**（V34 / V39–V41 / V44–V45 / 弹层池化 / 七枚弱图标 /
   目录图标语义 / 卡片尺寸 T86），未动。

## 四、下一批候选（未派）

1. **真机判门**（pf-4 / pf-5），需要用户许可占用当前会话。
2. **V45（PersonPicture 角标右上并出圆）** 单开 dc 卡，影响所有宿主；随后 V41 → V39/V40 → V34。
3. **0.2.0 页覆盖**：按 GAP §五 `dn-*` 排库控件缺口，或先把 7 个无页控件补页。
4. **`Rect::new` 判据收窄 / 清理**（见 §三-1）。

## 五、清理

- 已删工作树 `~/kt/{pf-4,pf-5,rv-1,dg-6}` 与 `oc/*` 分支（均已合入）。
- 已删构建目录 `~/kt/targets/{pf-4,pf-5,rv-1,dg-6,main-gate}`；磁盘 110 G 可用。
- `ad.py status --all` 无 running；本轮工人均只提交未推送（守规）。

## 六、下午续作：真机判门 + 第二批（用户离手两小时）

**真机判门已跑**（`docs/elegance/reports/pf-real-1207.md`，KDE Wayland、120 Hz、无编译负载）：
12 ✅ / 2 ❌ —— pf-4 的导航 CPU p99 **3.78 ms**、16/16 首帧 ≤ 8.3 ms（最大 4.02）**已达标**；
未过两项是导航 GPU p99 **6.23 ms**（> 4）与静置 CPU **0.116%**（> 0.1%），都是 12-06 的「未量」，
不是回归。pf-6（导航 GPU）任务书已写好，待派。

**第二批（五张卡）**

| 卡 | 内容 | 状态 |
|---|---|---|
| dc-4 | V45 固定尺寸控件横向居中 | **已合入**（PersonPicture 角标回圆缘、AnimatedIcon 回自身中点、CalendarView 列对齐） |
| dg-8 | 布局四页（Border / Grid / StackPanel / VariableSizedWrapGrid） | **已合入**；新增 Gallery 内 `wrap.rs` 兜底，登记 V46（Border 无圆角）/ V47（元素树无 Wrap） |
| dc-5 | V39 / V40 / V41 | **已合入**（`bb8c268`）；扩展器收起态、徽章 12×8 图标槽、信息栏操作键动作；三项 V 号已标 ✅ |
| dc-6 | V34 入场丢首批项 | 首轮被 429 限流中断；已 `--rerun` 重派（18:00 起跑） |
| dg-7 | 七个无独立页控件补页 | **已合入**（`7fb5781`）；14 张快照，TextBlock 页已亲看；新增 V48（Label 无 Inlines / Trimming） |

**其它落盘**
- `docs/elegance/COVERAGE_2026-12-07.md`：0.2.0 基准 77 页盘点，51 页有实现、26 页缺；
  建议顺序 dg-8（已做）→ 四个基础按钮 → CommandBar → 通用 Flyout → 过渡四页 → 其余。
- `docs/elegance/tasks/pf-6-nav-gpu.md`（导航 GPU）、`dc-7-v35-44-small-fixes.md`、
  `dc-9-icon-source-owner.md`（应用钉的 `Bundled` 被外壳 `HostTheme` 覆盖，待裁）。

## 七、明日优先

1. 收 dc-5 / dc-6（重派）/ dg-7；三张都到终态才继续下一批。
2. pf-6（导航 GPU 6.23 → ≤ 4）。
3. 用户裁定：Sound 范围、静置 CPU 阈值、`Rect::new` 判据、图标来源归属、横幅位图 vs 拼贴。
4. 0.2.0 覆盖继续按 `COVERAGE_2026-12-07.md` §二 排。

## 八、晚间更正：XCG 1.1.1.0 以真机为准（推翻 §二）

Windows 侧已可达，调度者按 Store 包 `Microsoft.XAMLControlsGallery_1.1.1.0` 真机采样
（`docs/research/xcg_1.1.1.0/SAMPLING_2026-12-07.md`，26 张截图 + UIA 几何 + 包内 JSON）：
**真机是 9 组**（Commanding / Collections / Data Input / Indicators / Layout controls / Navigation /
Rich Content / Styles / Text controls），All controls 在前、What's New 在后、**无分隔线**，落地页是
All controls（250 高横幅 + 全部 60 项卡片）；侧栏亚克力、卡片 345×140。

- 源码 `dcab2d0`（2019-02）manifest 虽写 1.1.1.0，已是后一代目录（13 组）；**版本号在仓里不随目录递增**，
  §二 的「同版本号 = 同内容」推断不成立，本节以真机为准。
- dg-6 的 13 组外壳需返工：已立 `docs/elegance/tasks/dg-9-*.md`（真机表 `ia_store.tsv`）。
- dc-6 已合入（`dae2ae3`，V34 根因是 harness 图层 Done 回报未回树 + 离屏快照不结算入场，
  `list_view_control.rs` 无缺陷；list / grid 恢复默认入场）。dc-7 已取消（让路 dg-9 的目录改动）。
- 另立 `dn-2`（四个基础按钮）任务书。当前在跑：dg-9、pf-6。
- 真机性能参照：XCG 静置 10 s CPU 0 tick；Kanesumi 同场景静置 0.16%（schedstat），
  差别在 harness 50 ms 轮询唤醒，不在阈值。

## 九、深夜收口（20:30~，dg-9 / pf-6 已合入）

| 卡 | 合入 | 结果 |
|---|---|---|
| dc-6 | `dae2ae3` | V34 根因 = harness 图层 `Done` 回报未回树 + 离屏快照不结算入场；`list_view_control.rs` 无缺陷；list / grid 恢复默认入场 |
| pf-6 | `0fa0095` | 导航全幅帧背景改 `LoadOp::Clear`（清屏色走 sRGB→线性），并补 GPU 分段计时；真机 GPU p99 **6.23 → 1.92~2.02 ms**，CPU 3.79~3.84（噪声带内），首帧 4.05 |
| dg-9 | `22540f3` | 目录/侧栏/落地页照 Store 真机：9 组、All controls 落地、345×140 卡、无分隔线；另修窄档页边距 14 |
| （后续） | `e19a855` / `dc38549` | NavigationView 搜索框边距回 v1 正典；立 dg-10（内容起点 / 排序 / 右栏） |

- Ether 子模块指针曾停在 `b9ba429`，落后 Kanesumi `dc38549`；已在 `chore(submodule)` 里抬到当日末提交。
- `VISUAL_ISSUES`：V34、V45 已标 ✅（dc-6 / dc-4）。
- pf-6 的 CPU 口径提醒：12-07 单次 3.78 与本次 3.79~3.84 在噪声带内；GPU 分段开关
  `KANESUMI_GPU_PASSES=1` 只用于诊断，缺省不改 `gpu=` 口径。
- 待办：dg-10（外壳收尾）、dn-2（四个基础按钮）、dc-7（V35–V38/V44，已取消待重排）、
  dc-9（图标来源归属，待裁）。

## 十、断电前收口（22:40~，用户真机看图）

用户在 t14p KDE 会话上看了真机 Gallery，判「控件是歪的、构图很乱，结构崩到看不出行为对不对」。

| 项 | 提交 | 结果 |
|---|---|---|
| dc-7 | `4523098` | 合入（与 dg-9 在 `list_view_control.rs` 冲突，两边方法都保留） |
| lv-1（调度者自修） | `dceb747` | 真机一半浅一半深的根因：外壳读系统外观后绕过 App 把树切到系统主题，而 Gallery 建页时按自己的选择取了卡底和侧栏底的定值。修法：`TreeApp::resolve_theme`，外壳推主题前先交 App 裁决；Gallery 显式浅 / 深色以设置为准；项壳底色改为 `Brush`，绘制时解析。横幅撤掉 dg-6 起的错落拼贴，只留纯色底和白标题 |
| dn-2 | `c869c24` | 合入四个基础按钮（Toggle / Hyperlink / Repeat / ToggleSplit）；`API_SURFACE` 合并后重新生成；gallery + controls 1551 通过；clippy 161 |

- 真机复核：全屏截图 `~/.local/state/kanesumi/live-view-20261207/lv1-full-crop.png`，整页已统一为暗色。
  注意 `spectacle -a` 会把透明区画成白色，判色以 `-f` 全屏为准。
- 新发现（真机，未修）：常规档（48 图标栏）侧栏展开成覆盖层时，**被内容页盖在下面**：
  标签只露出 104 宽（内容起点 = 48 + 56），且点击内容区覆盖层不关、页面不跳。
  截图 `live-view-20261207/p-cmd.png`。先查 `MetroNavigationView` 覆盖层层级和轻触关闭；离屏要补一张「常规档展开」快照。
- **dg-10 已取消**（断电），1h16m，未提交。现场：worktree `~/kt/dg-10` 原样保留；另存补丁
  `~/.local/state/kanesumi/dg-10-wip-20261207.patch`（1765 行），新增文件打包在
  `dg-10-wip-untracked-20261207.tgz`（body.rs / rail.rs / rail_data.rs）。
  续做：`ad.py run ... dg-10 --rerun`；worker 进来先复核现场，不要从头写。
- 真机工具（本次自写，可复用）：`live-view-20261207/`
  - `wingeo.sh`：KWin 脚本取窗口几何，逻辑坐标。
  - `nav.sh`：注入点击并截全屏、按几何裁出窗口。
  - `live.sh`：起进程并截活动窗口。
  点击坐标一律先跑 `wingeo.sh`，窗口位置每次启动都会变。
- 用户放宽：同机工人上限 2 → 4（12-07 当次指令）。

### 明日顺序
1. 续 dg-10（内容起点贴边是构图问题的大头）。
2. 立卡修侧栏覆盖层层级 / 轻触关闭（与 dg-10 同改 `navigation_view.rs`，等 dg-10 合入后派）。
3. 真机逐页走查：用 `nav.sh` 截全部分类页和控件页，先看结构，再请用户判行为。
4. 遗留待裁：搜索框边距（v1 的 10 还是真机的 16）、dg-9 动效五页归组、静置 CPU、de-p1 基线。
