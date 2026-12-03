// portal —— 门户文件选择 / 打开 URI 手工验收（tp-b6 / tp-b6b）。
//
//   cargo run -p kanesumi-gallery --example portal -- open
//   cargo run -p kanesumi-gallery --example portal -- save
//   cargo run -p kanesumi-gallery --example portal -- uri https://example.com
//   cargo run -p kanesumi-gallery --example portal -- window [open|save|uri|cancel]
//
// `open` / `save` / `uri` 不建窗口：只验证请求-事件通路，父窗口为空串。
// `window` 走真实外壳（`TreeHost` + `platform::run`）：主表面经 xdg-foreign 导出，
// 平台服务把 `parent_window = "wayland:<handle>"` 填进门户请求，窗口出现后自动弹框
// （`cancel` 在 1 s 后调 `Platform::cancel`，验收取消路径）。结果打到 stdout 后自行退出。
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
    if mode == "window" {
        run_window(&args);
        return;
    }
    run_cli(mode, &args);
}

/// 不建窗口的请求-事件通路验收（父窗口由系统决定，通常是空串）。
fn run_cli(mode: &str, args: &[String]) {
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
            eprintln!("未知模式 {other}（open / save / uri <url> / window [open|save|uri|cancel]）");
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

/// 真机会话验收：窗口 → 外壳导出父窗口 → 自动发门户请求 → 打结果 → 退出。
#[cfg(target_os = "linux")]
fn run_window(args: &[String]) {
    use kanesumi_core::{MetroTheme, ThemeColor};
    use kanesumi_harness::element::widgets::{Border, Label, Stack};
    use kanesumi_harness::element::{Action, Insets, Tree, WidgetId};
    use kanesumi_harness::{AppConfig, EtherRole, TreeApp, TreeHost};

    /// 窗口出现后等外壳导出的上限：xdg-foreign 的 handle 事件通常一两帧就到。
    const EXPORT_WAIT: Duration = Duration::from_secs(5);
    /// `cancel` 模式下发出请求后多久调 `Platform::cancel`。
    const CANCEL_AFTER: Duration = Duration::from_secs(1);

    struct PortalWindow {
        config: AppConfig,
        platform: Option<Platform>,
        request: Option<kanesumi_platform::RequestId>,
        started: Instant,
        sent_at: Option<Instant>,
        cancelled: bool,
        done: bool,
        mode: &'static str,
        uri: String,
    }

    impl TreeApp for PortalWindow {
        fn config(&self) -> &AppConfig {
            &self.config
        }

        fn theme(&self) -> MetroTheme {
            MetroTheme::ether_dark()
        }

        fn build(&mut self, tree: &mut Tree) {
            let page = tree.insert(
                tree.root(),
                Border::new()
                    .background(ThemeColor::Background)
                    .padding(Insets::all(16.0)),
            );
            let col = tree.insert(page, Stack::column().with_spacing(8.0));
            tree.insert(col, Label::new("门户父窗口验收"));
            tree.insert(
                col,
                Label::new(format!("模式 {mode}：窗口出现后自动发请求，结果打到 stdout 后退出。", mode = self.mode)),
            );
        }

        fn on_action(&mut self, _tree: &mut Tree, _from: WidgetId, _action: Action) {}

        fn set_platform(&mut self, platform: Platform) {
            self.platform = Some(platform);
        }

        fn tick(&mut self, _tree: &mut Tree, _dt: f64) {
            if self.done {
                return;
            }
            let Some(platform) = self.platform.as_ref() else { return };
            if self.request.is_none() {
                // 等外壳把主表面导出（handle 经进程默认值到达）；合成器不支持时等到超时，
                // 那就按「不挂父窗口」继续 —— 正是降级路径。
                let exported = kanesumi_platform::portal::default_parent_window();
                if exported.is_none() && self.started.elapsed() < EXPORT_WAIT {
                    return;
                }
                println!("父窗口 = {exported:?}");
                let request = match self.mode {
                    "save" => platform.save_file(
                        FileDialogOptions::new()
                            .with_title("保存文件（父窗口验收）")
                            .with_suggested_name("kanesumi.txt")
                            // 顺带验收 `current_folder` 的 `ay` 序列化（门户按路径字节解）。
                            .with_current_folder("/tmp"),
                    ),
                    "uri" => platform.open_uri(self.uri.clone(), OpenUriOptions::new()),
                    _ => platform.open_file(
                        FileDialogOptions::new()
                            .with_title("选择一个文件（父窗口验收）")
                            // 过滤器必须带规则：只有名字的空过滤器会被 KDE 门户拒绝。
                            .with_filter(FileFilter::new("全部").with_glob("*")),
                    ),
                };
                println!("已发请求 {request:?}");
                self.request = Some(request);
                self.sent_at = Some(Instant::now());
                return;
            }
            // `cancel` 模式：请求仍在等待时主动取消，验收 `Err(Cancelled)` 路径。
            if self.mode == "cancel"
                && !self.cancelled
                && self.sent_at.is_some_and(|t| t.elapsed() >= CANCEL_AFTER)
                && let Some(id) = self.request
            {
                println!("调用 Platform::cancel({id:?})");
                platform.cancel(id);
                self.cancelled = true;
            }
        }

        fn on_platform_event(
            &mut self,
            _tree: &mut Tree,
            event: kanesumi_platform::PlatformEvent,
        ) {
            match &event {
                kanesumi_platform::PlatformEvent::FileChosen { .. }
                | kanesumi_platform::PlatformEvent::UriOpened { .. } => {
                    println!("事件：{event:?}");
                    self.done = true;
                }
                kanesumi_platform::PlatformEvent::RequestFailed { .. } => {
                    println!("事件：{event:?}");
                    self.done = true;
                }
                _ => {}
            }
        }

        fn should_close(&self) -> bool {
            self.done
        }

        fn window_title(&self) -> Option<String> {
            Some("门户父窗口验收".into())
        }
    }

    let mode: &'static str = match args.get(2).map(String::as_str).unwrap_or("open") {
        "open" => "open",
        "save" => "save",
        "uri" => "uri",
        "cancel" => "cancel",
        other => {
            eprintln!("未知窗口模式 {other}（open / save / uri / cancel）");
            return;
        }
    };
    let app = PortalWindow {
        config: AppConfig::new(
            "org.ether.kanesumi.portal",
            "门户父窗口验收",
            EtherRole::Browser,
            460.0,
            180.0,
        ),
        platform: None,
        request: None,
        started: Instant::now(),
        sent_at: None,
        cancelled: false,
        done: false,
        mode,
        uri: args.get(3).cloned().unwrap_or_else(|| "https://example.com".into()),
    };
    let mut host = TreeHost::new(app);
    // 建平台服务（连会话总线、读一次外观）；结果是本示例的一部分，不是附加演示。
    host.enable_platform();
    kanesumi_harness::platform::run(Box::leak(Box::new(host)));
}

#[cfg(not(target_os = "linux"))]
fn run_window(_args: &[String]) {
    eprintln!("window 模式需要 Linux Wayland 会话（xdg-foreign + xdg-desktop-portal）。");
}
