# tp-b9：应用设置的系统默认层与合并落盘

公共规矩见 `README.md`。依赖 tp-b8（`kanesumi-platform::settings_store`）。Windows / Linux 都可测。

## 为什么

tp-b8 的设置存档只有用户文件：默认值写死在每个 `get_*(key, default)` 调用处，DE / 管理员无法
下发默认；`sync()` 把整份内存文档写回，外部进程在两次落盘之间改的键会被覆盖；外部改动也
发现不了。KDE `KConfig` 把这三件事做成了语义（`DESIGN`：默认值 `[$d]`、不可变 `[$i]`、
落盘前重读磁盘再合并脏项），本卡取其中**可安全重实现**的三条。

**许可红线**：KDE 是 LGPL-2.x / GPL-2.x，与 Apache-2.0 不相容；本卡**只照语义写 Rust，
不复制任何 KDE 代码/注释**。分析见 `docs/research/kde_app_frameworks_2026-11-30.md`。

## 契约

1. **系统默认层**：读 `$XDG_CONFIG_DIRS/<app_id>/settings.toml`（未设 → `/etc/xdg`），
   取**第一个存在**的文件，只读。取值顺序：用户文件 → 系统默认 → 调用处缺省，逐项回落；
   类型不匹配的坏值不遮挡下一层。默认值不写进用户文件。
2. `revert_to_default(key) -> bool`：删用户覆盖，回落到系统默认 / 调用处缺省；只改内存并登记删除，
   `sync()` 落盘。
3. **合并落盘**：`sync()` 先重读用户文件，只把本进程改过的键（写 / 删）合并上去；
   外部进程对其他键的修改、注释、未知键不丢；本进程改过的键以内存为准（后写者胜）。
4. `reload() -> ReloadOutcome`：重读用户文件；有未落盘改动 → `SkippedDirty`，不丢内存值。
   `reload_if_changed()`：磁盘指纹（mtime + 长度）没变 → `Unchanged`，不读盘。
   重读后对变化的键推 `PlatformEvent::SettingStored { key }`（复用既有事件）。
5. `open_in(app_id, user_dir, defaults_file)`：测试 / 便携模式，不读环境变量。
6. 既有行为不变：只写用户改过的键、原子写（临时文件 + `fsync` + rename）、
   注释与未知键原样回写、`sync_all`、`SettingStored`、非法 app_id 拒绝。

## 允许改动

`kanesumi-platform/src/settings_store/mod.rs`、`kanesumi-platform/src/toml_lite/write.rs`
（只加 `StoreDoc::keys`）、`kanesumi-platform/tests/settings_store.rs`、`docs/DEV_GUIDE.md`、
`docs/API_SURFACE.txt`（重新生成）、`docs/third_party/reports/tp-b9.md`。不新增依赖。

## 验收

```text
cargo test -p kanesumi-platform
cargo test -p kanesumi-element --test api_surface
cargo clippy -p kanesumi-platform --all-targets
```

- 新增集成测试覆盖：默认层逐项回落、用户覆盖、`revert_to_default`、合并落盘保留外部键与注释、
  本进程键后写者胜、`reload_if_changed` 报告变更、脏时跳过、未变时安静。
- `api_surface` 只允许**纯新增**；重新生成的 diff 逐行贴进报告。
- 报告按 README 的四档写；未做项（不可变 `[$i]`、类型化 schema、inotify watcher、
  多目录逐键合并、Windows 默认层）逐条列明。
