// settings_store.rs —— 应用自己的设置持久化（QSettings 级，tp-b8）。与 tp-a4 的系统设置
// 来源分开：这里只管应用自身的用户选项（窗口尺寸、开关、上次选择……）。
//
// 契约（任务书 tp-b8）：
// - 文件 `<设置根>/<app_id>/settings.toml`；Windows 用 `%APPDATA%\<app_id>\`，其余平台
//   `$XDG_CONFIG_HOME/<app_id>/`（缺省 `~/.config/<app_id>/`）。
// - 键是 `section.key` 形式；默认值由调用处给；**文件里没有的键不写入**（只写用户改过的）。
// - `set_*` 只改内存并标脏；`sync()` 显式落盘；外壳在退出（`TreeHost` Drop）与失焦
//   （`focus_changed(false)`）时自动 `sync_all`（接入点在 harness，报告写明）。
// - 写入原子：同目录临时文件 + `fsync` + rename；写失败返回错误、内存值保留。
// - 同一进程内的变化推 `PlatformEvent::SettingStored { key }`（有 Platform 时）。
// - 格式：TOML 子集，复用本 crate 的 `toml_lite`（行保留：注释与未知键原样回写）。
//
// tp-b9（KConfig 语义，参 `docs/research/kde_app_frameworks_2026-11-30.md`）：
// - **系统默认层**：`$XDG_CONFIG_DIRS/<app_id>/settings.toml`（缺省 `/etc/xdg`）只读；
//   取值顺序 用户文件 → 系统默认 → 调用处给的缺省。默认值不落进用户文件。
// - `revert_to_default(key)` 删掉用户覆盖，回落到系统默认 / 调用处缺省。
// - **合并落盘**：`sync()` 先重读磁盘，只把本进程改过的键写回；外部进程对其他键的
//   修改与注释不丢（KConfig 的 dirty-entry 语义，不是整文件覆盖）。
// - `reload_if_changed()` / `reload()`：外部改动可被发现；有未落盘改动时跳过重读，
//   不静默丢用户输入。

use crate::toml_lite::write::StoreDoc;
use crate::toml_lite::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, Weak};

/// 一个应用设置存档。可克隆（同文档共享）；`set_*` 立即推事件、`sync()` 落盘。
#[derive(Clone)]
#[non_exhaustive]
pub struct SettingsStore {
    inner: Arc<Mutex<Inner>>,
}

#[derive(Debug)]
struct Inner {
    app_id: String,
    path: PathBuf,
    /// 系统默认层文件（只读）；`None` = 本平台没有 / 未找到。
    defaults_path: Option<PathBuf>,
    defaults: StoreDoc,
    doc: StoreDoc,
    /// 未落盘的本地改动：`Some` = 写入，`None` = 删除。落盘时只把这些键合并到
    /// 重新读到的磁盘内容上，外部进程对其他键的修改因此不会被覆盖。
    pending: BTreeMap<String, Option<Value>>,
    /// 上次读到 / 写入时的磁盘指纹，供 `reload_if_changed` 判断是否值得重读。
    stamp: Option<FileStamp>,
}

/// 磁盘指纹：mtime + 长度。任一变化即视为「可能变了」，重读的成本远低于漏掉外部修改。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FileStamp {
    modified: Option<std::time::SystemTime>,
    len: u64,
}

fn file_stamp(path: &Path) -> Option<FileStamp> {
    let meta = std::fs::metadata(path).ok()?;
    Some(FileStamp { modified: meta.modified().ok(), len: meta.len() })
}

/// `reload` 的结果。`SkippedDirty` 表示内存里有未落盘改动，**没有**动磁盘内容。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReloadOutcome {
    /// 磁盘指纹没变，未重读。
    Unchanged,
    /// 已重读；`changed_keys` 是本进程看得到的用户键差集（用于推事件）。
    Reloaded { changed_keys: Vec<String> },
    /// 有未落盘改动，跳过（先 `sync()` 再来）。
    SkippedDirty,
}

fn registry() -> &'static Mutex<Vec<Weak<Mutex<Inner>>>> {
    static REGISTRY: OnceLock<Mutex<Vec<Weak<Mutex<Inner>>>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(Vec::new()))
}

impl SettingsStore {
    /// 打开（或创建）一个应用的设置存档。文件缺失 → 空文档；读失败（权限等）→ `Err`
    ///（不覆盖用户数据）；坏行原样保留、当作不存在（toml_lite 写侧宽容语义）。
    pub fn open(app_id: &str) -> Result<SettingsStore, crate::PlatformError> {
        // 先校验再拼路径：app_id 会进路径，别让 `..` 之类先被 `is_file()` 探到。
        validate_app_id(app_id)?;
        let dir = settings_dir(app_id);
        let defaults = defaults_file(app_id);
        Self::open_in(app_id, dir, defaults)
    }

