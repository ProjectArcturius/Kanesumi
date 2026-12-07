// MetroToggleSplitButton —— 主区可切换的复合按钮。参 CONTROL_SPEC §63。
//
// 数据源：`microsoft-ui-xaml/dev/SplitButton/`（WinUI 2 `winui2/main`，2026-12-07 取）：
// - `ToggleSplitButton.cpp`：`OnClickPrimary` 调 `Toggle()`，把 `IsChecked` 取反并发
//   `IsCheckedChanged`；次区仍走 SplitButton 的菜单逻辑。
// - `SplitButton_v1.xaml`：`Checked` 状态把**主区与次区**的底都设为
//   `SplitButtonBackgroundChecked`、前景都设为 `SplitButtonForegroundChecked`；
//   `CheckedPrimaryPointerOver` / `CheckedSecondaryPointerOver` 只改悬停那一区；
//   `CheckedFlyoutOpen` 两区都进 `CheckedPressed`。
// - `SplitButton_themeresources_v1.xaml`：Checked = 强调色；CheckedPointerOver =
//   暗色 `SystemAccentColorDark1` / 亮色 `Light1`；CheckedPressed = 暗色 `Light1` /
//   亮色 `Dark1`；Checked 前景 = 白（`SystemControlHighlightAltChromeWhiteBrush`）。

use kanesumi_canvas::glyph;
use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::sizes::ICON_12;
use kanesumi_core::typography::{TextStyle, TextVAlign};
use kanesumi_core::{Color, ColorScheme, MetroTheme, Point, Rect, Size};
use kanesumi_element::Align;

use crate::dropdown_menu::{MenuItem, MetroDropdownMenu};
use crate::split_button::{SECONDARY_WIDTH, SEPARATOR_WIDTH, SplitButtonPart};
use crate::state::{ControlState, control_state};

/// 元素树动作：主区选中态变化。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToggleSplitButtonToggled {
    pub checked: bool,
}

/// MetroToggleSplitButton —— 主区可切换、次区弹菜单。参 CONTROL_SPEC §63。
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct MetroToggleSplitButton {
    pub label: String,
    /// 次区菜单项。
    pub menu: MetroDropdownMenu,
    /// 主区选中态（ToggleSplitButton 的 `IsChecked` 是不可空 bool）。
    pub checked: bool,
    pub state: ControlState,
    pub primary_hovered: bool,
    pub primary_pressed: bool,
    pub secondary_hovered: bool,
    pub secondary_pressed: bool,
    /// 元素树下当前展开的菜单弹层；旧路径不用。
    tree_popup: Option<kanesumi_element::WidgetId>,
    tree_hover: SplitButtonPart,
    tree_press: SplitButtonPart,
}

impl MetroToggleSplitButton {
    pub fn new(label: impl Into<String>, items: Vec<MenuItem>) -> Self {
        Self {
            label: label.into(),
            menu: MetroDropdownMenu::new(items),
            checked: false,
            state: ControlState::Normal,
            primary_hovered: false,
            primary_pressed: false,
            secondary_hovered: false,
            secondary_pressed: false,
            tree_popup: None,
            tree_hover: SplitButtonPart::None,
            tree_press: SplitButtonPart::None,
        }
    }

    /// builder：初始选中态。
    pub fn with_checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// 切换主区选中态，返回新值。
    pub fn toggle_checked(&mut self) -> bool {
        self.checked = !self.checked;
        self.checked
    }

    pub fn is_checked(&self) -> bool {
        self.checked
    }

    /// 固有尺寸：标签 + Primary / Separator / Secondary 区。
    pub fn measure(&self, engine: &TextEngine, style: TextStyle) -> Size {
        let width = engine.measure_with_spacing_weighted(
            &self.label,
            style.size,
            style.letter_spacing_em,
            style.weight,
        ) + 16.0
            + SECONDARY_WIDTH
            + SEPARATOR_WIDTH;
        let height = kanesumi_core::sizes::CONTROL_HEIGHT.max(style.line_height + 10.0);
        Size::new(width, height)
    }

    pub fn primary_rect(&self, rect: Rect) -> Rect {
        let w = (rect.size.width - SECONDARY_WIDTH - SEPARATOR_WIDTH).max(35.0);
        Rect::new(rect.origin.x, rect.origin.y, w, rect.size.height)
    }

    pub fn secondary_rect(&self, rect: Rect) -> Rect {
        Rect::new(
            rect.right() - SECONDARY_WIDTH,
            rect.origin.y,
            SECONDARY_WIDTH,
            rect.size.height,
        )
    }

