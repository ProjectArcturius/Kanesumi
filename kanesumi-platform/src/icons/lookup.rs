// lookup.rs —— Icon Theme Specification 0.13 §5 的查找算法逐条实现。
//
// 与规范伪代码的对应关系（含两处已知规范笔误的处理）：
// - FindIcon / FindIconHelper：本文件 `find_icon` / `find_icon_helper`。
// - LookupIcon：`lookup_icon`（扩展名取规范 ("png","svg","xpm") 的子集 ("png","svg")——
//   光栅化端 kanesumi-canvas 不解 XPM，规范本就允许实现忽略 XPM）。
// - DirectoryMatchesSize：`directory_matches_size`。规范 0.13 的 Threshold 分支照抄
//   原文 `Size - Threshold <= iconsize <= Size + Threshold`（不是 MinSize/MaxSize 加减）。
// - DirectorySizeDistance：`directory_size_distance`。原文两处笔误照实测语义修正：
//   `iconsize*iconsize` → `iconsize*iconscale`（明显的复制错误）；Threshold 分支的
//   MinSize/MaxSize 照抄（MinSize/MaxSize 在 Threshold 目录缺省 = Size，等价）。
// - LookupFallbackIcon：`lookup_fallback_icon`（/usr/share/pixmaps 在 base 目录表内）。

use super::theme::{DirType, Subdir, Theme};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// base 目录表（规范 §3）：`$HOME/.icons`（兼容）→ `$XDG_DATA_HOME/icons`
/// （缺省 `~/.local/share/icons`）→ `$XDG_DATA_DIRS/icons`（缺省 `/usr/local/share`
/// `/usr/share`）→ `/usr/share/pixmaps`（兜底，只有 LookupFallbackIcon 会命中）。
pub(crate) fn base_dirs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let home = std::env::var_os("HOME").map(PathBuf::from);
    if let Some(home) = &home {
        out.push(home.join(".icons"));
    }
    match std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        Some(d) => out.push(PathBuf::from(d).join("icons")),
        None => {
            if let Some(home) = &home {
                out.push(home.join(".local/share/icons"));
            }
        }
    }
    let dirs = match std::env::var_os("XDG_DATA_DIRS").filter(|v| !v.is_empty()) {
        Some(d) => std::env::split_paths(&d).collect::<Vec<_>>(),
        None => vec![PathBuf::from("/usr/local/share"), PathBuf::from("/usr/share")],
    };
    out.extend(dirs.into_iter().map(|d| d.join("icons")));
    out.push(PathBuf::from("/usr/share/pixmaps"));
    out
}

/// 规范 §8 的缓存有效性：任一 base 目录的 mtime 变化 → 调用方清缓存。
/// 取全体 base 目录 mtime 的最大值（不可读 → Unix epoch）。
pub(crate) fn base_dirs_mtime() -> std::time::SystemTime {
    base_dirs()
        .iter()
        .filter_map(|d| std::fs::metadata(d).and_then(|m| m.modified()).ok())
        .max()
        .unwrap_or(std::time::UNIX_EPOCH)
}

/// `DirectoryMatchesSize`（规范 §5）。
pub(crate) fn directory_matches_size(subdir: &Subdir, icon_size: i32, icon_scale: i32) -> bool {
    if subdir.scale != icon_scale {
        return false;
    }
    match subdir.kind {
        DirType::Fixed => subdir.size == icon_size,
        DirType::Scalable => subdir.min_size <= icon_size && icon_size <= subdir.max_size,
        DirType::Threshold => {
            subdir.size - subdir.threshold <= icon_size && icon_size <= subdir.size + subdir.threshold
        }
    }
}

