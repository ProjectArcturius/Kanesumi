# dg-4 · 首页、全部控件、分类页、搜索与设置页（交付）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §1.1；任务书 `docs/elegance/tasks/dg-4-*.md`。
分支 `oc/dg-4`。五项页面能力均已落地；三条验收命令原样执行、exit 0（明细见 §六）。

## 一、结论

- 控件卡、首页、全部控件页、分类页、搜索（侧栏输入 + 建议 + 结果页）、设置页全部接在
  dg-1 的 `TreeApp` 骨架上；分类页替换了 dg-1 的「· 标题」占位。
- 新增 `cards.rs` / `search.rs` / `pages/home.rs` / `pages/settings.rs`；
  `PageId` 增 `AllControls` / `Search`，设置页主题与外观包即时生效。
- **一处主动偏离**：侧栏 `MetroAutoSuggestBox` 只当输入框，建议列表由 Gallery 自建
  （控件内置过滤大小写敏感、`suggestions` 无公开 setter / refresh；不改控件库，见 §七-1）。
- **一处字面冲突**：任务书要求 Gallery 内 `Rect::new` 0 处；新页代码为 0，但既有
  `src/demo.rs` 仍有 7 处旧静态演示几何（`main.rs` / `hc_pages` 仍引用），未在本书范围内动（§八-1）。

## 二、改了哪些文件

| 文件 | 改动 |
|---|---|
| `kanesumi-gallery/src/cards.rs` | **新增**：320×96 控件卡 / 分类卡、`SummaryText`（2 行省略）、徽标、卡几何回归测试。 |
| `kanesumi-gallery/src/search.rs` | **新增**：大小写不敏感子串匹配、标题 + 说明命中、≤8 条建议、建议行 `SuggestionRow` 与单测。 |
| `kanesumi-gallery/src/pages/home.rs` | **新增**：首页、分类页、全部控件页、搜索结果页；目录卡网格统一参数。 |
| `kanesumi-gallery/src/pages/settings.rs` | **新增**：主题 / 外观包 / 关于三节；仓库地址用 `MetroFormLink`。 |
| `kanesumi-gallery/src/page.rs` | `PageShared` 增主题 / 外观 / 页级网格 id / 搜索查询；`PageBuilder` 增标题、分区、文本、行、任意控件等辅助；删三个占位页方法。 |
| `kanesumi-gallery/src/frame.rs` | `PageId::{AllControls, Search}`；`GalleryPages.theme` 改为共享句柄（换主题后新页立即用新主题）；`category-<slug>` 别名。 |
| `kanesumi-gallery/src/shell.rs` | 侧栏 `PaneSearch` 槽放 `MetroAutoSuggestBox`；建议弹层、`on_input` 键盘导航、结果页/控件导航；设置页动作接 `apply_theme`；4 条行为测试。 |
| `kanesumi-gallery/src/catalog.rs` | 4 个目录项的状态徽标；`recent_controls` / `all_by_title` 辅助。 |
| `kanesumi-gallery/src/env.rs` | `category-basic-input` 解析测试。 |
| `kanesumi-gallery/src/lib.rs`、`src/pages/mod.rs` | 模块注册。 |
| `kanesumi-gallery/i18n/zh-CN/gallery.ftl` | 新增首页 / 搜索 / 设置文案；`gallery-home` 改为「Kanesumi Gallery」。 |
| `kanesumi-gallery/tests/behavior_input.rs` | 旧 `suggest_filters_on_typing` 在新增侧栏搜索框后需按占位文案取页面控件（断言未改）。 |
| `docs/CANON_VS_TEMPORARY.md` | 登记卡片尺寸 T86。 |

## 三、页面与行为

### 3.1 控件卡（`cards.rs`）

- 卡 320×96（T86 临时值），内边距 12；左 `SymbolIcon` 32，右文字列；标题 `typography.base`
  单行省略，说明 `caption` 最多 2 行、`TextOverflow::Ellipsis`。
- `Status::New / Updated / Preview` 时右上角 `MetroInfoBadge`（`icon(text)` 文字档），
  底色按状态取 Accent / Success / Caution；`None` 不建徽标。
