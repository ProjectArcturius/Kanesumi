// acrylic.rs —— 亚克力样式页（dg-5d）。参 docs/ACRYLIC_RECIPE.md（CONTROL_SPEC 无此节）。
//
// 三个示例：壁纸 → 亚克力的基本对照（模糊 / 着色 / 颗粒可调）、配方四层分解、HostBackdrop
// 令牌。用的是 `kanesumi-canvas::acrylic` 的现有管线（封面裁切 → 降采样模糊 → 提饱和 /
// 亮度层 → 着色 → 颗粒），页面只提供一张程序生成的示例壁纸与参数。
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use kanesumi_canvas::acrylic::{Acrylic, backdrop};
use kanesumi_canvas::icon::Icon;
use kanesumi_controls::{
    CheckState, CheckToggled, MetroCheckBox, MetroRadioButtons, RadioSelectionChanged,
};
use kanesumi_core::{ColorScheme, MetroTheme, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Image, ImageSource, Label, Stack};
use kanesumi_harness::element::{Insets, LayoutProps, Tree, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 示例壁纸尺寸（程序生成，不依赖外部图片）。
const WALL_W: u32 = 320;
const WALL_H: u32 = 180;
/// 基本示例的亚克力视图尺寸。
const VIEW_W: f32 = 240.0;
const VIEW_H: f32 = 135.0;

/// 页面状态（测试也用它拿 id）。
pub struct AcrylicDemo {
    /// 基本示例的亚克力图（选项改它）。
    pub image: Option<WidgetId>,
    /// 示例壁纸（重算亚克力用）。
    pub wall: Option<Icon>,
    pub blur: f32,
    pub tint: f32,
    pub grain: bool,
    pub blur_option: Option<WidgetId>,
    pub tint_option: Option<WidgetId>,
    pub grain_option: Option<WidgetId>,
    pub output: Option<WidgetId>,
}

impl Default for AcrylicDemo {
    fn default() -> Self {
        Self {
            image: None,
            wall: None,
            blur: 24.0,
            tint: 0.55,
            grain: true,
            blur_option: None,
            tint_option: None,
            grain_option: None,
            output: None,
        }
    }
}

pub type SharedDemo = Rc<RefCell<AcrylicDemo>>;

/// 三段线性插值。
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// 程序生成的示例壁纸：暮色天空 + 暖色落日 + 山脊剪影。
///
/// 不用外部照片：Gallery 的离屏快照要在任何工作树里都能出图；这张图也不是灰块占位，
/// 有明确的色相与明暗层次，模糊 / 着色后能看出亚克力的层次差。
fn wallpaper() -> Icon {
    let (w, h) = (WALL_W as f32, WALL_H as f32);
    let mut rgba = Vec::with_capacity((WALL_W * WALL_H * 4) as usize);
    for y in 0..WALL_H {
        for x in 0..WALL_W {
            let t = y as f32 / (h - 1.0);
            let mut c = if t < 0.62 {
                mix([24.0, 38.0, 72.0], [210.0, 132.0, 92.0], t / 0.62)
            } else {
                mix([210.0, 132.0, 92.0], [30.0, 54.0, 62.0], (t - 0.62) / 0.38)
            };
            // 落日 + 光晕。
            let dx = x as f32 - 0.72 * w;
            let dy = y as f32 - 0.30 * h;
            let d = (dx * dx + dy * dy).sqrt();
            let sun = (1.0 - d / (0.14 * w)).clamp(0.0, 1.0);
            c = mix(c, [255.0, 224.0, 168.0], sun * 0.92);
            // 两道山脊（正弦剪影），给模糊后留下明暗方向。
            let ridge = 0.72 * h + (x as f32 / 34.0).sin() * 7.0;
            if y as f32 > ridge {
                c = mix(c, [16.0, 28.0, 36.0], 0.62);
            }
            rgba.extend_from_slice(&[
                c[0].round().clamp(0.0, 255.0) as u8,
                c[1].round().clamp(0.0, 255.0) as u8,
                c[2].round().clamp(0.0, 255.0) as u8,
                255,
            ]);
        }
    }
    Icon {
        rgba: Arc::from(rgba),
        width: WALL_W,
        height: WALL_H,
    }
}

/// 主题 + 参数 → 亚克力背板（recipe 的层序照 `docs/ACRYLIC_RECIPE.md`）。
fn acrylic_icon(theme: &MetroTheme, wall: &Icon, blur: f32, tint: f32, grain: bool) -> Icon {
    let mut spec = Acrylic::for_theme(theme, blur, tint)
        .with_saturation(1.12)
        .with_grain(if grain { 0.05 } else { 0.0 });
    spec = match theme.scheme {
        ColorScheme::Dark => spec.with_luminosity(0.16, 0.30),
        ColorScheme::Light => spec.with_luminosity(0.82, 0.18),
    };
    backdrop(wall, VIEW_W, VIEW_H, &spec)
}

fn sized(width: f32, height: f32) -> LayoutProps {
    LayoutProps::default()
        .with_width(Some(width))
        .with_height(Some(height))
}

/// 图 + 说明的一格（纵向）。
fn cell(tree: &mut Tree, parent: WidgetId, icon: Icon, title: &str) -> WidgetId {
    let column = tree.insert(parent, Stack::column().with_spacing(4.0));
    let image = tree.insert_with(
        column,
        Image::raster(icon).size(VIEW_W, VIEW_H),
        sized(VIEW_W, VIEW_H),
    );
    tree.insert(
        column,
        Label::new(title)
            .style(kanesumi_core::MetroTypography::metro().body_small)
            .color(ThemeColor::OnSurfaceVariant),
    );
    image
}

// [example:acrylic-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> (WidgetId, Icon) {
    let theme = *ex.theme();
    let wall = wallpaper();
    let acid = acrylic_icon(&theme, &wall, 24.0, 0.55, true);
    let mut image = None;
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(8.0));
        cell(tree, row, wall.clone(), "壁纸原图");
        image = Some(cell(tree, row, acid.clone(), "亚克力 · 模糊 24 · 着色 55%"));
    });
    (image.expect("亚克力图"), wall)
}
// [/example]

