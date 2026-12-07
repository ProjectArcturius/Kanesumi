//! Kanesumi（矩隅）· 平台无关渲染基座
//!
//! **实现 crate：供 `kanesumi-harness` 使用，不面向应用，无 semver 承诺；应用请经 harness 使用。**
//! 用户 2026-12-03 裁定上架但不承诺稳定（修正 12-02 的「不发布」字面）：harness 对 render 是
//! 正式依赖并把 `canvas_v2` 类型重导出到公共面，render 不上架 harness 就发不出去；harness 以
//! `=0.1.0` 精确钉版本。参 `THIRD_PARTY_PLAN.md` §〇-2 第 10 条。
//!
//! 包含 GPU 实例化批渲染画布（CanvasV2）、字形排版（glyph_layout）、
//! CPU 光栅器（CpuRenderer）以及平台无关的 GPU 上下文与几何裁剪工具。

pub mod glyph_layout;
pub mod cpu_raster;
pub mod canvas_v2;
pub mod context;
pub mod util;

pub use glyph_layout::{
    GlyphKey, PlacedGlyph, TextRenderTuning, layout_text_glyphs, layout_text_glyphs_tuned,
};
pub use cpu_raster::CpuRenderer;
pub use canvas_v2::CanvasV2;
pub use canvas_v2 as canvas;
pub use context::{GpuContext, RendererError};
pub use util::{
    choose_present_mode, choose_present_mode_from, damage_clip, gpu_passes_enabled, intersect,
    scissor_rect, GpuSample, GpuTimer,
};
