// raster-kanesumi-ref —— tp-c4 文字栅格对拍的 Kanesumi 参照程序。
//
// 只用于对拍：同一段文字、同一字号、纯黑白底，与 GTK4 `GtkLabel` / Qt6 `QLabel`
// 在同一个无头合成器里铺满输出后截屏比较。不进 workspace、不改产品代码。
//
// 字号单位：Kanesumi 的 `TextStyle::size` 是逻辑像素；调用方把 pt 按 96 dpi
// 换算成 px（pt × 96 / 72），这样与 GTK/Qt 的 pt 字号在同一 DPI 下等价。
//
// 拿不到 hinting/亚像素选项是有意的：Kanesumi 走 `ab_glyph_rasterizer` 的
// 灰度覆盖率光栅，不接 fontconfig 的 hinting / subpixel / lcdfilter。
// 这条不是配置项，是渲染路径本身；报告里按代码事实记录。

use kanesumi_core::{Color, FontWeight, MetroTheme, TextStyle};
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{Action, Insets, Tree, WidgetId};
use kanesumi_harness::{AppConfig, EtherRole, TreeApp};

const ZH: &str = "跨桌面字体栅格质量对拍";
const EN: &str = "Quick brown fox jumps over 13 lazy dogs.";
const SIZES_PT: [f32; 5] = [9.0, 10.5, 12.0, 15.0, 20.0];

fn px(pt: f32) -> f32 {
    pt * 96.0 / 72.0
}

struct RasterPage {
    config: AppConfig,
    theme: MetroTheme,
}

impl RasterPage {
    fn new() -> Self {
        Self {
            config: AppConfig::new(
                "raster-kanesumi",
                "raster-kanesumi",
                EtherRole::Browser,
                1000.0,
                760.0,
            ),
            theme: MetroTheme::ether_light(),
        }
    }
}

impl TreeApp for RasterPage {
    fn config(&self) -> &AppConfig {
        &self.config
    }

    fn theme(&self) -> MetroTheme {
        self.theme
    }

    fn build(&mut self, tree: &mut Tree) {
        // 纯白底 + 纯黑字：对拍不继承主题色，避免把配色差算进字形差。
        let page = tree.insert(
            tree.root(),
            Border::new()
                .background(Color::WHITE)
                .padding(Insets::all(48.0)),
        );
        let col = tree.insert(page, Stack::column().with_spacing(36.0));
        for pt in SIZES_PT {
            let size = px(pt);
            for text in [ZH, EN] {
                tree.insert(
                    col,
                    Label::new(text)
                        .style(TextStyle::new(size, size * 1.36, FontWeight::Normal))
                        .color(Color::BLACK),
                );
            }
        }
    }

    fn on_action(&mut self, _tree: &mut Tree, _from: WidgetId, _action: Action) {}
}

