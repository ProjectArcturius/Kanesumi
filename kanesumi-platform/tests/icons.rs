// icons.rs —— 图标主题查找的规范对照测试（tp-b4）。
//
// 夹具：`fixtures/home/` 一个假 home（share/icons 三层主题 zeta→beta→alpha + hicolor、
// 平铺兜底 flat-fallback、config/kdeglobals）。每个测试经 `EnvGuard` 把 HOME /
// XDG_DATA_HOME / XDG_CONFIG_HOME 指到夹具（edition 2024 里 set_var 是 unsafe，统一在此
// 收口）；所有碰环境变量的测试共用 `ENV_SERIAL` 串行，避免并发改环境互相污染。
//
// 「规范分支 → 测试名」对照表见本文件末尾与报告 `docs/third_party/reports/tp-b4.md`。

use kanesumi_platform::icons::{IconKind, IconLookup};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock};

fn env_serial() -> MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(())).lock().expect("env 串行锁")
}

fn fixtures_home() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/home")
}

/// 环境守卫：进入时把环境指到夹具并清覆盖变量，离开时全部还原。
struct EnvGuard {
    _guard: MutexGuard<'static, ()>,
    saved: Vec<(&'static str, Option<std::ffi::OsString>)>,
}

impl EnvGuard {
    fn new() -> Self {
        let guard = env_serial();
        let home = fixtures_home();
        let mut saved = Vec::new();
        let mut set = |key: &'static str, value: &std::path::Path| unsafe {
            saved.push((key, std::env::var_os(key)));
            // SAFETY: 所有碰环境的测试共用 ENV_SERIAL 串行；测试线程不并发读写其他键。
            std::env::set_var(key, value);
        };
        set("HOME", &home);
        set("XDG_DATA_HOME", &home.join("share"));
        set("XDG_CONFIG_HOME", &home.join("config"));
        // 同时隔离 XDG_DATA_DIRS：否则声明主题缺失时会回退到真实 /usr/share 的
        // Adwaita / Breeze，测试结果随宿主安装的主题漂移。
        set("XDG_DATA_DIRS", &home.join("share"));
        // SAFETY: 同上。
        unsafe { std::env::remove_var("KANESUMI_ICON_THEME") };
        saved.push(("KANESUMI_ICON_THEME", std::env::var_os("KANESUMI_ICON_THEME")));
        IconLookup::set_theme(None);
        IconLookup::clear_cache();
        Self { _guard: guard, saved }
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        for (key, value) in &self.saved {
            unsafe {
                match value {
                    Some(v) => std::env::set_var(key, v),
                    None => std::env::remove_var(key),
                }
            }
        }
        IconLookup::set_theme(None);
        IconLookup::clear_cache();
    }
}

/// `zeta` 是默认选中主题吗——不是：本组测试全部显式 `set_theme("zeta")`（来源链不涉及时）。
fn select_zeta() {
    IconLookup::set_theme(Some("zeta".into()));
}

fn ends_with(p: &std::path::Path, suffix: &str) -> bool {
    p.to_string_lossy().replace('\\', "/").ends_with(suffix)
}

// ── FindIcon：主题内 → 继承链 → hicolor → 平铺兜底 ────────────────────────────

#[test]
fn find_hits_selected_theme_exact_fixed() {
    let _e = EnvGuard::new();
    select_zeta();
    let f = IconLookup::find("exact", 16.0, 1.0).expect("zeta 16 Fixed 应命中");
    assert!(ends_with(&f.path, "zeta/16x16/apps/exact.png"));
    assert_eq!(f.kind, IconKind::Png);
    assert_eq!((f.nominal_size, f.scale), (16, 1), "命中目录的标称尺寸与倍率");
}

#[test]
fn find_walks_inherits_chain() {
    let _e = EnvGuard::new();
    select_zeta();
    // zeta 没有这个名字 → beta（Inherits=alpha → alpha）有 24 Fixed。
    let f = IconLookup::find("only-in-beta", 24.0, 1.0).expect("继承链应走到 beta");
    assert!(ends_with(&f.path, "beta/24x24/apps/only-in-beta.png"));
}

#[test]
fn find_falls_back_to_hicolor_after_parents_miss() {
    let _e = EnvGuard::new();
    select_zeta();
    // zeta → beta → alpha 全 miss（alpha 也 miss这个名字）→ FindIcon 顶层 hicolor。
    let f = IconLookup::find("fallback", 48.0, 1.0).expect("应落到 hicolor");
    assert!(ends_with(&f.path, "hicolor/48x48/apps/fallback.png"));
}

#[test]
fn find_falls_back_to_flat_base_dir_last() {
    let _e = EnvGuard::new();
    select_zeta();
    // 全主题链 miss → LookupFallbackIcon 扫 base 目录平铺文件（规范 §3 /usr/share/pixmaps 语义）。
    let f = IconLookup::find("flat-fallback", 48.0, 1.0).expect("平铺兜底应命中");
    assert!(ends_with(&f.path, "icons/flat-fallback.png"));
    assert_eq!((f.nominal_size, f.scale), (0, 1), "平铺图标无目录元数据");
}

