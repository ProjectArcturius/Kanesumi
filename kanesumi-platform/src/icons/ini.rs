// ini.rs —— freedesktop index.theme 的 INI 子集解析（手写，不新增依赖）。
//
// 规范（Icon Theme Specification 0.13 §4）：INI 风格、恒 UTF-8、`[Section]` 分节、
// `key=value`；列表键逗号分隔。比 desktop 文件规范更简单的子集就够：不处理 locale 键
//（`Name[sv]` 之类我们只读非 locale 值）、不处理续行、`#` 与 `;` 开头的行当注释。

/// 解析产物：段名 → 键值对（保序）。重复键按 desktop 约定取**最后**一个（spec 未定义，
/// KDE/GTK 实际行为是后者覆盖）。
pub(crate) struct IniDoc {
    pub sections: Vec<(String, Vec<(String, String)>)>,
}

impl IniDoc {
    pub(crate) fn parse(text: &str) -> Self {
        let mut sections: Vec<(String, Vec<(String, String)>)> = Vec::new();
        let mut current: Option<usize> = None;
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                let name = name.trim();
                // 同名段出现两次 → 合并进第一个（desktop 约定）。
                current = sections
                    .iter()
                    .position(|(n, _)| n == name)
                    .or_else(|| {
                        sections.push((name.to_string(), Vec::new()));
                        Some(sections.len() - 1)
                    });
                continue;
            }
            let Some(idx) = current else { continue };
            let Some((key, value)) = line.split_once('=') else { continue };
            // 键名两侧空白裁掉（desktop 规范允许 `Key = Value`）；值只裁头尾空白。
            sections[idx].1.push((key.trim().to_string(), value.trim().to_string()));
        }
        Self { sections }
    }

    /// 取节（不存在 → None）。
    pub(crate) fn section(&self, name: &str) -> Option<&[(String, String)]> {
        self.sections.iter().find(|(n, _)| n == name).map(|(_, kv)| kv.as_slice())
    }

    /// 取节的某键（取最后一个出现的值）。
    pub(crate) fn get(&self, section: &str, key: &str) -> Option<&str> {
        let s = self.section(section)?;
        s.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sections_comments_and_lists() {
        let doc = IniDoc::parse(
            "# 注释\n[Icon Theme]\nName=X\nInherits = beta, alpha\n; 分号注释\n\n[16/apps]\nSize=16\nSize=24\n",
        );
        assert_eq!(doc.get("Icon Theme", "Name"), Some("X"));
        assert_eq!(doc.get("Icon Theme", "Inherits"), Some("beta, alpha"));
        assert_eq!(doc.get("16/apps", "Size"), Some("24"), "重复键取最后一个");
        assert_eq!(doc.get("缺失", "Size"), None);
    }
}
