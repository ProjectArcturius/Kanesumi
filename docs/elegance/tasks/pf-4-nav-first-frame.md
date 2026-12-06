# pf-4 · 导航新页首帧

上位：`docs/elegance/reports/pf-real-1206.md`（12-06 真机判门）。分支 `oc/pf-4`。前置：无（pf-1~3 已合入）。
用户裁定 2026-12-06：一律 release 量与判；性能做到极致。

## 现象（真机，release，t14p 3072×1920@120 Hz ×2）

- 导航段每帧 CPU p99 **33.53 ms**（目标 ≤ 4），漏帧 **35.71%**（目标 < 1%）。
- 点侧栏 → 新页首帧 13 次中 5 次超 8.3 ms：basic-input **36.80**（首次导航）/ dialogs-flyouts 13.45 /
  layout 12.40 / motion 9.00 / date-time 8.34。
- 慢帧 encode / submit ≤ 2.4 ms，时间在 scene：basic-input paint 25.81 + arrange 7.37，本帧上传字形 137 枚。

## 做什么

1. **先定性，再动手**：用 `KANESUMI_PAINT_TRACE=1`（逐节点 ≥ 1 ms 的 paint）与 `KANESUMI_FRAME_PHASES=1`
   跑 `gate.sh pf-4-before --headless`，把五个超标页的慢节点列成表（类型 / 矩形 / ms / 文字还是图标还是容器）。
   arrange 7.37 ms 同样拆到节点。报告里先给这张表，再写改法，改法必须对得上表里的大头。
2. **新页首帧不做冷成本**。按第 1 步的定性择用（可组合）：
   - 字形 / 文字整形 / 图标在空闲帧或后台线程预热（pf-3 的 `prewarm` 只在首帧前覆盖首页与侧栏；
     这里是运行时、按「下一批可能进入的页」预热，不阻塞当前帧）；
   - 新页整页 paint 不压进转场首帧：首帧先出已就绪部分，其余按帧分批（终态视觉不变，见「禁止」）；
   - 查清 arrange 为何随页面线性增长（是否整树重排而非只排新页）。
   如需 harness / element 新 API，加在框架层并照 WinUI 命名，Gallery 只调用。
3. **目标**（真机，由调度者判）：导航段每帧 CPU p99 ≤ 4 ms、漏帧 < 1%，13 次导航首帧全部 ≤ 8.3 ms；
   headless 改前 / 改后同一闸门给数字。

## 禁止

- 不改视觉终态：13 个分类页改前改后各出一张 2x 截图（转场结束后稳态），逐像素一致。
- 不以关闭 / 缩短转场、跳过 Entrance、降低内容（少画项）求达标。
- 不改既有测试断言；不新增依赖；不关检查求绿。

## 验收

- `cargo test -p kanesumi-element`
- `cargo test -p kanesumi-harness -- --test-threads=1`
- `cargo test -p kanesumi-gallery`
- `bash scripts/perf/gate.sh pf-4 --headless` 退出 0
- 报告 `docs/elegance/reports/pf-4.md`：第 1 步慢节点表、改法与表的对应、改前 / 改后数字（同机同闸门）、13 页截图逐像素比对结果。
