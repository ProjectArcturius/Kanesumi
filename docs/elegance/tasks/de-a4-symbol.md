# de-a4 · Symbol 枚举与 SymbolIcon（对应 WinUI 2 `Symbol` / `SymbolIcon`）

上位：`docs/DEFAULT_ELEGANCE_PLAN.md` §三-4。分支 `oc/de-a4`（调度者建好）。

## 目标

WinUI 应用写 `<SymbolIcon Symbol="Play"/>` 就有图标；Kanesumi 应用现在只能自己找 freedesktop 图标名，
移植者因此干脆不放图标，界面全是文字按钮（Ncrust 实证）。本书提供同名枚举，背后映射到系统
freedesktop 图标主题的 `*-symbolic` 图标。**不在 Kanesumi 里画图标**（层界见 `docs/GLYPH_ASSETS.md`）。

## 要做的事

1. 新文件 `kanesumi-controls/src/symbol.rs`（`lib.rs` 里 `pub mod symbol;` 并重导出 `Symbol`、`SymbolIcon`）：
   - `#[non_exhaustive] #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub enum Symbol`，
     变体**逐一取自** `docs/elegance/winui_symbols.tsv`（197 个，名字照抄，顺序照抄）。
   - `pub const ALL: &[Symbol]`（197 个）；`pub fn name(self) -> &'static str`（WinUI 名）；
     `pub fn mdl2(self) -> char`（tsv 第二列码位，仅作对照与测试，不用于绘制）。
   - `pub fn freedesktop_names(self) -> &'static [&'static str]`：候选 freedesktop 图标名（不带 `-symbolic`
     后缀写基名即可，查找时优先 symbolic），按优先级排列；**查不到合适名的返回空切片，不许编造**。
     名字来源只能是：freedesktop Icon Naming Specification，以及 Arch 本机 `/usr/share/icons/Adwaita`、
     `/usr/share/icons/breeze` 里真实存在的文件名。
2. `SymbolIcon` 元素控件（实现 `kanesumi_element::Widget`）：
   - 字段：`symbol: Symbol`、`size: f32`（默认 20.0，同 WinUI `SymbolIcon` 默认 FontSize 20）、
     `color: Option<Brush>`（None = 主题 `on_surface`）。
   - `measure` 返回 `size × size`。
   - 绘制：`#[cfg(feature = "theme-icons")]` 下用 `kanesumi_platform::icons::IconLookup::find_ex(name, size, scale, true)`
     依次试候选名，取到后 `kanesumi_canvas::rasterize_image` 光栅，**按 alpha 蒙版染成 `color`**
     （symbolic 图标原色是深灰，不染色在深色主题上看不见）；按（Symbol, 物理像素）缓存，不得每帧查文件。
     查不到或未开 feature：不画、尺寸照占、首次 `eprintln!` 一行说明（每个 Symbol 只打一次）。
   - `accessibility()` 返回 `None`（装饰）；需要语义由所在按钮给 label。
3. `MetroIconButton::with_symbol(symbol: Symbol, label: impl Into<String>) -> Self`：图标走与 `SymbolIcon`
   相同的查找 + 染色；查不到时退回现有 font glyph 路径（`icon` 字符串为空则只显示 label）。
   染色色取主题前景，随主题切换（深 / 浅）正确。
4. `MetroButton::with_symbol(symbol: Symbol, text: impl Into<String>) -> Self`：按钮内容 = 14 pt 图标 + 间距 8 + 文字
   （对应 C# Ncrust「全部播放」按钮的 `<StackPanel Orientation="Horizontal" Spacing="8"><FontIcon FontSize="14"/><TextBlock/></StackPanel>`）。
   图标与文字竖向同中线；量测宽 = 图标 14 + 8 + 文字宽 + 原有左右内边距。查不到图标时退化成纯文字按钮（不留空位）。
   测试：`button_with_symbol_measures_icon_plus_text`（查得到 / 查不到两种宽度）。

## 测试

- `symbol_table_matches_winui`：读 `docs/elegance/winui_symbols.tsv`（`include_str!`），断言 `Symbol::ALL`
  的名字与码位与 tsv 逐行一致、数量 197。
- `symbol_names_exist`（`#[cfg(feature = "theme-icons")]`；若 `/usr/share/icons/Adwaita` 与 `.../breeze`
  都不存在则 `return` 并 `eprintln!` 跳过原因）：`freedesktop_names()` 里的**每一个**名字，在 Adwaita 或 breeze
  里存在 `<名>-symbolic.svg` 或 `<名>.svg`（递归找）。
- `core_symbols_resolve`（同上条件）：以下 32 个必须能通过 `IconLookup` 查到：Play、Pause、Previous、Next、
  Volume、Mute、Shuffle、RepeatAll、Home、Find、Setting、Contact、Add、Remove、Delete、Edit、Save、Refresh、
  Back、Forward、More、Favorite、List、Download、Upload、Share、Cancel、Accept、GlobalNavigationButton、
  FullScreen、BackToWindow、Library。
- `symbol_icon_measures_size`：`SymbolIcon` 默认量测 20×20，`size = 32` 时 32×32。

## 验收（原样执行，exit 0）

```
cargo test -q -p kanesumi-controls
cargo test -q -p kanesumi-controls --features theme-icons
cargo test -q -p kanesumi-element --test api_surface
cargo clippy -q -p kanesumi-controls --all-targets --features theme-icons
```

`api_surface` 红了按 `docs/API_STABILITY.md` §四重新生成并在报告贴 diff 摘要。

## 禁止

- 不在仓内新增任何图标图片 / SVG；不新增依赖（`kanesumi-platform` 已是 `theme-icons` 的可选依赖）。
- 不改 `kanesumi-platform` 的查找逻辑；发现查找缺陷写进报告。
- 不推送；只在 `oc/de-a4` 提交（Conventional Commits，中文正文，每句句号）。

## 交件

报告 `docs/elegance/reports/de-a4.md`：映射覆盖率（有候选名的 Symbol 数 / 197、本机能查到的数 / 197）、
**未映射清单**、32 个核心符号逐个对应的实际文件路径（Adwaita / breeze 各一列）、四态。
