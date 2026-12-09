// kanesumi-i18n —— Kanesumi 文案层。参 Ether docs/I18N_PLAN.md §Ⅱ-1。
//
// 界面文案不写死在代码里：每个域（`common` / 各应用）每种语言一份 Fluent 资源，键为稳定 ID。
// 四种 1.0 语言全部编译进二进制（`domain!`），缺资源不会出现键名或另一种语言；
// 运行时语言包按「环境变量 → 运行时资源根 → Ether 兼容根」逐目录覆盖同名文件（修订译文不必重编），
// 一个目录都读不到时退到内置资源。界面语言进程启动时判定一次。

mod locale;
pub mod format;

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock, RwLock};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::FluentResource;

pub use fluent_bundle::{FluentArgs, FluentValue};
pub use locale::UiLocale;

/// 运行时资源根（只装数据的 `kanesumi-runtime` 包）。用户 2026-12-02 裁定。
pub const RUNTIME_ROOT: &str = "/usr/share/kanesumi";

/// 运行时语言包目录，位于 [`RUNTIME_ROOT`] 之下。
pub const RUNTIME_DIR: &str = "/usr/share/kanesumi/i18n";

/// Ether 兼容语言包目录（旧 deb 安装处，保留一个版本周期）。
pub const SYSTEM_DIR: &str = "/usr/share/ether/i18n";

/// `$XDG_DATA_DIRS` 未设时的规范缺省值（XDG Base Directory Specification）。
const XDG_DATA_DIRS_DEFAULT: [&str; 2] = ["/usr/local/share", "/usr/share"];

/// 一个文案域：名字 + 内置的四种语言资源（下标同 [`UiLocale::ALL`]）。
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct Domain {
    pub name: &'static str,
    pub sources: [&'static str; 4],
}

impl Domain {
    /// 域描述构造（`#[non_exhaustive]` 后外部不能再写字面量；`domain!` 也改走这里）。
    pub const fn new(name: &'static str, sources: [&'static str; 4]) -> Self {
        Self { name, sources }
    }

    /// 某语言的内置资源。
    pub fn source(&self, locale: UiLocale) -> &'static str {
        self.sources[locale.index()]
    }
}

/// 声明一个域：`domain!("topbar", "i18n")` 编译期读入
/// `<CARGO_MANIFEST_DIR>/i18n/{en-US,ja-JP,zh-CN,zh-TW}/topbar.ftl`。四个文件缺一个即编译失败。
#[macro_export]
macro_rules! domain {
    ($name:literal, $dir:literal) => {
        $crate::Domain::new($name, [
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", $dir, "/en-US/", $name, ".ftl")),
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", $dir, "/ja-JP/", $name, ".ftl")),
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", $dir, "/zh-CN/", $name, ".ftl")),
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", $dir, "/zh-TW/", $name, ".ftl")),
        ])
    };
}

/// Kanesumi 控件缺省文案（开 / 关 …）。全局目录自动注册。
pub const COMMON: Domain = domain!("common", "i18n");

/// 运行时资源目录，优先级从高到低（参 `docs/third_party/ARCHITECTURE.md` §3）：
/// `KANESUMI_I18N_DIR`（别名 `ETHER_I18N_DIR`，可多个目录）→ `$XDG_DATA_DIRS` 下每个数据根的
/// `kanesumi/i18n` → [`RUNTIME_DIR`] → [`SYSTEM_DIR`] → 内置资源（不在列表里，由 [`Catalog`] 兜底）。
/// 目录不必存在：`Catalog` 只覆盖读得到的文件，读不到自然落下一级。
///
/// XDG 一路是发行版把语言包装进 `/usr/local/share` 等前缀时的标准位置（任务书 tp-d2b）；
/// `$XDG_DATA_DIRS` 未设时按规范取 `/usr/local/share:/usr/share`，相对路径与空项忽略。
pub fn default_dirs() -> Vec<PathBuf> {
    dirs_from(
        std::env::var_os("KANESUMI_I18N_DIR").or_else(|| std::env::var_os("ETHER_I18N_DIR")),
        std::env::var_os("XDG_DATA_DIRS"),
    )
}

