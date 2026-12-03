# 四道并行 · 分支表（2026-12-02 立）

> 用途：多个 agent 同时干活时，**每个 agent 只看自己那一道**，照本表拉分支、交件。
> 派工与合并都由用户手动做。公共规矩仍见 `README.md`，本表只补「分支 / 独占 / 交件」。

## 一、四道与分支

每道内的书**按顺序做**，一道同一时间只派一个 agent。

| 道 | 顺序（书 → 分支） | 独占文件（别的道不许改） | 机器 |
|---|---|---|---|
| **L1 平台** | [tp-b6b](tp-b6b-portal-tail.md) `tp/b6b` → [tp-b1b](tp-b1b-clipboard-formats.md) `tp/b1b` → [tp-b2b](tp-b2b-dnd-tail.md) `tp/b2b` → [tp-b5b](tp-b5b-lifecycle-tail.md) `tp/b5b` → [tp-a2b](tp-a2b-csd-fractional.md) `tp/a2b` → [tp-a2c](tp-a2c-csd-size-semantics.md) `tp/a2c` | `kanesumi-harness/src/platform.rs`、`platform/`、`clipboard.rs`、`tree_host.rs`、`client_chrome.rs`、`app.rs`；`kanesumi-platform/` 全部；`kanesumi-element` 的剪贴板 / 拖放事件；`kanesumi-cli/src/`；`kanesumi-gallery/examples/portal.rs` | Linux |
| **L2 文本** | [tp-c3b](tp-c3b-rich-text-styles.md) `tp/c3b` → [tp-c3c](tp-c3c-rich-text-selection.md) `tp/c3c` | `kanesumi-canvas/src/{rich_text,scene,text}.rs`、`kanesumi-controls/src/rich_text.rs`、`kanesumi-render/src/{cpu_raster,canvas_v2}.rs`、`kanesumi-harness/src/{render,canvas_v2}.rs` | Linux（要 GPU） |
| **L3 跨桌面** | [tp-a7](tp-a7-cross-de-gate.md) `tp/a7` → [tp-a8](tp-a8-field-checklist.md) `tp/a8` → [tp-c4](tp-c4-raster-study.md) `tp/c4` | `scripts/cross_de_gate.*`、`scripts/field/`；`kanesumi-gallery/src/main.rs` 只增不改 | Linux（装包先问） |
| **L4 发布** | [tp-d4](tp-d4-api-freeze-review.md) `tp/d4` → [tp-d2](tp-d2-runtime-package.md) `tp/d2` → [tp-d1](tp-d1-publish-manifest.md) `tp/d1` → [tp-d3](tp-d3-app-template.md) `tp/d3`；冻结时再跑一轮 d4，分支 `tp/d4-final` | 各 crate 的 `Cargo.toml`（仅 d1）、`packaging/`、`templates/`、`kanesumi-i18n/src/lib.rs`（仅 d2） | d4 / d2 只写文档，Windows 可做；d1 / d3 要 Linux |

**L4 的 d3 等 L3 的 a7 合入**（要用 a7 定型的合成器跑法）；**d4-final 等 L1、L2 全部合入**。其余道间无依赖。

**tp-x1（`tp/x1`）**：d4-final 派生的冻结前 API 卫生书（NE / Debug / `#[doc(hidden)]` / 架构名单同步），
只动属性与文档，可与 L1–L4 并行；不改字段私有化、`Action` 形态等契约变更。

## 二、拉分支的规矩（agent 照做，不要自己发明）

1. 先 `git fetch origin`。
2. **本道上一张书已合入 main** → `git switch -c tp/<id> origin/main`。
3. **本道上一张书还没合入** → 从上一张书的分支拉：`git switch -c tp/<id> tp/<上一张>`，
   并在报告第一行写 `基于 tp/<上一张>（未合入）`。
4. **永远不从别的道的分支拉**，也不合并别的道的分支。需要别的道的东西 → 停下，报告里写明等哪张书。
5. 不复用旧分支名：`tp/a0`、`tp/a1`、`tp/a2`、`tp/a4`、`tp/a5`、`tp/a6`、`tp/b0`、`tp/b4`、`tp/b8`、
   `tp/b9-settings-kconfig`、`tp/cursor-wip`、`oc/*` 都是历史分支，**不看、不改、不删**。
6. 分支已存在（上次没做完）→ 在原分支续做，不新建 `tp/<id>-2` 一类。

## 三、交件

- 在本分支提交（Conventional Commits，中文正文，每句句号）；报告写 `docs/third_party/reports/<id>.md`。
- **推送**：只在派工者明说时推本分支到 origin 的同名分支；**永不推 main**，永不 force-push。
- 不改 `docs/STATE_*`、`docs/ROADMAP_*`、本表、`tasks/README.md` 的队列与执行现状——这些由用户合并时改。

## 四、容易撞车的共享文件

