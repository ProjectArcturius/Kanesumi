// candidate_window.rs —— 候选窗页（dg-7）。参 CONTROL_SPEC §44 / CEYBOARD_SPEC §Ⅲ。
//
// 两例：基本候选窗（5 词、高亮项可切、点击回传 `CandidateChosen`）与分页（12 词、
// 每页 9 项、上一页 / 下一页）。控件是纯展示件：候选由输入法引擎注入，实际使用时挂在
// 文本框下方的弹层里；本页内联摆放以便直接点击。
//
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    ButtonClicked, CANDIDATES_PER_PAGE, CandidateChosen, MetroButton, MetroCandidateWindow,
    MetroRadioButtons, RadioSelectionChanged,
};
use kanesumi_harness::element::widgets::{Border, Stack};
use kanesumi_harness::element::{Align, Insets, LayoutProps, Tree, WidgetId};

use kanesumi_i18n::{FluentArgs, tr, tr_args};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct CandidateWindowDemo {
    /// 基本候选窗。
    pub basic: Option<WidgetId>,
    /// 高亮项单选组。
    pub basic_radio: Option<WidgetId>,
    /// 基本候选窗输出行。
    pub basic_output: Option<WidgetId>,
    /// 分页候选窗。
    pub paging: Option<WidgetId>,
    /// 上一页按钮。
    pub prev: Option<WidgetId>,
    /// 下一页按钮。
    pub next: Option<WidgetId>,
    /// 分页输出行。
    pub paging_output: Option<WidgetId>,
    /// 分页候选窗当前页。
    pub page: usize,
    /// 基本候选词。
    pub basic_words: Vec<String>,
    /// 分页候选词。
    pub paging_words: Vec<String>,
}

pub type SharedDemo = Rc<RefCell<CandidateWindowDemo>>;

fn props() -> LayoutProps {
    LayoutProps::default()
        .with_h_align(Align::Start)
        .with_v_align(Align::Start)
}

/// 从 i18n 字符串按 `|` 拆候选词（演示数据也走文案，不硬编码中文）。
fn words(key: &str) -> Vec<String> {
    tr(key)
        .split('|')
        .map(str::trim)
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

fn basic_window(words: &[String]) -> MetroCandidateWindow {
    let mut window = MetroCandidateWindow::new();
    window.candidates = words.to_vec();
    window.highlighted = Some(0);
    window.open = true;
    window
}

fn paging_window(words: &[String], page: usize) -> MetroCandidateWindow {
    let offset = page * CANDIDATES_PER_PAGE;
    let mut window = MetroCandidateWindow::new();
    window.candidates = words
        .iter()
        .skip(offset)
        .take(CANDIDATES_PER_PAGE)
        .cloned()
        .collect();
    window.highlighted = (!window.candidates.is_empty()).then_some(0);
    window.page = page;
    window.has_prev = page > 0;
    window.has_next = offset + CANDIDATES_PER_PAGE < words.len();
    window.open = true;
    window
}

// [example:candidate-window-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>, words: &[String]) -> WidgetId {
    let theme = *ex.theme();
    let mut window = None;
    ex.content_stack(|tree, col| {
        // 候选窗自身是 `surface` 底；垫一层 `background` 才看得出面板边界（真实场景浮在窗口上）。
        let host = tree.insert(
            col,
            Border::new()
                .background(theme.colors.background)
                .padding(Insets::all(8.0)),
        );
        window = Some(tree.insert_with(host, basic_window(words), props()));
    });
    window.expect("基本示例插入了候选窗")
}
// [/example]

// [example:candidate-window-paging]
fn paging_example(
    ex: &mut ExampleBuilder<'_>,
    words: &[String],
    prev: &mut Option<WidgetId>,
    next: &mut Option<WidgetId>,
) -> WidgetId {
    let theme = *ex.theme();
    let mut window = None;
    ex.content_stack(|tree, col| {
        let host = tree.insert(
            col,
            Border::new()
                .background(theme.colors.background)
                .padding(Insets::all(8.0)),
        );
        window = Some(tree.insert_with(host, paging_window(words, 0), props()));
        let row = tree.insert(col, Stack::row().with_spacing(8.0));
        *prev = Some(tree.insert(row, MetroButton::new(tr("candidate-window-button-prev"))));
        *next = Some(tree.insert(row, MetroButton::new(tr("candidate-window-button-next"))));
    });
    window.expect("分页示例插入了候选窗")
}
// [/example]

