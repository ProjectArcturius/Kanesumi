# tp-a4 · portal 外观设置与来源优先级（交件报告）

任务书：`docs/third_party/tasks/tp-a4-portal-settings.md`。分支 `tp/a4`（从 `main` @ `86f99ea` 拉出）。
机器：Arch Linux 桌面（本地 Waspeed/Wayland 会话，KDE 后端；非 e495）。

## 1. 结论

**平台侧的「取设置」做完了，外壳侧的「用设置」只做了一半。** 五级优先级、门户读值（真机实测通过）、
减少动效开关、运行中变化的事件通路（假后端实测）全部落地并有测试；但**门户值还没有真正进主题**——
仓库里目前没有任何地方构造 `Platform`（b0 只交了骨架），而本次允许改动范围内没有装载点，
`kanesumi-harness/src/tree_host.rs` 不在白名单，故未越界去接。这一步需要一个宿主装载卡（见 §5-1）。

## 2. 验收命令与结果

```text
$ cargo test -p kanesumi-platform
test result: ok. 32 passed; 0 failed; 1 ignored …（lib）
test result: ok. 18 passed …（icons）
test result: ok. 7 passed …（settings_store）

$ cargo test -p kanesumi-anim
test result: ok. 21 passed …（lib）
test result: ok. 1 passed …（doctest）

$ cargo test -p kanesumi-harness --lib -- --test-threads=1
test result: FAILED. 253 passed; 1 failed …  ← 唯一失败见 §4-1（环境缺字体，非本卡引入）

$ cargo clippy -p kanesumi-platform -p kanesumi-harness -p kanesumi-anim --all-targets
新增告警 0（平台侧 2 条 `UnsupportedBackend`/`UNSUPPORTED_REASON` 未使用属 Linux 上的既有告警，
b0 交付时即存在；harness 的告警全部落在既有测试代码行，本卡新增行无告警）

$ cargo test -p kanesumi-element --test api_surface
test result: ok. 1 passed
```

真机（本机会话，KDE 后端）对照：

```text
$ gdbus call --session --dest org.freedesktop.portal.Desktop \
    --object-path /org/freedesktop/portal/desktop \
    --method org.freedesktop.portal.Settings.ReadOne org.freedesktop.appearance color-scheme
(<uint32 1>,)
$ … accent-color   → (<(0.23921568691730499, 0.68235296010971069, 0.91372549533843994)>,)
$ … contrast       → (<uint32 0>,)
$ … reduced-motion → (<uint32 0>,)
```

```text
$ cargo test -p kanesumi-platform --lib live_portal -- --ignored --nocapture
真机门户外观取值：AppearanceValues { color_scheme: Some(Dark),
  accent: Some(AccentColor { r: 0.23921569, g: 0.68235296, b: 0.9137255 }),
  contrast: None, reduced_motion: None }
```

两项一致：深色、强调色 `#3DAEE9`（Breeze 蓝）、对比度 0 与减少动效 0 按规范解析成「无偏好」→ `None`。

## 3. 改动清单

| 文件 | 改动 |
|---|---|
| `kanesumi-platform/src/settings/mod.rs`（新） | `SettingSource`（`#[non_exhaustive]`，五级）、`ColorSchemePreference` / `ContrastPreference` / `AccentColor` / `AppearanceValues` / `Sourced<T>` / `AppearanceInputs` / `Appearance::resolve`（逐项取值 + 记来源）+ 7 条优先级测试 |
| `kanesumi-platform/src/settings/portal.rs`（新） | 门户键名与解析（`0`=无偏好、未知=无偏好、强调色超界=未设置，全部照规范原文）+ 5 条测试 |
| `kanesumi-platform/src/settings/env.rs`（新） | 一级覆盖（`KANESUMI_COLOR_SCHEME` / `KANESUMI_ACCENT` / `KANESUMI_REDUCED_MOTION` / `KANESUMI_CONTRAST`；非法值忽略）+ 3 条测试 |
| `kanesumi-platform/src/lib.rs` | `Backend::{read_appearance, watch_appearance}`、`Platform::{read_appearance, watch_appearance}`、`PlatformEvent::{WatchStarted, AppearanceChanged}`、4 条假后端通路测试、1 条真机 `#[ignore]` 测试 |
| `kanesumi-platform/src/linux_backend.rs` | zbus 门户读值（`ReadOne`）与订阅（`SettingChanged` + 命名空间过滤 + 自有监听线程 + sink 回推） |
| `kanesumi-harness/src/system_theme.rs` | `appearance()`（一/四/五级）+ `theme_from()`；`load()` 改走优先级链（保留 `pin()` 语义） |
| `kanesumi-harness/src/platform.rs` | `apply_system_theme` 一处：同一份解析结果同时驱动主题与减少动效开关（只动主题读取调用点） |
| `kanesumi-anim/src/motion.rs`（新） | 全局减少动效开关 + `duration()`（0 = 一步到终值）+ 3 条测试 |
| `docs/API_SURFACE.txt` | 重新生成（纯新增 25 行，无删除，见 §4-3） |
| `docs/CANON_VS_TEMPORARY.md` | 新增 T31：Ether 探测临时判据 |

