// platform/titlebar.rs —— ether_titlebar_v1 客户端（tb-2）：Ether SSD 下内容延伸进标题栏。
//
// 协议真源 Ether `compositor/protocol/ether-titlebar-v1.xml`；本仓放同名副本（同
// ether-composition-v1.xml 的做法）。
//
// 只在合成器广告该全局、且应用声明 `with_extends_content_into_titlebar()` 时才绑定并
// `set_extended(1)`。没有该全局（KWin / GNOME 等）时 `extended = false`，内容照常从
// 合成器标题栏下方开始 —— 不改用客户端装饰（裁定 docs/DECISIONS_2026-12-06.md §3-3）。
//
// 三按钮由合成器画（Ether SSD 是系统外观），本模块只把 insets 回报给应用，并在
// `title_bar()` 元素内的空白处代发 xdg_toplevel.move / set_maximized / show_window_menu。

use kanesumi_core::{Point, Rect};
use smithay_client_toolkit::seat::pointer::PointerEventKind;
use smithay_client_toolkit::shell::xdg::window::Window;
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};

use super::Shell;
use crate::app::TitleBarInsets;

pub mod proto {
    use wayland_client;
    use wayland_protocols::xdg::shell::client::*;

    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        use wayland_protocols::xdg::shell::client::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocol/ether-titlebar-v1.xml");
    }
    use self::__interfaces::*;

    wayland_scanner::generate_client_code!("protocol/ether-titlebar-v1.xml");
}

pub(super) use proto::ether_titlebar_manager_v1::EtherTitlebarManagerV1;
use proto::ether_titlebar_v1::{self, EtherTitlebarV1};

/// 一个窗口的服务端标题栏延伸状态。
pub(super) struct ServerTitlebar {
    pub(super) object: EtherTitlebarV1,
    /// `set_extended(1)` 已发：避免每次 configure 重复发。
    pub(super) requested: bool,
    /// 合成器最近一次 insets（None = 还没收到，按未延伸回报）。
    pub(super) insets: Option<TitleBarInsets>,
    /// 上一次左键在拖动区按下的 (时间, 位置)：双击判定。
    pub(super) last_caption_down: Option<(u32, Point)>,
    /// 本窗口当前被标题栏消费的按键（按下时记，松开配对消费，应用不会收到半截手势）。
    pub(super) pressed: Option<u32>,
}

impl ServerTitlebar {
    pub(super) fn new(object: EtherTitlebarV1) -> Self {
        Self {
            object,
            requested: false,
            insets: None,
            last_caption_down: None,
            pressed: None,
        }
    }
}

/// 是否应创建协议对象：合成器有全局 + 应用声明延伸意图。
/// 真正是否延伸仍由 `sync_chrome` 在判定为服务端装饰后才发 `set_extended(1)`；
/// CSD 路径走 tb-1，不会用这条协议（同一窗口两种延伸不会叠加）。
pub(super) fn wants_extension(has_global: bool, app_requests: bool) -> bool {
    has_global && app_requests
}

/// 合成器 insets 事件 → 应用契约。`extended` 由调用方按「是否真的发过
/// set_extended(1)」决定：绑定后合成器也会先发一次按钮区（此时内容还没延伸），
/// 那一次若报 extended=true，应用会在合成器标题栏底下再排一条自绘标题栏。
pub(super) fn insets_from_event(
    left: i32,
    right: i32,
    height: i32,
    extended: bool,
) -> TitleBarInsets {
    TitleBarInsets {
        left: left.max(0) as f32,
        right: right.max(0) as f32,
        height: height.max(0) as f32,
        extended,
    }
}

/// 指针是否落在应用的拖动区：优先 `title_bar()` 元素矩形；未声明时退回顶部条整幅
/// （与 tb-1 CSD 的 `ClientChrome::hit` 同一规则，否则未声明 title_bar 的窗口挪不动）。
pub(super) fn caption_point(
    title_bar: Option<Rect>,
    surface_width: f32,
    inset_height: f32,
    p: Point,
) -> bool {
    match title_bar {
        Some(rect) => rect.contains(p),
        None => {
            p.x >= 0.0 && p.x < surface_width.max(0.0) && p.y >= 0.0 && p.y < inset_height.max(0.0)
        }
    }
}

/// 双击判定（时间用事件时间戳，阈值取交互正典，与 tb-1 的 ClientChrome 同源）。
pub(super) fn is_double_click(last: Option<(u32, Point)>, time: u32, p: Point) -> bool {
    last.is_some_and(|(t, at)| {
        time.wrapping_sub(t) <= kanesumi_core::interaction::DOUBLE_CLICK_MS
            && (p.x - at.x).abs() <= kanesumi_core::interaction::DOUBLE_CLICK_TOLERANCE_PX
            && (p.y - at.y).abs() <= kanesumi_core::interaction::DOUBLE_CLICK_TOLERANCE_PX
    })
}

impl Dispatch<EtherTitlebarManagerV1, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &EtherTitlebarManagerV1,
        _event: proto::ether_titlebar_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<EtherTitlebarV1, ()> for Shell {
    fn event(
        state: &mut Self,
        proxy: &EtherTitlebarV1,
        event: ether_titlebar_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        let ether_titlebar_v1::Event::Insets {
            left,
            right,
            height,
        } = event;
        // 只认当前窗口的协议对象：窗口已关 / 对象被替换后迟到的 insets 不得改写应用布局。
        if state
            .server_titlebar
            .as_ref()
            .is_none_or(|t| t.object.id() != proxy.id())
        {
            return;
        }
        let requested = state.server_titlebar.as_ref().is_some_and(|t| t.requested);
        let insets = insets_from_event(left, right, height, requested);
        if let Some(tb) = state.server_titlebar.as_mut() {
            tb.insets = Some(insets);
        }
        state.report_title_bar_insets(insets);
        // 扩展态变化会让应用重排标题栏行：请求下一帧。
        state.dirty = true;
    }
}

