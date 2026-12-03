// 指令展开与数字 / 金额拼装：glibc `strftime` 与 `localeconv` 的子集。
//
// 支持的指令见 `docs/third_party/reports/tp-g5.md` 的支持表；不支持的指令原样保留
// （`%Q`），这样格式串写错时用户看得见，而不是被静默吞成空串。时区指令 `%Z` / `%z`
// 输出空串：本模块不做时区换算，调用方给的是本地时间。参 tp-g5 任务书第 1 条。

use std::fmt::Write as _;

use super::table::{Monetary, TimeTable};
use crate::format::{Date, Time};

/// 别名（`%c` → `d_t_fmt`）的递归上限，防止区域文件自引用。
const MAX_DEPTH: u8 = 4;

/// 按 `fmt` 展开一个日期 / 时刻。`date` 或 `time` 缺失时对应的日期 / 时刻指令输出空串
/// （`time()` 只给时刻，`date()` 只给日期），不编造 1970-01-01 之类的假值。
pub(crate) fn expand(
    t: &TimeTable,
    fmt: &str,
    date: Option<Date>,
    time: Option<Time>,
    depth: u8,
) -> String {
    let mut out = String::new();
    let mut chars = fmt.chars();
    let mut skip_space = false;
    while let Some(c) = chars.next() {
        if skip_space {
            skip_space = false;
            if c == ' ' {
                continue;
            }
        }
        if c != '%' {
            out.push(c);
            continue;
        }
        let Some(first) = chars.next() else {
            out.push('%');
            break;
        };
        // glibc 的补位标志：`%-d` 不补，`%_d` 补空格，`%0d` 补零（真实区域文件常用，如 de 的 `%-d`）。
        let (flag, d) = if matches!(first, '-' | '_' | '0') {
            match chars.next() {
                Some(next) => (Some(first), next),
                None => {
                    out.push('%');
                    out.push(first);
                    break;
                }
            }
        } else {
            (None, first)
        };
        let pad = |default: Pad| match flag {
            Some('-') => Pad::None,
            Some('_') => Pad::Space,
            Some('0') => Pad::Zero,
            _ => default,
        };
        let sub = |f: &str| {
            if depth < MAX_DEPTH {
                expand(t, f, date, time, depth + 1)
            } else {
                f.to_string()
            }
        };
        match d {
            'Y' => push_num(&mut out, date.map(|d| d.year), 4, pad(Pad::Zero)),
            'y' => push_num(&mut out, date.map(|d| d.year.rem_euclid(100)), 2, pad(Pad::Zero)),
            'm' => push_num(&mut out, date.map(|d| d.month), 2, pad(Pad::Zero)),
            'd' => push_num(&mut out, date.map(|d| d.day), 2, pad(Pad::Zero)),
            'e' => push_num(&mut out, date.map(|d| d.day), 2, pad(Pad::Space)),
            'H' => push_num(&mut out, time.map(|t| t.hour), 2, pad(Pad::Zero)),
            'I' => push_num(
                &mut out,
                time.map(|t| if t.hour % 12 == 0 { 12 } else { t.hour % 12 }),
                2,
                pad(Pad::Zero),
            ),
            'M' => push_num(&mut out, time.map(|t| t.minute), 2, pad(Pad::Zero)),
            'S' => push_num(&mut out, time.map(|t| t.second), 2, pad(Pad::Zero)),
            'p' => {
                if let Some(clock) = time {
                    out.push_str(&t.am_pm[(clock.hour >= 12) as usize]);
                }
            }
            'a' => {
                if let Some(d) = date {
                    out.push_str(&t.abday[d.weekday_index()]);
                }
            }
            'A' => {
                if let Some(d) = date {
                    out.push_str(&t.day[d.weekday_index()]);
                }
            }
            'b' | 'h' => push_month(&mut out, t, date, false),
            'B' => push_month(&mut out, t, date, true),
            // 别名：与 glibc 一致的展开，方便区域文件只写 `%T` / `%r`。
            'F' => out.push_str(&sub("%Y-%m-%d")),
            'T' => out.push_str(&sub("%H:%M:%S")),
            'R' => out.push_str(&sub("%H:%M")),
            'D' => out.push_str(&sub("%m/%d/%y")),
            'r' => out.push_str(&sub(&t.t_fmt_ampm)),
            'x' => out.push_str(&sub(&t.d_fmt)),
            'X' => out.push_str(&sub(&t.t_fmt)),
            'c' => out.push_str(&sub(&t.d_t_fmt)),
            // 不做时区换算：本地时间的偏移量由调用方掌握，这里不该凭空写一个缩写。
            // 展开成空串时吞掉紧跟的一个分隔空格（`PM %Z %Y` → `PM 2026`），
            // 末尾的空格由调用方（`trim_end`）收拾。
            'Z' | 'z' => skip_space = true,
            'n' => out.push('\n'),
            't' => out.push('\t'),
            '%' => out.push('%'),
            // 不支持的指令原样保留，格式串里的错误保持可见。
            other => {
                out.push('%');
                out.push(other);
            }
        }
    }
    out
}