/// `DirectorySizeDistance`（规范 §5）。距离按物理像素（Size × Scale）比。
pub(crate) fn directory_size_distance(subdir: &Subdir, icon_size: i32, icon_scale: i32) -> i64 {
    let want = icon_size as i64 * icon_scale as i64;
    let scale = subdir.scale as i64;
    match subdir.kind {
        DirType::Fixed => (subdir.size as i64 * scale - want).abs(),
        DirType::Scalable => {
            let min = subdir.min_size as i64 * scale;
            let max = subdir.max_size as i64 * scale;
            if want < min {
                min - want
            } else if want > max {
                want - max
            } else {
                0
            }
        }
        DirType::Threshold => {
            let min = (subdir.size - subdir.threshold) as i64 * scale;
            let max = (subdir.size + subdir.threshold) as i64 * scale;
            if want < min {
                min - want
            } else if want > max {
                want - max
            } else {
                0
            }
        }
    }
}

/// `IconFile` 的内部构造（扩展名 → 种类；XPM 等不支持格式不产生结果）。
fn icon_file(path: PathBuf, ext: &str, subdir: Option<&Subdir>) -> Option<super::IconFile> {
    let kind = match ext {
        "png" => super::IconKind::Png,
        "svg" => super::IconKind::Svg,
        _ => return None,
    };
    let (nominal_size, scale) = subdir.map_or((0, 1), |s| (s.size, s.scale));
    Some(super::IconFile { path, kind, nominal_size, scale })
}

const EXTENSIONS: [&str; 2] = ["png", "svg"];

/// 索引里的一次命中：`(目录序号, base 序号, 扩展名序号)`。
///
/// 三元组按「查询顺序」升序存放 —— 即原 `lookup_icon` 的三重循环顺序
/// （目录 → base → 扩展名）。两者取到的第一个可用文件因此必然相同。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct IndexHit {
    subdir: u32,
    base: u32,
    ext: u8,
}

/// 一个主题的目录索引：**一次 readdir** 换掉每次查找的数百次 `stat`。
///
/// 为什么需要（pf-4）：`hicolor` 的 `Directories` 有 649 项，一个「主题里没有」的
/// 图标要走 649 目录 × base × 2 扩展名 ≈ 2600 次 `stat`，冷缓存实测 25~50 ms。
/// Gallery 每页 12 个卡片图标，首帧 paint 因此被拖到 25~60 ms。
/// 索引把「名字 → 命中位置」预先算好，查找退化为一次哈希 + 几次比较。
///
/// `partial`：建表时若有目录读不了，索引可能漏掉文件，于是「查不到」不能当作结论；
/// 调用方在 miss 时退回逐次 `stat` 的旧路径，保证结果与无索引时逐字节一致。
#[derive(Debug, Default)]
pub(crate) struct DirIndex {
    entries: HashMap<Box<str>, Vec<IndexHit>>,
    partial: bool,
}

impl DirIndex {
    /// 扫一个主题的全部子目录（跨所有 base 目录）建索引。
    ///
    /// 顺序：子目录（`theme.subdirs` 保序）→ base → 目录内文件。文件在同一目录内的
    /// 出现顺序由 readdir 决定，故建表后按 [`IndexHit`] 的序重排。
    pub(crate) fn build(theme: &Theme, base_dirs: &[PathBuf]) -> DirIndex {
        let mut index = DirIndex::default();
        for (si, subdir) in theme.subdirs.iter().enumerate() {
            for (bi, base) in base_dirs.iter().enumerate() {
                let dir = base.join(&theme.name).join(&subdir.path);
                let read = match std::fs::read_dir(&dir) {
                    Ok(read) => read,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                    Err(_) => {
                        // 读不了的目录：索引不完整，miss 必须退回 stat 路径。
                        index.partial = true;
                        continue;
                    }
                };
                for entry in read.flatten() {
                    let file = entry.file_name();
                    let Some(file) = file.to_str() else { continue };
                    let Some((stem, ext)) = file.rsplit_once('.') else { continue };
                    let Some(ei) = EXTENSIONS.iter().position(|x| *x == ext) else { continue };
                    index
                        .entries
                        .entry(stem.into())
                        .or_default()
                        .push(IndexHit { subdir: si as u32, base: bi as u32, ext: ei as u8 });
                }
            }
        }
        for hits in index.entries.values_mut() {
            hits.sort_unstable();
            hits.dedup();
        }
        index
    }

