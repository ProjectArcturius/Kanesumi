// linux_backend.rs —— 生产后端：懒连接的 zbus 5 阻塞会话总线。
//
// 首次需要总线的服务才连；连不上把首个原因记档，此后所有 D-Bus 服务立刻回
// `Unavailable { reason }`（架构 §5：首次退化写一行诊断，之后同类不刷屏）。
// zbus 阻塞调用缺省 25 s 超时（架构 §5 口径）；带交互的 portal 请求的超时与取消
// 语义在各自任务书里定。

use std::collections::HashMap;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::PlatformError;
use crate::notify::OwnNotifications;
use crate::{FileDialogMethod, PortalSink, RequestId};

/// Linux 生产后端。只在平台服务线程上运行（单线程，无内部锁）。
pub(super) struct LinuxBackend {
    conn: Option<zbus::blocking::Connection>,
    conn_failed: Option<String>,
    /// `GetCapabilities` 缓存（tp-b7）：服务端能力在一次会话里不变。
    notification_caps: Option<Vec<String>>,
    /// 本进程发出的通知 id；监听线程只转发这里的 id。
    own_notifications: Arc<Mutex<OwnNotifications>>,
    /// 未完成的门户请求（tp-b6b）：`RequestId → 请求对象路径 + 结果回调`。
    /// 服务线程（取消）与信号泵线程（`Response`）共享；两边在同一把锁上定胜负，
    /// 先取走的一方交付结果，另一方什么也不做 —— 保证一个请求只出一条事件。
    portal_pending: Arc<Mutex<HashMap<RequestId, PendingPortal>>>,
    /// 信号泵线程是否已起：一次进程一次，且必须先订阅再发请求（规范要求，避免丢信号）。
    portal_pump: bool,
    /// 托盘订阅句柄（tp-d12）：`None` = 尚未订阅。协议线程在后台跑，
    /// 平台服务线程只做非阻塞的入队。
    tray: Option<crate::tray::linux::TrayHandle>,
}

/// 一条还在等 `Response` 的门户请求。
struct PendingPortal {
    /// 门户请求对象路径（`/org/freedesktop/portal/desktop/request/<发送者>/<token>`）。
    path: String,
    sink: PortalSink,
}

impl LinuxBackend {
    pub(super) fn new() -> Self {
        Self {
            conn: None,
            conn_failed: None,
            notification_caps: None,
            own_notifications: Arc::new(Mutex::new(OwnNotifications::default())),
            portal_pending: Arc::new(Mutex::new(HashMap::new())),
            portal_pump: false,
            tray: None,
        }
    }

    /// 懒连接：首次调用才连会话总线。失败记档并复用（每次都重试会把 UI 卡在
    /// 连接超时上——失败后由调用方决定何时再试）。
    fn ensure_conn(&mut self) -> Result<&zbus::blocking::Connection, PlatformError> {
        if self.conn.is_none() {
            match zbus::blocking::Connection::session() {
                Ok(conn) => {
                    log::info!("kanesumi-platform：会话总线已连接");
                    self.conn = Some(conn);
                    self.conn_failed = None;
                }
                Err(e) => {
                    let reason = format!("会话总线连接失败：{e}");
                    if self.conn_failed.is_none() {
                        log::warn!("kanesumi-platform：{reason}（D-Bus 服务全部不可用）");
                    }
                    self.conn_failed = Some(reason);
                }
            }
        }
        if let Some(conn) = self.conn.as_ref() {
            return Ok(conn);
        }
        let reason = self
            .conn_failed
            .clone()
            .unwrap_or_else(|| "会话总线不可用".into());
        Err(PlatformError::unavailable(reason))
    }
}


// ── 门户外观设置（tp-a4）──────────────────────────────────────────────────────
//
// 读 `org.freedesktop.portal.Settings`（本机规范 `/usr/share/dbus-1/interfaces/
// org.freedesktop.portal.Settings.xml`，xdg-desktop-portal 1.22.1 / 接口版本 2）。
// 键名与语义在 `crate::settings::portal` 里定，这里只负责把 D-Bus 回包翻成那一层的类型。

use zbus::zvariant;

use crate::settings::{AppearanceValues, portal};
use crate::AppearanceSink;

const PORTAL_DEST: &str = "org.freedesktop.portal.Desktop";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
const SETTINGS_IFACE: &str = "org.freedesktop.portal.Settings";

