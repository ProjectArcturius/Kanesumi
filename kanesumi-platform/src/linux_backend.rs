// linux_backend.rs —— 生产后端：懒连接的 zbus 5 阻塞会话总线。
//
// 首次需要总线的服务才连；连不上把首个原因记档，此后所有 D-Bus 服务立刻回
// `Unavailable { reason }`（架构 §5：首次退化写一行诊断，之后同类不刷屏）。
// zbus 阻塞调用缺省 25 s 超时（架构 §5 口径）；带交互的 portal 请求的超时与取消
// 语义在各自任务书里定。

use crate::PlatformError;

/// Linux 生产后端。只在平台服务线程上运行（单线程，无内部锁）。
pub(super) struct LinuxBackend {
    conn: Option<zbus::blocking::Connection>,
    conn_failed: Option<String>,
}

impl LinuxBackend {
    pub(super) fn new() -> Self {
        Self { conn: None, conn_failed: None }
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

impl super::Backend for LinuxBackend {
    fn ping(&mut self, payload: String) -> Result<String, PlatformError> {
        // 示例服务不走总线（测的是请求-事件通路）。真正用总线的服务先 `ensure_conn()?`
        // 再调用 zbus 代理。
        Ok(payload)
    }
}
