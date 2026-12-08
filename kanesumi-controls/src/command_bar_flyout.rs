// MetroCommandBarFlyout —— 选中文本浮出命令条。参 CONTROL_SPEC §40（CommandBarFlyout 参考，开源）。
//
// 数据源：`reference/microsoft-ui-xaml/dev/CommandBarFlyout/`（CommandBarFlyout.cpp + 模板）：
// - 本质 = Flyout 包一个横向 CommandBar（AppBarButton 序列），文本选区选中时浮出；
// - 按钮 40×40（CommandBarFlyoutAppBarButtonStyleBase Width/Height=40），图标 16；
// - BorderThickness 1（CommandBarFlyoutBorderThemeThickness）；底色系统 chrome；
// - TextCommandBarFlyout 默认命令：Copy / Cut / Paste / Select All；
// - 轻量 dismiss（无遮罩，UWP 浮出工具栏不压暗背景）。
//
// Kanesumi 实现：命令 = 图标字形（思源黑体）+ 名称 + 动作回传。无遮罩（不同于 DropdownMenu）。

use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::{MetroTheme, Point, Rect};
use kanesumi_element::placement::{self, PopupSide};
use kanesumi_element::props::Align;
use kanesumi_element::{ActionId, ActionRegistry};

use crate::popup::{PopupAnim, PopupState, popup_gap};

/// 命令按钮尺寸（40×40）。
pub const COMMANDBAR_BUTTON_SIZE: f32 = 40.0;
/// 图标字号（16）。
pub const COMMANDBAR_ICON_SIZE: f32 = 16.0;
/// 边框厚度（1）。
pub const COMMANDBAR_BORDER: f32 = 1.0;
/// 文本选区命令（TextCommandBarFlyout 默认四命令）—— 保留供宿主拼 tooltip。
pub const TEXT_COMMANDS: [&str; 4] = ["复制", "剪切", "粘贴", "全选"];

/// 命令条动作 —— 宿主据此执行对应文本操作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommandBarAction {
    Copy,
    Cut,
    Paste,
    SelectAll,
    Custom(usize),
}

/// 单个命令按钮。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CommandButton {
    /// 图标字形（思源黑体字符，无 MDL2 依赖，参 V7）。
    pub glyph: String,
    /// 名称（tooltip / 无障碍）。
    pub name: String,
    /// 动作。
    pub action: CommandBarAction,
    /// 绑定的注册表动作（tp-b3）：`Some` 时名称 / 快捷键随注册表刷新。
    pub action_id: Option<ActionId>,
    /// 快捷键文本（从注册表取得，宿主拼 tooltip / 无障碍播报用；不在按钮上另画）。
    pub shortcut: Option<String>,
}

impl CommandButton {
    pub fn new(glyph: impl Into<String>, name: impl Into<String>, action: CommandBarAction) -> Self {
        Self {
            glyph: glyph.into(),
            name: name.into(),
            action,
            action_id: None,
            shortcut: None,
        }
    }

    /// 从动作注册表构造命令按钮（tp-b3）：名称与快捷键文本取注册表，
    /// `action` 记按钮序号（沿用 `CommandInvoked { index }` 的分派方式）。
    pub fn from_action(
        glyph: impl Into<String>,
        index: usize,
        registry: &ActionRegistry,
        id: impl AsRef<str>,
    ) -> Option<Self> {
        let id = ActionId::new(id.as_ref());
        let entry = registry.get(&id)?;
        Some(Self {
            glyph: glyph.into(),
            name: entry.name.clone(),
            action: CommandBarAction::Custom(index),
            action_id: Some(entry.id.clone()),
            shortcut: entry.shortcut_text(),
        })
    }

    /// 标准文本命令构造（Copy/Cut/Paste/SelectAll）。
    ///
    /// **字形选择铁律**：图标必须落在 SourceHan（Ether 正体）已覆盖的 codepoint，
    /// 否则渲染成 .notdef 方框。历史 bug：`⧉` (U+29C9 数学符号) / `📋` (U+1F4CB emoji)
    /// 在 SourceHan 里没有 → gallery 命令条两块方框（用户报告 V22）。
    ///
    /// 现用 `C / X / V / A` 键盘助记字母：
    /// - ASCII 单字符，任何字体（含 fallback）保证渲染；
    /// - 与实际 Ctrl+X/C/V/A 快捷键完全对应，用户无需记图形；
    /// - 40×40 按钮里 14~16px 单字母居中，视觉重心稳定。
    pub fn text_command(idx: usize) -> Self {
        let (glyph, name, action) = match idx {
            0 => ("C", "复制", CommandBarAction::Copy),
            1 => ("X", "剪切", CommandBarAction::Cut),
            2 => ("V", "粘贴", CommandBarAction::Paste),
            _ => ("A", "全选", CommandBarAction::SelectAll),
        };
        Self::new(glyph, name, action)
    }