impl LinuxBackend {
    /// 造门户 Settings 代理（每次新建，免去自引用结构）。
    fn settings_proxy(
        conn: &zbus::blocking::Connection,
    ) -> Result<zbus::blocking::Proxy<'static>, PlatformError> {
        // `new_owned`：代理持有连接（连接内部是 Arc 克隆），拿到 `'static` 生命周期，
        // 才能把代理连同信号迭代器一起移进监听线程。
        zbus::blocking::Proxy::new_owned(conn.clone(), PORTAL_DEST, PORTAL_PATH, SETTINGS_IFACE)
            .map_err(|e| PlatformError::unavailable(format!("门户 Settings 代理创建失败：{e}")))
    }
}

/// 从 `ReadOne` 的 `v` 回包里取 `u32`（`color-scheme` / `contrast` / `reduced-motion`）。
fn as_u32(value: &zvariant::Value<'_>) -> Option<u32> {
    match value {
        zvariant::Value::U32(v) => Some(*v),
        // 有的后端回 U8/U16 或 Int32；宽容一层，避免把「有值」误判成「无偏好」。
        zvariant::Value::U8(v) => Some(u32::from(*v)),
        zvariant::Value::U16(v) => Some(u32::from(*v)),
        zvariant::Value::I32(v) => u32::try_from(*v).ok(),
        _ => None,
    }
}

/// 从 `accent-color` 的 `(ddd)` 回包里取三通道。
fn as_srgb(value: &zvariant::Value<'_>) -> Option<(f64, f64, f64)> {
    let zvariant::Value::Structure(s) = value else { return None };
    let fields = s.fields();
    let [r, g, b] = fields else { return None };
    let num = |v: &zvariant::Value<'_>| -> Option<f64> {
        match v {
            zvariant::Value::F64(x) => Some(*x),
            _ => None,
        }
    };
    Some((num(r)?, num(g)?, num(b)?))
}

// ── 系统通知（tp-b7）──────────────────────────────────────────────────────────
//
// 规范：freedesktop Desktop Notifications 1.2，接口 `org.freedesktop.Notifications`
// （本机 `/usr/share/dbus-1/interfaces/org.freedesktop.Notifications.xml`）。
// 正文默认按纯文本发：服务端声明 `body-markup` 时先转义，避免用户输入被当成标签。

const NOTIFY_DEST: &str = "org.freedesktop.Notifications";
const NOTIFY_PATH: &str = "/org/freedesktop/Notifications";
const NOTIFY_IFACE: &str = "org.freedesktop.Notifications";

impl LinuxBackend {
    fn notifications_proxy(
        conn: &zbus::blocking::Connection,
    ) -> Result<zbus::blocking::Proxy<'static>, PlatformError> {
        zbus::blocking::Proxy::new_owned(conn.clone(), NOTIFY_DEST, NOTIFY_PATH, NOTIFY_IFACE)
            .map_err(|e| PlatformError::unavailable(format!("通知服务代理创建失败：{e}")))
    }

    /// 读并缓存服务端能力。失败不缓存（服务端可能稍后才起来）。
    fn notify_capabilities(&mut self) -> Result<Vec<String>, PlatformError> {
        if let Some(caps) = &self.notification_caps {
            return Ok(caps.clone());
        }
        let conn = self.ensure_conn()?.clone();
        let proxy = Self::notifications_proxy(&conn)?;
        let caps: Vec<String> = proxy.call("GetCapabilities", &()).map_err(|e| {
            PlatformError::Failed { message: format!("GetCapabilities: {e}") }
        })?;
        self.notification_caps = Some(caps.clone());
        Ok(caps)
    }
}

fn owned_value(value: zvariant::Value<'_>) -> Option<zvariant::OwnedValue> {
    value.try_into().ok()
}

// ── 文件选择与打开 URI（tp-b6 / b6b）─────────────────────────────────────────
//
// 规范：xdg-desktop-portal 接口 `org.freedesktop.portal.FileChooser` /
// `org.freedesktop.portal.OpenURI`（接口版本 1）。结果经 `Request.Response` 信号：
// 0 = 成功，1 = 用户取消，2 = 其他失败。请求对象路径按规范由「调用方唯一名 + handle_token」
// 预测，必须先订阅再调用，避免丢信号。
//
// 平台服务线程不等用户应答（tp-b6b）：方法调用返回后请求就交给门户，`Response` 由一条
// 常驻信号泵线程（`MessageIterator` + 匹配规则）路由回各自的回调。为什么用一条泵而不是
// 每条请求一条线程：`Request.Close` 之后门户**不再**发 `Response`（Request 接口文档），
// 一条阻塞在信号上的线程永远醒不了；泵线程只认路径、取消直接在服务线程交付结果，
// 请求侧没有会卡住的线程。

