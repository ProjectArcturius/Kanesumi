# de-a4 · Symbol 枚举与 SymbolIcon —— 交付报告

> 上位：`docs/DEFAULT_ELEGANCE_PLAN.md` §三-4；任务书 `docs/elegance/tasks/de-a4-symbol.md`。
> 分支 `oc/de-a4`。本报告只写实测结果；没跑过的一律标「未验证」。

## 结论

✅ WinUI 2 `Symbol` 的 197 个变体已按 TSV 原样落地，`SymbolIcon` / `MetroIconButton::with_symbol` /
`MetroButton::with_symbol` 三条消费路径接通。**有候选名的 173/197；本机（当前图标主题
`We10X-special-dark`，20 pt / 1×）实际能查到的 173/197**。剩余 24 个没有语义合适的
freedesktop 名字，按任务书要求返回空切片，**没有编造图标名、没有放占位图**。

四条验收命令全部 exit 0（明细见 §四）。

## 一、改了哪些文件

| 文件 | 改动 |
|---|---|
| `kanesumi-controls/src/symbol.rs` | **新增**：`Symbol`（197 变体，宏内一张表同时生成 `ALL` / `name` / `mdl2` / `freedesktop_names`）；`SymbolIcon`（`Widget` 实现）；`icon_for`（（Symbol, 物理像素）缓存 + symbolic 优先查找 + 光栅）；`tint_for_render`（纯白 tint 适配）；`warn_missing_once`；10 条测试。 |
| `kanesumi-controls/src/lib.rs` | `pub mod symbol;` + `pub use symbol::{Symbol, SymbolIcon};`。 |
| `kanesumi-controls/src/icon_button.rs` | `MetroIconButton::with_symbol`：位图走同一查找；查不到保留 MDL2 字体 glyph 回退；染色仍走 `draw_icon` 的主题前景。 |
| `kanesumi-controls/src/button.rs` | `MetroButton` 增 `symbol: Option<Symbol>` 字段与 `with_symbol`；量测加「14 + 8」；绘制为图标 + 8 + 文字（竖向同中线）；查不到退纯文字。 |
| `kanesumi-core/src/sizes.rs` | 新增 `SYMBOL_BUTTON_ICON = 14.0` 与 `SYMBOL_TEXT_GAP = 8.0`。原因：`kanesumi-controls/tests/size_discipline.rs` 禁止控件生产段出现裸尺寸常量，尺寸定义只能落在 `kanesumi_core::sizes`；14 是 WinUI `FontIcon FontSize` 而非新图标档，注释里写明了。 |
| `kanesumi-core/src/color.rs` | 新增 `Color::TINT_NEAR_WHITE`（0.999 白）。原因：渲染端把**纯白 tint** 当作「原色」，而深色主题 `on_surface` 正是 `#FFFFFF`；不压到 0.999 就走不了 alpha 蒙版染色分支。`tests/token_discipline.rs` 又禁止控件内联颜色构造器，故值只能落在 core。 |
| `docs/API_SURFACE.txt` | 按 `docs/API_STABILITY.md` §四重新生成，**+20 行**（无删除）。 |
| `docs/elegance/reports/de-a4.md` | 本报告。 |

没有新增依赖、没有新增图标图片 / SVG，也没有改 `kanesumi-platform` 的查找逻辑。

## 二、映射覆盖率

### 2.1 数字

| 指标 | 数值 | 量法 |
|---|---|---|
| `Symbol` 总数 | 197/197 | `symbol_table_matches_winui` 与 TSV 逐行比对名字 + 码位 + 数量。 |
| 有候选 freedesktop 名的 Symbol | **173/197** | `Symbol::ALL.iter().filter(|s| !s.freedesktop_names().is_empty())`。 |
| 本机实际能查到的 Symbol | **173/197**（20 pt / 1×） | 对每个 Symbol 逐个候选调用 `IconLookup::find_ex(name, 20.0, 1.0, true)`；173 个有候选名的全部命中，24 个空切片的自然不命中。一次性探针，**未留成常驻测试**；常驻的是 `core_symbols_resolve` 的 32 个。 |
| 候选名在 Adwaita / breeze 的存在性 | 全过 | `symbol_names_exist`：递归扫两个主题，逐个候选断言 `<名>.svg` 或 `<名>-symbolic.svg` 存在。 |
| 32 个核心符号 | 32/32 | `core_symbols_resolve`：`IconLookup` 在当前主题里逐个命中。 |

