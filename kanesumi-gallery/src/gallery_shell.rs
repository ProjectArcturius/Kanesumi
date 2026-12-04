use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign, icons};
use kanesumi_controls::navigation_view::{NAV_INDICATOR, NAV_ITEM_H, NAV_PANE_COMPACT};
use kanesumi_controls::{MetroIconButton, Symbol};
use kanesumi_core::{MetroTheme, Point, Rect, Size};

use crate::pages::{GalleryPage, page_tree};

const PANE_WIDTH: f32 = 208.0;
const COMPACT_BREAKPOINT: f32 = 640.0;
const PANE_TOP: f32 = 64.0;
const FOOTER_HEIGHT: f32 = 48.0;
const BODY_TOP: f32 = 108.0;
const CATALOG_TWO_COLUMNS: f32 = 464.0;
const CATALOG_ROW_H: f32 = 64.0;
const CATALOG_GAP: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Destination {
    Overview,
    Page(usize),
}

/// 侧栏当前悬停的入口：页面行或底部设置行。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NavHover {
    Destination(Destination),
    Settings,
}

/// Gallery 的位置、命中与裁剪都消费这一组矩形。参 docs/COMPOSITION.md §强制契约。
pub(super) struct GalleryShell {
    pub pane: Rect,
    pub body: Rect,
    pub footer: Rect,
    /// 侧栏底部的设置入口（主题切换）；固定在导航滚动区之外。
    pub settings: Rect,
    header: Rect,
    nav: Rect,
    compact: bool,
}

impl GalleryShell {
    pub fn new(size: Size, theme: &MetroTheme, reserve_footer: bool) -> Self {
        let spacing = theme.tokens.spacing;
        let screen = Rect::new(0.0, 0.0, size.width, size.height).normalized();
        let compact = screen.size.width < COMPACT_BREAKPOINT;
        let pane_w = (if compact {
            NAV_PANE_COMPACT
        } else {
            PANE_WIDTH
        })
        .min(screen.size.width);
        let pane = Rect::new(0.0, 0.0, pane_w, screen.size.height);
        let rail = Rect::new(pane_w, 0.0, screen.size.width - pane_w, screen.size.height);
        let pad = if compact { spacing.s16 } else { spacing.s24 };
        let footer_top = if reserve_footer {
            (screen.size.height - FOOTER_HEIGHT).max(0.0)
        } else {
            screen.size.height
        };
        let body_top = BODY_TOP.min(footer_top);
        let settings_top = (pane.bottom() - NAV_ITEM_H - spacing.s8).max(PANE_TOP);
        Self {
            pane,
            body: rail.inset(pad, body_top, pad, (screen.size.height - footer_top).max(pad)),
            footer: if reserve_footer {
                rail.inset(pad, footer_top, pad, 0.0)
            } else {
                Rect::new(rail.origin.x, screen.size.height, rail.size.width, 0.0)
            },
            header: rail.inset(
                pad,
                spacing.s24,
                pad,
                (screen.size.height - body_top).max(0.0),
            ),
            nav: pane.inset(0.0, PANE_TOP, 0.0, NAV_ITEM_H + spacing.s16),
            settings: Rect::new(0.0, settings_top, pane_w, NAV_ITEM_H),
            compact,
        }
    }

    pub fn nav_scroll_limit(&self) -> f32 {
        ((page_tree().len() + 1) as f32 * NAV_ITEM_H - self.nav.size.height).max(0.0)
    }

    pub fn nav_contains(&self, point: Point) -> bool {
        self.nav.contains(point)
    }

    pub fn settings_contains(&self, point: Point) -> bool {
        self.settings.contains(point)
    }

    fn nav_row(&self, destination: Destination, scroll: f32) -> Rect {
        let index = match destination {
            Destination::Overview => 0,
            Destination::Page(i) => i + 1,
        };
        Rect::new(
            self.nav.origin.x,
            self.nav.origin.y + index as f32 * NAV_ITEM_H - scroll,
            self.nav.size.width,
            NAV_ITEM_H,
        )
    }

    pub fn reveal_destination(&self, destination: Destination, scroll: f32) -> f32 {
        let row = self.nav_row(destination, scroll);
        let delta = if row.origin.y < self.nav.origin.y {
            row.origin.y - self.nav.origin.y
        } else {
            (row.bottom() - self.nav.bottom()).max(0.0)
        };
        (scroll + delta).clamp(0.0, self.nav_scroll_limit())
    }

    pub fn nav_at(&self, point: Point, scroll: f32) -> Option<Destination> {
        self.nav_contains(point).then_some(())?;
        destinations().find(|&destination| self.nav_row(destination, scroll).contains(point))
    }