    pub fn separator_rect(&self, rect: Rect) -> Rect {
        let s = self.secondary_rect(rect);
        Rect::new(
            s.origin.x - SEPARATOR_WIDTH,
            rect.origin.y,
            SEPARATOR_WIDTH,
            rect.size.height,
        )
    }

    pub fn hit(&self, rect: Rect, pos: Point) -> SplitButtonPart {
        if self.secondary_rect(rect).contains(pos) {
            SplitButtonPart::Secondary
        } else if self.primary_rect(rect).contains(pos) {
            SplitButtonPart::Primary
        } else {
            SplitButtonPart::None
        }
    }

    /// 选中态下某一区的底色（含悬停 / 按下）。
    fn checked_area(&self, theme: &MetroTheme, hovered: bool, pressed: bool) -> Color {
        if pressed {
            return match theme.scheme {
                ColorScheme::Dark => theme.accent.light1,
                ColorScheme::Light => theme.accent.dark1,
            };
        }
        if hovered {
            return match theme.scheme {
                ColorScheme::Dark => theme.accent.dark1,
                ColorScheme::Light => theme.accent.light1,
            };
        }
        theme.colors.primary
    }

    /// 渲染：底 → 两区状态色 → 边框 / 分隔线 → 标签 + chevron。
    pub fn render(&self, theme: &MetroTheme, _engine: &TextEngine, rect: Rect, scene: &mut Scene) {
        let colors = &theme.colors;
        let indication = &theme.indication;
        let style = theme.typography.body;
        let primary = self.primary_rect(rect);
        let secondary = self.secondary_rect(rect);
        let flyout_open = self.tree_popup.is_some();
        let disabled = self.state == ControlState::Disabled;

        // 底：标准按钮填充（SplitButtonBackground = BaseLow 20%）。
        scene.fill_rounded_rect(colors.control_fill, rect, theme.tokens.corner_radius);

        if disabled {
            // 禁用：两区保持 BaseLow，靠前景降透明度表达（与按钮族一致）。
        } else if self.checked {
            let p_bg = self.checked_area(
                theme,
                self.primary_hovered,
                self.primary_pressed || flyout_open,
            );
            let s_bg = self.checked_area(
                theme,
                self.secondary_hovered,
                self.secondary_pressed || flyout_open,
            );
            scene.fill_rect(p_bg, primary);
            scene.fill_rect(s_bg, secondary);
        } else {
            if self.primary_pressed {
                scene.fill_rect(indication.press_tint, primary);
            } else if self.primary_hovered {
                scene.fill_rect(indication.hover_tint, primary);
            }
            if self.secondary_pressed {
                scene.fill_rect(indication.press_tint, secondary);
            } else if self.secondary_hovered {
                scene.fill_rect(indication.hover_tint, secondary);
            }
            // FlyoutOpen：两区全 Pressed（SplitButton_v1 `FlyoutOpen`）。
            if flyout_open {
                scene.fill_rect(indication.press_tint, primary);
                scene.fill_rect(indication.press_tint, secondary);
            }
        }

        // 边框 + 分隔线（v1 BorderBrush 常态透明；本库沿用 MetroSplitButton 的 divider 描边）。
        scene.stroke_rounded_rect(colors.divider, rect, 1.0, theme.tokens.corner_radius);
        scene.fill_rect(colors.divider, self.separator_rect(rect));

        // 主区标签：绘制矩形由 primary 区派生，单行省略号。
        let alpha = if disabled {
            indication.disabled_opacity
        } else {
            1.0
        };
        let fg = if self.checked && !disabled {
            Color::WHITE
        } else {
            colors.on_surface
        };
        let fg = fg.with_alpha(fg.a * alpha);
        scene.label(
            self.label.clone(),
            Rect::new(
                primary.origin.x + 8.0,
                primary.origin.y,
                (primary.size.width - 16.0).max(0.0),
                primary.size.height,
            ),
            fg,
            style.with_v_align(TextVAlign::Center),
            TextAlign::Left,
        );

        // 次区 chevron：右 9px，12px。
        let chevron = Rect::new(
            secondary.right() - 9.0 - ICON_12,
            rect.origin.y + (rect.size.height - ICON_12) / 2.0,
            ICON_12,
            ICON_12,
        );
        let chevron_fg = if self.checked && !disabled {
            Color::WHITE
        } else {
            colors.on_surface_variant
        };
        glyph::chevron_down(scene, chevron, chevron_fg.with_alpha(chevron_fg.a * alpha));
    }
}

impl kanesumi_element::Widget for MetroToggleSplitButton {
    fn default_align(&self) -> (Align, Align) {
        (Align::Start, Align::Center)
    }

