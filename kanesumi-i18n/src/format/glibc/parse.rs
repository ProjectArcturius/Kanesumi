// glibc locale 文件解析（只取 LC_TIME / LC_NUMERIC / LC_MONETARY 里本模块支持的键）。
//
// 为什么自己写解析器：glibc 的 locale 源文件是「关键字 + 引号串 / 裸数字」的自定义格式，
// 语法只有几类（注释、续行、引号、`copy`），比引入 ICU4X 便宜得多，也符合用户对
// 「glibc 子集」的裁定。文件语法参照 glibc `locale(5)`：`comment_char` / `escape_char`
// 默认 `#` / `\`，多数文件在文件头改写为 `%` / `/`。

use std::collections::HashMap;
use std::path::Path;

use super::table::{Monetary, Numeric, TimeTable};

/// 解析后可直接用于格式化的一套数据。
pub(crate) struct Tables {
    pub time: TimeTable,
    pub num: Numeric,
    pub mon: Monetary,
}

/// 原始键值：`"LC_TIME/d_fmt" → ["%m/%d/%Y"]`。
#[derive(Default)]
struct Raw {
    keys: HashMap<String, Vec<String>>,
}

/// `copy` 递归上限：glibc 的区域文件最多一层（`copy "i18n"`），四层足够防环。
const MAX_COPY_DEPTH: u8 = 4;

/// 读 `<dir>/<name>` 并解析成三张表；读不到或一个可用键都没有时返回 `None`。
pub(crate) fn parse_file(dir: &Path, name: &str) -> Option<Tables> {
    let raw = parse_raw(dir, name, 0)?;
    Some(build(&raw))
}

fn parse_raw(dir: &Path, name: &str, depth: u8) -> Option<Raw> {
    if depth > MAX_COPY_DEPTH {
        return None;
    }
    // 区域文件都是 UTF-8；读不进来（编码不同 / 无权限 / 没有 locales 包）即视为解析失败。
    let text = std::fs::read_to_string(dir.join(name)).ok()?;
    let (comment, escape) = control_chars(&text);

    let mut raw = Raw::default();
    let mut section: Option<String> = None;
    let mut copies: Vec<(String, String)> = Vec::new();
    for line in logical_lines(&text, comment, escape) {
        let Some((kw, vals)) = split_entry(&line) else {
            continue;
        };
        if kw.starts_with("LC_") {
            section = Some(kw);
            continue;
        }
        if kw == "END" {
            section = None;
            continue;
        }
        let Some(sec) = section.as_deref() else {
            continue;
        };
        if !matches!(sec, "LC_TIME" | "LC_NUMERIC" | "LC_MONETARY") {
            continue;
        }
        if kw == "copy" {
            if let Some(target) = vals.first() {
                copies.push((sec.to_string(), target.clone()));
            }
            continue;
        }
        raw.keys.insert(format!("{sec}/{kw}"), vals);
    }

    // `copy` 只在域首出现；显式键优先于被拷贝文件里的同名键。
    for (sec, target) in copies {
        let Some(parent) = parse_raw(dir, &target, depth + 1) else {
            continue;
        };
        let prefix = format!("{sec}/");
        for (k, v) in parent.keys {
            if k.starts_with(&prefix) {
                raw.keys.entry(k).or_insert(v);
            }
        }
    }
    if raw.keys.is_empty() { None } else { Some(raw) }
}

/// 文件头的 `comment_char` / `escape_char`（glibc 要求写在一切数据之前）。
fn control_chars(text: &str) -> (char, char) {
    let mut comment = '#';
    let mut escape = '\\';
    for line in text.lines().take(64) {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("comment_char")
            && let Some(c) = rest.trim().chars().next()
        {
            comment = c;
        } else if let Some(rest) = t.strip_prefix("escape_char")
            && let Some(c) = rest.trim().chars().next()
        {
            escape = c;
        }
    }
    (comment, escape)
}

