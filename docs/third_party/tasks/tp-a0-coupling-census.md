# tp-a0：Ether 耦合点普查（只读）

公共规矩见 `README.md`。本书**只盘点、不改代码**，Windows 可做。

## 为什么

第三方应用只依赖 Kanesumi，不依赖 Ether（`THIRD_PARTY_PLAN.md` §〇-4）。但 Kanesumi 里散着 Ether 的
环境变量、配置路径、D-Bus 名字、私有协议与资源路径。不先列全，tp-a6 只能边改边发现。
已知线索（调度者 2026-11-28 粗扫）：`ETHER_ROLE`、`ETHER_THEME_CONFIG`、`ETHER_INPUT_CONFIG`、
`ETHER_DMABUF*`、`ETHER_REFRESH_HZ`、`ETHER_DECODE_CACHE_MB`、`~/.config/ether/theme.toml`、
诊断日志 `~/.local/state/ether/`（`kanesumi-harness/src/perf.rs:470`）、私有协议 `ether_composition_v1`、
`kanesumi-canvas/src/text.rs` 与 `kanesumi-core/src/accent.rs` 里的 Ether 路径。**这不是全集。**

## 做什么

在 Kanesumi 仓根对生产代码（不含 `tests/`、`examples/`、`target/`）检索以下六类，每一处都要落表：

1. 环境变量：`ETHER_`、`KANESUMI_` 前缀，以及读取 `XDG_*` 的地方。
2. 文件路径：含 `ether` 的路径字面量、`.config`、`.local/state`、`/usr/share`。
3. D-Bus：服务名、对象路径、接口名（`org.ether.*` 以及第三方桌面会有的 `org.freedesktop.*`、`org.kde.*`）。
4. Wayland 协议：每个 `globals.bind` 的协议名、是否必需（缺失时报错退出还是降级）。
5. 资源：字体、图标、字形资源、壁纸的查找方式与来源。
6. 行为假设：只在 Ether 上成立的假设（例：合成器会画 SSD、TopBar 承载全局菜单、layer-shell 必有）。

## 交付

`docs/third_party/reports/tp-a0.md`，一张总表，列：

| 编号 | 类别 | 位置（`路径:行`） | 是什么 | 在 GNOME / KDE 上的现状 | 建议处理（取架构 §2/§3 的哪条） | 归哪张任务 |

「现状」凡是推断而非实测的，写「推断」。「建议处理」只能从这几种里选：保留（Ether 专用、已有退化）/
改走能力探测（架构 §2）/ 改走来源优先级（架构 §3）/ 改诊断路径（架构 §3）/ 需要调度者裁定（写明问题）。

表后附：每类条目计数；与 Ether 仓普查（`docs/research/consolidation_2026-11/kanesumi_census.md`）
有出入的地方单列。

## 允许改动

只新增 `docs/third_party/reports/tp-a0.md`。

## 验收

- 表里每一行的 `路径:行` 在 `main` 上打开都能对上（调度者抽查 15 行）。
- 每类都写出实际跑过的检索命令（`rg` 原样），零命中也要写。
- 没有「建议处理」为空的行。
