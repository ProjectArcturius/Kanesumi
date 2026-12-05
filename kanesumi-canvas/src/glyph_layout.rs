// 文本放置唯一真源下沉 canvas，供既有 CPU/wgpu 与合成器 GLES 共用。
// 参 docs/SCENE_IDENTITY.md §文本放置；旧 render::glyph_layout 路径兼容保留。
// glyph_layout.rs —— 文本排版 → 字形放置（GPU 渲染器与 CPU 光栅器共用，平台无关）。
//
// 自 render.rs 拆出（2026-10-01）：CPU 光栅器（快照 / layer 表面）此前因依赖 wgpu 模块里的这段
// 排版代码而只能在 Linux 编译，Windows 上无法出样张。拆出后 cpu_raster / snapshot 跨平台。

use std::collections::HashMap;

use crate::TextAlign;
use crate::text::{TextEngine, TextLayoutOptions};
use kanesumi_core::{Rect, TextVAlign, TextStyle};

/// 文字浓度旋钮（tx1/tx2 spike → G-67 进生产 → §112 重调 → tp-c4b 覆盖率补偿）。
///
/// 默认值 = 生产默认：contrast 0.2 / gamma 1.0 / 覆盖率补偿满量（恒等档见 `identity`）。
/// CPU 与 GPU 两条光栅路径都要消费：CPU 在 `cpu_raster::blit_coverage` 处过 `coverage_lut`；
/// GPU 在 `render.rs` 的 `TEXT_SHADER` 里对采样覆盖率套 `tune_coverage` 同一条公式。
/// 参 Ether `docs/DECISIONS_2026-10-05.md` §112（实测标定 `docs/research/fw1/TUNE.md`）。
/// 五个字段都作用于字形「进入混合之前」：
/// - `srgb_compensation`：sRGB 等效覆盖率补偿（tp-c4b，参 `docs/third_party/reports/tp-c4.md` §6）。
///   CPU 先算覆盖率再进混合；GPU 片元同一公式。强度按物理 em 收敛，见
///   `srgb_compensation_for_size`。
/// - `contrast` / `gamma`：覆盖率 → 覆盖率的预混合查表（`coverage_lut` / `tune_coverage`）。
/// - `stem_darken_px`：覆盖率掩码的亚像素膨胀（横 / 纵最大值滤波按比例混合）—— tx1
///   的旧途径，产生灰色光晕、边缘发虚，调度者审阅判定**不可用**，仅留作反例对照。
/// - `outline_embolden_px`：轮廓沿法线外扩（tx2 新增）—— 在轮廓进光栅器前加粗，
///   边缘仍是干净反走样阶梯，是推荐的加粗途径（§112 生产默认仍关）。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct TextRenderTuning {
    /// sRGB 等效覆盖率补偿强度（0 = 关，1 = 满量）。实际强度按物理 em 再收敛。
    pub srgb_compensation: f32,
    /// 对比度增强强度（0 = 关）。以 0.5 为轴做 S 形拉伸。
    pub contrast: f32,
    /// 小字号区（物理 em ≤ 16 px）的 gamma（1.0 = 关）。>1 提亮中间调，细笔画变浓。
    pub gamma: f32,
    /// 大字号区（物理 em ≥ 24 px）的 gamma，配 [`LUMA_SLOPE_LARGE`]；16–24 px 与 `gamma`
    /// 按补偿同一条 smoothstep 过渡。标定对象是 Windows DirectWrite（DECISIONS_2026-12-04 §1）。
    pub gamma_large: f32,
    /// 大字号区的亮度系数（`gamma_eff = gamma_large · (1 + 系数 · (luma − 0.5))`）。生产默认
    /// [`LUMA_SLOPE_LARGE`]；`identity` / `with_gamma` 取旧值 0.30，复现分档前的公式。
    pub luma_slope_large: f32,
    /// 笔画加粗基准量（物理像素，2× 下的档位 0 / 0.25 / 0.5）。实际量按字号递减。
    pub stem_darken_px: f32,
    /// 轮廓外扩基准量（物理像素，2× 下的档位 0 / 0.15 / 0.30）。实际量按字号递减。
    pub outline_embolden_px: f32,
}

impl TextRenderTuning {
    /// 链式改 sRGB 覆盖率补偿强度（tp-c4b）。
    pub const fn with_srgb_compensation(mut self, compensation: f32) -> Self {
        self.srgb_compensation = compensation;
        self
    }

    /// 链式改对比度（`#[non_exhaustive]` 后外部不能再写字面量）。
    pub const fn with_contrast(mut self, contrast: f32) -> Self {
        self.contrast = contrast;
        self
    }

    /// 链式改 gamma：复现 2026-12-04 分档前的单一 gamma 公式 —— 大小字号同值、亮度系数
    /// 都取 0.30（实验与旧样张复现用）。只改大字号档用 [`Self::with_gamma_large`] /
    /// [`Self::with_luma_slope_large`]，须在本调用之后。
    pub const fn with_gamma(mut self, gamma: f32) -> Self {
        self.gamma = gamma;
        self.gamma_large = gamma;
        self.luma_slope_large = LUMA_SLOPE_SMALL;
        self
    }

    /// 链式改大字号区 gamma。
    pub const fn with_gamma_large(mut self, gamma: f32) -> Self {
        self.gamma_large = gamma;
        self
    }

    /// 链式改大字号区亮度系数。
    pub const fn with_luma_slope_large(mut self, slope: f32) -> Self {
        self.luma_slope_large = slope;
        self
    }

    /// 链式改笔画加粗量。
    pub const fn with_stem_darken_px(mut self, px: f32) -> Self {
        self.stem_darken_px = px;
        self
    }

    /// 链式改轮廓外扩量。
    pub const fn with_outline_embolden_px(mut self, px: f32) -> Self {
        self.outline_embolden_px = px;
        self
    }
}

impl Default for TextRenderTuning {
    /// 生产默认：contrast 0.2；小字号区 gamma 1.0 + 覆盖率补偿满量（tp-c4b，1×）；大字号区
    /// gamma 1.37 + 亮度系数 −0.64（DirectWrite，2×）；加粗仍关。
    ///
    /// 大字号区（物理 em ≥ 24 px，即 2× 下 §112 六行全部）2026-12-04 起以 Windows DirectWrite
    /// （192 DPI 灰度，Noto Sans SC 按 wght 轴取值）为标定基准（Ether `DECISIONS_2026-12-04` §1）：
    /// 浅色六行偏差 ≤ 1.2%，深色 −2.2…+2.1%。此前对 Chrome 期望图标定的 gamma 1.0 / 系数 +0.30
    /// 让 2× 浅色只有 DirectWrite 的 0.83–0.90。数据 `docs/research/dwrite_ink_2026-12-04.md`。
    ///
    /// 小字号区（≤ 16 px）与改动前逐值相同；16–24 px 两档按补偿同一条 smoothstep 过渡。
    /// 取值与来源登记在 `docs/CANON_VS_TEMPORARY.md` T53–T54、T75。
    fn default() -> Self {
        Self {
            srgb_compensation: 1.0,
            contrast: 0.2,
            gamma: 1.0,
            gamma_large: 1.37,
            luma_slope_large: LUMA_SLOPE_LARGE,
            stem_darken_px: 0.0,
            outline_embolden_px: 0.0,
        }
    }
}