    /// 默认文本命令序列（Copy / Cut / Paste / Select All）。
    pub fn text_command_bar() -> Vec<CommandButton> {
        (0..4).map(Self::text_command).collect()
    }
}

/// MetroCommandBarFlyout —— 选中文本浮出命令条。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MetroCommandBarFlyout {
    /// 命令按钮序列。
    pub commands: Vec<CommandButton>,
    /// 命令条面板矩形（相对屏幕）。
    pub panel_rect: Rect,
    /// 悬停按钮。
    pub hovered: Option<usize>,
    /// 按下中的按钮（R0 §9.2 `AppBarButtonRevealStyle` 的 Pressed 刷）。
    pressed: Option<usize>,
    /// 可选 Reveal 样式（AppBar 按钮族，默认关）。
    pub reveal: bool,
    /// 动画。
    pub anim: PopupAnim,
    /// 元素树下打开本命令条的控件（动作携带它，App 据此分派）；旧路径不用。
    tree_owner: Option<kanesumi_element::WidgetId>,
}

impl MetroCommandBarFlyout {
    pub fn new(commands: Vec<CommandButton>) -> Self {
        Self {
            tree_owner: None,
            commands,
            panel_rect: Rect::new(0.0, 0.0, 0.0, 0.0),
            hovered: None,
            pressed: None,
            reveal: false,
            anim: PopupAnim::new(),
        }
    }

    /// 可选 Reveal 样式（R0 §9.2 的 `AppBarButtonRevealStyle` 族，默认关）。
    ///
    /// 本仓没有独立的 AppBarButton；命令条上的 40×40 按钮就是 AppBar 按钮，
    /// 因此开关落在 `MetroCommandBarFlyout` 上。
    pub fn with_reveal(mut self, on: bool) -> Self {
        self.reveal = on;
        self
    }

    /// 默认文本命令条（Copy/Cut/Paste/SelectAll）。
    pub fn text_commands() -> Self {
        Self::new(CommandButton::text_command_bar())
    }

    /// 从注册表刷新绑定命令的名称 / 快捷键文本（tp-b3）。
    pub fn sync_actions(&mut self, registry: &ActionRegistry) {
        for command in &mut self.commands {
            if let Some(id) = command.action_id.clone()
                && let Some(entry) = registry.get(&id)
            {
                if command.name != entry.name {
                    command.name = entry.name.clone();
                }
                let shortcut = entry.shortcut_text();
                if command.shortcut != shortcut {
                    command.shortcut = shortcut;
                }
            }
        }
    }

    /// 在 `anchor`（选中矩形）下方打开命令条。命令条宽 = 按钮数 × 40 + 边框。
    pub fn open(&mut self, anchor: Rect, screen: Rect) {
        self.panel_rect = self.place(anchor, screen);
        self.anim.open();
    }

    pub fn close(&mut self) {
        self.anim.close();
    }

    /// 命令条尺寸。
    pub fn panel_size(&self) -> kanesumi_core::Size {
        let w = self.commands.len() as f32 * COMMANDBAR_BUTTON_SIZE + 2.0 * COMMANDBAR_BORDER;
        let h = COMMANDBAR_BUTTON_SIZE + 2.0 * COMMANDBAR_BORDER;
        kanesumi_core::Size::new(w, h)
    }

    /// 定位：命令条在选中矩形**上方**（TextCommandBarFlyout 默认贴选区上缘），
    /// 水平居中于选区；越缘则滑移 / 翻边 —— 判据全在 [`kanesumi_element::placement`]。
    ///
    /// 旧实现自带一套算术，其中「上方够不够」用的是**绝对 y** 与面板高比较（`above >= h`）：
    /// 副屏 y≠0、或工作区被 TopBar 排他区下移时判据整体偏移，命令条会盖住选区。
    /// 统一后判据是「选区上缘到工作区上缘的**空间**够不够」，与屏幕原点无关。
    pub fn place(&self, anchor: Rect, screen: Rect) -> Rect {
        placement::place(placement::PlacementRequest::new(anchor, self.panel_size(), screen)
            .with_side(PopupSide::Top)
            .with_align(Align::Center)
            .with_gap(4.0))
        .rect
    }

