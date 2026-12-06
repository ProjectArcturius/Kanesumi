# dg-5d · 日期、媒体、动效、布局九页（交付）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §1.2、§三 D9/D10；任务书
`docs/elegance/tasks/dg-5-coverage-pages.md`。分支 `oc/dg-5d`（基线 `main`，dg-5c 合入后）。

**结论：九页完成**（`calendar-view` / `calendar-date-picker` / `person-picture` /
`animated-icon` / `parallax-view` / `two-pane-view` / `swipe-control` / `table` / `acrylic`）。
每页有基本用法、可调选项（改后控件状态确实变）、规范列出的主要变体与源码标记。
补了缺失的 `table` 目录项；`acrylic` 从旧的 `migrated::acrylic` 换成 `kanesumi-canvas`
亚克力管线的样式页。发现 2 条控件问题（V44 / V45），未改控件。新增 19 条页测试。

## 一、逐页四态

| 页（SPEC） | 基本用法 | 可调选项（立即生效） | 主要变体 | 测试 | 截图 |
|---|---|---|---|---|---|
| `calendar-view`（§45） | 2026-12 月历，今天 12-04、选中 12-18；点日格写输出 | 周起始日（周一 / 周日）、显示模式（月 / 年 / 十年）、高亮今天 | 年 / 十年双实例、周一 / 周日开头双实例 | 2 条 | ✅ 亮/暗 |
| `calendar-date-picker`（§46） | 已选 12-18 的触发器，点开弹层拾取 | 未选占位（文本与宽度都变）、禁用 | 占位态、禁用态 | 3 条 | ✅ 亮/暗 |
| `person-picture`（§16） | 96 px「陈静」+ 角标 7 | 角标 99+、改用拉丁名（自动首字母 AL） | 96/64/40 三档、三种首字母来源 | 1 条 | ✅ 亮/暗 |
| `animated-icon`（§31） | 32 px，Down → Up 的 0.1s 插值 | 状态：开、方向对：Left ↔ Right | 四个静态方向、16/24/32 三档 | 2 条 | ✅ 亮/暗 |
| `parallax-view`（§30） | 520×140，偏移 120 × 系数 0.5 = 位移 60 | 偏移 0/120/240、系数 0.25/0.5/1.0 | 0.25 与 0.75 对照、夹紧与不夹紧 | 1 条 | ✅ 亮/暗 |
| `two-pane-view`（§22） | 520×260 窄容器 → SinglePane | 单面板优先 Pane2、宽屏右左分栏 | 520×220 Wide、300×300 Tall | 2 条 | ✅ 亮/暗 |
| `swipe-control`（§32） | 520×48 文件行；左「收藏 / 删除」、右「更多」 | Execute 模式（拖出即触发） | 右侧操作项、Execute 触发 | 2 条 | ✅ 亮/暗 |
| `table`（§51） | 表头 + 4 行，选中「设计稿.fig」 | 选中「设计稿.fig」、禁用「季度报告.pdf」、按大小降序 | 展开行（三角 + 缩进子项）、排序表头 | 4 条 | ✅ 亮/暗 |
| `acrylic`（`ACRYLIC_RECIPE.md`） | 程序壁纸 vs 亚克力 240×135 | 模糊 0/12/24/40、着色 0/55/85%、颗粒开关 | 配方四层分解、HostBackdrop 令牌 | 2 条 | ✅ 亮/暗 |

截图共 18 张（`<页>-<light|dark>-2x.png`），见 §七。

## 二、每页示例清单与 SPEC 章节

页源文件顶部都写了 `参 CONTROL_SPEC §<n>`（`acrylic` 为 `参 docs/ACRYLIC_RECIPE.md`：
`CONTROL_SPEC` 没有亚克力节，它是 canvas 材质管线而非控件）。每个示例用
`// [example:<id>]` 包住，「源代码」块由 `source::snippet` + `include_str!` 截取 ——
展示的代码就是页面跑的代码。

### calendar-view（§45）