/// 物理行 → 逻辑行：去注释、按 `escape_char` 续行、解开引号内的转义。
fn logical_lines(text: &str, comment: char, escape: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for physical in text.lines() {
        // `comment_char` / `escape_char` 两行必须在转义语义生效前原样吞下：
        // `escape_char /` 的行尾 `/` 否则会被当成续行符，把下一行数据并进来。
        if cur.is_empty() {
            let t = physical.trim_start();
            if t.starts_with("comment_char") || t.starts_with("escape_char") {
                out.push(physical.to_string());
                continue;
            }
        }
        let (piece, continued) = strip_line(physical, comment, escape);
        cur.push_str(&piece);
        if !continued {
            out.push(std::mem::take(&mut cur));
        }
        // 续行不插空格：glibc 的续行只是把换行转义掉，行首缩进本身起到分隔作用。
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

/// 处理一行：引号外的注释起到行尾；行尾的转义符表示续行。
fn strip_line(line: &str, comment: char, escape: char) -> (String, bool) {
    let mut out = String::new();
    let mut in_quote = false;
    let mut chars = line.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if c == escape {
            let rest = &line[i + c.len_utf8()..];
            if !in_quote && rest.trim().is_empty() {
                return (out, true);
            }
            // 引号内或不接行尾：转义下一字符（`//` → `/`）。
            if let Some(&(_, next)) = chars.peek() {
                chars.next();
                out.push(next);
            }
            continue;
        }
        if !in_quote && c == comment {
            break;
        }
        if c == '"' {
            in_quote = !in_quote;
        }
        out.push(c);
    }
    (out, false)
}

/// 逻辑行 → 关键字 + 值序列。值可以是引号串，也可以是裸数字（`grouping 3;2`）。
fn split_entry(line: &str) -> Option<(String, Vec<String>)> {
    let t = line.trim();
    if t.is_empty() {
        return None;
    }
    let split = t.find(char::is_whitespace).unwrap_or(t.len());
    let kw = t[..split].to_string();
    let mut vals = Vec::new();
    let mut chars = t[split..].chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                let mut s = String::new();
                for c2 in chars.by_ref() {
                    if c2 == '"' {
                        break;
                    }
                    s.push(c2);
                }
                vals.push(s);
            }
            ';' | ',' => {}
            c if c.is_whitespace() => {}
            _ => {
                let mut s = String::new();
                s.push(c);
                for c2 in chars.by_ref() {
                    if c2 == ';' || c2 == ',' || c2.is_whitespace() {
                        break;
                    }
                    s.push(c2);
                }
                vals.push(s);
            }
        }
    }
    Some((kw, vals))
}

fn values<'a>(raw: &'a Raw, sec: &str, key: &str) -> Option<&'a [String]> {
    raw.keys.get(&format!("{sec}/{key}")).map(Vec::as_slice)
}

fn text(raw: &Raw, sec: &str, key: &str) -> Option<String> {
    values(raw, sec, key)?.first().cloned()
}

fn number(raw: &Raw, sec: &str, key: &str) -> Option<i64> {
    text(raw, sec, key)?.trim().parse().ok()
}

fn flag(raw: &Raw, sec: &str, key: &str) -> Option<bool> {
    Some(number(raw, sec, key)? > 0)
}

/// 分组规则：`3` / `3;2` / `-1`。只保留非负项，`-1` / `0` 由格式化时解释。
fn grouping(raw: &Raw, sec: &str, key: &str) -> Option<Vec<i16>> {
    let vals = values(raw, sec, key)?;
    let out: Vec<i16> = vals.iter().filter_map(|v| v.trim().parse::<i16>().ok()).collect();
    if out.is_empty() { None } else { Some(out) }
}

fn fill<const N: usize>(raw: &Raw, sec: &str, key: &str, dst: &mut [String; N]) {
    if let Some(vals) = values(raw, sec, key) {
        // 条数不对整组丢弃：半套月名比缺省表更容易误导用户。
        if vals.len() == N {
            *dst = std::array::from_fn(|i| vals[i].clone());
        }
    }
}

