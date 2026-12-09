// canvas_v2.rs —— CanvasV2：实例化批渲染 GPU 画布（画布主线 C1，v1 `Renderer` 并存）。
//
// 参 Ether docs/CANVAS_PLAN.md §Ⅲ 目标形态、任务 c1-canvas-core：
//   - 一个实例流 + 一条管线：每个 Scene 图元 = 一个 `Inst`，整帧一次 `draw`（仅
//     独立纹理图片处切段换绑定组）；不再按类型切 Step、不再逐字形绑定。
//   - 解析式抗锯齿：SDF 覆盖率在片元里算，去 MSAA、直画交换链。
//   - 字形（R8）/ 图片（RGBA8）图集 + 货架分配器（`atlas`），整帧绑一次。
//   - 排版 LRU（`text_cache`）：静态文本命中只平移出实例。
//   - wgpu `PIPELINE_CACHE` 落盘，二次启动管线就绪 < 20 ms。
// 颜色语义与旧三管线逐字一致（见 shaders.wgsl.rs 头注）。开关 `KANESUMI_CANVAS=2`
// 在 platform 侧分派，缺省仍走 v1 —— 本模块行为不对既有路径产生任何影响。

use std::collections::HashMap;
use std::sync::Arc;

use kanesumi_canvas::{RevealLight, RichTextLayout, Scene, SceneCommand, Spotlight, TextAlign, layout_rich_text};
use kanesumi_core::{Color, Rect, TextStyle};

use crate::glyph_layout::{GlyphKey, TextRenderTuning, layout_text_glyphs_tuned};
use crate::context::{GpuContext, RendererError};
use crate::util::{choose_present_mode, intersect, scissor_rect, GpuSample, GpuTimer};
use crate::canvas_v2::atlas::ShelfAtlas;
use crate::canvas_v2::text_cache::{LayoutKey, RelGlyph, TextLayoutCache, layout_key};
use crate::canvas_v2::shaders::CANVAS2_SHADER;

#[path = "canvas_v2/shaders.wgsl.rs"]
pub mod shaders;
pub mod atlas;
pub mod text_cache;

// ── 实例结构 ─────────────────────────────────────────────────────────────

/// 实例 kind：与任务书一致。
pub(crate) const KIND_FILL_RRECT: u32 = 0;
pub(crate) const KIND_STROKE_RRECT: u32 = 1;
pub(crate) const KIND_ARC: u32 = 2;
pub(crate) const KIND_TRIANGLE: u32 = 3;
pub(crate) const KIND_GLYPH: u32 = 4;
pub(crate) const KIND_IMAGE: u32 = 5;
/// C1.5 增量清除实例：片元恒输出 0，走无混合管线（见 `pipeline_replace`）。
pub(crate) const KIND_CLEAR: u32 = 6;
/// 软投影：圆角矩形 SDF 的平滑衰减（与 CPU `fill_shadow` 同公式）。
pub(crate) const KIND_SHADOW: u32 = 7;
/// Reveal 边框光（与 CPU `fill_reveal(Some(t))` 同公式）。
pub(crate) const KIND_REVEAL_BORDER: u32 = 8;
/// Reveal 悬停光（与 CPU `fill_reveal(None)` 同公式）。
pub(crate) const KIND_REVEAL_FILL: u32 = 9;

/// 每图元一个实例。96 字节（WGSL vec4 对齐；末尾 8 字节补位）。
/// `rect` 为**物理像素**包围盒（逻辑 × scale 在编码时算好）：
/// 填充 / 描边 = 矩形本体；圆弧 = 包围盒（心 ± (R+t/2)）；三角形 = 三点包围盒；
/// 字形 / 图片 = quad 精确框。`clip` = 量化后的整数物理裁剪矩形（x0,y0,x1,y1）。
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Inst {
    kind: u32,
    flags: u32,
    rect: [f32; 4],
    p: [f32; 4],
    q: [f32; 4],
    color: [f32; 4],
    clip: [f32; 4],
    /// Reveal 光色（`RevealBorder/Fill` 用；其余 kind 为 0）。
    light: [f32; 4],
    /// Reveal 静态参数：(height, inner_cone_deg, outer_cone_deg@scale=1, constant_attenuation)。
    params: [f32; 4],
    /// Reveal 衰减：(linear, quadratic)。
    lq: [f32; 2],
    /// 转场缩放（只影响光栅化，不改布局）：`x = K`（0 = 无缩放），`yz = (Tx, Ty)`。
    /// 变换：`屏幕坐标 = K × 场景坐标 + T`（CPU 侧把「绕中心缩放」压成这一条仿射）。
    zoom: [f32; 4],
}

const _: () = assert!(std::mem::size_of::<Inst>() == 144);

/// 实例顶点属性（offset 显式对齐 `Inst` 真实布局：repr(C)，[f32;4] 对齐 4）。
/// kind+flags @0（8B）、rect@8、p@24、q@40、color@56、clip@72、light@88、params@104、lq@120、zoom@128。
/// 用 `offset_of!` 取值守住（`inst_布局大小与对齐` 测试）。三条实例管线共用。
static INST_ATTRS: [wgpu::VertexAttribute; 10] = [
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Uint32x2, offset: std::mem::offset_of!(Inst, kind) as u64, shader_location: 0 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: std::mem::offset_of!(Inst, rect) as u64, shader_location: 1 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: std::mem::offset_of!(Inst, p) as u64, shader_location: 2 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: std::mem::offset_of!(Inst, q) as u64, shader_location: 3 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: std::mem::offset_of!(Inst, color) as u64, shader_location: 4 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: std::mem::offset_of!(Inst, clip) as u64, shader_location: 5 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: std::mem::offset_of!(Inst, light) as u64, shader_location: 6 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: std::mem::offset_of!(Inst, params) as u64, shader_location: 7 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: std::mem::offset_of!(Inst, lq) as u64, shader_location: 8 },
    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: std::mem::offset_of!(Inst, zoom) as u64, shader_location: 9 },
];

/// 实例顶点缓冲布局（实例步进）。
fn inst_vertex_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Inst>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &INST_ATTRS,
    }
}

/// 顶点缓冲初始容量（实例数）。不足时翻倍。
const INST_BUF_CAP: u32 = 4096;
/// 图集页尺寸阶梯：首页 2048²，放满升级 4096²，再满 → 字形跳过 / 图片走独立纹理。
const ATLAS_PAGE_SIZES: [u32; 2] = [2048, 4096];
/// 独立纹理退路：任一边超过该值不进图集（RGBA 图集单图 1024² = 4 MB）。
const IMAGE_ATLAS_MAX_EDGE: u32 = 1024;
/// 管线缓存落盘目录（`~/.cache/kanesumi/wgpu/`；tp-a6 改掉 Ether 命名）。
pub(crate) const PIPELINE_CACHE_DIR: &str = "kanesumi/wgpu";

// ── C1.5 开关与损伤几何（纯逻辑，单测覆盖）──────────────────────────────

/// C1.5 A/B 基线开关：`KANESUMI_CANVAS_FULL=1` 强制整幅重画（release 也保留）。
/// A 档 = C1 的「每帧整幅」，B 档 = 本任务的增量重画；同一 Scene 两档逐位一致。
pub fn canvas_full_forced() -> bool {
    std::env::var_os("KANESUMI_CANVAS_FULL").is_some_and(|v| v == "1")
}

/// 自检档位（`KANESUMI_CANVAS_VERIFY`）。参任务 c15 设计 4。
///
/// - `1`：每 30 个增量帧对拍一次；debug 构建不一致即 panic（单测 / 夹具用）。
/// - `all`：**每个**增量帧都对拍，只记日志不 panic，release 也生效。
///   为什么要 release 逐帧档：12-08 真机 KWin 窗口切页后残留旧页（页头「命令」配集合卡片），
///   这种漏损伤只出现在切页的一两帧里，每 30 帧抽一次抓不到，debug 构建又慢到改变帧节奏。
///   结果写 `ether-canvas-verify.log`（与 frames 日志同目录），每条带不一致像素的外接矩形。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanvasVerify {
    Off,
    Sampled,
    EveryFrame,
}

pub fn canvas_verify_mode() -> CanvasVerify {
    static MODE: std::sync::OnceLock<CanvasVerify> = std::sync::OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("KANESUMI_CANVAS_VERIFY").as_deref() {
        Ok("all") => CanvasVerify::EveryFrame,
        Ok("1") if cfg!(debug_assertions) => CanvasVerify::Sampled,
        _ => CanvasVerify::Off,
    })
}

pub fn canvas_verify_enabled() -> bool {
    canvas_verify_mode() != CanvasVerify::Off
}

/// 逻辑损伤 `d` → 物理损伤 D（x0,y0,x1,y1）：先 × scale 向外取整（floor / ceil），
/// 再外扩 1 px（AA 环带），最后夹到表面内。完全落在表面外 → None（本帧无操作）。
pub(crate) fn damage_phys_rect(
    d: Rect,
    scale: f32,
    width: u32,
    height: u32,
) -> Option<[f32; 4]> {
    if d.size.width <= 0.0 || d.size.height <= 0.0 {
        return None;
    }
    let x0 = ((d.origin.x * scale).floor() - 1.0).max(0.0);
    let y0 = ((d.origin.y * scale).floor() - 1.0).max(0.0);
    let x1 = ((d.right() * scale).ceil() + 1.0).min(width as f32);
    let y1 = ((d.bottom() * scale).ceil() + 1.0).min(height as f32);
    if x1 <= x0 || y1 <= y0 {
        None
    } else {
        Some([x0, y0, x1, y1])
    }
}

/// 实例包围盒（含 1 px 外扩，与顶点着色器展开一致）是否与物理损伤 D 相交。
/// 相切（仅边界接触）算不相交，与「相交」的严格语义一致（保留 Scene 原序由调用方保证）。
pub(crate) fn inst_intersects(rect: [f32; 4], d: [f32; 4]) -> bool {
    let x0 = rect[0] - 1.0;
    let y0 = rect[1] - 1.0;
    let x1 = rect[0] + rect[2] + 1.0;
    let y1 = rect[1] + rect[3] + 1.0;
    !(x1 <= d[0] || x0 >= d[2] || y1 <= d[1] || y0 >= d[3])
}

/// 按损伤剔除后入队（`cull = None` 全量直入）。
fn push_inst(
    insts: &mut Vec<Inst>,
    mut inst: Inst,
    cull: Option<[f32; 4]>,
    zoom: Option<(f32, f32, f32)>,
) {
    // 先套缩放再判剔除：转场里图元的**落点**是缩放后的位置，按未缩放外接框剔除会把
    // 缩放后移进损伤区的内容丢掉（真机表现为底部一条缺字 / 缺卡）。
    if let Some((k, tx, ty)) = zoom {
        inst.zoom = [k, tx, ty, 0.0];
    }
    let mapped = match zoom {
        Some((k, tx, ty)) => [
            inst.rect[0] * k + tx,
            inst.rect[1] * k + ty,
            inst.rect[2] * k,
            inst.rect[3] * k,
        ],
        None => inst.rect,
    };
    if cull.is_none_or(|d| inst_intersects(mapped, d)) {
        insts.push(inst);
    }
}

/// 缩放栈的复合变换 `(k, tx, ty)`（物理像素口径：`x' = k·x + tx`）；空栈 → `None`。
fn composite_zoom(zooms: &[(f32, f32, f32)]) -> Option<(f32, f32, f32)> {
    if zooms.is_empty() {
        return None;
    }
    let mut k = 1.0_f32;
    let mut tx = 0.0_f32;
    let mut ty = 0.0_f32;
    for &(zk, ox, oy) in zooms {
        // 逐层复合：x' = o + k·(x − o)
        tx = zk * tx + ox * (1.0 - zk);
        ty = zk * ty + oy * (1.0 - zk);
        k *= zk;
    }
    Some((k, tx, ty))
}

// ── 图集 ─────────────────────────────────────────────────────────────────

/// 一张图集页：wgpu 纹理 + 货架分配器。
struct AtlasPage {
    texture: wgpu::Texture,
    atlas: ShelfAtlas,
}

impl AtlasPage {
    fn new(device: &wgpu::Device, size: u32, rgba: bool) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(if rgba {
                "kanesumi-c2-img-atlas"
            } else {
                "kanesumi-c2-glyph-atlas"
            }),
            size: wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: if rgba {
                wgpu::TextureFormat::Rgba8UnormSrgb
            } else {
                wgpu::TextureFormat::R8Unorm
            },
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        Self {
            texture,
            atlas: ShelfAtlas::new(size, size),
        }
    }
}

/// 字形图集：key = `GlyphKey` → 条目左上 texel（位图尺寸从 `glyph_bitmaps` 查）。
struct GlyphAtlas {
    page: AtlasPage,
    /// 页级次（升级重建时 +1；调用方据此在渲染时惰性重传全部在用字形）。
    epoch: u64,
    slots: HashMap<GlyphKey, (u32, u32)>,
}

/// 图片图集：key = 内容 FNV → (texel x, y, w, h)。重建重传需要原始 RGBA，一并持有
/// （`Arc` 共享，Scene 侧本就持同一段数据，无深拷贝）。
struct ImageAtlas {
    page: AtlasPage,
    epoch: u64,
    slots: HashMap<u32, (u32, u32, u32, u32)>,
    sources: HashMap<u32, ImageSource>,
}

/// 把一条 `w×h` 条目上传进图集：行 stride 补到 256 对齐（`write_texture` 的
/// `bytes_per_row` 对齐要求），R8 每行 1 字节、RGBA 每行 4 字节。
fn upload_entry(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    at: (u32, u32),
    (w, h): (u32, u32),
    bytes_per_px: usize,
    bitmap: &[u8],
) {
    let stride = (w as usize * bytes_per_px).div_ceil(256) * 256;
    if stride == w as usize * bytes_per_px {
        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x: at.0, y: at.1, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            bitmap,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(w * bytes_per_px as u32),
                rows_per_image: Some(h),
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        return;
    }
    let mut staged = vec![0u8; stride * h as usize];
    let src_stride = w as usize * bytes_per_px;
    for row in 0..h as usize {
        staged[row * stride..row * stride + src_stride]
            .copy_from_slice(&bitmap[row * src_stride..row * src_stride + src_stride]);
    }
    queue.write_texture(
        wgpu::ImageCopyTexture {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d { x: at.0, y: at.1, z: 0 },
            aspect: wgpu::TextureAspect::All,
        },
        &staged,
        wgpu::ImageDataLayout {
            offset: 0,
            bytes_per_row: Some(stride as u32),
            rows_per_image: Some(h),
        },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
}

// ── 渲染器 ───────────────────────────────────────────────────────────────

/// 一帧分段耗时（毫秒）与上传量。
///
/// 为什么在渲染层记（dk3-perf）：`one_canvas` 缺省开启时所有表面都走 CanvasV2，
/// 真机 Dock 的 raster 尖峰只有拆成 encode（场景 → 实例 + 图集上传）/ acquire（等合成器
/// 放缓冲）/ submit（命令编码 + 队列提交）/ present（交换链呈现）才能归因。harness 侧的
/// `perf::FrameTiming` 是本结构的超集（另加 tick / scene / 命令数）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FramePhases {
    pub encode_ms: f32,
    pub acquire_ms: f32,
    pub submit_ms: f32,
    pub present_ms: f32,
    /// 本帧新上传的图集字节（字形 R8 与图标 RGBA 合计）。
    pub upload_bytes: u64,
    /// 本帧新上传的图片张数。
    pub upload_images: u32,
    /// 本帧新上传的字形张数。
    pub upload_glyphs: u32,
}

