// env.rs —— Gallery 环境钩子（dg-1）。参 docs/elegance/tasks/dg-1-gallery-tree-skeleton.md §5。
//
// THEME / PAGE / WINDOW / DRIVE / EDITOR_FOCUS / COPY_AT_START / ICON_SOURCE 均已接线；
// `PAGE` 兼容旧 9 个 id，映射到新 `PageId`。

use kanesumi_core::IconSource;
use kanesumi_harness::WindowStateRequest;

use crate::catalog::Category;
use crate::frame::PageId;

/// `KANESUMI_GALLERY_THEME`：`light` = 亮色，其它 = 暗色（与旧 App 同口径）。
pub fn theme_name() -> String {
    std::env::var("KANESUMI_GALLERY_THEME").unwrap_or_else(|_| "dark".into())
}

/// `KANESUMI_GALLERY_DRIVE` 的一个驱动段。值可组合，逗号分隔。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriveSegment {
    /// 滚轮驱动：当前页第一个可滚动容器中心。
    Scroll,
    /// 指针沿侧栏逐项、再沿内容区控件逐个停 120 ms。
    Hover,
    /// 依次点侧栏 13 个分类 + 返回，每页停 400 ms（含转场）。
    Nav,
    /// ComboBox / 菜单 / 浮出控件页各开关一次。
    Popup,
    /// 静置：驱动结束后无输入、无动画，按单调时钟静置 10 s（pf-5）。
    /// 该段出帧数与进程 CPU 时间写进 frames 日志的标记行，判门用它核「0 帧 / 0%」。
    Idle,
}

impl DriveSegment {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Scroll => "scroll",
            Self::Hover => "hover",
            Self::Nav => "nav",
            Self::Popup => "popup",
            Self::Idle => "idle",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "scroll" => Some(Self::Scroll),
            "hover" => Some(Self::Hover),
            "nav" => Some(Self::Nav),
            "popup" => Some(Self::Popup),
            "idle" => Some(Self::Idle),
            _ => None,
        }
    }
}

/// 解析后的驱动计划。`scroll_secs` 沿用 `KANESUMI_GALLERY_DRIVE_SECS`。
#[derive(Debug, Clone, PartialEq)]
pub struct DriveConfig {
    pub segments: Vec<DriveSegment>,
    pub scroll_secs: f64,
}

fn parse_drive(raw: &str, scroll_secs: f64) -> Option<DriveConfig> {
    let mut segments = Vec::new();
    for part in raw.split(',') {
        let value = part.trim();
        if value.is_empty() {
            continue;
        }
        match DriveSegment::parse(value) {
            Some(segment) => {
                if !segments.contains(&segment) {
                    segments.push(segment);
                }
            }
            None => log::warn!(
                "KANESUMI_GALLERY_DRIVE 未知段 {value:?}（可用：scroll,hover,nav,popup,idle）"
            ),
        }
    }
    if segments.is_empty() {
        return None;
    }
    Some(DriveConfig {
        segments,
        scroll_secs,
    })
}

/// `KANESUMI_GALLERY_DRIVE` → 驱动计划；未设置 / 全未知 → `None`。
pub fn drive_config() -> Option<DriveConfig> {
    let raw = std::env::var("KANESUMI_GALLERY_DRIVE").ok()?;
    let secs = std::env::var("KANESUMI_GALLERY_DRIVE_SECS")
        .ok()
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|v| *v > 0.0)
        .unwrap_or(10.0);
    parse_drive(&raw, secs)
}

/// 是否包含滚动段（决定启动页：滚动需要可滚示例）。
pub fn has_scroll() -> bool {
    drive_config().is_some_and(|c| c.segments.contains(&DriveSegment::Scroll))
}

/// 兼容旧调用：仅当驱动计划含 `scroll` 时返回滚动时长。
pub fn scroll_drive() -> Option<f64> {
    drive_config()
        .filter(|c| c.segments.contains(&DriveSegment::Scroll))
        .map(|c| c.scroll_secs)
}

/// `KANESUMI_GALLERY_EDITOR_FOCUS` 是否设置（启动聚焦多行编辑器）。
pub fn editor_focus() -> bool {
    std::env::var_os("KANESUMI_GALLERY_EDITOR_FOCUS").is_some()
}

/// `KANESUMI_GALLERY_COPY_AT_START` 的文本。
pub fn copy_at_start() -> Option<String> {
    std::env::var("KANESUMI_GALLERY_COPY_AT_START")
        .ok()
        .filter(|s| !s.is_empty())
}

/// `KANESUMI_GALLERY_WINDOW`：`maximized` / `fullscreen`，其余不请求。
pub fn window_request() -> Option<WindowStateRequest> {
    match std::env::var("KANESUMI_GALLERY_WINDOW")
        .unwrap_or_default()
        .as_str()
    {
        "maximized" => Some(WindowStateRequest::Maximized),
        "fullscreen" => Some(WindowStateRequest::Fullscreen),
        _ => None,
    }
}

/// `KANESUMI_GALLERY_ICON_SOURCE`：`host` = 宿主 freedesktop 主题；缺省 / `bundled` = 自带 Ether 图。
///
/// Gallery 缺省钉自带：截图对照要求 Breeze / Adwaita 下像素一致，宿主主题会把同一界面的
/// 实心 / 描边两种风格混在一起（参 docs/elegance/GALLERY_GAP_2026-12-04.md §1.3 V8）。
pub fn icon_source() -> IconSource {
    parse_icon_source(std::env::var("KANESUMI_GALLERY_ICON_SOURCE").ok().as_deref())
}

