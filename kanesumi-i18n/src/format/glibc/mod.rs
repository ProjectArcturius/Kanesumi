// glibc 子集后端：读 `/usr/share/i18n/locales/<locale>`，只取 LC_TIME / LC_NUMERIC /
// LC_MONETARY 里本模块支持的键。参 tp-g5 任务书第 1 条。
//
// 回落链（为什么这么排）：请求的区域文件读不到或没有可用键时，先退 C 语义（24 小时制、
// 两位年、`.` 小数），因为 C 是 POSIX 里唯一保证存在的行为；请求的正是 en_US 时改退内置
// en-US 表（12 小时制、`$`），免得在没装 locales 的机器上把美式界面印成 `12/03/26`。
// musl 系统没有 glibc 的 locale 源数据，行为等同最后一级。

mod expand;
mod parse;
mod table;

use std::path::Path;

use crate::format::{Date, DateTime, RegionalFormat, Time};

/// glibc 区域源数据目录（Debian 由 `locales` 包提供；musl 系统没有）。
pub const GLIBC_LOCALE_DIR: &str = "/usr/share/i18n/locales";

/// 实际生效的数据来源，供诊断与测试判断走了哪一级回落。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FormatSource {
    /// 读到并解析了区域文件。
    Glibc,
    /// C / POSIX 语义（内置 C 表，或请求的就是 C）。
    C,
    /// 请求 en_US 但系统没有区域文件，用了内置 en-US 表。
    EnUs,
}

/// glibc 子集后端。
#[derive(Debug, Clone)]
pub struct GlibcFormat {
    /// 归一后的区域文件名（`C` / `zh_CN` …），诊断时能看出请求的是哪个区域。
    locale: String,
    source: FormatSource,
    time: table::TimeTable,
    num: table::Numeric,
    mon: table::Monetary,
}

impl GlibcFormat {
    /// 按进程环境探测并读系统区域数据：`LC_ALL` → `LC_TIME` → `LANG` 第一个非空者。
    ///
    /// 只看时序相关的三个变量，是因为格式主要落在 `LC_TIME`；`LC_NUMERIC` / `LC_MONETARY`
    /// 的独立设置不单独处理（见报告的不支持项）。
    pub fn detect() -> Self {
        Self::detect_in(GLIBC_LOCALE_DIR)
    }

    /// [`GlibcFormat::detect`] 的显式目录版（测试与自定义资源根使用）。
    pub fn detect_in(dir: impl AsRef<Path>) -> Self {
        let value = ["LC_ALL", "LC_TIME", "LANG"].iter().find_map(|k| {
            std::env::var(k).ok().filter(|v| !v.trim().is_empty())
        });
        match value {
            Some(v) => Self::load_in(dir, &v),
            None => Self::load_in(dir, "C"),
        }
    }

    /// 读系统缺省目录下 `locale` 的数据。
    pub fn load(locale: &str) -> Self {
        Self::load_in(GLIBC_LOCALE_DIR, locale)
    }

    /// 从指定目录读 `locale` 的数据；读不到时按模块注释里的回落链退表。
    pub fn load_in(dir: impl AsRef<Path>, locale: &str) -> Self {
        let dir = dir.as_ref();
        let name = normalize_locale(locale);
        if name == "C" {
            return Self::c_table(&name);
        }
        match parse::parse_file(dir, &name) {
            Some(t) => Self {
                locale: name,
                source: FormatSource::Glibc,
                time: t.time,
                num: t.num,
                mon: t.mon,
            },
            None if name == "en_US" => Self::en_us_table(&name),
            None => Self::c_table(&name),
        }
    }

    /// 内置 C 表（24 小时制、两位年）。
    fn c_table(locale: &str) -> Self {
        Self::builtin(
            locale,
            FormatSource::C,
            table::TimeTable::c(),
            table::Numeric::c(),
            table::Monetary::c(),
        )
    }

    /// 内置 en-US 表（12 小时制、`$`）。
    fn en_us_table(locale: &str) -> Self {
        Self::builtin(
            locale,
            FormatSource::EnUs,
            table::TimeTable::en_us(),
            table::Numeric::en_us(),
            table::Monetary::en_us(),
        )
    }

    fn builtin(
        locale: &str,
        source: FormatSource,
        time: table::TimeTable,
        num: table::Numeric,
        mon: table::Monetary,
    ) -> Self {
        Self { locale: locale.to_string(), source, time, num, mon }
    }

    /// 归一后的区域名。
    pub fn locale(&self) -> &str {
        &self.locale
    }

    /// 数据来源（glibc 文件 / C 表 / 内置 en-US 表）。
    pub fn source(&self) -> FormatSource {
        self.source
    }

    /// ctime 风格时间戳（glibc `date_fmt`，任务书里称 `d_tstamp`）。
    ///
    /// 单独给一个方法而不进 [`RegionalFormat`]：日志时间戳不属于可替换的区域格式契约，
    /// 换 ICU4X 后端时不该被迫实现它。
    pub fn timestamp(&self, dt: DateTime) -> String {
        trim_end(expand::expand(&self.time, &self.time.date_fmt, Some(dt.date), Some(dt.time), 0))
    }
}

/// 去掉格式串末尾因不支持指令（`%Z`）留下的空格：界面上尾随空白没有意义。
fn trim_end(s: String) -> String {
    s.trim_end().to_string()
}

impl RegionalFormat for GlibcFormat {
    fn date(&self, date: Date) -> String {
        trim_end(expand::expand(&self.time, &self.time.d_fmt, Some(date), None, 0))
    }

    fn time(&self, time: Time) -> String {
        trim_end(expand::expand(&self.time, &self.time.t_fmt, None, Some(time), 0))
    }

