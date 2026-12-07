# pf-6 · 导航转场的 GPU 成本

上位：`docs/elegance/reports/pf-real-1207.md`（真机判门第 6 项）。分支 `oc/pf-6`。前置：pf-4 / pf-5 已合入。

## 现象（真机，release，t14p 120 Hz）

- 导航转场 GPU p99 **6.23 ms**（p50 3.02 / p95 5.17 / max 6.50），目标 ≤ 4。
- 同一次运行里滚动 2.35、悬停 3.47、弹层 3.96 都在预算内；导航 CPU p99 3.78（≤ 4 ✅）、
  首帧 total 最大 4.02（≤ 8.3 ✅）、漏帧 0%。
- 也就是说：**CPU 侧已经够了，多出来的是 GPU / 合成侧**。

## 做什么

1. **先定性**：用 `KANESUMI_FRAME_PHASES=1` 与 GPU 计时，把导航段每帧拆成
   「scene 纹理上传 / 图层提交 / 合成器重合成」，判断 6.23 ms 里哪一段占大头。至少回答：
   - 转场期间是否每帧重传整页纹理（而不是只传 damage 区）；
   - 转场是否让合成器每帧重合成整窗（全屏 damage）；
   - 图层动画（`ether_composition_v1`）是否在转场期间多走一次全屏 blit。
2. 按定性择用（可组合）：只上传 damage 区；转场期间复用上一帧纹理、只更新位移/透明度；
   把整页首帧的上传与转场首帧错开一帧（不得改变终态视觉）。
3. 目标（真机，由调度者判）：导航段 GPU p99 ≤ 4 ms，CPU p99 不劣于 3.78 ms，漏帧仍 0%。

## 禁止

- 不改视觉终态：13 个分类页转场结束后各一张 2× 截图，改前 / 改后逐字节一致。
- 不以关闭 / 缩短转场、跳过动画、减少内容求达标。
- 不改既有测试断言；不新增依赖；不关检查求绿。

## 验收

- `cargo test -p kanesumi-harness -- --test-threads=1`
- `cargo test -p kanesumi-gallery`
- `bash scripts/perf/gate.sh pf-6 --headless` 退出 0
- 真机判门由调度者跑：`bash scripts/perf/gate.sh real-pf6 --judge`，看第 6 项
- 报告 `docs/elegance/reports/pf-6.md`：拆段表、改法与表的对应、改前 / 改后真机数字、
  13 页截图逐像素结果。