**新增公共项清单**（架构 §6：谁消费、怎么用、失败怎么表现）

| 公共项 | 消费者 | 用法 | 失败表现 |
|---|---|---|---|
| `settings::SettingSource` / `Appearance` / `AppearanceInputs` / `AppearanceValues` / `Sourced` / `AccentColor` / `ColorSchemePreference` / `ContrastPreference` | 外壳（harness）、将来的应用设置界面 | `Appearance::resolve(&inputs)` 拿逐项值与来源 | 纯函数，不会失败；无值项 `source = Default` |
| `settings::env::overrides()` | 外壳 | 一级覆盖 | 非法值忽略（不猜） |
| `settings::portal::*` | 门户读端 | 把 D-Bus 原始值翻成上面那层 | 返回 `None` = 该级无偏好 |
| `Platform::read_appearance()` / `PlatformEvent::AppearanceChanged` | 外壳 | 发句柄 → 事件回来 | `RequestFailed { Unavailable }` 落下一级 |
| `Platform::watch_appearance()` / `PlatformEvent::WatchStarted` | 外壳 | 订阅一次，变化持续推送（只带变动项） | 订阅失败即 `RequestFailed`，不假装跟随 |
| `system_theme::appearance(portal)` / `theme_from(&appearance)` | 外壳 | 取数 + 翻主题 | 无值即默认项 |
| `kanesumi_anim::motion::{set_reduced_motion, reduced_motion, duration}` | 外壳、控件与结构层 | `duration(DURATION_X)` 取代裸常量 | 关掉即恢复，无需记忆中间态 |

## 4. 未做 / 未验证

- ❌ **门户值未进主题**：没有 `Platform` 装载点（见 §1）。`system_theme::appearance(portal)` 已经收参数，
  接上只需外壳在启动时构造 `Platform` 并传入；装载点在哪（`TreeHost` 还是外壳）是设计问题，须先定卡。
- ⚠️ **运行中切换只到事件层**：`AppearanceChanged` 到 `TreeApp` 的事件通路已有（b0 的 `on_platform_event`），
  但「收到后重算主题并 `set_theme`」的消费方没有（同上原因）。单测覆盖 = 假后端推送 → 事件到达。
- ⚠️ **门户订阅未真机实测**：试着用「自发一条 `SettingChanged`」验证，但 zbus 的匹配规则带 `sender`
  过滤，自发信号到不了监听线程（实测 0 事件，已删除该测试不留假绿）。真机验证要先改系统主题/强调色，
  会动用户桌面，按规矩先问 —— 未做。
- ⚠️ **GNOME 减少动效兜底未实现**：本机门户（接口版本 2）已提供 `reduced-motion`，规范原文即本机
  `/usr/share/dbus-1/interfaces/org.freedesktop.portal.Settings.xml`。旧门户的
  `org.gnome.desktop.interface enable-animations` 不是可稳定直读的 D-Bus 对象（GSettings 走 dconf），
  在不 shell out 的前提下读不到；`portal::reduced_motion_from_gnome()` 只留了纯映射函数，
  真正取值待有旧门户环境时再定。
- ❌ **高对比只读出不上报**：`ContrastPreference` 已解析、进 `Appearance`，但没有写诊断行
  （任务书说「只读出并上报」——上报指写诊断，这一步没做）。
- ❌ **主题切换时的 `set_theme` 传播**：现在是 `apply_system_theme` 里推一次（`theme.toml` 轮询 + 启动），
  门户变化通道未接（同 §4-1）。

## 5. 范围外发现（不在本卡修）

1. **`Platform` 没有宿主**：`grep -rn "Platform::new" .` 在仓库里只命中 `kanesumi-platform` 自身；
   b0 交了骨架与事件通路，但没有任何二进制构造它。门户、图标、设置存档三条服务因此都处于
   「有实现、无人用」状态。建议下一张卡（或扩 tp-a6）先定装载点，再派生 a4 的剩余接线。
2. **`errors.rs` 的测试并行互踩**（`--test-threads=1` 即绿）：与 tp-a2 报告同一发现，未修。
3. `api_surface` 快照本次**纯新增 25 行**（`git diff docs/API_SURFACE.txt` 只有 `>`），无删除、无签名变化。

## 6. 结论分级（按任务书 §报告 4）

- ✅ 实测通过：五级优先级与各条降级语义、门户真机读值（与 `gdbus` 对照）、订阅事件通路（假后端）、
  减少动效开关、`api_surface` 闸门、platform/anim 全量测试。
- ⚠️ 只编译或没测：harness 侧 `system_theme::appearance` 的门户分支（有纯函数测试，无真门户接入）、
  门户订阅真机路径。
- ❌ 没做：门户→主题的最终接线、运行中切换的消费方、GNOME 兜底取值、高对比上报。
