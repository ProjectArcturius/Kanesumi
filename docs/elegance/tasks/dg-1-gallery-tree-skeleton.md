# dg-1 · Gallery 骨架迁到 TreeApp（目录表 + NavigationView 壳 + 按需建页）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §〇、§三 D1/D4/D7。分支 `oc/dg-1`。
前置：用户已处理 gallery-win10 工作树（§六-1），本书基于处理后的 main；**dm-1 已合入**。

> **2026-12-04 修订**：页宿主改用 dm-1 的 `MetroFrame`（框架级，带返回栈与导航转场）。下文第 4 条的
> `src/frame.rs` 只写 `PageFactory<PageId>` 实现（PageId → 页子树的映射），**不再自管返回栈、滚动恢复与转场**；
> 第 4 条里的单测由 dm-1 覆盖，本书改测「Gallery 的每个 PageId 都能由工厂建出页」。

## 目标

新 Gallery 外壳整页由元素树写：`TreeApp` + `MetroNavigationView`（左侧）+ 内容区 Frame。
控件清单是**一张表**，侧栏、首页卡片、搜索、离屏快照都从这张表生成。本书只搭骨架：
每页先是占位页（标题 + 一句说明 + 「示例待补」），真实示例归 dg-2 / dg-3。

新外壳**缺省关闭**：`KANESUMI_GALLERY_V2=1` 才走新路径，旧 `App` 照旧是默认。dg-3 再翻缺省。

## 要做的事（全在 `kanesumi-gallery/`）

1. `src/catalog.rs`：
   - `enum Category`，顺序与名称照 WinUI 2 Gallery：基本输入、集合、日期和时间、对话框和浮出控件、布局、
     菜单和工具栏、动效、导航、滚动、状态和信息、样式、文本；另加「Kanesumi」（磁贴、窗口、状态栏等专有件）。
     每类一个 `Symbol`（取不到合适的写进报告的「缺图清单」，先用语义最接近的现有 `Symbol`，不得两类共用同一个）。
   - `struct ControlInfo { id: &'static str, category: Category, symbol: Symbol, title_key, summary_key, status: Status, page: Option<fn(&mut PageBuilder)> }`，
     `Status = None | New | Updated | Preview`。
   - `pub static CONTROLS: &[ControlInfo]`：列入元素树里所有 `impl Widget for Metro*` 的公开控件
     （用 `rg -n "impl.*Widget for Metro" kanesumi-controls/src` 取清单，内部辅助件不列），外加
     Typography、Color、Acrylic 三个样式页。`page` 本书全部填 `None`。
   - 单测：id 唯一、每类至少一项、`title_key` 在 i18n 源里都有。
2. 文案：新建 i18n 域 `gallery`（参 `kanesumi-i18n` 的 `domain!`），本书只写 zh-CN 源；分类名、控件标题、
   一句话说明、外壳文案全部走它，不写死。en 留空，报告写「未做」。
3. `src/shell.rs`：`GalleryV2: TreeApp`。
   - 侧栏：`MetroNavigationView`，`Left` 模式，项按 `Category` 分组：**本书**用平铺（每类一个顶层项，点它进
     该类的「分类页」= 该类控件的列表），de-a3b 合入后另开小卡切成两级。底部「设置」项（占位页）。
   - pane 顶部**不**再画品牌字（标题栏已有应用名）。
   - 内容区：`Frame`（见 4），外面套 `MetroScrollView` 让长页可滚。
4. `src/frame.rs`：按需建页。
   - `navigate(&mut self, tree, PageId)`：`Tree::clear_children(host)` 后按目录表建新页子树（tree.rs L1064 `insert`、
     L1190 `clear_children`）；**不预建全部页**。
   - 返回栈 `Vec<(PageId, f32 /*滚动位置*/)>`；`go_back` 恢复滚动位置。de-a3b 合入前返回只走 Alt+← 与鼠标后退键。
   - 单测：连续导航 10 页后树里只剩 1 个页子树（数节点）；返回恢复上一页 id 与滚动位置。
5. 环境钩子契约（**必须保留语义**，D1）：`KANESUMI_GALLERY_{THEME,DRIVE,DRIVE_SECS,PAGE,WINDOW,EDITOR_FOCUS,COPY_AT_START,SCROLL_SNAPSHOT}`。
   - 本书在新外壳里实现 `THEME`、`PAGE`、`WINDOW`；`PAGE` 接受旧值（`rg -n "KANESUMI_GALLERY_PAGE" kanesumi-gallery scripts` 取全部旧值）
     并映射到新 PageId，映射表写进 `src/env.rs` 并单测。
   - 其余五个在新外壳里**未实现**：启动时若设了它们且走 V2，打一行 `warn` 并说明「dg-3 实现」。
6. 离屏：`examples/offscreen_pages.rs` 在 `KANESUMI_GALLERY_V2=1` 时按目录表的 id 出图（不再是写死的 9 页），
   `KANESUMI_SNAPSHOT_PAGES` 接受新 id。

## 测试与验收（原样执行，exit 0）

```bash
export CARGO_TARGET_DIR=~/kt/targets/dg-1 CARGO_INCREMENTAL=0
cargo test -p kanesumi-gallery -- --test-threads=1
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
KANESUMI_GALLERY_V2=1 KANESUMI_SNAPSHOT_DIR=~/.local/state/kanesumi/dg-1 KANESUMI_SNAPSHOT_SCALES=1,2 \
  KANESUMI_SNAPSHOT_THEMES=light,dark KANESUMI_SNAPSHOT_SIZE=960x630 \
  KANESUMI_SNAPSHOT_PAGES=home,button,toggle-switch \
  cargo run -p kanesumi-gallery --example offscreen_pages
```

视觉自查（写进报告，用逻辑像素）：侧栏项行高 40、图标与文字竖向居中、内容区左缘与标题左缘一致、
`src/shell.rs` 与 `src/frame.rs` 里 `Rect::new` 出现 0 次（`rg -c "Rect::new" kanesumi-gallery/src/{shell,frame,catalog}.rs`）。

## 禁止

- 不删、不改旧 `app.rs` 的页面与测试（dg-3 的事）；旧默认路径的行为与截图必须不变。
- 不在 Gallery 里手算几何；缺什么布局能力写进报告，不在 Gallery 里绕。
- 不改 `kanesumi-controls` / `kanesumi-element`；发现控件问题记进报告。
- 不新增依赖（`kanesumi-i18n` 是本仓 crate，可加为 gallery 依赖）；不推送；只在 `oc/dg-1` 提交。

## 交件

`docs/elegance/reports/dg-1.md`：目录表规模（类数 / 项数）、缺图清单、钩子实现情况四态、
`PAGE` 旧值映射表、测试汇总行、截图路径与逻辑像素自查表。
