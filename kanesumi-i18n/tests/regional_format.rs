// 区域格式的对外契约：数据全部来自 `tests/fixtures/locales/`，不依赖本机装了哪些区域，
// 也不读写进程环境（环境相关的判定在 `src/` 的单测里用纯函数覆盖）。

use std::path::{Path, PathBuf};

use kanesumi_i18n::format::{DateTime, Date, FormatSource, GlibcFormat, RegionalFormat, Time};

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/locales")
}

fn load(name: &str) -> GlibcFormat {
    GlibcFormat::load_in(fixture_dir(), name)
}

/// 2026-12-03 14:05:09（周四；与任务书当天同一日期，便于人工核对）。
fn sample() -> DateTime {
    DateTime::new(Date::new(2026, 12, 3), Time::new(14, 5, 9))
}

#[test]
fn 四区域的日期_时刻_日期时间() {
    let dt = sample();
    for (name, date, time, date_time) in [
        ("zh_CN", "2026年12月03日", "14:05:09", "2026年12月03日 星期四 14:05:09"),
        ("en_US", "12/03/2026", "02:05:09 PM", "Thu 03 Dec 2026 02:05:09 PM"),
        ("ja_JP", "2026年12月03日", "14時05分09秒", "2026年12月03日 14時05分09秒"),
        ("de_DE", "03.12.2026", "14:05:09", "Do 03 Dez 2026 14:05:09"),
    ] {
        let f = load(name);
        assert_eq!(f.source(), FormatSource::Glibc, "{name} 必须读到夹具");
        assert_eq!(f.date(dt.date), date, "{name} 日期");
        assert_eq!(f.time(dt.time), time, "{name} 时刻");
        assert_eq!(f.date_time(dt), date_time, "{name} 日期时间");
    }
}

#[test]
fn 十二与二十四小时制由格式串决定() {
    let noon = Time::new(12, 0, 0);
    let midnight = Time::new(0, 5, 9);
    let en = load("en_US");
    let zh = load("zh_CN");
    // 12 小时制：0 点写 12 AM、12 点写 12 PM（`%I` 的 POSIX 语义）。
    assert_eq!(en.time(Time::new(14, 5, 9)), "02:05:09 PM");
    assert_eq!(en.time(noon), "12:00:00 PM");
    assert_eq!(en.time(midnight), "12:05:09 AM");
    // 24 小时制：同一时刻不出现 AM/PM，零点写 00。
    assert_eq!(zh.time(Time::new(14, 5, 9)), "14:05:09");
    assert_eq!(zh.time(midnight), "00:05:09");
}

#[test]
fn 小数与千分位按区域() {
    for (name, expected) in [
        ("zh_CN", "1,234,567.50"),
        ("en_US", "1,234,567.50"),
        ("ja_JP", "1,234,567.50"),
        ("de_DE", "1.234.567,50"),
    ] {
        assert_eq!(load(name).number(1_234_567.5, 2), expected, "{name}");
    }
    // 小数位与负号。
    assert_eq!(load("de_DE").number(-1234.5, 1), "-1.234,5");
    assert_eq!(load("zh_CN").number(0.5, 1), "0.5");
    assert_eq!(load("de_DE").number(0.5, 1), "0,5");
    // 小数位 0：不输出小数点。
    assert_eq!(load("zh_CN").number(999.9, 0), "1,000");
}

#[test]
fn 货币_符号位置与小数位() {
    assert_eq!(load("en_US").currency(1234.5), "$1,234.50");
    assert_eq!(load("en_US").currency(-1234.5), "-$1,234.50");
    assert_eq!(load("zh_CN").currency(1234.5), "¥1,234.50");
    assert_eq!(load("zh_CN").currency(-1234.5), "-¥1,234.50");
    // 德国：符号后置，与数值之间一个空格。
    assert_eq!(load("de_DE").currency(1234.5), "1.234,50 €");
    assert_eq!(load("de_DE").currency(-1234.5), "-1.234,50 €");
    // 日本：0 位小数，正负号贴在货币符号之后（glibc `n_sign_posn 4`）。
    assert_eq!(load("ja_JP").currency(1235.0), "￥1,235");
    assert_eq!(load("ja_JP").currency(-1235.0), "￥-1,235");
}

#[test]
fn ctime_时间戳走_date_fmt_与_d_tstamp_两个键() {
    // zh 夹具只写任务书用的 `d_tstamp`，en 夹具写 glibc 实际的 `date_fmt`。
    assert_eq!(load("zh_CN").timestamp(sample()), "2026年12月03日 星期四 14:05:09");
    assert_eq!(load("en_US").timestamp(sample()), "Thu Dec  3 02:05:09 PM 2026");
    // de 夹具的 `date_fmt` 带 `%-d`（不补位）与 `%Z`（空串，连带吞掉一侧空格）。
    assert_eq!(load("de_DE").timestamp(sample()), "Do 3. Dez 14:05:09 2026");
    // 坏文件 → C 缺省时间戳（英文名 + 24 小时制 + `%e` 补空格）。
    assert_eq!(load("xx_XX").timestamp(sample()), "Thu Dec  3 14:05:09 2026");
}

#[test]
fn 区域名归一后命中同一份数据() {
    let posix = load("zh_CN.UTF-8");
    let bcp47 = load("zh-CN");
    assert_eq!(posix.source(), FormatSource::Glibc);
    assert_eq!(bcp47.date(sample().date), posix.date(sample().date));
    // 编码与修饰不参与查文件。
    assert_eq!(load("de-de").date(sample().date), "03.12.2026");
    // C / POSIX 一律按 C 语义：两位年、24 小时制。
    for name in ["C", "POSIX", "C.UTF-8"] {
        let f = load(name);
        assert_eq!(f.source(), FormatSource::C, "{name}");
        assert_eq!(f.date(sample().date), "12/03/26");
        assert_eq!(f.time(sample().time), "14:05:09");
    }
}

#[test]
fn 缺文件与坏文件分别回落_c_与内置英文() {
    // 有文件但一个可用键都没有 → C。
    let broken = load("xx_XX");
    assert_eq!(broken.source(), FormatSource::C);
    assert_eq!(broken.date(sample().date), "12/03/26");

    // 完全没有该区域 → C（法语不会被当成英文）。
    let fr = load("fr_FR.UTF-8");
    assert_eq!(fr.source(), FormatSource::C);
    assert_eq!(fr.locale(), "fr_FR");
    assert_eq!(fr.date(sample().date), "12/03/26");

    // 请求 en_US 但没有文件 → 内置 en-US 表（12 小时制 + `$`）。
    let missing = fixture_dir().join("并没有这个目录");
    let en = GlibcFormat::load_in(&missing, "en_US.UTF-8");
    assert_eq!(en.source(), FormatSource::EnUs);
    assert_eq!(en.date(sample().date), "12/03/2026");
    assert_eq!(en.time(sample().time), "02:05:09 PM");
    assert_eq!(en.currency(1.5), "$1.50");
}

#[test]
fn 越界与特殊数值不_panic() {
    let zh = load("zh_CN");
    // 月 / 日 / 时越界：照印，不崩溃。
    assert!(zh.date(Date::new(2026, 0, 40)).contains("2026"));
    assert_eq!(zh.time(Time::new(99, 99, 99)), "99:99:99");
    // NaN / 无穷：交给 f64 的 Display。
    assert!(zh.number(f64::NAN, 2).contains("NaN"));
    assert!(zh.currency(f64::INFINITY).contains("inf"));
}
