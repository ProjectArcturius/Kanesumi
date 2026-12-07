# dg-7 · 七个无独立页的控件补真实页（交付）

上位：0.2.0 判据 A（78 页都不是占位页）与 `docs/elegance/GALLERY_GAP_2026-12-04.md`。
分支 `oc/dg-7`（基线 `04a9fda`，dg-6 合入后）；前置 dg-6 的 1.1.1.0 目录 / 侧栏形态未动。

**结论：七个 id 全部接上 `catalog::page_fn`，新增 7 个页面文件、15 个示例（Kanesumi 自有五页
均带选项 / 交互），全部带 `// [example:<id>]` 源码块。验收 5 条全绿**（gallery 测试 179 通过、
api_surface 1 通过、clippy 163 条 = 基线、页面目录 `Rect::new` 0 处、14 张 960×630@2× 快照）。

## 一、七页与示例

| id | 页文件 | 示例数 | 示例 |
|---|---|---:|---|
| `text-block` | `kanesumi-gallery/src/pages/text_block.rs` | 4 | 简单文本 / 应用样式 / 各种属性 / 内联元素 |
| `scroll-view` | `pages/scroll_view.rs` | 1 | ScrollViewer 里的内容 |
| `dropdown-menu` | `pages/dropdown_menu.rs` | 2 | 长菜单与滚动 / 级联与勾选 |
| `frame` | `pages/frame.rs` | 2 | 前进与返回 / 转场 |
| `title-bar` | `pages/title_bar.rs` | 2 | 基本用法 / 返回键与展开态 |
| `surface` | `pages/surface.rs` | 2 | 面板与卡片 / 投影档位 |
| `candidate-window` | `pages/candidate_window.rs` | 2 | 基本候选窗 / 分页与省略 |

### 1.1 `text-block`（元素树 `Label`，XAML TextBlock）

四例结构照 XCG 1.1.1.0 `TextBlockPage.xaml` 的 HeaderText：

1. **简单文本**：一条 `Label::wrap(None)`，主题正文样式。
2. **应用样式**：Header 46 / Subheader 34 / Body 15 / Caption 12 四档，每档上方标样式名与
   字号 / 行高；数值取 `MetroTheme::typography`，不手抄 XCG 的字号。
3. **各种属性**：420 宽容器里的长段落；选项栏即时改对齐（左 / 中 / 右）、换行、最多两行，
   输出行回填当前组合。
4. **内联元素**：`MetroRichTextBlock` + `TextRun` 混排普通 / 加粗 / 斜体 / 下划线 / 链接，
   链接发 `LinkActivated` 回填输出。`Label` 没有 Inlines，这一处是公开能力规避，
   缺口登记 `docs/VISUAL_ISSUES.md` V48。

### 1.2 `scroll-view`（`MetroScrollView`，XAML ScrollViewer）

420×240 视口放 12 个高 48 的列表项（内容高 664，可滚 424）。滚轮 / 触控板 / PageDown 都能滚，
`ScrollOffsetChanged` 回填「当前偏移 / 可滚上限」。选项：滚动条 Auto / 总是显示 / 隐藏、
平滑滚动开关。

### 1.3 `dropdown-menu`（`MetroDropdownMenu` 面板）

面板是弹层本体，元素树里的公开宿主是 `MenuFlyout`（DropDownButton / MenuBar / 右键菜单同源），
页面用 `MenuFlyout::new(owner, items)` 挂在触发按钮下方：

1. **长菜单与滚动**：20 项 / 5 项两档（选项切换），演示 504 px 面板上限与内部滚动。
2. **级联与勾选**：排序方式子菜单（单选组）+ 显示隐藏文件（勾选）+ 分隔线 + 刷新，
   选中项经 `MenuInvoked` 回填。

### 1.4 `frame`（`MetroFrame`）

1. **前进与返回**：页工厂按 `DemoPage` 建主页 / 详情页 / 设置页；「打开下一页」按需建页、
   「返回」走 `go_back`，输出行显示当前页、栈深与转场。
2. **转场**：单选 Entrance / DrillIn / SlideFromRight / Suppress，带转场前进；输出显示所选转场。

### 1.5 `title-bar`（`MetroTitleBar`）

1. **基本用法**：Compact 32 px、标题 12 px；垫一层 `background` 模拟窗口标题区（控件本身只画
   Back / 标题，不画底）。
2. **返回键与展开态**：Back 点击发 `TitleBarAction(Back)` 并回填输出；选项可改标题文本、
   显示返回键、Expanded（48 px）、激活态。

### 1.6 `surface`（`MetroSurface`）