1. `calendar-view-basic` —— 280×318 月视图，今天 2026-12-04、选中 12-18；
   选项「周起始日（周一 / 周日）」「显示模式（月 / 年 / 十年）」「高亮今天」；
   点日格 → `DateSelected` → 输出「已选择：2026年12月18日」。
2. `calendar-view-modes` —— 年视图（12 个月）与十年视图（12 年）并列，各 280×318。
3. `calendar-view-week-start` —— 周一开头 / 周日开头两个实例（选中 12-06 周日），
   演示同一日期落在第 7 列与第 1 列。

### calendar-date-picker（§46）

1. `calendar-date-picker-basic` —— 已选 2026-12-18；选项「未选（显示『选择日期』）」
   （改 `selected` 后文本变占位、触发器宽度收缩）与「禁用」；弹层选中 → `DatePicked` →
   输出「已选择：…」，弹层关闭、焦点回触发器。
2. `calendar-date-picker-placeholder` —— 未选态：占位文本「选择日期」、日历字形。
3. `calendar-date-picker-disabled` —— 构建后 `set_enabled(false)`：不响应点击 / 键盘，
   弹层不打开。

### person-picture（§16）

1. `person-picture-basic` —— 96×96「陈静」显式首字母「陈」+ 角标 7；
   选项「角标 99+」（7 → 120，绘制 99+）与「改用拉丁名」（Ada Lovelace，
   `initials = None`，自动首字母 AL）。
2. `person-picture-sizes` —— 96 / 64 / 40 三档，保持正圆。
3. `person-picture-initials` —— 陈静（显式「陈」）/ 李伟（显式「李」）/
   Ada Lovelace（自动 AL），下方标注姓名。

### animated-icon（§31）

1. `animated-icon-basic` —— 32 px 图标，默认 `dir_off = Down` / `dir_on = Up`；
   选项「状态：开」触发 0.1s 插值，「方向对：左 ↔ 右」换正交对。
2. `animated-icon-directions` —— 向下 / 向上 / 向左 / 向右四个静态 chevron。
3. `animated-icon-sizes` —— 16 / 24 / 32 三档图标槽。

### parallax-view（§30）

1. `parallax-view-basic` —— 520×140 视口，内容为「远山 / 湖面 / 小舟」三块景物条；
   偏移 120 × 系数 0.5 = 位移 60；选项「偏移 0/120/240」「系数 0.25/0.5/1.0」，
   改后立即重排并写输出「位移 240 px」。
2. `parallax-view-ratios` —— 同一偏移 120 下系数 0.25 / 0.75 对照（位移 30 / 90），
   两个 240×120 视口并列。
3. `parallax-view-clamped` —— 系数 1.0、偏移 180、上限 0.25 × 240 = 60：
   左「夹紧（上限 60）」、右「不夹紧（180）」对照。

### two-pane-view（§22）

1. `two-pane-view-basic` —— 520×260 窄容器 → SinglePane，Pane1「邮件列表」/ Pane2
   「阅读窗格」；选项「单面板优先：右侧」把满宽面板从 Pane1 切到 Pane2。
2. `two-pane-view-wide` —— 520×220，宽屏阈值调到 300 → Wide；选项「宽屏右左分栏」
   把 Pane1 从左换到右。
3. `two-pane-view-tall` —— 300×300，宽阈值 9999、高阈值 200 → Tall（TopBottom）。

### swipe-control（§32）

1. `swipe-control-basic` —— 520×48「季度报告.pdf / 2.4 MB · 昨天」行，左项「收藏 / 删除」、
   右项「更多」；选项「Execute 模式」；拖出后点项 → 输出「已执行：收藏」。
2. `swipe-control-right` —— 右项「更多 / 未读」，向左拖出（`right_items`）。
3. `swipe-control-execute` —— `SwipeMode::Execute`：拖过阈值即触发首项并复位，不保留展开态。

### table（§51）

1. `table-basic` —— 表头（名称 / 修改时间 / 大小）+ 4 行文件；选项「选中『设计稿.fig』」
   （默认勾选，改行 `set_selected`）、「禁用『季度报告.pdf』」（改后点击不投动作）、
   行点击输出「已选择：… · 第 n 行 · 第 m 列」。
