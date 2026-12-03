// clipboard.rs —— 剪贴板 / 主选区的 MIME、uri-list 与多格式数据（tp-b1 / tp-b1b）。
//
// 三件事都在这里、都是纯逻辑（便于单测；真正的协议读写在 platform.rs）：
// 1. **写出格式**：文本一份 UTF-8 数据同时标五种 MIME —— 老 X11 程序（经 Xwayland）只认
//    `UTF8_STRING` / `TEXT` / `STRING`，只提供 `text/plain;charset=utf-8` 时它们看不到内容
//    （参 reports/tp-b1.md §5 未做项）。
// 2. **读入格式**：`text/uri-list` 按 RFC 2483 解析（CRLF 分隔、`#` 整行注释、空行忽略）。
// 3. **图片**：`image/png` 原始字节透传，不解码（不新增依赖，tp-b1b 任务书 §做什么-3）。
//
// 数据包 [`ClipboardData`] 是 MIME → 原始字节的载体：写侧原样 offer、读侧原样交回，
// 文本也只是其中一种呈现。

/// 写出文本时同时提供的五种 MIME（顺序即优先级）。
///
/// 前两种是现代约定；`UTF8_STRING` 是 X11 事实标准；`TEXT` / `STRING` 是
/// 更老的 Latin-1 原子——内容仍是 UTF-8，只为让老程序认得「有文本可读」。
pub const TEXT_MIMES: [&str; 5] = [
    "text/plain;charset=utf-8",
    "UTF8_STRING",
    "text/plain",
    "TEXT",
    "STRING",
];

/// 图片 MIME（本切片只透传 PNG 原始字节）。
pub const IMAGE_MIMES: [&str; 1] = ["image/png"];

/// `text/uri-list` 的 MIME（RFC 2483）。
pub const URI_LIST_MIME: &str = "text/uri-list";

/// 一份可放进剪贴板 / 主选区的多格式数据：MIME → 原始字节。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ClipboardData {
    entries: Vec<(String, Vec<u8>)>,
}

impl ClipboardData {
    /// 空数据包（外壳据此判定「没有可 offer 的格式」）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 追加一种格式。重复 MIME 时后者覆盖前者，保持首次出现的位置。
    pub fn with(mut self, mime: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        let mime = mime.into();
        let bytes = bytes.into();
        if let Some(slot) = self
            .entries
            .iter_mut()
            .find(|(m, _)| m.eq_ignore_ascii_case(&mime))
        {
            slot.1 = bytes;
        } else {
            self.entries.push((mime, bytes));
        }
        self
    }

    /// 文本：同一份 UTF-8 字节标五种 MIME（[`TEXT_MIMES`]）。
    pub fn text(text: impl AsRef<str>) -> Self {
        let bytes = text.as_ref().as_bytes().to_vec();
        let mut data = Self::new();
        for mime in TEXT_MIMES {
            data = data.with(mime, bytes.clone());
        }
        data
    }

    /// 图片：`image/png` 原始字节（不解码）。
    pub fn image_png(bytes: impl Into<Vec<u8>>) -> Self {
        Self::new().with(IMAGE_MIMES[0], bytes)
    }

    /// 要 offer 的 MIME 列表（保持追加顺序）。
    pub fn mimes(&self) -> Vec<String> {
        self.entries.iter().map(|(m, _)| m.clone()).collect()
    }

    /// 按 MIME 取字节（大小写不敏感）。
    pub fn get(&self, mime: &str) -> Option<&[u8]> {
        self.entries
            .iter()
            .find(|(m, _)| m.eq_ignore_ascii_case(mime))
            .map(|(_, b)| b.as_slice())
    }

    /// `text/plain;charset=utf-8`（或首选文本 MIME）里的文本；非文本数据包 → None。
    pub fn text_utf8(&self) -> Option<&str> {
        let bytes = TEXT_MIMES.iter().find_map(|m| self.get(m))?;
        std::str::from_utf8(bytes).ok()
    }

    /// 是否没有可 offer 的格式。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// 解析 `text/uri-list`（RFC 2483）。
///
/// 规则：行以 CRLF 分隔（容忍裸 LF / CR），`#` 开头的整行是注释，空行忽略。
/// 返回 URI 字符串按出现顺序；不做百分号解码、不校验 scheme（消费方按需判定）。
pub fn parse_uri_list(bytes: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    let mut uris = Vec::new();
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line).trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        uris.push(line.to_string());
    }
    uris
}

