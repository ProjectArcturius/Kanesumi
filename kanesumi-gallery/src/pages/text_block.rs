// text_block.rs —— TextBlock（元素树 `Label`）页（dg-7）。
//
// 四例照 XCG 1.1.1.0 `TextBlockPage.xaml`：简单文本、应用样式、各种属性（对齐 / 换行 /
// 最大行数，选项栏即时改）、内联元素。Kanesumi 的 `Label` 暂无 XAML 的 `Inlines`，
// 内联混排由 `MetroRichTextBlock` + `TextRun` 承担（公开能力；缺口登记 VISUAL_ISSUES V48）。
//
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_canvas::{TextAlign, TextRun};
use kanesumi_controls::{
    CheckState, CheckToggled, LinkActivated, MetroCheckBox, MetroRadioButtons, MetroRichTextBlock,
    RadioSelectionChanged,
};
use kanesumi_core::{FontWeight, TextStyle, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Label};
use kanesumi_harness::element::{Align, Insets, LayoutProps, Tree, WidgetId};

use kanesumi_i18n::{FluentArgs, tr, tr_args};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 内联示例里「文档」链接的 id（`TextRun::with_link` 的返回值）。
const LINK_DOC: u32 = 1;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct TextBlockDemo {
    /// 「各种属性」示例的文本块。
    pub align_label: Option<WidgetId>,
    /// 对齐单选组。
    pub align_radio: Option<WidgetId>,
    /// 「允许换行」勾选。
    pub wrap_check: Option<WidgetId>,
    /// 「最多两行」勾选。
    pub lines_check: Option<WidgetId>,
    /// 属性示例的输出行。
    pub output: Option<WidgetId>,
    /// 内联示例的富文本块。
    pub inline_block: Option<WidgetId>,
    /// 内联示例的输出行。
    pub inline_output: Option<WidgetId>,
    /// 当前对齐索引（0 左 / 1 中 / 2 右）。
    pub align: usize,
    /// 当前是否换行。
    pub wrap: bool,
    /// 换行时是否限两行。
    pub max_lines: bool,
}

pub type SharedDemo = Rc<RefCell<TextBlockDemo>>;

// [example:text-block-simple]
fn simple_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    ex.content(
        Label::new(kanesumi_i18n::tr("text-block-simple-text"))
            .wrap(None)
            .color(ThemeColor::OnSurface),
    )
}
// [/example]

// [example:text-block-styles]
fn styles_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    ex.content_stack(|tree, col| {
        for (name, style) in [
            ("Header", theme.typography.header),
            ("Subheader", theme.typography.subheader),
            ("Body", theme.typography.body),
            ("Caption", theme.typography.caption),
        ] {
            tree.insert(
                col,
                Label::new(format!(
                    "{name} · {:.0} / {:.0}",
                    style.size, style.line_height
                ))
                .style(theme.typography.caption)
                .color(ThemeColor::OnSurfaceVariant),
            );
            tree.insert(
                col,
                Label::new(kanesumi_i18n::tr("text-block-style-sample"))
                    .style(style)
                    .color(ThemeColor::OnSurface),
            );
        }
    })
}
// [/example]

// [example:text-block-properties]
fn properties_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut label = None;
    ex.content_container(
        LayoutProps::default()
            .with_width(Some(420.0))
            .with_h_align(Align::Start),
        Border::new()
            .background(theme.colors.background)
            .stroke(theme.colors.divider, 1.0)
            .padding(Insets::all(12.0)),
        |tree, box_id| {
            label = Some(
                tree.insert(
                    box_id,
                    Label::new(kanesumi_i18n::tr("text-block-properties-text"))
                        .wrap(None)
                        .color(ThemeColor::OnSurface),
                ),
            );
        },
    );
    label.expect("属性示例插入了文本块")
}
// [/example]

