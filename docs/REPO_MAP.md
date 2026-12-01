# 仓库拓扑与指针（2026-12-01 立）

> **本文是跨仓结构、子模块路径与指针升级的唯一入口。** 动 Kanesumi 任何一仓之前先读本文。
> 本文只写「哪个仓是什么、指针钉在哪、谁可以改什么」；具体实现见各仓自己的文档。

## §Ⅰ 仓一览

| 仓 | 角色 | 归属 | 可见性 | 规范分支 | 本机检出 |
|---|---|---|---|---|---|
| `ProjectArcturius/Kanesumi` | Rust / Linux 主仓，Kanesumi 品牌 mainline | ProjectArcturius | PRIVATE | `main` | `Ether/shared/kanesumi` |
| `ProjectArcturius/Kanesumi-assets` | **L0 真源**：控件底纹 + 设计 token | ProjectArcturius | PUBLIC | `main` | `Projects/Kanesumi-assets`（独立检出，另在各宿主里有子模块克隆） |
| `ProjectArcturius/kanesumi-sec-w` | Windows 扇区（UWP + WinUI2 Version1，Win10 观感） | ProjectArcturius | PRIVATE | `master` | `Projects/Kanesumi-xaml`（目录名是历史，仓名已是 sec-w） |
| `GuitaristRin/Kanesumi-sec-a` | Android 扇区（Kotlin / Compose） | GuitaristRin | PUBLIC | `master` | `Projects/Kanesumi-sec-a` |
| `GuitaristRin/Ncrust` | 消费方应用（Android + Windows），**不是** Kanesumi 仓 | GuitaristRin | — | `master` | `Projects/Ncrust` |
| Ether monorepo | 消费方，五个应用 | ProjectArcturius | PRIVATE | `main` | `Projects/Ether` |

## §Ⅱ 子模块拓扑

```
Ether monorepo
└── shared/kanesumi ───────────────► ProjectArcturius/Kanesumi      （Ether 钉主仓提交）
    └── assets/kanesumi-assets ────► ProjectArcturius/Kanesumi-assets（主仓钉资产提交）

ProjectArcturius/kanesumi-sec-w
└── assets/kanesumi-assets ────────► ProjectArcturius/Kanesumi-assets

GuitaristRin/Kanesumi-sec-a
└── third_party/kanesumi-assets ───► ProjectArcturius/Kanesumi-assets

Ncrust
├── 依赖 GuitaristRin/Kanesumi-sec-a（Android）
└── 依赖 ProjectArcturius/kanesumi-sec-w（Windows，ProjectReference）
```

| 宿主 | 子模块路径 | URL | 当前钉 |
|---|---|---|---|
| Ether monorepo | `shared/kanesumi` | `ProjectArcturius/Kanesumi` | Ether HEAD（合入后由调度者 bump） |
| `Kanesumi` 主仓 | `assets/kanesumi-assets` | `ProjectArcturius/Kanesumi-assets` | `b05370d` |
| `kanesumi-sec-w` | `assets/kanesumi-assets` | 同上 | `b05370d` |
| `Kanesumi-sec-a` | `third_party/kanesumi-assets` | 同上 | `b05370d` |

**路径是固定的**：主仓与 sec-w 用 `assets/kanesumi-assets`；sec-a 用 `third_party/kanesumi-assets`。
不得新造第三条路径，也不得自建第二个资产仓。

> 宿主钉的是**资产内容提交**（当前 `b05370d`）。资产仓 `main` 上之后的纯文档提交不必逐宿主跟进；
> 但只要改了 `tokens/`、`glyphs/` 或 `generated/`，就必须先推资产仓，再让三个宿主统一 bump 到同一提交。
> 任何时刻以 `git submodule status` 为准，三处必须一致。

## §Ⅲ 硬规矩

1. **真源唯一。** 改控件底纹只改 `Kanesumi-assets/glyphs/*.svg`；改颜色 / 排版 / 几何 / 缓动 / 时长
   只改 `Kanesumi-assets/tokens/*.json`。改完跑 `python3 tools/check.py`，推 `main`。
2. **消费仓不手抄。** `generated/`、`kotlin/…/MetroGlyphs.kt`、sec-w 的 `Themes/Colors.xaml` /
   `Themes/Generated/` / `Motion/Generated/` 全是生成物或同步副本，**不得手改**。