    /// 指定用户目录与系统默认文件打开。`user_dir` 是**应用自己的目录**（其下放
    /// `settings.toml`）；`defaults_file` 为 `None` = 无系统默认层（Windows 目前走这条）。
    ///
    /// 测试与便携模式用：不读 `XDG_CONFIG_HOME` / `XDG_CONFIG_DIRS`，行为可重复。
    pub fn open_in(
        app_id: &str,
        user_dir: impl Into<PathBuf>,
        defaults_file: Option<PathBuf>,
    ) -> Result<SettingsStore, crate::PlatformError> {
        validate_app_id(app_id)?;
        let defaults_file = defaults_file.filter(|p| p.is_file());
        let path = user_dir.into().join("settings.toml");
        let doc = read_doc(&path)?;
        let defaults = defaults_file
            .as_ref()
            .map(|p| match std::fs::read_to_string(p) {
                Ok(text) => StoreDoc::parse(&text),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => StoreDoc::default(),
                Err(e) => {
                    // 系统默认层坏了不该拦住应用启动：按空默认层继续，写一行诊断。
                    log::warn!("kanesumi-platform：读系统默认设置失败（{}）：{e}", p.display());
                    StoreDoc::default()
                }
            })
            .unwrap_or_default();
        let stamp = file_stamp(&path);
        let inner = Arc::new(Mutex::new(Inner {
            app_id: app_id.to_string(),
            path,
            defaults_path: defaults_file,
            defaults,
            doc,
            pending: BTreeMap::new(),
            stamp,
        }));
        registry().lock().expect("settings registry").push(Arc::downgrade(&inner));
        Ok(SettingsStore { inner })
    }

    /// 设置文件路径（诊断 / 测试用）。
    pub fn path(&self) -> std::path::PathBuf {
        self.inner.lock().expect("settings inner").path.clone()
    }

    /// 是否有未落盘的改动。
    pub fn is_dirty(&self) -> bool {
        !self.inner.lock().expect("settings inner").pending.is_empty()
    }

    /// 系统默认层文件（诊断 / 测试用）；`None` = 本平台没有该层。
    pub fn defaults_path(&self) -> Option<PathBuf> {
        self.inner.lock().expect("settings inner").defaults_path.clone()
    }

    /// 用户文件里是否**显式**覆盖了这个键（系统默认不算）。
    pub fn is_overridden(&self, key: &str) -> bool {
        self.inner.lock().expect("settings inner").doc.get(key).is_some()
    }

    /// 删掉用户覆盖，回落到系统默认 / 调用处缺省；返回是否真的删了用户键。
    ///
    /// 只改内存并登记删除，`sync()` 才落盘（与 `remove` 相同）。系统默认层只读，不会被改。
    pub fn revert_to_default(&self, key: &str) -> bool {
        {
            let mut inner = self.inner.lock().expect("settings inner");
            if !inner.doc.remove(key) {
                return false;
            }
            inner.pending.insert(key.to_string(), None);
        }
        emit(key);
        true
    }

    pub fn get_bool(&self, key: &str, default: bool) -> bool {
        self.lookup(key, Value::as_bool).unwrap_or(default)
    }

    pub fn get_i64(&self, key: &str, default: i64) -> i64 {
        self.lookup(key, Value::as_int).unwrap_or(default)
    }

    pub fn get_f64(&self, key: &str, default: f64) -> f64 {
        self.lookup(key, Value::as_float).unwrap_or(default)
    }

    pub fn get_string(&self, key: &str, default: &str) -> String {
        self.lookup(key, |v| v.as_str().map(str::to_string)).unwrap_or_else(|| default.to_string())
    }

    pub fn get_string_list(&self, key: &str, default: Vec<String>) -> Vec<String> {
        self.lookup(key, |v| v.as_list().map(<[String]>::to_vec)).unwrap_or(default)
    }

    /// 用户文件 → 系统默认，逐层取第一个类型匹配的值。
    ///
    /// 用户文件里类型不对的键不遮挡系统默认（坏行/手改错的容错）；两层都没有才用调用处缺省。
    fn lookup<T>(&self, key: &str, pick: impl Fn(&Value) -> Option<T>) -> Option<T> {
        let inner = self.inner.lock().expect("settings inner");
        inner
            .doc
            .get(key)
            .and_then(&pick)
            .or_else(|| inner.defaults.get(key).and_then(&pick))
    }