    /// 该名字的命中位置（按查询顺序升序）；没有 → `None`。
    fn hits(&self, icon: &str) -> Option<&[IndexHit]> {
        self.entries.get(icon).map(Vec::as_slice)
    }

    /// 索引是否完整（false = 建表时有目录读不了，miss 需退回 stat 路径）。
    pub(crate) fn is_complete(&self) -> bool {
        !self.partial
    }
}

/// 与 [`lookup_icon`] 同语义的索引版：按同一顺序取第一个可用文件。
///
/// 命中位置已在建表时按「目录 → base → 扩展名」排好，这里只按同样顺序做尺寸判定，
/// 因此两阶段（精确尺寸优先 / 再取最近）的取舍与原实现逐条一致。
pub(crate) fn lookup_icon_indexed(
    icon: &str,
    size: i32,
    scale: i32,
    theme: &Theme,
    base_dirs: &[PathBuf],
    index: &DirIndex,
) -> Option<super::IconFile> {
    let hits = index.hits(icon)?;
    let path_of = |hit: &IndexHit| -> Option<super::IconFile> {
        let subdir = theme.subdirs.get(hit.subdir as usize)?;
        let base = base_dirs.get(hit.base as usize)?;
        let ext = EXTENSIONS.get(hit.ext as usize)?;
        let path = base.join(&theme.name).join(&subdir.path).join(format!("{icon}.{ext}"));
        // 与旧路径同样要求文件此刻真实存在：索引只省掉「逐个候选名 stat」，
        // 不改变「查得到 = 文件在」的契约（文件被删时下一层调用照旧失败并回退）。
        if !path.is_file() {
            return None;
        }
        icon_file(path, ext, Some(subdir))
    };
    for hit in hits {
        let Some(subdir) = theme.subdirs.get(hit.subdir as usize) else { continue };
        if directory_matches_size(subdir, size, scale)
            && let Some(f) = path_of(hit)
        {
            return Some(f);
        }
    }
    let mut best: Option<(i64, super::IconFile)> = None;
    for hit in hits {
        let Some(subdir) = theme.subdirs.get(hit.subdir as usize) else { continue };
        let dist = directory_size_distance(subdir, size, scale);
        if best.as_ref().is_none_or(|(bd, _)| dist < *bd)
            && let Some(f) = path_of(hit)
        {
            best = Some((dist, f));
        }
    }
    best.map(|(_, f)| f)
}

fn probe(base: &Path, theme: &str, subdir: &str, icon: &str, ext: &str) -> Option<PathBuf> {
    let p = base.join(theme).join(subdir).join(format!("{icon}.{ext}"));
    p.is_file().then_some(p)
}

/// `LookupIcon`（规范 §5）：先全表精确匹配，再取距离最近的。
pub(crate) fn lookup_icon(
    icon: &str,
    size: i32,
    scale: i32,
    theme: &Theme,
    base_dirs: &[PathBuf],
) -> Option<super::IconFile> {
    for subdir in &theme.subdirs {
        for base in base_dirs {
            for ext in EXTENSIONS {
                if directory_matches_size(subdir, size, scale)
                    && let Some(p) = probe(base, &theme.name, &subdir.path, icon, ext)
                {
                    return icon_file(p, ext, Some(subdir));
                }
            }
        }
    }
    let mut best: Option<(i64, super::IconFile)> = None;
    for subdir in &theme.subdirs {
        for base in base_dirs {
            for ext in EXTENSIONS {
                if let Some(p) = probe(base, &theme.name, &subdir.path, icon, ext) {
                    let dist = directory_size_distance(subdir, size, scale);
                    // 严格小于：并列时保先声明的目录（规范 §6 例：目录顺序即优先级）。
                    if best.as_ref().is_none_or(|(bd, _)| dist < *bd)
                        && let Some(f) = icon_file(p, ext, Some(subdir))
                    {
                        best = Some((dist, f));
                    }
                }
            }
        }
    }
    best.map(|(_, f)| f)
}

