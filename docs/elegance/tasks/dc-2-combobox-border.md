# dc-2 · 下拉框触发器按 UWP 加边框与状态底色

上位：Ether `docs/DECISIONS_2026-12-04.md` §5；`docs/elegance/GALLERY_GAP_2026-12-04.md` §1.3 V2。分支 `oc/dc-2`。

## 现象与根因

亮色页底（#F9F9F9 一带）上，ComboBox 类触发器是白底无边框，几乎看不见；同页文本框却有 2 px 边框。
`kanesumi-controls/src/dropdown_menu.rs`（约 L1459 注释「Kanesumi 铁律：无边框，故无 border 命令」）与
`selector_flyout.rs`（L139–166，只在高对比时描边）都不画普通边框。裁定 §5：正典的「无边框」指版式贴边，不是控件描边。

## 范围

`MetroDropdownMenu` 与 `MetroSelectorFlyout` 的**触发器**（弹出的面板不动）。`MetroDropDownButton` 是按钮族，不在本书。

## 真值（Windows SDK 10.0.26100 `themeresources.xaml`；调度者 2026-12-04 在 Windows 上取，Arch 上没有这份文件，照抄）

边框厚度 `ComboBoxBorderThemeThickness` = **2**（L122）。四态：

| 状态 | 底（键 → 值：亮 / 暗） | 边框（键 → 值：亮 / 暗） |
|---|---|---|
| 常态 | `ComboBoxBackground` → AltMediumLow：`#66FFFFFF` / `#66000000` | `ComboBoxBorderBrush` → BaseMediumLow：`#66000000` / `#66FFFFFF` |
| 悬停 | `…PointerOver` → AltMedium：`#99FFFFFF` / `#99000000` | `…PointerOver` → BaseMedium：`#99000000` / `#99FFFFFF` |
| 按下 | `…Pressed` → ListMedium：`#33000000` / `#33FFFFFF` | `…Pressed` → BaseMediumLow（同常态） |
| 禁用 | `…Disabled` → BaseLow：`#33000000` / `#33FFFFFF` | `…Disabled` → BaseLow（同左） |

出处行：暗（Default 字典）底 L662–665、边框 L675–678；亮（Light 字典）底 L4578–4581、边框 L4591–4594；
颜色值：暗 L207–229，亮 L4121–4145。

Kanesumi 令牌对应：BaseMediumLow = `colors.control_stroke`，BaseLow（= ListMedium 同值）= `colors.control_fill`
（`kanesumi-core/src/colors.rs` L76–98 注释已写明）。BaseMedium、AltMedium、AltMediumLow **没有令牌**：
在 `kanesumi-controls/src/style.rs` 加一个 crate 内私有 helper（按主题深浅取黑 / 白再乘 alpha 0.6 / 0.4，
深浅判断用主题现有的方案字段，不按颜色亮度猜），两个控件共用。**不改 `kanesumi-core`**。

## 要做的事

1. 两个触发器按上表画底与 2 px 边框（`stroke_rounded_rect`，圆角走 `theme.tokens.corner_radius`），状态取控件现有的
   `ControlState`；键盘焦点的现有表现保留。
2. 高对比分支不动。
3. 更正 `dropdown_menu.rs` 那行注释：写明「面板不画边框（Kanesumi 正典）；触发器按 UWP 画 2 px 边框，
   参 DECISIONS_2026-12-04 §5」。
4. 触发器高度保持 32（与 DECISIONS §6 的统一高度一致），边框画在 32 之内，不让外框变大。

## 测试（新增，放各自 `mod tests`）

- 每个控件：`trigger_draws_two_px_border_normal`（亮、暗各一，断言 stroke 命令色 == `control_stroke`、宽 2）。
- `trigger_hover_uses_base_medium_border`、`trigger_pressed_uses_list_medium_fill`、`trigger_disabled_uses_base_low`。
- `trigger_height_stays_32`。

## 验收（原样执行，exit 0）

```bash
export CARGO_TARGET_DIR=~/kt/targets/dc-2 CARGO_INCREMENTAL=0
cargo test -p kanesumi-controls --lib dropdown_menu selector_flyout -- --test-threads=1
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
KANESUMI_SNAPSHOT_DIR=~/.local/state/kanesumi/dc-2 KANESUMI_SNAPSHOT_SCALES=2 \
  KANESUMI_SNAPSHOT_THEMES=light,dark KANESUMI_SNAPSHOT_PAGES=controls,input \
  cargo run -p kanesumi-gallery --example offscreen_pages
```

（第一条 cargo test 只接受一个过滤词时拆成两条分别跑。）交件裁出触发器区域，说明亮色下边框可见。

## 禁止

- 已有测试红了：停下列出，不改断言（若有断言写死「无 stroke」，列出等调度者处理）。
- 不改面板、不改 `kanesumi-core`、不新增依赖；不推送；只在 `oc/dc-2` 提交。

## 交件

`docs/elegance/reports/dc-2.md`：改动、令牌映射、测试汇总行、截图路径。