本机当前主题取自 `~/.config/kdeglobals` 的 `[Icons] Theme=We10X-special-dark`，主题目录在
`~/.local/share/icons/We10X-special-dark`（存在）。`IconLookup` 的完整链（当前主题 → 继承 →
hicolor → 平铺）都算命中；报告只断言「能查到」，**未逐项区分命中来自哪一级**。

### 2.2 未映射清单（24 个，按 TSV 顺序）

`LeaveChat`、`RotateCamera`、`AttachCamera`、`Switch`、`Remote`、`Shop`、`Repair`、`ShowBcc`、
`HideBcc`、`DisconnectDrive`、`OpenWith`、`Placeholder`、`SetTile`、`StopSlideShow`、`DisableUpdates`、
`UnPin`、`LikeDislike`、`Dislike`、`Like`、`Directions`、`Target`、`CalendarReply`、`UnSyncFolder`、
`XboxOneConsole`。

理由分三类：

1. **Adwaita / breeze 里没有对应文件**：`Like` / `Dislike` / `LikeDislike`（无 thumb-up/down）、
   `Target`（无 target/crosshairs）、`Shop`（无 cart/bag）、`Repair`（无 plain wrench/tools）、
   `Switch`（无 swap/edit-swap）、`XboxOneConsole`。
2. **有相近名字但语义会撒谎**：`RotateCamera`（`camera-switch` 是前后摄像头切换，不是旋转）、
   `AttachCamera`（`camera-photo` 是拍照，不是接摄像头）、`Remote`（`video-television` 是电视）、
   `UnSyncFolder`（拿 `folder-sync` 会画成「已同步」）、`UnPin`（`view-pin` 是「已固定」）、
   `StopSlideShow`（`media-playback-stop` 是媒体停止）、`Directions`（`go-next` 是普通前进）、
   `CalendarReply`、`DisconnectDrive`、`OpenWith`、`ShowBcc` / `HideBcc`、`SetTile`、`DisableUpdates`。
3. **本来就是占位语义**：`Placeholder`、`LeaveChat`。

### 2.3 近似映射（能查到、但不是一一对应，建议复核）

| Symbol | 候选 | 说明 |
|---|---|---|
| `Upload` | `go-up` | 两个主题都没有 `folder-upload`；用向上箭头表达上传，与 `Up` 同图。 |
| `DockBottom` | `view-split-top-bottom` | 没有 bottom-dock 专用名；用上下分栏图近似。 |
| `BlockContact` | `user-busy` | 没有 user-blocked；忙状态人像是最接近的「不可达」语义。 |
| `Orientation` | `preferences-desktop-display-randr` | 显示旋转设置图，不是「旋转屏幕」动作图。 |
| `Caption` / `ClosedCaption` | `media-view-subtitles` | 两枚共用同一张字幕图（WinUI 两枚字形本来就接近）。 |
| `ShowResults` | `view-list` | 没有「结果列表」专用名。 |
| `Admin` | `preferences-system-user-sudo` → `dialog-password` | sudo 徽章优先，退密码对话框。 |
| `Street` / `Map` | `map` | Street 没有道路专用名，与 Map 同图。 |

### 2.4 32 个核心符号的实际文件路径

路径相对各自主题根；优先 `-symbolic.svg`，没有才用 `<名>.svg`。「—」= 该主题里没有这个候选名。
实际查找会继续试后面的候选（例如 `List` 在 breeze 落到第二候选 `view-list-text`）。

