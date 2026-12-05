# dg-1 · Gallery 骨架迁到 TreeApp（交付）

上位：`docs/elegance/tasks/dg-1-gallery-tree-skeleton.md`；`GALLERY_GAP_2026-12-04.md` §〇、§三 D1/D4/D7。
分支 `oc/dg-1`。默认路径不变：`KANESUMI_GALLERY_V2=1` 才走新外壳。

## 一、目录表规模

- **13 个分类**：基本输入、集合、日期和时间、对话框和浮出控件、布局、菜单和工具栏、动效、导航、滚动、
  状态和信息、样式、文本、Kanesumi。
- **56 个目录项**：`rg "impl.*Widget for Metro" kanesumi-controls/src` 里的公开控件，去掉内部辅助件
  （`MetroDialogButton` / `MetroRowButton` / `MetroSelectorFlyout` / `MetroTableRow` / `MetroTableHeader`）；
  另含 Typography / Color / Acrylic 三个样式页。
- 清单与 i18n 键在 `kanesumi-gallery/src/catalog.rs`；`page` 字段本书全部 `None`（占位页）。

## 二、新外壳

- `src/shell.rs`：`GalleryV2: TreeApp`。1×1 `Grid` 里叠「320 宽 `SurfaceVariant` 纯色 + `MetroNavigationView`
  （Left 模式）」，内容区是 `MetroFrame`；侧栏项 = 13 个分类，footer = 设置。
- `src/frame.rs`：`PageId { Home, Category, Control, Settings }` 与 `GalleryPages: PageFactory<PageId>`；
  返回栈 / 转场 / 滚动恢复全部交给 dm-1 的 `MetroFrame`。
- `src/env.rs`：`THEME` / `PAGE` / `WINDOW` 已接；其余五个钩子启动时 `warn`。
- `src/catalog.rs`：分类 / 控件 / 状态徽标 / i18n 键 / 建页回调。
- 文案：新 i18n 域 `gallery`，源语言 zh-CN（`kanesumi-gallery/i18n/zh-CN/gallery.ftl`），
  en / ja / zh-TW 留空（Fluent 回落到 zh-CN）。

## 三、侧栏底色：不是亚克力

旧 Gallery 的侧栏底色来自 `gallery_acrylic.rs`：把三块主题色拼成底纹再模糊 + 加噪，是**假亚克力**，
拿不到窗口背后的壁纸，所以会出现用户看到的「颜色差分 / 不均匀色带」。仓内裁定
`docs/LIBRARIAN_REBUILD.md` §80–82 已明确：**侧栏用 `SurfaceVariant` 纯色，亚克力只留给 Launcher 等全屏层**。

V2 侧栏因此改为 320 宽 `SurfaceVariant` 纯色垫层（`shell.rs` `PANE_BACKGROUND`），内容页
`Background` 盖住右半边；旧默认路径按任务书不动，dg-3 翻缺省后用户即不再看到假亚克力。

## 四、环境钩子四态

| 钩子 | 状态 | 说明 |
|---|---|---|
| `KANESUMI_GALLERY_THEME` | ✅ 已接 | `light` = 亮色，其余暗色 |
| `KANESUMI_GALLERY_PAGE` | ✅ 已接 | 兼容旧 9 值（映射见 §五）+ 新 id |
| `KANESUMI_GALLERY_WINDOW` | ✅ 已接 | `window_state_request()`：maximized / fullscreen |
| `KANESUMI_GALLERY_DRIVE` | ❌ 未接 | 启动 `warn`，dg-3 实现 |
| `KANESUMI_GALLERY_DRIVE_SECS` | ❌ 未接 | 同上 |
| `KANESUMI_GALLERY_EDITOR_FOCUS` | ❌ 未接 | 同上 |
| `KANESUMI_GALLERY_COPY_AT_START` | ❌ 未接 | 同上 |
| `KANESUMI_GALLERY_SCROLL_SNAPSHOT` | ❌ 未接 | 同上 |

## 五、旧 `PAGE` 值映射

| 旧值 | 新 PageId |
|---|---|
| `catalog` | `Home` |
| `design` / `tokens` | `Control("typography")` |
| `animation` | `Category(Motion)` |
| `controls` | `Category(BasicInput)` |
| `input` | `Category(Text)` |
| `structure` | `Category(Layout)` |
| `tiles` | `Control("tile")` |
| `window` | `Control("title-bar")` |
| `editor` | `Control("text-editor")` |

新 id（`home` / `settings` / 分类 slug / 控件 id）直接命中；未知值落首页。映射与全目录往返有单测。

