// perf.rs —— harness 帧耗时自记录（默认开启，零交互给 Debian 实装排查）。
//
// 每个表面累计「render_into / raster / commit」三段耗时与帧数；每 10 秒且有新帧时
// 追加一行到持久路径 `~/.local/state/ether/ether-harness-perf.log`（复用 platform
// `write_diag` 的目录约定，非 tmpfs）。固定大小环形缓冲，热路径零分配。
//
// 本模块跨平台，可在 Windows / CI 单测；platform.rs 仅在 Linux 侧喂数据。

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// 环形缓冲容量（每段固定样本数；p50/p95/max 由窗口内样本算）。
pub const RING: usize = 128;
/// 追加间隔。
pub const FLUSH_INTERVAL: Duration = Duration::from_secs(10);
/// 日志超过此大小则截断重写。
pub const MAX_LOG_BYTES: u64 = 1024 * 1024;

/// 固定大小环形样本缓冲（i.e. 不分配）。
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct Ring {
    samples: [f32; RING],
    len: usize,
    next: usize,
    total: u64,
}

impl Default for Ring {
    fn default() -> Self {
        Self::new()
    }
}

impl Ring {
    pub const fn new() -> Self {
        Self {
            samples: [0.0; RING],
            len: 0,
            next: 0,
            total: 0,
        }
    }

    /// 记录一个样本（毫秒）。
    pub fn record(&mut self, ms: f32) {
        self.samples[self.next] = ms;
        self.next = (self.next + 1) % RING;
        if self.len < RING {
            self.len += 1;
        }
        self.total += 1;
    }

    /// 累计记录过的样本数（含被环形覆盖的）。
    pub fn total(&self) -> u64 {
        self.total
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 最近一窗内第 `p` 分位（nearest-rank；`p ∈ [0,1]`）。空 → 0。
    pub fn percentile(&self, p: f32) -> f32 {
        if self.len == 0 {
            return 0.0;
        }
        let mut scratch = [0.0f32; RING];
        scratch[..self.len].copy_from_slice(&self.samples[..self.len]);
        let s = &mut scratch[..self.len];
        s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let idx = (((self.len as f32 - 1.0) * p.clamp(0.0, 1.0)).round() as usize).min(self.len - 1);
        s[idx]
    }

    pub fn max(&self) -> f32 {
        self.samples[..self.len].iter().copied().fold(0.0f32, f32::max)
    }
}

/// 单帧分段耗时（毫秒）与上传量。
///
/// 为什么要有它（dk3-perf）：真机 Dock 主表面 `raster` 单帧尖峰 130 ms，而 `raster` 只是
/// 一个总和，看不出是画得慢、等缓冲，还是别的表面的首帧把同一条 GPU 队列堵住。这里把一帧
/// 拆成场景 / 构造 / 提交 / 取缓冲 / 呈现，并单独记上传量，尖峰才能归到具体那一段。
///
/// `scene_ms` = 外壳 `App::render_into` 整段（`platform.rs` 的 `t_render`），不只是
/// 元素树 `frame()`。K1 把树内拆成量测 / 排布 / 绘制 / 拼接后发现四段只占 0.22 ms，
/// 68 ms 的差额既可能在树内未拆的尾段、也可能在树外 —— 故本表另有 `host_*` 七段
/// （`TreeHost::render_into` 的段边界），由外壳侧取时后并进同一张表。`scene_cmds`
/// 记本帧场景命令数，用来区分「场景很小但还是慢」与「场景巨大」。
///
/// 分段已补（`t-frame-phases`）：元素树按 `KANESUMI_FRAME_PHASES=1` 打开分段计时后，
/// `measure_ms` / `arrange_ms` / `paint_ms` / `compose_ms` 由外壳取回填在这四个字段里；
/// 开关关闭时四者恒 0（表示**没有量**），`scene_ms` 语义不变。四段之和必然 ≤
/// `host_frame_ms` ≤ `scene_ms`（`host_frame_ms` 还含 realize/animate 与 IME 上下文等
/// 树内未拆部分）。参 docs/ELEMENT_TREE.md §Ⅴ-bis。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[non_exhaustive]
pub struct FrameTiming {
    /// 本帧之前的 App update（定时器 + App::tick + 各浮层 tick），毫秒。
    pub tick_ms: f32,
    /// 场景录制（元素树 frame：量测 / 排布 / 绘制 / 拼接），毫秒。
    pub scene_ms: f32,
    /// 场景内的量测段（`scene_ms` 的一部分；未开 `KANESUMI_FRAME_PHASES=1` → 0）。
    pub measure_ms: f32,
    /// 场景内的排布段（含布局后的视觉同步；未开分段计时 → 0）。
    pub arrange_ms: f32,
    /// 场景内的绘制段（未开分段计时 → 0）。
    pub paint_ms: f32,
    /// 场景内的拼接段（含遮罩 / 图层内容 / 转场起播；未开分段计时 → 0）。
    pub compose_ms: f32,
    /// 外壳侧：出帧前准备（取走本帧 `dt`）；未开分段计时 → 0。
    pub host_prep_ms: f32,
    /// 外壳侧：弹层动画帧节拍记账；未开分段计时 → 0。
    pub host_popup_motion_ms: f32,
    /// 外壳侧：外层出帧调用全程（含树内六段）；未开分段计时 → 0。
    /// `scene_ms - host_frame_ms` = 外壳在 `render_into` 里树之外、本表未单独分段的零头。
    pub host_frame_ms: f32,
    /// 外壳侧：内容就绪汇报；未开分段计时 → 0。
    pub host_commit_ms: f32,
    /// 外壳侧：无障碍快照发布；未开分段计时或未编译 a11y → 0。
    pub host_a11y_ms: f32,
    /// 外壳侧：弹层分离记账；未开分段计时 → 0。
    pub host_popup_book_ms: f32,
    /// 外壳侧：损伤合并与 Scene 交付；未开分段计时 → 0。
    pub host_deliver_ms: f32,
    /// 本帧是否开着分段计时。`false` 时上面的 `scene_*` / `host_*` 全 0 表示**没有量**
    /// （不是耗时为零）；尖峰行据此写 `host_phases=off`。
    pub phases_on: bool,
    /// GPU：Scene → 顶点（build_frame）。CPU：CpuRenderer 光栅化。
    pub encode_ms: f32,
    /// GPU：字形 / 图像上传 + 命令编码 + queue.submit。CPU：写 SHM / dmabuf 缓冲。
    pub submit_ms: f32,
    /// GPU：swapchain `present()`（阻塞时计在这里）。CPU：0（提交即返回）。
    pub present_ms: f32,
    /// GPU：`get_current_texture` 等合成器放缓冲的墙钟。CPU：0。
    pub acquire_ms: f32,
    /// 本帧新上传的图像 + 字形纹理字节数。
    pub upload_bytes: u64,
    /// 本帧新上传的图标 / 图像张数。
    pub upload_images: u32,
    /// 本帧新上传的字形张数。
    pub upload_glyphs: u32,
    /// 本帧场景命令数。
    pub scene_cmds: u32,
    /// 本帧「内容入场行」重画的墙钟（毫秒；不含布局 / 光栅 / 表面提交）。
    /// 只在弹层内容入场时非 0（参 `kanesumi_element::ContentFrameStats`）。
    pub content_ms: f32,
    /// 本帧参与内容入场的行数（0 = 无内容入场）。
    pub content_rows: u32,
    /// 本帧是否新建了表面（弹层 / 浮层 / 渲染器）。
    pub new_surface: bool,
    /// 本帧是否走增量（C1.5 保留画布）：`Some(true)` 增量 / `Some(false)` 全幅；
    /// `None` = 该路径不统计（CanvasV1 / 无渲染器）。参 `CanvasV2::last_c15_stats`。
    pub inc: Option<bool>,
    /// 本帧物理损伤面积占表面比例（%）。`None` = 该路径不统计。
    /// GPU 取 CanvasV2 的实际剔除面积；CPU 取本帧 damage 矩形 ÷ 表面面积。
    pub dmg_pct: Option<f32>,
}

impl FrameTiming {
    /// 一帧总耗时（毫秒）：各段相加，含等缓冲。
    pub fn total_ms(&self) -> f32 {
        self.tick_ms
            + self.scene_ms
            + self.encode_ms
            + self.acquire_ms
            + self.submit_ms
            + self.present_ms
    }
}

/// 单表面三段耗时 + GPU 耗时 + 帧数（一窗）。
#[derive(Default, Clone, Copy)]
#[non_exhaustive]
pub struct SurfacePerf {
    pub render: Ring,
    pub raster: Ring,
    pub commit: Ring,
    /// dk3-perf：分段耗时（与 `render` / `raster` / `commit` 并存的细粒度视图）。
    pub tick: Ring,
    pub scene: Ring,
    pub encode: Ring,
    pub submit: Ring,
    pub present: Ring,
    /// 整帧总耗时（`FrameTiming::total_ms`）。
    pub frame: Ring,
    /// 本帧场景命令数。
    pub cmds: Ring,
    /// 内容入场行重画耗时（毫秒；p99 供判读）。参 `FrameTiming::content_ms`。
    pub content: Ring,
    /// 窗口内新上传的字节总数与图像 / 字形张数。
    pub upload_bytes: u64,
    pub upload_images: u64,
    pub upload_glyphs: u64,
    /// GPU 时间戳实测（毫秒；仅 WGPU 路径且设备支持时间戳查询时有样本）。
    /// 空环 = 不支持 / 尚未回读到 → 日志写 `gpu=n/a`。
    pub gpu: Ring,
    /// 取交换链纹理的阻塞墙钟（毫秒；仅 WGPU 路径）。它包含在 `raster` 里，单列出来区分
    /// 「画得慢」与「等合成器 / vblank 放缓冲」。空环 → 日志写 `acquire=n/a`。
    pub acquire: Ring,
    /// 每帧绘制调用数（CanvasV2 记录；v1 / CPU 光栅不统计 → 空环 → `draws=n/a`）。
    pub draws: Ring,
    /// C1.5：最近一窗是否增量帧（1.0 增量 / 0.0 全幅；空环 → `inc=n/a`）。
    pub inc: Ring,
    /// C1.5：最近一窗物理损伤面积占表面比例（%；空环 → `dmg_pct=n/a`）。
    pub dmg_pct: Ring,
    /// C1.5：最近一窗实际画出的实例数（空环 → `insts=n/a`）。
    pub insts: Ring,
    /// V2 GPU 分段：目标 pass（清 + 绘制）与上屏（copy / blit）的毫秒数。
    /// 空环 = V1 / 无时间戳样本 → 日志写 `n/a`。
    pub gpu_target: Ring,
    pub gpu_present: Ring,
    pub frames: u64,
}

impl SurfacePerf {
    pub const fn new() -> Self {
        Self {
            render: Ring::new(),
            raster: Ring::new(),
            commit: Ring::new(),
            tick: Ring::new(),
            scene: Ring::new(),
            encode: Ring::new(),
            submit: Ring::new(),
            present: Ring::new(),
            frame: Ring::new(),
            cmds: Ring::new(),
            content: Ring::new(),
            upload_bytes: 0,
            upload_images: 0,
            upload_glyphs: 0,
            gpu: Ring::new(),
            acquire: Ring::new(),
            draws: Ring::new(),
            inc: Ring::new(),
            dmg_pct: Ring::new(),
            insts: Ring::new(),
            gpu_target: Ring::new(),
            gpu_present: Ring::new(),
            frames: 0,
        }
    }

