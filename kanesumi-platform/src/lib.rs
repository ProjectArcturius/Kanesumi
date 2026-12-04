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
pub mod appearance;

use std::collections::VecDeque;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub use selection::SelectionKind;

/// 请求句柄：发请求时返回，结果事件带同值。跨克隆唯一（原子计数）。
///
/// 字段不公开（tp-x2）：应用只能等结果事件，不能自造句柄去 `cancel` 别人的请求。
/// 需要比较 / 记日志用 [`RequestId::get`]。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RequestId(u64);

impl RequestId {
    /// 数值（只读）：日志、断言与跨进程对照用。
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// 平台服务事件：请求结果与订阅推送同一条队列、按到达顺序。
///
/// allow：托盘事件（tp-d12）带 `TrayItem` / `MenuTree`，比 ping 回执大得多；
/// 事件是低频队列项，为省一次装箱不改公共形态（与 `Msg` 的取舍一致）。
#[allow(clippy::large_enum_variant)]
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
    /// 选择区（剪贴板 / 主选区）的可用 MIME 列表变了（tp-b1b，订阅推送）。
    ///
    /// 应用据此决定「粘贴按钮是否可用 / 走哪种格式」；具体字节要按 MIME 读，
    /// 经 [`Platform::read_selection`] 发请求，结果从 [`PlatformEvent::SelectionData`] 回来。
    SelectionChanged {
        selection: SelectionKind,
        mimes: Vec<String>,
    },
    /// 按 MIME 读回的选择区数据（tp-b1b）：`result` 是原始字节，图片不解码。
    SelectionData {
        id: RequestId,
        selection: SelectionKind,
        mime: String,
        result: Result<Vec<u8>, PlatformError>,
    },
    /// 门户通知「外观变了，请重读」（订阅推送，tp-a4）。
    ///
    /// 为什么不直接带新值：门户一次只报一个键，而「这项变成无偏好」在
    /// [`crate::settings::AppearanceValues`] 里与「这项没提到」同形（都是 `None`），
    /// 带增量会让消费方无法区分「清空」与「未变」。消费方收此事件后发一次
    /// [`Platform::read_appearance`]，拿全量读值覆盖即可。
    AppearanceInvalidated,
    /// 托盘订阅已建立（tp-d12）：此后项增删 / 属性变化经 [`PlatformEvent::Tray`] 到来。
    TrayWatchStarted {
        id: RequestId,
    },
    /// 托盘事件（tp-d12）：Item 增删 / 属性变化、菜单与激活回执，见 [`crate::tray::TrayEvent`]。
    Tray(crate::tray::TrayEvent),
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

    /// 文件选择（tp-b6 / b6b）：请求交给后端后**立刻返回**（不等用户应答），
    /// `Response` 到达时由后端调一次 `sink`。用户取消经 `Err(Cancelled)`。
    /// 返回 `Err` 表示这次请求根本没发出去（服务线程立刻回失败事件）。
    fn start_file_dialog(
        &mut self,
        id: RequestId,
        method: FileDialogMethod,
        options: crate::portal::FileDialogOptions,
        sink: PortalSink,
    ) -> Result<(), PlatformError> {
        let _ = (id, method, options, sink);
        Err(PlatformError::unavailable("file chooser not supported on this platform"))
    }

    /// 用默认程序打开 URI（tp-b6 / b6b），语义同 [`Backend::start_file_dialog`]；
    /// 无门户时后端退 `xdg-open` 并直接调 `sink`（成功带空载荷）。
    fn start_open_uri(
        &mut self,
        id: RequestId,
        uri: String,
        options: crate::portal::OpenUriOptions,
        sink: PortalSink,
    ) -> Result<(), PlatformError> {
        let _ = (id, uri, options, sink);
        Err(PlatformError::unavailable("open uri not supported on this platform"))
    }

    /// 取消仍在等待的门户请求（tp-b6b）：后端调 `Request.Close` 并让 `sink` 收到
    /// `Err(Cancelled)`。未知 / 已结束的 id 静默忽略（写一行 debug 日志）。
    fn cancel_request(&mut self, id: RequestId) {
        log::debug!("kanesumi-platform：取消 {id:?} —— 该后端没有可取消的门户请求");
    }

    /// 订阅托盘（tp-d12）：建立 watcher / 项信号订阅后调一次 `sink`，此后项增删与
    /// 属性变化都经它推送。无会话总线 → `Unavailable`（不 panic、不阻塞 UI 线程）。
    fn watch_tray(&mut self, sink: crate::tray::TraySink) -> Result<(), PlatformError> {
        let _ = sink;
        Err(PlatformError::unavailable("tray not supported on this platform"))
    }

    /// 请求项的激活（tp-d12）。后端把请求交给协议线程后立刻返回，
    /// 结果以 [`crate::tray::TrayEvent::ActivateRequested`] 回来。
    fn activate_tray(
        &mut self,
        request: RequestId,
        id: String,
        activation: crate::tray::TrayActivation,
        x: i32,
        y: i32,
    ) -> Result<(), PlatformError> {
        let _ = (request, id, activation, x, y);
        Err(PlatformError::unavailable("tray not supported on this platform"))
    }