/// sRGB 等效补偿往「减薄」方向（浅字深底）时只取的倍数（DECISIONS_2026-12-04 §2，方案 B）。
///
/// tp-c4b 的等效补偿对深字浅底加重、对浅字深底减薄；减薄满量时 1× 深色小字（12–15 px）只有
/// DirectWrite 的 0.73–0.86，完全不减薄又重到 1.06–1.11。扫描 0.2–0.4 取 0.4：1.001 / 1.000 / 0.984。
/// 加重方向（深字浅底）不受影响，浅色主题逐值不变。数据 `docs/research/dwrite_ink_2026-12-04.md` §方案 B。
pub const COMP_THINNING_SCALE: f32 = 0.4;

/// 小字号区的亮度系数：`gamma_eff = gamma · (1 + 0.30 · (luma − 0.5))`（§67 起沿用，tp-c4b 据此标定 1×）。
const LUMA_SLOPE_SMALL: f32 = 0.30;

/// 大字号区的亮度系数（DECISIONS_2026-12-04 §1）：取负 —— 深字多加、浅字少加。
///
/// 对拍 DirectWrite（192 DPI 灰度，Noto Sans SC 按 wght 轴取值）：旧系数 +0.30 让浅字深底反而更浓，
/// 2× 下 gamma 调到能让深字浅底贴上 DirectWrite 时，浅字深底会重到 1.10–1.21。与 `gamma_large = 1.37`
/// 联合扫描得出：浅色六行偏差 ≤ 1.2%，深色六行 −2.2…+2.1%。数据 `docs/research/dwrite_ink_2026-12-04.md`。
pub const LUMA_SLOPE_LARGE: f32 = -0.64;

impl TextRenderTuning {
    /// 恒等档（改动前行为）：不查表、不加粗、不补偿。用于「显式关闭」与旧样张复现。
    pub const fn identity() -> Self {
        Self {
            srgb_compensation: 0.0,
            contrast: 0.0,
            gamma: 1.0,
            gamma_large: 1.0,
            luma_slope_large: LUMA_SLOPE_SMALL,
            stem_darken_px: 0.0,
            outline_embolden_px: 0.0,
        }
    }

    /// 是否恒等档（对比度/gamma 不作用、覆盖率不补偿、字形几何不变）。参 `identity`。
    pub const fn is_identity(&self) -> bool {
        self.srgb_compensation == 0.0
            && self.contrast == 0.0
            && self.gamma == 1.0
            && self.gamma_large == 1.0
            && self.stem_darken_px == 0.0
            && self.outline_embolden_px == 0.0
    }

    /// 字形几何是否需要走 tuned 路径（掩码膨胀或轮廓加粗开启）。
    /// 对比度 / gamma 只作用于覆盖率进混合之前，不改字形位图与放置，故不计入。
    pub const fn needs_glyph_tuning(&self) -> bool {
        self.stem_darken_px > 0.0 || self.outline_embolden_px > 0.0
    }

    /// 该物理字号下的实际加粗量（物理像素）。
    ///
    /// 参照 Adobe CFF stem darkening「小字号加得多」的曲线形状：以 30 px
    /// （逻辑 15 @2×）为基准，量随物理字号反比缩放，并夹在 [0.5, 2.0] 倍之间
    /// 防止极端字号发散。这是形状近似，非 Adobe 逐值复刻。
    pub fn stem_darken_for_size(&self, size_px: f32) -> f32 {
        darken_amount_for_size(self.stem_darken_px, size_px)
    }

    /// 该物理字号下的实际轮廓外扩量（物理像素）。曲线与 `stem_darken_for_size` 同款。
    pub fn outline_embolden_for_size(&self, size_px: f32) -> f32 {
        darken_amount_for_size(self.outline_embolden_px, size_px)
    }

    /// 该物理字号下的 sRGB 等效补偿强度（0..=1）。
    ///
    /// 曲线：物理 em ≤ 16 px 满量，24 px 及以上归零，中间 smoothstep 过渡。16 px = 1× 下
    /// 12 pt、24 px = 2× 下 12 pt —— 后者是 §112 六行表的最小行，补偿必须在那里归零，
    /// 否则 2× 重标定守不住 ±2%。取值与来源登记在 `docs/CANON_VS_TEMPORARY.md` T53–T54。
    pub fn srgb_compensation_for_size(&self, size_px: f32) -> f32 {
        if self.srgb_compensation <= 0.0 || !size_px.is_finite() || size_px <= 0.0 {
            return 0.0;
        }
        (small_size_weight(size_px) * self.srgb_compensation).clamp(0.0, 1.0)
    }

    /// contrast / gamma 是否全关（旧「contrast == 0 && gamma == 1」短路，加上大字号档）。
    const fn gamma_off(&self) -> bool {
        self.contrast == 0.0 && self.gamma == 1.0 && self.gamma_large == 1.0
    }