- 卡本身**不画底、不画描边、不判悬停**：`GridView` 的项壳负责 hover / pressed / 焦点框，
  卡的透明 `Border` 不遮 tint。
- 文字列宽显式计算（无徽标 252，有徽标约 210），因为 `Stack` 子项主轴无界量测，不显式给宽
  说明就不会在卡内换行。

### 3.2 首页（`pages/home.rs::home`）

- 标题「Kanesumi Gallery」+ `CARGO_PKG_VERSION` 版本行 + 「全部控件」`MetroFormLink`。
- 「最近新增与更新」：`catalog::recent_controls()`（状态非 `None`，目录顺序）的卡网格。
  当前 4 项：`combo-box` / `items-repeater`（新增）、`window`（更新）、`status-bar`（预览）。
- 「全部分类」：13 张分类卡（图标 + 类名 + 项数），点击进分类页。
- 不放外链图片 hero。

### 3.3 全部控件 / 分类页

- 全部控件：`catalog::all_by_title()`（按 i18n 后标题排序）的卡网格，点击进控件页。
- 分类页：`in_category(cat)` 的卡网格，保持目录顺序；替换 dg-1 占位。

### 3.4 搜索

- 侧栏 `LayoutRole::PaneSearch` 槽：`Border` 槽 + 32 高 `MetroAutoSuggestBox`
  （搜索行 40，控件竖向居中）。
- `search::matches` 对 i18n 后的标题与说明做 `to_lowercase` 子串匹配；空串 / 纯空白不命中。
- 建议列表最多 8 条（`SUGGESTION_LIMIT`），点选即导航；↑/↓ 在 `on_input` 里截住、
  Enter 有高亮则导航到控件；无高亮时放行给 `AutoSuggestBox` 发 `QuerySubmitted`，
  进「搜索结果」页（控件卡网格）。
- 0 结果时一句「没有找到 “xxx”」；结果页查询来自 `PageShared.search_query`。

### 3.5 设置页（`pages/settings.rs`）

- 主题：`MetroRadioButtons` 浅色 / 深色 / 跟随系统；发送 `RadioSelectionChanged` 后
  外壳重建 `MetroTheme` 并 `Tree::set_theme`，整树即时重绘。
- 外观包：Win10 / Win11（参考）；`AppearancePack::for_id(...).apply(base)`，
  Win11 下 `tokens.corner_radius == Rounded(4)`。
- 关于：版本、仓库地址 `MetroFormLink`（target `repository`；点击不打开浏览器）。
- 设置不落盘（未做，见 §七）。

## 四、逻辑像素表（960 × 630，1×）

观测方式：`shell::tests::home_geometry_shares_left_edge`、`cards::tests::card_is_320x96_with_top_right_badge`
用 `TestHarness` 出帧后读 `Tree::rect`；离屏 PNG 的像素带扫描用于交叉核对（标题墨迹落在 120–157 带、
分类首行墨迹落在 600–629 带）。960 宽下 NavigationView 解析为 LeftCompact（48），
内容区 = 48 pane + 56 nav content margin + 24 页边距，左缘 **128**；2× 时全部 ×2。

| 项目 | 逻辑像素 |
|---|---|
| 页面内容左缘（标题 / 分区标题 / 网格 / 卡片） | **128**（四个区块一致） |
| 首页标题「Kanesumi Gallery」 | x=128，y=108，高 49.2 |
| 「最近新增与更新」小标题 | x=128，y=247.2，高 29.0 |
| 最近项网格 | x=128，y=288.2，796 × 216（4 卡 / 2 列 / 2 行） |
| 「全部分类」小标题 | x=128，y≈536.2，高 29.0 |
| 分类网格 | x=128，y≈577.2（首屏只露出第一行卡片的上部，需滚动） |
| 控件卡 | **320 × 96**；卡内边距 12 |
| 卡横向步进 | **332** = 320 + GridViewItem 右边距 4 + 间距 8 |
| 卡纵向步进 | **108** = 96 + GridViewItem 下边距 4 + 间距 8 |
| 卡左侧图标 | 32 × 32；图标左缘 = 卡左 + 12（x=140） |
| 图标与文字列间距 | 12；文字列左缘 = 卡左 + 56（x=184） |
| 文字列宽 | 252（无徽标）/ 210（有徽标，实测 `combo-box` 卡） |
| 右上角徽标 | 距卡顶 12、距卡右 12 |
| 图标中线 vs 卡中线 | 48 vs 48，**偏差 0** |
| 文字块中线 vs 卡中线 | 48 vs 48，**偏差 0** |
| 标题行中线 vs 图标中线 | 37.6 vs 48，**-10.4**（单行说明；标题贴文字块顶 + 11） |

