// hc.rs —— 高对比下的控件状态取色（正典 `KANESUMI_DESIGN.md` §Ⅵ-3 / §Ⅵ-4）。
//
// 为什么集中在这里：UWP 高对比不是给每个控件另写一套颜色，而是把控件按族归并后
// 套同一张状态表（取证 §3.2 R4 / R5）。把这张表写在一处，控件只声明自己属于哪一族，
// 就不会出现「按钮改了、下拉框忘了」的分叉。
//
// 族与状态（正典 §Ⅵ-4）：
// - 甲族（有面控件）：静止 ButtonFace / ButtonText / 边 ButtonText；
//   悬停与按下**底不变**，字与边换 Highlight；禁用字、边 GrayText。
// - 乙族（项与透明底控件）：静止透明底 + ButtonText；悬停 / 按下 / 选中底 Highlight、
//   字 HighlightText；禁用字 GrayText。

use kanesumi_core::{Color, HighContrastPalette};

use crate::state::ControlState;

/// 一个状态下某个部位的三色。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct HcColors {
    pub background: Color,
    pub foreground: Color,
    pub border: Color,
}

/// 甲族（有面控件）：按钮、文本框、下拉框触发器、复选框、单选、滑块、展开器头、菜单栏项。
pub(crate) fn surface(palette: HighContrastPalette, state: ControlState) -> HcColors {
    match state {
        ControlState::Disabled => HcColors {
            background: palette.button_face,
            foreground: palette.gray_text,
            border: palette.gray_text,
        },
        ControlState::Hovered | ControlState::Pressed => HcColors {
            background: palette.button_face,
            foreground: palette.highlight,
            border: palette.highlight,
        },
        // Focused 只换焦点环颜色（正典 §Ⅵ-5 第 3 条：不加粗），本体颜色同静止。
        _ => HcColors {
            background: palette.button_face,
            foreground: palette.button_text,
            border: palette.button_text,
        },
    }
}

/// 乙族（项与透明底控件）：图标按钮、列表行、下拉项、菜单项、页签头、导航项。
///
/// `selected` = 选中 / 展开 / 开；选中与悬停同色（正典 §Ⅵ-4「列表类选中 + 悬停不再变色」）。
pub(crate) fn item(palette: HighContrastPalette, state: ControlState, selected: bool) -> HcColors {
    if state == ControlState::Disabled {
        return HcColors {
            background: Color::TRANSPARENT,
            foreground: palette.gray_text,
            border: Color::TRANSPARENT,
        };
    }
    let active = selected || matches!(state, ControlState::Hovered | ControlState::Pressed);
    if active {
        HcColors {
            background: palette.highlight,
            foreground: palette.highlight_text,
            border: Color::TRANSPARENT,
        }
    } else {
        HcColors {
            background: Color::TRANSPARENT,
            foreground: palette.button_text,
            border: Color::TRANSPARENT,
        }
    }
}

