// image.rs —— Image 页（dg-6）。参 CONTROL_SPEC「Image / NineGrid」节。
//
// 四个示例对齐 XCG 1.1.1.0 的 ImagePage.xaml：本地文件基本图、按渲染尺寸解码、
// Stretch 四值（选项面板）、NineGrid 九宫格。图是仓内自绘 SVG（assets/images/），
// 不用未授权的照片资产。示例代码用 `// [example:<id>]` 标记，页面的「源代码」块
// 由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{MetroRadioButtons, RadioSelectionChanged};
use kanesumi_core::{MetroTypography, ThemeColor};
use kanesumi_harness::element::widgets::{Image, Label, NineGrid, Stack, Stretch};
use kanesumi_harness::element::{LayoutProps, WidgetId};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

const LANDSCAPE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/images/landscape.svg");
const FRAME: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/images/nine-grid-frame.svg"
);

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct ImageDemo {
    /// Stretch 示例的图（选项改它）。
    pub stretch_image: Option<WidgetId>,
    /// Stretch 选项单选组。
    pub stretch_radio: Option<WidgetId>,
    /// Stretch 示例的输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<ImageDemo>>;

/// 示例图的定宽定高：图默认按容器拉伸，这里钉死以便并排与对照。
fn sized(width: f32, height: f32) -> LayoutProps {
    LayoutProps::default()
        .with_width(Some(width))
        .with_height(Some(height))
        .with_h_align(kanesumi_harness::element::Align::Start)
        .with_v_align(kanesumi_harness::element::Align::Start)
}

// [example:image-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_stack(|tree, col| {
        tree.insert_with(
            col,
            Image::svg(LANDSCAPE).size(320.0, 180.0),
            sized(320.0, 180.0),
        );
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("image-basic-caption"))
                .style(MetroTypography::metro().caption)
                .color(ThemeColor::OnSurfaceVariant),
        );
    })
}
// [/example]

// [example:image-decode]
fn decode_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_stack(|tree, col| {
        let row = tree.insert(col, Stack::row().with_spacing(16.0));
        for (w, h) in [(96.0f32, 54.0f32), (288.0, 162.0)] {
            let cell = tree.insert(row, Stack::column().with_spacing(4.0));
            tree.insert_with(cell, Image::svg(LANDSCAPE).size(w, h), sized(w, h));
            tree.insert(
                cell,
                Label::new(format!("{w} × {h}"))
                    .style(MetroTypography::metro().caption)
                    .color(ThemeColor::OnSurfaceVariant),
            );
        }
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("image-decode-caption"))
                .style(MetroTypography::metro().caption)
                .color(ThemeColor::OnSurfaceVariant),
        );
    })
}
// [/example]

// [example:image-stretch]
fn stretch_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_with(
        sized(320.0, 180.0),
        Image::svg(LANDSCAPE)
            .size(320.0, 180.0)
            .stretch(Stretch::Uniform),
    )
}
// [/example]

