// Kanesumi Gallery —— 三层测试阶梯的 daily driver（参 Ether-main PLAN.md §4.4）。
//
// GalleryV2（`TreeApp` + 元素树）是唯一外壳；旧即时模式 `App` 已随 dg-3b 退役。
// 对照 WinUI-Gallery：每页 = 控件展示 + 交互示例。
// 三层阶梯：日常开发（Plasma）→ 集成（Ether 嵌套 winit）→ 验证（TTY/DRM）。

pub mod body;
pub mod cards;
pub mod catalog;
pub mod demo;
pub mod drive;
pub mod env;
pub mod frame;
pub mod page;
pub mod pages;
pub mod prefetch;
pub mod rail;
pub mod rail_data;
pub mod search;
pub mod shell;
pub mod source;
// Gallery 内的换行容器兜底（dg-8：元素树暂无 wrap 语义，不为做页新增库控件）。
mod wrap;

/// Gallery 目录文案域（源语言 zh-CN；其余语言 dg-1 未翻译）。
pub const GALLERY: kanesumi_i18n::Domain = kanesumi_i18n::domain!("gallery", "i18n");

pub use demo::{command_summary, render_demo_scene};
pub use shell::GalleryV2;