#[test]
fn theme_missing_directly_walks_hicolor() {
    let _e = EnvGuard::new();
    // 选中主题不存在（目录里没有）→ FindIcon 的 current=None → 直接 hicolor。
    IconLookup::set_theme(Some("nonexistent".into()));
    let f = IconLookup::find("fallback", 48.0, 1.0).expect("主题缺失应退 hicolor");
    assert!(ends_with(&f.path, "hicolor/48x48/apps/fallback.png"));
}

// ── LookupIcon：精确匹配与最接近匹配 ──────────────────────────────────────────

#[test]
fn scalable_exact_match_within_min_max() {
    let _e = EnvGuard::new();
    select_zeta();
    // zeta scalable/apps：MinSize=32 MaxSize=256，48 在范围内 → 精确命中（zeta 先于 hicolor）。
    let f = IconLookup::find("vector", 48.0, 1.0).expect("Scalable 范围内应精确命中");
    assert!(ends_with(&f.path, "zeta/scalable/apps/vector.svg"));
    assert_eq!(f.kind, IconKind::Svg);
}

#[test]
fn threshold_default_is_two_and_type_defaults_to_threshold() {
    let _e = EnvGuard::new();
    select_zeta();
    // zeta 64x64/apps：Type/Threshold 未写 → Threshold 2（规范表 2 缺省）。
    // 65 ∈ [62, 66] → 精确命中；67 超出 → 走最接近匹配。
    let f = IconLookup::find("near", 65.0, 1.0).expect("Threshold 缺省 2，65 应精确命中");
    assert_eq!(f.nominal_size, 64);
    let f = IconLookup::find("near", 67.0, 1.0).expect("67 超出阈值 → 最接近匹配仍命中");
    assert_eq!(f.nominal_size, 64, "最近的是同一个 64 目录");
}

#[test]
fn closest_match_picks_smallest_distance() {
    let _e = EnvGuard::new();
    select_zeta();
    // 问 20：scalable(32..256) 距离 12、16 Fixed 距离 4、64 距离 44 → 16 Fixed 最近。
    // 精确匹配全 miss（20 不落在任何目录范围内）→ 第二遍最接近。
    let f = IconLookup::find("exact", 20.0, 1.0).expect("最接近匹配应命中 16 目录");
    assert!(ends_with(&f.path, "zeta/16x16/apps/exact.png"));
    assert_eq!(f.nominal_size, 16);
}

#[test]
fn any_icon_in_theme_stops_the_search_before_inherits() {
    let _e = EnvGuard::new();
    select_zeta();
    // 规范 §5：「主题里有任意尺寸命中就停」——即使继承链里有更贴近的。
    // 问 25（只有名字 deep 在 alpha/hicolor 有 48 Fixed）→ zeta/beta 全 miss 后
    // alpha 的 48 命中；若 beta 有任意尺寸的 deep 会先于 alpha，这里验证链序。
    let f = IconLookup::find("deep", 25.0, 1.0).expect("deep 在 alpha/hicolor");
    assert!(ends_with(&f.path, "alpha/48x48/apps/deep.png"), "继承链按序命中 alpha");
}

// ── Scale 目录与 ScaledDirectories ────────────────────────────────────────────

#[test]
fn scale_directory_matches_only_its_scale() {
    let _e = EnvGuard::new();
    select_zeta();
    // 32x32@2 在 ScaledDirectories 里、Scale=2：scale=2 时精确命中。
    let f = IconLookup::find("exact", 32.0, 2.0).expect("Scale=2 目录应在 scale=2 查询命中");
    assert!(ends_with(&f.path, "zeta/32x32@2/apps/exact.png"));
    assert_eq!((f.nominal_size, f.scale), (32, 2));
    // scale=1 问 32：@2 目录 Scale≠1 不精确匹配；zeta 最接近 pass 里它距离 |32×2−32×1|=32，
    // 而 16 Fixed 距离 16、64 距离 32 → 16 Fixed 最近（规范：最接近 pass 不过滤 scale）。
    let f = IconLookup::find("exact", 32.0, 1.0).expect("scale=1 仍有最近匹配");
    assert_eq!(f.nominal_size, 16);
}

// ── 名字回退链与 symbolic ─────────────────────────────────────────────────────

#[test]
fn name_fallback_chain_splits_dashes() {
    let _e = EnvGuard::new();
    select_zeta();
    // zeta/beta/alpha 全没有 foo-bar* → 链剥到 foo → hicolor 的 foo.png。
    let f = IconLookup::find("foo-bar", 48.0, 1.0).expect("名字链应剥到 foo");
    assert!(ends_with(&f.path, "hicolor/48x48/apps/foo.png"));
}

#[test]
fn prefer_symbolic_tries_suffix_first() {
    let _e = EnvGuard::new();
    select_zeta();
    let plain = IconLookup::find("deep", 48.0, 1.0).expect("普通查找命中 alpha deep");
    assert!(ends_with(&plain.path, "alpha/48x48/apps/deep.png"));
    let symbolic = IconLookup::find_ex("deep", 48.0, 1.0, true).expect("symbolic 优先命中");
    assert!(ends_with(&symbolic.path, "alpha/48x48/apps/deep-symbolic.png"));
}