/// `LookupFallbackIcon`（规范 §5）：无主题平铺目录（/usr/share/pixmaps 等）兜底。
/// 平铺图标无目录元数据 → `nominal_size = 0`、`scale = 1`。
pub(crate) fn lookup_fallback_icon(icon: &str, base_dirs: &[PathBuf]) -> Option<super::IconFile> {
    for base in base_dirs {
        for ext in EXTENSIONS {
            let p = base.join(format!("{icon}.{ext}"));
            if p.is_file() {
                return icon_file(p, ext, None);
            }
        }
    }
    None
}

/// `FindIconHelper`（规范 §5）：先本主题，再递归 Inherits。`visited` 防主题继承环
///（规范未定义环行为；死循环不可接受，按「重复主题视为空」处理）。
/// `get_theme` 返回 `Arc<Theme>`：加载在缓存锁内完成，递归期间不得持锁。
pub(crate) struct ThemeSource<'a> {
    /// 主题名 → 已解析主题（解析结果缓存）。
    pub theme: &'a dyn Fn(&str) -> Option<std::sync::Arc<Theme>>,
    /// 主题名 → 目录索引（可缺省；缺省时退回逐次 stat 的旧路径）。
    pub index: &'a dyn Fn(&str) -> Option<std::sync::Arc<DirIndex>>,
}

pub(crate) fn find_icon_helper(
    icon: &str,
    size: i32,
    scale: i32,
    theme: Option<&Theme>,
    base_dirs: &[PathBuf],
    source: &ThemeSource<'_>,
    visited: &mut HashSet<String>,
) -> Option<super::IconFile> {
    if let Some(t) = theme
        && let Some(f) = lookup_in_theme(icon, size, scale, t, base_dirs, source.index)
    {
        return Some(f);
    }
    if let Some(t) = theme {
        for parent in &t.inherits {
            if !visited.insert(parent.clone()) {
                continue;
            }
            let pt = (source.theme)(parent);
            if let Some(f) = find_icon_helper(
                icon,
                size,
                scale,
                pt.as_deref(),
                base_dirs,
                source,
                visited,
            ) {
                return Some(f);
            }
        }
    }
    None
}

/// 单个主题内的查找：有完整索引走索引，否则（无索引 / 索引不完整且 miss）走逐次 `stat`。
fn lookup_in_theme(
    icon: &str,
    size: i32,
    scale: i32,
    theme: &Theme,
    base_dirs: &[PathBuf],
    get_index: &dyn Fn(&str) -> Option<std::sync::Arc<DirIndex>>,
) -> Option<super::IconFile> {
    if let Some(index) = get_index(&theme.name) {
        if let Some(f) = lookup_icon_indexed(icon, size, scale, theme, base_dirs, &index) {
            return Some(f);
        }
        if index.is_complete() {
            // 完整索引的 miss 就是结论：与逐次 stat 的结果相同，省掉整轮扫描。
            return None;
        }
    }
    lookup_icon(icon, size, scale, theme, base_dirs)
}

