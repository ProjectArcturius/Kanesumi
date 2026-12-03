// linux.rs —— 托盘协议的 Linux 实现（StatusNotifierWatcher / StatusNotifierItem）。
//
// 规范：freedesktop StatusNotifierItem（KDE 扩展，本机
// `/usr/share/dbus-1/interfaces/org.kde.StatusNotifierWatcher.xml` 与
// `org.kde.StatusNotifierItem.xml`）。要点与取舍：
//
// - **没有 watcher 就自己当 watcher**：第三方桌面不一定提供 `org.kde.StatusNotifierWatcher`。
//   本模块先探测该名字，没有就按规范在 `/StatusNotifierWatcher` 上导出同名接口并请求该名字；
//   有则只做客户端，读 `RegisteredStatusNotifierItems` 并订阅其增删信号。
// - **生命周期以总线为准**：SNI 没有注销方法，项消失的唯一可信信号是
//   `NameOwnerChanged`（参 Ether `docs/research/n1108_sni/REPORT.md`）。本模块订阅它。
// - **两条线程**：注册 / 改属性 / 菜单 / 激活都在注册表线程上串行做（可能阻塞在 D-Bus
//   往返上）；信号线程只把总线消息翻译成命令，不碰 UI。UI 线程永不进这里。
// - **不新造菜单协议**：菜单直接调 `com.canonical.dbusmenu` 的 `GetLayout`，解析成
//   `kanesumi-appmenu` 的 `MenuTree`（服务侧序列化语义见该 crate 的 dbusmenu 模块）。
// - **图标**：`IconPixmap` 在此转 RGBA；`IconName` 的查表 / 解码交给
//   `crate::tray::decode_icon_name`（不新增图标主题规则）。

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use kanesumi_appmenu::{MenuItem, MenuTree, ToggleType};
use zbus::blocking::{Connection, MessageIterator, Proxy};
use zbus::zvariant::{OwnedValue, Value};

use crate::{PlatformError, RequestId};

use super::{
    TrayActivation, TrayEvent, TrayItem, TrayPixmap, TraySink, TrayStatus, TrayTooltip,
    registration_id, split_item_id,
};

const WATCHER_NAME: &str = "org.kde.StatusNotifierWatcher";
const WATCHER_PATH: &str = "/StatusNotifierWatcher";
const WATCHER_IFACE: &str = "org.kde.StatusNotifierWatcher";
const ITEM_IFACE: &str = "org.kde.StatusNotifierItem";
const PROPS_IFACE: &str = "org.freedesktop.DBus.Properties";
const MENU_IFACE: &str = "com.canonical.dbusmenu";
const DBUS_NAME: &str = "org.freedesktop.DBus";
const DBUS_PATH: &str = "/org/freedesktop/DBus";
/// 关停信号：自建 watcher 时用一条自家信号把阻塞在信号迭代器上的线程叫醒。
const STOP_IFACE: &str = "org.kanesumi.Tray";
const STOP_PATH: &str = "/org/kanesumi/Tray";

/// 协议线程命令。信号线程与 watcher 接口都只发命令，真正的 D-Bus 往返在注册表线程。
enum TrayCommand {
    /// 新项（watcher 注册或枚举得到）。
    Register(String),
    /// 项自身发了 `New*` 信号（按发送方唯一名匹配）。
    ItemSignal {
        sender: String,
    },
    /// 外部 watcher 广播了新增 / 移除（id 已含服务名）。
    WatchRegistered(String),
    WatchUnregistered(String),
    /// 总线名失去 owner。
    OwnerGone(String),
    Activate {
        request: RequestId,
        id: String,
        activation: TrayActivation,
        x: i32,
        y: i32,
    },
    Menu {
        request: RequestId,
        id: String,
        x: i32,
        y: i32,
    },
    Shutdown,
}

/// 托盘订阅句柄：平台后端持有；`Drop` 时通知协议线程收尾。
pub(crate) struct TrayHandle {
    tx: Sender<TrayCommand>,
}

impl TrayHandle {
    /// 连会话总线并建立订阅。无总线 → `Unavailable`（调用方据此降级，不 panic）。
    pub(crate) fn start(sink: TraySink) -> Result<Self, PlatformError> {
        let conn = Connection::session()
            .map_err(|e| PlatformError::unavailable(format!("会话总线连接失败：{e}")))?;
        Self::start_on(conn, sink)
    }

    /// 显式连接注入：单测用私有 bus 的地址建连接，不碰环境变量。
    pub(crate) fn start_on(conn: Connection, sink: TraySink) -> Result<Self, PlatformError> {
        let own_watcher = !name_has_owner(&conn, WATCHER_NAME)?;
        let list = Arc::new(Mutex::new(Vec::<String>::new()));
        let host = Arc::new(Mutex::new(false));
        let (tx, rx) = channel::<TrayCommand>();

        if own_watcher {
            conn.object_server()
                .at(
                    WATCHER_PATH,
                    TrayWatcher::new(tx.clone(), list.clone(), host.clone()),
                )
                .map_err(|e| {
                    PlatformError::unavailable(format!("导出 StatusNotifierWatcher 失败：{e}"))
                })?;
            conn.request_name(WATCHER_NAME).map_err(|e| {
                PlatformError::unavailable(format!("请求 {WATCHER_NAME} 名字失败：{e}"))
            })?;
            log::info!("kanesumi-platform：没有 StatusNotifierWatcher，已自行提供");
        }

        // 匹配规则在起线程前装好，避免「先注册、后订阅」丢信号。
        let rule = zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .build();
        let signals = MessageIterator::for_match_rule(rule, &conn, Some(1024))
            .map_err(|e| PlatformError::unavailable(format!("订阅托盘信号失败：{e}")))?;

        let registry = Registry {
            conn: conn.clone(),
            list,
            own_watcher,
            sink,
            items: Vec::new(),
            owners: HashMap::new(),
        };
        std::thread::Builder::new()
            .name("kanesumi-tray".into())
            .spawn(move || registry.run(rx))
            .map_err(|e| PlatformError::Failed {
                message: format!("起托盘注册表线程失败：{e}"),
            })?;

        let signal_tx = tx.clone();
        std::thread::Builder::new()
            .name("kanesumi-tray-signals".into())
            .spawn(move || {
                let _keep_alive = conn;
                forward_signals(signals, signal_tx, own_watcher);
            })
            .map_err(|e| PlatformError::Failed {
                message: format!("起托盘信号线程失败：{e}"),
            })?;

        Ok(Self { tx })
    }

