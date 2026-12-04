// list_view —— ListView / GridView + ItemTemplate 示例页（参 de-a5 / DEFAULT_ELEGANCE_PLAN §三-5）。
//
// 左侧 1000 行歌曲列表（40×40 色块 + 两行文字 + 右侧时长），右侧 24 项专辑网格
//（176×232 磁贴：方图 + 标题 + 说明）。行高 / 内边距 / 悬停 / 选中 / 键盘 / 虚拟化 /
// 滚动条让位全由控件负责，模板只描述「一项里放什么」。
//
// 出快照 PNG（任意平台）：
//   cargo run -p kanesumi-gallery --example list_view -- --snapshot out.png 2
// 滚动到中段（第三参数 = 初始滚动像素）：
//   cargo run -p kanesumi-gallery --example list_view -- --snapshot mid.png 2 12000
//
// 交互：点击 / 方向键 / Home / End / Enter / 空格；动作回写顶部状态行。

// 快照工具按外壳契约（`App`）驱动应用，本示例显式豁免告警。
#![allow(deprecated)]

use std::path::Path;

use kanesumi_canvas::{TextAlign, text::TextEngine};
use kanesumi_controls::{GridView, ListItemInvoked, ListSelectionChanged, ListView};
use kanesumi_core::{Color, MetroTheme, Size, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{Action, Insets, LayoutProps, Tree, WidgetId};
use kanesumi_harness::{AppConfig, EtherRole, TreeApp, TreeHost};

const ROWS: usize = 1000;
const TILES: usize = 24;
const SHEET_W: f32 = 1200.0;
const SHEET_H: f32 = 820.0;
const ROW_H: f32 = 64.0;
const TILE_W: f32 = 176.0;
const TILE_H: f32 = 232.0;
const GRID_W: f32 = 380.0;
const BODY_H: f32 = 640.0;

fn song_title(i: usize) -> String {
    format!("曲目 {i:03} · Night Drive")
}

fn song_artist(i: usize) -> String {
    format!("艺人 {:02} · 专辑《城市 {:02}》", i % 17, i % 23)
}

fn song_duration(i: usize) -> String {
    format!("{}:{:02}", 2 + i % 5, (i * 7) % 60)
}

fn tile_title(i: usize) -> String {
    format!("专辑 {i:02}")
}

fn tile_desc(i: usize) -> String {
    format!("{} 首 · {} 年", 8 + i % 5, 1998 + i % 24)
}

/// 模板统一色块：色相按索引走一圈，深浅固定（深色主题上都够亮）。
fn block_color(i: usize) -> Color {
    Color::hsv((i as f32 * 0.137) % 1.0, 0.55, 0.78)
}

struct Demo {
    config: AppConfig,
    theme: MetroTheme,
    status: Option<WidgetId>,
    list: Option<WidgetId>,
    grid: Option<WidgetId>,
    initial_scroll: f32,
}

impl Demo {
    fn new(initial_scroll: f32) -> Self {
        Self {
            config: AppConfig::new(
                "org.ether.kanesumi.listview",
                "ListView / GridView",
                EtherRole::Browser,
                SHEET_W,
                SHEET_H,
            ),
            theme: MetroTheme::ether_dark(),
            status: None,
            list: None,
            grid: None,
            initial_scroll,
        }
    }

    fn set_status(&self, tree: &mut Tree, text: String) {
        if let Some(id) = self.status {
            tree.edit::<Label, _>(id, |label, _| label.text = text);
        }
    }
}

impl TreeApp for Demo {
    fn config(&self) -> &AppConfig {
        &self.config
    }

    fn theme(&self) -> MetroTheme {
        self.theme
    }

    fn build(&mut self, tree: &mut Tree) {
        let body = self.theme.typography.body;
        let caption = self.theme.typography.caption;
        let page = tree.insert(
            tree.root(),
            Border::new()
                .background(ThemeColor::Background)
                .padding(Insets::all(24.0)),
        );
        let col = tree.insert(page, Stack::column().with_spacing(12.0));
        tree.insert(
            col,
            Label::new("ListView / GridView · ItemTemplate").style(self.theme.typography.title),
        );
        self.status = Some(
            tree.insert(
                col,
                Label::new("1000 行列表 · 24 项网格 · 虚拟化 + 滚动条让位 + 键盘导航")
                    .color(ThemeColor::OnSurfaceVariant),
            ),
        );
        let row = tree.insert_with(
            col,
            Stack::row().with_spacing(24.0),
            LayoutProps::default()
                .with_height(Some(BODY_H))
                .with_grow(1.0),
        );
        let list = ListView::new(ROWS, move |b, i| {
            // 40×40 色块（v_align 由项壳默认置 Center）。
            b.push_with(
                Border::new().background(block_color(i)),
                LayoutProps::default()
                    .with_width(Some(40.0))
                    .with_height(Some(40.0)),
            );
            let text = b.push_with(
                Stack::column().with_spacing(2.0),
                LayoutProps::default().with_grow(1.0),
            );
            b.push_into(text, Label::new(song_title(i)).style(body));
            b.push_into(
                text,
                Label::new(song_artist(i))
                    .style(caption)
                    .color(ThemeColor::OnSurfaceVariant),
            );
            // 次要文字（时长）右对齐、弱化色；固定 48 宽由行尾 grow 前的固定段占位。
            b.push_with(
                Label::new(song_duration(i))
                    .style(body)
                    .align(TextAlign::Right)
                    .color(ThemeColor::OnSurfaceVariant),
                LayoutProps::default().with_width(Some(48.0)),
            );
        })
        .with_item_height(ROW_H)
        .with_initial_scroll(self.initial_scroll);
        self.list = Some(tree.insert_with(row, list, LayoutProps::default().with_grow(1.0)));
        let grid = GridView::new(TILES, Size::new(TILE_W, TILE_H), move |b, i| {
            b.push_with(
                Border::new().background(block_color(i + 3)),
                LayoutProps::default()
                    .with_width(Some(TILE_W))
                    .with_height(Some(TILE_W)),
            );
            b.push_with(
                Label::new(tile_title(i)).style(body),
                LayoutProps::default().with_width(Some(TILE_W)),
            );
            b.push_with(
                Label::new(tile_desc(i))
                    .style(caption)
                    .color(ThemeColor::OnSurfaceVariant),
                LayoutProps::default().with_width(Some(TILE_W)),
            );
        })
        .with_spacing(8.0);
        self.grid =
            Some(tree.insert_with(row, grid, LayoutProps::default().with_width(Some(GRID_W))));
    }

    fn on_action(&mut self, tree: &mut Tree, _from: WidgetId, action: Action) {
        if let Some(ListItemInvoked(i)) = action.downcast_ref::<ListItemInvoked>() {
            self.set_status(
                tree,
                format!("激活：{}（{}）", song_title(*i), song_duration(*i)),
            );
        } else if let Some(ListSelectionChanged(i)) = action.downcast_ref::<ListSelectionChanged>()
        {
            self.set_status(tree, format!("选中：{}", song_title(*i)));
        }
    }
}

fn find_font() -> Option<std::path::PathBuf> {
    if let Ok(p) = std::env::var("KANESUMI_TEST_FONT") {
        let p = std::path::PathBuf::from(p);
        if p.exists() {
            return Some(p);
        }
    }
    for p in [
        "C:/Windows/Fonts/msyh.ttc",
        "C:/Windows/Fonts/segoeui.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
    ] {
        let p = std::path::PathBuf::from(p);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn run_gui(host: TreeHost<Demo>) {
    kanesumi_harness::platform::run(Box::leak(Box::new(host)));
}

#[cfg(not(target_os = "linux"))]
fn run_gui(_host: TreeHost<Demo>) {
    println!("list_view 需要 Linux Wayland 会话；用 --snapshot <out.png> [scale] [scroll] 出图。");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let font = find_font().expect("未找到字体");
    let engine = TextEngine::load(&font).expect("字体加载失败");

    if let Some(i) = args.iter().position(|a| a == "--snapshot") {
        let out = args.get(i + 1).expect("--snapshot 需要输出路径");
        let scale = args.get(i + 2).and_then(|s| s.parse().ok()).unwrap_or(1.0);
        let scroll = args.get(i + 3).and_then(|s| s.parse().ok()).unwrap_or(0.0);
        let mut host = TreeHost::new(Demo::new(scroll));
        let (w, h) = kanesumi_harness::snapshot::render_png(
            &mut host,
            &engine,
            Size::new(SHEET_W, SHEET_H),
            scale,
            3,
            Path::new(out),
        )
        .expect("快照失败");
        println!(
            "snapshot {out} {w}x{h} scale={scale} scroll={scroll} font={}",
            font.display()
        );
        return;
    }

    run_gui(TreeHost::new(Demo::new(0.0)));
}
