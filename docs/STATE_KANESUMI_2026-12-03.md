# Kanesumi 第三方可用化 · 状态（2026-12-03）

> 上位：`docs/THIRD_PARTY_PLAN.md`（P0–P3）、`docs/ROADMAP_ACTIVE_2026-12-01.md`。
> 前一份：`STATE_KANESUMI_2026-12-02.md`。细则见 `docs/third_party/reports/`。

## 〇-0、Windows 侧收口（2026-12-03 夜）

- **tp-g2a 完成**：取证 `docs/research/high_contrast/`（`f2bc326`）；正典 Ether `docs/KANESUMI_DESIGN.md` §Ⅵ 已定稿。
- **用户裁定**：§Ⅵ-6 七条按调度者建议定，记在 `THIRD_PARTY_PLAN.md` §〇-4 第 18 条。第 19 条：Kanesumi 首发版本保持
  `0.1.0`，不改称 0.9.0 / 1.0.0。
- **第四轮（最后一轮）已成书**，见 `docs/third_party/tasks/BRANCHES.md` §一-3：L2 tp-g2b（立即）、L4 tp-d6（文档段立即，
  dry-run 段等 g2b）、L3 tp-a8b（等 g2b）。全部收口后把 `docs/RELEASE_0.1.0.md` 交用户，真发布等用户下令。
- 下面 §〇 的步骤 2、3 已经执行完，保留作记录。

## 〇、Windows 最后一轮交接（2026-12-03 收起）

本轮所有可执行分支已合入 `main` 并推送；Linux 侧工作树干净，没有未合入的本轮分支。Windows 侧拉取后：

1. `git pull` + `git submodule update --init --recursive`（Kanesumi 与 Ether 两个仓都要）。
2. 只做 **tp-g2a**：读 `docs/third_party/tasks/tp-g2a-high-contrast-canon.md`，取 Windows SDK / UWP 高对比一手源，
   产物只写文档（正典草案），不改代码。
