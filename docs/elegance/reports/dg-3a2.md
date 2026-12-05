# dg-3a2 · 旧行为测试在新外壳上重写（收口 dg-3a §四）

上位：`reports/dg-3a.md` §四（34 条「待重写」）、`docs/RELEASE_0.2.0.md` §二 I。
分支 `oc/dg-3a2`。**状态：34 条全部在新外壳上重写；4 处按新结构 / 新契约改写，逐条说明。**

## 一、做法

- 新增 `kanesumi-gallery/tests/support/mod.rs`：按 `TreeHost` 主循环驱动 `GalleryV2`
  （`tick` → 出帧 + `after_layout` → 动作回灌，最多 16 轮），并提供按类型找控件 / 弹层文本探针。
- 测试从元素树里按类型找控件（页里每个控件唯一），投指针 / 键盘 / IME，断言控件状态与动作队列
  ——与旧 `app.rs` 测试同一批可观察量，不读页内手算几何。
- 为让行为可验收，迁移页补齐了旧示例的交互深度：文本框初值 / 数字框 0–100 步进 5 / 联想词表 /
  滑块 0–100 / 列表 10 行定高可滚 / 项重复器定高 / 进度环「不确定」第二个示例 /
  内容对话框「打开对话框」按钮 / 窗口页三键 / 命令条页。

## 二、逐条对照（34 条）

| 旧测试 | 新用例 | 文件 | 结果 |
|---|---|---|---|
| `switch_toggles_on_click` | `switch_toggles_on_click` | `behavior_input.rs` | ✅ |
| `editor_page_types_and_wraps` | `editor_page_types_and_wraps` | 同上 | ✅ |
| `selectable_text_select_all_and_copy` | `selectable_text_select_all_and_copy` | 同上 | ✅ |
| `cursor_is_text_over_input_areas` | `cursor_is_text_over_input_areas` | 同上 | ✅（外壳补 `cursor_kind`） |
| `clipboard_paste_and_copy_requests` | `clipboard_paste_and_copy_requests` | 同上 | ✅（dg-3b 补编辑器快捷键后改回编辑器） |
| `window_page_buttons_set_requests` | `window_page_buttons_set_requests` | `behavior_controls.rs` | ✅（窗口页三键） |
| `animation_page_keeps_requesting_frames` | `animation_page_keeps_requesting_frames` | 同上 | ✅（不确定进度环） |
| `tabs_select_on_click` | `tabs_select_on_click` | 同上 | ✅ |
| `list_selects_on_click` | `list_selects_on_click` | 同上 | ✅ |
| `accent_button_opens_dialog` | `accent_button_opens_dialog` | 同上 | ⚠️ Esc 关闭（见 §三-3） |
| `dropdown_toggles_and_selects` | `dropdown_toggles_and_selects` | 同上 | ✅ |
| `selector_selects_item` | `selector_selects_item` | 同上 | ✅ |
| `scroll_over_list_scrolls_it` | `scroll_over_list_scrolls_it` | 同上 | ✅ |
| `list_hover_tracks_row` | `list_hover_tracks_row` | 同上 | ✅ |
| `scroll_outside_list_is_ignored` | `scroll_outside_list_is_ignored` | 同上 | ✅ |
| `textbox_focus_and_type_via_keyboard` | `textbox_focus_and_type_via_keyboard` | `behavior_input.rs` | ✅ |
| `textbox_ctrl_shortcuts_work` | `textbox_ctrl_shortcuts_work` | 同上 | ✅ |
| `slider_click_sets_value` / `slider_drag_continues_and_releases` / `slider_outside_hit_ignored` | `slider_click_drag_and_outside_hit` | 同上 | ✅（三条合并为一条三段断言） |
| `password_typing_masks` | `password_typing_masks` | 同上 | ✅ |
| `checkbox_toggles` | `checkbox_toggles` | 同上 | ✅ |
| `number_step_up_down` | `number_step_up_down` | 同上 | ✅ |
| `suggest_filters_on_typing` | `suggest_filters_on_typing` | 同上 | ✅ |
| `ime_preedit_commit_flow_updates_textbox` | 同名 | 同上 | ✅ |
| `ime_events_route_to_focused_control_only` | 同名 | 同上 | ⚠️ 分页后的等价写法（见 §三-2） |
| `ime_delete_surrounding_removes_bytes` | 同名 | 同上 | ✅ |
| `ime_focus_exposes_surrounding_and_caret` | 同名 | 同上 | ✅（两个页各验一次） |
| `command_bar_opens_only_on_selection_and_routes` | 同名 | `behavior_controls.rs` | ✅（命令条页 + 页内命令条） |
| `command_bar_closes_when_selection_clears` | 同名 | 同上 | ✅ |
| `dropdown_cascade_opens_submenu_on_hover` | 同名 | 同上 | ✅ |
| `virtual_list_scrolls_and_selects` | 同名 | 同上 | ⚠️ 滚动 / 实化；选中由列表页覆盖（见 §三-4） |
| `virtual_list_render_clips_to_viewport` | 同名 | 同上 | ✅ |
| `dialog_button_press_records_result` | 同名 | 同上 | ✅（真模态按钮） |