const PORTAL_REQUEST_IFACE: &str = "org.freedesktop.portal.Request";
const FILECHOOSER_IFACE: &str = "org.freedesktop.portal.FileChooser";
const OPENURI_IFACE: &str = "org.freedesktop.portal.OpenURI";
/// 门户请求对象路径前缀（规范固定）。
const PORTAL_REQUEST_NAMESPACE: &str = "/org/freedesktop/portal/desktop/request";

fn portal_token() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    format!("kanesumi{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

fn sender_segment(unique_name: &str) -> String {
    unique_name.trim_start_matches(':').replace('.', "_")
}

fn request_path(conn: &zbus::blocking::Connection, token: &str) -> String {
    let sender = conn
        .unique_name()
        .map(|n| sender_segment(n.as_str()))
        .unwrap_or_default();
    format!("/org/freedesktop/portal/desktop/request/{sender}/{token}")
}

fn portal_proxy(
    conn: &zbus::blocking::Connection,
    iface: &'static str,
) -> Result<zbus::blocking::Proxy<'static>, PlatformError> {
    zbus::blocking::Proxy::new_owned(
        conn.clone(),
        PORTAL_DEST,
        PORTAL_PATH,
        iface,
    )
    .map_err(|e| PlatformError::unavailable(format!("门户 {iface} 代理创建失败：{e}")))
}

/// 单个过滤器 → portal 的 `(sa(us))` 结构。
fn filter_structure(filter: &crate::portal::FileFilter) -> zvariant::Structure<'static> {
    let (name, rules) = filter.entries();
    let mut rule_array = zvariant::Array::new(
        &"(us)".parse::<zvariant::Signature>().expect("固定签名"),
    );
    for (kind, text) in rules {
        let rule = zvariant::Structure::from((kind, text));
        rule_array
            .append(zvariant::Value::Structure(rule))
            .expect("规则签名固定");
    }
    zvariant::Structure::from((name, rule_array))
}

/// 过滤器数组 → `a(sa(us))`。
fn filters_value(filters: &[crate::portal::FileFilter]) -> zvariant::Value<'static> {
    let mut array = zvariant::Array::new(
        &"(sa(us))".parse::<zvariant::Signature>().expect("固定签名"),
    );
    for filter in filters {
        array
            .append(zvariant::Value::Structure(filter_structure(filter)))
            .expect("过滤器签名固定");
    }
    zvariant::Value::Array(array)
}

fn file_dialog_options(
    options: &crate::portal::FileDialogOptions,
    token: &str,
) -> HashMap<String, zvariant::OwnedValue> {
    let mut out: HashMap<String, zvariant::OwnedValue> = HashMap::new();
    let mut put = |key: &str, value: zvariant::Value<'static>| {
        if let Ok(owned) = value.try_into() {
            out.insert(key.to_string(), owned);
        }
    };
    put("handle_token", zvariant::Value::from(token.to_string()));
    if let Some(label) = &options.accept_label {
        put("accept_label", zvariant::Value::from(label.clone()));
    }
    put("multiple", zvariant::Value::Bool(options.multiple));
    put("directory", zvariant::Value::Bool(options.directory));
    // 只发有匹配规则的过滤器：只有名字的空过滤器会被 KDE 后端判成 `invalid filter`，
    // 整个请求失败（2026-12-02 真机实测）。没有可用过滤器时干脆不发这个键。
    let usable: Vec<crate::portal::FileFilter> = options
        .filters
        .iter()
        .filter(|filter| filter.has_rules())
        .cloned()
        .collect();
    if !usable.is_empty() {
        put("filters", filters_value(&usable));
    }
    if let Some(filter) = &options.current_filter
        && filter.has_rules()
    {
        put(
            "current_filter",
            zvariant::Value::Structure(filter_structure(filter)),
        );
    }
    if let Some(name) = &options.suggested_name {
        put("current_name", zvariant::Value::from(name.clone()));
    }
    if let Some(folder) = &options.current_folder {
        // `ay`：文件系统路径字节 + NUL（tp-b6b，参 portal::path_bytes）。
        let bytes = crate::portal::path_bytes(folder);
        put("current_folder", zvariant::Value::from(bytes));
    }
    if !options.parent_window.is_empty() {
        put("modal", zvariant::Value::Bool(true));
    }
    out
}

type PortalResponse = (u32, HashMap<String, zvariant::OwnedValue>);

