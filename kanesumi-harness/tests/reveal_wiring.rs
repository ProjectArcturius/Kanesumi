// reveal_wiring.rs —— 控件默认 / 可选 Reveal 样式的行为转录（rl-2）。
//
// 格式照 `kanesumi-element/src/interaction.rs`：一行 = 一次合成输入 + 该输入之后的
// 可观察状态。这里多两列：控件产出的 Reveal 命令数（证明「这个控件真的接了」）与
// 光状态机的 fill / border / press（证明悬停、按下、触摸三条路径）。
//
// 为什么用 `RevealFixture` 而不是像素：光源几何与状态机是 rl-1 的唯一真源，控件侧
// 只负责「哪个状态用哪一档刷」。像素会随主题 / 字体漂移，转录不会。

use std::fmt::Write as _;

use kanesumi_canvas::{Scene, SceneCommand};
use kanesumi_controls::{
    Date, GridView, MetroButton, MetroCalendarView, MetroCommandBarFlyout, MetroDropdownMenu,
    MetroNavigationView, MetroRepeatButton, MetroToggleButton, MetroTreeView, MenuItem,
    NavigationPaneMode, NavigationViewItem, Symbol, TreeViewNode,
};
use kanesumi_core::{Accent, Color, HighContrastPalette, MetroTheme, Rect, Size};
use kanesumi_element::testing::{test_engine, TestHarness};
use kanesumi_element::LayoutProps;
use kanesumi_harness::element::widgets::Label;
use kanesumi_harness::reveal::PointerKind;
use kanesumi_harness::testing::RevealFixture;

fn dark() -> MetroTheme {
    MetroTheme::dark(Accent::default())
}

fn light() -> MetroTheme {
    MetroTheme::light(Accent::default())
}

fn high_contrast() -> MetroTheme {
    MetroTheme::high_contrast(HighContrastPalette::HC_BLACK)
}

fn reveal_counts(scene: &Scene) -> (usize, usize) {
    let mut fills = 0;
    let mut borders = 0;
    for cmd in &scene.commands {
        match cmd {
            SceneCommand::RevealFill { .. } => fills += 1,
            SceneCommand::RevealBorder { .. } => borders += 1,
            _ => {}
        }
    }
    (fills, borders)
}

fn first_reveal_fill_base(scene: &Scene) -> Option<Color> {
    scene.commands.iter().find_map(|cmd| match cmd {
        SceneCommand::RevealFill { base_color, .. } => Some(*base_color),
        _ => None,
    })
}

/// 第一块**看得见**的 Reveal 底（alpha > 0）。树的根行是透明底，不能拿它当悬停档。
fn first_visible_fill_base(scene: &Scene) -> Option<Color> {
    scene.commands.iter().find_map(|cmd| match cmd {
        SceneCommand::RevealFill { base_color, .. } if base_color.a > 0.0 => Some(*base_color),
        _ => None,
    })
}

fn assert_no_reveal(scene: &Scene, who: &str) {
    let (fills, borders) = reveal_counts(scene);
    assert_eq!(
        (fills, borders),
        (0, 0),
        "{who} 在高对比下不得发 Reveal 命令（R0 §八：HC 刷换成纯色）"
    );
}

/// 一次完整的指针转录：鼠标悬停 → 按下 → 松开 → 触摸 → 关闭透明效果。
///
/// `reveal` 是控件场景里的 Reveal 命令数，写进每一行，证明这条转录对应的是
/// 真的接了 Reveal 的控件，而不是空场景。
fn transcript(who: &str, scene: &Scene) -> String {
    let (fills, borders) = reveal_counts(scene);
    let mut out = String::new();
    let _ = writeln!(out, "# {who} reveal_fill={fills} reveal_border={borders}");

    let mut mouse = RevealFixture::new();
    mouse.pointer(PointerKind::Mouse, 40.0, 20.0);
    mouse.run_ms(300.0);
    let l = mouse.light();
    let _ = writeln!(
        out,
        "mouse hover -> state={:?} fill={:.3} border={:.3} press={}",
        mouse.state(),
        l.intensity,
        l.border_intensity,
        l.press
    );

    mouse.press();
    let l = mouse.light();
    let _ = writeln!(
        out,
        "mouse press -> state={:?} fill={:.3} border={:.3} press={} scale={:.3}",
        mouse.state(),
        l.intensity,
        l.border_intensity,
        l.press,
        l.outer_angle_scale
    );

    mouse.release();
    mouse.run_ms(1200.0);
    let l = mouse.light();
    let _ = writeln!(
        out,
        "mouse release -> state={:?} fill={:.3} border={:.3} press={}",
        mouse.state(),
        l.intensity,
        l.border_intensity,
        l.press
    );

    let mut touch = RevealFixture::new();
    touch.pointer(PointerKind::Touch, 40.0, 20.0);
    touch.run_ms(300.0);
    let l = touch.light();
    let _ = writeln!(
        out,
        "touch hover -> state={:?} fill={:.3} border={:.3} press={}",
        touch.state(),
        l.intensity,
        l.border_intensity,
        l.press
    );

    let mut off = RevealFixture::new();
    off.pointer(PointerKind::Mouse, 40.0, 20.0);
    off.run_ms(300.0);
    off.set_enabled(false);
    let l = off.light();
    let _ = writeln!(
        out,
        "transparency off -> state={:?} fill={:.3} border={:.3} press={}",
        off.state(),
        l.intensity,
        l.border_intensity,
        l.press
    );
    out
}