## 六、缺图清单（语义最接近的现有 `Symbol`）

本机主题有图的分类图标全部出图；以下是与 WinUI 语义不完全对应的替代，待图标集补齐后换：

| 分类 | 现用 | 说明 |
|---|---|---|
| 滚动 | `Sync` | 无滚动图标 |
| 状态和信息 | `Important` | 无 Info 图标 |
| 基本输入 | `Keyboard` | 输入类通用替代 |
| Kanesumi | `Library` | 品牌类替代 |
| 菜单和工具栏 | `Bullets` | 无 Menu 图标 |
| 动效 | `Play` | 无 Motion 图标 |

## 七、测试

```
cargo test -p kanesumi-gallery -- --test-threads=1              ok（66 tests）
cargo test --workspace -- --test-threads=1                      ok
cargo clippy --workspace --all-targets                          0 error
cargo run -p kanesumi-element --example api_surface             API_SURFACE.txt 无变化
```

新增单测：目录 id 唯一 / 每类至少一项 / 分类图标互不共用 / 标题与说明键在 zh-CN 源里存在；
`PAGE` 旧值与新 id 映射、全目录 slug 往返；每个 `PageId` 都能由工厂建出 `MetroScrollView` 页；
导航项 label 走单行 `label`（见 §九）。

## 八、截图与逻辑像素自查

命令（任务书原样，960×630，亮 / 暗 × 1× / 2×）：

```
KANESUMI_GALLERY_V2=1 KANESUMI_SNAPSHOT_DIR=~/.local/state/kanesumi/dg-1 \
KANESUMI_SNAPSHOT_SCALES=1,2 KANESUMI_SNAPSHOT_THEMES=light,dark \
KANESUMI_SNAPSHOT_SIZE=960x630 KANESUMI_SNAPSHOT_PAGES=home,button,toggle-switch \
cargo run -p kanesumi-gallery --example offscreen_pages
```

产物：`~/.local/state/kanesumi/dg-1/{home,button,toggle-switch}-{light,dark}-{1x,2x}.png`，已逐张看图。

| 检查 | 结果 |
|---|---|
| 侧栏行高 | 40（选中行底 y=40..80，行距 40） |
| 图标 / 文字竖向居中 | 行 40..80 内文字墨迹 y=53..65，中线 59 ≈ 行中线 60 |
| 内容区左缘 | 320 + Header Margin 56 = 376；标题 / 正文左缘 = 376 + 24 padding = 400，二者一致 |
| `Rect::new` 手算几何 | `shell.rs` 0 / `frame.rs` 0 / `catalog.rs` 0 |

旧默认路径回归：`catalog-dark-1x.png` / `catalog-light-1x.png` 与改动前**逐像素相同**。

## 九、偏离与发现

1. **导航项 label 曾顶对齐（de-a2 遗漏）**：`MetroNavigationView` 的 5 处单行文字用 `scene.text`
   （`wrap=true` 时 `TextVAlign::Center` 被忽略），文字落在行顶。本卡改为单行 `scene.label`，
   并加回归 `item_labels_are_single_line_labels`。这是 `kanesumi-controls` 改动，超出 dg-1 的
   「不改控件」禁令；单独一个提交，便于复审 / 摘除。旧 Gallery 外壳不用 `MetroNavigationView`，
   故旧默认截图仍逐像素不变。
2. **同类问题还有 12 个控件**（`breadcrumb_bar` / `calendar_view/flyout` / `check_box` / `color_picker` /
   `expander` / `metro_tile` / `pager_control` / `person_picture` / `swipe_control` / `switch` /
   `teaching_tip` / `tile_grid`）仍用 `scene.text + TextVAlign::Center`。本卡按禁令**未改**，
   建议另开一张 de-a2b 全量审计。
3. **页根是 `MetroScrollView`**（而不是 Frame 外面再套一个滚动器）：`MetroFrame` 的滚动恢复只看
   「页根或其第一个子节点」，页根即滚动器才能恢复返回位置。行为等价、契约更稳。
4. **首页不占侧栏项**：首页是启动页，从分类返回靠返回键。13 个分类 + 设置 + 返回键行在 630 高时
   已占满；`MetroNavigationView` 的菜单区**尚不滚动**，这是控件的缺口，记在此处，不在 Gallery 里绕。
   返回键只在有栈时显示（`shell.rs` 同步 `back_visible`）。
5. 分类 id 与控件 id 冲突：控件 `MetroText` 的 id 从 `text` 改为 `text-block`（分类 slug `text` 已占用）。
6. 语言：en / ja / zh-TW 资源为空，按任务书「未做」。
