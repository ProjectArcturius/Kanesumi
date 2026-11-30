//! 诊断状态根（tp-a6）：Ether 上保持 `~/.local/state/ether/`，第三方桌面上写
//! `$XDG_STATE_HOME/kanesumi/<app_id>/`。启动时由外壳按 `Capabilities.ether` 决定一次。
//!
//! 为什么用进程级环境变量而不是给每个写点加参数：写日志的 crate 不止 harness
//! （canvas 的字体/解码、dmabuf 探测、render 的管线缓存），它们不依赖 harness，
//! 传参会把一条诊断路径变成公共 API。`KANESUMI_STATE_DIR` 是内部约定，应用不需要读。

use std::path::PathBuf;

/// 当前诊断根。未设置时回退到 Ether 旧路径（兼容启动早期与测试）。
pub(crate) fn dir() -> Option<PathBuf> {
    if let Some(value) = std::env::var_os("KANESUMI_STATE_DIR") {
        return Some(PathBuf::from(value));
    }
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".local/state/ether"))
}

/// 启动时一次：按是否在 Ether 上决定诊断根。必须在字体 / GPU / dmabuf 线程启动前调用。
pub(crate) fn set(app_id: &str, ether: bool) {
    let base = std::env::var_os("XDG_STATE_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state"))
        });
    let Some(base) = base else { return };
    let dir = if ether {
        base.join("ether")
    } else {
        base.join("kanesumi").join(app_id)
    };
    // SAFETY: 启动阶段、字体/GPU/dmabuf 线程尚未创建；本进程没有其他线程读环境。
    // 这是刻意的进程级配置，不是应用可写的公共开关。
    unsafe {
        std::env::set_var("KANESUMI_STATE_DIR", dir);
    }
}
