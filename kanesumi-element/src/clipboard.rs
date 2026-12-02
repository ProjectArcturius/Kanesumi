// clipboard.rs —— 控件 → 宿主的剪贴板动作。
//
// 控件不认识 Wayland / D-Bus：复制时只发一个动作，由 `TreeHost` 拦截并交给外壳写入
// 系统剪贴板（参 tp-b1 契约）。读取方向由宿主经 `Tree::set_clipboard_text` 注入，
// 控件在事件里用 `EventCtx::clipboard_text` 取。

/// 请求把文本写入系统剪贴板。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipboardWrite(pub String);

/// 请求把文本写入主选区（Linux 中键粘贴）。宿主未支持时静默忽略。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrimarySelectionWrite(pub String);
