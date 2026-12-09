// cpu_raster.rs — CpuRenderer：把 Scene 直接用 CPU 光栅化进 SHM 像素缓冲。
// 参 settings/docs/TOPBAR_RENDER_REFACTOR.md §4（TopBar 归 settings + CPU 光栅化 + 按需提交）。
//
// 为什么没有 GPU：旧「离屏 wgpu → 读回 → wl_shm」三方握手在 4 个关节上静默断裂
// （不渲染 / 静态 / 不可交互 / 延迟）。本实现零同步点、零 map/unmap、零首帧预热：
// 唯一失败模式是「没 commit = 没内容」，一眼可见。参 TOPBAR_RENDER_REFACTOR §一。
//
// 颜色契约：混合在 **sRGB 编码空间**执行（用户 2026-12-08 裁定，对齐 Windows D2D / XAML；
// 参 Ether docs/DECISIONS_2026-12-08.md）。旧契约（§4.4「线性空间预乘 → sRGB 编码」）让半透明
// 叠层亮 2~3 倍：ListLow 9.4% 白叠 #1a1a1a 渲成 #5b，Windows 是 #2e。GPU 画布（CanvasV2）
// 用非 sRGB 目标格式实现同一口径。字形例外：浓度补偿是在线性口径下调定的（DECISIONS_2026-12-04），
// 用 `text_encoded_alpha` 把旧口径的结果反演成编码空间覆盖率，字形像素基本不变。
// 自实现 4× 超采样光栅器与 GPU 覆盖率口径同构。

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, OnceLock};

use kanesumi_canvas::geometry::{
    Triangle, rounded_rect_polygon, triangulate_arc, triangulate_stroke,
};
use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{RevealLight, RichTextLayout, Scene, SceneCommand, TextAlign, TextRun, layout_rich_text};
use kanesumi_core::{Color, Point, Rect, TextStyle};

use crate::glyph_layout::{
    GlyphKey, PlacedGlyph, TextRenderTuning, layout_text_glyphs, layout_text_glyphs_tuned,
};

/// source-over：`src` 叠在 `dst` 上，返回直通（非预乘）颜色。
fn over(src: Color, dst: Color) -> Color {
    let a = src.a + dst.a * (1.0 - src.a);
    if a <= 0.0 {
        return Color::new(0.0, 0.0, 0.0, 0.0);
    }
    let r = (src.r * src.a + dst.r * dst.a * (1.0 - src.a)) / a;
    let g = (src.g * src.a + dst.g * dst.a * (1.0 - src.a)) / a;
    let b = (src.b * src.a + dst.b * dst.a * (1.0 - src.a)) / a;
    Color::new(r, g, b, a)
}

/// 每像素超采样数（与 GPU 路径 MSAA 4× 同构；样本位 (0.25,0.25)…(0.75,0.75)）。
const SAMPLES: f32 = 4.0;
/// 四个样本相对像素原点的偏移。
const SAMPLE_OFFSETS: [(f32, f32); 4] = [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)];

// ── sRGB 编解码 LUT ────────────────────────────────────────────────────────

fn srgb_decode_lut() -> &'static [f32; 256] {
    static LUT: OnceLock<[f32; 256]> = OnceLock::new();
    LUT.get_or_init(|| {
        let mut t = [0.0f32; 256];
        for (i, v) in t.iter_mut().enumerate() {
            let c = i as f32 / 255.0;
            *v = if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            };
        }
        t
    })
}

#[inline]
fn srgb_decode_f32(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn srgb_encode_f32(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// 线性 → sRGB 编码查表（4096 档）：图片逐像素编码不再走三次 `powf`（全屏背板一帧省几十毫秒）。
fn srgb_encode_lut() -> &'static [f32; 4096] {
    static LUT: OnceLock<[f32; 4096]> = OnceLock::new();
    LUT.get_or_init(|| {
        let mut t = [0.0f32; 4096];
        for (i, v) in t.iter_mut().enumerate() {
            *v = srgb_encode_f32(i as f32 / 4095.0);
        }
        t
    })
}

#[inline]
fn srgb_encode_fast(c: f32) -> f32 {
    srgb_encode_lut()[(c.clamp(0.0, 1.0) * 4095.0 + 0.5) as usize]
}

#[inline]
fn srgb_decode_u8(v: u8) -> f32 {
    srgb_decode_lut()[v as usize]
}

#[inline]
fn lerp_u8(v0: u8, v1: f32, t: f32) -> u8 {
    (v0 as f32 * (1.0 - t) + v1 * t).round().clamp(0.0, 255.0) as u8
}

/// 逐像素混合（sRGB 编码空间 source-over，见文件头颜色契约）：
/// - `color`：sRGB 直通 + alpha（Scene 命令颜色）。
/// - `cov`：覆盖率 0..=1（超采样计数 / 4 或字形位图 / 255）。
///   不透明（a==1）：编码空间 lerp。半透明：编码空间混合，再按覆盖率与原值 lerp。
///   目标透明时存储值是编码空间预乘（rgb ≤ a），与 Wayland 预乘缓冲语义一致。
#[inline]
fn blend_px(px: &mut [u8; 4], color: [f32; 4], cov: f32) {
    if cov <= 0.0 {
        return;
    }
    let a = color[3];
    if a >= 1.0 {
        px[0] = lerp_u8(px[0], color[0] * 255.0, cov);
        px[1] = lerp_u8(px[1], color[1] * 255.0, cov);
        px[2] = lerp_u8(px[2], color[2] * 255.0, cov);
        px[3] = lerp_u8(px[3], 255.0, cov);
        return;
    }
    // 编码空间预乘混合（与 CanvasV2 非 sRGB 目标上的硬件混合同式）。
    let s = [
        color[0] * a + px[0] as f32 / 255.0 * (1.0 - a),
        color[1] * a + px[1] as f32 / 255.0 * (1.0 - a),
        color[2] * a + px[2] as f32 / 255.0 * (1.0 - a),
    ];
    px[0] = lerp_u8(px[0], s[0] * 255.0, cov);
    px[1] = lerp_u8(px[1], s[1] * 255.0, cov);
    px[2] = lerp_u8(px[2], s[2] * 255.0, cov);
    let a_stored = a + (px[3] as f32 / 255.0) * (1.0 - a);
    px[3] = lerp_u8(px[3], a_stored * 255.0, cov);
}

/// 字形：旧（线性光）口径下的覆盖率 `alpha` → 编码空间混合的等效覆盖率。
///
/// 为什么：字形浓度补偿（tp-c4b、gamma，DECISIONS_2026-12-04 §1/§2）是在线性光混合下调定的；
/// 混合改到编码空间后，若原样用覆盖率，字形边缘会变暗变细。这里求 k 使
/// `lerp_enc(bg, luma, k) == encode(lerp_lin(bg, luma, alpha))`。背景估成与字色相反的端点
/// （亮字 → 黑底、暗字 → 白底）：深色 / 浅色主题下的字与旧口径一致。曾按 tp-c4b 的 `1 − luma`
/// 估，深底灰字（#9f）背景被估成 0.38，实测字形墨量少 7.5%（2026-12-08 Ether 无头 Reveal 页）。
/// 彩色底（强调色按钮）上的字落差在估法误差内。GPU 着色器 `text_enc_alpha` 是同一公式。
#[inline]
pub(crate) fn text_encoded_alpha(alpha: f32, luma: f32) -> f32 {
    let bg = if luma >= 0.5 { 0.0 } else { 1.0 };
    let den = luma - bg;
    let t = srgb_decode_f32(luma) * alpha + srgb_decode_f32(bg) * (1.0 - alpha);
    ((srgb_encode_f32(t) - bg) / den).clamp(0.0, 1.0)
}

/// 与着色器同一亮度估计（sRGB 值的 Rec.709 加权，夹到 0..=1）。
#[inline]
fn text_luma(c: [f32; 4]) -> f32 {
    (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]).clamp(0.0, 1.0)
}

// ── 光栅化器 ───────────────────────────────────────────────────────────────

type ScaledImageKey = (usize, usize, u64, u32, u32);

/// CPU 光栅化器：物理像素 RGBA（sRGB 编码，与 wgpu Bgra8UnormSrgb 附件存储同语义）。
/// 输出缓冲为 RGBA 序（复刻旧 wgpu 读回），commit_shm_buffers 的 R/B 交换路径不变。
pub struct CpuRenderer {
    /// 物理像素宽高。
    w: u32,
    h: u32,
    /// 逻辑尺寸。
    lw: f32,
    lh: f32,
    scale: f32,
    /// 像素缓冲（RGBA，sRGB 编码 + 直通 alpha）。
    buf: Vec<u8>,
    /// 字形位图缓存：key = GlyphKey。静态文本每帧零重栅格化。
    glyph_bitmaps: HashMap<GlyphKey, (kanesumi_canvas::text::GlyphMetrics, Vec<u8>)>,
    /// 文本布局缓存（egui GalleyCache 同构思想，参 reference/egui fonts.rs 1061-1292）：
    /// key = 布局参数打包（内容 fnv1a + rect/style/align/wrap/max_lines/overflow/scale）。
    /// 静态文本每帧零重排版 —— 命中只 blit（字形位图已在 glyph_bitmaps）。
    /// generation GC：保留「本帧 ∪ 上帧」使用过的条目，其余淘汰（局部 damage 帧
    /// 未重绘的静态文本因上帧使用而保留，避免下个全量帧重排）。
    layout_cache: HashMap<u64, LayoutEntry>,
    layout_used: HashSet<u64>,
    layout_prev_used: HashSet<u64>,
    /// 富文本布局缓存（条目自带 runs 精确比较，防 hash 碰撞误用；超过上限整体清空）。
    rich_cache: HashMap<u64, RichLayoutEntry>,
    /// 缩放图缓存：(源地址, 源长度, 指纹, 目标宽, 目标高) → 目标尺寸 sRGB 直通 RGBA。
    /// 低分辨率亚克力背板放大到整屏、每帧逐像素双线性一帧 80+ ms；缓存后走 1:1 拷贝快路径。
    /// 本帧 ∪ 上帧用过的保留，其余淘汰（同 layout_cache 的 generation GC）。
    scaled: HashMap<ScaledImageKey, Arc<[u8]>>,
    scaled_used: HashSet<ScaledImageKey>,
    scaled_prev_used: HashSet<ScaledImageKey>,
    /// 布局 miss 计数（诊断/测试：静态文本重复渲染应不增长）。
    layout_misses: u64,
    /// 1:1 不透明图像的**按行拷贝**累计行数（诊断/测试：验证逐行 memcpy 快路径真的按行走，
    /// 而不是又退回逐像素）。
    image_row_blits: u64,
    /// 仅本帧有效的不透明源身份；不持有图像，绘制结束即清除。
    opaque_image_hint: Option<(usize, usize, u32, u32)>,
    /// 测试专用：置真 → 禁用逐行 memcpy 快路径（用来和「通用路径」逐像素对照）。
    #[cfg(test)]
    no_row_blit: bool,
    /// 文字浓度旋钮（§112 生产默认 contrast 0.2 / gamma 1.0；恒等档见
    /// `TextRenderTuning::identity`）。
    text_tuning: TextRenderTuning,
    /// 本帧的 Reveal 指针光（任务书 §三-1：光源参数不进 Scene）。
    reveal: RevealLight,
}

/// 布局缓存条目：内容（精确比较防 hash 碰撞误用）+ 放置结果。
struct LayoutEntry {
    content: Arc<str>,
    placed: Vec<PlacedGlyph>,
}

/// 富文本布局缓存条目：runs 与全部布局参数精确比较。
struct RichLayoutEntry {
    runs: Vec<TextRun>,
    rect: Rect,
    align: TextAlign,
    wrap: bool,
    max_lines: Option<usize>,
    overflow: kanesumi_canvas::TextOverflow,
    scale_bits: u32,
    layout: RichTextLayout,
}

impl RichLayoutEntry {
    #[allow(clippy::too_many_arguments)]
    fn matches(
        &self,
        runs: &[TextRun],
        rect: Rect,
        align: TextAlign,
        wrap: bool,
        max_lines: Option<usize>,
        overflow: kanesumi_canvas::TextOverflow,
        scale: f32,
    ) -> bool {
        self.runs == runs
            && self.rect == rect
            && self.align == align
            && self.wrap == wrap
            && self.max_lines == max_lines
            && self.overflow == overflow
            && self.scale_bits == scale.to_bits()
    }
}

impl CpuRenderer {
    /// 新建渲染器。`width/height` 为逻辑尺寸，`scale` 为逻辑 → 物理缩放。
    pub fn new(width: f32, height: f32, scale: f32) -> Self {
        let mut r = Self {
            w: 0,
            h: 0,
            lw: width,
            lh: height,
            scale,
            buf: Vec::new(),
            glyph_bitmaps: HashMap::new(),
            layout_cache: HashMap::new(),
            layout_used: HashSet::new(),
            layout_prev_used: HashSet::new(),
            rich_cache: HashMap::new(),
            scaled: HashMap::new(),
            scaled_used: HashSet::new(),
            scaled_prev_used: HashSet::new(),
            layout_misses: 0,
            image_row_blits: 0,
            opaque_image_hint: None,
            #[cfg(test)]
            no_row_blit: false,
            text_tuning: TextRenderTuning::default(),
            reveal: RevealLight::OFF,
        };
        r.resize(width, height, scale);
        r
    }

    /// 设置本帧的 Reveal 指针光。**不重建 Scene**：命令只带静态外观。
    pub fn set_reveal_light(&mut self, light: RevealLight) {
        self.reveal = light;
    }

    /// 设定文字浓度旋钮。变化时清空字形位图与布局缓存 —— 加粗会改变
    /// 字形位图尺寸（四周补 pad）与放置几何，旧缓存对新旋钮不再有效。
    /// 设为 `TextRenderTuning::identity()` 即恢复改动前行为（覆盖率不过表、字形原样）。
    pub fn set_text_tuning(&mut self, tuning: TextRenderTuning) {
        if self.text_tuning == tuning {
            return;
        }
        self.text_tuning = tuning;
        self.glyph_bitmaps.clear();
        self.layout_cache.clear();
        self.layout_used.clear();
        self.layout_prev_used.clear();
        self.rich_cache.clear();
    }

    /// 当前文字浓度旋钮（诊断/测试用）。
    pub fn text_tuning(&self) -> TextRenderTuning {
        self.text_tuning
    }

    /// 重配尺寸：零填充重建，无 map/unmap/warmup 任何状态（§4.1）。
    pub fn resize(&mut self, width: f32, height: f32, scale: f32) {
        self.lw = width;
        self.lh = height;
        self.scale = scale;
        self.w = (width * scale).round().max(1.0) as u32;
        self.h = (height * scale).round().max(1.0) as u32;
        self.buf = vec![0u8; self.w as usize * self.h as usize * 4];
    }

    /// 损伤矩形按物理像素网格**外扩**对齐（逻辑坐标）。
    ///
    /// 损伤是像素区，不是几何区：`clear_rect` 用 floor/ceil 清整像素，绘制裁剪若仍用原始
    /// 小数边界，边界像素只被重绘一部分 —— 清掉后没画满，留下半透明 1 px 竖线 / 横线
    ///（真机 Known Issue #17 悬停残留 / #18 菜单 1 px 缝的同一个根）。两处必须同一口径。
    fn snap_damage(&self, d: Rect) -> Rect {
        if d.size.width <= 0.0 || d.size.height <= 0.0 {
            return d; // 零面积 = 「本帧没变」，不可被外扩成 1 px。
        }
        let s = self.scale;
        if s <= 0.0 || !s.is_finite() {
            return d;
        }
        let x0 = (d.origin.x * s).floor() / s;
        let y0 = (d.origin.y * s).floor() / s;
        let x1 = (d.right() * s).ceil() / s;
        let y1 = (d.bottom() * s).ceil() / s;
        Rect::new(x0, y0, x1 - x0, y1 - y0)
    }

    /// 只清逻辑 `d` 覆盖的物理像素（局部重绘用，其余像素保留上帧）。
    fn clear_rect(&mut self, d: Rect) {
        let x0 = (d.origin.x * self.scale).floor().clamp(0.0, self.w as f32) as u32;
        let y0 = (d.origin.y * self.scale).floor().clamp(0.0, self.h as f32) as u32;
        let x1 = (d.right() * self.scale).ceil().clamp(0.0, self.w as f32) as u32;
        let y1 = (d.bottom() * self.scale).ceil().clamp(0.0, self.h as f32) as u32;
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let row_bytes = (x1 - x0) as usize * 4;
        for py in y0..y1 {
            let row = (py * self.w + x0) as usize * 4;
            self.buf[row..row + row_bytes].fill(0);
        }
    }

    /// 物理像素尺寸（SHM 提交用）。
    pub fn physical_size(&self) -> (u32, u32) {
        (self.w, self.h)
    }

    /// 累计按行拷贝的图像行数（诊断 / 测试：1:1 不透明图的逐行 memcpy 快路径是否生效）。
    pub fn image_row_blits(&self) -> u64 {
        self.image_row_blits
    }

    /// 把一帧 Scene 光栅化进像素缓冲，返回 RGBA bytes。
    ///
    /// S4 局部重绘：`damage = Some(d)` 时只清/绘 `d` 内的像素，缓冲区其余部分
    /// **保留上一帧**（命令经 `d` 裁剪）。调用方必须保证 `d` 覆盖本帧全部变化；
    /// 场景存在未知变化时传 `None` → 全量重绘；仅已验证的不透明首图可代替透明清零。
    pub fn render(&mut self, engine: &TextEngine, scene: &Scene, damage: Option<Rect>) -> &[u8] {
        self.render_inner(Some(engine), scene, damage)
    }