- 标题中线偏移随说明行数增大：两行说明时文字块高约 60.8，标题中线约 28.6，偏移约 -19.4。
  **这条是公式推算，未单独拍一张两行说明的卡验证。**
- 0 偏差的「文字块」指标题 + 说明组成的纵向 Stack；不是标题行本身。标题行在块顶，
  所以看起来比图标中线高，这是「块居中」而非「标题居中」的结果。

## 五、测试（新增 20 条）

| 测试 | 钉住的契约 |
|---|---|
| `search_matches_cjk_and_ascii_case_insensitive` | 中文子串；`BUTTON` / `but` / `BuTtOn` 均命中 `Button`；不相关不命中。 |
| `empty_query_matches_nothing` | 空串 / 纯空白不命中，`hits` 为空。 |
| `search_finds_title_and_summary` | 标题命中 `combo-box`；说明「虚拟滚动」命中 `list`。 |
| `search_without_match_is_empty` | 无结果时 `hits` / `suggest` 为空。 |
| `suggestions_are_capped` | 建议条数 ≤ 8。 |
| `card_is_320x96_with_top_right_badge` | 卡 320×96、图标 32 且与卡中线对齐、文字块与卡中线对齐、徽标贴右上角 12。 |
| `summary_is_capped_to_two_lines` | 长说明实际排版 >2 行时，量测高度仍封顶 2 行。 |
| `none_status_has_no_badge` | `Status::None` 不建徽标。 |
| `home_lists_new_and_updated_only` | 最近网格条数 = 状态非 `None` 的目录项数；含「下拉框」「窗口」，不含无状态的「按钮」；分类网格 13。 |
| `category_page_lists_its_controls` | 基本输入分类网格条数 = 该类目录项数；含「按钮」「下拉框」，不含「列表」。 |
| `all_controls_page_uses_title_order` | 全部控件条数 = 60；标题顺序 = 排序后顺序。 |
| `search_results_page_caps_and_reports_empty` | 0 结果不建网格，出现「没有找到」。 |
| `theme_radio_switches_theme` | 点「浅色」后 `Tree::theme().scheme == Light`，外壳主题同步。 |
| `appearance_switch_changes_control_radius` | 点 Win11 后 `tokens.corner_radius == Rounded(4)`，`PageShared.appearance == Win11`。 |
| `home_geometry_shares_left_edge` | 标题 / 两个分区标题 / 网格同一左缘 128；卡 320×96、步进 332 / 108。 |
| `search_suggestion_click_navigates` | 键入出建议；点第一行导航到第一命中控件。 |
| `search_enter_opens_results` | 无高亮回车 → `PageId::Search`，查询写入 `PageShared`。 |
| `search_arrow_enter_navigates` | `on_input` 的 ↓ 高亮首条、Enter 直接导航。 |
| `home_all_controls_link_navigates` | 点首页「全部控件」链接 → `PageId::AllControls`。 |
| `category_card_click_navigates` | 点基本输入分类第一张卡 → `PageId::Control("button")`。 |

## 六、验收（原样执行）

```
export CARGO_TARGET_DIR=~/kt/targets/dg-4 CARGO_INCREMENTAL=0
cargo test -p kanesumi-gallery -- --test-threads=1
cargo clippy --workspace --all-targets
KANESUMI_SNAPSHOT_DIR=~/.local/state/kanesumi/dg-4 KANESUMI_SNAPSHOT_SCALES=1,2 \
  KANESUMI_SNAPSHOT_THEMES=light,dark KANESUMI_SNAPSHOT_SIZE=960x630 \
  KANESUMI_SNAPSHOT_PAGES=home,all-controls,category-basic-input,settings \
  cargo run -p kanesumi-gallery --example offscreen_pages
```

