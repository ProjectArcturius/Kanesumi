# tp-a7：跨桌面验收门（截图 + 帧耗时）

公共规矩见 `README.md`。依赖 tp-a2、tp-a4 合入（2026-12-02 已满足）。Linux。**要装软件包，开工前先问用户。**
分支与独占见 `BRANCHES.md`（L3 第 1 张，分支 `tp/a7`）。

## 为什么

用户要求 Kanesumi 应用在其他桌面上正常运行，并问过「在其他平台上图形性能如何」。截至 2026-11-28，
KWin、mutter 上**一次都没测过**，没有数字。本书造一道可重复跑的门，同时产出第一份跨桌面性能数据。

## 做什么

1. **调研并定型四个合成器的无头 / 嵌套跑法**：KWin（`kwin_wayland --virtual` 一类）、mutter（`--headless` /
   `--nested` 一类）、weston（`--backend=headless`）、sway（`WLR_BACKENDS=headless`）。每个给出：所需软件包、
   启动命令、怎么拿截图（screencopy、合成器自带截图接口等）、怎么确认装饰模式（服务端 / 客户端）。
   **做不到无头截图的，写明原因，并给出用户在真会话里一次拍完的步骤清单**（照工作台「零交互、一次成型」）。
2. **脚本 `scripts/cross_de_gate.sh <输出目录>`**：对每个可用合成器，依次跑 gallery 的固定剧本——
   首屏、切深色（经 portal 或覆盖变量）、打开下拉菜单、悬停关闭键、最大化、缩放到 800×600——每步截图。
   剧本驱动方式先读 `kanesumi-harness/src/testing.rs`（`AppDriver`）与 gallery 现有示例，选能在外部合成器下复用的办法，
   报告写明选择理由。脚本另接受 `--app <二进制>`：换成任意 Kanesumi 应用跑同一套「首屏截图 + 帧耗时」
   （剧本步骤只对 gallery 生效，其他应用只截首屏），供 tp-d3 的仓外模板复用。
3. **帧耗时**：每个合成器下滚动长列表 10 秒，收集 harness 的 `ether-harness-perf.log`（tp-a6 之后在
   `~/.local/state/kanesumi/<app_id>/`）里 render / raster / commit 的 p50 / p95 / max；有 `wp_presentation` 的合成器
   再记呈现间隔与掉帧数。输出一张对照表：合成器 × 渲染路径（GPU / `KANESUMI_RENDERER=cpu`）× 倍率（1× / 2×）。
4. **判门**：`scripts/cross_de_gate.py <输出目录>` 读日志与截图清单，任何一步截图缺失、进程异常退出、
   或某合成器下 p95 超过同机 Ether 的 2 倍，就退出码非 0。阈值是临时值，登记进 `CANON_VS_TEMPORARY`。

## 允许改动

`scripts/` 下新增本书的脚本、`docs/third_party/reports/tp-a7.md`、`docs/CANON_VS_TEMPORARY.md`。
若剧本驱动需要 gallery 加一个启动参数，可改 `kanesumi-gallery/src/main.rs`，只增不改。

## 验收

```text
bash scripts/cross_de_gate.sh <持久输出目录>
python3 scripts/cross_de_gate.py <持久输出目录>
```

报告附：四个合成器各自的可用性结论、全部截图路径、帧耗时对照表、判门输出。
**调度者亲自看图**。工人不得写「在 GNOME / KDE 上正常」——无头结果只能写「在 mutter / KWin 无头模式下」。