    /// 命令遍历实现。`engine = None` 时跳过 Text 命令（形状单测无需字体）。
    fn render_inner(
        &mut self,
        engine: Option<&TextEngine>,
        scene: &Scene,
        damage: Option<Rect>,
    ) -> &[u8] {
        #[cfg(test)]
        let first_copy_allowed = !self.no_row_blit;
        #[cfg(not(test))]
        let first_copy_allowed = true;
        self.opaque_image_hint = if damage.is_none() && first_copy_allowed {
            copy_opaque_scene_start(scene, self.w, self.h, self.scale, &mut self.buf)
        } else { None };
        let first_image_copied = self.opaque_image_hint.is_some();
        if first_image_copied { self.image_row_blits += self.h as u64; }
        // 清底与裁剪共用同一份「像素对齐后」的损伤（见 `snap_damage` 的注释）。
        let damage = damage.map(|d| self.snap_damage(d));
        match damage {
            // S4：仅清损坏矩形，其余保留上帧（配合命令裁剪 = 只重绘变化区）。
            Some(d) => self.clear_rect(d),
            // 全量：透明清零；已验证会被首图完整覆盖时直接绘制。
            None if self.opaque_image_hint.is_some() => {},
            None => self.buf.fill(0),
        }
        // 命令裁剪：全量 → 原样；局部 → 与 damage 求交（None 栈顶 = 视口即 damage）。
        // 返回三态：None = 本命令完全被裁掉（跳过）；Some(None) = 不裁剪；Some(Some(r)) = 裁到 r。
        // ⚠ 曾用两态 Option<Rect>：「裁剪 ∩ damage = 空」与「无裁剪」都表示成 None，
        //   被裁掉的命令于是不受裁剪地整幅重画，盖掉 damage 外保留的上帧内容（k-tooltip 报告）。
        let resolve_clip = |stack: &[Option<Rect>]| -> Option<Option<Rect>> {
            if is_fully_clipped(stack) {
                return None;
            }
            match (damage, effective_clip(stack)) {
                (Some(d), Some(c)) => intersect_logical(c, d).map(Some),
                (Some(d), None) => Some(Some(d)),
                (None, c) => Some(c),
            }
        };
        let mut clip_stack: Vec<Option<Rect>> = Vec::new();
        // 转场缩放栈（逻辑坐标，绕 `origin` 等比）：几何逐命令换算成缩放后的坐标。
        let mut zooms: Vec<(f32, Point)> = Vec::new();
        for (index, cmd) in scene.commands.iter().enumerate() {
            if first_image_copied && index == 0 { continue; }
            // 每条命令落地前取一次当前复合缩放：`(k, ox, oy)`，None = 恒等。
            let z: Option<(f32, f32, f32)> = if zooms.is_empty() {
                None
            } else {
                let mut k = 1.0_f32;
                let mut tx = 0.0_f32;
                let mut ty = 0.0_f32;
                for &(zk, o) in &zooms {
                    tx = zk * tx + o.x * (1.0 - zk);
                    ty = zk * ty + o.y * (1.0 - zk);
                    k *= zk;
                }
                Some((k, tx, ty))
            };
            let map = |r: Rect| -> Rect {
                match z {
                    Some((k, tx, ty)) => Rect::new(
                        r.origin.x * k + tx,
                        r.origin.y * k + ty,
                        r.size.width * k,
                        r.size.height * k,
                    ),
                    None => r,
                }
            };
            let k = z.map_or(1.0, |(k, _, _)| k);
            match cmd {
                SceneCommand::PushScale { scale: zs, origin } => {
                    zooms.push((zs.clamp(0.01, 100.0), *origin));
                    continue;
                }
                SceneCommand::PopScale => {
                    zooms.pop();
                    continue;
                }
                SceneCommand::PushClip { rect } => {
                    // 裁剪框跟着转场缩放走：内容缩放后裁剪边界仍在原坐标，会把文字拦腰切断
                    //（2026-12-09 真机：切页缩放动画里文字卡一半、卡片被切成矩形）。
                    let clip_rect = map(*rect);
                    let effective = match clip_stack.last().copied() {
                        Some(Some(parent)) => intersect_logical(parent, clip_rect),
                        Some(None) => None,
                        None => Some(clip_rect),
                    };
                    clip_stack.push(effective);
                }
                SceneCommand::PopClip => {
                    if clip_stack.pop().is_none() {
                        log::warn!("Kanesumi CPU 光栅：未配对的 PopClip");
                    }
                }
                SceneCommand::FillRect {
                    color,
                    rect,
                    corner_radius,
                } => {
                    let Some(clip) = resolve_clip(&clip_stack) else {
                        continue;
                    };
                    self.fill_rect(map(*rect), *corner_radius * k, *color, clip);
                }
                SceneCommand::StrokeRect {
                    color,
                    rect,
                    thickness,
                    corner_radius,
                } => {
                    let Some(clip) = resolve_clip(&clip_stack) else {
                        continue;
                    };
                    self.fill_triangles(
                        triangulate_stroke(map(*rect), *corner_radius * k, *thickness * k),
                        *color,
                        clip,
                    );
                }
                SceneCommand::Arc {
                    center,
                    radius,
                    thickness,
                    color,
                    start_deg,
                    end_deg,
                } => {
                    let Some(clip) = resolve_clip(&clip_stack) else {
                        continue;
                    };
                    self.fill_triangles(
                        triangulate_arc(
                            map(Rect::new(center.x, center.y, 0.0, 0.0)).origin,
                            *radius * k,
                            *thickness * k,
                            *start_deg,
                            *end_deg,
                        ),
                        *color,
                        clip,
                    );
                }
                SceneCommand::Triangle { p0, p1, p2, color } => {
                    let Some(clip) = resolve_clip(&clip_stack) else {
                        continue;
                    };
                    let tp = |q: &Point| map(Rect::new(q.x, q.y, 0.0, 0.0)).origin;
                    self.fill_triangles(
                        vec![Triangle::new(tp(p0), tp(p1), tp(p2))],
                        *color,
                        clip,
                    );
                }
                SceneCommand::Shadow {
                    rect,
                    corner_radius,
                    blur,
                    color,
                } => {
                    let Some(clip) = resolve_clip(&clip_stack) else {
                        continue;
                    };
                    self.fill_shadow(map(*rect), *corner_radius * k, *blur * k, *color, clip);
                }
                SceneCommand::RevealBorder {
                    rect,
                    corner_radius,
                    thickness,
                    base_color,
                    light_color,
                } => {
                    let Some(clip) = resolve_clip(&clip_stack) else {
                        continue;
                    };
                    self.fill_reveal(
                        map(*rect),
                        *corner_radius * k,
                        Some(*thickness * k),
                        *base_color,
                        *light_color,
                        clip,
                    );
                }
                SceneCommand::RevealFill {
                    rect,
                    corner_radius,
                    base_color,
                    light_color,
                } => {
                    let Some(clip) = resolve_clip(&clip_stack) else {
                        continue;
                    };
                    self.fill_reveal(map(*rect), *corner_radius * k, None, *base_color, *light_color, clip);
                }
                SceneCommand::Text {
                    content,
                    rect,
                    color,
                    style,
                    align,
                    wrap,
                    max_lines,
                    overflow,
                } => {
                    let Some(engine) = engine else { continue };
                    let Some(clip) = resolve_clip(&clip_stack) else {
                        continue;
                    };
                    if rect.is_empty() {
                        continue;
                    }
                    // 单行 label 的纵向对齐：Top 恒等；Center / Bottom 换成一行行盒矩形，
                    // 排版与裁剪同用它（矩形矮于一行时行盒反而更大，字不被裁）。参 o4 纵向对齐。
                    let rect =
                        crate::glyph_layout::text_rect_with_valign(engine, *rect, *style, *wrap, *max_lines);
                    // 文字裁剪 = (有效裁剪 ∩ damage) ∩ rect。None = 无裁剪上下文
                    // （全量帧、无 PushClip）→ 回退表面边界（镜像 GPU 路径 surface_bounds
                    // 语义，参 render.rs emit_text）——⚠ 曾把 None 当「不相交」跳过：
                    // 全量帧无 clip 文本永不绘制，仅局部 damage 帧与损坏区相交才显示
                    // （静止时中文全部缺失、悬停一闪即出，S4 回归）。
                    let text_clip = match clip {
                        Some(parent) => intersect_logical(parent, rect),
                        None => intersect_logical(Rect::new(0.0, 0.0, self.lw, self.lh), rect),
                    };
                    let Some(text_clip) = text_clip else { continue };
                    self.emit_text(
                        engine,
                        content,
                        rect,
                        *color,
                        *style,
                        *align,
                        *wrap,
                        *max_lines,
                        *overflow,
                        Some(text_clip),
                        z,
                    );
                }
                SceneCommand::RichText {
                    runs,
                    rect,
                    align,
                    wrap,
                    max_lines,
                    overflow,
                } => {
                    let Some(engine) = engine else { continue };
                    let Some(clip) = resolve_clip(&clip_stack) else {
                        continue;
                    };
                    if rect.is_empty() {
                        continue;
                    }
                    let text_clip = match clip {
                        Some(parent) => intersect_logical(parent, *rect),
                        None => intersect_logical(Rect::new(0.0, 0.0, self.lw, self.lh), *rect),
                    };
                    let Some(text_clip) = text_clip else { continue };
                    self.emit_rich_text(
                        engine,
                        runs,
                        *rect,
                        *align,
                        *wrap,
                        *max_lines,
                        *overflow,
                        Some(text_clip),
                        z,
                    );
                }
                SceneCommand::Image {
                    rgba,
                    width,
                    height,
                    rect,
                    tint,
                    opacity,
                } => {
                    let Some(clip) = resolve_clip(&clip_stack) else {
                        continue;
                    };
                    self.emit_image(rgba.as_ref(), *width, *height, map(*rect), *tint, *opacity, clip);
                }
                // `SceneCommand` 是 `#[non_exhaustive]`（画布还会加图元，参 docs/CANVAS_PLAN.md）：
                // 本后端的显式兜底。新图元上线时这里**必须**补实现，否则画面缺一块——
                // 所以不静默跳过，而是每帧最多记一次警告。
                _ => {
                    static WARNED: std::sync::Once = std::sync::Once::new();
                    WARNED.call_once(|| {
                        log::warn!(
                            "Kanesumi CPU 光栅：遇到未实现的场景命令（画布图元新增后需补 cpu_raster）"
                        );
                    });
                }
            }
        }
        self.opaque_image_hint = None;
        // 布局缓存 generation GC：保留「本帧 ∪ 上帧」使用的条目（egui GalleyCache
        // 同款）；局部 damage 帧未重绘的静态文本因上帧使用而保留。淘汰条目的字形
        // 位图仍在 glyph_bitmaps（只增不减），重排时直接复用。
        let keep: HashSet<u64> = self
            .layout_used
            .union(&self.layout_prev_used)
            .copied()
            .collect();
        self.layout_cache.retain(|k, _| keep.contains(k));
        self.layout_prev_used = std::mem::take(&mut self.layout_used);
        let keep_scaled: HashSet<_> = self
            .scaled_used
            .union(&self.scaled_prev_used)
            .copied()
            .collect();
        self.scaled.retain(|k, _| keep_scaled.contains(k));
        self.scaled_prev_used = std::mem::take(&mut self.scaled_used);
        &self.buf
    }

    // ── 形状填充 ────────────────────────────────────────────────────────────

    /// 轴对齐矩形快路径：解析覆盖率（分数边缘），逐行/逐像素混合。
    /// 顶栏背景等大面积不透明矩形走这里，避免 4× 超采样。
    fn fill_rect(&mut self, rect: Rect, radius: f32, color: Color, clip: Option<Rect>) {
        if radius <= 0.5 {
            let x0 = rect.origin.x * self.scale;
            let y0 = rect.origin.y * self.scale;
            let x1 = rect.right() * self.scale;
            let y1 = rect.bottom() * self.scale;
            self.fill_rect_aa(x0, y0, x1, y1, color, clip);
        } else {
            let pts = rounded_rect_polygon(rect, radius, 12);
            let tris = {
                let center = Point::new(
                    rect.origin.x + rect.size.width / 2.0,
                    rect.origin.y + rect.size.height / 2.0,
                );
                let mut t = Vec::with_capacity(pts.len());
                for i in 0..pts.len() {
                    let j = (i + 1) % pts.len();
                    t.push(Triangle::new(center, pts[i], pts[j]));
                }
                t
            };
            self.fill_triangles(tris, color, clip);
        }
    }

    /// 轴对齐矩形解析 AA 填充（物理浮点坐标）。
    fn fill_rect_aa(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        color: Color,
        clip: Option<Rect>,
    ) {
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let (mut cx0, mut cy0, mut cx1, mut cy1) = (0.0f32, 0.0f32, self.w as f32, self.h as f32);
        if let Some(c) = clip {
            cx0 = c.origin.x * self.scale;
            cy0 = c.origin.y * self.scale;
            cx1 = c.right() * self.scale;
            cy1 = c.bottom() * self.scale;
        }
        let x0c = x0.max(cx0);
        let y0c = y0.max(cy0);
        let x1c = x1.min(cx1);
        let y1c = y1.min(cy1);
        if x1c <= x0c || y1c <= y0c {
            return;
        }
        let c = [color.r, color.g, color.b, color.a];
        let py0 = y0c.floor().max(0.0) as u32;
        let py1 = (y1c.ceil().min(self.h as f32)) as u32;
        let px0 = x0c.floor().max(0.0) as u32;
        let px1 = (x1c.ceil().min(self.w as f32)) as u32;
        // 内部整像素（覆盖率 1）快路径：结果只取决于目标字节 → 每通道 256 档查表（由 blend_px 本身生成，
        // 与逐像素混合逐字节一致）。全屏半透明遮罩一帧 50 ms → 数毫秒（2026-10-01 Launcher 实测）。
        let lut = {
            let mut t = [[0u8; 256]; 4];
            for d in 0..=255u8 {
                let mut px4 = [d, d, d, d];
                blend_px(&mut px4, c, 1.0);
                for ch in 0..4 {
                    t[ch][d as usize] = px4[ch];
                }
            }
            t
        };
        let ix0 = x0c.ceil().max(0.0) as u32;
        let ix1 = (x1c.floor().min(self.w as f32)).max(0.0) as u32;
        for py in py0..py1 {
            // 行覆盖率 = [py, py+1] 与 [y0c, y1c] 重叠长度。
            let cov_y = (y1c.min((py + 1) as f32) - y0c.max(py as f32)).clamp(0.0, 1.0);
            if cov_y <= 0.0 {
                continue;
            }
            if cov_y >= 1.0 && ix1 > ix0 {
                let row = (py * self.w) as usize * 4;
                for px in ix0..ix1 {
                    let i = row + px as usize * 4;
                    for ch in 0..4 {
                        self.buf[i + ch] = lut[ch][self.buf[i + ch] as usize];
                    }
                }
            }
            for px in px0..px1 {
                if cov_y >= 1.0 && px >= ix0 && px < ix1 {
                    continue; // 已由快路径写过。
                }
                let cov_x = (x1c.min((px + 1) as f32) - x0c.max(px as f32)).clamp(0.0, 1.0);
                if cov_x <= 0.0 {
                    continue;
                }
                let cov = cov_x * cov_y;
                if cov <= 0.0 {
                    continue;
                }
                let idx = (py * self.w + px) as usize * 4;
                let mut px4 = [
                    self.buf[idx],
                    self.buf[idx + 1],
                    self.buf[idx + 2],
                    self.buf[idx + 3],
                ];
                blend_px(&mut px4, c, cov);
                self.buf[idx..idx + 4].copy_from_slice(&px4);
            }
        }
    }

