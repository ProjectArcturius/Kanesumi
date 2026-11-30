// settings_store.rs —— 应用设置持久化集成测试（tp-b8）。
//
// 环境守卫把设置根指到进程唯一的临时目录（`std::env::temp_dir` 下带进程 id，测试互不
// 干扰）；本文件内的测试共用一把串行锁——edition 2024 里 set_var 是 unsafe，统一在
// EnvGuard 收口。验收点对照任务书 §「做什么」3。

use kanesumi_platform::settings_store::SettingsStore;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock};

fn env_serial() -> MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(())).lock().expect("env 串行锁")
}

/// 独立临时设置根（进程 id 隔离），测试结束整体删除。
fn scratch_root() -> PathBuf {
    std::env::temp_dir().join(format!("kanesumi-settings-test-{}", std::process::id()))
}

struct EnvGuard {
    _guard: MutexGuard<'static, ()>,
    saved: Vec<(&'static str, Option<std::ffi::OsString>)>,
}

impl EnvGuard {
    fn new() -> Self {
        let guard = env_serial();
        let root = scratch_root();
        std::fs::create_dir_all(&root).expect("建临时设置根");
        let mut saved = Vec::new();
        let key: &'static str = if cfg!(windows) { "APPDATA" } else { "XDG_CONFIG_HOME" };
        // SAFETY: 本文件所有测试共用 env_serial() 串行；其余键无并发读者。
        unsafe {
            saved.push((key, std::env::var_os(key)));
            std::env::set_var(key, &root);
        }
        kanesumi_platform::settings_store::SettingsStore::open("warmup").expect("预热注册表").sync().ok();
        Self { _guard: guard, saved }
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(scratch_root());
        for (key, value) in &self.saved {
            unsafe {
                match value {
                    Some(v) => std::env::set_var(key, v),
                    None => std::env::remove_var(key),
                }
            }
        }
    }
}

fn app_path(app_id: &str) -> PathBuf {
    scratch_root().join(app_id).join("settings.toml")
}

// ── 任务书验收点 3a：默认值不落盘 ─────────────────────────────────────────────

#[test]
fn defaults_are_never_written() {
    let _e = EnvGuard::new();
    let s = SettingsStore::open("org.ether.demo").expect("open");
    assert_eq!(s.get_bool("ui.flag", true), true, "文件缺失 → 默认值");
    assert_eq!(s.get_i64("ui.n", 7), 7);
    assert_eq!(s.get_string("ui.s", "def"), "def");
    s.sync().expect("未脏 sync 应成功");
    assert!(!app_path("org.ether.demo").exists(), "只读默认值不得产生文件");
}

// ── 任务书验收点 3b：往返保持注释与未知键 ─────────────────────────────────────

#[test]
fn round_trip_preserves_comments_and_unknown_keys() {
    let _e = EnvGuard::new();
    let app = "org.ether.demo";
    std::fs::create_dir_all(scratch_root().join(app)).unwrap();
    std::fs::write(
        app_path(app),
        "# 用户偏好\n[window]\nwidth = 960.0   # 上次宽\n[appearance]\ntheme = \"dark\"\nunknown_key = 123\n",
    )
    .unwrap();
    let s = SettingsStore::open(app).expect("open");
    assert_eq!(s.get_f64("window.width", 0.0), 960.0);
    s.set_string("appearance.theme", "light");
    s.sync().expect("sync");
    let text = std::fs::read_to_string(app_path(app)).unwrap();
    assert!(text.contains("# 用户偏好"));
    assert!(text.contains("width = 960.0   # 上次宽"), "未改键连注释原样：{text}");
    assert!(text.contains("theme = \"light\""));
    assert!(text.contains("unknown_key = 123"), "不认识的键原样保留");
    // 重开读到新值。
    let s2 = SettingsStore::open(app).expect("reopen");
    assert_eq!(s2.get_string("appearance.theme", ""), "light");
    assert_eq!(s2.get_f64("window.width", 0.0), 960.0);
}

// ── 任务书验收点 3c：写失败时内存值仍在且返回错误 ─────────────────────────────

#[test]
fn write_failure_keeps_memory_and_returns_error() {
    let _e = EnvGuard::new();
    let app = "org.ether.faildemo";
    let s = SettingsStore::open(app).expect("open");
    s.set_i64("ui.count", 42);
    // 临时文件名被目录占用 → 写入必失败（确定性、不依赖只读位——Windows 目录只读位不拦写入）。
    let tmp_dir = scratch_root().join(app).join("settings.toml.tmp");
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let err = s.sync().expect_err("占用临时文件名应失败");
    assert!(
        matches!(err, kanesumi_platform::PlatformError::Failed { .. }),
        "失败语义：{err}"
    );
    assert!(s.is_dirty(), "写失败不清脏标记（内存值仍在，下次再试）");
    assert_eq!(s.get_i64("ui.count", 0), 42, "内存值保留");
    // 解除占用后重试成功。
    std::fs::remove_dir_all(&tmp_dir).unwrap();
    s.sync().expect("解除占用后 sync 成功");
    assert_eq!(SettingsStore::open(app).expect("reopen").get_i64("ui.count", 0), 42);
}

// ── 任务书验收点 3d：两个存档后写者覆盖、文件不损坏 ───────────────────────────

#[test]
fn later_writer_wins_and_file_stays_valid() {
    let _e = EnvGuard::new();
    let app = "org.ether.two";
    let a = SettingsStore::open(app).expect("open a");
    let b = SettingsStore::open(app).expect("open b");
    a.set_string("who", "A");
    a.sync().expect("a sync");
    // b 在 a 落盘前打开（读到旧内容），后写覆盖。
    b.set_string("who", "B");
    b.set_i64("b_only", 7);
    b.sync().expect("b sync");
    let text = std::fs::read_to_string(app_path(app)).unwrap();
    let doc = kanesumi_platform::toml_lite::parse(&text).expect("文件必须仍是合法 TOML 子集");
    assert_eq!(doc.str_or("who", ""), "B", "后写者覆盖");
    assert_eq!(doc.get("b_only").and_then(kanesumi_platform::toml_lite::Value::as_int), Some(7));
    assert!(a.sync().is_ok(), "a 再落盘不报错（幂等写回）");
}

// ── 事件：同一进程内的变化推 SettingStored ───────────────────────────────────

#[test]
fn set_pushes_setting_stored_event() {
    let _e = EnvGuard::new();
    let _platform = kanesumi_platform::Platform::new(std::sync::Arc::new(|| {}));
    let s = SettingsStore::open("org.ether.events").expect("open");
    s.set_bool("a.b", true);
    s.remove("a.b");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let mut got = Vec::new();
    while got.len() < 2 {
        got.extend(_platform.poll_events());
        if got.len() >= 2 {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "等 SettingStored 超时");
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let keys: Vec<String> = got
        .into_iter()
        .filter_map(|e| match e {
            kanesumi_platform::PlatformEvent::SettingStored { key } => Some(key),
            _ => None,
        })
        .collect();
    assert_eq!(keys, ["a.b", "a.b"], "set 与 remove 都推事件");
}

// ── 边界：remove 不存在的键不推事件；非法 app_id 报错 ─────────────────────────

#[test]
fn edge_cases() {
    let _e = EnvGuard::new();
    let s = SettingsStore::open("org.ether.edge").expect("open");
    assert!(!s.remove("no.such.key"), "删不存在的键返回 false");
    assert!(s.is_dirty() == false);
    assert!(SettingsStore::open("").is_err(), "空 app_id");
    assert!(SettingsStore::open("a/b").is_err(), "带分隔符的 app_id");
}

#[test]
fn sync_all_writes_dirty_stores() {
    let _e = EnvGuard::new();
    let a = SettingsStore::open("org.ether.all1").expect("open");
    let b = SettingsStore::open("org.ether.all2").expect("open");
    a.set_bool("x", true);
    b.set_string("y", "z");
    let n = kanesumi_platform::settings_store::sync_all();
    assert!(n >= 2, "两个脏存档都落盘（>=2 是容许预热残留）：{n}");
    assert!(!a.is_dirty() && !b.is_dirty());
    assert_eq!(SettingsStore::open("org.ether.all2").expect("r").get_string("y", ""), "z");
}

// ── tp-b9：系统默认层 / 合并落盘 / 外部改动重读（KConfig 语义）──────────────────

use kanesumi_platform::settings_store::ReloadOutcome;

/// tp-b9 专用临时目录；每个用例一个，避免并行互踩。
fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "kanesumi-settings-b9-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建临时目录");
    dir
}