    pub fn set_bool(&self, key: &str, v: bool) {
        self.store(key, Value::Bool(v));
    }

    pub fn set_i64(&self, key: &str, v: i64) {
        self.store(key, Value::Int(v));
    }

    pub fn set_f64(&self, key: &str, v: f64) {
        // 非有限浮点在 TOML 子集里没有表示：丢弃本次写入（内存值不动）并写一行诊断。
        if !v.is_finite() {
            log::warn!("kanesumi-platform：settings set_f64({key}) 非有限值 {v}，已忽略");
            return;
        }
        self.store(key, Value::Float(v));
    }

    pub fn set_string(&self, key: &str, v: impl Into<String>) {
        self.store(key, Value::Str(v.into()));
    }

    pub fn set_string_list(&self, key: &str, v: Vec<String>) {
        self.store(key, Value::List(v));
    }

    /// 删一个键；返回是否真的删了（不存在的键不动、不推事件、不标脏）。
    pub fn remove(&self, key: &str) -> bool {
        {
            let mut inner = self.inner.lock().expect("settings inner");
            if !inner.doc.remove(key) {
                return false;
            }
            inner.pending.insert(key.to_string(), None);
        }
        emit(key);
        true
    }

    /// 显式落盘。未脏 → 直接成功。写失败返回 `Err`，内存值与未落盘改动保留（下次再试）。
    ///
    /// 先重读磁盘，再只把本进程改过的键合并上去：外部进程对其他键的修改、注释与
    /// 未知键都不丢。本进程改过的键以内存为准（后写者胜）。
    pub fn sync(&self) -> Result<(), crate::PlatformError> {
        let mut inner = self.inner.lock().expect("settings inner");
        if inner.pending.is_empty() {
            return Ok(());
        }
        let mut on_disk = read_doc(&inner.path)?;
        for (key, op) in &inner.pending {
            match op {
                Some(value) => on_disk.set(key, value.clone()),
                None => {
                    on_disk.remove(key);
                }
            }
        }
        write_atomic(&inner.app_id, &inner.path, &on_disk.render())?;
        inner.doc = on_disk;
        inner.pending.clear();
        inner.stamp = file_stamp(&inner.path);
        Ok(())
    }

    /// 重读磁盘上的用户文件。有未落盘改动 → `SkippedDirty`（不丢内存值）。
    pub fn reload(&self) -> Result<ReloadOutcome, crate::PlatformError> {
        let changed = {
            let mut inner = self.inner.lock().expect("settings inner");
            if !inner.pending.is_empty() {
                return Ok(ReloadOutcome::SkippedDirty);
            }
            let new_doc = read_doc(&inner.path)?;
            let changed = changed_keys(&inner.doc, &new_doc);
            inner.doc = new_doc;
            inner.stamp = file_stamp(&inner.path);
            changed
        };
        for key in &changed {
            emit(key);
        }
        Ok(ReloadOutcome::Reloaded { changed_keys: changed })
    }

    /// 磁盘指纹变了才重读；没变 → `Unchanged`、不读盘。外部编辑后由外壳在合适的
    /// 节流点调用（例如窗口重新获得焦点时）。
    pub fn reload_if_changed(&self) -> Result<ReloadOutcome, crate::PlatformError> {
        {
            let inner = self.inner.lock().expect("settings inner");
            if file_stamp(&inner.path) == inner.stamp {
                return Ok(ReloadOutcome::Unchanged);
            }
        }
        self.reload()
    }

    fn store(&self, key: &str, value: Value) {
        {
            let mut inner = self.inner.lock().expect("settings inner");
            inner.doc.set(key, value.clone());
            inner.pending.insert(key.to_string(), Some(value));
        }
        emit(key);
    }
}

/// 同一进程内的变化推 `PlatformEvent::SettingStored { key }`（无 Platform 则静默跳过：
/// 事件是尽力而为的进程内通知，不是持久化的一部分）。
fn emit(key: &str) {
    let event = crate::PlatformEvent::SettingStored { key: key.to_string() };
    if let Ok(sink) = event_sink().lock()
        && let Some(shared) = sink.as_ref()
        && let Ok(mut q) = shared.queue.lock()
    {
        q.push_back(event);
    }
}

/// Platform 注册的事件汇（lib.rs 在 `Platform::new` 时写入；last-wins）。
pub(crate) fn event_sink() -> &'static Mutex<Option<Arc<crate::Shared>>> {
    static SINK: OnceLock<Mutex<Option<Arc<crate::Shared>>>> = OnceLock::new();
    SINK.get_or_init(|| Mutex::new(None))
}