/// 配方四层：原图 / 仅模糊 / 加饱和度与亮度 / 最终加着色与颗粒。
// [example:acrylic-recipe]
fn recipe_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let wall = wallpaper();
    let base = Acrylic::new(0.0, theme.colors.background, 0.0);
    let variants = [
        ("原图（清）", base),
        ("仅模糊", Acrylic::for_theme(&theme, 24.0, 0.0)),
        (
            "提饱和 + 亮度层",
            Acrylic::for_theme(&theme, 24.0, 0.0)
                .with_saturation(1.12)
                .with_luminosity(0.16, 0.30),
        ),
        (
            "最终（+ 着色与颗粒）",
            Acrylic::for_theme(&theme, 24.0, 0.55)
                .with_saturation(1.12)
                .with_luminosity(0.16, 0.30)
                .with_grain(0.05),
        ),
    ];
    ex.content_stack(|tree, col| {
        for chunk in variants.chunks(2) {
            let row = tree.insert(col, Stack::row().with_spacing(8.0));
            for (title, spec) in chunk {
                let icon = backdrop(&wall, 160.0, 90.0, spec);
                let cell_col = tree.insert(row, Stack::column().with_spacing(4.0));
                tree.insert_with(
                    cell_col,
                    Image::raster(icon).size(160.0, 90.0),
                    sized(160.0, 90.0),
                );
                tree.insert(
                    cell_col,
                    Label::new(*title)
                        .style(kanesumi_core::MetroTypography::metro().body_small)
                        .color(ThemeColor::OnSurfaceVariant),
                );
            }
        }
    })
}
// [/example]