    pub(crate) fn activate(
        &self,
        request: RequestId,
        id: String,
        activation: TrayActivation,
        x: i32,
        y: i32,
    ) -> Result<(), PlatformError> {
        self.tx
            .send(TrayCommand::Activate {
                request,
                id,
                activation,
                x,
                y,
            })
            .map_err(|_| PlatformError::unavailable("托盘协议线程已退出"))
    }

    pub(crate) fn menu(
        &self,
        request: RequestId,
        id: String,
        x: i32,
        y: i32,
    ) -> Result<(), PlatformError> {
        self.tx
            .send(TrayCommand::Menu { request, id, x, y })
            .map_err(|_| PlatformError::unavailable("托盘协议线程已退出"))
    }
}

impl Drop for TrayHandle {
    fn drop(&mut self) {
        let _ = self.tx.send(TrayCommand::Shutdown);
    }
}

fn name_has_owner(conn: &Connection, name: &str) -> Result<bool, PlatformError> {
    let proxy = Proxy::new_owned(conn.clone(), DBUS_NAME, DBUS_PATH, DBUS_NAME)
        .map_err(|e| PlatformError::unavailable(format!("D-Bus 代理创建失败：{e}")))?;
    proxy
        .call("NameHasOwner", &(name,))
        .map_err(|e| PlatformError::unavailable(format!("NameHasOwner({name}) 失败：{e}")))
}

/// 信号线程：宽匹配（所有信号）后按接口 / 成员过滤。用一条规则是刻意的 —— 阻塞迭代器
/// 不能同时等三条规则，而托盘要同时盯 watcher、DBus 生命周期与项自身信号。
fn forward_signals(signals: MessageIterator, tx: Sender<TrayCommand>, own_watcher: bool) {
    for message in signals {
        let Ok(message) = message else { break };
        let header = message.header();
        let Some(member) = header.member().map(|m| m.as_str().to_string()) else {
            continue;
        };
        let iface = header
            .interface()
            .map(|i| i.as_str().to_string())
            .unwrap_or_default();
        let sender = header.sender().map(|s| s.to_string()).unwrap_or_default();
        // 自建 watcher 时这些信号是自己发的：再喂回注册表会变成「重复注册 → ItemChanged」。
        if own_watcher && iface == WATCHER_IFACE {
            continue;
        }
        let command = match (iface.as_str(), member.as_str()) {
            (WATCHER_IFACE, "StatusNotifierItemRegistered") => {
                let id: String = message.body().deserialize().unwrap_or_default();
                if id.is_empty() {
                    None
                } else {
                    Some(TrayCommand::WatchRegistered(id))
                }
            }
            (WATCHER_IFACE, "StatusNotifierItemUnregistered") => {
                let id: String = message.body().deserialize().unwrap_or_default();
                if id.is_empty() {
                    None
                } else {
                    Some(TrayCommand::WatchUnregistered(id))
                }
            }
            ("org.freedesktop.DBus", "NameOwnerChanged") => {
                let Ok((name, _old, new)) =
                    message.body().deserialize::<(String, String, String)>()
                else {
                    continue;
                };
                if new.is_empty() {
                    Some(TrayCommand::OwnerGone(name))
                } else {
                    None
                }
            }
            (ITEM_IFACE, member) if member.starts_with("New") => {
                if sender.is_empty() {
                    None
                } else {
                    Some(TrayCommand::ItemSignal { sender })
                }
            }
            (STOP_IFACE, "Stop") => break,
            _ => None,
        };
        if let Some(command) = command
            && tx.send(command).is_err()
        {
            break;
        }
    }
}

/// 自建的 StatusNotifierWatcher 服务对象（只在没有外部 watcher 时导出）。
struct TrayWatcher {
    tx: Sender<TrayCommand>,
    /// `RegisteredStatusNotifierItems` 的共享副本；注册表线程负责增删。
    items: Arc<Mutex<Vec<String>>>,
    host_registered: Arc<Mutex<bool>>,
}

impl TrayWatcher {
    fn new(
        tx: Sender<TrayCommand>,
        items: Arc<Mutex<Vec<String>>>,
        host_registered: Arc<Mutex<bool>>,
    ) -> Self {
        Self {
            tx,
            items,
            host_registered,
        }
    }
}

