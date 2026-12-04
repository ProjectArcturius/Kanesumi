# dc-1 · ToggleSwitch 关态滑块看不见

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §1.3 V1。分支 `oc/dc-1`。

## 现象与根因

亮色主题下关态开关只剩一个空胶囊：滑块是白色，画在近白的页底上。
`kanesumi-controls/src/switch.rs` `compute_colors` 普通（非高对比）分支 L415：
`let knob = Color::WHITE.with_alpha(alpha);` —— 四种状态都用白色。

## 真值（Windows SDK 10.0.26100 `themeresources.xaml`；调度者 2026-12-04 在 Windows 上取，Arch 上没有这份文件，照抄即可）

Default（暗）字典 L521–527，Light 字典同名键同值（L4437 起）：

| 状态 | 键 | 值 |
|---|---|---|
| 关 · 常态 | `ToggleSwitchKnobFillOff`（L521） | `SystemControlForegroundBaseMediumHighBrush`（BaseMediumHigh，80%） |
| 关 · 悬停 | `ToggleSwitchKnobFillOffPointerOver`（L522） | `SystemControlHighlightBaseHighBrush`（BaseHigh） |
| 关 · 按下 | `ToggleSwitchKnobFillOffPressed`（L523） | `SystemControlHighlightAltChromeWhiteBrush`（白） |
| 开 · 常态 / 悬停 / 按下 | `ToggleSwitchKnobFillOn*`（L525–527） | ChromeWhite（白） |

Kanesumi 令牌对应：BaseMediumHigh = `theme.colors.control_stroke_strong`（`kanesumi-core/src/colors.rs` L93–98 注释已写明）。
关态描边已经用它，滑块与描边同色正是 UWP 的样子。

## 要做的事

1. `compute_colors` 普通分支：滑块颜色按上表随 `(checked, is_pressed, is_hovered)` 取值。
   - 关 · 常态 → `control_stroke_strong`；
   - 关 · 悬停 → `on_surface`（与关态悬停描边同色；BaseHigh 在本库没有单独令牌，`on_surface` 是最接近的现成值）；
   - 关 · 按下（`is_pressed`，此时轨道已是中灰实心）→ 白色；
   - 开 → 白色。
   - 全部乘 `alpha`（禁用态沿用现有乘法）。
2. 高对比分支（L388–405）不动。
3. 在该函数上方的中文注释里写明出处行号（`参 themeresources.xaml L521 / L525`）。

## 测试（新增，放 `mod tests`）

- `knob_off_uses_base_medium_high`：亮、暗两套主题，关态常态，断言滑块色 == `colors.control_stroke_strong`。
- `knob_on_is_white`：开态常态与悬停，断言滑块色 == `Color::WHITE`。
- `knob_off_visible_on_light_surface`：亮色主题下关态滑块与 `colors.surface` 的亮度差 ≥ 0.4（相对亮度，线性）。

## 验收（原样执行，exit 0）

```bash
export CARGO_TARGET_DIR=~/kt/targets/dc-1 CARGO_INCREMENTAL=0
cargo test -p kanesumi-controls --lib switch -- --test-threads=1
cargo clippy --workspace --all-targets
KANESUMI_SNAPSHOT_DIR=~/.local/state/kanesumi/dc-1 KANESUMI_SNAPSHOT_SCALES=2 \
  KANESUMI_SNAPSHOT_THEMES=light,dark KANESUMI_SNAPSHOT_PAGES=controls \
  cargo run -p kanesumi-gallery --example offscreen_pages
```

交件附两张 `controls-*-2x.png` 的路径，并裁出开关区域说明滑块可见。

## 禁止

- 不改轨道尺寸、行程、动画时长（`CONTROL_SPEC` §3 已定）。
- 已有测试红了：停下列出，不改断言。
- 不新增依赖；不推送；只在 `oc/dc-1` 提交（Conventional Commits，中文正文，每句句号）。

## 交件

`docs/elegance/reports/dc-1.md`：改动、出处行号、测试输出汇总行、截图路径。
