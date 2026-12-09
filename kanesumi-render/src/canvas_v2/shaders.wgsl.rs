// canvas_v2/shaders.wgsl.rs —— CanvasV2 单管线着色器（WGSL 源）。
//
// 参任务 c1-canvas-core 设计 1：一个实例流 + 一条管线，片元按 kind 求有符号距离
// d（像素），覆盖率 cov = clamp(0.5 − d, 0, 1)，去 MSAA。颜色语义与三套旧着色器
// 逐字一致：SOLID_SHADER 的 sRGB→线性 + 预乘输出、TEXT_SHADER 的浓度补偿
// （与 CPU `TextRenderTuning::tune_coverage` 同公式，测试 `gpu_formula_matches_cpu_lut`
// 守住）、IMAGE_SHADER 的 tint / opacity 规则。
// C1.5 增量重画新增 kind 6（清除实例，走无混合管线）与 blit_vs / blit_fs（target 上屏）。
// 描边语义核对（任务书要求）：`triangulate_stroke` 为**向内**描边（外沿 = 矩形边界，
// 内沿 = 内缩 thickness），故 sd_stroke 用 max(d, −(d+t)) 原样成立；圆弧
// `triangulate_arc` 的 radius 是**中心线**半径（内外各 t/2），故环带以 R 为中心线，
// 与任务书 sd_ring 草案（R − t/2 为中心）不同，以现有语义为准（报告已记）。
// 混合口径（用户 2026-12-08 裁定，对齐 Windows D2D / XAML）：目标是非 sRGB 格式，硬件混合落在
// sRGB 编码空间，颜色原样输出（`out_rgb`）。模块顶端的 `const ENC: bool` 由 CPU 侧按目标格式前置
// （`canvas_v2.rs` `shader_source`）；驱动不给非 sRGB 格式时 ENC=false，保持旧的线性光口径。
// 采样：字形 / 图片走 `textureSampleLevel(…, 0)` —— 图集无 mip，1:1 采样与
// `textureSample` 逐 texel 一致，且避免 instance 输入上的非 uniform 控制流校验错误。

