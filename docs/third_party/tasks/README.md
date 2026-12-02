# 第三方可用化 · 任务队列（2026-11-28 立）

> 架构与规则：`../ARCHITECTURE.md`（下称「架构」）。路线：`../../THIRD_PARTY_PLAN.md`。
> 本页只写**所有任务书共用的规矩**与**队列顺序**；每张书只写自己特有的内容。

## 公共规矩（每张书都适用，书里不再重复）

**范围**
- 只在 **Kanesumi 独立检出**里改，分支 `tp/<任务 id>`，从 `main` 拉出（tp-a1 从 `wip/p0-csd-model` 拉）。
  不改 Ether 主仓、不动子模块指针、不推送、不清理别人的现场。
- 只改书里「允许改动」列出的路径；范围外发现的问题写进报告，不顺手修。
- 不新增依赖；书里写明允许的除外。已固定的版本不升级。
- 注释用中文、写 why，交叉引用写 `参 <doc> §<节>`；`Metro*` 标识符不改名。

**接口**
- 新增 / 改动公共项照架构 §6；报告里必须附「新增公共项清单」。
- 跑 `cargo test -p kanesumi-element --test api_surface`；红了按 `docs/API_STABILITY.md` §四 处理，
  重新生成的快照 diff 逐行贴进报告。

**测试**
- 测试红了只修代码：不删测试、不改断言、不放宽阈值、不改夹具。缺陷修复带能抓住原缺陷的回归测试。
- 临时取的数值登记进 `docs/CANON_VS_TEMPORARY.md`，写明出处与「何时定稿」。

**环境**
- Windows：只允许书里标「Windows 可做」的跨平台 crate 测试，命令前缀 `CARGO_TARGET_DIR=D:/kanesumi-target`；
  需要用户先在 Claude Code `/permissions` 放行 `Bash(CARGO_TARGET_DIR=D:/kanesumi-target cargo test:*)` 与
  `Bash(CARGO_TARGET_DIR=D:/kanesumi-target cargo clippy:*)` 两条（只放行这两种）。派的是别家工人时按其工具的放行方式照此范围设。
- Linux（t14p）：`export PATH=$HOME/.cargo/bin:$PATH`，独立 target 目录；诊断写 `~/.local/state/…`，不写 `/tmp`。
- 装系统软件包、用真机会话、消耗配额的操作：先停下问用户。

**报告**（交件时写进分支的 `docs/third_party/reports/<id>.md`）
1. 结论一句话。2. 每条验收命令原样 + 退出码 + 汇总行。3. 改了哪些文件；新增公共项清单。
4. 未做 / 未验证的部分，按 ✅ 实测通过 / ⚠️ 只编译或没测 / ❌ 没做 分开写。5. 截图路径（如有）。
- 同一错误三次修不好：停手，写清卡在哪，交件。禁止把「编译通过」写成「通过」。

## 队列

> **2026-12-02 起多 agent 四道并行：分支、独占文件、交件方式一律看 [BRANCHES.md](BRANCHES.md)。**
> 下面 A / B 两波表是历史队列（除 a7 外已全部合入），新书（b6b / b1b / b2b / b5b / a2b / c3b / c3c / a8 / c4 / d1–d4）只登记在 BRANCHES.md。

依赖列出现的任务必须先合入。「可并行」= 与同波其他书不碰同一文件。

### A 波 · P0 脱离 Ether 运行

| id | 内容 | 依赖 | 机器 | 可并行 |
|---|---|---|---|---|
| [tp-a0](tp-a0-coupling-census.md) | Ether 耦合点普查（只读） | — | Windows | ✓ |
| [tp-a1](tp-a1-csd-model.md) | 自绘外框模型：编过、补测、出快照 | — | Windows / Linux | ✓ |
| [tp-a2](tp-a2-csd-wire.md) | 自绘外框接线（子表面、移动 / 缩放请求） | a1 | Linux | — |
| [tp-a3](tp-a3-window-state-api.md) | 窗口状态 API（最大化 / 最小化 / 全屏 / 标题） | a2 | Linux | — |
| [tp-a4](tp-a4-portal-settings.md) | portal 外观设置与来源优先级 | b0 | Linux | ✓ |
| [tp-a5](tp-a5-gpu-fallback.md) | 普通窗口 GPU 失败时退到 CPU | — | Linux | ✓ |
| [tp-a6](tp-a6-env-decouple.md) | 按普查落实解耦 + `Capabilities` | a0 | Linux | 与 a2 错开 platform.rs |
| [tp-a7](tp-a7-cross-de-gate.md) | 跨桌面验收门（截图 + 帧耗时） | a2、a4 | Linux | ✓ |

### B 波 · P1 标准对接

