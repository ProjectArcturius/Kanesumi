// 托盘降级（tp-d12）：没有会话总线时必须回 `Unavailable`，不 panic、不阻塞启动。
//
// 本文件只放一条测试：它改进程环境变量指向一个不存在的总线，测试进程内不能与
// 其他用例并行（一个测试文件 = 一个测试进程，进程内只有这一条，故安全）。

use std::sync::Arc;
use std::time::{Duration, Instant};

use kanesumi_platform::{Platform, PlatformError, PlatformEvent};

#[test]
fn missing_session_bus_degrades_to_unavailable() {
    // SAFETY: 本测试二进制只有这一条用例，进程内没有并发读取环境变量的代码。
    unsafe {
        std::env::set_var(
            "DBUS_SESSION_BUS_ADDRESS",
            "unix:path=/nonexistent/kanesumi-tp-d12-bus",
        );
    }
    let waker = Arc::new(|| {}) as Arc<dyn Fn() + Send + Sync>;
    let platform = Platform::new(waker);
    let id = platform.watch_tray();

    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        for event in platform.poll_events() {
            if let PlatformEvent::RequestFailed { id: got, error } = event {
                assert_eq!(got, id, "失败事件应带原请求 id");
                assert!(
                    matches!(error, PlatformError::Unavailable { .. }),
                    "无总线应回 Unavailable，实得 {error:?}"
                );
                return;
            }
        }
        assert!(
            Instant::now() < deadline,
            "无总线时应在有界时间内回 Unavailable（不阻塞启动）"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}