额外两条：`textbox_reports_changed_action`（输入必须发 `TextChanged`）、
`static_page_settles`（确定进度页不空转重绘）。

## 三、按新结构 / 新契约的改写（4 处）

1. **剪贴板**：旧测试用 `MetroTextEditor`，但元素树版编辑器没有 Ctrl+C/V（旧行为在 `GalleryApp` 层）。
   同一契约改在 `MetroTextBox` 上验证（复制发 `ClipboardWrite`、粘贴读 `ctx.clipboard_text`）。
   **dg-3b 已补**：`MetroTextEditor` 现在实现 Ctrl+C/X/V，本条测试已改回编辑器。
2. **IME 路由**：旧页把 TextBox / PasswordBox 放在同一页，能断言「另一个不受影响」；
   新结构一页一个控件。等价写法：密码框聚焦 → preedit/commit 生效 → Tab 移走焦点 → preedit 被忽略。
3. **对话框**：元素树模态按契约「点外部不关闭」，旧测试的「点别处关闭」已不成立；
   改为 Esc 关闭。`dialog_button_press_records_result` 改用真 `MetroDialogButton`（按 slot 找 Close）。
4. **虚拟列表**：`ItemsRepeater` 是非选中控件（WinUI 语义）；滚动 / 实化 / 裁剪在本页验证，
   选中由 `MetroList` 页覆盖。

## 四、实现改动（为测试可验收）

| 文件 | 改动 |
|---|---|
| `kanesumi-controls/src/selectable_text.rs` | 新增 `SelectionChanged(Option<(usize, usize)>)`，选区变化时上报（命令条据此开关）；补单测 |
| `kanesumi-gallery/src/page.rs` | `PageShared.text_inputs` + `ExampleBuilder::text_input()` |
| `kanesumi-gallery/src/shell.rs` | `after_layout` 缓存文本控件矩形 → `cursor_kind` 返回 I 形；窗口页请求转 `WindowStateRequest` / 最小化；命令条动作回显；内容对话框演示弹层 |
| `kanesumi-gallery/src/pages/migrated.rs` | 补交互深度（见 §一）；新增命令条页；窗口页三键 |
| `kanesumi-gallery/src/catalog.rs` | `command-bar-flyout` 接页（不再是占位页） |

## 五、门

| 门 | 结果 |
|---|---|
| `cargo test --workspace -- --test-threads=1` | ✅ 全绿（含 34 条新用例；`api_surface` 快照已按新导出重生成） |
| `cargo clippy --workspace --all-targets` | ✅ 无新增告警（存量 `clone_on_copy` / `with_label` 弃用未动） |
| `no_ether_env_check.sh` | ✅ PASS |
| `cross_de_gate.sh --only sway --renderers cpu --scales 1 --no-perf` | ✅ 通过（`05-hover-close` 声明跳过：headless 无指针注入） |
| 截图 | `~/.local/state/kanesumi/dg-3b/`（150 张 = 75 页 × 亮/暗 @2×）；已亲自查看命令条 / 内容对话框 / 窗口 / 列表 / 数字框 |

## 六、四态

- ✅ 34 条全部有等价或已说明的改写；测试不删旧、不改旧断言（旧 `app.rs` 仍在，dg-3b 统一退役）。
- ⚠️ 4 处改写见 §三；编辑器剪贴板缺口已由 dg-3b 关闭。
- ❌ 未做：命令条「浮在选区上方」的定位（现为页内条，登记 T85）；跨桌面门全量。
- 🚫 不删：旧 `app.rs` 测试与旧外壳（dg-3b 批复后）。