fn assert_transcript(who: &str, scene: &Scene) -> String {
    let text = transcript(who, scene);
    assert!(
        text.contains("mouse hover -> state=Hover fill=1.000 border=1.000 press=false"),
        "{who} 鼠标悬停应有光：\n{text}"
    );
    assert!(
        text.contains("mouse press -> state=Pressing") && text.contains("press=true"),
        "{who} 按下应切到按下光：\n{text}"
    );
    assert!(
        text.contains("touch hover -> state=Off fill=0.000 border=0.000 press=false"),
        "{who} 触摸不得有光：\n{text}"
    );
    assert!(
        text.contains("transparency off -> state=Off fill=0.000 border=0.000 press=false"),
        "{who} 关闭透明效果应关光：\n{text}"
    );
    text
}

fn menu_scene(theme: &MetroTheme) -> Scene {
    let mut menu = MetroDropdownMenu::new(vec![
        MenuItem::new("重命名"),
        MenuItem::new("删除"),
    ]);
    menu.panel_rect = Rect::new(0.0, 0.0, 200.0, 64.0);
    menu.hovered = Some(0);
    menu.anim.open();
    menu.anim.update(0.4);
    let mut scene = Scene::default();
    menu.render_panel(theme, &test_engine(), &mut scene);
    scene
}

#[test]
fn transcript_menu_flyout_items() {
    let theme = dark();
    let scene = menu_scene(&theme);
    let (fills, borders) = reveal_counts(&scene);
    assert!(fills >= 2 && borders >= 1, "菜单项应产出 Reveal：{fills}/{borders}");
    assert_eq!(
        first_reveal_fill_base(&scene),
        Some(kanesumi_core::reveal::RevealPalette::for_theme(&theme).overlay_list_low),
        "悬停项底应取 HighlightListLowReveal（R0 §9.1）"
    );
    let text = assert_transcript("MenuFlyoutItem", &scene);
    println!("{text}");

    assert_no_reveal(&menu_scene(&high_contrast()), "MenuFlyoutItem");
}

fn nav_scene(theme: &MetroTheme) -> Scene {
    let mut h = TestHarness::with_theme(420.0, 320.0, *theme);
    let nav = MetroNavigationView::new(vec![
        NavigationViewItem::with_symbol("首页", Symbol::Home),
        NavigationViewItem::with_symbol("库", Symbol::Library),
    ])
    .with_mode(NavigationPaneMode::Left);
    let id = h.tree.insert_with(
        h.root(),
        nav,
        LayoutProps::default()
            .with_width(Some(420.0))
            .with_height(Some(320.0)),
    );
    h.frame();
    let rect = h.rect(id);
    let rows = h
        .tree
        .get::<MetroNavigationView>(id)
        .expect("导航视图在树上")
        .top_item_rects(&h.engine, rect);
    h.move_to(rows[0].center());
    h.frame().scene.clone()
}

#[test]
fn transcript_navigation_view_item() {
    let theme = dark();
    let scene = nav_scene(&theme);
    let (fills, borders) = reveal_counts(&scene);
    // 每一项都发「透明底 + 光带」，悬停项换成 ListLow 底。
    assert!(fills >= 2 && borders >= 2, "导航项应产出 Reveal：{fills}/{borders}");
    assert_eq!(
        first_reveal_fill_base(&scene),
        Some(kanesumi_core::reveal::RevealPalette::for_theme(&theme).overlay_list_low),
        "悬停项底应取 HighlightListLowReveal（R0 §9.1）"
    );
    let text = assert_transcript("NavigationViewItem", &scene);
    println!("{text}");

    assert_no_reveal(&nav_scene(&high_contrast()), "NavigationViewItem");
}

