// source.rs —— 从页源文件截取被标记的示例代码（dg-2）。
//
// 页面用 `snippet(include_str!("pages/button.rs"), "button-text")` 取源码；
// 标记之间是示例代码本体。找不到标记不 panic：返回固定提示串（页面照常打开）。

/// 缺标记时的固定提示（不含页 id，保持 `&'static str`）。
pub const MISSING: &str = "（源码标记缺失）";

/// 截取 `// [example:<id>]` 与 `// [/example]` 之间的行，并去掉公共缩进。
///
/// 返回 `String` 而不是 `&'static str`：去公共缩进要逐行切片，静态切片无法做到；
/// 每页建一次，成本可忽略。
pub fn snippet(file: &str, id: &str) -> String {
    let begin = format!("// [example:{id}]");
    let Some(start) = file.find(&begin) else {
        log::warn!("源码标记缺失：{id}");
        return MISSING.to_string();
    };
    let rest = &file[start + begin.len()..];
    let Some(end) = rest.find("// [/example]") else {
        log::warn!("源码标记未闭合：{id}");
        return MISSING.to_string();
    };
    strip_common_indent(&rest[..end])
}

/// 去掉所有非空行的公共前导空白，并去掉首尾空行。
fn strip_common_indent(text: &str) -> String {
    let trimmed = text.trim_matches('\n');
    let indent = trimmed
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);
    trimmed
        .lines()
        .map(|l| if l.len() >= indent { &l[indent..] } else { l.trim_start() })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = r#"
fn before() {}
// [example:demo]
    fn demo() {
        let x = 1;
    }
// [/example]
fn after() {}
"#;

    #[test]
    fn snippet_extracts_marked_region() {
        let s = snippet(SRC, "demo");
        assert!(s.contains("fn demo()"));
        assert!(!s.contains("before"));
        assert!(!s.contains("after"));
        assert!(!s.contains("[example:demo]"));
    }

    #[test]
    fn snippet_strips_common_indent() {
        let text = "\n    a\n    b\n";
        assert_eq!(strip_common_indent(text), "a\nb");
    }

    #[test]
    fn snippet_missing_marker_returns_hint() {
        assert_eq!(snippet(SRC, "nope"), MISSING);
        assert_eq!(snippet("no markers", "demo"), MISSING);
    }

    #[test]
    fn snippet_removes_common_indent() {
        let s = snippet(SRC, "demo");
        assert_eq!(s, "fn demo() {\n    let x = 1;\n}", "{s:?}");
    }
}
