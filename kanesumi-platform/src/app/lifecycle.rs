// lifecycle.rs —— 应用生命周期（tp-b5）：单实例、D-Bus 激活、打开文件。
//
// 契约照 `docs/third_party/tasks/tp-b5-app-lifecycle.md`：以 app_id 占用会话总线名，
// 首实例导出 `org.freedesktop.Application`；后续实例把参数转成 `Open` / `Activate`
// 后以 0 退出，不建窗口。会话总线不可用时退化为不单实例（写一次诊断）。
//
// 只在 UI 线程调用一次 [`acquire_single_instance`]；占用成功后服务线程保持连接并
// 把调用转成 [`LifecycleEvent`]，外壳每帧 `try_recv` 交给 App。

use std::collections::BTreeMap;
use std::sync::mpsc::{self, Receiver, Sender};

/// `org.freedesktop.Application` 的 platform_data（键值都是字符串）。
pub type PlatformData = BTreeMap<String, String>;

/// `ActivateAction` 的参数（tp-b5b）：只保留字符串 / 布尔 / 整数，其余类型丢弃并写诊断。
///
/// 加 `#[non_exhaustive]`：门户 / 桌面多给一种 D-Bus 参数类型（`Double`、数组）就得
/// 加变体，下游穷举须留通配（参 reports/tp-d4-final.md N1）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ActionParam {
    String(String),
    Bool(bool),
    Int(i64),
}

/// 应用生命周期事件。
///
/// 加 `#[non_exhaustive]`：桌面会继续加激活入口（b5b 已加过 `ActionInvoked`），
/// 应用侧穷举须留通配（参 reports/tp-d4-final.md F7）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum LifecycleEvent {
    /// 另一个进程调用 `Activate`。
    Activated { platform_data: PlatformData },
    /// 另一个进程调用 `ActivateAction`：动作名 + 参数，是否处理由应用决定。
    ActionInvoked {
        name: String,
        params: Vec<ActionParam>,
        platform_data: PlatformData,
    },
    /// 另一个进程调用 `Open`（或首启带文件参数）。
    Opened {
        uris: Vec<String>,
        platform_data: PlatformData,
    },
}

/// 单实例获取结果。
///
/// 加 `#[non_exhaustive]`：将来可能多出「退化 / 占名失败但可继续」一类结果，
/// 调用方穷举须留通配（参 reports/tp-d4-final.md F7）。
#[non_exhaustive]
pub enum AcquireOutcome {
    /// 本进程是首实例；`handle` 可能处于惰性态（无总线时不会收到事件）。
    Primary(LifecycleHandle),
    /// 已有首实例：参数已转发，调用方应直接以 0 退出。
    Secondary,
}

// `AcquireOutcome` 包着持有通道的句柄，`derive(Debug)` 会把接收端/闭包细节带进日志。
// 手写只打印形态与句柄状态（参 reports/tp-d4-final.md F7）。
impl std::fmt::Debug for AcquireOutcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Primary(handle) => f.debug_tuple("Primary").field(handle).finish(),
            Self::Secondary => f.write_str("Secondary"),
        }
    }
}

/// 首实例的事件句柄。`Drop` 会关闭服务线程（释放总线名）。
#[non_exhaustive]
pub struct LifecycleHandle {
    rx: Receiver<LifecycleEvent>,
    stop: Option<Sender<()>>,
}

// 通道不实现 `Debug`；手写只暴露「惰性 / 活跃」与接收端在位与否，
// 不打印事件内容，也不让闭包或通道内部细节进日志（参 reports/tp-d4-final.md F7）。
impl std::fmt::Debug for LifecycleHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let state = match self.stop {
            Some(_) => "active",
            None => "inert",
        };
        f.debug_struct("LifecycleHandle")
            .field("state", &state)
            .field("receiver", &"present")
            .finish()
    }
}