2. `table-tree` —— 目录行「文档」带展开三角 + 两个缩进子项；点三角收起 / 展开子项。
3. `table-sort` —— 排序表头（默认名称升序）；选项「按大小降序」改表头箭头，
   点「大小」列头 → `SortRequested` → 输出「已按『大小』升序排序」。

### acrylic（`docs/ACRYLIC_RECIPE.md`）

1. `acrylic-basic` —— 程序生成的暮色壁纸 vs `Acrylic` 处理后的 240×135 图；
   选项「模糊 0/12/24/40」「着色 0/55/85%」「颗粒 5%」，每次改都重建位图并写输出。
2. `acrylic-recipe` —— 四层分解：原图 / 仅模糊 / 提饱和 + 亮度层 / 最终（+ 着色与颗粒），
   每张 160×90。
3. `acrylic-brush` —— `theme.host_backdrop_brush()` 的 fallback 与 tint 80% 两块色板
   （180×96）+ 说明；窗口背板不可用时的退路。

## 三、目录表与 status

- 九项的 `page` 字段都填了（`catalog.rs`），`page_fn` 同步加了分支 —— `page` 是目录表契约，
  `page_fn` 是 `frame.rs` 的实际取页入口，只填一处会出现「表里有页、打开是占位」的漂移。
- **新增目录项 `table`**（任务书 b 批补充口径：缺项同法处理）：原先 `catalog.rs` 没有表格项，
  页面无处可挂。现加在「集合」`swipe-control` 之后（`Symbol::ViewAll`，`status = New`）；
  `control-table` / `control-table-summary` 两条文案加进 `i18n/zh-CN/gallery.ftl`，
  `catalog::tests::title_and_summary_keys_exist_in_source_locale` 覆盖。
- `acrylic` 的 `page_fn` 从 `migrated::acrylic` 换成 `pages::acrylic::page`；
  `migrated.rs` 里的 `acrylic_demo` / `acrylic` 旧页与随之无用的 `Border` / `Stack` 导入已删。
  `acrylic-fallback` / `acrylic-tint` / `acrylic-note` 三条文案被新页的 HostBackdrop 示例复用。
- `status = New` 的依据（`git log --reverse` 首提交）：

  ```
  46c2eae 2026-10-01 feat(controls): MetroCalendarView。
  0b87025 2026-10-01 feat(controls): MetroCalendarDatePicker。
  3fbf942 2026-11-07 feat(table): 表格行与表头落地（§51）。
  ```

  `table`（1 个月前）与 `calendar-view` / `calendar-date-picker`（2 个月前）标 `New`；
  其余六项控件均为 2026-08-12 前后，保持 `None`。口径沿用 dg-5c（2026-10-02 的 tooltip 标 New）：
  **按控件新增时间、约两个月内算近期**。若你认为只该算一个月内，则两项日历应回 `None` ——
  这条判据与 dg-5a / dg-5c 报告里的待定项是同一个。
- `control-animated-icon-summary` 从「Lottie / 矢量动画图标」改为「状态切换的几何动效图标」：
  实现是 chevron 几何插值（§31），原摘要与代码不符。

## 四、逻辑像素（960×630@1×，整壳，元素树量测）

量测方法：临时集成测试（`GalleryV2` + 960×630 的 `TestHarness`，出到稳态），读元素树矩形；
量完即删，未进提交。