    /// 该前景色、物理字号下的有效 gamma（含亮度项）；全关时返回 1.0（GPU 据此短路）。
    ///
    /// 小字号区沿用 `gamma` 与 `LUMA_SLOPE_SMALL`（1× 小字的 tp-c4b 标定不动），大字号区用
    /// `gamma_large` 与 `luma_slope_large`（默认档 2× 对拍 DirectWrite），中间按补偿同一条曲线过渡。
    /// GPU 两条管线逐顶点 / 实例携带本值，片元只做 `pow(cov, 1 / gamma_eff)`，公式不在 WGSL 里分叉。
    pub fn gamma_for(&self, color: [f32; 4], size_px: f32) -> f32 {
        if self.gamma_off() {
            return 1.0;
        }
        let luma = (0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2]).clamp(0.0, 1.0);
        let small = self.gamma * (1.0 + LUMA_SLOPE_SMALL * (luma - 0.5));
        let large = self.gamma_large * (1.0 + self.luma_slope_large * (luma - 0.5));
        let w = small_size_weight(size_px);
        (large + (small - large) * w).max(0.05)
    }

    /// 前景色（sRGB 直通 rgba）+ 物理字号 → 覆盖率映射表；恒等档时返回 `None`（保持原样）。
    ///
    /// 表由 `tune_coverage` 逐档生成，保证 CPU 与 GPU 片元着色器是同一条公式。
    pub fn coverage_lut(&self, color: [f32; 4], size_px: f32) -> Option<[u8; 256]> {
        if self.srgb_compensation_for_size(size_px) <= 0.0 && self.gamma_off() {
            return None;
        }
        let mut lut = [0u8; 256];
        for (i, slot) in lut.iter_mut().enumerate() {
            *slot = (self.tune_coverage(i as f32 / 255.0, color, size_px) * 255.0).round() as u8;
        }
        Some(lut)
    }

    /// 单点覆盖率补偿 —— CPU 查表与 GPU 片元着色器的唯一真源。
    ///
    /// 1. sRGB 等效补偿（tp-c4b）：线性光混合会把 AA 边缘的中间值抬亮，小字号因此偏淡。
    ///    反演到「sRGB 空间直接 lerp」的等效覆盖率：
    ///    `eq = (decode(bg·(1−cov) + luma·cov) − decode(bg)) / (decode(luma) − decode(bg))`，
    ///    背景按 `bg = 1 − luma` 估（深字浅底 / 浅字深底两个方向自动相反）。再按物理 em
    ///    收敛：`cov = cov + k(size)·(eq − cov)`。
    /// 2. 按前景亮度选择 gamma：`gamma_eff = gamma × (1 + 0.3·(luma − 0.5))` —— 亮字
    ///    （深底）最多 ×1.15，暗字（浅底）最多 ×0.85。
    /// 3. gamma：`g = cov^(1/gamma_eff)`（gamma>1 提亮中间调）。
    /// 4. contrast：`out = clamp(0.5 + (g − 0.5)·(1 + contrast), 0, 1)`。
    ///
    /// ⚠ GPU 端 `render.rs` 的 `TEXT_SHADER` 与 `canvas_v2` 的 `CANVAS2_SHADER` 有同一公式的
    /// WGSL 版本；改动此处必须同步，由 `gpu_formula_matches_cpu_lut` 测试守住逐值一致。
    pub fn tune_coverage(&self, cov: f32, color: [f32; 4], size_px: f32) -> f32 {
        let luma = (0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2]).clamp(0.0, 1.0);
        let k = self.srgb_compensation_for_size(size_px);
        let mut cov = if k > 0.0 {
            let d = srgb_equivalent_coverage(cov, luma) - cov;
            cov + k * if d < 0.0 { d * COMP_THINNING_SCALE } else { d }
        } else {
            cov
        };
        let gamma_eff = self.gamma_for(color, size_px);
        if self.contrast == 0.0 && gamma_eff == 1.0 {
            return cov;
        }
        let g = cov.powf(1.0 / gamma_eff);
        cov = (0.5 + (g - 0.5) * (1.0 + self.contrast)).clamp(0.0, 1.0);
        cov
    }
}

