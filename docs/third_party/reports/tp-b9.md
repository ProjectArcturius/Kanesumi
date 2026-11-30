# tp-b9：应用设置的系统默认层与合并落盘（2026-11-30）

> 分支 `tp/b9-settings-kconfig`（自 `origin/main` `86f99ea` 拉出）。Linux x86_64（Arch）实测；
> Windows 未跑（代码除 `defaults_file` 的 `cfg` 外无平台分支，`open_in` 跨平台可用）。
> KDE 侧的静态分析与许可边界见 `docs/research/kde_app_frameworks_2026-11-30.md`。

## 1. 结论

`settings_store` 从「只读用户文件 + 整文件覆盖」升级为 KConfig 式三层：
**用户文件 → 系统默认（`$XDG_CONFIG_DIRS`）→ 调用处缺省**；`sync()` 只合并本进程改过的键，
外部进程对其他键的修改与注释不丢；外部改动用 `reload_if_changed()` 发现。
无新依赖；b8 的 7 条集成测试原样全绿。

## 2. 验收命令与结果

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `cargo test -p kanesumi-platform` | 0 | lib **14**、icons **18**、settings_store **15** 全绿 |
| `cargo test -p kanesumi-element --test api_surface` | 0 | **1 passed**（快照纯新增 7 行，见 §4） |
| `cargo clippy -p kanesumi-platform --all-targets` | 0 | 本卡新增行 **0 告警**；既有 4 条（`UnsupportedBackend` / `UNSUPPORTED_REASON` / `linux_backend` 未使用）不计 |
| `git diff --cached --stat` | — | 9 files changed, 729 insertions(+), 69 deletions(-) |

`api_surface` 的 diff（纯新增，无删除）：

```text
+ pub enum ReloadOutcome {
+ pub fn defaults_path(&self) -> Option<PathBuf> {
+ pub fn is_overridden(&self, key: &str) -> bool {
+ pub fn open_in(
+ pub fn reload(&self) -> Result<ReloadOutcome, crate::PlatformError> {
+ pub fn reload_if_changed(&self) -> Result<ReloadOutcome, crate::PlatformError> {
+ pub fn revert_to_default(&self, key: &str) -> bool {
```

## 3. 改动清单

| 文件 | 改动 |
|---|---|
| `kanesumi-platform/src/settings_store/mod.rs` | 系统默认层、`revert_to_default`、合并落盘、`reload` / `reload_if_changed`、`open_in`、`ReloadOutcome`、`FileStamp`；`pending` 取代 `dirty` |
| `kanesumi-platform/src/toml_lite/write.rs` | `StoreDoc::keys()`（变更键差集用） |
| `kanesumi-platform/tests/settings_store.rs` | 新增 8 条集成测试（见 §5） |
| `docs/DEV_GUIDE.md` | §5.7 补 tp-b9 的三层语义与用法片段 |
| `docs/API_SURFACE.txt` | 重新生成（纯新增 7 行） |
| `docs/research/kde_app_frameworks_2026-11-30.md` | KDE 静态审计（本轮依据） |
| `docs/third_party/tasks/tp-b9-settings-defaults.md` | 本卡任务书 |
| `docs/third_party/tasks/README.md` | 队列补 b9 行 |

## 4. 新增公共项