impl Shell {
    /// 主表面指针：服务端延伸激活时，`title_bar()` 矩形里的空白处代发窗口操作。
    /// 返回 true = 事件已被消费（调用方不要再交给应用）。
    ///
    /// 命中顺序照 tb-1：合成器三按钮 > 缩放边 > 应用交互元素 > `title_bar()` 空白 = 拖动。
    /// 前两者由合成器直接处理（事件根本不到客户端），这里只判后两者。
    pub(super) fn server_titlebar_pointer(
        &mut self,
        pos: (f32, f32),
        kind: &PointerEventKind,
        serial: Option<u32>,
        window: Option<&Window>,
        seat: Option<&WlSeat>,
    ) -> bool {
        if self.chrome.is_some() {
            return false;
        }
        let Some(insets) = self.server_titlebar.as_ref().and_then(|t| t.insets) else {
            return false;
        };
        let content = self.content_point(Point::new(pos.0, pos.1));
        let title_bar = self
            .app
            .tree_chrome_bridge()
            .and_then(|bridge| bridge.title_bar_rect());
        let over = caption_point(title_bar, self.width, insets.height, content);
        let interactive = over
            && self
                .app
                .tree_chrome_bridge()
                .is_some_and(|bridge| bridge.interactive_at(content));
        if !over || interactive {
            return false;
        }
        let maximized = self
            .last_chrome_configure
            .map(|(_, maximized, ..)| maximized)
            .unwrap_or(false);
        let Some(tb) = self.server_titlebar.as_mut() else {
            return false;
        };
        match kind {
            PointerEventKind::Press { time, button, .. } => {
                match *button {
                    0x110 => {
                        // BTN_LEFT：双击切换最大化，单击立即开始拖动（与 tb-1 / Win10 同）。
                        if is_double_click(tb.last_caption_down, *time, content) {
                            tb.last_caption_down = None;
                            if let Some(w) = window {
                                if maximized {
                                    w.unset_maximized();
                                } else {
                                    w.set_maximized();
                                }
                            }
                        } else {
                            tb.last_caption_down = Some((*time, content));
                            if let (Some(w), Some(s), Some(sr)) = (window, seat, serial) {
                                w.move_(s, sr);
                            }
                        }
                    }
                    0x111 => {
                        // BTN_RIGHT：窗口菜单，坐标用表面局部逻辑坐标。
                        if let (Some(w), Some(s), Some(sr)) = (window, seat, serial) {
                            w.show_window_menu(s, sr, (pos.0.round() as i32, pos.1.round() as i32));
                        }
                    }
                    _ => return false,
                }
                tb.pressed = Some(*button);
                true
            }
            PointerEventKind::Release { button, .. } if tb.pressed == Some(*button) => {
                tb.pressed = None;
                true
            }
            PointerEventKind::Leave { .. } => {
                // 拖出表面再松开时不会收到配对的 Release：清掉按下态，避免下次误消费。
                tb.pressed = None;
                tb.last_caption_down = None;
                false
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_needs_both_global_and_app_intent() {
        assert!(wants_extension(true, true));
        assert!(!wants_extension(false, true), "没有全局（KWin 等）不得延伸");
        assert!(!wants_extension(true, false), "应用没声明意图不得延伸");
        assert!(!wants_extension(false, false));
    }

    #[test]
    fn insets_event_maps_to_extended_contract() {
        let i = insets_from_event(0, 132, 28, true);
        assert_eq!(
            (i.left, i.right, i.height, i.extended),
            (0.0, 132.0, 28.0, true)
        );
        // 全屏：合成器把 right 发 0，extended 仍为 true（按钮隐藏，不是没延伸）。
        let i = insets_from_event(0, 0, 28, true);
        assert_eq!((i.right, i.extended), (0.0, true));
        // 绑定后但还没发 set_extended：按钮区在合成器标题栏里，应用不得当延伸。
        let i = insets_from_event(0, 132, 28, false);
        assert_eq!((i.right, i.extended), (132.0, false));
    }

    #[test]
    fn caption_hit_uses_title_bar_rect_then_top_strip() {
        let rect = Rect::new(10.0, 0.0, 200.0, 28.0);
        assert!(caption_point(
            Some(rect),
            800.0,
            28.0,
            Point::new(20.0, 10.0)
        ));
        assert!(!caption_point(
            Some(rect),
            800.0,
            28.0,
            Point::new(5.0, 10.0)
        ));
        // 未声明 title_bar：退回顶部条整幅（宽 = 表面宽，高 = insets.height）。
        assert!(caption_point(None, 800.0, 28.0, Point::new(700.0, 10.0)));
        assert!(!caption_point(None, 800.0, 28.0, Point::new(700.0, 40.0)));
    }

    #[test]
    fn double_click_needs_same_spot_inside_threshold() {
        let p = Point::new(100.0, 12.0);
        assert!(is_double_click(
            Some((1000, p)),
            1200,
            Point::new(102.0, 13.0)
        ));
        assert!(!is_double_click(Some((1000, p)), 2000, p), "超时不算双击");
        assert!(!is_double_click(
            Some((1000, p)),
            1200,
            Point::new(200.0, 12.0)
        ));
        assert!(!is_double_click(None, 1200, p));
    }
}
