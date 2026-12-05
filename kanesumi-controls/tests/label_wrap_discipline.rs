// label_wrap_discipline.rs —— 单行文字不得用 `scene.text` + `TextVAlign::Center`。
//
// 存在理由（de-a2b）：`scene.text` 的 `wrap=true`，`text_rect_with_valign` 在换行路径直接
// 返回原矩形，`TextVAlign::Center` 被静默忽略 —— 文字落在行顶。de-a2 把 29 处手算居中
// 改成 Center，但其中 12 个控件仍调用 `scene.text`，光学中线实际没生效（dg-1 发现）。
// 单行文字一律用 `scene.label`（wrap=false / max_lines=1）。

use std::fs;
use std::path::{Path, PathBuf};

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("读源码目录失败") {
        let entry = entry.expect("目录项");
        let path = entry.path();
        if path.is_dir() {
            rs_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// 找出「`scene.text(` 调用体内含 `TextVAlign::Center`」的位置。
fn violations(file: &str, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(j) = text[i..].find("scene.text(") {
        let j = i + j;
        let mut k = j + "scene.text(".len();
        let bytes = text.as_bytes();
        let mut depth = 1usize;
        while k < bytes.len() && depth > 0 {
            match bytes[k] {
                b'(' => depth += 1,
                b')' => depth -= 1,
                _ => {}
            }
            k += 1;
        }
        let body = &text[j..k];
        if body.contains("TextVAlign::Center") {
            let line = text[..j].bytes().filter(|b| *b == b'\n').count() + 1;
            out.push(format!("{file}:{line}"));
        }
        i = k;
    }
    out
}

#[test]
fn single_line_center_text_uses_scene_label() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rs_files(&src, &mut files);
    assert!(!files.is_empty(), "没有扫到源码：{}", src.display());

    let mut hits = Vec::new();
    for f in &files {
        let Ok(text) = fs::read_to_string(f) else {
            continue;
        };
        // 只扫生产段（与 size_discipline 同法）：首个 `#[cfg(test)]` 之前。
        let production = text
            .find("#[cfg(test)]")
            .map_or(text.as_str(), |i| &text[..i]);
        hits.extend(violations(
            &f.file_name().unwrap().to_string_lossy(),
            production,
        ));
    }
    assert!(
        hits.is_empty(),
        "以下调用是单行居中文字却用了 scene.text（wrap=true 会让 Center 失效），改 scene.label：\n  {}",
        hits.join("\n  ")
    );
}
