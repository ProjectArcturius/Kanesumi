# tp-g5 + tp-d2b：区域格式与运行时资源接线

分支 `tp/g5`（基于 main `3b079f1`，tp-d12 已合入）。工作现场 `/home/rain/kt/l5b`，
`CARGO_TARGET_DIR=/home/rain/kt/target-l5b`，门日志 `~/.local/state/kanesumi/tp-g5/gates/`。
环境：Arch Linux（glibc 2.42，`/usr/share/i18n/locales` 371 个文件）、rustc 1.95.0。

**结论一句话**：`kanesumi-i18n` 新增 `format` 模块（`RegionalFormat` trait + glibc 子集后端），
五区域夹具全绿；`default_dirs()` 接上 `$XDG_DATA_DIRS` 一级，portal 后端在 deb / AUR 配方里列为推荐依赖。
三条验收命令全部退出 0；deb 配方本机无 dpkg 工具，**未运行验证**。

## 一、改动文件

| 提交 | 文件 | 改动 |
|---|---|---|
| `feat(i18n)` | `kanesumi-i18n/src/lib.rs` | `default_dirs()` 加 `$XDG_DATA_DIRS` 一级；纯函数内核加第二参数；同目录去重；查找顺序用例扩到五级 |
| `feat(i18n/format)` | `kanesumi-i18n/src/format/mod.rs` | `RegionalFormat` trait、`Date` / `Time` / `DateTime`（星期由格里历日数推出） |
| 同上 | `kanesumi-i18n/src/format/glibc/mod.rs` | `GlibcFormat`：`load` / `load_in` / `detect` / `detect_in` / `locale` / `source` / `timestamp`、区域名归一、回落链 |
| 同上 | `kanesumi-i18n/src/format/glibc/parse.rs` | glibc 区域文件解析（注释 / 续行 / 引号内转义 / `copy` / 三个域） |
| 同上 | `kanesumi-i18n/src/format/glibc/table.rs` | C 与内置 en-US 两套缺省表、解析结果容器 |
| 同上 | `kanesumi-i18n/src/format/glibc/expand.rs` | 指令展开、分组、金额拼装 |
| 同上 | `kanesumi-i18n/tests/regional_format.rs`、`tests/fixtures/locales/{zh_CN,en_US,ja_JP,de_DE,xx_XX}` | 对外契约测试与最小 glibc 片段（`xx_XX` 是坏文件，用来看回落） |
| 同上 | `docs/API_SURFACE.txt` | 重生成，纯新增 27 行、无移除 |
| `build(packaging)` | `packaging/kanesumi-runtime/debian/control`、`PKGBUILD` | portal 前端与通用后端列为 Recommends / optdepends |

`kanesumi-i18n/Cargo.toml` **未改**：没有引入任何新依赖。
`format` 提交另动 `kanesumi-i18n/src/lib.rs` 一行（`pub mod format;` 挂上模块）。

## 二、验收命令（原样 + 退出码 + 汇总行）

```text
$ cd /home/rain/kt/l5b
$ export CARGO_TARGET_DIR=/home/rain/kt/target-l5b
$ cargo test -p kanesumi-i18n
test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
EXIT=0
```

（三行依次是 lib 单测 31、集成测试 `regional_format` 8、文档测试 0。）

```text
$ cargo run -q -p kanesumi-element --example api_surface > docs/API_SURFACE.txt
EXIT=0

$ cargo test -p kanesumi-element --test api_surface
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
EXIT=0
```

快照 diff 全为新增（27 行），关键几行：

```text
+ pub trait RegionalFormat {
+ pub struct GlibcFormat {
+ pub struct Date { [NE]
+ pub struct Time { [NE]
+ pub struct DateTime { [NE]
+ pub enum FormatSource { [NE]
+ pub fn load_in(dir: impl AsRef<Path>, locale: &str) -> Self {
+ pub fn normalize_locale(value: &str) -> String {
+ pub fn timestamp(&self, dt: DateTime) -> String {
+ pub const GLIBC_LOCALE_DIR: &str = "/usr/share/i18n/locales";
```

```text
$ cargo clippy -p kanesumi-i18n --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.07s
EXIT=0（`^warning` 计数 0）
```

## 三、glibc 指令支持表

