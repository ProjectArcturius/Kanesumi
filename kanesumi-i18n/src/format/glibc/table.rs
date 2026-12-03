// 区域数据表：C 与内置 en-US 两套缺省，以及解析结果落进的容器。
//
// 为什么缺省值住在代码里：musl 系统没有 `/usr/share/i18n/locales`，glibc 系统的
// `locales` 包也可能没生成某个区域。缺省表让「读不到」永远退化成可用的 C 语义，
// 而不是把 `%Y` 原样印给用户。参 tp-g5 任务书第 1 条。

/// `LC_TIME`：格式串与月 / 星期名。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TimeTable {
    pub d_fmt: String,
    pub t_fmt: String,
    pub d_t_fmt: String,
    pub t_fmt_ampm: String,
    /// ctime 风格时间戳（`date(1)` 的缺省输出）。glibc 用 `date_fmt`，任务书称 `d_tstamp`，
    /// 两个键都认，先 `d_tstamp` 后 `date_fmt`。
    pub date_fmt: String,
    pub am_pm: [String; 2],
    pub day: [String; 7],
    pub abday: [String; 7],
    pub mon: [String; 12],
    pub abmon: [String; 12],
}

/// `LC_NUMERIC`：小数点、千分位与分组规则。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Numeric {
    pub decimal_point: String,
    pub thousands_sep: String,
    /// 分组大小，从右往左用；末项重复，`0` / `-1` 表示「其余不再分组」。
    pub grouping: Vec<i16>,
}

/// `LC_MONETARY`：货币符号、金额小数位、符号位置与负号位置。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Monetary {
    pub currency_symbol: String,
    pub mon_decimal_point: String,
    pub mon_thousands_sep: String,
    pub mon_grouping: Vec<i16>,
    pub positive_sign: String,
    pub negative_sign: String,
    pub frac_digits: u8,
    /// 正 / 负金额里货币符号是否在数值之前。
    pub p_cs_precedes: bool,
    pub n_cs_precedes: bool,
    /// 符号与数值之间：0 = 无间隔，1 = 空格，2 = 不换行空格。
    pub p_sep_by_space: u8,
    pub n_sep_by_space: u8,
    /// 0 = 括号括起金额，1 = 符号在前，2 = 符号在后，3 = 符号在货币符号前，4 = 在货币符号后。
    pub p_sign_posn: u8,
    pub n_sign_posn: u8,
}

const DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const ABDAY: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const ABMON: [&str; 12] =
    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

fn names<const N: usize>(src: [&str; N]) -> [String; N] {
    src.map(str::to_string)
}

impl TimeTable {
    /// C / POSIX 语义：24 小时制、`%m/%d/%y`（两位年，这是 POSIX 的原文）。
    pub(crate) fn c() -> Self {
        Self {
            d_fmt: "%m/%d/%y".to_string(),
            t_fmt: "%H:%M:%S".to_string(),
            d_t_fmt: "%a %b %e %H:%M:%S %Y".to_string(),
            t_fmt_ampm: String::new(),
            date_fmt: "%a %b %e %H:%M:%S %Y".to_string(),
            am_pm: names(["AM", "PM"]),
            day: names(DAYS),
            abday: names(ABDAY),
            mon: names(MONTHS),
            abmon: names(ABMON),
        }
    }

    /// 内置 en-US 表：与 glibc `en_US` 的 LC_TIME 对齐（12 小时制、`%m/%d/%Y`）。
    pub(crate) fn en_us() -> Self {
        Self {
            d_fmt: "%m/%d/%Y".to_string(),
            t_fmt: "%r".to_string(),
            d_t_fmt: "%a %d %b %Y %r %Z".to_string(),
            t_fmt_ampm: "%I:%M:%S %p".to_string(),
            date_fmt: "%a %b %e %r %Z %Y".to_string(),
            ..Self::c()
        }
    }
}

impl Numeric {
    pub(crate) fn c() -> Self {
        Self {
            decimal_point: ".".to_string(),
            thousands_sep: String::new(),
            grouping: vec![3],
        }
    }

    pub(crate) fn en_us() -> Self {
        Self {
            decimal_point: ".".to_string(),
            thousands_sep: ",".to_string(),
            grouping: vec![3],
        }
    }
}

impl Monetary {
    pub(crate) fn c() -> Self {
        Self {
            currency_symbol: String::new(),
            mon_decimal_point: ".".to_string(),
            mon_thousands_sep: String::new(),
            mon_grouping: vec![3],
            positive_sign: String::new(),
            negative_sign: "-".to_string(),
            frac_digits: 2,
            p_cs_precedes: true,
            n_cs_precedes: true,
            p_sep_by_space: 0,
            n_sep_by_space: 0,
            p_sign_posn: 1,
            n_sign_posn: 1,
        }
    }

    pub(crate) fn en_us() -> Self {
        Self {
            currency_symbol: "$".to_string(),
            mon_thousands_sep: ",".to_string(),
            ..Self::c()
        }
    }
}