/// [`default_dirs`] 的纯函数内核：环境变量取进程环境会污染并行测试，
/// 故把「环境变量值」当参数传入，测试直接给出候选项。
fn dirs_from(
    env: Option<std::ffi::OsString>,
    xdg_data_dirs: Option<std::ffi::OsString>,
) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = env
        .map(|v| std::env::split_paths(&v).filter(|p| !p.as_os_str().is_empty()).collect())
        .unwrap_or_default();
    let data_dirs: Vec<PathBuf> = xdg_data_dirs
        .map(|v| std::env::split_paths(&v).collect())
        .unwrap_or_else(|| XDG_DATA_DIRS_DEFAULT.iter().map(PathBuf::from).collect());
    for base in data_dirs {
        // XDG 规范：相对路径无效，空项忽略。
        if base.as_os_str().is_empty() || !base.is_absolute() {
            continue;
        }
        dirs.push(base.join("kanesumi").join("i18n"));
    }
    dirs.push(PathBuf::from(RUNTIME_DIR));
    dirs.push(PathBuf::from(SYSTEM_DIR));
    // XDG 缺省含 `/usr/share`，会与 RUNTIME_DIR 撞成同一个目录；同目录重复读一遍没有意义。
    let mut seen = HashSet::new();
    dirs.retain(|d| seen.insert(d.clone()));
    dirs
}

