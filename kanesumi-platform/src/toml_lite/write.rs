// write.rs —— 行保留的 TOML 子集读写模型（tp-b8 settings_store 用）。
//
// 任务书契约：「读进来什么、写回去什么，除被改的键」。解析按行分类：注释 / 空行 /
// 分节 / 键值行各自保留原文；只有被 `set` 改过的键重渲染、被 `remove` 的键整行移除。
// 解析宽容：认不出的行原样保留为 Raw（不报错、不丢弃）——损坏行不会被静默丢数据。

use super::{parse_value, strip_comment, Value};

#[derive(Debug, Clone)]
enum Line {
    /// 注释 / 空行 / 认不出的行：原样。
    Raw(String),
    /// `[section]`（含 `[[array]]`：名称带序号计数）。
    Section { name: String, raw: String },
    /// `key = value` 行。`raw` 是原文（未改的键按原文回写）；`comment` 为行尾注释原文。
    Entry { key: String, value: Value, raw: String, comment: Option<String>, table: Option<String> },
}

/// 行保留文档。
#[derive(Debug, Clone, Default)]
pub struct StoreDoc {
    lines: Vec<Line>,
    /// 原文是否以换行结尾（回写时保持）。
    trailing_newline: bool,
}

fn split_inline_comment(line: &str) -> (&str, Option<String>) {
    match strip_comment(line) {
        head if head.len() == line.len() => (line, None),
        head => {
            let comment = line[head.len()..].trim_start().to_string();
            (head, Some(comment))
        }
    }
}

impl StoreDoc {
    /// 解析（宽容：坏行保留为 Raw）。
    pub fn parse(text: &str) -> Self {
        let trailing_newline = text.ends_with('\n');
        let mut lines = Vec::new();
        let mut table: Option<String> = None;
        let mut array_counters: std::collections::BTreeMap<String, usize> = Default::default();
        for raw_line in text.lines() {
            let (code, comment) = split_inline_comment(raw_line);
            let t = code.trim();
            if t.is_empty() || t.starts_with('#') || t.starts_with(';') {
                lines.push(Line::Raw(raw_line.to_string()));
                continue;
            }
            if let Some(rest) = t.strip_prefix("[[") {
                if let Some(name) = rest.strip_suffix("]") {
                    // `[[a]]`：剥掉一个 `]` 还剩一个，即数组表。
                    let name = name.strip_suffix(']').unwrap_or("").trim();
                    if !name.is_empty() && !name.contains(['[', ']']) {
                        let n = array_counters.entry(name.to_string()).or_insert(0);
                        table = Some(format!("{name}.{n}"));
                        *n += 1;
                        lines.push(Line::Section { name: table.clone().expect("刚写入"), raw: raw_line.to_string() });
                        continue;
                    }
                }
                lines.push(Line::Raw(raw_line.to_string()));
                continue;
            }
            if let Some(rest) = t.strip_prefix('[') {
                if let Some(name) = rest.strip_suffix(']') {
                    let name = name.trim();
                    if !name.is_empty() && !name.contains(['[', ']']) {
                        table = Some(name.to_string());
                        lines.push(Line::Section { name: name.to_string(), raw: raw_line.to_string() });
                        continue;
                    }
                }
                lines.push(Line::Raw(raw_line.to_string()));
                continue;
            }
            // 键值行：键 = 切 `=`；值宽容解析，失败整行保留。
            if let Some((k, v)) = t.split_once('=') {
                let key = k.trim();
                if !key.is_empty()
                    && let Ok(value) = parse_value(v.trim())
                {
                    let full = match &table {
                        Some(tb) => format!("{tb}.{key}"),
                        None => key.to_string(),
                    };
                    lines.push(Line::Entry { key: full, value, raw: raw_line.to_string(), comment, table: table.clone() });
                    continue;
                }
            }
            lines.push(Line::Raw(raw_line.to_string()));
        }
        Self { lines, trailing_newline }
    }