/// 外壳接入点：把当前所有**脏**的应用设置落盘（退出 / 失焦时调用）。返回落盘的存档数。
/// 注册表里的死句柄顺手清掉。
pub fn sync_all() -> usize {
    let mut written = 0;
    let live: Vec<Arc<Mutex<Inner>>> = {
        let mut reg = registry().lock().expect("settings registry");
        reg.retain(|w| w.upgrade().is_some());
        reg.iter().filter_map(|w| w.upgrade()).collect()
    };
    for inner in live {
        let store = SettingsStore { inner };
        if store.sync().is_ok() {
            written += 1;
        } else {
            log::warn!("kanesumi-platform：sync_all 有存档落盘失败（保留内存值，下次再试）");
        }
    }
    written
}

/// app_id 会拼进路径：拒绝空串、分隔符与 `.` / `..`，避免越出设置根。
fn validate_app_id(app_id: &str) -> Result<(), crate::PlatformError> {
    if app_id.is_empty() || app_id.contains(['/', '\\']) || app_id == "." || app_id == ".." {
        return Err(crate::PlatformError::Failed { message: format!("非法 app_id：{app_id:?}") });
    }
    Ok(())
}

/// 读一个 TOML 子集文件；缺失 = 空文档，其余读错误上报（不覆盖用户数据）。
fn read_doc(path: &Path) -> Result<StoreDoc, crate::PlatformError> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(StoreDoc::parse(&text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(StoreDoc::default()),
        Err(e) => Err(crate::PlatformError::Failed {
            message: format!("读设置失败（{}）：{e}", path.display()),
        }),
    }
}

/// 原子写：同目录临时文件 + `fsync` + rename。调用方已持有 `Inner` 锁。
fn write_atomic(app_id: &str, path: &Path, text: &str) -> Result<(), crate::PlatformError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| crate::PlatformError::Failed {
            message: format!("建设置目录失败（{}）：{e}", parent.display()),
        })?;
    }
    let tmp = path.with_file_name(format!(
        "{}.tmp",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("settings.toml")
    ));
    {
        use std::io::Write;
        let mut f = std::fs::File::create(&tmp).map_err(|e| crate::PlatformError::Failed {
            message: format!("写设置临时文件失败：{e}"),
        })?;
        f.write_all(text.as_bytes()).and_then(|()| {
            // 内容先落设备再 rename（tp-b8 契约，tp-b9 保留）。
            f.sync_all()
        }).map_err(|e| crate::PlatformError::Failed {
            message: format!("写设置临时文件失败：{e}"),
        })?;
    }
    std::fs::rename(&tmp, path).map_err(|e| crate::PlatformError::Failed {
        message: format!("{app_id}：rename 设置文件失败（{}）：{e}", path.display()),
    })
}

/// 两份文档的用户键差集（新增 / 删除 / 改值都算）。
fn changed_keys(old: &StoreDoc, new: &StoreDoc) -> Vec<String> {
    let mut keys: BTreeSet<String> = old.keys().cloned().collect();
    keys.extend(new.keys().cloned());
    keys.into_iter().filter(|key| old.get(key) != new.get(key)).collect()
}

/// 系统默认层：`$XDG_CONFIG_DIRS`（缺省 `/etc/xdg`）里**第一个存在**的
/// `<app_id>/settings.toml`。Windows 暂无对应约定 → `None`。
#[cfg(unix)]
fn defaults_file(app_id: &str) -> Option<PathBuf> {
    let dirs: Vec<PathBuf> = match std::env::var_os("XDG_CONFIG_DIRS").filter(|v| !v.is_empty()) {
        Some(value) => std::env::split_paths(&value).collect(),
        None => vec![PathBuf::from("/etc/xdg")],
    };
    dirs.into_iter()
        .map(|dir| dir.join(app_id).join("settings.toml"))
        .find(|path| path.is_file())
}

#[cfg(not(unix))]
fn defaults_file(_app_id: &str) -> Option<PathBuf> {
    None
}

/// 设置根目录：Windows `%APPDATA%`（缺省 `~/.config` 兜底，保证行为可预期），
/// 其余平台 `$XDG_CONFIG_HOME` 缺省 `~/.config`。
fn settings_dir(app_id: &str) -> std::path::PathBuf {
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")).unwrap_or_default())
            .join(app_id)
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::env::var_os("HOME")
                    .map(|h| std::path::PathBuf::from(h).join(".config"))
                    .unwrap_or_default()
            })
            .join(app_id)
    }
}