/// 诊断用：只把引擎的覆盖率位图加总，不经过窗口 / 合成器。
/// 用来判断「屏幕上的墨量差」是引擎光栅本身（覆盖率）还是外层合成造成的。
fn glyph_check() {
    use kanesumi_canvas::text::TextEngine;
    use kanesumi_core::FontWeight;
    let src = kanesumi_harness::platform::find_font_source().expect("字体");
    let engine = TextEngine::load_stack(&src, &[]).expect("加载字体");
    for size in [12.0f32, 24.0, 40.0] {
        let shaped =
            engine.shape_line_weighted(ZH, size, 0.0, FontWeight::Normal);
        let mut mass: u64 = 0;
        let mut tuned_mass: u64 = 0;
        let mut linear_mass: u64 = 0;
        let mut area: u64 = 0;
        for g in &shaped {
            let (m, bmp) = engine.rasterize_glyph(g.font_id, g.glyph_id, size);
            mass += bmp.iter().map(|&v| v as u64).sum::<u64>();
            // 复刻 TextRenderTuning::default()（contrast 0.2 / gamma 1.0）对黑字的覆盖率表：
            // 黑字 luma=0 → gamma_eff=0.85，先 cov^(1/0.85)，再以 0.5 为轴 ×1.2。
            for &v in &bmp {
                let cov = v as f32 / 255.0;
                let g_eff = 0.85f32;
                let g = cov.powf(1.0 / g_eff);
                let t = (0.5 + (g - 0.5) * 1.2).clamp(0.0, 1.0);
                tuned_mass += (t * 255.0).round() as u64;
                // CPU blit 对不透明前景走「线性光混合 + sRGB 编码」：黑字结果 =
                // encode(1 - cov)，墨量 = 1 - encode(1 - cov)（×255）。
                let x = 1.0 - t; // 线性光下白底剩下的比例
                let s = if x <= 0.0031308 {
                    12.92 * x
                } else {
                    1.055 * x.powf(1.0 / 2.4) - 0.055
                };
                let light = 1.0 - s;
                linear_mass += (light * 255.0).round() as u64;
            }
            area += bmp.len() as u64;
            eprintln!(
                "glyph size={size} id={} w={} h={} xmin={}",
                g.glyph_id, m.width, m.height, m.xmin
            );
        }
        println!(
            "kanesumi.glyph_check.size={size} glyphs={} coverage_mass={} (px2={:.2}) \
             tuned_mass={} (px2={:.2}) linear_blend_mass={} (px2={:.2}) bitmap_area={}",
            shaped.len(),
            mass,
            mass as f64 / 255.0,
            tuned_mass,
            tuned_mass as f64 / 255.0,
            linear_mass,
            linear_mass as f64 / 255.0,
            area
        );
    }
}

fn main() {
    if std::env::args().any(|a| a == "--glyph-check") {
        glyph_check();
        return;
    }
    if let Some(i) = std::env::args().position(|a| a == "--snapshot") {
        // 无合成器的 CPU 快照：用来分离「引擎/CPU 光栅」与「合成器截屏」两个环节。
        let out = std::env::args().nth(i + 1).expect("--snapshot 需要输出路径");
        let scale = std::env::args()
            .nth(i + 2)
            .and_then(|s| s.parse().ok())
            .unwrap_or(1.0f32);
        let font = kanesumi_harness::platform::find_font().expect("字体");
        let engine =
            kanesumi_canvas::text::TextEngine::load(&font).expect("字体加载失败");
        let mut host = kanesumi_harness::TreeHost::new(RasterPage::new());
        let (w, h) = kanesumi_harness::snapshot::render_png(
            &mut host,
            &engine,
            kanesumi_core::Size::new(1000.0, 760.0),
            scale,
            3,
            std::path::Path::new(&out),
        )
        .expect("快照失败");
        println!("snapshot {out} {w}x{h}");
        return;
    }
    if std::env::args().any(|a| a == "--settings") {
        // 字体链主字面的实际取值；engine 走 harness 的 find_font_source。
        match kanesumi_harness::platform::find_font_source() {
            Some(src) => {
                println!("kanesumi.font_primary={}", src.path.display());
                println!("kanesumi.font_collection_tag={:?}", src.collection_tag);
            }
            None => println!("kanesumi.font_primary=unknown"),
        }
        println!("kanesumi.rasterizer=ab_glyph_rasterizer(grayscale coverage, no hinting, no subpixel)");
        for pt in SIZES_PT {
            println!("kanesumi.size.{}pt={}px", pt, px(pt));
        }
        for key in [
            "KANESUMI_RENDERER",
            "KANESUMI_FONT_MMAP",
            "KANESUMI_TEST_FONT",
        ] {
            match std::env::var(key) {
                Ok(v) => println!("kanesumi.env.{key}={v}"),
                Err(_) => println!("kanesumi.env.{key}=(unset)"),
            }
        }
        return;
    }

    let app = RasterPage::new();
    let mut host = kanesumi_harness::TreeHost::new(app);
    host.enable_platform();
    kanesumi_harness::platform::run(Box::leak(Box::new(host)));
}