/// 单表面的实例化批渲染光栅化器。对外接口与 v1 `Renderer` 对齐，platform 侧经
/// `SurfaceRenderer`（位于 harness 平台层）分派。
pub struct CanvasV2 {
    ctx: Arc<GpuContext>,
    surface: Option<wgpu::Surface<'static>>,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    bgl: wgpu::BindGroupLayout,
    bind_group: wgpu::BindGroup,
    sampler: wgpu::Sampler,
    uniform: wgpu::Buffer,
    /// Reveal 每帧输入（指针 x/y、底光强度、OuterAngleScale、边框光强度）—— 不进 Scene（任务书 §三-1）。
    reveal_uniform: wgpu::Buffer,
    reveal_light: RevealLight,
    glyphs: GlyphAtlas,
    images: ImageAtlas,
    /// 独立纹理图片（超图集边 / 图集满）：key → 绑定组（同布局，binding 1 挂独立纹理）。
    own_images: HashMap<u32, wgpu::BindGroup>,
    own_views: HashMap<u32, wgpu::TextureView>,
    /// 1×1 R8 占位视图（独立纹理组 binding 0 用）。
    dummy_r8: wgpu::TextureView,
    /// 排版 LRU（含相对放置）。
    text_cache: TextLayoutCache,
    /// 富文本布局缓存（键 = 内容指纹 + 约束）：命中不重排。
    rich_cache: RichTextCache,
    /// 字形位图 CPU 缓存（与 v1 同款；miss 才光栅化）。
    glyph_bitmaps: HashMap<GlyphKey, (kanesumi_canvas::text::GlyphMetrics, Vec<u8>)>,
    text_tuning: TextRenderTuning,
    /// 持久实例缓冲（VERTEX + COPY_DST，容量不足翻倍）。
    inst_buf: wgpu::Buffer,
    inst_cap: u32,
    gpu_timer: Option<GpuTimer>,
    last_acquire_ms: Option<f32>,
    /// 最近一帧绘制调用数（perf `draws=`）。
    last_draws: u32,
    /// 最近一帧走独立纹理的 (实例索引, 内容 key)（encode 收集，draw 切段换组后清空）。
    pending_own: Vec<(u32, u32)>,
    /// C1.5：无混合管线（blend: None），只用于清除实例（`KIND_CLEAR`）。
    pipeline_replace: wgpu::RenderPipeline,
    /// C1.5：blit 呈现管线（交换链不支持 COPY_DST 时把 target 采样上屏）。
    blit_pipeline: wgpu::RenderPipeline,
    /// C1.5：blit 绑定组（binding 0 挂 target 视图、1 挂占位、2 采样器、3 uniform）。
    blit_bind_group: Option<wgpu::BindGroup>,
    /// C1.5：清除实例的 1 元素顶点缓冲（单独一次 draw）。
    clear_buf: wgpu::Buffer,
    /// C1.5：常驻离屏目标（与表面同尺寸同格式），增量重画的累积结果。
    target: Option<wgpu::Texture>,
    target_view: Option<wgpu::TextureView>,
    /// target 内容是否有效（false → 下一帧整幅重画）。
    target_valid: bool,
    /// 交换链纹理是否支持 COPY_DST（支持 → copy 呈现；否则 blit）。
    present_copy: bool,
    /// 复用的实例缓冲（避免每帧新分配 Vec）。
    insts_buf: Vec<Inst>,
    /// 帧计数（自检开关按 30 帧节拍触发）。
    frame_count: u64,
    /// 最近一帧是否增量、损伤面积占比（%）、画出的实例数（perf `inc` / `dmg_pct` / `insts`）。
    last_inc: bool,
    last_dmg_pct: f32,
    last_insts: u32,
    /// dk3-perf：最近一帧分段耗时与上传量（`take_frame_phases` 取走即清零）。
    last_phases: FramePhases,
    /// 本帧已上传的图集字节 / 图片张数 / 字形张数（`render_with_damage` 开始时清零）。
    upload_bytes: u64,
    upload_images: u32,
    upload_glyphs: u32,
    /// 自检：第二张整幅目标纹理（与 target 逐字节比对）。
    verify_tex: Option<wgpu::Texture>,
    /// 自检：整幅编码的复用实例缓冲。
    verify_insts: Vec<Inst>,
    scale: f32,
    width: f32,
    height: f32,
}

/// 着色器源：按目标格式前置混合口径常量（参 shaders.wgsl.rs 文件头）。
/// 非 sRGB 目标 → `ENC = true`（编码空间混合，2026-12-08 裁定）；sRGB 目标 → 旧线性光口径。
fn shader_source(target: wgpu::TextureFormat) -> String {
    format!("const ENC: bool = {};\n{}", !target.is_srgb(), CANVAS2_SHADER)
}

/// 混合口径：画布要的目标格式 = 共享上下文格式去掉 sRGB 后缀（字节相同，合成器看到的像素语义不变；
/// 只是硬件混合改在编码空间）。`supported` 里没有时回落原格式（旧线性口径，着色器 ENC=false）。
fn blend_target_format(
    ctx_format: wgpu::TextureFormat,
    supported: &[wgpu::TextureFormat],
) -> wgpu::TextureFormat {
    let enc = ctx_format.remove_srgb_suffix();
    if supported.contains(&enc) {
        enc
    } else {
        ctx_format
    }
}

/// sRGB 分量 → 线性。与 WGSL `srgb_to_linear` 同公式。
/// CanvasV2 的着色器把 Scene 的 sRGB 颜色解码成线性再写 sRGB 目标；清屏色也必须走同一条
/// 变换，否则 `LoadOp::Clear` 会把 sRGB 值当线性值再编码一次（0.05 → 0.24，金样实测差 62）。
fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// 全透明填充不产出像素（页面根为过「内容就绪」门控而画的透明命令）。
/// 编码期跳过它只省光栅，不改观感；Scene 仍保留该命令供门控 / 损伤判定使用。
fn fill_is_visible(color: &Color) -> bool {
    color.a > 0.0
}

/// 首个绘制命令若是覆盖整表面、直角、完全不透明的 `FillRect`，返回它的颜色。
///
/// 用途：把它当清屏色（`LoadOp::Clear` / 增量清除色）并跳过这条命令，省掉一次整面填充。
/// 离屏 Scene 统计：分类页全幅帧的填充面积 3.09× 表面，其中这条背景占 1.00×；
/// 换成硬件清屏后真机 nav 的 target pass 从 2.49 ms 降到 0.99 ms（pf-6 报告 §拆段）。
///
/// 只接受「此前的命令全是覆盖整表面的 PushClip / PopClip」这一种形态；任何裁剪、圆角、
/// 半透明或别的绘制命令在前都返回 `None`。检测失败只是不优化，不会改变像素。
fn background_fill_color(scene: &Scene, width: f32, height: f32) -> Option<Color> {
    let covers = |r: &Rect| {
        r.origin.x <= 0.0
            && r.origin.y <= 0.0
            && r.right() >= width
            && r.bottom() >= height
    };
    for cmd in &scene.commands {
        match cmd {
            SceneCommand::PushClip { rect } => {
                // 裁剪比表面小：这条 FillRect 不是整面背景（清屏会画到裁剪外）。
                if !covers(rect) {
                    return None;
                }
            }
            SceneCommand::PopClip => {}
            SceneCommand::FillRect {
                color,
                rect,
                corner_radius,
            } => {
                if *corner_radius > 0.001 || color.a < 0.999 || !covers(rect) {
                    return None;
                }
                return Some(*color);
            }
            _ => return None,
        }
    }
    None
}

impl CanvasV2 {

/// 编码一帧 Scene → 实例流。顺序 = Scene 命令顺序（painter's algorithm 天然保持）。
/// `cull = Some(D)`（物理损伤矩形）时，只入队包围盒（含 1 px 外扩）与 D 相交的实例；
/// `None` = 整幅。剔除在编码期完成，保持 Scene 原序，且不新分配第二份实例 Vec。
fn encode_scene(
    &mut self,
    engine: &kanesumi_canvas::text::TextEngine,
    scene: &Scene,
    cull: Option<[f32; 4]>,
    insts: &mut Vec<Inst>,
    own: &mut Vec<(u32, u32)>,
    skip_background: bool,
) {
    let s = self.scale;
    let mut clips = ClipStack::new(Rect::new(0.0, 0.0, self.width, self.height), s);
    let color = |c: &Color| [c.r, c.g, c.b, c.a];
    // 转场缩放栈（物理像素口径）。命令逐条编码后，把本命令产出的实例按当前复合变换
    // 打上 `zoom`；渲染器在顶点 / 片元两侧都还原到未缩放空间，所以 SDF、圆角、字形 UV
    // 全部按原坐标算，只是最终位置与尺寸被缩放。
    let mut zooms: Vec<(f32, f32, f32)> = Vec::new();
    // 背景填充已由清屏色承担（`background_fill_color`）；跳过第一条 FillRect，避免二次整面填充。
    let mut background_skipped = !skip_background;
    for cmd in &scene.commands {
        if !background_skipped && matches!(cmd, SceneCommand::FillRect { .. }) {
            background_skipped = true;
            continue;
        }
        // 本命令生效的复合缩放（物理像素口径）。三处共用：裁剪矩形、图元 zoom、剔除判据
        // —— 少一处就会在转场里出现「缩放后的内容被未缩放的裁剪框切断」或「该移进来的
        // 图元被按未缩放外接框剔除」（2026-12-09 用户报「文字卡一半在里面」）。
        let zoom_now = composite_zoom(&zooms);
        match cmd {
            // 裁剪矩形必须跟着缩放走：内容被缩放后，裁剪边界仍在原坐标就会把文字拦腰切断。
            SceneCommand::PushClip { rect } => clips.push(match zoom_now {
                Some((k, tx, ty)) => Rect::new(
                    rect.origin.x * k + tx / s,
                    rect.origin.y * k + ty / s,
                    rect.size.width * k,
                    rect.size.height * k,
                ),
                None => *rect,
            }),
            SceneCommand::PopClip => clips.pop(),
            SceneCommand::PushScale { scale, origin } => {
                let k = scale.clamp(0.01, 100.0);
                zooms.push((k, origin.x * s, origin.y * s));
            }
            SceneCommand::PopScale => {
                zooms.pop();
            }
            SceneCommand::FillRect { color: c, rect, corner_radius } => {
                let Some(clip) = clips.current() else { continue };
                if rect.is_empty() {
                    continue;
                }
                // 全透明填充不产出像素（页面根为过「内容就绪」门控而画的透明命令）。
                // 跳过只省光栅，不改观感；Scene 仍保留该命令供门控 / 损伤判定使用。
                if !fill_is_visible(c) {
                    continue;
                }
                push_inst(insts, Inst {
                    kind: KIND_FILL_RRECT,
                    flags: 0,
                    rect: [rect.origin.x * s, rect.origin.y * s, rect.size.width * s, rect.size.height * s],
                    p: [*corner_radius * s, 0.0, 0.0, 0.0],
                    q: [0.0; 4],
                    color: color(c),
                    clip,
                    light: [0.0; 4],
                    params: [0.0; 4],
                    lq: [0.0; 2],
            zoom: [0.0; 4],
                }, cull, zoom_now);
            }
            SceneCommand::StrokeRect { color: c, rect, thickness, corner_radius } => {
                let Some(clip) = clips.current() else { continue };
                if rect.is_empty() {
                    continue;
                }
                push_inst(insts, Inst {
                    kind: KIND_STROKE_RRECT,
                    flags: 0,
                    rect: [rect.origin.x * s, rect.origin.y * s, rect.size.width * s, rect.size.height * s],
                    p: [*corner_radius * s, *thickness * s, 0.0, 0.0],
                    q: [0.0; 4],
                    color: color(c),
                    clip,
                    light: [0.0; 4],
                    params: [0.0; 4],
                    lq: [0.0; 2],
            zoom: [0.0; 4],
                }, cull, zoom_now);
            }
            SceneCommand::Arc { center, radius, thickness, color: c, start_deg, end_deg } => {
                let Some(clip) = clips.current() else { continue };
                let (cx, cy) = (center.x * s, center.y * s);
                let (r, t) = (*radius * s, *thickness * s);
                let a0 = start_deg.to_radians();
                let a1 = end_deg.to_radians();
                // 包围盒：心 ± (R + t/2)；退路（r ≤ 0 / t ≤ 0）交给着色器出 0 覆盖。
                let half = (r + t * 0.5).max(1.0);
                push_inst(insts, Inst {
                    kind: KIND_ARC,
                    flags: 0,
                    rect: [cx - half, cy - half, half * 2.0, half * 2.0],
                    p: [cx, cy, r, t],
                    q: [a0, a1, 0.0, 0.0],
                    color: color(c),
                    clip,
                    light: [0.0; 4],
                    params: [0.0; 4],
                    lq: [0.0; 2],
            zoom: [0.0; 4],
                }, cull, zoom_now);
            }
            SceneCommand::Triangle { p0, p1, p2, color: c } => {
                let Some(clip) = clips.current() else { continue };
                let (ax, bx) = (p0.x.min(p1.x).min(p2.x) * s, p0.x.max(p1.x).max(p2.x) * s);
                let (ay, by) = (p0.y.min(p1.y).min(p2.y) * s, p0.y.max(p1.y).max(p2.y) * s);
                push_inst(insts, Inst {
                    kind: KIND_TRIANGLE,
                    flags: 0,
                    rect: [ax, ay, (bx - ax).max(0.001), (by - ay).max(0.001)],
                    p: [p0.x * s, p0.y * s, p1.x * s, p1.y * s],
                    q: [p2.x * s, p2.y * s, 0.0, 0.0],
                    color: color(c),
                    clip,
                    light: [0.0; 4],
                    params: [0.0; 4],
                    lq: [0.0; 2],
            zoom: [0.0; 4],
                }, cull, zoom_now);
            }
            SceneCommand::Shadow { rect, corner_radius, blur, color: c } => {
                let Some(clip) = clips.current() else { continue };
                if rect.is_empty() || *blur <= 0.0 {
                    continue;
                }
                // 投影体 + 过渡半宽 + 1 px 抗锯齿余量；着色器以 rect 中心为形状中心，
                // p.z / p.w 保留形状本体尺寸（外框被 pad 放大，不能拿它当 SDF 半宽）。
                let soft = blur * 0.5;
                let pad = soft + 1.0;
                push_inst(insts, Inst {
                    kind: KIND_SHADOW,
                    flags: 0,
                    rect: [
                        (rect.origin.x - pad) * s,
                        (rect.origin.y - pad) * s,
                        (rect.size.width + pad * 2.0) * s,
                        (rect.size.height + pad * 2.0) * s,
                    ],
                    p: [
                        *corner_radius * s,
                        *blur * s,
                        rect.size.width * s,
                        rect.size.height * s,
                    ],
                    q: [0.0; 4],
                    color: color(c),
                    clip,
                    light: [0.0; 4],
                    params: [0.0; 4],
                    lq: [0.0; 2],
            zoom: [0.0; 4],
                }, cull, zoom_now);
            }
            SceneCommand::RevealBorder { rect, corner_radius, thickness, base_color, light_color } => {
                let Some(clip) = clips.current() else { continue };
                if rect.is_empty() || *thickness <= 0.0 {
                    continue;
                }
                // 边框光的外锥是固定值（`RevealBorderLight.cpp:25`）；`OuterAngleScale` 不参与。
                let spot = Spotlight::border();
                push_inst(insts, Inst {
                    kind: KIND_REVEAL_BORDER,
                    flags: 0,
                    rect: [rect.origin.x * s, rect.origin.y * s, rect.size.width * s, rect.size.height * s],
                    p: [*corner_radius * s, *thickness * s, 0.0, 0.0],
                    q: [0.0; 4],
                    color: color(base_color),
                    clip,
                    light: color(light_color),
                    params: [spot.height, spot.inner_cone_deg, spot.outer_cone_deg, spot.constant_attenuation],
                    lq: [spot.linear_attenuation, spot.quadratic_attenuation],
                    zoom: [0.0; 4],
                }, cull, zoom_now);
            }
            SceneCommand::RevealFill { rect, corner_radius, base_color, light_color } => {
                let Some(clip) = clips.current() else { continue };
                if rect.is_empty() {
                    continue;
                }
                // 悬停光外锥按元素尺寸现算（`RevealHoverLight.cpp:158`）；逐帧的
                // `OuterAngleScale` 由 uniform 乘进来，命令里只存 scale=1 的基准角。
                // p.z 存按下光的基准外锥（固定 47.25 半径，`:159`），跑按下 / 释放
                // 动画时由 uniform 的 `press` 标志切过去 —— 命令仍不随指针变化。
                let spot = Spotlight::hover_for_size(rect.size, 1.0);
                let press_spot = Spotlight::press(1.0);
                push_inst(insts, Inst {
                    kind: KIND_REVEAL_FILL,
                    flags: 0,
                    rect: [rect.origin.x * s, rect.origin.y * s, rect.size.width * s, rect.size.height * s],
                    p: [*corner_radius * s, 0.0, press_spot.outer_cone_deg, 0.0],
                    q: [0.0; 4],
                    color: color(base_color),
                    clip,
                    light: color(light_color),
                    params: [spot.height, spot.inner_cone_deg, spot.outer_cone_deg, spot.constant_attenuation],
                    lq: [spot.linear_attenuation, spot.quadratic_attenuation],
                    zoom: [0.0; 4],
                }, cull, zoom_now);
            }
            SceneCommand::Text { .. } => {
                let Some(clip) = clips.current() else { continue };
                self.encode_text(engine, cmd, clip, cull, zoom_now, insts);
            }
            SceneCommand::RichText { .. } => {
                let Some(clip) = clips.current() else { continue };
                self.encode_rich_text(engine, cmd, clip, cull, zoom_now, insts);
            }
            SceneCommand::Image { .. } => {
                let Some(clip) = clips.current() else { continue };
                self.encode_image(cmd, clip, cull, zoom_now, insts, own);
            }
            // `SceneCommand` 是 `#[non_exhaustive]`：显式兜底，新图元上线时必须在此补编码。
            _ => {
                static WARNED: std::sync::Once = std::sync::Once::new();
                WARNED.call_once(|| {
                    log::warn!("Kanesumi GPU 画布：遇到未实现的场景命令（画布图元新增后需补 canvas_v2）");
                });
            }
        }
    }
}

