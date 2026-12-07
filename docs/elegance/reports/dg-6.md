# dg-6 · Gallery 外壳改照 XCG 1.1.1.0（交付）

上位：Ether `docs/DECISIONS_2026-12-06.md` §4；源核对见 `docs/research/xcg_1.1.1.0/README.md`
（`microsoft/WinUI-Gallery dcab2d0`，`Package.appxmanifest` 标注 `Version="1.1.1.0"`）。
分支 `oc/dg-6`（基线 `17c819d`，pf-5 合入后）。

**结论：目录 / 侧栏 / 首页三块完成**（Media 分类 + Image 页 + 侧栏顶部两项 + 250 px 横幅 +
New/Updated/Preview 三段），NineGrid 作为框架能力落进 `kanesumi-element`。控件页版式未动。
验收 6 条里 5 条绿；第 5 条 `! rg -q 'Rect::new' kanesumi-gallery/src` **在基线上就是红的**
（HEAD 19 处，本卡新增 0，见 §七-1），未替上游清债。Sound 按 §五留待裁定，本卡不做。

## 一、目录：13 个分类（不含 Kanesumi）+ 2 个外壳页

`catalog.rs` 的 `Category::ALL` 现为 14 项 = XCG 的 13 个分类 + 末尾 Kanesumi 自留分类。
Media 插在 `Layout` 与 `MenusToolbars` 之间；`person-picture` 从 BasicInput 迁入 Media
（1.1.1.0 `ControlInfoData.json` 如此）；新增 `image` 目录项，标 New（首次进 Gallery）。

| XCG 分类 | 本仓分类 | 本仓项数 | 基线 in 页数 | 备注 |
|---|---|---:|---:|---|
| Basic Input | `basic-input` | 11 | 14 | 头像迁出 |
| Collections | `collections` | 7 | 7 | |
| Date and Time | `date-time` | 2 | 4 | |
| Dialogs and Flyouts | `dialogs-flyouts` | 3 | 3 | |
| Layout | `layout` | 3 | 8 | |
| **Media（本卡新增）** | `media` | **2** | 3 | Image、PersonPicture；Sound 待裁（§五） |
| Menus and Toolbars | `menus-toolbars` | 5 | 10 | |
| Motion | `motion` | 3 | 6 | |
| Navigation | `navigation` | 6 | 4 | 本仓多出 TabView / BreadcrumbBar / Pager 等 |
| Scrolling | `scrolling` | 2 | 2 | |
| Status and Info | `status-info` | 4 | 6 | |
| Styles | `styles` | 3 | 4 | |
| Text | `text` | 8 | 7 | 本仓多出 TextBlock / SelectableText |
| （自留） | `kanesumi` | 6 | — | 不计 0.2.0 分母 |

分类名与分组按 1.1.1.0；「基线 in 页数」取 `docs/elegance/winui2_gallery.tsv`
（0.2.0 验收基准，目录源是 1.2.26），两边版本不同，数量只作覆盖度参考。
合计 65 项，其中非 Kanesumi 59 项。分类仍是 13 个（Media 已计入，Kanesumi 不计）；
与基线的逐项差额归各页覆盖卡，本卡只补 Media 的 Image。

### 1.1 Media 的两项

| unique_id | 本仓 slug | 状态 | 页 |
|---|---|---|---|
| Image | `image` | New | 新增 `pages/image.rs`，4 个 `ControlExample`（见 §四） |
| PersonPicture | `person-picture` | None | 既有 `pages/person_picture.rs`，仅改分类归属 |

`Sound`（基线 3 例、scope=in）未建项也未建页：演示 `ElementSoundPlayer` 需要音频栈，
新增依赖要用户授权（任务书 §五）。本卡没有把它从基准表删掉 —— 那是用户裁定「移出 0.2.0」
之后才做的事。

## 二、侧栏

