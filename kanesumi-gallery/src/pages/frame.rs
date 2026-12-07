// frame.rs —— 页面框架（Frame）页（dg-7）。参 dm-1 与 `kanesumi-controls/src/frame.rs`。
//
// 两例演示 `MetroFrame` 的真实用法：前进 / 返回（返回栈存键、转场与滚动位置）与
// 四种入场转场。页工厂按导航键建页、旧页立即移除，Frame 节点本身是转场载体。
//
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_controls::{
    ButtonClicked, MetroButton, MetroFrame, MetroRadioButtons, NavigationTransition, PageFactory,
    go_back, navigate,
};
use kanesumi_core::{MetroTheme, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{Align, Insets, LayoutProps, Tree, WidgetId};

use kanesumi_i18n::{FluentArgs, tr, tr_args};

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 演示页键。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DemoPage {
    Home,
    Details,
    Settings,
}

impl DemoPage {
    fn title_key(self) -> &'static str {
        match self {
            Self::Home => "frame-page-home",
            Self::Details => "frame-page-details",
            Self::Settings => "frame-page-settings",
        }
    }

    fn body_key(self) -> &'static str {
        match self {
            Self::Home => "frame-page-home-body",
            Self::Details => "frame-page-details-body",
            Self::Settings => "frame-page-settings-body",
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Home => Self::Details,
            Self::Details => Self::Settings,
            Self::Settings => Self::Home,
        }
    }
}

/// 页工厂：按 `DemoPage` 建一页，标题与说明走 gallery i18n。
struct DemoFactory {
    theme: MetroTheme,
}

impl PageFactory<DemoPage> for DemoFactory {
    fn build(&mut self, key: &DemoPage, tree: &mut Tree, host: WidgetId) -> WidgetId {
        let root = tree.insert(
            host,
            Border::new()
                .background(self.theme.colors.surface_variant)
                .padding(Insets::all(16.0)),
        );
        let col = tree.insert(root, Stack::column().with_spacing(8.0));
        tree.insert(
            col,
            Label::new(tr(key.title_key()))
                .style(self.theme.typography.subtitle)
                .color(ThemeColor::OnSurface),
        );
        tree.insert(
            col,
            Label::new(tr(key.body_key()))
                .style(self.theme.typography.body)
                .color(ThemeColor::OnSurfaceVariant)
                .wrap(None),
        );
        root
    }

    fn title(&self, key: &DemoPage) -> String {
        tr(key.title_key())
    }
}

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct FrameDemo {
    /// 「前进与返回」示例的 Frame。
    pub frame: Option<WidgetId>,
    /// 前进按钮。
    pub forward: Option<WidgetId>,
    /// 返回按钮。
    pub back: Option<WidgetId>,
    /// 前进与返回的输出行。
    pub output: Option<WidgetId>,
    /// 「转场」示例的 Frame。
    pub transition_frame: Option<WidgetId>,
    /// 带转场前进按钮。
    pub transition_forward: Option<WidgetId>,
    /// 转场单选组。
    pub transition_radio: Option<WidgetId>,
    /// 转场示例的输出行。
    pub transition_output: Option<WidgetId>,
    /// 当前选中的入场转场。
    pub transition: NavigationTransition,
}

pub type SharedDemo = Rc<RefCell<FrameDemo>>;

fn frame_props() -> LayoutProps {
    LayoutProps::default()
        .with_width(Some(520.0))
        .with_height(Some(180.0))
        .with_h_align(Align::Start)
        .with_v_align(Align::Start)
}

/// 从 Frame 的当前页取下一站；没有页时回主页。
fn next_page(tree: &Tree, frame: WidgetId) -> DemoPage {
    tree.get::<MetroFrame<DemoPage>>(frame)
        .and_then(|f| f.current().copied())
        .map_or(DemoPage::Home, DemoPage::next)
}

/// 转场索引 → 枚举。
fn transition_of(index: usize) -> NavigationTransition {
    match index {
        1 => NavigationTransition::DrillIn,
        2 => NavigationTransition::SlideFromRight,
        3 => NavigationTransition::Suppress,
        _ => NavigationTransition::Entrance,
    }
}

