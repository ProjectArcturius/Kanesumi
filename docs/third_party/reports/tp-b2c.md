# tp-b2c：拖出源重复 `set_actions` 协议错误修复

基于 `main`（`acb82d2`），分支 `tp/b2c`。

## 结论

修好了：`b2-gallery-to-gtk` 在 sway 无头下 4/4 通过，GTK4 目标收到 `DROP|str|Kanesumi`；
`b2-gtk-to-gallery` 维持原 ⚠️（画面差异 0.0149，非回归）；四份 app.log 均无
`cannot set actions more than once` / `Protocol error`。

## 根因

1. **源侧 `wl_data_source.set_actions` 只能发一次**：`wayland.xml` 的
   `wl_data_source.set_actions`（841–857 行）写明「This request must be made once only, and
   can only be made on sources used in drag-and-drop, so it must be performed before
   `wl_data_device.start_drag`」；重复调用触发该接口 error 0 = `invalid_action_mask`
   （773–774 行）。
2. **SCTK 已替我们发过那一次**：`smithay-client-toolkit-0.19.2/src/data_device_manager/mod.rs:87`
   在 `create_data_source` 里按 `dnd_actions` 调 `source.set_actions(...)`，
   `platform.rs` 的 `start_drag` 正是走这个入口。
3. **第二次调用来自我们自己的回调**：`DataSourceHandler::action`（改前约 6129 行）收到
   `ask` 后又 `src.set_actions(wl_dnd_action(decided))`；sway 随即断开连接，GTK 目标永远
   收不到 DROP。
4. **目标侧同类隐患**：`wl_data_offer.set_actions` 的 `preferred_action` 必须恰有一位且
   不能是 `ask`（`wayland.xml` 670–708 行，685–688 与 690–696 行）；`apply_dnd_action`
   把可能含 `Copy | Ask` 的位掩码同时当 mask 与 preferred 传入，同样会触发协议错误。

## 修改点（均在 `kanesumi-harness/src/platform.rs`）

- **源侧不再写回**（`DataSourceHandler::action`，6126 行）：删除第二次 `set_actions`，
  只记日志（收到 ask、源允许的动作）。Ask 的最终决定归目标侧 `selected_action` /
  `apply_dnd_action`。
- **目标侧归一化**（新增纯函数 `normalize_dnd_actions`，5808 行）：先把 `accepted` 里的
  Ask 换成已决动作（`dnd_ask_decided`），再由 `single_dnd_action` 收成单个 `Copy` 或
  `Move`；掩码与 preferred 取同一单值，二者都不含 Ask。
- **`apply_dnd_action`（3141 行）**：改用上述归一结果；preferred 为 `NONE` 时只
  `accept_mime_type(serial, None)`，不发 `set_actions`；否则 `set_actions(mask, preferred)`
  后照常 accept 首选 MIME。
- 未改 Ask 的产品语义、剪贴板 / 主选区与 `scripts/field/**` 判据。

## 回归测试

`platform.rs` 单元测试 `dnd_actions_normalized_without_ask_and_single_preferred`（7575 行）：

- `Copy | Ask` → 掩码 `Copy`、preferred `Copy`；
- `Ask` 单独 → 两者皆 `NONE`（调用方不发 set_actions）；
- `Move | Copy` → 单选其一，掩码与 preferred 一致；
- Ask 已决（`Some(MOVE)`）时沿用决定；
- 遍历 6 种输入 × 4 种已决状态，断言结果永不含 Ask、preferred 永远只有一位、两者一致。

## 验收

```text
cargo test -p kanesumi-harness --lib -- --test-threads=1
# running 300 tests
# test result: ok. 299 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 15.09s

cargo run -p kanesumi-element --example api_surface
# 退出码 0；无公共 API 变化（docs/API_SURFACE.txt 未改）

cargo clippy -p kanesumi-harness --all-targets
# 退出码 0；改动行无告警，仅既有告警（无新增）

cargo build --release -p kanesumi-gallery
# Finished `release` profile [optimized] target(s) in 1m 19s
```

## 实机复验（sway 无头，`--only b2`）

`CARGO_TARGET_DIR=/home/rain/kt/target-l1j`，输出目录
`~/.local/state/kanesumi/tp-b2c/{run1,run2,run3,run4}`。

| 轮次 | b2-gallery-to-gtk | b2-gtk-to-gallery | app.log 协议错误 |
|---|---|---|---|
| run1 | ✅ ok `DROP\|str\|Kanesumi` | ⚠️ warn 差异 0.0149 | 0 |
| run2 | ✅ ok `DROP\|str\|Kanesumi` | ⚠️ warn 差异 0.0149 | 0 |
| run3 | ✅ ok `DROP\|str\|Kanesumi` | ⚠️ warn 差异 0.0149 | 0 |
| run4 | ✅ ok `DROP\|str\|Kanesumi` | ⚠️ warn 差异 0.0149 | 0 |

- 4/4 的 `<OUT>/run*/cases/b2/probe-events.log` 都有 `DROP|str|Kanesumi`；
  `03-gallery-to-gtk.png` 四轮均约 54 KB（修复前失败帧约 11 KB）。
- `b2-gtk-to-gallery` 与 tp-a8b §6.1 基线同为 warn / 0.0149，不回归；人工看图
  `02-gallery-window.png` 显示状态行「拖入 text/uri-list [COPY]: file:///tmp/kanesumi-field.txt」。
- 四轮 `grep -c 'cannot set actions more than once\|Protocol error'` 均为 0。

## 四态

- ✅ 实测通过：上面四条验收命令与 b2 四轮实机。
- ⚠️ 只编译 / 未覆盖：Ask 的端到端协商（GTK 目标实际选择 Ask）未在实机触发，归一逻辑只由单测覆盖；
  KWin / weston / mutter 的拖出未测，本修复只按 sway 无头结论交付。
- ❌ 未做：未改 Ask 产品语义、未动剪贴板与主选区（b1 抖动另立书）。
- 🚫 已知不做：不改 `scripts/field/**` 判据。