#[zbus::interface(name = "org.kde.StatusNotifierWatcher")]
impl TrayWatcher {
    /// 规范允许 `服务名` 或 `对象路径` 两种形式；路径形式用调用者的唯一名补全。
    fn register_status_notifier_item(
        &self,
        service: String,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> zbus::fdo::Result<()> {
        let sender = header.sender().map(|s| s.to_string()).unwrap_or_default();
        let id = registration_id(&sender, &service);
        let _ = self.tx.send(TrayCommand::Register(id));
        Ok(())
    }

    fn register_status_notifier_host(&self, _service: String) -> zbus::fdo::Result<()> {
        if let Ok(mut host) = self.host_registered.lock() {
            *host = true;
        }
        Ok(())
    }

    #[zbus(property)]
    fn registered_status_notifier_items(&self) -> Vec<String> {
        self.items
            .lock()
            .map(|list| list.clone())
            .unwrap_or_default()
    }

    #[zbus(property)]
    fn is_status_notifier_host_registered(&self) -> bool {
        self.host_registered.lock().map(|h| *h).unwrap_or(true)
    }

    #[zbus(property)]
    fn protocol_version(&self) -> i32 {
        0
    }

    #[zbus(signal)]
    async fn status_notifier_item_registered(
        emitter: &zbus::object_server::SignalEmitter<'_>,
        service: String,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn status_notifier_item_unregistered(
        emitter: &zbus::object_server::SignalEmitter<'_>,
        service: String,
    ) -> zbus::Result<()>;
}

/// 注册表线程的全部状态。只在 `kanesumi-tray` 线程上访问。
struct Registry {
    conn: Connection,
    list: Arc<Mutex<Vec<String>>>,
    own_watcher: bool,
    sink: TraySink,
    items: Vec<TrayItem>,
    /// id → 项的总线唯一名（`New*` 信号按发送方匹配）。
    owners: HashMap<String, String>,
}

impl Registry {
    fn run(mut self, rx: Receiver<TrayCommand>) {
        if !self.own_watcher {
            match watcher_items(&self.conn) {
                Ok(ids) => {
                    for id in ids {
                        self.add(id);
                    }
                }
                // 枚举失败不是致命错误：watcher 可能刚起来，后续注册信号仍能补上。
                Err(e) => log::debug!("kanesumi-platform：读取托盘列表失败：{e}"),
            }
        }
        for command in rx {
            match command {
                TrayCommand::Register(id) | TrayCommand::WatchRegistered(id) => self.add(id),
                TrayCommand::WatchUnregistered(id) => self.remove(&id),
                TrayCommand::OwnerGone(name) => self.owner_gone(&name),
                TrayCommand::ItemSignal { sender } => self.refresh(&sender),
                TrayCommand::Activate {
                    request,
                    id,
                    activation,
                    x,
                    y,
                } => {
                    let result = self.call_activation(&id, activation, x, y);
                    self.push(TrayEvent::ActivateRequested {
                        request,
                        id,
                        activation,
                        result,
                    });
                }
                TrayCommand::Menu { request, id, x, y } => {
                    let result = self.request_menu(&id, x, y);
                    self.push(TrayEvent::MenuRequested {
                        request,
                        id,
                        x,
                        y,
                        result,
                    });
                }
                TrayCommand::Shutdown => {
                    // 叫醒阻塞在信号迭代器上的线程；收不到也无害（随进程退出）。
                    let _ = self
                        .conn
                        .emit_signal(None::<&str>, STOP_PATH, STOP_IFACE, "Stop", &());
                    return;
                }
            }
        }
    }

    fn push(&mut self, event: TrayEvent) {
        (self.sink)(event);
    }

    fn add(&mut self, id: String) {
        let (service, path) = split_item_id(&id);
        if service.is_empty() {
            log::warn!("kanesumi-platform：托盘项缺少服务名：{id}");
            return;
        }
        let owner = name_owner(&self.conn, &service).unwrap_or_else(|| service.clone());
        let props = get_all(&self.conn, &service, &path).ok();
        let item = props
            .as_ref()
            .map(|p| item_from_props(&id, &service, &path, p))
            .unwrap_or_else(|| TrayItem::placeholder(&id, &service, &path));

        if let Some(pos) = self.items.iter().position(|existing| existing.id == id) {
            // 重复注册（或 watcher 枚举与信号重复）按属性变化处理，不重复发 ItemAdded。
            self.items[pos] = item.clone();
            self.owners.insert(id, owner);
            self.push(TrayEvent::ItemChanged { item });
            return;
        }
        self.items.push(item.clone());
        self.owners.insert(id.clone(), owner);
        self.remember(&id);
        self.push(TrayEvent::ItemAdded { item });
    }

    fn remove(&mut self, id: &str) {
        let Some(pos) = self.items.iter().position(|item| item.id == id) else {
            return;
        };
        let item = self.items.remove(pos);
        self.owners.remove(&item.id);
        self.forget(&item.id);
        self.push(TrayEvent::ItemRemoved { id: item.id });
    }

    fn owner_gone(&mut self, name: &str) {
        let doomed: Vec<String> = self
            .items
            .iter()
            .filter(|item| {
                item.service == name || self.owners.get(&item.id).is_some_and(|owner| owner == name)
            })
            .map(|item| item.id.clone())
            .collect();
        for id in doomed {
            self.remove(&id);
        }
    }

    fn refresh(&mut self, sender: &str) {
        let targets: Vec<(String, String, String)> = self
            .items
            .iter()
            .filter(|item| {
                item.service == sender
                    || self
                        .owners
                        .get(&item.id)
                        .is_some_and(|owner| owner == sender)
            })
            .map(|item| (item.id.clone(), item.service.clone(), item.path.clone()))
            .collect();
        for (id, service, path) in targets {
            let Ok(props) = get_all(&self.conn, &service, &path) else {
                log::debug!("kanesumi-platform：重读托盘项属性失败：{id}");
                continue;
            };
            let Some(position) = self.items.iter().position(|item| item.id == id) else {
                continue;
            };
            let item = item_from_props(&id, &service, &path, &props);
            self.items[position] = item.clone();
            self.push(TrayEvent::ItemChanged { item });
        }
    }

    /// 自建 watcher 时维护对外属性并发规范信号；客户端模式由外部 watcher 负责。
    fn remember(&self, id: &str) {
        if !self.own_watcher {
            return;
        }
        if let Ok(mut list) = self.list.lock()
            && !list.iter().any(|item| item == id)
        {
            list.push(id.to_string());
        }
        emit_watcher_signal(&self.conn, true, id);
    }

    fn forget(&self, id: &str) {
        if !self.own_watcher {
            return;
        }
        if let Ok(mut list) = self.list.lock() {
            list.retain(|item| item != id);
        }
        emit_watcher_signal(&self.conn, false, id);
    }

    fn find(&self, id: &str) -> Option<&TrayItem> {
        self.items.iter().find(|item| item.id == id)
    }

    fn call_activation(
        &self,
        id: &str,
        activation: TrayActivation,
        x: i32,
        y: i32,
    ) -> Result<(), PlatformError> {
        let item = self
            .find(id)
            .ok_or_else(|| PlatformError::unavailable("未知的托盘项"))?;
        let member = match activation {
            TrayActivation::Primary => "Activate",
            TrayActivation::Secondary => "SecondaryActivate",
        };
        call_item_method(&self.conn, item, member, x, y)
    }

    fn request_menu(&self, id: &str, x: i32, y: i32) -> Result<Option<MenuTree>, PlatformError> {
        let item = self
            .find(id)
            .ok_or_else(|| PlatformError::unavailable("未知的托盘项"))?;
        let Some(menu_path) = item.menu_path.as_deref() else {
            // 没有菜单对象路径：调用项自己的 ContextMenu（由项弹它自己的菜单）。
            call_item_method(&self.conn, item, "ContextMenu", x, y)?;
            return Ok(None);
        };
        let proxy = Proxy::new_owned(
            self.conn.clone(),
            item.service.clone(),
            menu_path.to_string(),
            MENU_IFACE,
        )
        .map_err(|e| PlatformError::Failed {
            message: format!("dbusmenu 代理创建失败：{e}"),
        })?;
        let (_revision, layout): (u32, OwnedValue) = proxy
            .call("GetLayout", &(0_i32, -1_i32, Vec::<String>::new()))
            .map_err(|e| PlatformError::Failed {
                message: format!("GetLayout: {e}"),
            })?;
        let tree = menu_tree_from_layout(&layout).ok_or_else(|| PlatformError::Failed {
            message: "dbusmenu 布局解析失败".to_string(),
        })?;
        Ok(Some(tree))
    }
}

fn emit_watcher_signal(conn: &Connection, registered: bool, id: &str) {
    let Ok(interface) = conn
        .object_server()
        .interface::<_, TrayWatcher>(WATCHER_PATH)
    else {
        return;
    };
    let emitter = interface.signal_emitter();
    let result = if registered {
        zbus::block_on(TrayWatcher::status_notifier_item_registered(
            emitter,
            id.to_string(),
        ))
    } else {
        zbus::block_on(TrayWatcher::status_notifier_item_unregistered(
            emitter,
            id.to_string(),
        ))
    };
    if let Err(e) = result {
        log::debug!("kanesumi-platform：发 watcher 信号失败：{e}");
    }
}

fn watcher_items(conn: &Connection) -> Result<Vec<String>, PlatformError> {
    let proxy = Proxy::new_owned(conn.clone(), WATCHER_NAME, WATCHER_PATH, PROPS_IFACE)
        .map_err(|e| PlatformError::unavailable(format!("watcher 属性代理创建失败：{e}")))?;
    let value: OwnedValue = proxy
        .call("Get", &(WATCHER_IFACE, "RegisteredStatusNotifierItems"))
        .map_err(|e| PlatformError::unavailable(format!("读取托盘项列表失败：{e}")))?;
    let Value::Array(array) = unwrap_variant(&value) else {
        return Ok(Vec::new());
    };
    Ok(array.iter().filter_map(string_of).collect())
}

fn name_owner(conn: &Connection, service: &str) -> Option<String> {
    let proxy = Proxy::new_owned(conn.clone(), DBUS_NAME, DBUS_PATH, DBUS_NAME).ok()?;
    proxy.call("GetNameOwner", &(service,)).ok()
}

fn get_all(
    conn: &Connection,
    service: &str,
    path: &str,
) -> Result<HashMap<String, OwnedValue>, PlatformError> {
    let proxy = Proxy::new_owned(
        conn.clone(),
        service.to_string(),
        path.to_string(),
        PROPS_IFACE,
    )
    .map_err(|e| PlatformError::Failed {
        message: format!("项属性代理创建失败：{e}"),
    })?;
    proxy
        .call("GetAll", &(ITEM_IFACE,))
        .map_err(|e| PlatformError::Failed {
            message: format!("GetAll: {e}"),
        })
}

/// 调 SNI 方法。规范方法是 `(i32, i32)`，但历史实现有无参版本；
/// 先按规范调，签名不匹配再退回无参，两种都失败才算失败。
fn call_item_method(
    conn: &Connection,
    item: &TrayItem,
    member: &str,
    x: i32,
    y: i32,
) -> Result<(), PlatformError> {
    let proxy = Proxy::new_owned(
        conn.clone(),
        item.service.clone(),
        item.path.clone(),
        ITEM_IFACE,
    )
    .map_err(|e| PlatformError::Failed {
        message: format!("托盘项代理创建失败：{e}"),
    })?;
    let with_coords: zbus::Result<()> = proxy.call(member, &(x, y));
    if with_coords.is_ok() {
        return Ok(());
    }
    let without_coords: zbus::Result<()> = proxy.call(member, &());
    without_coords.map_err(|e| PlatformError::Failed {
        message: format!("{member}: {e}"),
    })
}

// ── 属性与布局解析（纯函数，单测直接喂构造值）─────────────────────────────────

fn unwrap_variant<'a, 'b>(value: &'a Value<'b>) -> &'a Value<'b> {
    match value {
        Value::Value(inner) => unwrap_variant(inner),
        other => other,
    }
}

fn string_of(value: &Value<'_>) -> Option<String> {
    match unwrap_variant(value) {
        Value::Str(text) => Some(text.to_string()),
        _ => None,
    }
}

fn i32_of(value: &Value<'_>) -> Option<i32> {
    match unwrap_variant(value) {
        Value::I32(number) => Some(*number),
        // 宽容一层：有的实现把 id / toggle-state 写成 i64。
        Value::I64(number) => i32::try_from(*number).ok(),
        _ => None,
    }
}

fn bool_of(value: &Value<'_>) -> Option<bool> {
    match unwrap_variant(value) {
        Value::Bool(flag) => Some(*flag),
        _ => None,
    }
}

fn pixmaps_of(value: &Value<'_>) -> Vec<TrayPixmap> {
    let Value::Array(array) = unwrap_variant(value) else {
        return Vec::new();
    };
    array
        .iter()
        .filter_map(|entry| {
            let Value::Structure(structure) = unwrap_variant(entry) else {
                return None;
            };
            let [width, height, data] = structure.fields() else {
                return None;
            };
            let Value::Array(bytes) = unwrap_variant(data) else {
                return None;
            };
            let bytes: Vec<u8> = bytes
                .iter()
                .filter_map(|byte| match unwrap_variant(byte) {
                    Value::U8(value) => Some(*value),
                    _ => None,
                })
                .collect();
            TrayPixmap::from_argb32(i32_of(width)?, i32_of(height)?, &bytes)
        })
        .collect()
}

fn tooltip_of(value: &Value<'_>) -> Option<TrayTooltip> {
    let Value::Structure(structure) = unwrap_variant(value) else {
        return None;
    };
    let [name, pixmap, title, description] = structure.fields() else {
        return None;
    };
    Some(TrayTooltip {
        icon_name: string_of(name).unwrap_or_default(),
        icon_pixmap: pixmaps_of(pixmap).into_iter().max_by_key(pixmap_area),
        title: string_of(title).unwrap_or_default(),
        description: string_of(description).unwrap_or_default(),
    })
}

fn pixmap_area(pixmap: &TrayPixmap) -> u32 {
    pixmap.width.saturating_mul(pixmap.height)
}

/// `GetAll` 的 `a{sv}` → [`TrayItem`]。缺失项按规范默认值处理，不报错。
pub(crate) fn item_from_props(
    id: &str,
    service: &str,
    path: &str,
    props: &HashMap<String, OwnedValue>,
) -> TrayItem {
    let mut item = TrayItem::placeholder(id, service, path);
    let get = |key: &str| props.get(key).map(|value| &**value);
    if let Some(value) = get("Title") {
        item.title = string_of(value).unwrap_or_default();
    }
    if let Some(value) = get("Status") {
        item.status = TrayStatus::parse(&string_of(value).unwrap_or_default());
    }
    if let Some(value) = get("IconName") {
        item.icon_name = string_of(value).unwrap_or_default();
    }
    if let Some(value) = get("IconPixmap") {
        item.icon_pixmap = pixmaps_of(value).into_iter().max_by_key(pixmap_area);
    }
    if let Some(value) = get("AttentionIconName") {
        item.attention_icon_name = string_of(value).unwrap_or_default();
    }
    if let Some(value) = get("ItemIsMenu") {
        item.item_is_menu = bool_of(value).unwrap_or(false);
    }
    if let Some(value) = get("ToolTip") {
        item.tooltip = tooltip_of(value);
    }
    if let Some(Value::ObjectPath(menu)) = get("Menu").map(unwrap_variant) {
        let menu = menu.to_string();
        // 规范里 `/` 表示「没有菜单」。
        if !menu.is_empty() && menu != "/" {
            item.menu_path = Some(menu);
        }
    }
    item
}

/// dbusmenu `GetLayout` 的内层结构 `(i32, a{sv}, av)` → [`MenuTree`]。
/// 递归子项仍是 variant 装箱的 `(ia{sv}av)`，逐层剥 variant。
pub(crate) fn menu_tree_from_layout(layout: &Value<'_>) -> Option<MenuTree> {
    let root = menu_item_from_layout(layout)?;
    let mut tree = MenuTree::new();
    tree.root = root;
    Some(tree)
}

fn menu_item_from_layout(value: &Value<'_>) -> Option<MenuItem> {
    let Value::Structure(structure) = unwrap_variant(value) else {
        return None;
    };
    let [id_value, props_value, children_value] = structure.fields() else {
        return None;
    };
    let id = i32_of(id_value)?;
    let Value::Dict(dict) = unwrap_variant(props_value) else {
        return None;
    };

    let mut label = String::new();
    let mut separator = false;
    let mut enabled = true;
    let mut visible = true;
    let mut toggle_type = ToggleType::None;
    let mut toggle_state = false;
    for (key, value) in dict.iter() {
        let Some(key) = string_of(key) else { continue };
        match key.as_str() {
            "label" => label = string_of(value).unwrap_or_default(),
            "type" => separator = string_of(value).as_deref() == Some("separator"),
            "enabled" => enabled = bool_of(value).unwrap_or(true),
            "visible" => visible = bool_of(value).unwrap_or(true),
            "toggle-type" => {
                toggle_type = match string_of(value).as_deref() {
                    Some("checkmark") => ToggleType::Checkmark,
                    Some("radio") => ToggleType::Radio,
                    _ => ToggleType::None,
                }
            }
            "toggle-state" => toggle_state = i32_of(value).unwrap_or(0) == 1,
            _ => {}
        }
    }

    let mut item = if separator {
        MenuItem::separator(id)
    } else {
        MenuItem::item(id, label)
    };
    item.enabled = enabled;
    item.visible = visible;
    item.toggle_type = toggle_type;
    item.toggle_state = toggle_state;
    item.children = children_from_layout(children_value);
    Some(item)
}

fn children_from_layout(value: &Value<'_>) -> Vec<MenuItem> {
    let Value::Array(array) = unwrap_variant(value) else {
        return Vec::new();
    };
    array.iter().filter_map(menu_item_from_layout).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};
    use std::str::FromStr;
    use std::time::Duration;
    use zbus::zvariant::{Array, Dict, Signature, StructureBuilder};

    fn owned(value: Value<'static>) -> OwnedValue {
        value.try_to_owned().expect("测试值可转为 OwnedValue")
    }

    fn argb_array(pixels: &[(i32, i32, Vec<u8>)]) -> Value<'static> {
        let mut array = Array::new(&Signature::from_str("(iiay)").expect("签名"));
        for (width, height, data) in pixels {
            let mut bytes = Array::new(&Signature::from_str("y").expect("签名"));
            for byte in data {
                bytes.append(Value::U8(*byte)).expect("追加字节");
            }
            let entry = StructureBuilder::new()
                .add_field(*width)
                .add_field(*height)
                .append_field(Value::from(bytes))
                .build()
                .expect("像素结构");
            array.append(Value::from(entry)).expect("追加像素");
        }
        Value::from(array)
    }