| Symbol | 候选名 | Adwaita | breeze |
|---|---|---|---|
| Play | media-playback-start | `symbolic/actions/media-playback-start-symbolic.svg` | `actions/16/media-playback-start-symbolic.svg` |
| Pause | media-playback-pause | `symbolic/actions/media-playback-pause-symbolic.svg` | `actions/16/media-playback-pause-symbolic.svg` |
| Previous | media-skip-backward | `symbolic/actions/media-skip-backward-symbolic.svg` | `actions/16/media-skip-backward-symbolic.svg` |
| Next | media-skip-forward | `symbolic/actions/media-skip-forward-symbolic.svg` | `actions/16/media-skip-forward-symbolic.svg` |
| Volume | audio-volume-high | `symbolic/status/audio-volume-high-symbolic.svg` | `status/16/audio-volume-high-symbolic.svg` |
| Mute | audio-volume-muted | `symbolic/status/audio-volume-muted-symbolic.svg` | `status/16/audio-volume-muted-symbolic.svg` |
| Shuffle | media-playlist-shuffle | `symbolic/status/media-playlist-shuffle-symbolic.svg` | `actions/16/media-playlist-shuffle-symbolic.svg` |
| RepeatAll | media-playlist-repeat | `symbolic/status/media-playlist-repeat-symbolic.svg` | `actions/16/media-playlist-repeat-symbolic.svg` |
| Home | go-home | `symbolic/actions/go-home-symbolic.svg` | `actions/16/go-home-symbolic.svg` |
| Find | edit-find | `symbolic/actions/edit-find-symbolic.svg` | `actions/16/edit-find-symbolic.svg` |
| Setting | preferences-system | `symbolic/categories/preferences-system-symbolic.svg` | `actions/16/preferences-system-symbolic.svg` |
| Contact | avatar-default | `symbolic/status/avatar-default-symbolic.svg` | `status/16/avatar-default-symbolic.svg` |
| Add | list-add | `symbolic/actions/list-add-symbolic.svg` | `actions/16/list-add-symbolic.svg` |
| Remove | list-remove | `symbolic/actions/list-remove-symbolic.svg` | `actions/16/list-remove-symbolic.svg` |
| Delete | edit-delete | `symbolic/actions/edit-delete-symbolic.svg` | `actions/16/edit-delete-symbolic.svg` |
| Edit | document-edit | `symbolic/actions/document-edit-symbolic.svg` | `actions/16/document-edit-symbolic.svg` |
| Save | document-save | `symbolic/actions/document-save-symbolic.svg` | `actions/16/document-save-symbolic.svg` |
| Refresh | view-refresh | `symbolic/actions/view-refresh-symbolic.svg` | `actions/16/view-refresh-symbolic.svg` |
| Back | go-previous | `symbolic/actions/go-previous-symbolic.svg` | `actions/16/go-previous-symbolic.svg` |
| Forward | go-next | `symbolic/actions/go-next-symbolic.svg` | `actions/16/go-next-symbolic.svg` |
| More | view-more-horizontal | `symbolic/actions/view-more-horizontal-symbolic.svg` | `actions/16/view-more-horizontal-symbolic.svg` |
| Favorite | starred | `symbolic/status/starred-symbolic.svg` | `status/16/starred-symbolic.svg` |
| List | view-list → view-list-text | `symbolic/actions/view-list-symbolic.svg` | `actions/16/view-list-text-symbolic.svg`（第一候选无） |
| Download | folder-download | `symbolic/places/folder-download-symbolic.svg` | `places/16/folder-download-symbolic.svg` |
| Upload | go-up | `symbolic/actions/go-up-symbolic.svg` | `actions/16/go-up-symbolic.svg` |
| Share | document-share → emblem-shared | — | `actions/16/document-share-symbolic.svg` |
| Cancel | process-stop | `symbolic/actions/process-stop-symbolic.svg` | `actions/16/process-stop-symbolic.svg` |
| Accept | dialog-ok | — | `actions/16/dialog-ok-symbolic.svg` |
| GlobalNavigationButton | open-menu | `symbolic/actions/open-menu-symbolic.svg` | `actions/16/open-menu-symbolic.svg` |
| FullScreen | view-fullscreen | `symbolic/actions/view-fullscreen-symbolic.svg` | `actions/16/view-fullscreen-symbolic.svg` |
| BackToWindow | view-restore | `symbolic/actions/view-restore-symbolic.svg` | `actions/16/view-restore-symbolic.svg` |
| Library | folder-library | — | `places/16/folder-library-symbolic.svg` |

## 三、实现要点

### 3.1 `Symbol`

- 197 个变体由宏内一张表生成，表的行顺序 = TSV 行顺序；`ALL` 与 `freedesktop_names` 都从同一张表
  生成，不存在「枚举加了、映射忘加」的第二处真源。
