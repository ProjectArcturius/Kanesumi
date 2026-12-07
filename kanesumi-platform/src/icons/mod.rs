// icons/mod.rs —— freedesktop 图标主题查找（tp-b4，架构 §3）。规范：Icon Theme Specification
// 0.13（2013-07-02，见 lookup.rs / theme.rs 的逐条对应）。
//
// 主题名来源（架构 §3 来源优先级，本模块实现其中可纯查的部分）：
// 1. 覆盖变量 `KANESUMI_ICON_THEME`；
// 2. 外壳 / portal 推送（`IconLookup::set_theme`——Ether 检测与 portal Settings 的订阅值
//    由 harness 侧接线后调这里；b4 阶段 portal 尚未接，见 tp-b4 报告）；
// 3. KDE 文件回退 `$XDG_CONFIG_HOME/kdeglobals` `[Icons] Theme`（portal 不暴露时的替代，
//    任务书要求核对并落文件读）；
// 4. `hicolor`。
//
// 缓存：index.theme 解析与查询结果缓存；base 目录 mtime 变化即失效（规范 §8 的最低要求，
// 不做 inotify）。查询缓存为有界 LRU（容量见 ICON_QUERY_CACHE_CAPACITY，登记临时值）。

mod ini;
mod lookup;
mod theme;

use lookup::find_icon;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use theme::Theme;

/// 查询 LRU 容量。临时值：单应用一帧内图标查询几十个量级，256 够热集；真机内存画像后再定。
/// 登记进 `CANON_VS_TEMPORARY.md`（T30）。`pub(crate)`：临时值不构成公共契约（F15）。
pub(crate) const ICON_QUERY_CACHE_CAPACITY: usize = 256;

/// 查到的一个图标文件。光栅化走 `kanesumi-canvas::icon::rasterize_image`，本模块只给路径。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct IconFile {
    pub path: PathBuf,
    pub kind: IconKind,
    /// 命中目录的标称尺寸（Fixed/Scalable/Threshold 的 `Size`）；平铺兜底图标为 0。
    pub nominal_size: i32,
    /// 命中目录的目标倍率（`Scale`，规范缺省 1）；平铺兜底图标为 1。
    pub scale: i32,
}

/// 支持的图标格式（XPM 规范可选且光栅化端不支持，不产生结果）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum IconKind {
    Png,
    Svg,
}

/// 共享缓存：主题解析 + 目录索引 + 查询 LRU + mtime 代际。
struct Cache {
    /// 解析后的当前主题名（`theme()` 的缓存）。
    ///
    /// 为什么缓存：`declared_theme()` 每次都要读 `$XDG_CONFIG_HOME/kdeglobals`，
    /// 而 `find_cached` 每个候选名都调一次 `theme()`。pf-4 实测一个图标 12 次名字查找
    /// = 12 次文件读 ≈ 0.1 ms/图标，一页 12 个图标就是 1.2 ms 纯 I/O。
    resolved: Option<String>,
    themes: HashMap<String, Option<std::sync::Arc<Theme>>>,
    /// 主题名 → 目录索引（pf-4：把「逐候选名扫盘」换成一次 readdir）。
    indexes: HashMap<String, Option<std::sync::Arc<lookup::DirIndex>>>,
    queries: Lru,
    generation: std::time::SystemTime,
}

/// 有界 LRU（命中移到尾部，淘汰头部）。容量小（256），O(n) 移位可忽略。
struct Lru {
    map: HashMap<QueryKey, Option<IconFile>>,
    order: VecDeque<QueryKey>,
}

type QueryKey = (String, String, i32, i32, bool);