// [example:image-nine-grid]
fn nine_grid_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content_stack(|tree, col| {
        tree.insert_with(
            col,
            Image::svg(FRAME)
                .size(288.0, 144.0)
                // 方形源图铺满 2:1 展示框：九宫格要 `Fill` 才看得出「边与中心被拉伸」，
                // 缺省 `Uniform` 会先等比缩成 144×144 居中（XAML 同口径）。
                .stretch(Stretch::Fill)
                // XAML `NineGrid="12,12,12,12"`：四角 12 保持原样，边与中心拉伸。
                .nine_grid(NineGrid::new(12.0, 12.0, 12.0, 12.0)),
            sized(288.0, 144.0),
        );
        tree.insert(
            col,
            Label::new(kanesumi_i18n::tr("image-nine-grid-caption"))
                .style(MetroTypography::metro().caption)
                .color(ThemeColor::OnSurfaceVariant),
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
    p.header("control-image", "control-image-summary");

    p.example("image-basic", "image-example-basic", |ex| {
        let _ = basic_example(ex);
        ex.source(snippet(include_str!("image.rs"), "image-basic"));
    });

    p.example("image-decode", "image-example-decode", |ex| {
        let _ = decode_example(ex);
        ex.source(snippet(include_str!("image.rs"), "image-decode"));
    });

    let d = demo.clone();
    p.example("image-stretch", "image-example-stretch", |ex| {
        let image = stretch_example(ex);
        let output = ex.output("image-output-stretch");
        let mut group = MetroRadioButtons::new(
            [
                "image-stretch-none",
                "image-stretch-uniform",
                "image-stretch-uniform-to-fill",
                "image-stretch-fill",
            ]
            .iter()
            .map(|key| kanesumi_i18n::tr(key))
            .collect(),
        );
        // 与 `Image::stretch` 的缺省一致（Uniform）。
        group.select(1);
        group.header = kanesumi_i18n::tr("image-stretch");
        let mut radio = None;
        ex.options(|o| {
            radio = Some(o.add(group));
        });
        {
            let mut state = d.borrow_mut();
            state.stretch_image = Some(image);
            state.stretch_radio = radio;
            state.output = Some(output);
        }
        ex.source(snippet(include_str!("image.rs"), "image-stretch"));
    });

    p.example("image-nine-grid", "image-example-nine-grid", |ex| {
        let _ = nine_grid_example(ex);
        ex.source(snippet(include_str!("image.rs"), "image-nine-grid"));
    });

    p.on_action(move |tree, from, action| {
        let Some(changed) = action.downcast_ref::<RadioSelectionChanged>() else {
            return;
        };
        let state = d.borrow();
        if Some(from) != state.stretch_radio {
            return;
        }
        let (stretch, key) = match changed.0 {
            0 => (Stretch::None, "image-stretch-none"),
            1 => (Stretch::Uniform, "image-stretch-uniform"),
            2 => (Stretch::UniformToFill, "image-stretch-uniform-to-fill"),
            _ => (Stretch::Fill, "image-stretch-fill"),
        };
        if let Some(image) = state.stretch_image {
            tree.edit::<Image, _>(image, |img, ctx| {
                img.stretch = stretch;
                ctx.invalidate_paint();
            });
        }
        let mut args = kanesumi_i18n::FluentArgs::new();
        args.set("name", kanesumi_i18n::tr(key));
        set_output(
            tree,
            state.output,
            kanesumi_i18n::tr_args("image-output-stretch", &args),
        );
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::{MetroExpander, MetroRadioButtons};
    use kanesumi_harness::element::testing::TestHarness;

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(900.0, 2400.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    fn ids_of<W: kanesumi_harness::element::Widget>(
        h: &TestHarness,
        root: WidgetId,
    ) -> Vec<WidgetId> {
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            if h.tree.get::<W>(id).is_some() {
                out.push(id);
            }
            stack.extend(h.tree.children(id).iter().copied());
        }
        out
    }

    /// 四个示例各一张卡：5 张图（1 基本 + 2 解码 + 1 Stretch + 1 九宫格）、4 个源码折叠块。
    #[test]
    fn page_has_four_examples_and_five_images() {
        let (h, _demo, _shared) = harness();
        let images = ids_of::<Image>(&h, h.tree.root());
        assert_eq!(images.len(), 5, "图数不对：{images:?}");
        let expanders = ids_of::<MetroExpander>(&h, h.tree.root());
        assert_eq!(expanders.len(), 4, "示例卡数不对：{expanders:?}");
        let mut sizes: Vec<(f32, f32)> = images
            .iter()
            .map(|id| {
                let rect = h.rect(*id);
                (rect.size.width, rect.size.height)
            })
            .collect();
        sizes.sort_by(|a, b| a.partial_cmp(b).unwrap());
        // 五张图的尺寸与四个示例一一对应（基本 320×180；解码 96×54 + 288×162；
        // 拉伸 320×180；九宫格 288×144）。
        assert_eq!(
            sizes,
            vec![
                (96.0, 54.0),
                (288.0, 144.0),
                (288.0, 162.0),
                (320.0, 180.0),
                (320.0, 180.0)
            ]
        );
    }

    /// 九宫格示例带 `NineGrid::new(12,12,12,12)`（XAML `NineGrid="12,12,12,12"` 的同名能力）。
    #[test]
    fn nine_grid_example_sets_border_thickness() {
        let (h, _demo, _shared) = harness();
        let grid = ids_of::<Image>(&h, h.tree.root())
            .into_iter()
            .find_map(|id| h.tree.get::<Image>(id).and_then(|img| img.nine_grid))
            .expect("九宫格示例应设置 nine_grid");
        assert_eq!(grid, NineGrid::new(12.0, 12.0, 12.0, 12.0));
    }

    /// 选项面板四值：选 Fill 后图立即换 Stretch，输出行显示当前值。
    #[test]
    fn stretch_option_switches_value_and_output() {
        let (mut h, demo, shared) = harness();
        let (image, radio, output) = {
            let d = demo.borrow();
            (
                d.stretch_image.unwrap(),
                d.stretch_radio.unwrap(),
                d.output.unwrap(),
            )
        };
        assert_eq!(
            h.tree.get::<Image>(image).unwrap().stretch,
            Stretch::Uniform,
            "缺省应与 Image 的 Default 一致"
        );
        let items = h
            .tree
            .get::<MetroRadioButtons>(radio)
            .expect("Stretch 选项单选组")
            .layout(&h.engine, h.rect(radio))
            .1;
        assert_eq!(items.len(), 4);
        h.click_at(items[3].center());
        test_support::dispatch(&mut h, &shared);
        assert_eq!(h.tree.get::<Image>(image).unwrap().stretch, Stretch::Fill);
        let text = h
            .tree
            .get::<Label>(output)
            .map(|label| label.text.clone())
            .unwrap_or_default();
        assert!(text.contains("Fill"), "输出应显示当前值：{text:?}");

        h.click_at(items[0].center());
        test_support::dispatch(&mut h, &shared);
        assert_eq!(h.tree.get::<Image>(image).unwrap().stretch, Stretch::None);
    }
}
