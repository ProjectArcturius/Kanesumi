# Kanesumi 第三方可用化 · 状态（2026-12-03）

> 上位：`docs/THIRD_PARTY_PLAN.md`（P0–P3）、`docs/ROADMAP_ACTIVE_2026-12-01.md`。
> 前一份：`STATE_KANESUMI_2026-12-02.md`。细则见 `docs/third_party/reports/`。

## 一、今日合入（`main`）

12-02 晚四道并行分支（`docs/third_party/tasks/BRANCHES.md`）全部合入：

| 道 | 分支 | 合入提交 | 内容 |
|---|---|---|---|
| L1 平台 | `tp/b6b` → `tp/b1b` → `tp/b2b` | `1c3f7ea` | 门户取消 / 非阻塞 / 父窗口导出；剪贴板五 MIME / uri-list / 图片 / 选择事件；拖放图标 / Ask / 浮层 |
| L2 文本 | `tp/c3b` → `tp/c3c` | `8f3e33c` | 富文本斜体 / 删除线 / 高亮 / 行内代码；跨 run 选区、复制、链接键盘焦点 |
| L3 跨桌面 | `tp/a7` → `tp/a8` → `tp/c4` | `b55bb3f` | 四合成器验收门；实机补验清单；文字栅格三方对拍 |
| L4 发布 | `tp/d4` → `tp/d2` → `tp/d1` | `783cac4` | 公共面冻结评审；`kanesumi-runtime` 配方；发布清单 / MSRV / dry-run |

另：`dce19c9` 把主选区取消判断改成匹配守卫，消掉合入后的 `collapsible_match`。

当天续做并合入：

| 提交 | 内容 | 边界 |
|---|---|---|
| `1514073` | tp-b5b：`ActivateAction` 分发、发起方令牌 API、`kanesumi entry` 入口文件 | 多窗口定向激活未做；令牌申请未做端到端演示 |
| `92ae419` | tp-a2b：CSD 四块子表面走 viewporter 分数倍率 + 设备像素吸附 | 1.5× 无头实测；倍率热切换与真机 KWin/mutter 截图未做 |
| `1e4bc68` | tp-d4-final：公共面冻结评审第二轮 | 29 条仅 2 条清零、24 条仍在；清单未清零，不得进 d1 dry-run |
| `f10ce29` | tp-x1：事件枚举 NE、`AcquireOutcome` Debug、外壳注入点 `doc(hidden)`、架构发布名单对齐 | API 快照 diff 为空（扫描器不识别属性）；Ether 三处穷举补通配 |
| `ac3eaff` | tp-a2c：configure 按主表面尺寸解释、窗口几何取主表面框 | sway 连续缩放不再坍缩；标题栏落在窗口盒外，结构修法待拍板 |
| `13cf347` | tp-d3：第三方应用模板 + 入门指南 | 仓外冷编；sway / weston / KWin 首屏与判门通过；仅以 patch 模拟已发布 |
| `7539752` | tp-x2：句柄字段私有化（RequestId / LayerId）、CanvasV2 内部化、富文本输出结构 NE、testing 模块 doc(hidden)、API_STABILITY 补 platform 与第三方类型责任 | F10–F12 / F14 / N3 关闭；F3 / F4 / F15 / F16 等结构性项未动 |

## 二、门（合并后实测）

| 命令 | 结果 |
|---|---|
| `cargo check --workspace`（Kanesumi） | 0 |
| `cargo test --workspace -- --test-threads=1` | 全绿（0 failed） |
| `cargo run -p kanesumi-element --example api_surface` | 与 `docs/API_SURFACE.txt` 逐字节一致（2531 行） |
| `cargo clippy --workspace --all-targets` | 无新增错误；余量为存量告警 |
| Ether `cargo check -p ether -p ether-settings -p ether-launcher -p ether-librarian -p ether-ceyboard -p ether-sysstate` | 0 |

Ether 集成：Sokuou 抬到 `v1.0.0`，根 `Cargo.toml` 的失效 git patch 改为
`[patch.crates-io] sokuou = { path = "shared/sokuou" }`（tp-d1 §五 B2）；`Cargo.lock` 只剩
`sokuou 1.0.0` 一份。

## 三、未收口

- **a8 实机缺陷（产品代码，未修）**：sway 右下角连续缩放坍缩（960×600 → 393×29 / 1×1）；GTK4 第二次写主选区读回为空
  （后者已由 `tp-b1b` §5.2 修复，合入后待复跑确认）。
- **c4 文字偏淡**：根因是覆盖率线性光混合后 sRGB 编码；方案与代价在报告 §7，等用户选。
- **待拍板**：CSD 主表面整窗化（`task/LATER.md`，tp-a2c §8）——当前几何只含主表面，标题栏在盒外；
  c4 的文字偏淡修法（线性光混合，报告 §7 给方案与代价）。
- **冻结未过**：tp-d4-final 清单经 x1 / x2 已关 F5 / F6 / F7 / F10 / F11 / F12 / F14 / N1 / N2 / N3，
  仍有 F3 / F4（扫描覆盖）、F8 / F9（Action / props 形态）、F15 / F16 / F17 / F18（临时值与命名）、
  F19 / F20 / F21（模块与 NE 面）、F22 / F23 / F24 / F25 / F26 / F28 等结构性项。d4 的 B1（canvas 包外资产）与
  B3（structure / render 结构收敛）仍阻塞 canvas 及下游上传。d1 dry-run 在清单清零或用户豁免前不得开。
- **发布未闭环**：10 个 crate 尚未上 crates.io，tp-d3 模板用 `[patch.crates-io]` 模拟；`kanesumi-runtime`
  未装包验证（D-Bus / deb 未跑）。
- **b5b 尾巴**：多窗口定向激活未做；令牌申请未做端到端演示。
- **Ether 侧**：DnD 图标合成未做（`ClientDndGrabHandler::started` 未保存 icon）；Ether launcher 两个
  transcript 用例的红与本次合入无关——golden 记录于旧暗色 / 青色主题，用例读真实
  `~/.config/ether/theme.toml`，主题一换就红（测试隔离缺陷，另立任务）。
