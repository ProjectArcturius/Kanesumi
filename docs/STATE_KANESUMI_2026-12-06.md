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

## 四、下午收口（13:00~16:00，调度者 Claude 接手）

已合入并推送 `origin/main`（起点 `d97df9d`）：

| 卡 | 合入 | 验收（调度者复跑） |
|---|---|---|
| pf-2 | `28fdf08` | element / harness(309) / gallery 全绿；clippy 无新增 |
| pf-1 | `4f7ca0e` | gallery、`summarize.py --self-test`、`gate.sh baseline --headless` 全 exit 0 |
| pf-3 | `6107e25` | harness / gallery / `gate.sh pf-3` 全 exit 0；hover `dmg_pct` 从 100% 降到 7.39% |
| de-ap2f | `e69eccd` | harness 316、workspace、clippy（与 main 同基数）、api_surface 全过；报告由调度者代补（工人末步网络中断） |
| ic-1a | `477c234` | 同步幂等、workspace 2631 过、clippy 同基数；含 ether-theme 142 枚补画（`5e93c30`） |
| tb-1 | `37b5264` | harness 325、workspace、api_surface、clippy 同基数；1×/2× 截图已亲看 |

- de-a5 的 `ACCEPTANCE_UNFINISHED` 已由调度者补跑五条全绿（改动本就在 main，仅补验收）。
- `main` 上 `api_surface` 曾因 `7acb970` 漏快照而红，已重生成（`f2c74e0`）。
- Ether 子模块指针已抬到 Kanesumi `37b5264` / ether-theme `5e93c30`（Ether `7b782a17`）。

## 五、仍在跑 / 队列

| 卡 | 状态 | 备注 |
|---|---|---|
| dg-4 | 运行中 | 首页 / 全部控件 / 分类 / 搜索 / 设置页 |
| dg-5a | 运行中 | 基本输入四页 |
| dg-5b~d | 待派 | 每批串行，避免同文件冲突 |
| ic-1b~e | **已随 ic-1a 一并完成** | 工人一次画完 142 枚，ether-theme 四批报告在 `assets/ether-theme/docs/reports/` |
| tb-2 | 待派 | 等两个页面卡收口后单独开，需 Ether 工作树与合成器构建 |

- 未决（等用户）：ic-1 的 7 枚弱图标（`format-text-underline`、`folder-sync`、`system-switch-user`、
  `edit-comment`、`document-encrypted`、`media-playlist-repeat-song`、`view-calendar-week`）是否重画；
  弹层首开 13 ms（renderer 每次重建）是否单开一卡做池化。