/// 小字号权重：物理 em ≤ 16 px 为 1，≥ 24 px 为 0，中间 smoothstep（tp-c4b 曲线原值）。
///
/// 16 px = 1× 下 12 pt，24 px = 2× 下 12 pt（§112 六行表最小行）。非法字号按小字号处理
/// （gamma 取小字号档）；补偿那一侧仍由 `srgb_compensation_for_size` 先判「非法即不补」。
fn small_size_weight(size_px: f32) -> f32 {
    const FULL_PX: f32 = 16.0;
    const ZERO_PX: f32 = 24.0;
    if !size_px.is_finite() || size_px <= FULL_PX {
        return 1.0;
    }
    if size_px >= ZERO_PX {
        return 0.0;
    }
    let t = (size_px - FULL_PX) / (ZERO_PX - FULL_PX);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// sRGB 解码。
#[inline]
fn srgb_decode(c: f32) -> f32 {
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// 与「sRGB 空间直接 lerp」等效的覆盖率（背景按 `1 − luma` 估）。
///
/// 中点无对比（前景与估计背景同亮度）时分母趋零，直接原样返回，避免除零放大噪声。
fn srgb_equivalent_coverage(cov: f32, luma: f32) -> f32 {
    let fg = luma.clamp(0.0, 1.0);
    let bg = 1.0 - fg;
    let target = bg * (1.0 - cov) + fg * cov;
    let den = srgb_decode(fg) - srgb_decode(bg);
    if den.abs() < 1e-4 {
        return cov;
    }
    ((srgb_decode(target) - srgb_decode(bg)) / den).clamp(0.0, 1.0)
}

/// 加粗 / 外扩量随物理字号递减的公共曲线（tx1 沿用）：以 30 px 为基准反比缩放，
/// 夹在 [0.5, 2.0] 倍之间防极端字号发散。
fn darken_amount_for_size(base_px: f32, size_px: f32) -> f32 {
    if base_px <= 0.0 || size_px <= 0.0 || !size_px.is_finite() {
        return 0.0;
    }
    const REFERENCE_PX: f32 = 30.0;
    let factor = (REFERENCE_PX / size_px).clamp(0.5, 2.0);
    base_px * factor
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct GlyphKey {
    pub engine_id: u64,
    pub font_id: u32,
    pub glyph_id: u16,
    pub size_bits: u32,
}

pub fn glyph_key(engine_id: u64, font_id: u32, glyph_id: u16, size_px: f32) -> GlyphKey {
    GlyphKey {
        engine_id,
        font_id,
        glyph_id,
        size_bits: size_px.to_bits(),
    }
}

/// 一段排版后的字形放置记录（逻辑坐标）。GPU（emit_text）与 CPU（cpu_raster）共用。
#[non_exhaustive]
pub struct PlacedGlyph {
    pub key: GlyphKey,
    /// 字形位图左上角（逻辑坐标）。
    pub x: f32,
    pub y: f32,
    /// 字形位图尺寸（逻辑坐标）。
    pub w: f32,
    pub h: f32,
}

/// 单行标签（`wrap == false` 且 `max_lines == Some(1)`）按 `style.v_align` 把
/// 一行行盒放进目标矩形，返回用于**排版与裁剪**的矩形。参 o4 纵向对齐。
///
/// - `Top` 恒等返回原矩形（改前行为逐像素不变，裁剪范围也不变）；
/// - `Center` / `Bottom` 返回高度为一行 `line_height` 的行盒矩形：
///   中线对齐矩形中线 / 下沿贴矩形下沿。矩形矮于一行时 Center 上下溢出
///   （行盒比矩形高 → 裁剪范围反而扩大，字不被裁）。
/// - 多行路径（paragraph / 自动换行）原样返回，纵排语义不变。
pub fn text_rect_with_valign(
    engine: &TextEngine,
    rect: Rect,
    style: TextStyle,
    wrap: bool,
    max_lines: Option<usize>,
) -> Rect {
    if wrap || max_lines != Some(1) || style.v_align == TextVAlign::Top {
        return rect;
    }
    let lh = style.line_height.max(0.0);
    let dy = match style.v_align {
        TextVAlign::Top => 0.0,
        // 光学居中：让参照墨迹中线（`"中H"`，与内容无关）落在矩形中线，而不是让行盒中线
        // 落在中线 —— 后者会让汉字 / 数字 / 大写整体偏下（参 de-a2）。
        TextVAlign::Center => rect.size.height / 2.0 - engine.optical_center(style),
        TextVAlign::Bottom => rect.size.height - lh,
    };
    Rect::new(rect.origin.x, rect.origin.y + dy, rect.size.width, lh)
}

/// 排版一段文本 → 字形放置列表（placement 与旧 emit_text 完全一致）。
/// 字形位图缓存：miss 才 rasterize 入库（静态文本零重栅格化）。
/// 生产（GPU / CPU）路径用本入口 —— 等价于「全默认旋钮」。
#[allow(clippy::too_many_arguments)]
pub fn layout_text_glyphs(
    engine: &TextEngine,
    glyph_bitmaps: &mut HashMap<GlyphKey, (crate::text::GlyphMetrics, Vec<u8>)>,
    content: &str,
    rect: Rect,
    style: TextStyle,
    align: TextAlign,
    wrap: bool,
    max_lines: Option<usize>,
    overflow: crate::TextOverflow,
    scale: f32,
) -> Vec<PlacedGlyph> {
    layout_text_glyphs_tuned(
        engine,
        glyph_bitmaps,
        content,
        rect,
        style,
        align,
        wrap,
        max_lines,
        overflow,
        scale,
        TextRenderTuning::default(),
    )
}

/// 同 `layout_text_glyphs`，但按 `tuning` 在光栅化时施加笔画加粗（覆盖率膨胀）。
/// 加粗会改变字形位图与放置用的 metrics（四周补偿 pad），故旋钮变化时调用方必须
/// 清空字形与布局缓存（见 `CpuRenderer::set_text_tuning`）。
#[allow(clippy::too_many_arguments)]
pub fn layout_text_glyphs_tuned(
    engine: &TextEngine,
    glyph_bitmaps: &mut HashMap<GlyphKey, (crate::text::GlyphMetrics, Vec<u8>)>,
    content: &str,
    rect: Rect,
    style: TextStyle,
    align: TextAlign,
    wrap: bool,
    max_lines: Option<usize>,
    overflow: crate::TextOverflow,
    scale: f32,
    tuning: TextRenderTuning,
) -> Vec<PlacedGlyph> {
    // 光栅化用物理字号（保字形清晰），放置坐标用逻辑。
    let size_phys = style.size * scale;
    let mut options =
        TextLayoutOptions::wrapped(rect.size.width, rect.size.height, style.line_height);
    options.letter_spacing_em = style.letter_spacing_em;
    options.max_lines = max_lines;
    options.wrap = wrap;
    options.overflow = overflow;
    // 字重随样式生效（T7）：排版与塑形同字面，字形缓存按 font_id 天然隔离。
    options.weight = style.weight;
    let layout = engine.layout_box(content, style.size, options);
    let line_advance = style.line_height;
    let ascent_log = engine.ascent(size_phys) / scale;

    let mut out = Vec::new();
    let mut line_y = rect.origin.y;
    for line in &layout.lines {
        // 对齐决定行首 x（逻辑）
        let line_w = line.width;
        let x_log = match align {
            TextAlign::Left => rect.origin.x,
            TextAlign::Center => rect.origin.x + (rect.size.width - line_w) / 2.0,
            TextAlign::Right => rect.origin.x + rect.size.width - line_w,
        };
        let baseline = line_y + ascent_log;
        let mut pen = x_log;
        for glyph in engine.shape_line_weighted(
            &line.content,
            style.size,
            style.letter_spacing_em,
            style.weight,
        ) {
            let key = glyph_key(engine.identity(), glyph.font_id, glyph.glyph_id, size_phys);
            let metrics = if let Some((m, _)) = glyph_bitmaps.get(&key) {
                // B0/A4 字形 census（KANESUMI_GLYPH_CENSUS=1，缺省关；cache-hit 行 bytes=0）。
                crate::census::record_glyph(
                    "cpu",
                    engine.identity(),
                    glyph.font_id,
                    glyph.glyph_id,
                    size_phys,
                    scale,
                    m.width as u32,
                    m.height as u32,
                    0,
                    "cache-hit",
                );
                *m
            } else {
                // 轮廓外扩在光栅化之前施加（`embolden == 0` 时内部短路回原路径）；
                // 掩码膨胀（stem_darken）仍在位图上做，二者可独立开关。
                let embolden = tuning.outline_embolden_for_size(size_phys);
                let (m, b) = engine.rasterize_glyph_emboldened(
                    glyph.font_id,
                    glyph.glyph_id,
                    size_phys,
                    embolden,
                );
                let (m, b) = tune_glyph_bitmap(m, b, size_phys, tuning);
                // 字形 census：raster 行带位图字节（cache-hit 行不计，避免同一位图重复计数）。
                crate::census::record_glyph(
                    "cpu",
                    engine.identity(),
                    glyph.font_id,
                    glyph.glyph_id,
                    size_phys,
                    scale,
                    m.width as u32,
                    m.height as u32,
                    b.len(),
                    "raster",
                );
                if m.width > 0 && m.height > 0 {
                    glyph_bitmaps.insert(key, (m, b));
                }
                m
            };
            if metrics.width == 0 || metrics.height == 0 {
                pen += glyph.x_advance;
                continue;
            }
            // 物理 metrics → 逻辑坐标（÷ scale）。ymin 为字形底相对基线偏移（Y+ 向上）。
            let inv = 1.0 / scale;
            let x0 = pen + glyph.x_offset + metrics.xmin as f32 * inv;
            let y0 =
                baseline - glyph.y_offset - metrics.ymin as f32 * inv - metrics.height as f32 * inv;
            out.push(PlacedGlyph {
                key,
                x: x0,
                y: y0,
                w: metrics.width as f32 * inv,
                h: metrics.height as f32 * inv,
            });
            pen += glyph.x_advance;
        }
        line_y += line_advance;
    }
    out
}

/// 对单个字形位图施加浓度旋钮的加粗变换；默认旋钮或空位图时原样返回。
///
/// 先在四周补 `pad = ceil(amount)` 像素零边，再做膨胀 —— 否则膨胀会在字形
/// bbox 边缘被削掉。补偿后的 metrics 同步平移 / 放大，放置坐标因此仍正确。
pub(crate) fn tune_glyph_bitmap(
    mut m: crate::text::GlyphMetrics,
    b: Vec<u8>,
    size_px: f32,
    tuning: TextRenderTuning,
) -> (crate::text::GlyphMetrics, Vec<u8>) {
    let amount = tuning.stem_darken_for_size(size_px);
    if amount <= 0.0 || m.width == 0 || m.height == 0 || b.len() < m.width * m.height {
        return (m, b);
    }
    let pad = amount.ceil() as usize;
    let (nw, nh) = (m.width + 2 * pad, m.height + 2 * pad);
    let mut padded = vec![0u8; nw * nh];
    for y in 0..m.height {
        let src = y * m.width;
        let dst = (y + pad) * nw + pad;
        padded[dst..dst + m.width].copy_from_slice(&b[src..src + m.width]);
    }
    let dilated = dilate_coverage(&padded, nw, nh, amount);
    m.xmin -= pad as i32;
    m.ymin -= pad as i32;
    m.width = nw;
    m.height = nh;
    (m, dilated)
}

/// 覆盖率掩码的亚像素膨胀：横 / 纵最大值滤波取逐像素最大（十字结构元），
/// 半径 `r = floor(amount)` 与 `r+1` 的结果按小数部分线性混合。
fn dilate_coverage(src: &[u8], w: usize, h: usize, amount: f32) -> Vec<u8> {
    if amount <= 0.0 || w == 0 || h == 0 {
        return src.to_vec();
    }
    let r = amount.floor() as usize;
    let frac = (amount - r as f32).clamp(0.0, 1.0);
    let full = cross_max(src, w, h, r);
    if frac <= 0.0 {
        return full;
    }
    let next = cross_max(src, w, h, r + 1);
    full.iter()
        .zip(next.iter())
        .map(|(&a, &b)| {
            (a as f32 + (b as f32 - a as f32) * frac)
                .round()
                .clamp(0.0, 255.0) as u8
        })
        .collect()
}

/// 十字（横 ∪ 纵）最大值滤波，半径 `r`。`r == 0` 时为原样。
fn cross_max(src: &[u8], w: usize, h: usize, r: usize) -> Vec<u8> {
    let mut out = src.to_vec();
    if r == 0 || w == 0 || h == 0 {
        return out;
    }
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let mut m = src[row + x];
            let lo = x.saturating_sub(r);
            let hi = (x + r).min(w - 1);
            for xx in lo..=hi {
                m = m.max(src[row + xx]);
            }
            out[row + x] = m;
        }
    }
    for y in 0..h {
        for x in 0..w {
            let mut m = out[y * w + x];
            let lo = y.saturating_sub(r);
            let hi = (y + r).min(h - 1);
            for yy in lo..=hi {
                m = m.max(src[yy * w + x]);
            }
            out[y * w + x] = m;
        }
    }
    out
}

// ── 形状三角化（逻辑坐标 → 已转 NDC 的顶点）────────────────────────────
// 三角化本身驻 kanesumi-canvas::geometry（GPU / CPU 两后端同源，参 TOPBAR_RENDER_REFACTOR §4.3）。

#[cfg(test)]
mod tests {
    use super::*;
    use kanesumi_core::FontWeight;

    fn metrics(w: usize, h: usize) -> crate::text::GlyphMetrics {
        crate::text::GlyphMetrics {
            xmin: 0,
            ymin: 0,
            width: w,
            height: h,
            advance_width: w as f32,
        }
    }

    /// 恒等档：覆盖率查表为 None；加粗量为 0；位图原样返回。
    /// 这是「显式关闭 = 改动前行为」的守卫（默认档已改为 G-67 生产补偿）。
    #[test]
    fn identity_tuning_is_noop() {
        let t = TextRenderTuning::identity();
        assert!(t.is_identity());
        assert!(!t.needs_glyph_tuning());
        assert!(t.coverage_lut([1.0, 1.0, 1.0, 1.0], 12.0).is_none());
        assert_eq!(t.stem_darken_for_size(30.0), 0.0);
        let src = vec![0u8, 255, 128, 0];
        let (_, out) = tune_glyph_bitmap(metrics(2, 2), src.clone(), 30.0, t);
        assert_eq!(out, src);
    }

    /// 生产默认（§112 + tp-c4b）= contrast 0.2 / gamma 1.0 / 覆盖率补偿满量。
    #[test]
    fn default_is_s112_production_tuning() {
        let t = TextRenderTuning::default();
        assert_eq!(t.contrast, 0.2);
        assert_eq!(t.gamma, 1.0);
        assert_eq!(t.gamma_large, 1.37, "大字号区对拍 DirectWrite（DECISIONS_2026-12-04 §1）");
        assert_eq!(t.luma_slope_large, LUMA_SLOPE_LARGE);
        assert_eq!(t.srgb_compensation, 1.0);
        assert!(!t.is_identity());
        assert!(!t.needs_glyph_tuning(), "§112 默认不加粗字形几何");
        assert!(t.coverage_lut([1.0, 1.0, 1.0, 1.0], 12.0).is_some());
    }

    /// 补偿强度按物理 em 收敛：≤16 px 满量、≥24 px 归零、中间单调递减。
    /// 24 px = 2× 下 12 pt，是 §112 六行表最小行，必须不受补偿影响。
    #[test]
    fn srgb_compensation_converges_with_physical_em() {
        let t = TextRenderTuning::default();
        assert_eq!(t.srgb_compensation_for_size(12.0), 1.0);
        assert_eq!(t.srgb_compensation_for_size(16.0), 1.0);
        assert_eq!(t.srgb_compensation_for_size(24.0), 0.0);
        assert_eq!(t.srgb_compensation_for_size(48.0), 0.0);
        let mid = t.srgb_compensation_for_size(20.0);
        assert!(mid > 0.0 && mid < 1.0, "过渡段应有中间值，实际 {mid}");
        let mut prev = 1.0;
        for px in [16.0, 17.0, 18.0, 20.0, 22.0, 24.0] {
            let k = t.srgb_compensation_for_size(px);
            assert!(k <= prev + 1e-6, "补偿量必须随字号不增：{px} px");
            prev = k;
        }
    }

    /// 补偿方向随前景亮度翻转：暗字（浅底）覆盖率抬高，亮字（深底）覆盖率压低，
    /// 两者都不改变 0 / 1 端点。浅字深底不得被补粗。
    #[test]
    fn srgb_compensation_direction_follows_luma() {
        let t = TextRenderTuning {
            srgb_compensation: 1.0,
            contrast: 0.0,
            gamma: 1.0,
            ..TextRenderTuning::identity()
        };
        let mid_cov = 0.5;
        let dark = t.tune_coverage(mid_cov, [0.0, 0.0, 0.0, 1.0], 12.0);
        let light = t.tune_coverage(mid_cov, [1.0, 1.0, 1.0, 1.0], 12.0);
        assert!(dark > mid_cov, "暗字应加浓：{dark}");
        assert!(light < mid_cov, "亮字应减薄：{light}");
        for color in [
            [0.0, 0.0, 0.0, 1.0],
            [1.0, 1.0, 1.0, 1.0],
            [0.0, 0.47, 0.84, 1.0],
        ] {
            assert_eq!(t.tune_coverage(0.0, color, 12.0), 0.0, "0 端点固定");
            assert_eq!(t.tune_coverage(1.0, color, 12.0), 1.0, "1 端点固定");
        }
        // 大字号归零后与恒等档逐值相同。
        let id = TextRenderTuning::identity();
        for i in 0..=255 {
            let c = i as f32 / 255.0;
            assert_eq!(
                t.tune_coverage(c, [0.0, 0.0, 0.0, 1.0], 24.0),
                id.tune_coverage(c, [0.0, 0.0, 0.0, 1.0], 24.0)
            );
        }
    }

    /// 加粗量随字号递减，基准 30 px 处等于旋钮值。
    #[test]
    fn stem_darken_decreases_with_size() {
        let t = TextRenderTuning {
            stem_darken_px: 0.5,
            ..TextRenderTuning::identity()
        };
        assert!((t.stem_darken_for_size(30.0) - 0.5).abs() < 1e-6, "基准");
        assert!(
            t.stem_darken_for_size(26.0) > t.stem_darken_for_size(56.0),
            "小字号加得多"
        );
        // 夹取上界：极小字号不超过 2× 基准。
        assert!(t.stem_darken_for_size(1.0) <= 1.0 + 1e-6);
    }

    /// 对比度 / gamma 查表：端点固定（0→0、255→255）、单调不减、中间调被抬高。
    #[test]
    fn coverage_lut_endpoints_monotonic_and_denser() {
        let t = TextRenderTuning {
            contrast: 1.0,
            gamma: 1.4,
            ..TextRenderTuning::identity()
        };
        let lut = t.coverage_lut([1.0, 1.0, 1.0, 1.0], 12.0).expect("非默认应有表");
        assert_eq!(lut[0], 0);
        assert_eq!(lut[255], 255);
        assert!(
            lut.windows(2).all(|w| w[0] <= w[1]),
            "覆盖率映射必须单调不减"
        );
        assert!(lut[128] > 128, "gamma>1 / contrast>0 应抬高中间调");
    }

    /// 深底亮字与浅底暗字走不同 gamma 档（暗字档更弱）。
    #[test]
    fn coverage_lut_selects_gamma_by_foreground_luminance() {
        let t = TextRenderTuning {
            contrast: 0.0,
            gamma: 1.4,
            ..TextRenderTuning::identity()
        };
        let dark_fg = t.coverage_lut([0.0, 0.0, 0.0, 1.0], 12.0).unwrap();
        let light_fg = t.coverage_lut([1.0, 1.0, 1.0, 1.0], 12.0).unwrap();
        assert!(light_fg[128] > dark_fg[128], "亮字档更浓");
    }

    /// 单像素经 1 px 膨胀后覆盖到十字邻域；默认旋钮不改变。
    #[test]
    fn dilation_grows_single_pixel() {
        // 3×3 中心 1 像素。
        let src = vec![0u8, 0, 0, 0, 255, 0, 0, 0, 0];
        let grown = dilate_coverage(&src, 3, 3, 1.0);
        assert_eq!(grown[0], 0, "对角不扩张（十字结构元）");
        assert!(grown[1] > 0 && grown[3] > 0 && grown[5] > 0 && grown[7] > 0);
        assert_eq!(grown[4], 255);
        let same = dilate_coverage(&src, 3, 3, 0.0);
        assert_eq!(same, src);
    }

    /// 亚像素量在整数膨胀之间线性过渡（半径 0 → 半径 1 的中点）。
    #[test]
    fn dilation_subpixel_blends_between_radii() {
        let mut src = vec![0u8; 25];
        src[12] = 255; // 5×5 中心。
        let half = dilate_coverage(&src, 5, 5, 0.5);
        let full = dilate_coverage(&src, 5, 5, 1.0);
        let near = 3 + 2 * 5; // 距中心 1 的右邻。
        assert_eq!(half[near], 128, "0.5 px = 半径 0 与半径 1 各半");
        assert_eq!(full[near], 255, "1.0 px = 半径 1 全量");
        let far = 4 + 2 * 5; // 距中心 2：半径 1 够不到。
        assert_eq!(half[far], 0);
        assert_eq!(full[far], 0);
    }

    /// `render.rs` `TEXT_SHADER` / `canvas_v2` `CANVAS2_SHADER` 片元公式的逐行转写。
    /// 与 `TextRenderTuning::tune_coverage` 必须逐值一致；WGSL 侧改动此处同步。
    /// `comp` 是已按物理 em 收敛过的有效强度，`gamma_eff` 是 `gamma_for` 的结果（GPU 都由顶点 / 实例携带）。
    fn wgsl_formula(cov: f32, color: [f32; 4], contrast: f32, gamma_eff: f32, comp: f32) -> f32 {
        let decode = |c: f32| {
            if c <= 0.040_45 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        let luma = (0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2]).clamp(0.0, 1.0);
        let mut cov = cov;
        if comp > 0.0 {
            let bg = 1.0 - luma;
            let target = bg * (1.0 - cov) + luma * cov;
            let den = decode(luma) - decode(bg);
            let eq = if den.abs() < 1e-4 {
                cov
            } else {
                ((decode(target) - decode(bg)) / den).clamp(0.0, 1.0)
            };
            let d = eq - cov;
            cov = cov + comp * if d < 0.0 { d * COMP_THINNING_SCALE } else { d };
        }
        if contrast == 0.0 && gamma_eff == 1.0 {
            return cov;
        }
        let g = cov.powf(1.0 / gamma_eff);
        (0.5 + (g - 0.5) * (1.0 + contrast)).clamp(0.0, 1.0)
    }

    /// CPU 查表与 GPU 片元公式对同输入覆盖率 / 前景色 / 物理字号逐值相等（G-67 + tp-c4b）。
    // 覆盖生产默认档与实验档，深浅底的亮 / 暗前景，以及补偿满量 / 过渡 / 归零三段字号。
    #[test]
    fn gpu_formula_matches_cpu_lut() {
        let colors = [
            [1.0, 1.0, 1.0, 1.0], // 深底纯白字
            [0.0, 0.0, 0.0, 1.0], // 浅底纯黑字
            [0.90, 0.90, 0.90, 1.0],
            [0.10, 0.10, 0.10, 1.0],
            [0.40, 0.45, 0.50, 1.0], // 中性主题色
            [0.0, 0.47, 0.84, 1.0], // 强调色字
        ];
        let tunings = [
            TextRenderTuning::default(),
            TextRenderTuning {
                srgb_compensation: 1.0,
                contrast: 1.0,
                gamma: 1.8,
                ..TextRenderTuning::identity()
            },
            TextRenderTuning {
                srgb_compensation: 1.0,
                contrast: 0.0,
                gamma: 1.4,
                ..TextRenderTuning::identity()
            },
            TextRenderTuning {
                srgb_compensation: 1.0,
                contrast: 0.3,
                gamma: 1.2,
                gamma_large: 1.8,
                ..TextRenderTuning::identity()
            },
        ];
        for t in tunings {
            for color in colors {
                for size in [9.0f32, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0, 24.0, 32.0] {
                    let Some(lut) = t.coverage_lut(color, size) else {
                        continue;
                    };
                    let comp = t.srgb_compensation_for_size(size);
                    for (i, &entry) in lut.iter().enumerate() {
                        let gpu = wgsl_formula(
                            i as f32 / 255.0,
                            color,
                            t.contrast,
                            t.gamma_for(color, size),
                            comp,
                        );
                        assert_eq!(
                            entry,
                            (gpu * 255.0).round() as u8,
                            "覆盖率 {i} 前景 {color:?} 字号 {size} 两路公式输出不一致"
                        );
                    }
                }
            }
        }
    }

    /// §112 守卫：fw1 六行（2×，物理 24–68 px）补偿强度为 0，查表与「大字号公式」
    /// （`gamma_large` + `LUMA_SLOPE_LARGE`，对拍 DirectWrite，DECISIONS_2026-12-04 §1）逐值相同。
    /// 2026-12-04 前本测试钉的是 Chrome 标定的 `gamma` + 0.30 公式；基准改了，被钉的公式随之换。
    #[test]
    fn fw1_2x_rows_are_byte_equivalent_to_legacy_lut() {
        let t = TextRenderTuning::default();
        let legacy = |cov: f32, color: [f32; 4]| {
            let luma = (0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2])
                .clamp(0.0, 1.0);
            let gamma_eff = (t.gamma_large * (1.0 + LUMA_SLOPE_LARGE * (luma - 0.5))).max(0.05);
            let g = cov.powf(1.0 / gamma_eff);
            (0.5 + (g - 0.5) * (1.0 + t.contrast)).clamp(0.0, 1.0)
        };
        // ROWS 的逻辑字号 12 / 14 / 15 / 20 / 28 / 34 @ 2×，正文色 #1A1A1A。
        for size in [24.0f32, 28.0, 30.0, 40.0, 56.0, 68.0] {
            assert_eq!(t.srgb_compensation_for_size(size), 0.0, "{size} px 不得补");
            for color in [
                [26.0 / 255.0, 26.0 / 255.0, 26.0 / 255.0, 1.0],
                [1.0, 1.0, 1.0, 1.0],
            ] {
                let lut = t.coverage_lut(color, size).expect("contrast 非零应有表");
                for (i, &entry) in lut.iter().enumerate() {
                    let cov = i as f32 / 255.0;
                    assert_eq!(
                        entry,
                        (legacy(cov, color) * 255.0).round() as u8,
                        "字号 {size} 覆盖率 {i} 与旧公式不一致"
                    );
                }
            }
        }
    }

    /// `with_gamma` 复现分档前的单一 gamma 公式：任何字号下与旧「gamma + 0.30 亮度项」逐值相同。
    #[test]
    fn with_gamma_reproduces_single_gamma_formula() {
        let t = TextRenderTuning::identity().with_contrast(0.5).with_gamma(1.4);
        for size in [12.0f32, 20.0, 30.0, 68.0] {
            for color in [[0.1f32, 0.1, 0.1, 1.0], [1.0, 1.0, 1.0, 1.0]] {
                let luma = (0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2]).clamp(0.0, 1.0);
                let old = (1.4 * (1.0 + 0.30 * (luma - 0.5))).max(0.05);
                assert!((t.gamma_for(color, size) - old).abs() < 1e-6, "{size} px {color:?}");
            }
        }
    }

    /// 1× 小字守卫：物理 em ≤ 16 px 的查表与改动前「`gamma` + 0.30 亮度项 + 满量补偿」公式比较 ——
    /// 深字浅底（补偿往加重方向）逐值相同（§1 只换 2× 基准）；浅字深底的减薄量按
    /// [`COMP_THINNING_SCALE`] 缩小（§2 方案 B）。参照公式在本测试内独立写出，不经 `wgsl_formula`。
    #[test]
    fn small_sizes_keep_pre_dwrite_formula() {
        let t = TextRenderTuning::default();
        for size in [9.0f32, 12.0, 14.0, 16.0] {
            for color in [
                [26.0 / 255.0, 26.0 / 255.0, 26.0 / 255.0, 1.0],
                [1.0, 1.0, 1.0, 1.0],
                [0.0, 0.47, 0.84, 1.0],
            ] as [[f32; 4]; 3] {
                let luma = (0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2]).clamp(0.0, 1.0);
                let old_gamma = (t.gamma * (1.0 + 0.30 * (luma - 0.5))).max(0.05);
                let comp = t.srgb_compensation_for_size(size);
                assert_eq!(comp, 1.0, "{size} px 应满量补偿");
                let reference = |cov: f32| {
                    let d = srgb_equivalent_coverage(cov, luma) - cov;
                    let d = if d < 0.0 { d * 0.4 } else { d };
                    let c = cov + d;
                    let g = c.powf(1.0 / old_gamma);
                    (0.5 + (g - 0.5) * (1.0 + t.contrast)).clamp(0.0, 1.0)
                };
                let lut = t.coverage_lut(color, size).expect("默认档应有表");
                for (i, &entry) in lut.iter().enumerate() {
                    let cov = i as f32 / 255.0;
                    assert_eq!(entry, (reference(cov) * 255.0).round() as u8, "字号 {size} 覆盖率 {i}");
                    if luma < 0.5 {
                        // 深字：补偿只往加重方向，0.4 倍分支不触发，即与改动前逐值相同。
                        assert!(srgb_equivalent_coverage(cov, luma) >= cov - 1e-6, "深字补偿不得减薄");
                    }
                }
            }
        }
    }

    // ── 单行纵向对齐（o4：TextVAlign，消除调用方手算「一行高 + 纵向居中」）─────────

    fn test_font_path() -> Option<std::path::PathBuf> {
        if let Ok(p) = std::env::var("KANESUMI_TEST_FONT") {
            let p = std::path::PathBuf::from(p);
            if p.exists() {
                return Some(p);
            }
        }
        [
            "C:/Windows/Fonts/segoeui.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ]
        .into_iter()
        .map(std::path::PathBuf::from)
        .find(|p| p.exists())
    }

    /// Top 与多行路径恒等：改前行为逐像素不变（裁剪范围也不变）。
    #[test]
    fn valign_rect_identity_for_top_and_multiline() {
        let Some(path) = test_font_path() else { return };
        let engine = TextEngine::load(path).unwrap();
        let s = TextStyle::new(20.0, 24.0, FontWeight::Normal);
        let r = Rect::new(10.0, 20.0, 200.0, 60.0);
        assert_eq!(text_rect_with_valign(&engine, r, s, false, Some(1)), r, "Top 恒等");
        assert_eq!(text_rect_with_valign(&engine, r, s, true, None), r, "多行段落不受影响");
        assert_eq!(text_rect_with_valign(&engine, r, s, false, None), r);
        let c = s.with_v_align(TextVAlign::Center);
        assert_eq!(text_rect_with_valign(&engine, r, c, true, Some(1)), r, "换行路径不适用");
        assert_eq!(text_rect_with_valign(&engine, r, c, false, None), r, "无行数上限不适用");
    }

    /// Center / Bottom：Center 把参照墨迹中线放到矩形中线（光学居中，de-a2）；
    /// Bottom 仍贴下沿；矩形矮于一行时 Center 上下溢出。
    #[test]
    fn valign_center_and_bottom_place_line_box() {
        let Some(path) = test_font_path() else { return };
        let engine = TextEngine::load(path).unwrap();
        let base = TextStyle::new(20.0, 24.0, FontWeight::Normal);
        let r = Rect::new(0.0, 0.0, 200.0, 60.0);
        let center_style = base.with_v_align(TextVAlign::Center);
        let c = text_rect_with_valign(&engine, r, center_style, false, Some(1));
        let expect = 30.0 - engine.optical_center(center_style);
        assert!(
            (c.origin.y - expect).abs() < 0.001,
            "Center 行盒顶 = 矩形中线 − 墨迹中线：{expect}，实际 {}",
            c.origin.y
        );
        assert_eq!(c.size.height, 24.0);
        // 墨迹中线落在矩形中线上（±0.5）。
        let lb = engine.line_box("中H", center_style);
        let ink_mid = c.origin.y + lb.ink_center_y();
        assert!((ink_mid - 30.0).abs() <= 0.5, "墨迹中线 {ink_mid} 应贴 30");
        let b = text_rect_with_valign(&engine, r, base.with_v_align(TextVAlign::Bottom), false, Some(1));
        assert_eq!(b.origin.y, 36.0, "60 − 24 = 36，行盒下沿贴矩形下沿");
        assert_eq!(b.size.height, 24.0);
        let short = Rect::new(0.0, 0.0, 200.0, 12.0);
        let o = text_rect_with_valign(&engine, short, center_style, false, Some(1));
        assert!(o.origin.y < short.origin.y && o.bottom() > short.bottom(), "上下都溢出");
    }

    /// de-a2：光学中线与字符串无关 —— "Ag" / "AB" / "中文" / "123" 共用同一基线。
    #[test]
    fn optical_center_is_string_independent() {
        let Some(path) = test_font_path() else { return };
        let engine = TextEngine::load(path).unwrap();
        let style = TextStyle::new(15.0, 22.0, FontWeight::Normal)
            .with_v_align(TextVAlign::Center);
        let rect = Rect::new(0.0, 0.0, 200.0, 40.0);
        let r = text_rect_with_valign(&engine, rect, style, false, Some(1));
        let baselines: Vec<f32> = ["Ag", "AB", "中文", "123"]
            .iter()
            .map(|text| r.origin.y + engine.line_box(text, style).baseline)
            .collect();
        for w in baselines.windows(2) {
            assert!(
                (w[0] - w[1]).abs() <= 0.01,
                "基线必须同高，实际 {baselines:?}"
            );
        }
    }

    /// de-a2：参照串 "中H" 放进 40 高矩形，墨迹中线贴矩形中线（±0.5）。
    #[test]
    fn optical_center_puts_reference_ink_mid() {
        let Some(path) = test_font_path() else { return };
        let engine = TextEngine::load(path).unwrap();
        let style = TextStyle::new(15.0, 22.0, FontWeight::Normal)
            .with_v_align(TextVAlign::Center);
        let rect = Rect::new(0.0, 0.0, 200.0, 40.0);
        let r = text_rect_with_valign(&engine, rect, style, false, Some(1));
        let ink_mid = r.origin.y + engine.line_box("中H", style).ink_center_y();
        assert!(
            (ink_mid - rect.size.height / 2.0).abs() <= 0.5,
            "墨迹中线 {ink_mid} 应贴 20"
        );
    }

    /// 几何断言：同一文本 Top vs Center / Bottom，字形整体位移 = 行盒位移
    /// （首行基线 y 的期望值由 line_height 与矩形高算出）。
    #[test]
    fn valign_glyphs_shift_by_line_box_offset() {
        let Some(path) = test_font_path() else {
            return;
        };
        let engine = TextEngine::load(path).unwrap();
        let mut bitmaps = HashMap::new();
        let style = TextStyle::new(20.0, 24.0, FontWeight::Normal);
        let rect = Rect::new(0.0, 0.0, 200.0, 60.0);
        // 与光栅调用点同流程：先按 v_align 调整矩形，再把调整后矩形交给排版放置。
        let r_top = text_rect_with_valign(&engine, rect, style, false, Some(1));
        let r_center = text_rect_with_valign(
            &engine,
            rect,
            style.with_v_align(TextVAlign::Center),
            false,
            Some(1),
        );
        let r_bottom = text_rect_with_valign(
            &engine,
            rect,
            style.with_v_align(TextVAlign::Bottom),
            false,
            Some(1),
        );
        let top = layout_text_glyphs(
            &engine,
            &mut bitmaps,
            "Ay",
            r_top,
            style,
            TextAlign::Left,
            false,
            Some(1),
            crate::TextOverflow::Ellipsis,
            1.0,
        );
        assert!(!top.is_empty(), "应排出字形（需测试字体）");
        let center = layout_text_glyphs(
            &engine,
            &mut bitmaps,
            "Ay",
            r_center,
            style,
            TextAlign::Left,
            false,
            Some(1),
            crate::TextOverflow::Ellipsis,
            1.0,
        );
        let dy_c = r_center.origin.y - r_top.origin.y;
        assert_eq!(center.len(), top.len());
        for (t, c) in top.iter().zip(center.iter()) {
            assert_eq!(c.x, t.x, "纵向对齐不改横向");
            assert!((c.y - t.y - dy_c).abs() < 1e-4, "Center 位移应为 {dy_c}");
        }
        let bottom = layout_text_glyphs(
            &engine,
            &mut bitmaps,
            "Ay",
            r_bottom,
            style,
            TextAlign::Left,
            false,
            Some(1),
            crate::TextOverflow::Ellipsis,
            1.0,
        );
        let dy_b = r_bottom.origin.y - r_top.origin.y;
        for (t, b) in top.iter().zip(bottom.iter()) {
            assert!((b.y - t.y - dy_b).abs() < 1e-4, "Bottom 位移应为 {dy_b}");
        }
    }
}