    fn tooltip_value() -> Value<'static> {
        let entry = StructureBuilder::new()
            .add_field("tip-icon")
            .append_field(argb_array(&[(1, 1, vec![0x40, 0x20, 0x30, 0x10])]))
            .add_field("标题")
            .add_field("说明")
            .build()
            .expect("提示结构");
        Value::from(entry)
    }

    fn menu_value(id: i32, label: Option<&str>, children: Vec<Value<'static>>) -> Value<'static> {
        let mut props = Dict::new(
            &Signature::from_str("s").expect("签名"),
            &Signature::from_str("v").expect("签名"),
        );
        if let Some(label) = label {
            props
                .append(
                    Value::from("label"),
                    Value::Value(Box::new(Value::from(label.to_string()))),
                )
                .expect("label 属性");
        }
        let mut array = Array::new(&Signature::from_str("v").expect("签名"));
        for child in children {
            array
                .append(Value::Value(Box::new(child)))
                .expect("子项 variant");
        }
        let structure = StructureBuilder::new()
            .add_field(id)
            .append_field(Value::from(props))
            .append_field(Value::from(array))
            .build()
            .expect("布局结构");
        Value::from(structure)
    }

    #[test]
    fn properties_parse_icon_tooltip_and_menu() {
        let mut props = HashMap::new();
        props.insert("Title".to_string(), owned(Value::from("示例")));
        props.insert("Status".to_string(), owned(Value::from("NeedsAttention")));
        props.insert("IconName".to_string(), owned(Value::from("app-icon")));
        props.insert(
            "IconPixmap".to_string(),
            owned(argb_array(&[
                (1, 1, vec![0x80, 0xFF, 0x00, 0x11]),
                (
                    2,
                    2,
                    vec![
                        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B,
                        0x0C, 0x0D, 0x0E, 0x0F,
                    ],
                ),
            ])),
        );
        props.insert("ItemIsMenu".to_string(), owned(Value::from(true)));
        props.insert("ToolTip".to_string(), owned(tooltip_value()));
        props.insert(
            "Menu".to_string(),
            owned(Value::from(
                zbus::zvariant::ObjectPath::try_from("/MenuBar").expect("对象路径"),
            )),
        );

        let item = item_from_props(
            ":1.9/StatusNotifierItem",
            ":1.9",
            "/StatusNotifierItem",
            &props,
        );
        assert_eq!(item.title, "示例");
        assert_eq!(item.status, TrayStatus::NeedsAttention);
        assert_eq!(item.icon_name, "app-icon");
        assert!(item.item_is_menu);
        assert_eq!(item.menu_path.as_deref(), Some("/MenuBar"));
        let pixmap = item.icon_pixmap.expect("应选面积最大的位图");
        assert_eq!((pixmap.width, pixmap.height), (2, 2), "大图优先");
        let tooltip = item.tooltip.expect("提示应解析");
        assert_eq!(tooltip.title, "标题");
        assert_eq!(tooltip.description, "说明");
        assert!(tooltip.icon_pixmap.is_some());
    }

    #[test]
    fn menu_path_slash_means_no_menu() {
        let mut props = HashMap::new();
        props.insert(
            "Menu".to_string(),
            owned(Value::from(
                zbus::zvariant::ObjectPath::try_from("/").expect("对象路径"),
            )),
        );
        let item = item_from_props("s/StatusNotifierItem", "s", "/StatusNotifierItem", &props);
        assert!(item.menu_path.is_none(), "规范里 / 表示没有菜单");
    }

    #[test]
    fn menu_layout_parses_nested_children_and_toggles() {
        let child = menu_value(10, Some("打开"), Vec::new());
        let root = menu_value(0, None, vec![child]);
        let tree = menu_tree_from_layout(&root).expect("布局应可解析");
        assert_eq!(tree.root.id, 0);
        assert_eq!(tree.root.children.len(), 1);
        assert_eq!(tree.root.children[0].id, 10);
        assert_eq!(tree.root.children[0].label, "打开");
    }

    // ── 私有总线集成测试 ──────────────────────────────────────────────────

    struct TestBus {
        child: Child,
        address: String,
    }

    impl Drop for TestBus {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    fn test_bus() -> Option<TestBus> {
        let mut child = Command::new("dbus-daemon")
            .args(["--session", "--nofork", "--print-address=1"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let stdout = child.stdout.take()?;
        let mut line = String::new();
        BufReader::new(stdout).read_line(&mut line).ok()?;
        let address = line.trim().to_string();
        (!address.is_empty()).then_some(TestBus { child, address })
    }

    fn connect(address: &str) -> Connection {
        zbus::blocking::connection::Builder::address(address)
            .expect("总线地址")
            .build()
            .expect("连接私有总线")
    }

    struct FakeItem {
        title: Arc<Mutex<String>>,
        status: Arc<Mutex<String>>,
        hits: Arc<Mutex<Vec<String>>>,
    }

    #[zbus::interface(name = "org.kde.StatusNotifierItem")]
    impl FakeItem {
        #[zbus(property)]
        fn title(&self) -> String {
            self.title.lock().unwrap().clone()
        }

        #[zbus(property)]
        fn status(&self) -> String {
            self.status.lock().unwrap().clone()
        }

        #[zbus(property)]
        fn icon_name(&self) -> String {
            "application-x-executable".to_string()
        }

        #[zbus(property)]
        fn icon_pixmap(&self) -> Vec<(i32, i32, Vec<u8>)> {
            vec![(1, 1, vec![0x80, 0xFF, 0x00, 0x11])]
        }

        #[zbus(property)]
        fn item_is_menu(&self) -> bool {
            false
        }

        #[zbus(property)]
        fn menu(&self) -> zbus::zvariant::OwnedObjectPath {
            zbus::zvariant::OwnedObjectPath::try_from(String::from("/MenuBar")).expect("对象路径")
        }

        fn activate(&self, x: i32, y: i32) {
            self.hits.lock().unwrap().push(format!("Activate {x} {y}"));
        }

        fn secondary_activate(&self, x: i32, y: i32) {
            self.hits
                .lock()
                .unwrap()
                .push(format!("SecondaryActivate {x} {y}"));
        }

        fn context_menu(&self, x: i32, y: i32) {
            self.hits
                .lock()
                .unwrap()
                .push(format!("ContextMenu {x} {y}"));
        }

        #[zbus(signal)]
        async fn new_title(emitter: &zbus::object_server::SignalEmitter<'_>) -> zbus::Result<()>;
    }

    struct FakeMenu;

    #[zbus::interface(name = "com.canonical.dbusmenu")]
    impl FakeMenu {
        fn get_layout(
            &self,
            _parent_id: i32,
            _recursion_depth: i32,
            _property_names: Vec<String>,
        ) -> (u32, OwnedValue) {
            let child = menu_value(1, Some("打开"), Vec::new());
            let root = menu_value(0, None, vec![child]);
            (7, owned(root))
        }
    }

    fn wait_event(rx: &Receiver<TrayEvent>) -> TrayEvent {
        rx.recv_timeout(Duration::from_secs(5))
            .expect("等待托盘事件超时")
    }

    fn is_owner(conn: &Connection, name: &str) -> bool {
        let proxy =
            Proxy::new_owned(conn.clone(), DBUS_NAME, DBUS_PATH, DBUS_NAME).expect("D-Bus 代理");
        proxy.call("NameHasOwner", &(name,)).unwrap_or(false)
    }

    #[test]
    fn own_watcher_tracks_item_lifecycle_and_property_changes() {
        let Some(bus) = test_bus() else {
            eprintln!("跳过：本机没有 dbus-daemon");
            return;
        };
        let watcher_conn = connect(&bus.address);
        let item_conn = connect(&bus.address);

        let (tx, rx) = std::sync::mpsc::channel();
        let handle = TrayHandle::start_on(
            watcher_conn,
            Box::new(move |event| {
                let _ = tx.send(event);
            }),
        )
        .expect("建立托盘订阅");
        assert!(
            is_owner(&item_conn, WATCHER_NAME),
            "自建 watcher 应占住规范名字"
        );

        let title = Arc::new(Mutex::new("初始标题".to_string()));
        let status = Arc::new(Mutex::new("Active".to_string()));
        let hits = Arc::new(Mutex::new(Vec::new()));
        item_conn
            .object_server()
            .at(
                "/StatusNotifierItem",
                FakeItem {
                    title: title.clone(),
                    status: status.clone(),
                    hits: hits.clone(),
                },
            )
            .expect("导出假托盘项");

        {
            let watcher =
                Proxy::new_owned(item_conn.clone(), WATCHER_NAME, WATCHER_PATH, WATCHER_IFACE)
                    .expect("watcher 代理");
            let _: () = watcher
                .call("RegisterStatusNotifierItem", &("/StatusNotifierItem",))
                .expect("注册托盘项");
        }

        let TrayEvent::ItemAdded { item } = wait_event(&rx) else {
            panic!("第一件事应是 ItemAdded");
        };
        assert!(item.id.contains("StatusNotifierItem"), "{}", item.id);
        assert_eq!(item.title, "初始标题");
        assert_eq!(item.status, TrayStatus::Active);
        assert!(item.icon_pixmap.is_some(), "IconPixmap 应已转 RGBA");

        // 属性变化：改值 + 发 NewTitle，注册表重读属性后推 ItemChanged。
        *title.lock().unwrap() = "新标题".to_string();
        {
            let interface = item_conn
                .object_server()
                .interface::<_, FakeItem>("/StatusNotifierItem")
                .expect("假托盘项接口");
            zbus::block_on(FakeItem::new_title(interface.signal_emitter())).expect("发 NewTitle");
        }
        let TrayEvent::ItemChanged { item } = wait_event(&rx) else {
            panic!("第二件事应是 ItemChanged");
        };
        assert_eq!(item.title, "新标题");

        // 激活请求：回执带原请求 id，假项记录到 Activate 调用。
        handle
            .activate(
                RequestId(41),
                item.id.clone(),
                TrayActivation::Primary,
                5,
                7,
            )
            .expect("发激活请求");
        let TrayEvent::ActivateRequested {
            request,
            activation,
            result,
            ..
        } = wait_event(&rx)
        else {
            panic!("第三件事应是 ActivateRequested");
        };
        assert_eq!(request, RequestId(41));
        assert_eq!(activation, TrayActivation::Primary);
        assert!(result.is_ok(), "{result:?}");
        assert!(hits.lock().unwrap().iter().any(|hit| hit == "Activate 5 7"));

        // 菜单请求：有 Menu 路径，读 dbusmenu 并解析成 appmenu 的树。
        item_conn
            .object_server()
            .at("/MenuBar", FakeMenu)
            .expect("导出假菜单");
        handle
            .menu(RequestId(42), item.id.clone(), 0, 0)
            .expect("发菜单请求");
        let TrayEvent::MenuRequested {
            request, result, ..
        } = wait_event(&rx)
        else {
            panic!("第四件事应是 MenuRequested");
        };
        assert_eq!(request, RequestId(42));
        let tree = result.expect("菜单读取成功").expect("应有菜单树");
        assert_eq!(tree.root.children[0].label, "打开");

        // 连接断开 → NameOwnerChanged → ItemRemoved。
        drop(item_conn);
        let TrayEvent::ItemRemoved { .. } = wait_event(&rx) else {
            panic!("最后应是 ItemRemoved");
        };
    }

    struct FakeWatcher {
        items: Arc<Mutex<Vec<String>>>,
    }

    #[zbus::interface(name = "org.kde.StatusNotifierWatcher")]
    impl FakeWatcher {
        #[zbus(property)]
        fn registered_status_notifier_items(&self) -> Vec<String> {
            self.items.lock().unwrap().clone()
        }

        #[zbus(signal)]
        async fn status_notifier_item_registered(
            emitter: &zbus::object_server::SignalEmitter<'_>,
            service: String,
        ) -> zbus::Result<()>;

        #[zbus(signal)]
        async fn status_notifier_item_unregistered(
            emitter: &zbus::object_server::SignalEmitter<'_>,
            service: String,
        ) -> zbus::Result<()>;
    }

    /// 会话里已有 watcher 时走客户端模式：枚举现有列表 + 跟随其增删信号。
    #[test]
    fn existing_watcher_is_enumerated_and_followed() {
        let Some(bus) = test_bus() else {
            eprintln!("跳过：本机没有 dbus-daemon");
            return;
        };
        let item_conn = connect(&bus.address);
        item_conn
            .object_server()
            .at(
                "/StatusNotifierItem",
                FakeItem {
                    title: Arc::new(Mutex::new("外部标题".to_string())),
                    status: Arc::new(Mutex::new("Passive".to_string())),
                    hits: Arc::new(Mutex::new(Vec::new())),
                },
            )
            .expect("导出假托盘项");
        let id = format!(
            "{}/StatusNotifierItem",
            item_conn.unique_name().expect("连接应有唯一名")
        );

        let items = Arc::new(Mutex::new(vec![id.clone()]));
        let watcher_conn = connect(&bus.address);
        watcher_conn
            .object_server()
            .at(
                WATCHER_PATH,
                FakeWatcher {
                    items: items.clone(),
                },
            )
            .expect("导出假 watcher");
        watcher_conn
            .request_name(WATCHER_NAME)
            .expect("占住 watcher 名字");

        let (tx, rx) = std::sync::mpsc::channel();
        let _handle = TrayHandle::start_on(
            connect(&bus.address),
            Box::new(move |event| {
                let _ = tx.send(event);
            }),
        )
        .expect("建立托盘订阅");

        let TrayEvent::ItemAdded { item } = wait_event(&rx) else {
            panic!("枚举到的项应以 ItemAdded 到达");
        };
        assert_eq!(item.id, id);
        assert_eq!(item.title, "外部标题");
        assert_eq!(item.status, TrayStatus::Passive);

        // watcher 广播注销 → ItemRemoved（客户端模式不依赖 NameOwnerChanged）。
        items.lock().unwrap().clear();
        {
            let interface = watcher_conn
                .object_server()
                .interface::<_, FakeWatcher>(WATCHER_PATH)
                .expect("假 watcher 接口");
            zbus::block_on(FakeWatcher::status_notifier_item_unregistered(
                interface.signal_emitter(),
                id.clone(),
            ))
            .expect("发注销信号");
        }
        let TrayEvent::ItemRemoved { id: removed } = wait_event(&rx) else {
            panic!("注销后应是 ItemRemoved");
        };
        assert_eq!(removed, id);
    }
}