### 3.1 读取的键

| 域 | 键 | 用在哪 |
|---|---|---|
| `LC_TIME` | `d_fmt` | `date()` |
| `LC_TIME` | `t_fmt` | `time()` |
| `LC_TIME` | `d_t_fmt` | `date_time()`（缺失时拼 `d_fmt` + 空格 + `t_fmt`） |
| `LC_TIME` | `t_fmt_ampm` | `%r` |
| `LC_TIME` | `d_tstamp`（任务书名）→ `date_fmt`（glibc 实名），先前者 | `timestamp()` |
| `LC_TIME` | `day` / `abday` / `mon` / `abmon` / `am_pm` | `%A` / `%a` / `%B` / `%b` / `%p` |
| `LC_NUMERIC` | `decimal_point` / `thousands_sep` / `grouping` | `number()` |
| `LC_MONETARY` | `currency_symbol` / `mon_decimal_point` / `mon_thousands_sep` / `mon_grouping` / `positive_sign` / `negative_sign` / `frac_digits` / `p_cs_precedes` / `n_cs_precedes` / `p_sep_by_space` / `n_sep_by_space` / `p_sign_posn` / `n_sign_posn` | `currency()` |

月名 / 星期名数组条数不对时整组丢弃、退回缺省（半套月名比缺省更容易误导）；
`grouping` 支持 `3` / `3;2` / `-1` / `0`（末项重复，`0` / 负值表示其余不再分组）。
`copy "name"` 在同一域内继承被拷贝文件的键，本文件显式键优先。

### 3.2 支持的 `strftime` 指令

`%Y %y %m %d %e %H %I %M %S %p %a %A %b %h %B %n %t %%`，
别名 `%F %T %R %D %r %x %X %c`，补位标志 `%-d` / `%_d` / `%0d`（真实 `de_DE` 的 `date_fmt` 用 `%-d`）。

### 3.3 不支持 / 行为差异

| 项 | 行为 | 为什么 |
|---|---|---|
| `%Z` / `%z` | 展开成空串，并吞掉紧跟的一个分隔空格 | 不做时区换算，无法知道缩写；吞空格避免 `PM %Z %Y` 留双空格 |
| `%C %j %G %V %u %w %s %P %O… %E…` | 原样输出 `%X` | 格式串写错时保持可见，不静默吞掉 |
| `era_*` / `%EC` / `%EY` | 同上（不读 era 键） | 和历 / 民国历超出本子集 |
| `alt_digits`、`%O` 修饰符 | 数字始终 ASCII | 子集不做数字本地化 |
| `int_curr_symbol` / `int_*` | 不读，只做本地货币格式 | 国际货币（`CNY 1,234.50`）暂不需要 |
| `first_weekday` / `week` | 不读 | 不做周编号 |
| `<Uxxxx>` 字符名转义 | 不解析（`C` / `POSIX` 文件用这种写法，但 C 语义走内置表） | POSIX 源文件不是运行期数据；主要语言文件都是字面 UTF-8 |
| `LC_NUMERIC` / `LC_MONETARY` 独立设置 | 不单独处理，统一取一个区域名 | 只按 `LC_ALL` → `LC_TIME` → `LANG` 取第一个非空者 |
| 文件编码 | 必须 UTF-8，读不进来即回落 | glibc 区域文件都是 UTF-8；避免猜编码 |
| 数字舍入 | Rust `{:.prec}`（二进制值 + 半偶舍入） | 不引十进制库；`1234.5` 保 0 位小数得 `1234` |

### 3.4 回落链

1. 归一后的区域名是 `C` / `POSIX` → 内置 C 表（24 小时制、`%m/%d/%y`、`.` 小数、无千分位）。
2. 否则读 `<dir>/<区域名>`；读到且至少有一个可用键 → `FormatSource::Glibc`。
3. 读不到 / 没有可用键：请求的是 `en_US` → 内置 en-US 表（12 小时制、`$`）；其余 → C 表。

`GlibcFormat::source()` 与 `locale()` 让调用方与测试都能看出走了哪一级。

## 四、四区域对照表（夹具期望，`2026-12-03 14:05:09`）

