// titlebar_extend —— tb-1 示例：侧栏贴顶、标题栏行含返回键与应用名。
//
// WinUI 2 对应物：`CoreApplicationViewTitleBar.ExtendViewIntoTitleBar = true` +
// `Window.SetTitleBar(titleRow)`。外框与三枚系统按钮仍由外壳画，应用只声明三件事：
//   - `AppConfig::with_extends_content_into_titlebar()`（意图）；
//   - `TreeApp::title_bar()`（拖动区；其内交互子元素照常收输入）；
//   - `TreeApp::on_title_bar_insets()`（用 `right` 给系统按钮留位）。
//
// 运行（Linux Wayland）：
//   KANESUMI_CSD=client KANESUMI_APPEARANCE=win10 \
//     cargo run -p kanesumi-harness --example titlebar_extend

use kanesumi_controls::{ButtonClicked, MetroButton};
use kanesumi_core::{MetroTheme, ThemeColor};
use kanesumi_element::widgets::{Border, Label, Stack};
use kanesumi_element::{Action, Align, Insets, LayoutProps, Tree, WidgetId};
use kanesumi_harness::{AppConfig, EtherRole, TitleBarInsets, TreeApp};

const SIDEBAR_W: f32 = 220.0;
const TITLEBAR_H: f32 = 44.0;

struct TitleBarDemo {
    config: AppConfig,
    theme: MetroTheme,
    bar: Option<WidgetId>,
    /// 系统按钮占位（宽度由 `on_title_bar_insets` 的 `right` 决定）。
    spacer: Option<WidgetId>,
    status: Option<WidgetId>,
    back_count: u32,
}

fn fill() -> LayoutProps {
    LayoutProps::default()
        .with_h_align(Align::Stretch)
        .with_v_align(Align::Stretch)
}

fn start() -> LayoutProps {
    LayoutProps::default().with_h_align(Align::Start)
}

impl TreeApp for TitleBarDemo {
    fn config(&self) -> &AppConfig {
        &self.config
    }

    fn theme(&self) -> MetroTheme {
        self.theme
    }

    fn build(&mut self, tree: &mut Tree) {
        // 整窗背景：延伸后标题栏区域也是应用内容，没人铺底就会露出未绘制区（黑）。
        let root = tree.insert_with(
            tree.root(),
            Border::new().background(ThemeColor::Background),
            fill(),
        );
        let row = tree.insert_with(root, Stack::row(), fill());

        // 侧栏贴顶：父行从内容 y=0 起，侧栏不缩进 —— 延伸后才能做到的形态。
        let sidebar = tree.insert_with(
            row,
            Border::new()
                .background(ThemeColor::SurfaceVariant)
                .padding(Insets::new(16.0, 16.0, 16.0, 16.0)),
            LayoutProps::default()
                .with_width(Some(SIDEBAR_W))
                .with_v_align(Align::Stretch),
        );
        let nav = tree.insert(sidebar, Stack::column().with_spacing(10.0));
        tree.insert_with(
            nav,
            Label::new("Kanesumi")
                .style(self.theme.typography.title)
                .color(ThemeColor::OnSurface),
            start(),
        );
        for item in ["主页", "文档", "设置"] {
            tree.insert_with(
                nav,
                Label::new(item).color(ThemeColor::OnSurfaceVariant),
                start(),
            );
        }

        let main = tree.insert_with(row, Stack::column(), fill().with_grow(1.0));
        self.build_title_bar(tree, main);
        self.build_content(tree, main);
    }

    fn title_bar(&self) -> Option<WidgetId> {
        self.bar
    }

    fn on_title_bar_insets(&mut self, tree: &mut Tree, insets: TitleBarInsets) {
        // 延伸时给右侧三枚系统按钮留位；SSD / 未延伸时 right = 0，行当普通行。
        if let Some(id) = self.spacer {
            tree.update_props(id, |p| p.width = Some(insets.right.max(0.0)));
        }
    }

    fn on_action(&mut self, tree: &mut Tree, _from: WidgetId, action: Action) {
        if !action.is::<ButtonClicked>() {
            return;
        }
        self.back_count += 1;
        if let Some(id) = self.status {
            let n = self.back_count;
            tree.edit::<Label, _>(id, |label, _| label.text = format!("返回键：{n} 次"));
        }
    }
}

impl TitleBarDemo {
    /// 标题栏行 = 拖动区：Border 只给左内边距、无背景 → 空白穿透给外框判拖动。
    fn build_title_bar(&mut self, tree: &mut Tree, main: WidgetId) {
        let bar = tree.insert_with(
            main,
            Border::new().padding(Insets::new(12.0, 0.0, 0.0, 0.0)),
            LayoutProps::default()
                .with_height(Some(TITLEBAR_H))
                .with_h_align(Align::Stretch)
                .with_v_align(Align::Start),
        );
        let bar_row = tree.insert_with(bar, Stack::row().with_spacing(10.0), fill());
        tree.insert_with(
            bar_row,
            MetroButton::new("←"),
            LayoutProps::default()
                .with_width(Some(40.0))
                .with_height(Some(32.0))
                .with_v_align(Align::Center),
        );
        tree.insert_with(
            bar_row,
            Label::new("Kanesumi 文档")
                .style(self.theme.typography.subtitle)
                .color(ThemeColor::OnSurface),
            LayoutProps::default().with_v_align(Align::Center),
        );
        self.spacer = Some(tree.insert_with(
            bar_row,
            Border::new(),
            LayoutProps::default()
                .with_width(Some(0.0))
                .with_h_align(Align::End),
        ));
        self.bar = Some(bar);
    }

    fn build_content(&mut self, tree: &mut Tree, main: WidgetId) {
        let content = tree.insert_with(
            main,
            Border::new().padding(Insets::all(28.0)),
            fill().with_grow(1.0),
        );
        let col = tree.insert(content, Stack::column().with_spacing(10.0));
        tree.insert_with(
            col,
            Label::new("内容区从窗口顶边开始")
                .style(self.theme.typography.title)
                .color(ThemeColor::OnBackground),
            start(),
        );
        self.status = Some(tree.insert_with(
            col,
            Label::new("返回键：0 次").color(ThemeColor::OnBackground),
            start(),
        ));
        tree.insert_with(
            col,
            Label::new("拖标题栏空白处移动窗口；点返回键照常收输入。")
                .color(ThemeColor::OnSurfaceVariant),
            start(),
        );
    }
}

#[cfg(target_os = "linux")]
fn main() {
    let demo = TitleBarDemo {
        config: AppConfig::new(
            "org.ether.kanesumi.titlebar",
            "标题栏延伸",
            EtherRole::Browser,
            960.0,
            640.0,
        )
        .with_extends_content_into_titlebar(),
        theme: MetroTheme::ether_light(),
        bar: None,
        spacer: None,
        status: None,
        back_count: 0,
    };
    kanesumi_harness::platform::run(Box::leak(Box::new(kanesumi_harness::TreeHost::new(demo))));
}

#[cfg(not(target_os = "linux"))]
fn main() {}