/// HostBackdrop 令牌：fallback 与 tint 两块色板（窗口背板不可用时的退路）。
// [example:acrylic-brush]
fn brush_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let brush = theme.host_backdrop_brush();
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(12.0));
        for (key, color) in [
            ("acrylic-fallback", brush.fallback),
            ("acrylic-tint", brush.tint.with_alpha(brush.tint_opacity)),
        ] {
            let swatch = tree.insert_with(
                row,
                Border::new().background(color).padding(Insets::all(8.0)),
                sized(180.0, 96.0),
            );
            tree.insert(
                swatch,
                Label::new(kanesumi_i18n::tr(key)).color(ThemeColor::OnSurface),
            );
        }
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("acrylic-note")).color(ThemeColor::OnSurfaceVariant),
        );
    })
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-acrylic", "control-acrylic-summary");
    let theme = *p.theme();

    let d = demo.clone();
    p.example("acrylic-basic", "acrylic-example-basic", |ex| {
        let (image, wall) = basic_example(ex);
        {
            let mut state = d.borrow_mut();
            state.image = Some(image);
            state.wall = Some(wall);
            state.output = Some(ex.output("acrylic-output"));
        }
        ex.options(|o| {
            let mut blur =
                MetroRadioButtons::new(vec!["0".into(), "12".into(), "24".into(), "40".into()]);
            blur.header = kanesumi_i18n::tr("acrylic-blur");
            blur.selected_index = Some(2);
            let blur = o.add(blur);
            let mut tint = MetroRadioButtons::new(vec!["0%".into(), "55%".into(), "85%".into()]);
            tint.header = kanesumi_i18n::tr("acrylic-tint");
            tint.selected_index = Some(1);
            let tint = o.add(tint);
            let grain =
                o.add(MetroCheckBox::new(kanesumi_i18n::tr("acrylic-grain")).with_checked(true));
            let mut state = d.borrow_mut();
            state.blur_option = Some(blur);
            state.tint_option = Some(tint);
            state.grain_option = Some(grain);
        });
        ex.source(snippet(include_str!("acrylic.rs"), "acrylic-basic"));
    });

    p.example("acrylic-recipe", "acrylic-example-recipe", |ex| {
        let _ = recipe_example(ex);
        ex.source(snippet(include_str!("acrylic.rs"), "acrylic-recipe"));
    });

    p.example("acrylic-brush", "acrylic-example-brush", |ex| {
        let _ = brush_example(ex);
        ex.source(snippet(include_str!("acrylic.rs"), "acrylic-brush"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let mut state = d.borrow_mut();
        if let Some(changed) = action.downcast_ref::<RadioSelectionChanged>() {
            if Some(from) == state.blur_option {
                state.blur = [0.0, 12.0, 24.0, 40.0][changed.0.min(3)];
            } else if Some(from) == state.tint_option {
                state.tint = [0.0, 0.55, 0.85][changed.0.min(2)];
            } else {
                return;
            }
        } else if let Some(toggled) = action.downcast_ref::<CheckToggled>()
            && Some(from) == state.grain_option
        {
            state.grain = toggled.0 == CheckState::Checked;
        } else {
            return;
        }
        let (Some(id), Some(wall)) = (state.image, state.wall.clone()) else {
            return;
        };
        let icon = acrylic_icon(&theme, &wall, state.blur, state.tint, state.grain);
        tree.edit::<Image, _>(id, |image, ctx| {
            image.source = ImageSource::Raster(icon);
            ctx.invalidate_paint();
        });
        let mut args = kanesumi_i18n::FluentArgs::new();
        args.set("blur", state.blur.round() as i64);
        args.set("tint", (state.tint * 100.0).round() as i64);
        set_output(
            tree,
            state.output,
            kanesumi_i18n::tr_args("acrylic-output", &args),
        );
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Image;

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(900.0, 2200.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    fn icon_of(h: &TestHarness, id: WidgetId) -> Icon {
        match &h.tree.get::<Image>(id).unwrap().source {
            ImageSource::Raster(icon) => icon.clone(),
            _ => panic!("亚克力示例应是位图"),
        }
    }

    fn click_radio(h: &mut TestHarness, id: WidgetId, index: usize) {
        let rects = {
            let radio = h.tree.get::<MetroRadioButtons>(id).unwrap();
            let (_, rects) = radio.layout(&h.engine, h.rect(id));
            rects
        };
        h.click_at(rects[index].center());
    }

    /// 模糊 / 颗粒选项都会重建位图：尺寸不变、像素变、输出同步。
    #[test]
    fn blur_and_grain_options_rebuild_backdrop() {
        let (mut h, demo, shared) = harness();
        let (image, blur, grain, output) = {
            let d = demo.borrow();
            (
                d.image.unwrap(),
                d.blur_option.unwrap(),
                d.grain_option.unwrap(),
                d.output.unwrap(),
            )
        };
        let before = icon_of(&h, image);
        assert_eq!((before.width, before.height), (240, 135));

        click_radio(&mut h, blur, 3);
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let after = icon_of(&h, image);
        assert_eq!((after.width, after.height), (240, 135));
        assert_ne!(
            before.rgba.as_ref(),
            after.rgba.as_ref(),
            "模糊半径改变应改变像素"
        );
        assert_eq!(demo.borrow().blur, 40.0);
        assert_eq!(
            h.tree.get::<Label>(output).unwrap().text,
            "当前：模糊 40 px · 着色 55%"
        );

        h.click_at(h.rect(grain).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let no_grain = icon_of(&h, image);
        assert_ne!(
            after.rgba.as_ref(),
            no_grain.rgba.as_ref(),
            "关颗粒应改变像素"
        );
    }

    /// 程序壁纸有明暗层次（不是单一灰块）：顶部与底部像素不同。
    #[test]
    fn wallpaper_has_color_variation() {
        let wall = wallpaper();
        assert_eq!((wall.width, wall.height), (320, 180));
        let top = &wall.rgba[..3];
        let bottom = &wall.rgba[wall.rgba.len() - 4..wall.rgba.len() - 1];
        assert_ne!(top, bottom);
    }
}