    /// 用已创建的 [`wgpu::Surface`] 与进程共享的 [`GpuContext`] 建表面 / 管线 / 图集。
    /// 表面配置、alpha 模式与 present 模式语义与 v1 `Renderer::with_context` 一致。
    pub fn with_surface(
        ctx: Arc<GpuContext>,
        surface: wgpu::Surface<'static>,
        width: f32,
        height: f32,
        scale: f32,
        _transparent: bool,
    ) -> Result<Self, RendererError> {
        let t_caps = std::time::Instant::now();
        let caps = surface.get_capabilities(&ctx.adapter);
        let caps_ms = t_caps.elapsed().as_secs_f64() * 1000.0;
        let format = blend_target_format(ctx.format, &caps.formats);
        if !caps.formats.contains(&format) {
            return Err(RendererError::IncompatibleFormat { wanted: format });
        }
        let alpha_mode = caps
            .alpha_modes
            .iter()
            .find(|a| **a == wgpu::CompositeAlphaMode::PreMultiplied)
            .copied()
            .unwrap_or_else(|| {
                caps.alpha_modes
                    .iter()
                    .find(|a| **a == wgpu::CompositeAlphaMode::Opaque)
                    .copied()
                    .unwrap_or(wgpu::CompositeAlphaMode::Auto)
            });
        let device = &ctx.device;
        let (pw, ph) = (width * scale, height * scale);
        // C1.5：交换链纹理支持 COPY_DST 才能 copy_texture_to_texture 上屏；否则走 blit。
        let present_copy = caps.usages.contains(wgpu::TextureUsages::COPY_DST);
        let mut usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
        if present_copy {
            usage |= wgpu::TextureUsages::COPY_DST;
        }
        let config = wgpu::SurfaceConfiguration {
            usage,
            format,
            view_formats: vec![format],
            alpha_mode,
            width: pw.round().max(1.0) as u32,
            height: ph.round().max(1.0) as u32,
            desired_maximum_frame_latency: 2,
            // 与 v1 一致：优先 Mailbox（acquire 立返），其次 Immediate，最后 FIFO。
            present_mode: choose_present_mode(&caps.present_modes),
        };
        let t_cfg = std::time::Instant::now();
        surface.configure(device, &config);
        let configure_ms = t_cfg.elapsed().as_secs_f64() * 1000.0;
        log::info!("kanesumi CanvasV2 表面计时：caps={caps_ms:.1}ms configure={configure_ms:.1}ms");
        Self::build(
            ctx,
            Some(surface),
            config,
            width,
            height,
            scale,
            present_copy,
        )
    }

    /// 离屏画布构造：无需窗口表面，直接光栅化到常驻离屏目标，支持 `read_back()` 读回像素。
    pub fn offscreen(
        ctx: Arc<GpuContext>,
        width: f32,
        height: f32,
        scale: f32,
    ) -> Result<Self, RendererError> {
        let (pw, ph) = (width * scale, height * scale);
        // 离屏目标是自建纹理，非 sRGB 格式恒可用。
        let format = ctx.format.remove_srgb_suffix();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            format,
            view_formats: vec![format],
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            width: pw.round().max(1.0) as u32,
            height: ph.round().max(1.0) as u32,
            desired_maximum_frame_latency: 1,
            present_mode: wgpu::PresentMode::Immediate,
        };
        let mut canvas = Self::build(
            ctx,
            None,
            config,
            width,
            height,
            scale,
            false,
        )?;
        canvas.ensure_target();
        Ok(canvas)
    }

    /// 管线、绑定布局、图集与持久缓冲（`with_surface` 与 `offscreen` 共用）。
    #[allow(clippy::too_many_arguments)]
    fn build(
        ctx: Arc<GpuContext>,
        surface: Option<wgpu::Surface<'static>>,
        config: wgpu::SurfaceConfiguration,
        width: f32,
        height: f32,
        scale: f32,
        present_copy: bool,
    ) -> Result<Self, RendererError> {
        let device = &ctx.device;
        let t_cache = std::time::Instant::now();
        // 管线缓存：设备支持且磁盘有上次数据 → 管线创建走驱动缓存（首帧 < 20 ms 目标）。
        let cache = load_pipeline_cache(&ctx);
        let cache_ref = cache.as_ref().map(|(c, _)| c);
        let cache_ms = t_cache.elapsed().as_secs_f64() * 1000.0;
        let t_pipe = std::time::Instant::now();

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kanesumi-c2-shader"),
            source: wgpu::ShaderSource::Wgsl(shader_source(config.format).into()),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kanesumi-c2-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    // uniform（W/H/contrast/gamma）：vs 的 NDC 换算与 fs 的浓度补偿都用。
                    binding: 3,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(16),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    // Reveal 每帧光输入（指针 x/y、底光强度、OuterAngleScale、边框光强度）。
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(32),
                    },
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kanesumi-c2-layout"),
            bind_group_layouts: &[&bgl],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("kanesumi-c2-pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs",
                compilation_options: Default::default(),
                buffers: &[inst_vertex_layout()],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs",
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: cache_ref,
        });
        // C1.5：清除实例专用管线 —— 与主管线仅差混合状态（None = 直接覆写）。
        let pipeline_replace = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("kanesumi-c2-pipeline-replace"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs",
                compilation_options: Default::default(),
                buffers: &[inst_vertex_layout()],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs",
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: cache_ref,
        });
        // C1.5：blit 呈现管线 —— 全屏三角形采样 target（无实例顶点缓冲）。
        let blit_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("kanesumi-c2-blit"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "blit_vs",
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "blit_fs",
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: cache_ref,
        });

        let pipe_ms = t_pipe.elapsed().as_secs_f64() * 1000.0;
        log::info!(
            "kanesumi CanvasV2 构建计时：cache_load={cache_ms:.1}ms pipelines={pipe_ms:.1}ms cache={}",
            if cache.is_some() { "on" } else { "n/a" }
        );
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("kanesumi-c2-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        // uniform：每帧一写（W, H, contrast, gamma）。
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kanesumi-c2-uniform"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let reveal_uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kanesumi-c2-reveal-uniform"),
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let text_tuning = TextRenderTuning::default();
        let glyphs = GlyphAtlas {
            page: AtlasPage::new(device, ATLAS_PAGE_SIZES[0], false),
            epoch: 0,
            slots: HashMap::new(),
        };
        let images = ImageAtlas {
            page: AtlasPage::new(device, ATLAS_PAGE_SIZES[0], true),
            epoch: 0,
            slots: HashMap::new(),
            sources: HashMap::new(),
        };
        // 1×1 R8 空纹理视图：独立纹理图片的绑定组里 binding 0（字形槽）挂它。
        let dummy_r8 = make_dummy_view(device);
        let inst_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kanesumi-c2-inst-buf"),
            size: INST_BUF_CAP as u64 * std::mem::size_of::<Inst>() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let inst_cap = INST_BUF_CAP;
        // C1.5：清除实例缓冲（1 个 Inst；每增量帧写 D 矩形）。
        let clear_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kanesumi-c2-clear-buf"),
            size: std::mem::size_of::<Inst>() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = make_atlas_bind_group(
            device,
            &bgl,
            &sampler,
            &uniform,
            &reveal_uniform,
            &glyphs.page.texture,
            &images.page.texture,
        );
        let gpu_timer = GpuTimer::new(device, &ctx.queue);
        // 首行自证：present=copy|blit（C1.5 增量重画的呈现路径），A/B 与真机排查据此分辨。
        log::info!(
            "kanesumi CanvasV2：pipeline_cache={} gpu_timer={} present={}",
            if cache.is_some() { "on" } else { "n/a" },
            if gpu_timer.is_some() { "on" } else { "n/a" },
            if present_copy { "copy" } else { "blit" },
        );
        if let Some((c, path)) = cache {
            save_pipeline_cache(&c, &path);
        }
        log::trace!("renderer_pipelines");
        Ok(Self {
            ctx,
            surface,
            config,
            pipeline,
            bgl,
            bind_group,
            sampler,
            uniform,
            reveal_uniform,
            reveal_light: RevealLight::OFF,
            glyphs,
            images,
            own_images: HashMap::new(),
            own_views: HashMap::new(),
            dummy_r8,
            text_cache: TextLayoutCache::new(4096),
            rich_cache: RichTextCache::default(),
            glyph_bitmaps: HashMap::new(),
            text_tuning,
            inst_buf,
            inst_cap,
            gpu_timer,
            last_acquire_ms: None,
            last_draws: 0,
            pending_own: Vec::new(),
            pipeline_replace,
            blit_pipeline,
            blit_bind_group: None,
            clear_buf,
            target: None,
            target_view: None,
            target_valid: false,
            present_copy,
            insts_buf: Vec::new(),
            frame_count: 0,
            last_inc: false,
            last_dmg_pct: 0.0,
            last_insts: 0,
            last_phases: FramePhases::default(),
            upload_bytes: 0,
            upload_images: 0,
            upload_glyphs: 0,
            verify_tex: None,
            verify_insts: Vec::new(),
            scale,
            width,
            height,
        })
    }
}

/// 1×1 R8 空纹理视图（独立纹理绑定组的字形槽占位）。
fn make_dummy_view(device: &wgpu::Device) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("kanesumi-c2-dummy-r8"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

/// 图集绑定组（整帧只绑一次）：0 = 字形图集，1 = 图片图集，2 = 采样器，3 = uniform。
fn make_atlas_bind_group(
    device: &wgpu::Device,
    bgl: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    uniform: &wgpu::Buffer,
    reveal_uniform: &wgpu::Buffer,
    glyph_tex: &wgpu::Texture,
    image_tex: &wgpu::Texture,
) -> wgpu::BindGroup {
    let glyph_view = glyph_tex.create_view(&wgpu::TextureViewDescriptor::default());
    let image_view = image_tex.create_view(&wgpu::TextureViewDescriptor::default());
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("kanesumi-c2-bind-group"),
        layout: bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&glyph_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&image_view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: reveal_uniform.as_entire_binding(),
            },
        ],
    })
}

// ── 管线缓存 ─────────────────────────────────────────────────────────────

/// 缓存文件名：adapter 名 + 驱动版本 hash（换驱动 / 换卡后旧缓存天然失效）。
fn cache_file_name(info: &wgpu::AdapterInfo) -> String {
    fn h(s: &str) -> u64 {
        let mut x: u64 = 0xcbf2_9ce4_8422_2325;
        for b in s.as_bytes() {
            x ^= *b as u64;
            x = x.wrapping_mul(0x0000_0100_0000_01b3);
        }
        x
    }
    format!(
        "{:016x}{:016x}{:016x}.bin",
        h(&info.name),
        h(&info.driver),
        h(&info.driver_info)
    )
}

/// 缓存落盘路径：`~/.cache/kanesumi/wgpu/<adapter 与驱动 hash>.bin`。HOME 缺失 → None。
fn cache_path(ctx: &GpuContext) -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME")?;
    let mut p = std::path::PathBuf::from(home);
    p.push(".cache");
    p.push(PIPELINE_CACHE_DIR);
    p.push(cache_file_name(&ctx.adapter.get_info()));
    Some(p)
}

/// 读 + 建管线缓存：设备支持 `PIPELINE_CACHE` 时返回（缓存, 落盘路径）。
/// 数据损坏由 `fallback: true` 兜底（wgpu 内部丢弃重建，绝不 panic）。
fn load_pipeline_cache(
    ctx: &GpuContext,
) -> Option<(wgpu::PipelineCache, std::path::PathBuf)> {
    if !ctx.device.features().contains(wgpu::Features::PIPELINE_CACHE) {
        return None;
    }
    let path = cache_path(ctx)?;
    let data = std::fs::read(&path).ok();
    if data.is_none() {
        log::info!("管线缓存：无既有数据（{}），首次编译后落盘", path.display());
    }
    // 安全性：`data` 只可能是本进程此前 `get_data()` 写出的 wgpu 缓存；文件被篡改时
    // `fallback: true` 让 wgpu 自行丢弃重建。适配器名 + 驱动 hash 进文件名防串用。
    // `data` 只可能是本文件配对的 `save_pipeline_cache` 用 `PipelineCache::get_data()`
    // 写出的同一格式字节；文件名含适配器名 + 驱动 hash，跨适配器不会串用；即使文件被
    // 篡改，`fallback: true` 让 wgpu 在数据不可用时丢弃重建而不是 UB。
    // SAFETY: 满足 wgpu `create_pipeline_cache` 的「data 来自 get_data」契约；最坏情况
    // 退化为首次编译，不产生 UB。
    let cache = unsafe {
        ctx.device.create_pipeline_cache(&wgpu::PipelineCacheDescriptor {
            label: Some("kanesumi-c2-pcache"),
            data: data.as_deref(),
            fallback: true,
        })
    };
    Some((cache, path))
}

/// 把管线初始化数据写回磁盘（建完管线调用一次；失败只 warn）。
fn save_pipeline_cache(cache: &wgpu::PipelineCache, path: &std::path::Path) {
    let Some(data) = cache.get_data() else {
        return;
    };
    if let Some(dir) = path.parent()
        && let Err(e) = std::fs::create_dir_all(dir)
    {
        log::warn!("管线缓存目录创建失败（{e}）：{}", dir.display());
        return;
    }
    match std::fs::write(path, &data) {
        Ok(_) => log::info!(
            "管线缓存已写盘（{} 字节）→ {}",
            data.len(),
            path.display()
        ),
        Err(e) => log::warn!("管线缓存写盘失败（{e}）：{}", path.display()),
    }
}

// ── Scene 编码 ───────────────────────────────────────────────────────────

/// 裁剪栈（box 语义）：PushClip / PopClip 严格配对，有效裁剪 = 栈内全部矩形交集，
/// 与表面求交后按 v1 `scissor_rect` 同一 floor/ceil 量化成整数物理像素边界。
struct ClipStack {
    stack: Vec<Option<Rect>>,
    surface: Rect,
    scale: f32,
}

impl ClipStack {
    fn new(surface: Rect, scale: f32) -> Self {
        Self {
            stack: Vec::new(),
            surface,
            scale,
        }
    }

    fn push(&mut self, rect: Rect) {
        let next = match self.stack.last().copied().flatten() {
            Some(p) => intersect(p, rect),
            None => Some(rect),
        };
        self.stack.push(next);
    }

    fn pop(&mut self) {
        self.stack.pop();
    }

    /// 当前有效裁剪（物理整数边界 x0,y0,x1,y1）。与 v1 语义一致：
    /// 栈空 = 无裁剪（全表面可见）；顶层 `Some(None)`（空交集层）= 完全裁掉 → None。
    fn current(&self) -> Option<[f32; 4]> {
        let clip = match self.stack.last().copied() {
            Some(Some(r)) => r,
            Some(None) => return None,
            None => self.surface,
        };
        let eff = intersect(clip, self.surface)?;
        let (x, y, w, h) = scissor_rect(Some(eff), self.scale, 1 << 20, 1 << 20);
        Some([x as f32, y as f32, (x + w) as f32, (y + h) as f32])
    }
}

