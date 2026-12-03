# tp-g1 · 无障碍动作回灌

分支 `tp/g1`，自 `origin/main` `4b8089c` 拉出。Linux，独立
`CARGO_TARGET_DIR=/home/rain/kt/target-l1g`；诊断与日志在 `~/.local/state/kanesumi/tp-g1/`。

## 结论

`ActionRequest` → 元素树动作的纯映射、跨线程动作队列与 `TreeHost` 动作入口已接通：读屏的
Click / Focus 走与真实指针 / 键盘相同的路由。AT-SPI 私有总线实测 `DoAction(0)` 点按钮成功
（探针收到 `CLICK 1`）。Expand / Collapse / SetValue 因元素树事件表表达不了而**不声明、不映射**，
映射表与理由见 §一。

## 一、动作映射表

声明与映射共用同一张表（`actions_for_node` / `actions_for_item` 决定发布时写进 `Node` 的动作，
`map_action` 用 `Node::supports_action` 校验请求），所以「声明了却做不到」在结构上不可能出现。

| AccessKit `Action` | 声明条件 | 产出 `A11yAction` | 执行路径 |
|---|---|---|---|
| `Click` | 可点角色（Button / CheckBox / Switch / ListItem / TreeItem / TabItem / MenuItem）且未禁用 | `Click { at }`，`at` = 目标矩形中心（**元素树内容坐标**） | `pointer_move` → `pointer_down` → `pointer_up`（左键），走真实命中 |
| `Focus` | `focusable` 且未禁用（合成项除外：无框架 id） | `Focus { target: WidgetId }` | `Tree::focus(target, keyboard = false)` |
| `Expand` / `Collapse` | 不声明 | `None` | — |
| `SetValue` | 不声明 | `None` | — |
| 其余（`Blur` / `Scroll*` / `ShowContextMenu` / `CustomAction` …） | 不声明 | `None` | — |
| 陈旧 `NodeId` / 禁用节点 / 零面积矩形 / 合成项的 `Focus` | — | `None` | — |

不声明 Expand / Collapse / SetValue 的理由：`kanesumi_element::Event` 没有展开 / 收起事件，
`MetroTreeView` 的展开是箭头点击的内部状态、没有公共 API；`Event::Commit` 是「在光标处插入」
而非「替换整个值」。按 `kanesumi-a11y/src/lib.rs` 头注的铁律——声明了却做不到比不声明更糟——
这三类只留在映射表里写明不支持，不做语义近似。

## 二、接线

- **`kanesumi-a11y`**：`A11yAction`（纯意图）、`ActionQueue`（`Arc<Mutex<Vec<ActionRequest>>>`）、
  `map_action(request, update, snapshot)`。`accesskit_unix` 的 `ActionHandler` 换成
  `atspi::ForwardActions`：D-Bus 线程只入队，不碰元素树。
- **`kanesumi-harness`**：`TreeHost::handle_a11y_action` 是动作入口（执行映射 + 真实输入路由 +
  `drain_actions`）；`App::update` 开头 `poll_a11y_actions` 取走队列。`enable_a11y` 在 Linux 上
  从 `AtspiBridge::actions()` 取队列，非 Linux 留一个空队列。
- **坐标**：动作路径用 `update()`（offset 0）映射，点击点直接投进树的内容坐标系；
  `content_origin` 只用于 `publish_a11y` 把 bounds 报给读屏。a2d 之后主表面是整窗，若动作路径
  再叠一次外框内缩，点击会整体落到标题栏以下 —— 单测
  `a11y_click_uses_tree_coordinates_not_window_coordinates` 用「按钮下方 8px 就是输入框」反证：
  叠偏移时按钮点击计数为 0。

## 三、验收

命令原样执行（`CARGO_TARGET_DIR=/home/rain/kt/target-l1g`），日志汇总在
`~/.local/state/kanesumi/tp-g1/acceptance.log`。

| 命令 | 退出码 | 汇总行 |
|---|---|---|
| `cargo test -p kanesumi-a11y` | 0 | 1 / 10 / 8 / 0 全 ok（lib / action_mapping / tree_mapping / doc） |
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 0 | `294 passed; 0 failed; 1 ignored`（既有 font_mmap） |
| `cargo test -p kanesumi-harness --lib --features a11y -- --test-threads=1` | 0 | `299 passed; 0 failed; 1 ignored`（多出 5 条 a11y，含本任务 4 条） |
| `cargo run -p kanesumi-element --example api_surface` | 0 | 输出与 `docs/API_SURFACE.txt` `diff` 为空 |
| `cargo test -p kanesumi-element --test api_surface` | 0 | `1 passed` |
| `cargo clippy -p kanesumi-a11y -p kanesumi-harness --all-targets` | 0 | 无 error；告警均为既有，`kanesumi-a11y` 与新加代码零告警 |
| `cargo clippy … --features kanesumi-harness/a11y` | 0 | 同上 |