/// `FindIcon`（规范 §5）：用户主题（含继承链）→ hicolor（含继承链）→ 平铺兜底。
/// `current` 为 None（主题目录不存在）时直接走 hicolor。
pub(crate) fn find_icon(
    icon: &str,
    size: i32,
    scale: i32,
    current: Option<&Theme>,
    base_dirs: &[PathBuf],
    source: &ThemeSource<'_>,
) -> Option<super::IconFile> {
    let mut visited = HashSet::new();
    if let Some(f) =
        find_icon_helper(icon, size, scale, current, base_dirs, source, &mut visited)
    {
        return Some(f);
    }
    visited.clear();
    let hicolor = (source.theme)("hicolor");
    if let Some(f) = find_icon_helper(
        icon,
        size,
        scale,
        hicolor.as_deref(),
        base_dirs,
        source,
        &mut visited,
    ) {
        return Some(f);
    }
    lookup_fallback_icon(icon, base_dirs)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 只扫固定几个子目录的假主题：不依赖本机图标安装，结果可复现。
    fn fixture_theme(root: &Path) -> Theme {
        let theme_dir = root.join("probe");
        let sub16 = theme_dir.join("16x16/apps");
        let sub32 = theme_dir.join("32x32/apps");
        std::fs::create_dir_all(&sub16).expect("建测试目录");
        std::fs::create_dir_all(&sub32).expect("建测试目录");
        std::fs::write(sub32.join("alpha.svg"), b"<svg/>").expect("写测试图标");
        std::fs::write(sub16.join("beta.png"), b"png").expect("写测试图标");
        // 同名两档：索引必须按「精确尺寸优先」选 16 那档。
        std::fs::write(sub16.join("alpha.png"), b"png").expect("写测试图标");
        Theme::parse_str(
            "[Icon Theme]\nDirectories=16x16/apps,32x32/apps\n\n\
             [16x16/apps]\nSize=16\nType=Fixed\n\n[32x32/apps]\nSize=32\nType=Fixed\n",
            "probe",
        )
    }

    #[test]
    fn index_lookup_matches_stat_lookup() {
        let root = std::env::temp_dir().join(format!("kanesumi-index-lookup-{}", std::process::id()));
        let theme = fixture_theme(&root);
        let base_dirs = vec![root.clone()];
        let index = DirIndex::build(&theme, &base_dirs);
        assert!(index.is_complete(), "夹具目录都可读 → 索引完整");
        for name in ["alpha", "beta", "gamma"] {
            for size in [16, 32, 48] {
                for scale in [1, 2] {
                    let want = lookup_icon(name, size, scale, &theme, &base_dirs);
                    let got = lookup_icon_indexed(name, size, scale, &theme, &base_dirs, &index);
                    assert_eq!(want, got, "索引与逐次 stat 必须逐字段一致：{name} {size}@{scale}");
                }
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn index_reports_missing_entries_as_none() {
        let root = std::env::temp_dir().join(format!("kanesumi-index-miss-{}", std::process::id()));
        let theme = fixture_theme(&root);
        let base_dirs = vec![root.clone()];
        let index = DirIndex::build(&theme, &base_dirs);
        assert!(
            lookup_icon_indexed("gamma", 16, 1, &theme, &base_dirs, &index).is_none(),
            "索引里没有的名字必须返回 None，不得编造路径"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// 本机真实主题上再对拍一次：索引版与 stat 版在「命中 / 未命中 / 多档尺寸」上同解。
    #[test]
    fn index_lookup_matches_stat_lookup_on_installed_theme() {
        let base_dirs = base_dirs();
        let Some(theme) = base_dirs
            .iter()
            .find_map(|base| Theme::parse(&base.join("hicolor"), "hicolor"))
        else {
            eprintln!("skip: 本机没有 hicolor，无法对拍");
            return;
        };
        let index = DirIndex::build(&theme, &base_dirs);
        let names = [
            "folder",
            "document-open",
            "edit-undo",
            "kanesumi-no-such-icon-name",
            "applications-internet",
        ];
        for name in names {
            for size in [16, 22, 32, 48] {
                let want = lookup_icon(name, size, 1, &theme, &base_dirs);
                let got = lookup_icon_indexed(name, size, 1, &theme, &base_dirs, &index);
                assert_eq!(want, got, "hicolor 上不一致：{name} {size}");
            }
        }
    }
}