/// 补位方式（glibc 的 `%-` / `%_` / `%0` 标志，缺省按指令自身的约定）。
#[derive(Clone, Copy)]
pub(super) enum Pad {
    Zero,
    Space,
    None,
}

/// 数字指令：`None` 输出空串；越界值按给定数值照印（不 panic、不夹紧）。
fn push_num(out: &mut String, value: Option<impl Into<i64>>, width: usize, pad: Pad) {
    let Some(v) = value else {
        return;
    };
    let n: i64 = v.into();
    match pad {
        // 宽度是「最少位数」，负年份会自然占满符号位。
        Pad::Zero => {
            let _ = write!(out, "{n:0width$}", width = width);
        }
        Pad::Space => {
            let _ = write!(out, "{n:>width$}", width = width);
        }
        Pad::None => {
            let _ = write!(out, "{n}");
        }
    }
}

fn push_month(out: &mut String, t: &TimeTable, date: Option<Date>, full: bool) {
    let Some(d) = date else {
        return;
    };
    // 月越界（0 或 >12）时退到一月，避免索引 panic。
    let i = (d.month.clamp(1, 12) - 1) as usize;
    out.push_str(if full { &t.mon[i] } else { &t.abmon[i] });
}

/// 数字：小数位 + 整数分组。`NaN` / `inf` 直接交给 `f64` 的 Display（区域格式无意义）。
pub(crate) fn format_number(
    value: f64,
    fraction_digits: usize,
    decimal_point: &str,
    thousands_sep: &str,
    grouping: &[i16],
) -> String {
    if !value.is_finite() {
        return format!("{value}");
    }
    let digits = fraction_digits.min(18);
    let text = format!("{:.*}", digits, value.abs());
    let (int_part, frac_part) = match text.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (text.as_str(), None),
    };
    let mut out = String::new();
    if value < 0.0 {
        out.push('-');
    }
    out.push_str(&group_digits(int_part, thousands_sep, grouping));
    if let Some(f) = frac_part {
        out.push_str(decimal_point);
        out.push_str(f);
    }
    out
}

/// 整数部分分组：从右往左按 `grouping` 取段，末项重复，`0` / 负数表示其余不再分。
fn group_digits(digits: &str, sep: &str, grouping: &[i16]) -> String {
    if sep.is_empty() || grouping.is_empty() || digits.is_empty() {
        return digits.to_string();
    }
    let chars: Vec<char> = digits.chars().collect();
    let mut end = chars.len();
    let mut idx = 0;
    let mut groups: Vec<String> = Vec::new();
    while end > 0 {
        let size = grouping[idx.min(grouping.len() - 1)];
        if size <= 0 {
            break;
        }
        let start = end.saturating_sub(size as usize);
        groups.push(chars[start..end].iter().collect());
        end = start;
        idx = (idx + 1).min(grouping.len() - 1);
    }
    if end > 0 {
        groups.push(chars[..end].iter().collect());
    }
    groups.reverse();
    groups.join(sep)
}