impl Lru {
    fn new() -> Self {
        Self { map: HashMap::new(), order: VecDeque::new() }
    }
    fn get(&mut self, k: &QueryKey) -> Option<Option<IconFile>> {
        if let Some(v) = self.map.get(k).cloned() {
            self.touch(k);
            Some(v)
        } else {
            None
        }
    }
    fn put(&mut self, k: QueryKey, v: Option<IconFile>) {
        if !self.map.contains_key(&k) {
            self.order.push_back(k.clone());
        }
        self.map.insert(k, v);
        while self.order.len() > ICON_QUERY_CACHE_CAPACITY {
            let evict = self.order.pop_front().expect("长度 > 容量时必有队首");
            self.map.remove(&evict);
        }
    }
    fn touch(&mut self, k: &QueryKey) {
        if let Some(pos) = self.order.iter().position(|x| x == k) {
            self.order.remove(pos);
            self.order.push_back(k.clone());
        }
    }
    fn clear(&mut self) {
        self.map.clear();
        self.order.clear();
    }
}

fn cache() -> &'static Mutex<Cache> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    CACHE.get_or_init(|| {
        Mutex::new(Cache {
            resolved: None,
            themes: HashMap::new(),
            indexes: HashMap::new(),
            queries: Lru::new(),
            generation: std::time::UNIX_EPOCH,
        })
    })
}

/// 按序找到的第一份 index.theme → 解析（按主题缓存）。主题可跨 base 目录，但解析以第一份为准。
fn load_theme(name: &str, base_dirs: &[PathBuf]) -> Option<std::sync::Arc<Theme>> {
    let mut c = cache().lock().expect("icons cache");
    if let Some(hit) = c.themes.get(name) {
        return hit.clone();
    }
    let parsed = base_dirs
        .iter()
        .find_map(|base| Theme::parse(&base.join(name), name));
    let arc = parsed.map(std::sync::Arc::new);
    c.themes.insert(name.to_string(), arc.clone());
    arc
}

/// 按主题名取目录索引（首次访问时建表，之后复用）。建表在锁外完成：
/// 一次 readdir 可能几毫秒，持锁会让并发的图标查找排队。
fn load_index(name: &str, base_dirs: &[PathBuf]) -> Option<std::sync::Arc<lookup::DirIndex>> {
    {
        let c = cache().lock().expect("icons cache");
        if let Some(hit) = c.indexes.get(name) {
            return hit.clone();
        }
    }
    let theme = load_theme(name, base_dirs)?;
    let built = std::sync::Arc::new(lookup::DirIndex::build(&theme, base_dirs));
    let mut c = cache().lock().expect("icons cache");
    // 竞态下保留先插入的那份：两份内容等价，换掉只会让已发出的 Arc 白建。
    let slot = c.indexes.entry(name.to_string()).or_insert_with(|| Some(built.clone()));
    slot.clone()
}

/// 主题名来源链的当前值（见模块注释）。`set_theme` 推送即失效重解析。
static PUSHED: OnceLock<Mutex<Option<String>>> = OnceLock::new();

fn pushed() -> Option<String> {
    let lock = PUSHED.get_or_init(|| Mutex::new(None));
    lock.lock().expect("pushed theme").clone()
}

/// 图标查找门面（任务书契约 `IconLookup::find`）。无实例状态：缓存全局共享，
/// 主题名来源链见模块注释。光栅化仍走 `kanesumi-canvas::icon::rasterize_image`。
pub struct IconLookup;

impl IconLookup {
    /// 查一个主题图标。`name` 支持 `a-b-c` 回退链；None = 全链 miss。
    pub fn find(name: &str, size_pt: f32, scale: f32) -> Option<IconFile> {
        find(name, size_pt, scale)
    }

    /// [`Self::find`] 的完整形态：`prefer_symbolic` 先试 `-symbolic` 后缀链。
    pub fn find_ex(name: &str, size_pt: f32, scale: f32, prefer_symbolic: bool) -> Option<IconFile> {
        find_ex(name, size_pt, scale, prefer_symbolic)
    }

    /// 当前主题名（来源链解析结果）。
    pub fn theme() -> String {
        theme()
    }

    /// 外壳 / 设置事件推送主题名（Ether 检测、portal 订阅值）；`None` 清除推送。
    pub fn set_theme(name: Option<String>) {
        set_theme(name)
    }