    fn measure(&mut self, ctx: &mut kanesumi_element::MeasureCtx, _available: Size) -> Size {
        MetroToggleSplitButton::measure(self, ctx.engine(), ctx.theme().typography.body)
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        let saved = (
            self.state,
            self.primary_hovered,
            self.primary_pressed,
            self.secondary_hovered,
            self.secondary_pressed,
        );
        let hovered = ctx.state().hovered;
        let flyout_open = self.tree_popup.is_some();
        // 与 SplitButton_v1 一致：菜单展开两区全 Pressed；悬停只作用于当前区。
        self.primary_pressed = self.tree_press == SplitButtonPart::Primary || flyout_open;
        self.secondary_pressed = self.tree_press == SplitButtonPart::Secondary || flyout_open;
        self.primary_hovered =
            hovered && self.tree_hover == SplitButtonPart::Primary && !self.primary_pressed;
        self.secondary_hovered =
            hovered && self.tree_hover == SplitButtonPart::Secondary && !self.secondary_pressed;
        self.state = control_state(ctx.state());
        let theme = *ctx.theme();
        self.render(&theme, ctx.engine(), ctx.rect(), scene);
        (
            self.state,
            self.primary_hovered,
            self.primary_pressed,
            self.secondary_hovered,
            self.secondary_pressed,
        ) = saved;
    }