fn transition_key(transition: NavigationTransition) -> &'static str {
    match transition {
        NavigationTransition::DrillIn => "frame-transition-drill-in",
        NavigationTransition::SlideFromRight => "frame-transition-slide",
        NavigationTransition::SlideFromLeft => "frame-transition-slide",
        NavigationTransition::Suppress => "frame-transition-suppress",
        _ => "frame-transition-entrance",
    }
}

/// 输出行：当前页 · 栈深 · 转场。
fn status_text(tree: &Tree, frame: WidgetId, transition: NavigationTransition) -> String {
    let (page, depth) = tree
        .get::<MetroFrame<DemoPage>>(frame)
        .map(|f| (f.current().copied(), f.back_stack().len()))
        .unwrap_or((None, 0));
    let mut args = FluentArgs::new();
    args.set("page", page.map(|p| tr(p.title_key())).unwrap_or_default());
    args.set("depth", depth as i64);
    args.set("transition", tr(transition_key(transition)));
    tr_args("frame-output", &args)
}

// [example:frame-navigation]
fn navigation_example(
    ex: &mut ExampleBuilder<'_>,
    output: WidgetId,
) -> (WidgetId, WidgetId, WidgetId) {
    let theme = *ex.theme();
    let mut frame = None;
    let mut forward = None;
    let mut back = None;
    ex.content_stack(|tree, col| {
        let id = tree.insert_with(col, MetroFrame::new(DemoFactory { theme }), frame_props());
        navigate(tree, id, DemoPage::Home, NavigationTransition::Suppress);
        set_output(
            tree,
            Some(output),
            status_text(tree, id, NavigationTransition::Suppress),
        );
        frame = Some(id);
        let row = tree.insert(col, Stack::row().with_spacing(8.0));
        forward = Some(tree.insert(row, MetroButton::new(tr("frame-button-forward"))));
        back = Some(tree.insert(row, MetroButton::new(tr("frame-button-back"))));
    });
    (
        frame.expect("导航示例插入了 Frame"),
        forward.expect("导航示例插入了前进按钮"),
        back.expect("导航示例插入了返回按钮"),
    )
}
// [/example]