/// 从 `Response` 的 `results` 里取 `uris`（其余键忽略）。
///
/// 0 = 成功（没有 `uris` 键时给空表 —— `OpenURI` 的成功就长这样）；
/// 1 = 用户取消；2 = 其他失败。
fn uris_from_response(response: PortalResponse) -> Result<Vec<String>, PlatformError> {
    match response.0 {
        0 => {
            let uris = response
                .1
                .get("uris")
                .map(|value| match &**value {
                    zvariant::Value::Array(array) => array
                        .iter()
                        .filter_map(|item| match item {
                            zvariant::Value::Str(s) => Some(s.to_string()),
                            _ => None,
                        })
                        .collect::<Vec<String>>(),
                    _ => Vec::new(),
                })
                .unwrap_or_default();
            Ok(uris)
        }
        1 => Err(PlatformError::Cancelled),
        code => Err(PlatformError::Failed { message: format!("门户返回 {code}") }),
    }
}

fn xdg_open_command(uri: &str) -> Command {
    let mut command = Command::new("xdg-open");
    command
        .arg(uri)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

fn xdg_open(uri: &str) -> Result<(), PlatformError> {
    xdg_open_command(uri)
        .spawn()
        .map(|_| ())
        .map_err(|e| PlatformError::Failed { message: format!("xdg-open 启动失败：{e}") })
}

impl LinuxBackend {
    /// 起常驻的信号泵（一次进程一次）：只认 `org.freedesktop.portal.Request.Response`，
    /// 按对象路径把结果路由到登记的回调。匹配规则在返回前就装好，所以「先订阅再调用」
    /// 的规范要求由调用顺序保证 —— 装规则失败时本函数返回错误，请求根本不会发出。
    fn ensure_portal_pump(&mut self) -> Result<(), PlatformError> {
        if self.portal_pump {
            return Ok(());
        }
        let conn = self.ensure_conn()?.clone();
        let pending = self.portal_pending.clone();
        let rule = zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .interface(PORTAL_REQUEST_IFACE)
            .expect("固定接口名")
            .member("Response")
            .expect("固定成员名")
            .path_namespace(PORTAL_REQUEST_NAMESPACE)
            .expect("固定路径前缀")
            .build();
        let mut signals = zbus::blocking::MessageIterator::for_match_rule(rule, &conn, Some(64))
            .map_err(|e| PlatformError::unavailable(format!("订阅门户 Response 失败：{e}")))?;
        std::thread::Builder::new()
            .name("kanesumi-portal-response".into())
            .spawn(move || {
                // 连接克隆留在这个线程里：请求代理与信号的匹配规则都挂在它上面。
                let _keep_alive = conn;
                for message in signals.by_ref() {
                    let Ok(message) = message else { break };
                    let Some(path) = message.header().path().map(|p| p.as_str().to_string())
                    else {
                        continue;
                    };
                    let entry = pending
                        .lock()
                        .ok()
                        .and_then(|mut table| take_by_path(&mut table, &path));
                    let Some(entry) = entry else {
                        // 已取消 / 已交付 / 不是我们发的请求：丢弃（取消时已经交付过结果）。
                        continue;
                    };
                    let result = message
                        .body()
                        .deserialize::<PortalResponse>()
                        .map_err(|e| PlatformError::Failed {
                            message: format!("门户 Response 解析失败：{e}"),
                        })
                        .and_then(uris_from_response);
                    (entry.sink)(result);
                }
            })
            .map_err(|e| PlatformError::Failed { message: format!("起门户信号泵失败：{e}") })?;
        self.portal_pump = true;
        Ok(())
    }

    fn register_pending(&mut self, id: RequestId, path: String, sink: PortalSink) {
        if let Ok(mut table) = self.portal_pending.lock() {
            table.insert(id, PendingPortal { path, sink });
        }
    }

    /// 取走登记；`None` = 已被取消或 `Response` 已到（结果已交付）。
    fn take_pending(&mut self, id: RequestId) -> Option<PendingPortal> {
        self.portal_pending.lock().ok().and_then(|mut table| table.remove(&id))
    }

    /// 门户回的 handle 与预测路径不一致时改登记（规范建议以返回值校准）。
    fn repath_pending(&mut self, id: RequestId, path: String) {
        if let Ok(mut table) = self.portal_pending.lock()
            && let Some(entry) = table.get_mut(&id)
        {
            entry.path = path;
        }
    }

    /// 发文件选择 / 保存请求并**立刻返回**（tp-b6b）：结果由信号泵经 `sink` 送达。
    fn portal_file_dialog(
        &mut self,
        id: RequestId,
        method: FileDialogMethod,
        options: crate::portal::FileDialogOptions,
        sink: PortalSink,
    ) -> Result<(), PlatformError> {
        let conn = self.ensure_conn()?.clone();
        self.ensure_portal_pump()?;
        let token = portal_token();
        let path = request_path(&conn, &token);
        let dict = file_dialog_options(&options, &token);
        let title = options.title.clone().unwrap_or_default();
        let parent = options.parent_window.clone();
        // 先登记再调用：门户可能在方法返回前就发 `Response`（立刻失败 / 用户已有唯一选择）。
        self.register_pending(id, path.clone(), sink);
        let call = portal_proxy(&conn, FILECHOOSER_IFACE).and_then(|proxy| {
            let handle: zvariant::OwnedObjectPath = proxy
                .call(method.as_str(), &(parent.as_str(), title.as_str(), dict))
                .map_err(|e| PlatformError::Failed {
                    message: format!("{}: {e}", method.as_str()),
                })?;
            Ok(handle)
        });
        match call {
            Ok(handle) => {
                let actual = handle.as_str().to_string();
                if actual != path {
                    log::warn!("kanesumi-platform：门户 handle 与预测路径不一致，已按返回值校准");
                    self.repath_pending(id, actual);
                }
                Ok(())
            }
            Err(error) => {
                // 竞态：调用失败的同时 `Response` 可能已到并交付了结果（登记已被取走）。
                // 这时不能再回一条失败事件，否则一次请求出两条结果。
                if self.take_pending(id).is_none() {
                    return Ok(());
                }
                Err(error)
            }
        }
    }
}

/// 按对象路径取走登记（路径唯一：一个请求一个路径）。
fn take_by_path(
    table: &mut HashMap<RequestId, PendingPortal>,
    path: &str,
) -> Option<PendingPortal> {
    let id = table.iter().find(|(_, e)| e.path == path).map(|(id, _)| *id)?;
    table.remove(&id)
}

impl super::Backend for LinuxBackend {
    fn read_appearance(&mut self) -> Result<AppearanceValues, PlatformError> {
        let conn = self.ensure_conn()?.clone();
        let proxy = Self::settings_proxy(&conn)?;
        let read = |key: &str| -> Result<zvariant::OwnedValue, String> {
            proxy
                .call("ReadOne", &(portal::APPEARANCE_NAMESPACE, key))
                .map_err(|e| format!("{key}: {e}"))
        };
        // 逐项读：单项失败是「这一项没意见」（旧门户没有 reduced-motion），不是整级失败。
        let (mut ok_count, mut errors) = (0usize, Vec::new());
        let mut take = |key: &str| -> Option<zvariant::OwnedValue> {
            match read(key) {
                Ok(v) => {
                    ok_count += 1;
                    Some(v)
                }
                Err(e) => {
                    errors.push(e);
                    None
                }
            }
        };
        let scheme = take(portal::KEY_COLOR_SCHEME).as_deref().and_then(as_u32).and_then(portal::color_scheme);
        let accent = take(portal::KEY_ACCENT_COLOR)
            .as_deref()
            .and_then(as_srgb)
            .and_then(|(r, g, b)| portal::accent(r, g, b));
        let contrast = take(portal::KEY_CONTRAST).as_deref().and_then(as_u32).and_then(portal::contrast);
        let reduced = take(portal::KEY_REDUCED_MOTION)
            .as_deref()
            .and_then(as_u32)
            .and_then(portal::reduced_motion);
        if ok_count == 0 {
            // 四项全读不到：门户不存在 / 未实现该命名空间 → 整级不可用（架构 §5）。
            return Err(PlatformError::unavailable(format!(
                "门户外观设置不可读（{}）",
                errors.join("；")
            )));
        }
        Ok(portal::values(scheme, accent, contrast, reduced))
    }

    fn watch_appearance(&mut self, mut sink: AppearanceSink) -> Result<(), PlatformError> {
        let conn = self.ensure_conn()?.clone();
        let proxy = Self::settings_proxy(&conn)?;
        // 先确认能收到信号（订阅失败立刻回错误，别让上层以为在跟随后台）。
        let signals = proxy
            .receive_signal_with_args(
                "SettingChanged",
                &[(0, portal::APPEARANCE_NAMESPACE)],
            )
            .map_err(|e| PlatformError::unavailable(format!("订阅门户外观变化失败：{e}")))?;
        std::thread::Builder::new()
            .name("kanesumi-portal-appearance".into())
            .spawn(move || {
                // `signals` 借 `proxy`，两者一起活在这个线程里。
                let _proxy = proxy;
                for msg in signals {
                    let Ok((_ns, key, value)) =
                        msg.body().deserialize::<(String, String, zvariant::OwnedValue)>()
                    else {
                        continue;
                    };
                    let values = match key.as_str() {
                        portal::KEY_COLOR_SCHEME => portal::values(
                            as_u32(&value).and_then(portal::color_scheme),
                            None,
                            None,
                            None,
                        ),
                        portal::KEY_ACCENT_COLOR => portal::values(
                            None,
                            as_srgb(&value).and_then(|(r, g, b)| portal::accent(r, g, b)),
                            None,
                            None,
                        ),
                        portal::KEY_CONTRAST => portal::values(
                            None,
                            None,
                            as_u32(&value).and_then(portal::contrast),
                            None,
                        ),
                        portal::KEY_REDUCED_MOTION => portal::values(
                            None,
                            None,
                            None,
                            as_u32(&value).and_then(portal::reduced_motion),
                        ),
                        _ => continue,
                    };
                    sink(values);
                }
            })
            .map_err(|e| PlatformError::Failed { message: format!("起门户监听线程失败：{e}") })?;
        Ok(())
    }

    fn ping(&mut self, payload: String) -> Result<String, PlatformError> {
        // 示例服务不走总线（测的是请求-事件通路）。真正用总线的服务先 `ensure_conn()?`
        // 再调用 zbus 代理。
        Ok(payload)
    }

    fn notify(&mut self, n: crate::notify::Notification) -> Result<u32, PlatformError> {
        let conn = self.ensure_conn()?.clone();
        let proxy = Self::notifications_proxy(&conn)?;
        let caps = self.notify_capabilities().unwrap_or_default();
        let body = if !n.body_markup && caps.iter().any(|c| c == "body-markup") {
            crate::notify::escape_body(&n.body)
        } else {
            n.body.clone()
        };
        let mut hints: HashMap<String, zvariant::OwnedValue> = HashMap::new();
        if let Some(v) = owned_value(zvariant::Value::U8(n.urgency.as_u8())) {
            hints.insert("urgency".into(), v);
        }
        if let Some(category) = &n.category
            && let Some(v) = owned_value(zvariant::Value::from(category.as_str()))
        {
            hints.insert("category".into(), v);
        }
        let entry = n.desktop_entry.as_deref().unwrap_or(n.app_name.as_str());
        if !entry.is_empty()
            && let Some(v) = owned_value(zvariant::Value::from(entry))
        {
            hints.insert("desktop-entry".into(), v);
        }
        let mut actions = Vec::with_capacity(n.actions.len() * 2);
        for action in &n.actions {
            actions.push(action.key.clone());
            actions.push(action.label.clone());
        }
        let icon = n.icon.as_deref().unwrap_or("");
        let timeout = n.timeout_ms.unwrap_or(-1);
        let server_id: u32 = proxy
            .call(
                "Notify",
                &(
                    n.app_name.as_str(),
                    n.replaces.unwrap_or(0),
                    icon,
                    n.summary.as_str(),
                    body.as_str(),
                    actions,
                    hints,
                    timeout,
                ),
            )
            .map_err(|e| PlatformError::Failed { message: format!("Notify: {e}") })?;
        if let Ok(mut own) = self.own_notifications.lock() {
            own.remember(server_id);
        }
        Ok(server_id)
    }

    fn close_notification(&mut self, server_id: u32) -> Result<(), PlatformError> {
        let conn = self.ensure_conn()?.clone();
        let proxy = Self::notifications_proxy(&conn)?;
        let _: () = proxy
            .call("CloseNotification", &(server_id,))
            .map_err(|e| PlatformError::Failed { message: format!("CloseNotification: {e}") })?;
        Ok(())
    }

    fn notification_capabilities(&mut self) -> Result<Vec<String>, PlatformError> {
        self.notify_capabilities()
    }

    fn watch_notifications(
        &mut self,
        sink: crate::NotificationSink,
    ) -> Result<(), PlatformError> {
        let conn = self.ensure_conn()?.clone();
        let proxy = Self::notifications_proxy(&conn)?;
        let signals = proxy
            .receive_all_signals()
            .map_err(|e| PlatformError::Failed { message: format!("通知信号订阅失败：{e}") })?;
        let own = self.own_notifications.clone();
        std::thread::Builder::new()
            .name("kanesumi-notify".into())
            .spawn(move || {
                let _keep_alive = proxy;
                let mut sink = sink;
                for msg in signals {
                    let header = msg.header();
                    let Some(member) = header.member() else { continue };
                    match member.as_str() {
                        "ActionInvoked" => {
                            let Ok((server_id, action_key)) =
                                msg.body().deserialize::<(u32, String)>()
                            else {
                                continue;
                            };
                            let ours = own.lock().is_ok_and(|o| o.is_own(server_id));
                            if ours {
                                sink(crate::NotificationSignal::Action { server_id, action_key });
                            }
                        }
                        "NotificationClosed" => {
                            let Ok((server_id, reason)) =
                                msg.body().deserialize::<(u32, u32)>()
                            else {
                                continue;
                            };
                            let ours = own.lock().is_ok_and(|o| o.is_own(server_id));
                            if ours {
                                if let Ok(mut o) = own.lock() {
                                    o.forget(server_id);
                                }
                                sink(crate::NotificationSignal::Closed {
                                    server_id,
                                    reason: crate::notify::CloseReason::from_u32(reason),
                                });
                            }
                        }
                        _ => {}
                    }
                }
            })
            .map_err(|e| PlatformError::Failed { message: format!("起通知监听线程失败：{e}") })?;
        Ok(())
    }

    fn start_file_dialog(
        &mut self,
        id: RequestId,
        method: FileDialogMethod,
        options: crate::portal::FileDialogOptions,
        sink: PortalSink,
    ) -> Result<(), PlatformError> {
        self.portal_file_dialog(id, method, options, sink)
    }

    fn start_open_uri(
        &mut self,
        id: RequestId,
        uri: String,
        options: crate::portal::OpenUriOptions,
        sink: PortalSink,
    ) -> Result<(), PlatformError> {
        let conn = self.ensure_conn()?.clone();
        // OpenURI 的“无门户”是**正常退化**：错误码只用来判别要不要换 xdg-open，
        // 与文件选择（真失败）不同，故调用错误统一映射成 Unavailable。
        if let Err(error) = self.ensure_portal_pump() {
            return match error {
                PlatformError::Unavailable { .. } => {
                    xdg_open(&uri)?;
                    sink(Ok(Vec::new()));
                    Ok(())
                }
                other => Err(other),
            };
        }
        let token = portal_token();
        let path = request_path(&conn, &token);
        let mut dict: HashMap<String, zvariant::OwnedValue> = HashMap::new();
        let mut put = |key: &str, value: zvariant::Value<'static>| {
            if let Ok(owned) = value.try_into() {
                dict.insert(key.to_string(), owned);
            }
        };
        put("handle_token", zvariant::Value::from(token.clone()));
        put("writable", zvariant::Value::Bool(options.writable));
        if !options.activation_token.is_empty() {
            put(
                "activation_token",
                zvariant::Value::from(options.activation_token.clone()),
            );
        }
        let parent = options.parent_window.clone();
        self.register_pending(id, path.clone(), sink);
        let call = portal_proxy(&conn, OPENURI_IFACE).and_then(|proxy| {
            let handle: zvariant::OwnedObjectPath = proxy
                .call("OpenURI", &(parent.as_str(), uri.as_str(), dict))
                .map_err(|e| PlatformError::Unavailable { reason: format!("OpenURI: {e}") })?;
            Ok(handle)
        });
        match call {
            Ok(handle) => {
                let actual = handle.as_str().to_string();
                if actual != path {
                    self.repath_pending(id, actual);
                }
                Ok(())
            }
            Err(error) => {
                // 先看 `Response` 是否已经交付；没交付才走 xdg-open 退化。
                let Some(entry) = self.take_pending(id) else {
                    return Ok(());
                };
                match error {
                    PlatformError::Unavailable { .. } => {
                        xdg_open(&uri)?;
                        (entry.sink)(Ok(Vec::new()));
                        Ok(())
                    }
                    other => Err(other),
                }
            }
        }
    }

    fn cancel_request(&mut self, id: RequestId) {
        // 先取走登记再 Close：`Close` 之后门户不再发 `Response`（Request 接口文档），
        // 结果必须由这里交付；取走也保证晚到的信号被丢弃，一个请求只出一条事件。
        let Some(entry) = self.take_pending(id) else {
            log::debug!("kanesumi-platform：取消 {id:?} —— 未知或已结束，忽略");
            return;
        };
        let closed = self.ensure_conn().ok().and_then(|conn| {
            let proxy = zbus::blocking::Proxy::new_owned(
                conn.clone(),
                PORTAL_DEST,
                entry.path.clone(),
                PORTAL_REQUEST_IFACE,
            )
            .ok()?;
            let result: Result<(), _> = proxy.call("Close", &());
            result.ok()
        });
        if closed.is_none() {
            // 请求对象可能已随门户收尾消失：不是错误，结果照样按取消交付。
            log::debug!("kanesumi-platform：取消 {id:?} 时 Request.Close 未成功，按已取消交付");
        }
        (entry.sink)(Err(PlatformError::Cancelled));
    }

    fn watch_tray(
        &mut self,
        sink: crate::tray::TraySink,
    ) -> Result<(), PlatformError> {
        // 幂等：重复订阅只算已建立，不重开第二条连接（避免同一进程两份 watcher 列表）。
        if self.tray.is_some() {
            return Ok(());
        }
        let handle = crate::tray::linux::TrayHandle::start(sink)?;
        self.tray = Some(handle);
        Ok(())
    }

    fn activate_tray(
        &mut self,
        request: RequestId,
        id: String,
        activation: crate::tray::TrayActivation,
        x: i32,
        y: i32,
    ) -> Result<(), PlatformError> {
        let handle = self
            .tray
            .as_ref()
            .ok_or_else(|| PlatformError::unavailable("托盘尚未订阅"))?;
        handle.activate(request, id, activation, x, y)
    }

    fn request_tray_menu(
        &mut self,
        request: RequestId,
        id: String,
        x: i32,
        y: i32,
    ) -> Result<(), PlatformError> {
        let handle = self
            .tray
            .as_ref()
            .ok_or_else(|| PlatformError::unavailable("托盘尚未订阅"))?;
        handle.menu(request, id, x, y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::portal::{FileDialogOptions, FileFilter};

    #[test]
    fn filters_encode_portal_signature() {
        let filters = [
            FileFilter::new("图片").with_glob("*.png").with_mime("image/png"),
            FileFilter::new("全部"),
        ];
        let value = filters_value(&filters);
        assert_eq!(value.value_signature().to_string(), "a(sa(us))");
    }

    #[test]
    fn sender_segment_matches_portal_path_rules() {
        assert_eq!(sender_segment(":1.42"), "1_42");
        assert_eq!(sender_segment(":1.2.3"), "1_2_3");
    }

    #[test]
    fn options_carry_token_and_flags() {
        let options = FileDialogOptions::new()
            .with_multiple()
            .with_directory()
            .with_filter(FileFilter::new("全部").with_glob("*"));
        let dict = file_dialog_options(&options, "tok");
        assert!(dict.contains_key("handle_token"));
        assert!(matches!(
            dict.get("multiple").map(|v| &**v),
            Some(zvariant::Value::Bool(true))
        ));
        assert!(matches!(
            dict.get("directory").map(|v| &**v),
            Some(zvariant::Value::Bool(true))
        ));
        assert_eq!(
            dict.get("filters").map(|v| v.value_signature().to_string()),
            Some("a(sa(us))".into())
        );
    }

    /// 只有名字、没有 glob / MIME 的过滤器不发：KDE 后端会以
    /// `InvalidArgument: invalid filter` 拒绝整个打开请求（2026-12-02 真机实测）。
    #[test]
    fn filters_without_rules_are_omitted() {
        let options = FileDialogOptions::new().with_filter(FileFilter::new("全部"));
        let dict = file_dialog_options(&options, "tok");
        assert!(!dict.contains_key("filters"), "空过滤器必须整条不发");
    }

    /// `current_folder` 必须序列化成 `ay` 且以 NUL 结尾（tp-b6b）：门户按 `ay` 解，
    /// 给成 `s` 会被后端当未知键忽略，表现就是「初始目录不起作用」。
    #[test]
    fn current_folder_is_nul_terminated_byte_array() {
        let options = FileDialogOptions::new().with_current_folder("file:///tmp/a%20b");
        let dict = file_dialog_options(&options, "tok");
        let value = dict.get("current_folder").expect("current_folder 应进选项");
        assert_eq!(value.value_signature().to_string(), "ay");
        match &**value {
            zvariant::Value::Array(array) => {
                let bytes: Vec<u8> = array
                    .iter()
                    .map(|v| match v {
                        zvariant::Value::U8(b) => *b,
                        other => panic!("ay 里出现非字节：{other:?}"),
                    })
                    .collect();
                assert_eq!(bytes, b"/tmp/a b\0");
            }
            other => panic!("current_folder 应为字节数组：{other:?}"),
        }
    }

    #[test]
    fn response_maps_cancel_and_failure() {
        assert!(matches!(
            uris_from_response((1, HashMap::new())),
            Err(PlatformError::Cancelled)
        ));
        assert!(matches!(
            uris_from_response((2, HashMap::new())),
            Err(PlatformError::Failed { .. })
        ));
        assert_eq!(
            uris_from_response((0, HashMap::new())).expect("成功"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn xdg_open_keeps_uri_as_single_argument() {
        let uri = "https://example.com/a;rm -rf?x=1&y=2";
        let command = xdg_open_command(uri);
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(args, [std::ffi::OsStr::new(uri)], "URI 必须作为一个参数传入");
    }
}