    /// 主题切换 / 测试：清全部缓存。
    pub fn clear_cache() {
        clear_cache()
    }
}

/// 外壳 / 设置事件推送的主题名（Ether 检测、portal 订阅值）。传 `None` 清除推送。
pub(crate) fn set_theme(name: Option<String>) {
    *PUSHED.get_or_init(|| Mutex::new(None)).lock().expect("pushed theme") = name;
    clear_cache();
}

/// 主题切换 / 测试：清全部缓存。
pub(crate) fn clear_cache() {
    let mut c = cache().lock().expect("icons cache");
    c.resolved = None;
    c.themes.clear();
    c.indexes.clear();
    c.queries.clear();
    c.generation = std::time::UNIX_EPOCH;
}

/// 当前主题名（架构 §3 来源链；结果缓存在推送值与覆盖变量变化之外不重解析）。
///
/// 来源链给的是**声明**主题名，可能指向一个未安装的目录（例如 kdeglobals 遗留旧名）。
/// 直接返回它会让 lookup 在主题缺失时落到 hicolor，连 Breeze / Adwaita 里现成的
/// `*-symbolic` 也查不到，界面退化成方框。这里先验证 `index.theme` 存在，再依次
/// 退回本机实际安装的主题。参 docs/GLYPH_ASSETS.md §层界。
pub(crate) fn theme() -> String {
    // 缓存命中就读一个字符串；未命中在锁外解析（解析里 `load_theme` 会自己取锁，
    // 持锁递归会死锁）。
    if let Some(hit) = cache().lock().expect("icons cache").resolved.clone() {
        return hit;
    }
    let declared = declared_theme();
    let base_dirs = lookup::base_dirs();
    let resolved = resolved_theme(declared.as_deref(), &fallback_themes(), &base_dirs);
    cache().lock().expect("icons cache").resolved = Some(resolved.clone());
    resolved
}

/// 声明主题不可用时的本机兜底顺序：KDE 先 Breeze，其余先 Adwaita，hicolor 最后。
fn fallback_themes() -> [&'static str; 3] {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| std::env::var("DESKTOP_SESSION"))
        .unwrap_or_default()
        .to_ascii_lowercase();
    let kde = desktop.contains("kde") || desktop.contains("plasma");
    if kde {
        ["breeze", "Adwaita", "hicolor"]
    } else {
        ["Adwaita", "breeze", "hicolor"]
    }
}

/// 声明主题名（未验证是否安装）。来源优先级见模块注释。
fn declared_theme() -> Option<String> {
    if let Ok(v) = std::env::var("KANESUMI_ICON_THEME")
        && !v.is_empty()
    {
        return Some(v);
    }
    if let Some(p) = pushed() {
        return Some(p);
    }
    // KDE 文件回退：$XDG_CONFIG_HOME/kdeglobals，缺省 ~/.config/kdeglobals。
    let config_dir = match std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        Some(d) => PathBuf::from(d),
        None => match std::env::var_os("HOME") {
            Some(h) => PathBuf::from(h).join(".config"),
            None => return None,
        },
    };
    theme::kde_theme_from_kdeglobals(&config_dir)
}

/// 验证声明主题；未安装时按本机常见主题退回，最后才是 hicolor。
///
/// `hicolor` 只保证规格兜底，不保证含符号图标；把它放最后，避免声明主题缺失时
/// 整个界面失去图标。
fn resolved_theme(declared: Option<&str>, fallbacks: &[&str], base_dirs: &[PathBuf]) -> String {
    for name in declared.into_iter().chain(fallbacks.iter().copied()) {
        if load_theme(name, base_dirs).is_some() {
            return name.to_string();
        }
    }
    "hicolor".into()
}

/// 查一个主题图标。`name` 支持 `a-b-c` 回退链（→ `a-b` → `a`，任务书契约）；
/// 返回 None = 全链（当前主题 → 继承 → hicolor → 平铺兜底）都 miss。
pub(crate) fn find(name: &str, size_pt: f32, scale: f32) -> Option<IconFile> {
    find_ex(name, size_pt, scale, false)
}

