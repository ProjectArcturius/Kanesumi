// pages —— 控件页示例（dg-2 起的 `PageBuilder` 范式）。
//
// 旧即时模式页面（`GalleryPage` / `page_tree` / `palette`）随 dg-3b 退役。

pub mod acrylic;
pub mod animated_icon;
pub mod app_bar_button;
pub mod app_bar_separator;
pub mod app_bar_toggle_button;
pub mod border;
pub mod breadcrumb_bar;
pub mod button;
pub mod calendar_date_picker;
pub mod calendar_view;
pub mod candidate_window;
pub mod color_picker;
pub mod command_bar_flyout;
pub mod dropdown_menu;
pub mod expander;
pub mod flyout;
pub mod frame;
pub mod grid;
pub mod grid_view;
pub mod home;
pub mod hyperlink_button;
pub mod image;
pub mod info_badge;
pub mod info_bar;
pub mod list_view;
pub mod menu_bar;
pub mod menu_flyout;
pub mod migrated;
pub mod navigation_view;
pub mod pager_control;
pub mod parallax_view;
pub mod person_picture;
pub mod pips_pager;
pub mod radio_buttons;
pub mod rating_control;
pub mod repeat_button;
pub mod reveal;
pub mod scroll_view;
pub mod settings;
pub mod split_button;
pub mod stack_panel;
pub mod surface;
pub mod swipe_control;
pub mod tab_view;
pub mod table;
pub mod teaching_tip;
pub mod text_block;
pub mod title_bar;
pub mod toggle_button;
pub mod toggle_split_button;
pub mod tooltip;
pub mod tree_view;
pub mod two_pane_view;
pub mod variable_sized_wrap_grid;

/// 页测试的公共夹具（dg-5a）：建页 → 出帧 → 把动作回灌给页 handler。
///
/// 与 `button.rs` 里的局部夹具同构，只是四个新页共用一份，避免每页抄一遍转发逻辑。
#[cfg(test)]
pub(crate) mod test_support {
    use kanesumi_core::MetroTheme;
    use kanesumi_harness::element::testing::TestHarness;
    use kanesumi_harness::element::widgets::Border;

    use crate::page::{PageBuilder, SharedPage};

    /// 建一页并出到稳态。
    pub fn build(
        width: f32,
        height: f32,
        install: impl FnOnce(&mut PageBuilder<'_>, SharedPage),
    ) -> (TestHarness, SharedPage) {
        kanesumi_i18n::register(crate::GALLERY);
        let mut h = TestHarness::new(width, height);
        let host = h.tree.insert(h.root(), Border::new());
        let shared = SharedPage::default();
        let mut page =
            PageBuilder::new(&mut h.tree, host, MetroTheme::ether_dark(), shared.clone());
        install(&mut page, shared.clone());
        h.frame();
        (h, shared)
    }

    /// 模拟外壳的 `on_action` 转发（TestHarness 只收集动作，不调 App）。
    pub fn dispatch(h: &mut TestHarness, shared: &SharedPage) {
        // 必须一次取走全部动作：`take::<T>()` 会清空队列并丢弃其它类型。
        let actions = h.tree.take_actions();
        let mut slot = shared.borrow_mut();
        let Some(handler) = slot.action.as_mut() else {
            return;
        };
        for (from, action) in actions {
            handler(&mut h.tree, from, &action);
        }
    }
}
