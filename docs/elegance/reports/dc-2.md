# dc-2 · 下拉框触发器边框与状态底色（交付）

上位：Ether `docs/DECISIONS_2026-12-04.md` §5；`docs/elegance/GALLERY_GAP_2026-12-04.md` §1.3 V2。
任务书 `tasks/dc-2-combobox-border.md`。分支 `oc/dc-2`。

## 范围修正：MetroDropdownMenu 没有触发器

任务书假定 `MetroDropdownMenu` 与 `MetroSelectorFlyout` 各有一个触发器。实际只改了后者：

- `MetroDropdownMenu` 是**纯弹层**（`render` 只画遮罩 + 面板），没有触发器；Gallery 上「菜单」那个
  按钮是 `kanesumi-gallery/src/app.rs` 手绘的（`render_page_controls` 里 `fill_rounded_rect` +
  `scene.text`），不属于控件库。该手绘触发器会随 dg-3 页面重建一并退役，本卡不碰 Gallery。
- `MetroSelectorFlyout::render` 自己画触发器，是 V2 真正的控件实现位置。

## 改动

`kanesumi-controls/src/style.rs` 新增 crate 内私有 `alt_overlay(theme, alpha)`：按 `theme.scheme`
亮色叠黑、暗色叠白再乘透明度，对应 UWP `AltMediumLow` 40% / `AltMedium` 60%（themeresources
L207–229 / L4121–4145）。不改 `kanesumi-core`。

`kanesumi-controls/src/selector_flyout.rs` 普通方案触发器四态：

| 状态 | 底 | 边框 | 令牌 / 出处 |
|---|---|---|---|
| 常态 | `alt_overlay(0.4)` | `colors.control_stroke` | AltMediumLow；BaseMediumLow（L662 / L675） |
| 悬停 | `alt_overlay(0.6)` | `alt_overlay(0.6)` | AltMedium；BaseMedium（L663 / L676） |
| 按下 | `colors.control_fill` | `colors.control_stroke` | ListMedium；BaseMediumLow（L664 / L677） |
| 禁用 | `colors.control_fill` | `colors.control_fill` | BaseLow；BaseLow（L665 / L678） |

边框统一 2 px，画在 32 高的触发器矩形上，不改变量测高度。键盘焦点的强调色衬底与透明边框保留
（UWP 聚焦边框 `ComboBoxBackgroundBorderBrushFocused` = 全透明，L667）。高对比分支未动。

`dropdown_menu.rs` 的测试注释更正为：面板不画边框是正典「版式贴边」；触发器按 UWP 画 2 px 边框。

## 测试

新增五条（`selector_flyout.rs` `mod tests`）：

- `trigger_draws_two_px_border_normal`（亮 / 暗各一）
- `trigger_hover_uses_base_medium_border`
- `trigger_pressed_uses_list_medium_fill`
- `trigger_disabled_uses_base_low`
- `trigger_height_stays_32`

验收输出汇总：

```
cargo test -p kanesumi-controls --lib selector_flyout -- --test-threads=1
test result: ok. 16 passed; 0 failed
cargo test -p kanesumi-controls --lib dropdown_menu -- --test-threads=1
test result: ok. 41 passed; 0 failed
cargo test --workspace -- --test-threads=1
全部 ok（无 failed）
cargo clippy --workspace --all-targets
EXIT=0（仅 main 既有告警；本卡三个文件无告警）
```

## 截图（2× 离屏，亲自看过）

- `~/.local/state/kanesumi/dc-2/controls-{light,dark}-2x.png`
- `~/.local/state/kanesumi/dc-2/input-{light,dark}-2x.png`
- 裁切：`~/.local/state/kanesumi/dc-2/triggers-{light,dark}-2x.png`

亮色下「选择」触发器由白底无边变成 40% 灰底 + 2 px 深灰边，与同页 TextBox 同族、在白底上可辨。
暗色下为白 40% 底 + 白 40% 边。「菜单」仍是 Gallery 手绘件（白底无边），待 dg-3 重建。
