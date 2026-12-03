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

/// 共享缓存：主题解析 + 查询 LRU + mtime 代际。
struct Cache {
    themes: HashMap<String, Option<std::sync::Arc<Theme>>>,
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
            themes: HashMap::new(),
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
    c.themes.clear();
    c.queries.clear();
    c.generation = std::time::UNIX_EPOCH;
}

/// 当前主题名（架构 §3 来源链；结果缓存在推送值与覆盖变量变化之外不重解析）。
pub(crate) fn theme() -> String {
    if let Ok(v) = std::env::var("KANESUMI_ICON_THEME")
        && !v.is_empty()
    {
        return v;
    }
    if let Some(p) = pushed() {
        return p;
    }
    // KDE 文件回退：$XDG_CONFIG_HOME/kdeglobals，缺省 ~/.config/kdeglobals。
    let config_dir = match std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        Some(d) => PathBuf::from(d),
        None => match std::env::var_os("HOME") {
            Some(h) => PathBuf::from(h).join(".config"),
            None => return "hicolor".into(),
        },
    };
    if let Some(t) = theme::kde_theme_from_kdeglobals(&config_dir) {
        return t;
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
            c.themes.clear();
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
    let result = find_icon(name, size, scale, current.as_deref(), &base_dirs, &get_theme);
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
}