/// 原始键值 → 三张表；缺键逐项退到 C 缺省。
fn build(raw: &Raw) -> Tables {
    let mut time = TimeTable::c();
    for (key, dst) in [
        ("d_fmt", &mut time.d_fmt),
        ("t_fmt", &mut time.t_fmt),
        ("d_t_fmt", &mut time.d_t_fmt),
        ("t_fmt_ampm", &mut time.t_fmt_ampm),
    ] {
        if let Some(v) = text(raw, "LC_TIME", key) {
            *dst = v;
        }
    }
    if let Some(v) = text(raw, "LC_TIME", "d_tstamp").or_else(|| text(raw, "LC_TIME", "date_fmt")) {
        time.date_fmt = v;
    }
    fill(raw, "LC_TIME", "day", &mut time.day);
    fill(raw, "LC_TIME", "abday", &mut time.abday);
    fill(raw, "LC_TIME", "mon", &mut time.mon);
    fill(raw, "LC_TIME", "abmon", &mut time.abmon);
    fill(raw, "LC_TIME", "am_pm", &mut time.am_pm);

    let mut num = Numeric::c();
    if let Some(v) = text(raw, "LC_NUMERIC", "decimal_point") {
        num.decimal_point = v;
    }
    if let Some(v) = text(raw, "LC_NUMERIC", "thousands_sep") {
        num.thousands_sep = v;
    }
    if let Some(g) = grouping(raw, "LC_NUMERIC", "grouping") {
        num.grouping = g;
    }

    let mut mon = Monetary::c();
    if let Some(v) = text(raw, "LC_MONETARY", "currency_symbol") {
        mon.currency_symbol = v;
    }
    if let Some(v) = text(raw, "LC_MONETARY", "mon_decimal_point") {
        mon.mon_decimal_point = v;
    }
    if let Some(v) = text(raw, "LC_MONETARY", "mon_thousands_sep") {
        mon.mon_thousands_sep = v;
    }
    if let Some(g) = grouping(raw, "LC_MONETARY", "mon_grouping") {
        mon.mon_grouping = g;
    }
    if let Some(v) = text(raw, "LC_MONETARY", "positive_sign") {
        mon.positive_sign = v;
    }
    if let Some(v) = text(raw, "LC_MONETARY", "negative_sign") {
        mon.negative_sign = v;
    }
    if let Some(v) = number(raw, "LC_MONETARY", "frac_digits") {
        // 小数位超过 18 位对 f64 没有意义，顺带挡住巨量补零。
        mon.frac_digits = v.clamp(0, 18) as u8;
    }
    for (key, dst) in [
        ("p_cs_precedes", &mut mon.p_cs_precedes),
        ("n_cs_precedes", &mut mon.n_cs_precedes),
    ] {
        if let Some(v) = flag(raw, "LC_MONETARY", key) {
            *dst = v;
        }
    }
    for (key, dst) in [
        ("p_sep_by_space", &mut mon.p_sep_by_space),
        ("n_sep_by_space", &mut mon.n_sep_by_space),
        ("p_sign_posn", &mut mon.p_sign_posn),
        ("n_sign_posn", &mut mon.n_sign_posn),
    ] {
        if let Some(v) = number(raw, "LC_MONETARY", key) {
            *dst = v.clamp(0, 4) as u8;
        }
    }

    Tables { time, num, mon }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// 写一个临时区域文件（只给解析器单测用；集成测试走 `tests/fixtures/locales/`）。
    fn temp_locale(name: &str, body: &str) -> PathBuf {
        static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("kanesumi-i18n-loc-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join(name), body).unwrap();
        d
    }

    #[test]
    fn 续行与注释按文件头声明的字符处理() {
        let d = temp_locale(
            "xx_XX",
            "comment_char %\nescape_char /\n\nLC_TIME\nabday\t\"A\";\"B\";/\n\t\"C\";\"D\";\"E\";\"F\";\"G\"\n%
% 注释整行与行尾注释都忽略
d_fmt\t\"%d.%m.%Y\" % 行尾注释\nEND LC_TIME\n",
        );
        let raw = parse_raw(&d, "xx_XX", 0).expect("必须解析成功");
        let t = build(&raw);
        assert_eq!(t.time.d_fmt, "%d.%m.%Y");
        assert_eq!(t.time.abday[0], "A");
        assert_eq!(t.time.abday[6], "G");
    }

    #[test]
    fn 引号内的转义符按双写还原() {
        // en_US 的 `d_fmt "%m//%d//%Y"`：`//` 是一个字面斜杠。
        let d = temp_locale(
            "yy_YY",
            "escape_char /\nLC_TIME\nd_fmt \"%m//%d//%Y\"\nEND LC_TIME\n",
        );
        let raw = parse_raw(&d, "yy_YY", 0).expect("必须解析成功");
        assert_eq!(build(&raw).time.d_fmt, "%m/%d/%Y");
    }

    #[test]
    fn copy_继承被拷贝文件的同名域() {
        let d = temp_locale(
            "zz_ZZ",
            "LC_NUMERIC\ncopy \"base_ZZ\"\ndecimal_point \".\"\nEND LC_NUMERIC\n",
        );
        std::fs::write(
            d.join("base_ZZ"),
            "LC_NUMERIC\nthousands_sep \"'\"\ngrouping 3\nEND LC_NUMERIC\n",
        )
        .unwrap();
        let raw = parse_raw(&d, "zz_ZZ", 0).unwrap();
        let t = build(&raw);
        // 本文件的键覆盖拷贝来的同名键，未写的键从被拷贝文件继承。
        assert_eq!(t.num.decimal_point, ".");
        assert_eq!(t.num.thousands_sep, "'");
        assert_eq!(t.num.grouping, vec![3]);
    }

    #[test]
    fn 空文件与只有无关域的文件视为解析失败() {
        let empty = temp_locale("aa_AA", "");
        assert!(parse_raw(&empty, "aa_AA", 0).is_none());
        let ident = temp_locale("bb_BB", "LC_IDENTIFICATION\ntitle \"x\"\nEND LC_IDENTIFICATION\n");
        assert!(parse_raw(&ident, "bb_BB", 0).is_none());
    }

    #[test]
    fn 月名条数不对整组退回缺省() {
        let d = temp_locale("cc_CC", "LC_TIME\nabmon \"1\";\"2\"\nEND LC_TIME\n");
        let t = build(&parse_raw(&d, "cc_CC", 0).unwrap());
        assert_eq!(t.time.abmon[0], "Jan");
        assert_eq!(t.time.abmon[11], "Dec");
    }
}