- `#[non_exhaustive]` + `Debug, Clone, Copy, PartialEq, Eq, Hash`（`Hash` 供缓存键）。
- `mdl2()` 只作对照与测试，不参与绘制；`name()` 是 WinUI 名。
- 候选名一律写**基名**（不带 `-symbolic`）；`IconLookup::find_ex(.., true)` 会先试 symbolic 链。

### 3.2 `SymbolIcon`

- `measure` 恒为 `size × size`（默认 20 = `kanesumi_core::sizes::ICON_20`）；查不到也占尺寸。
- 绘制：按候选顺序 `find_ex`，命中后 `rasterize_image(path, Some((px, px)))`，再 `Scene::image(icon, rect, Some(color))`
  —— 渲染端按 alpha 蒙版染色（参 `kanesumi-harness/src/render.rs` 的 IMAGE_SHADER）。
- **纯白 tint 的坑（本卡实测发现）**：`IMAGE_SHADER` 的 `is_tint` 判据是 `r != 1 || g != 1 || b != 1`，
  纯白 tint 会被当成「不染、用原色」。深色主题 `on_surface` 恰好是 `#FFFFFF`，直接传进去 symbolic
  图标保持深灰、在深底上看不见 —— 正是任务书要防的问题。故所有图标 tint 先过 `tint_for_render`：
  纯白压到 0.999（肉眼无差，但走染色分支），其余颜色原样。`white_tint_is_nudged_for_alpha_mask` 钉住。
- 缓存键 = **(Symbol, 物理像素)**，模块级 `OnceLock<Mutex<HashMap<..>>>`；查找 / 光栅在锁外完成，
  避免和 `IconLookup` 自己的锁嵌套。
- 查不到或未开 feature：不画、尺寸照占；`warn_missing_once` 每个 Symbol 只 `eprintln!` 一次
  （实测输出：`kanesumi-controls: Symbol::XboxOneConsole 在 freedesktop 图标主题中查不到，不绘制（尺寸照占）`）。
- `accessibility()` 显式返回 `None`（装饰），需要语义时由所在按钮给 label。

### 3.3 两条按钮接入

- `MetroIconButton::with_symbol`：先用 `symbol.mdl2()` 填 `icon`（字体 glyph 回退），再用
  `icon_for(symbol, ICON_16, surface_scale())` 尝试位图；成功则 `icon_bitmap = Some(..)`。
  `icon_tint` 保持 `None`，`draw_icon` 每帧取主题前景，深 / 浅主题自动跟随。
  `draw_icon` 的 tint 现在统一过 `tint_for_render`：既有的 SVG / 主题图标按钮在深色主题下也从
  「纯白 = 原色」修成正确的白色染色（这是本卡顺带修掉的既有缺陷，影响所有 `MetroIconButton` 位图）。
- `MetroButton::with_symbol`：**不使用**字体 glyph；只画 freedesktop 位图。量测 = 文字宽 + 16
  （原左右内边距）+ 14 + 8；高度沿用文字行高 + 11（图标不改变按钮高度）。绘制时图标 14×14
  竖向居中，文字从图标右缘 + 8 开始。查不到时量测与绘制都退化为纯文字（同一判据 `shows_symbol()`）。

## 四、验收（任务书四条，原样逐条执行）

| 命令 | exit | 汇总行 |
|---|---|---|
| `cargo test -q -p kanesumi-controls` | 0 | lib `1120 passed`；其余 target 全 ok（3 / 2 / 27 / 9 / 7 / 2 / 8 / 11 / 12 / 2 / 1 / 11 / 1 / 14 / 2 / 1 passed，4 ignored doctest） |
| `cargo test -q -p kanesumi-controls --features theme-icons` | 0 | lib `1125 passed`；其余 target 同上全 ok |
| `cargo test -q -p kanesumi-element --test api_surface` | 0 | `1 passed` |
| `cargo clippy -q -p kanesumi-controls --all-targets --features theme-icons` | 0 | 只有存量告警；**新增代码 0 条**（`symbol.rs` / `button.rs` 新增段逐条核对，见 §5.1） |

### 4.1 新增测试（10 条，都在 `symbol.rs`）

