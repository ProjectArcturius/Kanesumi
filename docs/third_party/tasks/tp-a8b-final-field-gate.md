# tp-a8b：发布前整套实机门复跑（只交证据）

公共规矩见 `README.md`；分支 `tp/a8b`，L3。**在 tp-g2b 合入后的 `main` 上开工**，这样跑的是 0.1.0 的最终代码。

## 为什么

第三轮合入了九张书，但 a7（四合成器门）和 a8（实机补验）最后一次全量跑是在 12-02。中间有两件事还没复核：

- tp-b1b §5.2 修了「GTK4 第二次写主选区读回为空」，**合入后没有复跑**（STATE 12-03 §四）；
- a2d 整窗化、b5 触摸、b3 快捷键都改了 `tree_host.rs` 的输入与坐标路径，a7 截图门没有在合入后的代码上重跑。

## 做什么

1. release 构建 gallery（独立 `CARGO_TARGET_DIR`），记录 commit 号。
2. 依次跑：
   - `bash scripts/cross_de_gate.sh <OUT>/a7` + `python3 scripts/cross_de_gate.py <OUT>/a7`；
   - `bash scripts/field/run_all.sh <OUT>/a8`（全量，不加 `--only`）。
   `<OUT>` 用 `~/.local/state/kanesumi-live/a8b-<日期>/`。
3. 与 12-02 的 `tp-a7.md` / `tp-a8.md` 结果逐项对照，列出「原 ❌ → 现」「原 ✅ → 现」两张表；`b1-primary-second-write` 单独写结论。
4. 发现新的 ❌：**不在本书里修**。每条写清复现命令、日志路径、可能涉及的提交，交调度者开修复书。

## 不做什么

- 不改 `scripts/` 以外的任何文件；脚本本身有缺陷也只报告（除非是本机路径一类的环境适配，改了要写进报告）。
- 不碰真实会话：照 `run_all.sh` 头部纪律，合成器一律无头，不用 ydotool。
- mutter 截图通道、Qt Gallery 可执行文件这两项已知缺口不在本书范围，结果照旧标 skip 并写原因。

## 允许改动

`scripts/field/**`（仅环境适配）、`docs/third_party/reports/tp-a8b.md`。

## 验收

```text
bash scripts/cross_de_gate.sh <OUT>/a7 && python3 scripts/cross_de_gate.py <OUT>/a7
bash scripts/field/run_all.sh <OUT>/a8
```

报告 `docs/third_party/reports/tp-a8b.md`：commit 号、两条命令原样 + 退出码 + 汇总行、对照表、全部截图路径、新 ❌ 清单。
**调度者亲自看图**；无头结果只能写「在 mutter / KWin 无头模式下」。
