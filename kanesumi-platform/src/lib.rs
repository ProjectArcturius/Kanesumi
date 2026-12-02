//! kanesumi-platform —— 平台服务层（与窗口无关、与 freedesktop / portal 约定有关的服务）。
//!
//! 分层与线程模型照 `docs/third_party/ARCHITECTURE.md` §1/§4/§5：
//!
//! - **UI 线程单线程**：[`Platform`] 只在 UI 线程用（不是 `Send`）；公共 API 不暴露 async 运行时。
//! - **请求-事件形态**：发请求得 [`RequestId`]，结果以 [`PlatformEvent`] 回来（经 `poll_events`
//!   每轮取走，到达顺序交付）。订阅型数据（主题、减少动效等）后续任务书走同一条队列。
//! - **后台线程**：服务线程持有懒连接的 zbus 5 阻塞会话总线连接（仅 Linux）；每次出结果调一次
//!   外壳传入的 waker 唤醒主循环。
//! - **失败语义**：每个服务都有明确的「不可用」（[`PlatformError::Unavailable`]），不 panic、
//!   不阻塞 UI 线程、不静默返回空成功；首次退化写一行诊断，同类不刷屏。
//!
//! harness 不依赖本 crate 的内部线程细节：外壳建 [`Platform`]（waker 传 `wake::request`）、
//! 经 `TreeHost::set_platform` 安装，`TreeHost` 每轮 `poll_events` 交给
//! `TreeApp::on_platform_event`；App 存下句柄自行发请求。
//!
//! 测试经 [`Platform::with_backend_factory`]（crate 内）注入假后端；生产用 [`default_backend`]。

pub mod app;

use std::collections::VecDeque;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// 请求句柄：发请求时返回，结果事件带同值。跨克隆唯一（原子计数）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RequestId(pub u64);

/// 平台服务事件：请求结果与订阅推送同一条队列、按到达顺序。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum PlatformEvent {
    /// 示例服务的回执（`Platform::ping`）。只为测请求-事件通路，不承诺保留。
    #[doc(hidden)]
    Pong {
        id: RequestId,
        payload: String,
    },
    /// 应用设置存档在本进程内被修改（`SettingsStore::set_*` / `remove`）。
    /// 仅进程内尽力通知，不含值——应用经 `SettingsStore::get_*` 取值。
    SettingStored {
        key: String,
    },
    /// 请求失败。失败语义见架构 §5：`Unavailable` 是正常退化路径，应用据此降级。
    RequestFailed {
        id: RequestId,
        error: PlatformError,
    },
    /// 订阅已建立（`Platform::watch_appearance` 的回执）；此后变化经
    /// [`PlatformEvent::AppearanceChanged`] 到来。
    WatchStarted {
        id: RequestId,
    },
    /// 外观设置**全量**读值（`Platform::read_appearance` 的回执，tp-a4）。
    AppearanceChanged {
        values: crate::settings::AppearanceValues,
    },
    /// 文件选择 / 保存的结果（tp-b6）：`uris` 是选中项；用户取消 → `Err(Cancelled)`。
    FileChosen { id: RequestId, result: Result<Vec<String>, PlatformError> },
    /// 打开 URI 的结果（tp-b6）。
    UriOpened { id: RequestId, result: Result<(), PlatformError> },
    /// 通知已交给服务端（tp-b7）；`server_id` 用于后续替换 / 关闭。
    NotificationShown { id: RequestId, server_id: u32 },
    /// 通知服务端能力（tp-b7）：`body-markup` / `actions` / `body` 等。
    NotificationCapabilities { id: RequestId, capabilities: Vec<String> },
    /// 通知动作被点击（tp-b7，订阅推送）：只转发本进程发出的通知。
    NotificationAction { server_id: u32, action_key: String },
    /// 通知关闭（tp-b7，订阅推送）：只转发本进程发出的通知。
    NotificationClosed { server_id: u32, reason: crate::notify::CloseReason },
    /// 通知订阅已建立（tp-b7）。
    NotificationWatchStarted { id: RequestId },
    /// 无返回值的请求成功（如关闭通知，tp-b7）。
    RequestSucceeded { id: RequestId },
    /// 门户通知「外观变了，请重读」（订阅推送，tp-a4）。
    ///
    /// 为什么不直接带新值：门户一次只报一个键，而「这项变成无偏好」在
    /// [`crate::settings::AppearanceValues`] 里与「这项没提到」同形（都是 `None`），
    /// 带增量会让消费方无法区分「清空」与「未变」。消费方收此事件后发一次
    /// [`Platform::read_appearance`]，拿全量读值覆盖即可。
    AppearanceInvalidated,
}

/// 平台服务失败语义（架构 §5）。可扩展枚举，从第一天 `#[non_exhaustive]`。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum PlatformError {
    /// 服务不可用（无 D-Bus 总线 / 平台不支持 / 协议缺失）。应用据此降级，不算错误弹窗。
    Unavailable { reason: String },
    /// 用户或应用取消了带交互的请求（如文件选择）。
    Cancelled,
    /// 服务在跑但这次调用失败。
    Failed { message: String },
}

impl PlatformError {
    pub(crate) fn unavailable(reason: impl Into<String>) -> Self {
        PlatformError::Unavailable { reason: reason.into() }
    }
}

