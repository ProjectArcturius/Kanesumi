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
// - 同一进程内的变化推 `PlatformEvent::SettingStored { key }`（有 Platform 时）；
//   不监听外部进程对文件的修改（缺口，报告列明）。
// - 格式：TOML 子集，复用本 crate 的 `toml_lite`（行保留：注释与未知键原样回写）。

use crate::toml_lite::write::StoreDoc;
use crate::toml_lite::Value;
use std::sync::{Arc, Mutex, OnceLock, Weak};

/// 一个应用设置存档。可克隆（同文档共享）；`set_*` 立即推事件、`sync()` 落盘。
#[derive(Clone)]
pub struct SettingsStore {
    inner: Arc<Mutex<Inner>>,
}

#[derive(Debug)]
struct Inner {
    app_id: String,
    path: std::path::PathBuf,
    doc: StoreDoc,
    dirty: bool,
}

fn registry() -> &'static Mutex<Vec<Weak<Mutex<Inner>>>> {
    static REGISTRY: OnceLock<Mutex<Vec<Weak<Mutex<Inner>>>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(Vec::new()))
}

impl SettingsStore {
    /// 打开（或创建）一个应用的设置存档。文件缺失 → 空文档；读失败（权限等）→ `Err`
    ///（不覆盖用户数据）；坏行原样保留、当作不存在（toml_lite 写侧宽容语义）。
    pub fn open(app_id: &str) -> Result<SettingsStore, crate::PlatformError> {
        if app_id.is_empty() || app_id.contains(['/', '\\']) || app_id == "." || app_id == ".." {
            return Err(crate::PlatformError::Failed { message: format!("非法 app_id：{app_id:?}") });
        }
        let dir = settings_dir(app_id);
        let path = dir.join("settings.toml");
        let doc = match std::fs::read_to_string(&path) {
            Ok(text) => StoreDoc::parse(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => StoreDoc::default(),
            Err(e) => {
                return Err(crate::PlatformError::Failed {
                    message: format!("读设置失败（{}）：{e}", path.display()),
                });
            }
        };
        let inner = Arc::new(Mutex::new(Inner {
            app_id: app_id.to_string(),
            path: path.clone(),
            doc,
            dirty: false,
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
        self.inner.lock().expect("settings inner").dirty
    }

    pub fn get_bool(&self, key: &str, default: bool) -> bool {
        self.inner.lock().expect("settings inner").doc.get(key).and_then(Value::as_bool).unwrap_or(default)
    }

    pub fn get_i64(&self, key: &str, default: i64) -> i64 {
        self.inner.lock().expect("settings inner").doc.get(key).and_then(Value::as_int).unwrap_or(default)
    }

    pub fn get_f64(&self, key: &str, default: f64) -> f64 {
        self.inner.lock().expect("settings inner").doc.get(key).and_then(Value::as_float).unwrap_or(default)
    }

    pub fn get_string(&self, key: &str, default: &str) -> String {
        self.inner
            .lock()
            .expect("settings inner")
            .doc
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or(default)
            .to_string()
    }

    pub fn get_string_list(&self, key: &str, default: Vec<String>) -> Vec<String> {
        self.inner
            .lock()
            .expect("settings inner")
            .doc
            .get(key)
            .and_then(Value::as_list)
            .map(<[String]>::to_vec)
            .unwrap_or(default)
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
            inner.dirty = true;
        }
        emit(key);
        true
    }

    /// 显式落盘。未脏 → 直接成功。写失败返回 `Err`，内存值保留、脏标记不清（下次再试）。
    pub fn sync(&self) -> Result<(), crate::PlatformError> {
        let inner = self.inner.lock().expect("settings inner");
        if !inner.dirty {
            return Ok(());
        }
        if let Some(parent) = inner.path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                crate::PlatformError::Failed { message: format!("建设置目录失败（{}）：{e}", parent.display()) }
            })?;
        }
        let tmp = inner.path.with_file_name(format!(
            "{}.tmp",
            inner.path.file_name().and_then(|n| n.to_str()).unwrap_or("settings.toml")
        ));
        let text = inner.doc.render();
        {
            use std::io::Write;
            let mut f = std::fs::File::create(&tmp)
                .map_err(|e| crate::PlatformError::Failed { message: format!("写设置临时文件失败：{e}") })?;
            f.write_all(text.as_bytes())
                .and_then(|()| {
                    // 原子写：内容先落设备再 rename（任务书契约）。
                    f.sync_all()
                })
                .map_err(|e| crate::PlatformError::Failed { message: format!("写设置临时文件失败：{e}") })?;
        }
        std::fs::rename(&tmp, &inner.path).map_err(|e| {
            crate::PlatformError::Failed {
                message: format!("{}：rename 设置文件失败（{}）：{e}", inner.app_id, inner.path.display()),
            }
        })?;
        let mut inner = inner;
        inner.dirty = false;
        Ok(())
    }

    fn store(&self, key: &str, value: Value) {
        {
            let mut inner = self.inner.lock().expect("settings inner");
            inner.doc.set(key, value);
            inner.dirty = true;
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
