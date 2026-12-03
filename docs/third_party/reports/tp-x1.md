# tp-x1 · 冻结前 API 卫生（NE / Debug / 注入点）

分支 `tp/x1`，基于 `main`（`9e10df6`）。只做属性与文档级收敛，未改契约形态、未改行为、未动 `Cargo.toml`。

## 结论

F5 / F6 / F7 / N1 的 8 个枚举全部补上枚举级 `#[non_exhaustive]`；`AcquireOutcome` 与
`LifecycleHandle` 手写 `Debug`（只打印惰性 / 活跃与接收端在位，不打印通道内容）；
N2 的 6 个外壳注入口加 `#[doc(hidden)]` 并注明「外壳注入点，应用不应调用」；
`ARCHITECTURE.md` §7 发布名单与 `Cargo.toml` 对齐（render / structure 不发布）。
五条验收命令全绿，`docs/API_SURFACE.txt` 重新生成后**逐字节无 diff**（原因见 §四）。
新增通配分支只出现在既有下游穷举处，未删测试、未加 `#[allow]`。

## 一、新增属性逐项（`文件:行`）

### 枚举级 `#[non_exhaustive]`（8 项）

| 枚举 | 位置 | 依据 |
|---|---|---|
| `kanesumi_element::Event` | `kanesumi-element/src/event.rs:175` | F5 |
| `InputEvent` | `kanesumi-harness/src/app.rs:170` | F6 |
| `LockEvent` | `kanesumi-harness/src/app.rs:242` | F6 |
| `ImeAction` | `kanesumi-harness/src/app.rs:1062` | F6 |
| `LayerCommand` | `kanesumi-harness/src/layers.rs:100` | F6 |
| `LayerEvent` | `kanesumi-harness/src/layers.rs:143` | F6 |
| `ActionParam` | `kanesumi-platform/src/app/lifecycle.rs:21` | N1 |
| `LifecycleEvent` | `kanesumi-platform/src/app/lifecycle.rs:33` | F7 |
| `AcquireOutcome` | `kanesumi-platform/src/app/lifecycle.rs:54` | F7 |

加之前逐项确认过均无 `#[non_exhaustive]`（`Event` 的 `Drop` 变体原有变体级 NE 保留不动，
枚举级 NE 与它并存无害）。

### 手写 `Debug`（2 项）

- `impl Debug for AcquireOutcome`：`kanesumi-platform/src/app/lifecycle.rs:64`。
  `Primary(handle)` 直接委托句柄的 Debug，`Secondary` 打印 `Secondary`。
- `impl Debug for LifecycleHandle`：`kanesumi-platform/src/app/lifecycle.rs:81`。
  只打印 `state: "active" | "inert"`（由 `stop` 是否在位判定）与 `receiver: "present"`，
  不读通道、不打印事件 / 闭包内容。
- 回归测试：`kanesumi-platform/src/app/lifecycle.rs:416`
  `debug_shows_handle_state_without_channel_contents`（断言惰性态字样、接收端字段、
  不出现事件类型名；`Secondary` 的 Debug 形态）。

### N2 外壳注入点 `#[doc(hidden)]`（6 项，均只加属性 + 注释，未改签名、未删项）

| 项 | 位置 |
|---|---|
| `Platform::publish` | `kanesumi-platform/src/lib.rs:545` |
| `selection::set_reader` | `kanesumi-platform/src/selection.rs:35` |
| `selection::clear_reader` | `kanesumi-platform/src/selection.rs:45` |
| `portal::set_default_parent_window` | `kanesumi-platform/src/portal/mod.rs:162` |
| `portal::clear_default_parent_window` | `kanesumi-platform/src/portal/mod.rs:175` |
| `portal::default_parent_window` | `kanesumi-platform/src/portal/mod.rs:186` |

（`lib.rs:39`、`lib.rs:677` 的 `#[doc(hidden)]` 是原有项，非本次新增。）

### 文档同步

- `docs/third_party/ARCHITECTURE.md` §7：发布名单去掉 render / structure，并注明
  「名单以 `Cargo.toml` 为准」（两者均 `publish = false`），对应 F2。

### 因 NE 必须补的调用方兜底（行为不变）

枚举标 NE 后，下游（别的 crate）穷举必须留通配，故补了 4 处兜底；今日所有既有变体仍走
原分支，只有将来新增变体才会落进兜底：

| 位置 | 兜底语义 |
|---|---|
| `kanesumi-harness/src/platform.rs:520` | 未知 `AcquireOutcome` → 记 warn，按「无单实例」继续（不误判首实例、不退出进程） |
| `kanesumi-harness/src/platform.rs:2922` | 未知 `LifecycleEvent` → 记 warn 并忽略 |
| `kanesumi-gallery/src/app.rs:2716` | 未知 `ActionParam` → 以 `Debug` 形态回显 |
| `kanesumi-gallery/src/app.rs:3264` | 未知 `InputEvent` → 记 debug 日志并忽略 |
| `kanesumi-gallery/examples/transition_demo.rs:113` | 未知 `LayerEvent` → 忽略 |

## 二、验收命令（原样、退出码、汇总）

全部在 `/home/rain/kt/x1`，`CARGO_TARGET_DIR=/home/rain/kt/target-x1`、`CARGO_NET_OFFLINE=true`。