`docs/API_SURFACE.txt` 重新生成，diff 只有新增 7 行（清单见 §四）。

## 四、新增公共项

`kanesumi-a11y`（全部无条件编译）：

- `pub enum A11yAction { Click { at: Point }, Focus { target: WidgetId } }`（`#[non_exhaustive]`）
- `pub struct ActionQueue` + `new` / `push` / `drain`
- `pub fn map_action(&ActionRequest, &TreeUpdate, &AccessNode) -> Option<A11yAction>`
- `AtspiBridge::actions() -> ActionQueue`（`at-spi` feature）
- 重导出：`A11yActionKind`（`accesskit::Action`）、`A11yActionRequest`、`A11yTreeId`

`kanesumi-harness`（`a11y` feature）：

- `TreeHost::handle_a11y_action(&mut self, A11yActionRequest) -> bool`

## 五、AT-SPI 实测到哪一步

`pyatspi` 本机未安装（Arch 无 `python3-pyatspi`），故用 `gdbus` 直接走**同一份 AT-SPI D-Bus
接口**（`org.a11y.atspi.Action`，pyatspi / Orca 底下也是它），不是模拟。

环境坑（本机 at-spi2-core 2.62 / Arch，均为一次性隔离，不碰在用 Plasma 会话）：

1. 必须在 `dbus-run-session` 里跑，否则 `org.a11y.Bus` 已被用户会话占用。
2. 该版 launcher 拒绝 `--a11y=1`（连 `--help` 都报 usage），改为起私有总线后用
   `Properties.Set org.a11y.Status IsEnabled true` 触发适配器激活。
3. 隔离会话里 registryd 的 systemd 激活失败，需手动起 `/usr/lib/at-spi2-registryd`。

结果（`~/.local/state/kanesumi/tp-g1/atspi-action.log`）：

```text
注册表 = ([(':1.3', objectpath '/org/a11y/atspi/accessible/root')],)
  /org/a11y/atspi/accessible/0/73786976294838206464 name=(<'确定'>,) role=(uint32 43,)
      actions=([('click', '', '')],)
  /org/a11y/atspi/accessible/0/55340232221128654848 name=(<'说明文本'>,) role=(uint32 29,)
      actions=UnknownInterface 'org.a11y.atspi.Action'
DoAction(0) → (true,)
探针日志 atspi-click.log → CLICK 1
```

即：按钮在总线上声明了且只声明了 `click`，静态文本没有动作接口；读屏侧点一下，应用真的收到
`ButtonClicked`。探针是**仓外临时件**（`/home/rain/kt/g1-probe/`，`src/main.rs` + `run.sh`），
不入仓、不改产品代码。

## 六、四态

- ✅ **实测通过**：上表全部命令；AT-SPI 端到端 `DoAction` → `CLICK 1`；Click / Focus / 禁用 /
  陈旧 NodeId / 合成项 / 全 22 种动作 × 4 类目标的映射单测；坐标不叠外框内缩的反证。
- ⚠️ **只编译 / 没测**：非 Linux 的 `#[cfg(not(target_os = "linux"))]` 空队列分支（本机 Linux，
  未编译到）；Windows UIA 未碰（任务书明确不做）。
- ❌ **没做**：Expand / Collapse / SetValue 的实际执行（事件表表达不了，见 §一）；Orca 本体
  未跑（pyatspi 未装，协议层已用 gdbus 实测）；真实合成器会话里的读屏联调未做（探针无窗口）。
- 🚫 **已知不做**：控件动作语义与命中算法一行未改；未新增依赖；未动 tp-b5 的触摸路由。

## 七、边界与范围外发现

改动文件：

- `kanesumi-a11y/src/lib.rs`、`kanesumi-a11y/src/atspi.rs`
- `kanesumi-a11y/tests/action_mapping.rs`（新增 10 条）、`kanesumi-a11y/tests/tree_mapping.rs`
- `kanesumi-harness/src/tree_host.rs`
- `docs/API_SURFACE.txt`、本报告

`kanesumi-a11y/tests/tree_mapping.rs` 的旧断言 `no_actions_are_advertised_yet`（立件前是只读桥，
断言「一个动作都不声明」）翻转为 `advertised_actions_are_all_executable`：判据不变——声明了就必须
做得到——方向相反。它现在逐节点断言「声明了 Click / Focus 的都能映射出动作，且表外动作一律不声明」。

范围外发现（只报告，不修）：

- `scripts/a11y_linux.sh` 在本机不可用：launcher 路径写死 `/usr/libexec/at-spi-bus-launcher`
  （Arch 在 `/usr/lib/`），且 `--a11y=1` 被 2.62 版拒绝。建议另立一张环境适配书。
- 合成项（菜单行 / 列表行）的点击靠矩形中心命中宿主控件，宿主若是 `MetroTreeView` 这类
  「点行只选中、展开靠箭头」的控件，读屏的 Expand 仍无处表达（同 §一）。
- 未推送；本分支只有本地提交。