    /// 按 `表.键` 取值（顶层键无表前缀；重复键取最后，与读侧一致）。
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.lines.iter().rev().find_map(|l| match l {
            Line::Entry { key: k, value, .. } if k == key => Some(value),
            _ => None,
        })
    }

    /// 文档里出现过的键（含重复行；调用方按集合用）。
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.lines.iter().filter_map(|l| match l {
            Line::Entry { key, .. } => Some(key),
            _ => None,
        })
    }

    /// 改 / 增一个键。已有键：原位重渲染（保留行尾注释）；新键：插进所属表的末尾，
    /// 表不存在则先补节头；顶层新键插到首个节头之前（否则会被 TOML 归进该节）。
    pub fn set(&mut self, key: &str, value: Value) {
        let pos = self.lines.iter().position(|l| matches!(l, Line::Entry { key: k, .. } if k == key));
        let (raw_key, comment) = match pos {
            Some(i) => match &self.lines[i] {
                Line::Entry { raw, comment, .. } => {
                    let raw_key = raw.split('=').next().unwrap_or(key).trim().to_string();
                    (raw_key, comment.clone())
                }
                _ => unreachable!("pos 只会是 Entry"),
            },
            None => (key.rsplit('.').next().unwrap_or(key).to_string(), None),
        };
        let rendered = render_entry(&raw_key, &value, comment.as_deref());
        match pos {
            Some(i) => {
                self.lines[i] = Line::Entry { key: key.to_string(), value, raw: rendered, comment, table: table_of(key) };
            }
            None => {
                let entry = || Line::Entry {
                    key: key.to_string(),
                    value: value.clone(),
                    raw: rendered.clone(),
                    comment: None,
                    table: table_of(key),
                };
                match table_of(key) {
                    Some(tb) => match self.last_index_of_table(&tb) {
                        Some(i) => self.lines.insert(i + 1, entry()),
                        None => {
                            // 表不存在：先补节头再放键（追加在文件末尾）。
                            self.lines.push(Line::Raw(String::new()));
                            self.lines.push(Line::Section { name: tb, raw: format!("[{0}]", table_of(key).expect("刚判过")) });
                            self.lines.push(entry());
                        }
                    },
                    None => match self.lines.iter().position(|l| matches!(l, Line::Section { .. })) {
                        Some(i) => {
                            // 顶层键插在首个节头之前，前面补一空行隔开（否则会被归进该节）。
                            self.lines.insert(i, Line::Raw(String::new()));
                            self.lines.insert(i + 1, entry());
                        }
                        None => self.lines.push(entry()),
                    },
                }
            }
        }
    }

    /// 删一个键（不存在则不动）。
    pub fn remove(&mut self, key: &str) -> bool {
        let pos = self.lines.iter().position(|l| matches!(l, Line::Entry { key: k, .. } if k == key));
        match pos {
            Some(i) => {
                self.lines.remove(i);
                true
            }
            None => false,
        }
    }

    /// 该表最后一行（节头或该表的键值行）的下标；表不存在 → None。
    fn last_index_of_table(&self, name: &str) -> Option<usize> {
        self.lines.iter().rposition(|l| match l {
            Line::Section { name: n, .. } => n == name,
            Line::Entry { table: Some(t), .. } => t == name,
            _ => false,
        })
    }

    /// 回写。
    pub fn render(&self) -> String {
        let mut out = String::new();
        for l in &self.lines {
            match l {
                Line::Raw(raw) | Line::Section { raw, .. } => {
                    out.push_str(raw);
                    out.push('\n');
                }
                // 被改过的键 raw 已重渲染；未改的键按原文。
                Line::Entry { raw, .. } => {
                    out.push_str(raw);
                    out.push('\n');
                }
            }
        }
        if !self.trailing_newline && out.ends_with('\n') {
            out.pop();
        }
        out
    }
}

fn table_of(key: &str) -> Option<String> {
    key.rsplit_once('.').map(|(t, _)| t.to_string())
}

/// `key = value   # comment`。
fn render_entry(raw_key: &str, value: &Value, comment: Option<&str>) -> String {
    let mut out = format!("{raw_key} = {}", format_value(value));
    if let Some(c) = comment {
        out.push_str("    ");
        out.push_str(c);
    }
    out
}

/// 值 → TOML 子集文本。浮点保证带小数点（`1.0` 写作 `1.0`，TOML 浮点不能是 `1`）。
pub(crate) fn format_value(v: &Value) -> String {
    match v {
        Value::Str(s) => format!("\"{}\"", escape_string(s)),
        Value::Int(i) => i.to_string(),
        Value::Float(f) => {
            if f.fract() == 0.0 && f.is_finite() {
                format!("{f:.1}")
            } else {
                format!("{f}")
            }
        }
        Value::Bool(b) => b.to_string(),
        Value::List(items) => {
            let parts: Vec<String> = items.iter().map(|s| format!("\"{}\"", escape_string(s))).collect();
            format!("[{}]", parts.join(", "))
        }
    }
}

fn escape_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_preserves_comments_and_unknown_lines() {
        let text = "# 顶注\n[window]\nwidth = 960.0   # 记住的宽\ntheme = \"dark\"\nbroken-line\n[other]\nflag = true\n";
        let mut doc = StoreDoc::parse(text);
        doc.set("window.theme", Value::Str("light".into()));
        let out = doc.render();
        assert!(out.contains("# 顶注"));
        assert!(out.contains("broken-line"), "认不出的行原样保留");
        assert!(out.contains("width = 960.0   # 记住的宽"), "未改键连注释原样");
        assert!(out.contains("theme = \"light\""), "被改键重渲染");
        assert!(out.contains("[other]"), "其余节保留");
        assert!(out.ends_with('\n') == text.ends_with('\n'));
    }

    #[test]
    fn new_key_lands_in_its_section_and_new_section_is_created() {
        let mut doc = StoreDoc::parse("[a]\nx = 1\n[b]\ny = 2\n");
        doc.set("a.z", Value::Int(3));
        let out = doc.render();
        let a_part = out.split("[b]").next().expect("[b] 前是 a 节");
        assert!(a_part.contains("z = 3"), "新键落在所属节末尾：{out}");
        doc.set("c.w", Value::Bool(true));
        let out = doc.render();
        assert!(out.contains("[c]\nw = true"), "缺节头先补节：{out}");
    }

    #[test]
    fn top_level_new_key_stays_top_level() {
        let mut doc = StoreDoc::parse("k = 1\n[s]\nx = 2\n");
        doc.set("top", Value::Int(9));
        let out = doc.render();
        let head = out.split("[s]").next().expect("[s] 前是顶层");
        assert!(head.contains("top = 9"), "顶层新键不得落进节里：{out}");
    }

    #[test]
    fn floats_keep_decimal_point_and_strings_escape() {
        let mut doc = StoreDoc::default();
        doc.set("f", Value::Float(1.0));
        doc.set("s", Value::Str("a\"b\\c".into()));
        let out = doc.render();
        assert!(out.contains("f = 1.0"));
        assert!(out.contains("s = \"a\\\"b\\\\c\""));
    }

    #[test]
    fn remove_deletes_whole_line() {
        let mut doc = StoreDoc::parse("# c\nk = 1\n");
        assert!(doc.remove("k"));
        let out = doc.render();
        assert!(out.contains("# c") && !out.contains("k = 1"));
        assert!(!doc.remove("k"));
    }
}
