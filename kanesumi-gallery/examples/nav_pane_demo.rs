// nav_pane_demo —— de-a3 验收截图：`Auto` 三档下的 NavigationView 完整形态。
//
// 一屏含 ItemHeader / Separator / `PaneSearch` 槽（AutoSuggestBox）/ Settings（默认 true），
// 在 1200 / 800 / 500 宽分别渲染，档位应为 Left 展开 / LeftCompact 收起 / LeftMinimal 收起。
//
// 离屏（默认写 `~/.local/state/kanesumi/de-a3/`）：
//   cargo run -p kanesumi-gallery --example nav_pane_demo -- --snapshot ~/.local/state/kanesumi/de-a3/nav 2
// 不带 `--snapshot` 则按普通 GUI 应用运行（Linux Wayland）。

use kanesumi_controls::{
    MetroAutoSuggestBox, MetroNavigationView, NavigationViewItem, NavigationPaneMode,
};
use kanesumi_core::{MetroTheme, ThemeColor};
use kanesumi_harness::element::widgets::Label;
use kanesumi_harness::element::{Align, LayoutProps, LayoutRole, Tree, WidgetId};
use kanesumi_harness::{AppConfig, EtherRole, TreeApp};

struct NavDemo {
    config: AppConfig,
    theme: MetroTheme,
}

impl TreeApp for NavDemo {
    fn config(&self) -> &AppConfig {
        &self.config
    }

    fn theme(&self) -> MetroTheme {
        self.theme
    }

    fn build(&mut self, tree: &mut Tree) {
        let nav = tree.insert(
            tree.root(),
            MetroNavigationView::new(vec![
                NavigationViewItem::header("我的音乐"),
                NavigationViewItem::with_icon("歌曲", "♪"),
                NavigationViewItem::with_icon("专辑", "▣"),
                NavigationViewItem::separator(),
                NavigationViewItem::header("收藏"),
                NavigationViewItem::with_icon("最近播放", "◷"),
            ]),
        );
        tree.insert_with(
            nav,
            MetroAutoSuggestBox::with_placeholder("搜索"),
            LayoutProps::default().in_role(LayoutRole::PaneSearch),
        );
        let page = tree.insert_with(
            nav,
            Label::new("内容区")
                .style(self.theme.typography.title)
                .color(ThemeColor::OnSurface),
            LayoutProps::default()
                .with_h_align(Align::Start)
                .with_v_align(Align::Start),
        );
        let _ = page;
        tree.insert(nav, Label::new("NavigationView · Auto 三档").color(ThemeColor::OnSurfaceVariant));
    }

    fn on_action(
        &mut self,
        _tree: &mut Tree,
        _from: WidgetId,
        _action: kanesumi_harness::element::Action,
    ) {
    }
}

fn demo() -> NavDemo {
    NavDemo {
        config: AppConfig::new(
            "org.ether.kanesumi.navdemo",
            "NavigationView",
            EtherRole::Browser,
            1200.0,
            720.0,
        ),
        theme: MetroTheme::ether_dark(),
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
        // 主字体管中文，DejaVu 兜 ♪ / ▣ / ◷ / ⚙ 这类符号（缺字会画成豆腐块）。
        let engine = {
            let primary = kanesumi_canvas::text::FontSource {
                path: font.into(),
                collection_tag: None,
            };
            let fallback = std::path::Path::new("/usr/share/fonts/TTF/DejaVuSans.ttf");
            if fallback.exists() {
                let extra = kanesumi_canvas::text::FontSource {
                    path: fallback.into(),
                    collection_tag: None,
                };
                kanesumi_canvas::text::TextEngine::load_stack(&primary, &[extra])
                    .expect("字体栈加载失败")
            } else {
                kanesumi_canvas::text::TextEngine::load_stack(&primary, &[])
                    .expect("字体加载失败")
            }
        };
        for (w, tag, expect) in [
            (1200.0, "1200", NavigationPaneMode::Left),
            (800.0, "800", NavigationPaneMode::LeftCompact),
            (500.0, "500", NavigationPaneMode::LeftMinimal),
        ] {
            let path = format!("{out}-{tag}.png");
            let (pw, ph) = kanesumi_harness::snapshot::render_png(
                &mut host,
                &engine,
                kanesumi_core::Size::new(w, 720.0),
                scale,
                // 跨档切换走 250 ms 展开/收窄动画；40 帧（≈0.67 s）确保截图是稳态。
                40,
                std::path::Path::new(&path),
            )
            .expect("快照失败");
            println!("snapshot {path} {pw}x{ph} width={w} expect={expect:?}");
        }
        return;
    }
    kanesumi_harness::platform::run(Box::leak(Box::new(host)));
}

#[cfg(not(target_os = "linux"))]
fn main() {
    println!("nav_pane_demo 需要 Linux Wayland 会话。");
}