/// 高对比下当前主题的色板（非高对比返回 `None`，调用方保持既有取色路径）。
#[allow(dead_code)] // 由控件按需调用；保留单一入口便于后续控件迁移。
pub(crate) fn palette(theme: &kanesumi_core::MetroTheme) -> Option<HighContrastPalette> {
    theme.high_contrast_palette()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 甲族：底恒 ButtonFace，悬停 / 按下只换字与边为 Highlight。
    #[test]
    fn surface_family_keeps_face_and_turns_text_highlight() {
        let p = HighContrastPalette::HC_BLACK;
        for state in [ControlState::Normal, ControlState::Focused] {
            let c = surface(p, state);
            assert_eq!(
                (c.background, c.foreground, c.border),
                (p.button_face, p.button_text, p.button_text)
            );
        }
        for state in [ControlState::Hovered, ControlState::Pressed] {
            let c = surface(p, state);
            assert_eq!(c.background, p.button_face, "甲族悬停 / 按下底不变");
            assert_eq!((c.foreground, c.border), (p.highlight, p.highlight));
        }
        let d = surface(p, ControlState::Disabled);
        assert_eq!((d.foreground, d.border), (p.gray_text, p.gray_text));
        assert_eq!(d.background, p.button_face, "禁用底保持 ButtonFace");
    }

    /// 乙族：悬停 / 按下 / 选中底 Highlight、字 HighlightText；静止透明。
    #[test]
    fn item_family_turns_highlight_on_interaction() {
        let p = HighContrastPalette::HC_WHITE;
        let n = item(p, ControlState::Normal, false);
        assert_eq!(
            (n.background, n.foreground),
            (Color::TRANSPARENT, p.button_text)
        );
        for (state, selected) in [
            (ControlState::Hovered, false),
            (ControlState::Pressed, false),
            (ControlState::Normal, true),
            (ControlState::Hovered, true),
        ] {
            let c = item(p, state, selected);
            assert_eq!(
                (c.background, c.foreground),
                (p.highlight, p.highlight_text)
            );
        }
        let d = item(p, ControlState::Disabled, true);
        assert_eq!(
            (d.background, d.foreground),
            (Color::TRANSPARENT, p.gray_text)
        );
    }

    fn find_font() -> Option<std::path::PathBuf> {
        if let Ok(p) = std::env::var("KANESUMI_TEST_FONT") {
            let p = std::path::PathBuf::from(p);
            if p.exists() {
                return Some(p);
            }
        }
        for p in [
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ] {
            let p = std::path::PathBuf::from(p);
            if p.exists() {
                return Some(p);
            }
        }
        None
    }

    /// 结构测试：用 HC_BLACK 渲染各核心控件（gallery 各页的主要构成），
    /// 除白名单（遮罩 0.6、列表行禁用 0.55）外所有颜色 alpha = 1，且不出现强调色。
    /// 对应任务书第 5 条第二条。
    #[test]
    fn high_contrast_scene_has_no_translucency_or_accent() {
        use crate::{
            MenuItem, MetroButton, MetroCheckBox, MetroDropdownMenu, MetroIconButton, MetroList,
            MetroSelectorFlyout, MetroSwitch, MetroTab, MetroTabRow, MetroTextBox,
        };
        use kanesumi_canvas::{Scene, SceneCommand, text::TextEngine};
        use kanesumi_core::{Accent, Rect};

        let Some(font) = find_font() else { return };
        let engine = TextEngine::load(font).unwrap();
        let p = HighContrastPalette::HC_BLACK;
        let theme = kanesumi_core::MetroTheme::high_contrast(p);
        let mut scene = Scene::default();

        // 按钮：五种状态 + 强调变体（强调色必须消失）。
        for (i, state) in [
            ControlState::Normal,
            ControlState::Hovered,
            ControlState::Pressed,
            ControlState::Focused,
            ControlState::Disabled,
        ]
        .into_iter()
        .enumerate()
        {
            let mut b = MetroButton::new("确定");
            b.set_state(state);
            b.render(
                &theme,
                &engine,
                Rect::new(0.0, i as f32 * 40.0, 100.0, 32.0),
                &mut scene,
            );
        }
        MetroButton::accent("打开").render(
            &theme,
            &engine,
            Rect::new(120.0, 0.0, 100.0, 32.0),
            &mut scene,
        );

        // 图标按钮 / 开关 / 复选框。
        for (i, state) in [
            ControlState::Normal,
            ControlState::Hovered,
            ControlState::Pressed,
        ]
        .into_iter()
        .enumerate()
        {
            let mut ib = MetroIconButton::new("共");
            ib.set_state(state);
            ib.render(
                &theme,
                &engine,
                Rect::new(240.0, i as f32 * 40.0, 48.0, 40.0),
                &mut scene,
            );
            let mut sw = MetroSwitch::with_header("飞行模式");
            sw.checked = i % 2 == 1;
            sw.state = state;
            sw.render(
                &theme,
                &engine,
                Rect::new(300.0, i as f32 * 40.0, 160.0, 40.0),
                &mut scene,
            );
            let mut cb = MetroCheckBox::new("启用").with_checked(i % 2 == 1);
            cb.interact = state;
            cb.render(
                &theme,
                &engine,
                Rect::new(480.0, i as f32 * 40.0, 160.0, 32.0),
                &mut scene,
            );
        }

        // 文本框（静止 / 聚焦 / 禁用）。
        for (i, (state, focused)) in [
            (ControlState::Normal, false),
            (ControlState::Normal, true),
            (ControlState::Disabled, false),
        ]
        .into_iter()
        .enumerate()
        {
            let mut tb = MetroTextBox::from_text("Ether");
            tb.state = state;
            tb.focused = focused;
            tb.render(
                &theme,
                &engine,
                Rect::new(0.0, 140.0 + i as f32 * 40.0, 220.0, 32.0),
                &mut scene,
            );
        }

        // 列表（选中 + 悬停）与整表禁用（0.55 白名单只能出现在这里）。
        let mut list = MetroList::new(vec!["Alpha".into(), "Beta".into(), "Gamma".into()]);
        list.select(Some(1));
        list.hovered = Some(2);
        list.render(
            &theme,
            &engine,
            Rect::new(0.0, 270.0, 220.0, 120.0),
            &mut scene,
        );
        list.disabled = true;
        list.render(
            &theme,
            &engine,
            Rect::new(240.0, 270.0, 220.0, 120.0),
            &mut scene,
        );

        // 菜单面板（无投影）+ 下拉触发器与面板。
        let mut menu = MetroDropdownMenu::new(vec![
            MenuItem::new("打开").with_shortcut("Ctrl+O"),
            MenuItem::new("保存").disabled(),
        ]);
        menu.hovered = Some(0);
        menu.panel_rect = Rect::new(0.0, 400.0, 200.0, 64.0);
        menu.anim.open();
        menu.update(1.0);
        menu.render_panel(&theme, &engine, &mut scene);

        let mut sel = MetroSelectorFlyout::new(vec!["A".into(), "B".into()]);
        sel.selected = Some(0);
        sel.open(Rect::new(230.0, 400.0, 160.0, 64.0));
        sel.update(1.0);
        sel.render(
            &theme,
            &engine,
            Rect::new(230.0, 360.0, 160.0, 32.0),
            Rect::new(0.0, 0.0, 800.0, 600.0),
            &mut scene,
        );

        // 页签（选中 + 悬停）。
        let mut tabs = MetroTabRow::new(vec![MetroTab::new("邮件"), MetroTab::new("日历")]);
        tabs.hovered = Some(1);
        tabs.render(
            &theme,
            &engine,
            Rect::new(0.0, 480.0, 320.0, 48.0),
            &mut scene,
        );

        let overlay = theme.overlay_color;
        let accent = Accent::default();
        let mut colors = Vec::new();
        let mut shadow = 0;
        for c in &scene.commands {
            match c {
                SceneCommand::FillRect { color, .. }
                | SceneCommand::StrokeRect { color, .. }
                | SceneCommand::Text { color, .. }
                | SceneCommand::Arc { color, .. }
                | SceneCommand::Triangle { color, .. } => colors.push(*color),
                SceneCommand::Image { tint: Some(c), .. } => colors.push(*c),
                SceneCommand::RichText { runs, .. } => {
                    colors.extend(runs.iter().map(|r| r.color));
                }
                SceneCommand::Shadow { .. } => shadow += 1,
                _ => {}
            }
        }
        assert!(shadow == 0, "高对比不得画投影，实际 {shadow} 条");

        for c in colors {
            // 白名单：轻量关闭遮罩 Window × 0.6；列表行禁用整行 0.55。
            if (c.a - 0.6).abs() < 0.01 || (c.a - 0.55).abs() < 0.01 {
                continue;
            }
            assert_eq!(c.a, 1.0, "除白名单外不得出现半透明色：{c:?}");
            assert_ne!(c, overlay.with_alpha(0.6), "遮罩只能以 0.6 出现");
            for accent_color in [accent.base, accent.dark1, accent.light1] {
                assert_ne!(c, accent_color, "高对比场景不得出现强调色：{c:?}");
            }
        }

        // 结构契约的另一半：所有令牌用色都在 8 色 + 透明之内（不自造颜色）。
        let palette_colors = [
            p.window,
            p.window_text,
            p.hotlight,
            p.gray_text,
            p.highlight,
            p.highlight_text,
            p.button_text,
            p.button_face,
            Color::TRANSPARENT,
        ];
        let c = theme.colors;
        for (name, color) in [
            ("background", c.background),
            ("surface", c.surface),
            ("surface_variant", c.surface_variant),
            ("divider", c.divider),
            ("primary", c.primary),
            ("primary_hover", c.primary_hover),
            ("primary_pressed", c.primary_pressed),
            ("on_primary", c.on_primary),
            ("on_background", c.on_background),
            ("on_surface", c.on_surface),
            ("on_surface_variant", c.on_surface_variant),
            ("selection_tint", c.selection_tint),
            ("text_selection_tint", c.text_selection_tint),
            ("track_subtle", c.track_subtle),
            ("focus_stroke", c.focus_stroke),
            ("control_fill", c.control_fill),
            ("control_stroke", c.control_stroke),
            ("control_stroke_strong", c.control_stroke_strong),
        ] {
            assert!(palette_colors.contains(&color), "{name} 必须来自 8 色");
        }
    }
}
