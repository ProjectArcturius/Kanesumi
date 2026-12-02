// clipboard.rs —— 系统剪贴板文本的 mime 选择（P1 / tp-b1）。
//
// 平台侧从 wl_data_device 的 selection offer 里挑一个文本 mime；优先级按兼容性
// 从高到低。纯逻辑，便于单测（真正的读取在 platform.rs 的 selection 回调）。

/// 从 offer 的 mime 列表里挑一个文本 mime。没有文本类型 → None。
pub(crate) fn pick_text_mime(mimes: &[String]) -> Option<String> {
    const PREFERRED: [&str; 5] = [
        "text/plain;charset=utf-8",
        "text/plain;charset=UTF-8",
        "UTF8_STRING",
        "text/plain",
        "STRING",
    ];
    for want in PREFERRED {
        if let Some(m) = mimes.iter().find(|m| m.eq_ignore_ascii_case(want)) {
            return Some(m.clone());
        }
    }
    mimes
        .iter()
        .find(|m| m.to_ascii_lowercase().starts_with("text/plain"))
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn prefers_utf8_then_plain() {
        assert_eq!(
            pick_text_mime(&v(&["text/plain", "text/plain;charset=utf-8"])),
            Some("text/plain;charset=utf-8".into())
        );
        assert_eq!(
            pick_text_mime(&v(&["UTF8_STRING", "STRING"])),
            Some("UTF8_STRING".into())
        );
        assert_eq!(pick_text_mime(&v(&["text/plain"])), Some("text/plain".into()));
    }

    #[test]
    fn falls_back_to_any_plain_text_and_ignores_binary() {
        assert_eq!(
            pick_text_mime(&v(&["text/plain;charset=iso-8859-1"])),
            Some("text/plain;charset=iso-8859-1".into())
        );
        assert_eq!(
            pick_text_mime(&v(&["image/png", "application/octet-stream"])),
            None
        );
    }
}