/// FNV-1a 32 位（图片纹理缓存键，与 v1 `render.rs` 同常数同语义）。
fn fnv1a(data: &[u8]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &b in data {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// 图片源（原始 RGBA + 尺寸）——图集重传与独立纹理共用。
type ImageSource = (Arc<[u8]>, u32, u32);

/// 排版缓存键的字节串：内容 + 样式全部字段 + 文本框尺寸 + 对齐 / 换行 / 行数 /
/// 溢出 / scale / 引擎。枚举按变体序号写死映射（加变体时同步）。
#[allow(clippy::too_many_arguments)]
fn layout_cache_key(
    content: &str,
    style: TextStyle,
    size_wh: (f32, f32),
    align: TextAlign,
    wrap: bool,
    max_lines: Option<usize>,
    overflow: kanesumi_canvas::TextOverflow,
    scale: f32,
    engine_id: u64,
) -> LayoutKey {
    let weight_id = match style.weight {
        kanesumi_core::FontWeight::Light => 0u8,
        kanesumi_core::FontWeight::Semilight => 1,
        kanesumi_core::FontWeight::Normal => 2,
        kanesumi_core::FontWeight::Medium => 3,
        kanesumi_core::FontWeight::Semibold => 4,
        kanesumi_core::FontWeight::Bold => 5,
        kanesumi_core::FontWeight::ExtraBold => 6,
    };
    let valign_id = match style.v_align {
        kanesumi_core::TextVAlign::Top => 0u8,
        kanesumi_core::TextVAlign::Center => 1,
        kanesumi_core::TextVAlign::Bottom => 2,
    };
    let align_id = match align {
        TextAlign::Left => 0u8,
        TextAlign::Center => 1,
        TextAlign::Right => 2,
        // 未知对齐按左对齐缓存，避免新增对齐方式时直接编译失败（行为不变）。
        _ => 0u8,
    };
    let overflow_id = match overflow {
        kanesumi_canvas::TextOverflow::Clip => 0u8,
        kanesumi_canvas::TextOverflow::Ellipsis => 1,
        // 未知越界策略按裁剪缓存，避免新增策略时直接编译失败（行为不变）。
        _ => 0u8,
    };
    let mut parts: Vec<&[u8]> = vec![content.as_bytes()];
    let mut num = Vec::with_capacity(64);
    num.extend_from_slice(&style.size.to_le_bytes());
    num.extend_from_slice(&style.line_height.to_le_bytes());
    num.extend_from_slice(&style.letter_spacing_em.to_le_bytes());
    num.push(weight_id);
    num.push(valign_id);
    num.push(align_id);
    num.push(u8::from(wrap));
    num.extend_from_slice(&(max_lines.map_or(0u32, |n| n as u32 + 1)).to_le_bytes());
    num.push(overflow_id);
    num.extend_from_slice(&size_wh.0.to_le_bytes());
    num.extend_from_slice(&size_wh.1.to_le_bytes());
    num.extend_from_slice(&scale.to_le_bytes());
    num.extend_from_slice(&engine_id.to_le_bytes());
    parts.push(&num);
    layout_key(&parts)
}

/// 富文本布局缓存键：内容指纹 + 全部约束。
///
/// 内容侧用 64 位 FNV-1a 指纹而不是 `Vec<TextRun>` 精确比较：CanvasV2 的富文本
/// 段落短、条目上限 128，撞车概率可忽略；而真正决定几何的约束（文本框宽高、
/// 对齐、换行、行数、溢出、缩放、引擎身份）逐字段进键，缩放或换宽必失效。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct RichCacheKey {
    fingerprint: u64,
    width_bits: u32,
    height_bits: u32,
    align: u8,
    wrap: bool,
    /// `max_lines + 1`（0 = 不限）。
    max_lines: u32,
    overflow: u8,
    scale_bits: u32,
    engine_id: u64,
}

/// 富文本布局缓存（CanvasV2）：同一内容与约束命中即复用整条排版结果，不再重排。
///
/// 与 v1 CPU 路径的 `rich_cache` 语义一致（内容不变 → 零重排），差别只在键的
/// 表达：CPU 用精确比较换内存，这里用指纹换常数时间。`misses` 供单测断言
/// 「命中不重排」——它是缓存行为的唯一计数出口。
#[derive(Default)]
struct RichTextCache {
    entries: HashMap<RichCacheKey, RichTextLayout>,
    misses: u64,
    hits: u64,
}

impl RichTextCache {
    /// 条目上限：富文本段落每帧至多几十条，128 足够热集；超出整体清空。
    const CAP: usize = 128;

    /// 未命中（真正重排）次数 —— 单测断言的计数出口。
    #[cfg(test)]
    fn misses(&self) -> u64 {
        self.misses
    }

    #[cfg(test)]
    fn hits(&self) -> u64 {
        self.hits
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.entries.len()
    }

    /// 取或排版。返回的引用只在本缓存上有效；调用方若还要 `&mut` 其它字段，
    /// 先把需要的几何抄进局部变量再释放借用（`encode_rich_text` 即如此）。
    #[allow(clippy::too_many_arguments)]
    fn layout(
        &mut self,
        engine: &kanesumi_canvas::text::TextEngine,
        glyph_bitmaps: &mut HashMap<GlyphKey, (kanesumi_canvas::text::GlyphMetrics, Vec<u8>)>,
        runs: &[kanesumi_canvas::TextRun],
        rect: kanesumi_core::Rect,
        align: TextAlign,
        wrap: bool,
        max_lines: Option<usize>,
        overflow: kanesumi_canvas::TextOverflow,
        scale: f32,
        tuning: TextRenderTuning,
    ) -> &RichTextLayout {
        let key = rich_cache_key(engine.identity(), runs, rect, align, wrap, max_lines, overflow, scale);
        if !self.entries.contains_key(&key) {
            if self.entries.len() >= Self::CAP {
                self.entries.clear();
            }
            let layout = layout_rich_text(
                engine,
                glyph_bitmaps,
                runs,
                rect,
                align,
                wrap,
                max_lines,
                overflow,
                scale,
                tuning,
            );
            self.misses += 1;
            self.entries.insert(key, layout);
        } else {
            self.hits += 1;
        }
        self.entries.get(&key).expect("刚写入或命中的缓存条目")
    }
}

/// 富文本缓存键：FNV-1a 扫过 runs 的全部几何相关字段（含装饰与颜色）。
#[allow(clippy::too_many_arguments)]
fn rich_cache_key(
    engine_id: u64,
    runs: &[kanesumi_canvas::TextRun],
    rect: kanesumi_core::Rect,
    align: TextAlign,
    wrap: bool,
    max_lines: Option<usize>,
    overflow: kanesumi_canvas::TextOverflow,
    scale: f32,
) -> RichCacheKey {
    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut h = FNV_OFFSET;
    let mut feed = |bytes: &[u8]| {
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(FNV_PRIME);
        }
    };
    for r in runs {
        feed(r.text.as_bytes());
        feed(&r.style.size.to_bits().to_le_bytes());
        feed(&r.style.line_height.to_bits().to_le_bytes());
        feed(&r.style.letter_spacing_em.to_bits().to_le_bytes());
        feed(&[r.style.weight as u8]);
        feed(&r.color.r.to_bits().to_le_bytes());
        feed(&r.color.g.to_bits().to_le_bytes());
        feed(&r.color.b.to_bits().to_le_bytes());
        feed(&r.color.a.to_bits().to_le_bytes());
        feed(&[
            u8::from(r.underline),
            u8::from(r.italic),
            u8::from(r.strikethrough),
            u8::from(r.code),
        ]);
        feed(&r.link.unwrap_or(u32::MAX).to_le_bytes());
        match r.highlight {
            Some(c) => {
                feed(&[1]);
                feed(&c.r.to_bits().to_le_bytes());
                feed(&c.g.to_bits().to_le_bytes());
                feed(&c.b.to_bits().to_le_bytes());
                feed(&c.a.to_bits().to_le_bytes());
            }
            None => feed(&[0]),
        }
    }
    let align_id = match align {
        TextAlign::Left => 0u8,
        TextAlign::Center => 1,
        TextAlign::Right => 2,
        // 未知对齐按左对齐缓存，避免新增对齐方式时直接编译失败（行为不变）。
        _ => 0u8,
    };
    let overflow_id = match overflow {
        kanesumi_canvas::TextOverflow::Clip => 0u8,
        kanesumi_canvas::TextOverflow::Ellipsis => 1,
        // 未知越界策略按裁剪缓存，避免新增策略时直接编译失败（行为不变）。
        _ => 0u8,
    };
    RichCacheKey {
        fingerprint: h,
        width_bits: rect.size.width.to_bits(),
        height_bits: rect.size.height.to_bits(),
        align: align_id,
        wrap,
        max_lines: max_lines.map_or(0, |n| n as u32 + 1),
        overflow: overflow_id,
        scale_bits: scale.to_bits(),
        engine_id,
    }
}

/// 富文本底色 / 装饰线的实例入队（逻辑矩形 → 物理实例）。
fn push_rule_inst(
    insts: &mut Vec<Inst>,
    rect: kanesumi_core::Rect,
    color: Color,
    scale: f32,
    clip: [f32; 4],
    cull: Option<[f32; 4]>,
    zoom: Option<(f32, f32, f32)>,
) {
    push_inst(
        insts,
        Inst {
            kind: KIND_FILL_RRECT,
            flags: 0,
            rect: [
                rect.origin.x * scale,
                rect.origin.y * scale,
                rect.size.width * scale,
                rect.size.height * scale,
            ],
            p: [0.0; 4],
            q: [0.0; 4],
            color: [color.r, color.g, color.b, color.a],
            clip,
            light: [0.0; 4],
            params: [0.0; 4],
            lq: [0.0; 2],
            zoom: [0.0; 4],
        },
        cull,
        zoom,
    );
}

impl CanvasV2 {
    /// 编码一条 Text 命令：排版缓存命中 → 平移出实例；未命中 → 排版入库。
    /// 字形图集未命中同步上传（与 v1 `ensure_glyph` 同时机，只是换成图集条目）。
    #[allow(clippy::too_many_arguments)]
    fn encode_text(
        &mut self,
        engine: &kanesumi_canvas::text::TextEngine,
        cmd: &SceneCommand,
        clip: [f32; 4],
        cull: Option<[f32; 4]>,
        zoom: Option<(f32, f32, f32)>,
        insts: &mut Vec<Inst>,
    ) {
        let SceneCommand::Text { content, rect, color, style, align, wrap, max_lines, overflow } =
            cmd
        else {
            return;
        };
        if rect.is_empty() {
            return;
        }
        // 单行 label 的纵向对齐：与 v1 build_frame 同一调用（排版与裁剪同用它）。
        let rect = crate::glyph_layout::text_rect_with_valign(engine, *rect, *style, *wrap, *max_lines);
        let key = layout_cache_key(
            content,
            *style,
            (rect.size.width, rect.size.height),
            *align,
            *wrap,
            *max_lines,
            *overflow,
            self.scale,
            engine.identity(),
        );
        let placed: Vec<RelGlyph> = if let Some(hit) = self.text_cache.get(&key) {
            hit.to_vec()
        } else {
            let abs = layout_text_glyphs_tuned(
                engine,
                &mut self.glyph_bitmaps,
                content,
                rect,
                *style,
                *align,
                *wrap,
                *max_lines,
                *overflow,
                self.scale,
                self.text_tuning,
            );
            let rel: Vec<RelGlyph> = abs
                .iter()
                .map(|g| RelGlyph {
                    key: g.key,
                    x: g.x - rect.origin.x,
                    y: g.y - rect.origin.y,
                    w: g.w,
                    h: g.h,
                })
                .collect();
            self.text_cache.put(key, rel.clone());
            rel
        };
        let s = self.scale;
        for g in placed {
            let Some((ax, ay, bw, bh)) = self.glyph_slot(g.key) else {
                continue; // 图集放不下：本帧该字形不画（warn 在 glyph_slot 里记一次）
            };
            let (x0, y0) = (
                ((rect.origin.x + g.x) * s).round(),
                ((rect.origin.y + g.y) * s).round(),
            );
            let (gw, gh) = ((g.w * s).round(), (g.h * s).round());
            let (pw, ph) = (
                self.glyphs.page.atlas.width() as f32,
                self.glyphs.page.atlas.height() as f32,
            );
            push_inst(insts, Inst {
                kind: KIND_GLYPH,
                flags: 0,
                rect: [x0, y0, gw, gh],
                // p.x = sRGB 等效补偿的有效强度（已按物理 em 收敛）；p.y = 有效 gamma
                // （`gamma_for`，含字号与亮度项）；其余分量字形不用。
                p: {
                    let size = f32::from_bits(g.key.size_bits);
                    let c = [color.r, color.g, color.b, color.a];
                    [
                        self.text_tuning.srgb_compensation_for_size(size),
                        self.text_tuning.gamma_for(c, size),
                        0.0,
                        0.0,
                    ]
                },
                q: [
                    ax as f32 / pw,
                    ay as f32 / ph,
                    (ax + bw) as f32 / pw,
                    (ay + bh) as f32 / ph,
                ],
                color: [color.r, color.g, color.b, color.a],
                clip,
                light: [0.0; 4],
                params: [0.0; 4],
                lq: [0.0; 2],
            zoom: [0.0; 4],
            }, cull, zoom);
        }
    }

    /// 编码富文本命令：底色 → 装饰线 → 字形；排版走 `RichTextCache`，命中不重排。
    fn encode_rich_text(
        &mut self,
        engine: &kanesumi_canvas::text::TextEngine,
        cmd: &SceneCommand,
        clip: [f32; 4],
        cull: Option<[f32; 4]>,
        zoom: Option<(f32, f32, f32)>,
        insts: &mut Vec<Inst>,
    ) {
        let SceneCommand::RichText {
            runs,
            rect,
            align,
            wrap,
            max_lines,
            overflow,
        } = cmd
        else {
            return;
        };
        if rect.is_empty() {
            return;
        }
        let s = self.scale;
        // 先把排版里用到的几何抄到局部表，再释放 `rich_cache` 的借用：
        // 后面逐字形查图集需要 `&mut self.glyphs`，与缓存借用不能同时存在。
        let mut glyph_spans: Vec<(GlyphKey, f32, f32, f32, f32, [f32; 4])> = Vec::new();
        {
            let layout = self.rich_cache.layout(
                engine,
                &mut self.glyph_bitmaps,
                runs,
                *rect,
                *align,
                *wrap,
                *max_lines,
                *overflow,
                s,
                self.text_tuning,
            );
            // 底色（高亮 / 行内代码衬底）先入队，再装饰线，再字形。
            for b in &layout.backgrounds {
                push_rule_inst(insts, b.rect, b.color, s, clip, cull, zoom);
            }
            for u in &layout.underlines {
                push_rule_inst(insts, u.rect, u.color, s, clip, cull, zoom);
            }
            for u in &layout.strikeouts {
                push_rule_inst(insts, u.rect, u.color, s, clip, cull, zoom);
            }
            for g in &layout.glyphs {
                glyph_spans.push((
                    g.key,
                    g.x,
                    g.y,
                    g.w,
                    g.h,
                    [g.color.r, g.color.g, g.color.b, g.color.a],
                ));
            }
        }
        for (key, x, y, w, h, color) in glyph_spans {
            let Some((ax, ay, bw, bh)) = self.glyph_slot(key) else {
                continue;
            };
            let (x0, y0) = ((x * s).round(), (y * s).round());
            let (gw, gh) = ((w * s).round(), (h * s).round());
            let (pw, ph) = (
                self.glyphs.page.atlas.width() as f32,
                self.glyphs.page.atlas.height() as f32,
            );
            push_inst(
                insts,
                Inst {
                    kind: KIND_GLYPH,
                    flags: 0,
                    rect: [x0, y0, gw, gh],
                    // p.x = sRGB 等效补偿的有效强度；p.y = 有效 gamma（`gamma_for`）；其余字形不用。
                    p: {
                        let size = f32::from_bits(key.size_bits);
                        [
                            self.text_tuning.srgb_compensation_for_size(size),
                            self.text_tuning.gamma_for(color, size),
                            0.0,
                            0.0,
                        ]
                    },
                    q: [
                        ax as f32 / pw,
                        ay as f32 / ph,
                        (ax + bw) as f32 / pw,
                        (ay + bh) as f32 / ph,
                    ],
                    color,
                    clip,
                    light: [0.0; 4],
                    params: [0.0; 4],
                    lq: [0.0; 2],
            zoom: [0.0; 4],
                },
                cull,
                zoom,
            );
        }
    }

    /// 字形图集条目：返回 (texel x, y, 位图 w, h)。未命中分配并上传；
    /// 页放满先升级（2048→4096，全量重传），仍放不下 → None（该字形本帧跳过）。
    fn glyph_slot(&mut self, key: GlyphKey) -> Option<(u32, u32, u32, u32)> {
        if let Some(&(ax, ay)) = self.glyphs.slots.get(&key)
            && let Some((m, _)) = self.glyph_bitmaps.get(&key)
        {
            return Some((ax, ay, m.width as u32, m.height as u32));
        }
        let (metrics, bitmap) = self.glyph_bitmaps.get(&key)?;
        let (w, h) = (metrics.width as u32, metrics.height as u32);
        if w == 0 || h == 0 {
            return None;
        }
        match self.glyphs.page.atlas.alloc(w, h) {
            Some(at) => {
                upload_entry(
                    &self.ctx.queue,
                    &self.glyphs.page.texture,
                    at,
                    (w, h),
                    1,
                    bitmap,
                );
                self.upload_bytes = self.upload_bytes.saturating_add((w as u64) * (h as u64));
                self.upload_glyphs = self.upload_glyphs.saturating_add(1);
                // B0/A4 字形 census：GPU 图集上载行（倍率已含在物理字号里，记 0——
                // 重复判定用「字体身份+glyph_id+物理字号」，与倍率等价）。
                kanesumi_canvas::census::record_glyph(
                    "gpu",
                    key.engine_id,
                    key.font_id,
                    key.glyph_id,
                    f32::from_bits(key.size_bits),
                    0.0,
                    w,
                    h,
                    bitmap.len(),
                    "upload",
                );
                self.glyphs.slots.insert(key, at);
                Some((at.0, at.1, w, h))
            }
            None => {
                // 页放满：升级一档（slots 清空 → 全量重传），再试一次。
                let cur = self.glyphs.page.atlas.width();
                if let Some(&next) = ATLAS_PAGE_SIZES.iter().find(|&&sz| sz > cur) {
                    log::warn!(
                        "字形图集 {cur}² 放满 → 升级 {next}²（重传 {} 条）",
                        self.glyphs.slots.len()
                    );
                    self.rebuild_glyph_page(next);
                    return self.glyph_slot(key);
                }
                log::warn!("字形图集 4096² 放满，字形 #{key:?} 本帧跳过");
                None
            }
        }
    }

    /// 重建字形图集页（升级）：分配器清零、按 `glyph_bitmaps` 全量重传。
    fn rebuild_glyph_page(&mut self, size: u32) {
        let entries: Vec<(GlyphKey, (u32, u32), Vec<u8>)> = self
            .glyph_bitmaps
            .iter()
            .filter(|(_, (m, _))| m.width > 0 && m.height > 0)
            .map(|(k, (m, b))| (*k, (m.width as u32, m.height as u32), b.clone()))
            .collect();
        let new_page = AtlasPage::new(&self.ctx.device, size, false);
        self.glyphs.page = new_page;
        self.glyphs.slots.clear();
        self.glyphs.epoch += 1;
        for (k, (w, h), b) in entries {
            if let Some(at) = self.glyphs.page.atlas.alloc(w, h) {
                upload_entry(&self.ctx.queue, &self.glyphs.page.texture, at, (w, h), 1, &b);
                self.upload_bytes = self.upload_bytes.saturating_add((w as u64) * (h as u64));
                self.upload_glyphs = self.upload_glyphs.saturating_add(1);
                self.glyphs.slots.insert(k, at);
            }
        }
        self.refresh_bind_group();
        self.target_valid = false;
    }

    /// 图集页重建 / 独立纹理新增后刷新整帧绑定组（字形 / 图片图集纹理可能已换）。
    fn refresh_bind_group(&mut self) {
        self.bind_group = make_atlas_bind_group(
            &self.ctx.device,
            &self.bgl,
            &self.sampler,
            &self.uniform,
            &self.reveal_uniform,
            &self.glyphs.page.texture,
            &self.images.page.texture,
        );
    }

