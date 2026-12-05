# dg-3a · 旧页迁移 + 翻缺省（交付，部分阻塞）

上位：`docs/elegance/tasks/dg-3-migrate-pages.md`。分支 `oc/dg-3a`。
**状态：迁移页与缺省已落地；行为类旧测试尚未逐条重写（见 §四，阻塞）。**

## 一、迁移表（27 页，四态）

| 新页 | 旧页 | 示例 | 状态 |
|---|---|---|---|
| color | 设计令牌 | 主题色值列表（从主题读） | ✅ 截图 |
| typography | 设计令牌 | 8 档字号 / 行高 | ✅ |
| progress-bar / progress-ring | 动画 | 确定进度 0.4 / 0.6 | ✅ |
| easing | 动画 | UWP 缓动族说明 + 进度条 | ✅（仅说明，无逐曲线动画） |
| rich-text-block | 动画 | 三 run 混排（含链接样式） | ✅ |
| toggle-switch / app-bar-button / pivot / list / drop-down-button / combo-box / context-menu / content-dialog | 控件 | 各 1 个示例 | ✅（context-menu / content-dialog 为静态展示） |
| text-box / password-box / number-box / auto-suggest-box / items-repeater / check-box / slider | 输入 | 各 1 个示例；number 初值 1024（V5） | ✅ |
| split-view / status-bar | 结构 | 各 1 个示例 | ✅（status-bar 无图标，见 §六） |
| tile | 磁贴 | Medium 磁贴 | ✅ |
| window | 窗口 | 标题栏 | ✅ |
| text-editor / selectable-text | 编辑器 | 编辑器 / 只读文本 | ✅ |

旧页底部「计数 0 · 右键任意位置试试」未迁；右键演示归 `context-menu` 页（静态）。
目录表新增 4 项（easing / combo-box / items-repeater / window），3 项改名（app-bar-button / pivot / content-dialog），共 **60 个控件、13 分类**。

## 二、环境钩子

| 钩子 | 旧位置 | 新位置 / 语义 |
|---|---|---|
| `THEME` / `PAGE` / `WINDOW` | dg-1 已接 | 不变；`window` 旧值改映射 `Control("window")` |
| `DRIVE=scroll` | `main.rs` 54–62、`drive` 模块 87–126 | `GalleryV2::tick`：0.3 s 后指针 (22%,82%)，每帧 48 px，到点退出；初始页固定 `items-repeater` |
| `DRIVE_SECS` | `main.rs` 55–59 | `env::scroll_drive()`（缺省 10 s） |
| `EDITOR_FOCUS` | `app.rs` 733–745 | 页把编辑器 id 放进 `PageShared.focus`；`tick` 进入 text-editor 页后聚焦一次 |
| `COPY_AT_START` | `app.rs` 723–730 | `pending_copy` + `take_clipboard_copy()` |
| `SCROLL_SNAPSHOT` | `app.rs` 4572–4578（**测试内**） | ❌ 未搬：旧钩子只在旧滚动测试里；新页滚动测试未写，故无等价落点 |

## 三、翻缺省

- 新外壳**默认启用**；`KANESUMI_GALLERY_LEGACY=1` 回到旧 `App`。
- `KANESUMI_GALLERY_V2` 废弃但仍接受（任意值 = 使用新外壳）。
- `no_ether_env_check.sh` 需要旧 app id，GalleryV2 的 `app_id` 已改回 `org.ether.gallery`。

## 四、旧测试分类（49 + 2 条）

**2026-12-05 补（dg-3a2）**：下表 34 条「待重写」已全部在新外壳重写，逐条对照与 4 处
按新结构改写见 `reports/dg-3a2.md`；旧 `app.rs` 测试未删未改，等 dg-3b 统一退役。
下表保留当时的分类，作为迁移面记录。