| 页 | 控件 / 示例 | 矩形（逻辑 px） |
|---|---|---|
| `calendar-view` | 基本月历 | 280×318 @ (140, 264.2) |
| | 年 / 十年双实例 | 各 280×318（同 y，x 递增 288） |
| `calendar-date-picker` | 已选触发器 | 163.6×32 @ (140, 264.2)；未选占位更窄（测试断言收缩） |
| `person-picture` | 基本头像（定宽后） | 96×96 @ (140, 264.2)；三档 96 / 64 / 40 |
| | 定宽前（V45 现象） | 532×96 @ (140, 264.2) |
| `animated-icon` | 基本图标 | 32×32 @ (140, 264.2)；方向 24 / 尺寸 16·24·32 |
| `parallax-view` | 基本视口 / 内容行 | 520×140 @ (140, 264.2)；内容行 x=200（shift 60） |
| | 系数 / 夹紧示例 | 各 240×120 |
| `two-pane-view` | 基本容器 / Pane1 / Pane2 | 520×260 @ (140, 264.2)；520×260；0×0（SinglePane） |
| | Wide / Tall 容器 | 520×220；300×300 |
| `swipe-control` | 滑动面 / 内容行 | 519.3×48 @ (140, 264.2)；内容行 520×48 |
| `table` | 表头 / 行 | 564.4×28 @ (140, 264.2)；行 564.4×28，首行 y=292.2 |
| `acrylic` | 壁纸 / 亚克力 | 各 240×135 @ (140, 264.2) / (388, 264.2) |
| | 配方四层 | 各 160×90（两行两列） |

页内容左缘 140 与 dg-2 / dg-5a / dg-5b / dg-5c 一致。`swipe-control` 的 519.3 与 `table`
的 564.4 是 Grid / 卡内容列的实际槽宽（不是手写值），本批未改容器范式。

## 五、测试与验收

新增 19 条（全部在页文件的 `#[cfg(test)]` 里，用元素树驱动；`test_support::build` +
`dispatch`）：

| 页 | 测试 | 断言 |
|---|---|---|
| `calendar-view` | `week_start_and_mode_options_change_view` | 周起始日 0→6 后周日日格 x 左移 6×40；显示模式单选切到 `Year` |
| | `day_click_and_today_option` | 点 12-18 日格 → 输出「已选择：2026年12月18日」、`selected` 同步；关「高亮今天」→ `today == None` |
| `calendar-date-picker` | `empty_option_changes_text_and_width` | 未选项 → `selected == None`、文本「选择日期」、宽度收缩；再点恢复 |
| | `popup_pick_reports_and_closes` | 点触发器开弹层，点 12-20 → 输出、弹层关 |
| | `disabled_option_blocks_popup` | 禁用后点触发器不弹层 |
| `person-picture` | `options_change_badge_and_initials` | 角标 7→120（文本 99+）；拉丁名 → `actual_initials == "AL"`，切回「陈」 |
| `animated-icon` | `state_option_animates_and_settles` | 开 → `state_on` + `is_animating`，稳态 `progress == 1.0`；关回 0 |
| | `horizontal_option_swaps_direction_pair` | `dir_off/on` 由 Down/Up 换成 Left/Right，再切回 |
| `parallax-view` | `offset_and_ratio_options_change_shift` | 120×0.5=60；改 240×1.0 后内容行右移 240，输出「位移 240 px」 |
| `two-pane-view` | `priority_option_switches_single_pane` | Pane1 满宽 → Pane2 满宽、实际子节点排进零宽槽 |
| | `right_left_option_swaps_wide_panes` | Wide LeftRight → RightLeft，Pane1 从左换到右 |
| `swipe-control` | `reveal_left_then_tap_reports_item` | 拖出吸合 `offset == 128`；点首项 → 输出「已执行：收藏」、收起 |
| | `execute_option_triggers_on_drag` | Execute 选项生效；拖过阈值触发首项、`offset == 0`、输出 |
| `table` | `selection_option_changes_row_scene` | 默认选中行场景有 `SelectionTint` 填充；取消后消失、再勾选恢复 |
| | `disabled_option_blocks_row_click` | 禁用「季度报告.pdf」后点该行不写输出 |
| | `clicking_header_reports_sort` | 点「大小」列头 → 输出「已按『大小』升序排序」 |
| | `folder_triangle_toggles_children` | 点目录行三角 → 两个子项隐藏；再点恢复 |
| `acrylic` | `blur_and_grain_options_rebuild_backdrop` | 模糊 40 重建 240×135 位图、像素变、输出同步；关颗粒再变 |
| | `wallpaper_has_color_variation` | 程序壁纸 320×180，顶部与底部像素不同 |

