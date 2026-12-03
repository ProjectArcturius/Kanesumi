# tp-b3 · 动作注册表与快捷键

分支 `tp/b3`，自 `origin/main` `308a82a`（tp-b5 已合入）拉出。Linux，独立
`CARGO_TARGET_DIR=/home/rain/kt/target-l1i`；日志在 `~/.local/state/kanesumi/tp-b3/`。

## 结论

应用内动作注册表已接通：`ActionId` / 显示名 / 键位串 / Alt 助记符收进一张表，注册时检查
重复 id 与快捷键冲突；`TreeHost` 的按键路由先查表（命中即消费，未命中走原路径）；菜单与
命令条的快捷键文本在 measure / paint 时从注册表刷新；Alt 按住期间助记符下划线状态发布给
元素树（只视觉）；注册表动作与 tp-g1 的读屏 `ActionRequest` 共用
`TreeHost::dispatch_action` 这一个入口。不做跨进程全局快捷键，不改菜单 / 命令条布局。

## 一、验收

命令原样执行（`export PATH=$HOME/.cargo/bin:$PATH`，`CARGO_TARGET_DIR=/home/rain/kt/target-l1i`）。

| 命令 | 退出码 | 汇总行 |
|---|---|---|
| `cargo test -p kanesumi-element` | 0 | `169 passed`（lib）+ 其余集成 105 条，合计 `274 passed; 0 failed`；含 `api_surface` 1 passed |
| `cargo test -p kanesumi-controls` | 0 | 18 个测试目标合计 `1215 passed; 0 failed`（含新增 5 条） |
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 0 | `296 passed; 0 failed; 1 ignored`（既有 font_mmap） |
| `cargo run -p kanesumi-element --example api_surface` | 0 | 重生成后与 `docs/API_SURFACE.txt` `diff` 为空 |
| `cargo clippy -p kanesumi-element -p kanesumi-controls -p kanesumi-harness --all-targets` | 0 | 无 error；本任务新增代码零告警；被改文件里只剩既有的 `find_engine` 可折叠 if（测试夹具） |

日志：`~/.local/state/kanesumi/tp-b3/test-element.log`、`test-controls.log`、
`test-harness.log`、`clippy.log`、`api_surface.err`（空）。

## 二、冲突与命中用例

新增单测（`kanesumi-element/src/action.rs`、controls / harness 各一组）：

| 用例 | 判据 |
|---|---|
| `keyspec_parse_and_render_match_ether_syntax` | 与 `ether_types::shortcuts` 同语法的解析 / 渲染、大小写敏感、单独修饰键、非法串拒绝 |
| `conflict_key_treats_letter_shift_as_implied` | `Ctrl+S` 与 `Ctrl+Shift+S` 归一化为同一冲突键；`Ctrl+Tab` / `Ctrl+Shift+Tab` 仍是两键 |
| `register_unregister_and_conflicts` | 注册 / 重复 id（`DuplicateId`）/ `Ctrl+Shift+S` 撞 `Ctrl+S` 返回 `ShortcutConflict { keys, existing, incoming }` 且不改表；注销后键位释放 |
| `set_shortcut_conflicts_and_disabled_actions_are_not_dispatched` | 改绑同样查冲突；禁用动作占位但不命中 |
| `tree_shortcut_preempts_focus_and_queues_command` | `Ctrl+Shift+S` 先于焦点控件命中并入命令队列；未注册组合返回 false；按住连发只派发一次且不把 `s` 漏给焦点 |
| `tree_mnemonic_requires_alt_and_tracks_underline_state` | 修饰事件晚一拍时 `Alt_L` keysym 也发布下划线；`Alt+s` 派发；非 Alt 输入收起 |
| `menu_items_read_shortcut_and_mnemonic_from_registry` | 菜单项从注册表取名字 / 快捷键 / 助记符，改绑后 `sync_actions` 跟着变；未注册动作不生成菜单项 |
| `mnemonic_underline_is_visual_only` | Alt 状态可见时只多一条 1px 下划线，`panel_size` 不变 |
| `command_button_reads_registry_name_and_shortcut` | 命令按钮同源取名字 / 快捷键 |
| `menu_invoked_carries_registry_action` | 点菜单项时 `MenuInvoked.action` 带 `ActionId` |
| `registry_actions_dispatch_through_host_entry` | 快捷键、Alt 助记符、`dispatch_action(HostAction::Registry)` 三条路都落到 `TreeApp::on_command`；未知动作不派发 |

原有键盘行为回归：`kanesumi-element` 全部既有键盘 / 焦点 / 弹层用例照旧通过
（`tests/tree.rs`、`interaction.rs` 共 169 条 lib 用例）；未注册任何动作时
`lookup_shortcut` 恒为 `None`，`key_down_ex` 走原路径。

## 三、键位语义（与 `ether_types::shortcuts` 的差异）

语法完全沿用（Ctrl / Alt / Shift / Super 前缀 + keysym 名），但本层匹配的是逻辑键 `Key`：

- 单字母键的 Shift 位不参与比较，由字符大小写承担 —— `Key::Char('S')` 本身就是 Shift+s
  的产物，若强求绑定写 `Shift+`，`Ctrl+S` 就得按 Ctrl+Shift+S 才触发；`Ctrl+S` 与 `Ctrl+s`
  仍是两个不同键。冲突归一化用同一口径。
