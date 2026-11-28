# tp-b8：应用设置持久化

公共规矩见 `README.md`。依赖 tp-b0。Windows 可做。**新增公共项。**

## 为什么

普查 D13：harness 只会读 `input.toml` / `theme.toml`，应用没有「记住用户选项」的标准做法；Ether 里
`theme.toml` 有 4 份解析、`input.toml` 3 份。参照 Qt `QSettings`、KF6 `KConfig`、WinRT `ApplicationData.LocalSettings`。

## 契约

- 位置：`kanesumi-platform::settings_store`（与 tp-a4 的系统设置来源分开：这里只管**应用自己的**设置）。
- 文件：`$XDG_CONFIG_HOME/<app_id>/settings.toml`（缺省 `~/.config/<app_id>/`）。Windows 上用 `%APPDATA%\<app_id>\`
  以便测试与将来移植。
- API：`SettingsStore::open(app_id) -> Result<SettingsStore, PlatformError>`；`get_bool/get_i64/get_f64/get_string/get_string_list(key, default)`；
  对应 `set_*`；`remove(key)`；`sync() -> Result<(), PlatformError>`。键是 `section.key` 形式的字符串。
  默认值由调用处给出（与 `QSettings::value(key, default)` 同），**文件里没有的键不写入**，只写用户改过的。
- **写入原子**：同目录临时文件 + `fsync` + rename；写失败返回错误，内存值保留，不丢用户的改动。
- 写入时机：`set_*` 只改内存并标脏；`sync()` 显式落盘；外壳在应用退出与窗口失焦时自动 `sync`（接入点写进报告）。
- 格式：TOML 子集（布尔、整数、浮点、字符串、字符串数组、一级表）。**不引入 serde / toml**：把
  `kanesumi-cli/src/toml_lite.rs` 的解析器移到本 crate 复用（cli 改为依赖本 crate 的那一份，不保留两份）。
  不认识的键与注释原样保留（读进来什么、写回去什么，除被改的键）。若工人判断子集不够用，写进报告请求裁定，不自行加依赖。
- 同一进程内的变化推 `PlatformEvent::SettingStored { key }`；不监听外部进程对文件的修改（列为缺口）。

## 做什么

1. 上述 API 与实现；2. 单测：默认值不落盘；往返保持注释与未知键；写失败（只读目录）时内存值仍在且返回错误；
   并发两个 `SettingsStore` 打开同一文件时后写者覆盖、不损坏文件；3. gallery 记住窗口宽高与主题选择作演示。

## 允许改动

`kanesumi-platform/src/settings_store/`、`kanesumi-cli`（改用共享解析器）、`kanesumi-harness`（退出与失焦时 `sync` 的接入点）、
`kanesumi-gallery`、`docs/API_SURFACE.txt`、`docs/DEV_GUIDE.md`。

## 验收

```text
CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-platform settings_store
CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-cli
CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-element --test api_surface
```

`kanesumi-cli` 既有测试必须原样全绿（它是被迁移的那一方，测试不得改）。