验收命令（原样执行，均 exit 0；`CARGO_TARGET_DIR=~/kt/targets/dg-5`、`CARGO_INCREMENTAL=0`）：

```
cargo test -p kanesumi-gallery -- --test-threads=1
  lib 106 + behavior_controls 18 + behavior_input 17 + nav_hierarchy 1 + doctest 0；
  failed 0，EXIT=0
cargo clippy --workspace --all-targets
  Finished，EXIT=0（仓内既有 warning 未新增；九个新页零告警）
KANESUMI_SNAPSHOT_DIR=/home/rain/.local/state/kanesumi/dg-5d KANESUMI_SNAPSHOT_SCALES=2 \
  KANESUMI_SNAPSHOT_THEMES=light,dark KANESUMI_SNAPSHOT_SIZE=960x630 \
  KANESUMI_SNAPSHOT_PAGES=calendar-view,calendar-date-picker,person-picture,animated-icon,parallax-view,two-pane-view,swipe-control,table,acrylic \
  cargo run -p kanesumi-gallery --example offscreen_pages
  18 张 1920×1260，EXIT=0
! rg -q 'Rect::new' kanesumi-gallery/src/pages
  EXIT=0（无输出）
```

> 首次跑 `cargo clippy --workspace --all-targets` 会先在 `kanesumi-anim` 的
> `tokens_match_assets` 上编译失败（`assets/kanesumi-assets` 子模块未检出）。已用本机对象
> `git submodule update --init assets/kanesumi-assets` 检出到钉住的 `b05370d`（无网络、无代码改动），
> 复跑 EXIT=0。dg-5a / dg-5b / dg-5c 报告记过同一条。
>
> 无管道运行时 clippy 的完整输出约 68 KB，超过本会话的采集上限：两次运行在日志被截断处
> 以 101 结束（末行停在 warning 中间，无 `error:` 行；另一次报 `Resource temporarily
> unavailable (os error 11)`）。同一命令把 stderr 重定向 / 丢弃后 EXIT=0，代码层无错误；
> 这是采集 / 进程资源的环境限制，不是本批代码。

## 六、控件问题（未修，已登记 `docs/VISUAL_ISSUES.md` V44–V45）

| # | 现象 | 页 | 截图 | 逻辑像素 | 怀疑的控件文件 |
|---|---|---|---|---|---|
| V44 | `MetroParallaxView` 的元素树路径不同步 `viewport`：`shift()` 的夹紧上限 = `max_shift_ratio × viewport`，字段默认 0；`arrange` 只按 `scroll` 平移子节点，从不写回自身 `rect` 宽度。宿主只调公开的 `set_scroll_offset` 时位移恒 0，页面必须手写 520 / 240 才生效 | `parallax-view` | `parallax-view-*-2x.png` | 520×140 @ (140,264.2)；内容行 x=200（shift 60） | `kanesumi-controls/src/parallax_view.rs:20`（字段）、`:55-63`（shift）、`:121-127`（arrange） |
| V45 | 一组固定尺寸控件缺 `default_align`（Auto → Stretch）：PersonPicture 被拉成 532×96（角标按 532 宽 rect 右缘定位，跑到头像圆外）、CalendarView 532×318（日格仍 40 px 画在左侧、右侧 252 px 空白，头部导航按 rect/7=76 与日格列错开）、AnimatedIcon 532×16（chevron 落在整行中心 x=266）。页面统一用 `LayoutProps` 定宽规避 | `person-picture` / `calendar-view` / `animated-icon` | `person-picture-*-2x.png` 等 | 定宽前 532×96 / 532×318 / 532×16；定宽后 96×96 / 280×318 / 32×32 | `kanesumi-controls/src/person_picture.rs:320`、`calendar_view.rs:801`、`animated_icon.rs:200`；默认 Stretch `kanesumi-element/src/widget.rs:186` |

**API 观察（不属视觉缺陷，未登记 VISUAL_ISSUES）**：