    pub fn update(&mut self, dt: f64) {
        self.anim.update(dt);
    }

    pub fn state(&self) -> PopupState {
        self.anim.state()
    }

    pub fn is_visible(&self) -> bool {
        self.anim.is_visible()
    }

    /// 命中命令按钮 → 动作。
    pub fn hit_command(&self, pos: Point) -> Option<CommandBarAction> {
        if !self.panel_rect.contains(pos) {
            return None;
        }
        let local_x = pos.x - self.panel_rect.origin.x;
        let idx = ((local_x - COMMANDBAR_BORDER) / COMMANDBAR_BUTTON_SIZE).floor() as usize;
        self.commands.get(idx).map(|c| c.action)
    }

    /// 悬停路由。
    pub fn hover(&mut self, pos: Point) {
        self.hovered = if self.panel_rect.contains(pos) {
            let local_x = pos.x - self.panel_rect.origin.x;
            let idx = ((local_x - COMMANDBAR_BORDER) / COMMANDBAR_BUTTON_SIZE).floor() as usize;
            if idx < self.commands.len() {
                Some(idx)
            } else {
                None
            }
        } else {
            None
        };
    }

    /// 渲染：面板底 + 边框 + 各命令按钮（图标 + 悬停高亮）。
    pub fn render(&self, theme: &MetroTheme, _engine: &TextEngine, scene: &mut Scene) {
        if !self.anim.is_visible() {
            return;
        }
        let colors = &theme.colors;
        // 面板底（chrome → surface_variant，浅于页面）
        scene.fill_rounded_rect(
            colors.surface_variant,
            self.panel_rect,
            theme.tokens.corner_radius,
        );
        scene.stroke_rounded_rect(
            colors.divider,
            self.panel_rect,
            COMMANDBAR_BORDER,
            theme.tokens.corner_radius,
        );

        let style = theme.typography.body;
        for (i, cmd) in self.commands.iter().enumerate() {
            let btn = Rect::new(
                self.panel_rect.origin.x + COMMANDBAR_BORDER + i as f32 * COMMANDBAR_BUTTON_SIZE,
                self.panel_rect.origin.y + COMMANDBAR_BORDER,
                COMMANDBAR_BUTTON_SIZE,
                COMMANDBAR_BUTTON_SIZE,
            );
            if self.reveal && theme.high_contrast_palette().is_none() {
                // R0 §9.2 AppBarButtonRevealStyle：Over = ListLow，Pressed =
                // ListMedium（`HighlightListMediumRevealListLow` 的 Color 仍是 ListLow）；
                // 边框 Over / Pressed 用 `TransparentRevealListLowBorder`。
                let pressed = self.pressed == Some(i);
                let brush = if pressed {
                    crate::reveal_style::RevealBrush::ListMediumListLow
                } else if self.hovered == Some(i) {
                    crate::reveal_style::RevealBrush::ListLow
                } else {
                    crate::reveal_style::RevealBrush::Transparent
                };
                crate::reveal_style::fill(
                    scene,
                    btn,
                    kanesumi_core::CornerRadius::Square,
                    theme,
                    brush,
                );
                if pressed || self.hovered == Some(i) {
                    crate::reveal_style::border(
                        scene,
                        btn,
                        kanesumi_core::CornerRadius::Square,
                        1.0,
                        theme,
                        crate::reveal_style::RevealBrush::ListLow,
                    );
                }
            } else if self.hovered == Some(i) {
                // 非 Reveal 样式：AppBarButton PointerOver = HighlightListLow（白 10%）
                scene.fill_rect(theme.indication.hover_tint, btn);
            }
            // 图标（16px 居中）
            scene.text(
                cmd.glyph.clone(),
                btn,
                colors.on_surface,
                style,
                TextAlign::Center,
            );
        }
    }
}

// ── 元素树接入（弹层类面板，参 docs/ELEMENT_MIGRATION.md §8；模板同 menu_flyout.rs）──
//
// 旧路径里命令条是自持浮层：调用方 `open(anchor, screen)` 先算好 `panel_rect`，再自行渲染与命中，
// 宿主还得把整屏 `screen` 传进来。元素树里它是覆盖层上的「面板 Widget」：`measure` 报面板尺寸、
// `arrange` 记下自身矩形、`paint` 画面板；命令点击发 `CommandInvoked { owner, index }` 后 `close_popup` 自身。
// 由其它控件经 `open_below`（锚下缘）/ `open_at`（点锚定）打开。旧 `open(&mut self, …)` API 保留不动。

