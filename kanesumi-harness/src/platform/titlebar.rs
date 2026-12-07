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

/// 标题栏消费的左 / 右键（Linux input-event-codes）。
const BTN_LEFT: u32 = 0x110;
const BTN_RIGHT: u32 = 0x111;

/// 一次指针事件在服务端标题栏里的处置。抽成纯函数：配对顺序与延伸态是 tb-2 的
/// 回归点，不依赖 Wayland 对象就能锁住。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CaptionDecision {
    /// true = 事件已被标题栏消费，调用方不要再交给应用。
    consume: bool,
    /// 判定后的按下态（配对松开 / 离开表面时清空）。
    pressed: Option<u32>,
    /// true = 拖动区按下，调用方代发 move / 最大化 / 窗口菜单。
    caption_press: bool,
    /// true = 清双击历史（离开表面前后的两次按下不能凑成双击）。
    reset_double_click: bool,
}

/// 服务端标题栏指针判定。
///
/// 顺序即契约：延伸态 → 配对（Release / Leave）→ 命中（拖动区且非交互元素）→ 按下。
/// 配对排在命中之前，是因为按下被标题栏消费后指针可能已经移出拖动区：若先判命中，
/// 松开不消费，应用就收到「只松没按」的半截手势（2026-12-06 复核 rv-1）。
fn caption_decision(
    insets: TitleBarInsets,
    over: bool,
    interactive: bool,
    kind: &PointerEventKind,
    pressed: Option<u32>,
) -> CaptionDecision {
    let pass = CaptionDecision {
        consume: false,
        pressed,
        caption_press: false,
        reset_double_click: false,
    };
    // 未延伸：insets 只是布局信息（绑定后合成器先发一次 extended=false 的按钮区），
    // 顶部条不是拖动区。遗留按下态一并清掉，免得延伸态关闭后一次无关松开被误配对。
    if !insets.extended {
        return CaptionDecision {
            pressed: None,
            ..pass
        };
    }
    match kind {
        PointerEventKind::Release { button, .. } if pressed == Some(*button) => {
            return CaptionDecision {
                consume: true,
                pressed: None,
                ..pass
            };
        }
        PointerEventKind::Leave { .. } => {
            return CaptionDecision {
                pressed: None,
                reset_double_click: true,
                ..pass
            };
        }
        _ => {}
    }
    if !over || interactive {
        return pass;
    }
    match kind {
        PointerEventKind::Press { button, .. } if matches!(*button, BTN_LEFT | BTN_RIGHT) => {
            CaptionDecision {
                consume: true,
                pressed: Some(*button),
                caption_press: true,
                ..pass
            }
        }
        _ => pass,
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
        let maximized = self
            .last_chrome_configure
            .map(|(_, maximized, ..)| maximized)
            .unwrap_or(false);
        let Some(tb) = self.server_titlebar.as_mut() else {
            return false;
        };
        let decision = caption_decision(insets, over, interactive, kind, tb.pressed);
        if decision.reset_double_click {
            // 拖出表面再松开时不会收到配对的 Release：清掉双击历史，
            // 免得离开前后的两次按下被凑成双击。
            tb.last_caption_down = None;
        }
        tb.pressed = decision.pressed;
        if !decision.consume {
            return false;
        }
        if !decision.caption_press {
            return true;
        }
        let PointerEventKind::Press { time, button, .. } = kind else {
            return true;
        };
        match *button {
            BTN_LEFT => {
                // 左键：双击切换最大化，单击立即开始拖动（与 tb-1 / Win10 同）。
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
            BTN_RIGHT => {
                // 右键：窗口菜单，坐标用表面局部逻辑坐标。
                if let (Some(w), Some(s), Some(sr)) = (window, seat, serial) {
                    w.show_window_menu(s, sr, (pos.0.round() as i32, pos.1.round() as i32));
                }
            }
            _ => {}
        }
        true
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

    fn extended_insets() -> TitleBarInsets {
        TitleBarInsets {
            left: 0.0,
            right: 132.0,
            height: 28.0,
            extended: true,
        }
    }

    fn press(button: u32) -> PointerEventKind {
        PointerEventKind::Press {
            time: 10,
            button,
            serial: 1,
        }
    }

    fn release(button: u32) -> PointerEventKind {
        PointerEventKind::Release {
            time: 20,
            button,
            serial: 2,
        }
    }

    /// 拖动区按下后移到区外松开：配对必须先于命中判定。
    #[test]
    fn release_outside_caption_still_pairs_with_consumed_press() {
        let down = caption_decision(extended_insets(), true, false, &press(BTN_LEFT), None);
        assert!(down.consume && down.caption_press);
        assert_eq!(
            down.pressed,
            Some(BTN_LEFT),
            "按下要记进 pressed 供松开配对"
        );

        let up = caption_decision(
            extended_insets(),
            false,
            false,
            &release(BTN_LEFT),
            down.pressed,
        );
        assert!(up.consume, "区外松开必须被消费，应用不得收到半截手势");
        assert_eq!(up.pressed, None);
    }

    /// 绑定后、`set_extended(1)` 生效前的那次 insets 不得让顶部条拦截。
    #[test]
    fn not_extended_insets_do_not_intercept_top_strip() {
        let insets = TitleBarInsets {
            extended: false,
            ..extended_insets()
        };
        let d = caption_decision(insets, true, false, &press(BTN_LEFT), None);
        assert!(!d.consume, "extended=false 时整段不拦截");
        assert!(!d.caption_press);
        assert_eq!(d.pressed, None);
    }

    /// 拖动中移出表面：没有配对的 Release，Leave 必须清掉按下态与双击历史。
    #[test]
    fn leave_clears_pointer_state_even_outside_caption() {
        let leave = PointerEventKind::Leave { serial: 3 };
        let d = caption_decision(extended_insets(), false, false, &leave, Some(BTN_LEFT));
        assert!(!d.consume, "Leave 仍要交给应用");
        assert_eq!(d.pressed, None, "离开后不得留着按下态");
        assert!(d.reset_double_click, "离开后不得与下一次按下凑成双击");
    }

    /// 拖动区里的交互元素（返回键等）原样交给应用。
    #[test]
    fn interactive_element_inside_title_bar_is_passed_through() {
        let d = caption_decision(extended_insets(), true, true, &press(BTN_LEFT), None);
        assert!(!d.consume && !d.caption_press);
        assert_eq!(d.pressed, None);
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