    pub fn record(&mut self, render_ms: f32, raster_ms: f32, commit_ms: f32) {
        self.render.record(render_ms);
        self.raster.record(raster_ms);
        self.commit.record(commit_ms);
        self.frames += 1;
    }

    /// 记一帧的分段耗时与上传量（dk3-perf）。
    ///
    /// 与 `record` 并存：`render` / `raster` / `commit` 是既有字段（旧解析脚本依赖），
    /// 分段是新增的细粒度视图。上传量只累计总量（字节数没有分位数意义）。
    pub fn record_phases(&mut self, t: &FrameTiming) {
        self.tick.record(t.tick_ms);
        self.scene.record(t.scene_ms);
        self.encode.record(t.encode_ms);
        self.submit.record(t.submit_ms);
        self.present.record(t.present_ms);
        self.frame.record(t.total_ms());
        self.cmds.record(t.scene_cmds as f32);
        self.content.record(t.content_ms);
        self.upload_bytes = self.upload_bytes.saturating_add(t.upload_bytes);
        self.upload_images = self.upload_images.saturating_add(t.upload_images as u64);
        self.upload_glyphs = self.upload_glyphs.saturating_add(t.upload_glyphs as u64);
    }

    /// 记一个已回读到的 GPU 帧耗时（异步、滞后数帧，故与 `record` 分开调用）。
    pub fn record_gpu(&mut self, gpu_ms: f32) {
        self.gpu.record(gpu_ms);
    }

    /// 记一个 GPU 样本：总时长进 `gpu`，V2 的两段（target / present）进各自环。
    pub fn record_gpu_sample(&mut self, s: &kanesumi_render::GpuSample) {
        self.record_gpu(s.total_ms);
        if let Some(ms) = s.target_ms {
            self.gpu_target.record(ms);
        }
        if let Some(ms) = s.present_ms {
            self.gpu_present.record(ms);
        }
    }

    /// 记一帧取交换链纹理的阻塞时长。
    pub fn record_acquire(&mut self, ms: f32) {
        self.acquire.record(ms);
    }

    /// 记一帧绘制调用数（CanvasV2）。
    pub fn record_draws(&mut self, n: u32) {
        self.draws.record(n as f32);
    }

    /// 记一帧 C1.5 保留画布统计（增量标志、损伤面积占比 %、实际绘制实例数）。
    pub fn record_c15(&mut self, inc: bool, dmg_pct: f32, insts: u32) {
        self.inc.record(if inc { 1.0 } else { 0.0 });
        self.dmg_pct.record(dmg_pct);
        self.insts.record(insts as f32);
    }

    pub fn is_empty(&self) -> bool {
        self.frames == 0
    }

    /// 清空本窗口（下次续累）。
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

/// 一行日志：行首 = 进程名 + 角色 + 时间（unix 秒），后接帧数与 render / raster / commit /
/// gpu 四段的 p50/p95/max。GPU 无样本（设备不支持时间戳查询，或尚未回读）写 `gpu=n/a`。
/// C1.5 追加 `inc=<0|1>`、`dmg_pct=`、`insts=`。
pub fn format_line(proc: &str, role: &str, surface: &str, p: &SurfacePerf) -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let seg = |r: &Ring| {
        format!(
            "{:.2}/{:.2}/{:.2}",
            r.percentile(0.5),
            r.percentile(0.95),
            r.max()
        )
    };
    let gpu = if p.gpu.is_empty() { "n/a".to_string() } else { seg(&p.gpu) };
    let draws = if p.draws.is_empty() { "n/a".to_string() } else { seg(&p.draws) };
    let inc = if p.inc.is_empty() {
        "n/a".to_string()
    } else if p.inc.percentile(0.5) >= 0.5 {
        "1".to_string()
    } else {
        "0".to_string()
    };
    let dmg_pct = if p.dmg_pct.is_empty() { "n/a".to_string() } else { seg(&p.dmg_pct) };
    let insts = if p.insts.is_empty() { "n/a".to_string() } else { seg(&p.insts) };
    // acquire 放行尾：既有解析脚本（tools/perf/gpu_t1_ab.py）按字段名取值，不受影响。
    let acquire = if p.acquire.is_empty() { "n/a".to_string() } else { seg(&p.acquire) };
    // dk3-perf 分段：全部追加在 acquire 之后，老字段的位置与含义不变。
    let phase = |r: &Ring| if r.is_empty() { "n/a".to_string() } else { seg(r) };
    // V2 分段：只有写四枚时间戳的样本才有；V1 / CPU 写 `n/a`（不编 0）。
    let gpu_target = phase(&p.gpu_target);
    let gpu_present = phase(&p.gpu_present);
    let cmds = phase(&p.cmds);
    let up = format!("{}/{}", p.upload_bytes, p.upload_images);
    // p99 单列：性能门按 p99 判（p95 掩盖尾部，max 又太受单帧噪声影响）。
    let p99 = |r: &Ring| if r.is_empty() { 0.0 } else { r.percentile(0.99) };
    format!(
        "{proc} {role} t={secs} surface={surface} frames={} render={} raster={} commit={} gpu={gpu} gpu_target={gpu_target} gpu_present={gpu_present} draws={draws} inc={inc} dmg_pct={dmg_pct} insts={insts} acquire={acquire} tick={} scene={} encode={} submit={} present={} frame={} cmds={cmds} up={up} up_glyphs={} raster_p99={:.2} frame_p99={:.2} content_p99={:.2}\n",
        p.frames,
        seg(&p.render),
        seg(&p.raster),
        seg(&p.commit),
        phase(&p.tick),
        phase(&p.scene),
        phase(&p.encode),
        phase(&p.submit),
        phase(&p.present),
        phase(&p.frame),
        p.upload_glyphs,
        p99(&p.raster),
        p99(&p.frame),
        p99(&p.content),
    )
}

/// 尖峰阈值（毫秒）：单帧总耗时严格大于它就写一行到尖峰日志。
pub const SPIKE_MS: f32 = 8.0;
/// 尖峰日志名（`$HOME/.local/state/ether/`）。
pub const SPIKE_LOG: &str = "ether-harness-spike.log";
/// GPU 分段诊断日志名（`KANESUMI_GPU_PASSES=1` 时逐帧写）。
pub const GPU_PASSES_LOG: &str = "ether-harness-gpu-passes.log";

/// 逐帧 GPU 分段（target pass / 上屏）诊断。缺省关：只有 `KANESUMI_GPU_PASSES=1` 才落盘，
/// 避免给正常闸门多写一份日志。样本与帧行同口径（异步回读，滞后 1 个已渲染帧），
/// 所以数值用于**同一帧内两段的比例**，不跨帧配对。
pub fn maybe_log_gpu_passes(surface: &str, samples: &[kanesumi_render::GpuSample]) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*ON.get_or_init(|| std::env::var("KANESUMI_GPU_PASSES").as_deref() == Ok("1")) {
        return;
    }
    let Some(path) = state_log_path(GPU_PASSES_LOG) else {
        return;
    };
    let mut buf = String::new();
    for s in samples {
        let (Some(target), Some(present)) = (s.target_ms, s.present_ms) else {
            continue;
        };
        buf.push_str(&format!(
            "surface={surface} gpu={:.2} gpu_target={:.2} gpu_present={:.2}\n",
            s.total_ms, target, present
        ));
    }
    if !buf.is_empty() {
        write_log(&path, &buf);
    }
}