    #[cfg(test)]
    pub fn first_page_row(&self) -> Rect {
        self.nav_row(Destination::Page(0), 0.0)
    }

    fn catalog_columns(&self) -> usize {
        if self.body.size.width >= CATALOG_TWO_COLUMNS {
            2
        } else {
            1
        }
    }

    pub fn catalog_height(&self) -> f32 {
        page_tree().len().div_ceil(self.catalog_columns()) as f32 * (CATALOG_ROW_H + CATALOG_GAP)
    }

    pub fn catalog_rect(&self, index: usize, scroll: f32) -> Rect {
        let cols = self.catalog_columns();
        let w = (self.body.size.width - CATALOG_GAP * (cols - 1) as f32) / cols as f32;
        Rect::new(
            self.body.origin.x + (index % cols) as f32 * (w + CATALOG_GAP),
            self.body.origin.y + (index / cols) as f32 * (CATALOG_ROW_H + CATALOG_GAP) - scroll,
            w,
            CATALOG_ROW_H,
        )
    }

    pub fn catalog_at(&self, point: Point, scroll: f32) -> Option<Destination> {
        self.body.contains(point).then_some(())?;
        (0..page_tree().len())
            .find(|&index| self.catalog_rect(index, scroll).contains(point))
            .map(Destination::Page)
    }

    pub fn paint_nav(
        &self,
        scene: &mut Scene,
        theme: &MetroTheme,
        engine: &TextEngine,
        selected: Destination,
        hovered: Option<NavHover>,
        scroll: f32,
    ) {
        let spacing = theme.tokens.spacing;
        let t = theme.typography;
        let colors = theme.colors;
        let hovered_destination = match hovered {
            Some(NavHover::Destination(destination)) => Some(destination),
            _ => None,
        };
        let settings_hovered = hovered == Some(NavHover::Settings);
        scene.fill_rect(
            colors.divider,
            Rect::new(self.pane.right() - 1.0, 0.0, 1.0, self.pane.size.height),
        );
        scene.push_clip(self.pane);
        let name = if self.compact { "K" } else { "Kanesumi" };
        scene.label(
            name.into(),
            Rect::new(
                spacing.s16,
                spacing.s16,
                self.pane.size.width - spacing.s16,
                t.title.line_height,
            ),
            colors.on_surface,
            t.title,
            TextAlign::Left,
        );
        scene.push_clip(self.nav);
        for destination in destinations() {
            let row = self.nav_row(destination, scroll);
            if row.intersect(self.nav).is_none() {
                continue;
            }
            let active = selected == destination;
            if hovered_destination == Some(destination) {
                scene.fill_rect(theme.indication.hover_tint, row);
            } else if active {
                scene.fill_rect(theme.indication.subtle_tint, row);
            }
            if active {
                scene.fill_rect(
                    colors.primary,
                    Rect::new(
                        row.origin.x,
                        row.center().y - NAV_INDICATOR.1 / 2.0,
                        NAV_INDICATOR.0,
                        NAV_INDICATOR.1,
                    ),
                );
            }
            let icon = MetroIconButton::with_symbol(symbol(destination), "");
            let icon_rect = Rect::new(
                row.origin.x,
                row.origin.y,
                NAV_PANE_COMPACT,
                row.size.height,
            );
            icon.render(theme, engine, icon_rect, scene);
            if !self.compact {
                let label_rect = Rect::new(
                    icon_rect.right(),
                    row.center().y - t.body.line_height / 2.0,
                    row.right() - icon_rect.right() - spacing.s8,
                    t.body.line_height,
                );
                scene.label(
                    title(destination).into(),
                    label_rect,
                    colors.on_surface,
                    t.body,
                    TextAlign::Left,
                );
            }
        }
        scene.pop_clip();

        // 设置是动作而非页面，固定在侧栏底部，不随导航列表滚动。
        // WinUI Gallery 也把唯一全局动作放在导航尾部，避免在内容区浮一条独立工具条。
        let row = self.settings;
        scene.fill_rect(
            colors.divider,
            Rect::new(
                row.origin.x + spacing.s16,
                row.origin.y - spacing.s8,
                (row.size.width - spacing.s16 * 2.0).max(0.0),
                1.0,
            ),
        );
        if settings_hovered {
            scene.fill_rect(theme.indication.hover_tint, row);
        }
        let settings_icon = MetroIconButton::with_symbol(Symbol::Setting, "");
        settings_icon.render(
            theme,
            engine,
            Rect::new(row.origin.x, row.origin.y, NAV_PANE_COMPACT, row.size.height),
            scene,
        );
        if !self.compact {
            scene.label(
                "设置".into(),
                Rect::new(
                    row.origin.x + NAV_PANE_COMPACT,
                    row.center().y - t.body.line_height / 2.0,
                    (row.size.width - NAV_PANE_COMPACT - spacing.s8).max(0.0),
                    t.body.line_height,
                ),
                colors.on_surface,
                t.body,
                TextAlign::Left,
            );
        }
        scene.pop_clip();
    }

