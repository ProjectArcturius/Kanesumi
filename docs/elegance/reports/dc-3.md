# dc-3 · 亮色中性色按 Win10 SDK 落地（交付）

上位：Ether `docs/DECISIONS_2026-12-04.md` §10；`docs/CANON_VS_TEMPORARY.md` T3。
任务书 `tasks/dc-3-light-neutrals.md`。分支 `oc/dc-3`。

## 变更

`kanesumi-core/src/colors.rs` `MetroColors::light` 三项：

| 字段 | 旧值 | 新值 | 出处（themeresources.xaml） |
|---|---|---|---|
| `background` | `#FAFAFA` | `#FFFFFF` | `ApplicationPageBackgroundThemeBrush` L4902 |
| `surface` | `#FFFFFF` | `#F2F2F2` | `SystemChromeLowColor` L4139 |
| `divider` | `#D6D6D6` | `#CCCCCC` | 白底 `SystemBaseLowColor` `#33000000` L4127 |

暗色方案、高对比方案、`surface_variant #F0F0F0`、`on_surface_variant #5A5F66` 均未动。
`CANON_VS_TEMPORARY.md` T3 行已更新现值与状态（`surface_variant` / `on_surface_variant` 单列为临时值）。

## 红测清单

- 数值断言：**无**。
- 金图：**无**。`kanesumi-render/tests/golden_offscreen.rs` 的 13 组场景用字面色构造，
  不读主题令牌；全量测试 0 failed。因此本次没有新金图，也无差异图。
- 其他：**无**。

全量 `cargo test --workspace -- --test-threads=1` 全部 `ok`，无 failed。

## 对比度（脚本算，WCAG）

| 前景 | 底 | 对比度 |
|---|---|---|
| `on_surface #1A1A1A` | `background #FFFFFF` | 17.40:1 |
| `on_surface #1A1A1A` | `surface #F2F2F2` | 15.55:1 |
| `on_surface_variant #5A5F66` | `background #FFFFFF` | 6.43:1 |
| `on_surface_variant #5A5F66` | `surface #F2F2F2` | 5.75:1 |

无一项低于 4.5:1。

## 截图（2× 离屏，亲自看过 9 页）

- 改前：`~/.local/state/kanesumi/dc-3/before/<page>-light-2x.png`
- 改后：`~/.local/state/kanesumi/dc-3/after/<page>-light-2x.png`
- 并排：`~/.local/state/kanesumi/dc-3/diff/<page>-light-2x.png`

9 页（catalog / design / animation / controls / input / structure / tiles / window / editor）均为
白色页面底 + `#F2F2F2` 面板 / 卡片 / 状态栏，层次方向与 Win10 一致。**没有整页变灰**；原先
「白卡片压近白页底」看不出层次的问题消失（catalog 卡片、structure 左栏与状态栏现在可辨）。

已知：Controls 页「选择」触发器此时是 `#F2F2F2` 底、无边框（dc-2 未合入前的中间态），
「飞行模式」关态滑块仍白（dc-1 未合入）；两者分属 dc-2 / dc-1，本卡不处理。

## 验收

```
cargo test -p kanesumi-core --lib colors -- --test-threads=1
test result: ok. 11 passed; 0 failed
cargo test --workspace -- --test-threads=1
全部 ok
cargo clippy --workspace --all-targets
EXIT=0（无 colors.rs 告警）
```