fn write(path: &std::path::Path, text: &str) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("建父目录");
    }
    std::fs::write(path, text).expect("写文件");
}

#[test]
fn system_defaults_fill_missing_user_values() {
    let root = scratch_dir("defaults");
    let defaults = root.join("etc/app/settings.toml");
    write(&defaults, "[ui]\nflag = true\nn = 7\nname = \"sys\"\n");
    let user = root.join("user/app");
    let s = SettingsStore::open_in("app", user.clone(), Some(defaults.clone())).expect("open");

    assert!(s.get_bool("ui.flag", false), "用户没写 → 系统默认");
    assert_eq!(s.get_i64("ui.n", 0), 7);
    assert_eq!(s.get_string("ui.name", ""), "sys");
    assert_eq!(s.get_string("ui.missing", "code"), "code", "两层都没有 → 调用处缺省");
    assert_eq!(s.defaults_path(), Some(defaults));
    assert!(!s.is_dirty(), "只读默认值不标脏");
    assert!(!user.join("settings.toml").exists(), "系统默认值不得落进用户文件");
}

#[test]
fn user_values_override_system_defaults_per_key() {
    let root = scratch_dir("override");
    let defaults = root.join("etc/app/settings.toml");
    write(&defaults, "[ui]\nflag = true\nn = 7\nname = \"sys\"\n");
    let user = root.join("user/app");
    write(&user.join("settings.toml"), "[ui]\nflag = false\nn = 3\n");
    let s = SettingsStore::open_in("app", user, Some(defaults)).expect("open");

    assert!(!s.get_bool("ui.flag", true), "用户覆盖系统默认");
    assert_eq!(s.get_i64("ui.n", 0), 3);
    assert_eq!(s.get_string("ui.name", ""), "sys", "未覆盖的键逐项落回系统默认");
    assert!(s.is_overridden("ui.flag"));
    assert!(!s.is_overridden("ui.name"));
}

