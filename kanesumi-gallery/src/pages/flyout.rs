// flyout.rs —— Flyout 页（dn-3）。参 CONTROL_SPEC §64。
//
// 两例照 `microsoft/WinUI-Gallery` `winui2@820a8e9` `WinUIGallery/ControlPages/FlyoutPage.xaml`：
// ①「A button with a flyout」= 确认浮层（一段说明 + 一个确认按钮）；
// ②「Flyout with different ShowMode」= 打开后切换状态。Win10 的 `FlyoutBase.ShowMode`
//   本库未实现（T92），改用**方位**选项演示同一件事：选项改的是下一次打开的 Placement。
//
// 页动作拿不到 `EventCtx`，所以触发控件是页内的小控件 `FlyoutLauncher`（与 teaching_tip 页
// 的 `TipLauncher` 同构）：外观复用 `MetroButton`，点按时以自身为锚点调 `MetroFlyout::show_at`。
//
// 示例代码用 `// [example:<id>]` 标记，页面「源代码」块由 `source::snippet` 截取。

use std::cell::RefCell;
use std::rc::Rc;

use kanesumi_canvas::Scene;
use kanesumi_controls::{
    FlyoutClosed, FlyoutOpened, FlyoutPlacement, MetroButton, MetroFlyout, MetroRadioButtons,
    RadioSelectionChanged,
};
use kanesumi_core::{Rect, Size, ThemeColor};
use kanesumi_harness::element::widgets::{Label, Stack};
use kanesumi_harness::element::{
    AccessInfo, Align, ArrangeCtx, Event, EventCtx, Key, MeasureCtx, PaintCtx, PopupDismissed,
    Widget, WidgetId,
};
use kanesumi_i18n::tr;

use crate::page::{ExampleBuilder, PageBuilder, set_output};
use crate::source::snippet;

/// 选项栏可选的五个方位（顺序 = 单选组索引）。
const PLACEMENTS: [FlyoutPlacement; 5] = [
    FlyoutPlacement::Top,
    FlyoutPlacement::Bottom,
    FlyoutPlacement::Left,
    FlyoutPlacement::Right,
    FlyoutPlacement::Full,
];

/// 页面状态（测试也用它拿 id）。
#[derive(Default)]
pub struct FlyoutDemo {
    /// 第一例的触发控件。
    pub confirm: Option<WidgetId>,
    /// 第二例的触发控件（方位选项改它）。
    pub placement: Option<WidgetId>,
    /// 方位单选组。
    pub placement_radio: Option<WidgetId>,
    /// 输出行。
    pub output: Option<WidgetId>,
}

pub type SharedDemo = Rc<RefCell<FlyoutDemo>>;

/// 触发控件：外观是 `MetroButton`，点按 / Enter / Space 打开浮层。
struct FlyoutLauncher {
    button: MetroButton,
    flyout: MetroFlyout,
    /// 浮层正文（每项一段）。
    body: Vec<String>,
    /// 有值时在正文下放一个关闭按钮。
    close_label: Option<String>,
    popup: Option<WidgetId>,
}

impl FlyoutLauncher {
    fn new(button: MetroButton, flyout: MetroFlyout, body: Vec<String>) -> Self {
        Self {
            button,
            flyout,
            body,
            close_label: None,
            popup: None,
        }
    }

    fn with_close(mut self, label: impl Into<String>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    fn open(&mut self, ctx: &mut EventCtx, keyboard: bool) {
        let theme = *ctx.theme();
        let body = self.body.clone();
        let close_label = self.close_label.clone();
        let popup = self
            .flyout
            .show_at_with(ctx, ctx.id(), keyboard, move |ctx, root| {
                let col = ctx.insert_child(root, Stack::column().with_spacing(12.0));
                for line in &body {
                    ctx.insert_child(
                        col,
                        Label::new(line.clone())
                            .style(theme.typography.body)
                            .color(ThemeColor::OnSurface),
                    );
                }
                close_label.map(|label| ctx.insert_child(col, FlyoutCloseButton::new(label, root)))
            });
        self.popup = Some(popup);
    }
}

impl Widget for FlyoutLauncher {
    fn default_align(&self) -> (Align, Align) {
        (Align::Start, Align::Center)
    }

    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
        Widget::measure(&mut self.button, ctx, available)
    }

    fn arrange(&mut self, ctx: &mut ArrangeCtx, rect: Rect) {
        Widget::arrange(&mut self.button, ctx, rect);
    }

    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        Widget::paint(&mut self.button, ctx, scene);
    }

    fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
        match event {
            Event::Click => {
                self.open(ctx, false);
                ctx.set_handled();
            }
            Event::KeyDown {
                key: Key::Enter | Key::Char(' ') | Key::Space,
                repeat: false,
                ..
            } => {
                self.open(ctx, true);
                ctx.set_handled();
            }
            Event::PopupClosed { popup } if self.popup == Some(*popup) => self.popup = None,
            _ => {}
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    fn accessibility(&self) -> Option<AccessInfo> {
        Widget::accessibility(&self.button)
    }
}

