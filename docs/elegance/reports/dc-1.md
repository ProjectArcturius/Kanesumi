# dc-1 · ToggleSwitch 关态滑块可见性（交付）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §1.3 V1；任务书 `tasks/dc-1-toggleswitch-knob.md`。
分支 `oc/dc-1`。

## 改动

`kanesumi-controls/src/switch.rs` `MetroSwitch::compute_colors` 普通分支：滑块色不再恒为白，按
UWP `ToggleSwitchKnobFill*` 四态取值，高对比分支未动。

| 状态 | 取值 | 出处 |
|---|---|---|
| 关 · 常态 | `colors.control_stroke_strong`（BaseMediumHigh） | themeresources.xaml L521 |
| 关 · 悬停 | `colors.on_surface`（BaseHigh 的现成最接近令牌） | L522 |
| 关 · 按下（轨道已实心） | 白 | L523 |
| 开（常态 / 悬停 / 按下） | 白 | L525–527 |

`is_pressed` 仍沿用原判据（`ControlState::Pressed` 且拖动已越过阈值），只按住不拖动不会闪灰。
滑块 alpha 按 `knob_base.a * alpha` 相乘：亮色 BaseMediumHigh 自带 0.8 透明度得以保留，禁用态继续乘
`disabled_opacity`。

## 测试

新增三条（`switch.rs` `mod tests`）：

- `knob_off_uses_base_medium_high`：亮 / 暗两套主题关态常态滑块 == `control_stroke_strong`。
- `knob_on_is_white`：开态常态与悬停滑块 == `Color::WHITE`。
- `knob_off_visible_on_light_surface`：亮色关态滑块与 `surface` 相对亮度差 ≥ 0.4。

验收输出汇总：

```
cargo test -p kanesumi-controls --lib switch -- --test-threads=1
test result: ok. 35 passed; 0 failed; 0 ignored; 1100 filtered out
cargo clippy --workspace --all-targets
EXIT=0（同 main 既有告警，switch.rs 无告警）
```

## 截图（2× 离屏，亲自看过）

- `~/.local/state/kanesumi/dc-1/controls-light-2x.png`
- `~/.local/state/kanesumi/dc-1/controls-dark-2x.png`
- 裁切：`~/.local/state/kanesumi/dc-1/switch-light-2x.png`、`switch-dark-2x.png`

亮色「飞行模式 · 关」的滑块是深灰实心点，落在白底胶囊与 `#FFF` 页面上清晰可辨；暗色为 `#9AA0A6`
浅灰点。改前亮色滑块为白点，只剩空胶囊轮廓。