3. **tp-g2b 尚未成书**；等 g2a 草案经用户过目后再由调度者成书，不要提前实现。
4. 不要再动本轮已收口的内容；其余缺口（e1 Qt、a2d mutter、c4b 20pt/hinting、runtime 装包、真 publish）见 §四。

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
| `bd3bb51` | tp-a9：倍率诊断重发 + `select_scale` 来源优先级（分数压整数、整数退路不再被 viewport 门挡住） | 无头 sway scale 2 在 a2c 后已是真 2×；c4 §8 的 1× 结论来自首帧诊断误读。老合成器（无 v6 / 分数协议）与 mutter / KWin 真机未跑 |
| `d31e48b` | tp-c4b：文字覆盖率 sRGB 等效补偿（CPU / GPU 同公式，按物理 em 收敛） | 1× 9–12 pt 对 GTK 墨量比 0.54–0.72 → 1.04–1.08；2× 六行逐字节不变。用户裁定守 §112：1× 20 pt 仍 0.79 / 0.82、显著差异 12.2–18.2% 记已知缺口 |
| `6d16aa6` | tp-e1：GTK4 demo 114 页 + widget factory 3 页 + Kirigami 25 页截图与逐控件表 | Qt Widgets / Quick 未覆盖（Arch `qt6-examples` 无可执行 Gallery）；高优先缺口为工具栏、按钮变体、分组/卡片、页栈 |
| `c23e890` | tp-x3：扫描器覆盖十 crate、临时值收窄、内部模块 doc(hidden)、158 枚举 / 278 结构补 NE、controls 的 platform 依赖收进 `theme-icons`、八条 0.1.0 豁免登记 | Ether 侧 280 处字面量与穷举已适配（`3bebfa37`）；3 个输出结构补 Default（`0c6a68b`） |
| `95f05c6` | tp-a2d：CSD 主表面整窗化，外框与内容同缓冲，坐标换算统一走 `ChromeInsets` | sway 贴上沿 / 瓦片 / 全屏与 KWin CSD 最大化实拍；脚本按下点修正后 a2-sway 3/3（`c31a4ad`）；mutter 无截图通道 |
| `75ecbff` | tp-d5：glyph 随 canvas 包发布、网格求解器并入 element、harness 摘掉 structure、render 上架为实现 crate | 11 crate 包清单闭包；canvas 独立包复现通过；structure 计数 element / harness 均为 0 |
| `a3e9992` | tp-d1-final：11 crate `cargo publish --workspace --dry-run` 整链通过 | 含 render 共 11 个 crate 从临时 registry 解包后 verify 全过；Sokuou 阻塞归零；只交报告，未改清单、未真 publish |
| `3b079f1` | tp-d12：托盘 SNI 客户端（watcher / Item / Activate / dbusmenu / 图标） | 私有 dbus 集成测试覆盖注册、增删、属性变化、菜单解析；真机会话未测 |
| `7cfc87f` | tp-a10：spellbook + hunspell 拼写检查，文本框 / 多行编辑器按控件开启 | 本机无 `/usr/share/hunspell`，系统路径未验证；真实词典截图与耗时已交 |
| `ffaa617` | tp-g1：AccessKit ActionRequest → 元素树动作，Click / Focus 走真实路由 | AT-SPI 私有总线 DoAction 实测点按钮成功；Expand / Collapse / SetValue 不声明 |
| `cc29325` | tp-g5 + d2b：RegionalFormat / glibc 子集、XDG_DATA_DIRS、portal Recommends | i18n 31 + 8 测试通过；deb Recommends 未跑（无 dpkg）；时区与相对时间未做 |
| `308a82a` | tp-b5：wl_touch 接入 + 元素树触摸语义（点按 / 长按 / 拖动） | harness 295 passed；真实触摸屏未测；报告因旧 tp-b5 占用写到 `tp-b5-touch-input.md` |
| `9b6088d` | tp-b3：ActionRegistry / Keyspec / 快捷键冲突 / Alt 助记符 / dispatch_action | element 274、controls 1215、harness 296 passed；跨进程快捷键未做 |
| `7dcb89d` | tp-d6 第一段：README / CHANGELOG / RELEASE 骨架 / readme 字段核查 | 11 个发布 crate readme 均指向存在的文件；第二段待 g2b 后重跑 |
| `47054e8` | tp-g2b：portal contrast → 8 系统色 → 8 核心控件五态；四套 Windows 色板 | controls 1113、harness 298 passed；离线 10 张截图；GNOME 实机截图未做（本机 Plasma） |
| `97917cd` | tp-d6 第二段：最终代码 dry-run / MSRV / RELEASE 清单 / runtime 验包 | 11 crate 全过；`pacman -U` 后补装成功；namcap 两条 W、PKGBUILD 一条 `$startdir` E |
| `903357c` | tp-a8b：发布前整套实机门复跑 | a7 4×5 全 ok；a8 7✅/4⚠️/2❌，旧三条 ❌ 全转 ✅；新 b2 协议错误与 b1 抖动 |
| `9676ce1` | b1 主选区门时序修复 | 探针本地假象 + 轮询过早；复跑 4/4 过，产品代码未改 |
| `55ce556` | tp-b2c：拖出源不再二次 set_actions，目标侧动作归一 | b2 实机 4/4 过；合并后再跑 1 次仍过 |
| `ad5dd79` | b2c 后最终 dry-run 复跑 | 11 crate 与 MSRV 均 0；仅 harness 压缩体积 379.2 KiB |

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

## 三、用户裁定（12-03 下午）

五条，原文见 `THIRD_PARTY_PLAN.md` §〇-2 第 6–10 条：文字偏淡取 c4 §7 方案 2；CSD 主表面整窗化立书；
冻结口径为机械项清零、结构项豁免到 0.2；F24 改成 controls 的可选 feature `theme-icons`；
`kanesumi-render` 改为上架但不承诺稳定（修正 12-02「不发布」的字面）。

晚间把 `LATER.md` 里待拍板的九项一次定完（§〇-3 第 11–17 条）：区域格式用 glibc 子集；高对比照搬 UWP 模型、
正典先行；无 portal 不自绘文件选择框；G1 / D12 / A10 / B3 / B5 排进新的 P4「框架补齐」；打印与媒体记为 1.x；
tp-e1 获准装演示包；G6 / G4 暂不排期。**当前没有待拍板项。**

第二轮派工表见 `docs/third_party/tasks/BRANCHES.md` §一-2：L1 `tp-a9` → `tp-a2d`；L2 `tp-c4b`；
L3 `tp-e1`；L4 `tp-x3` → `tp-d5` → d1 dry-run 正式轮；Windows 侧 `tp-g2a`。第三轮预排在同节末尾
（新增 L5 平台服务道）。

12-03 推送：`origin` 成功；`deb`（t14p）推送失败，sshd 一连上就断开（`Connection closed by 10.175.209.247 port 22`），
工人从 `origin` 拉分支，不受影响。

## 三-2、第三轮（2026-12-03 晚）

六张书全部合入：d12 → g5+d2b（L5）；g1 → b5 → b3（L1）；a10（L2）。**可执行的第三轮已收口。**
剩余只有环境 / 裁定门：tp-g2a 需 Windows SDK，tp-g2b 等正典过目；e1 的 Qt Gallery 缺可执行文件；
a2d 的 mutter 无截图通道；c4b 的 1× 20 pt 与显著差异需另立 hinting / 大字专项。