// ── 主题名来源链（架构 §3）与缓存 ─────────────────────────────────────────────

#[test]
fn env_override_selects_theme() {
    let _e = EnvGuard::new();
    // 不 set_theme，仅 KANESUMI_ICON_THEME=beta：来源链第一级生效。
    unsafe { std::env::set_var("KANESUMI_ICON_THEME", "beta") };
    let f = IconLookup::find("only-in-beta", 24.0, 1.0).expect("覆盖变量应选中 beta");
    assert!(ends_with(&f.path, "beta/24x24/apps/only-in-beta.png"));
}

#[test]
fn theme_resolves_from_kdeglobals_when_no_override() {
    let _e = EnvGuard::new();
    assert_eq!(IconLookup::theme(), "beta", "kdeglobals [Icons] Theme 回退（夹具指到真实主题目录）");
    let f = IconLookup::find("only-in-beta", 24.0, 1.0).expect("按 kdeglobals 主题查");
    assert!(ends_with(&f.path, "beta/24x24/apps/only-in-beta.png"));
}

#[test]
fn theme_resolves_to_hicolor_without_any_source() {
    let _e = EnvGuard::new();
    unsafe { std::env::remove_var("XDG_CONFIG_HOME") };
    assert_eq!(IconLookup::theme(), "hicolor", "无覆盖、无推送、无 kdeglobals → hicolor");
}

#[test]
fn set_theme_push_invalidates_cache() {
    let _e = EnvGuard::new();
    IconLookup::set_theme(Some("zeta".into()));
    let a = IconLookup::find("vector", 48.0, 1.0).expect("zeta scalable");
    assert!(ends_with(&a.path, "zeta/scalable/apps/vector.svg"));
    // 推送换主题：缓存必须失效，否则仍返回 zeta 的结果。
    IconLookup::set_theme(Some("hicolor".into()));
    let b = IconLookup::find("vector", 48.0, 1.0).expect("换主题后应查 hicolor");
    assert!(ends_with(&b.path, "hicolor/scalable/apps/vector.svg"));
    assert_ne!(a.path, b.path);
}

#[test]
fn repeated_find_is_stable_across_cache_clear() {
    let _e = EnvGuard::new();
    select_zeta();
    let a = IconLookup::find("exact", 16.0, 1.0).expect("首次");
    let b = IconLookup::find("exact", 16.0, 1.0).expect("二次（走缓存）");
    assert_eq!(a, b);
    IconLookup::clear_cache();
    let c = IconLookup::find("exact", 16.0, 1.0).expect("清缓存后");
    assert_eq!(a, c);
}

// ── 继承环防护 ────────────────────────────────────────────────────────────────

#[test]
fn inheritance_cycle_terminates() {
    let _e = EnvGuard::new();
    // 环：在夹具 home 里临时造两个互指主题（写盘后清缓存）。
    let icons = fixtures_home().join("share/icons");
    std::fs::create_dir_all(icons.join("loop-a")).unwrap();
    std::fs::create_dir_all(icons.join("loop-b")).unwrap();
    std::fs::write(
        icons.join("loop-a/index.theme"),
        "[Icon Theme]\nName=A\nInherits=loop-b\nDirectories=48x48/apps\n\n[48x48/apps]\nSize=48\n",
    )
    .unwrap();
    std::fs::write(
        icons.join("loop-b/index.theme"),
        "[Icon Theme]\nName=B\nInherits=loop-a\nDirectories=48x48/apps\n\n[48x48/apps]\nSize=48\n",
    )
    .unwrap();
    IconLookup::clear_cache();
    IconLookup::set_theme(Some("loop-a".into()));
    // 无命中文件但环必须终止（不挂起）→ None。
    assert_eq!(IconLookup::find("nothing-here", 48.0, 1.0), None);
}

/// 托盘图标解码（tp-d12）：主题名 → `kanesumi-canvas::decode` 统一解码链 → 直通 RGBA。
/// PNG 与 SVG 两条路都走一遍，尺寸按目标物理像素（单测取 1×）。
#[test]
fn tray_icon_decode_uses_canvas_pipeline() {
    let _e = EnvGuard::new();
    select_zeta();

    let png = kanesumi_platform::tray::decode_icon_name("exact", 16).expect("PNG 图标应解码");
    // 夹具 PNG 是 1×1；`rasterize_image` 只对超过 2× 目标的图降采样，不放大。
    assert_eq!((png.width, png.height), (1, 1));
    assert_eq!(png.rgba.len(), 4);

    let svg = kanesumi_platform::tray::decode_icon_name("vector", 32).expect("SVG 图标应解码");
    assert_eq!((svg.width, svg.height), (32, 32));
    assert_eq!(svg.rgba.len(), 32 * 32 * 4);

    assert!(
        kanesumi_platform::tray::decode_icon_name("no-such-icon", 16).is_none(),
        "查不到的名字回 None，不 panic"
    );
}
