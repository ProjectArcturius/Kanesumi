// 公共 API 表面的扫描逻辑（**不是测试**，被 tests/api_surface.rs 与 examples/api_surface.rs 共用）。
//
// 为什么单独一份：生成（示例）与校验（测试）必须用同一套规则，否则「快照」与
// 「实际」会漂移到没人能解释的地步。
//
// 扫描规则：按行粗扫 + 结构体块级取字段；不做语义级比对（会随宏与条件编译抖动）。
// `#[non_exhaustive]` 与 `#[doc(hidden)]` 必须体现在快照行尾，否则「属性改了、快照却没 diff」
// 会让冻结前的属性收敛（tp-x1 / tp-x3）无法被闸门看见。

#[allow(dead_code)]
use std::path::{Path, PathBuf};

/// 受管的库 crate（顺序即快照里的分节顺序）。
///
/// 判据是「下游应用会不会直接 use 它」。2026-12-03（tp-x3）起覆盖发布名单上的 10 个 crate：
/// core / i18n / anim 是基础层，canvas / render 是图形与文本，element / controls 是元素树与控件，
/// platform 是平台服务，harness 是应用壳，a11y 是无障碍桥，appmenu 是全局菜单。
/// render 虽 `publish = false`（用户 2026-12-02 裁定内部化），但 harness 把它重导出到公共面，
/// 故仍纳入扫描并按内部实现管理；gallery / cli / structure 不发布，不进快照。
pub const CRATES: [&str; 10] = [
    "kanesumi-core",
    "kanesumi-i18n",
    "kanesumi-anim",
    "kanesumi-canvas",
    "kanesumi-element",
    "kanesumi-controls",
    "kanesumi-platform",
    "kanesumi-harness",
    "kanesumi-a11y",
    "kanesumi-appmenu",
];

/// workspace 根（各 crate 的上一级）。
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace 根")
        .to_path_buf()
}

fn walk(dir: &Path, hidden: bool, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<_> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if p.is_dir() {
            walk(&p, hidden, out);
            continue;
        }
        if p.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&p) else {
            continue;
        };
        scan_file(&text, hidden, out);
    }
}

/// 一行的前置属性（跨过文档注释与普通注释）。
fn attrs_before(lines: &[&str], idx: usize) -> String {
    let mut attrs = Vec::new();
    let mut j = idx;
    while j > 0 {
        j -= 1;
        let s = lines[j].trim();
        if s.starts_with("#[") {
            attrs.push(s);
        } else if s.starts_with("///") || s.starts_with("//!") || s.starts_with("//") {
            continue;
        } else {
            break;
        }
    }
    attrs.join(" ")
}

fn is_public(item: &str, prefix: &str) -> bool {
    item.strip_prefix(prefix)
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
}