/// 一帧尖峰日志行：表面名、各段毫秒、上传字节、场景命令数、是否新建表面。
///
/// 真机排障要求「零交互、一次成型」（参 AGENTS.md）：这些行直接落持久路径，
/// 用户部署后跑一段即可把尖峰归到具体段，不必再抓一次。
///
/// 行尾追加 `gpu=<ms>`（pf-5）：GPU 时间戳异步回读，写入的是**回读到该样本的那一帧**的
/// 行。实测滞后 1 个已渲染帧：`GpuTimer::end` 先自增帧号再取 `frame - TIMESTAMP_LAG`
/// （=2），故第 N 行写的是第 N-1 帧的提交（首帧因回读未就绪写 `n/a`）。无时间戳查询
/// 能力 / 该帧没有样本时写 `gpu=n/a`，不编数。只追加字段，既有字段名与顺序不变。
pub fn spike_line(
    proc: &str,
    role: &str,
    surface: &str,
    t: &FrameTiming,
    gpu_ms: Option<f32>,
) -> String {
    let gpu = gpu_ms
        .filter(|ms| ms.is_finite())
        .map_or_else(|| "n/a".to_string(), |ms| format!("{ms:.2}"));
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!(
        "t={ms} proc={proc} role={role} surface={surface} total_ms={:.2} tick={:.2} scene={:.2} encode={:.2} acquire={:.2} submit={:.2} present={:.2} cmds={} up_bytes={} up_images={} up_glyphs={} new_surface={} inc={} dmg_pct={} content_ms={:.2} rows={} scene_measure={:.2} scene_arrange={:.2} scene_paint={:.2} scene_compose={:.2} host_phases={} host_popup_motion={:.2} host_prep={:.2} host_frame={:.2} host_commit={:.2} host_a11y={:.2} host_popup_book={:.2} host_deliver={:.2} gpu={gpu}\n",
        t.total_ms(),
        t.tick_ms,
        t.scene_ms,
        t.encode_ms,
        t.acquire_ms,
        t.submit_ms,
        t.present_ms,
        t.scene_cmds,
        t.upload_bytes,
        t.upload_images,
        t.upload_glyphs,
        t.new_surface as u8,
        // 增量与损伤面积（C1.5）：不是每条渲染路径都统计，`n/a` 表示没有量。
        match t.inc {
            Some(true) => "1",
            Some(false) => "0",
            None => "n/a",
        },
        t.dmg_pct.map_or("n/a".to_string(), |v| format!("{v:.2}")),
        t.content_ms,
        t.content_rows,
        t.measure_ms,
        t.arrange_ms,
        t.paint_ms,
        t.compose_ms,
        // `off` = 没有量：其后的 host_* 恒 0 不得读作「零耗时」。
        if t.phases_on { "on" } else { "off" },
        t.host_popup_motion_ms,
        t.host_prep_ms,
        t.host_frame_ms,
        t.host_commit_ms,
        t.host_a11y_ms,
        t.host_popup_book_ms,
        t.host_deliver_ms,
    )
}

/// 是否算尖峰（严格大于 [`SPIKE_MS`]）。
///
/// 内容入场帧虽然总耗时可能低于阈值，也必须落一行：`content_ms` 是本件要判读的代价，
/// 只在「内容行重画」时出现，漏掉就无从判断入场有没有触发。
pub fn is_spike(t: &FrameTiming) -> bool {
    t.content_rows > 0 || t.total_ms() > SPIKE_MS
}

/// 超过 [`SPIKE_MS`] 才写尖峰日志；返回是否写了（单测直接断言）。
///
/// 不传 GPU 样本的调用点（弹层 / 图层等未接线路径）照样写 `gpu=n/a` —— 字段齐全，
/// 「没有量」与「0 ms」在日志里可区分。
pub fn maybe_spike(proc: &str, role: &str, surface: &str, t: &FrameTiming) -> bool {
    maybe_spike_with_gpu(proc, role, surface, t, None)
}

/// 同 [`maybe_spike`]，额外把该帧的 GPU 耗时写进行尾 `gpu=`（pf-5）。
pub fn maybe_spike_with_gpu(
    proc: &str,
    role: &str,
    surface: &str,
    t: &FrameTiming,
    gpu_ms: Option<f32>,
) -> bool {
    static FRAME_TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *FRAME_TRACE.get_or_init(|| std::env::var("KANESUMI_FRAME_TRACE").as_deref() == Ok("1"))
        && let Some(path) = state_log_path("ether-harness-frames.log")
    {
        // 独立逐帧量程供上传门使用；不改变尖峰阈值或返回值契约。
        write_log(&path, &spike_line(proc, role, surface, t, gpu_ms));
    }
    if !is_spike(t) {
        return false;
    }
    if let Some(path) = state_log_path(SPIKE_LOG) {
        write_log(&path, &spike_line(proc, role, surface, t, gpu_ms));
    }
    true
}

/// GPU 样本 → 逐帧日志的配对队列（pf-5）。
///
/// 为什么需要队列：GPU 时间戳是异步回读的（`GpuTimer` 滞后 [`TIMESTAMP_LAG`] 帧），
/// 映射完成时刻还可能再晚一两帧 —— 一拍 `drain_gpu_samples()` 可能给出 0 枚或数枚样本。
/// 只取第一枚会把后到的样本丢掉，`p99` / `max` 就被压低。这里一帧取一枚；该帧没有样本
/// （前两帧 / 回读未完成）就写 `gpu=n/a`，不编数、不跨帧平均。
///
/// 口径：数值写在「回读到时所在帧」的行，对应**上一帧**的 GPU 提交（首帧 n/a）；
/// 分段内分位数不受影响，段边界最多错开 1 帧。
#[derive(Debug, Default)]
pub struct GpuSampleQueue {
    pending: std::collections::VecDeque<f32>,
}

impl GpuSampleQueue {
    pub const fn new() -> Self {
        Self {
            pending: std::collections::VecDeque::new(),
        }
    }

    /// 收入一批已回读样本；非有限值（映射失败）丢弃，不写成数值。
    pub fn push_samples(&mut self, samples: impl IntoIterator<Item = f32>) {
        self.pending
            .extend(samples.into_iter().filter(|ms| ms.is_finite()));
    }