#[test]
fn revert_to_default_removes_user_entry_and_falls_back() {
    let root = scratch_dir("revert");
    let defaults = root.join("etc/app/settings.toml");
    write(&defaults, "[ui]\nflag = true\n");
    let user = root.join("user/app");
    write(&user.join("settings.toml"), "[ui]\nflag = false\n");
    let s = SettingsStore::open_in("app", user.clone(), Some(defaults.clone())).expect("open");

    assert!(!s.get_bool("ui.flag", true));
    assert!(s.revert_to_default("ui.flag"), "有用户覆盖 → 删除成功");
    assert!(s.get_bool("ui.flag", false), "回落到系统默认");
    assert!(s.is_dirty());
    assert!(!s.revert_to_default("ui.flag"), "再删一次返回 false");

    s.sync().expect("sync");
    let text = std::fs::read_to_string(user.join("settings.toml")).expect("读回");
    assert!(!text.contains("flag"), "用户覆盖已删除：{text}");
    assert!(
        SettingsStore::open_in("app", user, Some(defaults)).expect("reopen").get_bool("ui.flag", false),
        "重开后仍回落到系统默认"
    );
}

#[test]
fn sync_preserves_external_edits_to_other_keys() {
    let root = scratch_dir("merge");
    let user = root.join("user/app");
    let s = SettingsStore::open_in("app", user.clone(), None).expect("open");
    s.set_i64("ui.a", 1);
    // 另一个进程在落盘前追加了键与注释。
    write(&user.join("settings.toml"), "# external\n[other]\nb = 2\n");
    s.sync().expect("sync");

    let text = std::fs::read_to_string(user.join("settings.toml")).expect("读回");
    assert!(text.contains("a = 1"), "本进程的键写入：{text}");
    assert!(text.contains("b = 2"), "外部键不得被整文件覆盖：{text}");
    assert!(text.contains("# external"), "外部注释保留：{text}");
    let doc = kanesumi_platform::toml_lite::parse(&text).expect("仍是合法 TOML 子集");
    assert_eq!(doc.get("other.b").and_then(kanesumi_platform::toml_lite::Value::as_int), Some(2));
}

#[test]
fn external_edit_to_our_key_loses_to_memory() {
    let root = scratch_dir("winner");
    let user = root.join("user/app");
    let s = SettingsStore::open_in("app", user.clone(), None).expect("open");
    s.set_i64("ui.x", 9);
    write(&user.join("settings.toml"), "[ui]\nx = 2\n");
    s.sync().expect("sync");
    assert_eq!(s.get_i64("ui.x", 0), 9, "本进程改过的键以内存为准");
    let text = std::fs::read_to_string(user.join("settings.toml")).expect("读回");
    assert!(text.contains("x = 9"), "{text}");
}

#[test]
fn reload_reports_external_changes_and_updates_values() {
    let root = scratch_dir("reload");
    let user = root.join("user/app");
    write(&user.join("settings.toml"), "[ui]\nx = 1\n");
    let s = SettingsStore::open_in("app", user.clone(), None).expect("open");
    assert_eq!(s.get_i64("ui.x", 0), 1);

    // 长度变化 → 指纹必变（不依赖 mtime 精度）。
    write(&user.join("settings.toml"), "[ui]\nx = 22\n");
    match s.reload_if_changed().expect("reload") {
        ReloadOutcome::Reloaded { changed_keys } => assert_eq!(changed_keys, ["ui.x"]),
        other => panic!("期望 Reloaded，得到 {other:?}"),
    }
    assert_eq!(s.get_i64("ui.x", 0), 22);
}

#[test]
fn reload_skips_when_dirty_and_keeps_memory() {
    let root = scratch_dir("dirty");
    let user = root.join("user/app");
    write(&user.join("settings.toml"), "[ui]\nx = 1\n");
    let s = SettingsStore::open_in("app", user.clone(), None).expect("open");
    s.set_i64("ui.y", 5);
    write(&user.join("settings.toml"), "[ui]\nx = 22\n");
    assert_eq!(s.reload().expect("reload"), ReloadOutcome::SkippedDirty);
    assert_eq!(s.get_i64("ui.y", 0), 5, "不丢未落盘改动");
    assert_eq!(s.get_i64("ui.x", 0), 1, "未重读磁盘");
}

#[test]
fn reload_if_changed_is_quiet_when_unchanged() {
    let root = scratch_dir("unchanged");
    let user = root.join("user/app");
    write(&user.join("settings.toml"), "[ui]\nx = 1\n");
    let s = SettingsStore::open_in("app", user, None).expect("open");
    assert_eq!(s.reload_if_changed().expect("first"), ReloadOutcome::Unchanged);
    assert_eq!(s.reload_if_changed().expect("second"), ReloadOutcome::Unchanged);
}