/// 取 `major.minor`；版本校验只比到次版本（资源包是数据，补丁号漂移不改变资源格式）。
fn major_minor(version: &str) -> Option<(u64, u64)> {
    let mut parts = version.trim().split('.');
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

/// 运行时资源包 `VERSION` 与当前 crate 主次版本不一致时的诊断文本。
/// 只报不拦：资源照常加载，避免版本小漂移把应用变成「无文案」（参任务书 tp-d2 第 3 条）。
fn version_diag_at(root: &std::path::Path) -> Option<String> {
    let installed = std::fs::read_to_string(root.join("VERSION")).ok()?;
    let installed = installed.trim();
    let ours = env!("CARGO_PKG_VERSION");
    if major_minor(installed) == major_minor(ours) {
        return None;
    }
    Some(format!(
        "kanesumi-runtime VERSION {installed} 与 kanesumi-i18n {ours} 主次版本不一致；资源照常加载"
    ))
}

fn parse(src: String, origin: &str) -> FluentResource {
    match FluentResource::try_new(src) {
        Ok(r) => r,
        Err((r, errs)) => {
            // 语法错只丢坏掉的条目，其余照用；坏条目走回落链。
            log::warn!("kanesumi-i18n 资源 {origin} 有 {} 处语法错，已跳过坏条目", errs.len());
            r
        }
    }
}

/// 源语言资源里定义的全部消息 ID。
pub fn message_ids(source: &str) -> Vec<String> {
    let res = parse(source.to_string(), "<source>");
    res.entries()
        .filter_map(|e| match e {
            fluent_syntax::ast::Entry::Message(m) => Some(m.id.name.to_string()),
            _ => None,
        })
        .collect()
}

/// 完整性检查：内置资源里各语言相对源语言缺哪些键。各应用据此写「译文无缺」测试。
pub fn missing_translations(domain: Domain) -> Vec<(UiLocale, String)> {
    let ids = message_ids(domain.source(UiLocale::SOURCE));
    let mut out = Vec::new();
    for l in UiLocale::ALL {
        if l == UiLocale::SOURCE {
            continue;
        }
        let have: HashSet<String> = message_ids(domain.source(l)).into_iter().collect();
        out.extend(ids.iter().filter(|id| !have.contains(*id)).map(|id| (l, id.clone())));
    }
    out
}

/// 一种界面语言下的文案目录：回落链上每种语言一个 bundle，按链序查找。
#[non_exhaustive]
pub struct Catalog {
    locale: UiLocale,
    dirs: Vec<PathBuf>,
    chain: Vec<(UiLocale, FluentBundle<FluentResource>)>,
    domains: Vec<&'static str>,
    missing: Mutex<HashSet<String>>,
}

impl Catalog {
    /// `dirs` 越靠前优先级越高。不含任何域；用 [`Catalog::add_domain`] 加。
    pub fn new(locale: UiLocale, dirs: Vec<PathBuf>) -> Self {
        let chain = locale
            .fallback_chain()
            .iter()
            .map(|&l| {
                let id: unic_langid::LanguageIdentifier = l.tag().parse().expect("内置语言标签合法");
                let mut b = FluentBundle::new_concurrent(vec![id]);
                // 四种语言都是左到右；隔离符 U+2068/U+2069 只会成方框或零宽噪声。
                b.set_use_isolating(false);
                (l, b)
            })
            .collect();
        Self { locale, dirs, chain, domains: Vec::new(), missing: Mutex::new(HashSet::new()) }
    }

    pub fn locale(&self) -> UiLocale {
        self.locale
    }

    /// 加一个域。同名域重复加忽略。先放内置资源，再让目录里的同名文件逐条覆盖。
    pub fn add_domain(&mut self, domain: Domain) {
        if self.domains.contains(&domain.name) {
            return;
        }
        self.domains.push(domain.name);
        for (l, bundle) in &mut self.chain {
            let res = parse(domain.source(*l).to_string(), domain.name);
            if let Err(errs) = bundle.add_resource(res) {
                log::warn!("kanesumi-i18n 域 {} 内置资源键冲突 {} 处", domain.name, errs.len());
            }
            // 低优先级先放、高优先级后覆盖。
            for dir in self.dirs.iter().rev() {
                let path = dir.join(l.tag()).join(format!("{}.ftl", domain.name));
                if let Ok(src) = std::fs::read_to_string(&path) {
                    bundle.add_resource_overriding(parse(src, &path.display().to_string()));
                }
            }
        }
    }

    pub fn tr(&self, id: &str) -> String {
        self.format(id, None)
    }

    pub fn tr_args(&self, id: &str, args: &FluentArgs) -> String {
        self.format(id, Some(args))
    }

    fn format(&self, id: &str, args: Option<&FluentArgs>) -> String {
        for (_, bundle) in &self.chain {
            if let Some(pattern) = bundle.get_message(id).and_then(|m| m.value()) {
                let mut errs = Vec::new();
                let s = bundle.format_pattern(pattern, args, &mut errs);
                if !errs.is_empty() {
                    log::warn!("kanesumi-i18n 键 {id} 格式化出错：{errs:?}");
                }
                return s.into_owned();
            }
        }
        // 全链缺键：显示键名（可见、可搜），同一键只告警一次。
        if let Ok(mut m) = self.missing.lock()
            && m.insert(id.to_string())
        {
            log::warn!("kanesumi-i18n 缺键 {id}（{}）", self.locale.tag());
        }
        id.to_string()
    }
}

static GLOBAL: OnceLock<RwLock<Catalog>> = OnceLock::new();

fn global() -> &'static RwLock<Catalog> {
    GLOBAL.get_or_init(|| {
        // 版本不匹配只留一行诊断，资源照常加载（任务书 tp-d2 第 3 条）。
        if let Some(diag) = version_diag_at(std::path::Path::new(RUNTIME_ROOT)) {
            log::warn!("{diag}");
        }
        let mut c = Catalog::new(UiLocale::detect(), default_dirs());
        c.add_domain(COMMON);
        RwLock::new(c)
    })
}

/// 进程级注册一个域（应用启动时调用；重复调用无害）。
pub fn register(domain: Domain) {
    if let Ok(mut c) = global().write() {
        c.add_domain(domain);
    }
}

/// 进程界面语言。
pub fn ui_locale() -> UiLocale {
    global().read().map(|c| c.locale()).unwrap_or(UiLocale::SOURCE)
}

/// 取文案。
pub fn tr(id: &str) -> String {
    global().read().map(|c| c.tr(id)).unwrap_or_else(|_| id.to_string())
}