| 区域 | `date` | `time` | `date_time` | `number(1234567.5, 2)` | `currency(1234.5)` | `currency(-1234.5)` |
|---|---|---|---|---|---|---|
| zh_CN | 2026年12月03日 | 14:05:09 | 2026年12月03日 星期四 14:05:09 | 1,234,567.50 | ¥1,234.50 | -¥1,234.50 |
| en_US | 12/03/2026 | 02:05:09 PM | Thu 03 Dec 2026 02:05:09 PM | 1,234,567.50 | $1,234.50 | -$1,234.50 |
| ja_JP | 2026年12月03日 | 14時05分09秒 | 2026年12月03日 14時05分09秒 | 1,234,567.50 | ￥1,235（`1235.0`，0 位小数） | ￥-1,235（`n_sign_posn 4`） |
| de_DE | 03.12.2026 | 14:05:09 | Do 03 Dez 2026 14:05:09 | 1.234.567,50 | 1.234,50 € | -1.234,50 € |

12 / 24 小时制：`en_US` 0 点 `12:05:09 AM`、12 点 `12:00:00 PM`；`zh_CN` 0 点 `00:05:09`。
时间戳：zh `2026年12月03日 星期四 14:05:09`（`d_tstamp`）、en `Thu Dec  3 02:05:09 PM 2026`（`date_fmt`）、
de `Do 3. Dez 14:05:09 2026`（`%-d` 不补位 + `%Z` 空串）、坏文件 `Thu Dec  3 14:05:09 2026`（C 缺省）。

### 真机冒烟（一次性，临时测试已删除，不入仓）

同一套代码读本机 `/usr/share/i18n/locales` 的真实文件（非夹具），结果与系统语义一致：

```text
zh_CN date="2026年12月03日" time="14时05分09秒" num="1,234,567.50" cur="￥1,234.50"
en_US date="12/03/2026" time="02:05:09 PM" dt="Thu 03 Dec 2026 02:05:09 PM" cur="$1,234.50"
ja_JP date="2026年12月03日" time="14時05分09秒" cur="￥1,234"（0 位小数）
de_DE date="03.12.2026" num="1.234.567,50" cur="1.234,50 €" ts="Do 3. Dez 14:05:09 2026"
fr_FR date="03/12/2026" num="1\u{202f}234\u{202f}567,50" cur="1\u{202f}234,50 €"
ru_RU date="03.12.2026" dt="Чт 03 дек 2026 14:05:09" num="1\u{202f}234\u{202f}567,50" cur="1\u{202f}234,50 ₽"
```

说明两点：真实 `zh_CN` 的货币符号是全角 `￥`，夹具为可读性用 `¥`；`fr_FR` / `ru_RU` 的千分位是
U+202F，按文件原样输出，没有替换成普通空格。

## 五、d2b：搜索顺序与打包字段

### 5.1 `default_dirs()`（高 → 低）

1. `KANESUMI_I18N_DIR`（未设时读 `ETHER_I18N_DIR`），可多个目录，按给出顺序；
2. `$XDG_DATA_DIRS` 每一项下的 `kanesumi/i18n`（未设 → `/usr/local/share`、`/usr/share`；
   相对路径与空项按 XDG 规范忽略）；
3. `/usr/share/kanesumi/i18n`；
4. `/usr/share/ether/i18n`（Ether 兼容）；
5. crate 内置四语言资源（不在列表里，由 `Catalog` 兜底）。

同一目录只留第一次出现：缺省 XDG 含 `/usr/share`，会与第 3 级重合，去重后每个域每个语言少读一遍盘。

### 5.2 打包字段

```text
debian/control:  Recommends: xdg-desktop-portal, xdg-desktop-portal-gtk
PKGBUILD:        optdepends=('xdg-desktop-portal: 文件选择、打开 URI 与外观设置（portal 前端）'
                             'xdg-desktop-portal-gtk: 桌面未自带 portal 后端时的通用后端')
```

`xdg-desktop-portal` 是前端（提供 `FileChooser` / `Settings` 接口），桌面自带的 KDE / GNOME 后端
会由桌面元包拉进来；`-gtk` 只作无自带后端时的通用兜底，两条一一对应。版本号未动。