| id | 内容 | 依赖 | 机器 |
|---|---|---|---|
| [tp-b0](tp-b0-platform-crate.md) | 新建 `kanesumi-platform`：线程、请求 / 事件、不可用语义 | — | Windows |
| [tp-b1](tp-b1-clipboard.md) | 剪贴板 + 主选区，接入文本框 | a6 | Linux |
| [tp-b2](tp-b2-dnd.md) | 拖放（应用内 + 跨应用） | b1 | Linux |
| [tp-b3](tp-b3-cursor-shape.md) | 光标形状（cursor-shape-v1 + Xcursor 退化） | a2 | Linux |
| [tp-b4](tp-b4-icon-theme.md) | freedesktop 图标主题查找 | b0 | Windows |
| [tp-b5](tp-b5-app-lifecycle.md) | 单实例、D-Bus 激活、打开文件、xdg-activation | b0 | Linux |
| [tp-b6](tp-b6-portals.md) | portal 文件选择 / 打开 URL | b0 | Linux |
| [tp-b7](tp-b7-notify-client.md) | 通知客户端 | b0 | Linux |
| [tp-b8](tp-b8-app-settings.md) | 应用设置持久化（QSettings 级） | b0 | Windows |
| [tp-b9](tp-b9-settings-defaults.md) | 应用设置的系统默认层、合并落盘、外部重读（KConfig 语义） | b8 | Windows / Linux |

### C 波 · P2 文本、D 波 · P3 发布

只立项、未成书：A、B 两波的接口定型后才能写准。条目与成书条件见 [LATER.md](LATER.md)。

## 建议派工顺序

第一批（互不依赖，可同时派）：**a0、a1、b0、a5**。其中 a0、a1、b0 在 Windows 上就能做（a1 需先放行权限）。
第二批：a2（等 a1）、a6（等 a0）、a4 / b4 / b8（等 b0）。第三批：其余。
a2、a3、a6、b1、b3 都要改 `kanesumi-harness/src/platform.rs`，**同一时间只派一个**，避免合并冲突。

## 执行现状（2026-12-02）

**已完成（全部合入 main）**：a0–a6（a2 实机项见下）、b0 / b1 文本 / b3 / b4 / b6 / b7 / b8 / b9、
c3 富文本、e1 组件对照。今日提交：剪贴板协议 `9293519`、富文本 `b3cc3de`/`ad9b8d0`、
通知 `11e3e82`、门户 `0b3abf6`、文本框剪贴板 `d3a28c3`。

**仍欠**：a2 拖动 / 缩放系统级注入实拍与 GNOME/weston；a7 跨桌面门；b1 主选区 / 图片 /
`text/uri-list`；b2 拖放；b5 生命周期；b6 取消 / 父窗口导出 / 真机弹窗；c3 斜体等与 GTK/Qt 对拍；P3 发布。

**门**：canvas 143、render 55、controls 1072、element 146、harness 274/1（既有 font_mmap）、
platform 49/1 ignored、gallery 49、api_surface 1 全过；本轮改动 crate 的 clippy 无新增告警。

---

## 历史快照（2026-11-29，转移至远端时）

**已完成（全部合入 main）**：tp-a0（普查 dd43d5c）、tp-a1（CSD 模型 cec7790，快照在 `D:/kanesumi-target/chrome-snapshots/`）、tp-b0（平台骨架 32e56d7）、tp-b4（图标查找 0b8bc6a）、tp-b8（设置持久化 ac8ea7f）。**tp-b0 交付时的 Linux 编译缺口**（`linux_backend.rs` 缺 PlatformError 导入）已修（9decef2）。

**Linux 门全绿（2026-11-28，e495 真机 / Debian 13 · rustc 1.95.0）**：platform 14+18+7、cli 8、harness 250、element 100、gallery 42 全过；platform 与 harness `clippy --all-targets` 零错误。b0/b4/b8 报告已回填真机结果（21666fb）。b4 三主题真机路径表见其报告（Adwaita 降级路径正确、Ether 主题全命中、Breeze 未装）。

**进行中**：tp-a2（自绘外框接线）代码与三条门在 `tp/a2` 分支（5c68dae）全绿，**weston 实机验收未做**（e495 已装 weston 14.0.2 未跑），未过实机门不合 main。

**已交件待合（本地分支）**：tp-a5（GPU 失败退 CPU）在 `tp/a5`；harness 单线程 250 绿（唯一失败是既有 font_mmap 路径），实机证据 `~/.local/state/ether/a5-2026-11-30/`，报告 `reports/tp-a5.md`。tp-a6（环境解耦 + Capabilities）在 `tp/a6`；空 HOME + labwc headless 脚本通过，报告 `reports/tp-a6.md`。

**剩余队列**（按依赖与 platform.rs 独占约束，同一时间只动一个）：a4 / b5 / b6 / b7（依赖已满足）、a3 / b3（等 a2 合入）、b1 / b2、a7（跨桌面验收门）。a2 的 weston 实机项与 a7 归并考虑。

**范围外发现**（tp-a2 报告详列，待调度者定夺）：font_mmap 测试与 poppler-data 符号链接判定不一致；errors.rs 测试并行互踩共享日志；Linux 下非 Linux 兜底项缺 cfg 门出死代码告警。

**机器交接**：e495（`ssh e495` 经 IPv6 链路本地 `fe80::fa75:a4ff:fe3c:be1b%4` 直连，不经跳板）已建完整离线构建环境：rustc/cargo 1.95.0、gcc 14.2、wayland/xkbcommon/gbm/drm 开发库、324 crate vendor（`~/kit/vendor`）、kanesumi clone（`~/projects/kanesumi`，tp/a2）。cargo 全局 vendor 配置在 `~/.cargo/config.toml`（离线源替换）。下一会话若在 t14p 续做，直接 fetch 本远端即可；t14p 若需复刻 e495 的离线能力，vendor 目录在 e495 `~/kit/vendor`（约 550MB）。