| 旧测试 | 测什么 | 处理 |
|---|---|---|
| `switch_toggles_on_click` | 开关点击切换 | 待重写（本段未迁移，阻塞） |
| `demo_tiles_are_opaque` | 旧磁贴透明度 | 建议退役（旧手摆几何 / 旧页结构） |
| `editor_page_types_and_wraps` | 编辑器输入与换行 | 待重写（本段未迁移，阻塞） |
| `selectable_text_select_all_and_copy` | 只读文本全选 / 复制 | 待重写（本段未迁移，阻塞） |
| `cursor_is_text_over_input_areas` | 输入区光标形状 | 待重写（本段未迁移，阻塞） |
| `clipboard_paste_and_copy_requests` | 剪贴板请求 | 待重写（本段未迁移，阻塞） |
| `window_page_buttons_set_requests` | 窗口按钮请求 | 待重写（本段未迁移，阻塞） |
| `animation_page_keeps_requesting_frames` | 动画页持续请求帧 | 待重写（本段未迁移，阻塞） |
| `tabs_select_on_click` | 页签点击选中 | 待重写（本段未迁移，阻塞） |
| `list_selects_on_click` | 列表点击选中 | 待重写（本段未迁移，阻塞） |
| `accent_button_opens_dialog` | 强调按钮打开对话框 | 待重写（本段未迁移，阻塞） |
| `dropdown_toggles_and_selects` | 下拉按钮展开 / 选择 | 待重写（本段未迁移，阻塞） |
| `selector_selects_item` | 下拉框选择 | 待重写（本段未迁移，阻塞） |
| `render_produces_scene_with_text` | 旧页整帧文本 | 建议退役（旧手摆几何 / 旧页结构） |
| `scroll_over_list_scrolls_it` | 列表滚轮 | 待重写（本段未迁移，阻塞） |
| `list_hover_tracks_row` | 列表悬停 | 待重写（本段未迁移，阻塞） |
| `scroll_outside_list_is_ignored` | 列表外滚动不透传 | 待重写（本段未迁移，阻塞） |
| `declarative_footer_routes_click` | 旧页脚注入命中 | 建议退役（旧手摆几何 / 旧页结构） |
| `tiles_page_renders_tile_fills` | 旧磁贴页填充 | 建议退役（旧手摆几何 / 旧页结构） |
| `tiles_page_nav_switches_page` | 旧磁贴页导航 | 建议退役（旧手摆几何 / 旧页结构） |
| `tiles_hover_sets_tile_state` | 旧磁贴悬停 | 建议退役（旧手摆几何 / 旧页结构） |
| `nav_click_switches_page_from_tiles` | 旧磁贴页侧栏导航 | 建议退役（旧手摆几何 / 旧页结构） |
| `nav_click_switches_page` | 旧侧栏导航 | 建议退役（旧手摆几何 / 旧页结构） |
| `catalog_and_side_rail_share_visible_navigation_geometry` | 旧目录/侧栏共享几何 | 建议退役（旧手摆几何 / 旧页结构） |
| `compact_catalog_scroll_keeps_footer_and_navigation_clicks_separate` | 旧目录滚动与页脚命中 | 建议退役（旧手摆几何 / 旧页结构） |
| `catalog_has_no_footer_and_side_settings_toggles_theme` | 旧目录无页脚 / 设置切主题 | 建议退役（旧手摆几何 / 旧页结构） |
| `appearance_pack_is_pinned_and_drives_control_radius` | 外观包固定值 | 建议退役（旧手摆几何 / 旧页结构） |
| `non_controls_page_ignores_widget_clicks` | 非控件页忽略点击 | 建议退役（旧手摆几何 / 旧页结构） |
| `textbox_focus_and_type_via_keyboard` | 文本框聚焦与键入 | 待重写（本段未迁移，阻塞） |
| `textbox_ctrl_shortcuts_work` | 文本框 Ctrl 快捷键 | 待重写（本段未迁移，阻塞） |
| `slider_click_sets_value` | 滑块点击取值 | 待重写（本段未迁移，阻塞） |
| `slider_drag_continues_and_releases` | 滑块拖动 / 释放 | 待重写（本段未迁移，阻塞） |
| `slider_outside_hit_ignored` | 滑块外点击忽略 | 待重写（本段未迁移，阻塞） |
| `password_typing_masks` | 密码掩码 | 待重写（本段未迁移，阻塞） |
| `checkbox_toggles` | 复选框切换 | 待重写（本段未迁移，阻塞） |
| `number_step_up_down` | 数字步进 | 待重写（本段未迁移，阻塞） |
| `suggest_filters_on_typing` | 联想过滤 | 待重写（本段未迁移，阻塞） |
| `ime_preedit_commit_flow_updates_textbox` | IME 预编辑 / 提交 | 待重写（本段未迁移，阻塞） |
| `ime_events_route_to_focused_control_only` | IME 只路由焦点控件 | 待重写（本段未迁移，阻塞） |
| `ime_delete_surrounding_removes_bytes` | IME 删除周边 | 待重写（本段未迁移，阻塞） |
| `ime_focus_exposes_surrounding_and_caret` | IME 上下文 | 待重写（本段未迁移，阻塞） |
| `command_bar_opens_only_on_selection_and_routes` | 命令栏随选中开启 | 待重写（本段未迁移，阻塞） |
| `command_bar_closes_when_selection_clears` | 命令栏随选中清除关闭 | 待重写（本段未迁移，阻塞） |
| `dropdown_cascade_opens_submenu_on_hover` | 菜单级联悬停 | 待重写（本段未迁移，阻塞） |
| `virtual_list_scrolls_and_selects` | 虚拟列表滚动 / 选中 | 待重写（本段未迁移，阻塞） |
| `virtual_list_render_clips_to_viewport` | 虚拟列表裁剪 | 待重写（本段未迁移，阻塞） |
| `dialog_button_press_records_result` | 对话框按钮结果 | 待重写（本段未迁移，阻塞） |
| `navigation_drives_shell_pages` | 旧外壳页切换 | 建议退役（旧手摆几何 / 旧页结构） |
| `metro_shell_renders_chrome_with_theme` | 旧外壳 chrome | 建议退役（旧手摆几何 / 旧页结构） |
| `declarative_button_renders_and_hits` | 旧声明式按钮绘制/命中 | 建议退役（旧手摆几何 / 旧页结构） |
| `action_routes_to_app_behavior` | 旧动作路由 | 建议退役（旧手摆几何 / 旧页结构） |
| `page_tree_is_complete` | 旧 pages 树完整 | 建议退役（旧手摆几何 / 旧页结构） |
| `palette_derives_from_theme` | 旧色板来自主题 | 建议退役（旧手摆几何 / 旧页结构） |