| 测试 | feature | 断言 |
|---|---|---|
| `symbol_table_matches_winui` | 否 | `include_str!` 读 TSV；197 行逐行比对名字 + 码位，`ALL` 数量 197。 |
| `symbol_icon_measures_size` | 否 | 默认 20×20；`size = 32` 时 32×32；`accessibility()` 为 `None`。 |
| `white_tint_is_nudged_for_alpha_mask` | 否 | 纯白 → 0.999（alpha 保持）；非纯白原样返回。 |
| `button_with_symbol_measures_icon_plus_text` | 否 | `XboxOneConsole`（空候选）宽度 = 纯文字；`Play`（本机可查）宽度 = 纯文字 + 22，高度不变。 |
| `icon_button_symbol_falls_back_to_glyph` | 否 | 空候选时 `icon` = MDL2 字符、`icon_bitmap = None`。 |
| `symbol_names_exist` | 是 | `freedesktop_names()` 里每个名字在 Adwaita 或 breeze 里存在 `<名>.svg` / `<名>-symbolic.svg`。 |
| `core_symbols_resolve` | 是 | 32 个核心符号逐个经 `IconLookup` 命中。 |
| `symbol_icon_paints_and_degrades` | 是 | 可查时画 `Image` 且 tint = 主题 `on_surface`；不可查时 20×20 照占、无 `Image`。 |
| `icon_button_symbol_tint_follows_theme` | 是 | 深 / 浅主题下 `Image.tint` 分别等于 `tint_for_render(on_surface)` 且互不相等。 |
| `button_with_symbol_centers_icon_and_text` | 是 | 图标矩形与文字矩形 `center().y` 相等（±0.01）；文字 x = 图标右缘 + 8。 |

### 4.2 API 表面 diff 摘要

`docs/API_SURFACE.txt` **+20 行、0 删除**：

- `kanesumi-core`：`SYMBOL_BUTTON_ICON`、`SYMBOL_TEXT_GAP` 两条尺寸令牌，`Color::TINT_NEAR_WHITE` 一条渲染适配色；
- `kanesumi-controls`：`pub enum Symbol [NE]`、`pub struct SymbolIcon [NE]` 及其 3 个字段、
  `Symbol::ALL`、`name` / `mdl2` / `freedesktop_names`、`SymbolIcon::new` / `with_size` / `with_color`、
  `MetroButton.symbol` 字段、两条 `with_symbol`、`pub use symbol::{Symbol, SymbolIcon}`、
  `SYMBOL_ICON_DEFAULT_SIZE`。

## 五、四态

### 5.1 已验证（说得出测法）

- TSV ↔ 枚举一致：`symbol_table_matches_winui`（逐行、197 条）。
- 候选名真实存在：`symbol_names_exist`（递归扫 Adwaita + breeze，逐个候选断言文件名）。
- 32 核心符号可解析：`core_symbols_resolve`（`IconLookup::find_ex(.., 20.0, 1.0, true)`，32/32）。
- 尺寸：`symbol_icon_measures_size`（20 / 32）；`button_with_symbol_measures_icon_plus_text`（+22 / 退化同宽）。
- 图标与文字同中线：`button_with_symbol_centers_icon_and_text`（矩形中线相等，文字 x = 图标右缘 + 8）。
- 主题染色跟随：`icon_button_symbol_tint_follows_theme`（dark / light 的 `Image.tint` 各等于 `tint_for_render(on_surface)` 且不同）。
- 纯白 tint 适配：`white_tint_is_nudged_for_alpha_mask`（0.999 / 非纯白原样）；
  `icon_button_symbol_tint_follows_theme` + `button_with_symbol_centers_icon_and_text` 断言深色主题下
  tint 的 `r < 1.0`，即真的会走 alpha 蒙版染色。
- 查不到不画但占位：`symbol_icon_paints_and_degrades`（20×20，无 `Image`）。
- API 表面：`cargo test -p kanesumi-element --test api_surface`（1 passed）。
- 编译 / 静态检查：clippy 命令 exit 0；新代码 0 条告警（`symbol.rs` / `button.rs` 新增段；`icon_button.rs:397`
  的 `collapsible_if` 是既有 `find_engine` 测试 helper，行号因插入而上移）。

### 5.2 推测（还没验证）

- **像素级染色效果**：测试只断言 `SceneCommand::Image.tint` 携带了正确的颜色；渲染端是否按 alpha 蒙版
  染出预期亮度，未做离屏像素断言 / 截图对比。
