// portal —— xdg-desktop-portal 的文件选择与打开 URI（tp-b6 / tp-b6b）。
//
// 只定义跨平台的入参 / 结果类型；真正的 D-Bus 调用在 Linux 后端。
// 规范：`org.freedesktop.portal.FileChooser` / `org.freedesktop.portal.OpenURI`
// （xdg-desktop-portal 接口版本 1，本机 `/usr/share/dbus-1/interfaces/`）。
//
// 父窗口（tp-b6b）：门户只认 `wayland:<handle>`，handle 必须由主表面经
// `zxdg_exporter_v2` 导出。导出方是外壳（它握着 Wayland 连接），而请求方是应用
// 手里的 `Platform`，两者不在同一条调用链上 —— 故用进程级默认值传递，同
// `settings_store::event_sink` 的先例（一个进程只有一个主表面与一个平台服务）。

use std::sync::Mutex;

/// 文件过滤器：glob 与 MIME 二选一或并存。portal 的线上结构是 `a(sa(us))`，
/// 其中 `u`：0 = glob，1 = MIME。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct FileFilter {
    pub name: String,
    pub globs: Vec<String>,
    pub mime_types: Vec<String>,
}

impl FileFilter {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), ..Self::default() }
    }

    pub fn with_glob(mut self, glob: impl Into<String>) -> Self {
        self.globs.push(glob.into());
        self
    }

    pub fn with_mime(mut self, mime: impl Into<String>) -> Self {
        self.mime_types.push(mime.into());
        self
    }

    /// portal 的 `(sa(us))` 结构（不含外层数组）。
    pub(crate) fn entries(&self) -> (String, Vec<(u32, String)>) {
        let mut rules = Vec::with_capacity(self.globs.len() + self.mime_types.len());
        rules.extend(self.globs.iter().map(|g| (0u32, g.clone())));
        rules.extend(self.mime_types.iter().map(|m| (1u32, m.clone())));
        (self.name.clone(), rules)
    }

    /// 有没有匹配规则。只有名字、没有 glob / MIME 的过滤器对门户是**非法**的：
    /// KDE 后端直接回 `InvalidArgument: invalid filter`，整个对话框都打不开（tp-b6b 实测）。
    pub(crate) fn has_rules(&self) -> bool {
        !self.globs.is_empty() || !self.mime_types.is_empty()
    }
}

/// 打开 / 保存对话框选项。`#[non_exhaustive]` + `Default` + 链式构造。
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
pub struct FileDialogOptions {
    pub title: Option<String>,
    pub accept_label: Option<String>,
    pub filters: Vec<FileFilter>,
    /// 当前选中的过滤器（portal `current_filter`）。
    pub current_filter: Option<FileFilter>,
    pub multiple: bool,
    pub directory: bool,
    /// 初始目录。portal `current_folder` 是文件系统路径的 `ay`（NUL 结尾）；
    /// 这里可给裸路径或 `file://` URI，后端经 [`path_bytes`] 统一转字节。
    pub current_folder: Option<String>,
    pub suggested_name: Option<String>,
    /// `wayland:<handle>`；没有 xdg-foreign 导出时为空串。
    pub parent_window: String,
}

impl FileDialogOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn with_accept_label(mut self, label: impl Into<String>) -> Self {
        self.accept_label = Some(label.into());
        self
    }

    pub fn with_filter(mut self, filter: FileFilter) -> Self {
        self.filters.push(filter);
        self
    }

    pub fn with_multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    pub fn with_directory(mut self) -> Self {
        self.directory = true;
        self
    }

    pub fn with_suggested_name(mut self, name: impl Into<String>) -> Self {
        self.suggested_name = Some(name.into());
        self
    }

    /// 初始目录：裸路径或 `file://` URI 都行（后端统一转成 `ay`，参 [`path_bytes`]）。
    pub fn with_current_folder(mut self, folder: impl Into<String>) -> Self {
        self.current_folder = Some(folder.into());
        self
    }

    pub fn with_parent_window(mut self, parent: impl Into<String>) -> Self {
        self.parent_window = parent.into();
        self
    }
}

/// 打开 URI 选项。
#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
pub struct OpenUriOptions {
    pub parent_window: String,
    /// 允许目标应用写回（portal `writable`）。
    pub writable: bool,
    /// 发起方激活令牌（tp-b5b）：被拉起窗口据此取得焦点；空串 = 不带。
    pub activation_token: String,
}

impl OpenUriOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_parent_window(mut self, parent: impl Into<String>) -> Self {
        self.parent_window = parent.into();
        self
    }

    pub fn writable(mut self) -> Self {
        self.writable = true;
        self
    }

    pub fn with_activation_token(mut self, token: impl Into<String>) -> Self {
        self.activation_token = token.into();
        self
    }
}

// ── 父窗口（tp-b6b）──────────────────────────────────────────────────────────

/// 进程默认的父窗口标识（`wayland:<handle>`）。外壳经 xdg-foreign 导出主表面后写入；
/// 请求方显式给了 [`FileDialogOptions::with_parent_window`] 时以调用方为准。
static DEFAULT_PARENT_WINDOW: Mutex<Option<String>> = Mutex::new(None);

