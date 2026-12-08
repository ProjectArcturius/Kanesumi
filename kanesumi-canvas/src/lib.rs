// Kanesumi（矩隅）· 2D 图形层 —— 对应 UWP Win2D（参 Ether-main PLAN.md §6.1）。
//
// 2026-08-10 拆分判定（触发条件 = harness wgpu 外壳落地）：渲染命令模型（`Scene`）与
// 字体度量（`TextEngine`）从 `kanesumi-core` 迁入本 crate。core 回归纯运行时
// （tokens / 主题 / 排版 / 几何）；本 crate 消费 core 并产出绘制命令。
// 依赖方向：core ← canvas ← controls/harness/gallery。

pub mod acrylic;
// 内部模块，不属公共契约：分配统计。渲染层（`kanesumi-render`）读取记录，故仅文档隐藏。
#[doc(hidden)]
pub mod census;
pub mod decode;
pub mod elevation;
// 内部模块，不属公共契约：字体索引缓存。harness 集成测试读写索引，故仅文档隐藏。
#[doc(hidden)]
pub mod font_index;
pub mod geometry;
pub mod glyph;
pub mod glyph_layout;
pub mod icon;
pub mod icons;
pub mod layout;
pub mod scale;
pub mod reveal;
pub mod rich_text;
pub mod scene;
pub mod text;
mod word_wrap;

pub use word_wrap::wrap_words_with_width;

pub use geometry::{
    ROUNDED_SEGS, Triangle, rounded_rect_polygon, triangulate_arc, triangulate_fill,
    triangulate_stroke,
};
pub use acrylic::{Acrylic, backdrop};
pub use decode::{DecodeKey, DecodeOutput, DecodeService, DecodeStats, Job, Peek};
pub use elevation::Elevation;
pub use reveal::{RevealLight, Spotlight};
pub use icon::{Icon, ImageKind, rasterize_image, rasterize_image_bytes, rasterize_png, rasterize_svg};
pub use scale::{set_surface_scale, surface_scale};
pub use layout::{
    Constraints, CrossAlign, LaidKind, LaidNode, LaidTree, LayoutLeaf, LayoutNode, layout,
};
pub use rich_text::{
    RichBackground, RichGlyph, RichLinkSpan, RichStrikeout, RichTextLayout, RichTextMetrics,
    RichUnderline, layout_rich_text, measure_rich_text,
};
pub use scene::{Scene, SceneCommand, TextAlign, TextRun, commands_bounds};
pub use text::{
    FontStyle, Line, LineBox, ShapedGlyph, TextEngine, TextLayout, TextLayoutOptions,
    TextLineGeometry, TextLoadError, TextOverflow,
};
/// 再导出 rustybuzz 自带的 ttf-parser：依赖方（如 `ether-font-index` 读回对拍）
/// 无需新增外部依赖即可独立复核覆盖判定。零实现代码。
pub use rustybuzz::ttf_parser;
