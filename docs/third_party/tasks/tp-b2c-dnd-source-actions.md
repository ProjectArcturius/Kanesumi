# tp-b2c：拖出源重复 `set_actions` 协议错误修复

公共规矩见 `README.md`；分支 `tp/b2c`，L1。依据：`reports/tp-a8b.md` §6.1（新 ❌ 复现），
`THIRD_PARTY_PLAN.md` §〇-4（发布前收口）。

## 为什么

tp-a8b 在 sway 下稳定复现（4/4）：Gallery 作拖放源拖到 GTK4 探针时，合成器报

```text
wl_data_source#51: error 0: cannot set actions more than once
```

GTK 收不到任何 DROP。根因在 `kanesumi-harness/src/platform.rs`：

1. `create_drag_and_drop_source(...)` 内部已经调用过一次 `wl_data_source.set_actions`
   （SCTK 0.19.2 `data_device_manager/mod.rs:85-87`）；
2. `DataSourceHandler::action` 收到 `ask` 后又调 `src.set_actions(...)`（`platform.rs` 约 6129 行）。
   Wayland 协议规定该请求 **只能发一次、且必须在 `start_drag` 之前**，第二次即协议错误。

同一路径还有一处隐患：`apply_dnd_action` 直接把 `accepted` 位掩码当 `preferred_action` 传给
`wl_data_offer.set_actions`；若掩码仍是 `Copy | Ask` 或为空，`preferred_action` 不是单值，
目标侧同样会被协议错误打断。

## 做什么

1. **删掉源侧的第二次 `set_actions`**：`DataSourceHandler::action` 只记日志（收到 ask、源允许哪些动作），
   不再写回源。Ask 的决定归目标侧 `selected_action` / `apply_dnd_action`（已有 `dnd_ask_action`）。
2. **目标侧归一化**：`apply_dnd_action` 先把 `accepted` 收成单个 `Copy` 或 `Move`
   （复用 / 扩展 `single_dnd_action`），再 `offer.set_actions(mask, preferred)`；二者都不含 `Ask`。
   `NONE` 时只 `accept_mime_type(serial, None)`，不发 `set_actions`。
3. **回归测试**：把「位掩码 → (dnd_actions, preferred_action)」抽成纯函数并加单测：
   - `Copy|Ask` → 掩码 `Copy`、preferred `Copy`；
   - `Ask` 单独 → 收敛为 `NONE`，不发请求；
   - `Move|Copy` → 单选其一且两者一致；
   - 断言结果永不含 `Ask`、preferred 永远只有一位。
4. **实机复验**：release 构建后跑
   `bash scripts/field/run_all.sh <OUT> --only b2`
   （至少 `b2-gallery-to-gtk` 4/4 通过；`b2-gtk-to-gallery` 不回归），并 `grep` app.log 确认
   没有 `cannot set actions more than once` / `Protocol error 0`。

## 不做什么

- 不改 Ask 的产品语义（源应用 / 目标应用谁问、问完选什么），只修协议调用次数与掩码合法性。
- 不动剪贴板与主选区（b1 的抖动另立书）。
- 不改 `scripts/field/**` 的判据。

## 允许改动

`kanesumi-harness/src/platform.rs`、`kanesumi-harness/src/lib.rs`（仅重导出）、
`kanesumi-harness/tests/**`（新增测试）、`docs/third_party/reports/tp-b2c.md`。

## 验收

```text
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo run -p kanesumi-element --example api_surface
cargo clippy -p kanesumi-harness --all-targets
CARGO_TARGET_DIR=<独立 target> cargo build --release -p kanesumi-gallery
bash scripts/field/run_all.sh <OUT> --only b2
```

报告 `docs/third_party/reports/tp-b2c.md`：根因（协议原文行号 + SCTK 行号）、修改点、
四条单测、b2 实机 4 次结果与日志路径、四态。本分支提交，不推送。