/// 设置进程默认父窗口。空串等同于清除（合成器不支持 xdg-foreign 时外壳不调用，
/// 缺省就是空串：门户照常可用，只是对话框不挂在应用窗口上）。
///
/// 外壳注入点，应用不应调用（`#[doc(hidden)]`：应用只通过
/// [`FileDialogOptions::with_parent_window`] 显式指定父窗口）。
#[doc(hidden)]
pub fn set_default_parent_window(parent: impl Into<String>) {
    let parent = parent.into();
    let value = (!parent.is_empty()).then_some(parent);
    match DEFAULT_PARENT_WINDOW.lock() {
        Ok(mut slot) => *slot = value,
        Err(poisoned) => *poisoned.into_inner() = value,
    }
}

/// 清除进程默认父窗口（主表面消失 / 退出导出时用）。
///
/// 外壳注入点，应用不应调用（`#[doc(hidden)]`：与 `set_default_parent_window` 成对）。
#[doc(hidden)]
pub fn clear_default_parent_window() {
    match DEFAULT_PARENT_WINDOW.lock() {
        Ok(mut slot) => *slot = None,
        Err(poisoned) => *poisoned.into_inner() = None,
    }
}

/// 当前进程默认父窗口；`None` = 未导出（或已清除）。
///
/// 外壳注入点，应用不应调用（`#[doc(hidden)]`：查询进程级外壳状态）。
#[doc(hidden)]
pub fn default_parent_window() -> Option<String> {
    match DEFAULT_PARENT_WINDOW.lock() {
        Ok(slot) => slot.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    }
}

/// 一次请求实际用的父窗口：调用方显式给的优先，其次进程默认，最后空串。
pub(crate) fn resolve_parent_window(explicit: &str) -> String {
    if !explicit.is_empty() {
        return explicit.to_string();
    }
    default_parent_window().unwrap_or_default()
}

// ── current_folder 的线上编码（tp-b6b）──────────────────────────────────────

/// `current_folder` / `current_file` 的线上形态：`ay`，文件系统路径字节 + NUL 结尾。
///
/// 接口文档写的是「与文件系统同一编码的路径」，不是 URI；但调用方手里常有
/// `file://` URI，故这里接受两种写法：`file://` 前缀去掉、百分号转义还原，
/// 裸路径原样取字节。已带 NUL 的输入不重复补（幂等）。
pub(crate) fn path_bytes(path: &str) -> Vec<u8> {
    let raw = match path.strip_prefix("file://") {
        // `file://host/path` 的 host 段不参与路径；本地文件只取第一个 `/` 起。
        Some(rest) => match rest.find('/') {
            Some(index) => &rest[index..],
            None => "",
        },
        None => path,
    };
    let mut bytes = percent_decode(raw);
    if !bytes.contains(&0) {
        bytes.push(0);
    }
    bytes
}

fn percent_decode(input: &str) -> Vec<u8> {
    let raw = input.as_bytes();
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'%'
            && i + 2 < raw.len()
            && let (Some(high), Some(low)) = (hex_digit(raw[i + 1]), hex_digit(raw[i + 2]))
        {
            out.push(high * 16 + low);
            i += 3;
            continue;
        }
        out.push(raw[i]);
        i += 1;
    }
    out
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_entries_encode_glob_and_mime() {
        let f = FileFilter::new("图片").with_glob("*.png").with_mime("image/png");
        let (name, rules) = f.entries();
        assert_eq!(name, "图片");
        assert_eq!(rules, vec![(0, "*.png".into()), (1, "image/png".into())]);
    }

    #[test]
    fn builders_keep_flags() {
        let o = FileDialogOptions::new()
            .with_title("打开")
            .with_multiple()
            .with_directory()
            .with_filter(FileFilter::new("全部"));
        assert!(o.multiple && o.directory);
        assert_eq!(o.filters.len(), 1);
    }

    /// 父窗口优先级：调用方显式给的 > 进程默认（外壳导出）> 空串。
    #[test]
    fn parent_window_prefers_explicit_then_process_default() {
        clear_default_parent_window();
        assert_eq!(resolve_parent_window(""), "");
        assert_eq!(resolve_parent_window("wayland:explicit"), "wayland:explicit");

        set_default_parent_window("wayland:exported");
        assert_eq!(resolve_parent_window(""), "wayland:exported", "缺省时用外壳导出的 handle");
        assert_eq!(
            resolve_parent_window("wayland:explicit"),
            "wayland:explicit",
            "调用方显式给的优先"
        );

        // 空串 = 撤销导出（合成器不支持 xdg-foreign 的情形）。
        set_default_parent_window("");
        assert_eq!(resolve_parent_window(""), "");
        clear_default_parent_window();
    }

    /// `current_folder` 的线上形态：文件系统路径字节 + NUL；`file://` URI 还原成路径。
    #[test]
    fn current_folder_encodes_path_bytes_without_trailing_nul_dup() {
        assert_eq!(path_bytes("/home/rain/图片"), b"/home/rain/\xe5\x9b\xbe\xe7\x89\x87\0");
        assert_eq!(
            path_bytes("file:///home/rain/a%20b"),
            b"/home/rain/a b\0",
            "URI 的百分号转义要还原，否则门户找不到目录"
        );
        assert_eq!(path_bytes("file://localhost/tmp"), b"/tmp\0", "host 段不进路径");
        assert_eq!(path_bytes("/tmp\0"), b"/tmp\0", "已带 NUL 不重复补");
    }
}
