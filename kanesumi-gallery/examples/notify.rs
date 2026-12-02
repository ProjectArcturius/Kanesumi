// notify —— 系统通知客户端手工验收（tp-b7）。
//
// 发一条带两个动作的通知，打印服务端能力与事件；收到 Shown 后自动关闭，
// 等 Closed 事件退出（也可在桌面上点动作）。
// 需要会话总线与通知服务（Ether 合成器、GNOME、KDE 均可）。
//
//   cargo run -p kanesumi-gallery --example notify
//
// 这不是自动化测试：它会真的弹一条系统通知。

use std::sync::Arc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use kanesumi_platform::Platform;
use kanesumi_platform::notify::{Notification, Urgency};

fn main() {
    let (tx, _rx) = mpsc::channel::<()>();
    let waker = Arc::new(move || {
        let _ = tx.send(());
    });
    let platform = Platform::new(waker);

    platform.watch_notifications();
    platform.notification_capabilities();
    let sent = platform.notify(
        Notification::new("Kanesumi 通知测试")
            .with_app_name("Kanesumi")
            .with_body("点「打开」或「关闭」看动作事件；不点则等服务端超时。")
            .with_icon("dialog-information")
            .with_action("open", "打开")
            .with_action("dismiss", "关闭")
            .with_urgency(Urgency::Normal)
            .with_timeout_ms(10_000),
    );
    println!("已发请求 {sent:?}，等待事件…");

    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        let events = platform.poll_events();
        if events.is_empty() {
            std::thread::sleep(Duration::from_millis(50));
            continue;
        }
        for event in events {
            println!("事件：{event:?}");
            match event {
                kanesumi_platform::PlatformEvent::NotificationShown { server_id, .. } => {
                    // 自动走一次关闭路径：验证 CloseNotification 与 Closed 信号筛选。
                    platform.close_notification(server_id);
                }
                kanesumi_platform::PlatformEvent::NotificationCapabilities { .. } => {}
                kanesumi_platform::PlatformEvent::NotificationAction { .. }
                | kanesumi_platform::PlatformEvent::NotificationClosed { .. } => return,
                kanesumi_platform::PlatformEvent::RequestFailed { error, .. } => {
                    eprintln!("通知失败：{error}");
                    return;
                }
                _ => {}
            }
        }
    }
    println!("30 s 内没有收到动作 / 关闭事件（服务端可能未发信号）。");
}