## 五、门

| 门 | 命令 | 结果 |
|---|---|---|
| no-ether 环境 | `KANESUMI_GALLERY_BIN=… no_ether_env_check.sh` | **PASS**（空 HOME 下无 ether 目录，诊断落 `kanesumi/org.ether.gallery`） |
| 跨桌面门（子集） | `cross_de_gate.sh … --only sway --renderers cpu --scales 1 --no-perf` | **通过**（sway 7/8，`05-hover-close` 声明跳过：headless 无指针注入） |
| 跨桌面门（全量） | 未跑：4 合成器 × 2 渲染 × 2 倍率耗时过长 | ❌ 未运行 |

## 六、截图与逐页自查

目录：`~/.local/state/kanesumi/dg-3/`（960×630@2×，亮/暗，共 150 张 = 75 页 × 2 主题）。

抽查结论（全部页同一骨架，左缘一致、无占位图）：开关页控件与卡片对齐；项重复器 40 行可滚；
对话框页标题/正文齐全（按钮需 `DialogButtons` 配置，故本页无按钮）；状态栏 A/B 为纯文字；
磁贴 / 标题栏 / 编辑器 / 只读文本均正常出图；无 `Rect::new`（`rg` 0 处）。

## 七、控件问题（未修，登记 `docs/VISUAL_ISSUES.md`）

| 现象 | 页 | 说明 |
|---|---|---|
| 状态栏项没有图标入口 | status-bar | `StatusItem` 只有 label / active，V5 要求的 `Symbol` 项无法实现 |
| Expander 展开箭头偏大 | 所有源代码块 | 12 px chevron 视觉上比 WinUI 大，属既有控件视觉 |
| Dialog 独立 Widget 无按钮 | content-dialog | 按钮只在 `DialogButtons` + `show_modal` 路径生成 |

## 八、四态

- ✅ 已落地：27 个迁移页、60 项目录、缺省翻转、5 个钩子中 4 个、两门（子集）。
- ⚠️ 部分：行为类旧测试未重写（§四）；迁移页多为 1 个静态示例，交互深度低于旧页。
- ❌ 未做：`SCROLL_SNAPSHOT` 等价测试、跨桌面门全量。
- 🚫 不删：旧 `app.rs` 页面与测试（dg-3b 批复后）。