fn tree_scene(theme: &MetroTheme) -> Scene {
    let mut root = TreeViewNode::with_children(
        "项目",
        vec![TreeViewNode::new("设计稿"), TreeViewNode::new("源码")],
    );
    root.expanded = true;
    let mut tree = MetroTreeView::new(root);
    tree.hovered = Some(vec![0]);
    let mut scene = Scene::default();
    tree.render(
        theme,
        &test_engine(),
        Rect::new(0.0, 0.0, 300.0, 200.0),
        &mut scene,
    );
    scene
}

#[test]
fn transcript_tree_view_item() {
    let theme = dark();
    let scene = tree_scene(&theme);
    let (fills, borders) = reveal_counts(&scene);
    assert!(fills >= 3 && borders >= 1, "树行应产出 Reveal：{fills}/{borders}");
    assert_eq!(
        first_visible_fill_base(&scene),
        Some(kanesumi_core::reveal::RevealPalette::for_theme(&theme).overlay_list_low)
    );
    let text = assert_transcript("TreeViewItem", &scene);
    println!("{text}");

    assert_no_reveal(&tree_scene(&high_contrast()), "TreeViewItem");
}

fn calendar_scene(theme: &MetroTheme) -> Scene {
    let today = Date::new(2026, 12, 8);
    let mut cal = MetroCalendarView::new(today);
    cal.hovered = Some(today);
    let mut scene = Scene::default();
    cal.render(
        theme,
        &test_engine(),
        Rect::new(0.0, 0.0, 300.0, 300.0),
        &mut scene,
    );
    scene
}

#[test]
fn transcript_calendar_view_day() {
    let scene = calendar_scene(&dark());
    let (fills, borders) = reveal_counts(&scene);
    // R0 §9.1 只给 CalendarView 的 Normal 态 Reveal 刷（透明底 + 边框光）。
    assert!(fills >= 28 && borders >= 28, "日格应产出 Reveal：{fills}/{borders}");
    assert_eq!(first_reveal_fill_base(&scene), Some(Color::TRANSPARENT));
    let text = assert_transcript("CalendarView day", &scene);
    println!("{text}");

    assert_no_reveal(&calendar_scene(&high_contrast()), "CalendarView day");
}

fn grid_scene(theme: &MetroTheme) -> Scene {
    let mut h = TestHarness::with_theme(360.0, 240.0, *theme);
    let grid = GridView::new(2, Size::new(120.0, 88.0), |b, i| {
        b.push(Label::new(format!("项 {i}")));
    })
    .with_entrance(false);
    h.tree.insert_with(
        h.root(),
        grid,
        LayoutProps::default()
            .with_width(Some(360.0))
            .with_height(Some(240.0)),
    );
    for _ in 0..3 {
        h.frame();
    }
    h.frame().scene.clone()
}

#[test]
fn transcript_grid_view_item() {
    let scene = grid_scene(&dark());
    let (fills, borders) = reveal_counts(&scene);
    // GridViewItem 默认就用 Reveal（R0 §9.1，WinUI 2.x 默认样式；OS 侧待补核）。
    assert!(fills >= 2 && borders >= 2, "网格项应产出 Reveal：{fills}/{borders}");
    let text = assert_transcript("GridViewItem", &scene);
    println!("{text}");

    assert_no_reveal(&grid_scene(&high_contrast()), "GridViewItem");
}

fn button_scene(theme: &MetroTheme, state: kanesumi_controls::ControlState) -> Scene {
    let mut button = MetroButton::new("确定").with_reveal(true);
    button.state = state;
    let mut scene = Scene::default();
    button.render(theme, &test_engine(), Rect::new(0.0, 0.0, 120.0, 32.0), &mut scene);
    scene
}

