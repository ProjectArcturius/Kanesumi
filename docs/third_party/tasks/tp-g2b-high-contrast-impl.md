# tp-g2b：高对比实现（portal `contrast` → 8 系统色 → 控件状态）

公共规矩见 `README.md`；分支 `tp/g2b`，L2。依据：`THIRD_PARTY_PLAN.md` §〇-3 第 12 条、§〇-4 第 18 条；
正典 Ether `docs/KANESUMI_DESIGN.md` §Ⅵ（下称「正典」）；取证 `docs/research/high_contrast/README.md`（下称「取证」）
与逐键全表 `mapping.md`。

## 为什么

门户的 `contrast` 键已经读到了：`kanesumi-platform/src/settings/portal.rs:36` 把 1 解析成 `ContrastPreference::High`，
`Appearance.contrast` 也走完了覆盖链（`settings/mod.rs:198`）。但 harness 只消费 `color_scheme`
（`kanesumi-harness/src/system_theme.rs:212`），`MetroTheme` 只有 dark / light（`kanesumi-core/src/theme.rs:69`），
所以用户开了高对比，Kanesumi 应用没有任何变化。

## 做什么

1. **色板**（`kanesumi-core`）：新增 `HighContrastPalette`，8 个字段按 UWP 命名（`window` / `window_text` / `hotlight` /
   `gray_text` / `highlight` / `highlight_text` / `button_text` / `button_face`）；四套预置常量
   `HC_BLACK` / `HC_WHITE` / `HC_1` / `HC_2`，数值照抄取证 §2.2，每个常量注释写 `.theme` 文件名与行号。
2. **主题**：`MetroTheme` 新增高对比构造（如 `MetroTheme::high_contrast(palette)`）与一个可查询的高对比标记。
   **不得给 `ColorScheme` 加变体**——它没有 `#[non_exhaustive]`，加变体会打破 Ether 的穷举 match；`MetroTheme` 本身是
   `non_exhaustive`，加字段不破坏。构造时按正典 §Ⅵ-3 角色表填 `MetroColors` / `StatusColors` / `MetroIndication` /
   `overlay_color`（Window × 0.6）。`MetroColors` 每个字段都要归到一个角色，归不进去的列进报告，不自造颜色。
3. **接线**（`kanesumi-harness`）：`system_theme.rs` 解析外观时，`contrast == High` → 高对比主题，色板默认 `HC_BLACK`；
   色板选择只做一个 Override 级入口（环境变量或主题文件键，名字自定），登记 `CANON_VS_TEMPORARY.md`。值变化即时切换，
   与深浅切换走同一通路。
4. **控件**（`kanesumi-controls`）：按正典 §Ⅵ-4 与裁定 18 归族——甲族（有面控件）悬停 / 按下底不变、字与边换 Highlight；
   乙族（项）底换 Highlight、字换 HighlightText；选中、禁用、焦点、弹层照正典。另做三件结构改动：
   - 高对比下 tint 叠加改实色；
   - 透明边框改为 ButtonText，补边的键照取证 §4-3 挑 Kanesumi 有对应的控件；
   - 浮出层不画 `Elevation` 投影。
   控件里写死的 alpha / tint 先 `rg` 出清单写进报告，再逐个改。
5. **测试**：
   - 每个核心控件（Button、TextBox、CheckBox、Switch、List、MenuFlyout、ComboBox、TabRow）的静止 / 悬停 / 按下 / 选中 / 禁用
     五态取色单测，断言结果等于正典表里的那一个系统色；
   - 结构测试：用 `HC_BLACK` 渲染 gallery 各页的 Scene，除白名单（遮罩 0.6、列表行禁用 0.55）外所有颜色 alpha = 1，
     且不出现强调色；
   - 四套色板下 `WindowText / Window`、`ButtonText / ButtonFace`、`HighlightText / Highlight` 对比度 ≥ 4.5。
6. **实机**（t14p）：GNOME 下 `gsettings set org.gnome.desktop.a11y.interface high-contrast true`（预期门户据此给出
   `contrast = 1`，先用 `busctl --user call org.freedesktop.portal.Desktop … ReadOne` 读一次确认，读不到就停下报告），开 gallery 截按钮 / 列表 / 菜单 / 对话框四页，再切回截一次对照。截图放
   `~/.local/state/kanesumi-live/g2b/`。这一步改了用户会话设置，**先问用户**，做完恢复原值。

## 不做什么

- 不做用户自定义颜色，不做 Ether Settings 的高对比页。
- 不改 dark / light 两套方案的现有取值；不改 `ColorScheme` 的变体。
- 不补一手源里没有的规则，比如焦点框加粗（取证 §4-5）。

## 允许改动

`kanesumi-core/src/**`、`kanesumi-controls/src/**`、`kanesumi-harness/src/system_theme.rs`、
`kanesumi-harness/src/lib.rs`（仅重导出）、`kanesumi-gallery/examples/**`（截图用例）、`docs/API_SURFACE.txt`、
`docs/CANON_VS_TEMPORARY.md`、`docs/third_party/reports/tp-g2b.md`。

## 止损

控件逐个改动超过约 15 个文件时停在中间：先交色板 + 主题 + 接线 + 第 5 条列出的 8 个核心控件，剩余控件列清单，
另立 tp-g2c。同一错误三次修不好照公共规矩停手。

## 验收

```text
cargo test -p kanesumi-core -p kanesumi-controls -p kanesumi-harness
cargo run -p kanesumi-element --example api_surface        # diff 逐行贴报告
cargo clippy -p kanesumi-core -p kanesumi-controls -p kanesumi-harness --all-targets
# Ether 侧只读复检（不提交）：
cargo check -p ether -p ether-settings -p ether-launcher -p ether-librarian -p ether-ceyboard -p ether-sysstate
```

报告 `docs/third_party/reports/tp-g2b.md`：结论、命令原样 + 退出码、`MetroColors` 字段到角色的对照表、写死 alpha 清单与
处理结果、截图路径、四态。本分支提交，不推送。