impl std::fmt::Display for PlatformError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlatformError::Unavailable { reason } => write!(f, "不可用：{reason}"),
            PlatformError::Cancelled => write!(f, "已取消"),
            PlatformError::Failed { message } => write!(f, "失败：{message}"),
        }
    }
}

/// 服务线程里跑的实现。后续任务书每加一个服务，这里加一个方法（真后端 zbus 实现 +
/// 假后端覆盖）；方法签名一律「入参 → `Result<载荷, PlatformError>`」。
pub(crate) trait Backend: Send {
    /// 示例服务，不承诺保留：回声。
    fn ping(&mut self, payload: String) -> Result<String, PlatformError>;

    /// 读门户外观设置（tp-a4）。读不到（旧门户 / 无总线）→ `Unavailable`，调用方落下一级。
    /// 单项缺失是正常情况：回值里那一项为 `None`，不是失败。
    fn read_appearance(&mut self) -> Result<crate::settings::AppearanceValues, PlatformError> {
        Err(PlatformError::unavailable("appearance settings not supported on this platform"))
    }

    /// 订阅外观变化（tp-a4）：后端在每次门户 `SettingChanged` 后调一次 `sink`。
    /// 返回 `Ok` 表示订阅已建立（此后可能长期无事件）；失败语义同 `read_appearance`。
    fn watch_appearance(&mut self, sink: AppearanceSink) -> Result<(), PlatformError> {
        let _ = sink;
        Err(PlatformError::unavailable("appearance settings not supported on this platform"))
    }

    /// 发一条系统通知（tp-b7），返回服务端分配的 server_id。
    fn notify(&mut self, notification: crate::notify::Notification) -> Result<u32, PlatformError> {
        let _ = notification;
        Err(PlatformError::unavailable("notifications not supported on this platform"))
    }

    /// 关闭本进程发出的一条通知。
    fn close_notification(&mut self, server_id: u32) -> Result<(), PlatformError> {
        let _ = server_id;
        Err(PlatformError::unavailable("notifications not supported on this platform"))
    }

    /// 读服务端能力（规范 `GetCapabilities`）。
    fn notification_capabilities(&mut self) -> Result<Vec<String>, PlatformError> {
        Err(PlatformError::unavailable("notifications not supported on this platform"))
    }

    /// 订阅动作 / 关闭信号（tp-b7）。后端在自有线程里持有 sink。
    fn watch_notifications(&mut self, sink: NotificationSink) -> Result<(), PlatformError> {
        let _ = sink;
        Err(PlatformError::unavailable("notifications not supported on this platform"))
    }

    /// 文件选择（tp-b6）。返回选中的 URI 列表；用户取消回 `Cancelled`。
    fn open_file(&mut self, options: crate::portal::FileDialogOptions) -> Result<Vec<String>, PlatformError> {
        let _ = options;
        Err(PlatformError::unavailable("file chooser not supported on this platform"))
    }

    /// 保存对话框（tp-b6），语义同 `open_file`。
    fn save_file(&mut self, options: crate::portal::FileDialogOptions) -> Result<Vec<String>, PlatformError> {
        let _ = options;
        Err(PlatformError::unavailable("file chooser not supported on this platform"))
    }

    /// 用默认程序打开 URI（tp-b6）；无 portal 时后端退 `xdg-open`。
    fn open_uri(&mut self, uri: String, options: crate::portal::OpenUriOptions) -> Result<(), PlatformError> {
        let _ = (uri, options);
        Err(PlatformError::unavailable("open uri not supported on this platform"))
    }
}

/// 外观变化回调：服务线程（或后端自己的监听线程）拿到新值后调用。
///
/// `FnMut + Send`：后端可能在自有线程里持有它（Linux 后端的门户信号监听线程即如此）。
pub(crate) type AppearanceSink = Box<dyn FnMut(crate::settings::AppearanceValues) + Send>;

/// 通知信号（后端线程 → 事件队列）。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum NotificationSignal {
    Action { server_id: u32, action_key: String },
    Closed { server_id: u32, reason: crate::notify::CloseReason },
}

/// 通知信号回调：后端监听线程收到 `ActionInvoked` / `NotificationClosed` 后调用。
pub(crate) type NotificationSink = Box<dyn FnMut(NotificationSignal) + Send>;


/// 非 Linux 平台的兜底后端：一切 D-Bus 服务立刻不可用（编得过、行为确定）。
struct UnsupportedBackend;

impl Backend for UnsupportedBackend {
    fn ping(&mut self, _payload: String) -> Result<String, PlatformError> {
        Err(PlatformError::unavailable(UNSUPPORTED_REASON))
    }
}

const UNSUPPORTED_REASON: &str = "unsupported platform";

#[cfg(target_os = "linux")]
mod linux_backend;

pub mod icons;
pub mod notify;
pub mod portal;
pub mod settings;
pub mod settings_store;
pub mod toml_lite;

/// 生产后端工厂：Linux 用 zbus 懒连接后端，其余平台用 [`UnsupportedBackend`]。
fn default_backend() -> Box<dyn Backend> {
    #[cfg(target_os = "linux")]
    {
        Box::new(linux_backend::LinuxBackend::new())
    }
    #[cfg(not(target_os = "linux"))]
    {
        Box::new(UnsupportedBackend)
    }
}

