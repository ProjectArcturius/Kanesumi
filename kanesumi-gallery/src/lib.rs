// Kanesumi Gallery —— 三层测试阶梯的 daily driver（参 Ether-main PLAN.md §4.4）。
//
// 阶段：GalleryApp 实现 App trait（交互 + 动画），Linux 上由 harness 外壳驱动
// （kanesumi_harness::platform::run）。对照 WinUI-Gallery：每页 = 控件展示 + 交互示例。
// 三层阶梯：日常开发（Plasma）→ 集成（Ether 嵌套 winit）→ 验证（TTY/DRM）。

pub mod acrylic_pane;
pub mod app;
pub mod catalog;
pub mod demo;
pub mod env;
pub mod frame;
mod gallery_acrylic;
pub mod page;
pub mod pages;
pub mod shell;
pub mod source;

/// Gallery 目录文案域（源语言 zh-CN；其余语言 dg-1 未翻译）。
pub const GALLERY: kanesumi_i18n::Domain = kanesumi_i18n::domain!("gallery", "i18n");

pub use app::GalleryApp;
pub use shell::GalleryV2;
pub use demo::{command_summary, render_demo_scene};
pub use pages::{GalleryPage, PaletteEntry, page_tree, palette};
