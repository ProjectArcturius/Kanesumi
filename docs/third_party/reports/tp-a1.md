# tp-a1：自绘外框模型——编过、补测、出快照（2026-11-28）

> 分支 `tp/a1`（自 `wip/p0-csd-model` `81295ff`）。Windows 主检出完成；Linux 侧接线归 tp-a2。

## 结论

初稿一次编过、零修改期望：11 条既有单测全部原样通过；补 4 条行为测试与 1 个快照测试；24 张快照已出并亲自看图，外观与 Ether SSD 规则一致。发现并修正一处与正典图标的偏差（开放路径端点）。

## 验收命令与结果

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-harness --lib client_chrome` | 0 | `test result: ok. 15 passed; 0 failed; 1 ignored`（11 条初稿 + 4 条新增） |
| `CARGO_TARGET_DIR=D:/kanesumi-target cargo clippy -p kanesumi-harness --all-targets` | 0 | 告警全部位于本分支未触碰的文件（errors.rs / key_repeat.rs / renderer_policy.rs / element / controls / core / 各 tests），client_chrome.rs 零告警 → 无新增 |
| `CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-harness --lib client_chrome -- --ignored` | 0 | 快照 24 张落盘 |
| `CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-element --test api_surface` | 0 | `public_api_surface_matches_snapshot ... ok` |

快照目录：`D:/kanesumi-target/chrome-snapshots/`（`KANESUMI_CHROME_SNAPSHOT_DIR` 未设 → `CARGO_TARGET_DIR/chrome-snapshots/`），24 张 = 浅/深 × 激活/失焦 × 普通/关闭悬停/最大化 × 1×/2×。调度者看图：抽看 `light-active-normal-1x`、`dark-active-close_hover-1x`、`light-inactive-maximized-2x`，标题栏 / 三按钮 / 顶边定位线 / 失焦 45% / 最大化去边线与还原双框符号均符合 Ether SSD 规则；内容区为透明黑（外框快照不含应用内容，预期）。

## 改了哪些文件

- `kanesumi-harness/src/client_chrome.rs`：补测 + 快照测试 + 两处实现修正（见下）。
- `docs/CANON_VS_TEMPORARY.md`：登记 T28（缩放热区 8 pt）、T29（角延伸 16 pt）。
- `docs/third_party/reports/tp-a1.md`（本件）。

新增公共项清单：**无**。模块保持 `pub(crate)`；`ChromeLayout` 新增 crate 内字段 `title_right`（最左可见按钮左缘 − 右留白，无可见按钮时为几何右缘 − 右留白），未动公共 API。

## 实现修正两处（契约不变）

1. **开放路径符号端点偏差（任务书 §5 预判命中）**：`ether-theme/icons/ether/window-*.svg` 四张实测全部 `stroke-linecap="butt"`、`stroke-linejoin="miter"`。初稿 hline/vline 沿方向两端多延 t/2——影响 minimize 横条两端与 restore 后框两个自由端（各多出半笔画）。已改为端点标志位：自由端 butt（不外延），闭合路径 / 折线转角保持 miter 补满（外缘 = 路径 ± t/2）。close 的斜线本就按 butt 画，未动。
2. **极窄窗口（内容宽 < 3×44 pt）**：初稿按钮会越出窗口几何左缘。改为从最左开始丢弃（minimize → maximize → close），右对齐；全放不下时一个不画（Alt+F4 / 窗口菜单仍可关）。丢弃按钮记零矩形，绘制与命中均跳过；标题右界取最左可见按钮（无则几何右缘）。Win10 窄窗口同语义。此为初稿未定义处，由本任务定案。

初稿 11 条测试期望未修正任何一条（任务书允许修正的前提没有触发）。

## 四态

- ✅ 实测通过：编译、16 条单测、clippy 无新增、api_surface 闸门、24 张快照产出并看图三张。
- ⚠️ 只编译或没测：无。
- ❌ 没做：Wayland 真会话下的表现（子表面、move/resize 请求生效）——归 tp-a2，本模块不碰协议。
- 🚫 已知不做：模块公共化（保持 `pub(crate)`，接线后按 tp-a2 需要再议）。