`shell.rs::build` 的 items 顺序照 1.1.1.0 `NavigationRootPage.xaml.cs::AddNavigationMenuItems`：

1. 0 = What's New（`gallery-nav-whats-new`，Symbol::Home）→ `PageId::Home`；
2. 1 = All controls（复用 `gallery-all-controls`，Symbol::AllApps）→ `PageId::AllControls`；
3. 2 = `NavigationViewItem::separator()`（控件既有能力，行高 21，不可选、不可聚焦）；
4. 3 起 = 13 个分类（保持字母序），分类项仍是「分类页」，没有可展开子项。

选中态：`selection_for` 把 Home 映射到 `Some(vec![0])`（What's New 与首页同页同选中）、
AllControls 到 `Some(vec![1])`、分类 / 控件页到 `3 + 分类下标`；Settings 仍在 footer。
`page_for_item` 用 `checked_sub(3)` 反解，分隔线不可点故不会被调用。返回键语义未动
（`back_visible = can_go_back()`；测试断言从首页直达分类页时 `back_visible == false`）。

## 三、首页

`pages/home.rs` 重写为「横幅 → 页头 → 三段」，对齐 1.1.1.0 `NewControlsPage.xaml` 的结构：

- **横幅**：定高 `BANNER_H = 250`，跨满内容宽（页边距内侧），底色 `SurfaceVariant`、
  1 px `Divider` 描边、内边距 16；内容是元素树拼贴 —— 4 张控件示例卡（按钮 / 开关 /
  列表视图 / 日历视图，高度 132/112/152/124、竖向 Start/Center/End 错落）+ 1 格 3×3
  分类符号（9 个分类）+ 卡底 `Background`。**不用位图资产**（仓库没有授权过首页照片；
  原版照片另开资产卡，任务书 §六-1）。卡底取 `Background` 而非 `Surface`：浅色下
  `Surface(#F2F2F2)` 与横幅 `SurfaceVariant(#F0F0F0)` 只差 2 级，卡会糊进横幅。
- **横幅下 24 px**：`BANNER_GAP = 24`（测试按 banner.bottom + 24 == title.y 钉住）。
- **页头**：标题 24 pt（`HOME_HEADER_SIZE = 24`，行高 32、Light，对 XCG `HeaderTextBlockStyle`）；
  摘要沿用 `summary`（body 15 / OnSurfaceVariant）；下面一行是版本号（caption）+
  `All controls` 链接（既有 `MetroFormLink`，target = `all-controls`）。**只有首页**改成 24 pt，
  分类页 / 控件页仍用 `subheader` 34（本卡禁改控件页版式）。
- **三段**：New → Updated → Preview，各「段标题（沿用状态徽标文案：新增 / 更新 / 预览）+
  320×96 卡网格」。`catalog::sections()` 负责分组并**跳过空段**；三段都空时只剩页头。
  当前目录：New 9 项、Updated 1 项（窗口）、Preview 1 项（状态栏）。
- 首页原「全部分类」网格移除：1.1.1.0 首页没有分类网格，侧栏已能到全部分类
  （`PageShared.home_categories` 随之删除，`home_sections: [Option<WidgetId>; 3]` 代之）。

## 四、Image 页与 NineGrid

### 4.1 页面（`pages/image.rs`，4 个 ControlExample）

| # | 小标题 | 内容 | 选项 |
|---|---|---|---|
| 1 | 本地文件 | `Image::svg(assets/images/landscape.svg)`，320×180 + 说明 | — |
| 2 | 按渲染尺寸解码 | 同一文件 96×54 与 288×162 两档：SVG 按渲染像素解码，2× 表面不糊 | — |
| 3 | 拉伸方式 | 320×180 展示框 + 一张图 | 单选四值 None / Uniform / UniformToFill / Fill，即时改 `Image::stretch` 并输出当前值 |
| 4 | 九宫格 | `Image::svg(nine-grid-frame.svg)` 288×144，`Stretch::Fill` + `NineGrid::new(12,12,12,12)` | — |