    pub fn paint_header(&self, scene: &mut Scene, theme: &MetroTheme, destination: Destination) {
        let t = theme.typography;
        let pad = theme.tokens.spacing;
        scene.push_clip(self.header);
        scene.label(
            title(destination).into(),
            Rect::new(
                self.header.origin.x,
                self.header.origin.y,
                self.header.size.width,
                t.subheader.line_height,
            ),
            theme.colors.on_background,
            t.subheader,
            TextAlign::Left,
        );
        scene.label(
            intro(destination).into(),
            Rect::new(
                self.header.origin.x,
                self.header.origin.y + t.subheader.line_height + pad.s4,
                self.header.size.width,
                t.body.line_height,
            ),
            theme.colors.on_surface_variant,
            t.body,
            TextAlign::Left,
        );
        scene.pop_clip();
    }

    pub fn paint_catalog(
        &self,
        scene: &mut Scene,
        theme: &MetroTheme,
        engine: &TextEngine,
        hovered: Option<Destination>,
        scroll: f32,
    ) {
        let t = theme.typography;
        for i in 0..page_tree().len() {
            let destination = Destination::Page(i);
            let rect = self.catalog_rect(i, scroll);
            if rect.intersect(self.body).is_none() {
                continue;
            }
            scene.fill_rect(theme.colors.surface, rect);
            if hovered == Some(destination) {
                scene.fill_rect(theme.indication.hover_tint, rect);
            }
            scene.push_clip(rect);
            let icon = MetroIconButton::with_symbol(symbol(destination), "");
            icon.render(
                theme,
                engine,
                Rect::new(
                    rect.origin.x,
                    rect.origin.y,
                    NAV_PANE_COMPACT,
                    rect.size.height,
                ),
                scene,
            );
            let x = rect.origin.x + NAV_PANE_COMPACT;
            let w = (rect.right() - x - theme.tokens.spacing.s32).max(0.0);
            let top = rect.center().y - (t.base.line_height + t.caption.line_height) / 2.0;
            scene.label(
                title(destination).into(),
                Rect::new(x, top, w, t.base.line_height),
                theme.colors.on_surface,
                t.base,
                TextAlign::Left,
            );
            scene.label(
                intro(destination).into(),
                Rect::new(x, top + t.base.line_height, w, t.caption.line_height),
                theme.colors.on_surface_variant,
                t.caption,
                TextAlign::Left,
            );
            icons::draw(
                scene,
                icons::GlyphName::ChevronRight,
                Rect::new(rect.right() - 24.0, rect.center().y - 8.0, 16.0, 16.0),
                theme.colors.on_surface_variant,
            );
            scene.pop_clip();
        }
    }
}

fn destinations() -> impl Iterator<Item = Destination> {
    std::iter::once(Destination::Overview).chain((0..page_tree().len()).map(Destination::Page))
}

fn title(destination: Destination) -> &'static str {
    match destination {
        Destination::Overview => "控件总览",
        Destination::Page(i) => page_tree()[i].title(),
    }
}

fn intro(destination: Destination) -> &'static str {
    match destination {
        Destination::Overview => "选择一类控件，查看并操作示例。",
        Destination::Page(i) => match page_tree()[i] {
            GalleryPage::DesignTokens => "色彩、排版与富文本",
            GalleryPage::Animation => "缓动、进度条与进度环",
            GalleryPage::Controls => "按钮、开关、菜单与列表",
            GalleryPage::Input => "文本、选择、数值与虚拟列表",
            GalleryPage::Structure => "拆分窗格与状态栏",
            GalleryPage::Tiles => "磁贴尺寸、内容与分页",
            GalleryPage::Window => "窗口状态与尺寸控制",
            GalleryPage::Editor => "多行编辑、选区与复制",
        },
    }
}

fn symbol(destination: Destination) -> Symbol {
    match destination {
        Destination::Overview => Symbol::Home,
        Destination::Page(i) => match page_tree()[i] {
            GalleryPage::DesignTokens => Symbol::Highlight,
            GalleryPage::Animation => Symbol::Play,
            GalleryPage::Controls => Symbol::Bullets,
            GalleryPage::Input => Symbol::Keyboard,
            GalleryPage::Structure => Symbol::ViewAll,
            GalleryPage::Tiles => Symbol::AllApps,
            GalleryPage::Window => Symbol::Page,
            GalleryPage::Editor => Symbol::Edit,
        },
    }
}