- 具名键（`Tab` / `F5` / `Return` / `space` …）Shift 位精确比较。
- `Key::Unknown`（XF86 媒体键、修饰键自身）不参与应用内匹配：那类键归合成器 / 系统。

## 四、第三方最小用法示例（Ctrl+S）

```rust
use kanesumi_controls::MenuItem;
use kanesumi_element::{ActionEntry, ActionId, Tree};
use kanesumi_harness::{HostAction, TreeApp};

struct Editor {
    /* … */
}

impl TreeApp for Editor {
    fn config(&self) -> &kanesumi_harness::AppConfig {
        &self.config
    }

    fn build(&mut self, tree: &mut Tree) {
        // 1. 注册命令：显示名、快捷键、Alt 助记符都在一处。
        tree.actions_mut()
            .register(
                ActionEntry::new("file.save", "保存")
                    .with_shortcut("Ctrl+S")
                    .expect("键位串合法")
                    .with_mnemonic('s'),
            )
            .expect("同一快捷键不得注册两次");
    }

    // 2. 菜单项引用 ActionId；显示名 / 快捷键文本 / 助记符随注册表刷新。
    fn menu_items(&self, tree: &Tree) -> Vec<MenuItem> {
        vec![MenuItem::for_action(tree.actions(), "file.save").expect("已注册")]
    }

    // 3. 命令只实现一次：快捷键、Alt+s、读屏动作、菜单点击都到这里。
    fn on_command(&mut self, _tree: &mut Tree, id: &ActionId) {
        if id.as_str() == "file.save" {
            self.save();
        }
    }
}

// 菜单项被点击时 `MenuInvoked.action` 是 Some(id)，应用把它交回统一入口：
// host.dispatch_action(HostAction::Registry(id));
```

## 五、新增公共项

`kanesumi-element`：

- `Keyspec`（`ctrl/alt/shift/logo/key`）、`Keyspec::parse` / `render` / `matches` /
  `conflict_key` / `is_modifier_only`；`parse_keyspec` / `render_keyspec`；`KeyspecError`。
- `ActionId`、`ActionEntry`（`new` / `with_shortcut` / `with_keyspec` / `with_mnemonic` /
  `disabled` / `shortcut_text`）、`ActionConflict`、`ActionError`、`ActionRegistry`
  （`register` / `unregister` / `get` / `get_mut` / `iter` / `len` / `shortcut_text` /
  `set_shortcut` / `set_enabled` / `lookup_shortcut` / `lookup_mnemonic`）。
- `Tree::actions` / `actions_mut` / `invoke_action` / `take_commands` /
  `mnemonics_visible` / `set_mnemonics_visible`。
- `MeasureCtx::actions`、`PaintCtx::actions` / `mnemonics_visible`。

`kanesumi-controls`：

- `MenuItem.mnemonic` / `MenuItem.action`、`MenuItem::for_action` / `with_mnemonic`；
  `MetroDropdownMenu::sync_actions`。
- `CommandButton.action_id` / `shortcut`、`CommandButton::from_action`；
  `MetroCommandBarFlyout::sync_actions`。
- `MenuInvoked.action`、`CommandInvoked.action`（均 `Option<ActionId>`）。

`kanesumi-harness`：

- `TreeApp::on_command(&mut self, &mut Tree, &ActionId)`（默认空实现）。
- `HostAction`（`Registry(ActionId)`；`a11y` feature 下另有 `A11y(A11yActionRequest)`）。
- `TreeHost::dispatch_action(HostAction) -> bool`；`handle_a11y_action` 改为它的薄包装。

`docs/API_SURFACE.txt` 重生成：新增 66 行、移除 1 行（`tree_host` 再导出改为含
`HostAction`），仅上述条目与导出行变更。

## 六、改了哪些文件

- `kanesumi-element/src/action.rs`（新增）、`lib.rs`、`tree.rs`、`widget.rs`
- `kanesumi-controls/src/{dropdown_menu,menu_bar,menu_flyout,command_bar_flyout}.rs`
- `kanesumi-harness/src/{tree_host,lib}.rs`
- `docs/API_SURFACE.txt`、本报告

未新增依赖；未改菜单 / 命令条布局与既有视觉（除快捷键文本来源与助记符下划线）。

## 七、四态

- ✅ **实测通过**：上表全部命令；注册 / 注销 / 冲突 / 快捷键命中 / Alt 助记符 / 原键盘行为
  单测；菜单与命令条从注册表取文本；`MenuInvoked.action` 随点击到达；外壳统一派发入口。
- ⚠️ **只编译 / 没测**：`a11y` feature 下 `HostAction::A11y` 分支只做了 `cargo check
  --features a11y`；本机未跑读屏联调（tp-g1 已覆盖 AT-SPI 实测，本任务只搬入口，未新增行为）。
- ❌ **没做**：跨进程全局快捷键（任务书明确不做）；菜单栏顶栏标签的助记符下划线（顶层
  header 没有绑定动作，本次只做菜单项）；命令条把快捷键画进按钮（按钮只有字形，快捷键
  文本已随 `CommandButton.shortcut` 提供，供宿主 tooltip / 无障碍使用）；浮动层树内的注册表
  快捷键（注册表按主树路由）。
- 🚫 **已知不做**：XF86 / 修饰键自身的应用内快捷键；Alt 松开事件无法从现有
  `InputEvent` 观察，下划线在「松开 Alt 后的第一个输入」收起（按任务书「Alt 按下时发布」
  的口径实现）。