/// 取带参文案（`{ $count }` 等）。
pub fn tr_args(id: &str, args: &FluentArgs) -> String {
    global().read().map(|c| c.tr_args(id, args)).unwrap_or_else(|_| id.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    // 下标同 UiLocale::ALL：en-US / ja-JP / zh-CN / zh-TW。
    const DEMO: Domain = Domain {
        name: "demo",
        sources: [
            "demo-hello = Hello
demo-items = { $count ->
    [one] { $count } item
   *[other] { $count } items
}
",
            "demo-hello = こんにちは
",
            "demo-hello = 你好
demo-items = { $count } 项
demo-only-source = 只有源语言
",
            "",
        ],
    };

    /// 每次调用独立目录：并行测试同写一处会读到截断文件。
    fn override_dir(tag: &str, body: &str) -> PathBuf {
        static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("kanesumi-i18n-test-{}-{n}", std::process::id()));
        std::fs::create_dir_all(d.join(tag)).unwrap();
        std::fs::write(d.join(tag).join("demo.ftl"), body).unwrap();
        d
    }

    #[test]
    fn 内置资源_无目录也完整() {
        let mut c = Catalog::new(UiLocale::ZhCn, vec![]);
        c.add_domain(DEMO);
        assert_eq!(c.tr("demo-hello"), "你好");
        let mut c = Catalog::new(UiLocale::EnUs, vec![]);
        c.add_domain(DEMO);
        assert_eq!(c.tr("demo-hello"), "Hello");
    }

    #[test]
    fn 回落链_缺译依次落到英文与源语言() {
        let mut ja = Catalog::new(UiLocale::JaJp, vec![]);
        ja.add_domain(DEMO);
        assert_eq!(ja.tr("demo-hello"), "こんにちは");
        // 日文缺 → 英文。
        let mut a = FluentArgs::new();
        a.set("count", 2);
        assert_eq!(ja.tr_args("demo-items", &a), "2 items");
        // 英文也缺 → 源语言。
        assert_eq!(ja.tr("demo-only-source"), "只有源语言");
        // 繁中整份缺 → 英文，不经简中。
        let mut tw = Catalog::new(UiLocale::ZhTw, vec![]);
        tw.add_domain(DEMO);
        assert_eq!(tw.tr("demo-hello"), "Hello");
    }

    #[test]
    fn 英文复数且无隔离符() {
        let mut c = Catalog::new(UiLocale::EnUs, vec![]);
        c.add_domain(DEMO);
        let mut a = FluentArgs::new();
        a.set("count", 1);
        assert_eq!(c.tr_args("demo-items", &a), "1 item");
    }

    #[test]
    fn 目录文件逐条覆盖内置_靠前目录优先() {
        let hi = override_dir("ja-JP", "demo-hello = やあ
");
        let lo = override_dir("ja-JP", "demo-hello = どうも
");
        let mut c = Catalog::new(UiLocale::JaJp, vec![hi, lo]);
        c.add_domain(DEMO);
        assert_eq!(c.tr("demo-hello"), "やあ");
        // 未覆盖的键仍走内置 / 回落。
        assert_eq!(c.tr("demo-only-source"), "只有源语言");
    }

    #[test]
    fn 全链缺键显示键名() {
        let c = Catalog::new(UiLocale::ZhTw, vec![]);
        assert_eq!(c.tr("nope-key"), "nope-key");
    }

    #[test]
    fn 完整性检查列出缺译() {
        let missing = missing_translations(DEMO);
        assert!(missing.contains(&(UiLocale::JaJp, "demo-items".to_string())));
        assert!(missing.contains(&(UiLocale::ZhTw, "demo-hello".to_string())));
        assert!(!missing.iter().any(|(l, id)| *l == UiLocale::EnUs && id == "demo-hello"));
    }

    #[test]
    fn common_四种语言无缺() {
        assert_eq!(missing_translations(COMMON), vec![]);
        for (l, on) in [
            (UiLocale::ZhCn, "开"),
            (UiLocale::ZhTw, "開啟"),
            (UiLocale::JaJp, "オン"),
            (UiLocale::EnUs, "On"),
        ] {
            let mut c = Catalog::new(l, vec![]);
            c.add_domain(COMMON);
            assert_eq!(c.tr("common-on"), on, "{}", l.tag());
        }
    }

    #[test]
    fn 查找顺序_环境变量优先于运行时根与ether根() {
        let env = override_dir("zh-CN", "demo-hello = 环境\n");
        let runtime = override_dir("zh-CN", "demo-hello = 运行时\n");
        let ether = override_dir("zh-CN", "demo-hello = Ether\n");
        let xdg = override_dir("zh-CN", "demo-hello = XDG\n");

        // 环境变量必须排在最前，且多目录按给出顺序。
        let with_env = dirs_from(
            Some(std::env::join_paths([&env, &ether]).unwrap()),
            Some(std::env::join_paths([&xdg]).unwrap()),
        );
        assert_eq!(&with_env[0], &env);
        assert_eq!(&with_env[1], &ether);
        // XDG 数据根排在其后，目录名固定追加 `kanesumi/i18n`。
        assert_eq!(&with_env[2], &xdg.join("kanesumi").join("i18n"));
        assert_eq!(&with_env[3], &PathBuf::from(RUNTIME_DIR));
        assert_eq!(&with_env[4], &PathBuf::from(SYSTEM_DIR));

        // 不设任何变量：XDG 取规范缺省两目录（`/usr/share` 与运行时根重合只留一份）。
        assert_eq!(
            dirs_from(None, None),
            vec![
                PathBuf::from("/usr/local/share/kanesumi/i18n"),
                PathBuf::from(RUNTIME_DIR),
                PathBuf::from(SYSTEM_DIR),
            ]
        );

        // 相对路径与空项按 XDG 规范忽略。
        assert_eq!(
            dirs_from(None, Some(std::ffi::OsString::from("rel/share::"))),
            vec![PathBuf::from(RUNTIME_DIR), PathBuf::from(SYSTEM_DIR)]
        );

        // 逐级摘掉高优先目录，验证链上每一级的胜者。
        let chain = vec![env, xdg.clone(), runtime.clone(), ether.clone()];
        let mut c = Catalog::new(UiLocale::ZhCn, chain);
        c.add_domain(DEMO);
        assert_eq!(c.tr("demo-hello"), "环境");
        let mut c = Catalog::new(UiLocale::ZhCn, vec![xdg, runtime.clone(), ether.clone()]);
        c.add_domain(DEMO);
        assert_eq!(c.tr("demo-hello"), "XDG");
        let mut c = Catalog::new(UiLocale::ZhCn, vec![runtime, ether.clone()]);
        c.add_domain(DEMO);
        assert_eq!(c.tr("demo-hello"), "运行时");
        let mut c = Catalog::new(UiLocale::ZhCn, vec![ether]);
        c.add_domain(DEMO);
        assert_eq!(c.tr("demo-hello"), "Ether");
        // 一个目录都没有 → 内置四语言兜底。
        let mut c = Catalog::new(UiLocale::ZhCn, vec![]);
        c.add_domain(DEMO);
        assert_eq!(c.tr("demo-hello"), "你好");
    }

    /// 造一个只放 `VERSION` 的临时资源根（`None` = 不放文件）。
    fn version_root(body: Option<&str>) -> PathBuf {
        static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("kanesumi-i18n-ver-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        if let Some(body) = body {
            std::fs::write(d.join("VERSION"), body).unwrap();
        }
        d
    }

    /// 当前 crate 的主次版本（用例基准，不写死版本号 —— 0.2.0 发布时这套用例钉着
    /// `0.1.x`，版本一升就红，成了每次发版的假警报）。
    fn ours() -> (u64, u64) {
        super::major_minor(env!("CARGO_PKG_VERSION")).expect("crate 版本号可解析")
    }

    #[test]
    fn 版本校验_主次版本一致不报() {
        // 同主次版本、补丁号漂移不改变资源格式 → 不告警。
        let (major, minor) = ours();
        assert_eq!(version_diag_at(&version_root(Some(&format!("{major}.{minor}.99\n")))), None);
    }

    #[test]
    fn 版本校验_主次版本不一致只报诊断() {
        let (major, minor) = ours();
        let other = format!("{major}.{}.0", minor + 1);
        let msg = version_diag_at(&version_root(Some(&other)))
            .expect("主次版本不一致必须给诊断");
        assert!(msg.contains(&other));
        assert!(msg.contains(env!("CARGO_PKG_VERSION")));
        assert!(msg.contains("照常加载"));
    }

    #[test]
    fn 版本校验_无版本文件不报() {
        assert_eq!(version_diag_at(&version_root(None)), None);
    }
}