/// 从 offer 的 mime 列表里挑一个文本 mime。没有文本类型 → None。
///
/// 优先级：`text/plain;charset=utf-8`（两种大小写）→ `UTF8_STRING`（X11 事实标准）
/// → `text/plain` → `TEXT` / `STRING`（老 X11 原子）→ 任意 `text/plain*`。
pub(crate) fn pick_text_mime(mimes: &[String]) -> Option<String> {
    const PREFERRED: [&str; 5] = [
        "text/plain;charset=utf-8",
        "text/plain;charset=UTF-8",
        "UTF8_STRING",
        "text/plain",
        "STRING",
    ];
    for want in PREFERRED {
        if let Some(m) = mimes.iter().find(|m| m.eq_ignore_ascii_case(want)) {
            return Some(m.clone());
        }
    }
    if let Some(m) = mimes.iter().find(|m| m.eq_ignore_ascii_case("TEXT")) {
        return Some(m.clone());
    }
    mimes
        .iter()
        .find(|m| m.to_ascii_lowercase().starts_with("text/plain"))
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn prefers_utf8_then_plain() {
        assert_eq!(
            pick_text_mime(&v(&["text/plain", "text/plain;charset=utf-8"])),
            Some("text/plain;charset=utf-8".into())
        );
        assert_eq!(
            pick_text_mime(&v(&["UTF8_STRING", "STRING"])),
            Some("UTF8_STRING".into())
        );
        assert_eq!(pick_text_mime(&v(&["text/plain"])), Some("text/plain".into()));
    }

    #[test]
    fn falls_back_to_any_plain_text_and_ignores_binary() {
        assert_eq!(
            pick_text_mime(&v(&["text/plain;charset=iso-8859-1"])),
            Some("text/plain;charset=iso-8859-1".into())
        );
        assert_eq!(
            pick_text_mime(&v(&["image/png", "application/octet-stream"])),
            None
        );
    }

    /// 老 X11 程序只报 `TEXT` 时也要能读到（tp-b1b 的核心回归点：原先没有这一档）。
    #[test]
    fn x11_text_atom_is_accepted() {
        assert_eq!(pick_text_mime(&v(&["TEXT"])), Some("TEXT".into()));
        assert_eq!(
            pick_text_mime(&v(&["STRING", "text/plain"])),
            Some("text/plain".into())
        );
        assert_eq!(pick_text_mime(&v(&["STRING"])), Some("STRING".into()));
    }

    /// 写出文本必须同时 offer 五种 MIME，且同一份 UTF-8 数据。
    #[test]
    fn text_payload_offers_all_compat_mimes() {
        let data = ClipboardData::text("Kanesumi 剪贴板");
        assert_eq!(data.mimes(), TEXT_MIMES.map(str::to_string).to_vec());
        for mime in TEXT_MIMES {
            assert_eq!(data.get(mime), Some("Kanesumi 剪贴板".as_bytes()));
        }
        assert_eq!(data.text_utf8(), Some("Kanesumi 剪贴板"));
    }

    #[test]
    fn uri_list_ignores_comments_and_blank_lines() {
        let input = b"# copied from Nautilus\r\nfile:///etc/hosts\r\n\r\nfile:///home/rain/a%20b\r\n";
        assert_eq!(
            parse_uri_list(input),
            vec!["file:///etc/hosts".to_string(), "file:///home/rain/a%20b".to_string()]
        );
        // 纯注释 / 空内容 → 空列表（不是「一个空 URI」）。
        assert!(parse_uri_list(b"# only a comment\r\n\r\n").is_empty());
        assert!(parse_uri_list(b"").is_empty());
    }

    #[test]
    fn uri_list_tolerates_bare_lf() {
        assert_eq!(
            parse_uri_list(b"file:///a\nfile:///b"),
            vec!["file:///a".to_string(), "file:///b".to_string()]
        );
    }

    /// 图片字节往返：写进数据包的原始字节，按 MIME 取回必须逐字节一致。
    #[test]
    fn png_bytes_round_trip() {
        let png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0xff];
        let data = ClipboardData::image_png(png.clone());
        assert_eq!(data.mimes(), vec!["image/png".to_string()]);
        assert_eq!(data.get("image/png"), Some(png.as_slice()));
        // 大小写不敏感取回（合成器 / 应用报 MIME 的大小写不统一）。
        assert_eq!(data.get("IMAGE/PNG"), Some(png.as_slice()));
        assert_eq!(data.text_utf8(), None);
    }

    #[test]
    fn duplicate_mime_keeps_position_and_latest_bytes() {
        let data = ClipboardData::new()
            .with("image/png", vec![1])
            .with("text/plain", b"a".to_vec())
            .with("image/png", vec![2]);
        assert_eq!(data.mimes(), vec!["image/png".to_string(), "text/plain".to_string()]);
        assert_eq!(data.get("image/png"), Some([2u8].as_slice()));
    }
}