fn chosen_output(word: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("word", word.to_string());
    tr_args("candidate-window-output-chosen", &args)
}

fn page_output(page: usize, total: usize) -> String {
    let mut args = FluentArgs::new();
    args.set("page", (page + 1) as i64);
    args.set("total", total as i64);
    tr_args("candidate-window-output-page", &args)
}

/// 重排一页候选（候选集 / 页码 / has_prev / has_next 一起变，故要重量测）。
fn apply_page(tree: &mut Tree, id: WidgetId, words: &[String], page: usize) {
    let window = paging_window(words, page);
    tree.edit::<MetroCandidateWindow, _>(id, |cw, ctx| {
        *cw = window;
        ctx.invalidate_measure();
    });
}

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header(
        "control-candidate-window",
        "control-candidate-window-summary",
    );

    let d = demo.clone();
    p.example(
        "candidate-window-basic",
        "candidate-window-example-basic",
        |ex| {
            let basic_words = words("candidate-words");
            let basic = basic_example(ex, &basic_words);
            let output = ex.output("candidate-window-output-chosen");
            let items: Vec<String> = (1..=3)
                .map(|i| {
                    let mut args = FluentArgs::new();
                    args.set("index", i);
                    tr_args("candidate-window-highlight", &args)
                })
                .collect();
            let mut group = MetroRadioButtons::new(items);
            group.header = tr("candidate-window-option-highlight");
            group.select(0);
            let mut radio = None;
            ex.options(|o| {
                radio = Some(o.add(group));
            });
            {
                let mut state = d.borrow_mut();
                state.basic = Some(basic);
                state.basic_radio = radio;
                state.basic_output = Some(output);
                state.basic_words = basic_words;
            }
            ex.source(snippet(
                include_str!("candidate_window.rs"),
                "candidate-window-basic",
            ));
        },
    );

    let d = demo.clone();
    p.example(
        "candidate-window-paging",
        "candidate-window-example-paging",
        |ex| {
            let paging_words = words("candidate-words-page");
            let mut prev = None;
            let mut next = None;
            let paging = paging_example(ex, &paging_words, &mut prev, &mut next);
            let output = ex.output("candidate-window-output-page");
            {
                let mut state = d.borrow_mut();
                state.paging = Some(paging);
                state.prev = prev;
                state.next = next;
                state.paging_output = Some(output);
                state.paging_words = paging_words;
                state.page = 0;
            }
            ex.source(snippet(
                include_str!("candidate_window.rs"),
                "candidate-window-paging",
            ));
        },
    );

    let d = demo;
    p.on_action(move |tree, from, action| {
        let (
            basic,
            basic_radio,
            basic_output,
            paging,
            prev,
            next,
            paging_output,
            basic_words,
            paging_words,
            page,
        ) = {
            let state = d.borrow();
            (
                state.basic,
                state.basic_radio,
                state.basic_output,
                state.paging,
                state.prev,
                state.next,
                state.paging_output,
                state.basic_words.clone(),
                state.paging_words.clone(),
                state.page,
            )
        };
        if let Some(chosen) = action.downcast_ref::<CandidateChosen>() {
            if Some(from) == basic {
                if let Some(word) = basic_words.get(chosen.0) {
                    set_output(tree, basic_output, chosen_output(word));
                    if let Some(basic) = basic {
                        tree.edit::<MetroCandidateWindow, _>(basic, |cw, ctx| {
                            cw.highlighted = Some(chosen.0);
                            ctx.invalidate_paint();
                        });
                    }
                }
            } else if Some(from) == paging {
                let global = page * CANDIDATES_PER_PAGE + chosen.0;
                if let Some(word) = paging_words.get(global) {
                    set_output(tree, paging_output, chosen_output(word));
                    if let Some(paging) = paging {
                        tree.edit::<MetroCandidateWindow, _>(paging, |cw, ctx| {
                            cw.highlighted = Some(chosen.0);
                            ctx.invalidate_paint();
                        });
                    }
                }
            }
            return;
        }
        if let Some(changed) = action.downcast_ref::<RadioSelectionChanged>()
            && Some(from) == basic_radio
            && let Some(basic) = basic
        {
            tree.edit::<MetroCandidateWindow, _>(basic, |cw, ctx| {
                cw.highlighted = Some(changed.0);
                ctx.invalidate_paint();
            });
            return;
        }
        if action.downcast_ref::<ButtonClicked>().is_none() {
            return;
        }
        let Some(paging) = paging else { return };
        let total = paging_words.len().div_ceil(CANDIDATES_PER_PAGE);
        let target = if Some(from) == prev {
            page.saturating_sub(1)
        } else if Some(from) == next {
            (page + 1).min(total.saturating_sub(1))
        } else {
            return;
        };
        if target == page {
            return;
        }
        apply_page(tree, paging, &paging_words, target);
        d.borrow_mut().page = target;
        set_output(tree, paging_output, page_output(target, total));
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_controls::MetroExpander;
    use kanesumi_core::Point;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Label;

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(900.0, 1600.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    fn item_center(h: &TestHarness, id: WidgetId, i: usize) -> Point {
        let cw = h.tree.get::<MetroCandidateWindow>(id).unwrap();
        let rect = h.rect(id);
        let mut x = rect.origin.x;
        for j in 0..i {
            x += cw.item_width(j);
        }
        Point::new(
            x + cw.item_width(i) / 2.0,
            rect.origin.y
                + kanesumi_controls::CANDIDATE_PAD_Y
                + kanesumi_controls::CANDIDATE_ROW_H / 2.0,
        )
    }

    /// 两例各一张卡。
    #[test]
    fn page_has_two_examples() {
        let (h, _demo, _shared) = harness();
        let mut n = 0;
        let mut stack = vec![h.tree.root()];
        while let Some(id) = stack.pop() {
            if h.tree.get::<MetroExpander>(id).is_some() {
                n += 1;
            }
            stack.extend(h.tree.children(id).iter().copied());
        }
        assert_eq!(n, 2);
    }

    /// 点击候选项：高亮跟随、输出回填候选词。
    #[test]
    fn clicking_candidate_reports_word() {
        let (mut h, demo, shared) = harness();
        let (basic, output) = {
            let state = demo.borrow();
            (state.basic.unwrap(), state.basic_output.unwrap())
        };
        h.click_at(item_center(&h, basic, 1));
        test_support::dispatch(&mut h, &shared);
        let cw = h.tree.get::<MetroCandidateWindow>(basic).unwrap();
        assert_eq!(cw.highlighted, Some(1));
        let text = h.tree.get::<Label>(output).unwrap().text.clone();
        assert!(text.contains("尼豪"), "输出：{text:?}");
    }

    /// 高亮单选即时改 `highlighted`。
    #[test]
    fn highlight_option_changes_selected_item() {
        let (mut h, demo, shared) = harness();
        let (basic, radio) = {
            let state = demo.borrow();
            (state.basic.unwrap(), state.basic_radio.unwrap())
        };
        let items = h
            .tree
            .get::<MetroRadioButtons>(radio)
            .unwrap()
            .layout(&h.engine, h.rect(radio))
            .1;
        h.click_at(items[2].center());
        test_support::dispatch(&mut h, &shared);
        assert_eq!(
            h.tree
                .get::<MetroCandidateWindow>(basic)
                .unwrap()
                .highlighted,
            Some(2)
        );
    }

    /// 下一页：page 1、has_next=false、候选只剩 3 项，输出页码。
    #[test]
    fn next_page_updates_candidates_and_output() {
        let (mut h, demo, shared) = harness();
        let (paging, next, output) = {
            let state = demo.borrow();
            (
                state.paging.unwrap(),
                state.next.unwrap(),
                state.paging_output.unwrap(),
            )
        };
        h.click_at(h.rect(next).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        let cw = h.tree.get::<MetroCandidateWindow>(paging).unwrap();
        assert_eq!(cw.page, 1);
        assert!(!cw.has_next);
        assert!(cw.has_prev);
        assert_eq!(cw.candidates.len(), 3);
        let text = h.tree.get::<Label>(output).unwrap().text.clone();
        assert!(text.contains('2'), "输出页码：{text:?}");
    }
}