// [example:text-block-inline]
fn inline_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let base = theme.typography.body;
    let bold = TextStyle::new(base.size, base.line_height, FontWeight::Bold);
    let space = || TextRun::new(" ", base, theme.colors.on_surface);
    let runs = vec![
        TextRun::new(
            kanesumi_i18n::tr("text-block-inline-intro"),
            base,
            theme.colors.on_surface,
        ),
        TextRun::new(
            kanesumi_i18n::tr("text-block-inline-bold"),
            bold,
            theme.colors.on_surface,
        ),
        space(),
        TextRun::new(
            kanesumi_i18n::tr("text-block-inline-italic"),
            base,
            theme.colors.on_surface,
        )
        .with_italic(true),
        space(),
        TextRun::new(
            kanesumi_i18n::tr("text-block-inline-underline"),
            base,
            theme.colors.on_surface,
        )
        .with_underline(true),
        space(),
        TextRun::new(
            kanesumi_i18n::tr("text-block-inline-link"),
            base,
            theme.colors.primary,
        )
        .with_link(LINK_DOC),
        space(),
        TextRun::new(
            kanesumi_i18n::tr("text-block-inline-tail"),
            base,
            theme.colors.on_surface_variant,
        ),
    ];
    ex.content(MetroRichTextBlock::new(runs))
}
// [/example]

/// 把状态写回属性示例的 `Label`（对齐只重画，换行 / 行数要重排）。
fn apply_label(tree: &mut Tree, id: WidgetId, align: TextAlign, wrap: bool, max_lines: bool) {
    tree.edit::<Label, _>(id, |label, ctx| {
        label.align = align;
        label.wrap = wrap;
        label.max_lines = (wrap && max_lines).then_some(2);
        ctx.invalidate_measure();
    });
}

/// 对齐索引 → (TextAlign, i18n 键)。
fn align_of(index: usize) -> (TextAlign, &'static str) {
    match index {
        1 => (TextAlign::Center, "text-block-align-center"),
        2 => (TextAlign::Right, "text-block-align-right"),
        _ => (TextAlign::Left, "text-block-align-left"),
    }
}

/// 属性示例的输出：当前对齐 / 换行 / 行数。
fn output_text(align: usize, wrap: bool, max_lines: bool) -> String {
    let (_, align_key) = align_of(align);
    let mut args = FluentArgs::new();
    args.set("align", tr(align_key));
    args.set(
        "wrap",
        tr(if wrap {
            "text-block-wrap-on"
        } else {
            "text-block-wrap-off"
        }),
    );
    args.set(
        "lines",
        tr(if wrap && max_lines {
            "text-block-lines-limit"
        } else {
            "text-block-lines-none"
        }),
    );
    tr_args("text-block-output", &args)
}