    /// 取本帧要写进 `gpu=` 的值；队列空 → `None`（日志写 `n/a`）。
    pub fn take(&mut self) -> Option<f32> {
        self.pending.pop_front()
    }

    pub fn len(&self) -> usize {
        self.pending.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
}

/// 进程启动自证行（每进程一次性写在 perf 日志首行）：进程名 + 实际 MSAA 采样数 +
/// GPU 计时是否开启。多个进程共写同一日志文件，故必须带进程名才能归属。
/// `msaa = None` 表示本进程无 GPU 光栅器（layer-shell / CPU 光栅角色）。
/// 参 Ether docs/research/gpu_t1（任务 gpu-t1：MSAA 4 vs 1 与 GPU 帧耗时的 A/B 必须能从日志分辨档位）。
pub fn format_header(
    proc: &str,
    msaa_samples: Option<u32>,
    gpu_supported: bool,
    canvas2: bool,
    one_canvas: bool,
) -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let msaa = msaa_samples
        .map(|n| n.to_string())
        .unwrap_or_else(|| "n/a".to_string());
    let gpu = if gpu_supported { "ts" } else { "n/a" };
    let canvas = if canvas2 || one_canvas { 2 } else { 1 };
    let oc = if one_canvas { "on" } else { "off" };
    format!("# kanesumi-harness proc={proc} t={secs} msaa={msaa} gpu={gpu} canvas={canvas} one_canvas={oc}\n")
}

// ── GPU 时间戳环形缓冲的索引与换算（纯函数，单测覆盖）──
//
// 每帧写一对起止时间戳到第 `frame % SLOTS` 槽；回读滞后 [`TIMESTAMP_LAG`] 帧，
// 使查询结果有足够时间由 GPU 落定，**绝不阻塞当帧**。参 Ether docs/GPU_COMPOSITION_PLAN.md §Ⅲ。

/// 时间戳查询槽位数（每槽一对起止时间戳 + 一份回读缓冲）。
pub const TIMESTAMP_SLOTS: u64 = 4;
/// 回读滞后帧数：第 N 帧读第 N-LAG 帧写下的槽。
pub const TIMESTAMP_LAG: u64 = 2;

/// 第 `frame` 帧占用的槽位（纯函数）。
pub fn timestamp_slot(frame: u64, slots: u64) -> usize {
    (frame % slots.max(1)) as usize
}

/// 第 `frame` 帧应当尝试回读的槽位（写在第 `frame - TIMESTAMP_LAG` 帧）。
/// 帧号不足 `lag`（刚启动）→ None。
pub fn readback_slot_for(frame: u64, slots: u64, lag: u64) -> Option<usize> {
    frame.checked_sub(lag).map(|f| timestamp_slot(f, slots))
}

/// 两个 GPU 时间戳之差 → 毫秒。`period_ns` = 每 tick 纳秒数（`Queue::get_timestamp_period`）。
/// `end <= start`（查询无效 / 计数器回绕）→ 0。
pub fn ticks_to_ms(start: u64, end: u64, period_ns: f32) -> f32 {
    if end <= start {
        return 0.0;
    }
    ((end - start) as f64 * period_ns as f64 / 1e6) as f32
}

/// 持久日志路径：`$HOME/.local/state/ether/<name>`（与 `platform::write_diag` 同目录约定）。
pub fn state_log_path(name: &str) -> Option<PathBuf> {
    Some(crate::state::dir()?.join(name))
}

/// 追加日志；文件超 `MAX_LOG_BYTES` 时截断重写（保留本次内容）。目录不存在则创建。
pub fn write_log(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let too_big = std::fs::metadata(path)
        .map(|m| m.len().saturating_add(content.len() as u64) > MAX_LOG_BYTES)
        .unwrap_or(false);
    if too_big {
        let _ = std::fs::write(path, content);
    } else {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = f.write_all(content.as_bytes());
        }
    }
}

// ── 动画掉帧计数（落盘）── 参 Ether docs/DECISIONS_2026-10-05.md §106。
//
// 客户端自驱动动画（控件过渡 / 页面导航 / 列表滚动惯性）的验收量同为「动画期间的掉帧数」：
// 相邻两次提交间隔 > 1.5 × 刷新周期即计一次掉帧，只在 `App::needs_redraw()`（动画推进中）计。
// 每段动画结束追加一行到 `~/.local/state/ether/ether-harness-pacing.log`（1 MB 轮转）；
// 与合成器侧同格式，便于两份日志一起判读。

/// 掉帧判定倍率：间隔严格大于 1.5 × 刷新周期才算。
pub const DROP_FACTOR: f32 = 1.5;

/// 刷新周期毫秒（默认 60 Hz；`ETHER_REFRESH_HZ` 或 `ETHER_HEADLESS_HZ` 可覆盖）。
pub fn refresh_period_ms() -> f32 {
    use std::sync::OnceLock;
    static HZ: OnceLock<f32> = OnceLock::new();
    let hz = *HZ.get_or_init(|| {
        std::env::var("KANESUMI_REFRESH_HZ")
            .or_else(|_| std::env::var("ETHER_REFRESH_HZ"))
            .or_else(|_| std::env::var("KANESUMI_HEADLESS_HZ"))
            .or_else(|_| std::env::var("ETHER_HEADLESS_HZ"))
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|h| *h > 0.0)
            .unwrap_or(60.0)
    });
    1000.0 / hz
}

/// 单次提交间隔是否算掉帧（纯函数）。阈值严格大于：恰好 1.5× 不算。
pub fn is_dropped(interval_ms: f32, refresh_ms: f32) -> bool {
    interval_ms > refresh_ms * DROP_FACTOR
}

/// 统计一组相邻提交间隔的掉帧次数（纯函数）。
///
/// 取舍：一次超长间隔（哪怕跨 2 个刷新周期）只计 1 次 —— 验收看「卡了几次」而非「丢了几帧」，
/// 与 §106 一致；等间隔（含恰好 1.5×）不计。
pub fn count_dropped(intervals_ms: &[f32], refresh_ms: f32) -> u32 {
    intervals_ms.iter().filter(|&&d| is_dropped(d, refresh_ms)).count() as u32
}

/// 采样误差样本环容量（每段动画）。
pub const SAMPLE_ERR_CAP: usize = 512;

/// 一段进行中的动画。`trigger` = 触发时刻（动画推进开始）。
#[derive(Debug, Clone)]
struct Activity {
    name: String,
    trigger: std::time::Instant,
    first_present: Option<std::time::Instant>,
    /// 本段动画自己的上一帧时刻（各段独立，避免把空闲期间隔算进新动画首帧）。
    last_present: Option<std::time::Instant>,
    frames: u32,
    drops: u32,
    max_interval_ms: f32,
    hitch_ms: f32,
    sample_err_us: Vec<f32>,
    feedback_count: u32,
    intervals_ms: Vec<f32>,
    first_predicted: Option<std::time::Instant>,
    predicted_hits: u32,
    predicted_total: u32,
}

/// 客户端动画掉帧追踪器（纯逻辑，便于单测；运行期由 thread_local 持有）。
#[derive(Debug)]
#[non_exhaustive]
pub struct FramePacing {
    activities: Vec<Activity>,
    refresh_ms: f32,
    period: Duration,
}

impl Default for FramePacing {
    fn default() -> Self {
        Self::new()
    }
}

impl FramePacing {
    pub fn new() -> Self {
        let ms = refresh_period_ms();
        Self {
            activities: Vec::new(),
            refresh_ms: ms,
            period: Duration::from_secs_f32(ms / 1000.0),
        }
    }

    #[cfg(test)]
    fn with_refresh(refresh_ms: f32) -> Self {
        Self {
            activities: Vec::new(),
            refresh_ms,
            period: Duration::from_secs_f32(refresh_ms / 1000.0),
        }
    }

    /// 更新当前名义刷新周期（毫秒）。
    pub fn set_refresh_period(&mut self, period_ms: f32) {
        if period_ms > 0.0 {
            self.refresh_ms = period_ms;
            self.period = Duration::from_secs_f32(period_ms / 1000.0);
        }
    }

    pub fn set_period(&mut self, period: Duration) {
        if !period.is_zero() {
            self.period = period;
            self.refresh_ms = period.as_secs_f32() * 1000.0;
        }
    }