## 三-4、0.1.0 已发布（2026-12-03 夜）

11 个 crate 全部上传 crates.io（`0.1.0`），上传中遇到新 crate 频率限制与索引下载失败，按 RELEASE
清单重试后全部成功；GitHub release `v0.1.0` 已发布（用户点发布），附 Arch / Debian 运行时包。
AUR `kanesumi-runtime` 0.1.0-1 已发布（整仓 tarball source，sha256 钉住 v0.1.0）。日志
`~/.local/state/kanesumi/publish-0.1.0/`，AUR 检出 `/tmp/opencode/aur-kanesumi-runtime`（临时）。

## 三-3、第四轮（2026-12-03 深夜，发布前收口）

g2b 已合入；d6 第一段已合入、第二段运行中；a8b 运行中。`RELEASE_0.1.0.md` 数字待 d6 第二段填实。
真发布仍等用户明令。

## 四、未收口

- **a8 最终复跑（12-03 夜）**：`run_all.sh` 全量 9 ✅ / 4 ⚠️ / 0 ❌；两条新 ❌ 均消除，
  4 条 ⚠️ 是既有无头通道限制。产物 `~/.local/state/kanesumi-live/a8-final/`。
- **a8 实机缺陷**：sway 缩放与 GTK4 第二次写主选区均已在 tp-a8b 复跑确认（7 次全过）。
  b1 中键粘贴抖动已查明为门的时序缺陷（探针本地假象），`9676ce1` 修门后 4/4 通过。
  b2 拖出源重复 `set_actions` 已由 tp-b2c 修复，b2 实机 5/5 通过。
- **harness 整数输出倍率（12-03 已收口）**：tp-a9 在 a2c 合入后的 main 上复现为真 2×（2×2 块同色率 0.967，
  对照 GTK 0.976 / c4 的 1× 放大样本 1.000）；c4 §8 的 1× 结论来自只输出一次的首帧诊断行，现已重发。
  余项：只有 `wl_output.scale` 的老合成器未实跑（单测覆盖），1.25 / 1.75 未截图。
- **冻结**：机械项 F3 / F4 / F15 / F19 / F20 / F21 / F23 / F26 / F24 已由 tp-x3 清零；F8 / F9 / F13 /
  F16 / F17 / F18 / F25 / F28 按裁定登记为 0.1.0 已知豁免（`API_STABILITY.md` §五-2）。F22 的兼容责任由 x2
  登记；F27 的 `$XDG_DATA_DIRS` 一路仍是可选项，未排。
- **文字检查的两处已知缺口（12-03 用户裁定）**：tp-c4b 守 §112 后 1× 20 pt 墨量比仍 0.788 / 0.824；
  1× 9 pt 对 GTK 显著差异 12.2–18.2%，根因 hinting / 相位。两项门不变，留给后续大字 / hinting 专项。
- **控件面缺口（tp-e1）**：高优先四件为通用工具栏容器、按钮变体（checkable / flat / link）、分组框 / 卡片容器、
  页栈 / 推送导航；`Dial` 建议不做。Qt 两列只有源码级名称，待 Qt Gallery 可执行文件后补实拍。
- **发布结构（已收口）**：tp-d5 完成 B1 / B3-a / B3-b。实际依赖比任务书多：element 还消费 `GridChild` /
  `GridLength` / `MetroGrid`，故整块二维求解器搬进 `kanesumi-element::layout`；structure 改为重导出，gallery 未改。
- **发布闭环（dry-run 通过，未上架）**：tp-d1-final 首次整链通过（11 crate，含 render），MSRV 1.88 成立，
  Ether 全 workspace 280 包只读复检通过。仍未 `cargo publish`；d3 模板继续用 `[patch.crates-io]` 模拟；
  `kanesumi-runtime` 未装包验证。真实首发需按报告给的依赖序上传并占名。
- **发布未闭环**：11 个 crate 尚未上 crates.io，tp-d3 模板用 `[patch.crates-io]` 模拟；
  `kanesumi-runtime` 已构建、namcap、装机（11.37 KiB），deb 未跑。
- **b5b 尾巴**：多窗口定向激活未做；令牌申请未做端到端演示。
- **Ether 侧**：DnD 图标合成未做（`ClientDndGrabHandler::started` 未保存 icon）；Ether launcher 两个
  transcript 用例的红与本次合入无关——golden 记录于旧暗色 / 青色主题，用例读真实
  `~/.config/ether/theme.toml`，主题一换就红（测试隔离缺陷，另立任务）。