fn write_output(
    tree: &mut Tree,
    output: Option<WidgetId>,
    align: usize,
    wrap: bool,
    max_lines: bool,
) {
    set_output(tree, output, output_text(align, wrap, max_lines));
}

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-text-block", "control-text-block-summary");

    p.example("text-block-simple", "text-block-example-simple", |ex| {
        let _ = simple_example(ex);
        ex.source(snippet(include_str!("text_block.rs"), "text-block-simple"));
    });

    p.example("text-block-styles", "text-block-example-styles", |ex| {
        let _ = styles_example(ex);
        ex.source(snippet(include_str!("text_block.rs"), "text-block-styles"));
    });

    let d = demo.clone();
    p.example(
        "text-block-properties",
        "text-block-example-properties",
        |ex| {
            let label = properties_example(ex);
            let output = ex.output("text-block-output");
            let mut group = MetroRadioButtons::new(vec![
                tr("text-block-align-left"),
                tr("text-block-align-center"),
                tr("text-block-align-right"),
            ]);
            group.header = tr("text-block-option-align");
            group.select(0);
            let mut radio = None;
            let mut wrap = None;
            let mut lines = None;
            ex.options(|o| {
                radio = Some(o.add(group));
                wrap = Some(
                    o.add(MetroCheckBox::new(tr("text-block-option-wrap")).with_checked(true)),
                );
                lines = Some(o.add(MetroCheckBox::new(tr("text-block-option-max-lines"))));
            });
            {
                let mut state = d.borrow_mut();
                state.align_label = Some(label);
                state.align_radio = radio;
                state.wrap_check = wrap;
                state.lines_check = lines;
                state.output = Some(output);
                state.align = 0;
                state.wrap = true;
                state.max_lines = false;
            }
            ex.source(snippet(
                include_str!("text_block.rs"),
                "text-block-properties",
            ));
        },
    );

    let d = demo.clone();
    p.example("text-block-inline", "text-block-example-inline", |ex| {
        let block = inline_example(ex);
        let output = ex.output("text-block-output-link");
        {
            let mut state = d.borrow_mut();
            state.inline_block = Some(block);
            state.inline_output = Some(output);
        }
        ex.source(snippet(include_str!("text_block.rs"), "text-block-inline"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let (
            align_label,
            align_radio,
            wrap_check,
            lines_check,
            output,
            inline_block,
            inline_output,
        ) = {
            let state = d.borrow();
            (
                state.align_label,
                state.align_radio,
                state.wrap_check,
                state.lines_check,
                state.output,
                state.inline_block,
                state.inline_output,
            )
        };
        if let Some(changed) = action.downcast_ref::<RadioSelectionChanged>()
            && Some(from) == align_radio
        {
            let (align, _) = align_of(changed.0);
            let (wrap, max_lines) = {
                let mut state = d.borrow_mut();
                state.align = changed.0;
                (state.wrap, state.max_lines)
            };
            if let Some(label) = align_label {
                apply_label(tree, label, align, wrap, max_lines);
            }
            write_output(tree, output, changed.0, wrap, max_lines);
            return;
        }
        if let Some(toggled) = action.downcast_ref::<CheckToggled>() {
            let checked = toggled.0 == CheckState::Checked;
            let changed = {
                let mut state = d.borrow_mut();
                if Some(from) == wrap_check {
                    state.wrap = checked;
                    true
                } else if Some(from) == lines_check {
                    state.max_lines = checked;
                    true
                } else {
                    false
                }
            };
            if !changed {
                return;
            }
            let (align, wrap, max_lines, index) = {
                let state = d.borrow();
                (
                    align_of(state.align).0,
                    state.wrap,
                    state.max_lines,
                    state.align,
                )
            };
            if let Some(label) = align_label {
                apply_label(tree, label, align, wrap, max_lines);
            }
            write_output(tree, output, index, wrap, max_lines);
            return;
        }
        if let Some(link) = action.downcast_ref::<LinkActivated>()
            && Some(from) == inline_block
            && link.0 == LINK_DOC
        {
            let mut args = FluentArgs::new();
            args.set("name", tr("text-block-link-name"));
            set_output(
                tree,
                inline_output,
                tr_args("text-block-output-link", &args),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroExpander;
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

    fn count<W: kanesumi_harness::element::Widget>(h: &TestHarness) -> usize {
        let mut n = 0;
        let mut stack = vec![h.tree.root()];
        while let Some(id) = stack.pop() {
            if h.tree.get::<W>(id).is_some() {
                n += 1;
            }
            stack.extend(h.tree.children(id).iter().copied());
        }
        n
    }

    /// 四例各一张卡：四个源码折叠块。
    #[test]
    fn page_has_four_examples() {
        let (h, _demo, _shared) = harness();
        assert_eq!(count::<MetroExpander>(&h), 4);
    }

    /// 对齐选项即时改 `Label::align`；取消换行后 `wrap=false`，输出行同步。
    #[test]
    fn alignment_and_wrap_options_apply() {
        let (mut h, demo, shared) = harness();
        let (label, radio, wrap, output) = {
            let state = demo.borrow();
            (
                state.align_label.unwrap(),
                state.align_radio.unwrap(),
                state.wrap_check.unwrap(),
                state.output.unwrap(),
            )
        };
        let items = h
            .tree
            .get::<MetroRadioButtons>(radio)
            .expect("对齐单选组")
            .layout(&h.engine, h.rect(radio))
            .1;
        assert_eq!(items.len(), 3);
        h.click_at(items[1].center());
        test_support::dispatch(&mut h, &shared);
        assert_eq!(h.tree.get::<Label>(label).unwrap().align, TextAlign::Center);

        h.click_at(h.rect(wrap).center());
        test_support::dispatch(&mut h, &shared);
        assert!(!h.tree.get::<Label>(label).unwrap().wrap);
        let text = h.tree.get::<Label>(output).unwrap().text.clone();
        assert!(text.contains("关"), "输出应显示换行关闭：{text:?}");
        assert!(text.contains("居中"), "输出应显示当前对齐：{text:?}");
    }

    /// 内联示例用富文本 run 承载加粗 / 斜体 / 下划线 / 链接（`Label` 没有 Inlines）。
    #[test]
    fn inline_example_uses_rich_text_runs() {
        let (h, demo, _shared) = harness();
        let block = demo.borrow().inline_block.expect("内联示例");
        let runs = &h.tree.get::<MetroRichTextBlock>(block).unwrap().runs;
        assert!(runs.len() >= 8, "run 数：{}", runs.len());
        assert!(runs.iter().any(|run| run.link == Some(LINK_DOC)));
        assert!(runs.iter().any(|run| run.underline && run.link.is_none()));
        assert!(runs.iter().any(|run| run.italic));
    }
}