| 文件 | 规矩 |
|---|---|
| `docs/API_SURFACE.txt` | 各道照 README 重新生成并把 diff 贴进报告；**合并时有冲突不手工解**，rebase 后重新生成。 |
| `docs/CANON_VS_TEMPORARY.md` | 只追加。编号按道分段：L1 用 T40–T49，L2 用 T50–T59，L3 用 T60–T69，L4 用 T70–T79。 |
| `docs/DEV_GUIDE.md` | L1 只改「平台服务」相关小节，L4 只改「发布 / 模板」小节；其余道不改。 |
| `kanesumi-gallery/src/app.rs` | 只有 L1 可改（演示新平台能力）；L2 要演示富文本只改 gallery 现有的富文本示例 `examples/rich_text.rs`。 |

## 一-2、第二轮（2026-12-03 立，用户裁定见 `THIRD_PARTY_PLAN.md` §〇-2）

第一轮四道已全部合入。第二轮仍按上面的规矩拉分支、交件，独占文件沿用第一轮各道的定义：

| 道 | 顺序（书 → 分支） | 备注 |
|---|---|---|
| **L1 平台** | [tp-a9](tp-a9-integer-output-scale.md) `tp/a9` → [tp-a2d](tp-a2d-csd-whole-window.md) `tp/a2d` | a9 先在 main 上复现，已经修好就只交证据 |
| **L2 文本** | [tp-c4b](tp-c4b-text-coverage-compensation.md) `tp/c4b` | 只读调用 L3 的 `scripts/field/raster_compare/` |
| **L4 发布** | [tp-x3](tp-x3-freeze-mechanical.md) `tp/x3` → [tp-d5](tp-d5-publish-structure.md) `tp/d5` → d1 dry-run 正式轮 | x3 改各 crate 的可见性与属性，**和 L1 / L2 的独占文件会有交叠**：x3 只加属性、不改函数体，冲突由后合入的一方 rebase 解决 |

| **L3 跨桌面** | [tp-e1](tp-e1-gallery-parity.md) `tp/e1` | 装演示包已获批；t14p 双系统，当前分区用 Arch 包名，Debian 侧本次不切；不改产品代码 |
| **Windows 侧** | [tp-g2a](tp-g2a-high-contrast-canon.md)（不开分支） | 只写文档；产物经用户过目后 tp-g2b 才成书 |

d1 dry-run 正式轮在 x3、d5 都合入后开，任务书沿用 `tp-d1-publish-manifest.md`，报告另起 `tp-d1-final.md`。

**第三轮（2026-12-03 成书）**：L1 [tp-g1](tp-g1-a11y-actions.md) `tp/g1` →
[tp-b5](tp-b5-touch-input.md) `tp/b5` → [tp-b3](tp-b3-action-registry.md) `tp/b3`；
L5 [tp-d12](tp-d12-tray-sni.md) `tp/d12` → [tp-g5](tp-g5-regional-format.md) `tp/g5`（含 d2b）；
L2 [tp-a10](tp-a10-spellcheck.md) `tp/a10`；`tp-g2b` 等 g2a 正典过目。L5 独占
`kanesumi-platform/`、`kanesumi-appmenu/`、`kanesumi-i18n/`。

## 五、同机多道

两道跑在同一台 Linux 上时：各用各的检出目录和 `CARGO_TARGET_DIR`（例 `~/kt/l1`、`~/kt/l2`）；
**不同时跑 `kanesumi-harness` 的测试**——诊断日志路径共享，已知并行互踩（STATE 12-02 §六）。

## 一-3、第四轮 · 发布前收口（2026-12-03 夜成书，最后一轮）

目标：在最终代码上把 0.1.0 的证据补齐，然后等用户下令真发布。版本保持 `0.1.0`（`THIRD_PARTY_PLAN.md` §〇-4 第 19 条）。

| 道 | 书 → 分支 | 何时开 | 备注 |
|---|---|---|---|
| **L2 文本** | [tp-g2b](tp-g2b-high-contrast-impl.md) `tp/g2b` | 立即 | 本轮唯一改产品代码的书；实机截图要改 GNOME 会话设置，先问用户 |
| **L4 发布** | [tp-d6](tp-d6-release-prep.md) `tp/d6` | 第一段（README / CHANGELOG）立即；第二段等 g2b 合入 | 不上传、不打 tag；`pacman -U` 先问用户 |
| **L3 跨桌面** | [tp-a8b](tp-a8b-final-field-gate.md) `tp/a8b` | g2b 合入后 | 只交证据，新 ❌ 交调度者开修复书 |

合入顺序：g2b → d6 第一段（可先合）→ a8b、d6 第二段 → 若 a8b 出新 ❌，修复书合入后 a8b 与 d6 第二段重跑。
三张都收口后，调度者把 `RELEASE_0.1.0.md` 交用户；**`cargo publish` 只在用户明确下令后执行**。

a8b 交件后开出的修复书：[tp-b2c](tp-b2c-dnd-source-actions.md) `tp/b2c`（拖出源重复 `set_actions`）；
b1 中键粘贴抖动另立 `tp-b1c`。修复合入后 a8b 的 b2 项与 d6 第二段按需重跑。

**不在本轮**（发布后再排）：tp-e1 指出的四件控件（工具栏、按钮变体、分组 / 卡片、页栈）、hinting 与 1× 大字专项、
Qt Gallery 对照、mutter 截图通道、b5b 尾巴（多窗口定向激活、令牌端到端）、Ether 侧 DnD 图标与 launcher transcript 隔离。
