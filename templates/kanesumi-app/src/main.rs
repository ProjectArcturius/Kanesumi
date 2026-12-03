// Kanesumi 应用模板 —— 一个能编、能跑的完整小应用。
//
// 覆盖第三方应用起步要用的四件事（参 docs/GETTING_STARTED.md）：
// 1. `TreeApp`：整页由元素树写，不手算 `Rect`、不写命中函数；
// 2. 两页导航：导航按钮只改页面容器的 `visible`，不重建树；
// 3. 表单 + 列表：`form::Form` 的语义块与 `MetroList`，状态改动经 `tree.edit` 回写；
// 4. 一项平台服务：系统通知走 `kanesumi_platform::Platform` 的请求 / 事件队列，
//    服务不可用时只改状态行（`Unavailable` 是正常退化路径，不 panic）。
//
// 换应用时只改三处：`AppConfig` 的 app_id / 标题、页面内容、`on_action` 的动作分发。

use kanesumi_controls::form::{self, Form};
use kanesumi_controls::{
    ButtonClicked, ListSelectionChanged, MetroButton, MetroList, MetroTextBox, SwitchToggled,
    TextChanged,
};
use kanesumi_core::{MetroTheme, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{Action, Align, Insets, LayoutProps, Tree, WidgetId};
use kanesumi_harness::{AppConfig, EtherRole, TreeApp};
use kanesumi_platform::notify::Notification;
use kanesumi_platform::{Platform, PlatformEvent, RequestId};

/// 应用身份（反域名）。`.desktop` 与本文件必须一致。
const APP_ID: &str = "org.example.kanesumi.template";

/// 模板里两页的名字与初始条目。
const PAGES: [&str; 2] = ["表单", "列表"];

struct TemplateApp {
    config: AppConfig,
    theme: MetroTheme,
    /// 当前页（0 = 表单，1 = 列表）。
    page: usize,
    /// 表单里的输入框内容（`TextChanged` 回写）。
    draft: String,
    /// 表单里的开关状态。
    notify_on_save: bool,
    /// 列表数据源；`MetroList` 只持有渲染副本。
    items: Vec<String>,
    /// 平台服务句柄（外壳在启动时经 `set_platform` 推过来）。
    platform: Option<Platform>,
    /// 最近一次通知请求的 id：只认自己发的那条回执，别把外观订阅的失败显示出来。
    pending_notify: Option<RequestId>,
    /// 启动时查一次通知服务能力：这条请求-事件本身就证明平台服务通了（回执写在平台行）。
    caps_request: Option<RequestId>,
    ids: Ids,
}

#[derive(Default)]
struct Ids {
    status: Option<WidgetId>,
    platform_status: Option<WidgetId>,
    page_body: [Option<WidgetId>; 2],
    nav: [Option<WidgetId>; 2],
    name_box: Option<WidgetId>,
    list: Option<WidgetId>,
    save: Option<WidgetId>,
    notify: Option<WidgetId>,
    add: Option<WidgetId>,
    clear: Option<WidgetId>,
}

fn start() -> LayoutProps {
    LayoutProps {
        h_align: Align::Start,
        ..LayoutProps::default()
    }
}

impl TemplateApp {
    fn new() -> Self {
        Self {
            // `with_single_instance` 让第二个进程把参数转给首实例后退出（D-Bus 不可用时静默退化）。
            config: AppConfig::new(
                APP_ID,
                "Kanesumi 应用模板",
                EtherRole::Browser,
                720.0,
                700.0,
            )
            .with_single_instance(),
            theme: MetroTheme::ether_dark(),
            page: 0,
            draft: String::new(),
            notify_on_save: true,
            items: vec![
                "第一条：用 form::Form 写表单".to_string(),
                "第二条：用 MetroList 写列表".to_string(),
            ],
            platform: None,
            pending_notify: None,
            caps_request: None,
            ids: Ids::default(),
        }
    }

    /// 状态行：整页共用一行，平台回执与操作结果都写这里。
    fn set_status(&self, tree: &mut Tree, text: impl Into<String>) {
        if let Some(id) = self.ids.status {
            let text = text.into();
            tree.edit::<Label, _>(id, |l, _| l.text = text);
        }
    }

    /// 平台行：服务能力 / 不可用原因写这一行，与操作状态行分开。
    fn set_platform_status(&self, tree: &mut Tree, text: impl Into<String>) {
        if let Some(id) = self.ids.platform_status {
            let text = text.into();
            tree.edit::<Label, _>(id, |l, _| l.text = text);
        }
    }

    /// 列表数据变了：把副本写回控件并让状态行跟着动。
    fn refresh_list(&self, tree: &mut Tree) {
        if let Some(id) = self.ids.list {
            let rows = self.items.clone();
            tree.edit::<MetroList, _>(id, |l, _| l.rows = rows);
        }
    }

    /// 翻页只改两个容器的 `visible`：树结构、控件身份、焦点顺序都不变。
    fn show_page(&mut self, tree: &mut Tree, page: usize) {
        self.page = page.min(PAGES.len() - 1);
        for (i, id) in self.ids.page_body.iter().enumerate() {
            if let Some(id) = id {
                let visible = i == self.page;
                tree.update_props(*id, |p| p.visible = visible);
            }
        }
        self.set_status(tree, format!("当前页：{}", PAGES[self.page]));
    }

    /// 表单页：页面标题 + 输入框 + 开关 + 两个按钮（按钮同一行，页面高度才装得进 720×700）。
    fn build_form_page(&mut self, tree: &mut Tree, parent: WidgetId) {
        let mut f = Form::new(parent);
        f.page_title(tree, "新建条目");
        let name = f.labeled(
            tree,
            "条目文字",
            MetroTextBox::with_placeholder("输入后按「保存条目」"),
            Some("输入框的文字经 TextChanged 动作回到应用状态。"),
        );
        // 输入类控件按内容定宽会偏窄，页面里给它一个可用的设计宽度。
        tree.update_props(name, |p| p.width = Some(360.0));
        self.ids.name_box = Some(name);

        f.toggle(
            tree,
            "保存时发系统通知",
            self.notify_on_save,
            Some("真正调用平台服务；没有通知服务时状态行写「不可用」。"),
        );

        f.section(tree, "动作", false);
        let row = f.row_block(tree, form::ITEM_MB);
        let line = tree.insert_with(row, Stack::row().with_spacing(12.0), start());
        self.ids.save = Some(tree.insert(line, MetroButton::new("保存条目")));
        self.ids.notify = Some(tree.insert(line, MetroButton::new("单独发一条通知")));
    }

    /// 列表页：一个 `MetroList` + 增删按钮。
    fn build_list_page(&mut self, tree: &mut Tree, parent: WidgetId) {
        let mut f = Form::new(parent);
        f.page_title(tree, "列表");
        f.section(tree, "条目", true);
        let block = f.block(tree, 0.0, form::ITEM_MB);
        let list = tree.insert_with(
            block,
            MetroList::new(self.items.clone()),
            LayoutProps {
                // 200 = 两页都装得进 720×700 窗口（元素树暂无滚动容器，参 docs/GETTING_STARTED.md §七）。
                height: Some(200.0),
                ..LayoutProps::default()
            },
        );
        self.ids.list = Some(list);
        f.note(tree, "列表自带滚动、选中与键盘导航；选中项经 ListSelectionChanged 回来。");

        let row = f.row_block(tree, form::ITEM_MB);
        let line = tree.insert_with(row, Stack::row().with_spacing(12.0), start());
        self.ids.add = Some(tree.insert(line, MetroButton::new("加一条示例")));
        self.ids.clear = Some(tree.insert(line, MetroButton::new("清空")));
    }

    fn send_notification(&mut self, tree: &mut Tree) {
        let Some(platform) = &self.platform else {
            self.set_status(tree, "平台服务未接入（外壳没有 enable_platform）");
            return;
        };
        let id = platform.notify(
            Notification::new("Kanesumi 应用模板")
                .with_app_name("Kanesumi 应用模板")
                .with_body("这条通知由模板应用经平台服务发出。")
                .with_timeout_ms(5_000),
        );
        self.pending_notify = Some(id);
        self.set_status(tree, "已发通知请求，等待服务端回执…");
    }
}

impl TreeApp for TemplateApp {
    fn config(&self) -> &AppConfig {
        &self.config
    }

    fn theme(&self) -> MetroTheme {
        self.theme
    }

    fn build(&mut self, tree: &mut Tree) {
        let t = self.theme.typography;
        let page = tree.insert(
            tree.root(),
            Border::new()
                .background(ThemeColor::Background)
                .padding(Insets::all(24.0)),
        );
        let col = tree.insert(page, Stack::column().with_spacing(12.0));
        tree.insert(col, Label::new("Kanesumi 应用模板").style(t.subheader));
        tree.insert(
            col,
            Label::new(
                "一个能编、能跑的最小完整应用：元素树、两页导航、表单、列表、平台服务各一处。",
            )
            .color(ThemeColor::OnSurfaceVariant)
            .wrap(Some(2)),
        );

        // 导航条：两个按钮，`from` 区分是谁被点了。
        let nav = tree.insert(col, Stack::row().with_spacing(8.0));
        for (i, name) in PAGES.iter().enumerate() {
            self.ids.nav[i] = Some(tree.insert_with(nav, MetroButton::new(*name), start()));
        }

        // 两页都建好，靠 `visible` 切换；首帧只显示第 0 页。
        let mut bodies = [None, None];
        for (i, body) in bodies.iter_mut().enumerate() {
            // 页列定宽 = 设置页设计宽：行内控件不会横跨整个窗口，表单读起来是 Win10 设置页的形状。
            let id = tree.insert_with(
                col,
                Stack::column().with_spacing(8.0),
                LayoutProps {
                    width: Some(form::COL_WIDTH),
                    h_align: Align::Start,
                    visible: i == self.page,
                    ..LayoutProps::default()
                },
            );
            *body = Some(id);
        }
        self.ids.page_body = bodies;
        self.build_form_page(tree, bodies[0].expect("表单页已建"));
        self.build_list_page(tree, bodies[1].expect("列表页已建"));

        // 状态行固定在最下方，翻页与发通知都写它。
        let status = tree.insert(
            col,
            Label::new(format!("当前页：{}", PAGES[self.page]))
                .color(ThemeColor::Primary),
        );
        self.ids.status = Some(status);
        let platform = tree.insert(
            col,
            Label::new("平台服务：查询通知能力…")
                .color(ThemeColor::OnSurfaceVariant)
                .wrap(Some(1)),
        );
        self.ids.platform_status = Some(platform);
    }

    fn on_action(&mut self, tree: &mut Tree, from: WidgetId, action: Action) {
        // 列表选中：其它动作都按「谁发的」分派，只有选中事件由控件给出行号。
        if let Some(sel) = action.downcast_ref::<ListSelectionChanged>() {
            if let Some(row) = self.items.get(sel.0) {
                self.set_status(tree, format!("已选择：{row}"));
            }
            return;
        }
        if let Some(changed) = action.downcast_ref::<TextChanged>() {
            self.draft = changed.0.clone();
            return;
        }
        if let Some(toggled) = action.downcast_ref::<SwitchToggled>() {
            self.notify_on_save = toggled.0;
            return;
        }
        if !action.is::<ButtonClicked>() {
            return;
        }
        let id = from;

        if self.ids.nav[0] == Some(id) {
            self.show_page(tree, 0);
        } else if self.ids.nav[1] == Some(id) {
            self.show_page(tree, 1);
        } else if self.ids.save == Some(id) {
            let text = self.draft.trim().to_string();
            if text.is_empty() {
                self.set_status(tree, "输入框是空的：先输入条目文字");
            } else {
                self.items.push(text);
                self.refresh_list(tree);
                if let Some(box_id) = self.ids.name_box {
                    tree.edit::<MetroTextBox, _>(box_id, |b, _| b.field.set_text(""));
                }
                self.draft.clear();
                self.set_status(tree, format!("已保存，共 {} 条", self.items.len()));
                if self.notify_on_save {
                    self.send_notification(tree);
                }
            }
        } else if self.ids.add == Some(id) {
            self.items.push(format!("示例条目 {}", self.items.len() + 1));
            self.refresh_list(tree);
            self.set_status(tree, format!("已加入，共 {} 条", self.items.len()));
        } else if self.ids.clear == Some(id) {
            self.items.clear();
            self.refresh_list(tree);
            self.set_status(tree, "列表已清空");
        } else if self.ids.notify == Some(id) {
            self.send_notification(tree);
        }
    }

    fn set_platform(&mut self, platform: Platform) {
        // 启动即发一次只读请求：通知服务在不在，是第三方应用最常遇到的能力差异。
        self.caps_request = Some(platform.notification_capabilities());
        self.platform = Some(platform);
    }

    fn on_platform_event(&mut self, tree: &mut Tree, event: PlatformEvent) {
        // 只认本应用发出的两条请求；外壳自己的外观订阅结果不抢这两行。
        match event {
            PlatformEvent::NotificationCapabilities { id, capabilities }
                if Some(id) == self.caps_request =>
            {
                self.caps_request = None;
                self.set_platform_status(
                    tree,
                    format!("平台服务：通知可用（能力 {} 项）", capabilities.len()),
                );
            }
            PlatformEvent::RequestFailed { id, error } if Some(id) == self.caps_request => {
                self.caps_request = None;
                // `Unavailable` 是无通知服务时的正常退化，不是崩溃。原因可能很长（含总线地址），
                // 状态行只留前 40 字，完整原因由 platform 自己写日志。
                let reason = error.to_string();
                let short: String = reason.chars().take(40).collect();
                let ellipsis = if reason.chars().count() > 40 { "…" } else { "" };
                self.set_platform_status(
                    tree,
                    format!("平台服务：通知不可用（{short}{ellipsis}）"),
                );
            }
            PlatformEvent::NotificationShown { id, .. } if Some(id) == self.pending_notify => {
                self.pending_notify = None;
                self.set_status(tree, "通知已交给通知服务端");
            }
            PlatformEvent::RequestFailed { id, error } if Some(id) == self.pending_notify => {
                self.pending_notify = None;
                self.set_status(tree, format!("通知服务不可用：{error}"));
            }
            _ => {}
        }
    }
}

#[cfg(target_os = "linux")]
fn main() {
    let mut host = kanesumi_harness::TreeHost::new(TemplateApp::new());
    // 接平台服务：系统外观（深色 / 强调色）与通知走同一条请求-事件队列。
    // 没有会话总线时自动退化为「不可用」，应用照常起窗口。
    host.enable_platform();
    kanesumi_harness::platform::run(Box::leak(Box::new(host)));
}

#[cfg(not(target_os = "linux"))]
fn main() {
    let _ = kanesumi_core::Size::ZERO;
    println!("Kanesumi 应用模板需要 Linux Wayland 会话（参 docs/GETTING_STARTED.md）。");
}

#[cfg(test)]
mod tests {
    //! 没有合成器也能验收：用元素树的测试夹具驱动同一棵树（参 `docs/ELEMENT_TREE.md` §Ⅹ E1）。
    //! 这两条用例覆盖模板的四类交互：翻页、列表增删、输入回写、保存入列表。

    use super::*;
    use kanesumi_harness::element::testing::TestHarness;

    /// 把本批动作交给应用，再出帧到稳态（外壳的主循环做的是同一件事）。
    fn pump(app: &mut TemplateApp, h: &mut TestHarness) {
        for (from, action) in h.tree.take_actions() {
            app.on_action(&mut h.tree, from, action);
        }
        h.settle();
    }

    fn harness() -> (TemplateApp, TestHarness) {
        let mut app = TemplateApp::new();
        let mut h = TestHarness::new(720.0, 700.0);
        app.build(&mut h.tree);
        h.settle();
        (app, h)
    }

    #[test]
    fn nav_switches_pages_and_list_edits() {
        let (mut app, mut h) = harness();
        let pages = [
            app.ids.page_body[0].expect("表单页"),
            app.ids.page_body[1].expect("列表页"),
        ];
        assert!(h.tree.props(pages[0]).unwrap().visible);
        assert!(!h.tree.props(pages[1]).unwrap().visible);

        h.click(app.ids.nav[1].expect("列表按钮"));
        pump(&mut app, &mut h);
        assert_eq!(app.page, 1);
        assert!(h.tree.props(pages[1]).unwrap().visible);
        assert!(!h.tree.props(pages[0]).unwrap().visible);

        let before = app.items.len();
        h.click(app.ids.add.expect("加一条按钮"));
        pump(&mut app, &mut h);
        assert_eq!(app.items.len(), before + 1);
        let list = app.ids.list.expect("列表控件");
        assert_eq!(
            h.tree.get::<MetroList>(list).unwrap().rows.len(),
            before + 1
        );

        h.click(app.ids.clear.expect("清空按钮"));
        pump(&mut app, &mut h);
        assert!(app.items.is_empty());
        assert!(h.tree.get::<MetroList>(list).unwrap().rows.is_empty());
    }

    #[test]
    fn typing_then_save_appends_entry() {
        let (mut app, mut h) = harness();
        h.click(app.ids.name_box.expect("输入框"));
        pump(&mut app, &mut h);
        h.type_text("测试条目");
        pump(&mut app, &mut h);
        assert_eq!(app.draft, "测试条目");

        h.click(app.ids.save.expect("保存按钮"));
        pump(&mut app, &mut h);
        assert_eq!(app.items.last().map(String::as_str), Some("测试条目"));
        assert_eq!(app.draft, "", "保存后输入框应清空");
    }
}
