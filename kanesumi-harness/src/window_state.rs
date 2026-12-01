// window_state.rs —— 窗口属性与状态事件的去重（tp-a3 / M2）。
//
// 平台侧每帧把 App 的属性与外壳上次下发的值比对：相同就不重复发 xdg 请求；
// 合成器 configure 回报的状态也只在变化时回调一次。纯逻辑，便于单测。

use crate::app::{WindowSizeLimits, WindowState, WindowStateRequest};

/// 上次下发的窗口属性快照。
#[derive(Debug, Default)]
pub(crate) struct WindowSync {
    title: Option<String>,
    limits: Option<WindowSizeLimits>,
    request: Option<WindowStateRequest>,
    event: Option<WindowState>,
}

impl WindowSync {
    /// 标题变化才返回新值（`None` = 不改 / 未变）。
    pub(crate) fn take_title(&mut self, next: Option<String>) -> Option<String> {
        let next = next?;
        if self.title.as_deref() == Some(next.as_str()) {
            return None;
        }
        self.title = Some(next.clone());
        Some(next)
    }

    /// 尺寸约束变化才返回新值。
    pub(crate) fn take_limits(
        &mut self,
        next: Option<WindowSizeLimits>,
    ) -> Option<WindowSizeLimits> {
        let next = next?;
        if self.limits == Some(next) {
            return None;
        }
        self.limits = Some(next);
        Some(next)
    }

    /// 状态请求变化才返回新值（同一请求不重复下发）。
    pub(crate) fn take_request(
        &mut self,
        next: Option<WindowStateRequest>,
    ) -> Option<WindowStateRequest> {
        let next = next?;
        if self.request == Some(next) {
            return None;
        }
        self.request = Some(next);
        Some(next)
    }

    /// configure 回报只在变化时回调一次。
    pub(crate) fn take_event(&mut self, next: WindowState) -> Option<WindowState> {
        if self.event == Some(next) {
            return None;
        }
        self.event = Some(next);
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_core::Size;

    fn state(w: f32) -> WindowState {
        WindowState {
            maximized: false,
            fullscreen: false,
            activated: true,
            tiled: false,
            width: w,
            height: 600.0,
        }
    }

    #[test]
    fn title_is_sent_once_per_change() {
        let mut s = WindowSync::default();
        assert_eq!(s.take_title(Some("A".into())), Some("A".into()));
        assert_eq!(s.take_title(Some("A".into())), None);
        assert_eq!(s.take_title(Some("B".into())), Some("B".into()));
        assert_eq!(s.take_title(None), None, "None = 不改");
    }

    #[test]
    fn limits_are_sent_once_per_change() {
        let mut s = WindowSync::default();
        let l = WindowSizeLimits {
            min: Some(Size::new(320.0, 240.0)),
            max: None,
        };
        assert_eq!(s.take_limits(Some(l)), Some(l));
        assert_eq!(s.take_limits(Some(l)), None);
    }

    #[test]
    fn request_is_sent_once_per_change() {
        let mut s = WindowSync::default();
        assert_eq!(
            s.take_request(Some(WindowStateRequest::Maximized)),
            Some(WindowStateRequest::Maximized)
        );
        assert_eq!(s.take_request(Some(WindowStateRequest::Maximized)), None);
        assert_eq!(
            s.take_request(Some(WindowStateRequest::Normal)),
            Some(WindowStateRequest::Normal)
        );
        assert_eq!(s.take_request(None), None);
    }

    #[test]
    fn state_event_is_deduped() {
        let mut s = WindowSync::default();
        assert_eq!(s.take_event(state(960.0)), Some(state(960.0)));
        assert_eq!(s.take_event(state(960.0)), None);
        assert_eq!(s.take_event(state(800.0)), Some(state(800.0)));
    }
}