    /// 开始一段动画。同名已存在则重置计数（重新起跑）。
    pub fn begin(&mut self, name: &str, trigger: std::time::Instant) {
        if let Some(a) = self.activities.iter_mut().find(|a| a.name == name) {
            a.trigger = trigger;
            a.first_present = None;
            a.last_present = None;
            a.frames = 0;
            a.drops = 0;
            a.max_interval_ms = 0.0;
            a.hitch_ms = 0.0;
            a.sample_err_us.clear();
            a.feedback_count = 0;
            a.intervals_ms.clear();
            a.first_predicted = None;
            a.predicted_hits = 0;
            a.predicted_total = 0;
            return;
        }
        self.activities.push(Activity {
            name: name.to_string(),
            trigger,
            first_present: None,
            last_present: None,
            frames: 0,
            drops: 0,
            max_interval_ms: 0.0,
            hitch_ms: 0.0,
            sample_err_us: Vec::new(),
            feedback_count: 0,
            intervals_ms: Vec::new(),
            first_predicted: None,
            predicted_hits: 0,
            predicted_total: 0,
        });
    }

    /// 声明动画源状态：由假变真开始、由真变假结束（结束返回日志行）。
    pub fn mark(
        &mut self,
        name: &str,
        active: bool,
        trigger: std::time::Instant,
        now: std::time::Instant,
    ) -> Option<String> {
        let registered = self.activities.iter().any(|a| a.name == name);
        match (active, registered) {
            (true, false) => {
                self.begin(name, trigger);
                None
            }
            (false, true) => self.finish(name, now),
            _ => None,
        }
    }

    /// 一帧提交：更新所有进行中动画的帧数 / 掉帧 / 最长间隔。首帧（本段尚无上一帧）不计间隔。
    pub fn on_present(&mut self, now: std::time::Instant) {
        let names: Vec<String> = self.activities.iter().map(|a| a.name.clone()).collect();
        for n in &names {
            self.record_present(n, now, None);
        }
    }

    /// 指定动画的一帧提交（带预测呈现时刻；多表面进程须按表面分别记，避免互相污染间隔）。
    pub fn record_present(
        &mut self,
        name: &str,
        now: std::time::Instant,
        predicted: Option<std::time::Instant>,
    ) {
        let refresh_ms = self.refresh_ms;
        let period_ns = if !self.period.is_zero() {
            self.period.as_nanos() as f64
        } else if refresh_ms > 0.0 {
            (refresh_ms as f64) * 1_000_000.0
        } else {
            16_666_667.0
        };

        for a in &mut self.activities {
            if a.name != name {
                continue;
            }
            if a.first_present.is_none() {
                a.first_present = Some(now);
            }
            a.frames = a.frames.saturating_add(1);
            if let Some(last) = a.last_present {
                let d = now.saturating_duration_since(last).as_secs_f32() * 1000.0;
                if a.intervals_ms.len() < SAMPLE_ERR_CAP {
                    a.intervals_ms.push(d);
                }
                if d > a.max_interval_ms {
                    a.max_interval_ms = d;
                }
                if is_dropped(d, refresh_ms) {
                    a.drops = a.drops.saturating_add(1);
                }
                if d > refresh_ms {
                    a.hitch_ms += d - refresh_ms;
                }
            }
            a.last_present = Some(now);

            // 自检口径（Lumia 真机参照）：每段动画首帧 predicted_present 为基准，
            // 第 k 帧与基准之差 ÷ 周期，取最近整数，偏差 < 0.01 记命中；比例 = 命中帧 / 总帧。
            if let Some(pred) = predicted {
                a.predicted_total = a.predicted_total.saturating_add(1);
                match a.first_predicted {
                    None => {
                        a.first_predicted = Some(pred);
                        a.predicted_hits = a.predicted_hits.saturating_add(1);
                    }
                    Some(t0) => {
                        let diff_ns = if pred >= t0 {
                            pred.duration_since(t0).as_nanos() as f64
                        } else {
                            -(t0.duration_since(pred).as_nanos() as f64)
                        };
                        let ratio = diff_ns / period_ns;
                        let nearest = ratio.round();
                        if (ratio - nearest).abs() < 0.01 {
                            a.predicted_hits = a.predicted_hits.saturating_add(1);
                        }
                    }
                }
            }
        }
    }

    /// 记一次指定动画的 wp_presentation 回执采样误差（µs）。
    pub fn record_feedback(&mut self, name: &str, err_us: f32) {
        for a in &mut self.activities {
            if a.name == name {
                a.feedback_count = a.feedback_count.saturating_add(1);
                if a.sample_err_us.len() < SAMPLE_ERR_CAP {
                    a.sample_err_us.push(err_us);
                }
            }
        }
    }

    /// 结束一段动画并返回日志行（未提交过帧时为 None）。
    pub fn finish(&mut self, name: &str, _now: std::time::Instant) -> Option<String> {
        let i = self.activities.iter().position(|a| a.name == name)?;
        let a = self.activities.remove(i);
        let first = a.first_present?;
        let latency = first.saturating_duration_since(a.trigger).as_secs_f32() * 1000.0;
        let duration_ms = a
            .last_present
            .map_or(0.0, |last| last.saturating_duration_since(first).as_secs_f32() * 1000.0);
        let hitch_ratio = if duration_ms > 0.0 {
            a.hitch_ms * 1000.0 / duration_ms
        } else {
            0.0
        };
        let sample_err = summarize(&a.sample_err_us);
        let fb_coverage = if a.frames > 0 {
            (a.feedback_count as f32 / a.frames as f32).min(1.0)
        } else {
            0.0
        };
        let hz = if self.refresh_ms > 0.0 { 1000.0 / self.refresh_ms } else { 0.0 };
        let interval_cv = if a.intervals_ms.len() >= 2 {
            let n = a.intervals_ms.len() as f32;
            let mean = a.intervals_ms.iter().sum::<f32>() / n;
            if mean > 0.0 {
                let var = a.intervals_ms.iter().map(|&x| (x - mean).powi(2)).sum::<f32>() / (n - 1.0);
                var.sqrt() / mean
            } else {
                0.0
            }
        } else {
            0.0
        };

        let phase_int = if a.predicted_total > 0 {
            Some(a.predicted_hits as f32 / a.predicted_total as f32)
        } else {
            None
        };

        Some(format_pacing_line(&PacingReport {
            name: a.name,
            start_latency_ms: latency,
            frames: a.frames,
            drops: a.drops,
            max_interval_ms: a.max_interval_ms,
            hitch_ms: a.hitch_ms,
            hitch_ratio_ms_per_s: hitch_ratio,
            sample_err_us: sample_err,
            hz,
            fb_coverage,
            interval_cv,
            phase_int,
        }))
    }
}