1. `MetroTableRow` 的 `selected` / `expanded` 是私有字段且无 getter；页测试只能用
   `SceneCommand::FillRect` 的 `SelectionTint` 与子节点 `visible` 间接断言。
2. `MetroCalendarView` 的头部点击会改 `display_mode`，但元素树只发 `DateSelected`，
   不发「视图模式已变」动作 —— 选项栏的单选无法回同步；本页不处理这个反转。
3. `MetroSwipeControl` 没有内容槽（§32 文字写明内容由宿主画）；页面用 Grid 同格叠
   「背景行 + 滑动面」，不是绕 API，但页面结构比别的控件多一层。
4. 表格行的 `with_icon` 只收 `Icon` 位图、不收 `Symbol`；页面用 Gallery 自带的
   `assets/icons/file.svg` / `folder.svg` 光栅化（不是灰方块占位）。

## 七、截图目录与像素断言

- 正式图：`/home/rain/.local/state/kanesumi/dg-5d/`，共 18 张（`<页>-<light|dark>-2x.png`，
  每张 1920×1260）。
- **没有读图**（守则 12 / 14），只做像素断言（PIL）：
  - 18 张均 1920×1260；内容区（x 250–1850、y 400–1250，隔点采样）墨迹：暗色 67 329–212 253，
    亮色 332 294–337 387，无空白页。
  - `person-picture`：头像圆区域（2× x 280–472、y 528–720）墨迹 30 457（暗）/ 14 968（亮）——
    96 px 圆与「陈」字确实画出；亮色圆底 `surface_variant` 与卡片只差 2 级，故墨迹少。
  - `calendar-view`：日历区域彩色像素（隔点）1 834（暗）/ 1 826（亮）—— 选中日 / 今天描边的强调色可见。
  - `table`：第 2 行（选中）填充 `(46,104,204)`（暗）/ `(195,203,235)`（亮），
    第 1 行 `(23,23,23)` / `(242,242,242)` —— `SelectionTint` 确实落在选中行。
  - `parallax-view`：视口左 60 px 背景带 `(0,0,0)`（暗）/ `(255,255,255)`（亮），
    内容区 `(51,51,51)` / `(240,240,240)` —— 位移 60 后左侧露出背景条。
  - `acrylic`：原图 16×16 块方差 51.52；亚克力 2.83（暗）/ 1.61（亮）—— 模糊 + 着色确实抹平细节。
  - `swipe-control`：内容行（2× x 300–1200、y 540–612）墨迹 64 800（暗，整行底与页底不同）/
    3 398（亮，文字为主）。
- 首屏 630 高主要展示第一张示例卡；年 / 十年视图、周起始日、Wide / Tall、展开行、
  排序表头、配方四层在滚动区（或仅露顶部），完整内容不在图里；交互态（弹层、滑出、
  展开）由测试覆盖，不是图证。

## 八、还没做的 / 没验证的

- **没读图**。字距、基线、卡片内边距、弹层与锚点的观感这类只能人眼判断的，**需要你看图**。
- **只验了离屏 CPU 光栅器**（`offscreen_pages`），Plasma / Wayland 实机未跑；任务书只要求离屏验收。
- **交互态没有截图**：日期弹层、滑动展开、Execute 触发、表格三角 / 排序后的中间态都没有图；
  测试断言了状态与几何，不是图。
- **首屏主要是一张示例卡**（630 高）：年 / 十年视图、Wide / Tall、展开行、排序表头、
  配方四层需滚动（个别第二卡可能露顶部）。
- **`calendar-view` 的头部点击与选项栏会脱同步**：头部点进年视图后，选项栏仍停在「月」
  （控件不发模式变更动作，见 §六 API 观察 2）。测试只覆盖「选项 → 控件」方向。
- **`parallax-view` 不是真正的「内容宽于视口」**：元素树把子节点矩形夹到父槽位
  （`resolve_axis` 的 `.min(slot)`），内容只能与视口同宽；位移后露出的是外层背景条。
  页面用背景条兜住，但滚动视差常见的「宽图出血」在本范式下演示不了。