```text
$ cargo test -p kanesumi-element --lib
EXIT=0
test result: ok. 148 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.46s

$ cargo test -p kanesumi-harness --lib -- --test-threads=1
EXIT=0
test result: ok. 288 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 6.53s

$ cargo test -p kanesumi-platform --lib
EXIT=0
test result: ok. 65 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s

$ cargo test -p kanesumi-element --test api_surface
EXIT=0
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

$ cargo clippy -p kanesumi-element -p kanesumi-harness -p kanesumi-platform --all-targets
EXIT=0
（71 条 warning 行，全部落在本次未改动的代码上：element 2 条在 tree.rs、platform 2 条在
lib.rs:246/254 的既有死代码、harness 20/22 条在 popup_* 测试与既有风格项；本次新增行
零告警。无 error。）
```

额外自查（不在验收门内，用于确认 NE 没有打穿工作区）：

```text
$ cargo run -q -p kanesumi-element --example api_surface > docs/API_SURFACE.txt
EXIT=0

$ cargo check --workspace --all-targets
EXIT=0

$ cargo test -p kanesumi-gallery --lib
EXIT=0
test result: ok. 49 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
```

harness 的 1 个 ignored 是既有 `font_mmap`（与本轮无关）。

## 三、改动清单

```
docs/third_party/ARCHITECTURE.md               §7 发布名单
kanesumi-element/src/event.rs                  Event + NE + 注释
kanesumi-harness/src/app.rs                    InputEvent / LockEvent / ImeAction + NE
kanesumi-harness/src/layers.rs                 LayerCommand / LayerEvent + NE
kanesumi-harness/src/platform.rs               2 处 NE 通配兜底（允许清单外，见下）
kanesumi-platform/src/app/lifecycle.rs         ActionParam / LifecycleEvent / AcquireOutcome + NE；
                                               两个手写 Debug；1 条回归测试
kanesumi-platform/src/lib.rs                   publish + #[doc(hidden)]
kanesumi-platform/src/selection.rs             set_reader / clear_reader + #[doc(hidden)]
kanesumi-platform/src/portal/mod.rs            3 个父窗口函数 + #[doc(hidden)]
kanesumi-gallery/src/app.rs                    2 处 NE 通配兜底（允许清单外，见下）
kanesumi-gallery/examples/transition_demo.rs   1 处 NE 通配兜底（允许清单外，见下）
docs/API_SURFACE.txt                           重新生成，内容无变化
docs/third_party/reports/tp-x1.md              本报告
```

新增公共项清单：**无**（只有属性、Debug impl 与测试；没有新增 `pub` 项）。

**允许清单外的三处修**：NE 是给下游看的属性，标上后本仓下游的穷举若不补通配就编不过，
所以 `kanesumi-harness/src/platform.rs` 与两个 gallery 文件各加了通配分支。
`kanesumi-harness/src/platform.rs`、`kanesumi-gallery/src/app.rs` 是 L1 的独占文件，
合并 x1 时若 L1 已改同处会产生小冲突，解法是保留两侧改动（互不重叠，冲突只可能在上下文行）。

## 四、API 快照 diff

```diff
（空）
```

`docs/API_SURFACE.txt` 重新生成前后逐字节一致。原因：扫描器
（`kanesumi-element/tests/api_surface_scan.rs`）按源码行匹配 `pub fn` / `pub struct` /
`pub enum` / `pub trait` 的签名文本，**不认识 `#[non_exhaustive]` / `#[doc(hidden)]`**，
故属性级改动天然不改变快照。由此确认：

- 属性改动没有「把不该藏的项藏掉」——6 个 N2 注入口仍原样在快照里：
  `docs/API_SURFACE.txt:2088`（`clear_default_parent_window`）、`:2089`（`clear_reader`）、
  `:2093`（`default_parent_window`）、`:2130`（`publish`）、`:2145`
  （`set_default_parent_window`）、`:2148`（`set_reader`）。
- 反过来说，`#[doc(hidden)]` 在本仓的闸门里**不可见**：它们仍是 `pub`、仍进快照、
  仍是兼容负担。属 N2 的剩余一半，需要 feature 门或改可见性才能从快照里真正拿掉；
  本轮按任务书只做属性级收敛，留作后续书（范围外，未动）。

## 五、四态

- ✅ **实测通过**：上述 5 条验收命令（含 clippy 零 error、本次新增行零告警）；
  `cargo check --workspace --all-targets`；gallery 49 测试；快照重生成一致。
- ⚠️ **只编译 / 未跑**：无。`AcquireOutcome::Primary` 的活跃态 Debug（`state: "active"`）
  只在需要真实会话总线的路径出现，单测只覆盖惰性态与 `Secondary`；格式分支本身已由
  惰性态测试走通。
- ❌ **没做**：N2 的「从公共面真正移除」（feature 门 / 改可见性 / trait 对象化）——
  任务书限定只加 `#[doc(hidden)]`。
- 🚫 **已知不做**：字段私有化（F10–F12）、`Action = Box<dyn Any>` 与
  `update_props(impl FnOnce)`（F8 / F9）、`Cargo.toml`、任何行为变更。

## 六、范围外发现（只报告，未修）

1. `api_surface` 扫描器看不到任何属性，导致 `#[doc(hidden)]`、`#[deprecated]`、
   `#[non_exhaustive]` 在闸门里都不产生信号；将来想用快照守「壳侧 API 不出现」，
   需要先让扫描器识别 `#[doc(hidden)]`（或另立一条门）。
2. `Event::Drop` 上的变体级 `#[non_exhaustive]` 在枚举级 NE 之后已冗余，保留未删
   （删它也是契约形态变更，不在本轮范围）。
3. 仓库 `cargo fmt --check` 在 main 上本就不干净（a11y、element、gallery 等多处既有漂移），
   本轮新增行本身格式干净，但未做全仓格式化（不在范围）。