/// [`find`] 的完整形态：`prefer_symbolic` 先试 `-symbolic` 后缀链（GNOME 惯例）。
pub(crate) fn find_ex(name: &str, size_pt: f32, scale: f32, prefer_symbolic: bool) -> Option<IconFile> {
    let size = size_pt.round().max(1.0) as i32;
    let scale = scale.round().max(1.0) as i32;
    // 名字回退链 + symbolic 前置链。
    let mut names: Vec<String> = Vec::new();
    if prefer_symbolic {
        for n in name_chain(name) {
            names.push(format!("{n}-symbolic"));
        }
    }
    names.extend(name_chain(name));
    let mut hit: Option<IconFile> = None;
    for n in &names {
        if let Some(f) = find_cached(n, size, scale) {
            hit = Some(f);
            break;
        }
    }
    hit
}

/// `a-b-c` → [`a-b-c`, `a-b`, `a`]。
fn name_chain(name: &str) -> Vec<String> {
    let mut out = vec![name.to_string()];
    let mut cur = name;
    while let Some(stripped) = cur.rsplit_once('-').map(|(head, _)| head)
        && !stripped.is_empty()
    {
        out.push(stripped.to_string());
        cur = stripped;
    }
    out
}

/// 带缓存与 mtime 代际失效的一次查找。锁的粒度：查缓存、回写各持锁一次；
/// 实际查找（内部 load_theme 自取锁）不持锁——Mutex 不可重入，持锁递归会死锁。
fn find_cached(name: &str, size: i32, scale: i32) -> Option<IconFile> {
    let key: QueryKey = (theme(), name.to_string(), size, scale, false);
    let now = lookup::base_dirs_mtime();
    let cached = {
        let mut c = cache().lock().expect("icons cache");
        if c.generation != now {
            c.resolved = None;
            c.themes.clear();
            c.indexes.clear();
            c.queries.clear();
            c.generation = now;
        }
        c.queries.get(&key)
    };
    if let Some(hit) = cached {
        return hit;
    }
    let base_dirs = lookup::base_dirs();
    let current = load_theme(&key.0, &base_dirs);
    let get_theme = |n: &str| load_theme(n, &base_dirs);
    let get_index = |n: &str| load_index(n, &base_dirs);
    let source = lookup::ThemeSource { theme: &get_theme, index: &get_index };
    let result = find_icon(name, size, scale, current.as_deref(), &base_dirs, &source);
    cache()
        .lock()
        .expect("icons cache")
        .queries
        .put(key, result.clone());
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_chain_splits_trailing_dash_groups() {
        assert_eq!(name_chain("a-b-c"), ["a-b-c", "a-b", "a"]);
        assert_eq!(name_chain("folder"), ["folder"]);
        assert_eq!(name_chain("-x"), ["-x"], "剥离到空串即止");
    }

    #[test]
    fn missing_declared_theme_falls_back_to_installed() {
        let fallback = format!("kanesumi-test-fallback-{}", std::process::id());
        let root = std::env::temp_dir().join(&fallback);
        let dir = root.join(&fallback);
        std::fs::create_dir_all(&dir).expect("建立测试主题目录");
        std::fs::write(
            dir.join("index.theme"),
            "[Icon Theme]\nDirectories=actions/16\n\n[actions/16]\nSize=16\n",
        )
        .expect("写入测试 index.theme");
        let base_dirs = vec![root.clone()];
        let fallbacks = [fallback.as_str()];

        // 声明主题未安装 → 落到本机兜底主题，而不是直接 hicolor。
        assert_eq!(
            resolved_theme(Some("kanesumi-missing-theme"), &fallbacks, &base_dirs),
            fallback
        );
        // 声明主题本身可用时保持原选择。
        assert_eq!(
            resolved_theme(Some(fallback.as_str()), &fallbacks, &base_dirs),
            fallback
        );

        let _ = std::fs::remove_dir_all(&root);
    }
}