1. **面板与卡片**：`panel` 与 `elevated(CARD)` 并排，各 260×140。示例卡底就是 `surface`，
   平铺面板显式换 `background` 才分得开（页面注释说明）。
2. **投影档位**：单选无 / CARD / FLYOUT / DIALOG，勾选 1 px 描边与强调色 tint（8%），
   输出当前组合。

### 1.7 `candidate-window`（`MetroCandidateWindow`）

1. **基本候选窗**：5 词、高亮项单选可切；点候选发 `CandidateChosen`，高亮跟随并回填词。
2. **分页与省略**：12 词、每页最多 9 项；上一页 / 下一页改页码、`has_prev` / `has_next` 与
   候选集，输出页码。实际使用时挂在文本框下方的弹层里，页内内联摆放以便直接点击。

## 二、接线与文案

- `catalog.rs::page_fn` 新增 7 个分支；`CONTROLS` 条目的 `status` 全部保持 `None`（未动徽标）。
- `pages/mod.rs` 新增 7 个模块声明；每页统一 `PageBuilder` / `ExampleBuilder` 写法。
- 所有新文案进 `kanesumi-gallery/i18n/zh-CN/gallery.ftl`（+115 行），代码里没有中文文案；
  候选词演示数据也走 ftl（`|` 分隔）而不是硬编码。
- 未改控件实现、已有页面版式与示例数；未引入依赖。

## 三、验收记录（逐条实际执行）

| # | 命令 | 结果 |
|---|---|---|
| 1 | `cargo test -p kanesumi-gallery` | **绿**（exit 0）：lib 143、behavior_controls 18、behavior_input 17、nav_hierarchy_snapshot 1；0 失败 |
| 2 | `cargo test -p kanesumi-element --test api_surface` | **绿**（exit 0，1 通过） |
| 3 | `cargo clippy --workspace --all-targets` | **163** 条 `^warning:`（基线 163；7 个新文件 0 条） |
| 4 | `! rg -q 'Rect::new' kanesumi-gallery/src/pages` | **绿**（exit 0，0 命中） |
| 5 | 任务书快照命令（7 页 × 亮/暗） | **绿**（exit 0）：14 张 1920×1260（960×630 @2×） |

> clippy 第一次原样执行在 `kanesumi-controls` 编译期被 OS `Resource temporarily unavailable
> (os error 11)` 中断（不是 lint 失败）；等负载回落后**原样重跑** `Finished`，163 条 `^warning:`，
> 7 个新文件 0 条。两轮输出都在本机会话日志里。

像素自检（不是人眼）：14 张必需快照唯一色 461–600、亮度标准差 20.8–43.1；同页亮/暗平均亮度差
223.0–234.7；七页亮色平均亮度两两差 2.9–5.2（不是同一张图）。另渲染 14 张 960×2000 长图
（`.oc/out/dg-7/tall/`，不进 git）确认全部示例参与布局，非空白。

新增测试 22 条（全绿）：

- `text_block`：`page_has_four_examples`、`alignment_and_wrap_options_apply`、
  `inline_example_uses_rich_text_runs`。
- `scroll_view`：`page_has_one_example`、`content_exceeds_viewport`、
  `wheel_scroll_updates_offset_and_output`、`visibility_option_switches_scrollbar`。
- `dropdown_menu`：`page_has_two_examples`、`long_menu_caps_and_option_shrinks`、
  `selecting_item_reports_label`、`submenu_opens_and_selects`。
- `frame`：`page_has_two_examples`、`forward_and_back_update_page_and_output`、
  `transition_option_applies_on_forward`。
- `title_bar`：`page_has_two_examples`、`back_button_reports_action`、
  `expanded_option_changes_height`。
- `surface`：`page_has_two_examples`、`elevation_border_and_tint_options_apply`。
- `candidate_window`：`page_has_two_examples`、`clicking_candidate_reports_word`、
  `highlight_option_changes_selected_item`、`next_page_updates_candidates_and_output`。

## 四、截图清单（`/home/rain/.local/state/kanesumi/dg-7/`）

任务书命令产物：7 页 × 亮/暗 = 14 张，均为 1920×1260（960×630 @2×）。

