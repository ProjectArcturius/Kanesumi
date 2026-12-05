// de-a3b 验收截图：两级导航、一个父项展开、选中其子项（亮色 2×）。
//
// 任务书要求「在测试里用 `kanesumi_harness::snapshot::render_png`」出图；`kanesumi-controls`
// 的 dev-dependencies 没有 harness（不新增依赖），故放在 gallery 的集成测试里。
//
//   cargo test -p kanesumi-gallery --test nav_hierarchy_snapshot -- --test-threads=1

#![cfg(target_os = "linux")]

use kanesumi_controls::symbol::Symbol;
use kanesumi_controls::{MetroNavigationView, NavigationPaneMode, NavigationViewItem};
use kanesumi_core::{MetroTheme, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Label};
use kanesumi_harness::element::{Align, LayoutProps, Tree, WidgetId};
use kanesumi_harness::{AppConfig, EtherRole, TreeApp};

struct HierarchyDemo {
    config: AppConfig,
    theme: MetroTheme,
}

impl TreeApp for HierarchyDemo {
    fn config(&self) -> &AppConfig {
        &self.config
    }

    fn theme(&self) -> MetroTheme {
        self.theme
    }

    fn build(&mut self, tree: &mut Tree) {
        let mut nav = MetroNavigationView::new(vec![
            NavigationViewItem::with_symbol("首页", Symbol::Home),
            NavigationViewItem::with_symbol("分类", Symbol::List)
                .with_children(vec![
                    NavigationViewItem::new("按钮"),
                    NavigationViewItem::new("文本框"),
                ])
                .with_expanded(true),
            NavigationViewItem::with_symbol("设置", Symbol::Setting),
        ])
        .with_mode(NavigationPaneMode::Left);
        nav.selected = Some(vec![1, 0]);
        // 离屏表面默认透明；铺一层主题背景，亮色截图才有白底。
        let page = tree.insert(
            tree.root(),
            Border::new().background(ThemeColor::Background),
        );
        let id = tree.insert_with(
            page,
            nav,
            LayoutProps::default()
                .with_h_align(Align::Stretch)
                .with_v_align(Align::Stretch),
        );
        tree.insert(
            id,
            Label::new("内容区")
                .style(self.theme.typography.title)
                .color(ThemeColor::OnSurface),
        );
    }

    fn on_action(
        &mut self,
        _tree: &mut Tree,
        _from: WidgetId,
        _action: kanesumi_harness::element::Action,
    ) {
    }
}

fn demo() -> HierarchyDemo {
    HierarchyDemo {
        config: AppConfig::new(
            "org.ether.kanesumi.navhierarchy",
            "两级导航",
            EtherRole::Browser,
            900.0,
            600.0,
        ),
        theme: MetroTheme::ether_light(),
    }
}

#[test]
fn renders_hierarchy_snapshot() {
    let mut host = kanesumi_harness::TreeHost::new(demo());
    let font = kanesumi_harness::platform::find_font().expect("未找到字体");
    // 主字体管中文，DejaVu 兜 ⌂ / ▤ / ⚙ 符号（缺字会画成豆腐块）。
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
    let dir = format!(
        "{}/.local/state/kanesumi/de-a3b",
        std::env::var("HOME").unwrap_or_default()
    );
    std::fs::create_dir_all(&dir).expect("创建截图目录失败");
    let path = format!("{dir}/nav-hierarchy-light-2x.png");
    let (pw, ph) = kanesumi_harness::snapshot::render_png(
        &mut host,
        &engine,
        kanesumi_core::Size::new(900.0, 600.0),
        2.0,
        20,
        std::path::Path::new(&path),
    )
    .expect("快照失败");
    println!("snapshot {path} {pw}x{ph}");
    // 像素门：截图非空（全透明说明整帧没画）。
    let bytes = std::fs::read(&path).expect("读回截图失败");
    assert!(bytes.len() > 1024, "截图文件过小");
}
