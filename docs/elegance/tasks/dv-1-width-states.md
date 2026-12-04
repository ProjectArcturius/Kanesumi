# dv-1 · 窗口宽度状态（AdaptiveTrigger + VisualStateManager 对应物）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §八「完整性判据」第 6 条。分支 `oc/dv-1`。可立即派。

## 现状

- 自适应只存在于容器内部：`AdaptiveStack` / `AdaptiveGrid`（`kanesumi-element/src/widgets/adaptive.rs`）按自身可用宽换排布，
  但**全仓 0 个使用者**；NavigationView 的 Auto 断点在 de-a3 里写成控件自己的数字。
- 应用层没有「窗口宽度跨过 641 / 1008 时换一套布局」的机制。WinUI 2 Gallery 每页都靠
  `<AdaptiveTrigger MinWindowWidth="641"/>` 与 `"1008"` 切边距、切单双栏、切 NavigationView 模式。
- 注意：仓内已有 `kanesumi-element/src/visual_state.rs` 的 `VisualState`，它是**控件的交互状态过渡**（悬停 / 按下的 0↔1 进度），
  与本卡无关，不复用、不改名。

## 要做的事

1. **断点常量（唯一真源）**：`kanesumi-core/src/sizes.rs` 新增
   ```rust
   pub mod breakpoints {
       /// WinUI 2 `NavigationView.CompactModeThresholdWidth` 缺省值。
       pub const COMPACT: f32 = 641.0;
       /// WinUI 2 `NavigationView.ExpandedModeThresholdWidth` 缺省值。
       pub const EXPANDED: f32 = 1008.0;
   }
   ```
   以及 `pub enum WidthClass { Minimal, Compact, Expanded }` 和 `WidthClass::from_width(w)`。判定为 `w >= COMPACT` / `w >= EXPANDED`，
   与 AdaptiveTrigger 的 `MinWindowWidth` 一致；不加滞回。
2. **应用钩子**：`TreeApp` 增加 `fn on_width_class(&mut self, _tree: &mut Tree, _class: WidthClass) {}`。
   `TreeHost` 在首次 `build` 之后调用一次，之后**仅在**内容区逻辑宽跨过断点时再调用（在同一类里改窗口大小不调用）。
   宽度用内容区宽：CSD 下扣掉外框，与 tb-1 延伸标题栏无关。分数缩放下用逻辑像素。
3. **数据驱动的写法**：`kanesumi-element` 新增 `WidthStates<T>`，就是一张 `(WidthClass → T)` 的小表，带 `get(class) -> &T`，
   让应用把「每档的边距 / 列数 / 模式」写成数据，在 `on_width_class` 里一次性 `tree.edit` 应用。
   这对应 VisualStateManager 里 `VisualState.Setters`。不做通用的属性路径 setter（没有 XAML 那种字符串属性系统，不仿造）。
4. **接线现有消费方**：
   - `MetroNavigationView` 的 Auto 模式改用 `breakpoints::{COMPACT, EXPANDED}`（de-a3 若未合入，在 de-a3 卡里补一句「用 dv-1 常量」；
     已合入就替换字面量）；
   - 全仓 `rg -n "641|1008" --type rust` 剩下的、语义是窗口断点的字面量，全部换成常量，报告列出逐处。
5. **示例**：`kanesumi-gallery/examples/width_states_demo.rs`：页面边距 Minimal 12 / Compact 24 / Expanded 56（WinUI Gallery
   `PageHeaderMargin` 的 12 / 24 / 56 量级，登记临时值），Expanded 下双栏、其余单栏（用 `AdaptiveStack` 或直接换子树均可）。

## 测试（新增）

- `width_class_boundaries`：640.9 → Minimal、641 → Compact、1007.9 → Compact、1008 → Expanded。
- `tree_host_reports_width_class_only_on_crossing`：依次把内容宽设为 500 / 600 / 700 / 900 / 1100 / 1000，钩子共被调用 4 次
  （首次 + 3 次跨档），参数序列为 Minimal、Compact、Expanded、Compact。
- `width_states_lookup`。

## 验收（原样执行，exit 0）

```bash
export CARGO_TARGET_DIR=~/kt/targets/dv-1 CARGO_INCREMENTAL=0
cargo test -p kanesumi-core --lib breakpoints -- --test-threads=1
cargo test -p kanesumi-harness --lib width_class -- --test-threads=1
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
cargo run -q -p kanesumi-element --example api_surface > docs/API_SURFACE.txt && cargo test -p kanesumi-element --test api_surface
```

示例在真实 Wayland 下以 600 / 800 / 1200 三个宽度各拍一张（`KANESUMI_GALLERY_WINDOW` 或 sway `resize set`），报告附路径。

## 禁止

- 不碰 `visual_state.rs`；不改 `AdaptiveStack` / `AdaptiveGrid` 的既有行为；不做滞回或动画；不新增依赖；不推送。

## 交件

`docs/elegance/reports/dv-1.md`：API、字面量替换清单、三张截图路径、测试汇总行。
