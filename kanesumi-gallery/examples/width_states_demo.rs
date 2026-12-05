// width_states_demo —— 窗口宽度三档（dv-1 验收）。
//
// 应用把三档的页边距写成 `WidthStates<f32>`，在 `TreeApp::on_width_class` 里一次性写进树：
// Minimal 12 / Compact 24 / Expanded 56（WinUI Gallery `PageHeaderMargin` 量级，临时值）。
// Expanded 下两个卡片并排，其余单列。
//
// 运行（Linux，任意支持 xdg-shell 的合成器）：
//   cargo run -p kanesumi-gallery --example width_states_demo
// 离屏三档截图：
//   cargo run -p kanesumi-gallery --example width_states_demo -- \
//     --snapshot /tmp/width.png 2

use kanesumi_core::MetroTheme;
use kanesumi_core::sizes::WidthClass;
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{EditCtx, Insets, Tree, WidthStates, WidgetId};
use kanesumi_harness::{AppConfig, EtherRole, TreeApp};

struct Demo {
    config: AppConfig,
    theme: MetroTheme,
    /// 页边距三档。
    paddings: WidthStates<f32>,
    page: Option<WidgetId>,
    cards: Option<WidgetId>,
    status: Option<WidgetId>,
}

impl TreeApp for Demo {
    fn config(&self) -> &AppConfig {
        &self.config
    }

    fn theme(&self) -> MetroTheme {
        self.theme
    }

    fn build(&mut self, tree: &mut Tree) {
        let t = self.theme.typography;
        let page = tree.insert(
            tree.root(),
            Border::new()
                .background(kanesumi_core::ThemeColor::Background)
                .padding(Insets::all(*self.paddings.get(WidthClass::Minimal))),
        );
        let col = tree.insert(page, Stack::column().with_spacing(12.0));
        tree.insert(col, Label::new("窗口宽度三档").style(t.subheader));
        self.status = Some(tree.insert(
            col,
            Label::new("当前档：Minimal · 边距 12 · 单列").color(kanesumi_core::ThemeColor::OnSurfaceVariant),
        ));
        let cards = tree.insert(col, Stack::column().with_spacing(12.0));
        for title in ["第一张卡片", "第二张卡片"] {
            let card = tree.insert(
                cards,
                Border::new()
                    .background(kanesumi_core::ThemeColor::Surface)
                    .padding(Insets::all(16.0)),
            );
            tree.insert(card, Label::new(title));
        }
        self.page = Some(page);
        self.cards = Some(cards);
    }

    fn on_width_class(&mut self, tree: &mut Tree, class: WidthClass) {
        let pad = *self.paddings.get(class);
        let axis = if class == WidthClass::Expanded {
            kanesumi_harness::element::widgets::Axis::Row
        } else {
            kanesumi_harness::element::widgets::Axis::Column
        };
        if let Some(page) = self.page {
            tree.edit::<Border, _>(page, |b: &mut Border, ctx: &mut EditCtx| {
                b.padding = Insets::all(pad);
                ctx.invalidate_measure();
            });
        }
        if let Some(cards) = self.cards {
            tree.edit::<Stack, _>(cards, |s: &mut Stack, ctx: &mut EditCtx| {
                s.axis = axis;
                ctx.invalidate_measure();
            });
        }
        if let Some(status) = self.status {
            tree.edit::<Label, _>(status, |l: &mut Label, ctx: &mut EditCtx| {
                l.text = format!(
                    "当前档：{class:?} · 边距 {pad} · {}",
                    if class == WidthClass::Expanded { "双列" } else { "单列" }
                );
                ctx.invalidate_measure();
            });
        }
    }

    fn on_action(&mut self, _tree: &mut Tree, _from: WidgetId, _action: kanesumi_harness::element::Action) {}
}

fn demo() -> Demo {
    Demo {
        config: AppConfig::new(
            "org.ether.kanesumi.widthstates",
            "宽度三档",
            EtherRole::Browser,
            600.0,
            480.0,
        ),
        theme: MetroTheme::ether_light(),
        paddings: WidthStates::new(12.0, 24.0, 56.0),
        page: None,
        cards: None,
        status: None,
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
        for (w, h, tag) in [(600.0, 420.0, "600"), (800.0, 420.0, "800"), (1200.0, 420.0, "1200")] {
            let path = format!("{out}-{tag}.png");
            let (pw, ph) = kanesumi_harness::snapshot::render_png(
                &mut host,
                &engine,
                kanesumi_core::Size::new(w, h),
                scale,
                3,
                std::path::Path::new(&path),
            )
            .expect("快照失败");
            println!("snapshot {path} {pw}x{ph} width={w}");
        }
        return;
    }
    kanesumi_harness::platform::run(Box::leak(Box::new(host)));
}

#[cfg(not(target_os = "linux"))]
fn main() {
    println!("width_states_demo 需要 Linux Wayland 会话。");
}
