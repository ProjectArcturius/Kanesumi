# pf-1 · 性能闸门：可复现的驱动、汇总与硬指标

上位：`docs/elegance/reports/perf-1206.md`（12-06 复核）。分支 `oc/pf-1`。与 pf-2 并行。
用户裁定 2026-12-06：**一律按 release 量与判**，debug 不作任何性能结论；性能要做到极致。

## 为什么

12-06 复核时量不到交互：`KANESUMI_GALLERY_DRIVE=scroll` 在新外壳上失效（指针落点 (22%, 82%) 全屏时不在可滚区域；
驱动靠帧推进，空闲后不再 tick，进程不按时退出），导航、悬停、弹层都只能靠人手点。没有可复现的数字，优化就是盲改。

## 做什么

1. **驱动钩子**（`kanesumi-gallery/src/env.rs` + `shell.rs`，沿用 `KANESUMI_GALLERY_DRIVE`，值可组合，逗号分隔）：
   - `scroll`：修好。滚动目标取**当前页第一个可滚动容器**的中心（不是窗口比例坐标）；页内容不足一屏时先切到
     `items-repeater` 页并保证示例里真有行（12-06 全屏截图里该示例区整块黑、没有行，先查清是不是驱动问题，
     不是就在报告里单列，不在本卡修视觉）。
   - `hover`：指针沿侧栏逐项、再沿内容区控件逐个停 120 ms。
   - `nav`：依次点侧栏 13 个分类 + 返回，每页停 400 ms（包含转场）。
   - `popup`：在 ComboBox / 菜单 / 浮出控件页各开关一次。
   - 驱动期间 App 必须持续请求 tick（`needs_redraw` 或定时器唤醒），**驱动结束 + 1.5 s 进程自行退出 0**。
2. **汇总工具** `scripts/perf/summarize.py`（只用 Python 标准库）：读 `ether-harness-frames.log`，按驱动段分组
   输出 p50 / p95 / p99 / max 的 `total / scene / encode / submit / gpu`，**漏帧率**（> 1000/hz ms 的帧占比，hz 取
   pacing 日志）、`dmg_pct` 中位数、表面列表（含 `layer*` 子表面出现次数与其光栅耗时）。驱动段边界由 gallery
   往 frames 日志写的标记行给出（`# drive=<段名> begin/end`）。
3. **一键脚本** `scripts/perf/gate.sh <标签>`：release 构建 → 全屏启动 → `scroll,hover,nav,popup` 全驱动 →
   汇总写 `~/.local/state/kanesumi/perf/<日期>-<标签>/summary.md`（原始日志同目录）。参数 `--headless` 走隔离的
   无头会话（隔离 HOME / XDG_RUNTIME_DIR / D-Bus，**不得连用户的 wayland-1**）；不带参数时连当前会话（调度者在 t14p 真机用）。
4. **基线**：在 `--headless` 下跑一次，报告里贴 summary 表。

## 硬指标（判门，release，t14p 3072x1920@120 Hz 缩放 2，由调度者在真机判）

| 场景 | 指标 | 目标 |
|---|---|---|
| 悬停 / 滚动 / 导航转场 | 每帧 CPU（scene+encode+submit）p99 | ≤ 4 ms |
| 同上 | GPU p99 | ≤ 4 ms |
| 同上 | 漏帧率（> 8.33 ms） | < 1% |
| 悬停 | `dmg_pct` 中位数 | < 10% |
| 点侧栏 → 新页首帧 | total | ≤ 8.3 ms |
| 任何非 Ether 合成器 | CPU 光栅的整页 `layer*` 子表面 | 0 次 |
| 静置 10 s | 出帧数 / CPU | 0 / 0% |

本卡只建闸门并给基线，**不要求**达标；达标由 pf-2 / pf-3 负责。

## 禁止

- 不改任何控件、渲染器、harness 行为（只读 harness 日志格式；需要新标记行就在 gallery 侧写）。
- 不用 `sleep` 当同步；驱动按帧时钟推进。不编数：量不到的项写「未量」。
- 不新增依赖。

## 验收

- `cargo test -p kanesumi-gallery`
- `python3 scripts/perf/summarize.py --self-test`（内置一份小样本日志，断言分位数与漏帧率算对）
- `bash scripts/perf/gate.sh baseline --headless` 退出 0，且 summary 里四个驱动段都有帧
- 报告 `docs/elegance/reports/pf-1.md`：基线表 + 前三名热点（带日志行）