| 文件 | 应看什么 |
|---|---|
| `text-block-light-2x.png` / `text-block-dark-2x.png` | 页头 + 例 1「简单文本」；长段落按内容宽换行 |
| `scroll-view-light-2x.png` / `scroll-view-dark-2x.png` | 420×240 视口、12 个高 48 列表项、右侧 8 px 滚动条拇指；视口外内容被裁 |
| `dropdown-menu-light-2x.png` / `dropdown-menu-dark-2x.png` | 页头 + 例 1 触发按钮与说明（静态快照菜单未打开） |
| `frame-light-2x.png` / `frame-dark-2x.png` | 520×180 Frame 内的「主页」页 + 前进 / 返回按钮 |
| `title-bar-light-2x.png` / `title-bar-dark-2x.png` | 520 宽 Compact 标题栏坐在 `background` 标题区上；标题左缘 16 px |
| `surface-light-2x.png` / `surface-dark-2x.png` | 260×140 平铺面板与 CARD 卡片并排；面板 1 px 描边、卡片投影 |
| `candidate-window-light-2x.png` / `candidate-window-dark-2x.png` | 5 个候选的横排候选窗，第 1 项强调色高亮；候选窗垫在 `background` 上 |

补充（不进 git）：`.oc/out/dg-7/tall/<page>-<theme>-1x.png`（960×2000，14 张）可看全部示例，
包括 TextBlock 四例、Surface 投影档选项、候选窗第二例的翻页按钮。

## 五、偏差与理由

1. **TextBlock 内联用 `MetroRichTextBlock`**：`Label` 没有 XAML `Inlines`，这是公开能力规避，
   不是把别的控件冒充 TextBlock；页面标题、说明与源码块都写明。缺口登记 V48。
2. **`dropdown-menu` 用 `MenuFlyout` 挂面板**：`MetroDropdownMenu` 是面板本体（`owner` 为
   `pub(crate)`），元素树里选中动作的公开宿主就是 `MenuFlyout`；页面演示的是面板的 504 px 封顶、
   级联、单选 / 勾选，不是另造一个下拉控件。
3. **候选窗以内联方式摆放**：控件本身是纯展示件，真实场景由输入法引擎注入并挂在文本框下方；
   内联才能直接点候选 / 翻页做可交互验收，页面第 7 节已写明这一处置。
4. **`surface` 的平铺面板换 `background` 底色**：示例卡底也是 `surface`，不换色平铺面板不可见；
   只改演示实例，不改 `MetroSurface` 的默认值。
5. **`title-bar` 垫 `background` 条**：`MetroTitleBar` 只画 Back / 标题、不画底；窗口按钮归宿主，
   本页只演示标题栏本体（与 `control-window` 页分工一致）。
6. **仅格式化 7 个新文件**：仓基线不是 rustfmt-clean，未跑 `cargo fmt --all`（dg-6 报告同款提醒）。
7. **clippy 前本地克隆了资产子模块**：worktree 的 `assets/kanesumi-assets` 初始为空，从同 commit
   `b05370d` 的 `dc-4` worktree 本地 clone（未联网、未改指针、未提交子模块内容），否则
   `kanesumi-anim/tests/tokens_match_assets.rs` 会让 `--all-targets` 编译失败。

## 六、范围外发现

1. `kanesumi-gallery/src/env.rs:10` 的 `use crate::catalog;` 与 `shell.rs:1067` 的测试
   `use super::*;` 是基线就有的 unused import 警告；不在本卡范围，未顺手改。
2. `cargo clippy --workspace --all-targets` 的 163 条与 dg-6 基线相同；7 个新文件 0 条。
3. `ControlInfo.page` 字段目前只有 `page_fn` 在用，目录项的 `page` 字段仍是历史遗留；本卡按
   任务书只接 `page_fn`，没有改目录结构。

## 七、未完成 / 不确定

1. **XCG 源文件不在本仓**：`TextBlockPage.xaml` / `ScrollViewerPage.xaml` 只按任务书描述的结构
   对齐；四档样式的具体字号 / 行高取 Kanesumi 令牌（Header 46 / Subheader 34 / Body 15 /
   Caption 12），不是 XCG 的 28 / 20 / 14 等原值。若要求逐值相同，需另开卡改 typography。
2. **只看离屏 CPU 快照**：没在真实合成器里跑；悬停、弹层动画、滚动惯性未截。
3. **窄档未截**：只在 960×630 出图；540 宽下候选窗按 `CANDIDATE_MAX_W = 640` 量测，是否超出
   内容列尚未实测（推测会超，未登记为缺陷，见下一步）。
4. **图的观感只能由人判断**：像素自检只能证明非空白、亮暗不同、七页不同，不能判断间距 /
   对齐 / 卡片观感；调度者看图后若有版式问题，按 dg-7 禁止条款另开卡。

## 八、下一步

1. 调度者看 `~/.local/state/kanesumi/dg-7/` 的 14 张图；需要看全例时用 `.oc/out/dg-7/tall/`。
2. 若接受 V48 的处置，另立 dc 卡给 `Label` 补 Inlines / TextTrimming；本卡只登记不修。
3. 若要覆盖窄窗，补一张 540 宽快照并实测候选窗 640 上限；如确认溢出，再登记 V47。