3. **指针先资产后宿主。** 升级顺序：推 `Kanesumi-assets/main` → 各宿主子模块 `checkout <新提交>` →
   宿主 `git add <子模块路径>`。所有宿主钉**同一**资产提交。
4. **分支从各仓规范分支拉。** 主仓从 `origin/main`；sec-a / sec-w 从 `origin/master`。先
   `git fetch origin`，合入前 rebase；**禁 force-push**；工人不直接推规范分支，由调度者审阅后合入。
5. **Ether 指针不随手改。** `Ether/shared/kanesumi` 只在 Kanesumi 改动合入 `main` 后由调度者 bump。
   工人在 Ether 里不提交 `shared/kanesumi` 的指针变化。
6. **Ncrust 的 `spec/design/tokens.json` 是遗留快照**，不是真源；新值进 `Kanesumi-assets`。该文件
   退役前，它的 net9 测试仍会读它，但**不得**再往里面加新 token。
7. **多检出不等于多真源。** `Projects/Kanesumi-assets` 与各子模块克隆是同一仓的不同工作树；
   一切以 GitHub `main` 为准。本地分支落后时先 `git fetch`，不要拿旧 `main` 当基准。

## §Ⅳ 常见跑错与正确做法

| 跑错 | 正确 |
|---|---|
| 在 `Kanesumi` / sec-a / sec-w 里改颜色或时长 | 改 `Kanesumi-assets/tokens/*.json`，跑生成器，再升宿主子模块 |
| 在 Ncrust 改 `spec/design/tokens.json` | 改 `Kanesumi-assets/tokens/`；Ncrust 只留遗留快照 |
| 手改 `generated/` 或 sec-w 的 `Themes/Colors.xaml` | 改真源后跑生成器 / `tools/sync_tokens.py` |
| 在 sec-a 新建 `tokens.json` 或第二套资产 | 用 `third_party/kanesumi-assets`，不加新仓 |
| `git submodule update` 后资产指针回落 | 正常；要在新提交上工作，进子模块 `checkout` 后回宿主 `git add` |
| 从本地旧 `main` 拉分支 | 先 `git fetch origin`，从 `origin/main` 拉 |
| 在 Ether 里提交 `shared/kanesumi` 指针 | 等 Kanesumi 改动合入 `main`，由调度者 bump |

## §Ⅴ 自查命令

```bash
# 主仓资产指针
git -C Ether/shared/kanesumi ls-tree HEAD assets/kanesumi-assets
# 各宿主子模块状态
git -C Ether submodule status
git -C Ether/shared/kanesumi submodule status
git -C Kanesumi-sec-a submodule status
git -C Kanesumi-xaml submodule status
# 资产仓真源同步
python3 Kanesumi-assets/tools/check.py
# 主仓对拍
cargo test -p kanesumi-anim --test tokens_match_assets
# sec-w 同步
python tools/check_tokens.py
```

## §Ⅵ 当前状态（2026-12-01，交接用）

- **资产内容提交**：`b05370d`；主仓、sec-w、sec-a 三处已一致钉住。
- **主仓资产工作**：分支 `oc/asset-pointer`（基于 `origin/main`），尚未合入 `main`。合并前先处理
  `origin/main` 上既有的 `api_surface` 红（`CursorKind` 已进代码但未入快照，属独立修复）。
- **Ether**：`shared/kanesumi` 仍钉旧提交，按 §Ⅲ-5 等主仓合入后再由调度者 bump；本地工作树可能
  领先于 Ether 的 gitlink，`git submodule update` 会让它回落，这是预期行为，不是代码丢失。
- **待办**：sec-a 的时长对齐与 Material 替换需实机；Ncrust 的 `tokens.json` 文件退役需先改其 net9 测试。
- 主仓旧分支 `oc/asset-unify`（基于旧 `main`）已被 `oc/asset-pointer` 取代，不要从它继续；
  sec-a 自己的 `oc/asset-unify` 是另一仓分支，仍然有效。

## §Ⅶ 相关文档

- `docs/ASSET_UNIFICATION_PLAN.md`：资产统一的问题、裁定与迁移队列。
- `docs/SEC_W_PLAN.md`：Windows 扇区定位与分期。
- `docs/GLYPH_ASSETS.md`：主仓怎么消费底纹。
- `Kanesumi-assets/docs/TOKENS.md`：token 字段与三出口生成物。
- `Kanesumi-assets/README.md`：资产仓的边界、目录与命令。