| 命令 | exit | 汇总行 |
|---|---:|---|
| `cargo test -p kanesumi-gallery -- --test-threads=1` | 0 | lib `39 passed`；`behavior_controls` 18；`behavior_input` 17；`nav_hierarchy_snapshot` 1；合计 75。 |
| `cargo clippy --workspace --all-targets` | 0 | 0 error；仓库存量 warning 未清（本卡新增文件 0 条）。 |
| `cargo run … offscreen_pages` | 0 | 16 张 PNG：4 页 × 亮/暗 × 1×/2×；`category-basic-input` 的产物文件名为 `basic-input-*`（分类 slug 未改）。 |

- 离屏目录：`~/.local/state/kanesumi/dg-4/`。
- 像素断言（未读图）：16 张尺寸正确；首页标题 / 最近卡 / 分类首行、全部控件首屏与底部、
  设置单选组区域均有非背景像素；亮暗底色明显不同；三页两两差异 > 6000 像素。
- `cargo clippy` 首次失败是 assets 子模块未初始化（`tokens_generated.rs` 缺失）；
  `git submodule update --init assets/kanesumi-assets` 后 exit 0。这是工作树状态，不是代码改动。

## 七、偏离、未做与没验证的

### 7.1 已验证（说得出测法）

- 上述 20 条新测试 + 既有 55 条：`cargo test -p kanesumi-gallery -- --test-threads=1` 75 passed。
- 主题 / 外观包切换：点真实 `MetroRadioButtons` 项 → `on_action` → `Tree::set_theme`，
  断言整树主题与圆角（`theme_radio_switches_theme` / `appearance_switch_changes_control_radius`）。
- 搜索建议：键入「按」→ 自建弹层 8 行 → 点第一行导航；↓ + Enter 经 `on_input` 导航；
  无高亮 Enter 进结果页。三条测试分别覆盖。
- 卡几何、2 行封顶、首页左缘 / 步进：`TestHarness` 读 `Tree::rect`；离屏 PNG 像素带交叉核对。
- 三条验收命令 exit 0（§六）。

### 7.2 主动偏离

1. **搜索建议列表不用 `MetroAutoSuggestBox` 自带弹层**。原因（读控件源码确认）：
   `rebuild_shown` 用 `s.contains(&q)` 是**大小写敏感**的；`suggestions` 是 pub 字段但没有
   公开的 setter / refresh，`rebuild_shown` / `sync_popup` 都是私有。为不改控件库，
   Gallery 只把控件当输入框，建议弹层由 `shell.rs` 用 `Border + Stack + SuggestionRow` 自建。
   控件本身能正常发 `QuerySubmitted`（无高亮回车）。这条建议另开 de 卡补「公开刷新接口 +
   大小写不敏感过滤」。
2. **GridView 在页内不虚拟滚动**。页根是 `MetroScrollView`（dg-1 的返回栈滚动恢复契约），
   GridView 在其中拿到无界高度、按整份内容量测；60 张卡在「全部控件」页全部 realize。
   当前规模无感，但超过 ~200 项会吃内存。若要把 GridView 当滚动宿主，需要改页根契约，另卡。
3. **960 宽下侧栏是 LeftCompact（48）**，PaneSearch 槽被收起，只显示放大镜；点放大镜
   展开后搜索框才出现（de-a3 的 Auto 语义）。验收 960 快照里看不到搜索框，不是没接。
4. **状态徽标是静态目录标注**：`combo-box` / `items-repeater` = New，`window` = Updated，
   `status-bar` = Preview。不是从发布流 / git 日期生成；改状态要改 `catalog.rs`。
5. **`category-basic-input` 是验收别名**：`PageId::from_slug` 接受 `category-<分类 slug>`，
   分类自身 slug 仍是 `basic-input`，所以截图文件名是 `basic-input-*`。

### 7.3 未做