- **2× / 分数缩放清晰度**：缓存键按物理像素、查找按 `surface_scale()`，逻辑上不会放大复用；但没有在
  2× 输出上做像素断言。
- **深 / 浅主题下 173 张图的观感**：只验证了 tint 值，不验证「深色主题上看得见」的视觉结论。
- **缓存「不每帧查文件」**：实现是模块级缓存，但没有计数文件访问次数的测试；只能从代码路径推断。
- **图标主题切换不会失效本模块缓存**：缓存键按任务书只含 (Symbol, 物理像素)；用户在系统里换图标主题
  后，已缓存的图仍是旧的。深 / 浅配色切换不受影响（每帧按当前主题前景重新染色）。
- **其他机器**：`core_symbols_resolve` 用的是**本机当前主题**；换一台没有 Adwaita / breeze 的机器会按
  任务书 skip，换一台当前主题缺图但 Adwaita 有的机器可能红。本机通过不等于所有机器通过。

### 5.3 无法替你验证（只能由你判断）

- **近似映射是否可接受**：§2.3 的 8 组（`Upload`→`go-up`、`DockBottom`→`view-split-top-bottom`、
  `BlockContact`→`user-busy` 等）是语义最近的真实文件，不是一一对应；要换成别的图或干脆留空，
  需要设计判断。
- **未映射的 24 个是否该保持空**：按任务书「不许编造」保持空；如果你认为其中某个必须画，得先接受
  一张语义不完全对应的图（或由资产层补 L0 字形，属另一张卡）。
- **实际界面观感**：图标在真实窗口、真实主题、真实 DPI 下的样子，需要人眼 / 截图。

### 5.4 未做 / 范围外

- **没有 Gallery 演示、没有截图**：任务书没要求；本报告不拿「编译通过」冒充「界面正确」。
- **没有改 `kanesumi-platform` 的查找逻辑**：本班未发现需要修的缺陷；`find_ex` 的 symbolic 前置链、
  继承链、平铺兜底都按规范工作。唯一可记的是「当前主题名来自 kdeglobals，主题目录不存在时静默退
  hicolor」，这是既有行为，不是本卡引入。
- **`cargo package` 打包面**：`include_str!("../../docs/elegance/winui_symbols.tsv")` 只在 `#[cfg(test)]`
  下编译；`Cargo.toml` 的 `include` 不含 `docs/`，打包后的 crate 跑测试会找不到 TSV。本班按任务书
  指定路径实现，未改打包清单。
- **字体 helper 的 DejaVu 路径**：本机没有 `/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf`，仓库里
  多数控件的 `find_engine` 因此静默 skip；本卡只在 `symbol.rs` 的 helper 里补了 Noto Sans 路径，
  没有动其他文件（范围外）。

## 六、范围外发现

- `kanesumi-controls` 里十几个测试 helper 硬编码 DejaVu 路径，Arch 上不存在 → 那些测试长期静默跳过
  （本班只在 `symbol.rs` 补了 Noto；其余未动）。
- clippy 的存量告警仍在（未逐条计数），主要是 `collapsible_if` 的 test helper 复制粘贴；不在本卡范围。
- `IconLookup` 在 kdeglobals 指向不存在的主题名时静默退 hicolor；本机主题存在，未触发，未改。
- **渲染端根因**：`IMAGE_SHADER` 用「纯白」表示「不染、用原色」，把颜色值与「有没有 tint」耦合在一起；
  本卡只能在控件侧用 `TINT_NEAR_WHITE` 适配。根治要改 `Scene::Image` 契约（显式 tint 标志）或 shader，
  属 `kanesumi-harness` 范围，本卡未动。

## 七、需要你做的

1. 复核 §2.3 的近似映射与 §2.2 的 24 个空映射（这是唯一需要设计判断的部分）。
2. 若要验收观感：在 Gallery 里加一个 `SymbolIcon` 网格 / 截图对比（本卡未做）。
3. 决定是否把「测试字体 helper 统一走 fc-match / Noto」另开一张清理卡（会动十几个文件，范围外）。

下一步：审阅本报告与代码；通过后由调度者决定是否合入 `main`。本班不推送。