    fn date_time(&self, dt: DateTime) -> String {
        let fmt = if self.time.d_t_fmt.is_empty() {
            format!("{} {}", self.time.d_fmt, self.time.t_fmt)
        } else {
            self.time.d_t_fmt.clone()
        };
        trim_end(expand::expand(&self.time, &fmt, Some(dt.date), Some(dt.time), 0))
    }

    fn number(&self, value: f64, fraction_digits: usize) -> String {
        expand::format_number(
            value,
            fraction_digits,
            &self.num.decimal_point,
            &self.num.thousands_sep,
            &self.num.grouping,
        )
    }

    fn currency(&self, amount: f64) -> String {
        expand::format_currency(amount, &self.mon)
    }
}

/// 只有语言段时用的默认地区（`LANG=en` 这类写法在 glibc 里没有对应文件，给个常用地区）。
const BARE_LANGUAGE_REGION: [(&str, &str); 10] = [
    ("en", "US"),
    ("ja", "JP"),
    ("zh", "CN"),
    ("ko", "KR"),
    ("de", "DE"),
    ("fr", "FR"),
    ("es", "ES"),
    ("it", "IT"),
    ("pt", "PT"),
    ("ru", "RU"),
];

/// 区域名归一成 glibc 数据文件名。
///
/// `zh_CN.UTF-8` / `zh-CN` / `zh_CN@euro` → `zh_CN`；`C` / `POSIX` / 空串 → `C`；
/// `en` → `en_US`（常用地区表）。分词规则：首段是语言（小写），四字母段视为书写系统
/// （glibc 文件名不带书写系统，`zh-Hant` 按台湾落 `zh_TW`），两字母 / 三位数字段视为地区（大写）。
pub fn normalize_locale(value: &str) -> String {
    let base = value.split(['.', '@']).next().unwrap_or("").trim();
    if base.is_empty() || base.eq_ignore_ascii_case("C") || base.eq_ignore_ascii_case("POSIX") {
        return "C".to_string();
    }
    let (mut script, mut region) = (String::new(), String::new());
    let mut lang = String::new();
    for (i, part) in base.split(['_', '-']).filter(|p| !p.is_empty()).enumerate() {
        let alpha = part.chars().all(|c| c.is_ascii_alphabetic());
        if i == 0 {
            lang = part.to_ascii_lowercase();
        } else if script.is_empty() && region.is_empty() && part.len() == 4 && alpha {
            script = part.to_ascii_lowercase();
        } else if region.is_empty()
            && ((part.len() == 2 && alpha)
                || (part.len() == 3 && part.chars().all(|c| c.is_ascii_digit())))
        {
            region = part.to_ascii_uppercase();
        }
        // 其余段（变体）在 glibc 里写在 `@` 之后，上面已经剥掉，这里忽略。
    }
    if lang.is_empty() {
        return "C".to_string();
    }
    if region.is_empty() {
        region = match (script.as_str(), BARE_LANGUAGE_REGION.iter().find(|(l, _)| *l == lang)) {
            ("hant", _) => "TW".to_string(),
            ("hans", _) => "CN".to_string(),
            (_, Some((_, r))) => (*r).to_string(),
            _ => String::new(),
        };
    }
    if region.is_empty() { lang } else { format!("{lang}_{region}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 区域名归一_编码修饰与分隔符() {
        assert_eq!(normalize_locale("zh_CN.UTF-8"), "zh_CN");
        assert_eq!(normalize_locale("zh-CN"), "zh_CN");
        assert_eq!(normalize_locale("zh_CN@euro"), "zh_CN");
        assert_eq!(normalize_locale("de-de"), "de_DE");
        assert_eq!(normalize_locale("en_US.utf8"), "en_US");
        assert_eq!(normalize_locale("sr_RS.UTF-8@latin"), "sr_RS");
        assert_eq!(normalize_locale("es_419"), "es_419");
    }

    #[test]
    fn 区域名归一_c_posix_与书写系统() {
        for c in ["C", "POSIX", "C.UTF-8", "c", "posix", ""] {
            assert_eq!(normalize_locale(c), "C", "{c}");
        }
        // 书写系统不是 glibc 文件名的一部分：繁简按台 / 陆落。
        assert_eq!(normalize_locale("zh-Hant"), "zh_TW");
        assert_eq!(normalize_locale("zh-Hant-TW"), "zh_TW");
        assert_eq!(normalize_locale("zh-Hans"), "zh_CN");
        // 只有语言段时取常用地区；表外语言保持原样（查不到文件即回落 C）。
        assert_eq!(normalize_locale("en"), "en_US");
        assert_eq!(normalize_locale("ja"), "ja_JP");
        assert_eq!(normalize_locale("eo"), "eo");
    }

    #[test]
    fn 缺目录时按请求区域选回落级别() {
        let missing = std::env::temp_dir().join("kanesumi-i18n-absent-locales");
        let en = GlibcFormat::load_in(&missing, "en_US.UTF-8");
        assert_eq!(en.source(), FormatSource::EnUs);
        assert_eq!(en.locale(), "en_US");
        // 12 小时制 + `$` 是内置 en-US 表的行为。
        assert_eq!(en.time(Time::new(14, 5, 9)), "02:05:09 PM");
        assert!(en.currency(1.5).starts_with('$'));

        let c = GlibcFormat::load_in(&missing, "C");
        assert_eq!(c.source(), FormatSource::C);
        assert_eq!(c.time(Time::new(14, 5, 9)), "14:05:09");

        let fr = GlibcFormat::load_in(&missing, "fr_FR.UTF-8");
        assert_eq!(fr.source(), FormatSource::C);
        assert_eq!(fr.locale(), "fr_FR");
    }
}
