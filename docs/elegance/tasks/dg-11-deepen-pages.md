# dg-11 · 浅页加深：示例数补到基准（三批 a / b / c）

上位：`docs/RELEASE_0.2.0.md` 判据 B（每页示例数 ≥ 基准表 `docs/elegance/winui2_gallery.tsv`，合计 ≥ 211；
WinUI 有选项面板的示例我们也要有；每例带源码）。**前置：rl-2 已合入**。三批分三个 id：`dg-11a` / `dg-11b` / `dg-11c`，
分支 `oc/dg-11a` 等；三批都改 `catalog.rs` 与 i18n，**串行派**，后一批从前一批合入后的 main 起。

调度者 12-08 静态计数（`p.example(` 个数；迁移页按 1 计）——**工人开工先用 Gallery 自己的口径复核**，以复核为准：

| 批 | 页（基准 / 现有） | 缺 |
|---|---|---|
| a 输入与集合 | MenuFlyout 5/3、SwipeControl 5/3、ListBox 2/1、ListView 7/3、TreeView 4/3、Button 4/3、DropDownButton 2/1、CheckBox 3/1、ComboBox 3/1、Slider 4/1、ToggleSwitch 2/1 | 20 |
| b 文本与状态 | TextBox 4/1、PasswordBox 3/1、NumberBox 3/1、AutoSuggestBox 2/1、RichTextBlock 4/1、InfoBadge 4/3、ProgressBar 2/1、EasingFunction 4/1、Acrylic 5/3 | 18 |
| c 导航与重复 | NavigationView 8/3、TabView 10/3、ItemsRepeater 6/1 | 17 |

AppBarButton（5/1）不在本卡，由 dn-1 的新页补齐。

## 一、做法

1. 示例内容逐例照 `microsoft/WinUI-Gallery` `winui2@820a8e9` 的 `WinUIGallery/ControlPages/<Id>Page.xaml`
   （t14p 可直连 GitHub；只读参考，不引入文件）：标题、示例控件配置、选项面板项一一对应，文案走 i18n（四种语言同步）。
2. 迁移页（`pages/migrated.rs` 里的 `simple(...)` 单例页）加深时**拆成独立页面文件**（`pages/<id>.rs`），照 dg-2 控件页范式；
   `page_fn` 改指新文件，`migrated.rs` 删掉对应函数。
3. 示例需要控件还没有的能力时：只能给控件**加可选 API、缺省行为不变**，同步 `api_surface` 与 `CONTROL_SPEC.md`；
   超过半天工作量的能力缺口（例如 TabView 拖出成新窗口）**不做**，该例在报告「缺口」表里列出原因，页面不放假示例、不放占位。
4. 外观一律走控件默认样式，不在 Gallery 里手调颜色与尺寸。

## 二、验收

```
cargo test -p kanesumi-gallery
cargo test -p kanesumi-controls --lib
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
cargo test -p kanesumi-element --test api_surface
```

另需报告 `docs/elegance/reports/dg-11<批>.md`：
- 逐页表：基准示例名 → 本仓示例 id → 源码块有无；缺口逐条写原因。
- 加一条 gallery 单测：读基准表，断言本批各页示例数 ≥ 基准（缺口页在测试里显式列为已知例外并附报告链接，不许只放宽）。
- 本批每页宽档暗 / 亮 × 2× 截图存 `~/.local/state/kanesumi/dg-11<批>/`，报告写路径。
- release 下进入本批最重的一页（示例最多那页）的首帧时间。

## 三、禁止 / 止损

不改控件缺省外观；不删、不放宽既有测试（迁移页旧测试随页迁移，断言不变）；不新增依赖；同一错误三次停手写报告。