impl LifecycleHandle {
    /// 无总线 / 服务注册失败时的惰性句柄：永远没有事件。
    fn inert() -> Self {
        let (_tx, rx) = mpsc::channel();
        Self { rx, stop: None }
    }

    /// 非阻塞取一条生命周期事件。
    pub fn try_recv(&self) -> Option<LifecycleEvent> {
        self.rx.try_recv().ok()
    }
}

impl Drop for LifecycleHandle {
    fn drop(&mut self) {
        // 断开 stop 通道 → 服务线程退出 → 连接释放、总线名释放。
        self.stop.take();
    }
}

/// 取出并清除 `XDG_ACTIVATION_TOKEN`；空串视为没有。
pub fn take_activation_token() -> Option<String> {
    let raw = std::env::var("XDG_ACTIVATION_TOKEN").ok();
    // SAFETY（环境变量）：本函数只在启动单线程阶段调用；Rust 2024 的 set/remove_var 是 unsafe。
    unsafe { std::env::remove_var("XDG_ACTIVATION_TOKEN") };
    non_empty_token(raw.as_deref())
}

fn non_empty_token(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

/// 命令行参数 → URI 列表：已是 URI 的原样保留；本地路径转绝对 `file://` URI。
pub fn args_to_uris(args: &[String]) -> Vec<String> {
    args.iter()
        .filter(|a| !a.starts_with('-'))
        .map(|a| {
            if a.contains("://") {
                a.clone()
            } else {
                let path = std::path::Path::new(a);
                let abs = if path.is_absolute() {
                    path.to_path_buf()
                } else {
                    std::env::current_dir()
                        .map(|cwd| cwd.join(path))
                        .unwrap_or_else(|_| path.to_path_buf())
                };
                let abs = abs.canonicalize().unwrap_or(abs);
                format!("file://{}", percent_encode_path(&abs.to_string_lossy()))
            }
        })
        .collect()
}

/// 路径最小百分号编码：保留 URI 路径允许的 ASCII，其余（空格 / 非 ASCII）按 UTF-8 转义。
fn percent_encode_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for b in path.bytes() {
        let keep = b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'_' | b'.' | b'~');
        if keep {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// 会话总线名占用 + 首实例服务。
///
/// `waker` 在每次有生命周期事件入队后调用（harness 传 `wake::request`）。
#[cfg(target_os = "linux")]
pub fn acquire_single_instance(
    app_id: &str,
    args: &[String],
    waker: std::sync::Arc<dyn Fn() + Send + Sync>,
) -> AcquireOutcome {
    use zbus::blocking::Connection;
    use zbus::fdo::{RequestNameFlags, RequestNameReply};

    let conn = match Connection::session() {
        Ok(c) => c,
        Err(e) => {
            log::warn!("会话总线不可用，单实例退化：{e}");
            return AcquireOutcome::Primary(LifecycleHandle::inert());
        }
    };
    // 先占名：DoNotQueue = 拿不到立刻返回，不进队列。
    match conn.request_name_with_flags(app_id, RequestNameFlags::DoNotQueue.into()) {
        Ok(RequestNameReply::PrimaryOwner) => {}
        Ok(_) => {
            // 已有首实例：把本次参数转成 Open / Activate 后退出。
            forward_to_primary(&conn, app_id, args);
            return AcquireOutcome::Secondary;
        }
        // DoNotQueue 下 zbus 用 `NameTaken` 表示「已有首实例」（不是失败）。
        Err(zbus::Error::NameTaken) => {
            forward_to_primary(&conn, app_id, args);
            return AcquireOutcome::Secondary;
        }
        Err(e) => {
            log::warn!("单实例占名失败（退化为不单实例）：{e}");
            return AcquireOutcome::Primary(LifecycleHandle::inert());
        }
    }

    let (tx, rx) = mpsc::channel();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let iface = AppIface { tx, waker };
    if let Err(e) = conn
        .object_server()
        .at("/org/freedesktop/Application", iface)
    {
        log::warn!("org.freedesktop.Application 注册失败（退化为不单实例）：{e}");
        return AcquireOutcome::Primary(LifecycleHandle::inert());
    }
    // 保持连接与对象服务器存活；handle 丢弃时 stop 断开 → recv 返回 → 连接释放。
    std::thread::Builder::new()
        .name("kanesumi-lifecycle".into())
        .spawn(move || {
            let _conn = conn;
            let _ = stop_rx.recv();
        })
        .ok();
    AcquireOutcome::Primary(LifecycleHandle {
        rx,
        stop: Some(stop_tx),
    })
}

#[cfg(not(target_os = "linux"))]
pub fn acquire_single_instance(
    _app_id: &str,
    _args: &[String],
    _waker: std::sync::Arc<dyn Fn() + Send + Sync>,
) -> AcquireOutcome {
    AcquireOutcome::Primary(LifecycleHandle::inert())
}

#[cfg(target_os = "linux")]
fn forward_to_primary(conn: &zbus::blocking::Connection, app_id: &str, args: &[String]) {
    use zbus::zvariant::OwnedValue;
    let data: std::collections::HashMap<String, OwnedValue> = std::collections::HashMap::new();
    let uris = args_to_uris(args);
    let path = "/org/freedesktop/Application";
    let iface = "org.freedesktop.Application";
    // 直接 call_method：不依赖代理生成，签名照规范（Open(as, a{sv}) / Activate(a{sv})）。
    let result = if uris.is_empty() {
        conn.call_method(Some(app_id), path, Some(iface), "Activate", &(data,))
    } else {
        conn.call_method(Some(app_id), path, Some(iface), "Open", &(uris, data))
    };
    if let Err(e) = result {
        log::warn!("转发到首实例失败：{e}");
    }
}

#[cfg(target_os = "linux")]
struct AppIface {
    tx: Sender<LifecycleEvent>,
    waker: std::sync::Arc<dyn Fn() + Send + Sync>,
}

#[cfg(target_os = "linux")]
#[zbus::interface(name = "org.freedesktop.Application")]
impl AppIface {
    fn activate(&self, platform_data: std::collections::HashMap<String, zbus::zvariant::OwnedValue>) {
        log::info!("Application.Activate");
        self.push(LifecycleEvent::Activated {
            platform_data: platform_data_from(platform_data),
        });
    }

    fn open(
        &self,
        uris: Vec<String>,
        platform_data: std::collections::HashMap<String, zbus::zvariant::OwnedValue>,
    ) {
        log::info!("Application.Open uris={uris:?}");
        self.push(LifecycleEvent::Opened {
            uris,
            platform_data: platform_data_from(platform_data),
        });
    }

    fn activate_action(
        &self,
        action_name: String,
        parameter: Vec<zbus::zvariant::OwnedValue>,
        platform_data: std::collections::HashMap<String, zbus::zvariant::OwnedValue>,
    ) {
        log::info!(
            "Application.ActivateAction action={action_name} parameter={} 项",
            parameter.len()
        );
        self.push(LifecycleEvent::ActionInvoked {
            name: action_name,
            params: action_params(parameter),
            platform_data: platform_data_from(platform_data),
        });
    }
}

#[cfg(target_os = "linux")]
impl AppIface {
    fn push(&self, event: LifecycleEvent) {
        let _ = self.tx.send(event);
        (self.waker)();
    }
}

#[cfg(target_os = "linux")]
fn action_params(raw: Vec<zbus::zvariant::OwnedValue>) -> Vec<ActionParam> {
    raw.into_iter()
        .filter_map(|value| {
            if let Ok(s) = String::try_from(value.clone()) {
                return Some(ActionParam::String(s));
            }
            if let Ok(b) = bool::try_from(value.clone()) {
                return Some(ActionParam::Bool(b));
            }
            let int = [
                i64::try_from(value.clone()).map(ActionParam::Int),
                i32::try_from(value.clone()).map(|v| ActionParam::Int(v as i64)),
                u32::try_from(value.clone()).map(|v| ActionParam::Int(v as i64)),
                u64::try_from(value.clone()).map(|v| ActionParam::Int(v as i64)),
            ]
            .into_iter()
            .find_map(Result::ok);
            if let Some(v) = int {
                return Some(v);
            }
            let _ = value;
            log::debug!("ActivateAction 参数类型未支持（已丢弃）");
            None
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn platform_data_from(
    map: std::collections::HashMap<String, zbus::zvariant::OwnedValue>,
) -> PlatformData {
    map.into_iter()
        .filter_map(|(k, v)| {
            let s = String::try_from(v).ok()?;
            Some((k, s))
        })
        .collect()
}

/// 首启参数：与后续 `Open` 走同一入口（harness 在拿到首实例句柄后调用一次）。
pub fn initial_open(args: &[String]) -> Option<LifecycleEvent> {
    let uris = args_to_uris(args);
    if uris.is_empty() {
        None
    } else {
        Some(LifecycleEvent::Opened {
            uris,
            platform_data: PlatformData::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_path_becomes_absolute_file_uri() {
        let cwd = std::env::current_dir().unwrap();
        let uris = args_to_uris(&["a b.txt".into()]);
        assert_eq!(uris.len(), 1);
        assert!(uris[0].starts_with("file:///"), "{}", uris[0]);
        assert!(uris[0].contains("a%20b.txt"), "{}", uris[0]);
        let tail = uris[0].trim_start_matches("file://");
        assert!(
            std::path::Path::new(tail)
                .starts_with(cwd.canonicalize().unwrap_or(cwd)),
            "相对路径必须基于当前目录"
        );
    }

    #[test]
    fn existing_uri_kept_and_flags_skipped() {
        let uris = args_to_uris(&["--foo".into(), "https://example.com/x".into()]);
        assert_eq!(uris, ["https://example.com/x"]);
    }

    #[test]
    fn take_activation_token_clears_env() {
        // SAFETY: 本测试独占该环境变量；同文件的其它用例不读它。
        unsafe { std::env::set_var("XDG_ACTIVATION_TOKEN", "tok-123") };
        assert_eq!(take_activation_token(), Some("tok-123".into()));
        assert!(std::env::var_os("XDG_ACTIVATION_TOKEN").is_none(), "读取后必须清除");
        assert_eq!(take_activation_token(), None);
    }

    #[test]
    fn action_params_keep_supported_scalars() {
        let own = |v: zbus::zvariant::Value<'static>| {
            zbus::zvariant::OwnedValue::try_from(v).expect("值可拥有")
        };
        let raw = vec![
            own(zbus::zvariant::Value::from("quit")),
            own(zbus::zvariant::Value::from(true)),
            own(zbus::zvariant::Value::from(7i32)),
            own(zbus::zvariant::Value::from(9u64)),
        ];
        assert_eq!(
            action_params(raw),
            [
                ActionParam::String("quit".into()),
                ActionParam::Bool(true),
                ActionParam::Int(7),
                ActionParam::Int(9),
            ]
        );
    }

    #[test]
    fn debug_shows_handle_state_without_channel_contents() {
        // 只暴露惰性 / 活跃与接收端在位，不打印事件内容（参 reports/tp-d4-final.md F7）。
        let text = format!("{:?}", AcquireOutcome::Primary(LifecycleHandle::inert()));
        assert!(text.contains("inert"), "{text}");
        assert!(text.contains("receiver"), "{text}");
        assert!(!text.contains("LifecycleEvent"), "不得打印事件类型：{text}");
        assert_eq!(format!("{:?}", AcquireOutcome::Secondary), "Secondary");
    }

    #[test]
    fn empty_or_blank_token_is_none() {
        assert_eq!(non_empty_token(None), None);
        assert_eq!(non_empty_token(Some("")), None);
        assert_eq!(non_empty_token(Some("  ")), None);
        assert_eq!(non_empty_token(Some("abc")), Some("abc".into()));
    }
}