fn parse_icon_source(value: Option<&str>) -> IconSource {
    match value.map(str::trim) {
        Some("host") => IconSource::HostTheme,
        Some("") | None | Some("bundled") => IconSource::Bundled,
        Some(other) => {
            log::warn!("KANESUMI_GALLERY_ICON_SOURCE={other:?} 未识别，按 bundled");
            IconSource::Bundled
        }
    }
}

/// 仍未接线的钩子：设了就打一行 warn。
/// `SCROLL_SNAPSHOT` 原本只存在于旧测试内部，新外壳没有等价落点。
pub fn warn_unimplemented() {
    if std::env::var_os("KANESUMI_GALLERY_SCROLL_SNAPSHOT").is_some() {
        log::warn!("KANESUMI_GALLERY_SCROLL_SNAPSHOT（滚动位置快照）尚未实现");
    }
}

/// `KANESUMI_GALLERY_PAGE` → 新 `PageId`。
///
/// 旧值 9 个（`catalog` / `design` / `animation` / `controls` / `input` / `structure` /
/// `tiles` / `window` / `editor`）按语义映射；新 id（分类 slug、控件 id、`home`、`settings`）
/// 直接命中。dg-9 起 `home` 是 All controls 的别名；被删的 13 组时代分类按语义落到新组：
/// `animation` → Styles（动效五项并入 Styles），`controls` → Commanding（按钮等命令件）。
/// 空值 / 未知值回 `None`（调用方落首页）。
pub fn parse_page(value: &str) -> Option<PageId> {
    let v = value.trim();
    if v.is_empty() {
        return None;
    }
    let mapped = match v {
        "catalog" => Some(PageId::Home),
        "design" | "tokens" => Some(PageId::Control("typography")),
        "animation" => Some(PageId::Category(Category::Styles)),
        "controls" => Some(PageId::Category(Category::Commanding)),
        "input" => Some(PageId::Category(Category::Text)),
        "structure" => Some(PageId::Category(Category::Layout)),
        "tiles" => Some(PageId::Control("tile")),
        "window" => Some(PageId::Control("window")),
        "editor" => Some(PageId::Control("text-editor")),
        _ => None,
    };
    mapped.or_else(|| PageId::from_slug(v))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;

    #[test]
    fn old_page_values_map_to_new_pages() {
        let cases = [
            ("catalog", PageId::Home),
            ("design", PageId::Control("typography")),
            ("animation", PageId::Category(Category::Styles)),
            ("controls", PageId::Category(Category::Commanding)),
            ("input", PageId::Category(Category::Text)),
            ("structure", PageId::Category(Category::Layout)),
            ("tiles", PageId::Control("tile")),
            ("window", PageId::Control("window")),
            ("editor", PageId::Control("text-editor")),
        ];
        for (old, new) in cases {
            assert_eq!(parse_page(old), Some(new), "旧值 {old}");
        }
    }

    #[test]
    fn new_ids_parse_directly() {
        assert_eq!(parse_page("home"), Some(PageId::Home));
        assert_eq!(parse_page("whats-new"), Some(PageId::WhatsNew));
        assert_eq!(parse_page("settings"), Some(PageId::Settings));
        assert_eq!(
            parse_page("commanding"),
            Some(PageId::Category(Category::Commanding))
        );
        assert_eq!(parse_page("button"), Some(PageId::Control("button")));
        assert_eq!(
            parse_page("category-commanding"),
            Some(PageId::Category(Category::Commanding))
        );
        assert_eq!(parse_page("no-such-page"), None);
        assert_eq!(parse_page("  "), None);
    }

    #[test]
    fn every_control_has_parseable_id() {
        for c in catalog::CONTROLS {
            assert_eq!(parse_page(c.id), Some(PageId::Control(c.id)));
        }
        for cat in Category::ALL {
            assert_eq!(parse_page(cat.id()), Some(PageId::Category(cat)));
        }
    }
    #[test]
    fn icon_source_defaults_to_bundled_and_host_opts_out() {
        assert_eq!(parse_icon_source(None), IconSource::Bundled);
        assert_eq!(parse_icon_source(Some("")), IconSource::Bundled);
        assert_eq!(parse_icon_source(Some("bundled")), IconSource::Bundled);
        assert_eq!(parse_icon_source(Some("host")), IconSource::HostTheme);
        assert_eq!(
            parse_icon_source(Some("no-such-source")),
            IconSource::Bundled,
            "未知值不得静默退回宿主"
        );
    }

    #[test]
    fn drive_values_are_composable() {
        let cfg = parse_drive(" scroll, hover ,nav,popup,idle ", 4.0).expect("五段都应识别");
        assert_eq!(
            cfg.segments,
            vec![
                DriveSegment::Scroll,
                DriveSegment::Hover,
                DriveSegment::Nav,
                DriveSegment::Popup,
                DriveSegment::Idle
            ]
        );
        assert_eq!(cfg.scroll_secs, 4.0);
    }

    #[test]
    fn drive_values_dedupe_and_ignore_unknown() {
        let cfg = parse_drive("scroll,scroll,no-such", 10.0).expect("scroll 仍在");
        assert_eq!(cfg.segments, vec![DriveSegment::Scroll]);
        assert!(parse_drive("no-such", 10.0).is_none());
        assert!(parse_drive("  ", 10.0).is_none());
    }

    #[test]
    fn drive_segment_names_round_trip() {
        for segment in [
            DriveSegment::Scroll,
            DriveSegment::Hover,
            DriveSegment::Nav,
            DriveSegment::Popup,
            DriveSegment::Idle,
        ] {
            assert_eq!(DriveSegment::parse(segment.name()), Some(segment));
        }
    }
}
