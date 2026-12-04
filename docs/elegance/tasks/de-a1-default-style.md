# de-a1 · 控件默认样式层（Align::Auto + Widget::default_align）

上位：`docs/DEFAULT_ELEGANCE_PLAN.md` §二、§三-1。分支 `oc/de-a1`（已由调度者建好，在本 worktree 里干活）。

## 目标

WinUI 2 里控件的默认摆放写在默认样式里（Button = Left / Center），应用直接放控件就对。
Kanesumi 现在 `LayoutProps::default()` 两轴都是 `Stretch`，控件无法声明自己的默认值，
导致按钮被拉满 / 拉高、应用处处手写 `with_h_align(Align::Start)`。本书补上「默认样式层」。

## 要做的事

1. `kanesumi-element/src/props.rs`：`Align` 增加变体 `Auto`（文档注释：「未设置；由控件默认样式决定，
   对应 XAML 未设本地值时取 Style setter」）。`LayoutProps::default()` 的 `h_align` / `v_align`
   改为 `Align::Auto`。`Align` 的 `#[default]` 也改为 `Auto`。
2. `kanesumi-element/src/widget.rs`：`Widget` trait 增加
   `fn default_align(&self) -> (Align, Align) { (Align::Stretch, Align::Stretch) }`（横, 竖），
   默认实现保持旧行为。文档注释写明返回值不得含 `Auto`。
3. `kanesumi-element/src/tree.rs` arrange（约 2105–2130 行，`resolve_axis` 的两个调用处）：
   先把 `props.h_align` / `props.v_align` 中的 `Auto` 用该节点 widget 的 `default_align()` 解析，
   再传给 `resolve_axis`。`resolve_axis` 及全仓其他 `match` 到 `Align` 的地方（`placement.rs`、
   `tree.rs` 其余处、`kanesumi-controls/src/form.rs`、`decl.rs`、`kanesumi-harness/examples/frame_bench.rs`
   等，用 `rg -n "Align::" --type rust` 全找）：凡是读到 `Auto` 而手头拿不到 widget 的，按 `Stretch` 处理，
   并在该处加一行中文注释说明原因。**不得**把 `Auto` 当成 `Start`。
4. 控件覆写 `default_align()`，取值**只按下表**（真值：Windows SDK 10.0.26100 `generic.xaml`，
   见计划 §二）。表外控件不覆写。

   | 控件 | 返回 (横, 竖) |
   |---|---|
   | `MetroButton`、`MetroIconButton`、`MetroDropDownButton`、`MetroSplitButton` | (Start, Center) |
   | `MetroCheckBox`、`MetroSwitch`、`MetroCalendarDatePicker` | (Start, Center) |
   | `MetroDropdownMenu`（ComboBox） | (Start, Start) |
   | `MetroAutoSuggestBox` | (Stretch, Start) |
   | `MetroProgressBar` | (Stretch, Center) |
   | `MetroProgressRing` | (Center, Center) |
   | `Label`（`kanesumi-element/src/widgets/label.rs`） | (Stretch, Center) ← Kanesumi 有意偏离，见计划 §二 |

   `Label` 竖向 `Center` 生效后，它在被拉高的槽里要把字画在槽的竖向中间：`Label::paint` 里单行
   （`!self.wrap`）时，把绘制矩形换成高度 = `measure` 得到的块高、竖向居中于 `ctx.rect()` 的矩形；
   换行（`wrap`）时维持贴顶。**注意**：这一步只在 Label 的槽比它高时才有可见变化；arrange 已经因
   `Center` 把 Label 的 rect 缩成内容高，所以通常 `ctx.rect()` 高 = 块高，这一步是双保险，不许改
   `measure` 的结果。
5. 不改任何控件的 `measure` / 内部绘制几何；不改主题值；不改 `form.rs` 里已有的显式 `with_h_align`。

## 测试（必须新增，放在各 crate 现有测试模块里）

- `kanesumi-element`：一个测试用 widget 覆写 `default_align` 为 (Start, Center)，放进 200×100 的列
  Stack，断言其 rect 宽 = 量测宽、x = 父内容左缘；放进高 100 的行 Stack，断言竖向居中。另一条断言
  显式 `with_h_align(Align::Stretch)` 仍覆盖默认值（本地值优先）。
- `kanesumi-element`：`Label` 放进高 64 的行 Stack（旁边一个 64 高的定高 Border），断言 Label 的 rect
  竖向居中（`|rect.center_y − 32| ≤ 0.5`）。
- `kanesumi-controls`：`MetroButton::new("确定")` 插入 400 宽列 Stack（只用 `tree.insert`，不传
  LayoutProps），断言按钮宽 < 400 且 = 其量测宽；插入 64 高行 Stack，断言竖向居中。

## 验收（每条原样执行，必须 exit 0）

```
cargo test -q -p kanesumi-element
cargo test -q -p kanesumi-controls
cargo test -q -p kanesumi-structure -p kanesumi-gallery
cargo test -q -p kanesumi-element --test api_surface
cargo clippy -q -p kanesumi-element -p kanesumi-controls --all-targets
```

`api_surface` 红了：按 `docs/API_STABILITY.md` §四重新生成 `docs/API_SURFACE.txt` 并把 diff 摘要贴进报告。
clippy 有存量告警；本书改动的文件里**新增**的告警必须修，报告里写「新增告警 0」并说明怎么核对的。

## 禁止

- 不改测试断言让旧测试变绿。旧测试因默认值变化而红：逐条判断——若该测试断言的是「按钮被拉满」
  这种旧默认行为，**停下**，在报告里列出测试名与原因，不要自行修改断言。
- 不新增依赖；不碰 `kanesumi-harness/src/platform*`、`kanesumi-render`、`kanesumi-canvas`。
- 不推送。只在 `oc/de-a1` 提交（Conventional Commits，中文正文，每句句号）。

## 交件

报告写 `docs/elegance/reports/de-a1.md`：改了哪些文件、新增测试名、验收输出汇总行、
受影响的旧测试清单（若有）、四态（✅ / ⚠️ / ❌ / 🚫）。