pub const CANVAS2_SHADER: &str = r#"
fn linear_to_srgb(c: vec3<f32>) -> vec3<f32> {
    let low = c * vec3<f32>(12.92);
    let high = vec3<f32>(1.055) * pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.4)) - vec3<f32>(0.055);
    return select(high, low, c <= vec3<f32>(0.0031308));
}
fn srgb_encode(c: f32) -> f32 {
    let low = c * 12.92;
    let high = 1.055 * pow(max(c, 0.0), 1.0 / 2.4) - 0.055;
    return select(high, low, c <= 0.0031308);
}
fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    let low = c / vec3<f32>(12.92);
    let high = pow((c + vec3<f32>(0.055)) / vec3<f32>(1.055), vec3<f32>(2.4));
    return select(high, low, c <= vec3<f32>(0.04045));
}
// 标量 sRGB 解码（tp-c4b 覆盖率补偿用，与 CPU `srgb_decode` 同曲线）。
fn srgb_decode(c: f32) -> f32 {
    let low = c / 12.92;
    let high = pow((c + 0.055) / 1.055, 2.4);
    return select(high, low, c <= 0.04045);
}
// Scene 颜色（sRGB）→ 着色器输出颜色：编码空间目标原样，sRGB 目标解码成线性。
fn out_rgb(c: vec3<f32>) -> vec3<f32> {
    if (ENC) {
        return c;
    }
    return srgb_to_linear(c);
}
// 字形：线性口径覆盖率 → 编码空间等效覆盖率（与 CPU `text_encoded_alpha` 同式）。
// 浓度补偿是在线性口径下调定的（DECISIONS_2026-12-04），这样字形像素基本不变。
fn text_enc_alpha(alpha: f32, luma: f32) -> f32 {
    // 背景估成与字色相反的端点（亮字 → 黑底、暗字 → 白底），|den| ≥ 0.5。
    let bg = select(1.0, 0.0, luma >= 0.5);
    let den = luma - bg;
    let t = srgb_decode(luma) * alpha + srgb_decode(bg) * (1.0 - alpha);
    return clamp((srgb_encode(t) - bg) / den, 0.0, 1.0);
}
// 圆角矩形 SDF：p 相对矩形中心（物理像素），half = 半宽高，r = 圆角半径。
fn sd_rrect(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - (half - vec2<f32>(r));
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}
// 向内描边：带内 [-t, 0]（外沿 = 矩形边界，与 triangulate_stroke 一致）。
fn sd_stroke(p: vec2<f32>, half: vec2<f32>, r: f32, t: f32) -> f32 {
    let d = sd_rrect(p, half, r);
    return max(d, -(d + t));
}
// 圆弧环（中心线半径 R、厚 t、张角 a0→a1 弧度）。角度系：0 = 正上、顺时针，
// 点角度 phi = atan2(p.x, -p.y)（与 triangulate_arc 的 (sin, -cos) 映射一致）。
// 张角 >= 2π 退化为纯环；否则环带与「两条半径射线夹的楔形」相交。
fn sd_arc(p: vec2<f32>, a0: f32, a1: f32, big_r: f32, t: f32) -> f32 {
    let two_pi = 6.283185307179586;
    let sw = abs(a1 - a0);
    let ring = abs(length(p) - big_r) - 0.5 * t;
    if (sw >= two_pi - 1e-3) {
        return ring;
    }
    let m = 0.5 * (a0 + a1);
    let h = 0.5 * sw;
    let phi = atan2(p.x, -p.y);
    // 归一化角差到 [-π, π)。
    var dphi = phi - m;
    dphi = dphi - two_pi * round(dphi / two_pi);
    if (abs(dphi) <= h) {
        return ring;
    }
    // 楔形外：到弧两端点（圆盘）的距离。
    let e0 = big_r * vec2<f32>(sin(a0), -cos(a0));
    let e1 = big_r * vec2<f32>(sin(a1), -cos(a1));
    return min(length(p - e0), length(p - e1)) - 0.5 * t;
}
// 三角形 SDF（Inigo Quilez sdTriangle，外正内负）。
fn sd_triangle(p: vec2<f32>, p0: vec2<f32>, p1: vec2<f32>, p2: vec2<f32>) -> f32 {
    let e0 = p1 - p0;
    let e1 = p2 - p1;
    let e2 = p0 - p2;
    let v0 = p - p0;
    let v1 = p - p1;
    let v2 = p - p2;
    let pq0 = v0 - e0 * clamp(dot(v0, e0) / dot(e0, e0), 0.0, 1.0);
    let pq1 = v1 - e1 * clamp(dot(v1, e1) / dot(e1, e1), 0.0, 1.0);
    let pq2 = v2 - e2 * clamp(dot(v2, e2) / dot(e2, e2), 0.0, 1.0);
    let s = sign(e0.x * e2.y - e0.y * e2.x);
    let d0 = vec2<f32>(dot(pq0, pq0), s * (pq0.x * e0.y - pq0.y * e0.x));
    let d1 = vec2<f32>(dot(pq1, pq1), s * (pq1.x * e1.y - pq1.y * e1.x));
    let d2 = vec2<f32>(dot(pq2, pq2), s * (pq2.x * e2.y - pq2.y * e2.x));
    let d = min(min(d0, d1), d2);
    return -sqrt(d.x) * sign(d.y);
}

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) kf: vec2<u32>,
    @location(1) rect: vec4<f32>,
    @location(2) p: vec4<f32>,
    @location(3) q: vec4<f32>,
    @location(4) color: vec4<f32>,
    @location(5) clip: vec4<f32>,
    @location(6) light: vec4<f32>,
    @location(7) lp: vec4<f32>,
    @location(8) lq: vec2<f32>,
    @location(9) zoom: vec4<f32>,
};
// 绑定组：整帧只绑一次。字形图集（R8）+ 图片图集（RGBA8 sRGB）+ 采样器 +
// uniform (W, H, contrast, gamma)。独立纹理图片复用同布局的另一个绑定组
// （binding 0/1 挂 1×1 空纹理、binding 1 挂独立纹理），shader 无感知。
@group(0) @binding(0) var glyph_tex: texture_2d<f32>;
@group(0) @binding(1) var img_tex: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;
@group(0) @binding(3) var<uniform> u: vec4<f32>;
// Reveal 每帧输入。指针 / 高度都是逻辑像素。
// a = (指针 x, 指针 y, 底光强度, OuterAngleScale)；b = (边框光强度, 表面缩放, 按下标志, 0)。
// 表面缩放必须单独传：曾把 a.w（OuterAngleScale）当缩放，1× 下两值同为 1 掩盖了
// 错误，2× 与释放动画（4.44）下光圈位置 / 大小都会错。
struct RevealU {
    a: vec4<f32>,
    b: vec4<f32>,
};
@group(0) @binding(4) var<uniform> reveal: RevealU;