/// 元素树动作：命令条上第 `index` 个命令被点击（对应 `commands[index]`）。
/// `owner` = 打开命令条的控件（与 `MenuInvoked` 同一语义，App 按 owner 分派）。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CommandInvoked {
    pub owner: kanesumi_element::WidgetId,
    pub index: usize,
    /// 被点按钮绑定的注册表动作（tp-b3）；未绑定时为 `None`。
    pub action: Option<ActionId>,
}

impl MetroCommandBarFlyout {
    /// 命中命令按钮索引（面板边框之内）。面板外或越过按钮序列末尾返回 None。
    fn command_index_at(&self, pos: Point) -> Option<usize> {
        if !self.panel_rect.contains(pos) {
            return None;
        }
        let local_x = pos.x - self.panel_rect.origin.x - COMMANDBAR_BORDER;
        if local_x < 0.0 {
            return None;
        }
        let idx = (local_x / COMMANDBAR_BUTTON_SIZE).floor() as usize;
        (idx < self.commands.len()).then_some(idx)
    }

    /// 由其它控件调用：锚在本控件下缘打开命令条（`keyboard` = 打开后把焦点移入面板）。
    pub fn open_below(
        ctx: &mut kanesumi_element::EventCtx,
        commands: Vec<CommandButton>,
        keyboard: bool,
    ) -> kanesumi_element::WidgetId {
        Self::open_with(ctx, commands, None, keyboard)
    }

    /// 由其它控件调用：在表面坐标 `at`（面板左上角）打开命令条 —— 调用方按选区自行定位。
    pub fn open_at(
        ctx: &mut kanesumi_element::EventCtx,
        commands: Vec<CommandButton>,
        at: Point,
        keyboard: bool,
    ) -> kanesumi_element::WidgetId {
        Self::open_with(ctx, commands, Some(at), keyboard)
    }

    fn open_with(
        ctx: &mut kanesumi_element::EventCtx,
        commands: Vec<CommandButton>,
        at: Option<Point>,
        keyboard: bool,
    ) -> kanesumi_element::WidgetId {
        let owner = ctx.id();
        let mut bar = Self::new(commands);
        bar.tree_owner = Some(owner);
        bar.anim.open();
        let id = ctx.open_popup(
            bar,
            kanesumi_element::PopupSpec::default()
                .with_anchor(Some(owner))
                .with_at(at)
                .with_gap(popup_gap()),
        );
        ctx.focus_widget(id, keyboard);
        id
    }
}

impl kanesumi_element::Widget for MetroCommandBarFlyout {
    fn measure(
        &mut self,
        ctx: &mut kanesumi_element::MeasureCtx,
        _available: kanesumi_core::Size,
    ) -> kanesumi_core::Size {
        self.sync_actions(ctx.actions());
        self.panel_size()
    }

    fn arrange(&mut self, _ctx: &mut kanesumi_element::ArrangeCtx, rect: Rect) {
        self.panel_rect = rect;
    }

    fn paint(&mut self, ctx: &mut kanesumi_element::PaintCtx, scene: &mut Scene) {
        let theme = *ctx.theme();
        self.sync_actions(ctx.actions());
        self.render(&theme, ctx.engine(), scene);
        if matches!(self.state(), PopupState::Opening | PopupState::Closing) {
            ctx.request_anim_frame();
        }
    }

    fn update(&mut self, ctx: &mut kanesumi_element::UpdateCtx, dt: f64) {
        self.anim.update(dt);
        ctx.invalidate_paint();
        if matches!(self.state(), PopupState::Opening | PopupState::Closing) {
            ctx.request_anim_frame();
        }
    }

