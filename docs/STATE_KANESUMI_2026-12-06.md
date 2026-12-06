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

## 五、晚间收口（16:00~21:00，调度者 Claude）

「默认即优雅」这一轮的任务卡至此全部落地，`main` 从 `d97df9d` 推到 `ce382fe`。

| 卡 | 合入 | 验收（调度者复跑） |
|---|---|---|
| dg-4 | `dc9732f` | gallery 50、api_surface、clippy 163（基线 167，无新增）；四页快照已看图 |
| dg-5a | `226b3e9` | gallery 57、clippy 163、8 张快照、`Rect::new` 零命中；拆分按钮 / 颜色选择器已看图 |
| dg-5b | `1ce8788` | gallery 73、clippy 163、16 张快照；列表 / 网格 / 导航三页已看图 |
| dg-5c | `6c58df7` | gallery 87、clippy 163、16 张快照；扩展器 / 工具提示已看图 |
| dg-5d | `ce382fe` | gallery 106、clippy exit 0（163 告警，无新增）、18 张快照；表格 / 头像 / 亚克力已看图 |
| tb-2 | Kanesumi `d2fd032` + Ether `ac1fbcab` | 合成器 `cargo test -p ether --lib` 603、harness 329、api_surface 全过；Ether 延伸截图与 KWin 未延伸截图已看 |

- dg-4 与 pf-1 / pf-3 / ic-1a 在 `shell.rs` 有交叉：合并时保留两边（驱动段 + 建议弹层清理、外观包 apply + 图标来源钉位、共享主题句柄）。
- tb-2 为验收门 cherry-pick 了 `origin/night/n1113-notify-wire` 的 `635d7b57`（合成器拆 lib 目标）；`lib.rs` 是纯搬移，`main.rs` 只剩 `ether::run()`，合并后复跑 603 项确认。
- Kanesumi 子模块分支在 Ether 工作树里是独立克隆，合并前需 `git fetch <worktree>/shared/kanesumi oc/tb-2:oc/tb-2`；下次派跨仓件先记这一条。
- Ether 子模块指针：Kanesumi `d2fd032`、ether-theme `5e93c30`（Ether `ac1fbcab`）；dg-5d 后又抬到 `ce382fe`。

## 六、待用户裁（不阻塞，均已有登记）

1. **V34**：ListView / GridView 的 Entrance 在增量合成下丢首批 realize 项（首帧卡片为空）。dg-5b 页面用 `with_entrance(false)` 规避，控件未修；建议单开 dc 卡。
2. **V39 / V40 / V41**：Expander 收起态几何、InfoBadge Icon 态超 MaxHeight、InfoBar 操作键无事件。
3. **V44 / V45**：V45 是 PersonPicture 角标在右上并出圆（WinUI 应在右下），影响所有宿主，建议先修；V44 是 `arrange` 同步 `viewport`。
4. **弹层首开 13 ms**（每次重建 renderer）是否单开卡做池化。
5. **ic-1 的 7 枚弱图标**是否重画：`format-text-underline`、`folder-sync`、`system-switch-user`、`edit-comment`、`document-encrypted`、`media-playlist-repeat-song`、`view-calendar-week`。
6. **目录图标语义**：`下拉框` / `下拉按钮` 同为圆圈下箭头，`状态栏` 用无线信号图，需重选 Symbol。
7. **卡片尺寸 T86**（320×96 / 步进 332×108）是否转正；dg-5a 的 `status` 口径（日历两项 + table 标 New）是否按「约两个月内算近期」。