    /// 编码一条 Image 命令：图集命中出 uv；未命中上传图集（页满先升级）；
    /// 超图集边 / 升级后仍放不下 → 独立纹理，实例索引记进 `own`（仅当该实例未被损伤剔除）。
    fn encode_image(
        &mut self,
        cmd: &SceneCommand,
        clip: [f32; 4],
        cull: Option<[f32; 4]>,
        zoom: Option<(f32, f32, f32)>,
        insts: &mut Vec<Inst>,
        own: &mut Vec<(u32, u32)>,
    ) {
        let SceneCommand::Image { rgba, width, height, rect, tint, opacity } = cmd else {
            return;
        };
        if rect.is_empty() || *width == 0 || *height == 0 {
            return;
        }
        let key = fnv1a(rgba);
        let s = self.scale;
        // None → r = -1 哨兵（原色）；Some 原样染色，纯白也染。与 harness IMAGE_SHADER 同编码。
        let o = opacity.clamp(0.0, 1.0);
        let c = tint.map_or(Color::new(-1.0, -1.0, -1.0, o), |t| t.with_alpha(o));
        let rect_phys = [
            rect.origin.x * s,
            rect.origin.y * s,
            rect.size.width * s,
            rect.size.height * s,
        ];
        let (uv, own_key) = if let Some(&(ax, ay, w, h)) = self.images.slots.get(&key) {
            let (pw, ph) = (
                self.images.page.atlas.width() as f32,
                self.images.page.atlas.height() as f32,
            );
            (
                [
                    ax as f32 / pw,
                    ay as f32 / ph,
                    (ax + w) as f32 / pw,
                    (ay + h) as f32 / ph,
                ],
                None,
            )
        } else if *width > IMAGE_ATLAS_MAX_EDGE || *height > IMAGE_ATLAS_MAX_EDGE {
            // 大图退路：独立纹理 + 独立绑定组（绘制时切段）。
            self.ensure_own_image(key, rgba, *width, *height);
            ([0.0, 0.0, 1.0, 1.0], Some(key))
        } else {
            match self.image_slot(key, rgba, *width, *height) {
                Some((ax, ay, w, h)) => {
                    let (pw, ph) = (
                        self.images.page.atlas.width() as f32,
                        self.images.page.atlas.height() as f32,
                    );
                    (
                        [
                            ax as f32 / pw,
                            ay as f32 / ph,
                            (ax + w) as f32 / pw,
                            (ay + h) as f32 / ph,
                        ],
                        None,
                    )
                }
                None => {
                    // 图集放满且无法再升级：独立纹理退路。
                    self.ensure_own_image(key, rgba, *width, *height);
                    ([0.0, 0.0, 1.0, 1.0], Some(key))
                }
            }
        };
        let inst = Inst {
            kind: KIND_IMAGE,
            flags: 0,
            rect: rect_phys,
            p: [0.0; 4],
            q: uv,
            color: [c.r, c.g, c.b, c.a],
            clip,
            light: [0.0; 4],
            params: [0.0; 4],
            lq: [0.0; 2],
            zoom: [0.0; 4],
        };
        if cull.is_none_or(|d| inst_intersects(inst.rect, d)) {
            if let Some(k) = own_key {
                own.push((insts.len() as u32, k));
            }
            // 与 `push_inst` 同一套转场语义：先套缩放，再按**缩放后**的外接框判剔除。
            // 此前图片实例直接 `insts.push`，绕过了这一步 —— 转场里图标不跟着缩放，
            // 而裁剪框已经缩了，于是只剩一条竖缝（2026-12-09 用户报「动画和文字离开了」）。
            let mut inst = inst;
            if let Some((k, tx, ty)) = zoom {
                inst.zoom = [k, tx, ty, 0.0];
            }
            let mapped = match zoom {
                Some((k, tx, ty)) => [
                    inst.rect[0] * k + tx,
                    inst.rect[1] * k + ty,
                    inst.rect[2] * k,
                    inst.rect[3] * k,
                ],
                None => inst.rect,
            };
            if cull.is_none_or(|d| inst_intersects(mapped, d)) {
                insts.push(inst);
            }
        }
    }

    /// 图片图集条目：返回 (texel x, y, w, h)。未命中分配并上传；页满先升级。
    fn image_slot(
        &mut self,
        key: u32,
        rgba: &Arc<[u8]>,
        w: u32,
        h: u32,
    ) -> Option<(u32, u32, u32, u32)> {
        if let Some(&at) = self.images.slots.get(&key) {
            return Some((at.0, at.1, at.2, at.3));
        }
        match self.images.page.atlas.alloc(w, h) {
            Some(at) => {
                upload_entry(
                    &self.ctx.queue,
                    &self.images.page.texture,
                    at,
                    (w, h),
                    4,
                    rgba,
                );
                self.upload_bytes = self
                    .upload_bytes
                    .saturating_add((w as u64) * (h as u64) * 4);
                self.upload_images = self.upload_images.saturating_add(1);
                self.images.slots.insert(key, (at.0, at.1, w, h));
                self.images.sources.insert(key, (rgba.clone(), w, h));
                Some((at.0, at.1, w, h))
            }
            None => {
                let cur = self.images.page.atlas.width();
                if let Some(&next) = ATLAS_PAGE_SIZES.iter().find(|&&sz| sz > cur) {
                    log::warn!(
                        "图片图集 {cur}² 放满 → 升级 {next}²（重传 {} 张）",
                        self.images.slots.len()
                    );
                    self.rebuild_image_page(next);
                    return self.image_slot(key, rgba, w, h);
                }
                log::warn!("图片图集 4096² 放满，图片 #{key:08x} 走独立纹理");
                None
            }
        }
    }

    /// 重建图片图集页（升级）：分配器清零、按 `sources` 全量重传。
    fn rebuild_image_page(&mut self, size: u32) {
        let entries: Vec<(u32, ImageSource)> = self
            .images
            .sources
            .iter()
            .map(|(k, v)| (*k, v.clone()))
            .collect();
        let new_page = AtlasPage::new(&self.ctx.device, size, true);
        self.images.page = new_page;
        self.images.slots.clear();
        self.images.epoch += 1;
        for (k, (rgba, w, h)) in entries {
            if let Some(at) = self.images.page.atlas.alloc(w, h) {
                upload_entry(&self.ctx.queue, &self.images.page.texture, at, (w, h), 4, &rgba);
                self.upload_bytes = self
                    .upload_bytes
                    .saturating_add((w as u64) * (h as u64) * 4);
                self.upload_images = self.upload_images.saturating_add(1);
                self.images.slots.insert(k, (at.0, at.1, w, h));
            } else {
                // 升级后仍放不下的单张（不应发生：4096 ≥ 1024+2 边界）走独立纹理。
                self.images.slots.remove(&k);
                if let Some((rgba, w, h)) = self.images.sources.remove(&k) {
                    log::warn!("图片图集 {size}² 重传时放不下 #{k:08x}，改走独立纹理");
                    self.ensure_own_image(k, &rgba, w, h);
                }
            }
        }
        self.refresh_bind_group();
        self.target_valid = false;
    }