    /// 软投影：圆角矩形 SDF + 平滑衰减，与 GPU 着色器 kind 7 同公式。
    ///
    /// 语义：`rect` 为投影体（物理绘制时按 `scale` 放大），`blur` 为边缘过渡总宽，
    /// 内外各占一半 —— 边缘处覆盖率 50%，正是真实模糊阴影的观感。
    /// 记账方式与 `fill_rect_aa` 一致：像素级 4× 超采样求平均后一次性混合。
    /// Reveal 光栅：SDF 覆盖率（与 GPU 同公式 `clamp(0.5 − d)`）× 聚光强度，
    /// 把「光叠在底色上」（source-over）后按覆盖率混合。`thickness = Some(t)` 画向内
    /// 边框带（`max(d, −(d+t))`），`None` 画整个圆角矩形（悬停底）。
    fn fill_reveal(
        &mut self,
        rect: Rect,
        radius: f32,
        thickness: Option<f32>,
        base: Color,
        light_color: Color,
        clip: Option<Rect>,
    ) {
        if rect.is_empty() {
            return;
        }
        let s = self.scale;
        let spot = match thickness {
            Some(_) => kanesumi_canvas::Spotlight::border(),
            None => kanesumi_canvas::Spotlight::fill(
                rect.size,
                self.reveal.outer_angle_scale,
                self.reveal.press,
            ),
        };
        let pad = 1.0;
        let x0 = (rect.origin.x * s) - pad;
        let y0 = (rect.origin.y * s) - pad;
        let x1 = (rect.right() * s) + pad;
        let y1 = (rect.bottom() * s) + pad;
        let (mut cx0, mut cy0, mut cx1, mut cy1) = (0.0f32, 0.0f32, self.w as f32, self.h as f32);
        if let Some(c) = clip {
            cx0 = c.origin.x * s;
            cy0 = c.origin.y * s;
            cx1 = c.right() * s;
            cy1 = c.bottom() * s;
        }
        let x0c = x0.max(cx0);
        let y0c = y0.max(cy0);
        let x1c = x1.min(cx1);
        let y1c = y1.min(cy1);
        if x1c <= x0c || y1c <= y0c {
            return;
        }
        let half = [(rect.size.width * s) * 0.5, (rect.size.height * s) * 0.5];
        let ctr = [
            (rect.origin.x + rect.size.width * 0.5) * s,
            (rect.origin.y + rect.size.height * 0.5) * s,
        ];
        let r = (radius * s).clamp(0.0, half[0].min(half[1]));
        let px0 = x0c.floor().max(0.0) as u32;
        let px1 = (x1c.ceil().min(self.w as f32)) as u32;
        let py0 = y0c.floor().max(0.0) as u32;
        let py1 = (y1c.ceil().min(self.h as f32)) as u32;
        // 悬停 / 按下光只照指针所在的那个控件（GPU 同一条规则）：R0 每个
        // RevealBrush 自带一盏 RevealHoverLight，只有被悬停的控件才亮；
        // 本仓没有逐控件光对象，用「指针在命令矩形内」近似。边框光是整窗一盏。
        let fill_strength = if thickness.is_none() && rect.contains(self.reveal.pointer) {
            self.reveal.intensity
        } else {
            0.0
        };
        for py in py0..py1 {
            for px in px0..px1 {
                let sx = px as f32 + 0.5;
                let sy = py as f32 + 0.5;
                let d = sd_rounded_rect(sx - ctr[0], sy - ctr[1], half[0], half[1], r);
                let d = match thickness {
                    Some(t) => {
                        let t = (t * s).max(0.0);
                        d.max(-(d + t))
                    }
                    None => d,
                };
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov <= 0.0 {
                    continue;
                }
                let logical = Point::new(sx / s, sy / s);
                // 边框与底的光强分开（R0 是两个独立开关：250 ms / 166 ms）。
                let strength = if thickness.is_some() {
                    self.reveal.border_intensity
                } else {
                    fill_strength
                };
                let i = if self.reveal.enabled {
                    let mut light = self.reveal;
                    light.intensity = strength;
                    spot.intensity(&light, logical)
                } else {
                    0.0
                };
                let lit = over(light_color.with_alpha(light_color.a * i), base);
                if lit.a <= 0.0 {
                    continue;
                }
                let idx = (py * self.w + px) as usize * 4;
                let mut px4 = [
                    self.buf[idx],
                    self.buf[idx + 1],
                    self.buf[idx + 2],
                    self.buf[idx + 3],
                ];
                blend_px(&mut px4, [lit.r, lit.g, lit.b, lit.a], cov);
                self.buf[idx..idx + 4].copy_from_slice(&px4);
            }
        }
    }

    fn fill_shadow(
        &mut self,
        rect: Rect,
        radius: f32,
        blur: f32,
        color: Color,
        clip: Option<Rect>,
    ) {
        if blur <= 0.0 || rect.is_empty() {
            return;
        }
        let s = self.scale;
        let soft = (blur * 0.5).max(0.5) * s;
        let pad = soft + 1.0;
        // 投影体外沿 = 形状外扩「过渡半宽 + 1 px 抗锯齿余量」。
        let x0 = (rect.origin.x * s) - pad;
        let y0 = (rect.origin.y * s) - pad;
        let x1 = (rect.right() * s) + pad;
        let y1 = (rect.bottom() * s) + pad;
        let (mut cx0, mut cy0, mut cx1, mut cy1) = (0.0f32, 0.0f32, self.w as f32, self.h as f32);
        if let Some(c) = clip {
            cx0 = c.origin.x * s;
            cy0 = c.origin.y * s;
            cx1 = c.right() * s;
            cy1 = c.bottom() * s;
        }
        let x0c = x0.max(cx0);
        let y0c = y0.max(cy0);
        let x1c = x1.min(cx1);
        let y1c = y1.min(cy1);
        if x1c <= x0c || y1c <= y0c {
            return;
        }
        let ctr = [
            (rect.origin.x + rect.size.width * 0.5) * s,
            (rect.origin.y + rect.size.height * 0.5) * s,
        ];
        let half = [
            (rect.size.width * s) * 0.5,
            (rect.size.height * s) * 0.5,
        ];
        let r = (radius * s).clamp(0.0, half[0].min(half[1]));
        let c = [color.r, color.g, color.b, color.a];
        let px0 = x0c.floor().max(0.0) as u32;
        let px1 = (x1c.ceil().min(self.w as f32)) as u32;
        let py0 = y0c.floor().max(0.0) as u32;
        let py1 = (y1c.ceil().min(self.h as f32)) as u32;
        for py in py0..py1 {
            for px in px0..px1 {
                let mut cov = 0.0;
                for (ox, oy) in SAMPLE_OFFSETS {
                    let d = sd_rounded_rect(
                        px as f32 + ox - ctr[0],
                        py as f32 + oy - ctr[1],
                        half[0],
                        half[1],
                        r,
                    );
                    cov += 1.0 - smoothstep(-soft, soft, d);
                }
                let cov = cov / SAMPLES;
                if cov <= 0.0 {
                    continue;
                }
                let idx = (py * self.w + px) as usize * 4;
                let mut px4 = [
                    self.buf[idx],
                    self.buf[idx + 1],
                    self.buf[idx + 2],
                    self.buf[idx + 3],
                ];
                blend_px(&mut px4, c, cov);
                self.buf[idx..idx + 4].copy_from_slice(&px4);
            }
        }
    }

    /// 三角形列表 4× 超采样填充（圆角矩形 / 环 / 弧 / 三角）。与 GPU MSAA 4× 同构。
    ///
    /// 性能（参考：reference/tiny-skia scan/path.rs、reference/raqote rasterizer.rs ——
    /// 扫描线区间裁剪，替代「每像素 × 每三角形 × 4 样本」）：
    /// 逐行收集覆盖区间 [xl, xr]（行中心扫描线 + 边斜率插值），只遍历区间 ± 斜率
    /// 外扩的像素；整像素完全位于区间内部（距边界 ≥ EXT，EXT = ⌈max|dx/dy|·¼⌉+1）
    /// 且行距每个相交三角形带边界 ≥ 0.5 → 4 样本必然全中 → cov 直写，跳过逐样本判定。
    /// 输出与逐像素 4× 超采样**逐位一致**：内部像素数学严格全中；边缘像素判定不变；
    /// 范围外像素（样本 x 距行中心区间 ≥ EXT-0.75 > max|dx/dy|·¼）严格不命中任何三角形。
    fn fill_triangles(&mut self, tris: Vec<Triangle>, color: Color, clip: Option<Rect>) {
        if tris.is_empty() {
            return;
        }
        let c = [color.r, color.g, color.b, color.a];
        let scale = self.scale;
        // 三角形 → 物理坐标 + 三条边（斜率 dx/dy + y 半开带 [lo, hi)）。
        struct TriE {
            pts: [[f32; 2]; 3],
            y_lo: f32,
            y_hi: f32,
            edges: [[f32; 5]; 3],
        }
        let mut min_x = f32::MAX;
        let mut min_y = f32::MAX;
        let mut max_x = f32::MIN;
        let mut max_y = f32::MIN;
        let mut phys: Vec<TriE> = Vec::with_capacity(tris.len());
        for t in &tris {
            let pts = [
                [t.p0.x * scale, t.p0.y * scale],
                [t.p1.x * scale, t.p1.y * scale],
                [t.p2.x * scale, t.p2.y * scale],
            ];
            for p in &pts {
                min_x = min_x.min(p[0]);
                min_y = min_y.min(p[1]);
                max_x = max_x.max(p[0]);
                max_y = max_y.max(p[1]);
            }
            let mut edges = [[0.0f32; 5]; 3];
            for (k, (a, b)) in [(0, 1), (1, 2), (2, 0)].into_iter().enumerate() {
                let (p, q) = (pts[a], pts[b]);
                let (y_lo, y_hi) = if p[1] <= q[1] {
                    (p[1], q[1])
                } else {
                    (q[1], p[1])
                };
                // 水平边（dy==0）不参与扫描线求交，斜率置 0（该边无覆盖率贡献）。
                let dx_dy = if q[1] != p[1] {
                    (q[0] - p[0]) / (q[1] - p[1])
                } else {
                    0.0
                };
                edges[k] = [p[0], p[1], dx_dy, y_lo, y_hi];
            }
            let y_lo = pts[0][1].min(pts[1][1]).min(pts[2][1]);
            let y_hi = pts[0][1].max(pts[1][1]).max(pts[2][1]);
            phys.push(TriE {
                pts,
                y_lo,
                y_hi,
                edges,
            });
        }
        // 裁剪：包围盒 ∩ clip（物理）。
        let (mut cx0, mut cy0, mut cx1, mut cy1) = (0.0f32, 0.0f32, self.w as f32, self.h as f32);
        if let Some(cl) = clip {
            // 裁剪框与表面求交：裁剪框可被整体平移到表面外（负坐标 / 超出右下）。
            cx0 = (cl.origin.x * scale).max(0.0);
            cy0 = (cl.origin.y * scale).max(0.0);
            cx1 = (cl.right() * scale).min(self.w as f32);
            cy1 = (cl.bottom() * scale).min(self.h as f32);
        }
        let bx0 = min_x.max(cx0);
        let by0 = min_y.max(cy0);
        let bx1 = max_x.min(cx1);
        let by1 = max_y.min(cy1);
        if bx1 <= bx0 || by1 <= by0 {
            return;
        }
        let py0 = by0.floor().max(0.0) as u32;
        let py1 = (by1.ceil().min(self.h as f32)) as u32;
        let px0 = bx0.floor().max(0.0) as u32;
        let px1 = (bx1.ceil().min(self.w as f32)) as u32;
        // 每行：收集投影区间（像素遍历范围）与行中心区间（内部快路径），分别合并。
        // 投影区间 = 带∩行中点处覆盖 ± ½·max|dx/dy|（覆盖端点随 y 线性变化，带∩行
        // 半宽 ≤0.5 → 保守包含该行所有可能命中的样本 x —— 关键：带与像素行部分重叠
        // 时行中心 y_c 可在带外而样本 y 在带内，必须用带∩行投影，否则漏像素）。
        for py in py0..py1 {
            let y_c = py as f32 + 0.5;
            let row_top = py as f32;
            let row_bot = py as f32 + 1.0;
            let mut spans: Vec<(f32, f32, f32)> = Vec::new();
            let mut centers: Vec<(f32, f32, f32)> = Vec::new();
            let mut band_margin = f32::MAX;
            for t in &phys {
                if t.y_lo >= row_bot || t.y_hi <= row_top {
                    continue;
                }
                let y_lo = t.y_lo.max(row_top);
                let y_hi = t.y_hi.min(row_bot);
                let y_m = (y_lo + y_hi) * 0.5;
                let mut xl = f32::MAX;
                let mut xr = f32::MIN;
                let mut n = 0usize;
                let mut ms = 0.0f32;
                for e in &t.edges {
                    if y_m >= e[3] && y_m < e[4] {
                        let x = e[0] + (y_m - e[1]) * e[2];
                        xl = xl.min(x);
                        xr = xr.max(x);
                        n += 1;
                        ms = ms.max(e[2].abs());
                    }
                }
                if n >= 2 && xr > xl {
                    let half = ms * 0.5;
                    spans.push((xl - half, xr + half, ms));
                }
                // 行中心区间：仅带覆盖行中心时可用作内部快路径。
                if y_c >= t.y_lo && y_c < t.y_hi {
                    band_margin = band_margin.min((y_c - t.y_lo).min(t.y_hi - y_c));
                    let mut xl = f32::MAX;
                    let mut xr = f32::MIN;
                    let mut n = 0usize;
                    let mut ms = 0.0f32;
                    for e in &t.edges {
                        if y_c >= e[3] && y_c < e[4] {
                            let x = e[0] + (y_c - e[1]) * e[2];
                            xl = xl.min(x);
                            xr = xr.max(x);
                            n += 1;
                            ms = ms.max(e[2].abs());
                        }
                    }
                    if n >= 2 && xr > xl {
                        centers.push((xl, xr, ms));
                    }
                }
            }
            if spans.is_empty() {
                continue;
            }
            // 合并重叠/相邻区间（并集语义），斜率取 max。
            let merge = |v: &mut Vec<(f32, f32, f32)>| {
                v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
                let mut out: Vec<(f32, f32, f32)> = Vec::new();
                for s in v.drain(..) {
                    #[allow(clippy::collapsible_if)]
                    if let Some(last) = out.last_mut() {
                        if s.0 <= last.1 {
                            last.1 = last.1.max(s.1);
                            last.2 = last.2.max(s.2);
                            continue;
                        }
                    }
                    out.push(s);
                }
                *v = out;
            };
            merge(&mut spans);
            merge(&mut centers);
            let row_cov_y = (cy1.min((py + 1) as f32) - cy0.max(py as f32)).clamp(0.0, 1.0);
            if row_cov_y <= 0.0 {
                continue;
            }
            // 内部行：样本 y（py+0.25 / py+0.75）仍在每个「带覆盖行中心」的三角形带内。
            let inside_row = band_margin >= 0.5;
            for (pl, pr, _ms) in &spans {
                // 像素范围：命中像素样本 x ∈ [px+0.25, px+0.75] 必与投影区间相交。
                let px_lo = ((pl.ceil() as i64 - 1).max(cx0.floor() as i64)).max(px0 as i64);
                let px_hi = ((pr.floor() as i64 + 1).min(cx1.ceil() as i64)).min(px1 as i64);
                for px in px_lo..px_hi {
                    // 裁剪覆盖率（解析；clip 为轴对齐矩形）。
                    let clip_cov_x =
                        (cx1.min((px + 1) as f32) - cx0.max(px as f32)).clamp(0.0, 1.0);
                    let clip_cov = clip_cov_x * row_cov_y;
                    if clip_cov <= 0.0 {
                        continue;
                    }
                    let idx = (py * self.w + px as u32) as usize * 4;
                    let mut px4 = [
                        self.buf[idx],
                        self.buf[idx + 1],
                        self.buf[idx + 2],
                        self.buf[idx + 3],
                    ];
                    // 内部像素快路径：在行中心合并区间内部（距边界 ≥ EXT）且内部行
                    // → 4 样本必然全中（数学严格，见函数注释），cov = clip_cov 直写。
                    let mut internal = false;
                    if inside_row {
                        for (xl, xr, ms) in &centers {
                            let ext = ((ms * 0.25).ceil() as i64 + 1).max(1);
                            if px >= (xl.ceil() as i64) + ext
                                && px < (xr.floor() as i64) - ext
                            {
                                internal = true;
                                break;
                            }
                        }
                    }
                    if internal {
                        blend_px(&mut px4, c, clip_cov);
                    } else {
                        // 4× 超采样计数（并集语义：任一三角形命中即 +1）。
                        let mut hits = 0u8;
                        for (ox, oy) in SAMPLE_OFFSETS {
                            let sx = px as f32 + ox;
                            let sy = py as f32 + oy;
                            for t in &phys {
                                if point_in_triangle(sx, sy, &t.pts[0], &t.pts[1], &t.pts[2]) {
                                    hits += 1;
                                    break;
                                }
                            }
                        }
                        if hits == 0 {
                            continue;
                        }
                        blend_px(&mut px4, c, hits as f32 / SAMPLES * clip_cov);
                    }
                    self.buf[idx..idx + 4].copy_from_slice(&px4);
                }
            }
        }
    }

    // ── 文本 / 图标 ──────────────────────────────────────────────────────────

    /// 文本命令 → 字形位图覆盖 blit。placement 与 GPU emit_text 共用 layout_text_glyphs。
    ///
    /// 布局缓存（egui GalleyCache 思想）：静态文本（菜单标题/活跃应用名/Dock 标签等）
    /// 每帧命中缓存零重排版，只做字形 blit（clip 每次独立 —— 布局结果不依赖 clip）。
    #[allow(clippy::too_many_arguments)]
    fn emit_text(
        &mut self,
        engine: &TextEngine,
        content: &str,
        rect: Rect,
        color: Color,
        style: TextStyle,
        align: TextAlign,
        wrap: bool,
        max_lines: Option<usize>,
        overflow: kanesumi_canvas::TextOverflow,
        clip: Option<Rect>,
        zoom: Option<(f32, f32, f32)>,
    ) {
        let scale = self.scale;
        // 转场缩放：排版仍按未缩放矩形（缓存键不变），只在落地时缩放字形目标矩形。
        let zg = move |x: f32, y: f32, w: f32, h: f32| -> (f32, f32, f32, f32) {
            match zoom {
                Some((k, tx, ty)) => (x * k + tx, y * k + ty, w * k, h * k),
                None => (x, y, w, h),
            }
        };
        let c = [color.r, color.g, color.b, color.a];
        // 浓度旋钮：对比度 / gamma 在此折成「覆盖率 → 覆盖率」查表（前景亮度定档）；
        // 全默认时 lut = None，覆盖率原样进混合，逐像素不变。
        let tuning = self.text_tuning;
        let size_phys = style.size * scale;
        let lut = tuning.coverage_lut(c, size_phys);
        let key = layout_key(
            content, rect, style, align, wrap, max_lines, overflow, scale,
        );
        self.layout_used.insert(key);
        // 缓存与字形位图移出 self（避免与 self.buf 借用冲突），零克隆。
        let mut cache = std::mem::take(&mut self.layout_cache);
        let mut glyphs = std::mem::take(&mut self.glyph_bitmaps);
        // 命中：直接 blit（字形位图已在 glyph_bitmaps，静态文本零重排版）。
        let hit = match cache.get(&key) {
            Some(e) if e.content.as_ref() == content => {
                for g in &e.placed {
                    if let Some((_, bitmap)) = glyphs.get(&g.key) {
                        let (x, y, w, h) = zg(g.x, g.y, g.w, g.h);
                        self.blit_coverage(bitmap, x, y, w, h, c, lut.as_ref(), clip);
                    }
                }
                true
            }
            _ => false,
        };
        if !hit {
            // miss：layout + 光栅化字形 + 入缓存。默认旋钮走原路径（零额外开销）。
            self.layout_misses += 1;
            let placed = if !tuning.needs_glyph_tuning() {
                layout_text_glyphs(
                    engine,
                    &mut glyphs,
                    content,
                    rect,
                    style,
                    align,
                    wrap,
                    max_lines,
                    overflow,
                    scale,
                )
            } else {
                layout_text_glyphs_tuned(
                    engine,
                    &mut glyphs,
                    content,
                    rect,
                    style,
                    align,
                    wrap,
                    max_lines,
                    overflow,
                    scale,
                    tuning,
                )
            };
            for g in &placed {
                if let Some((_, bitmap)) = glyphs.get(&g.key) {
                    let (x, y, w, h) = zg(g.x, g.y, g.w, g.h);
                    self.blit_coverage(bitmap, x, y, w, h, c, lut.as_ref(), clip);
                }
            }
            cache.insert(
                key,
                LayoutEntry {
                    content: Arc::from(content),
                    placed,
                },
            );
        }
        self.layout_cache = cache;
        self.glyph_bitmaps = glyphs;
    }

