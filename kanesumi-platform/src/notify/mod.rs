// notify —— 系统通知客户端（tp-b7）。
//
// 照 freedesktop Desktop Notifications 规范（1.2）的 `org.freedesktop.Notifications`：
// `Notify` 发通知，`ActionInvoked` / `NotificationClosed` 信号只转发**本进程发出**的
// server_id（规范允许服务端把多个应用的通知放在同一连接上，不筛会把别人的通知当自己的）。
//
// 线程模型参 `docs/third_party/ARCHITECTURE.md` §4：请求在平台服务线程上发，信号监听
// 由后端自己的线程收，结果经同一条事件队列回主循环。

use std::collections::HashSet;

/// 紧急度（规范 `urgency` 提示，0/1/2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Urgency {
    Low,
    #[default]
    Normal,
    Critical,
}

impl Urgency {
    pub(crate) fn as_u8(self) -> u8 {
        match self {
            Urgency::Low => 0,
            Urgency::Normal => 1,
            Urgency::Critical => 2,
        }
    }
}

/// 通知动作：`key` 回传给应用，`label` 是按钮文字。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct NotificationAction {
    pub key: String,
    pub label: String,
}

impl NotificationAction {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self { key: key.into(), label: label.into() }
    }
}

/// 一条通知。`#[non_exhaustive]` + `Default` + 链式构造（架构 §6）。
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
pub struct Notification {
    /// 应用名（服务端在通知上显示）。
    pub app_name: String,
    pub summary: String,
    pub body: String,
    /// 图标名或绝对路径；`None` = 不设。
    pub icon: Option<String>,
    pub actions: Vec<NotificationAction>,
    pub urgency: Urgency,
    /// 毫秒；`None` = 服务端决定（规范 -1）。
    pub timeout_ms: Option<i32>,
    /// 替换上一条同应用通知的 server_id。
    pub replaces: Option<u32>,
    pub category: Option<String>,
    /// 规范提示 `desktop-entry`；`None` 时后端用 `app_name` 兜底。
    pub desktop_entry: Option<String>,
    /// 正文是否按富文本发。默认纯文本：服务端声明 `body-markup` 时后端会转义。
    pub body_markup: bool,
}

impl Notification {
    pub fn new(summary: impl Into<String>) -> Self {
        Self { app_name: "Kanesumi".into(), summary: summary.into(), ..Self::default() }
    }

    pub fn with_app_name(mut self, name: impl Into<String>) -> Self {
        self.app_name = name.into();
        self
    }

    pub fn with_body(mut self, body: impl Into<String>) -> Self {
        self.body = body.into();
        self
    }

    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn with_action(mut self, key: impl Into<String>, label: impl Into<String>) -> Self {
        self.actions.push(NotificationAction::new(key, label));
        self
    }

    pub fn with_urgency(mut self, urgency: Urgency) -> Self {
        self.urgency = urgency;
        self
    }

    pub fn with_timeout_ms(mut self, ms: i32) -> Self {
        self.timeout_ms = Some(ms);
        self
    }

    pub fn with_replaces(mut self, server_id: u32) -> Self {
        self.replaces = Some(server_id);
        self
    }

    pub fn with_category(mut self, category: impl Into<String>) -> Self {
        self.category = Some(category.into());
        self
    }

    pub fn with_desktop_entry(mut self, entry: impl Into<String>) -> Self {
        self.desktop_entry = Some(entry.into());
        self
    }

    pub fn with_body_markup(mut self) -> Self {
        self.body_markup = true;
        self
    }
}

/// `NotificationClosed` 的原因（规范 1/2/3，未知值归 `Unknown`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CloseReason {
    Expired,
    Dismissed,
    ClosedByCall,
    Unknown,
}

impl CloseReason {
    pub fn from_u32(value: u32) -> Self {
        match value {
            1 => CloseReason::Expired,
            2 => CloseReason::Dismissed,
            3 => CloseReason::ClosedByCall,
            _ => CloseReason::Unknown,
        }
    }
}

/// 正文纯文本转义：服务端声明 `body-markup` 时，未要求 markup 的正文必须转义，
/// 否则用户输入的 `<b>` 会被当成富文本。
pub fn escape_body(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    for ch in body.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

/// 本进程发出的通知 id 登记。信号线程只转发登记过的 id。
#[derive(Debug, Default)]
pub(crate) struct OwnNotifications {
    ids: HashSet<u32>,
}

impl OwnNotifications {
    pub(crate) fn remember(&mut self, server_id: u32) {
        self.ids.insert(server_id);
    }

    pub(crate) fn is_own(&self, server_id: u32) -> bool {
        self.ids.contains(&server_id)
    }

    /// 关闭事件到达后移除；之后同 id 的迟到信号不再转发。
    pub(crate) fn forget(&mut self, server_id: u32) {
        self.ids.remove(&server_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_markup_characters() {
        assert_eq!(escape_body("a < b & c > d"), "a &lt; b &amp; c &gt; d");
        assert_eq!(escape_body("普通文本"), "普通文本");
    }

    #[test]
    fn close_reason_maps_known_and_unknown() {
        assert_eq!(CloseReason::from_u32(1), CloseReason::Expired);
        assert_eq!(CloseReason::from_u32(2), CloseReason::Dismissed);
        assert_eq!(CloseReason::from_u32(3), CloseReason::ClosedByCall);
        assert_eq!(CloseReason::from_u32(99), CloseReason::Unknown);
    }

    #[test]
    fn registry_only_forwards_own_ids() {
        let mut own = OwnNotifications::default();
        own.remember(7);
        assert!(own.is_own(7));
        assert!(!own.is_own(8));
        own.forget(7);
        assert!(!own.is_own(7));
    }

    #[test]
    fn builder_keeps_actions_and_replaces() {
        let n = Notification::new("标题")
            .with_body("正文")
            .with_action("open", "打开")
            .with_replaces(3)
            .with_urgency(Urgency::Critical);
        assert_eq!(n.actions.len(), 1);
        assert_eq!(n.replaces, Some(3));
        assert_eq!(n.urgency.as_u8(), 2);
    }
}
