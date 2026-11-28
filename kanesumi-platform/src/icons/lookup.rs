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
use std::collections::HashSet;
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
pub(crate) fn find_icon_helper(
    icon: &str,
    size: i32,
    scale: i32,
    theme: Option<&Theme>,
    base_dirs: &[PathBuf],
    get_theme: &dyn Fn(&str) -> Option<std::sync::Arc<Theme>>,
    visited: &mut HashSet<String>,
) -> Option<super::IconFile> {
    if let Some(t) = theme
        && let Some(f) = lookup_icon(icon, size, scale, t, base_dirs)
    {
        return Some(f);
    }
    if let Some(t) = theme {
        for parent in &t.inherits {
            if !visited.insert(parent.clone()) {
                continue;
            }
            let pt = get_theme(parent);
            if let Some(f) = find_icon_helper(icon, size, scale, pt.as_deref(), base_dirs, get_theme, visited) {
                return Some(f);
            }
        }
    }
    None
}

/// `FindIcon`（规范 §5）：用户主题（含继承链）→ hicolor（含继承链）→ 平铺兜底。
/// `current` 为 None（主题目录不存在）时直接走 hicolor。
pub(crate) fn find_icon(
    icon: &str,
    size: i32,
    scale: i32,
    current: Option<&Theme>,
    base_dirs: &[PathBuf],
    get_theme: &dyn Fn(&str) -> Option<std::sync::Arc<Theme>>,
) -> Option<super::IconFile> {
    let mut visited = HashSet::new();
    if let Some(f) = find_icon_helper(icon, size, scale, current, base_dirs, get_theme, &mut visited) {
        return Some(f);
    }
    visited.clear();
    let hicolor = get_theme("hicolor");
    if let Some(f) = find_icon_helper(icon, size, scale, hicolor.as_deref(), base_dirs, get_theme, &mut visited) {
        return Some(f);
    }
    lookup_fallback_icon(icon, base_dirs)
}