@vertex
fn vs(
    @builtin(vertex_index) vi: u32,
    @location(0) kf: vec2<u32>,
    @location(1) rect: vec4<f32>,
    @location(2) p: vec4<f32>,
    @location(3) q: vec4<f32>,
    @location(4) color: vec4<f32>,
    @location(5) clip: vec4<f32>,
    @location(6) light: vec4<f32>,
    @location(7) lp: vec4<f32>,
    @location(8) lq: vec2<f32>,
    @location(9) zoom: vec4<f32>,
) -> VsOut {
    // 六顶点展开（与旧 push_quad 同序：00,10,11 / 00,11,01）。naga 不允许
    // 局部数组运行时索引，用算术展开：t = 三角形序，i = 三角形内顶点序。
    let t = vi / 3u;
    let i = vi % 3u;
    // 顶点表：t=0 三角形 x=(0,1,1) y=(0,0,1)；t=1 三角形 x=(0,1,0) y=(0,1,1)。
    let c = vec2<f32>(
        select(f32(min(i, 1u)), f32(select(0u, 1u, i == 1u)), t == 1u),
        select(f32(i / 2u), f32(min(i, 1u)), t == 1u),
    );
    let x0 = rect.x - 1.0;
    let y0 = rect.y - 1.0;
    let x1 = rect.x + rect.z + 1.0;
    let y1 = rect.y + rect.w + 1.0;
    var px = mix(x0, x1, c.x);
    var py = mix(y0, y1, c.y);
    // 转场缩放：屏幕坐标 = K × 场景坐标 + T（`zoom.x == 0` = 恒等）。
    if (zoom.x > 0.0) {
        px = zoom.x * px + zoom.y;
        py = zoom.x * py + zoom.z;
    }
    var out: VsOut;
    out.pos = vec4<f32>((px / u.x) * 2.0 - 1.0, 1.0 - (py / u.y) * 2.0, 0.0, 1.0);
    out.kf = kf;
    out.rect = rect;
    out.p = p;
    out.q = q;
    out.color = color;
    out.clip = clip;
    out.light = light;
    out.lp = lp;
    out.lq = lq;
    out.zoom = zoom;
    return out;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4<f32> {
    // 硬裁剪：像素中心在裁剪矩形外 → discard（等价旧 scissor 语义；clip 已在 CPU 侧
    // 按 scissor_rect 同一 floor/ceil 量化成整数物理像素边界）。
    if (
        in.pos.x < in.clip.x || in.pos.y < in.clip.y
            || in.pos.x >= in.clip.z || in.pos.y >= in.clip.w
    ) {
        discard;
    }
    let kind = in.kf.x;
    // 未缩放坐标：SDF / 圆角 / 字形 UV 一律在场景坐标里算，缩放只改最终落点与尺寸。
    var up = in.pos.xy;
    if (in.zoom.x > 0.0) {
        up = (in.pos.xy - in.zoom.yz) / in.zoom.x;
    }
    var cov = 0.0;
    if (kind == 4u) {
        // 字形：图集 R8 覆盖率 + 浓度补偿（与 TEXT_SHADER 同公式，contrast / gamma 来自 u.zw）。
        // uv 按未外扩 rect 归一化：1:1 时像素中心精确落在 texel 中心；rect 外扩环带
        // 落在图集 1 px 空隙（覆盖率 0），正是字形位图外的自然过渡。
        var uv = in.q.xy + (in.q.zw - in.q.xy) * vec2<f32>(
            (up.x - in.rect.x) / in.rect.z,
            (up.y - in.rect.y) / in.rect.w,
        );
        cov = textureSampleLevel(glyph_tex, samp, uv, 0.0).r;
        let luma = clamp(
            0.2126 * in.color.r + 0.7152 * in.color.g + 0.0722 * in.color.b, 0.0, 1.0,
        );
        // tp-c4b：线性光混合抬亮 AA 边缘；反演到 sRGB 空间 lerp 的等效覆盖率。
        // p.x = 有效强度（已按物理 em 收敛，0 = 不补），背景按 1 − luma 估。
        if (in.p.x > 0.0) {
            let bg = 1.0 - luma;
            let lerped = bg * (1.0 - cov) + luma * cov;
            let den = srgb_decode(luma) - srgb_decode(bg);
            var eq = cov;
            if (abs(den) >= 1e-4) {
                eq = clamp((srgb_decode(lerped) - srgb_decode(bg)) / den, 0.0, 1.0);
            }
            // 方案 B：减薄方向只取 0.4 倍（COMP_THINNING_SCALE，DECISIONS_2026-12-04 §2）。
            var dd = eq - cov;
            if (dd < 0.0) {
                dd = dd * 0.4;
            }
            cov = cov + in.p.x * dd;
        }
        // p.y = 有效 gamma，由 CPU 按字号与亮度预算（DECISIONS_2026-12-04 §1）。
        if (u.z != 0.0 || in.p.y != 1.0) {
            let g = pow(cov, 1.0 / in.p.y);
            cov = clamp(0.5 + (g - 0.5) * (1.0 + u.z), 0.0, 1.0);
        }
        if (ENC) {
            let k = text_enc_alpha(in.color.a * cov, luma);
            return vec4<f32>(in.color.rgb * k, k);
        }
    } else if (kind == 5u) {
        // 图片：RGBA 图集 / 独立纹理，tint 与 opacity 规则与 IMAGE_SHADER 逐字一致。
        var uv = in.q.xy + (in.q.zw - in.q.xy) * vec2<f32>(
            (up.x - in.rect.x) / in.rect.z,
            (up.y - in.rect.y) / in.rect.w,
        );
        let src = textureSampleLevel(img_tex, samp, uv, 0.0);
        let is_tint = in.color.r >= 0.0;
        // 图集是 *UnormSrgb：采样得线性值，编码空间目标要再编码回去。
        var img = src.rgb;
        if (ENC) {
            img = linear_to_srgb(src.rgb);
        }
        let rgb = select(img * src.a, out_rgb(in.color.rgb) * src.a, is_tint);
        return vec4<f32>(rgb * in.color.a, src.a * in.color.a);
    } else if (kind == 0u) {
        // 填充圆角矩形。
        let half = vec2<f32>(in.rect.z, in.rect.w) * 0.5;
        let ctr = in.rect.xy + half;
        cov = clamp(0.5 - sd_rrect(up - ctr, half, in.p.x), 0.0, 1.0);
    } else if (kind == 1u) {
        // 向内描边圆角矩形。
        let half = vec2<f32>(in.rect.z, in.rect.w) * 0.5;
        let ctr = in.rect.xy + half;
        cov = clamp(0.5 - sd_stroke(up - ctr, half, in.p.x, in.p.y), 0.0, 1.0);
    } else if (kind == 2u) {
        // 圆弧环（中心在 p.xy、中心线半径 p.z、厚 p.w；起止角 q.xy 弧度）。
        cov = clamp(0.5 - sd_arc(up - in.p.xy, in.q.x, in.q.y, in.p.z, in.p.w), 0.0, 1.0);
    } else if (kind == 6u) {
        // C1.5 增量清除实例：覆盖损伤矩形 D，写入实例色（背景色；无背景时为透明）。
        // 该 kind 走 `pipeline_replace`（blend: None）——直接写入而不与旧值混合，
        // 等价于「只在 D 内做 LoadOp::Clear」；scissor 已限到 D，故只清 D。
        // pf-6：旧实现写死 vec4(0)，把「清成背景色」也清成透明黑 —— 整面背景改清屏色后
        // 增量帧的边距会变黑（隔离 sway 截图实测）。
        // 与普通填充同一条色彩路径（`out_rgb`）。
        return vec4<f32>(out_rgb(in.color.rgb) * in.color.a, in.color.a);
    } else if (kind == 7u) {
        // 软投影。rect = 形状 + 过渡半宽的外框（中心与形状同心），
        // p = (圆角半径, 过渡总宽, 形状宽, 形状高)，全部物理像素。
        // 边缘处 d=0 → cov=0.5，与真实高斯阴影一致；内外各 soft 内收敛到 0/1。
        let half = vec2<f32>(in.p.z, in.p.w) * 0.5;
        let ctr = in.rect.xy + in.rect.zw * 0.5;
        let soft = max(in.p.y * 0.5, 0.5);
        let d = sd_rrect(up - ctr, half, in.p.x);
        cov = 1.0 - smoothstep(-soft, soft, d);
    } else if (kind == 8u || kind == 9u) {
        // Reveal 光（与 CPU `fill_reveal` 同公式）：SDF 覆盖率 × 聚光强度，
        // 光 source-over 底色后按覆盖率混合。d / 覆盖率在**物理像素**里算（与 CPU 一致），
        // 光几何在**逻辑像素**里算（指针与高度都是逻辑单位）。
        let s = max(reveal.b.y, 0.0001);
        let half = vec2<f32>(in.rect.z, in.rect.w) * 0.5;
        let ctr = in.rect.xy + half;
        var d = sd_rrect(up - ctr, half, in.p.x);
        if (kind == 8u) {
            d = max(d, -(d + in.p.y));
        }
        let cov = clamp(0.5 - d, 0.0, 1.0);
        if (cov <= 0.0) {
            discard;
        }
        let logical = up / s;
        let h = max(in.lp.x, 1e-6);
        let inner = in.lp.y;
        // 悬停光的外锥随 OuterAngleScale 放大；边框光不吃缩放。
        let scale = select(1.0, max(reveal.a.w, 0.0), kind == 9u);
        // 按下 / 释放时底光切到固定 47.25 半径的锥（p.z），悬停时按元素尺寸（lp.z）。
        let base_outer = select(in.lp.z, in.p.z, kind == 9u && reveal.b.z > 0.5);
        let outer = atan(tan(radians(base_outer)) * scale);
        // ⚠ 单位坑（rl-1 实测）：`outer` 是弧度，而 `inner` 与 `ang` 是度。
        // 第一版直接 `ang < outer`，5.58° < 0.274 rad 为假 → 整盏光被丢弃（GPU 全黑、CPU 正常）。
        let outer_deg = degrees(outer);
        let radial = length(logical - reveal.a.xy);
        var cone = 0.0;
        if (outer_deg > inner) {
            let ang = degrees(atan2(radial, h));
            if (ang <= inner) {
                cone = 1.0;
            } else if (ang < outer_deg) {
                cone = (outer_deg - ang) / (outer_deg - inner);
            }
        } else if (radial <= 0.0) {
            cone = 1.0;
        }
        let radius = h * tan(outer);
        let t = clamp(radial / max(radius, 1e-6), 0.0, 1.0);
        let att = 1.0 / max(in.lp.w + in.lq.x * t + in.lq.y * t * t, 1e-6);
        // 边框与底的光强分开（R0：边框 250 ms 开关、悬停 166 ms）。
        var strength = select(reveal.b.x, reveal.a.z, kind == 9u);
        // 悬停 / 按下光只照指针所在的那个控件。R0 里每个 RevealBrush 自带一盏
        // RevealHoverLight（`RevealBrush.cpp` 的 internalHoverLight），只有被悬停的控件
        // 才亮；本仓没有逐控件光对象，用「指针在命令矩形内」近似，避免邻格一起发亮。
        // 边框光仍是整窗一盏（`RevealBorderLight.cpp`），不受此限。
        if (kind == 9u) {
            let lo = in.rect.xy / s;
            let hi = (in.rect.xy + in.rect.zw) / s;
            if (reveal.a.x < lo.x || reveal.a.x >= hi.x
                || reveal.a.y < lo.y || reveal.a.y >= hi.y) {
                strength = 0.0;
            }
        }
        let i = clamp(cone * att * strength, 0.0, 1.0);
        let a_l = in.light.a * i;
        let a_b = in.color.a;
        let a_out = a_l + a_b * (1.0 - a_l);
        if (a_out <= 0.0) {
            discard;
        }
        let rgb = (in.light.rgb * a_l + in.color.rgb * a_b * (1.0 - a_l)) / a_out;
        return vec4<f32>(out_rgb(rgb) * a_out * cov, a_out * cov);
    } else {
        // 三角形（p = p0.xy p1.xy，q.x/q.y = p2.xy；物理像素）。
        let p0 = vec2<f32>(in.p.x, in.p.y);
        let p1 = vec2<f32>(in.p.z, in.p.w);
        let p2 = vec2<f32>(in.q.x, in.q.y);
        cov = clamp(0.5 - sd_triangle(up, p0, p1, p2), 0.0, 1.0);
    }
    return vec4<f32>(out_rgb(in.color.rgb) * in.color.a * cov, in.color.a * cov);
}

// C1.5：blit 呈现路径 —— 交换链不支持 COPY_DST（无法 copy_texture_to_texture）时，
// 用全屏三角形采样常驻 target 上屏。复用 binding 0（此处语义为 target 纹理），
// 采样器仍是 binding 2；blit 绑定组由 CPU 侧构造（见 canvas_v2.rs `make_blit_bind_group`）。
struct BlitOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};
@vertex
fn blit_vs(@builtin(vertex_index) vi: u32) -> BlitOut {
    // 全屏三角形：vi=0 → (0,0) 左上，vi=1 → (2,0)，vi=2 → (0,2)。
    let x = f32((vi << 1u) & 2u);
    let y = f32(vi & 2u);
    var out: BlitOut;
    out.pos = vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
    out.uv = vec2<f32>(x, y);
    return out;
}
@fragment
fn blit_fs(in: BlitOut) -> @location(0) vec4<f32> {
    // target 与交换链同格式：sRGB 格式时采样解码 → 写入再编码；非 sRGB 格式时原样搬运。
    // A/B 两档走同一往返，可逐位比较。
    return textureSampleLevel(glyph_tex, samp, in.uv, 0.0);
}
"#;