/// 浮层内容里的关闭按钮：点它关闭包住自己的浮层（演示 `MetroFlyout::hide`）。
struct FlyoutCloseButton {
    button: MetroButton,
    popup: WidgetId,
}

impl FlyoutCloseButton {
    fn new(label: impl Into<String>, popup: WidgetId) -> Self {
        Self {
            button: MetroButton::new(label),
            popup,
        }
    }
}

impl Widget for FlyoutCloseButton {
    fn default_align(&self) -> (Align, Align) {
        (Align::Start, Align::Center)
    }

    fn measure(&mut self, ctx: &mut MeasureCtx, available: Size) -> Size {
        Widget::measure(&mut self.button, ctx, available)
    }

    fn arrange(&mut self, ctx: &mut ArrangeCtx, rect: Rect) {
        Widget::arrange(&mut self.button, ctx, rect);
    }

    fn paint(&mut self, ctx: &mut PaintCtx, scene: &mut Scene) {
        Widget::paint(&mut self.button, ctx, scene);
    }

    fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
        if matches!(event, Event::Click) {
            MetroFlyout::hide(ctx, self.popup);
            ctx.set_handled();
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    fn accessibility(&self) -> Option<AccessInfo> {
        Widget::accessibility(&self.button)
    }
}

// [example:flyout-basic]
fn basic_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut launcher = None;
    ex.content_stack(|tree, col| {
        launcher = Some(
            tree.insert(
                col,
                FlyoutLauncher::new(
                    MetroButton::new(tr("flyout-button-confirm")),
                    MetroFlyout::new().with_accessible_name(tr("control-flyout")),
                    vec![tr("flyout-body-confirm")],
                )
                .with_close(tr("flyout-action-confirm")),
            ),
        );
        tree.insert(
            col,
            Label::new(tr("flyout-caption-basic"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
    });
    launcher.expect("content_stack 里插入了触发控件")
}
// [/example]

// [example:flyout-placement]
fn placement_example(ex: &mut ExampleBuilder<'_>) -> WidgetId {
    let theme = *ex.theme();
    let mut launcher = None;
    ex.content_stack(|tree, col| {
        launcher = Some(
            tree.insert(
                col,
                FlyoutLauncher::new(
                    MetroButton::new(tr("flyout-button-open")),
                    MetroFlyout::new()
                        .with_placement(FlyoutPlacement::Bottom)
                        .with_accessible_name(tr("control-flyout")),
                    vec![tr("flyout-body-placement")],
                ),
            ),
        );
        tree.insert(
            col,
            Label::new(tr("flyout-caption-placement"))
                .style(theme.typography.body_small)
                .color(ThemeColor::OnSurfaceVariant),
        );
    });
    launcher.expect("content_stack 里插入了触发控件")
}
// [/example]

/// 目录表里的建页入口。
pub fn page(p: &mut PageBuilder<'_>) {
    install(p, SharedDemo::default());
}

/// 可注入状态的建页入口（测试用）。
pub fn install(p: &mut PageBuilder<'_>, demo: SharedDemo) {
    p.header("control-flyout", "control-flyout-summary");

    let d = demo.clone();
    p.example("flyout-basic", "flyout-example-basic", |ex| {
        let launcher = basic_example(ex);
        d.borrow_mut().confirm = Some(launcher);
        d.borrow_mut().output = Some(ex.output(""));
        ex.source(snippet(include_str!("flyout.rs"), "flyout-basic"));
    });

    let d = demo.clone();
    p.example("flyout-placement", "flyout-example-placement", |ex| {
        let launcher = placement_example(ex);
        d.borrow_mut().placement = Some(launcher);
        ex.options(|o| {
            let mut radio = MetroRadioButtons::new(vec![
                tr("flyout-placement-top"),
                tr("flyout-placement-bottom"),
                tr("flyout-placement-left"),
                tr("flyout-placement-right"),
                tr("flyout-placement-full"),
            ]);
            radio.header = tr("flyout-option-placement");
            radio.selected_index = Some(1);
            let id = o.add(radio);
            d.borrow_mut().placement_radio = Some(id);
        });
        ex.source(snippet(include_str!("flyout.rs"), "flyout-placement"));
    });

    let d = demo;
    p.on_action(move |tree, from, action| {
        let state = d.borrow();
        if let Some(RadioSelectionChanged(index)) = action.downcast_ref::<RadioSelectionChanged>() {
            if Some(from) == state.placement_radio {
                let placement = PLACEMENTS[(*index).min(PLACEMENTS.len() - 1)];
                if let Some(id) = state.placement {
                    tree.edit::<FlyoutLauncher, _>(id, |launcher, ctx| {
                        launcher.flyout.placement = placement;
                        // 选项只改下一次打开的方位；当前浮层留在原处（与 WinUI 选项语义一致）。
                        ctx.invalidate_paint();
                    });
                }
            }
        } else if action.downcast_ref::<FlyoutOpened>().is_some() {
            set_output(tree, state.output, tr("flyout-output-opened"));
        } else if action.downcast_ref::<FlyoutClosed>().is_some() {
            set_output(tree, state.output, tr("flyout-output-closed"));
        } else if action.downcast_ref::<PopupDismissed>().is_some() {
            set_output(tree, state.output, tr("flyout-output-dismissed"));
        }
    });
}

#[cfg(test)]
mod tests {
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Label;

    use super::*;
    use crate::page::SharedPage;
    use crate::pages::test_support;

    fn harness() -> (TestHarness, SharedDemo, SharedPage) {
        let demo = SharedDemo::default();
        let (h, shared) = test_support::build(900.0, 1400.0, {
            let demo = demo.clone();
            move |p, _| install(p, demo)
        });
        (h, demo, shared)
    }

    fn ids(demo: &SharedDemo) -> (WidgetId, WidgetId, WidgetId) {
        let d = demo.borrow();
        (
            d.confirm.expect("第一例触发控件"),
            d.placement.expect("第二例触发控件"),
            d.output.expect("输出行"),
        )
    }

    fn output_text(h: &TestHarness, id: WidgetId) -> String {
        h.tree
            .get::<Label>(id)
            .map(|l| l.text.clone())
            .unwrap_or_default()
    }

    fn click_radio(h: &mut TestHarness, id: WidgetId, index: usize) {
        let rects = {
            let radio = h.tree.get::<MetroRadioButtons>(id).unwrap();
            let (_, rects) = radio.layout(&h.engine, h.rect(id));
            rects
        };
        h.click_at(rects[index].center());
    }

    /// 打开 → 焦点在浮层（内容里的关闭按钮）→ 点关闭 → 焦点回触发控件；输出行同步。
    #[test]
    fn basic_opens_focuses_content_and_closes() {
        let (mut h, demo, shared) = harness();
        let (launcher, _placement, output) = ids(&demo);

        h.click(launcher);
        let popup = h.tree.popups().next().expect("点按钮应打开浮层");
        let root = h.tree.children(popup)[0];
        let close = *h.tree.children(root).last().unwrap();
        assert_eq!(
            h.tree.focused(),
            Some(close),
            "焦点进入浮层的首个可聚焦控件"
        );
        test_support::dispatch(&mut h, &shared);
        assert_eq!(output_text(&h, output), tr("flyout-output-opened"));

        h.click(close);
        assert_eq!(h.tree.popups().count(), 0, "关闭按钮关掉浮层");
        assert_eq!(h.tree.focused(), Some(launcher), "焦点回触发控件");
        test_support::dispatch(&mut h, &shared);
        assert_eq!(output_text(&h, output), tr("flyout-output-closed"));
    }

    /// Esc 与点外部都能关；两条路径的输出文案不同（后者是框架 PopupDismissed）。
    #[test]
    fn escape_and_outside_click_report_differently() {
        let (mut h, demo, shared) = harness();
        let (launcher, _, output) = ids(&demo);

        h.click(launcher);
        h.key(Key::Escape);
        test_support::dispatch(&mut h, &shared);
        assert_eq!(output_text(&h, output), tr("flyout-output-closed"));

        h.click(launcher);
        h.click_at(kanesumi_core::Point::new(4.0, 4.0));
        assert_eq!(h.tree.popups().count(), 0, "点外部关闭");
        assert_eq!(h.tree.focused(), Some(launcher), "焦点回触发控件");
        test_support::dispatch(&mut h, &shared);
        assert_eq!(output_text(&h, output), tr("flyout-output-dismissed"));
    }

    /// 选项改的是下一次打开的方位：Top 在触发控件上方，Full 铺满放置区。
    #[test]
    fn placement_option_changes_the_next_open() {
        let (mut h, demo, shared) = harness();
        let (_, launcher, _) = ids(&demo);
        let radio = demo.borrow().placement_radio.expect("方位单选组");

        click_radio(&mut h, radio, 0); // Top
        test_support::dispatch(&mut h, &shared);
        h.click(launcher);
        let popup = h.tree.popups().next().unwrap();
        assert!(h.rect(popup).bottom() <= h.rect(launcher).origin.y, "上方");
        h.key(Key::Escape);

        click_radio(&mut h, radio, 4); // Full
        test_support::dispatch(&mut h, &shared);
        h.click(launcher);
        let popup = h.tree.popups().next().unwrap();
        assert_eq!(h.rect(popup).size, h.size, "Full 铺满放置区");
    }
}
