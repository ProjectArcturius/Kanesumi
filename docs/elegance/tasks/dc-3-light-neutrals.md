# dc-3 · 亮色中性色落地（T3，按 Win10 SDK）

上位：Ether `docs/DECISIONS_2026-12-04.md` §10；`docs/CANON_VS_TEMPORARY.md` T3。分支 `oc/dc-3`。可立即派。

## 为什么改、为什么不用 T3 登记的候选值

T3 登记的三处候选（`#F3F3F3` / `#F9F9F9` / `#DADADA`）取自 **WinUI 3**（Win11 Fluent）。用户 2026-12-04 定的目标是 **Win10 正典**。
暗色方案**已经逐值等于** Win10 SDK，亮色照同一套映射取对应值即可：

| 字段 | 暗色现值 = Win10 暗 | 亮色现值 | **亮色新值 = Win10 亮** |
|---|---|---|---|
| `background` | `#000000` = `ApplicationPageBackgroundThemeBrush`（L985） | `#FAFAFA` | **`#FFFFFF`**（L4902） |
| `surface` | `#171717` = `SystemChromeLowColor`（L223） | `#FFFFFF` | **`#F2F2F2`**（L4139） |
| `divider` | `#333333` = 黑底上的 `SystemBaseLowColor` `#33FFFFFF`（L211） | `#D6D6D6` | **`#CCCCCC`** = 白底上的 `#33000000`（L4127） |

出处：Windows SDK 10.0.26100 `DesignTime/.../Generic/themeresources.xaml`（Default 字典 L4 起，Light 字典 L3920 起），调度者已核对，
Arch 上没有这份文件，不用再查。复合色按 `255 × (1 − 0.2) = 204 = 0xCC` 计算。

## 要做的事

1. `kanesumi-core/src/colors.rs` `MetroColors::light`：改上表三项，注释改为「Win10 SDK `<键名>`（themeresources L…）」。
   **不动**：`surface_variant #F0F0F0`、`on_surface_variant #5A5F66`、暗色全部、高对比方案。
2. 先跑全量测试，把**所有**因此变红的测试列出来（文件:行、旧值 → 新值）：
   - 断言里直接写死了 `#FAFAFA` / `#FFFFFF` / `#D6D6D6` 这些亮色值的数值断言：改成引用 `MetroColors::light(..).<字段>`，
     不换成新的写死数字；
   - **金图**（`kanesumi-render/tests/golden_offscreen.rs` 等）：**不许自己更新**。列出红的金图名，生成新图放
     `~/.local/state/kanesumi/dc-3/golden-new/`，并为每张出一张新旧差异图，交调度者看过、点头后再另提交更新金图；
   - 其他断言红了：停下，原样列出。
3. 改的地方若有「卡片 / 面板用 `surface` 画在 `background` 上」的界面，在白底上本来看不出层次，现在变成灰面板；
   离屏截图逐页看，有**整页变灰**或**文字对比度掉到 4.5:1 以下**的列出来（对比度用脚本算，给数字）。
4. 更新 `docs/CANON_VS_TEMPORARY.md` T3 行：状态改为「已按 Win10 SDK 落地（dc-3）」，写明三项新值与出处；
   `surface_variant` / `on_surface_variant` 仍是临时值，单列一句。

## 验收（原样执行，exit 0；金图那几条按第 2 步处理，不算违规）

```bash
export CARGO_TARGET_DIR=~/kt/targets/dc-3 CARGO_INCREMENTAL=0
cargo test -p kanesumi-core --lib colors -- --test-threads=1
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
KANESUMI_SNAPSHOT_DIR=~/.local/state/kanesumi/dc-3/after KANESUMI_SNAPSHOT_THEMES=light KANESUMI_SNAPSHOT_SCALES=2 \
  cargo run -q -p kanesumi-gallery --example offscreen_pages
```

改前在 main 上用同一条命令出一组到 `.../dc-3/before`，报告附逐页前后对照的路径。

## 禁止

- 只改上表三项；不顺手改其它颜色、不改暗色；不自更新金图；不放宽像素阈值；不新增依赖；不推送。

## 交件

`docs/elegance/reports/dc-3.md`：变更表、红测清单（分三类）、金图差异图路径、对比度数字、前后截图路径。
