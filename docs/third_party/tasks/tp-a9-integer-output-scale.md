# tp-a9：harness 采纳整数输出倍率

公共规矩见 `README.md`；分支 `tp/a9`，自 `origin/main` 拉出。L1 平台道（排在 tp-a2d 之前）。Linux。

## 为什么

`reports/tp-c4.md` §8 记了一个产品缺陷：无头 sway 设 `scale 2` 时，harness 日志是
`harness 主表面：逻辑 1000x760，scale 1，buffer 物理 1000x760`，也就是仍按 1× 光栅，由合成器放大
（截图里每个 2×2 块 100% 同色）；同一会话里 GTK 和 Qt 都是真 2×。这条缺陷当时没进 STATE，也没有书。
tp-a2b（12-03 合入，CSD 子表面分数倍率）在它之后，**是否已经顺带修好不知道**。

## 做什么

1. 先在当前 `main` 上复现：无头 sway `output HEADLESS-1 scale 2`，跑 gallery，抓日志和整屏截图，
   算 2×2 块同色率（c4 的 `metrics.json` → `scale_probe` 同一算法）。**已经是真 2× → 在报告里给出证据后结束本书，不改代码。**
2. 仍是 1× → 查 `kanesumi-harness/src/platform.rs` 的倍率来源：`wl_surface.preferred_buffer_scale`（wl_compositor v6）、
   `wl_output.scale` + `wl_surface.enter`、`wp_fractional_scale_v1.preferred_scale` 三条路径分别是否接了、优先级是否对。
   sway 在整数倍率下是否发 fractional-scale 事件，以抓到的 `WAYLAND_DEBUG=1` 为准，不凭记忆。
3. 修正后，整数倍率走 `set_buffer_scale`，分数倍率走 viewporter；两条路径在倍率热切换（`output scale 1` ↔ `2` ↔ `1.5`）时
   都要重新出缓冲区，不残留旧尺寸。
4. 加回归测试：倍率来源选择逻辑抽成纯函数，覆盖「只有 output scale」「有 preferred_buffer_scale」「有 fractional」「热切换」。

## 不做什么

- 不改 CSD 子表面结构（tp-a2d 会改）；只保证主表面倍率正确，子表面沿用 a2b 现状。
- 不改文字光栅（tp-c4b）。

## 允许改动

`kanesumi-harness/src/{platform.rs,platform/**}`、`docs/third_party/reports/tp-a9.md`。

## 验收

```text
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo clippy -p kanesumi-harness --all-targets
# 无头 sway：scale 1 / 2 / 1.5 各截一张整屏，日志里 harness 主表面行原样贴出
```

判据：`scale 2` 下 2×2 块同色率与 GTK 同量级（c4 里 GTK 是真 2×，可以用同一脚本对拍）；热切换后日志里的
buffer 物理尺寸跟着变。截图亲自看过；四态分开写。