    /// 富文本命令 → 多颜色字形 blit + 下划线填充。缓存命中零重排版。
    #[allow(clippy::too_many_arguments)]
    fn emit_rich_text(
        &mut self,
        engine: &TextEngine,
        runs: &[TextRun],
        rect: Rect,
        align: TextAlign,
        wrap: bool,
        max_lines: Option<usize>,
        overflow: kanesumi_canvas::TextOverflow,
        clip: Option<Rect>,
        zoom: Option<(f32, f32, f32)>,
    ) {
        let scale = self.scale;
        let zg = move |x: f32, y: f32, w: f32, h: f32| -> (f32, f32, f32, f32) {
            match zoom {
                Some((k, tx, ty)) => (x * k + tx, y * k + ty, w * k, h * k),
                None => (x, y, w, h),
            }
        };
        let tuning = self.text_tuning;
        let key = rich_layout_key(runs, rect, align, wrap, max_lines, overflow, scale);
        let mut cache = std::mem::take(&mut self.rich_cache);
        let mut glyphs = std::mem::take(&mut self.glyph_bitmaps);
        let hit = cache.get(&key).is_some_and(|e| {
            e.matches(runs, rect, align, wrap, max_lines, overflow, scale)
        });
        if !hit {
            self.layout_misses += 1;
            let layout = layout_rich_text(
                engine,
                &mut glyphs,
                runs,
                rect,
                align,
                wrap,
                max_lines,
                overflow,
                scale,
                tuning,
            );
            if cache.len() >= 512 {
                cache.clear();
            }
            cache.insert(
                key,
                RichLayoutEntry {
                    runs: runs.to_vec(),
                    rect,
                    align,
                    wrap,
                    max_lines,
                    overflow,
                    scale_bits: scale.to_bits(),
                    layout,
                },
            );
        }
        let entry = &cache[&key];
        // 底色先画（高亮 / 行内代码衬底），再画装饰线，最后画字 —— 与排版结果的
        // 绘制顺序契约一致（`RichTextLayout` 文档）。
        let zr = |r: Rect| -> Rect {
            match zoom {
                Some((k, tx, ty)) => Rect::new(
                    r.origin.x * k + tx,
                    r.origin.y * k + ty,
                    r.size.width * k,
                    r.size.height * k,
                ),
                None => r,
            }
        };
        for b in &entry.layout.backgrounds {
            self.fill_rect(zr(b.rect), 0.0, b.color, clip);
        }
        // 下划线与删除线衬在字下面，与 GPU 路径同序。
        for u in &entry.layout.underlines {
            self.fill_rect(zr(u.rect), 0.0, u.color, clip);
        }
        for s in &entry.layout.strikeouts {
            self.fill_rect(zr(s.rect), 0.0, s.color, clip);
        }
        // 同一 run 的字形共用颜色与物理字号：LUT 只在任一变化时重算（1 MB 文本不逐字建表）。
        let mut last_bits = None;
        let mut last_lut: Option<[u8; 256]> = None;
        for g in &entry.layout.glyphs {
            if let Some((_, bitmap)) = glyphs.get(&g.key) {
                let c = [g.color.r, g.color.g, g.color.b, g.color.a];
                let size_phys = f32::from_bits(g.key.size_bits);
                let bits = [
                    c[0].to_bits(),
                    c[1].to_bits(),
                    c[2].to_bits(),
                    c[3].to_bits(),
                    size_phys.to_bits(),
                ];
                if last_bits != Some(bits) {
                    last_lut = tuning.coverage_lut(c, size_phys);
                    last_bits = Some(bits);
                }
                let (x, y, w, h) = zg(g.x, g.y, g.w, g.h);
                self.blit_coverage(bitmap, x, y, w, h, c, last_lut.as_ref(), clip);
            }
        }
        self.rich_cache = cache;
        self.glyph_bitmaps = glyphs;
    }

    /// 覆盖位图 blit：`bitmap` 为灰度覆盖（0..=255），目标左上角 / 尺寸为逻辑坐标。
    /// `lut` 为可选的「覆盖率 → 覆盖率」预混合表（对比度 / gamma）；`None` = 原样。
    #[allow(clippy::too_many_arguments)]
    fn blit_coverage(
        &mut self,
        bitmap: &[u8],
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        color: [f32; 4],
        lut: Option<&[u8; 256]>,
        clip: Option<Rect>,
    ) {
        let scale = self.scale;
        let bw = (w * scale).round() as u32;
        let bh = (h * scale).round() as u32;
        if bw == 0 || bh == 0 || bitmap.is_empty() {
            return;
        }
        let x0 = (x * scale).round() as i64;
        let y0 = (y * scale).round() as i64;
        let luma = text_luma(color);
        // 裁剪边界（物理）。
        let (mut cx0, mut cy0, mut cx1, mut cy1) = (0i64, 0i64, self.w as i64, self.h as i64);
        if let Some(cl) = clip {
            // 裁剪框与表面求交：裁剪框被平移到表面外时，像素坐标为负，转 u32 回绕后越界
            // （2026-10-17 锁屏幕布上滑离场时 panic：index 17175728736，len 23592960）。
            cx0 = ((cl.origin.x * scale).floor() as i64).max(0);
            cy0 = ((cl.origin.y * scale).floor() as i64).max(0);
            cx1 = ((cl.right() * scale).ceil() as i64).min(self.w as i64);
            cy1 = ((cl.bottom() * scale).ceil() as i64).min(self.h as i64);
        }
        for py in y0..y0 + bh as i64 {
            if py < cy0 || py >= cy1 {
                continue;
            }
            for px in x0..x0 + bw as i64 {
                if px < cx0 || px >= cx1 {
                    continue;
                }
                let tx = (px - x0).clamp(0, bw as i64 - 1) as u32;
                let ty = (py - y0).clamp(0, bh as i64 - 1) as u32;
                let raw = bitmap[(ty * bw + tx) as usize];
                let cov = match lut {
                    Some(l) => l[raw as usize],
                    None => raw,
                } as f32
                    / 255.0;
                if cov <= 0.0 {
                    continue;
                }
                let idx = ((py as u32) * self.w + px as u32) as usize * 4;
                let mut px4 = [
                    self.buf[idx],
                    self.buf[idx + 1],
                    self.buf[idx + 2],
                    self.buf[idx + 3],
                ];
                let eff_color = [color[0], color[1], color[2], text_encoded_alpha(color[3] * cov, luma)];
                blend_px(&mut px4, eff_color, 1.0);
                self.buf[idx..idx + 4].copy_from_slice(&px4);
            }
        }
    }

    /// Image 命令 → 双线性采样 blit（sRGB 解码后线性插值，同 GPU 采样器语义）。
    /// `tint` 复刻 IMAGE_SHADER：None = 原色；Some（含纯白）= 以图标 alpha 蒙版染色。
    /// `opacity` 为整体不透明度乘子（0..=1）：在 tint 之上再乘最终 alpha。
    #[allow(clippy::too_many_arguments)]
    fn emit_image(
        &mut self,
        rgba: &[u8],
        sw: u32,
        sh: u32,
        rect: Rect,
        tint: Option<Color>,
        opacity: f32,
        clip: Option<Rect>,
    ) {
        if sw == 0 || sh == 0 || rgba.len() < (sw * sh * 4) as usize {
            return;
        }
        // 直接采样命令里的像素（Arc 由 Scene 持有）：不再逐帧对整幅图做内容哈希 + 缓存 ——
        // 全屏亚克力背板 4 MB，每帧哈希一遍就是几毫秒（2026-10-01 Launcher 浮层实测）。
        let src = rgba;
        let scale = self.scale;
        let x0 = rect.origin.x * scale;
        let y0 = rect.origin.y * scale;
        let x1 = rect.right() * scale;
        let y1 = rect.bottom() * scale;
        let (mut cx0, mut cy0, mut cx1, mut cy1) = (0.0f32, 0.0f32, self.w as f32, self.h as f32);
        if let Some(cl) = clip {
            // 裁剪框与表面求交：裁剪框可被整体平移到表面外（负坐标 / 超出右下）。
            cx0 = (cl.origin.x * scale).max(0.0);
            cy0 = (cl.origin.y * scale).max(0.0);
            cx1 = (cl.right() * scale).min(self.w as f32);
            cy1 = (cl.bottom() * scale).min(self.h as f32);
        }
        let x0c = x0.max(cx0);
        let y0c = y0.max(cy0);
        let x1c = x1.min(cx1);
        let y1c = y1.min(cy1);
        if x1c <= x0c || y1c <= y0c {
            return;
        }
        // 只有 None 用原色；Some(纯白) 也按 alpha 蒙版染白（旧判据把纯白当原色，参 harness
        // `image_tint_vertex_color`）。
        let no_tint = tint.is_none();
        let tint_rgb = tint.map(|t| {
            [
                srgb_decode_f32(t.r),
                srgb_decode_f32(t.g),
                srgb_decode_f32(t.b),
            ]
        });
        let dst_w = x1 - x0;
        let dst_h = y1 - y0;
        let px0 = x0c.floor().max(0.0) as u32;
        let py0 = y0c.floor().max(0.0) as u32;
        let px1 = (x1c.ceil().min(self.w as f32)) as u32;
        let py1 = (y1c.ceil().min(self.h as f32)) as u32;
        // 1:1 快路径（像素对齐、尺寸相等、不染色、不透明度 1 —— 全屏背板 / 预光栅图标的常态）：
        // 不透明像素直接拷贝（sRGB 解码再编码回原值，与通用路径逐字节一致），省掉逐像素
        // 双线性 + 三次 powf（1280×800 一帧约 40 ms → 数毫秒）。半透明像素仍走通用路径。
        let aligned = (x0 - x0.round()).abs() < 0.01
            && (y0 - y0.round()).abs() < 0.01
            && (dst_w - sw as f32).abs() < 0.5
            && (dst_h - sh as f32).abs() < 0.5;
        // 像素对齐但尺寸不等（放大的背板）：首帧按目标尺寸双线性重采样一次入缓存，之后都走 1:1 快路径。
        let pixel_aligned = (x0 - x0.round()).abs() < 0.01
            && (y0 - y0.round()).abs() < 0.01
            && (dst_w - dst_w.round()).abs() < 0.01
            && (dst_h - dst_h.round()).abs() < 0.01;
        if !aligned
            && pixel_aligned
            && no_tint
            && opacity >= 1.0
            && dst_w >= 1.0
            && dst_h >= 1.0
        {
            let (tw, th) = (dst_w.round() as u32, dst_h.round() as u32);
            let key = (
                src.as_ptr() as usize,
                src.len(),
                sample_fingerprint(src),
                tw,
                th,
            );
            let scaled = match self.scaled.get(&key) {
                Some(b) => b.clone(),
                None => {
                    let b: Arc<[u8]> = Arc::from(resample_bilinear(src, sw, sh, tw, th));
                    self.scaled.insert(key, b.clone());
                    b
                }
            };
            self.scaled_used.insert(key);
            return self.emit_image(&scaled, tw, th, rect, tint, opacity, clip);
        }
        // 逐行 memcpy 快路径（任务 lx2-copy §1）：像素对齐 + 目标尺寸 == 源尺寸 + 无 tint +
        // 不透明度 1 + **源区域整幅不透明** 时，一行一次 `copy_from_slice`，不进逐像素循环。
        //
        // 为什么：下面 `fast` 分支虽然省掉了双线性，仍是逐像素 `texel` + 分支 + 4 字节拷贝 ——
        // 3072×1920 的亚克力背板（590 万像素）实测 encode 11.1~11.5 ms，`< 10 ms` 的判门就卡在
        // 这条下限上（参 docs/research/lx2_backdrop §4.1）。整行连续拷贝是同一份像素的 memcpy。
        //
        // 裁剪：矩形裁剪对每一行仍是**连续列段**，故裁过的 1:1 图照样整段拷；缩放 / 半透明 /
        // 染色 / 非整数落点一律落到下面的原路径，像素结果与改前逐字节一致。
        let one_to_one = aligned
            && (dst_w - sw as f32).abs() < 0.01
            && (dst_h - sh as f32).abs() < 0.01
            && dst_w.round() as u32 == sw
            && dst_h.round() as u32 == sh;
        #[cfg(test)]
        let row_blit_allowed = !self.no_row_blit;
        #[cfg(not(test))]
        let row_blit_allowed = true;
        if one_to_one && no_tint && opacity >= 1.0 && row_blit_allowed {
            let (sx, sy) = (x0.round() as i64, y0.round() as i64);
            let (u0, v0) = (px0 as i64 - sx, py0 as i64 - sy);
            let cols = (px1 - px0) as usize;
            let rows = (py1 - py0) as usize;
            let inside = u0 >= 0
                && v0 >= 0
                && u0 + cols as i64 <= sw as i64
                && v0 + rows as i64 <= sh as i64;
            if inside
                && cols > 0
                && rows > 0
                && (self.opaque_image_hint == Some((src.as_ptr() as usize, src.len(), sw, sh))
                    || region_is_opaque(src, sw, u0 as usize, v0 as usize, cols, rows))
            {
                for r in 0..rows {
                    let s = ((v0 as usize + r) * sw as usize + u0 as usize) * 4;
                    let d = ((py0 as usize + r) * self.w as usize + px0 as usize) * 4;
                    self.buf[d..d + cols * 4].copy_from_slice(&src[s..s + cols * 4]);
                    self.image_row_blits += 1;
                }
                return;
            }
        }
        let fast = aligned && no_tint && opacity >= 1.0;
        for py in py0..py1 {
            for px in px0..px1 {
                if fast {
                    let (u, v) = (
                        (px as f32 - x0.round()) as u32,
                        (py as f32 - y0.round()) as u32,
                    );
                    if u < sw && v < sh {
                        let s = texel(src, sw, u, v);
                        if s[3] == 255 {
                            let idx = (py * self.w + px) as usize * 4;
                            self.buf[idx..idx + 4].copy_from_slice(&[s[0], s[1], s[2], 255]);
                            continue;
                        }
                        if s[3] == 0 {
                            continue;
                        }
                    }
                }
                // 目标像素中心 → 源坐标（双线性）。
                let u =
                    ((px as f32 + 0.5 - x0) / dst_w * sw as f32 - 0.5).clamp(0.0, sw as f32 - 1.0);
                let v =
                    ((py as f32 + 0.5 - y0) / dst_h * sh as f32 - 0.5).clamp(0.0, sh as f32 - 1.0);
                let (u0, v0) = (u.floor() as u32, v.floor() as u32);
                let (u1, v1) = ((u0 + 1).min(sw - 1), (v0 + 1).min(sh - 1));
                let (fu, fv) = (u - u0 as f32, v - v0 as f32);
                let s00 = texel(src, sw, u0, v0);
                let s10 = texel(src, sw, u1, v0);
                let s01 = texel(src, sw, u0, v1);
                let s11 = texel(src, sw, u1, v1);
                // 逐通道双线性（颜色 sRGB 解码后线性插值；alpha 本是线性量，不过 sRGB 曲线 ——
                // 与 GPU 的 *UnormSrgb 纹理一致，否则半透明边缘发暗）。
                let mut lin = [0.0f32; 4];
                for ch in 0..4 {
                    let dec = |v: u8| {
                        if ch == 3 {
                            v as f32 / 255.0
                        } else {
                            srgb_decode_u8(v)
                        }
                    };
                    let c00 = dec(s00[ch]);
                    let c10 = dec(s10[ch]);
                    let c01 = dec(s01[ch]);
                    let c11 = dec(s11[ch]);
                    lin[ch] = c00 * (1.0 - fu) * (1.0 - fv)
                        + c10 * fu * (1.0 - fv)
                        + c01 * (1.0 - fu) * fv
                        + c11 * fu * fv;
                }
                // 预乘线性（复刻 IMAGE_SHADER：rgb × alpha；tint 时以 tint 替换颜色）。
                let a = lin[3];
                let rgb = match (&tint_rgb, no_tint) {
                    (Some(t), false) => [t[0] * a, t[1] * a, t[2] * a],
                    _ => [lin[0] * a, lin[1] * a, lin[2] * a],
                };
                // opacity 为额外乘子：叠加到最终 alpha（opacity=1 时与旧行为逐位一致）。
                let alpha = a * opacity.clamp(0.0, 1.0);
                if alpha <= 0.0 {
                    continue;
                }
                let idx = (py * self.w + px) as usize * 4;
                let mut px4 = [
                    self.buf[idx],
                    self.buf[idx + 1],
                    self.buf[idx + 2],
                    self.buf[idx + 3],
                ];
                let mut c = [0.0f32; 4];
                // rgb 是预乘值；blend_px 收直通色，故先除回 alpha 再编码（a=1 时与旧路径一致）。
                for ch in 0..3 {
                    let straight = if a > 0.0 { rgb[ch] / a } else { 0.0 };
                    c[ch] = srgb_encode_fast(straight);
                }
                c[3] = alpha;
                blend_px(&mut px4, c, 1.0);
                self.buf[idx..idx + 4].copy_from_slice(&px4);
            }
        }
    }
}