/// 金额：符号位置、间隔、小数位与负号位置全部取 `LC_MONETARY`。
pub(crate) fn format_currency(amount: f64, m: &Monetary) -> String {
    if !amount.is_finite() {
        return format!("{amount}");
    }
    let negative = amount < 0.0;
    let number = format_number(
        amount.abs(),
        m.frac_digits as usize,
        &m.mon_decimal_point,
        &m.mon_thousands_sep,
        &m.mon_grouping,
    );
    let sep = match if negative { m.n_sep_by_space } else { m.p_sep_by_space } {
        1 => " ",
        2 => "\u{a0}",
        _ => "",
    };
    let precedes = if negative { m.n_cs_precedes } else { m.p_cs_precedes };
    let sign = if negative { &m.negative_sign } else { &m.positive_sign };
    let posn = if negative { m.n_sign_posn } else { m.p_sign_posn };
    let sym = &m.currency_symbol;

    // 3 / 4 号位把符号贴在货币符号两侧，其余号位把它放在金额整体之外。
    let core = match posn {
        3 => {
            let s = format!("{sign}{sym}");
            if precedes { format!("{s}{sep}{number}") } else { format!("{number}{sep}{s}") }
        }
        4 => {
            let s = format!("{sym}{sign}");
            if precedes { format!("{s}{sep}{number}") } else { format!("{number}{sep}{s}") }
        }
        _ if precedes => format!("{sym}{sep}{number}"),
        _ => format!("{number}{sep}{sym}"),
    };
    match posn {
        0 => format!("({core})"),
        1 => format!("{sign}{core}"),
        2 => format!("{core}{sign}"),
        // 3 / 4 已在 core 里就位。
        _ => core,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c_time() -> TimeTable {
        TimeTable::c()
    }

    #[test]
    fn 指令展开_未给日期或时刻时留空() {
        let t = c_time();
        let d = Date::new(2026, 12, 3);
        assert_eq!(expand(&t, "%Y-%m-%d", Some(d), None, 0), "2026-12-03");
        assert_eq!(expand(&t, "%H:%M", None, Some(Time::new(7, 5, 0)), 0), "07:05");
        // 只给时刻时日期指令留空，不编造日期。
        assert_eq!(expand(&t, "%Y年%H时", None, Some(Time::new(7, 5, 0)), 0), "年07时");
    }

    #[test]
    fn 不支持的指令原样保留_时区指令为空() {
        let t = c_time();
        let d = Date::new(2026, 12, 3);
        assert_eq!(expand(&t, "%Q%Z|%z", Some(d), None, 0), "%Q|");
        assert_eq!(expand(&t, "100%%", Some(d), None, 0), "100%");
        // 空指令连带吞掉一侧分隔空格，日期里不留下双空格。
        assert_eq!(expand(&t, "%Y %Z %m", Some(d), None, 0), "2026 12");
    }

    #[test]
    fn 补位标志_不补_空格_补零() {
        let t = c_time();
        let d = Date::new(2026, 1, 3);
        assert_eq!(expand(&t, "%-d|%_d|%0e|%-m", Some(d), None, 0), "3| 3|03|1");
    }

    #[test]
    fn 分组_末项重复_零项停止() {
        assert_eq!(group_digits("1234567", ",", &[3]), "1,234,567");
        assert_eq!(group_digits("1234567", ".", &[3, 2]), "12.34.567");
        assert_eq!(group_digits("123", ",", &[3]), "123");
        // 末项 0 = 其余不再分组。
        assert_eq!(group_digits("1234567", ",", &[3, 0]), "1234,567");
        assert_eq!(group_digits("1234567", "", &[3]), "1234567");
    }

    #[test]
    fn 数字_小数位与负号() {
        assert_eq!(format_number(1234.5, 2, ".", ",", &[3]), "1,234.50");
        assert_eq!(format_number(-1234.5, 2, ",", ".", &[3]), "-1.234,50");
        assert_eq!(format_number(0.0, 0, ".", ",", &[3]), "0");
        assert!(format_number(f64::NAN, 2, ".", ",", &[3]).contains("NaN"));
    }

    #[test]
    fn 金额_符号前后与括号记法() {
        let mut m = Monetary::en_us();
        assert_eq!(format_currency(1234.5, &m), "$1,234.50");
        assert_eq!(format_currency(-1234.5, &m), "-$1,234.50");
        m.n_sign_posn = 0;
        assert_eq!(format_currency(-1.0, &m), "($1.00)");
        m.n_sign_posn = 4;
        assert_eq!(format_currency(-1.0, &m), "$-1.00");
        m.p_cs_precedes = false;
        m.p_sep_by_space = 2;
        assert_eq!(format_currency(1.0, &m), "1.00\u{a0}$");
    }
}
