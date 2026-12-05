// env.rs —— Gallery 环境钩子（dg-1）。参 docs/elegance/tasks/dg-1-gallery-tree-skeleton.md §5。
//
// V2 外壳只实现 THEME / PAGE / WINDOW；其余五个语义保留但未接线，启动时各打一行 warn。
// `PAGE` 兼容旧值（旧 `GalleryPage` 的 9 个 id），映射到新 `PageId`。

use kanesumi_harness::WindowStateRequest;

use crate::catalog::{self, Category};
use crate::frame::PageId;

/// 是否启用新外壳。dg-3 起缺省启用；旧 `App` 用 `KANESUMI_GALLERY_LEGACY=1` 过渡。
/// `KANESUMI_GALLERY_V2` 已废弃，仍接受（任意值都等于启用）。
pub fn v2_enabled() -> bool {
    !std::env::var("KANESUMI_GALLERY_LEGACY").is_ok_and(|v| v == "1")
}

/// `KANESUMI_GALLERY_THEME`：`light` = 亮色，其它 = 暗色（与旧 App 同口径）。
pub fn theme_name() -> String {
    std::env::var("KANESUMI_GALLERY_THEME").unwrap_or_else(|_| "dark".into())
}

/// `KANESUMI_GALLERY_DRIVE == "scroll"` → 自动滚轮驱动（时长 `DRIVE_SECS`，缺省 10s）。
pub fn scroll_drive() -> Option<f64> {
    (std::env::var("KANESUMI_GALLERY_DRIVE").as_deref() == Ok("scroll")).then(|| {
        std::env::var("KANESUMI_GALLERY_DRIVE_SECS")
            .ok()
            .and_then(|v| v.trim().parse::<f64>().ok())
            .filter(|v| *v > 0.0)
            .unwrap_or(10.0)
    })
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

/// 未接线的五个钩子：设了就打一行 warn（dg-3 实现）。
pub fn warn_unimplemented() {
    for (key, semantics) in [
        ("KANESUMI_GALLERY_DRIVE", "自动滚轮驱动"),
        ("KANESUMI_GALLERY_DRIVE_SECS", "自动滚轮时长"),
        ("KANESUMI_GALLERY_EDITOR_FOCUS", "启动聚焦多行编辑器"),
        ("KANESUMI_GALLERY_COPY_AT_START", "启动写入剪贴板"),
        ("KANESUMI_GALLERY_SCROLL_SNAPSHOT", "滚动位置快照"),
    ] {
        if std::env::var_os(key).is_some() {
            log::warn!("{key}（{semantics}）在 Gallery V2 尚未实现，dg-3 实现");
        }
    }
}

/// `KANESUMI_GALLERY_PAGE` → 新 `PageId`。
///
/// 旧值 9 个（`catalog` / `design` / `animation` / `controls` / `input` / `structure` /
/// `tiles` / `window` / `editor`）按语义映射；新 id（分类 slug、控件 id、`home`、`settings`）
/// 直接命中。空值 / 未知值回 `None`（调用方落首页）。
pub fn parse_page(value: &str) -> Option<PageId> {
    let v = value.trim();
    if v.is_empty() {
        return None;
    }
    let mapped = match v {
        "catalog" => Some(PageId::Home),
        "design" | "tokens" => Some(PageId::Control("typography")),
        "animation" => Some(PageId::Category(Category::Motion)),
        "controls" => Some(PageId::Category(Category::BasicInput)),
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

    #[test]
    fn old_page_values_map_to_new_pages() {
        let cases = [
            ("catalog", PageId::Home),
            ("design", PageId::Control("typography")),
            ("animation", PageId::Category(Category::Motion)),
            ("controls", PageId::Category(Category::BasicInput)),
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
        assert_eq!(parse_page("settings"), Some(PageId::Settings));
        assert_eq!(
            parse_page("basic-input"),
            Some(PageId::Category(Category::BasicInput))
        );
        assert_eq!(
            parse_page("button"),
            Some(PageId::Control("button"))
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
}