图是仓内自绘 SVG（`assets/images/landscape.svg` 480×270、`nine-grid-frame.svg` 96×96），
不是未授权照片；两文件均为本卡新写，无第三方素材。

### 4.2 框架能力（`kanesumi-element::widgets::image`）

- 新增 `NineGrid { left_width, top_height, right_width, bottom_height }`（XAML `Thickness` 四值），
  `NineGrid::new / all / is_zero / clamped`；`Image` 新增 `nine_grid: Option<NineGrid>` 字段与
  `Image::nine_grid(grid)` 链式入口。`pub use image::{..., NineGrid, ...}`。
- 语义：四边厚度把**源图**切成 3×3、也把 `Stretch` 求出的拟合矩形切成 3×3；四角 1 源像素 :
  1 逻辑像素（不拉伸），四边单向拉伸，中心两向拉伸；任一轴两侧厚度之和超过源图或目标时
  按比例夹到该轴尺寸，退化的中间块跳过。没有新增 `SceneCommand` —— 九块各自
  `PushClip(目标块)` 后把整图按块缩放平移画一次，共 9 条 Image 命令（零厚度仍 1 条）。
- 4 条单测：切块几何（角 1:1、中心放大）、夹紧与零块跳过、零厚度退化为整图、绘制命令数 /
  中心矩形（360×360 @ (-90,-90)）。`CONTROL_SPEC.md` 新增 §59 记录 API、语义与边界。
- 九宫格示例用 `Stretch::Fill`：方形源图（96×96）放进 2:1 展示框时，缺省 `Uniform` 会先
  等比缩成 144×144 居中（XAML 同口径），看不出「边与中心拉伸」；SPEC §59.3 已写明这条。

## 五、验收记录（逐条实际执行）

| # | 命令 | 结果 |
|---|---|---|
| 1 | `cargo test -p kanesumi-gallery` | **绿**（exit 0）：lib 120 通过；behavior_controls 18、behavior_input 17、nav_hierarchy_snapshot 1；doctest 0 |
| 2 | `cargo test -p kanesumi-element` | **绿**（exit 0）：lib 177 通过；其余 test 目标 0 失败（1 ignored 为既有） |
| 3 | `cargo test -p kanesumi-element --test api_surface` | **绿**（exit 0，1 通过） |
| 4 | `cargo clippy --workspace --all-targets` | **163** 条 `^warning:`（基线 163，逐条比对后无新增；本卡改动过程中曾把 `Status` 用作 import，已收回） |
| 5 | `! rg -q 'Rect::new' kanesumi-gallery/src` | **红**（exit 1）：HEAD 即 19 处（`demo.rs` 7、`drive.rs` 1、`shell.rs` 11），本卡新增 **0**。见 §七-1 |
| 6 | 任务书的 `KANESUMI_SNAPSHOT_DIR=…/dg-6 … cargo run … offscreen_pages` | **绿**（exit 0）：6 张 1920×1260（960×630 @2×，亮/暗 × home/image/person-picture） |

补充（不属于验收命令，用于本轮自检）：`rg -c 'Rect::new' kanesumi-gallery/src` 在 HEAD 与
工作树均为 19；新增的 `pages/image.rs`、`home.rs`、`catalog.rs` 里 0 处。

新增测试共计 12 条：

- `kanesumi-element`：`widgets::image` 4 条（`nine_grid_cells_map_corners_one_to_one_and_stretch_center`、
  `nine_grid_clamps_oversized_borders`、`nine_grid_zero_draws_single_image`、
  `nine_grid_paints_nine_clipped_cells`）。
- `kanesumi-gallery`：`pages::image` 3 条（四例五图 + 精确尺寸、九宫格参数、Stretch 四值切换）；
  `pages::home` 2 条（三段按状态、横幅 250 + 24 + 页头 24 pt）；`catalog` 1 条（空段不出、段序）；
  `shell` 2 条（侧栏顺序与选中、分类偏移与返回键）。