/// 服务线程收到的消息。`Shutdown` 只由最后一个句柄的 `Drop` 发。
enum Msg {
    Request { id: RequestId, kind: RequestKind },
    Shutdown,
}

enum RequestKind {
    Ping(String),
    /// 读一次外观设置（tp-a4）。
    ReadAppearance,
    /// 订阅外观变化（tp-a4）。
    WatchAppearance,
    /// 发系统通知（tp-b7）。
    Notify(crate::notify::Notification),
    /// 关闭一条通知（tp-b7）。
    CloseNotification(u32),
    /// 读通知服务端能力（tp-b7）。
    NotificationCapabilities,
    /// 订阅通知动作 / 关闭信号（tp-b7）。
    WatchNotifications,
    /// 文件选择 / 保存（tp-b6）。
    OpenFile(crate::portal::FileDialogOptions),
    SaveFile(crate::portal::FileDialogOptions),
    /// 打开 URI（tp-b6）。
    OpenUri(String, crate::portal::OpenUriOptions),
}

/// UI 线程与服务线程共享的出事件队列。
struct Shared {
    queue: Mutex<VecDeque<PlatformEvent>>,
    next_id: AtomicU64,
}

/// 平台服务句柄：UI 线程持有。发请求（各服务方法）、每轮 `poll_events` 取事件。
///
/// 不是 `Send`（只在 UI 线程用）；可 `Clone`——所有克隆共享同一条队列与同一服务线程，
/// 服务线程在**最后一个**克隆的 `Drop` 里被有界关闭（克隆只在 UI 线程产生，无并发竞争）。
#[derive(Clone)]
pub struct Platform {
    shared: Arc<Shared>,
    tx: Sender<Msg>,
    done: Arc<Mutex<Receiver<()>>>,
    _not_send: PhantomData<*const ()>,
}

impl Platform {
    /// 建句柄并起服务线程。`waker` 由外壳传入（harness 侧 = `wake::request`），
    /// 服务线程每出一个结果调一次。
    pub fn new(waker: Arc<dyn Fn() + Send + Sync>) -> Self {
        Self::with_backend_factory(waker, Box::new(default_backend))
    }

    /// 测试注入口：用给定工厂造后端（在服务线程内调用一次）。
    pub(crate) fn with_backend_factory(
        waker: Arc<dyn Fn() + Send + Sync>,
        factory: Box<dyn FnOnce() -> Box<dyn Backend> + Send>,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let shared = Arc::new(Shared { queue: Mutex::new(VecDeque::new()), next_id: AtomicU64::new(1) });
        let shared_thread = shared.clone();
        std::thread::Builder::new()
            .name("kanesumi-platform".into())
            .spawn(move || {
                let mut backend = factory();
                // 请求串行处理 → 结果天然按到达顺序出队（架构 §4）。
                while let Ok(msg) = rx.recv() {
                    let msg = match msg {
                        Msg::Shutdown => break,
                        Msg::Request { id, kind } => (id, kind),
                    };
                    let (id, kind) = msg;
                    let event = match kind {
                        RequestKind::Ping(payload) => match backend.ping(payload) {
                            Ok(reply) => PlatformEvent::Pong { id, payload: reply },
                            Err(error) => PlatformEvent::RequestFailed { id, error },
                        },
                        RequestKind::ReadAppearance => match backend.read_appearance() {
                            // 读到的值直接进队列（AppearanceChanged 语义是「变了」，这里用
                            // SettingStored 之外的专用变体会更贴切，但事件类型由订阅与读共用
                            // 一条队列：首次读也当作一次「外观值到达」处理，消费方合并即可。
                            Ok(values) => PlatformEvent::AppearanceChanged { values },
                            Err(error) => PlatformEvent::RequestFailed { id, error },
                        },
                        RequestKind::WatchAppearance => {
                            let shared = shared_thread.clone();
                            let waker = waker.clone();
                            let sink: AppearanceSink = Box::new(move |values| {
                                // 门户只报变化项；带值会让「清空」与「未变」同形，故只报「变了」。
                                let _ = values;
                                if let Ok(mut q) = shared.queue.lock() {
                                    q.push_back(PlatformEvent::AppearanceInvalidated);
                                }
                                waker();
                            });
                            match backend.watch_appearance(sink) {
                                Ok(()) => PlatformEvent::WatchStarted { id },
                                Err(error) => PlatformEvent::RequestFailed { id, error },
                            }
                        }
                        RequestKind::Notify(notification) => match backend.notify(notification) {
                            Ok(server_id) => PlatformEvent::NotificationShown { id, server_id },
                            Err(error) => PlatformEvent::RequestFailed { id, error },
                        },
                        RequestKind::CloseNotification(server_id) => {
                            match backend.close_notification(server_id) {
                                Ok(()) => PlatformEvent::RequestSucceeded { id },
                                Err(error) => PlatformEvent::RequestFailed { id, error },
                            }
                        }
                        RequestKind::NotificationCapabilities => {
                            match backend.notification_capabilities() {
                                Ok(capabilities) => {
                                    PlatformEvent::NotificationCapabilities { id, capabilities }
                                }
                                Err(error) => PlatformEvent::RequestFailed { id, error },
                            }
                        }
                        RequestKind::WatchNotifications => {
                            let shared = shared_thread.clone();
                            let waker = waker.clone();
                            let sink: NotificationSink = Box::new(move |signal| {
                                let event = match signal {
                                    NotificationSignal::Action { server_id, action_key } => {
                                        PlatformEvent::NotificationAction { server_id, action_key }
                                    }
                                    NotificationSignal::Closed { server_id, reason } => {
                                        PlatformEvent::NotificationClosed { server_id, reason }
                                    }
                                };
                                if let Ok(mut q) = shared.queue.lock() {
                                    q.push_back(event);
                                }
                                waker();
                            });
                            match backend.watch_notifications(sink) {
                                Ok(()) => PlatformEvent::NotificationWatchStarted { id },
                                Err(error) => PlatformEvent::RequestFailed { id, error },
                            }
                        }
                        RequestKind::OpenFile(options) => match backend.open_file(options) {
                            Ok(uris) => PlatformEvent::FileChosen { id, result: Ok(uris) },
                            Err(error) => PlatformEvent::FileChosen { id, result: Err(error) },
                        },
                        RequestKind::SaveFile(options) => match backend.save_file(options) {
                            Ok(uris) => PlatformEvent::FileChosen { id, result: Ok(uris) },
                            Err(error) => PlatformEvent::FileChosen { id, result: Err(error) },
                        },
                        RequestKind::OpenUri(uri, options) => match backend.open_uri(uri, options) {
                            Ok(()) => PlatformEvent::UriOpened { id, result: Ok(()) },
                            Err(error) => PlatformEvent::UriOpened { id, result: Err(error) },
                        },
                    };
                    if let Ok(mut q) = shared_thread.queue.lock() {
                        q.push_back(event);
                    }
                    waker();
                }
                let _ = done_tx.send(());
            })
            .expect("起 kanesumi-platform 服务线程");
        // 平台内的事件汇注册（last-wins）：SettingsStore 等无句柄来源的变化经它进队列。
        // 与请求-事件同一队列、同一 poll（架构 §4：订阅型数据按到达顺序）。
        crate::settings_store::event_sink().lock().expect("event sink").replace(shared.clone());
        Self { shared, tx, done: Arc::new(Mutex::new(done_rx)), _not_send: PhantomData }
    }

