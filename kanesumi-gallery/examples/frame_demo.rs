// frame_demo —— MetroFrame 三页互跳 + 返回（dm-1 验收）。
//
// 运行（Linux Wayland）：
//   cargo run -p kanesumi-gallery --example frame_demo
// 离屏快照：
//   cargo run -p kanesumi-gallery --example frame_demo -- --snapshot /tmp/frame.png 2
//
// 转场是图层动画：只有在支持 `ether_composition_v1` 的合成器（Ether）上才看得到；
// sway 等无图层协议的合成器按 `layers.rs` 的降级规则直接到终值。

use kanesumi_controls::{
    ButtonClicked, MetroButton, MetroFrame, NavigationTransition, PageFactory, navigate,
};
use kanesumi_core::{MetroTheme, Size, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{Action, Insets, Key, Modifiers, Tree, WidgetId};
use kanesumi_harness::{AppConfig, EtherRole, TreeApp};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    A,
    B,
    C,
}

impl Page {
    fn next(self) -> Self {
        match self {
            Page::A => Page::B,
            Page::B => Page::C,
            Page::C => Page::A,
        }
    }

    fn title(self) -> &'static str {
        match self {
            Page::A => "第一页",
            Page::B => "第二页",
            Page::C => "第三页",
        }
    }

    fn transition(self) -> NavigationTransition {
        match self {
            Page::A => NavigationTransition::Entrance,
            Page::B => NavigationTransition::DrillIn,
            Page::C => NavigationTransition::SlideFromRight,
        }
    }
}

struct Factory;

impl PageFactory<Page> for Factory {
    fn build(&mut self, key: &Page, tree: &mut Tree, host: WidgetId) -> WidgetId {
        let root = tree.insert(
            host,
            Border::new()
                .background(ThemeColor::Background)
                .padding(Insets::all(24.0)),
        );
        let col = tree.insert(root, Stack::column().with_spacing(12.0));
        tree.insert(col, Label::new(key.title()));
        tree.insert(
            col,
            Label::new("点「下一页」前进；按 Esc / Backspace 返回。").color(ThemeColor::OnSurfaceVariant),
        );
        tree.insert(col, MetroButton::accent("下一页"));
        root
    }

    fn title(&self, key: &Page) -> String {
        key.title().into()
    }
}

struct Demo {
    config: AppConfig,
    theme: MetroTheme,
    frame: Option<WidgetId>,
}

impl TreeApp for Demo {
    fn config(&self) -> &AppConfig {
        &self.config
    }

    fn theme(&self) -> MetroTheme {
        self.theme
    }

    fn build(&mut self, tree: &mut Tree) {
        let frame = tree.insert(tree.root(), MetroFrame::new(Factory));
        self.frame = Some(frame);
        // 首屏不播转场：无图层协议的合成器 / 离屏快照也能直接看到页面。
        navigate(tree, frame, Page::A, NavigationTransition::Suppress);
    }

    fn on_action(&mut self, tree: &mut Tree, _from: WidgetId, action: Action) {
        if action.is::<ButtonClicked>()
            && let Some(frame) = self.frame
            && let Some(&current) = tree
                .get::<MetroFrame<Page>>(frame)
                .and_then(|f| f.current())
        {
            let next = current.next();
            navigate(tree, frame, next, next.transition());
        }
    }

    fn on_key(&mut self, tree: &mut Tree, key: Key, _modifiers: Modifiers) -> bool {
        if matches!(key, Key::Escape | Key::Backspace)
            && let Some(frame) = self.frame
        {
            kanesumi_controls::go_back::<Page>(tree, frame);
            return true;
        }
        false
    }
}

fn demo() -> Demo {
    Demo {
        config: AppConfig::new(
            "org.ether.kanesumi.framedemo",
            "Frame 导航",
            EtherRole::Browser,
            640.0,
            420.0,
        ),
        theme: MetroTheme::ether_light(),
        frame: None,
    }
}

#[cfg(target_os = "linux")]
fn main() {
    let mut host = kanesumi_harness::TreeHost::new(demo());
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--snapshot") {
        let out = args.get(i + 1).expect("--snapshot 需要输出路径");
        let scale = args.get(i + 2).and_then(|s| s.parse().ok()).unwrap_or(2.0);
        let font = kanesumi_harness::platform::find_font().expect("未找到字体");
        let engine = kanesumi_canvas::text::TextEngine::load(&font).expect("字体加载失败");
        let (w, h) = kanesumi_harness::snapshot::render_png(
            &mut host,
            &engine,
            Size::new(640.0, 420.0),
            scale,
            3,
            std::path::Path::new(out),
        )
        .expect("快照失败");
        println!("snapshot {out} {w}x{h}");
        return;
    }
    kanesumi_harness::platform::run(Box::leak(Box::new(host)));
}

#[cfg(not(target_os = "linux"))]
fn main() {
    println!("frame_demo 需要 Linux Wayland 会话。");
}
