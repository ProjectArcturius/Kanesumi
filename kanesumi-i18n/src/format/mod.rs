// format —— 区域格式（日期 / 时间 / 数字 / 货币）。参 `docs/THIRD_PARTY_PLAN.md` §〇-3 第 11 条、
// `docs/third_party/tasks/tp-g5-regional-format.md`。
//
// 为什么自己解析 glibc locale 而不引 chrono / ICU4X：用户裁定区域格式先做 glibc 子集
// （与 GLib 同路），且 0.x 阶段不新增依赖。trait 留成可替换后端，日后整体换 ICU4X 时
// 调用方不必改。相对时间（「3 分钟前」）与数字缩写不在范围内。
//
// 时区换算不做：调用方先把时刻换算成本地年月日时分秒再交给本模块，所以这里的
// [`Date`] / [`Time`] 是「裸本地时间」，不含偏移量。

mod glibc;

pub use glibc::{FormatSource, GLIBC_LOCALE_DIR, GlibcFormat, normalize_locale};

/// 公历日期（本地时间，与具体时区无关）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Date {
    /// 构造日期。越界的月 / 日不在构造期报错（格式化时按给定数值输出），
    /// 因为调用方往往从系统时间直接截取，不愿为「保证合法」多写一层校验。
    pub const fn new(year: i32, month: u32, day: u32) -> Self {
        Self { year, month, day }
    }

    /// 星期下标（0 = 周日 … 6 = 周六）。
    ///
    /// 用「1970-01-01 是星期四」做锚点，按格里历日数取模，不依赖系统时区与 locale；
    /// 这样调用方不必自己算星期，也不会因为少传一个字段而把 `%A` 印成周日。
    pub(crate) fn weekday_index(self) -> usize {
        // days_from_civil（Howard Hinnant 算法），对负数年份同样成立。
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = i64::from(self.month);
        let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        let days = era * 146_097 + doe - 719_468;
        // 1970-01-01 是周四（4）。
        (days + 4).rem_euclid(7) as usize
    }
}

/// 一天中的时刻（秒精度；毫秒 / 纳秒不参与区域格式）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Time {
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

impl Time {
    /// 构造时刻。越界值同样不报错，格式化时按给定数值输出。
    pub const fn new(hour: u32, minute: u32, second: u32) -> Self {
        Self { hour, minute, second }
    }
}

/// 日期与时刻的组合（`d_t_fmt` 的输入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct DateTime {
    pub date: Date,
    pub time: Time,
}

impl DateTime {
    pub const fn new(date: Date, time: Time) -> Self {
        Self { date, time }
    }
}

/// 区域格式后端。
///
/// 五种输出覆盖应用日常需要的全部区域差异；实现者只需保证「同一份数据同一份输出」，
/// 不做时区推算、不做相对时间、不做数字缩写。缺省实现 [`GlibcFormat`] 读系统
/// glibc locale 数据，读不到时回落 C / 内置 en-US 表。
pub trait RegionalFormat {
    /// 短日期（glibc `LC_TIME` 的 `d_fmt`）。
    fn date(&self, date: Date) -> String;

    /// 时刻（glibc `LC_TIME` 的 `t_fmt`；12 / 24 小时制由格式串里的 `%I` / `%H` 决定）。
    fn time(&self, time: Time) -> String;

    /// 日期 + 时刻（glibc `LC_TIME` 的 `d_t_fmt`；该键缺失时拼 `d_fmt` + 空格 + `t_fmt`）。
    fn date_time(&self, dt: DateTime) -> String;

    /// 数字：小数点为区域小数点、整数部分按区域分组，`fraction_digits` 为小数位数。
    fn number(&self, value: f64, fraction_digits: usize) -> String;

    /// 货币：符号位置、小数位、负号位置与分组规则都取 `LC_MONETARY`。
    fn currency(&self, amount: f64) -> String;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 星期_锚点与跨年都成立() {
        // 1970-01-01 周四；2026-12-03 周四（本机 `date` 同日核对）。
        assert_eq!(Date::new(1970, 1, 1).weekday_index(), 4);
        assert_eq!(Date::new(2026, 12, 3).weekday_index(), 4);
        // 2024-02-29（闰日）是周四。
        assert_eq!(Date::new(2024, 2, 29).weekday_index(), 4);
        // 2000-01-01 是周六（世纪闰年）。
        assert_eq!(Date::new(2000, 1, 1).weekday_index(), 6);
        // 1969-12-31 是周三（负日数分支）。
        assert_eq!(Date::new(1969, 12, 31).weekday_index(), 3);
    }
}