/// 一组样本的 (p50, p99, max)；空 → None。
fn summarize(v: &[f32]) -> Option<(f32, f32, f32)> {
    if v.is_empty() {
        return None;
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    let at = |q: f32| s[((s.len() - 1) as f32 * q).round() as usize];
    Some((at(0.5), at(0.99), s[s.len() - 1]))
}

/// 一段动画的掉帧报表（纯数据，便于单测）。
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct PacingReport {
    pub name: String,
    pub start_latency_ms: f32,
    pub frames: u32,
    pub drops: u32,
    pub max_interval_ms: f32,
    pub hitch_ms: f32,
    pub hitch_ratio_ms_per_s: f32,
    pub sample_err_us: Option<(f32, f32, f32)>,
    pub hz: f32,
    pub fb_coverage: f32,
    pub interval_cv: f32,
    pub phase_int: Option<f32>,
}

/// 一行掉帧日志（纯函数）：动画名、起跑延迟、总帧数、掉帧数、最长帧间隔，
/// 以及 F1/F3 追加的量尺字段（hitch_ms / hitch_ratio / sample_err_us / hz / fb / cv / phase_int）。
pub fn format_pacing_line(r: &PacingReport) -> String {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let err = match r.sample_err_us {
        Some((p50, p99, max)) => format!("{p50:.0}/{p99:.0}/{max:.0}"),
        None => "n/a".to_string(),
    };
    let phase_int_str = match r.phase_int {
        Some(v) => format!("{v:.2}"),
        None => "n/a".to_string(),
    };
    format!(
        "t={ms} name=\"{}\" start_latency_ms={:.1} frames={} drops={} max_interval_ms={:.1} \
         hitch_ms={:.1} hitch_ratio={:.1} sample_err_us={} hz={:.1} fb={:.2} cv={:.3} phase_int={}\n",
        r.name,
        r.start_latency_ms,
        r.frames,
        r.drops,
        r.max_interval_ms,
        r.hitch_ms,
        r.hitch_ratio_ms_per_s,
        err,
        r.hz,
        r.fb_coverage,
        r.interval_cv,
        phase_int_str,
    )
}

thread_local! {
    static PACING: std::cell::RefCell<FramePacing> = std::cell::RefCell::new(FramePacing::new());
}

/// 开始一段客户端动画（harness 事件循环单线程）。
pub fn pacing_begin(name: &str, trigger: std::time::Instant) {
    PACING.with(|p| p.borrow_mut().begin(name, trigger));
}

/// 声明动画源状态，结束时落盘。
pub fn pacing_mark(name: &str, active: bool, trigger: std::time::Instant, now: std::time::Instant) {
    let line = PACING.with(|p| p.borrow_mut().mark(name, active, trigger, now));
    if let Some(line) = line {
        write_pacing(&line);
    }
}

/// 结束一段动画并落盘（未提交过帧时静默丢弃：日志里不会出现 frames=0 的空行）。
///
/// 用于「有明确终点」的动画段：合成器回报 Done 时收尾，比 `pacing_mark(false)` 直白
/// （后者要传两次 `now` 且语义是「状态声明」）。
pub fn pacing_finish(name: &str, now: std::time::Instant) {
    let line = PACING.with(|p| p.borrow_mut().finish(name, now));
    if let Some(line) = line {
        write_pacing(&line);
    }
}

/// 一帧提交（全部进行中动画；单表面进程可用）。
pub fn pacing_present(now: std::time::Instant) {
    PACING.with(|p| p.borrow_mut().on_present(now));
}

/// 指定动画的一帧提交（带预测呈现时刻；多表面进程按表面分别记，避免互相污染间隔）。
pub fn pacing_present_named(
    name: &str,
    now: std::time::Instant,
    predicted: Option<std::time::Instant>,
) {
    PACING.with(|p| p.borrow_mut().record_present(name, now, predicted));
}

/// 更新名义刷新周期。
pub fn pacing_set_period(period: std::time::Duration) {
    PACING.with(|p| p.borrow_mut().set_period(period));
}

/// 记一次 wp_presentation 回执的采样误差（µs）。
pub fn pacing_feedback(name: &str, err_us: f32) {
    PACING.with(|p| p.borrow_mut().record_feedback(name, err_us));
}

/// 追加掉帧日志并 1 MB 轮转（现文件改名 `.1`）。
pub fn write_pacing(line: &str) {
    let Some(path) = state_log_path("ether-harness-pacing.log") else { return };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let too_big = std::fs::metadata(&path)
        .map(|m| m.len().saturating_add(line.len() as u64) > MAX_LOG_BYTES)
        .unwrap_or(false);
    if too_big {
        let _ = std::fs::rename(&path, path.with_extension("log.1"));
    }
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = f.write_all(line.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_percentiles_are_nearest_rank() {
        let mut r = Ring::new();
        for i in 1..=100 {
            r.record(i as f32);
        }
        assert_eq!(r.total(), 100);
        // nearest-rank: idx = round((99)*p)
        assert_eq!(r.percentile(0.5), 51.0); // round(49.5)=50 → 值 51
        assert_eq!(r.percentile(0.95), 95.0); // round(94.05)=94 → 值 95
        assert_eq!(r.max(), 100.0);
    }

    #[test]
    fn ring_wraps_but_keeps_total() {
        let mut r = Ring::new();
        for i in 0..(RING * 3) {
            r.record(i as f32);
        }
        assert_eq!(r.total(), (RING * 3) as u64, "累计计数含被覆盖样本");
        assert!(!r.is_empty());
        // 窗口内只剩最后 RING 个样本。
        assert_eq!(r.max(), (RING * 3 - 1) as f32);
    }

    #[test]
    fn empty_ring_is_zero() {
        let r = Ring::new();
        assert_eq!(r.percentile(0.5), 0.0);
        assert_eq!(r.max(), 0.0);
        assert!(r.is_empty());
    }

    #[test]
    fn surface_perf_counts_frames() {
        let mut p = SurfacePerf::new();
        assert!(p.is_empty());
        p.record(1.0, 2.0, 3.0);
        p.record(4.0, 5.0, 6.0);
        assert_eq!(p.frames, 2);
        assert_eq!(p.render.max(), 4.0);
        assert_eq!(p.raster.max(), 5.0);
        assert_eq!(p.commit.max(), 6.0);
        p.reset();
        assert!(p.is_empty());
        assert_eq!(p.frames, 0);
        assert!(p.gpu.is_empty(), "reset 一并清 GPU 样本");
    }

    #[test]
    fn format_line_has_proc_role_time_and_fields() {
        let mut p = SurfacePerf::new();
        p.record(1.0, 2.0, 3.0);
        let line = format_line("ether-topbar", "TopBar", "main", &p);
        assert!(line.starts_with("ether-topbar TopBar t="), "行首进程 + 角色 + 时间：{line}");
        assert!(line.contains("surface=main"));
        assert!(line.contains("frames=1"));
        assert!(line.contains("render=1.00/1.00/1.00"));
        assert!(line.ends_with('\n'));
    }

    #[test]
    fn format_line_gpu_is_n_a_without_samples() {
        let mut p = SurfacePerf::new();
        p.record(1.0, 2.0, 3.0);
        let line = format_line("ether-settings", "Settings", "main", &p);
        assert!(line.contains("gpu=n/a"), "无 GPU 样本写 n/a：{line}");
    }

    #[test]
    fn format_line_gpu_shows_percentiles_with_samples() {
        let mut p = SurfacePerf::new();
        p.record(1.0, 2.0, 3.0);
        for v in [1.0, 2.0, 3.0, 4.0] {
            p.record_gpu(v);
        }
        let line = format_line("ether-settings", "Settings", "main", &p);
        assert!(line.contains("gpu=3.00/4.00/4.00"), "有样本写 p50/p95/max：{line}");
        assert!(!line.contains("gpu=n/a"));
    }

    /// 取帧阻塞时长单列在既有字段末尾：无样本 n/a，有样本 p50/p95/max。
    ///
    /// dk3-perf 在其后追加了分段字段（`tick=` 起），故这里断言「acquire 是最后一个既有字段」，
    /// 不再断言整行以它结尾 —— 既有解析脚本按 `acquire=` 取值，位置不变即可。
    #[test]
    fn format_line_acquire_field() {
        let mut p = SurfacePerf::new();
        p.record(1.0, 2.0, 3.0);
        let line = format_line("ether-settings", "Browser", "main", &p);
        assert!(line.contains("acquire=n/a tick=n/a "), "{line}");
        assert!(!line.contains("acquire=n/a\n"), "分段字段应跟在 acquire 之后：{line}");
        for v in [16.0, 17.0, 33.0] {
            p.record_acquire(v);
        }
        let line = format_line("ether-settings", "Browser", "main", &p);
        assert!(line.contains("acquire=17.00/33.00/33.00"), "{line}");
    }

    /// C1.5 字段：空环时写 n/a，记录后写 inc=1/0 与 dmg_pct / insts 分位数。
    #[test]
    fn format_line_c15_fields() {
        let mut p = SurfacePerf::new();
        p.record(1.0, 2.0, 3.0);
        let line = format_line("ether-settings", "Settings", "main", &p);
        assert!(line.contains("inc=n/a"), "{line}");
        assert!(line.contains("dmg_pct=n/a"), "{line}");
        assert!(line.contains("insts=n/a"), "{line}");

        // 记两帧增量（inc=true, dmg=2.5%, insts=42）。
        p.record_c15(true, 2.5, 42);
        p.record_c15(true, 3.0, 48);
        let line = format_line("ether-settings", "Settings", "main", &p);
        assert!(line.contains("inc=1"), "多数为增量帧写 1：{line}");
        assert!(line.contains("dmg_pct=3.00/3.00/3.00"), "{line}");
        assert!(line.contains("insts=48.00/48.00/48.00"), "{line}");
    }

    #[test]
    fn header_records_msaa_and_gpu_support() {
        let h = format_header("ether-settings", Some(1), false, false, false);
        assert!(h.starts_with('#'), "首行以 # 开标注：{h}");
        assert!(h.contains("proc=ether-settings"), "{h}");
        assert!(h.contains("msaa=1"), "{h}");
        assert!(h.contains("gpu=n/a"), "{h}");
        assert!(h.contains("one_canvas=off"), "{h}");
        let h = format_header("ether-settings", Some(4), true, false, true);
        assert!(h.contains("msaa=4") && h.contains("gpu=ts") && h.contains("one_canvas=on"), "{h}");
        assert!(h.ends_with('\n'));
        // 无 GPU 光栅器（layer-shell / CPU 角色）→ msaa=n/a。
        let h = format_header("ether-settings", None, false, false, false);
        assert!(h.contains("msaa=n/a"), "{h}");
    }

    #[test]
    fn timestamp_slot_cycles_and_readback_lags() {
        // 槽位按帧号取模循环。
        assert_eq!(timestamp_slot(0, TIMESTAMP_SLOTS), 0);
        assert_eq!(timestamp_slot(3, TIMESTAMP_SLOTS), 3);
        assert_eq!(timestamp_slot(4, TIMESTAMP_SLOTS), 0);
        assert_eq!(timestamp_slot(9, TIMESTAMP_SLOTS), 1);
        // 回读滞后 LAG 帧，且与写入槽互不碰撞（LAG ≤ SLOTS）。
        for f in TIMESTAMP_LAG..(TIMESTAMP_LAG + 8) {
            let w = timestamp_slot(f, TIMESTAMP_SLOTS);
            let r = readback_slot_for(f, TIMESTAMP_SLOTS, TIMESTAMP_LAG).unwrap();
            assert_eq!(r, timestamp_slot(f - TIMESTAMP_LAG, TIMESTAMP_SLOTS));
            assert_ne!(r, w, "第 {f} 帧的回读槽不得与写入槽相同");
        }
        // 启动前几帧无可回读槽。
        assert_eq!(readback_slot_for(0, TIMESTAMP_SLOTS, TIMESTAMP_LAG), None);
        assert_eq!(readback_slot_for(1, TIMESTAMP_SLOTS, TIMESTAMP_LAG), None);
        assert_eq!(readback_slot_for(2, TIMESTAMP_SLOTS, TIMESTAMP_LAG), Some(0));
    }

    #[test]
    fn ticks_to_ms_scales_and_guards_wraparound() {
        // 1 tick = 1 ns（多数 Vulkan 驱动）→ 10_000 tick = 0.01 ms。
        assert!((ticks_to_ms(0, 10_000, 1.0) - 0.01).abs() < 1e-6);
        // 1 tick = 1 µs（period=1000 ns）→ 1000 tick = 1 ms。
        assert!((ticks_to_ms(0, 1000, 1000.0) - 1.0).abs() < 1e-4);
        // end ≤ start 视为无效样本（计数器回绕 / 查询未写）→ 0。
        assert_eq!(ticks_to_ms(5, 5, 1.0), 0.0);
        assert_eq!(ticks_to_ms(9, 3, 1.0), 0.0);
    }

    #[test]
    fn write_log_truncates_over_cap() {
        let dir = std::env::temp_dir().join(format!("kperf-perf-{}", std::process::id()));
        let path = dir.join("ether-harness-perf.log");
        let _ = std::fs::remove_file(&path);
        // 先灌一个超过上限的文件，再一次小追加 → 截断重写为仅本次内容。
        let big = "x".repeat((MAX_LOG_BYTES + 10) as usize);
        write_log(&path, &big);
        assert_eq!(std::fs::metadata(&path).unwrap().len(), big.len() as u64);
        write_log(&path, "line\n");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "line\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn dropped_none_at_or_below_threshold() {
        let r = 1000.0 / 60.0;
        assert_eq!(count_dropped(&[r, r, r], r), 0);
        assert_eq!(count_dropped(&[r * 1.5], r), 0, "恰好 1.5× 不算");
        assert!(is_dropped(r * 1.5 + 0.01, r));
    }

    #[test]
    fn long_interval_counts_once_not_per_period() {
        let r = 1000.0 / 60.0;
        assert_eq!(count_dropped(&[r * 2.0], r), 1);
        assert_eq!(count_dropped(&[r * 3.0], r), 1, "跨两个周期也只计 1");
        assert_eq!(count_dropped(&[r, r * 2.5, r, r * 4.0], r), 2);
    }

    #[test]
    fn pacing_line_reports_latency_drops_and_max() {
        use std::time::{Duration, Instant};
        let r = 1000.0 / 60.0;
        let mut p = FramePacing::with_refresh(r);
        let t0 = Instant::now();
        p.begin("TopBar:main", t0);
        p.on_present(t0 + Duration::from_millis(12));
        p.on_present(t0 + Duration::from_millis(42));
        p.on_present(t0 + Duration::from_millis(58));
        let line = p.finish("TopBar:main", t0 + Duration::from_millis(58)).unwrap();
        assert!(line.contains("name=\"TopBar:main\""), "{line}");
        assert!(line.contains("start_latency_ms=12.0"), "{line}");
        assert!(line.contains("frames=3"), "{line}");
        assert!(line.contains("drops=1"), "{line}");
        assert!(line.contains("max_interval_ms=30.0"), "{line}");
        assert!(line.ends_with('\n'));
    }

    #[test]
    fn pacing_finish_without_frames_is_none() {
        use std::time::{Duration, Instant};
        let mut p = FramePacing::with_refresh(16.67);
        let t0 = Instant::now();
        p.begin("x", t0);
        assert!(p.finish("x", t0 + Duration::from_millis(5)).is_none());
    }

    #[test]
    fn pacing_line_reports_sample_err_and_fb_coverage() {
        use std::time::{Duration, Instant};
        let r = 1000.0 / 60.0;
        let mut p = FramePacing::with_refresh(r);
        let t0 = Instant::now();
        p.begin("Settings:main", t0);
        p.on_present(t0 + Duration::from_millis(16));
        p.record_feedback("Settings:main", 150.0);
        p.on_present(t0 + Duration::from_millis(32));
        p.record_feedback("Settings:main", 200.0);
        let line = p.finish("Settings:main", t0 + Duration::from_millis(32)).unwrap();
        assert!(line.contains("sample_err_us=200/200/200"), "{line}");
        assert!(line.contains("fb=1.00"), "{line}");
    }

    #[test]
    fn pacing_line_reports_interval_cv() {
        use std::time::{Duration, Instant};
        let r = 1000.0 / 60.0;
        let mut p = FramePacing::with_refresh(r);
        let t0 = Instant::now();
        p.begin("Settings:main", t0);
        p.on_present(t0 + Duration::from_millis(16));
        p.on_present(t0 + Duration::from_millis(32));
        p.on_present(t0 + Duration::from_millis(48));
        let line = p.finish("Settings:main", t0 + Duration::from_millis(48)).unwrap();
        assert!(line.contains("cv=0.000"), "{line}");
    }

    #[test]
    fn pacing_line_reports_phase_int() {
        use std::time::{Duration, Instant};
        let p60 = Duration::from_nanos(16_666_667);
        let mut p = FramePacing::new();
        p.set_period(p60);
        let t0 = Instant::now();
        p.begin("Settings:main", t0);
        p.record_present("Settings:main", t0, Some(t0));
        p.record_present("Settings:main", t0 + p60, Some(t0 + p60));
        p.record_present("Settings:main", t0 + p60 * 2, Some(t0 + p60 * 2));
        let line = p.finish("Settings:main", t0 + p60 * 2).unwrap();
        assert!(line.contains("phase_int=1.00"), "{line}");
    }

    // ── dk3-perf：分段计时与尖峰日志 ──────────────────────────────────────

    fn timing_sample() -> FrameTiming {
        FrameTiming {
            tick_ms: 0.5,
            scene_ms: 2.0,
            encode_ms: 1.0,
            submit_ms: 3.0,
            present_ms: 0.25,
            acquire_ms: 0.5,
            upload_bytes: 4096,
            upload_images: 2,
            upload_glyphs: 7,
            scene_cmds: 57,
            content_ms: 0.0,
            content_rows: 0,
            new_surface: true,
            inc: Some(true),
            dmg_pct: Some(12.5),
            measure_ms: 0.6,
            arrange_ms: 0.4,
            paint_ms: 0.7,
            compose_ms: 0.3,
            host_prep_ms: 0.2,
            host_popup_motion_ms: 0.1,
            host_frame_ms: 2.1,
            host_commit_ms: 0.15,
            host_a11y_ms: 0.05,
            host_popup_book_ms: 0.3,
            host_deliver_ms: 0.4,
            phases_on: true,
        }
    }

    #[test]
    fn frame_timing_total_sums_all_phases() {
        let t = timing_sample();
        assert!((t.total_ms() - 7.25).abs() < 1e-5, "tick+scene+encode+acquire+submit+present");
    }

    #[test]
    fn spike_threshold_is_strictly_greater_than_8ms() {
        let mut t = FrameTiming { scene_ms: SPIKE_MS, ..Default::default() };
        assert!(!is_spike(&t), "恰好 8 ms 不算尖峰");
        t.scene_ms = SPIKE_MS + 0.01;
        assert!(is_spike(&t));
    }

    /// 内容入场帧必须落尖峰行（即使总耗时没超阈值），否则 content_ms 无从判读。
    #[test]
    fn content_entrance_frame_is_always_written() {
        let t = FrameTiming {
            scene_ms: 0.5,
            content_ms: 1.25,
            content_rows: 7,
            ..Default::default()
        };
        assert!(is_spike(&t), "有内容行重画即算尖峰");
        let line = spike_line("ether-settings", "TopBar", "popup", &t, None);
        assert!(line.contains("content_ms=1.25"), "{line}");
        assert!(line.contains("rows=7"), "{line}");
    }

    /// 尖峰行带场景四段：真机据此把 `scene` 归到量测 / 排布 / 绘制 / 拼接。
    #[test]
    fn spike_line_reports_scene_split() {
        let t = timing_sample();
        let line = spike_line("ether-launcher", "Dock", "main", &t, None);
        assert!(line.contains("scene_measure=0.60"), "{line}");
        assert!(line.contains("scene_arrange=0.40"), "{line}");
        assert!(line.contains("scene_paint=0.70"), "{line}");
        assert!(line.contains("scene_compose=0.30"), "{line}");
        // 四段是 `scene_ms` 的一部分，绝不进总耗时（否则尖峰基准被双重计入）。
        assert!((t.total_ms() - 7.25).abs() < 1e-5, "分段不得加进 total_ms");
    }

    /// 尖峰行带外壳侧七段：K1 实测树内只 0.22 ms，差额在这几段里归位。
    #[test]
    fn spike_line_reports_host_split() {
        let line = spike_line("ether-launcher", "Dock", "main", &timing_sample(), None);
        for key in [
            "host_phases=on",
            "host_popup_motion=0.10",
            "host_prep=0.20",
            "host_frame=2.10",
            "host_commit=0.15",
            "host_a11y=0.05",
            "host_popup_book=0.30",
            "host_deliver=0.40",
        ] {
            assert!(line.contains(key), "缺 {key}: {line}");
        }
    }

    /// 开关关着：外壳七段恒 0，并写 `host_phases=off` 注明「没有量」。
    #[test]
    fn spike_line_marks_host_phases_off_when_disabled() {
        let t = FrameTiming { scene_ms: SPIKE_MS + 1.0, ..Default::default() };
        let line = spike_line("ether-launcher", "Dock", "main", &t, None);
        assert!(line.contains("host_phases=off"), "{line}");
        for key in [
            "host_popup_motion=0.00",
            "host_prep=0.00",
            "host_frame=0.00",
            "host_commit=0.00",
            "host_a11y=0.00",
            "host_popup_book=0.00",
            "host_deliver=0.00",
        ] {
            assert!(line.contains(key), "缺 {key}: {line}");
        }
    }

    /// 周期行尾追加 content_p99；无内容入场时为 0.00。
    #[test]
    fn format_line_has_content_p99() {
        let mut p = SurfacePerf::new();
        p.record_phases(&timing_sample());
        let line = format_line("ether-settings", "TopBar", "popup", &p);
        assert!(line.ends_with("content_p99=0.00\n"), "{line}");
        let t = FrameTiming {
            content_ms: 2.5,
            content_rows: 3,
            ..Default::default()
        };
        p.record_phases(&t);
        let line = format_line("ether-settings", "TopBar", "popup", &p);
        assert!(line.contains("content_p99=2.50"), "{line}");
    }

    #[test]
    fn spike_line_carries_surface_phases_upload_and_cmds() {
        let line = spike_line("ether-launcher", "Launcher", "main", &timing_sample(), None);
        for key in [
            "proc=ether-launcher",
            "role=Launcher",
            "surface=main",
            "total_ms=7.25",
            "tick=0.50",
            "scene=2.00",
            "encode=1.00",
            "acquire=0.50",
            "submit=3.00",
            "present=0.25",
            "cmds=57",
            "up_bytes=4096",
            "up_images=2",
            "up_glyphs=7",
            "new_surface=1",
        ] {
            assert!(line.contains(key), "缺 {key}: {line}");
        }
        assert!(line.ends_with('\n'));
    }

    #[test]
    fn record_phases_accumulates_uploads_and_rings() {
        let mut p = SurfacePerf::new();
        for _ in 0..3 {
            p.record_phases(&timing_sample());
        }
        assert_eq!(p.upload_bytes, 3 * 4096);
        assert_eq!(p.upload_images, 6);
        assert_eq!(p.upload_glyphs, 21);
        assert_eq!(p.cmds.percentile(0.5), 57.0);
        assert!((p.frame.max() - 7.25).abs() < 1e-4, "整帧总耗时进 frame 环");
        assert!((p.tick.max() - 0.5).abs() < 1e-4);
    }

    #[test]
    fn format_line_appends_phase_fields_without_moving_legacy_ones() {
        let mut p = SurfacePerf::new();
        p.record(2.0, 3.0, 0.5);
        p.record_phases(&timing_sample());
        let line = format_line("ether-launcher", "Launcher", "main", &p);
        // 老字段顺序与名字不变（既有解析脚本依赖）。
        let legacy = [" frames=", " render=", " raster=", " commit=", " gpu=", " draws=", " inc=", " dmg_pct=", " insts=", " acquire="];
        let mut at = 0;
        for key in legacy {
            let found = line[at..].find(key).map(|i| i + at).unwrap_or_else(|| panic!("缺 {key}: {line}"));
            assert!(found >= at);
            at = found;
        }
        for key in [" tick=", " scene=", " encode=", " submit=", " present=", " frame=", " cmds=", " up=", " up_glyphs="] {
            assert!(line.contains(key), "缺 {key}: {line}");
        }
        assert!(line.contains("up=4096/2"), "{line}");
        assert!(line.contains("up_glyphs=7"), "{line}");
    }

    /// pf-5：逐帧行尾追加 `gpu=`；无样本写 `n/a`，有样本写两位小数。
    /// 既有字段的名字与顺序必须原样保留（旧日志/旧解析脚本照常）。
    #[test]
    fn spike_line_appends_gpu_without_moving_legacy_fields() {
        let line = spike_line("ether-launcher", "Launcher", "main", &timing_sample(), None);
        assert!(line.ends_with(" gpu=n/a\n"), "无样本写 n/a：{line}");
        assert!(line.contains("host_deliver=0.40 gpu=n/a"), "{line}");
        let line = spike_line(
            "ether-launcher",
            "Launcher",
            "main",
            &timing_sample(),
            Some(3.456),
        );
        assert!(line.ends_with(" gpu=3.46\n"), "{line}");
        // 非有限值（回读失败）不得写成数值。
        let line = spike_line(
            "ether-launcher",
            "Launcher",
            "main",
            &timing_sample(),
            Some(f32::NAN),
        );
        assert!(line.ends_with(" gpu=n/a\n"), "{line}");
    }

    /// pf-5：GPU 样本一帧取一枚；多枚样本排队到后续帧，不一次丢光。
    #[test]
    fn gpu_sample_queue_pairs_one_sample_per_frame() {
        let mut q = GpuSampleQueue::new();
        assert!(q.is_empty());
        assert_eq!(q.take(), None, "前两帧还没回读 → n/a");
        q.push_samples([1.5, 2.5]);
        q.push_samples([f32::NAN, 3.5]);
        assert_eq!(q.len(), 3, "NaN 丢弃，其余入队");
        assert_eq!(q.take(), Some(1.5));
        assert_eq!(q.take(), Some(2.5));
        assert_eq!(q.take(), Some(3.5));
        assert!(q.is_empty());
        assert_eq!(q.take(), None);
    }
}