- **`table` 的排序只改表头箭头与输出**：行序由数据层决定（§51 明确「只投意图」），
  本页没有重排数据；要演示真实排序需页面自己持数据并 remove/insert 行。
- **`acrylic` 的壁纸是程序生成的**（暮色渐变 + 落日 + 山脊），不是照片；四层的颜色只做
  方差断言，没有逐值对 SDK / 配方表。
- **V45 的截图是定宽后的正确态**：532×96 / 532×318 / 532×16 的缺陷态只在量测里出现，
  没有单独留缺陷截图（页面已规避）。

## 九、范围外发现

1. `assets/kanesumi-assets` 子模块在本工作树未初始化：`cargo clippy` 先在 `kanesumi-anim` 的
   `tokens_match_assets` 上编译失败。已用本机对象检出到 `b05370d`（无网络、无代码改动）。
   dg-5a / dg-5b / dg-5c 也踩过同一条。
2. 删了 `migrated::acrylic`（被新页取代）与 `acrylic_demo`，以及随之无用的 `Border` / `Stack` 导入；
   `acrylic-fallback` / `acrylic-tint` / `acrylic-note` 三条文案保留并被新页复用。
3. `control-animated-icon-summary` 从「Lottie / 矢量动画图标」改为「状态切换的几何动效图标」，
   因为实现是 chevron 几何插值（§31），原摘要与代码不符。
4. 只对九个新页跑了 `rustfmt --edition 2024`；`catalog.rs` / `mod.rs` / `migrated.rs` 未整文件格式化
   （对 `mod.rs` 跑 rustfmt 会递归格式化既有模块，dg-5b 记过）。`page.rs` 只加了
   `content_container`，未保留 rustfmt 的整文件重排。
5. 仓内既有 clippy 告警（controls 41、harness 22、canvas 11 等）与 rustfmt 漂移未处理；
   本批只保证九个新页零告警。
6. 表格行图标用 Gallery 自带的 `file.svg` / `folder.svg` 光栅化：控件 API 只收 `Icon`，
   不收 `Symbol`，与「要图标用 Symbol」的要求在 API 层冲突（见 §六 API 观察 4）。
7. `person-picture` 用中文名 + 显式首字母「陈」：§16 的 InitialsGenerator 对 CJK 返回空，
   控件没有默认人形图形，纯中文名会得到空圆。这是规范行为（「留空」），不是本批要修的缺陷。

## 十、需要你做的

1. **看图**确认九页观感，优先看：
   - `person-picture` 的 96 px 圆与角标位置（V45 修前角标会跑到行右端）；
   - `table` 的列对齐、选中行底色、文件图标；
   - `acrylic` 的壁纸 / 亚克力对照与配方四层；
   - `two-pane-view` 的单面板（Wide / Tall 在滚动区）。
2. 定 V44 / V45 是否开 dc 卡。建议优先级：**V45**（默认 align 让角标错位，影响所有
   PersonPicture 宿主）> **V44**（ParallaxView 的运行时入口默认无效）。
3. 确认 `status` 口径（§三）：按「控件新增时间、约两个月」→ 日历两项 + table 标 New；
   按「只算一个月」→ 日历两项回 None。
4. 确认删旧 `migrated::acrylic` 与改 `control-animated-icon-summary` 可接受。
5. 若希望 `acrylic` 页用真实壁纸而非程序生成图，请给一张可入库的壁纸资产（本批不新增依赖）。

## 十一、下一步

- 合入 `oc/dg-5d` 后，dg-5 a–d 四批齐；可按 §六 开 dc 卡修 V45 / V44，再决定 dn-* 缺口。
- V45 的修法：给三个控件补 `default_align`（PersonPicture / AnimatedIcon 取 Start，
  CalendarView 取 Start），并补「放进宽 Stack 后自然尺寸不被拉伸」的回归测试。
- V44 的修法：`MetroParallaxView::arrange` 里把 `self.viewport = rect.size.width`（主轴）
  再算 `content_rect`，或让 `shift` 在 `viewport == 0` 时退回 `rect` 宽度；补「只调
  `set_scroll_offset` 也能位移」的测试。