// [example:frame-transition]
fn transition_example(ex: &mut ExampleBuilder<'_>, output: WidgetId) -> (WidgetId, WidgetId) {
    let theme = *ex.theme();
    let mut frame = None;
    let mut forward = None;
    ex.content_stack(|tree, col| {
        let id = tree.insert_with(col, MetroFrame::new(DemoFactory { theme }), frame_props());
        navigate(tree, id, DemoPage::Home, NavigationTransition::Suppress);
        set_output(
            tree,
            Some(output),
            status_text(tree, id, NavigationTransition::Entrance),
        );
        frame = Some(id);
        forward = Some(tree.insert(col, MetroButton::new(tr("frame-button-go"))));
    });
    (
        frame.expect("转场示例插入了 Frame"),
        forward.expect("转场示例插入了前进按钮"),
    )
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-frame", "control-frame-summary");

    let d = demo.clone();
    p.example("frame-navigation", "frame-example-navigation", |ex| {
        let output = ex.output("frame-output");
        let (frame, forward, back) = navigation_example(ex, output);
        {
            let mut state = d.borrow_mut();
            state.frame = Some(frame);
            state.forward = Some(forward);
            state.back = Some(back);
            state.output = Some(output);
        }
        ex.source(snippet(include_str!("frame.rs"), "frame-navigation"));
    });

    let d = demo.clone();
    p.example("frame-transition", "frame-example-transition", |ex| {
        let output = ex.output("frame-output");
        let (frame, forward) = transition_example(ex, output);
        let mut group = MetroRadioButtons::new(vec![
            tr("frame-transition-entrance"),
            tr("frame-transition-drill-in"),
            tr("frame-transition-slide"),
            tr("frame-transition-suppress"),
        ]);
        group.header = tr("frame-option-transition");
        group.select(0);
        let mut radio = None;
        ex.options(|o| {
            radio = Some(o.add(group));
        });
        {
            let mut state = d.borrow_mut();
            state.transition_frame = Some(frame);
            state.transition_forward = Some(forward);
            state.transition_radio = radio;
            state.transition_output = Some(output);
            state.transition = NavigationTransition::Entrance;
        }
        ex.source(snippet(include_str!("frame.rs"), "frame-transition"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let (
            frame,
            forward,
            back,
            output,
            transition_frame,
            transition_forward,
            transition_radio,
            transition_output,
            transition,
        ) = {
            let state = d.borrow();
            (
                state.frame,
                state.forward,
                state.back,
                state.output,
                state.transition_frame,
                state.transition_forward,
                state.transition_radio,
                state.transition_output,
                state.transition,
            )
        };
        if let Some(changed) = action.downcast_ref::<kanesumi_controls::RadioSelectionChanged>()
            && Some(from) == transition_radio
        {
            let selected = transition_of(changed.0);
            d.borrow_mut().transition = selected;
            if let Some(frame) = transition_frame {
                set_output(tree, transition_output, status_text(tree, frame, selected));
            }
            return;
        }
        if action.downcast_ref::<ButtonClicked>().is_none() {
            return;
        }
        if Some(from) == forward
            && let Some(frame) = frame
        {
            navigate(
                tree,
                frame,
                next_page(tree, frame),
                NavigationTransition::Suppress,
            );
            set_output(
                tree,
                output,
                status_text(tree, frame, NavigationTransition::Suppress),
            );
        } else if Some(from) == back
            && let Some(frame) = frame
        {
            go_back::<DemoPage>(tree, frame);
            set_output(
                tree,
                output,
                status_text(tree, frame, NavigationTransition::Suppress),
            );
        } else if Some(from) == transition_forward
            && let Some(frame) = transition_frame
        {
            navigate(tree, frame, next_page(tree, frame), transition);
            set_output(
                tree,
                transition_output,
                status_text(tree, frame, transition),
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
        let (h, shared) = test_support::build(900.0, 1800.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    fn current(h: &TestHarness, frame: WidgetId) -> Option<DemoPage> {
        h.tree
            .get::<MetroFrame<DemoPage>>(frame)
            .and_then(|f| f.current().copied())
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

    /// 初始页 = 主页；前进到详情、返回主页，输出行同步栈深。
    #[test]
    fn forward_and_back_update_page_and_output() {
        let (mut h, demo, shared) = harness();
        let (frame, forward, back, output) = {
            let state = demo.borrow();
            (
                state.frame.unwrap(),
                state.forward.unwrap(),
                state.back.unwrap(),
                state.output.unwrap(),
            )
        };
        assert_eq!(current(&h, frame), Some(DemoPage::Home));

        h.click_at(h.rect(forward).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(current(&h, frame), Some(DemoPage::Details));
        let text = h.tree.get::<Label>(output).unwrap().text.clone();
        assert!(text.contains("详情页"), "输出：{text:?}");
        assert!(text.contains('1'), "栈深应为 1：{text:?}");

        h.click_at(h.rect(back).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(current(&h, frame), Some(DemoPage::Home));
        assert!(
            h.tree
                .get::<MetroFrame<DemoPage>>(frame)
                .unwrap()
                .back_stack()
                .is_empty(),
            "返回后栈空"
        );
    }

    /// 选了 SlideFromRight 后前进：页切到设置页，输出显示所选转场。
    #[test]
    fn transition_option_applies_on_forward() {
        let (mut h, demo, shared) = harness();
        let (frame, forward, radio, output) = {
            let state = demo.borrow();
            (
                state.transition_frame.unwrap(),
                state.transition_forward.unwrap(),
                state.transition_radio.unwrap(),
                state.transition_output.unwrap(),
            )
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
            demo.borrow().transition,
            NavigationTransition::SlideFromRight
        );

        h.click_at(h.rect(forward).center());
        test_support::dispatch(&mut h, &shared);
        h.frame();
        assert_eq!(current(&h, frame), Some(DemoPage::Details));
        let text = h.tree.get::<Label>(output).unwrap().text.clone();
        assert!(text.contains("SlideFromRight"), "输出：{text:?}");
    }
}