## 六、偏差与理由

1. **Sound 未做**：任务书 §五把处置留给你裁定。本卡只在 Media 里建了 Image / PersonPicture；
   基准表 `docs/elegance/winui2_gallery.tsv` 的 Sound 行未动。
2. **Image 页用仓内 SVG 而不是 XCG 的照片**：仓库没有授权过的照片资产，本卡也不新增资产来源。
   基本图 / 解码 / 拉伸 / 九宫格四例的 API 与交互仍逐条对应 1.1.1.0 的 `ImagePage.xaml`。
3. **首页横幅是元素树拼贴，不是 Win10 位图**（§六-1 的 A 案）。若你选 B 案（位图），
   只需换 `home::banner`，页头与三段不动。
4. **NineGrid 的口径尚未与 WinUI 源码逐行核对**：本机无网（`raw.githubusercontent.com`
   连不上），按 XAML `Thickness` 的公开语义实现「源图切点 / 目标边框同值、固有尺寸下 1:1」，
   已在 `CONTROL_SPEC.md` §59.3 标注「待核」。若后续核对是别的空间口径，只改
   `NineGrid::clamped` 与 `nine_grid_cells` 的换算，页面 API 不变。
5. **首页页头 24 pt，分类页 / 控件页仍是 34**：任务书只点了首页页头；改分类页字号会动
   `PageBuilder::title` 的所有消费者，属于本卡禁止的「控件页版式」范围。
6. **`api_surface` 快照重生成**：HEAD 的快照在上游已过期（pf-5 合入后没重生成，
   `GpuSampleQueue` / `maybe_spike_with_gpu` / `push_samples` / `take` / `len` 与
   `spike_line` 的新签名都不在快照里），闸门在基线上就是红的。本次重生成后：**NineGrid 相关
   新增 12 行**（`Image.nine_grid` 1、`NineGrid` 四字段 4、方法 5、类型 1、导出 1），
   另有 pf-5 的 6 条既有新增 / 换行（`len` / `maybe_spike_with_gpu` / `push_samples` / `take` /
   `GpuSampleQueue` / `spike_line` 的新签名）；合计 +18 / −2，没有删除真实接口。
7. **`Rect::new` 闸门基线红**（见 §七-1）：不在本卡范围，未顺手改。
8. **分类数**：XCG 是 13 个分类，本仓是 13 + Kanesumi；`Category::ALL.len() == 14`。
   侧栏项数 = 14 分类 + What's New + All controls + 分隔线 = 17。

## 七、范围外发现

1. **`Rect::new` 在 HEAD 就有 19 处**：`kanesumi-gallery/src/demo.rs` 7、`drive.rs` 1、
   `shell.rs` 11（`opaque_region` 与其 4 条单测）。任务书 §四第 5 条闸门因此**在基线上不可能绿**。
   建议另立一张清理卡（或把闸门收窄到元素树页面目录 `pages/`），本卡不越界改。
2. **`assets/kanesumi-assets` 子模块在本 worktree 未初始化**（`git submodule status` 前缀 `-`），
   `cargo clippy --all-targets` 会因 `kanesumi-anim/tests/tokens_match_assets.rs` 读不到
   `generated/rust/tokens_generated.rs` 而编译失败。本机 `rv-1` worktree 有同一 commit
   `b05370d` 的检出，我从它本地克隆到本 worktree（未联网、未改指针、未提交子模块内容），
   之后 clippy 才可执行。别的 worktree 若也遇到，照此处理即可。
3. `cargo fmt --all` 在本仓会重排大量与本卡无关的文件（基线不是 rustfmt-clean）；本轮已把
   274 个无关文件的格式化改动全部还原，只保留本卡文件的改动。以后别在整仓跑 fmt。

## 八、截图清单（`~/.local/state/kanesumi/dg-6/`）