校验：`bash -n PKGBUILD` 通过；`makepkg --printsrcinfo` 解析出两条 `optdepends`（日志见门目录）。
deb 侧**未跑**：本机是 Arch，没有 `dpkg` / `dpkg-deb` / `dpkg-buildpackage`。

## 六、新增公共项清单

| 公共项 | 谁消费、怎么用 | 失败怎么表现 |
|---|---|---|
| `format::RegionalFormat`（trait，5 方法） | 应用持有一个后端（`Box<dyn RegionalFormat>` 或泛型），调用 `date` / `time` / `date_time` / `number` / `currency` | 契约本身不失败；越界数值照印，`NaN` / `inf` 交给 `f64` 的 Display |
| `format::GlibcFormat::load` / `load_in` | 按区域名取后端；`load_in` 供测试与自定义资源根 | 读不到即回落，不返回错误、不 panic |
| `format::GlibcFormat::detect` / `detect_in` | 应用启动时按进程环境取后端 | 无环境变量 → `C` |
| `format::GlibcFormat::locale` / `source` | 诊断与测试判断走了哪一级回落 | 总是有值 |
| `format::GlibcFormat::timestamp` | 日志行首的 ctime 风格时间戳 | 缺 `d_tstamp` / `date_fmt` 时用 C 时间戳 |
| `format::Date` / `Time` / `DateTime`（`new`） | 调用方传入本地时间（时区自行换算） | 越界值照印，不 panic |
| `format::FormatSource`（`#[non_exhaustive]`） | 判断数据来源 | — |
| `format::GLIBC_LOCALE_DIR` | 诊断里报告默认查找目录 | — |
| `format::normalize_locale` | 把 `zh_CN.UTF-8` / `zh-CN` / `C` 归一成 glibc 文件名 | 空串 / `C` / `POSIX` → `C`；表外语言原样返回，查不到即回落 |
| `default_dirs()`（既有项，行为扩展） | `Catalog` 内部用；应用一般不必自调 | 目录不存在自然落到下一级 |

## 七、四态

- ✅ **实测通过**：`cargo test -p kanesumi-i18n`（31 + 8 全绿）、`api_surface` 示例与闸门测试（各 EXIT=0，
  快照纯新增 27 行）、`cargo clippy -p kanesumi-i18n --all-targets`（零告警）、
  `makepkg --printsrcinfo` 解析出 optdepends、真机 glibc 文件冒烟（6 个区域，输出见 §4）。
- ⚠️ **只做了静态 / 局部验证**：deb `Recommends` 未用 dpkg 工具校验（本机没有）；
  `GlibcFormat::detect()` 只覆盖纯函数与「目录缺失」用例，**未**在真实切换 `LANG` 的进程里跑过；
  跨桌面外观（portal 推荐装不装）未在真机验证。
- ❌ **没做**：时区换算、相对时间（「3 分钟前」）、数字缩写、era / `alt_digits`、musl 实机（无 glibc 目录，
  行为等同回落 C，只有推理没有实跑）。
- 🚫 **已知不做**：`int_curr_symbol` 国际货币格式、`%O` / `%E` 修饰符、周编号。

## 八、边界与遗留

- 只改任务书「允许改动」列出的路径；`kanesumi-i18n/README.md` 未更新（不在清单内），
  `format` 的用法目前只在模块文档与报告里 —— 建议后续把一节补进 README。
- `Cargo.toml` 的 `include` 不含 `tests/**`：夹具不随 crate 发布，不影响构建；
  若希望 `cargo package` 带夹具供下游对照，需另行裁定。
- 未跑 `cargo test --workspace`：任务书验收只列本 crate 三门，且本机有并行会话
  （harness 测试共用诊断日志路径，已知并行互踩，参 `tasks/BRANCHES.md` §五）。
- 范围外发现：真实 `en_US` / `de_DE` 的 `date_fmt` 在 `%Z` 前后各有一个空格，时区指令展开成空串后
  天然会留一个空格，已用「吞掉紧跟的一个空格」处理；如果日后接上时区数据，这段逻辑要一并回看。
- 本分支已提交三次（`feat(i18n)` XDG 一级、`feat(i18n/format)` 区域格式、`build(packaging)` portal 推荐）
  加本报告一次；**未推送**，未动 main、未改 STATE / ROADMAP / 队列表。
