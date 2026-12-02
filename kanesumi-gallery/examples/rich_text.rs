// rich_text —— 富文本块演示（P2 / tp-c3、tp-c3b）。
//
// 不写坐标：整页由 Stack + Border 排版；富文本块内部的多 run 换行由 canvas 统一处理。
// 链接点击发 `LinkActivated`，应用自己映射动作（这里把 id 写进状态行）。
// 第四张卡覆盖四种行内样式：斜体、删除线、背景高亮、行内代码。
// 第二张卡同时演示选区（tp-c3c）：预选一段跨 run、跨视觉行的文字看高亮切片。
//
// 运行（Linux，任意支持 xdg-shell 的合成器）：
//   cargo run -p kanesumi-gallery --example rich_text
// 出快照 PNG（任意平台，CPU 光栅）：
//   cargo run -p kanesumi-gallery --example rich_text -- --snapshot out.png 1
// 出 CanvasV2 离屏 PNG（Linux，要 GPU；同一段场景、同一字体引擎）：
//   cargo run -p kanesumi-gallery --example rich_text -- --canvas-v2 out.png 1

use kanesumi_controls::{LinkActivated, MetroRichTextBlock};
use kanesumi_core::{MetroTheme, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{Action, Insets, Tree, WidgetId};
use kanesumi_harness::{AppConfig, EtherRole, TreeApp};

const PAGE_W: f32 = 640.0;
const PAGE_H: f32 = 560.0;

struct RichTextPage {
    config: AppConfig,
    theme: MetroTheme,
    last_link: Option<u32>,
    status: Option<WidgetId>,
}

impl RichTextPage {
    fn new() -> Self {
        Self {
            config: AppConfig::new(
                "org.ether.kanesumi.rich-text",
                "富文本",
                EtherRole::Browser,
                PAGE_W,
                PAGE_H,
            ),
            theme: MetroTheme::ether_dark(),
            last_link: None,
            status: None,
        }
    }
}

impl TreeApp for RichTextPage {
    fn config(&self) -> &AppConfig {
        &self.config
    }

    fn theme(&self) -> MetroTheme {
        self.theme
    }

    fn build(&mut self, tree: &mut Tree) {
        let colors = self.theme.colors;
        let type_ = self.theme.typography;
        let page = tree.insert(
            tree.root(),
            Border::new()
                .background(ThemeColor::Background)
                .padding(Insets::all(24.0)),
        );
        let col = tree.insert(page, Stack::column().with_spacing(16.0));
        tree.insert(col, Label::new("富文本块").style(type_.title));

        // 卡片 1：同段混排 + 链接。
        let card = tree.insert(
            col,
            Border::new()
                .background(ThemeColor::Surface)
                .padding(Insets::all(16.0)),
        );
        tree.insert(
            card,
            MetroRichTextBlock::new(vec![
                kanesumi_canvas::TextRun::new(
                    "Kanesumi 富文本：",
                    type_.body,
                    colors.on_surface,
                ),
                kanesumi_canvas::TextRun::new(
                    "同一段落里可以混用字号、字重与颜色",
                    type_.subtitle,
                    colors.primary,
                ),
                kanesumi_canvas::TextRun::new(
                    "，链接会带下划线并且可以点击。",
                    type_.body,
                    colors.on_surface,
                ),
            ]),
        );

        // 卡片 2：换行 + 链接，并演示跨 run / 跨行的选区（tp-c3c）。
        // 预选一段：缺省不选——快照只是把「开启选区后长这样」拍下来，不是控件默认态。
        let card2 = tree.insert(
            col,
            Border::new()
                .background(ThemeColor::Surface)
                .padding(Insets::all(16.0)),
        );
        let runs = vec![
            kanesumi_canvas::TextRun::new(
                "换行由排版器统一处理：CJK 逐字可断，西文按词换行，",
                type_.body,
                colors.on_surface,
            ),
            kanesumi_canvas::TextRun::new(
                "a long english word stays together",
                type_.body,
                colors.on_surface_variant,
            ),
            kanesumi_canvas::TextRun::new(
                "。点这里看链接动作：",
                type_.body,
                colors.on_surface,
            ),
            kanesumi_canvas::TextRun::new("示例链接", type_.body, colors.primary)
                .with_link(42),
        ];
        let total: usize = runs.iter().map(|r| r.text.chars().count()).sum();
        tree.insert(
            card2,
            MetroRichTextBlock::new(runs)
                .with_selectable(true)
                .with_selection(6, total - 2),
        );

        // 卡片 3：两行截断 + 省略号。
        let card3 = tree.insert(
            col,
            Border::new()
                .background(ThemeColor::Surface)
                .padding(Insets::all(16.0)),
        );
        tree.insert(
            card3,
            MetroRichTextBlock::new(vec![kanesumi_canvas::TextRun::new(
                "最多两行：这段文字故意写得很长，用来说明超出 max_lines 后会在末尾加省略号，\
                 而不是把最后一行硬裁成半个字。富文本与纯文本共用同一条省略规则；\
                 再补一句确保真的越过两行，这样省略号才会出现。",
                type_.body,
                colors.on_surface,
            )])
            .with_max_lines(2)
                .with_overflow(kanesumi_canvas::TextOverflow::Ellipsis),
        );

        // 卡片 4：四种行内样式同时在场（斜体 / 删除线 / 高亮 / 行内代码）。
        let card4 = tree.insert(
            col,
            Border::new()
                .background(ThemeColor::Surface)
                .padding(Insets::all(16.0)),
        );
        tree.insert(
            card4,
            MetroRichTextBlock::new(vec![
                kanesumi_canvas::TextRun::new("行内样式：", type_.body, colors.on_surface),
                kanesumi_canvas::TextRun::new("斜体文字", type_.body, colors.primary)
                    .with_italic(true),
                kanesumi_canvas::TextRun::new("，", type_.body, colors.on_surface),
                kanesumi_canvas::TextRun::new("删除线", type_.body, colors.on_surface)
                    .with_strikethrough(true),
                kanesumi_canvas::TextRun::new("，", type_.body, colors.on_surface),
                kanesumi_canvas::TextRun::new("背景高亮", type_.body, colors.on_surface)
                    .with_highlight(colors.primary.with_alpha(0.22)),
                kanesumi_canvas::TextRun::new("，以及行内代码 ", type_.body, colors.on_surface),
                kanesumi_canvas::TextRun::new("let x = 1;", type_.body, colors.on_surface)
                    .with_code(true),
                kanesumi_canvas::TextRun::new(
                    "。换行时高亮与代码底色按视觉行断开，不会盖到相邻行。",
                    type_.body,
                    colors.on_surface,
                ),
            ]),
        );

        self.status = Some(tree.insert(
            col,
            Label::new(match self.last_link {
                Some(id) => format!("最近点击的链接：{id}"),
                None => "尚未点击链接".to_string(),
            })
            .color(ThemeColor::OnSurfaceVariant),
        ));
    }

    fn on_action(&mut self, tree: &mut Tree, _from: WidgetId, action: Action) {
        if let Some(LinkActivated(id)) = action.downcast_ref::<LinkActivated>() {
            self.last_link = Some(*id);
            if let Some(status) = self.status {
                tree.edit::<Label, _>(status, |l, _| {
                    l.text = format!("最近点击的链接：{id}");
                });
            }
        }
    }
}

#[cfg(target_os = "linux")]
#[allow(deprecated)] // 快照 / 离屏分支沿用 App 逐帧接口（与 harness::snapshot 同构）。
fn main() {
    let app = RichTextPage::new();
    let mut host = kanesumi_harness::TreeHost::new(app);
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--snapshot") {
        let out = args.get(i + 1).expect("--snapshot 需要输出路径");
        let scale = args.get(i + 2).and_then(|s| s.parse().ok()).unwrap_or(1.0);
        let font = kanesumi_harness::platform::find_font().expect("未找到字体");
        let engine = kanesumi_canvas::text::TextEngine::load(&font).expect("字体加载失败");
        let (w, h) = kanesumi_harness::snapshot::render_png(
            &mut host,
            &engine,
            kanesumi_core::Size::new(PAGE_W, PAGE_H),
            scale,
            3,
            std::path::Path::new(out),
        )
        .expect("快照失败");
        println!("snapshot {out} {w}x{h} font={}", font.display());
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "--canvas-v2") {
        use kanesumi_harness::App as _;
        let out = args.get(i + 1).expect("--canvas-v2 需要输出路径");
        let scale = args.get(i + 2).and_then(|s| s.parse().ok()).unwrap_or(1.0);
        let font = kanesumi_harness::platform::find_font().expect("未找到字体");
        let engine = kanesumi_canvas::text::TextEngine::load(&font).expect("字体加载失败");
        // 与快照同构：多帧推进后取整条场景（CanvasV2 的布局缓存只影响重排，不改像素）。
        let mut scene = kanesumi_canvas::Scene::default();
        for _ in 0..3 {
            host.advance_clock(1.0 / 60.0);
            host.update(1.0 / 60.0);
            host.render_into(&engine, kanesumi_core::Size::new(PAGE_W, PAGE_H), &mut scene);
        }
        let ctx = kanesumi_harness::render::GpuContext::headless().expect("无头 GPU 上下文");
        let mut canvas =
            kanesumi_harness::canvas_v2::CoreCanvasV2::offscreen(ctx, PAGE_W, PAGE_H, scale)
                .expect("离屏画布创建失败");
        canvas.render(&engine, &scene);
        let rgba = canvas.read_back();
        let (w, h) = canvas.physical_size();
        let pixmap = resvg::tiny_skia::Pixmap::from_vec(
            rgba,
            resvg::tiny_skia::IntSize::from_wh(w, h).expect("尺寸为零"),
        )
        .expect("像素缓冲尺寸不符");
        pixmap.save_png(out).expect("写 PNG 失败");
        println!("canvas-v2 snapshot {out} {w}x{h} font={}", font.display());
        return;
    }
    host.enable_platform();
    kanesumi_harness::platform::run(Box::leak(Box::new(host)));
}

#[cfg(not(target_os = "linux"))]
fn main() {
    let _ = RichTextPage::new();
    println!("rich_text 实时窗口需要 Linux Wayland 会话；用 --snapshot <out.png> [scale] 出图。");
}