    /// 每轮主循环取走全部已到达事件（按到达顺序）。与请求结果同一队列。
    pub fn poll_events(&self) -> Vec<PlatformEvent> {
        let mut q = self.shared.queue.lock().expect("kanesumi-platform 事件队列");
        q.drain(..).collect()
    }

    fn next_id(&self) -> RequestId {
        RequestId(self.shared.next_id.fetch_add(1, Ordering::Relaxed))
    }

    /// 发请求；服务线程已死时立刻本地回失败事件（本轮 poll 即见，不再唤醒）。
    fn send(&self, id: RequestId, kind: RequestKind) {
        let msg = Msg::Request { id, kind };
        if self.tx.send(msg).is_err()
            && let Ok(mut q) = self.shared.queue.lock()
        {
            q.push_back(PlatformEvent::RequestFailed {
                id,
                error: PlatformError::unavailable("platform service thread exited"),
            });
        }
    }

    /// 读一次外观设置（tp-a4）：结果经 [`PlatformEvent::AppearanceChanged`] 回来。
    /// 读不到时是 [`PlatformEvent::RequestFailed`]，调用方落下一级（架构 §5）。
    pub fn read_appearance(&self) -> RequestId {
        let id = self.next_id();
        self.send(id, RequestKind::ReadAppearance);
        id
    }

    /// 订阅外观变化（tp-a4）：订阅建立回 [`PlatformEvent::WatchStarted`]，此后每次门户
    /// `SettingChanged` 经 [`PlatformEvent::AppearanceChanged`] 送来只含变动项的值。
    pub fn watch_appearance(&self) -> RequestId {
        let id = self.next_id();
        self.send(id, RequestKind::WatchAppearance);
        id
    }

    /// 发一条系统通知（tp-b7）：结果经 [`PlatformEvent::NotificationShown`] 回来。
    pub fn notify(&self, notification: crate::notify::Notification) -> RequestId {
        let id = self.next_id();
        self.send(id, RequestKind::Notify(notification));
        id
    }

    /// 关闭本进程发出的一条通知：成功回 [`PlatformEvent::RequestSucceeded`]。
    pub fn close_notification(&self, server_id: u32) -> RequestId {
        let id = self.next_id();
        self.send(id, RequestKind::CloseNotification(server_id));
        id
    }

    /// 读通知服务端能力：结果经 [`PlatformEvent::NotificationCapabilities`] 回来。
    pub fn notification_capabilities(&self) -> RequestId {
        let id = self.next_id();
        self.send(id, RequestKind::NotificationCapabilities);
        id
    }

    /// 订阅通知动作 / 关闭信号：建立后回 [`PlatformEvent::NotificationWatchStarted`]。
    pub fn watch_notifications(&self) -> RequestId {
        let id = self.next_id();
        self.send(id, RequestKind::WatchNotifications);
        id
    }

