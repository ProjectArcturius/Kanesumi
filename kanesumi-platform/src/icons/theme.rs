// theme.rs —— index.theme 模型与解析。键缺省照 Icon Theme Specification 0.13 表 2：
// `Scale` 缺省 1、`Type` 缺省 Threshold、`MaxSize`/`MinSize` 缺省 `Size`、`Threshold` 缺省 2。

use super::ini::IniDoc;
use std::path::Path;

/// 目录类型。规范只定义 Fixed / Scalable / Threshold；未知值按缺省 Threshold 处理
///（0.13 伪代码把 Scalable 误写作 "Scaled"，是规范笔误，键值以正文表 2 为准）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DirType {
    Fixed,
    Scalable,
    Threshold,
}

/// 一个主题子目录（index.theme 里与目录同名的节）。
#[derive(Debug, Clone)]
pub(crate) struct Subdir {
    /// 相对主题根的路径（如 `48x48/apps`）。
    pub path: String,
    pub size: i32,
    pub min_size: i32,
    pub max_size: i32,
    pub scale: i32,
    pub threshold: i32,
    pub kind: DirType,
}

/// 已解析主题：`Directories` + `ScaledDirectories` 的子目录列表（保序）与 Inherits。
/// 一个主题可跨多个 base 目录，但 index.theme 以**按序找到的第一份**为准（规范 §3）；
/// 文件查找仍逐个 base 目录进行（见 lookup.rs）。
#[derive(Debug)]
pub(crate) struct Theme {
    pub name: String,
    pub inherits: Vec<String>,
    /// Directories + ScaledDirectories，保序（目录顺序影响最接近匹配的优先级，规范 §6 例）。
    pub subdirs: Vec<Subdir>,
}

impl Theme {
    /// 从 `<主题目录>/index.theme` 解析。`Size` 缺失或非数字的子目录跳过（该节无效）。
    pub(crate) fn parse(theme_dir: &Path, name: &str) -> Option<Theme> {
        let text = std::fs::read_to_string(theme_dir.join("index.theme")).ok()?;
        Some(Self::parse_str(&text, name))
    }

    pub(crate) fn parse_str(text: &str, name: &str) -> Theme {
        let doc = IniDoc::parse(text);
        let inherits = doc
            .get("Icon Theme", "Inherits")
            .map(|v| v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
            .unwrap_or_default();
        let mut dir_list: Vec<String> = Vec::new();
        for key in ["Directories", "ScaledDirectories"] {
            if let Some(v) = doc.get("Icon Theme", key) {
                dir_list.extend(v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()));
            }
        }
        let subdirs = dir_list
            .iter()
            .filter_map(|dir| {
                let size = doc.get(dir, "Size")?.parse::<i32>().ok()?;
                let scale = doc.get(dir, "Scale").and_then(|v| v.parse::<i32>().ok()).unwrap_or(1);
                let kind = match doc.get(dir, "Type") {
                    Some("Fixed") => DirType::Fixed,
                    Some("Scalable") => DirType::Scalable,
                    _ => DirType::Threshold,
                };
                // MinSize / MaxSize 缺省 = Size；Threshold 缺省 2（规范表 2）。
                let (min_size, max_size) = match kind {
                    DirType::Scalable => (
                        doc.get(dir, "MinSize").and_then(|v| v.parse::<i32>().ok()).unwrap_or(size),
                        doc.get(dir, "MaxSize").and_then(|v| v.parse::<i32>().ok()).unwrap_or(size),
                    ),
                    _ => (size, size),
                };
                let threshold = doc.get(dir, "Threshold").and_then(|v| v.parse::<i32>().ok()).unwrap_or(2);
                Some(Subdir { path: dir.clone(), size, min_size, max_size, scale, threshold, kind })
            })
            .collect();
        Theme { name: name.to_string(), inherits, subdirs }
    }
}

/// `kdeglobals` 的 `[Icons] Theme`（KDE 主题名文件回退）。文件布局与 index.theme 同为 INI。
pub(crate) fn kde_theme_from_kdeglobals(config_dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(config_dir.join("kdeglobals")).ok()?;
    let doc = IniDoc::parse(&text);
    doc.get("Icons", "Theme").map(|s| s.to_string()).filter(|s| !s.is_empty())
}