#[test]
fn transcript_button_optional_reveal() {
    use kanesumi_controls::ControlState;
    let theme = dark();
    let palette = kanesumi_core::reveal::RevealPalette::for_theme(&theme);
    let hover = button_scene(&theme, ControlState::Hovered);
    assert_eq!(first_reveal_fill_base(&hover), Some(palette.overlay_base_low));
    let pressed = button_scene(&theme, ControlState::Pressed);
    assert_eq!(
        first_reveal_fill_base(&pressed),
        Some(palette.overlay_base_medium_low),
        "ButtonRevealStyle Pressed 底应是 BaseMediumLowRevealBaseLow"
    );
    // 默认关：不显式 with_reveal 时仍是旧纯色路径。
    let mut plain = MetroButton::new("确定");
    plain.state = ControlState::Hovered;
    let mut plain_scene = Scene::default();
    plain.render(&theme, &test_engine(), Rect::new(0.0, 0.0, 120.0, 32.0), &mut plain_scene);
    assert_no_reveal(&plain_scene, "MetroButton 默认样式");

    let text = assert_transcript("Button (with_reveal)", &hover);
    println!("{text}");
    assert_no_reveal(&button_scene(&high_contrast(), ControlState::Hovered), "ButtonRevealStyle");
}

fn repeat_scene(theme: &MetroTheme) -> Scene {
    let mut button = MetroRepeatButton::new("重试").with_reveal(true);
    button.state = kanesumi_controls::ControlState::Hovered;
    let mut scene = Scene::default();
    button.render(theme, &test_engine(), Rect::new(0.0, 0.0, 120.0, 32.0), &mut scene);
    scene
}

#[test]
fn transcript_repeat_button_optional_reveal() {
    let hover = repeat_scene(&dark());
    assert_eq!(
        first_reveal_fill_base(&hover),
        Some(kanesumi_core::reveal::RevealPalette::for_theme(&dark()).overlay_base_low)
    );
    let text = assert_transcript("RepeatButton (with_reveal)", &hover);
    println!("{text}");
    assert_no_reveal(&repeat_scene(&high_contrast()), "RepeatButtonRevealStyle");
}

fn toggle_scene(theme: &MetroTheme, checked: bool) -> Scene {
    let mut button = MetroToggleButton::new("开").with_reveal(true).with_checked(checked);
    button.state = kanesumi_controls::ControlState::Hovered;
    let mut scene = Scene::default();
    button.render(theme, &test_engine(), Rect::new(0.0, 0.0, 120.0, 32.0), &mut scene);
    scene
}

#[test]
fn transcript_toggle_button_optional_reveal() {
    let theme = dark();
    let palette = kanesumi_core::reveal::RevealPalette::for_theme(&theme);
    assert_eq!(
        first_reveal_fill_base(&toggle_scene(&theme, false)),
        Some(palette.overlay_base_low)
    );
    assert_eq!(
        first_reveal_fill_base(&toggle_scene(&theme, true)),
        Some(theme.accent.base),
        "ToggleButtonRevealStyle 选中悬停底应是 HighlightAccentReveal"
    );
    let text = assert_transcript("ToggleButton (with_reveal)", &toggle_scene(&theme, true));
    println!("{text}");
    assert_no_reveal(&toggle_scene(&high_contrast(), true), "ToggleButtonRevealStyle");
}

fn command_bar_scene(theme: &MetroTheme, reveal: bool) -> Scene {
    let mut bar = MetroCommandBarFlyout::text_commands().with_reveal(reveal);
    bar.panel_rect = Rect::new(0.0, 0.0, 162.0, 42.0);
    bar.hovered = Some(0);
    bar.anim.open();
    bar.anim.update(0.4);
    let mut scene = Scene::default();
    bar.render(theme, &test_engine(), &mut scene);
    scene
}

#[test]
fn transcript_command_bar_appbar_optional_reveal() {
    let theme = dark();
    let scene = command_bar_scene(&theme, true);
    assert_eq!(
        first_reveal_fill_base(&scene),
        Some(kanesumi_core::reveal::RevealPalette::for_theme(&theme).overlay_list_low)
    );
    let text = assert_transcript("AppBarButton (with_reveal)", &scene);
    println!("{text}");
    assert_no_reveal(&command_bar_scene(&theme, false), "CommandBar 默认样式");
    assert_no_reveal(&command_bar_scene(&high_contrast(), true), "AppBarButtonRevealStyle");
}

#[test]
fn light_theme_border_uses_black_light_and_fill_uses_white() {
    let scene = menu_scene(&light());
    let border_light = scene.commands.iter().find_map(|cmd| match cmd {
        SceneCommand::RevealBorder { light_color, .. } => Some(*light_color),
        _ => None,
    });
    assert_eq!(border_light, Some(Color::BLACK), "亮主题边框反相用黑光近似");
    let fill_light = scene.commands.iter().find_map(|cmd| match cmd {
        SceneCommand::RevealFill { light_color, .. } => Some(*light_color),
        _ => None,
    });
    assert_eq!(fill_light, Some(Color::WHITE), "亮主题底光仍是白光");
}
