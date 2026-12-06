# Kanesumi 状态（2026-12-06）

> 前一份：`STATE_KANESUMI_2026-12-05.md`。裁定：Ether `docs/DECISIONS_2026-12-06.md` §1–§3。

## 一、今日完成

- 真机性能复核：12-05「很差」主因是 debug 构建；修 frame 回调停顿（`7acb970`）。报告 `docs/elegance/reports/perf-1206.md`。
- 立卡：pf-1 / pf-2 / pf-3（性能）、tb-2（Ether 标题栏延伸协议，待派）；tb-1 落实裁定 §3；Office 能力留口记 `DEFAULT_ELEGANCE_PLAN.md` §七。

## 二、进行中（t14p Arch，Saiku `opencode-go/deepseek-v4.1-flash` high，2026-12-06 12:2x 派出）

| 任务 | 工作树 / 分支 | 任务书 |
|---|---|---|
| pf-1 性能闸门 | `~/kt/pf-1` / `oc/pf-1` | `docs/elegance/tasks/pf-1-perf-gate.md` |
| pf-2 非 Ether 不 CPU 光栅图层 | `~/kt/pf-2` / `oc/pf-2` | `docs/elegance/tasks/pf-2-no-cpu-layers.md` |
| de-ap2f 外观包返修 | `~/kt/de-ap2f` / `oc/de-ap2f`（起点 `codex/gallery-win10` 5561db7） | `docs/elegance/tasks/de-ap2f-appearance-fix.md` |
| tb-1（排队） | de-ap2f 完成且验收不失败后自动建 `~/kt/tb-1` / `oc/tb-1` 并派 | `docs/elegance/tasks/tb-1-extend-titlebar.md` |

- 同机三件，超过 SAIKU.md「最多两件」：用户 12-06 明确要求全部派下。性能判门时须无工人负载（调度者在 review 后单独判）。
- 查看：在 Ether 仓 `python3 tools/dispatch/ad.py status <id>` / `report <id>`（直接 `saiku status` 读错状态目录）。
- tb-1 队列：脚本 `~/.local/state/kanesumi/queue-tb-1.sh`，日志 `~/.local/state/kanesumi/queue-tb-1.log`；de-ap2f 失败则不派、记日志等调度者。

## 三、完工后 review（调度者）

1. 四件逐件看 report、diff 与验收实录；de-ap2f / tb-1 变基到 main，`API_SURFACE.txt` 重生成。
2. 用 pf-1 的 `gate.sh` 在 t14p 真机（release，无工人负载）判 pf-2，并出基线对照。
3. 合入后派 pf-3；tb-1 合入后派 tb-2（需 Ether 侧工作树与能编合成器的机器）。
