# 资产统一计划（2026-12-01 立，用户裁定）

> 上位：本仓 `docs/THIRD_PARTY_PLAN.md`、Ether 仓 `docs/KANESUMI_ASSET_LAYERS.md`。
> 资产真源：`ProjectArcturius/Kanesumi-assets`（本仓 submodule `assets/kanesumi-assets`）。
> **跨仓结构与指针以 `docs/REPO_MAP.md` 为准。**

## §Ⅰ 问题

资产从未真正统一：真正共享的只有控件底纹（`Kanesumi-assets/glyphs/`），设计 token 反而寄居
消费方 `Ncrust/spec/design/tokens.json`，由 Rust、Kotlin、XAML 三处手抄。后果是数值分叉——
例如 sec-a 的 `toggleFlip` 220ms / `quickSwitch` 180ms 与主仓一手源 150ms / 167ms 不一致，
而共享表把旧值冻住了。sec-a 侧甚至没有挂 `Kanesumi-assets` 子模块，sample 仍借用 Material 图标。

## §Ⅱ 已定方案（用户 2026-12-01）

1. 共享规格仓 = **扩展 `Kanesumi-assets`**，不放新仓。
2. token 真源收进资产仓 `tokens/`：`color` `typography` `layout` `easing` `motion`，平台差异走
   `tokens/overlays/{android,windows}.json`。
3. 数值以 **主仓 Rust 一手源**为准（`colors.rs` / `typography.rs` / `sizes.rs` / `tokens.rs` /
   `easings.rs` / `presets.rs`）；发现分叉改资产仓，不反向改主仓。
4. 各扇区生成消费，禁止手抄：Rust / Kotlin / XAML 三个生成器，`tools/check.py` 一条命令校验。

## §Ⅲ 已落地（2026-12-01）

- 资产仓 `c1250ee`（后续 `b05370d` 补 `pressTint`）：`tokens/` 五个轴 + 两份平台覆盖 + `VERSION`；
  生成器 `gen_rust.py` / `gen_kotlin_tokens.py` / `gen_xaml.py`；判据 `check_tokens.py`，
  并已并入 `tools/check.py`（图形 388 项 + token 155 项全绿）。
- 本仓：submodule 指针升到 `b05370d`；新增 `kanesumi-anim/tests/tokens_match_assets.rs`，
  用 `include!` 读生成的 Rust 常量，逐条对拍动画时长与曲线。
- sec-w（`91f9f13`）已扶正为 `ProjectArcturius/kanesumi-sec-w`，消费 `generated/xaml/`：
  `Themes/Colors.xaml` 改生成物，排版与动效生成物入 `Generated/`；MSBuild `Release|x64` 通过。
- sec-a（`48d4ce3`）已挂 `third_party/kanesumi-assets`，`kanesumi-core` 直接编 `MetroTokens` 与
  `MetroGlyphs`；`compileDebugKotlin` 通过。时长对齐与 Material 替换待实机，见其 `docs/SHARED_ASSETS.md`。
- Ncrust 文档已把 `spec/design/tokens.json` 标为遗留快照并指向本仓；文件退役待其 net9 测试改造。
- 跨仓拓扑、子模块路径与指针升级顺序：`docs/REPO_MAP.md`。

## §Ⅳ 契约

- token 值只在资产仓 `tokens/*.json` 里改；`generated/` 全是生成物，不许手改。
- 一次 token 变更 = 跨扇区契约变更：资产仓跑 `python3 tools/check.py`，各消费仓跑自己的对拍门。
- `tokens/VERSION` 随契约变更递增；应用记录编译期所需版本，运行时资源不足给明确报错，不静默降级。
- 公共表只放扇区无关值；应用品牌调色板（如 Ncrust）属应用主题，不进公共表。

## §Ⅴ 迁移队列（按依赖）

| 序 | 件 | 门 |
|---|---|---|
| 1 | ✅ 资产仓 token 真源与三出口生成器 | `tools/check.py` |
| 2 | ✅ 主仓 animation 对拍 | `cargo test -p kanesumi-anim --test tokens_match_assets` |
| 3 | 🟡 主仓 colors / typography / layout 接生成物校验（motion / easing 已对拍，其余待接） | 各 crate 测试 + api_surface 不增不改 |
| 4 | 🟡 sec-a 已挂子模块并编生成物；去 Material 借用、对齐时长待实机 | Gradle 编译 + 逐控件截图 |
| 5 | ✅ `Kanesumi-xaml` 已扶正为 `kanesumi-sec-w` 并消费 `generated/xaml/`（W0） | sec-w 计划门 |
| 6 | 🟡 `Ncrust/spec/design/tokens.json` 文档已标遗留；文件退役待 net9 测试改造 | 仓内引用清零 |

## §Ⅵ 待定

1. **仓归属**：`Kanesumi-assets` 已在 `ProjectArcturius`；`Kanesumi-sec-a` 仍在个人名下。
   建议一并收归 `ProjectArcturius`，但迁仓需用户点头。
2. **颜色/排版/几何的 Rust 接线形态**：生成独立 `kanesumi-tokens` crate，还是仅加对拍测试。
   先做对拍（零侵入），等 freeze 评审再决定是否生成。