根目录是任务书第 6 条命令的产物（960×630 @2×，亮/暗 × 3 页，共 6 张，1920×1260）：

| 文件 | 应看什么 |
|---|---|
| `home-light-2x.png` / `home-dark-2x.png` | 首页顶部：250 px 横幅（4 张错落示例卡 + 3×3 分类符号格）、横幅下 24 px、24 pt 标题 / 摘要 / All controls 链接、New 段开头；侧栏为 48 px 图标栏（960 宽 = Compact 档） |
| `image-light-2x.png` / `image-dark-2x.png` | Image 页顶部：示例 1「本地文件」与示例 2「按渲染尺寸解码」的 96 / 288 两档 |
| `person-picture-light-2x.png` / `person-picture-dark-2x.png` | 头像页（迁入 Media 后页面未破）；侧栏选中项此时是 Media |

补充截图（同样在 `dg-6/` 下，尺寸不同，文件名已分目录）：

| 路径 | 内容 |
|---|---|
| `1x-960x630/{home,image,person-picture,media}-{light,dark}-1x.png` | 1× 版本的首页 / Image / 头像 / **Media 分类页**（Media 页两张卡：图片、头像；侧栏选中 Media） |
| `tall-960x1700/home-{light,dark}-1x.png` | **首页三段全貌**：New（9 卡，2 列 5 行）、Updated（窗口 1 卡）、Preview（状态栏 1 卡），段标题与卡片网格 |
| `tall-960x1700/image-{light,dark}-1x.png` | **Image 页四例全貌**：本地文件 / 解码两档 / Stretch 四值选项 / 九宫格（288×144，四角红块不拉伸、中心点阵被横向拉伸） |
| `wide-1200x760/home-{light,dark}-1x.png` | **侧栏展开态**（1200 ≥ 1008 → Expanded，pane 320）：What's New / All controls / 分隔线 / 13 个分类 / footer 设置 |

像素自检（不是人眼）：所有 PNG 非空白（唯一色 ≥ 297、亮度标准差 ≥ 14）；首页横幅高度 250、
下缘到标题 24；Image 页四例的插画调色板（天空 / 太阳 / 九宫格边框）都在；九宫格渲染框
288×144 且四角标记保持 ~8 px；1200 宽时侧栏宽 320；亮暗两套像素级不同。
**字体基线、卡片观感、横幅拼贴是否好看，只能由你亲自看图判断** —— 我没有读图。

## 九、未完成 / 不确定

1. **Sound 页**：按 §五等你的裁定；本卡没建项、没删基准表行。
2. **首页横幅走 A 案（元素树）还是 B 案（位图）**：本卡 A 案；B 案需要资产来源与授权（§六-1）。
3. **NineGrid 与 WinUI 实现的口径**：无网，未逐行核对；语义已写进 SPEC §59.3，标注待核。
4. **分类页 / 控件页页头仍是 34 pt**：XCG 是 24 pt，但本卡禁改控件页版式；若要统一，
   另开卡改 `PageBuilder::title` 的消费者。
5. **只在离屏 CPU 渲染里看过**：没在真实合成器里跑（KWin / sway 的背板、焦点、悬停态未截）；
   窗口 960 / 1200 两档，540 窄档未截。
6. **侧栏折叠/展开的过渡**：只截了静态两端（48 / 320），没截动画中间帧。

## 十、下一步

1. 你看图后拍板：横幅 A/B、Sound 去留（移出 0.2.0 还是另立音频卡）。
2. 授权后另立一张 `Rect::new` 清理卡（或把闸门收窄到 `kanesumi-gallery/src/pages/`），
   让 §四第 5 条在基线上可绿。
3. Windows 可用时按 `docs/research/xcg_1.1.1.0/README.md` §五补截图核对（横幅观感、侧栏
   亚克力、卡片描边），并顺手核对 NineGrid 的 Thickness 口径。