    /// 请求项的菜单（tp-d12）：有 `Menu` 对象路径时读 dbusmenu 布局并以
    /// [`crate::tray::TrayEvent::MenuRequested`] 回树；没有则调 `ContextMenu`。
    fn request_tray_menu(
        &mut self,
        request: RequestId,
        id: String,
        x: i32,
        y: i32,
    ) -> Result<(), PlatformError> {
        let _ = (request, id, x, y);
        Err(PlatformError::unavailable("tray not supported on this platform"))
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

/// 门户请求的结果回调（tp-b6b）：后端在 `Response` 到达（或取消）后调**一次**。
///
/// 载荷统一是选中项 URI 列表：打开 URI 成功没有载荷（空表），调用方按自己的请求类型取值。
/// `FnOnce`：一个门户请求只有一个结果，后端取走回调即表示这条请求结束。
pub(crate) type PortalSink = Box<dyn FnOnce(Result<Vec<String>, PlatformError>) + Send>;

/// 文件选择门户的两个方法（共用同一套请求 / 结果通路）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileDialogMethod {
    Open,
    Save,
}

impl FileDialogMethod {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            FileDialogMethod::Open => "OpenFile",
            FileDialogMethod::Save => "SaveFile",
        }
    }
}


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
pub mod selection;
pub mod settings;
pub mod settings_store;
pub mod tray;
// 内部模块，不属公共契约：TOML 子集解析只服务设置存储（tests 仍按老路径读取夹具）。
// 跨 crate 有内部消费方（集成测试），故保持 `pub` 但文档隐藏；0.2 收为 `pub(crate)`。
#[doc(hidden)]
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
/// allow：请求种类里带对话框选项（约 240 字节），取消只带一个 id —— 差值是常态。
/// 消息在 UI 线程与单条服务线程之间传递、每条请求只发一次，装箱反而多一次分配。
#[allow(clippy::large_enum_variant)]
enum Msg {
    Request { id: RequestId, kind: RequestKind },
    /// 取消仍在等待的门户请求（tp-b6b，参 `Platform::cancel`）。
    Cancel(RequestId),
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
    /// 订阅托盘（tp-d12）。
    WatchTray,
    /// 请求托盘项激活（tp-d12）。
    ActivateTray {
        request: RequestId,
        id: String,
        activation: crate::tray::TrayActivation,
        x: i32,
        y: i32,
    },
    /// 请求托盘项菜单（tp-d12）。
    RequestTrayMenu {
        request: RequestId,
        id: String,
        x: i32,
        y: i32,
    },
}

/// UI 线程与服务线程共享的出事件队列。
struct Shared {
    queue: Mutex<VecDeque<PlatformEvent>>,
    next_id: AtomicU64,
}

/// 把一条事件放进共享队列并唤醒主循环（服务线程与各后端的回调线程共用）。
fn push_event(shared: &Arc<Shared>, waker: &Arc<dyn Fn() + Send + Sync>, event: PlatformEvent) {
    if let Ok(mut q) = shared.queue.lock() {
        q.push_back(event);
    }
    waker();
}

/// 文件选择的结果回调（tp-b6b）：后端拿到 `Response`（或被取消）后经它送 `FileChosen`。
fn file_sink(
    id: RequestId,
    shared: Arc<Shared>,
    waker: Arc<dyn Fn() + Send + Sync>,
) -> PortalSink {
    Box::new(move |result| push_event(&shared, &waker, PlatformEvent::FileChosen { id, result }))
}

/// 打开 URI 的结果回调：成功没有载荷（空表由后端给），事件只带成功 / 失败。
fn uri_sink(
    id: RequestId,
    shared: Arc<Shared>,
    waker: Arc<dyn Fn() + Send + Sync>,
) -> PortalSink {
    Box::new(move |result| {
        push_event(
            &shared,
            &waker,
            PlatformEvent::UriOpened { id, result: result.map(|_| ()) },
        )
    })
}