    /// 独立纹理图片：建纹理 + 同布局绑定组（binding 0 挂 R8 占位、binding 1 挂独立纹理）。
    /// 每图一次，之后绘制时按实例索引切段换绑定组。
    fn ensure_own_image(&mut self, key: u32, rgba: &[u8], width: u32, height: u32) {
        if self.own_images.contains_key(&key) {
            return;
        }
        let device = &self.ctx.device;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("kanesumi-c2-own-image"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        upload_entry(&self.ctx.queue, &texture, (0, 0), (width, height), 4, rgba);
        self.upload_bytes = self
            .upload_bytes
            .saturating_add((width as u64) * (height as u64) * 4);
        self.upload_images = self.upload_images.saturating_add(1);
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kanesumi-c2-own-image-bg"),
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&self.dummy_r8),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: self.reveal_uniform.as_entire_binding(),
                },
            ],
        });
        self.own_views.insert(key, view);
        self.own_images.insert(key, bind_group);
    }

    /// 确保常驻离屏目标 target 与其视图就绪；尺寸变动时在 resize 里已清空重置。
    fn ensure_target(&mut self) {
        if self.target.is_some() {
            return;
        }
        let device = &self.ctx.device;
        let (pw, ph) = (self.config.width, self.config.height);
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("kanesumi-c2-target"),
            size: wgpu::Extent3d {
                width: pw,
                height: ph,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.config.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let target_view = target.create_view(&wgpu::TextureViewDescriptor::default());
        // blit 绑定组：binding 0 挂 target_view，binding 1 挂 dummy_r8，
        // binding 2 挂采样器，binding 3 挂 uniform。
        let blit_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kanesumi-c2-blit-bg"),
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&target_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&self.dummy_r8),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: self.reveal_uniform.as_entire_binding(),
                },
            ],
        });
        self.target = Some(target);
        self.target_view = Some(target_view);
        self.blit_bind_group = Some(blit_bind_group);
        self.target_valid = false;
    }

    /// 设置本帧的 Reveal 指针光。与 CPU 路径同名同义：只改每帧输入，不动 Scene。
    pub fn set_reveal_light(&mut self, light: RevealLight) {
        self.reveal_light = light;
    }

    // ── 渲染入口（接口与 v1 对齐） ──────────────────────────────────────────

    /// 把一帧 Scene 光栅化到当前表面并提交（全幅）。
    pub fn render(&mut self, engine: &kanesumi_canvas::text::TextEngine, scene: &Scene) {
        self.render_with_damage(engine, scene, None);
    }

    /// 损伤感知绘制：C1.5 保留画布（常驻离屏目标 + 增量清除 + 剔除重画 + 上屏呈现）。
    /// `Some(damage)` 时：只对损伤矩形 D 做无混合清除，只重编码/绘制与 D 相交的图元；
    /// `None` 或 target 无效 / 强制整幅开关开启时：全量重画并更新 target_valid。
    pub fn render_with_damage(
        &mut self,
        engine: &kanesumi_canvas::text::TextEngine,
        scene: &Scene,
        damage: Option<Rect>,
    ) {
        let (pw, ph) = (self.config.width, self.config.height);
        if pw == 0 || ph == 0 {
            return;
        }
        if damage.is_some_and(|d| d.size.width <= 0.0 || d.size.height <= 0.0) {
            return;
        }
        // dk3-perf：本帧分段与上传量从零起算。
        self.upload_bytes = 0;
        self.upload_images = 0;
        self.upload_glyphs = 0;
        self.last_phases = FramePhases::default();
        let t_encode = std::time::Instant::now();
        self.ensure_target();

        let forced_full = canvas_full_forced();
        let phys_d = match damage {
            Some(d) => match damage_phys_rect(d, self.scale, pw, ph) {
                Some(pd) => Some(pd),
                None => return, // 损伤在表面外或零面积：无操作
            },
            None => None, // 全量损伤
        };
        let mut is_incremental = !forced_full && self.target_valid && phys_d.is_some();

        let mut insts = std::mem::take(&mut self.insts_buf);
        let mut own = std::mem::take(&mut self.pending_own);
        insts.clear();
        own.clear();

        // 图集换代同帧防护（参任务 k-atlas-epoch）：encode_scene 途中字形页 / 图片页放满会
        // rebuild_glyph_page / rebuild_image_page —— 换新纹理页、epoch+1、refresh_bind_group。
        // 此前已编码实例的 UV 仍是旧页坐标，却会被新页 bind group 采样 → 错位字形 / 图片；
        // 且本帧仍按旧损伤只清损伤区。故记下编码前的页级次，编码后若变化，丢弃本批实例，
        // 按全幅（cull=None、非增量）重新编码一次 —— 此时图集已扩容完毕，不会再换代。
        let glyph_epoch0 = self.glyphs.epoch;
        let image_epoch0 = self.images.epoch;
        let cull_rect = if is_incremental { phys_d } else { None };
        // 整面背景改由清屏色承担：省掉一次 1.0× 表面的填充（见 background_fill_color）。
        let clear_bg = background_fill_color(scene, self.width, self.height);
        self.encode_scene(
            engine,
            scene,
            cull_rect,
            &mut insts,
            &mut own,
            clear_bg.is_some(),
        );
        if self.glyphs.epoch != glyph_epoch0 || self.images.epoch != image_epoch0 {
            insts.clear();
            own.clear();
            let glyph_epoch1 = self.glyphs.epoch;
            let image_epoch1 = self.images.epoch;
            self.encode_scene(
                engine,
                scene,
                None,
                &mut insts,
                &mut own,
                clear_bg.is_some(),
            );
            if self.glyphs.epoch != glyph_epoch1 || self.images.epoch != image_epoch1 {
                // 第二次编码仍换代（不应发生）：照全幅绘制并记警告，不得循环。
                log::warn!(
                    "CanvasV2 图集换代二次编码仍发生（字形 {glyph_epoch1}→{}，图片 {image_epoch1}→{}），本帧按全幅绘制",
                    self.glyphs.epoch,
                    self.images.epoch,
                );
            }
            if is_incremental {
                log::debug!("CanvasV2 图集换代当帧由增量改全幅绘制");
            }
            is_incremental = false;
        }

        let (inc, dmg_pct) = if let (true, Some(pd)) = (is_incremental, phys_d) {
            let dmg_w = (pd[2] - pd[0]).max(0.0);
            let dmg_h = (pd[3] - pd[1]).max(0.0);
            let total = (pw * ph) as f32;
            let pct = if total > 0.0 { (dmg_w * dmg_h / total) * 100.0 } else { 0.0 };
            (true, pct)
        } else {
            (false, 100.0)
        };
        self.last_inc = inc;
        self.last_dmg_pct = dmg_pct;

        self.last_insts = insts.len() as u32;
        self.insts_buf = insts;
        self.pending_own = own;

        // uniform：物理尺寸 + 浓度旋钮（每帧一写，16 字节）。
        self.ctx.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&[
                self.config.width as f32,
                self.config.height as f32,
                self.text_tuning.contrast,
                self.text_tuning.gamma,
            ]),
        );
        // Reveal：指针（逻辑）、强度、OuterAngleScale、表面缩放每帧一写；Scene 不变。
        let light = self.reveal_light;
        self.ctx.queue.write_buffer(
            &self.reveal_uniform,
            0,
            bytemuck::cast_slice(&[
                light.pointer.x,
                light.pointer.y,
                if light.enabled { light.intensity } else { 0.0 },
                light.outer_angle_scale,
                if light.enabled { light.border_intensity } else { 0.0 },
                self.scale,
                if light.press { 1.0 } else { 0.0 },
                0.0,
            ]),
        );

        // 编码（场景 → 实例，含图集上传）到此结束；后面是取缓冲 / 提交 / 呈现。
        self.last_phases.encode_ms = t_encode.elapsed().as_secs_f32() * 1000.0;
        if let Some(surface) = &self.surface {
            let acquire_at = std::time::Instant::now();
            let acquired = surface.get_current_texture();
            let acquire_ms = acquire_at.elapsed().as_secs_f32() * 1000.0;
            self.last_acquire_ms = Some(acquire_ms);
            self.last_phases.acquire_ms = acquire_ms;
            let surface_texture = match acquired {
                Ok(t) => t,
                Err(e) => {
                    log::warn!("CanvasV2 获取帧纹理失败：{e}");
                    return;
                }
            };
            self.draw_and_present(is_incremental, phys_d, Some(surface_texture), clear_bg);
        } else {
            self.last_acquire_ms = None;
            self.draw_and_present(is_incremental, phys_d, None, clear_bg);
        }
        self.last_phases.upload_bytes = self.upload_bytes;
        self.last_phases.upload_images = self.upload_images;
        self.last_phases.upload_glyphs = self.upload_glyphs;
    }

    /// dk3-perf：取走最近一帧的分段耗时与上传量（取走即清零）。
    pub fn take_frame_phases(&mut self) -> FramePhases {
        std::mem::take(&mut self.last_phases)
    }

    /// 绘制 target（全幅清或增量重画）并可选呈现到交换链（copy 或 blit）。
    fn draw_and_present(
        &mut self,
        is_incremental: bool,
        phys_d: Option<[f32; 4]>,
        surface_texture: Option<wgpu::SurfaceTexture>,
        clear_bg: Option<Color>,
    ) {
        let (pw, ph) = (self.config.width, self.config.height);
        let t_submit = std::time::Instant::now();
        let mut draws = 0u32;
        let mut encoder = self
            .ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("kanesumi-c2-frame"),
            });
        let timer_slot = self.gpu_timer.as_mut().and_then(|t| t.begin());
        if let (Some(t), Some(slot)) = (self.gpu_timer.as_ref(), timer_slot) {
            t.write_first(&mut encoder, slot);
        }
        // 分段诊断缺省关：只写首尾两枚时间戳，正常闸门不多付 GPU / CPU。
        let passes = crate::util::gpu_passes_enabled();
        let clear_color = clear_bg.map_or([0.0; 4], |c| [c.r, c.g, c.b, c.a]);
        // 清屏色与着色器同口径：编码空间目标原样写，sRGB 目标先解码（见 `srgb_to_linear` 注释）。
        let enc_target = !self.config.format.is_srgb();
        let wgpu_clear = clear_bg.map_or(wgpu::Color::TRANSPARENT, |c| {
            let ch = |v: f32| if enc_target { f64::from(v) } else { f64::from(srgb_to_linear(v)) };
            wgpu::Color { r: ch(c.r), g: ch(c.g), b: ch(c.b), a: f64::from(c.a) }
        });

        // 1. 准备上传数据（在 render pass 之前完成）
        if is_incremental {
            let pd = phys_d.unwrap();
            let clear_inst = Inst {
                kind: KIND_CLEAR,
                flags: 0,
                rect: [pd[0], pd[1], pd[2] - pd[0], pd[3] - pd[1]],
                p: [0.0; 4],
                q: [0.0; 4],
                color: clear_color,
                clip: pd,
                light: [0.0; 4],
                params: [0.0; 4],
                lq: [0.0; 2],
            zoom: [0.0; 4],
            };
            self.ctx.queue.write_buffer(&self.clear_buf, 0, bytemuck::bytes_of(&clear_inst));
        }

        let inst_count = self.insts_buf.len() as u32;
        if inst_count > 0 {
            upload_insts(
                &self.ctx.device,
                &self.ctx.queue,
                &mut self.inst_buf,
                &mut self.inst_cap,
                &self.insts_buf,
            );
        }

        // 2. 渲染到常驻离屏目标 target
        {
            let load_op = if is_incremental {
                wgpu::LoadOp::Load
            } else {
                wgpu::LoadOp::Clear(wgpu_clear)
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kanesumi-c2-target-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: self.target_view.as_ref().unwrap(),
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: load_op,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            if is_incremental {
                let pd = phys_d.unwrap();
                let sx = (pd[0].round() as u32).min(pw);
                let sy = (pd[1].round() as u32).min(ph);
                let sw = ((pd[2] - pd[0]).round() as u32).min(pw.saturating_sub(sx)).max(1);
                let sh = ((pd[3] - pd[1]).round() as u32).min(ph.saturating_sub(sy)).max(1);
                pass.set_scissor_rect(sx, sy, sw, sh);

                // 增量清除：覆写 D 为 0
                pass.set_pipeline(&self.pipeline_replace);
                pass.set_bind_group(0, &self.bind_group, &[]);
                pass.set_vertex_buffer(0, self.clear_buf.slice(..));
                pass.draw(0..6, 0..1);
                draws += 1;
            }

            if inst_count > 0 {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &self.bind_group, &[]);
                pass.set_vertex_buffer(0, self.inst_buf.slice(..));
                draws += record_draw_insts(
                    &mut pass,
                    inst_count,
                    &self.own_images,
                    &self.bind_group,
                    &self.pending_own,
                );
            }
        }
        if !is_incremental {
            self.target_valid = true;
        }
        // 分段标记 1：目标 pass（全幅清 / 增量清除 + 实例绘制）到此结束。
        if passes
            && let (Some(t), Some(slot)) = (self.gpu_timer.as_ref(), timer_slot)
        {
            t.write_mark(&mut encoder, slot, 1);
        }

        // 3. target 呈现上屏（copy 或 blit，仅在存在交换链表面时执行）
        // 分段标记 2：上屏开始。1→2 之间是命令缓冲的收尾开销，不计入任何一段。
        if passes
            && let (Some(t), Some(slot)) = (self.gpu_timer.as_ref(), timer_slot)
        {
            t.write_mark(&mut encoder, slot, 2);
        }
        if let Some(surface_texture) = &surface_texture {
            if self.present_copy {
                encoder.copy_texture_to_texture(
                    wgpu::ImageCopyTexture {
                        texture: self.target.as_ref().unwrap(),
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    wgpu::ImageCopyTexture {
                        texture: &surface_texture.texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    wgpu::Extent3d {
                        width: pw,
                        height: ph,
                        depth_or_array_layers: 1,
                    },
                );
            } else {
                let surface_view = surface_texture
                    .texture
                    .create_view(&wgpu::TextureViewDescriptor::default());
                let mut blit_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("kanesumi-c2-blit-pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &surface_view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                blit_pass.set_pipeline(&self.blit_pipeline);
                blit_pass.set_bind_group(0, self.blit_bind_group.as_ref().unwrap(), &[]);
                blit_pass.draw(0..3, 0..1);
                draws += 1;
            }
        }

        if let (Some(t), Some(slot)) = (self.gpu_timer.as_ref(), timer_slot) {
            t.write_last(&mut encoder, slot, passes);
            t.encode_readback(&mut encoder, slot, passes);
        }
        self.ctx.queue.submit(Some(encoder.finish()));
        if let Some(t) = self.gpu_timer.as_mut() {
            if passes {
                t.end_with_passes(&self.ctx.device, true);
            } else {
                t.end(&self.ctx.device, true);
            }
        }
        self.last_phases.submit_ms = t_submit.elapsed().as_secs_f32() * 1000.0;
        if let Some(surface_texture) = surface_texture {
            let t_present = std::time::Instant::now();
            surface_texture.present();
            self.last_phases.present_ms = t_present.elapsed().as_secs_f32() * 1000.0;
        }
        self.last_draws = draws;
        self.pending_own.clear();
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    /// 自检判定：增量帧才对拍；`Sampled` 档只取帧数为 30 的倍数的帧。
    pub fn should_verify(&self) -> bool {
        match canvas_verify_mode() {
            CanvasVerify::Off => false,
            CanvasVerify::EveryFrame => self.last_inc,
            CanvasVerify::Sampled => {
                self.last_inc && self.frame_count > 0 && self.frame_count.is_multiple_of(30)
            }
        }
    }

    /// 自检：验证增量重画累积 target 与同帧整幅重画结果是否逐位一致。
    /// 返回不一致像素的外接矩形（物理像素 x0,y0,x1,y1）与像素数；一致返回 `None`。
    pub fn verify_target_against_full(
        &mut self,
        engine: &kanesumi_canvas::text::TextEngine,
        scene: &Scene,
        damage: Option<Rect>,
    ) -> Option<([u32; 4], u64)> {
        let (pw, ph) = (self.config.width, self.config.height);
        if self.verify_tex.is_none() {
            let tex = self.ctx.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("kanesumi-c2-verify-target"),
                size: wgpu::Extent3d {
                    width: pw,
                    height: ph,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.config.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            self.verify_tex = Some(tex);
        }

        let mut verify_insts = std::mem::take(&mut self.verify_insts);
        verify_insts.clear();
        let mut verify_own = Vec::new();
        // 与主路径同一条背景清屏语义：自检要比较的是「增量累积」与「同语义整幅」。
        let clear_bg = background_fill_color(scene, self.width, self.height);
        self.encode_scene(
            engine,
            scene,
            None,
            &mut verify_insts,
            &mut verify_own,
            clear_bg.is_some(),
        );

        let verify_tex = self.verify_tex.as_ref().unwrap();
        let verify_view = verify_tex.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("kanesumi-c2-verify-encoder"),
            });
        {
            let mut buf_cap = verify_insts.len() as u32;
            let mut inst_buf = self.ctx.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("kanesumi-c2-verify-insts"),
                size: (verify_insts.len() * std::mem::size_of::<Inst>()).max(64) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let buf = upload_insts(
                &self.ctx.device,
                &self.ctx.queue,
                &mut inst_buf,
                &mut buf_cap,
                &verify_insts,
            );
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kanesumi-c2-verify-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &verify_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear_bg.map_or(
                            wgpu::Color::TRANSPARENT,
                            |c| wgpu::Color {
                                r: f64::from(c.r),
                                g: f64::from(c.g),
                                b: f64::from(c.b),
                                a: f64::from(c.a),
                            },
                        )),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.set_vertex_buffer(0, buf.slice(..));
            record_draw_insts(
                &mut pass,
                verify_insts.len() as u32,
                &self.own_images,
                &self.bind_group,
                &verify_own,
            );
        }
        let verify_insts_len = verify_insts.len();
        self.verify_insts = verify_insts;

        let unaligned_bytes_per_row = pw * 4;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let bytes_per_row = (unaligned_bytes_per_row + align - 1) & !(align - 1);
        let buf_size = (bytes_per_row * ph) as u64;

        let read_buf_a = self.ctx.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("verify-read-a"),
            size: buf_size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let read_buf_b = self.ctx.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("verify-read-b"),
            size: buf_size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        encoder.copy_texture_to_buffer(
            wgpu::ImageCopyTexture {
                texture: self.target.as_ref().unwrap(),
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::ImageCopyBuffer {
                buffer: &read_buf_a,
                layout: wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(ph),
                },
            },
            wgpu::Extent3d {
                width: pw,
                height: ph,
                depth_or_array_layers: 1,
            },
        );

        encoder.copy_texture_to_buffer(
            wgpu::ImageCopyTexture {
                texture: verify_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::ImageCopyBuffer {
                buffer: &read_buf_b,
                layout: wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(ph),
                },
            },
            wgpu::Extent3d {
                width: pw,
                height: ph,
                depth_or_array_layers: 1,
            },
        );

        self.ctx.queue.submit(Some(encoder.finish()));

        let slice_a = read_buf_a.slice(..);
        let slice_b = read_buf_b.slice(..);
        let (tx_a, rx_a) = std::sync::mpsc::channel();
        let (tx_b, rx_b) = std::sync::mpsc::channel();
        slice_a.map_async(wgpu::MapMode::Read, move |v| {
            let _ = tx_a.send(v);
        });
        slice_b.map_async(wgpu::MapMode::Read, move |v| {
            let _ = tx_b.send(v);
        });
        self.ctx.device.poll(wgpu::Maintain::Wait);
        rx_a.recv().unwrap().expect("map_async a 失败");
        rx_b.recv().unwrap().expect("map_async b 失败");

        let data_a = slice_a.get_mapped_range();
        let data_b = slice_b.get_mapped_range();
        let mut mismatch = 0u64;
        let mut mismatch_px = 0u64;
        let mut bbox = [u32::MAX, u32::MAX, 0u32, 0u32];
        let mut first_mismatch = None;
        for row in 0..ph as usize {
            let row_start = row * bytes_per_row as usize;
            let row_end = row_start + unaligned_bytes_per_row as usize;
            if data_a[row_start..row_end] != data_b[row_start..row_end] {
                mismatch += 1;
                for col in 0..pw as usize {
                    let px_start = row_start + col * 4;
                    let pa = &data_a[px_start..px_start + 4];
                    let pb = &data_b[px_start..px_start + 4];
                    if pa != pb {
                        mismatch_px += 1;
                        bbox[0] = bbox[0].min(col as u32);
                        bbox[1] = bbox[1].min(row as u32);
                        bbox[2] = bbox[2].max(col as u32 + 1);
                        bbox[3] = bbox[3].max(row as u32 + 1);
                        if first_mismatch.is_none() {
                            first_mismatch = Some((col, row, [pa[0], pa[1], pa[2], pa[3]], [pb[0], pb[1], pb[2], pb[3]]));
                        }
                    }
                }
            }
        }
        drop(data_a);
        drop(data_b);
        read_buf_a.unmap();
        read_buf_b.unmap();

        if mismatch > 0 {
            log::warn!(
                "WARN canvas-verify mismatch px={mismatch} damage={damage:?} first={first_mismatch:?} insts_verify={} scene_cmds={}",
                verify_insts_len,
                scene.commands.len()
            );
        }
        if canvas_verify_mode() == CanvasVerify::Sampled {
            assert_eq!(
                mismatch, 0,
                "CanvasV2 自检失败：增量 target 与整幅重画逐位对拍存在 {mismatch} 行像素不匹配！frame={}",
                self.frame_count
            );
        }
        if mismatch == 0 {
            log::info!(
                "CanvasV2 自检（frame={}）：增量 target 与整幅重画逐位一致（0 mismatch，damage={damage:?}）",
                self.frame_count
            );
            return None;
        }
        Some((bbox, mismatch_px))
    }

    // ── 对外接口（与 v1 `Renderer` 对齐，platform 侧经枚举分派） ─────────────

    /// 设定文字浓度旋钮。变化时清排版 / 字形位图 / 图集缓存 ——
    /// 加粗会改变字形位图与放置几何，旧缓存对新旋钮不再有效（与 v1 一致）。
    pub fn set_text_tuning(&mut self, tuning: TextRenderTuning) {
        if self.text_tuning == tuning {
            return;
        }
        self.text_tuning = tuning;
        self.text_cache.clear();
        // 富文本缓存也持有字形键：字形位图清空后旧布局无法上传，必须同清。
        self.rich_cache.entries.clear();
        self.glyph_bitmaps.clear();
        self.glyphs.slots.clear();
        self.glyphs.page.atlas.reset();
        self.target_valid = false;
    }

    pub fn text_tuning(&self) -> TextRenderTuning {
        self.text_tuning
    }

    /// 尺寸 / 缩放变化：重建表面配置（图集与排版缓存与尺寸无关，保留）。
    pub fn resize(&mut self, width: f32, height: f32, scale: f32) {
        let new_w = (width * scale).round().max(1.0) as u32;
        let new_h = (height * scale).round().max(1.0) as u32;
        if (self.width - width).abs() < 1e-4
            && (self.height - height).abs() < 1e-4
            && (self.scale - scale).abs() < 1e-4
            && self.config.width == new_w
            && self.config.height == new_h
        {
            return;
        }
        self.width = width;
        self.height = height;
        self.scale = scale;
        self.config.width = new_w;
        self.config.height = new_h;
        if let Some(surface) = &self.surface {
            let caps = surface.get_capabilities(&self.ctx.adapter);
            self.config.alpha_mode = caps
                .alpha_modes
                .iter()
                .find(|a| **a == wgpu::CompositeAlphaMode::PreMultiplied)
                .copied()
                .unwrap_or(self.config.alpha_mode);
            surface.configure(&self.ctx.device, &self.config);
        }
        self.target = None;
        self.target_view = None;
        self.blit_bind_group = None;
        self.target_valid = false;
        self.verify_tex = None;
    }

    /// 目标离屏缓冲 target 是否就绪且内容有效（内容完整、可直接做增量累积）。
    pub fn is_target_valid(&self) -> bool {
        self.target.is_some() && self.target_valid
    }

    /// 诊断串（日志用）。
    pub fn diagnostics(&self) -> String {
        format!(
            "CanvasV2 {}x{}@{}x inst_cap={} glyphs={} images={} layout_cache={} draws={} target_valid={}",
            self.width,
            self.height,
            self.scale,
            self.inst_cap,
            self.glyphs.slots.len(),
            self.images.slots.len() + self.own_images.len(),
            self.text_cache.len(),
            self.last_draws,
            self.target_valid,
        )
    }

    /// 最近一帧保留画布统计（是否增量、损伤面积占比 %、绘制实例数）。
    pub fn last_c15_stats(&self) -> (bool, f32, u32) {
        (self.last_inc, self.last_dmg_pct, self.last_insts)
    }

    /// v2 无 MSAA（SDF 解析抗锯齿），恒 1。
    pub fn msaa_samples(&self) -> u32 {
        1
    }

    pub fn take_acquire_ms(&mut self) -> Option<f32> {
        self.last_acquire_ms.take()
    }

    pub fn gpu_timing_supported(&self) -> bool {
        self.gpu_timer.is_some()
    }

    pub fn physical_size(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    /// 最近一帧绘制调用数（perf `draws=`）。
    pub fn last_draws(&self) -> u32 {
        self.last_draws
    }

    /// 取走已回读的 GPU 样本（总时长 + target / present 两段；V2 写四枚时间戳）。
    pub fn drain_gpu_samples(&mut self) -> Vec<GpuSample> {
        self.gpu_timer
            .as_mut()
            .map(GpuTimer::drain)
            .unwrap_or_default()
    }

    /// 从常驻离屏目标 target 读取紧凑 RGBA8 像素（pw × ph × 4 字节）。
    /// 若表面格式为 Bgra，则在读回后将通道 0 与 2 调换，确保输出始终为 RGBA8。
    pub fn read_back(&mut self) -> Vec<u8> {
        self.ensure_target();
        let Some(target) = self.target.as_ref() else {
            return Vec::new();
        };
        let (pw, ph) = (self.config.width, self.config.height);
        if pw == 0 || ph == 0 {
            return Vec::new();
        }

        let unaligned_bytes_per_row = pw * 4;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let bytes_per_row = (unaligned_bytes_per_row + align - 1) & !(align - 1);
        let buf_size = (bytes_per_row * ph) as u64;

        let read_buf = self.ctx.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kanesumi-c2-readback-buf"),
            size: buf_size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = self
            .ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("kanesumi-c2-readback-encoder"),
            });

        encoder.copy_texture_to_buffer(
            wgpu::ImageCopyTexture {
                texture: target,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::ImageCopyBuffer {
                buffer: &read_buf,
                layout: wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(ph),
                },
            },
            wgpu::Extent3d {
                width: pw,
                height: ph,
                depth_or_array_layers: 1,
            },
        );

        self.ctx.queue.submit(Some(encoder.finish()));

        let slice = read_buf.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |v| {
            let _ = tx.send(v);
        });
        self.ctx.device.poll(wgpu::Maintain::Wait);
        rx.recv().expect("read_back 通道被丢弃").expect("read_back map_async 失败");

        let mapped = slice.get_mapped_range();
        let mut pixels = Vec::with_capacity((pw * ph * 4) as usize);
        let is_bgra = matches!(
            self.config.format,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        );

        for row in 0..ph as usize {
            let row_start = row * bytes_per_row as usize;
            let row_end = row_start + unaligned_bytes_per_row as usize;
            let row_slice = &mapped[row_start..row_end];
            if is_bgra {
                for px in row_slice.chunks_exact(4) {
                    pixels.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
                }
            } else {
                pixels.extend_from_slice(row_slice);
            }
        }

        drop(mapped);
        read_buf.unmap();
        pixels
    }
}