    /// 文件选择（tp-b6）：结果经 [`PlatformEvent::FileChosen`] 回来。
    pub fn open_file(&self, options: crate::portal::FileDialogOptions) -> RequestId {
        let id = self.next_id();
        self.send(id, RequestKind::OpenFile(options));
        id
    }

    /// 保存对话框（tp-b6）：结果经 [`PlatformEvent::FileChosen`] 回来。
    pub fn save_file(&self, options: crate::portal::FileDialogOptions) -> RequestId {
        let id = self.next_id();
        self.send(id, RequestKind::SaveFile(options));
        id
    }

    /// 用默认程序打开 URI（tp-b6）：结果经 [`PlatformEvent::UriOpened`] 回来。
    pub fn open_uri(&self, uri: impl Into<String>, options: crate::portal::OpenUriOptions) -> RequestId {
        let id = self.next_id();
        self.send(id, RequestKind::OpenUri(uri.into(), options));
        id
    }

    /// 示例服务，不承诺保留：回声请求，结果经 [`PlatformEvent::Pong`] 回来，只为测通路。
    #[doc(hidden)]
    pub fn ping(&self, payload: impl Into<String>) -> RequestId {
        let id = self.next_id();
        self.send(id, RequestKind::Ping(payload.into()));
        id
    }
}