    fn event(&mut self, ctx: &mut kanesumi_element::EventCtx, event: &kanesumi_element::Event) {
        use kanesumi_element::{Event, PointerButton};
        match event {
            Event::PointerMove { pos } => {
                let before = self.hovered;
                self.hover(*pos);
                if self.pressed.is_some() && self.command_index_at(*pos) != self.pressed {
                    self.pressed = None;
                }
                if self.hovered != before {
                    ctx.invalidate_paint();
                }
            }
            Event::PointerDown {
                pos,
                button: PointerButton::Left,
                ..
            } => {
                self.pressed = self.command_index_at(*pos);
                ctx.invalidate_paint();
            }
            Event::PointerLeave => {
                self.pressed = None;
                if self.hovered.take().is_some() {
                    ctx.invalidate_paint();
                }
            }
            Event::PointerUp {
                pos,
                button: PointerButton::Left,
                ..
            } => {
                self.pressed = None;
                // 命令点击：发动作并关闭自身（关闭后 owner 收 PopupClosed、焦点交还）。
                if let Some(idx) = self.command_index_at(*pos) {
                    // tree_owner 仅在经 open_* 打开时为 Some；直接插入覆盖层时以自身为 owner。
                    let owner = self.tree_owner.unwrap_or(ctx.id());
                    let action = self.commands.get(idx).and_then(|c| c.action_id.clone());
                    ctx.emit(CommandInvoked { owner, index: idx, action });
                    ctx.close_popup(ctx.id());
                }
                ctx.set_handled();
            }
            _ => {}
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    /// 面板以悬停高亮表示当前命令，不画框架焦点框。
    fn focus_visual(&self) -> bool {
        false
    }

    fn accessibility(&self) -> Option<kanesumi_element::AccessInfo> {
        Some(kanesumi_element::AccessInfo::new(kanesumi_element::AccessRole::Group, String::from("命令条"), None, None))
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use kanesumi_core::Size;
    use kanesumi_element::testing::TestHarness;
    use kanesumi_element::{
        Align, Event, EventCtx, Insets, Key, LayoutProps, MeasureCtx, PaintCtx, Widget, WidgetId,
    };

    /// 最小打开者：点击 / Enter 时打开命令条。`at` 为 Some 走点锚定，否则锚下缘。
    struct Opener {
        at: Option<Point>,
    }

    impl Widget for Opener {
        fn measure(&mut self, _: &mut MeasureCtx, _: Size) -> Size {
            Size::new(120.0, 32.0)
        }
        fn paint(&mut self, _: &mut PaintCtx, _: &mut Scene) {}
        fn event(&mut self, ctx: &mut EventCtx, event: &Event) {
            let open = |ctx: &mut EventCtx, keyboard: bool, at: Option<Point>| {
                let cmds = CommandButton::text_command_bar();
                match at {
                    Some(p) => {
                        MetroCommandBarFlyout::open_at(ctx, cmds, p, keyboard);
                    }
                    None => {
                        MetroCommandBarFlyout::open_below(ctx, cmds, keyboard);
                    }
                }
            };
            match event {
                Event::Click => open(ctx, false, self.at),
                Event::KeyDown {
                    key: Key::Enter, ..
                } => {
                    open(ctx, true, self.at);
                    ctx.set_handled();
                }
                _ => {}
            }
        }
        fn focusable(&self) -> bool {
            true
        }
    }

    fn harness(at: Option<Point>) -> (TestHarness, WidgetId) {
        let mut h = TestHarness::new(600.0, 400.0);
        let id = h.tree.insert_with(
            h.root(),
            Opener { at },
            LayoutProps::default()
                .with_h_align(Align::Start)
                .with_v_align(Align::Start)
                .with_margin(Insets::new(20.0, 20.0, 0.0, 0.0)),
        );
        h.frame();
        (h, id)
    }

    fn only_popup(h: &TestHarness) -> WidgetId {
        let mut it = h.tree.popups();
        let p = it.next().expect("命令条应已打开");
        assert!(it.next().is_none(), "同一时刻只应有一个弹层");
        p
    }

    fn first_button_center(panel: Rect) -> Point {
        Point::new(
            panel.origin.x + COMMANDBAR_BORDER + COMMANDBAR_BUTTON_SIZE / 2.0,
            panel.origin.y + COMMANDBAR_BORDER + COMMANDBAR_BUTTON_SIZE / 2.0,
        )
    }

    #[test]
    fn click_opens_below_and_command_click_emits_and_closes() {
        let (mut h, owner) = harness(None);
        h.click(owner);
        let p = only_popup(&h);
        assert!(h.rect(p).origin.y >= h.rect(owner).bottom(), "命令条在锚点下方");
        h.click_at(first_button_center(h.rect(p)));
        assert_eq!(
            h.take::<CommandInvoked>(),
            vec![(p, CommandInvoked { owner, index: 0, action: None })]
        );
        assert!(h.tree.popups().next().is_none(), "点命令后关闭");
    }

    #[test]
    fn open_at_places_panel_top_left_at_point() {
        let at = Point::new(300.0, 120.0);
        let (mut h, owner) = harness(Some(at));
        h.click(owner);
        let p = only_popup(&h);
        let r = h.rect(p);
        assert!((r.origin.x - at.x).abs() < 0.5 && (r.origin.y - at.y).abs() < 0.5, "点锚定 {r:?}");
    }

    #[test]
    fn keyboard_open_focus_inside_escape_returns_focus() {
        let (mut h, owner) = harness(None);
        h.tab();
        assert_eq!(h.tree.focused(), Some(owner));
        h.key(Key::Enter);
        let p = only_popup(&h);
        assert_eq!(h.tree.focused(), Some(p), "键盘打开焦点入面板");
        h.key(Key::Escape);
        assert_eq!(h.tree.focused(), Some(owner), "Esc 关闭后焦点回打开者");
        assert!(h.tree.popups().next().is_none());
    }

    #[test]
    fn outside_click_dismisses() {
        let (mut h, owner) = harness(None);
        h.click(owner);
        assert!(h.tree.popups().next().is_some());
        h.click_at(Point::new(580.0, 390.0));
        assert!(h.tree.popups().next().is_none(), "点外部关闭");
    }

    #[test]
    fn passes_insurance_checks_while_open() {
        let (mut h, owner) = harness(None);
        h.click(owner);
        let p = only_popup(&h);
        h.assert_contained();
        h.assert_no_hit_outside(owner);
        h.assert_paint_within(owner, Insets::ZERO);
        h.assert_paint_within(p, Insets::ZERO);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_canvas::SceneCommand;

    fn find_font() -> Option<std::path::PathBuf> {
        if let Ok(p) = std::env::var("KANESUMI_TEST_FONT") {
            let p = std::path::PathBuf::from(p);
            if p.exists() {
                return Some(p);
            }
        }
        for p in [
            "C:/Windows/Fonts/segoeui.ttf",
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

    fn font_available() -> bool {
        find_font().is_some()
    }

    #[test]
    fn default_text_commands() {
        let bar = MetroCommandBarFlyout::text_commands();
        assert_eq!(bar.commands.len(), 4);
        assert_eq!(bar.commands[0].action, CommandBarAction::Copy);
        assert_eq!(bar.commands[1].action, CommandBarAction::Cut);
        assert_eq!(bar.commands[2].action, CommandBarAction::Paste);
        assert_eq!(bar.commands[3].action, CommandBarAction::SelectAll);
    }

    #[test]
    fn panel_size_scales_with_commands() {
        let one = MetroCommandBarFlyout::new(vec![CommandButton::new("A", "a", CommandBarAction::Custom(0))]);
        let four = MetroCommandBarFlyout::text_commands();
        assert!(four.panel_size().width > one.panel_size().width);
        assert_eq!(four.panel_size().width, 4.0 * 40.0 + 2.0);
        assert_eq!(four.panel_size().height, 40.0 + 2.0);
    }

    #[test]
    fn place_above_anchor_centered() {
        let bar = MetroCommandBarFlyout::text_commands();
        let screen = Rect::new(0.0, 0.0, 800.0, 600.0);
        let anchor = Rect::new(200.0, 300.0, 120.0, 20.0);
        let r = bar.place(anchor, screen);
        // 居中：命令条中心 ≈ 选区中心
        assert!((r.center().x - anchor.center().x).abs() < 1.0, "水平居中");
        // 上方：下缘 ≈ 选区上缘 - 4
        assert!((r.bottom() - (anchor.origin.y - 4.0)).abs() < 1.0, "贴选区上缘");
        // 面板在屏幕内
        assert!(r.origin.x >= 0.0 && r.right() <= screen.right());
    }

    #[test]
    fn place_flips_below_when_no_room_above() {
        let bar = MetroCommandBarFlyout::text_commands();
        let screen = Rect::new(0.0, 0.0, 800.0, 600.0);
        let anchor = Rect::new(200.0, 10.0, 120.0, 20.0); // 紧贴顶部
        let r = bar.place(anchor, screen);
        assert!(r.origin.y >= anchor.bottom() + 4.0 - 0.01, "上方不足翻到下方");
    }

    #[test]
    fn place_clamps_right_edge() {
        let bar = MetroCommandBarFlyout::text_commands();
        let screen = Rect::new(0.0, 0.0, 300.0, 600.0);
        let anchor = Rect::new(250.0, 300.0, 40.0, 20.0); // 右缘
        let r = bar.place(anchor, screen);
        assert!(r.right() <= screen.right() + 0.01, "命令条右缘不越屏");
    }

    /// 选区贴左缘：面板左缘应夹紧到 screen.origin.x，不越屏左。
    #[test]
    fn place_clamps_left_edge() {
        let bar = MetroCommandBarFlyout::text_commands();
        let screen = Rect::new(0.0, 0.0, 800.0, 600.0);
        // 选区紧贴左缘，中心 x=20（远小于半个命令条宽 82）
        let anchor = Rect::new(0.0, 300.0, 40.0, 20.0);
        let r = bar.place(anchor, screen);
        assert!(r.origin.x >= screen.origin.x - 0.01, "命令条不越屏左");
        assert_eq!(r.origin.x, 0.0, "贴屏左");
    }

    /// 屏幕比面板窄：面板宽收缩到可用区（旧行为是「宽保持、画出屏外」，由宿主自行裁剪 ——
    /// 统一规则不再允许弹层画到工作区外，内容超出由弹层自己裁剪）。
    #[test]
    fn place_clamps_when_panel_wider_than_screen() {
        let bar = MetroCommandBarFlyout::text_commands();
        // 面板 4×40 + 2 = 162；屏 100 → 无法容纳
        let screen = Rect::new(0.0, 0.0, 100.0, 600.0);
        let anchor = Rect::new(20.0, 300.0, 40.0, 20.0);
        let r = bar.place(anchor, screen);
        assert_eq!(r.origin.x, 0.0, "面板宽 > 屏 → 靠左夹紧");
        assert_eq!(r.size.width, 100.0, "宽收缩到可用区，不画出屏外");
        assert!(r.right() <= screen.right() + 0.01);
    }

    /// 多按钮布局（8 个自定义命令）—— panel_size 线性增长，命中覆盖全部按钮。
    #[test]
    fn many_buttons_layout_and_hit() {
        let cmds: Vec<CommandButton> = (0..8)
            .map(|i| CommandButton::new("●", format!("cmd{i}"), CommandBarAction::Custom(i)))
            .collect();
        let mut bar = MetroCommandBarFlyout::new(cmds);
        assert_eq!(bar.panel_size().width, 8.0 * 40.0 + 2.0);
        let screen = Rect::new(0.0, 0.0, 800.0, 600.0);
        let anchor = Rect::new(300.0, 300.0, 200.0, 20.0);
        bar.panel_rect = bar.place(anchor, screen);
        // 命中每个按钮中心 —— 应各自返回对应 Custom(i)
        for i in 0..8 {
            let cx = bar.panel_rect.origin.x + COMMANDBAR_BORDER + (i as f32 + 0.5) * COMMANDBAR_BUTTON_SIZE;
            let p = Point::new(cx, bar.panel_rect.origin.y + 20.0);
            assert_eq!(
                bar.hit_command(p),
                Some(CommandBarAction::Custom(i)),
                "第 {i} 个按钮命中失败"
            );
        }
    }

    /// 命中越过按钮序列末尾（点面板内但超出最后一个按钮的 x 范围）应返回 None。
    /// 场景：面板宽含边框补偿，最右侧 1px 属于边框而非按钮。
    #[test]
    fn hit_command_returns_none_past_last_button() {
        let mut bar = MetroCommandBarFlyout::text_commands();
        let screen = Rect::new(0.0, 0.0, 800.0, 600.0);
        let anchor = Rect::new(200.0, 300.0, 120.0, 20.0);
        bar.panel_rect = bar.place(anchor, screen);
        // 越过最后按钮末尾（面板 right - 边框 = 命令条按钮区末尾）
        let past = Point::new(bar.panel_rect.right() + 5.0, bar.panel_rect.origin.y + 20.0);
        assert_eq!(bar.hit_command(past), None, "面板外应无命中");
    }

    #[test]
    fn hit_command_maps_buttons() {
        let mut bar = MetroCommandBarFlyout::text_commands();
        let screen = Rect::new(0.0, 0.0, 800.0, 600.0);
        let anchor = Rect::new(200.0, 300.0, 120.0, 20.0);
        bar.panel_rect = bar.place(anchor, screen);
        let panel = bar.panel_rect;
        // 第 2 个按钮（index 1）中心
        let p = Point::new(
            panel.origin.x + 1.0 + 1.5 * 40.0,
            panel.origin.y + 20.0,
        );
        assert_eq!(bar.hit_command(p), Some(CommandBarAction::Cut));
        // 面板外
        assert_eq!(bar.hit_command(Point::new(5.0, 5.0)), None);
    }

    #[test]
    fn hover_tracks_button() {
        let mut bar = MetroCommandBarFlyout::text_commands();
        let screen = Rect::new(0.0, 0.0, 800.0, 600.0);
        let anchor = Rect::new(200.0, 300.0, 120.0, 20.0);
        bar.panel_rect = bar.place(anchor, screen);
        let p = Point::new(bar.panel_rect.origin.x + 1.0 + 0.5 * 40.0, bar.panel_rect.origin.y + 20.0);
        bar.hover(p);
        assert_eq!(bar.hovered, Some(0));
        bar.hover(Point::new(5.0, 5.0));
        assert_eq!(bar.hovered, None);
    }

    #[test]
    fn open_close_anim() {
        let mut bar = MetroCommandBarFlyout::text_commands();
        let screen = Rect::new(0.0, 0.0, 800.0, 600.0);
        bar.open(Rect::new(100.0, 100.0, 80.0, 20.0), screen);
        assert!(bar.anim.is_visible());
        for _ in 0..120 {
            bar.update(1.0 / 60.0);
        }
        assert_eq!(bar.state(), PopupState::Open);
        bar.close();
        for _ in 0..120 {
            bar.update(1.0 / 60.0);
        }
        assert_eq!(bar.state(), PopupState::Closed);
    }

    #[test]
    fn render_emits_panel_and_icons() {
        if !font_available() {
            return;
        }
        let engine = TextEngine::load(find_font().unwrap()).unwrap();
        let theme = MetroTheme::ether_dark();
        let mut bar = MetroCommandBarFlyout::text_commands();
        let screen = Rect::new(0.0, 0.0, 800.0, 600.0);
        bar.open(Rect::new(200.0, 300.0, 120.0, 20.0), screen);
        bar.update(1.0);
        let mut scene = Scene::default();
        bar.render(&theme, &engine, &mut scene);
        // 面板底 + 边框 + 4 图标
        let fills = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::FillRect { .. }))
            .count();
        assert_eq!(fills, 1, "一个面板底");
        let texts = scene
            .commands
            .iter()
            .filter(|c| matches!(c, SceneCommand::Text { .. }))
            .count();
        assert_eq!(texts, 4, "4 个命令图标");
    }

    /// RM-1028-5 回归（k-framework-fix1 消费方 2/3）：走真实控件对象，稳态开后关闭，
    /// 第一帧面板进度 ≥ 0.9。
    #[test]
    fn close_from_steady_open_keeps_first_frame() {
        let mut bar = MetroCommandBarFlyout::new(vec![CommandButton::new(
            "\u{E8C8}",
            "复制",
            CommandBarAction::Copy,
        )]);
        bar.open(
            Rect::new(0.0, 0.0, 100.0, 30.0),
            Rect::new(0.0, 0.0, 800.0, 600.0),
        );
        for _ in 0..60 {
            bar.update(1.0 / 60.0);
        }
        assert!(bar.anim.is_open());
        bar.close();
        bar.update(1.0 / 60.0);
        assert!(
            bar.anim.panel_progress() >= 0.9,
            "稳态关闭第一帧面板进度 {}，不得跳 0",
            bar.anim.panel_progress()
        );
    }

    /// 命令按钮的名称 / 快捷键文本取自注册表，改绑后 `sync_actions` 跟着变（tp-b3）。
    #[test]
    fn command_button_reads_registry_name_and_shortcut() {
        let mut registry = kanesumi_element::ActionRegistry::new();
        registry
            .register(
                kanesumi_element::ActionEntry::new("save", "保存")
                    .with_shortcut("Ctrl+S")
                    .unwrap(),
            )
            .unwrap();
        let button = CommandButton::from_action("S", 0, &registry, "save").unwrap();
        assert_eq!(button.name, "保存");
        assert_eq!(button.shortcut.as_deref(), Some("Ctrl+S"));
        assert_eq!(button.action, CommandBarAction::Custom(0));

        let mut bar = MetroCommandBarFlyout::new(vec![button]);
        registry
            .set_shortcut(
                &kanesumi_element::ActionId::new("save"),
                Some(kanesumi_element::parse_keyspec("Ctrl+Shift+S").unwrap()),
            )
            .unwrap();
        bar.sync_actions(&registry);
        assert_eq!(bar.commands[0].shortcut.as_deref(), Some("Ctrl+Shift+S"));
        assert!(CommandButton::from_action("S", 0, &registry, "missing").is_none());
    }
}
