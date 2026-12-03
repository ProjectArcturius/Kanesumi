// selection —— 剪贴板 / 主选区的选择事件与按 MIME 读取入口（tp-b1b）。
//
// 分层理由（参 docs/third_party/ARCHITECTURE.md §1/§6）：
// - Wayland 的 `wl_data_device` / `zwp_primary_selection_v1` 归窗口壳（harness），
//   `kanesumi-platform` 不碰协议 —— 故这里只定义**契约**：[`SelectionKind`]、
//   `PlatformEvent::SelectionChanged` / `PlatformEvent::SelectionData`，
//   以及外壳注册「按 MIME 读」实现的接入点 [`set_reader`]。
// - 应用侧统一走「句柄 + 事件」：`Platform::read_selection` 返回 `RequestId`，
//   数据以 `SelectionData` 事件回来；不提供同步阻塞读（架构 §4）。
// - 读实现由外壳注册，进程内 last-wins —— 同一先例见 `settings_store::event_sink` 与
//   `portal::default_parent_window`（一个进程只有一个主表面与一个平台服务）。

use std::sync::{Arc, Mutex, OnceLock};

use crate::RequestId;

/// 选择区种类：系统剪贴板（Ctrl+C）与 Linux 主选区（选中即复制 / 中键粘贴）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SelectionKind {
    /// 系统剪贴板（`wl_data_device`）。
    Clipboard,
    /// 主选区（`zwp_primary_selection_v1`）。
    Primary,
}

type Reader = Arc<dyn Fn(RequestId, SelectionKind, String) -> bool + Send + Sync>;

/// 注册读取实现（外壳在建立 Wayland 连接时调用；last-wins）。
///
/// 返回 `false` 表示「这次没接住」（外壳已退出 / 尚无选择源），平台随即以
/// `Unavailable` 结束该请求，不让应用无限等待。
///
/// 外壳注入点，应用不应调用（`#[doc(hidden)]`：只给外壳注册读取实现用）。
#[doc(hidden)]
pub fn set_reader(reader: impl Fn(RequestId, SelectionKind, String) -> bool + Send + Sync + 'static) {
    if let Ok(mut slot) = reader_slot().lock() {
        *slot = Some(Arc::new(reader));
    }
}

/// 清掉读取实现（外壳退出时调用；没有它时 `read_selection` 立刻回 `Unavailable`）。
///
/// 外壳注入点，应用不应调用（`#[doc(hidden)]`：与 `set_reader` 成对）。
#[doc(hidden)]
pub fn clear_reader() {
    if let Ok(mut slot) = reader_slot().lock() {
        *slot = None;
    }
}

/// 把一次读取请求交给已注册的外壳实现。返回 false = 没有实现 / 实现未接住。
pub(crate) fn dispatch_read(id: RequestId, selection: SelectionKind, mime: String) -> bool {
    let reader = reader_slot().lock().ok().and_then(|slot| slot.clone());
    reader.is_some_and(|reader| reader(id, selection, mime))
}

fn reader_slot() -> &'static Mutex<Option<Reader>> {
    static SLOT: OnceLock<Mutex<Option<Reader>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}