impl Drop for Platform {
    fn drop(&mut self) {
        // 最后一个句柄才关服务线程：克隆只在 UI 线程产生（Platform 不是 Send），
        // 引用计数在单线程上检查，无竞争。其余克隆照常使用。
        if Arc::strong_count(&self.shared) == 1 {
            let _ = self.tx.send(Msg::Shutdown);
            let done = self.done.lock().expect("kanesumi-platform 退出信号");
            match done.recv_timeout(Duration::from_secs(1)) {
                Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => {}
                // 有界等待超时：分离（线程随进程结束收场），写一行诊断。
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    log::warn!("kanesumi-platform：服务线程 1 s 内未退出，已分离");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    /// 回声假后端：ping 原样回。
    struct EchoBackend;
    impl Backend for EchoBackend {
        fn ping(&mut self, payload: String) -> Result<String, PlatformError> {
            Ok(payload)
        }
    }

    /// 恒不可用假后端。
    struct NoBusBackend;
    impl Backend for NoBusBackend {
        fn ping(&mut self, _payload: String) -> Result<String, PlatformError> {
            Err(PlatformError::unavailable("no bus"))
        }
    }

    fn test_platform(backend: Box<dyn Backend>) -> (Platform, Arc<AtomicUsize>) {
        let wakes = Arc::new(AtomicUsize::new(0));
        let waker = {
            let n = wakes.clone();
            Arc::new(move || {
                n.fetch_add(1, Ordering::Relaxed);
            }) as Arc<dyn Fn() + Send + Sync>
        };
        let p = Platform::with_backend_factory(waker, Box::new(|| backend));
        (p, wakes)
    }

    /// 有界等待：轮询直到收满 n 条事件（5 s 超时 panic），不拿裸 sleep 当同步。
    fn wait_events(p: &Platform, n: usize) -> Vec<PlatformEvent> {
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        let mut got = Vec::new();
        while got.len() < n {
            got.extend(p.poll_events());
            if got.len() >= n {
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "等待平台事件超时（{}/{}）",
                got.len(),
                n
            );
            std::thread::sleep(Duration::from_millis(1));
        }
        got
    }

    #[test]
    fn results_arrive_in_order_and_wake_once_each() {
        let (p, wakes) = test_platform(Box::new(EchoBackend));
        for s in ["a", "b", "c"] {
            p.ping(s);
        }
        let evs = wait_events(&p, 3);
        let payloads: Vec<&str> = evs
            .iter()
            .map(|e| match e {
                PlatformEvent::Pong { payload, .. } => payload.as_str(),
                other => panic!("意外事件 {other:?}"),
            })
            .collect();
        assert_eq!(payloads, ["a", "b", "c"], "结果按发出顺序到达");
        assert_eq!(wakes.load(Ordering::Relaxed), 3, "每个结果唤醒一次");
        assert!(p.poll_events().is_empty(), "poll 取走后队列空");
    }

    #[test]
    fn unavailable_backend_yields_unavailable_event() {
        let (p, wakes) = test_platform(Box::new(NoBusBackend));
        let id = p.ping("x");
        let evs = wait_events(&p, 1);
        match &evs[0] {
            PlatformEvent::RequestFailed { id: got, error } => {
                assert_eq!(got, &id);
                assert_eq!(error, &PlatformError::Unavailable { reason: "no bus".into() });
            }
            other => panic!("意外事件 {other:?}"),
        }
        assert_eq!(wakes.load(Ordering::Relaxed), 1);
    }

    /// 非 Linux 分支实测：默认后端一切服务立刻不可用（任务书验收点）。
    #[cfg(not(target_os = "linux"))]
    #[test]
    fn unsupported_platform_reports_unavailable() {
        let p = Platform::new(Arc::new(|| {}) as Arc<dyn Fn() + Send + Sync>);
        let id = p.ping("x");
        let evs = wait_events(&p, 1);
        match &evs[0] {
            PlatformEvent::RequestFailed {
                id: got,
                error: PlatformError::Unavailable { reason },
            } => {
                assert_eq!(got, &id);
                assert_eq!(reason, UNSUPPORTED_REASON);
            }
            other => panic!("意外事件 {other:?}"),
        }
    }

    // ── 门户外观设置（tp-a4）：请求-事件与订阅通路 ──

    use crate::settings::{AppearanceValues, ColorSchemePreference};

    /// 外观假后端：`read` 返回给定值或失败；`watch` 把 sink 交给用例，由用例模拟门户推送。
    struct AppearanceBackend {
        read: Result<AppearanceValues, PlatformError>,
        watch: Result<(), PlatformError>,
        sink: Arc<Mutex<Option<AppearanceSink>>>,
    }

    impl Backend for AppearanceBackend {
        fn ping(&mut self, payload: String) -> Result<String, PlatformError> {
            Ok(payload)
        }
        fn read_appearance(&mut self) -> Result<AppearanceValues, PlatformError> {
            self.read.clone()
        }
        fn watch_appearance(&mut self, sink: AppearanceSink) -> Result<(), PlatformError> {
            *self.sink.lock().unwrap() = Some(sink);
            self.watch.clone()
        }
    }

    fn dark_values() -> AppearanceValues {
        AppearanceValues {
            color_scheme: Some(ColorSchemePreference::Dark),
            ..AppearanceValues::NONE
        }
    }

    fn appearance_platform(
        read: Result<AppearanceValues, PlatformError>,
        watch: Result<(), PlatformError>,
    ) -> (Platform, Arc<AtomicUsize>, Arc<Mutex<Option<AppearanceSink>>>) {
        let wakes = Arc::new(AtomicUsize::new(0));
        let sink = Arc::new(Mutex::new(None));
        let keep = sink.clone();
        let waker = {
            let n = wakes.clone();
            Arc::new(move || {
                n.fetch_add(1, Ordering::Relaxed);
            }) as Arc<dyn Fn() + Send + Sync>
        };
        let backend = AppearanceBackend { read, watch, sink };
        let p = Platform::with_backend_factory(waker, Box::new(move || Box::new(backend)));
        (p, wakes, keep)
    }

    /// 读到值 → 以 `AppearanceChanged` 事件回来（读与订阅共用一条事件队列）。
    #[test]
    fn appearance_read_reports_values() {
        let (p, wakes, _) = appearance_platform(Ok(dark_values()), Ok(()));
        p.read_appearance();
        let evs = wait_events(&p, 1);
        match &evs[0] {
            PlatformEvent::AppearanceChanged { values } => {
                assert_eq!(values.color_scheme, Some(ColorSchemePreference::Dark));
            }
            other => panic!("意外事件 {other:?}"),
        }
        assert_eq!(wakes.load(Ordering::Relaxed), 1, "读出结果唤醒一次");
    }

    /// 门户不可用 → `RequestFailed { Unavailable }`（正常退化，不 panic、不阻塞）。
    #[test]
    fn appearance_read_unavailable_is_a_failure_event() {
        let (p, _, _) = appearance_platform(
            Err(PlatformError::unavailable("no portal")),
            Err(PlatformError::unavailable("no portal")),
        );
        p.read_appearance();
        let evs = wait_events(&p, 1);
        match &evs[0] {
            PlatformEvent::RequestFailed { error: PlatformError::Unavailable { .. }, .. } => {}
            other => panic!("意外事件 {other:?}"),
        }
    }

    /// 订阅建立后，门户推一次改动 → 一条只含变动项的 `AppearanceChanged`，并唤醒主循环。
    #[test]
    fn appearance_watch_delivers_runtime_changes() {
        let (p, wakes, sink) = appearance_platform(Ok(AppearanceValues::NONE), Ok(()));
        p.watch_appearance();
        let evs = wait_events(&p, 1);
        assert!(matches!(evs[0], PlatformEvent::WatchStarted { .. }), "{:?}", evs[0]);
        // 模拟门户 `SettingChanged`：只带变色项，其余为 None（消费方合并）。
        {
            let mut guard = sink.lock().unwrap();
            let push = guard.as_mut().expect("假后端应已收到 sink");
            push(AppearanceValues {
                reduced_motion: Some(true),
                ..AppearanceValues::NONE
            });
        }
        let evs = wait_events(&p, 1);
        // 推送只报「变了」：门户一次只报一个键，「变成无偏好」与「没提到」同形，
        // 带增量会让消费方分不清清空还是未变（见 `AppearanceInvalidated` 注释）。
        assert!(
            matches!(evs[0], PlatformEvent::AppearanceInvalidated),
            "订阅推送应只报失效：{:?}",
            evs[0]
        );
        assert_eq!(wakes.load(Ordering::Relaxed), 2, "订阅回执与推送各唤醒一次");
    }

    /// 订阅失败同样走失败事件，不假装在跟随系统。
    #[test]
    fn appearance_watch_failure_is_reported() {
        let (p, _, _) = appearance_platform(
            Ok(AppearanceValues::NONE),
            Err(PlatformError::unavailable("old portal")),
        );
        p.watch_appearance();
        let evs = wait_events(&p, 1);
        assert!(
            matches!(evs[0], PlatformEvent::RequestFailed { .. }),
            "订阅失败必须上报：{:?}",
            evs[0]
        );
    }

    /// 真机冒烟：连本机会话总线读一次门户外观设置（默认 `#[ignore]`，无门户的环境不跑）。
    ///
    /// 证据形态：`cargo test -p kanesumi-platform --lib live_portal -- --ignored --nocapture`，
    /// 输出与 `gdbus call … Settings.ReadOne` 对照（参 docs/third_party/reports/tp-a4.md）。
    #[test]
    #[ignore = "需要真会话总线与 xdg-desktop-portal"]
    fn live_portal_appearance_reads() {
        let wakes = Arc::new(AtomicUsize::new(0));
        let waker = {
            let n = wakes.clone();
            Arc::new(move || {
                n.fetch_add(1, Ordering::Relaxed);
            }) as Arc<dyn Fn() + Send + Sync>
        };
        let p = Platform::new(waker);
        p.read_appearance();
        let evs = wait_events(&p, 1);
        match &evs[0] {
            PlatformEvent::AppearanceChanged { values } => {
                println!("真机门户外观取值：{values:?}");
            }
            other => panic!("真机门户读取失败：{other:?}"),
        }
    }

    // ── 系统通知（tp-b7）：请求-事件与信号筛选 ──

    use crate::notify::{CloseReason, Notification};

    struct NotifyBackend {
        seen: Arc<Mutex<Option<Notification>>>,
        sink: Arc<Mutex<Option<NotificationSink>>>,
        fail: bool,
    }

    impl Backend for NotifyBackend {
        fn ping(&mut self, payload: String) -> Result<String, PlatformError> {
            Ok(payload)
        }
        fn notify(&mut self, n: Notification) -> Result<u32, PlatformError> {
            *self.seen.lock().unwrap() = Some(n);
            if self.fail {
                Err(PlatformError::unavailable("no notification service"))
            } else {
                Ok(7)
            }
        }
        fn close_notification(&mut self, _server_id: u32) -> Result<(), PlatformError> {
            if self.fail {
                Err(PlatformError::unavailable("no notification service"))
            } else {
                Ok(())
            }
        }
        fn notification_capabilities(&mut self) -> Result<Vec<String>, PlatformError> {
            Ok(vec!["body-markup".into(), "actions".into()])
        }
        fn watch_notifications(&mut self, sink: NotificationSink) -> Result<(), PlatformError> {
            *self.sink.lock().unwrap() = Some(sink);
            Ok(())
        }
    }

    #[allow(clippy::type_complexity)]
    fn notify_platform(
        fail: bool,
    ) -> (
        Platform,
        Arc<Mutex<Option<Notification>>>,
        Arc<Mutex<Option<NotificationSink>>>,
    ) {
        let seen = Arc::new(Mutex::new(None));
        let sink = Arc::new(Mutex::new(None));
        let keep_seen = seen.clone();
        let keep_sink = sink.clone();
        let backend = NotifyBackend { seen, sink, fail };
        let wakes = Arc::new(AtomicUsize::new(0));
        let waker = {
            let n = wakes.clone();
            Arc::new(move || {
                n.fetch_add(1, Ordering::Relaxed);
            }) as Arc<dyn Fn() + Send + Sync>
        };
        let p = Platform::with_backend_factory(waker, Box::new(move || Box::new(backend)));
        (p, keep_seen, keep_sink)
    }

    /// 发通知 → NotificationShown 带 server_id；replaces / actions 原样交给后端。
    #[test]
    fn notify_reports_server_id_and_passes_fields() {
        let (p, seen, _) = notify_platform(false);
        p.notify(
            Notification::new("标题")
                .with_body("正文")
                .with_action("open", "打开")
                .with_replaces(3),
        );
        let evs = wait_events(&p, 1);
        match &evs[0] {
            PlatformEvent::NotificationShown { server_id, .. } => assert_eq!(*server_id, 7),
            other => panic!("意外事件 {other:?}"),
        }
        let sent = seen.lock().unwrap().clone().expect("后端应收到通知");
        assert_eq!(sent.replaces, Some(3));
        assert_eq!(sent.actions[0].key, "open");
    }

    /// 能力读取与关闭：各回一条事件。
    #[test]
    fn notify_capabilities_and_close_report_events() {
        let (p, _, _) = notify_platform(false);
        p.notification_capabilities();
        p.close_notification(7);
        let evs = wait_events(&p, 2);
        assert!(matches!(
            &evs[0],
            PlatformEvent::NotificationCapabilities { capabilities, .. }
                if capabilities.iter().any(|c| c == "actions")
        ));
        assert!(matches!(&evs[1], PlatformEvent::RequestSucceeded { .. }));
    }

    /// 订阅后推送动作 / 关闭事件；筛选逻辑由后端负责，这里验证事件映射。
    #[test]
    fn notification_watch_maps_action_and_close() {
        let (p, _, sink) = notify_platform(false);
        p.watch_notifications();
        let evs = wait_events(&p, 1);
        assert!(matches!(evs[0], PlatformEvent::NotificationWatchStarted { .. }));
        {
            let mut guard = sink.lock().unwrap();
            let push = guard.as_mut().expect("假后端应已收到 sink");
            push(NotificationSignal::Action { server_id: 7, action_key: "open".into() });
            push(NotificationSignal::Closed { server_id: 7, reason: CloseReason::Dismissed });
        }
        let evs = wait_events(&p, 2);
        assert!(matches!(
            &evs[0],
            PlatformEvent::NotificationAction { server_id: 7, action_key } if action_key == "open"
        ));
        assert!(matches!(
            &evs[1],
            PlatformEvent::NotificationClosed { server_id: 7, reason: CloseReason::Dismissed }
        ));
    }

    /// 服务不可用 → RequestFailed { Unavailable }，不阻塞、不 panic。
    #[test]
    fn notify_unavailable_is_a_failure_event() {
        let (p, _, _) = notify_platform(true);
        p.notify(Notification::new("x"));
        let evs = wait_events(&p, 1);
        assert!(matches!(
            &evs[0],
            PlatformEvent::RequestFailed { error: PlatformError::Unavailable { .. }, .. }
        ));
    }

    // ── 门户文件选择 / 打开 URI（tp-b6）：请求-事件映射 ──

    use crate::portal::{FileDialogOptions, OpenUriOptions};

    struct PortalBackend {
        file: Result<Vec<String>, PlatformError>,
        uri: Result<(), PlatformError>,
    }

    impl Backend for PortalBackend {
        fn ping(&mut self, payload: String) -> Result<String, PlatformError> {
            Ok(payload)
        }
        fn open_file(
            &mut self,
            _options: FileDialogOptions,
        ) -> Result<Vec<String>, PlatformError> {
            self.file.clone()
        }
        fn save_file(
            &mut self,
            _options: FileDialogOptions,
        ) -> Result<Vec<String>, PlatformError> {
            self.file.clone()
        }
        fn open_uri(&mut self, _uri: String, _options: OpenUriOptions) -> Result<(), PlatformError> {
            self.uri.clone()
        }
    }

    fn portal_platform(
        file: Result<Vec<String>, PlatformError>,
        uri: Result<(), PlatformError>,
    ) -> Platform {
        let backend = PortalBackend { file, uri };
        let wakes = Arc::new(AtomicUsize::new(0));
        let waker = {
            let n = wakes.clone();
            Arc::new(move || {
                n.fetch_add(1, Ordering::Relaxed);
            }) as Arc<dyn Fn() + Send + Sync>
        };
        Platform::with_backend_factory(waker, Box::new(move || Box::new(backend)))
    }

    /// 打开 / 保存 → FileChosen；取消走 Err(Cancelled)。
    #[test]
    fn portal_file_results_map_to_events() {
        let p = portal_platform(Ok(vec!["file:///tmp/a.png".into()]), Ok(()));
        let open = p.open_file(FileDialogOptions::new());
        let save = p.save_file(FileDialogOptions::new());
        let evs = wait_events(&p, 2);
        match (&evs[0], &evs[1]) {
            (
                PlatformEvent::FileChosen { id: a, result: Ok(a_uris) },
                PlatformEvent::FileChosen { id: b, result: Ok(b_uris) },
            ) => {
                assert_eq!(a, &open);
                assert_eq!(b, &save);
                assert_eq!(a_uris, &vec!["file:///tmp/a.png".to_string()]);
                assert_eq!(b_uris, a_uris);
            }
            other => panic!("意外事件 {other:?}"),
        }

        let p = portal_platform(Err(PlatformError::Cancelled), Ok(()));
        p.open_file(FileDialogOptions::new());
        let evs = wait_events(&p, 1);
        assert!(matches!(
            &evs[0],
            PlatformEvent::FileChosen { result: Err(PlatformError::Cancelled), .. }
        ));
    }

    /// 打开 URI → UriOpened；无门户 → Err(Unavailable) 原样回事件。
    #[test]
    fn portal_uri_results_map_to_events() {
        let p = portal_platform(Ok(Vec::new()), Ok(()));
        p.open_uri("https://example.com", OpenUriOptions::new());
        let evs = wait_events(&p, 1);
        assert!(matches!(&evs[0], PlatformEvent::UriOpened { result: Ok(()), .. }));

        let p = portal_platform(
            Ok(Vec::new()),
            Err(PlatformError::unavailable("no portal")),
        );
        p.open_uri("https://example.com", OpenUriOptions::new());
        let evs = wait_events(&p, 1);
        assert!(matches!(
            &evs[0],
            PlatformEvent::UriOpened { result: Err(PlatformError::Unavailable { .. }), .. }
        ));
    }

    #[test]
    fn clone_keeps_service_thread_alive_and_last_drop_shuts_down() {
        let (p, _w) = test_platform(Box::new(EchoBackend));
        let q = p.clone();
        drop(q);
        // 中间克隆的 Drop 不得关线程：存活句柄仍能发请求并收到结果。
        p.ping("still-alive");
        let evs = wait_events(&p, 1);
        assert!(matches!(evs[0], PlatformEvent::Pong { .. }));
        // 最后一个句柄 Drop 有界退出：实耗应远小于上限 1 s（取 2 s 余量断言）。
        let start = std::time::Instant::now();
        drop(p);
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "Drop 应有界退出，实耗 {:?}",
            start.elapsed()
        );
    }
}
