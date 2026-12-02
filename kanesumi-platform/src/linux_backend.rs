// linux_backend.rs —— 生产后端：懒连接的 zbus 5 阻塞会话总线。
//
// 首次需要总线的服务才连；连不上把首个原因记档，此后所有 D-Bus 服务立刻回
// `Unavailable { reason }`（架构 §5：首次退化写一行诊断，之后同类不刷屏）。
// zbus 阻塞调用缺省 25 s 超时（架构 §5 口径）；带交互的 portal 请求的超时与取消
// 语义在各自任务书里定。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::PlatformError;
use crate::notify::OwnNotifications;

/// Linux 生产后端。只在平台服务线程上运行（单线程，无内部锁）。
pub(super) struct LinuxBackend {
    conn: Option<zbus::blocking::Connection>,
    conn_failed: Option<String>,
    /// `GetCapabilities` 缓存（tp-b7）：服务端能力在一次会话里不变。
    notification_caps: Option<Vec<String>>,
    /// 本进程发出的通知 id；监听线程只转发这里的 id。
    own_notifications: Arc<Mutex<OwnNotifications>>,
}

impl LinuxBackend {
    pub(super) fn new() -> Self {
        Self {
            conn: None,
            conn_failed: None,
            notification_caps: None,
            own_notifications: Arc::new(Mutex::new(OwnNotifications::default())),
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
}
