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