/// 去掉行尾注释并归一化空白。
fn normalize(t: &str) -> String {
    t.split("//")
        .next()
        .unwrap_or(t)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn tags(attrs: &str, ne: bool, hidden: bool) -> String {
    let mut out = String::new();
    if ne || attrs.contains("non_exhaustive") {
        out.push_str(" [NE]");
    }
    if hidden || attrs.contains("doc(hidden)") {
        out.push_str(" [hidden]");
    }
    out
}

/// 从 `pub struct` 行开始找块体，返回块内行下标范围与 `#[...]` 前的属性。
fn struct_body_end(lines: &[&str], start: usize) -> Option<usize> {
    let mut depth = 0i32;
    let mut opened = false;
    for (i, line) in lines.iter().enumerate().skip(start) {
        let mut in_str = false;
        let mut prev = '\0';
        for c in line.chars() {
            if in_str {
                if c == '"' && prev != '\\' {
                    in_str = false;
                }
            } else if c == '"' {
                in_str = true;
            } else if c == '{' {
                depth += 1;
                opened = true;
            } else if c == '}' {
                depth -= 1;
                if opened && depth == 0 {
                    return Some(i);
                }
            }
            prev = c;
        }
        if !opened && line.contains(';') {
            return None;
        }
    }
    None
}

fn scan_file(text: &str, hidden: bool, out: &mut Vec<String>) {
    let lines: Vec<&str> = text.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        let attrs = attrs_before(&lines, i);
        let item = normalize(t);
        if item.is_empty() {
            continue;
        }

        // 宏导出：`#[macro_export] macro_rules! name`
        if is_public(&item, "macro_rules! ") && attrs.contains("macro_export") {
            out.push(format!("{item}{}", tags(&attrs, false, hidden)));
            continue;
        }

        let is_item = is_public(&item, "pub fn ")
            || is_public(&item, "pub const fn ")
            || is_public(&item, "pub async fn ")
            || is_public(&item, "pub unsafe fn ")
            || is_public(&item, "pub struct ")
            || is_public(&item, "pub enum ")
            || is_public(&item, "pub trait ")
            || is_public(&item, "pub type ")
            || is_public(&item, "pub const ")
            || is_public(&item, "pub static ")
            || is_public(&item, "pub use ");
        if is_item {
            let ne = attrs.contains("non_exhaustive");
            out.push(format!("{item}{}", tags(&attrs, ne, hidden)));

            // 公开结构体的 pub 字段：仅在块体里找，按 `Struct.field: type` 落行。
            if item.starts_with("pub struct ") {
                let name = item
                    .trim_start_matches("pub struct ")
                    .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .next()
                    .unwrap_or("?");
                if let Some(end) = struct_body_end(&lines, i) {
                    for body in &lines[i + 1..=end] {
                        let f = normalize(body.trim_start());
                        if !is_public(&f, "pub ") {
                            continue;
                        }
                        let Some((field, ty)) = f["pub ".len()..].split_once(':') else {
                            continue;
                        };
                        let field = field.trim();
                        if field.is_empty() || field.contains('(') {
                            continue;
                        }
                        // 字段行自身也可能带属性（目前没有），沿用结构体的 NE / hidden。
                        let field_tags = tags("", ne, hidden);
                        out.push(format!(
                            "{name}.{field}: {}{field_tags}",
                            ty.trim().trim_end_matches(',')
                        ));
                    }
                }
            }
        }
    }
}

/// lib.rs 里被 `#[doc(hidden)]` 标注的 `pub mod` 名（其文件 / 子目录整体视为隐藏）。
fn hidden_modules(src: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(src.join("lib.rs")) else {
        return Vec::new();
    };
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for i in 0..lines.len() {
        let t = lines[i].trim();
        if !t.starts_with("pub mod ") {
            continue;
        }
        let attrs = attrs_before(&lines, i);
        if attrs.contains("doc(hidden)")
            && let Some(name) = t
                .trim_start_matches("pub mod ")
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .next()
        {
            out.push(name.to_string());
        }
    }
    out
}

/// 扫一个 crate 的 `src/**.rs`，返回排序去重的公开签名行。
pub fn scan_crate(crate_name: &str) -> Vec<String> {
    let src = workspace_root().join(crate_name).join("src");
    let hidden = hidden_modules(&src);
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&src).into_iter().flatten().flatten() {
        let p = entry.path();
        if p.is_dir() || p.extension().and_then(|s| s.to_str()) == Some("rs") {
            let first = p
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_string();
            let is_hidden = hidden.iter().any(|h| h == &first);
            if p.is_dir() {
                walk(&p, is_hidden, &mut out);
            } else {
                if let Ok(text) = std::fs::read_to_string(&p) {
                    scan_file(&text, is_hidden, &mut out);
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// 渲染整份快照文本。
pub fn render() -> String {
    let mut out = String::new();
    out.push_str("# Kanesumi 公共 API 表面快照（自动生成，勿手改）。\n");
    out.push_str("# 生成：cargo run -q -p kanesumi-element --example api_surface > docs/API_SURFACE.txt\n");
    out.push_str("# 校验：cargo test -p kanesumi-element --test api_surface\n");
    out.push_str("# 读法：分节 = crate；每行 = 一条 pub 签名（归一化空白）；结构体字段行 `S.f: T`。\n");
    out.push_str("# 标注：[NE] = #[non_exhaustive]；[hidden] = #[doc(hidden)]（含内部模块）。\n");
    for c in CRATES {
        out.push_str(&format!("\n## {c}\n"));
        for sig in scan_crate(c) {
            out.push_str(&sig);
            out.push('\n');
        }
    }
    out
}