    fn event(&mut self, ctx: &mut kanesumi_element::EventCtx, event: &kanesumi_element::Event) {
        use kanesumi_element::{Event, Key, PointerButton};
        match event {
            Event::PointerMove { pos } => {
                let part = self.hit(ctx.rect(), *pos);
                if part != self.tree_hover {
                    self.tree_hover = part;
                    ctx.invalidate_paint();
                }
            }
            Event::PointerLeave => {
                self.tree_hover = SplitButtonPart::None;
                ctx.invalidate_paint();
            }
            Event::PointerDown {
                pos,
                button: PointerButton::Left,
                ..
            } => {
                let part = self.hit(ctx.rect(), *pos);
                if part != SplitButtonPart::None {
                    self.tree_press = part;
                    ctx.invalidate_paint();
                    ctx.set_handled();
                }
            }
            Event::PointerUp {
                pos,
                button: PointerButton::Left,
                ..
            } => {
                let pressed = self.tree_press;
                self.tree_press = SplitButtonPart::None;
                if pressed != SplitButtonPart::None && self.hit(ctx.rect(), *pos) == pressed {
                    match pressed {
                        SplitButtonPart::Primary => {
                            self.toggle_checked();
                            ctx.emit(ToggleSplitButtonToggled {
                                checked: self.checked,
                            });
                        }
                        SplitButtonPart::Secondary => {
                            if let Some(p) = self.tree_popup.take() {
                                ctx.close_popup(p);
                            } else {
                                let items = self.menu.items.clone();
                                self.tree_popup =
                                    Some(crate::menu_flyout::MenuFlyout::open(ctx, items, false));
                            }
                        }
                        SplitButtonPart::None => {}
                    }
                }
                ctx.invalidate_paint();
                ctx.set_handled();
            }
            Event::KeyDown {
                key: Key::Enter | Key::Char(' '),
                repeat: false,
                ..
            } => {
                self.toggle_checked();
                ctx.emit(ToggleSplitButtonToggled {
                    checked: self.checked,
                });
                ctx.invalidate_paint();
                ctx.set_handled();
            }
            Event::KeyDown { key: Key::Down, .. } => {
                if self.tree_popup.is_none() {
                    let items = self.menu.items.clone();
                    self.tree_popup = Some(crate::menu_flyout::MenuFlyout::open(ctx, items, true));
                    ctx.invalidate_paint();
                }
                ctx.set_handled();
            }
            Event::PopupClosed { popup } if self.tree_popup == Some(*popup) => {
                self.tree_popup = None;
                ctx.invalidate_paint();
            }
            _ => {}
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        Some(kanesumi_element::AccessInfo::new(
            kanesumi_element::AccessRole::Button,
            self.label.clone(),
            None,
            Some(self.checked),
        ))
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use crate::menu_flyout::MenuInvoked;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{Key, LayoutProps, Widget, WidgetId};

    fn harness(checked: bool) -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(560.0, 400.0);
        let mut button = MetroToggleSplitButton::new(
            "自动保存",
            vec![MenuItem::new("每 5 分钟"), MenuItem::new("每 15 分钟")],
        )
        .with_checked(checked);
        button.state = ControlState::Normal;
        let id = h.tree.insert_with(
            h.root(),
            button,
            LayoutProps::default()
                .with_h_align(Align::Start)
                .with_v_align(Align::Start),
        );
        h.frame();
        (h, id)
    }

    fn part_center(h: &TestHarness, id: WidgetId, part: SplitButtonPart) -> Point {
        let r = h.rect(id);
        let button = h.tree.get::<MetroToggleSplitButton>(id).unwrap();
        match part {
            SplitButtonPart::Primary => button.primary_rect(r).center(),
            SplitButtonPart::Secondary => button.secondary_rect(r).center(),
            SplitButtonPart::None => r.center(),
        }
    }

    #[test]
    fn primary_click_toggles_without_opening_menu() {
        let (mut h, id) = harness(false);
        h.click_at(part_center(&h, id, SplitButtonPart::Primary));
        let acts = h.take::<ToggleSplitButtonToggled>();
        assert_eq!(acts.len(), 1);
        assert_eq!(acts[0].1.checked, true);
        assert!(h.tree.popups().next().is_none(), "主区不弹菜单");
        assert!(h.tree.get::<MetroToggleSplitButton>(id).unwrap().checked);

        h.click_at(part_center(&h, id, SplitButtonPart::Primary));
        assert_eq!(h.take::<ToggleSplitButtonToggled>()[0].1.checked, false);
        assert!(!h.tree.get::<MetroToggleSplitButton>(id).unwrap().checked);
    }

    #[test]
    fn secondary_menu_keeps_checked_state_and_reports_owner() {
        let (mut h, id) = harness(true);
        h.click_at(part_center(&h, id, SplitButtonPart::Secondary));
        let p = h.tree.popups().next().expect("次区开菜单");
        assert!(h.tree.get::<MetroToggleSplitButton>(id).unwrap().checked);
        let pr = h.rect(p);
        h.click_at(Point::new(pr.origin.x + 20.0, pr.origin.y + 16.0));
        let invoked = h.take::<MenuInvoked>();
        assert_eq!(invoked.len(), 1);
        assert_eq!(invoked[0].1.owner, id);
        assert_eq!(invoked[0].1.label, "每 5 分钟");
        assert!(
            h.tree
                .get::<MetroToggleSplitButton>(id)
                .unwrap()
                .tree_popup
                .is_none(),
            "选中后复位"
        );
        assert!(h.tree.get::<MetroToggleSplitButton>(id).unwrap().checked);
    }

    #[test]
    fn keyboard_enter_toggles_and_down_opens_menu() {
        let (mut h, id) = harness(false);
        h.tab();
        h.key(Key::Enter);
        assert_eq!(h.take::<ToggleSplitButtonToggled>()[0].1.checked, true);
        h.key(Key::Down);
        let p = h.tree.popups().next().expect("Down 开菜单");
        h.key(Key::Escape);
        assert!(h.tree.popups().next().is_none());
        assert_eq!(h.tree.focused(), Some(id), "Esc 后焦点回按钮");
        assert!(h.tree.get::<MetroToggleSplitButton>(id).unwrap().checked);
        let _ = p;
    }

    #[test]
    fn checked_paints_both_areas_accent_and_white() {
        use kanesumi_canvas::SceneCommand;
        let (h, _id) = harness(true);
        let theme = MetroTheme::ether_dark();
        let button = MetroToggleSplitButton::new("自动保存", Vec::new()).with_checked(true);
        let mut scene = kanesumi_canvas::Scene::default();
        button.render(
            &theme,
            &h.engine,
            Rect::new(0.0, 0.0, 160.0, 32.0),
            &mut scene,
        );
        let accent_fills = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::FillRect { color, .. } if *color == theme.colors.primary))
            .count();
        assert_eq!(accent_fills, 2, "选中态主区与次区都取强调色");
        let text = scene.commands.iter().find_map(|c| match c {
            SceneCommand::Text { color, .. } => Some(*color),
            _ => None,
        });
        assert_eq!(text, Some(Color::WHITE));
    }

    #[test]
    fn single_line_height_is_32() {
        let (h, _id) = harness(false);
        let button = MetroToggleSplitButton::new("高度", Vec::new());
        let size = button.measure(&h.engine, MetroTheme::ether_dark().typography.body);
        assert_eq!(size.height, 32.0);
    }

    #[test]
    fn accessibility_reports_checked_state() {
        let button = MetroToggleSplitButton::new("自动保存", Vec::new()).with_checked(true);
        let info = button.accessibility().expect("可访问节点");
        assert_eq!(info.role, kanesumi_element::AccessRole::Button);
        assert_eq!(info.checked, Some(true));
    }
}