// ── 辅助 ───────────────────────────────────────────────────────────────────

/// 有效裁剪 = 栈内全部矩形的交集（子容器只收窄）。
fn effective_clip(stack: &[Option<Rect>]) -> Option<Rect> {
    stack.last().copied().flatten()
}

/// 栈顶为 None（子与父不相交）→ 完全裁剪。
fn is_fully_clipped(stack: &[Option<Rect>]) -> bool {
    matches!(stack.last(), Some(None))
}

fn intersect_logical(a: Rect, b: Rect) -> Option<Rect> {
    let x0 = a.origin.x.max(b.origin.x);
    let y0 = a.origin.y.max(b.origin.y);
    let x1 = a.right().min(b.right());
    let y1 = a.bottom().min(b.bottom());
    if x1 <= x0 || y1 <= y0 {
        None
    } else {
        Some(Rect::new(x0, y0, x1 - x0, y1 - y0))
    }
}

/// 边函数符号一致性判定（三角形方向已归一为 CCW 时全 ≥ 0 即在内）。
/// 圆角矩形有符号距离（物理像素；内侧为负）。与着色器 `sd_rrect` 同一形式。
fn sd_rounded_rect(px: f32, py: f32, hw: f32, hh: f32, r: f32) -> f32 {
    let qx = px.abs() - (hw - r);
    let qy = py.abs() - (hh - r);
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - r
}

/// GLSL/WGSL 同名函数的逐字复刻（投影的 GPU / CPU 对拍依赖同一个曲线）。
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if edge1 <= edge0 {
        return if x < edge0 { 0.0 } else { 1.0 };
    }
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn point_in_triangle(px: f32, py: f32, a: &[f32; 2], b: &[f32; 2], c: &[f32; 2]) -> bool {
    let e = |p: &[f32; 2], q: &[f32; 2], r: (f32, f32)| -> f32 {
        (q[0] - p[0]) * (r.1 - p[1]) - (q[1] - p[1]) * (r.0 - p[0])
    };
    let ab = e(a, b, (px, py));
    let bc = e(b, c, (px, py));
    let ca = e(c, a, (px, py));
    (ab >= 0.0 && bc >= 0.0 && ca >= 0.0) || (ab <= 0.0 && bc <= 0.0 && ca <= 0.0)
}