| 公共项 | 谁消费、怎么用 | 失败 / 边界 |
|---|---|---|
| `SettingsStore::open_in(app_id, user_dir, defaults_file)` | 测试、便携模式；不读 `XDG_CONFIG_HOME` / `XDG_CONFIG_DIRS` | `defaults_file` 不存在 → 视为无默认层；非法 app_id → `Err` |
| `SettingsStore::defaults_path()` | 诊断 / 「默认值来自哪里」 | 无默认层 → `None` |
| `SettingsStore::is_overridden(key)` | UI 判断「重置」按钮是否可用 | 系统默认不算覆盖 |
| `SettingsStore::revert_to_default(key)` | 删用户覆盖，回落到系统默认 / 调用处缺省 | 只改内存；`sync()` 落盘；无用户键 → `false` |
| `SettingsStore::reload()` | 显式重读用户文件 | 有未落盘改动 → `SkippedDirty`，不丢内存值 |
| `SettingsStore::reload_if_changed()` | 节流点（如窗口重新获得焦点）轮询 | 指纹没变 → `Unchanged`，不读盘 |
| `ReloadOutcome`（`#[non_exhaustive]`） | 匹配 `Unchanged` / `Reloaded { changed_keys }` / `SkippedDirty` | 变更键复用 `PlatformEvent::SettingStored` 推送 |
| `StoreDoc::keys()` | 变更键差集；也供后续写侧工具用 | 含重复行，调用方按集合用 |

## 5. 单测 ↔ 任务书契约

- 默认层逐项回落 → `system_defaults_fill_missing_user_values`（用户没写 → 系统默认；两层都没有 → 调用处缺省；默认值不建用户文件）。
- 用户覆盖 → `user_values_override_system_defaults_per_key`（逐键：`flag`/`n` 用户值，`name` 落回系统默认）。
- `revert_to_default` → `revert_to_default_removes_user_entry_and_falls_back`（删用户覆盖、回落、落盘后重开仍回落）。
- 合并落盘 → `sync_preserves_external_edits_to_other_keys`（外部追加的键、注释保留；本进程键写入）。
- 后写者胜 → `external_edit_to_our_key_loses_to_memory`（本进程改过的键以内存为准）。
- 外部重读 → `reload_reports_external_changes_and_updates_values`（`changed_keys == ["ui.x"]`，值更新）。
- 脏时跳过 → `reload_skips_when_dirty_and_keeps_memory`（`SkippedDirty`，内存值与未重读的旧值都在）。
- 未变安静 → `reload_if_changed_is_quiet_when_unchanged`（连续两次 `Unchanged`）。

## 6. 与 KConfig 的偏离（刻意）

1. 默认值用**独立只读文件**，不是把 `[$d]` 合进用户文件——用户文件只留用户改过的键，归因清楚。
2. **不可变键 `[$i]` 未做**：当前无企业锁定消费者，立后续卡。
3. 变更通知用 **mtime + 长度的指纹 + 显式 `reload_if_changed`**，不是 `KConfigWatcher` 的 `Notify` 协议：
   不新增 inotify 依赖，对任意写方都有效；代价是调用方要在节流点调用。
4. 多个 `XDG_CONFIG_DIRS` 只取**第一个存在**的默认文件，不做逐键合并。
5. 本地化条目不抄：文案在 `kanesumi-i18n`，设置文件不存译文。

## 7. 未做 / 未验证

- ❌ 不可变键、类型化 `KConfigSkeleton` 式 schema、线程级 watcher、多目录逐键合并、
  Windows 默认层（当前 `None`）、运行时重读系统默认层。
- ⚠️ Windows 未在真机跑；`open_in` 与默认层逻辑有集成测试，`defaults_file` 的 Windows 分支为 `None`。
- ⚠️ 外部改动检测依赖调用方在节流点调用；`TreeHost` 目前只接了 `sync_all`，**未接** `reload_if_changed`
  （接入点应放在「窗口重新获得焦点」；本卡不改 harness，避免与 a2/a6 抢 `platform.rs`）。

## 8. 范围外发现

1. KDE 审计（`docs/research/kde_app_frameworks_2026-11-30.md`）给出下一批应用基础设施：
   **KJob（进度 / 取消）** 最该做，其次 `PlaceholderMessage` / `AboutPage`（小、可见）与
   `KDBusService`（已有 tp-b5）。
2. `settings_store` 既有测试有 2 条 clippy 风格告警（`assert_eq!(bool, true)`、`is_dirty() == false`），
   属 b8 遗留，不在本卡范围，未改。
3. Linux 上 `UnsupportedBackend` / `linux_backend` 未使用告警是 b0 遗留，非本卡引入。
