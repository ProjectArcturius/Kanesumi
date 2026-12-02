// portal —— xdg-desktop-portal 的文件选择与打开 URI（tp-b6）。
//
// 只定义跨平台的入参 / 结果类型；真正的 D-Bus 调用在 Linux 后端。
// 规范：`org.freedesktop.portal.FileChooser` / `org.freedesktop.portal.OpenURI`
// （xdg-desktop-portal 接口版本 1，本机 `/usr/share/dbus-1/interfaces/`）。

/// 文件过滤器：glob 与 MIME 二选一或并存。portal 的线上结构是 `a(sa(us))`，
/// 其中 `u`：0 = glob，1 = MIME。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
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
    /// URI（`file:///…`）；portal `current_folder` 是 `ay`，后端负责转字节。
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
}
