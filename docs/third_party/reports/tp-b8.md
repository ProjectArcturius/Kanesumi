# tp-b8：应用设置持久化（2026-11-28）

> 分支 `tp/b8`（自 main `0b8bc6a`）。Windows 全部验收；`platform.rs` 外壳接入点已在 e495 真机过 Linux 门（见四态）。

## 结论

`kanesumi-platform::settings_store` 落地：`SettingsStore::open/get_*/set_*/remove/sync` 全契约实现，TOML 子集解析器从 cli 上移为 `kanesumi-platform::toml_lite` 并补行保留写回；cli 既有 8 条测试原样全绿；gallery 以「记住窗口宽高与主题选择」作演示。

## 验收命令与结果

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-platform` | 0 | 15 单测 + 18 icons + **7 settings_store 集成** 全绿（任务书命令里的 `settings_store` 是测试名过滤器，只匹配二进制名；全量为准） |
| `CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-cli` | 0 | **8 passed**——被迁移方的既有测试原样全绿，未改一条 |
| `CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-element --test api_surface` | 0 | 快照重生成（新公共项见下） |
| （补）`cargo test -p kanesumi-gallery` | 0 | 42 passed（演示改动） |
| （补）`cargo test -p kanesumi-harness --lib tree_host` | 0 | 20 passed（接线未破坏既有） |
| （补）`cargo clippy -p kanesumi-platform -p kanesumi-gallery -p kanesumi-cli -p kanesumi-harness`（Windows） | 0 | 新代码零告警；既有告警全在未触碰文件 |

## 单测 ↔ 任务书验收点

- **默认值不落盘** → `defaults_are_never_written`（未脏 sync 不产生文件）。
- **往返保持注释与未知键** → `round_trip_preserves_comments_and_unknown_keys`（未改键连行尾注释原样；坏行 `broken-line` 类经 toml_lite 单测覆盖）。
- **写失败内存值仍在且返回错误** → `write_failure_keeps_memory_and_returns_error`（临时文件名被目录占用 → `Failed`，脏标记保留，解除后重试成功）。
- **并发两个存档后写者覆盖、文件不损坏** → `later_writer_wins_and_file_stays_valid`（文件仍可被严格解析器读回）。
- 另有：`set_pushes_setting_stored_event`（事件）、`sync_all_writes_dirty_stores`、`edge_cases`（非法 app_id / 删不存在的键）。

## 新增公共项清单

| 公共项 | 谁消费、怎么用 | 失败怎么表现 |
|---|---|---|
| `settings_store::SettingsStore`（Clone） | `open(app_id)` 打开；`get_bool/i64/f64/string/string_list(key, default)`；`set_*` 只改内存标脏并推 `SettingStored`；`remove(key) -> bool`；`sync()` 原子落盘；`path()/is_dirty()` 诊断 | 文件缺失 → 空文档；读失败 → `Err`（不覆盖用户数据）；写失败 → `Err` 且内存值保留 |
| `settings_store::sync_all() -> usize` | 外壳接入点调用（退出 / 失焦），统一落盘全部脏存档 | 单个失败只写一行诊断，不阻断 |
| `PlatformEvent::SettingStored { key }`（non_exhaustive 增变体） | 同进程内变化通知（不含值，应用经 `get_*` 取） | 无 Platform 时静默跳过（事件是尽力通知，非持久化的一部分） |
| `toml_lite`（公共模块，自 cli 上移） | `parse`（严格，cli 项目文件）+ `write::StoreDoc`（行保留读写，settings_store 用）+ `Value` 增 `as_int/as_float/as_bool` | 解析错误带行号（读侧）；写侧宽容保留原样 |

## 接入点（任务书要求写明）

- **退出**：外壳 `platform.rs` 正常收尾处（`run` 的 `Ok(Ok(()))` → `exit(0)` 前）调 `sync_all`；TreeHost 侧另有 `should_close` 与 `Drop` 兜底（不经外壳 run 的宿主）。
- **失焦**：外壳 `notify_focus_changed(false)`（键盘焦点丢失，外壳现有焦点钩子）调 `sync_all`；TreeHost 的 `focus_changed(false)` 同款。两处幂等，重复无害。
- ⚠ 窗口级失焦（xdg_toplevel activated 状态翻转）目前不单独路由到焦点钩子——以键盘焦点丢失为准；窗口级事件随 tp-a3（窗口状态 API）落地后补路由，本报告列为缺口。

## 演示（gallery）

- 启动读 `window.width/height`（缺省 960×600，下限 320×240）与 `appearance.theme`（缺省 dark）构造窗口。
- 视口变化才写两个键（`render` 内，避免每帧 set）；声明式页新增「切换深浅主题」按钮（`DeclAction::Custom(9002)`）翻转深浅并写 `appearance.theme`。
- 落盘由外壳统一 `sync_all`（gallery 自己不调 sync）；打开失败降级为不持久化（写一行诊断）。

## 实现取舍（报告义务）

1. **解析器子集判定**：`toml_lite` 原样够用（布尔/整数/浮点/字符串/字符串数组/一级表/表数组），未请求加依赖；写回侧新增「行保留」模型（`write::StoreDoc`：注释、空行、未知行原样回写，被改键原位重渲染、新键落所属节末尾、缺节头先补节、顶层新键插在首个节头之前）。cli 侧留 3 行转发壳，`crate::toml_lite` 引用零改动。
2. **原子写**：同目录 `settings.toml.tmp` + `File::sync_all` + `rename`（std 在 Windows 上替换已存在目标）。
3. **数据保全**：读失败（权限等）直接 `Err`，绝不覆盖用户文件；坏行保留为 Raw 不当数据（宽容语义）。未实现「损坏文件备份改名」——现有宽容解析不会走到覆盖，列为后续可加固项。
4. **事件汇**：Platform 创建时注册进程级队列（last-wins）；`SettingsStore` 经它推事件。测试进程隔离（每个测试文件独立进程）无交叉污染。
5. **浮动类型**：窗口宽高在几何侧是 `f32`、存储侧 `f64`，gallery 在边界显式转换；`set_f64` 拒绝非有限值（TOML 子集无表示）并写一行诊断。

## 四态

- ✅ 实测通过：上表全部命令（Windows）；Linux 真机（e495 / Debian 13 · rustc 1.95.0，2026-11-28）——`cargo test -p kanesumi-platform`（14+18+7 全绿）、`cargo clippy -p kanesumi-harness --all-targets` rc=0（platform.rs 两处接入点编译验证达成）、`cargo test -p kanesumi-harness --lib` 250 全绿（含 tree_host 20 条与 settings 接线）、gallery 42 全绿（演示改动）。
- ⚠️ 只编译或没测：无残留。
- ❌ 没做：外部进程修改 settings.toml 的监听（任务书明列为缺口）。
- 🚫 已知不做：serde/toml 依赖（任务书明令）；窗口级失焦路由（见上，随 tp-a3 窗口状态 API 补）。