/// 平台服务句柄：UI 线程持有。发请求（各服务方法）、每轮 `poll_events` 取事件。
///
/// 不是 `Send`（只在 UI 线程用）；可 `Clone`——所有克隆共享同一条队列与同一服务线程，
/// 服务线程在**最后一个**克隆的 `Drop` 里被有界关闭（克隆只在 UI 线程产生，无并发竞争）。
#[derive(Clone)]
#[non_exhaustive]
pub struct Platform {
    shared: Arc<Shared>,
    tx: Sender<Msg>,
    done: Arc<Mutex<Receiver<()>>>,
    /// 唤醒主循环（订阅推送与外壳注入事件都要用它）。
    waker: Arc<dyn Fn() + Send + Sync>,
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
        let waker_handle = waker.clone();
        std::thread::Builder::new()
            .name("kanesumi-platform".into())
            .spawn(move || {
                let mut backend = factory();
                // 请求串行处理 → 结果天然按到达顺序出队（架构 §4）。
                while let Ok(msg) = rx.recv() {
                    let (id, kind) = match msg {
                        Msg::Shutdown => break,
                        // 取消不产生新事件：结果（Cancelled）由后端经原请求的 sink 交付，
                        // 与 `Response` 到达走同一条路（tp-b6b）。
                        Msg::Cancel(target) => {
                            backend.cancel_request(target);
                            continue;
                        }
                        Msg::Request { id, kind } => (id, kind),
                    };
                    // `None` = 后端已把请求交给别的线程，结果稍后经 sink 到达（门户，tp-b6b）。
                    let event: Option<PlatformEvent> = match kind {
                        RequestKind::Ping(payload) => Some(match backend.ping(payload) {
                            Ok(reply) => PlatformEvent::Pong { id, payload: reply },
                            Err(error) => PlatformEvent::RequestFailed { id, error },
                        }),
                        RequestKind::ReadAppearance => Some(match backend.read_appearance() {
                            // 读到的值直接进队列（AppearanceChanged 语义是「变了」，这里用
                            // SettingStored 之外的专用变体会更贴切，但事件类型由订阅与读共用
                            // 一条队列：首次读也当作一次「外观值到达」处理，消费方合并即可。
                            Ok(values) => PlatformEvent::AppearanceChanged { values },
                            Err(error) => PlatformEvent::RequestFailed { id, error },
                        }),
                        RequestKind::WatchAppearance => {
                            let sink: AppearanceSink = Box::new({
                                let shared = shared_thread.clone();
                                let waker = waker.clone();
                                move |values| {
                                    // 门户只报变化项；带值会让「清空」与「未变」同形，故只报「变了」。
                                    let _ = values;
                                    push_event(
                                        &shared,
                                        &waker,
                                        PlatformEvent::AppearanceInvalidated,
                                    );
                                }
                            });
                            Some(match backend.watch_appearance(sink) {
                                Ok(()) => PlatformEvent::WatchStarted { id },
                                Err(error) => PlatformEvent::RequestFailed { id, error },
                            })
                        }
                        RequestKind::Notify(notification) => {
                            Some(match backend.notify(notification) {
                                Ok(server_id) => PlatformEvent::NotificationShown { id, server_id },
                                Err(error) => PlatformEvent::RequestFailed { id, error },
                            })
                        }
                        RequestKind::CloseNotification(server_id) => {
                            Some(match backend.close_notification(server_id) {
                                Ok(()) => PlatformEvent::RequestSucceeded { id },
                                Err(error) => PlatformEvent::RequestFailed { id, error },
                            })
                        }
                        RequestKind::NotificationCapabilities => {
                            Some(match backend.notification_capabilities() {
                                Ok(capabilities) => {
                                    PlatformEvent::NotificationCapabilities { id, capabilities }
                                }
                                Err(error) => PlatformEvent::RequestFailed { id, error },
                            })
                        }
                        RequestKind::WatchNotifications => {
                            let sink: NotificationSink = Box::new({
                                let shared = shared_thread.clone();
                                let waker = waker.clone();
                                move |signal| {
                                    let event = match signal {
                                        NotificationSignal::Action { server_id, action_key } => {
                                            PlatformEvent::NotificationAction {
                                                server_id,
                                                action_key,
                                            }
                                        }
                                        NotificationSignal::Closed { server_id, reason } => {
                                            PlatformEvent::NotificationClosed { server_id, reason }
                                        }
                                    };
                                    push_event(&shared, &waker, event);
                                }
                            });
                            Some(match backend.watch_notifications(sink) {
                                Ok(()) => PlatformEvent::NotificationWatchStarted { id },
                                Err(error) => PlatformEvent::RequestFailed { id, error },
                            })
                        }
                        // 门户三个请求都不在服务线程上等用户应答（tp-b6b）：后端把请求
                        // 交给门户后立刻返回，`Response` 到达时经 sink 送结果。
                        RequestKind::OpenFile(mut options) => {
                            options.parent_window =
                                crate::portal::resolve_parent_window(&options.parent_window);
                            let sink = file_sink(id, shared_thread.clone(), waker.clone());
                            match backend.start_file_dialog(
                                id,
                                FileDialogMethod::Open,
                                options,
                                sink,
                            ) {
                                Ok(()) => None,
                                Err(error) => {
                                    Some(PlatformEvent::FileChosen { id, result: Err(error) })
                                }
                            }
                        }
                        RequestKind::SaveFile(mut options) => {
                            options.parent_window =
                                crate::portal::resolve_parent_window(&options.parent_window);
                            let sink = file_sink(id, shared_thread.clone(), waker.clone());
                            match backend.start_file_dialog(
                                id,
                                FileDialogMethod::Save,
                                options,
                                sink,
                            ) {
                                Ok(()) => None,
                                Err(error) => {
                                    Some(PlatformEvent::FileChosen { id, result: Err(error) })
                                }
                            }
                        }
                        RequestKind::OpenUri(uri, mut options) => {
                            options.parent_window =
                                crate::portal::resolve_parent_window(&options.parent_window);
                            let sink = uri_sink(id, shared_thread.clone(), waker.clone());
                            match backend.start_open_uri(id, uri, options, sink) {
                                Ok(()) => None,
                                Err(error) => Some(PlatformEvent::UriOpened {
                                    id,
                                    result: Err(error),
                                }),
                            }
                        }
                        RequestKind::WatchTray => {
                            let sink: crate::tray::TraySink = Box::new({
                                let shared = shared_thread.clone();
                                let waker = waker.clone();
                                move |event| {
                                    push_event(&shared, &waker, PlatformEvent::Tray(event))
                                }
                            });
                            Some(match backend.watch_tray(sink) {
                                Ok(()) => PlatformEvent::TrayWatchStarted { id },
                                Err(error) => PlatformEvent::RequestFailed { id, error },
                            })
                        }
                        // 激活 / 菜单由协议线程完成，结果带原请求 id 从 `Tray` 事件回来；
                        // 这里只把「请求根本没送出去」报成失败。
                        RequestKind::ActivateTray { request, id: item, activation, x, y } => {
                            match backend.activate_tray(request, item, activation, x, y) {
                                Ok(()) => None,
                                Err(error) => Some(PlatformEvent::RequestFailed {
                                    id: request,
                                    error,
                                }),
                            }
                        }
                        RequestKind::RequestTrayMenu { request, id: item, x, y } => {
                            match backend.request_tray_menu(request, item, x, y) {
                                Ok(()) => None,
                                Err(error) => Some(PlatformEvent::RequestFailed {
                                    id: request,
                                    error,
                                }),
                            }
                        }
                    };
                    if let Some(event) = event {
                        push_event(&shared_thread, &waker, event);
                    }
                }
                let _ = done_tx.send(());
            })
            .expect("起 kanesumi-platform 服务线程");
        // 平台内的事件汇注册（last-wins）：SettingsStore 等无句柄来源的变化经它进队列。
        // 与请求-事件同一队列、同一 poll（架构 §4：订阅型数据按到达顺序）。
        crate::settings_store::event_sink().lock().expect("event sink").replace(shared.clone());
        Self { shared, tx, done: Arc::new(Mutex::new(done_rx)), waker: waker_handle, _not_send: PhantomData }
    }

    /// 每轮主循环取走全部已到达事件（按到达顺序）。与请求结果同一队列。
    pub fn poll_events(&self) -> Vec<PlatformEvent> {
        let mut q = self.shared.queue.lock().expect("kanesumi-platform 事件队列");
        q.drain(..).collect()
    }

    /// 把外壳侧的协议事件放进同一条队列并唤醒主循环（tp-b1b）。
    ///
    /// 为什么需要它：选择区事件由 Wayland 协议产生，发生在窗口壳（harness）里，
    /// `kanesumi-platform` 不碰协议；而应用只认这一条事件队列。故给外壳一个注入点，
    /// **应用不应调用**（应用只发 [`Self::read_selection`] 请求）。
    ///
    /// 外壳注入点，应用不应调用（`#[doc(hidden)]`：不进对外文档，避免被当成应用 API）。
    #[doc(hidden)]
    pub fn publish(&self, event: PlatformEvent) {
        push_event(&self.shared, &self.waker, event);
    }

    /// 按 MIME 读一次选择区（tp-b1b）：结果经 [`PlatformEvent::SelectionData`] 回来。
    ///
    /// 外壳未接入（无 Wayland 连接 / 无选择源）时立刻回 `Unavailable`，不等。
    /// 不提供同步阻塞读：字节来自另一进程，必须异步（架构 §4）。
    pub fn read_selection(
        &self,
        selection: SelectionKind,
        mime: impl Into<String>,
    ) -> RequestId {
        let id = self.next_id();
        let mime = mime.into();
        if !crate::selection::dispatch_read(id, selection, mime.clone()) {
            self.publish(PlatformEvent::SelectionData {
                id,
                selection,
                mime,
                result: Err(PlatformError::unavailable(
                    "外壳未接入选择区读取（无 Wayland 连接 / 无选择源）",
                )),
            });
        }
        id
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
    pub fn open_uri(
        &self,
        uri: impl Into<String>,
        mut options: crate::portal::OpenUriOptions,
    ) -> RequestId {
        // 发起方已被授予令牌时自动带上，避免每次调用都手抄环境变量（tp-b5b）。
        if options.activation_token.is_empty()
            && let Ok(token) = std::env::var("XDG_ACTIVATION_TOKEN")
            && !token.is_empty()
        {
            options.activation_token = token;
        }
        let id = self.next_id();
        self.send(id, RequestKind::OpenUri(uri.into(), options));
        id
    }

    /// 取消一个仍在等待的门户请求（tp-b6b）：结果以 `FileChosen` / `UriOpened` 的
    /// `Err(PlatformError::Cancelled)` 回来，事件带的是**原请求**的 id。
    ///
    /// 对已结束 / 未知 id 静默忽略（只写一行 debug 日志）；其他服务不受影响。
    /// 这里不等结果：真实后端先 `Request.Close`，再在信号泵收尾，故可能在下一轮 poll 才见。
    pub fn cancel(&self, id: RequestId) {
        let _ = self.tx.send(Msg::Cancel(id));
    }

    /// 订阅托盘（tp-d12）：建立后回 [`PlatformEvent::TrayWatchStarted`]，此后项增删 /
    /// 属性变化经 [`PlatformEvent::Tray`] 推送。
    ///
    /// 一次进程只建一条订阅：重复调用回成功但**不替换**首个订阅者（避免两份 watcher
    /// 列表各说各话）。没有会话总线、或既无 watcher 又无法自建 →
    /// [`PlatformEvent::RequestFailed`]（`Unavailable`），应用照常启动，只是不显示托盘。
    pub fn watch_tray(&self) -> RequestId {
        let id = self.next_id();
        self.send(id, RequestKind::WatchTray);
        id
    }

    /// 请求托盘项的主 / 次激活（tp-d12）：结果以
    /// [`crate::tray::TrayEvent::ActivateRequested`] 回来（带这里的 `id`）。
    pub fn activate_tray(
        &self,
        item: impl Into<String>,
        activation: crate::tray::TrayActivation,
        x: i32,
        y: i32,
    ) -> RequestId {
        let id = self.next_id();
        self.send(
            id,
            RequestKind::ActivateTray {
                request: id,
                id: item.into(),
                activation,
                x,
                y,
            },
        );
        id
    }

    /// 请求托盘项菜单（tp-d12）：`Menu` 存在时结果带解析好的 dbusmenu 树，
    /// 否则已替应用调用 `ContextMenu`、结果为 `Ok(None)`。结果以
    /// [`crate::tray::TrayEvent::MenuRequested`] 回来（带这里的 `id`）。
    pub fn request_tray_menu(
        &self,
        item: impl Into<String>,
        x: i32,
        y: i32,
    ) -> RequestId {
        let id = self.next_id();
        self.send(
            id,
            RequestKind::RequestTrayMenu { request: id, id: item.into(), x, y },
        );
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

    // ── 门户文件选择 / 打开 URI（tp-b6 / b6b）：请求-事件映射与不阻塞 ──

    use crate::portal::{FileDialogOptions, OpenUriOptions};

    /// 非阻塞门户假后端：`start_*` 只把 sink 存下立刻返回，由用例决定何时回结果 ——
    /// 与真实后端「请求交给门户后立刻返回、Response 到了再送事件」同形（tp-b6b）。
    struct AsyncPortalBackend {
        pending: Arc<Mutex<std::collections::HashMap<RequestId, PortalSink>>>,
        /// 让 `start_*` 立刻失败（模拟门户不存在 / 代理创建失败）。
        start_error: Option<PlatformError>,
    }

    impl Backend for AsyncPortalBackend {
        fn ping(&mut self, payload: String) -> Result<String, PlatformError> {
            Ok(payload)
        }
        fn read_appearance(&mut self) -> Result<AppearanceValues, PlatformError> {
            Ok(AppearanceValues {
                color_scheme: Some(ColorSchemePreference::Dark),
                ..AppearanceValues::NONE
            })
        }
        fn start_file_dialog(
            &mut self,
            id: RequestId,
            _method: FileDialogMethod,
            _options: FileDialogOptions,
            sink: PortalSink,
        ) -> Result<(), PlatformError> {
            match &self.start_error {
                Some(error) => Err(error.clone()),
                None => {
                    self.pending.lock().unwrap().insert(id, sink);
                    Ok(())
                }
            }
        }
        fn start_open_uri(
            &mut self,
            id: RequestId,
            _uri: String,
            _options: OpenUriOptions,
            sink: PortalSink,
        ) -> Result<(), PlatformError> {
            match &self.start_error {
                Some(error) => Err(error.clone()),
                None => {
                    self.pending.lock().unwrap().insert(id, sink);
                    Ok(())
                }
            }
        }
        fn cancel_request(&mut self, id: RequestId) {
            // 真实后端：先 Request.Close 再交付 Cancelled（Close 后门户不再发 Response）。
            if let Some(sink) = self.pending.lock().unwrap().remove(&id) {
                sink(Err(PlatformError::Cancelled));
            }
        }
    }

    fn async_portal_platform(
        start_error: Option<PlatformError>,
    ) -> (Platform, Arc<Mutex<std::collections::HashMap<RequestId, PortalSink>>>) {
        let pending = Arc::new(Mutex::new(std::collections::HashMap::new()));
        let backend = AsyncPortalBackend { pending: pending.clone(), start_error };
        let wakes = Arc::new(AtomicUsize::new(0));
        let waker = {
            let n = wakes.clone();
            Arc::new(move || {
                n.fetch_add(1, Ordering::Relaxed);
            }) as Arc<dyn Fn() + Send + Sync>
        };
        let p = Platform::with_backend_factory(waker, Box::new(move || Box::new(backend)));
        (p, pending)
    }

    /// 有界等待「请求已交给后端」，不用裸 sleep 当同步。
    fn wait_pending(
        pending: &Arc<Mutex<std::collections::HashMap<RequestId, PortalSink>>>,
        n: usize,
    ) {
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while pending.lock().unwrap().len() < n {
            assert!(
                std::time::Instant::now() < deadline,
                "等待后端接手门户请求超时（{}/{}）",
                pending.lock().unwrap().len(),
                n
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// 模拟门户 `Response` 到达：后端经 sink 交付结果。
    fn complete(
        pending: &Arc<Mutex<std::collections::HashMap<RequestId, PortalSink>>>,
        id: RequestId,
        result: Result<Vec<String>, PlatformError>,
    ) {
        let sink = pending.lock().unwrap().remove(&id).expect("请求应在等待中");
        sink(result);
    }

    /// 打开 / 保存 → FileChosen；门户返回取消 → Err(Cancelled)。
    #[test]
    fn portal_file_results_map_to_events() {
        let (p, pending) = async_portal_platform(None);
        let open = p.open_file(FileDialogOptions::new());
        let save = p.save_file(FileDialogOptions::new());
        wait_pending(&pending, 2);
        assert!(p.poll_events().is_empty(), "结果没到之前不得冒出事件");
        complete(&pending, open, Ok(vec!["file:///tmp/a.png".into()]));
        complete(&pending, save, Ok(vec!["file:///tmp/b.png".into()]));
        let evs = wait_events(&p, 2);
        match (&evs[0], &evs[1]) {
            (
                PlatformEvent::FileChosen { id: a, result: Ok(a_uris) },
                PlatformEvent::FileChosen { id: b, result: Ok(b_uris) },
            ) => {
                assert_eq!(a, &open);
                assert_eq!(b, &save);
                assert_eq!(a_uris, &vec!["file:///tmp/a.png".to_string()]);
                assert_eq!(b_uris, &vec!["file:///tmp/b.png".to_string()]);
            }
            other => panic!("意外事件 {other:?}"),
        }

        let (p, pending) = async_portal_platform(None);
        let id = p.open_file(FileDialogOptions::new());
        wait_pending(&pending, 1);
        complete(&pending, id, Err(PlatformError::Cancelled));
        let evs = wait_events(&p, 1);
        assert!(matches!(
            &evs[0],
            PlatformEvent::FileChosen { result: Err(PlatformError::Cancelled), .. }
        ));
    }

    /// **不阻塞**：文件选择进行中（用户还没应答），外观查询照常走同一服务线程并先回结果。
    /// 这是 tp-b6b 的主验收点 —— 旧实现里外观查询会排在对话框后面。
    #[test]
    fn portal_interaction_does_not_block_other_requests() {
        let (p, pending) = async_portal_platform(None);
        let file = p.open_file(FileDialogOptions::new().with_title("选一个"));
        wait_pending(&pending, 1);
        // 对话框还开着，这时读外观。
        p.read_appearance();
        let evs = wait_events(&p, 1);
        assert!(
            matches!(&evs[0], PlatformEvent::AppearanceChanged { values }
                if values.color_scheme == Some(ColorSchemePreference::Dark)),
            "外观结果应先到，实际 {:?}",
            evs[0]
        );
        // 文件请求仍挂在后端，结果只在 Response 到达时出现。
        assert!(p.poll_events().is_empty());
        complete(&pending, file, Ok(vec!["file:///tmp/a.png".into()]));
        let evs = wait_events(&p, 1);
        assert!(matches!(
            &evs[0],
            PlatformEvent::FileChosen { id, result: Ok(uris) } if *id == file && uris.len() == 1
        ));
    }

    /// `cancel(id)` → 原请求收到 `Err(Cancelled)`；未知 / 已结束的 id 静默忽略。
    #[test]
    fn portal_cancel_delivers_cancelled_and_ignores_stale_ids() {
        let (p, pending) = async_portal_platform(None);
        let file = p.open_file(FileDialogOptions::new());
        wait_pending(&pending, 1);
        p.cancel(file);
        let evs = wait_events(&p, 1);
        assert!(
            matches!(
                &evs[0],
                PlatformEvent::FileChosen { id, result: Err(PlatformError::Cancelled) } if *id == file
            ),
            "取消应回原请求 id 的 Cancelled，实际 {:?}",
            evs[0]
        );

        // 已结束的 id 再取消：无事件；未知 id 同理。用一次 ping 当队列探针。
        p.cancel(file);
        p.cancel(RequestId(99_999));
        p.ping("probe");
        let evs = wait_events(&p, 1);
        assert!(
            matches!(&evs[0], PlatformEvent::Pong { .. }),
            "取消已结束 / 未知 id 不得产生事件，实际 {:?}",
            evs[0]
        );
        assert!(p.poll_events().is_empty(), "队列里不应再有取消事件");
    }

    /// 后端没把请求发出去（门户不可用）：立刻回失败事件，不等任何回调。
    #[test]
    fn portal_start_failure_is_reported_immediately() {
        let (p, _pending) =
            async_portal_platform(Some(PlatformError::unavailable("no portal")));
        p.open_file(FileDialogOptions::new());
        let evs = wait_events(&p, 1);
        assert!(matches!(
            &evs[0],
            PlatformEvent::FileChosen { result: Err(PlatformError::Unavailable { .. }), .. }
        ));
    }

    /// 打开 URI → UriOpened；门户不可用 / 根本没发出去 → Err(Unavailable) 原样回事件。
    #[test]
    fn portal_uri_results_map_to_events() {
        let (p, pending) = async_portal_platform(None);
        let id = p.open_uri("https://example.com", OpenUriOptions::new());
        wait_pending(&pending, 1);
        complete(&pending, id, Ok(Vec::new()));
        let evs = wait_events(&p, 1);
        assert!(matches!(&evs[0], PlatformEvent::UriOpened { result: Ok(()), .. }));

        let (p, _pending) =
            async_portal_platform(Some(PlatformError::unavailable("no portal")));
        p.open_uri("https://example.com", OpenUriOptions::new());
        let evs = wait_events(&p, 1);
        assert!(matches!(
            &evs[0],
            PlatformEvent::UriOpened { result: Err(PlatformError::Unavailable { .. }), .. }
        ));
    }

    // ── 选择区（tp-b1b）：按 MIME 请求 → 事件 ──

    /// 读实现的注册是进程级 last-wins：这几个用例串行跑，结束时清掉，不污染别的用例。
    static SELECTION_SLOT: Mutex<()> = Mutex::new(());

    #[test]
    fn selection_read_without_shell_reports_unavailable() {
        let _guard = SELECTION_SLOT.lock().unwrap();
        crate::selection::clear_reader();
        let (p, _w) = test_platform(Box::new(EchoBackend));
        let id = p.read_selection(SelectionKind::Clipboard, "image/png");
        let evs = wait_events(&p, 1);
        match &evs[0] {
            PlatformEvent::SelectionData { id: got, selection, mime, result } => {
                assert_eq!(*got, id);
                assert_eq!(*selection, SelectionKind::Clipboard);
                assert_eq!(mime, "image/png");
                assert!(matches!(result, Err(PlatformError::Unavailable { .. })));
            }
            other => panic!("意外事件 {other:?}"),
        }
    }

    #[test]
    fn selection_read_is_dispatched_to_registered_shell() {
        let _guard = SELECTION_SLOT.lock().unwrap();
        let (tx, rx) = mpsc::channel::<(RequestId, SelectionKind, String)>();
        crate::selection::set_reader(move |id, selection, mime| {
            tx.send((id, selection, mime)).is_ok()
        });
        let (p, _w) = test_platform(Box::new(EchoBackend));
        let id = p.read_selection(SelectionKind::Primary, "text/uri-list");
        let (got, selection, mime) = rx.recv_timeout(Duration::from_secs(3)).expect("外壳应收到请求");
        assert_eq!(got, id);
        assert_eq!(selection, SelectionKind::Primary);
        assert_eq!(mime, "text/uri-list");
        // 外壳读完好经 publish 把数据放进同一队列。
        p.publish(PlatformEvent::SelectionData {
            id,
            selection,
            mime,
            result: Ok(b"file:///etc/hosts\r\n".to_vec()),
        });
        let evs = wait_events(&p, 1);
        assert!(matches!(
            &evs[0],
            PlatformEvent::SelectionData { result: Ok(bytes), .. }
                if bytes == b"file:///etc/hosts\r\n"
        ));
        crate::selection::clear_reader();
    }

    #[test]
    fn selection_changed_round_trips_through_queue() {
        let (p, wakes) = test_platform(Box::new(EchoBackend));
        p.publish(PlatformEvent::SelectionChanged {
            selection: SelectionKind::Clipboard,
            mimes: vec!["text/plain".into(), "image/png".into()],
        });
        assert_eq!(wakes.load(Ordering::Relaxed), 1, "注入事件要唤醒主循环");
        let evs = wait_events(&p, 1);
        assert!(matches!(
            &evs[0],
            PlatformEvent::SelectionChanged { selection: SelectionKind::Clipboard, mimes }
                if mimes == &vec!["text/plain".to_string(), "image/png".to_string()]
        ));
    }

    #[test]
    fn clone_keeps_service_thread_alive_and_last_drop_shuts_down() {        let (p, _w) = test_platform(Box::new(EchoBackend));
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

    // ── 托盘（tp-d12）：订阅回执、事件转发与失败语义 ──

    use crate::tray::{TrayActivation, TrayEvent, TrayItem, TraySink};

    struct TrayBackend {
        sink: Arc<Mutex<Option<TraySink>>>,
        seen: Arc<Mutex<Vec<String>>>,
        fail: bool,
    }

    impl Backend for TrayBackend {
        fn ping(&mut self, payload: String) -> Result<String, PlatformError> {
            Ok(payload)
        }
        fn watch_tray(&mut self, sink: TraySink) -> Result<(), PlatformError> {
            if self.fail {
                return Err(PlatformError::unavailable("no session bus"));
            }
            *self.sink.lock().unwrap() = Some(sink);
            Ok(())
        }
        fn activate_tray(
            &mut self,
            request: RequestId,
            id: String,
            activation: TrayActivation,
            x: i32,
            y: i32,
        ) -> Result<(), PlatformError> {
            if self.fail {
                return Err(PlatformError::unavailable("tray not subscribed"));
            }
            self.seen
                .lock()
                .unwrap()
                .push(format!("activate {id} {activation:?} {x} {y} {}", request.get()));
            Ok(())
        }
        fn request_tray_menu(
            &mut self,
            request: RequestId,
            id: String,
            x: i32,
            y: i32,
        ) -> Result<(), PlatformError> {
            if self.fail {
                return Err(PlatformError::unavailable("tray not subscribed"));
            }
            self.seen
                .lock()
                .unwrap()
                .push(format!("menu {id} {x} {y} {}", request.get()));
            Ok(())
        }
    }

    #[allow(clippy::type_complexity)]
    fn tray_platform(
        fail: bool,
    ) -> (Platform, Arc<Mutex<Option<TraySink>>>, Arc<Mutex<Vec<String>>>) {
        let sink = Arc::new(Mutex::new(None));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let keep_sink = sink.clone();
        let keep_seen = seen.clone();
        let wakes = Arc::new(AtomicUsize::new(0));
        let waker = {
            let n = wakes.clone();
            Arc::new(move || {
                n.fetch_add(1, Ordering::Relaxed);
            }) as Arc<dyn Fn() + Send + Sync>
        };
        let backend = TrayBackend { sink, seen, fail };
        let p = Platform::with_backend_factory(waker, Box::new(move || Box::new(backend)));
        (p, keep_sink, keep_seen)
    }

    /// 订阅回执 + 协议线程推送的 Tray 事件原样进主事件队列。
    #[test]
    fn tray_watch_and_events_flow_through_queue() {
        let (p, sink, _) = tray_platform(false);
        let watch = p.watch_tray();
        let evs = wait_events(&p, 1);
        assert!(matches!(&evs[0], PlatformEvent::TrayWatchStarted { id } if *id == watch));

        let mut item = TrayItem::placeholder(":1.5/StatusNotifierItem", ":1.5", "/StatusNotifierItem");
        item.title = "示例".into();
        {
            let mut guard = sink.lock().unwrap();
            let push = guard.as_mut().expect("假后端应已收到 sink");
            push(TrayEvent::ItemAdded { item: item.clone() });
            push(TrayEvent::ItemRemoved { id: item.id.clone() });
        }
        let evs = wait_events(&p, 2);
        assert!(matches!(
            &evs[0],
            PlatformEvent::Tray(TrayEvent::ItemAdded { item: got }) if got.title == "示例"
        ));
        assert!(matches!(
            &evs[1],
            PlatformEvent::Tray(TrayEvent::ItemRemoved { id }) if id == &item.id
        ));
    }

    /// 激活 / 菜单请求交给后端；后端立刻失败时回 RequestFailed（带原请求 id）。
    #[test]
    fn tray_requests_map_success_and_failure() {
        let (p, _, seen) = tray_platform(false);
        let activate = p.activate_tray(":1.5/StatusNotifierItem", TrayActivation::Primary, 3, 4);
        let menu = p.request_tray_menu(":1.5/StatusNotifierItem", 3, 4);
        assert!(p.poll_events().is_empty(), "协议线程回执前不得伪造结果");
        // 请求走服务线程，给有界等待；不拿裸 sleep 当同步。
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while seen.lock().unwrap().len() < 2 {
            assert!(std::time::Instant::now() < deadline, "等待后端收到两条请求超时");
            std::thread::sleep(Duration::from_millis(1));
        }
        let seen = seen.lock().unwrap().clone();
        assert_eq!(seen.len(), 2);
        assert!(seen[0].starts_with("activate"));
        assert!(seen[0].contains(&activate.get().to_string()));
        assert!(seen[1].starts_with("menu"));
        assert!(seen[1].contains(&menu.get().to_string()));

        let (p, _, _) = tray_platform(true);
        let id = p.activate_tray(":1.5/StatusNotifierItem", TrayActivation::Secondary, 0, 0);
        let evs = wait_events(&p, 1);
        assert!(matches!(
            &evs[0],
            PlatformEvent::RequestFailed {
                id: got,
                error: PlatformError::Unavailable { .. }
            } if *got == id
        ));
    }
}
