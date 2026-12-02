// portal —— 门户文件选择 / 打开 URI 手工验收（tp-b6）。
//
//   cargo run -p kanesumi-gallery --example portal -- open
//   cargo run -p kanesumi-gallery --example portal -- save
//   cargo run -p kanesumi-gallery --example portal -- uri https://example.com
//
// 会真的弹系统文件选择框 / 打开默认浏览器；只用于人工验收。

use std::sync::Arc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use kanesumi_platform::Platform;
use kanesumi_platform::portal::{FileDialogOptions, FileFilter, OpenUriOptions};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(String::as_str).unwrap_or("open");
    let (tx, _rx) = mpsc::channel::<()>();
    let waker = Arc::new(move || {
        let _ = tx.send(());
    });
    let platform = Platform::new(waker);

    let request = match mode {
        "open" => platform.open_file(
            FileDialogOptions::new()
                .with_title("选择一个文件")
                .with_filter(FileFilter::new("图片").with_glob("*.png").with_mime("image/png"))
                .with_filter(FileFilter::new("全部")),
        ),
        "save" => platform.save_file(
            FileDialogOptions::new()
                .with_title("保存文件")
                .with_suggested_name("kanesumi.txt"),
        ),
        "uri" => {
            let uri = args.get(2).cloned().unwrap_or_else(|| "https://example.com".into());
            platform.open_uri(uri, OpenUriOptions::new())
        }
        other => {
            eprintln!("未知模式 {other}（open / save / uri <url>）");
            return;
        }
    };
    println!("已发请求 {request:?}，等待结果…");

    let deadline = Instant::now() + Duration::from_secs(120);
    while Instant::now() < deadline {
        let events = platform.poll_events();
        if events.is_empty() {
            std::thread::sleep(Duration::from_millis(50));
            continue;
        }
        for event in events {
            println!("事件：{event:?}");
            match event {
                kanesumi_platform::PlatformEvent::FileChosen { .. }
                | kanesumi_platform::PlatformEvent::UriOpened { .. }
                | kanesumi_platform::PlatformEvent::RequestFailed { .. } => return,
                _ => {}
            }
        }
    }
    println!("120 s 内没有结果（可能仍在等用户操作）。");
}
