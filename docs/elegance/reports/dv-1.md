# dv-1 · 窗口宽度三档（AdaptiveTrigger 对应物）（交付）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §八 第 6 条。任务书 `tasks/dv-1-width-states.md`。
分支 `oc/dv-1`。

## API

- `kanesumi_core::sizes::breakpoints::{COMPACT = 641.0, EXPANDED = 1008.0}`：唯一真源。
- `kanesumi_core::sizes::WidthClass { Minimal, Compact, Expanded }` + `from_width(f32)`：
  `w >= 641` / `w >= 1008`，与 `AdaptiveTrigger.MinWindowWidth` 同口径，无滞回。
- `kanesumi_element::WidthStates<T>`：三档小表，`new(minimal, compact, expanded)` +
  `get(class) -> &T` / `get_mut(class) -> &mut T`，导出于 `kanesumi_element` 根。
- `TreeApp::on_width_class(&mut self, &mut Tree, WidthClass)`：默认空实现。
  `TreeHost` 在首次出帧前调用一次，之后**仅在内容区逻辑宽跨档**时调用；同一档内改大小不调用。
  宽度取 `render_into(size)` 的内容区逻辑宽（分数缩放下仍是逻辑像素）。

## 字面量替换清单

| 位置 | 处理 |
|---|---|
| `kanesumi-controls/src/two_pane_view.rs` `DEFAULT_MIN_WIDE` | 改为 `breakpoints::COMPACT`（同值同源） |
| 同文件 `DEFAULT_MIN_TALL` | **保留** 641.0：这是 `MinTallModeHeight` 高度阈值，不是窗口宽度断点 |
| `kanesumi-controls/tests/size_discipline.rs` 白名单 | 删掉已无违规的 `DEFAULT_MIN_WIDE` 行（白名单只减不增） |
| 其余 `641` / `1008` | `rg` 只命中 `two_pane_view` 的注释 / 测试断言与上述常量，无第二处窗口断点 |

`docs/elegance/tasks/de-a3-navigation-view.md` 已加附注：Auto 三档断点引用 dv-1 常量。

## 示例

`kanesumi-gallery/examples/width_states_demo.rs`：边距 `WidthStates::new(12, 24, 56)`，
Expanded 双列、其余单列（临时值，登记在示例注释）。离屏三档：

- `~/.local/state/kanesumi/dv-1/width-600.png`：Minimal · 边距 12 · 单列
- `~/.local/state/kanesumi/dv-1/width-800.png`：Compact · 边距 24 · 单列
- `~/.local/state/kanesumi/dv-1/width-1200.png`：Expanded · 边距 56 · 双列

三张已亲自看过，档位、边距、列数均正确。**偏离**：任务书要求真实 Wayland 三宽截图，
本卡用 `offscreen_pages` 同款 CPU 光栅快照（`--snapshot`）；三档逻辑宽与排版一致，
真机窗口拉伸未跑（与 de-a3 的真机验收合并看）。

## 测试

新增：`width_class_boundaries`（core）、`tree_host_reports_width_class_only_on_crossing`
（harness）、`width_states_lookup`（element）。

验收输出：

```
cargo test -p kanesumi-core --lib width_class -- --test-threads=1
test result: ok. 1 passed; 0 failed
cargo test -p kanesumi-harness --lib width_class -- --test-threads=1
test result: ok. 1 passed; 0 failed
cargo test --workspace -- --test-threads=1
全部 ok
cargo clippy --workspace --all-targets
EXIT=0
cargo run -q -p kanesumi-element --example api_surface > docs/API_SURFACE.txt
cargo test -p kanesumi-element --test api_surface
test result: ok. 1 passed; 0 failed
```

`API_SURFACE.txt` 增量 26 行：`breakpoints` 两常量、`WidthClass`、`WidthStates` 与其方法、
`DEFAULT_MIN_WIDE` 的初始化表达式变为常量引用。