- **设置不落盘**（任务书明确「未做」）：主题 / 外观包只活进程内，重启回 `THEME` 环境值 + Win10。
- **仓库链接不打开浏览器**：`HyperlinkButton` 尚未实现，`MetroFormLink` 只发
  `FormLinkClicked { target: "repository" }`，外壳故意不处理（不用 FormLink 冒充外链）。
- **「跟随系统」不订阅**：点该档时读一次 `system_theme::load()`（Chorus 的 `theme.toml`）；
  系统之后变主题不会自动跟随，需重选或重启。
- **外观包只落控件圆角**：`AppearancePack::apply` 的既有契约；标题栏 / 背板 / SSD 归 de-ap2，
  本卡不动外壳 chrome。
- **搜索结果查询不进 `PageId`**：`PageId::Search` 无载荷，查询在 `PageShared.search_query`。
  从结果页返回栈回到更早的 Search 页时，会看到最近一次查询而不是当时的查询。当前导航路径
  （搜索 → 控件 → 返回）不受影响。

### 7.4 没验证 / 只能由你判断

- **没在真实 Wayland 会话里手动跑**。验证是 `TestHarness` + 离屏 CPU 光栅；真实合成器下的
  悬停 / 按下 / 焦点、建议弹层的轻触关闭、放大镜展开后搜索框的焦点，都还没实机点过。
- **没有读 PNG**。按工人守则 §12/§14，本卡只做像素断言（尺寸、非背景像素带、亮暗差、页面差），
  没有用眼睛看 16 张图。卡片间距、徽标位置、设置页疏密这些审美判断，只能由你拍板。
- **两行说明的卡**没有单独拍图；标题中线 -19.4 是公式推算（§四）。
- **中日英 i18n**：只补了 zh-CN 源；en / ja / zh-TW 仍空，按 dg-1 的 Fluent 回落显示中文。

## 八、范围外发现

1. **`src/demo.rs` 仍有 7 处 `Rect::new`**（旧静态演示，`main.rs` 与 `examples/hc_pages.rs` 仍引用）。
   本卡新增的 `cards.rs` / `search.rs` / `pages/home.rs` / `pages/settings.rs` / 改动的
   `page.rs` / `shell.rs` / `frame.rs` / `catalog.rs` 均 0 处。任务书「Gallery 内 0 处」若按全
   `src/` grep，会被这 7 处挡住；是否退役 `demo.rs` 超出 dg-4 范围，未动。
2. **`MetroAutoSuggestBox` 的公开 API 缺口**（§7.2-1）：建议列表无法从宿主刷新、过滤大小写敏感。
   这会影响所有想用它的应用，不止 Gallery。
3. **`MetroGridView` 没有「卡片外观」入口**：项壳只有 hover / pressed / 选中 tint，
   应用要卡底色 / 描边得自己在模板里画，但模板子节点会盖住项壳 tint。本卡选择透明卡 +
   仅图标 / 文字；若设计要卡底色，需要控件提供「底色画在 tint 之下」的槽。
4. **`NavigationView` 菜单区仍不滚动**（dg-1 已记）：13 分类 + footer 在 630 高刚好占满，
   再加「全部控件」侧栏项会挤掉设置；所以本卡把「全部控件」入口放在首页，不占侧栏。

## 九、四态与下一步

- ✅ 已落地：五项页面能力、20 条新测试、三条验收 exit 0、16 张离屏图、T86 登记。
- ⚠️ 部分：真实 Wayland 交互、两行卡视觉、设置持久化、HyperlinkButton、外观包 chrome。
- ❌ 未做：见 §7.3。
- 🚫 不动：控件库（`kanesumi-controls` 一行未改）、`demo.rs` 旧演示、`main` 分支。

**需要你拍板**：① 卡片 320×96 / 步进 332×108 是否接受（T86 是否转正）；② 首页
「全部分类」在 960×630 首屏只露一行，是否要压缩最近区或改布局；③ 是否优先开
AutoSuggestBox 刷新接口 / GridView 页内虚拟化两张 de 卡。

下一步：审阅 `shell.rs` 的搜索状态机（`update_search_popup` / `on_input` / `tick` 三处清理）
与 `page.rs` 的 `PageShared` 生命周期；批准后由调度者推送，本卡不推。