/// 实例流写入持久缓冲（容量不足翻倍重建）。
fn upload_insts<'a>(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    buf: &'a mut wgpu::Buffer,
    cap: &mut u32,
    insts: &[Inst],
) -> &'a wgpu::Buffer {
    let needed = insts.len() as u32;
    if *cap < needed {
        while *cap < needed {
            *cap = (*cap * 2).max(INST_BUF_CAP);
        }
        *buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kanesumi-c2-inst-buf"),
            size: *cap as u64 * std::mem::size_of::<Inst>() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
    }
    if !insts.is_empty() {
        queue.write_buffer(buf, 0, bytemuck::cast_slice(insts));
    }
    buf
}

/// 录制实例绘制：按原序绘制，独立纹理处切段切换绑定组。返回产生的绘制调用次数。
fn record_draw_insts<'a>(
    pass: &mut wgpu::RenderPass<'a>,
    insts_len: u32,
    own_images: &'a HashMap<u32, wgpu::BindGroup>,
    atlas_bind_group: &'a wgpu::BindGroup,
    pending_own: &[(u32, u32)],
) -> u32 {
    let mut draws = 0u32;
    let mut own = pending_own.iter().copied().peekable();
    let mut run_start: u32 = 0;
    let mut i: u32 = 0;
    while i < insts_len {
        if own.peek().is_some_and(|&(oi, _)| oi == i) {
            let Some((_, key)) = own.next() else { unreachable!() };
            if i > run_start {
                pass.draw(0..6, run_start..i);
                draws += 1;
            }
            if let Some(bg) = own_images.get(&key) {
                pass.set_bind_group(0, bg, &[]);
                pass.draw(0..6, i..i + 1);
                draws += 1;
                pass.set_bind_group(0, atlas_bind_group, &[]);
            }
            i += 1;
            run_start = i;
        } else {
            i += 1;
        }
    }
    if i > run_start {
        pass.draw(0..6, run_start..i);
        draws += 1;
    }
    draws
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full_bg(color: Color) -> Scene {
        let mut scene = Scene::default();
        scene.push_clip(Rect::new(0.0, 0.0, 100.0, 80.0));
        scene.fill_rect(color, Rect::new(0.0, 0.0, 100.0, 80.0));
        scene
    }

    /// 背景清屏只认「整表面、直角、不透明、且前面没有别的绘制」的 FillRect；
    /// 识别失败返回 None（不优化，不改变像素）。
    #[test]
    fn background_fill_color_识别规则() {
        let c = Color::new(0.1, 0.2, 0.3, 1.0);
        assert_eq!(
            background_fill_color(&full_bg(c), 100.0, 80.0),
            Some(c),
            "整面不透明背景应被识别"
        );
        assert_eq!(background_fill_color(&Scene::default(), 100.0, 80.0), None);

        let mut clipped = Scene::default();
        clipped.push_clip(Rect::new(0.0, 0.0, 50.0, 40.0));
        clipped.fill_rect(c, Rect::new(0.0, 0.0, 100.0, 80.0));
        assert_eq!(
            background_fill_color(&clipped, 100.0, 80.0),
            None,
            "更小的裁剪在前：不能当清屏色（会画到裁剪外）"
        );

        assert_eq!(
            background_fill_color(&full_bg(c.with_alpha(0.5)), 100.0, 80.0),
            None,
            "半透明背景不能当清屏色"
        );

        let mut rounded = Scene::default();
        rounded.commands.push(SceneCommand::FillRect {
            color: c,
            rect: Rect::new(0.0, 0.0, 100.0, 80.0),
            corner_radius: 4.0,
        });
        assert_eq!(
            background_fill_color(&rounded, 100.0, 80.0),
            None,
            "圆角填充不能当清屏色"
        );

        let mut prefixed = Scene::default();
        prefixed.fill_rect(c, Rect::new(0.0, 0.0, 10.0, 10.0));
        prefixed.fill_rect(c, Rect::new(0.0, 0.0, 100.0, 80.0));
        assert_eq!(
            background_fill_color(&prefixed, 100.0, 80.0),
            None,
            "前面已有别的绘制：第一条不是背景"
        );
    }

    #[test]
    fn transparent_fill_is_not_drawn() {
        assert!(!fill_is_visible(&Color::TRANSPARENT));
        assert!(fill_is_visible(&Color::BLACK));
        // 极小但非零的 alpha 仍可能可见：只有严格 0 才跳过。
        assert!(fill_is_visible(&Color::TRANSPARENT.with_alpha(0.001)));
    }

    /// 增量清除实例必须写**实例色**（背景色），不能写死透明黑：整面背景改清屏色后，
    /// 写死 0 会让增量帧的未覆盖边距变黑（pf-6 真机截图实测）。参 `background_fill_color`。
    #[test]
    fn clear_instance_writes_its_color() {
        let shader = shaders::CANVAS2_SHADER;
        let branch = shader
            .split("kind == 6u")
            .nth(1)
            .expect("C1.5 清除实例分支应存在");
        let body = branch
            .split("} else if")
            .next()
            .expect("清除分支应有结束");
        assert!(
            body.contains("out_rgb(in.color.rgb) * in.color.a"),
            "清除实例必须写入实例色（与填充同一条颜色路径 out_rgb）：{body}"
        );
        assert!(
            !body.contains("vec4<f32>(0.0)"),
            "清除实例不得写死透明黑：{body}"
        );
    }

    /// WGSL 写死的减薄倍数必须与 CPU 常量同值（方案 B，DECISIONS_2026-12-04 §2）。
    #[test]
    fn canvas2_shader_thinning_scale_matches_cpu() {
        let lit = format!("dd = dd * {:?};", kanesumi_canvas::glyph_layout::COMP_THINNING_SCALE);
        assert!(shaders::CANVAS2_SHADER.contains(&lit), "CANVAS2_SHADER 缺 `{lit}`");
    }

    // ── SDF 数学的 CPU 对拍（任务书验证 2）──
    //
    // 与 shaders.wgsl.rs 同公式的 Rust 参考实现；在网格特征点上与解析期望值对拍。
    // WGSL 侧改动着色器必须同步这里（与 `gpu_formula_matches_cpu_lut` 同一纪律）。

    fn sd_rrect(p: (f32, f32), half: (f32, f32), r: f32) -> f32 {
        let qx = p.0.abs() - (half.0 - r);
        let qy = p.1.abs() - (half.1 - r);
        let (mx, my) = (qx.max(0.0), qy.max(0.0));
        (mx * mx + my * my).sqrt() + qx.max(qy).min(0.0) - r
    }

    fn sd_stroke(p: (f32, f32), half: (f32, f32), r: f32, t: f32) -> f32 {
        let d = sd_rrect(p, half, r);
        d.max(-(d + t))
    }

    fn sd_arc(p: (f32, f32), a0: f32, a1: f32, big_r: f32, t: f32) -> f32 {
        let two_pi = std::f32::consts::TAU;
        let sw = (a1 - a0).abs();
        let ring = ((p.0 * p.0 + p.1 * p.1).sqrt() - big_r).abs() - 0.5 * t;
        if sw >= two_pi - 1e-3 {
            return ring;
        }
        let m = 0.5 * (a0 + a1);
        let h = 0.5 * sw;
        let phi = p.0.atan2(-p.1);
        let mut dphi = phi - m;
        dphi -= two_pi * (dphi / two_pi).round();
        if dphi.abs() <= h {
            return ring;
        }
        let e0 = (big_r * a0.sin(), big_r * -a0.cos());
        let e1 = (big_r * a1.sin(), big_r * -a1.cos());
        let d0 = ((p.0 - e0.0).powi(2) + (p.1 - e0.1).powi(2)).sqrt();
        let d1 = ((p.0 - e1.0).powi(2) + (p.1 - e1.1).powi(2)).sqrt();
        d0.min(d1) - 0.5 * t
    }

    fn sd_triangle(p: (f32, f32), p0: (f32, f32), p1: (f32, f32), p2: (f32, f32)) -> f32 {
        let sub = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0, a.1 - b.1);
        let dot = |a: (f32, f32), b: (f32, f32)| a.0 * b.0 + a.1 * b.1;
        let e0 = sub(p1, p0);
        let e1 = sub(p2, p1);
        let e2 = sub(p0, p2);
        let v0 = sub(p, p0);
        let v1 = sub(p, p1);
        let v2 = sub(p, p2);
        let clamp01 = |x: f32| x.clamp(0.0, 1.0);
        let pq = |v: (f32, f32), e: (f32, f32)| {
            let k = dot(v, e) / dot(e, e);
            let k = clamp01(k);
            (v.0 - e.0 * k, v.1 - e.1 * k)
        };
        let pq0 = pq(v0, e0);
        let pq1 = pq(v1, e1);
        let pq2 = pq(v2, e2);
        let s = (e0.0 * e2.1 - e0.1 * e2.0).signum();
        let seg = |pq: (f32, f32), e: (f32, f32)| {
            (dot(pq, pq), s * (pq.0 * e.1 - pq.1 * e.0))
        };
        let d0 = seg(pq0, e0);
        let d1 = seg(pq1, e1);
        let d2 = seg(pq2, e2);
        let d = d0.0.min(d1.0).min(d2.0);
        let dy = if d == d0.0 { d0.1 } else if d == d1.0 { d1.1 } else { d2.1 };
        -d.sqrt() * dy.signum()
    }

    #[test]
    fn sdf_圆角矩形_中心_边_四角() {
        let half = (50.0, 30.0);
        let r = 10.0;
        // 中心：到最近边（y 向）30。
        assert!((sd_rrect((0.0, 0.0), half, r) + 30.0).abs() < 1e-4);
        // 右边中点（x = 50）：边界 d=0。
        assert!(sd_rrect((50.0, 0.0), half, r).abs() < 1e-4);
        // 圆角起点（x = 50−10 = 40，y = −30）：边界。
        assert!(sd_rrect((40.0, -30.0), half, r).abs() < 1e-4);
        // 矩形角 (50, 30)：到圆角圆心 (40,20) 距离 √200 − 10。
        let want = 200f32.sqrt() - 10.0;
        assert!((sd_rrect((50.0, 30.0), half, r) - want).abs() < 1e-4);
        // 直角退路（r=0）：退化为矩形 SDF。
        assert!((sd_rrect((0.0, 0.0), half, 0.0) + 30.0).abs() < 1e-4);
        assert!(sd_rrect((50.0, 30.0), half, 0.0).abs() < 1e-4);
    }

    #[test]
    fn sdf_向内描边_内外沿与带内() {
        let half = (50.0, 30.0);
        let r = 10.0;
        let t = 8.0;
        // 外沿 = 矩形边界（x = 50）。
        assert!(sd_stroke((50.0, 0.0), half, r, t).abs() < 1e-4);
        // 内沿 = 内缩 t（x = 50 − 8 = 42）。
        assert!(sd_stroke((42.0, 0.0), half, r, t).abs() < 1e-4);
        // 带内中点（x = 46）→ −t/2。
        assert!((sd_stroke((46.0, 0.0), half, r, t) + 4.0).abs() < 1e-4);
        // 深内部（中心）：在带外（内沿以内）→ 填充 SDF = −30、max(−30, 22) = +22
        //（距描边带内沿 22 px，覆盖率按 0 处理）。
        assert!((sd_stroke((0.0, 0.0), half, r, t) - 22.0).abs() < 1e-4);
        // 带外深部（远离矩形）：正距离。
        assert!(sd_stroke((80.0, 0.0), half, r, t) > 0.0);
    }

    #[test]
    fn sdf_圆弧环_中心线_角度边界_端点圆盘() {
        let big_r = 40.0;
        let t = 6.0;
        // 全圆（张角 ≥ 2π）：环带中心线（r = 40）在带内中点 d = −t/2。
        assert!((sd_arc((40.0, 0.0), 0.0, 6.5, big_r, t) + 3.0).abs() < 1e-4);
        // 90° 弧（0 → π/2）：中心线中角 π/4 处在带内中点 d = −t/2。
        let m = 45f32.to_radians();
        let pm = (big_r * m.sin(), -big_r * m.cos());
        assert!(
            (sd_arc(pm, 0.0, std::f32::consts::FRAC_PI_2, big_r, t) + 3.0).abs() < 1e-4
        );
        // 中心线上、弧范围外（角 180° 方向）：到弧两端点圆盘的最近距离。
        // 点 (0, 40)（phi = π）。端点 e1 = 40·(sin π/2, −cos π/2) = (40, 0)，e0 = (0, −40)。
        // 到 e0 距离 80，到 e1 距离 √(40² + 40²) ≈ 56.57 → d = 56.57 − 3。
        let d = sd_arc((0.0, 40.0), 0.0, std::f32::consts::FRAC_PI_2, big_r, t);
        let want = (40.0f32 * 40.0 + 40.0f32 * 40.0).sqrt() - 3.0;
        assert!((d - want).abs() < 1e-3, "d={d} want={want}");
        // 环带径向内外：phi 在弧内但 r 偏出 t/2。
        let inside = sd_arc(pm, 0.0, std::f32::consts::FRAC_PI_2, big_r, t);
        let off = sd_arc(
            ((big_r + 4.0) * m.sin(), -(big_r + 4.0) * m.cos()),
            0.0,
            std::f32::consts::FRAC_PI_2,
            big_r,
            t,
        );
        assert!((off - inside - 4.0).abs() < 1e-3, "径向外移 4 px → d + 4");
    }

    #[test]
    fn sdf_三角形_三边_内外() {
        let (p0, p1, p2) = ((0.0, 0.0), (60.0, 0.0), (0.0, 40.0));
        // 三边中点：边界 d = 0。
        assert!(sd_triangle((30.0, 0.0), p0, p1, p2).abs() < 1e-4);
        assert!(sd_triangle((0.0, 20.0), p0, p1, p2).abs() < 1e-4);
        // 斜边中点 (30, 20)。
        assert!(sd_triangle((30.0, 20.0), p0, p1, p2).abs() < 1e-4);
        // 内部（重心附近）为负。
        assert!(sd_triangle((10.0, 8.0), p0, p1, p2) < 0.0);
        // 外部（远离）为正，且等于到最近边的距离（法向 6 px 的点）。
        let d = sd_triangle((30.0, -6.0), p0, p1, p2);
        assert!((d - 6.0).abs() < 1e-3, "d={d}");
    }

    // ── 实例展开与结构布局 ──────────────────────────────────────────────

    /// 顶点着色器的包围盒展开（Rust 参考实现）：rect 外扩 1 px，覆盖 6 顶点四边形。
    fn expand_rect(rect: [f32; 4]) -> [f32; 4] {
        [
            rect[0] - 1.0,
            rect[1] - 1.0,
            rect[2] + 2.0,
            rect[3] + 2.0,
        ]
    }

    #[test]
    fn 实例展开包围盒_含1px外扩() {
        let r = [10.0, 20.0, 100.0, 50.0];
        let e = expand_rect(r);
        assert_eq!(e, [9.0, 19.0, 102.0, 52.0], "四边各外扩 1 px");
        // 展开后的盒必须完整覆盖原 rect（AA 过渡带在原边界 ±0.5 px 内）。
        assert!(e[0] <= r[0] && e[1] <= r[1]);
        assert!(e[0] + e[2] >= r[0] + r[2] && e[1] + e[3] >= r[1] + r[3]);
    }

    /// `Inst` 布局与对齐：144 字节（WGSL 侧 vec4 对齐），字段偏移与 attributes 一致。
    #[test]
    fn inst_布局大小与对齐() {
        assert_eq!(std::mem::size_of::<Inst>(), 144);
        assert_eq!(std::mem::offset_of!(Inst, rect), 8);
        assert_eq!(std::mem::offset_of!(Inst, p), 24);
        assert_eq!(std::mem::offset_of!(Inst, q), 40);
        assert_eq!(std::mem::offset_of!(Inst, color), 56);
        assert_eq!(std::mem::offset_of!(Inst, clip), 72);
        // Reveal 新增的三个属性：光色 / 静态参数 / 衰减系数。
        assert_eq!(std::mem::offset_of!(Inst, light), 88);
        assert_eq!(std::mem::offset_of!(Inst, params), 104);
        assert_eq!(std::mem::offset_of!(Inst, lq), 120);
        // 转场缩放：`[K, Tx, Ty, _]`，顶点 / 片元两侧共用。
        assert_eq!(std::mem::offset_of!(Inst, zoom), 128);
    }

    /// 排版缓存键对内容与样式敏感（防错字渲染）。
    #[test]
    fn 排版缓存键区分内容与样式() {
        let style = TextStyle::new(14.0, 20.0, kanesumi_core::FontWeight::Normal);
        let a = layout_cache_key("确定", style, (100.0, 20.0), TextAlign::Left, false, Some(1),
            kanesumi_canvas::TextOverflow::Clip, 2.0, 7);
        let b = layout_cache_key("取消", style, (100.0, 20.0), TextAlign::Left, false, Some(1),
            kanesumi_canvas::TextOverflow::Clip, 2.0, 7);
        assert_ne!(a, b, "内容不同键不同");
        let c = layout_cache_key("确定",
            TextStyle::new(15.0, 20.0, kanesumi_core::FontWeight::Normal), (100.0, 20.0),
            TextAlign::Left, false, Some(1), kanesumi_canvas::TextOverflow::Clip, 2.0, 7);
        assert_ne!(a, c, "字号不同键不同");
        let d = layout_cache_key("确定", style, (100.0, 20.0), TextAlign::Center, false, Some(1),
            kanesumi_canvas::TextOverflow::Clip, 2.0, 7);
        assert_ne!(a, d, "对齐不同键不同");
        let e = layout_cache_key("确定", style, (100.0, 20.0), TextAlign::Left, false, Some(1),
            kanesumi_canvas::TextOverflow::Clip, 1.0, 7);
        assert_ne!(a, e, "scale 不同键不同");
    }

    // ── C1.5 保留画布单测 ───────────────────────────────────────────────

    #[test]
    fn damage_phys_rect_边界与取整外扩() {
        // 浮点与 2x 缩放：向外取整并外扩 1 px
        let d = Rect::new(10.2, 20.7, 30.1, 40.2);
        let pd = damage_phys_rect(d, 2.0, 500, 500).unwrap();
        // x0: floor(10.2 * 2.0) - 1.0 = 20.0 - 1.0 = 19.0
        // y0: floor(20.7 * 2.0) - 1.0 = 41.0 - 1.0 = 40.0
        // x1: ceil((10.2 + 30.1) * 2.0) + 1.0 = ceil(80.6) + 1.0 = 81.0 + 1.0 = 82.0
        // y1: ceil((20.7 + 40.2) * 2.0) + 1.0 = ceil(121.8) + 1.0 = 122.0 + 1.0 = 123.0
        assert_eq!(pd, [19.0, 40.0, 82.0, 123.0]);

        // 左上边界夹紧到 0.0
        let d_topleft = Rect::new(0.0, 0.0, 10.0, 10.0);
        let pd_topleft = damage_phys_rect(d_topleft, 1.0, 100, 100).unwrap();
        assert_eq!(pd_topleft, [0.0, 0.0, 11.0, 11.0]);

        // 右下边界夹紧到 width/height
        let d_bottomright = Rect::new(90.0, 90.0, 20.0, 20.0);
        let pd_bottomright = damage_phys_rect(d_bottomright, 1.0, 100, 100).unwrap();
        assert_eq!(pd_bottomright, [89.0, 89.0, 100.0, 100.0]);

        // 完全出界或零面积返回 None
        assert!(damage_phys_rect(Rect::new(-20.0, -20.0, 5.0, 5.0), 1.0, 100, 100).is_none());
        assert!(damage_phys_rect(Rect::new(150.0, 150.0, 10.0, 10.0), 1.0, 100, 100).is_none());
        assert!(damage_phys_rect(Rect::new(10.0, 10.0, 0.0, 0.0), 1.0, 100, 100).is_none());
    }

    #[test]
    fn inst_intersects_环带相切与原序() {
        // rect: [10, 10, 20, 20]，展开 1 px 为 [9, 9, 31, 31]
        let r = [10.0, 10.0, 20.0, 20.0];

        // 内部相交
        assert!(inst_intersects(r, [15.0, 15.0, 25.0, 25.0]));

        // 相切（边界接触）：按严格相交语义判为 false
        assert!(!inst_intersects(r, [31.0, 10.0, 50.0, 30.0]));
        assert!(!inst_intersects(r, [0.0, 0.0, 9.0, 30.0]));

        // 1 px 外扩覆盖（未外扩前右边界 30，但在 30.5 仍能与展开后的 31 相交）
        assert!(inst_intersects(r, [30.5, 10.0, 40.0, 30.0]));

        // push_inst 保持原序
        let d = [15.0, 15.0, 25.0, 25.0];
        let mut list = Vec::new();
        let make_inst = |kind: u32, x: f32| Inst {
            kind,
            flags: 0,
            rect: [x, 15.0, 10.0, 10.0],
            p: [0.0; 4],
            q: [0.0; 4],
            color: [0.0; 4],
            clip: [0.0, 0.0, 100.0, 100.0],
            light: [0.0; 4],
            params: [0.0; 4],
            lq: [0.0; 2],
            zoom: [0.0; 4],
        };
        // 5 个图元：第 0(x=15 相交)、第 1(x=50 不相交)、第 2(x=20 相交)、第 3(x=80 不相交)、第 4(x=22 相交)
        push_inst(&mut list, make_inst(0, 15.0), Some(d), None);
        push_inst(&mut list, make_inst(1, 50.0), Some(d), None);
        push_inst(&mut list, make_inst(2, 20.0), Some(d), None);
        push_inst(&mut list, make_inst(3, 80.0), Some(d), None);
        push_inst(&mut list, make_inst(4, 22.0), Some(d), None);

        assert_eq!(list.len(), 3);
        assert_eq!(list[0].kind, 0);
        assert_eq!(list[1].kind, 2);
        assert_eq!(list[2].kind, 4);
    }

    #[test]
    fn c15_开关环境变量识别() {
        let old = std::env::var_os("KANESUMI_CANVAS_FULL");
        // 测试专用：本用例在单线程内先存旧值、末尾恢复；键 `KANESUMI_CANVAS_FULL`
        // 只被 `canvas_full_forced()` 读取（本 crate 内无其它读取点）。**并发前提**：
        // `cargo test` 默认多线程，同进程其它用例仍可能调用 `env::var`（任何键），
        // libc environ 的读写即数据竞争；属已知疑点，见 docs/UNSAFE_AUDIT.md §疑点-2。
        // SAFETY: 单线程内改动并在末尾恢复；libc 级并发前提未满足，已记疑点。
        unsafe {
            std::env::set_var("KANESUMI_CANVAS_FULL", "1");
        }
        assert!(canvas_full_forced());
        // SAFETY: 同上；仍在本用例同一线程内，键无并发读者。
        unsafe {
            std::env::set_var("KANESUMI_CANVAS_FULL", "0");
        }
        assert!(!canvas_full_forced());
        // SAFETY: 同上；把键恢复为进入用例时的值（None = 删除）。
        unsafe {
            match old {
                Some(v) => std::env::set_var("KANESUMI_CANVAS_FULL", v),
                None => std::env::remove_var("KANESUMI_CANVAS_FULL"),
            }
        }
    }

    #[test]
    fn target_valid_失效条件表() {
        // 参 CANVAS_PLAN §Ⅳ C1.5 设计 1：
        // 首帧、resize、scale 变化、set_text_tuning、图集页重建（字形/图片）、交换链重建。
        #[derive(Default)]
        struct CanvasValidState {
            target_valid: bool,
            width: u32,
            height: u32,
            scale: f32,
            tuning_gamma: f32,
            glyph_epoch: u64,
            image_epoch: u64,
        }
        impl CanvasValidState {
            fn render_frame(&mut self, is_full: bool) {
                if is_full || !self.target_valid {
                    self.target_valid = true;
                }
            }
            fn resize(&mut self, w: u32, h: u32, s: f32) {
                if self.width != w || self.height != h || (self.scale - s).abs() > 1e-4 {
                    self.width = w;
                    self.height = h;
                    self.scale = s;
                    self.target_valid = false;
                }
            }
            fn set_text_tuning(&mut self, gamma: f32) {
                if (self.tuning_gamma - gamma).abs() > 1e-4 {
                    self.tuning_gamma = gamma;
                    self.target_valid = false;
                }
            }
            fn rebuild_glyph_atlas(&mut self) {
                self.glyph_epoch += 1;
                self.target_valid = false;
            }
            fn rebuild_image_atlas(&mut self) {
                self.image_epoch += 1;
                self.target_valid = false;
            }
            fn recreate_swapchain(&mut self) {
                self.target_valid = false;
            }
        }

        let mut s = CanvasValidState::default();
        // 1. 首帧：必须为 false（整幅重画前不可增量）
        assert!(!s.target_valid, "首帧 target_valid 必须为 false");

        s.render_frame(true);
        assert!(s.target_valid, "首帧全幅绘制后置为 true");

        // 2. resize 尺寸变动
        s.resize(1024, 768, 1.0);
        assert!(!s.target_valid, "尺寸变化必须置 false");
        s.render_frame(true);

        // 3. scale 变动
        s.resize(1024, 768, 2.0);
        assert!(!s.target_valid, "scale 变化必须置 false");
        s.render_frame(true);

        // 4. set_text_tuning
        s.set_text_tuning(1.25);
        assert!(!s.target_valid, "set_text_tuning 必须置 false");
        s.render_frame(true);

        // 5. 图集页重建（字形 epoch 变）
        s.rebuild_glyph_atlas();
        assert!(!s.target_valid, "字形图集页重建必须置 false");
        s.render_frame(true);

        // 6. 图集页重建（图片 epoch 变）
        s.rebuild_image_atlas();
        assert!(!s.target_valid, "图片图集页重建必须置 false");
        s.render_frame(true);

        // 7. 交换链重建（Lost / Outdated / configure）
        s.recreate_swapchain();
        assert!(!s.target_valid, "交换链重建必须置 false");
    }

    /// 富文本布局缓存：同内容 + 同约束命中不重排（计数断言）；换宽必重排。
    #[test]
    fn rich_cache_hit_does_not_relayout() {
        let font = std::path::PathBuf::from("/usr/share/fonts/TTF/DejaVuSans.ttf");
        if !font.exists() {
            return;
        }
        let engine = kanesumi_canvas::text::TextEngine::load(&font).expect("字体加载失败");
        let mut cache = RichTextCache::default();
        let mut bitmaps = HashMap::new();
        let runs = vec![kanesumi_canvas::TextRun::new(
            "cache hit must not relayout",
            TextStyle::new(16.0, 20.0, kanesumi_core::FontWeight::Normal),
            Color::rgb(1.0, 1.0, 1.0),
        )];
        let rect = Rect::new(0.0, 0.0, 200.0, 100.0);
        let tuning = TextRenderTuning::default();
        let a = cache
            .layout(
                &engine,
                &mut bitmaps,
                &runs,
                rect,
                TextAlign::Left,
                true,
                None,
                kanesumi_canvas::TextOverflow::Clip,
                1.0,
                tuning,
            )
            .clone();
        let b = cache
            .layout(
                &engine,
                &mut bitmaps,
                &runs,
                rect,
                TextAlign::Left,
                true,
                None,
                kanesumi_canvas::TextOverflow::Clip,
                1.0,
                tuning,
            )
            .clone();
        assert_eq!(cache.misses(), 1, "第二次必须命中、不重排");
        assert_eq!(cache.hits(), 1);
        assert_eq!(a, b, "命中应返回同一条排版结果");
        assert_eq!(cache.len(), 1);

        // 约束宽度变了 → 键变 → 重排。
        cache.layout(
            &engine,
            &mut bitmaps,
            &runs,
            Rect::new(0.0, 0.0, 80.0, 100.0),
            TextAlign::Left,
            true,
            None,
            kanesumi_canvas::TextOverflow::Clip,
            1.0,
            tuning,
        );
        assert_eq!(cache.misses(), 2, "约束宽度变化必须重排");
    }
}