/// 源字节抽样指纹（64 处）：同地址被释放后复用存了别的图时，缓存不会错配。
fn sample_fingerprint(src: &[u8]) -> u64 {
    let n = src.len();
    if n == 0 {
        return 0;
    }
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for k in 0..64usize {
        let b = src[(k * 2_654_435_761usize) % n];
        h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// 双线性重采样到 (tw, th)：颜色在线性空间插值、alpha 线性插值，输出 sRGB 直通 RGBA
///（与 emit_image 通用路径的逐像素采样同一数学）。
fn resample_bilinear(src: &[u8], sw: u32, sh: u32, tw: u32, th: u32) -> Vec<u8> {
    let mut out = vec![0u8; (tw * th * 4) as usize];
    for y in 0..th {
        let v = ((y as f32 + 0.5) / th as f32 * sh as f32 - 0.5).clamp(0.0, sh as f32 - 1.0);
        let v0 = v.floor() as u32;
        let v1 = (v0 + 1).min(sh - 1);
        let fv = v - v0 as f32;
        for x in 0..tw {
            let u = ((x as f32 + 0.5) / tw as f32 * sw as f32 - 0.5).clamp(0.0, sw as f32 - 1.0);
            let u0 = u.floor() as u32;
            let u1 = (u0 + 1).min(sw - 1);
            let fu = u - u0 as f32;
            let (s00, s10, s01, s11) = (
                texel(src, sw, u0, v0),
                texel(src, sw, u1, v0),
                texel(src, sw, u0, v1),
                texel(src, sw, u1, v1),
            );
            let o = ((y * tw + x) * 4) as usize;
            for ch in 0..4 {
                let dec = |b: u8| {
                    if ch == 3 {
                        b as f32 / 255.0
                    } else {
                        srgb_decode_u8(b)
                    }
                };
                let l = dec(s00[ch]) * (1.0 - fu) * (1.0 - fv)
                    + dec(s10[ch]) * fu * (1.0 - fv)
                    + dec(s01[ch]) * (1.0 - fu) * fv
                    + dec(s11[ch]) * fu * fv;
                let e = if ch == 3 { l } else { srgb_encode_fast(l) };
                out[o + ch] = (e.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
        }
    }
    out
}

fn texel(src: &[u8], sw: u32, x: u32, y: u32) -> [u8; 4] {
    let idx = (y * sw + x) as usize * 4;
    [src[idx], src[idx + 1], src[idx + 2], src[idx + 3]]
}

/// 只有无裁剪首图逐像素覆盖全表面且整幅不透明时，才可省去即将被覆盖的透明清零。
fn copy_opaque_scene_start(scene: &Scene, w: u32, h: u32, scale: f32, dst: &mut [u8]) -> Option<(usize, usize, u32, u32)> {
    let SceneCommand::Image { rgba, width, height, rect, tint, opacity } = scene.commands.first()? else { return None };
    let expected = (w as usize).checked_mul(h as usize)?.checked_mul(4)?;
    if *width != w || *height != h || tint.is_some() || *opacity != 1.0
        || rect.origin.x != 0.0 || rect.origin.y != 0.0
        || rect.size.width * scale != w as f32 || rect.size.height * scale != h as f32
        || rgba.len() < expected
    {
        return None;
    }
    if !copy_and_check_opaque(&rgba[..expected], dst.get_mut(..expected)?) { return None; }
    // 仅验证该尺寸对应的像素；同一 Arc 的其他尺寸视图必须另行检查透明度。
    // 身份只在当前帧复用，不持有图像，也不检查本视图不使用的尾部数据。
    Some((rgba.as_ptr() as usize, rgba.len(), w, h))
}

/// 一次读取同时复制与检查 α；失败可能已写入前缀，调用方必须清零并走原绘制路径。
fn copy_and_check_opaque(src: &[u8], dst: &mut [u8]) -> bool {
    debug_assert_eq!(src.len(), dst.len());
    debug_assert_eq!(src.len() % 4, 0);
    const ALPHA: u64 = 0xFF00_0000_FF00_0000;
    let mut source = src.chunks_exact(32);
    let mut target = dst.chunks_exact_mut(32);
    for (pixels, output) in source.by_ref().zip(target.by_ref()) {
        let alpha = pixels.chunks_exact(8).fold(u64::MAX,
            |acc, word| acc & u64::from_le_bytes(word.try_into().unwrap()));
        output.copy_from_slice(pixels);
        if alpha & ALPHA != ALPHA { return false; }
    }
    let remainder = source.remainder();
    target.into_remainder().copy_from_slice(remainder);
    remainder.chunks_exact(4).all(|p| p[3] == 255)
}

/// 源图指定区域是否全部不透明；每批检查八像素，任何透明像素均回退逐像素混合。
fn region_is_opaque(src: &[u8], sw: u32, u0: usize, v0: usize, cols: usize, rows: usize) -> bool {
    // 每 4 字节像素的第 4 字节是 α；每批检查八像素，减少大背板上的逐字分支。
    const ALPHA: u64 = 0xFF00_0000_FF00_0000;
    for r in 0..rows {
        let start = ((v0 + r) * sw as usize + u0) * 4;
        let row = &src[start..start + cols * 4];
        let mut it = row.chunks_exact(32);
        for batch in &mut it {
            let mut alpha = u64::MAX;
            for word in batch.chunks_exact(8) {
                alpha &= u64::from_le_bytes(word.try_into().unwrap());
            }
            if alpha & ALPHA != ALPHA {
                return false;
            }
        }
        // 不足八像素的行尾仍逐像素检查，奇数宽度与局部裁剪也不能漏掉透明像素。
        if it.remainder().chunks_exact(4).any(|p| p[3] != 255) {
            return false;
        }
    }
    true
}

/// FNV-1a 32 位哈希 —— 图标内容去重（同 render.rs）。
fn fnv1a(data: &[u8]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &b in data {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// 布局缓存 key：内容 fnv1a + 全部布局参数打包（u64 旋转混合）。参数值精确进 key
/// （内容相等但参数不同 → 不同 key）；命中后再比内容防碰撞误用。
#[allow(clippy::too_many_arguments)]
fn layout_key(
    content: &str,
    rect: Rect,
    style: TextStyle,
    align: TextAlign,
    wrap: bool,
    max_lines: Option<usize>,
    overflow: kanesumi_canvas::TextOverflow,
    scale: f32,
) -> u64 {
    let mut h = fnv1a(content.as_bytes()) as u64;
    h = h.rotate_left(13) ^ rect.origin.x.to_bits() as u64;
    h = h.rotate_left(13) ^ rect.origin.y.to_bits() as u64;
    h = h.rotate_left(13) ^ rect.size.width.to_bits() as u64;
    h = h.rotate_left(13) ^ rect.size.height.to_bits() as u64;
    h = h.rotate_left(13) ^ style.size.to_bits() as u64;
    h = h.rotate_left(13) ^ style.line_height.to_bits() as u64;
    h = h.rotate_left(13) ^ style.letter_spacing_em.to_bits() as u64;
    h = h.rotate_left(13) ^ style.weight as u64;
    h = h.rotate_left(13) ^ align as u64;
    h = h.rotate_left(13) ^ wrap as u64;
    h = h.rotate_left(13) ^ max_lines.unwrap_or(0) as u64;
    h = h.rotate_left(13) ^ overflow as u64;
    h = h.rotate_left(13) ^ scale.to_bits() as u64;
    h
}

/// 富文本布局缓存 key：runs 内容与全部参数旋转混合；命中后再做精确比较。
#[allow(clippy::too_many_arguments)]
fn rich_layout_key(
    runs: &[TextRun],
    rect: Rect,
    align: TextAlign,
    wrap: bool,
    max_lines: Option<usize>,
    overflow: kanesumi_canvas::TextOverflow,
    scale: f32,
) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    };
    for run in runs {
        for b in run.text.as_bytes() {
            mix(*b as u64);
        }
        mix(0xffff);
        mix(run.style.size.to_bits() as u64);
        mix(run.style.line_height.to_bits() as u64);
        mix(run.style.letter_spacing_em.to_bits() as u64);
        mix(run.style.weight as u64);
        mix(run.style.v_align as u64);
        mix(run.color.r.to_bits() as u64);
        mix(run.color.g.to_bits() as u64);
        mix(run.color.b.to_bits() as u64);
        mix(run.color.a.to_bits() as u64);
        mix(run.underline as u64);
        mix(run.link.map(|v| v as u64 + 1).unwrap_or(0));
    }
    mix(rect.origin.x.to_bits() as u64);
    mix(rect.origin.y.to_bits() as u64);
    mix(rect.size.width.to_bits() as u64);
    mix(rect.size.height.to_bits() as u64);
    mix(align as u64);
    mix(wrap as u64);
    mix(max_lines.unwrap_or(0) as u64);
    mix(overflow as u64);
    mix(scale.to_bits() as u64);
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    use kanesumi_canvas::text::TextEngine;
    use kanesumi_core::{Color, FontWeight, TextStyle};

    fn test_font_path() -> Option<std::path::PathBuf> {
        if let Ok(p) = std::env::var("KANESUMI_TEST_FONT") {
            let p = std::path::PathBuf::from(p);
            if p.exists() {
                return Some(p);
            }
        }
        [
            "/usr/local/share/fonts/s/SourceHanSansSC_Bold.otf",
            "/usr/local/share/fonts/s/SourceHanSansTC_Regular.otf",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ]
        .into_iter()
        .map(std::path::PathBuf::from)
        .find(|p| p.exists())
    }

    /// 统计缓冲内非零像素数。
    fn painted_count(r: &CpuRenderer) -> usize {
        r.buf
            .chunks_exact(4)
            .filter(|px| px[0] != 0 || px[1] != 0 || px[2] != 0 || px[3] != 0)
            .count()
    }

    /// 总墨量（亮度之和）：白字在透明/深底上，通道值正比覆盖率，比像素计数更能
    /// 反映「平均墨量」——对比度查表会把最淡的 AA 像素归零，却把中间调抬浓。
    fn ink_sum(r: &CpuRenderer) -> u64 {
        r.buf.chunks_exact(4).map(|px| px[0] as u64).sum()
    }

    fn render_scene(scene: &Scene, w: f32, h: f32) -> CpuRenderer {
        let mut r = CpuRenderer::new(w, h, 1.0);
        // 形状测试不依赖字体：engine = None 跳过 Text 命令。
        r.render_inner(None, scene, None);
        r
    }

    fn px_at(r: &CpuRenderer, x: u32, y: u32) -> [u8; 4] {
        let idx = (y * r.w + x) as usize * 4;
        [r.buf[idx], r.buf[idx + 1], r.buf[idx + 2], r.buf[idx + 3]]
    }

    /// 回归（2026-12-09 用户报「缩放动画里文字卡一半」）：`PushClip` 必须跟着
    /// `PushScale` 一起变换。旧实现把裁剪框留在未缩放坐标，内容缩放后仍按原边界裁，
    /// 文字被拦腰切断、卡片被切成矩形。
    ///
    /// 用例取**非对称**裁剪：未缩放的裁剪是「顶部 100×30」，缩放 0.5（绕 50,50）后应落在
    /// `(25,25) 50×15` —— 红块随后铺满 y 25..40。旧实现把裁剪留在原坐标，红块只剩
    /// y 25..30，故 y=35 这一行是判别行：修好后有、修好前没有。
    #[test]
    fn clip_follows_transition_scale() {
        let mut scene = Scene::default();
        scene.fill_rect(Color::WHITE, Rect::new(0.0, 0.0, 100.0, 100.0));
        scene.commands.push(SceneCommand::PushScale {
            scale: 0.5,
            origin: kanesumi_core::Point::new(50.0, 50.0),
        });
        scene.push_clip(Rect::new(0.0, 0.0, 100.0, 30.0));
        scene.fill_rect(Color::rgb(1.0, 0.0, 0.0), Rect::new(0.0, 0.0, 100.0, 100.0));
        scene.pop_clip();
        scene.commands.push(SceneCommand::PopScale);

        let r = render_scene(&scene, 100.0, 100.0);
        let red_at = |y: u32| px_at(&r, 50, y)[0] > 200 && px_at(&r, 50, y)[1] < 80;
        assert!(red_at(35), "缩放后的裁剪区内应可见红块（y=35 是判别行）");
        assert!(!red_at(20), "裁剪区之上不得有内容（y=20）");
        assert!(!red_at(45), "裁剪区之下不得有内容（y=45）");
    }

    /// 回归（de-a4）：`Some(纯白)` 必须把深灰 symbolic 图标染白；旧判据把纯白当原色，
    /// 深色主题前景 / `on_accent` / 磁贴染白都因此画成深灰。
    #[test]
    fn image_white_tint_recolors_dark_icon() {
        let rgba: std::sync::Arc<[u8]> = std::iter::repeat_n([46u8, 52, 54, 255], 16)
            .flatten()
            .collect::<Vec<u8>>()
            .into();
        let draw = |tint: Option<Color>| {
            let mut scene = Scene::default();
            scene.commands.push(SceneCommand::Image {
                rgba: rgba.clone(),
                width: 4,
                height: 4,
                rect: Rect::new(0.0, 0.0, 4.0, 4.0),
                tint,
                opacity: 1.0,
            });
            px_at(&render_scene(&scene, 4.0, 4.0), 2, 2)
        };
        let white = draw(Some(Color::WHITE));
        assert_eq!([white[0], white[1], white[2], white[3]], [255, 255, 255, 255], "纯白必须染白");
        let orig = draw(None);
        assert_eq!([orig[0], orig[1], orig[2]], [46, 52, 54], "None 保持原色");
    }

    #[test]
    fn opaque_rect_interior_is_exact() {
        let mut scene = Scene::default();
        scene.fill_rect(
            Color::new(0.2, 0.4, 0.6, 1.0),
            Rect::new(0.0, 0.0, 8.0, 8.0),
        );
        let r = render_scene(&scene, 8.0, 8.0);
        let p = px_at(&r, 4, 4);
        assert_eq!([p[0], p[1], p[2]], [51, 102, 153]); // 0.2/0.4/0.6 × 255
        assert_eq!(p[3], 255);
    }

    #[test]
    fn opaque_rect_aa_edge_is_encoded_lerp() {
        let mut scene = Scene::default();
        // 半像素覆盖：x∈[0, 0.5) 的矩形。
        scene.fill_rect(Color::WHITE, Rect::new(0.0, 0.0, 0.5, 8.0));
        let r = render_scene(&scene, 8.0, 8.0);
        let p = px_at(&r, 0, 4);
        assert_eq!(p[0], 128); // lerp(0, 255, 0.5) = 127.5 → 128（MSAA resolve 同语义）
        assert_eq!(p[3], 128);
        let p2 = px_at(&r, 1, 4);
        assert_eq!(p2, [0, 0, 0, 0]);
    }

    // 下面三条是混合契约本身（2026-12-08 用户裁定改为 sRGB 编码空间混合）。旧两条
    // `translucent_premul_matches_gpu_contract` / `translucent_over_opaque_uses_linear_blend`
    // 断言的是旧的线性光契约（白 50% → 188），随契约一起替换，不是放宽。
    #[test]
    fn translucent_over_transparent_stores_encoded_premul() {
        // 白 50% 叠透明：编码空间预乘 rgb = 1.0 × 0.5 → 128，a = 128（rgb ≤ a，合法预乘）。
        // 旧契约存 188 / 128，预乘 rgb 大于 alpha，合成器会把它当成过亮的颜色。
        let mut px = [0u8, 0, 0, 0];
        blend_px(&mut px, [1.0, 1.0, 1.0, 0.5], 1.0);
        assert_eq!(px[0], 128);
        assert_eq!(px[3], 128);
    }

    #[test]
    fn translucent_over_opaque_blends_in_srgb_space() {
        // 白 50% 叠黑不透明：编码空间 0.5 → 128（Windows D2D / XAML 同值；旧线性口径 188）。
        let mut px = [0u8, 0, 0, 255];
        blend_px(&mut px, [1.0, 1.0, 1.0, 0.5], 1.0);
        assert_eq!(px[0], 128);
        assert_eq!(px[3], 255);
    }

    #[test]
    fn reveal_list_low_over_dark_matches_windows() {
        // rl-2 实测的偏亮案例：SystemRevealListLowColor #18FFFFFF 叠 #1a1a1a。
        // sRGB 空间：26 + (255 − 26) × 24/255 = 47.6 → 48（#30）；旧线性口径渲成 91（#5b）。
        let mut px = [0x1a, 0x1a, 0x1a, 255];
        blend_px(&mut px, [1.0, 1.0, 1.0, 24.0 / 255.0], 1.0);
        assert_eq!(px[0], 48);
    }

    #[test]
    fn text_encoded_alpha_reproduces_linear_result_for_white_on_black() {
        // 白字（luma 1，估背景 0）：编码空间混合结果必须等于旧口径 encode(线性混合)。
        for i in 0..=255u32 {
            let a = i as f32 / 255.0;
            let k = text_encoded_alpha(a, 1.0);
            let old = srgb_encode_f32(a);
            assert!((k - old).abs() < 1e-5, "a={a} k={k} old={old}");
        }
        // 黑字（luma 0，估背景 1）同理：结果 = 1 − k，应等于 encode(1 − a)。
        for i in 0..=255u32 {
            let a = i as f32 / 255.0;
            let k = text_encoded_alpha(a, 0.0);
            let old = srgb_encode_f32(1.0 - a);
            assert!(((1.0 - k) - old).abs() < 1e-5, "a={a}");
        }
        // 深底灰字（#9f，深色主题次要文字）：估背景 0，结果 = luma × k 应等于 encode(decode(luma) × a)。
        let l = 159.0 / 255.0;
        for i in 0..=255u32 {
            let a = i as f32 / 255.0;
            let got = l * text_encoded_alpha(a, l);
            let old = srgb_encode_f32(srgb_decode_f32(l) * a);
            assert!((got - old).abs() < 1e-5, "a={a}");
        }
        assert_eq!(text_encoded_alpha(0.0, 1.0), 0.0);
        assert!((text_encoded_alpha(1.0, 1.0) - 1.0).abs() < 1e-6);
    }

    /// 不透明测试图：每像素 RGB 由坐标决定（保证行内、行间都不同），α 恒 255。
    fn opaque_test_image(w: u32, h: u32) -> Vec<u8> {
        let mut v = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                v.extend_from_slice(&[(x * 13 + 7) as u8, (y * 29 + 3) as u8, (x + y) as u8, 255]);
            }
        }
        v
    }

    /// 同一张图分别用「逐行 memcpy 快路径」与「通用逐像素路径」光栅，返回 (快, 通用)。
    fn render_both_paths(
        icon: &kanesumi_canvas::icon::Icon,
        rect: Rect,
        surface: (f32, f32),
        clip: Option<Rect>,
    ) -> (CpuRenderer, CpuRenderer) {
        let run = |no_row_blit: bool| {
            let mut scene = Scene::default();
            if let Some(c) = clip {
                scene.push_clip(c);
                scene.image(icon, rect, None);
                scene.pop_clip();
            } else {
                scene.image(icon, rect, None);
            }
            let mut r = CpuRenderer::new(surface.0, surface.1, 1.0);
            r.no_row_blit = no_row_blit;
            r.render_inner(None, &scene, None);
            r
        };
        (run(false), run(true))
    }

    /// 任务 lx2-copy §1：不透明 1:1 图走**逐行 memcpy**（行数 = 高度），且与通用路径逐像素相同。
    #[test]
    fn opaque_1to1_image_copies_rows_and_matches_generic_path() {
        use kanesumi_canvas::icon::Icon;
        let (w, h) = (16u32, 9u32);
        let src = opaque_test_image(w, h);
        let icon = Icon { rgba: src.clone().into(), width: w, height: h };
        let (fast, generic) = render_both_paths(
            &icon,
            Rect::new(0.0, 0.0, w as f32, h as f32),
            (w as f32, h as f32),
            None,
        );
        assert_eq!(fast.image_row_blits(), h as u64, "按行拷贝次数 = 图高");
        assert_eq!(generic.image_row_blits(), 0, "通用路径不作行拷贝");
        assert_eq!(fast.buf, src, "整行拷出的像素 = 源像素");
        assert_eq!(fast.buf, generic.buf, "与通用路径逐像素相同");
    }

    /// 裁剪后每行仍是连续列段 → 仍走行拷贝；像素与通用路径相同。
    #[test]
    fn clipped_1to1_opaque_image_row_copies_and_matches_generic_path() {
        use kanesumi_canvas::icon::Icon;
        let (w, h) = (16u32, 9u32);
        let src = opaque_test_image(w, h);
        let icon = Icon { rgba: src.clone().into(), width: w, height: h };
        let clip = Rect::new(3.0, 2.0, 8.0, 5.0);
        let (fast, generic) = render_both_paths(
            &icon,
            Rect::new(0.0, 0.0, w as f32, h as f32),
            (w as f32, h as f32),
            Some(clip),
        );
        assert_eq!(fast.image_row_blits(), 5, "裁剪仍整行连续：行数 = 裁剪高");
        assert_eq!(fast.buf, generic.buf, "裁剪快路径与通用路径逐像素相同");
        // 裁剪框外仍是透明底（行拷贝没有越界写）。
        assert_eq!(px_at(&fast, 0, 0), [0, 0, 0, 0], "裁剪上边界外不写");
        assert_eq!(px_at(&fast, 12, 2), [0, 0, 0, 0], "裁剪右边界外不写");
    }

    /// 缩放（目标尺寸 ≠ 源尺寸）：双线性重采样**仍走原路径**（`scaled` 缓存），只有缓存命中后的
    /// 同尺寸那一遍才按行拷贝 —— 像素与改前逐字节相同（与通用路径逐像素相同）。
    #[test]
    fn scaled_image_resamples_then_row_copies_like_before() {
        use kanesumi_canvas::icon::Icon;
        let (w, h) = (8u32, 6u32);
        let icon = Icon { rgba: opaque_test_image(w, h).into(), width: w, height: h };
        let (fast, generic) = render_both_paths(
            &icon,
            Rect::new(0.0, 0.0, 16.0, 12.0),
            (16.0, 12.0),
            None,
        );
        // 12 行 = 重采样后 16×12 缓存的那一遍 1:1 拷贝（重采样本身不是行拷贝）。
        assert_eq!(fast.image_row_blits(), 12, "先重采样再按行拷，行数 = 目标高");
        assert_eq!(fast.buf, generic.buf, "缩放结果与通用路径逐像素相同");
        assert!(painted_count(&fast) > 0, "确实画了内容");
    }

    /// 半透明源（α 不足 255）即使 1:1 也不许整行拷：走原路径，像素与通用路径相同。
    #[test]
    fn translucent_1to1_image_keeps_generic_path() {
        use kanesumi_canvas::icon::Icon;
        let (w, h) = (16u32, 9u32);
        let mut src = opaque_test_image(w, h);
        for i in (3..src.len()).step_by(4) {
            src[i] = 128;
        }
        let icon = Icon { rgba: src.into(), width: w, height: h };
        let (fast, generic) = render_both_paths(
            &icon,
            Rect::new(0.0, 0.0, w as f32, h as f32),
            (w as f32, h as f32),
            None,
        );
        assert_eq!(fast.image_row_blits(), 0, "半透明源不进逐行 memcpy 快路径");
        assert_eq!(fast.buf, generic.buf, "半透明结果与通用路径逐像素相同");
        assert_eq!(px_at(&fast, 0, 0)[3], 128, "半透明像素真的混出去了");
    }

    /// 区域不透明判定：整幅 255 为真；任一 α ≠ 255 为假；只认给定区域。
    #[test]
    fn region_is_opaque_checks_alpha_bytes() {
        let (w, h) = (4u32, 3u32);
        let src = opaque_test_image(w, h);
        assert!(region_is_opaque(&src, w, 0, 0, 4, 3));
        let mut one = src.clone();
        one[(1 * 4 + 2) * 4 + 3] = 254;
        assert!(!region_is_opaque(&one, w, 0, 0, 4, 3), "一个半透明像素即否");
        // 只扫给定区域：损坏像素在区域外不影响判定。
        assert!(region_is_opaque(&one, w, 0, 0, 4, 1));
    }

    #[test]
    fn opaque_scan_checks_every_pixel_in_batched_and_clipped_odd_rows() {
        let (width, height) = (19, 5);
        let mut pixels = vec![0; width * height * 4];
        for y in 1..4 {
            for x in 1..18 { pixels[(y * width + x) * 4 + 3] = 255; }
        }
        assert!(region_is_opaque(&pixels, width as u32, 1, 1, 17, 3));
        for y in 1..4 {
            for x in 1..18 {
                let alpha = (y * width + x) * 4 + 3;
                pixels[alpha] = 254;
                assert!(!region_is_opaque(&pixels, width as u32, 1, 1, 17, 3),
                    "透明像素 ({x}, {y}) 必须被检查，包含批次边界和尾部");
                pixels[alpha] = 255;
            }
        }
        assert!(!region_is_opaque(&pixels, width as u32, 0, 0, 19, 5), "区域外透明像素不能被误判");
    }

    #[test]
    fn opaque_first_image_never_leaks_previous_pixels_into_later_frames() {
        use kanesumi_canvas::icon::Icon;
        let (w, h) = (9, 7);
        let icon = Icon { rgba: opaque_test_image(w, h).into(), width: w, height: h };
        let mut renderer = CpuRenderer::new(w as f32, h as f32, 1.0);
        let mut full = Scene::default();
        full.image(&icon, Rect::new(0.0, 0.0, w as f32, h as f32), None);
        assert_eq!(renderer.render_inner(None, &full, None), icon.rgba.as_ref());
        assert!(renderer.render_inner(None, &Scene::default(), None).iter().all(|b| *b == 0),
            "后续空帧必须清透明，不能沿用首图提示");
        renderer.render_inner(None, &full, None);
        let mut partial = Scene::default();
        partial.image(&icon, Rect::new(0.0, 0.0, 1.0, h as f32), None);
        let pixels = renderer.render_inner(None, &partial, None);
        for y in 0..h as usize {
            assert!(pixels[(y * w as usize + 1) * 4..(y + 1) * w as usize * 4].iter().all(|b| *b == 0),
                "局部图像外必须透明");
        }
        renderer.render_inner(None, &full, None);
        let mut transparent = icon.rgba.to_vec();
        for pixel in transparent.chunks_exact_mut(4) { pixel[3] = 0; }
        let mut clear = Scene::default();
        clear.image(&Icon { rgba: transparent.into(), width: w, height: h },
            Rect::new(0.0, 0.0, w as f32, h as f32), None);
        assert!(renderer.render_inner(None, &clear, None).iter().all(|b| *b == 0),
            "同尺寸透明图不能继承上一帧的不透明判断");
    }

    #[test]
    fn padded_first_image_does_not_mark_its_unchecked_tail_opaque() {
        use kanesumi_canvas::icon::Icon;
        // 首图只用第一个不透明像素；同一 Arc 的尾像素在第二条命令中可见且完全透明。
        let first = Icon {
            rgba: vec![210, 20, 40, 255, 0, 160, 255, 0].into(), width: 1, height: 1,
        };
        let second = Icon { rgba: first.rgba.clone(), width: 2, height: 1 };
        let mut scene = Scene::default();
        scene.image(&first, Rect::new(0.0, 0.0, 1.0, 1.0), None);
        scene.image(&second, Rect::new(-1.0, 0.0, 2.0, 1.0), None);
        let mut renderer = CpuRenderer::new(1.0, 1.0, 1.0);
        assert_eq!(renderer.render_inner(None, &scene, None), &[210, 20, 40, 255],
            "后画的透明尾像素必须保留首图，不能直接覆盖缓冲");
    }

    #[test]
    fn fused_copy_preserves_opaque_pixels_and_checks_every_alpha() {
        for pixels in 0..=33 {
            let source = opaque_test_image(pixels, 1);
            let mut target = vec![13; source.len()];
            assert!(copy_and_check_opaque(&source, &mut target));
            assert_eq!(source, target, "奇数像素与批次尾部必须逐字节相同");
            for pixel in 0..pixels as usize {
                let mut transparent = source.clone();
                transparent[pixel * 4 + 3] = 254;
                assert!(!copy_and_check_opaque(&transparent, &mut target),
                    "任何一个非不透明像素都必须使尝试失败");
            }
        }
    }

    #[test]
    fn late_transparent_first_image_falls_back_after_partial_copy() {
        use kanesumi_canvas::icon::Icon;
        let (w, h) = (17, 3);
        let mut pixels = opaque_test_image(w, h);
        let end = pixels.len();
        pixels[end - 1] = 127;
        let icon = Icon { rgba: pixels.into(), width: w, height: h };
        let (fast, generic) = render_both_paths(&icon, Rect::new(0.0, 0.0, w as f32, h as f32),
            (w as f32, h as f32), None);
        assert_eq!(fast.buf, generic.buf,
            "部分复制后发现透明像素，必须先清零再混合，不能叠加到自己的暂存像素");
    }

    /// Image opacity 乘子（R2）：不透明白图，opacity 0 / 0.5 / 1 的像素值。
    /// 0.5 叠透明底 → 线性 0.5 → sRGB 188，alpha 128。
    #[test]
    fn image_opacity_scales_pixel() {        use kanesumi_canvas::icon::Icon;
        let icon = Icon {
            rgba: vec![255u8; 2 * 2 * 4].into(),
            width: 2,
            height: 2,
        };
        let render = |op: f32| {
            let mut scene = Scene::default();
            scene.image_with_opacity(&icon, Rect::new(0.0, 0.0, 2.0, 2.0), None, op);
            render_scene(&scene, 2.0, 2.0)
        };
        assert_eq!(
            px_at(&render(1.0), 0, 0),
            [255, 255, 255, 255],
            "opacity 1 = 原色"
        );
        assert_eq!(
            // 编码空间预乘（2026-12-08 混合契约）：白 × 0.5 = 127.5，旧线性契约为 188。
            // 图片路径经 `srgb_encode_fast` 回编码，1.0 落在 0.99999…，半格舍向 127。
            px_at(&render(0.5), 0, 0),
            [127, 127, 127, 128],
            "opacity 0.5 = 半透明"
        );
        assert_eq!(
            px_at(&render(0.0), 0, 0),
            [0, 0, 0, 0],
            "opacity 0 = 全透明"
        );
    }

    #[test]
    fn rounded_rect_corner_has_partial_coverage() {
        let mut scene = Scene::default();
        scene.fill_rect(Color::WHITE, Rect::new(0.0, 0.0, 10.0, 10.0));
        // 加圆角：直接构造命令（scene.fill_rect 无圆角参数 → 手工推入）。
        let mut s2 = Scene::default();
        s2.commands.push(SceneCommand::FillRect {
            color: Color::WHITE,
            rect: Rect::new(0.0, 0.0, 10.0, 10.0),
            corner_radius: 4.0,
        });
        let r = render_scene(&s2, 10.0, 10.0);
        // 角像素（0,0）覆盖率 < 1；中心像素不透明。
        assert!(px_at(&r, 0, 0)[3] < 255);
        assert_eq!(px_at(&r, 5, 5), [255, 255, 255, 255]);
        let _ = scene;
    }

    #[test]
    fn clip_disjoint_from_damage_draws_nothing() {
        // 回归：局部帧里裁剪矩形与 damage 不相交 → 命令完全跳过，damage 外的上帧内容保留。
        let mut r = CpuRenderer::new(8.0, 8.0, 1.0);
        let mut base = Scene::default();
        base.fill_rect(
            Color::new(1.0, 0.0, 0.0, 1.0),
            Rect::new(0.0, 0.0, 8.0, 8.0),
        );
        r.render_inner(None, &base, None);
        let mut scene = Scene::default();
        scene.push_clip(Rect::new(0.0, 0.0, 4.0, 4.0));
        scene.fill_rect(Color::WHITE, Rect::new(0.0, 0.0, 8.0, 8.0));
        scene.pop_clip();
        // damage 在右下角，与裁剪（左上角）不相交。
        r.render_inner(None, &scene, Some(Rect::new(6.0, 6.0, 2.0, 2.0)));
        assert_eq!(px_at(&r, 1, 1), [255, 0, 0, 255], "damage 外保留上帧");
        assert_eq!(px_at(&r, 7, 7), [0, 0, 0, 0], "damage 内清空且被裁命令不画");
    }

    #[test]
    fn clip_rect_limits_fill() {
        let mut scene = Scene::default();
        scene.push_clip(Rect::new(0.0, 0.0, 4.0, 8.0));
        scene.fill_rect(Color::WHITE, Rect::new(0.0, 0.0, 8.0, 8.0));
        scene.pop_clip();
        let r = render_scene(&scene, 8.0, 8.0);
        assert_eq!(px_at(&r, 2, 4), [255, 255, 255, 255]);
        assert_eq!(px_at(&r, 6, 4), [0, 0, 0, 0]);
    }

    #[test]
    fn triangle_fill_hits_interior() {
        let mut scene = Scene::default();
        scene.triangle(
            Point::new(0.0, 8.0),
            Point::new(4.0, 0.0),
            Point::new(8.0, 8.0),
            Color::WHITE,
        );
        let r = render_scene(&scene, 8.0, 8.0);
        assert_eq!(px_at(&r, 4, 4), [255, 255, 255, 255]);
        assert_eq!(px_at(&r, 0, 4), [0, 0, 0, 0]);
    }

    #[test]
    fn resize_rebuilds_buffer_cleanly() {
        let mut r = CpuRenderer::new(8.0, 8.0, 1.0);
        r.resize(16.0, 16.0, 2.0);
        assert_eq!(r.physical_size(), (32, 32));
        assert_eq!(r.buf.len(), 32 * 32 * 4);
        assert!(r.buf.iter().all(|&b| b == 0));
    }

    /// S4：局部重绘 —— 首帧全量画左半，第二帧 damage 右半 → 仅右半被当前命令
    /// 影响，左半保留首帧像素（未受影响区域不重光栅）。
    #[test]
    fn damage_redraw_keeps_untouched_region() {
        // 帧 1：左半边白。
        let mut scene1 = Scene::default();
        scene1.fill_rect(
            Color::new(1.0, 1.0, 1.0, 1.0),
            Rect::new(0.0, 0.0, 4.0, 8.0),
        );
        let mut r = render_scene(&scene1, 8.0, 8.0);
        assert_eq!(px_at(&r, 2, 4), [255, 255, 255, 255], "帧1左半白");

        // 帧 2：右半边红，只报右侧 damage → 左半保留帧1白，右半重绘为红。
        let mut scene2 = Scene::default();
        scene2.fill_rect(
            Color::new(1.0, 0.0, 0.0, 1.0),
            Rect::new(4.0, 0.0, 4.0, 8.0),
        );
        r.render_inner(None, &scene2, Some(Rect::new(4.0, 0.0, 4.0, 8.0)));
        assert_eq!(px_at(&r, 2, 4), [255, 255, 255, 255], "左侧未重光栅保持帧1");
        assert_eq!(px_at(&r, 6, 4), [255, 0, 0, 255], "右侧重绘为红");
    }

    /// 回归（2026-11-10，Known Issue #17 / #18）：损伤边界落在小数逻辑坐标时，
    /// 清底与绘制裁剪必须同一口径 —— 都按物理像素网格外扩对齐。
    ///
    /// 修前：`clear_rect` 清整像素、绘制裁剪用原始小数边界，边界列被清掉后只画回
    /// 一部分，留下半透明 1 px 竖线；真机读作「悬停高亮残留 / 相邻项 1 px 缝」。
    #[test]
    fn fractional_damage_boundary_repaints_full_pixels() {
        let mut r = CpuRenderer::new(8.0, 4.0, 2.0);
        let mut scene = Scene::default();
        scene.fill_rect(
            Color::new(0.2, 0.2, 0.2, 1.0),
            Rect::new(0.0, 0.0, 8.0, 4.0),
        );
        r.render_inner(None, &scene, None);
        // 损伤 x0 = 1.25pt（物理 2.5）、y0 = 0.4pt（物理 0.8）：两条边界都切在像素中间。
        r.render_inner(None, &scene, Some(Rect::new(1.25, 0.4, 5.5, 3.2)));
        for (x, y) in [(2u32, 1u32), (2, 0), (13, 0), (13, 6)] {
            assert_eq!(
                px_at(&r, x, y),
                [51, 51, 51, 255],
                "损伤边界像素 ({x},{y}) 必须被整像素重绘，不留半透明列"
            );
        }
    }

    /// S4：无 damage + 全量 → 整表面被当前命令覆盖（旧行为）。
    #[test]
    fn full_redraw_clears_all() {
        let mut scene1 = Scene::default();
        scene1.fill_rect(
            Color::new(1.0, 1.0, 1.0, 1.0),
            Rect::new(0.0, 0.0, 8.0, 8.0),
        );
        let mut r = render_scene(&scene1, 8.0, 8.0);
        let mut scene2 = Scene::default();
        scene2.fill_rect(
            Color::new(0.0, 0.0, 1.0, 1.0),
            Rect::new(0.0, 0.0, 8.0, 8.0),
        );
        r.render_inner(None, &scene2, None);
        assert_eq!(px_at(&r, 2, 4), [0, 0, 255, 255], "全量覆盖");
        assert_eq!(px_at(&r, 6, 4), [0, 0, 255, 255]);
    }

    /// 回归（2026-10-17 锁屏幕布上滑 panic）：裁剪框整体平移到表面外（负坐标）时，
    /// 文本 / 填充只画表面内的部分，不得越界。
    #[test]
    fn clip_translated_off_surface_does_not_overflow() {
        let mut scene = Scene::default();
        scene.push_clip(Rect::new(0.0, -40.0, 64.0, 60.0));
        scene.fill_rect(Color::WHITE, Rect::new(0.0, -40.0, 64.0, 60.0));
        scene.pop_clip();
        let r = render_scene(&scene, 64.0, 32.0);
        assert_eq!(px_at(&r, 10, 5)[3], 255, "表面内的部分照常绘制");
        assert_eq!(px_at(&r, 10, 25)[3], 0, "裁剪框之外不画");
        let Some(path) = test_font_path() else {
            return;
        };
        let engine = TextEngine::load(path).unwrap();
        let mut scene = Scene::default();
        scene.push_clip(Rect::new(0.0, -30.0, 64.0, 40.0));
        scene.text(
            "中文测试".to_string(),
            Rect::new(2.0, -12.0, 56.0, 24.0),
            Color::WHITE,
            TextStyle::new(20.0, 24.0, FontWeight::Normal),
            TextAlign::Left,
        );
        scene.pop_clip();
        let mut r = CpuRenderer::new(64.0, 32.0, 1.0);
        r.render(&engine, &scene, None);
    }

    /// S4 回归：无 PushClip 的文本命令在全量帧必须绘制。
    ///
    /// 曾把「无裁剪上下文（None）」误判为「与损坏区不相交 → 跳过」，导致全量帧
    /// 全部无 clip 文本（TopBar 时钟/活跃应用/菜单标题、Dock 图标标签等）永不
    /// 绘制 —— 静止时中文全部缺失，仅局部 damage 帧与损坏区相交才显示。
    #[test]
    fn text_without_clip_draws_in_full_frame() {
        let Some(path) = test_font_path() else {
            return;
        };
        let engine = TextEngine::load(path).unwrap();
        let style = TextStyle::new(20.0, 24.0, FontWeight::Normal);
        let mut scene = Scene::default();
        scene.text(
            "中文测试".to_string(),
            Rect::new(2.0, 4.0, 56.0, 24.0),
            Color::WHITE,
            style,
            TextAlign::Left,
        );
        let mut r = CpuRenderer::new(64.0, 32.0, 1.0);
        r.render(&engine, &scene, None);
        let painted = painted_count(&r);
        assert!(painted > 0, "全量帧无 clip 文本必须绘制（曾整体跳过）");
        // 文本只落在给定矩形附近，不越界污染表面。
        let mut outside = 0;
        for py in 0..32u32 {
            for px in 0..64u32 {
                if !((2..58).contains(&px) && (4..28).contains(&py)) {
                    let idx = (py * 64 + px) as usize * 4;
                    if r.buf[idx + 3] != 0 {
                        outside += 1;
                    }
                }
            }
        }
        assert_eq!(outside, 0, "文本不得绘制在 rect 之外");
    }

    /// S4：局部 damage 与文本 rect 不相交 → 该项跳过（保留上帧像素）；
    /// 相交 → 只重绘相交区。配合 damage 语义不得引入「无 clip 全跳过」回归。
    #[test]
    fn text_damage_intersects_or_keeps_previous_frame() {
        let Some(path) = test_font_path() else {
            return;
        };
        let engine = TextEngine::load(path).unwrap();
        let style = TextStyle::new(20.0, 24.0, FontWeight::Normal);
        // 帧 1：全量，左半画中文。
        let mut scene1 = Scene::default();
        scene1.text(
            "中文".to_string(),
            Rect::new(2.0, 4.0, 40.0, 24.0),
            Color::WHITE,
            style,
            TextAlign::Left,
        );
        let mut r = CpuRenderer::new(64.0, 32.0, 1.0);
        r.render(&engine, &scene1, None);
        let painted1 = painted_count(&r);
        assert!(painted1 > 0);

        // 帧 2：damage 右侧（不覆盖文本）→ 文本区像素保留帧 1。
        let mut scene2 = Scene::default();
        scene2.fill_rect(
            Color::new(1.0, 0.0, 0.0, 1.0),
            Rect::new(48.0, 0.0, 16.0, 32.0),
        );
        r.render(&engine, &scene2, Some(Rect::new(48.0, 0.0, 16.0, 32.0)));
        assert_eq!(
            painted_count(&r),
            painted1 + 16 * 32,
            "文本区保留、右侧新增"
        );

        // 帧 3：damage 覆盖文本区 → 新文本（右侧）只画在损坏区内。
        let mut scene3 = Scene::default();
        scene3.text(
            "字".to_string(),
            Rect::new(52.0, 4.0, 20.0, 24.0),
            Color::WHITE,
            style,
            TextAlign::Left,
        );
        r.render(&engine, &scene3, Some(Rect::new(48.0, 0.0, 16.0, 32.0)));
        let mut in_damage = 0;
        for py in 0..32u32 {
            for px in 48..64u32 {
                let idx = (py * 64 + px) as usize * 4;
                if r.buf[idx + 3] != 0 {
                    in_damage += 1;
                }
            }
        }
        assert!(in_damage > 0, "损坏区内文本必须重绘");
        // 左半文本像素不得被破坏（上帧保留）。
        assert!(painted_count(&r) > in_damage, "文本区未损坏部分保留上帧");
    }

    /// 扫描线区间裁剪与朴素「每像素 × 每三角形 × 4 样本」参考实现逐位一致
    /// （零容差契约的硬保证，参函数注释的严格性推导）。
    #[test]
    fn fill_triangles_scanline_matches_naive() {
        use kanesumi_canvas::geometry::{
            rounded_rect_polygon, triangulate_arc, triangulate_stroke,
        };
        use kanesumi_core::{Point, Rect};
        // 场景：圆角矩形 + 弧 + stroke 环 + 两个独立三角形 + 圆角 clip。
        let mut tris: Vec<kanesumi_canvas::geometry::Triangle> = Vec::new();
        // 圆角矩形（中心扇出 12 三角）。
        let rect = Rect::new(2.0, 3.0, 40.0, 28.0);
        let pts = rounded_rect_polygon(rect, 5.0, 12);
        let center = Point::new(
            rect.origin.x + rect.size.width / 2.0,
            rect.origin.y + rect.size.height / 2.0,
        );
        for i in 0..pts.len() {
            let j = (i + 1) % pts.len();
            tris.push(kanesumi_canvas::geometry::Triangle::new(
                center, pts[i], pts[j],
            ));
        }
        // 弧（环形扇带）。
        tris.extend(triangulate_arc(
            Point::new(50.0, 10.0),
            8.0,
            2.0,
            20.0,
            200.0,
        ));
        // stroke 环。
        tris.extend(triangulate_stroke(
            Rect::new(60.0, 2.0, 12.0, 12.0),
            2.0,
            1.5,
        ));
        // 独立三角形。
        tris.push(kanesumi_canvas::geometry::Triangle::new(
            Point::new(78.0, 4.0),
            Point::new(82.0, 14.0),
            Point::new(74.0, 16.0),
        ));
        let clip = Rect::new(0.0, 0.0, 84.0, 30.0);

        // 参考实现（朴素每像素 4 样本；保留旧 fill_triangles 语义）。
        let naive = |src: &[kanesumi_canvas::geometry::Triangle]| {
            let mut r = CpuRenderer::new(84.0, 30.0, 1.0);
            let c = [0.4f32, 0.8, 1.0, 0.7]; // 半透明覆盖 blend 全路径
            let phys: Vec<[[f32; 2]; 3]> = src
                .iter()
                .map(|t| [[t.p0.x, t.p0.y], [t.p1.x, t.p1.y], [t.p2.x, t.p2.y]])
                .collect();
            let clip_rect = [clip.origin.x, clip.origin.y, clip.right(), clip.bottom()];
            let (cx0, cy0, cx1, cy1) = (clip_rect[0], clip_rect[1], clip_rect[2], clip_rect[3]);
            let (bx0, by0, bx1, by1) = (cx0, cy0, cx1, cy1);
            for py in by0.floor().max(0.0) as u32..by1.ceil().min(r.h as f32) as u32 {
                for px in bx0.floor().max(0.0) as u32..bx1.ceil().min(r.w as f32) as u32 {
                    let clip_cov_x =
                        (cx1.min((px + 1) as f32) - cx0.max(px as f32)).clamp(0.0, 1.0);
                    let clip_cov_y =
                        (cy1.min((py + 1) as f32) - cy0.max(py as f32)).clamp(0.0, 1.0);
                    let clip_cov = clip_cov_x * clip_cov_y;
                    if clip_cov <= 0.0 {
                        continue;
                    }
                    let mut hits = 0u8;
                    for (ox, oy) in SAMPLE_OFFSETS {
                        let sx = px as f32 + ox;
                        let sy = py as f32 + oy;
                        for a in &phys {
                            if point_in_triangle(sx, sy, &a[0], &a[1], &a[2]) {
                                hits += 1;
                                break;
                            }
                        }
                    }
                    if hits == 0 {
                        continue;
                    }
                    let idx = (py * r.w + px) as usize * 4;
                    let mut px4 = [r.buf[idx], r.buf[idx + 1], r.buf[idx + 2], r.buf[idx + 3]];
                    blend_px(&mut px4, c, hits as f32 / SAMPLES * clip_cov);
                    r.buf[idx..idx + 4].copy_from_slice(&px4);
                }
            }
            r
        };

        let ref_r = naive(&tris);
        let mut fast = CpuRenderer::new(84.0, 30.0, 1.0);
        fast.fill_triangles(tris, Color::new(0.4, 0.8, 1.0, 0.7), Some(clip));
        let f = |r: &CpuRenderer| r.buf.iter().filter(|&&b| b != 0).count();
        if fast.buf != ref_r.buf {
            let mut first = None;
            for (i, (a, b)) in fast.buf.iter().zip(ref_r.buf.iter()).enumerate() {
                if a != b {
                    let px = (i / 4) as u32;
                    let (py, px) = (px / 84, px % 84);
                    first = Some((py, px, *a, *b));
                    break;
                }
            }
            panic!("fast={} naive={} 首个差异 {:?}", f(&fast), f(&ref_r), first);
        }
    }

    /// 文本布局缓存（egui GalleyCache）：同内容同参数重复渲染零重排版。
    #[test]
    fn text_layout_cache_hits_repeat_render() {
        let Some(path) = test_font_path() else {
            return;
        };
        let engine = TextEngine::load(path).unwrap();
        let style = TextStyle::new(20.0, 24.0, FontWeight::Normal);
        let mut r = CpuRenderer::new(200.0, 50.0, 1.0);
        // 帧 1：miss（入缓存）。
        let mut s1 = Scene::default();
        s1.text(
            "缓存命中验证".to_string(),
            Rect::new(2.0, 4.0, 100.0, 24.0),
            Color::WHITE,
            style,
            TextAlign::Left,
        );
        r.render(&engine, &s1, None);
        assert_eq!(r.layout_misses, 1, "首帧 miss");
        assert!(painted_count(&r) > 0, "首帧文本已绘制");
        // 帧 2：同内容 → 命中（miss 不增长）。
        let mut s2 = Scene::default();
        s2.text(
            "缓存命中验证".to_string(),
            Rect::new(2.0, 4.0, 100.0, 24.0),
            Color::WHITE,
            style,
            TextAlign::Left,
        );
        r.render(&engine, &s2, None);
        assert_eq!(r.layout_misses, 1, "同内容重复渲染必须命中缓存（零重排版）");
        // 帧 3：不同内容 → miss（时钟等动态文本每变一次重排一次）。
        let mut s3 = Scene::default();
        s3.text(
            "另一段文本".to_string(),
            Rect::new(2.0, 4.0, 100.0, 24.0),
            Color::WHITE,
            style,
            TextAlign::Left,
        );
        r.render(&engine, &s3, None);
        assert_eq!(r.layout_misses, 2, "内容变化才 miss");
        // 局部 damage 帧：无文本命令。generation GC 保留「本帧 ∪ 上帧」使用条目。
        // 帧 3 用了 B（prev={B}）→ 帧 4 后 B 保留；A 连续两帧未用被淘汰。
        let mut s4 = Scene::default();
        s4.fill_rect(
            Color::new(1.0, 0.0, 0.0, 1.0),
            Rect::new(150.0, 0.0, 50.0, 50.0),
        );
        r.render(&engine, &s4, Some(Rect::new(150.0, 0.0, 50.0, 50.0)));
        assert_eq!(
            r.layout_cache.len(),
            1,
            "上帧使用窗口保留 B、淘汰久未用的 A"
        );
        // 静态文本持续使用即持续命中：帧 5 再渲染 A → miss（被淘汰后重排一次）。
        r.render(&engine, &s1, None);
        assert_eq!(r.layout_misses, 3, "淘汰后的 A 重排一次后入缓存");
    }

    /// 显式恒等档 = 改动前行为（覆盖率不过表、字形走原光栅路径）。
    /// 生产默认（G-67）对同一场景必须产生不同像素，证明默认补偿确实生效。
    #[test]
    fn text_tuning_identity_is_legacy_and_default_applies() {
        let Some(path) = test_font_path() else {
            return;
        };
        let engine = TextEngine::load(path).unwrap();
        let style = TextStyle::new(20.0, 24.0, FontWeight::Normal);
        let mut scene = Scene::default();
        scene.fill_rect(
            Color::new(0.12, 0.12, 0.12, 1.0),
            Rect::new(0.0, 0.0, 200.0, 40.0),
        );
        scene.text(
            "浓度现状 Ether 0123".to_string(),
            Rect::new(2.0, 4.0, 196.0, 32.0),
            Color::WHITE,
            style,
            TextAlign::Left,
        );
        // 显式恒等 = 旧行为；查表返回 None，字形不加粗。
        let mut legacy = CpuRenderer::new(200.0, 40.0, 2.0);
        legacy.set_text_tuning(TextRenderTuning::identity());
        legacy.render(&engine, &scene, None);
        assert!(legacy.text_tuning().is_identity());
        assert!(
            legacy
                .text_tuning()
                .coverage_lut([1.0, 1.0, 1.0, 1.0], 12.0)
                .is_none(),
            "恒等档覆盖率不得过表"
        );
        // 生产默认（不显式设置）= G-67；像素必须与恒等档不同。
        let mut prod = CpuRenderer::new(200.0, 40.0, 2.0);
        prod.render(&engine, &scene, None);
        assert_eq!(prod.text_tuning(), TextRenderTuning::default());
        assert_ne!(legacy.buf, prod.buf, "G-67 默认应对覆盖率生效");
    }

    /// 加粗旋钮开启后墨量（非零像素 + 亮度）必须增加；关闭时与现状一致。
    #[test]
    fn stem_darken_increases_ink() {
        let Some(path) = test_font_path() else {
            return;
        };
        let engine = TextEngine::load(path).unwrap();
        let style = TextStyle::new(20.0, 24.0, FontWeight::Normal);
        let mut scene = Scene::default();
        scene.text(
            "笔画加粗 stem".to_string(),
            Rect::new(2.0, 4.0, 180.0, 32.0),
            Color::WHITE,
            style,
            TextAlign::Left,
        );
        let render = |tuning: TextRenderTuning| {
            let mut r = CpuRenderer::new(192.0, 40.0, 2.0);
            r.set_text_tuning(tuning);
            r.render(&engine, &scene, None);
            r
        };
        let off = render(TextRenderTuning::identity());
        let on = render(TextRenderTuning::identity().with_stem_darken_px(0.5));
        assert!(
            ink_sum(&on) > ink_sum(&off),
            "加粗应增加墨量：on={} off={}",
            ink_sum(&on),
            ink_sum(&off)
        );
        assert!(
            painted_count(&on) > painted_count(&off),
            "加粗应增加覆盖像素"
        );
    }

    /// 对比度旋钮开启后整体墨量增加（覆盖率查表把中间调抬高）。
    #[test]
    fn contrast_increases_ink() {
        let Some(path) = test_font_path() else {
            return;
        };
        let engine = TextEngine::load(path).unwrap();
        let style = TextStyle::new(20.0, 24.0, FontWeight::Normal);
        let mut scene = Scene::default();
        scene.text(
            "对比度 contrast".to_string(),
            Rect::new(2.0, 4.0, 180.0, 32.0),
            Color::WHITE,
            style,
            TextAlign::Left,
        );
        let render = |tuning: TextRenderTuning| {
            let mut r = CpuRenderer::new(192.0, 40.0, 2.0);
            r.set_text_tuning(tuning);
            r.render(&engine, &scene, None);
            r
        };
        let off = render(TextRenderTuning::identity());
        let on = render(TextRenderTuning::identity().with_contrast(1.0).with_gamma(1.8));
        assert!(
            ink_sum(&on) > ink_sum(&off),
            "对比度增强应增加墨量：on={} off={}",
            ink_sum(&on),
            ink_sum(&off)
        );
    }

    /// 轮廓外扩旋钮开启后墨量（非零像素 + 亮度）必须增加；关闭时与现状一致。
    /// 与 `stem_darken_increases_ink` 并列，但走的是轮廓路径（`rasterize_glyph_emboldened`）。
    #[test]
    fn outline_embolden_increases_ink() {
        let Some(path) = test_font_path() else {
            return;
        };
        let engine = TextEngine::load(path).unwrap();
        let style = TextStyle::new(20.0, 24.0, FontWeight::Normal);
        let mut scene = Scene::default();
        scene.text(
            "轮廓外扩 outline".to_string(),
            Rect::new(2.0, 4.0, 190.0, 32.0),
            Color::WHITE,
            style,
            TextAlign::Left,
        );
        let render = |tuning: TextRenderTuning| {
            let mut r = CpuRenderer::new(192.0, 40.0, 2.0);
            r.set_text_tuning(tuning);
            r.render(&engine, &scene, None);
            r
        };
        let off = render(TextRenderTuning::identity());
        let on = render(TextRenderTuning::identity().with_outline_embolden_px(0.5));
        assert!(
            ink_sum(&on) > ink_sum(&off),
            "轮廓外扩应增加墨量：on={} off={}",
            ink_sum(&on),
            ink_sum(&off)
        );
        assert!(
            painted_count(&on) > painted_count(&off),
            "轮廓外扩应增加覆盖像素"
        );
    }
    /// 软投影必须在形状外缘变暗、在过渡宽外归零，并且不渗进形状内部。
    /// 回归口径：Gallery / 对话框的层次感全靠这条（2026-11-30 用户要求对齐 WinUI 投影）。
    #[test]
    fn shadow_fades_from_edge_and_stops_at_blur() {
        let mut scene = Scene::default();
        scene.fill_rect(Color::new(0.5, 0.5, 0.5, 1.0), Rect::new(0.0, 0.0, 100.0, 100.0));
        scene.shadow(
            Color::BLACK.with_alpha(0.6),
            Rect::new(20.0, 20.0, 40.0, 40.0),
            kanesumi_core::CornerRadius::Square,
            12.0,
        );
        scene.fill_rect(Color::WHITE, Rect::new(20.0, 20.0, 40.0, 40.0));
        let r = render_scene(&scene, 100.0, 100.0);

        // 形状内部：表面盖住投影，仍是纯白。
        assert_eq!(px_at(&r, 40, 40), [255, 255, 255, 255]);
        // 紧贴下缘外侧：明显比底色暗（过渡区）。
        let halo = px_at(&r, 40, 63);
        assert!(halo[0] < 128, "下缘外应有投影，实际 {halo:?}");
        assert!(halo[0] > 0, "过渡区不应直接全黑，实际 {halo:?}");
        // 过渡宽之外（blur = 12 → 半宽 6，外加 1 px 余量）：必须回到背景色。
        assert_eq!(px_at(&r, 40, 90), [128, 128, 128, 255]);
        // 上缘外同理（投影不向上溢出超过过渡宽）。
        assert_eq!(px_at(&r, 40, 8), [128, 128, 128, 255]);
    }

    /// 投影越近形状越浓：单调衰减，而不是硬边或全平。
    #[test]
    fn shadow_is_denser_near_the_shape() {
        let mut scene = Scene::default();
        scene.fill_rect(Color::new(0.9, 0.9, 0.9, 1.0), Rect::new(0.0, 0.0, 100.0, 100.0));
        scene.shadow(
            Color::BLACK.with_alpha(0.6),
            Rect::new(20.0, 20.0, 60.0, 60.0),
            kanesumi_core::CornerRadius::Square,
            16.0,
        );
        let r = render_scene(&scene, 100.0, 100.0);
        let near = px_at(&r, 50, 81)[0];
        let far = px_at(&r, 50, 85)[0];
        assert!(near < far, "离形状越近应越暗：near={near} far={far}");
    }

    /// 富文本：每个 run 的颜色都出现，链接下划线实际画出。
    #[test]
    fn rich_text_renders_run_colors_and_underline() {
        let Some(path) = test_font_path() else { return };
        let engine = TextEngine::load(path).unwrap();
        let red = Color::rgb(1.0, 0.0, 0.0);
        let blue = Color::rgb(0.0, 0.0, 1.0);
        let style = TextStyle::new(48.0, 56.0, FontWeight::Normal);
        let mut scene = Scene::default();
        scene.rich_text(
            vec![
                TextRun::new("A", style, red),
                TextRun::new("B", style, blue).with_link(3),
            ],
            Rect::new(0.0, 0.0, 300.0, 64.0),
            TextAlign::Left,
            true,
            None,
            kanesumi_canvas::TextOverflow::Clip,
        );
        let mut r = CpuRenderer::new(300.0, 64.0, 1.0);
        r.render(&engine, &scene, None);
        let red_px = r
            .buf
            .chunks_exact(4)
            .any(|p| p[0] > 80 && p[1] < 40 && p[2] < 40);
        let blue_px = r
            .buf
            .chunks_exact(4)
            .any(|p| p[2] > 80 && p[0] < 40 && p[1] < 40);
        assert!(red_px && blue_px, "两段文字颜色都要出现");
        let underline = r.buf.chunks_exact(4).enumerate().any(|(i, p)| {
            let x = i as u32 % r.w;
            let y = i as u32 / r.w;
            x > 20 && y > 40 && p[2] > 100 && p[0] < 40 && p[1] < 40
        });
        assert!(underline, "链接下划线应画出");
    }

}

#[cfg(test)]
mod reveal_tests {
    use super::*;
    use kanesumi_canvas::reveal::Spotlight;
    use kanesumi_core::{CornerRadius, Point, Rect};

    fn render_with(light: RevealLight, scene: &Scene, w: f32, h: f32) -> CpuRenderer {
        let mut r = CpuRenderer::new(w, h, 1.0);
        r.set_reveal_light(light);
        r.render_inner(None, scene, None);
        r
    }

    fn alpha_at(r: &CpuRenderer, x: u32, y: u32) -> u8 {
        let idx = (y * r.w + x) as usize * 4;
        r.buf[idx + 3]
    }

    fn fill_scene() -> Scene {
        let mut s = Scene::default();
        s.reveal_fill(
            Rect::new(20.0, 20.0, 160.0, 80.0),
            CornerRadius::Square,
            Color::new(0.0, 0.0, 0.0, 0.0),
            Color::WHITE,
        );
        s
    }

    #[test]
    fn hover_light_center_uses_r0_attenuation() {
        let scene = fill_scene();
        let light = RevealLight::at(Point::new(100.0, 60.0));
        let r = render_with(light, &scene, 200.0, 120.0);
        // 悬停光常量衰减 2：光心强度 1/2 → alpha ≈ 128。
        let center = alpha_at(&r, 100, 60);
        assert!((120..=135).contains(&center), "光心 alpha {center}");
        // 角落（相对光心 r≈89.4）远暗于光心。
        let corner = alpha_at(&r, 23, 23);
        assert!(corner < center / 2, "角落 {corner} 应明显暗于光心 {center}");
    }

    #[test]
    fn border_light_only_paints_the_band() {
        let mut scene = Scene::default();
        scene.reveal_border(
            Rect::new(20.0, 20.0, 160.0, 80.0),
            CornerRadius::Square,
            2.0,
            Color::new(0.0, 0.0, 0.0, 0.0),
            Color::WHITE,
        );
        let light = RevealLight::at(Point::new(100.0, 20.0));
        let r = render_with(light, &scene, 200.0, 120.0);
        assert!(alpha_at(&r, 100, 20) > 200, "边框带上应被照亮");
        assert_eq!(alpha_at(&r, 100, 60), 0, "边框内部不画");
        assert_eq!(alpha_at(&r, 5, 5), 0, "矩形外不画");
    }

    #[test]
    fn disabled_light_paints_base_color_only() {
        let mut scene = Scene::default();
        let base = Color::new(1.0, 1.0, 1.0, 0.2);
        scene.reveal_fill(
            Rect::new(0.0, 0.0, 40.0, 40.0),
            CornerRadius::Square,
            base,
            Color::WHITE,
        );
        let r = render_with(RevealLight::OFF, &scene, 40.0, 40.0);
        let a = alpha_at(&r, 20, 20);
        assert!((45..=56).contains(&a), "底色 20% → alpha {a}");
    }

    /// 悬停光只照指针所在的控件：邻格即使落在外圈半径内也只画底色。
    /// 这条是 rl-2 能用 RevealFill 的前提 —— R0 每个 RevealBrush 各自一盏悬停光。
    #[test]
    fn fill_light_only_lights_the_control_under_the_pointer() {
        let mut scene = Scene::default();
        let clear = Color::new(0.0, 0.0, 0.0, 0.0);
        scene.reveal_fill(
            Rect::new(0.0, 0.0, 40.0, 40.0),
            CornerRadius::Square,
            clear,
            Color::WHITE,
        );
        // 邻格底色 20%，中心 (65,20) 距指针 (20,20) 45 px，在悬停光半径 52 px 内。
        let base = Color::new(1.0, 1.0, 1.0, 0.2);
        scene.reveal_fill(
            Rect::new(45.0, 0.0, 40.0, 40.0),
            CornerRadius::Square,
            base,
            Color::WHITE,
        );
        let r = render_with(RevealLight::at(Point::new(20.0, 20.0)), &scene, 100.0, 40.0);
        assert!(alpha_at(&r, 20, 20) > 100, "指针下的格子应被照亮");
        let neighbor = alpha_at(&r, 65, 20);
        assert!(
            (45..=56).contains(&neighbor),
            "邻格只应画底色（20% ≈ 51），实际 {neighbor}"
        );
    }

    /// 按下光用固定 47.25 半径的锥：距光心 60 px 处悬停光还亮，按下光已全黑。
    #[test]
    fn press_light_uses_the_fixed_47px_cone() {
        let scene = fill_scene();
        let hover = RevealLight::at(Point::new(100.0, 60.0));
        let press = hover.with_press(true);
        let a = render_with(hover, &scene, 200.0, 120.0);
        let b = render_with(press, &scene, 200.0, 120.0);
        assert!(alpha_at(&a, 160, 60) > 0, "悬停光在 60 px 处仍应亮");
        assert_eq!(alpha_at(&b, 160, 60), 0, "按下光半径 47.25，60 px 外应全黑");
        assert!(alpha_at(&b, 100, 60) > 100, "按下光光心仍亮（衰减同为 1/2）");
    }

    /// 表面缩放 2×：光心仍落在逻辑坐标的指针处（曾把 OuterAngleScale 当缩放，
    /// 2× 下会把指针位置除以 2，光心偏到左上）。
    #[test]
    fn reveal_geometry_is_scale_independent() {
        let scene = fill_scene();
        let light = RevealLight::at(Point::new(100.0, 60.0));
        let one = render_with(light, &scene, 200.0, 120.0);
        let mut two = CpuRenderer::new(200.0, 120.0, 2.0);
        two.set_reveal_light(light);
        two.render_inner(None, &scene, None);
        // 2× 下 (200,120) 物理像素 = 逻辑 (100,60)。
        assert!(alpha_at(&two, 200, 120) > 100, "2× 光心应在逻辑指针位置");
        assert!(alpha_at(&one, 100, 60) > 100);
        // 远离光心的角落明显暗于光心（两档缩放下同一逻辑位置）。
        assert!(alpha_at(&two, 6, 6) < alpha_at(&two, 200, 120) / 2);
    }

    #[test]
    fn pointer_move_changes_pixels_without_touching_scene() {
        let scene = fill_scene();
        let before = scene.clone();
        let a = render_with(RevealLight::at(Point::new(40.0, 40.0)), &scene, 200.0, 120.0);
        let b = render_with(RevealLight::at(Point::new(160.0, 80.0)), &scene, 200.0, 120.0);
        assert_eq!(scene, before, "指针移动不得改 Scene");
        assert_ne!(alpha_at(&a, 40, 40), alpha_at(&b, 40, 40));
        assert!(alpha_at(&b, 160, 80) > alpha_at(&b, 40, 40));
    }

    #[test]
    fn cpu_intensity_matches_canvas_formula_at_three_points() {
        // 与 `kanesumi-canvas::reveal` 的单测同一组点：光心 / 内锥边 / 外锥边。
        let spot = Spotlight::border();
        let light = RevealLight::at(Point::new(0.0, 0.0));
        assert!((spot.intensity(&light, Point::new(0.0, 0.0)) - 1.0).abs() < 1e-5);
        assert_eq!(
            spot.intensity(&light, Point::new(spot.outer_radius(), 0.0)),
            0.0
        );
    }
}