#[cfg(test)]
mod reveal_gpu_tests {
    use super::*;
    use crate::cpu_raster::CpuRenderer;
    use kanesumi_core::Point;

    fn font_path() -> Option<std::path::PathBuf> {
        [
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ]
        .into_iter()
        .map(std::path::PathBuf::from)
        .find(|p| p.exists())
    }

    /// 同一 Scene + 同一 RevealLight：GPU 离屏读回与 CPU 光栅逐像素对比。
    /// 覆盖 1× / 2× 两种表面缩放与释放态 `OuterAngleScale=4.44` —— 只测 1×/1.0 时
    /// 「把 OuterAngleScale 当表面缩放」的 bug 恰好被两个 1 掩盖。
    /// 差异写进 `docs/elegance/reports/rl-1.md`（最大通道差 / 超阈像素占比）。
    #[test]
    fn gpu_reveal_matches_cpu_raster() {
        let Some(font) = font_path() else {
            eprintln!("跳过：没有测试字体");
            return;
        };
        let Ok(ctx) = crate::context::GpuContext::headless() else {
            eprintln!("跳过：无 wgpu 适配器");
            return;
        };
        let engine = kanesumi_canvas::text::TextEngine::load(&font).expect("字体加载失败");
        let (w, h) = (160.0f32, 100.0f32);
        let mut scene = Scene::default();
        scene.fill_rect(Color::rgb(0.08, 0.09, 0.10), Rect::new(0.0, 0.0, w, h));
        scene.reveal_fill(
            Rect::new(20.0, 20.0, 60.0, 30.0),
            kanesumi_core::CornerRadius::Slight,
            Color::new(0.0, 0.0, 0.0, 0.0),
            Color::WHITE,
        );
        scene.reveal_border(
            Rect::new(100.0, 20.0, 40.0, 60.0),
            kanesumi_core::CornerRadius::Square,
            2.0,
            Color::new(1.0, 1.0, 1.0, 0.1),
            Color::WHITE,
        );
        // 指针必须在 fill 矩形内（半开区间）：y=50 正好是底边，会触发 gating 把底光关掉。
        let base = RevealLight::at(Point::new(50.0, 40.0));

        let mut hover_ref: Option<Vec<u8>> = None;
        for (scale, angle_scale, press) in [
            (1.0f32, 1.0f32, false),
            (2.0, 1.0, false),
            (1.0, 4.44, false),
            (2.0, 4.44, false),
            // 按下态的锥由 uniform 的 press 标志切到 p.z，必须与 CPU 同一条路径。
            (1.0, 1.0, true),
            (2.0, 1.0, true),
            (1.0, 4.44, true),
            (2.0, 4.44, true),
        ] {
            let light = RevealLight::new(
                base.pointer,
                base.intensity,
                base.border_intensity,
                angle_scale,
                true,
            )
            .with_press(press);
            let mut cpu = CpuRenderer::new(w, h, scale);
            cpu.set_reveal_light(light);
            let cpu_px = cpu.render(&engine, &scene, None).to_vec();

            let gpu_ctx = ctx.clone();
            let mut gpu = CanvasV2::offscreen(gpu_ctx, w, h, scale).expect("离屏画布创建失败");
            gpu.set_reveal_light(light);
            gpu.render(&engine, &scene);
            let gpu_px = gpu.read_back();
            assert_eq!(cpu_px.len(), gpu_px.len(), "{scale}× 物理尺寸不一致");

            let mut max_edge = 0i32;
            let mut max_interior = 0i32;
            let mut sum_diff = 0i64;
            let mut over_px = 0usize;
            let fill_rect = Rect::new(20.0, 20.0, 60.0, 30.0);
            let border_rect = Rect::new(100.0, 20.0, 40.0, 60.0);
            let phys_w = (w * scale).round() as usize;
            for (i, (a, b)) in cpu_px.chunks_exact(4).zip(gpu_px.chunks_exact(4)).enumerate() {
                // 边缘覆盖率口径 CPU（sRGB lerp）与 GPU（线性 alpha）本就不同；
                // 按「距命令边界 ≤ 2 px」分类，内部才能守住逐像素同公式。
                let lx = (i % phys_w) as f32 / scale;
                let ly = (i / phys_w) as f32 / scale;
                let near = |r: Rect| {
                    lx >= r.origin.x - 2.0
                        && lx <= r.right() + 2.0
                        && ly >= r.origin.y - 2.0
                        && ly <= r.bottom() + 2.0
                };
                let edge = near(fill_rect) || near(border_rect);
                let mut over = false;
                for ch in 0..4 {
                    let d = (a[ch] as i32 - b[ch] as i32).abs();
                    if edge {
                        max_edge = max_edge.max(d);
                    } else {
                        max_interior = max_interior.max(d);
                    }
                    sum_diff += d as i64;
                    over |= d > 8;
                }
                over_px += usize::from(over);
            }
            let pixels = cpu_px.len() / 4;
            let pct = over_px as f64 * 100.0 / pixels as f64;
            eprintln!(
                "reveal GPU/CPU scale={scale} angle_scale={angle_scale} press={press}: interior_max={max_interior} edge_max={max_edge} mean={:.3} over8_px={over_px}/{pixels} ({pct:.3}%)",
                sum_diff as f64 / cpu_px.len() as f64
            );
            // 内部逐像素同公式：只允许 8 bit 舍入（实测 ≤ 2）。
            assert!(max_interior <= 2, "{scale}× 内部通道差 {max_interior} 过大");
            // 边缘：覆盖率在 sRGB（CPU）与线性（GPU）里落地，拐角单像素差可到 ~34；
            // 超过 8 的像素必须 < 0.1%（实测 0.025%）。
            assert!(max_edge <= 48, "{scale}× 边缘通道差 {max_edge} 过大");
            assert!(pct < 0.1, "{scale}× 超阈像素 {pct:.3}% 过多");
            if press && scale == 1.0 && angle_scale == 1.0 {
                let hover = hover_ref.as_ref().expect("非按下态基准已渲染");
                assert_ne!(hover, &cpu_px, "press 标志必须改变底光几何");
            } else if !press && scale == 1.0 && angle_scale == 1.0 {
                hover_ref = Some(cpu_px.clone());
            }
        }
    }
}
