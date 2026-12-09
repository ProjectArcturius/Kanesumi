// Linux 外壳：Wayland 客户端（sctk）+ wgpu 渲染循环。
//
// 对应 §4.2 三层握手的 Runtime 侧：普通 Wayland 客户端（xdg-shell / layer-shell），
// 动画由 frame callback 推进（参 HANDOVER §1 主循环）。
// 职责：连 Wayland → 按 `EtherRole::surface_kind()` 建表面（xdg-shell / layer-shell）→
// wgpu 附着 → frame callback 驱动 `App::update(dt)` / `App::render(engine, size)` → 光栅化 Scene。

use std::io::{Read, Write};
use std::os::unix::io::{AsFd, OwnedFd};
use std::sync::Arc;
use std::time::{Duration, Instant};

use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::appearance::IconSource;
use kanesumi_core::{
    AppearancePack, FontWeight, MetroTheme, Point, Rect, Size, TextStyle, TextVAlign,
};
use kanesumi_platform::{RequestId, SelectionKind};
use smithay_client_toolkit::reexports::{
    calloop::EventLoop, calloop_wayland_source::WaylandSource,
};
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState},
    data_device_manager::{
        data_device::{DataDevice, DataDeviceHandler},
        data_offer::{DataOfferHandler, DragOffer},
        data_source::{CopyPasteSource, DataSourceHandler, DragSource},
        DataDeviceManagerState, WritePipe,
    },
    delegate_data_device,
    delegate_compositor, delegate_dmabuf, delegate_keyboard, delegate_layer, delegate_output,
    delegate_pointer, delegate_registry, delegate_seat, delegate_touch, delegate_xdg_shell,
    delegate_xdg_window,
    dmabuf::{DmabufHandler, DmabufState},
    output::{OutputHandler, OutputState},
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{
        Capability, SeatHandler, SeatState,
        keyboard::{KeyEvent as SctkKeyEvent, Keymap as SctkKeymap, KeyboardHandler, Keysym, RepeatInfo as SctkRepeatInfo},
        pointer::{
            AxisScroll, PointerEvent, PointerEventKind,
            PointerHandler,
        },
        touch::TouchHandler,
    },
    shell::{
        WaylandSurface,
        wlr_layer::{
            Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
            LayerSurfaceConfigure,
        },
        xdg::{XdgShell, XdgSurface as _},
        xdg::window::{DecorationMode, Window, WindowConfigure, WindowDecorations, WindowHandler},
    },
};
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle,
    backend::ObjectId,
    globals::registry_queue_init,
    protocol::{
        wl_buffer, wl_data_device::WlDataDevice, wl_data_source::WlDataSource, wl_keyboard,
        wl_output, wl_pointer, wl_seat, wl_shm, wl_shm_pool, wl_surface, wl_touch,
    },
};
use wayland_protocols::xdg::activation::v1::client::{
    xdg_activation_token_v1::{Event as XdgActivationTokenEvent, XdgActivationTokenV1},
    xdg_activation_v1::XdgActivationV1,
};
use wayland_protocols::xdg::foreign::zv2::client::{
    zxdg_exported_v2::{Event as XdgExportedEvent, ZxdgExportedV2},
    zxdg_exporter_v2::ZxdgExporterV2,
};
use wayland_protocols::xdg::shell::client::xdg_toplevel;
use wayland_protocols::wp::cursor_shape::v1::client::{
    wp_cursor_shape_device_v1::{Shape as CursorShape, WpCursorShapeDeviceV1},
    wp_cursor_shape_manager_v1::WpCursorShapeManagerV1,
};
use wayland_protocols::wp::primary_selection::zv1::client::{
    zwp_primary_selection_device_manager_v1::ZwpPrimarySelectionDeviceManagerV1,
    zwp_primary_selection_device_v1::{
        Event as PrimaryDeviceEvent, ZwpPrimarySelectionDeviceV1,
    },
    zwp_primary_selection_offer_v1::{Event as PrimaryOfferEvent, ZwpPrimarySelectionOfferV1},
    zwp_primary_selection_source_v1::{
        Event as PrimarySourceEvent, ZwpPrimarySelectionSourceV1,
    },
};
use wayland_protocols::wp::fractional_scale::v1::client::{
    wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1,
    wp_fractional_scale_v1::{Event as FractionalScaleEvent, WpFractionalScaleV1},
};
use wayland_protocols::wp::text_input::zv3::client::{
    zwp_text_input_manager_v3::ZwpTextInputManagerV3,
    zwp_text_input_v3::{ContentHint, ContentPurpose, Event as TextInputEvent, ZwpTextInputV3},
};
use wayland_protocols::wp::viewporter::client::{
    wp_viewport::WpViewport, wp_viewporter::WpViewporter,
};
use wayland_protocols::wp::presentation_time::client::{
    wp_presentation, wp_presentation_feedback,
};
use crate::frame_clock::{FrameClock, InputCoalescer, PacingThrottle};
// input-method-v2 引擎宿主（Ceyboard 作为 IME 引擎连接合成器）。参 CEYBOARD_SPEC §Ⅴ。
use wayland_protocols_misc::zwp_input_method_v2::client::{
    zwp_input_method_keyboard_grab_v2::{
        Event as ImGrabEvent, ZwpInputMethodKeyboardGrabV2,
    },
    zwp_input_method_manager_v2::ZwpInputMethodManagerV2,
    zwp_input_method_v2::{Event as ImEvent, ZwpInputMethodV2},
    zwp_input_popup_surface_v2::ZwpInputPopupSurfaceV2,
};
// 虚拟键盘：重放引擎未消费的按键给焦点客户端（fcitx5 同款透传）。
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1,
    zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
};

use crate::app::{
    AnchorKind, App, FloatingLayer, ImeAction, ImeContentHint, ImeContext, ImeReconcileGate, InputEvent, Key,
    CursorKind, LayerKind, Modifiers, PendingImeBatch, PointerButton, ScrollInput, ScrollPhase,
    ScrollSource, WindowState, WindowStateRequest, compute_ime_action,
};
use crate::appmenu::AppMenuHandle;
use crate::context_menu::ContextMenuAction;
use crate::cpu_raster::CpuRenderer;
use crate::render::{GpuContext, GpuContextExt, Renderer};

/// 画布 v1/v2 选择：缺省走实例化批渲染画布（CanvasV2，无 MSAA）；`KANESUMI_CANVAS=1` 退回 v1 `Renderer`（MSAA 4）。
/// 2026-10-11 Debian 真机 iGPU（Arrow Lake、3072×1920@2×）dep1 探针后翻缺省：客户端掉帧 30/128 → 10/105、
/// Launcher 起跑 31 → 13.8 ms，截图与 v1 版式一致。参 Ether docs/CANVAS_PLAN.md §Ⅳ C1、docs/research/dep1/RESULT.md。
pub fn canvas_v2_enabled() -> bool {
    canvas_v2_active(std::env::var("KANESUMI_CANVAS").ok().as_deref())
}

pub use crate::renderer_policy::canvas_v2_active;

/// 一帧分段计时开关：`KANESUMI_FRAME_PHASES=1` 打开，缺省关。
///
/// 为什么要它：真机 Dock 冷启首帧 `scene_ms` 达 39~83 ms，尖峰行只有一个整段，分不出是
/// 量测、排布、绘制还是拼接。打开后元素树才取时（关闭时热路径不多一次 `Instant::now()`），
/// 尖峰行追加 `scene_measure` / `scene_arrange` / `scene_paint` / `scene_compose` 四段。
/// 参 docs/ELEMENT_TREE.md §Ⅴ-bis。
///
/// `OnceLock` 缓存：每帧只判一个 `bool`，不在热路径反复读环境。
pub fn frame_phases_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("KANESUMI_FRAME_PHASES").as_deref() == Ok("1"))
}

/// 表面渲染器枚举：v1 / v2 对外接口对齐，创建处统一经 [`SurfaceRenderer::with_context`]。
/// allow：v1 `Renderer` 自身 1560 字节（顶点缓冲句柄等），v2 已 Box 仍超 clippy 的
/// 变体尺寸差阈值；v1 属存量实现不动，此处维持直存。
#[allow(clippy::large_enum_variant)]
#[non_exhaustive]
pub enum SurfaceRenderer {
    V1(Renderer),
    /// Box：CanvasV2（图集 / 缓存字段多）远大于 V1，包一层减小枚举尺寸差。
    V2(Box<crate::canvas_v2::CanvasV2>),
}

impl SurfaceRenderer {
    #[allow(clippy::too_many_arguments)]
    pub fn with_context(
        ctx: std::sync::Arc<GpuContext>,
        conn: &Connection,
        wl_surface: &wl_surface::WlSurface,
        width: f32,
        height: f32,
        scale: f32,
        transparent: bool,
    ) -> Result<Self, crate::render::RendererError> {
        if crate::renderer_policy::one_canvas() || canvas_v2_enabled() {
            crate::canvas_v2::CanvasV2::with_context(
                ctx, conn, wl_surface, width, height, scale, transparent,
            )
            .map(|r| SurfaceRenderer::V2(Box::new(r)))
        } else {
            Renderer::with_context(ctx, conn, wl_surface, width, height, scale, transparent)
                .map(SurfaceRenderer::V1)
        }
    }

    pub fn render(
        &mut self,
        engine: &kanesumi_canvas::text::TextEngine,
        scene: &kanesumi_canvas::Scene,
    ) {
        match self {
            SurfaceRenderer::V1(r) => r.render(engine, scene),
            SurfaceRenderer::V2(r) => r.render(engine, scene),
        }
    }

    /// Reveal 每帧光输入（V1 无此能力，保持空实现；V2 / CPU 走同一状态机输出）。
    pub fn set_reveal_light(&mut self, light: kanesumi_canvas::RevealLight) {
        match self {
            SurfaceRenderer::V1(_) => {}
            SurfaceRenderer::V2(r) => r.set_reveal_light(light),
        }
    }

    pub fn render_with_damage(
        &mut self,
        engine: &kanesumi_canvas::text::TextEngine,
        scene: &kanesumi_canvas::Scene,
        damage: Option<kanesumi_core::Rect>,
    ) {
        match self {
            SurfaceRenderer::V1(r) => r.render_with_damage(engine, scene, damage),
            SurfaceRenderer::V2(r) => r.render_with_damage(engine, scene, damage),
        }
    }

    pub fn drain_gpu_samples(&mut self) -> Vec<kanesumi_render::GpuSample> {
        match self {
            SurfaceRenderer::V1(r) => r.drain_gpu_samples(),
            SurfaceRenderer::V2(r) => r.drain_gpu_samples(),
        }
    }

    pub fn take_acquire_ms(&mut self) -> Option<f32> {
        match self {
            SurfaceRenderer::V1(r) => r.take_acquire_ms(),
            SurfaceRenderer::V2(r) => r.take_acquire_ms(),
        }
    }

    /// dk3-perf：取走最近一帧的分段耗时与上传量（V1 / V2 同口径）。
    pub fn take_frame_timing(&mut self) -> crate::perf::FrameTiming {
        match self {
            SurfaceRenderer::V1(r) => r.take_frame_timing(),
            SurfaceRenderer::V2(r) => {
                let p = r.take_frame_phases();
                crate::perf::FrameTiming {
                    encode_ms: p.encode_ms,
                    acquire_ms: p.acquire_ms,
                    submit_ms: p.submit_ms,
                    present_ms: p.present_ms,
                    upload_bytes: p.upload_bytes,
                    upload_images: p.upload_images,
                    upload_glyphs: p.upload_glyphs,
                    ..Default::default()
                }
            }
        }
    }

    pub fn gpu_timing_supported(&self) -> bool {
        match self {
            SurfaceRenderer::V1(r) => r.gpu_timing_supported(),
            SurfaceRenderer::V2(r) => r.gpu_timing_supported(),
        }
    }

    pub fn physical_size(&self) -> (u32, u32) {
        match self {
            SurfaceRenderer::V1(r) => r.physical_size(),
            SurfaceRenderer::V2(r) => r.physical_size(),
        }
    }

    pub fn msaa_samples(&self) -> u32 {
        match self {
            SurfaceRenderer::V1(r) => r.msaa_samples(),
            SurfaceRenderer::V2(r) => r.msaa_samples(),
        }
    }

    pub fn resize(&mut self, width: f32, height: f32, scale: f32) {
        match self {
            SurfaceRenderer::V1(r) => r.resize(width, height, scale),
            SurfaceRenderer::V2(r) => r.resize(width, height, scale),
        }
    }

    pub fn diagnostics(&self) -> String {
        match self {
            SurfaceRenderer::V1(r) => r.diagnostics(),
            SurfaceRenderer::V2(r) => r.diagnostics(),
        }
    }

    /// 最近一帧绘制调用数（v2 记 `draws=`；v1 不统计 → None）。
    pub fn last_draws(&self) -> Option<u32> {
        match self {
            SurfaceRenderer::V1(_) => None,
            SurfaceRenderer::V2(r) => Some(r.last_draws()),
        }
    }

    /// 最近一帧 C1.5 保留画布统计（v2 记 (inc, dmg_pct, insts)；v1 → None）。
    pub fn last_c15_stats(&self) -> Option<(bool, f32, u32)> {
        match self {
            SurfaceRenderer::V1(_) => None,
            SurfaceRenderer::V2(r) => Some(r.last_c15_stats()),
        }
    }

    /// 目标离屏缓冲 target 是否就绪且内容有效（v2 增量绘制使用；v1 恒 false）。
    pub fn is_target_valid(&self) -> bool {
        match self {
            SurfaceRenderer::V1(_) => false,
            SurfaceRenderer::V2(r) => r.is_target_valid(),
        }
    }
}

use crate::renderer_policy::{
    RendererKind, SurfaceClass, choose_renderer, default_expected_hz, gpu_kill_switch,
};
use crate::role::{EtherRole, SurfaceKind};
use kanesumi_canvas::set_surface_scale;

/// 启动 harness 主循环（Linux）。阻塞运行，不返回。
///
/// 职责：连 Wayland → 按 `EtherRole::surface_kind()` 建表面（xdg-shell / layer-shell）→
/// wgpu 附着 → frame callback 驱动 `App::update(dt)` / `App::render(size)` → 光栅化 Scene。
/// 诊断文件双写：/tmp + $HOME（LightDM 多会话 /tmp 可能隔离，home 跨 session 共享）。
/// 诊断落盘。
///
/// **主路径必须持久**（`~/.local/state/ether/`）—— Debian 会话里崩溃/黑屏后无法开终端，
/// 只能重启回主系统读盘；只写 tmpfs（`/tmp`）会随重启丢失（参 `AGENTS.md` 铁律）。
/// 另外在 `$XDG_RUNTIME_DIR` 留一份便于会话内即时查看（无持久性要求）。
pub(crate) mod layers;
pub(crate) mod backdrop;
pub(crate) mod chrome;
mod csd;
mod titlebar;
mod popups;
pub(crate) mod font_mmap;

fn write_diag(name: &str, content: &str) {
    if let Some(dir) = crate::state::dir() {
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join(name), content);
    }
    let session_dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into());
    let _ = std::fs::write(std::path::Path::new(&session_dir).join(name), content);
}

/// `KANESUMI_CANVAS_VERIFY=all` 的逐帧对拍结果（只记不一致帧）。参 canvas_v2 `CanvasVerify`。
/// 追加写持久目录；`t` 与 frames 日志同为 Unix 毫秒，便于和 `# drive=` 标记对齐。
fn append_canvas_verify(frame_seq: u64, damage: Option<Rect>, bbox: [u32; 4], px: u64) {
    use std::io::Write;
    let Some(dir) = crate::state::dir() else { return };
    let _ = std::fs::create_dir_all(&dir);
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let dmg = damage.map_or_else(
        || "full".to_string(),
        |d| format!("{:.1},{:.1},{:.1}x{:.1}", d.origin.x, d.origin.y, d.size.width, d.size.height),
    );
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("ether-canvas-verify.log"))
    {
        let _ = writeln!(
            f,
            "t={t} frame={frame_seq} mismatch_px={px} bbox_phys={},{}-{},{} damage_logical={dmg}",
            bbox[0], bbox[1], bbox[2], bbox[3]
        );
    }
}

/// 错误边界捕获 panic 后写结构化日志（`kanesumi-errors.log`）。
///
/// 为什么要有：旧实现只写一行 `App::update panic，跳过本迭代` —— 没有 app、没有帧号、
/// 没有当时命中的元素、没有最近的命令，真机现象（TopBar 少一半 / 点了没反应）定不到位。
/// 参 BEHAVIOR_CORPUS §一-1。只在出错后调用，稳态帧零成本。
fn report_panic(
    app: &dyn App,
    phase: crate::errors::Phase,
    event: &str,
    frame_seq: u64,
    payload: &(dyn std::any::Any + Send),
) {
    let message = crate::errors::payload_message(payload);
    let ctx = app.panic_context();
    crate::errors::report(phase, app.config().app_id, event, &ctx, &message, frame_seq);
}

/// 把字节下标向下夹到最近的 UTF-8 字符边界。
///
/// IME 协议里的光标/删除偏移来自客户端，可能落在多字节字符中间；直接切片会 panic
/// （2026-09-22 审计 P0-4）。`str::floor_char_boundary` 尚未稳定，故自带实现。
fn floor_char_boundary(text: &str, index: usize) -> usize {
    if index >= text.len() {
        return text.len();
    }
    let mut i = index;
    while i > 0 && !text.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// 在错误边界内调用 App 回调：panic → 记日志 + 落盘 + 返回 `None`，**绝不杀进程**。
///
/// 2026-09-22 审计 P0-4：`update`/`render`/`handle_input` 之外的回调（`ime_engine_*`、
/// `focus_changed`、`context_menu` …）原本裸调，App 一 panic 就直达顶层 `exit(2)`，
/// 表现为「TopBar/候选窗整个进程消失」。凡是每帧或每键都会走到的 App 回调都必须过这里。
fn guard<T>(what: &str, f: impl FnOnce() -> T) -> Option<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(v) => Some(v),
        Err(_) => {
            log::error!("App::{what} panic，已隔离（本帧跳过）");
            write_diag(
                "ether-app-panic.log",
                &format!("App::{what} panic —— 已隔离，进程存活\n"),
            );
            None
        }
    }
}

impl Shell {
    /// 读取系统主题（Chorus）并推给 App。
    ///
    /// 启动时一次；此后由 [`maybe_reload_system_theme`](Self::maybe_reload_system_theme)
    /// 在检测到 `theme.toml` 变更时再次调用。
    fn apply_system_theme(&mut self) {
        // tp-a4：主题与「减少动效」同一条优先级链。门户级要 Platform 宿主，目前只有
        // 一级覆盖与 Ether 配置两级能到（装载点另卡，见报告）。
        let appearance = crate::system_theme::appearance_with(None, self.caps.ether);
        kanesumi_anim::motion::set_reduced_motion(appearance.reduced_motion.value.unwrap_or(false));
        // 固定主题（测试夹具）优先，其次才是优先级链 —— 与旧 `load()` 的语义一致。
        self.system_theme = crate::system_theme::pinned()
            .unwrap_or_else(|| crate::system_theme::theme_from(&appearance));
        if let Some(c) = self.chrome.as_mut() {
            c.mark_dirty();
        }
        self.theme_fingerprint = if self.caps.ether {
            crate::system_theme::fingerprint()
        } else {
            None
        };
        let theme = self.system_theme;
        guard("set_theme", || self.app.set_theme(theme));
        let backdrop = if self.caps.ether {
            crate::system_theme::load_backdrop()
        } else {
            crate::system_theme::Backdrop::default()
        };
        guard("set_backdrop", || self.app.set_backdrop(backdrop));
        self.dirty = true;
    }

    /// 读取交互数值（`~/.config/ether/input.toml`，正典 §Ⅰ.2）并应用到双击检测器。
    ///
    /// 启动时一次；此后由 [`maybe_reload_system_theme`](Self::maybe_reload_system_theme)
    /// 在同一节流点检测变更。滚轮步长在事件处理时实时读 `self.interaction`。
    fn apply_input_settings(&mut self) {
        if self.caps.ether {
            self.interaction = crate::input_config::load();
            self.interaction_fingerprint = crate::input_config::fingerprint();
        } else {
            self.interaction = kanesumi_core::InteractionSettings::default();
            self.interaction_fingerprint = None;
        }
        self.click_tracker.set_settings(self.interaction);
    }

    /// 节流检测 `theme.toml` / `input.toml` 变更（约每 0.5s 一次 stat），变化则重推。
    /// 用挂钟节流（而非帧计数）：空闲唤醒变稀疏后仍保持稳定的检测间隔。
    fn maybe_reload_system_theme(&mut self) {
        let now = Instant::now();
        if now < self.next_theme_check {
            return;
        }
        self.next_theme_check = now + crate::idle::THEME_POLL;
        if !self.caps.ether {
            return;
        }
        if crate::system_theme::fingerprint() != self.theme_fingerprint {
            self.apply_system_theme();
            log::info!("系统主题已重载：accent/scheme 变更");
        }
        if crate::input_config::fingerprint() != self.interaction_fingerprint {
            self.apply_input_settings();
            log::info!("交互数值已重载：input.toml 变更");
        }
    }
}

pub fn run(app: &mut dyn App) -> ! {
    // `run` 永不返回（`-> !`）：`&mut dyn App` 借用可安全提升为 'static。
    // SAFETY: `run` 的返回值类型是 `!`，调用方一旦进入就不可能再观察到原借用的结束；
    // `&mut dyn App` 的胖指针（数据指针 + vtable）在进程剩余生命周期内始终有效
    // （App 由调用方在 `main` 栈上持有并跨 `run` 存活），故延长到 'static 不会被悬垂引用。
    let app: &'static mut dyn App = unsafe { std::mem::transmute(app) };
    // 外观包的图标来源在首帧前落一次；环境覆盖（KANESUMI_ICON_THEME）仍更高。
    kanesumi_controls::set_icon_source(app.appearance().icon_source);
    // 会话内无日志 UI：panic / Err 都写文件供排查（Ether 下客户端启动失败定位）。
    // 用裸指针穿透闭包生命周期（app 已在 run 入口提升为 'static）。
    let app_ptr = app as *mut dyn App;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        move || -> Result<(), String> {
            // SAFETY: `app_ptr` 来自上一行已提升为 'static 的 `&mut dyn App`，在
            // `run` 永不返回的前提下进程内唯一且始终有效；闭包由 `run` 同步调用，
            // 不跨线程、不与其它 `&mut App` 别名并存，故解引用得到唯一可变借用。
            let app: &'static mut dyn App = unsafe { &mut *app_ptr };
            run_inner(app)
        },
    ));
    match result {
        Ok(Ok(())) => {
            // tp-b8 接入点：外壳正常收尾 → 应用设置统一落盘（原子写；失败只记诊断不阻断退出）。
            kanesumi_platform::settings_store::sync_all();
            std::process::exit(0)
        }
        Ok(Err(e)) => {
            eprintln!("kanesumi-harness 异常退出: {e}");
            write_diag("ether-harness-crash.log", &format!("异常退出: {e}\n"));
            std::process::exit(1);
        }
        Err(panic) => {
            let msg = panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_else(|| "未知 panic".into());
            eprintln!("kanesumi-harness panic: {msg}");
            write_diag(
                "ether-harness-crash.log",
                &format!("panic: {msg}\nbacktrace: 见 stderr\n"),
            );
            std::process::exit(2);
        }
    }
}

/// 主逻辑。错误以 String 上报（调用方 exit）。
fn run_inner(app: &'static mut dyn App) -> Result<(), String> {
    // dmabuf gbm 探测子进程入口（由 crate::dmabuf::probe_gbm_crash_safe 拉起）：
    // 只做一次 gbm 打开即退出 —— 段错误/失败 = 该驱动上直通不可用 → 父进程回退 SHM。
    // ⚠ 必须在任何 Wayland/字体/日志初始化之前：探测子进程不留副作用。
    // 应用 `main` **第一行**还应调 `kanesumi_harness::dmabuf_probe_entry()` 把入口再前移
    // （避免子进程重执行时先跑应用前半段，把段错误锅扣到 gbm 头上）。
    crate::dmabuf::dmabuf_probe_entry();
    env_logger::init();

    // 应用生命周期（tp-b5）：单实例占名要在建表面之前；拿不到名 = 已有实例，
    // 参数已转发，直接以 0 退出（不建窗口）。缺省关，Ether 现有应用不受影响。
    let launch_args: Vec<String> = std::env::args().skip(1).collect();
    let single_instance = app.config().single_instance;
    let lifecycle = if single_instance {
        match kanesumi_platform::app::lifecycle::acquire_single_instance(
            app.config().app_id,
            &launch_args,
            std::sync::Arc::new(crate::wake::request),
        ) {
            kanesumi_platform::app::lifecycle::AcquireOutcome::Primary(handle) => Some(handle),
            kanesumi_platform::app::lifecycle::AcquireOutcome::Secondary => {
                log::info!("已有实例在运行，参数已转发，本次退出");
                std::process::exit(0);
            }
            // NE 兜底（tp-x1）：将来新增结果按「无单实例」继续，既不误判为首实例，
            // 也不把进程当成第二实例退出。
            other => {
                log::warn!("未知单实例结果，按无单实例继续：{other:?}");
                None
            }
        }
    } else {
        None
    };
    // 读并清除 XDG_ACTIVATION_TOKEN；首帧提交后对主表面 activate。
    let activation_token = kanesumi_platform::app::lifecycle::take_activation_token();

    let conn = Connection::connect_to_env()
        .map_err(|e| format!("Wayland 连接失败（确认 WAYLAND_DISPLAY）：{e}"))?;
    let (globals, event_queue) =
        registry_queue_init(&conn).map_err(|e| format!("registry_queue_init 失败：{e}"))?;
    let qh = event_queue.handle();
    // 诊断根按能力一次定死：Ether 保持旧路径，其他桌面写 kanesumi/<app_id>。
    // 必须在字体 / GPU / dmabuf 线程启动前设置。
    let caps = crate::capabilities::Capabilities::from_globals(&globals);
    crate::state::set(app.config().app_id, caps.ether);
    // 拉起时间线放在诊断根之后：`main_entry` 不再写进 Ether 旧路径（tp-a6）。
    // 应用若在 `main` 里自行 `timeline::start`，那条会早于能力探测，见报告边界。
    crate::timeline::ensure_started(app.config().app_id);

    let mut event_loop: EventLoop<Shell> =
        EventLoop::try_new().map_err(|e| format!("calloop EventLoop 初始化失败：{e}"))?;
    WaylandSource::new(conn.clone(), event_queue)
        .insert(event_loop.handle())
        .map_err(|e| format!("WaylandSource 插入失败：{e}"))?;

    // 解码就绪事件唤醒（F3 第 6 条）：calloop ping 桥接工作线程完成信号，唤醒后 poll 并通知元素树。
    let (ping, ping_source) =
        smithay_client_toolkit::reexports::calloop::ping::make_ping()
            .map_err(|e| format!("calloop ping source 创建失败：{e}"))?;
    event_loop
        .handle()
        .insert_source(ping_source, |(), _, shell: &mut Shell| {
            // 唤醒可能来自两个来源：解码就绪，或外部线程的 wake::request()。
            // 后者不需要在这里置脏——本轮 step 会让 App 自己声明 needs_redraw（置脏会多出空渲染）。
            let ready = kanesumi_canvas::decode::poll_ready();
            if !ready.is_empty() {
                shell.app.on_decode_ready(&ready);
                shell.dirty = true;
            }
        })
        .map_err(|e| format!("ping_source 插入失败：{e}"))?;

    let ping_clone = ping.clone();
    kanesumi_canvas::decode::set_ready_hook(Box::new(move || {
        ping_clone.ping();
    }));
    // 同一桥接暴露给外部线程：`wake::request()` 直接 ping，主循环立刻醒来。
    let wake_ping = ping.clone();
    crate::wake::set_hook(std::sync::Arc::new(move || wake_ping.ping()));
    struct ReadyHookGuard;
    impl Drop for ReadyHookGuard {
        fn drop(&mut self) {
            kanesumi_canvas::decode::clear_ready_hook();
        }
    }
    let _hook_guard = ReadyHookGuard;

    let role = EtherRole::from_env();

    // 字体：App 指定优先，否则环境变量 / 系统字体（SD §IX 禁止静默回退）。
    // 字体栈含字重字面（Light / Medium / Bold，T7）；TTC 集合选 SC 字面（N-40）。
    let font_source = app
        .font_path()
        .map(|p| kanesumi_canvas::text::FontSource::new(p, None))
        .or_else(find_font_source)
        .ok_or_else(|| "未找到字体：设 KANESUMI_TEST_FONT 或提供 App::font_path()".to_string())?;
    let font_label = font_source.path.clone();
    // 字体栈整文件读入 + 解码：放后台线程，与下方 GPU 上下文初始化并行 —— 两者都是
    // 启动期大头，串行执行会把两段相加（参 DECISIONS_2026-10-05 §104 拉起时间线）。
    let font_extra = extra_sources(&font_source.path);
    // runtime A1（rt-font-mmap）：字体字节经 font_mmap 读取器——系统 root 只读字体
    // 可选 mmap（KANESUMI_FONT_MMAP=1），其余回退 fs::read；字形位图与旧路径逐字节一致。
    let font_thread = std::thread::spawn(move || {
        TextEngine::load_stack_with(&font_source, &font_extra, &font_mmap::read_font_bytes)
    });

    // xdg-shell 窗口恒走 wgpu 直出（`Renderer`）→ 在等字体的同时预建共享 GPU 上下文
    // （instance / adapter / device）并挂在 Shell 上，首个 configure 免再等。
    // layer 角色可能按面积/刷新率选 CPU 光栅，保持惰性（不预载无谓的 Vulkan 设备）。
    // `KANESUMI_NO_GPU_PRELOAD=1` 关预载（A/B 实测与排障用；不影响功能）。
    let preload_enabled = role.surface_kind() == SurfaceKind::XdgShell
        && std::env::var_os("KANESUMI_NO_GPU_PRELOAD").is_none()
        && !crate::renderer_policy::forced_cpu()
        // 故障注入时别预载：预载走 `GpuContext::new`，绕过了 `ensure_gpu_context` 的注入检查，
        // 白白制造一串 wgpu 报错，干扰「失败 → 回落」的判定。
        && std::env::var_os("KANESUMI_GPU_INIT_FAIL").is_none_or(|v| v != "1");
    let preloaded_gpu = if preload_enabled {
        match CompositorState::bind(&globals, &qh) {
            Ok(comp) => {
                // 临时表面仅用于挑适配器 / 选格式，与 `GpuContext::new` 内部同款；
                // 真实表面由 `Renderer::with_context` 另行创建。
                let tmp = comp.create_surface(&qh);
                match crate::render::GpuContext::new(
                    &conn,
                    &tmp,
                    &crate::render::render_backends(),
                ) {
                    Ok(ctx) => {
                        log::info!("GPU 上下文预载完成（与字体加载并行）");
                        Some(ctx)
                    }
                    Err(e) => {
                        log::warn!("GPU 上下文预载失败（{e:?}），首个 configure 时重试");
                        None
                    }
                }
            }
            Err(e) => {
                log::warn!("GPU 预载跳过（wl_compositor 绑定失败）：{e}");
                None
            }
        }
    } else {
        None
    };

    let engine = font_thread
        .join()
        .map_err(|_| "字体加载线程 panic".to_string())?
        .map_err(|e| format!("加载字体失败 {}：{e}", font_label.display()))?;
    // 字体栈整文件读入 + 解码完成（与 GPU 预载并行，故耗时不再是首帧关键路径）。
    crate::timeline::note("fonts_loaded");
    // §112:800 无可变字体时静态回落 Bold 700,落一行持久字体诊断(零交互,重启不丢)。
    // (fw1;engine 由并行线程 join 取得,诊断在其后判定。
    if !engine.extra_bold_is_variable() {
        write_diag(
            "ether-fonts.log",
            "800 回落 Bold(无可变字体;参 docs/DECISIONS_2026-10-05.md §112)
",
        );
    }

    // 锁屏角色：ext-session-lock-v1 与 xdg/layer 单主表面模型不同 —— 交 `session_lock`
    // 外壳（每输出一个锁屏表面，锁确认前不画内容）。参 docs/LOCKSCREEN_DESIGN.md §Ⅱ/§Ⅵ。
    // `session_lock::run` 不返回（退出由锁协议事件驱动）。
    if role.surface_kind() == SurfaceKind::SessionLock {
        crate::session_lock::run(app, engine);
    }

    let mut shell = Shell::new(app, engine, &conn, &globals, &qh, role)?;
    shell.lifecycle = lifecycle;
    shell.activation_token = activation_token;
    if single_instance
        && let Some(event) =
            kanesumi_platform::app::lifecycle::initial_open(&launch_args)
    {
        shell.deliver_lifecycle(event);
    }
    // 预载的 GPU 上下文交给外壳（None → 首个 configure 照旧惰性创建）。
    shell.gpu = preloaded_gpu;
    // 表面 / 角色 / 协议绑定完成，随即等首个 configure。
    crate::timeline::note("shell_ready");
    // 能力表先交给 App：首帧前一次，应用据此决定读不读 Ether 配置。
    let caps = shell.caps.clone();
    guard("on_capabilities", || shell.app.on_capabilities(&caps));
    // 系统主题：读 Chorus 的 theme.toml 并推给 App（accent / scheme）。
    // 这是「用户在 Chorus 改 accent、应用却仍是写死橙色」那条断链的接回点。
    shell.apply_system_theme();
    // 交互数值：读 `~/.config/ether/input.toml`（正典 §Ⅰ.2；缺失 / 非法 → 默认）。
    shell.apply_input_settings();
    // 首帧前一次性预热：应用在这里汇合自己的后台预热线程（图标查找 / 字形光栅）。
    // 放在首帧之前、帧计时之外 —— 否则同一笔成本只是换个段名记进 `total_ms`。
    crate::timeline::note("prewarm_start");
    guard("prewarm", || shell.app.prewarm());
    crate::timeline::note("prewarm_done");
    if shell.app.initial_backdrop_probe() {
        use crate::layers::{BackdropTarget, LayerEvent};
        if let Some(e) = shell.comp.backdrops.probe(shell.comp.manager.as_ref(), shell.surface.clone(), &qh) {
            shell.app.on_layer_event(e);
        }
        let until = Instant::now() + Duration::from_millis(100);
        conn.flush().map_err(|e| format!("背板能力探测 flush 失败：{e}"))?;
        // 等 ether 的 availability 或 ext_background_effect 的 capabilities 回来：
        // 两者都是事件，晚到会让应用先拿到 false 再被回调（能力事件会补发，见 backdrop.rs）。
        while shell.running
            && (shell.comp.backdrops.pending(BackdropTarget::Main)
                || shell.comp.backdrops.bg_pending())
            && Instant::now() < until
        {
            event_loop.dispatch(until.saturating_duration_since(Instant::now()), &mut shell)
                .map_err(|e| format!("背板能力探测派发失败：{e}"))?;
        }
        if shell.comp.backdrops.pending(BackdropTarget::Main) {
            shell.comp.backdrops.remove(BackdropTarget::Main);
            shell.app.on_layer_event(LayerEvent::BackdropAvailability { target: BackdropTarget::Main, available: false });
        }
    }
    // 引擎宿主兜底：主循环内幂等绑定（每帧，seat 异步 announce 后自动创建）。
    // 绕过 new_capability 竞态——ceyboard 连接时 seat keyboard 能力可能已就绪，
    // 能力事件不触发 → grab 未建立 → 合成器转发的键收不到。

    // 主循环（TOPBAR_RENDER_REFACTOR §4.6 按需提交 + 唤醒重构）：
    // - 渲染完全由 `dirty` 驱动（输入 / 定时器 / 动画 / 尺寸变化显式置位，I-3）；
    // - frame 回调仅作 vsync 提示（到达 → 置 dirty），绝不驱动渲染（I-2）；
    // - dispatch timeout：脏时 16ms（动画兜底），空闲 100ms（定时器推进节流）。
    loop {
        if !shell.running {
            break;
        }
        // 空闲唤醒：仅在确有待渲染内容（脏 / 浮层脏 / 动画推进中）时保留 16ms 帧兜底
        // （I-2 不冻结）；否则阻塞到「最近定时器」与「主题检测节流点」较早者，
        // 两者皆无则交给 Wayland 事件唤醒。参 crate::idle。
        let now = Instant::now();
        let main_anim = shell.app.needs_redraw() || shell.reveal_wants_frame();
        let (can_render_main, _) = shell.main_throttle.can_render(now, main_anim);
        let can_render_any_floating = shell.floating.iter().enumerate().any(|(i, _)| {
            let anim = shell.app.floating_needs_redraw(i);
            let (can, _) = shell.floating_throttle.get_mut(i).map(|t| t.can_render(now, anim)).unwrap_or((true, false));
            can && (shell.floating_dirty[i] || anim)
        });
        let busy = (shell.dirty || main_anim) && can_render_main || can_render_any_floating;
        let theme_after = shell
            .next_theme_check
            .saturating_duration_since(Instant::now());
        // 空闲唤醒取「App 定时器」与「主题节流点」较早者；按键重复 deadline 再单独并入
        // —— busy 的 16ms 帧兜底可能晚于高 rate 的重复间隔（如 rate=100 → 10ms），
        // 故在 platform 调用处再夹到更早者，不改未授权的 idle.rs（任务 k-key-repeat 缺陷 5）。
        // 空闲轮询上限由应用声明（`App::idle_poll`）：缺省 50ms 保持既有消费方行为，
        // 不轮询非 Wayland 通道的应用（Gallery）返回 `None` → 静置可一直阻塞到事件。
        let timeout = crate::idle::next_wake(
            busy,
            shell.app.next_wake_hint(),
            Some(theme_after),
            shell.app.idle_poll(),
        );
        let timeout = shell.clamp_wake_to_repeat(timeout);
        event_loop
            .dispatch(timeout, &mut shell)
            .map_err(|e| format!("事件循环 dispatch 失败：{e}"))?;
        if std::mem::take(&mut shell.pending_keyboard_focus_loss) {
            shell.notify_focus_changed(false);
        }
        crate::timeline::note_once("dispatch_done");
        // 按键重复：到点发一次重复按下（不积压；参 crate::key_repeat）。
        if shell.poll_key_repeat(&qh) {
            shell.dirty = true;
        }
        // 引擎宿主幂等绑定（input_method.is_none 才建，seat 就绪后即生效）。
        shell.ensure_ime_engine(&qh);
        crate::timeline::note_once("ime_ready");
        // 推进步：update / 定时器 / 菜单命令 / IME / 尺寸同步（与渲染解耦，I-4）。
        shell.step(&qh);
        // 掉帧计数：渲染前声明各表面的动画状态（边沿开始 / 结束）。参 perf.rs。
        shell.sync_pacing();
        // CSD 外框画在主表面里：外观变化（悬停 / 标题 / 主题）→ 下一帧整幅重画，
        // 不再有独立子表面与独立提交路径（tp-a2d §设计 2）。
        if shell.chrome_dirty() {
            shell.dirty = true;
        }
        // 脏 → 渲染 + commit（I-1：CPU 缓冲恒就绪，无条件成功）。
        if shell.dirty {
            shell.render_and_commit(&qh);
        }
        for i in 0..shell.floating.len() {
            if shell.floating_dirty[i] {
                shell.render_floating_frame(i, &qh);
            }
        }
        shell.sync_popups(&qh);
        shell.render_popups(&qh);
        // 渲染期元素树产出的图层命令（G3-c：树图层的建层 / 内容在 frame 内才知道）同帧送出，不拖到下一帧。
        // 内容就绪门控的就绪汇报在 `TreeHost::render_into` 内完成（紧随本主循环的提交点）；
        // 本文件为 Linux/Wayland 专用 —— Windows 未编译，待 Arch 侧无头会话验证（fp5 验证第 3 条）。
        shell.process_layer_commands(&qh);
        // 帧耗时自记录：每 10s 且有新帧时追加一行持久日志（默认开启，零交互）。
        shell.maybe_flush_perf();
    }
    shell.flush_perf(true);
    Ok(())
}

/// TTC 集合内选 SC 字面的标签（Noto Sans CJK 每档字重含多语言字面；与思源黑体同源，裁定 N-40）。
const SC_TAG: Option<&str> = Some("SC");

/// 思源 SC OTF（在场优先）→ 系统 Noto CJK TTC（SC 字面）的某字重候选链。
fn weight_candidates(weight: &str) -> Vec<kanesumi_canvas::text::FontSource> {
    [
        (
            format!("/usr/local/share/fonts/s/SourceHanSansSC-{weight}.otf"),
            None,
        ),
        (
            format!("/usr/share/fonts/noto-cjk/NotoSansCJK-{weight}.ttc"),
            SC_TAG,
        ),
        (
            format!("/usr/share/fonts/opentype/noto/NotoSansCJK-{weight}.ttc"),
            SC_TAG,
        ),
    ]
    .into_iter()
    .map(|(path, collection_tag)| kanesumi_canvas::text::FontSource::new(path, collection_tag))
    .collect()
}

/// A3.1-r2：运行时字体链（**临时本地实现**——B 线落 `kanesumi-canvas::text::system_font_chain()`
/// 后替换为对该 API 的直调；调用点仅本文件，签名已冻结）。顺序 = 主字面 → Light/Medium/Bold
/// （主字面为 VF 时跳过静态字重）→ Arabic/Hebrew/Symbols2/DejaVu，只含在场路径。
/// 复用 regular_candidates/extra_sources 原逻辑逐字节一致，**不另造第二套链**。
fn system_font_chain() -> Vec<kanesumi_canvas::text::FontSource> {
    let mut chain = Vec::new();
    if let Some((primary, _)) = regular_candidates().into_iter().find(|(s, _)| s.path.exists()) {
        chain.push(primary.clone());
        chain.extend(extra_sources(&primary.path));
    }
    chain
}

/// 查找字体来源：KANESUMI_TEST_FONT 覆盖优先 → 运行时字体链主字面（chain[0]，即原
/// 「Ether 正体（思源黑体 / Noto CJK SC）→ CJK → 常见拉丁」回退链首个在场者）。
/// 主字面**只由字体链决定**，与 KANESUMI_FONT_INDEX / fonts-v1.idx 无关（A3.1-r2：
/// 索引顺序曾把主字面选成 Bold 的真机像素回归，真机无头 off/on diff=3703 已定位）。
/// 中文/日文/韩文须 CJK 字体（DejaVu/Liberation 无 CJK 字形，会渲染为方框）。
pub fn find_font_source() -> Option<kanesumi_canvas::text::FontSource> {
    use kanesumi_canvas::text::FontSource;
    if let Ok(p) = std::env::var("KANESUMI_TEST_FONT") {
        let p = std::path::PathBuf::from(p);
        if p.exists() {
            return Some(FontSource { path: p, collection_tag: None });
        }
    }
    // 走生产同款字体链（`system_font_chain` → 主字面 + 附加字面）；主字面即 chain[0]。
    let source = system_font_chain().into_iter().next()?;
    // 是否正体：与候选表逐条对照（表很小，且只在启动时走一次）。
    let canonical = regular_candidates()
        .into_iter()
        .any(|(s, ok)| ok && s.path == source.path);
    // 字体缺失回退：正体（思源 / Noto CJK）不在场时链会落到繁体、错字重或拉丁字面 ——
    // 界面「看起来正常」，中文却是方框 / 字形不对。严格模式下改成硬失败。
    crate::strict::require(canonical, || {
        format!(
            "主字体回退：正体（思源黑体 / Noto CJK SC）全部缺席，回退到 {}（CJK 可能渲染为方框）",
            source.path.display()
        )
    });
    Some(source)
}

/// 主字面候选（按优先级）：`bool` = 是否属于「正体」组（思源 / Noto CJK SC 的常规字重）。
///
/// 为什么标出来：回退组（繁体 / 错字重 / 拉丁）只保证「能跑」，不保证「画对」。
/// 生产里沿用旧行为（静默取第一个在场者），`KANESUMI_STRICT=1` 时据此判失败
/// （参 BEHAVIOR_CORPUS §一-2）。
fn regular_candidates() -> Vec<(kanesumi_canvas::text::FontSource, bool)> {
    // `true` = 正体；`false` = 只为「能跑」的回退字面。
    [
        // §112 可变字体优先：带 wght 轴，按请求字重（300 / 400 / 800）实例化；
        // 在场时静态字重字面不再加载（见 extra_sources）。
        ("/usr/local/share/fonts/s/NotoSansSC-VF.ttf", None),
        ("/usr/local/share/fonts/s/NotoSansCJK-VF.otf.ttc", SC_TAG),
        ("/usr/share/fonts/opentype/noto/NotoSansCJK-VF.otf.ttc", SC_TAG),
        ("/usr/share/fonts/noto-cjk/NotoSansCJK-VF.otf.ttc", SC_TAG),
        // Ether 正体字体：思源黑体 SC（合成器同款，SD §IX 唯一字体）。
        ("/usr/local/share/fonts/s/SourceHanSansSC-Regular.otf", None),
        // 系统 Noto CJK（与思源黑体同源；TTC 集合须选 SC 字面，否则静默落到 JP）。
        ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", SC_TAG),
        ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", SC_TAG),
        // 旧部署遗留的 TC Regular（繁体字形，仅保运行）。
        ("/usr/local/share/fonts/s/SourceHanSansTC_Regular.otf", None),
        ("/usr/local/share/fonts/s/SourceHanSansSC_Bold.otf", None),
        // 回退：拉丁（无中文，仅保运行）。
        (
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            None,
        ),
        ("/usr/share/fonts/TTF/DejaVuSans.ttf", None),
        (
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            None,
        ),
    ]
    .into_iter()
    // 正体组 = 思源 / Noto CJK 的常规字重（含可变字体）；TC 与 Bold 是「能跑」的替身。
    .map(|(path, collection_tag)| {
        let canonical = !path.contains("TC_Regular") && !path.contains("SC_Bold");
        (
            kanesumi_canvas::text::FontSource {
                path: std::path::PathBuf::from(path),
                collection_tag,
            },
            canonical,
        )
    })
    .collect()
}

/// 主字面之外的附加字面：Light / Medium / Bold（T7 字重）+ 脚本回退（阿拉伯 / 希伯来 / 符号）。
/// 缺整条候选链的字重记 warn（零交互诊断；该字重渲染时自动回落 Regular）。
/// 主字体为可变字体（文件名含 `-VF`）时跳过静态字重字面 —— 轴实例已覆盖全档，
/// 再加载数份 20 MB 的 TTC 只增常驻内存（参 Kanesumi R1）。
fn extra_sources(primary: &std::path::Path) -> Vec<kanesumi_canvas::text::FontSource> {
    use kanesumi_canvas::text::FontSource;
    let primary_canonical = primary.canonicalize().unwrap_or_else(|_| primary.to_path_buf());
    let mut out = Vec::new();
    let primary_is_vf = primary
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.contains("-VF"));
    if primary_is_vf {
        log::info!("主字体为可变字体（{}），跳过静态字重字面加载", primary.display());
    } else {
        for weight in ["Light", "Medium", "Bold"] {
            let Some(src) = weight_candidates(weight).into_iter().find(|s| s.path.exists())
            else {
                // 静默回退：缺字重 → 该字重画成 Regular，视觉上「有点不对」但没人知道为什么。
                crate::strict::require(false, || {
                    format!("字重 {weight} 字面缺失（思源 SC / Noto CJK 均不在场），将回落 Regular")
                });
                log::warn!("字重 {weight} 字面缺失（思源 SC / Noto CJK 均不在场），该字重将渲染为 Regular");
                continue;
            };
            out.push(src);
        }
    }
    for path in [
        "/usr/share/fonts/noto/NotoSansArabic-Regular.ttf",
        "/usr/share/fonts/noto/NotoSansHebrew-Regular.ttf",
        "/usr/share/fonts/noto/NotoSansSymbols2-Regular.ttf",
        "/usr/share/fonts/TTF/NotoSansSymbols2-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
    ] {
        let path = std::path::PathBuf::from(path);
        if path.exists() {
            out.push(FontSource { path, collection_tag: None });
        }
    }
    out.retain(|s| {
        s.path.canonicalize().unwrap_or_else(|_| s.path.clone()) != primary_canonical
    });
    out
}

/// 兼容包装：仅要主字面路径的调用方（ceyboard 等）。
pub fn find_font() -> Option<std::path::PathBuf> {
    find_font_source().map(|s| s.path)
}

/// 外壳状态：sctk 协议状态 + App + wgpu 渲染器。
// 注：以下字段保留以维持 Wayland 协议对象存活（Drop 即销毁表面/全局）：
// compositor_state / layer_shell / xdg_shell / window / layer_surface / role。
#[allow(dead_code)]
/// 单个 layer-shell 表面的共享状态：App、引擎、表面、输入、IME、SHM/dmabuf 输出。
/// 由 platform::run 创建；`Shell` 对 dmabuf 子模块（QueueHandle 类型）可见。
use smithay_client_toolkit::globals::GlobalData;

/// 选择区按 MIME 读完的结果：(请求 id, 种类, MIME, 字节 / 失败原因)。
/// 单独起名是为了让收发通道的字段可读（tp-b1b）。
type SelectionReadResult = (RequestId, SelectionKind, String, Result<Vec<u8>, String>);

/// 当前选择源登记：代次键 + 可回写的数据（tp-a8 §5.2）。
///
/// 为什么不能只存 `Option<数据>`：合成器在新 `set_selection` 之后才把**旧** source 的
/// `cancelled` 发来；若旧 source 的取消无条件清数据，紧接着的 `send` 就写出 0 字节。
/// 故每次写入登记新 source 的对象 id，只有 id 对得上的取消才允许清。
struct SelectionSource<K, D> {
    key: Option<K>,
    data: Option<D>,
}

impl<K, D> Default for SelectionSource<K, D> {
    fn default() -> Self {
        Self { key: None, data: None }
    }
}

impl<K: PartialEq, D> SelectionSource<K, D> {
    /// 登记一个新 source 及其数据（覆盖旧的；旧 source 之后的 `cancelled` 会被忽略）。
    fn set(&mut self, key: K, data: D) {
        self.key = Some(key);
        self.data = Some(data);
    }

    /// 当前可回写的数据（`send` / 去重比较用）。
    fn data(&self) -> Option<&D> {
        self.data.as_ref()
    }

    /// 被取消的是不是当前 source；是才清数据并返回 true。
    ///
    /// 返回值同时是「要不要把保活句柄也置空」的判据 —— 旧 source 的取消不得动新 source。
    fn cancelled(&mut self, key: &K) -> bool {
        if self.key.as_ref() == Some(key) {
            self.key = None;
            self.data = None;
            true
        } else {
            false
        }
    }
}

pub(crate) struct Shell {
    app: &'static mut dyn App,
    engine: TextEngine,
    role: EtherRole,

    registry_state: RegistryState,
    compositor_state: CompositorState,
    output_state: OutputState,
    seat_state: SeatState,
    layer_shell: Option<LayerShell>,
    xdg_shell: Option<XdgShell>,

    surface: wl_surface::WlSurface,
    window: Option<Window>,
    layer_surface: Option<LayerSurface>,
    /// xdg-foreign 导出对象（tp-b6b）：`handle` 事件到达后写进平台服务的门户父窗口。
    /// 必须保活 —— 导出对象 drop 即撤销导出，门户就解不出父窗口了。
    #[allow(dead_code)]
    xdg_exported: Option<ZxdgExportedV2>,
    pointer: Option<wl_pointer::WlPointer>,
    keyboard: Option<wl_keyboard::WlKeyboard>,
    /// wl_touch 对象（tp-b5）。按 seat 能力惰性创建；只为「主表面」路由触点。
    touch: Option<wl_touch::WlTouch>,
    /// 正在主表面上按住的触点 id 与最近内容坐标（`up` / `motion` 不带表面坐标，
    /// 可据此过滤浮层触点、并为 `up` 还原最后位置）。
    touch_points: Vec<(i32, Point)>,

    /// xdg-shell 直出渲染器（present 路径）。layer-shell 角色为 None（走 CPU）。
    renderer: Option<SurfaceRenderer>,
    /// layer-shell CPU 光栅化器（Scene → SHM 像素，零 GPU 同步点）。
    /// 参 TOPBAR_RENDER_REFACTOR §4.1 / cpu_raster.rs。
    cpu: Option<CpuRenderer>,

    // ── GPU 上下文（G1：进程内共享一份 wgpu device/queue）─────
    /// 进程共享 wgpu 上下文（主表面 / 各浮层共用）。惰性创建；`gpu_failed` 后不再尝试。
    gpu: Option<Arc<GpuContext>>,
    /// wgpu 初始化是否已永久失败（不再重试，一律回落 CPU）。
    gpu_failed: bool,
    /// kill-switch 快照（`~/.config/ether/gpu-off` 或 `KANESUMI_GPU=0`）→ 一律 CPU。
    gpu_kill: bool,

    /// 主表面脏标记（I-3：输入 / 定时器 / 动画 / 尺寸变化显式置位，commit 后清除）。
    /// frame 回调仅作 vsync 提示（置位 dirty），不驱动渲染（I-2）。
    dirty: bool,
    /// 各浮层表面脏标记（与 `floating` 等长）。
    floating_dirty: Vec<bool>,
    /// 浮层下一帧须整幅（新建 / 重新显示）。参 `render_floating_frame` 局部光栅。
    floating_full: Vec<bool>,
    /// 浮层上一帧光栅的物理尺寸（变了 → 整幅）。
    floating_raster_size: Vec<Option<(u32, u32)>>,
    /// 上一迭代各浮层可见性（翻转检测 → 置脏）。
    floating_visible_cache: Vec<bool>,

    /// 主表面光栅化缩放。布局仍使用逻辑像素；支持 1.25 / 1.5 等分数比例。
    scale: f32,
    _fractional_scale_manager: Option<WpFractionalScaleManagerV1>,
    _fractional_scale: Option<WpFractionalScaleV1>,
    viewport: Option<WpViewport>,
    /// 分数倍率来源的最近值（1/120 精度）；有 viewporter 时它压过整数通告。
    fractional_hint: Option<f32>,
    /// 整数倍率来源的最近值：`wl_surface.preferred_buffer_scale`（wl_compositor v6），
    /// 或 sctk 由 `wl_output.scale` + `wl_surface.enter` 合成的同一通道。
    buffer_hint: Option<f32>,
    /// 逻辑尺寸（configure 后有效）。
    width: f32,
    height: f32,
    configured: bool,
    running: bool,
    /// 已请求主表面 frame callback 但尚未到达（去重，避免一帧多请求）。
    frame_pending: bool,
    /// wp_presentation 全局对象（合成器提供 → Some；F1/F3 时钟采样）。
    presentation: Option<wp_presentation::WpPresentation>,
    /// 客户端呈现帧时钟（F3：按 wp_presentation 回执 / frame 回调预测下一次呈现）。
    frame_clock: FrameClock,
    /// 主表面出帧节流状态机（F3：一个回调一帧 / 100ms 超时防冻结）。
    main_throttle: PacingThrottle,
    /// 各浮层表面出帧节流状态机（与 `floating` 等长）。
    floating_throttle: Vec<PacingThrottle>,
    /// 输入按帧合并队列（移动 / 滚动合并，出帧前一次性交付）。
    coalescer: InputCoalescer,
    pointer_pos: (f32, f32),
    /// 指针设备类型。Wayland `wl_pointer` 不区分鼠标 / 笔（笔按鼠标报），触摸走 `wl_touch`。
    pointer_kind: crate::reveal::PointerKind,
    /// Reveal 光状态机：指针 / 类型 / 按下 / 失活 / 透明效果都是外壳输入。
    /// 指针移动只改这里，**不改 Scene**（任务书 §三-1）。
    reveal: crate::reveal::RevealMachine,
    /// 上一帧的光输入：损伤 =（旧光圈 ∪ 新光圈）∩ Reveal 矩形。
    reveal_prev: kanesumi_canvas::RevealLight,
    /// 窗口激活态（xdg configure `is_activated`）：失活关光。
    window_active: bool,
    /// 透明效果是否开启（R0 §七：关闭则无光）。当前来源 `KANESUMI_TRANSPARENCY=off`。
    transparency_enabled: bool,
    /// 当前按下的指针键数（S1 输入门控：按键期间 Move 恒置脏，拖拽/滑动逐帧回馈）。
    pointer_buttons: u32,
    /// S4 局部损坏矩形（本帧 CPU 光栅只重绘该区，其余像素保留上帧；None = 全量）。
    /// 由菜单悬停 / App::damage_hint 累积，`render_and_commit` 消费后清除。
    pending_damage: Option<Rect>,
    /// App 新声明的主表面不透明区域（内容坐标）。`Some(None)` = 显式撤销。
    /// 外层 None = 本帧没有新声明。
    pending_opaque_region: Option<Option<Rect>>,
    /// 上一次真正下发给协议的声明（避免每帧重建同一个 `wl_region`）。
    applied_opaque_region: Option<Option<Rect>>,
    /// 双击检测器（Press 判定 → 追加 `InputEvent::DoubleClick`）。
    click_tracker: crate::app::ClickTracker,
    /// 右键菜单状态机（harness 接管右键路由，参 CONTEXT_MENU_SPEC §Ⅵ.2）。
    /// 主表面右键（释放时取内容）→ 树弹层承载优先，旧 App 退回 `ContextMenuState`
    /// 叠加渲染；点选 → `App::on_context_command`。
    ctx_menu: crate::context_menu::ContextMenuState,

    // ── IME（zwp_text_input_v3，参 IME_WIRING_PLAN 阶段 D） ─────
    /// text-input manager 全局（合成器未提供 → None，App 降级走裸 KeyPressed）。
    text_input_manager: Option<ZwpTextInputManagerV3>,
    /// per-seat text-input 对象。
    text_input: Option<ZwpTextInputV3>,
    /// 上次发送的 enable 状态（reconcile 幂等判定）。
    ime_enabled: bool,
    /// wl_keyboard / text-input enter 标记：表面是否持键盘焦点。
    ime_focus_surface: bool,
    /// 当前持键盘焦点的浮层；None 表示主表面。
    keyboard_floating: Option<usize>,
    /// 合并同批次的 Wayland 键盘 leave / enter；本进程表面之间切换不关闭菜单。
    pending_keyboard_focus_loss: bool,
    /// 最近获焦的弹层。主动销毁后到达的 leave 由关闭路径结算。
    keyboard_popup: Option<u64>,
    /// 单调 commit 计数；done 匹配决定上下文回灌，文字不因 serial 不匹配而丢弃。
    commit_serial: u32,
    /// done 到达前累积的事件批。
    pending_ime: PendingImeBatch,
    /// stale done 后延迟上下文回灌，匹配 done 或使能翻转后恢复。
    ime_reconcile_gate: ImeReconcileGate,
    /// 上次发送的 IME 上下文缓存（无变化不重发，避免每帧灌上下文 + commit 抖动）。
    ime_context_cache: Option<ImeContext>,

    // ── IME 引擎宿主（zwp_input_method_v2，Ceyboard 作为引擎）。参 CEYBOARD_SPEC §Ⅴ ─────
    /// input-method manager 全局（合成器提供 + App 声明引擎宿主 → Some）。
    input_method_manager: Option<ZwpInputMethodManagerV2>,
    /// per-seat input-method 对象（引擎侧）。
    input_method: Option<ZwpInputMethodV2>,
    /// grab_keyboard 返回的键盘 grab（接收合成器转发的按键）。
    im_keyboard_grab: Option<ZwpInputMethodKeyboardGrabV2>,
    /// 引擎是否激活（activate 后 true；此时按键进引擎）。
    im_active: bool,
    /// done 事件计数（serial = 已收到的 done 数；commit 时回传）。
    im_done_serial: u32,
    /// xkbcommon keymap 状态（keymap 事件建立，key 事件语义化）。
    im_xkb: Option<ImXkb>,
    /// 上次发送的 preedit（幂等：无变化不重发 set_preedit_string）。
    im_preedit_cache: Option<String>,
    /// 引擎键盘的修饰键状态（grab modifiers 事件维护，注入 ime_engine_key）。
    im_modifiers: Modifiers,
    /// 焦点文本字段周边文本（`ImEvent::SurroundingText` 缓存，退格字符边界用）。
    /// `(text, cursor, anchor)` 字节偏移。
    im_surrounding: Option<(String, u32, u32)>,
    /// 候选窗 popup surface（引擎激活时创建，deactivate 释放）。
    im_popup: Option<ImPopupSurface>,
    /// 候选窗内容脏标记（key 事件置位；refresh 消费后清除）。避免每帧 SHM 提交闪烁。
    im_popup_dirty: bool,
    /// 虚拟键盘 manager 全局（重放未消费按键给焦点客户端）。
    vk_manager: Option<ZwpVirtualKeyboardManagerV1>,
    /// per-seat 虚拟键盘对象。
    virtual_keyboard: Option<ZwpVirtualKeyboardV1>,
    /// 重放按键时间戳（单调递增）。
    im_key_time: u32,

    /// 当前修饰键状态（`update_modifiers` 维护，注入每个输入事件）。
    modifiers: Modifiers,
    /// Wayland 连接（延迟渲染器初始化用：首 configure 后才创建 wgpu surface）。
    conn: Connection,
    /// App 请求但尚未被 configure 确认的动态高度（layer-shell 展开用）。
    pending_height: Option<f32>,
    /// 浮层表面（独立 layer-shell，透明底控件浮层）。
    floating: Vec<FloatingSurface>,
    /// 全局应用菜单句柄（运行时更新：勾选 / 结构）。None = 未启用。
    appmenu: Option<AppMenuHandle>,
    /// 全局菜单命令接收端（服务线程推送点击 id）。
    appmenu_rx: Option<std::sync::mpsc::Receiver<i32>>,
    /// 首帧诊断日志是否已输出。
    diag_logged: bool,
    /// 上次诊断输出的光栅倍率（倍率变化后重新输出一行，热切换可读）。
    diag_scale: f32,
    /// 诊断是否已见过首次 configure（首帧常发生在 configure 之前，尺寸是初始窗口值）。
    diag_configured: bool,
    /// 渲染帧计数（诊断：验证静止唤醒是否重启渲染）。
    frame_count: u64,
    /// CSD 策略（`KANESUMI_CSD`）；默认 Auto，按合成器 configure 决定。
    csd_policy: chrome::CsdPolicy,
    /// 最近一次 configure 报的装饰模式（诊断与 CSD 状态机输入）。
    decoration_mode: Option<DecorationMode>,
    /// 最近一次应用的外观包；运行中换包（dg-4 设置页）时与它比较。
    appearance: AppearancePack,
    /// 最近一次推送的图标来源（进程级全局，只在变化时重设）。
    icon_source: IconSource,
    /// 最近一次 configure 的外框输入；两次 configure 之间换包时按它重排。
    last_chrome_configure: Option<(Size, bool, bool, bool, bool)>,
    /// 最近一次回报给应用的系统标题栏覆盖区（tb-1，值变了才回调）。
    last_title_bar_insets: Option<crate::app::TitleBarInsets>,
    /// 自绘外框状态（服务端装饰时 None）。
    chrome: Option<csd::ChromeState>,
    /// 本窗口的服务端标题栏延伸状态（有全局且应用声明意图时 Some）。
    server_titlebar: Option<titlebar::ServerTitlebar>,
    /// 窗口属性 / 状态事件的去重快照（M2）。
    window_sync: crate::window_state::WindowSync,
    /// 最近一次下发的指针形状（只在变化时调 set_shape）。
    last_cursor: CursorKind,
    /// wp-cursor-shape 管理器和 per-pointer 设备（协议缺失 → None，光标保持默认）。
    cursor_shape_manager: Option<WpCursorShapeManagerV1>,
    cursor_shape_device: Option<WpCursorShapeDeviceV1>,
    /// 最近一次 pointer enter 的 serial（set_shape 必须带它）。
    last_enter_serial: Option<u32>,

    // ── 系统剪贴板（P1 / tp-b1）──
    data_device_manager: Option<DataDeviceManagerState>,
    data_device: Option<DataDevice>,
    clipboard_text: Option<String>,
    clipboard_tx: std::sync::mpsc::Sender<String>,
    clipboard_rx: std::sync::mpsc::Receiver<String>,
    /// 当前持有的选择源（必须存活，否则剪贴板立即失效）。
    copy_source: Option<CopyPasteSource>,
    /// 本进程写入剪贴板的多格式数据 + 当前 source 的 id（只有当前源取消才清，tp-a8 §5.2）。
    copy_owner: SelectionSource<ObjectId, crate::clipboard::ClipboardData>,

    // ── 主选区（Linux 中键粘贴，P1 / tp-b1）──
    primary_manager: Option<ZwpPrimarySelectionDeviceManagerV1>,
    primary_device: Option<ZwpPrimarySelectionDeviceV1>,
    primary_offer: Option<ZwpPrimarySelectionOfferV1>,
    primary_mimes: Vec<String>,
    primary_text: Option<String>,
    primary_tx: std::sync::mpsc::Sender<String>,
    primary_rx: std::sync::mpsc::Receiver<String>,
    primary_source: Option<ZwpPrimarySelectionSourceV1>,
    /// 主选区的数据 + 当前 source 的 id（与剪贴板同款，tp-a8 §5.2）。
    primary_owner: SelectionSource<ObjectId, crate::clipboard::ClipboardData>,

    // ── 选择区按 MIME 读（tp-b1b）：平台请求 → 本侧读 → 事件回来 ──
    /// 平台服务（`Platform::read_selection`）经全局读取实现投进来的请求。
    selection_req_rx: std::sync::mpsc::Receiver<(RequestId, SelectionKind, String)>,
    /// 后台线程读完的字节；下一帧交给 App（App 不是 Send）。
    selection_data_tx: std::sync::mpsc::Sender<SelectionReadResult>,
    selection_data_rx: std::sync::mpsc::Receiver<SelectionReadResult>,

    // ── 拖放（tp-b2）──
    dnd_source: Option<DragSource>,
    dnd_payload: std::collections::HashMap<String, Vec<u8>>,
    dnd_tx: std::sync::mpsc::Sender<(String, Vec<u8>)>,
    dnd_rx: std::sync::mpsc::Receiver<(String, Vec<u8>)>,
    /// 当前拖入的 MIME / 位置（enter 时记，drop 时用）。
    dnd_mimes: Vec<String>,
    dnd_pos: kanesumi_core::Point,
    /// 本次拖入落在哪个表面（主 / 浮层）；enter 时定，motion / drop / leave 沿用。
    dnd_target: Option<DndTarget>,
    /// 放下后读回数据要投给谁（异步读回时 `dnd_target` 可能已被 leave 清掉）。
    dnd_data_target: Option<DndTarget>,
    /// 合成器 / 源最终选定的动作（Ask 协商后经 `selected_action` 到达）。
    dnd_selected_action: kanesumi_element::DndActions,
    /// Ask 已交给应用决定的结果（一次拖入只问一次；之后仍报 ASK 的控件沿用此值）。
    dnd_ask_decided: Option<kanesumi_element::DndActions>,
    /// 本次拖出允许的动作（源端收到 `ask` 时据此给缺省决定）。
    dnd_offered: kanesumi_element::DndActions,
    /// 拖动图标表面（drop 之后仍有作用，直到 `dnd_finished` / `cancelled`）。
    dnd_icon: Option<DndIconSurface>,
    /// drop 后等异步读回：读回前收到 leave 也不能清接收目标。
    dnd_drop_pending: bool,

    // ── 应用生命周期（tp-b5）──
    lifecycle: Option<kanesumi_platform::app::lifecycle::LifecycleHandle>,
    /// 启动时读到、待首帧提交后使用的激活令牌。
    activation_token: Option<String>,
    activation_done: bool,
    xdg_activation: Option<XdgActivationV1>,
    /// 应用主动申请令牌（tp-b5b）：请求对象 + 异步完成的令牌。
    token_request: Option<XdgActivationTokenV1>,
    token_out: Option<String>,

    // ── 帧耗时自记录（默认开启；每 10s 追加一行持久日志）参 crate::perf ─────
    /// 主表面三段耗时（render_into / raster / commit）环形样本。
    perf_main: crate::perf::SurfacePerf,
    /// 各浮层表面三段耗时（与 `floating` 等长）。
    perf_floating: Vec<crate::perf::SurfacePerf>,
    /// 候选窗 popup 耗时样本（C2：perf 日志补齐）。
    perf_im_popup: crate::perf::SurfacePerf,
    /// 子弹层（控制面板 / 菜单）耗时样本（C2：perf 日志补齐）。
    perf_popup: crate::perf::SurfacePerf,
    /// pf-5：GPU 样本 → 逐帧 `gpu=` 的配对队列（主表面 / 各浮层 / 候选窗）。
    /// 回读滞后 `TIMESTAMP_LAG` 帧，队列保证一帧最多写一枚、多枚不丢。参 `crate::perf`。
    gpu_log_main: crate::perf::GpuSampleQueue,
    gpu_log_floating: Vec<crate::perf::GpuSampleQueue>,
    gpu_log_im_popup: crate::perf::GpuSampleQueue,
    /// 下次写 perf 日志的时刻（挂钟节流）。
    perf_flush_at: Instant,
    /// 进程名（日志行首）。
    perf_proc: String,
    /// 进程启动自证行（msaa / gpu 计时）是否已写 —— perf 日志首行只写一次。
    perf_header_done: bool,
    /// dk3-perf：自上次出帧以来是否新建了表面 / 渲染器（弹层 / 浮层）。
    /// 尖峰日志里的 `new_surface=1` 用来区分「稳态慢」与「建表面那一下」。
    surface_created: bool,
    /// dk3-perf：合成图层子表面（Dock / Launcher 背板等真实内容所在）的分段耗时，
    /// 按 `LayerId` 归集。这些内容由 CpuRenderer 光栅后提交，不计入父表面的 perf 行，
    /// 不单独统计就会把「Dock 内容重画」误归到父表面上。
    perf_layers: std::collections::HashMap<u32, crate::perf::SurfacePerf>,

    // ── 能力（tp-a6）─────
    /// 启动时汇总一次的 Wayland 能力；`ether` 决定读不读 Ether 配置。
    caps: crate::capabilities::Capabilities,

    // ── 系统主题（Chorus）─────
    /// 当前生效的系统主题。外壳拥有并在启动 / 配置变更时推给 App（`App::set_theme`）。
    system_theme: MetroTheme,
    /// `theme.toml` 的 mtime 指纹 —— 变化才重载，避免每帧读盘。
    theme_fingerprint: Option<std::time::SystemTime>,
    /// 下次主题变更检测的时刻（节流 stat 调用；空闲唤醒的候选点之一）。
    next_theme_check: Instant,

    // ── 交互数值（`~/.config/ether/input.toml`，正典 §Ⅰ.2）─────
    /// 当前生效的交互设置（双击时长 / 滚轮行数 / 提示延迟）。
    interaction: kanesumi_core::InteractionSettings,
    /// `input.toml` 的 mtime 指纹 —— 变化才重载（与主题同一节流点）。
    interaction_fingerprint: Option<std::time::SystemTime>,

    // ── 输出缓冲（SHM 回退 + dmabuf 直通；主表面 / 各浮层 / IME 候选窗各一份）─────
    /// wl_shm 全局（dmabuf 不可用时的回退；合成器未提供 → None）。
    shm: Option<wl_shm::WlShm>,
    /// 主表面输出（layer-shell CPU 角色 / xdg 角色闲置）。
    main_out: SurfaceOutput,
    /// 各浮层表面的输出缓冲（与 `floating` 等长）。
    floating_out: Vec<SurfaceOutput>,
    /// 上次 update 的时刻（合成器时钟：dt 限幅防卡顿后跳变，§4.1 不变量 2）。
    last_update: Instant,
    /// 主表面 Scene 复用缓冲（egui PaintList）：每帧 `render_into` 就地清空重建，
    /// 复用 Vec 容量，避免每帧 `Scene::default()` + push 重分配。
    scene_buf: Scene,

    // ── dmabuf 直通（所有 CPU 光栅化表面默认走直通，SHM 为回退）─────
    /// 客户端 dmabuf 全局（合成器提供 → Some）。参 linux-dmabuf 协议。
    dmabuf: DmabufState,
    /// dmabuf 直通是否可用（合成器提供 global + 未 `ETHER_DMABUF=0` + gbm 探测通过）。
    /// 默认**开**；`ETHER_DMABUF=0` 可强制回退 SHM（保底）。参 LINUX_DMABUF_PLAN §4 M6。
    dmabuf_allowed: bool,
    /// 合成器 `zwp_linux_dmabuf_feedback_v1` 快照（主设备 + 格式表）—— 浮层/popup 后建时补灌。
    dmabuf_feedback: Option<(libc::dev_t, Vec<(u32, u64)>)>,
    /// 进程级共享 gbm device 句柄（所有表面 clone 同一个 → 只开一次 DRM fd/Mesa screen）。
    dmabuf_device: crate::dmabuf::DmabufDevice,
    /// feedback 协议对象（保活：drop 即销毁对象，后续 done/格式事件不再到达）。
    #[allow(dead_code)]
    dmabuf_feedback_obj: Option<
        wayland_protocols::wp::linux_dmabuf::zv1::client::zwp_linux_dmabuf_feedback_v1::ZwpLinuxDmabufFeedbackV1,
    >,

    // ── 子弹层（xdg_popup）。参 platform/popups.rs ─────
    /// 已开出的子弹层（自底向上）。
    popups: Vec<popups::HostedPopup>,
    /// 合成图层（G3-b）：子表面 + ether_visual_v1。参 platform/layers.rs。
    comp: layers::Composition,
    /// App 接受了子弹层（enable_popups 返回 true）。
    popups_enabled: bool,
    /// 上次告知 App 的放置区（变化才重发）。
    popup_bounds_sent: Option<Rect>,
    /// 当前 seat（xdg_popup.grab 需要）。
    seat: Option<wl_seat::WlSeat>,
    /// 最近一次输入事件 serial（指针按下 / 按键）—— grab 必须带触发它的输入 serial。
    last_input_serial: Option<u32>,

    // ── 客户端按键重复（参任务 k-key-repeat、crate::key_repeat）─────
    /// 主键盘（wl_keyboard 路径）重复调度器：外壳按 `repeat_info` 自行发重复按下。
    key_repeat: crate::key_repeat::KeyRepeat,
    /// 当前重复键的逻辑键（poll 命中时发它）。
    repeat_logical: Key,
    /// 首次按下时 xkb 产生的多标量可读文本（如组合序列）；重复时一并重放，
    /// 保证「首次与重复走同一路径、完整可读文本不丢」（任务 k-key-repeat 缺陷 3）。
    repeat_text: Option<String>,
    /// 单调时钟基准（重复调度用秒数；与 `Instant` 同轴换算）。
    clock_base: Instant,
    /// 主键盘 xkb keymap（`update_keymap` 建立）——按 `key_repeats` 判定可重复键
    /// （修饰键 / 锁定键不重复）。缺失时回退修饰键黑名单。
    xkb_keymap: Option<xkbcommon::xkb::Keymap>,
    /// 引擎抓取键盘下发的重复参数（Ceyboard 消费键自重复）。
    im_repeat: crate::key_repeat::RepeatConfig,
    /// 引擎路径的重复调度器：Ceyboard 消费键的客户端重复（抓取键盘无独立 wl_keyboard）。
    im_key_repeat: crate::key_repeat::KeyRepeat,
    /// 当前引擎重复键（逻辑键 + 修饰键），poll 命中时重投给引擎。
    im_repeat_logical: Key,
    im_repeat_mods: Modifiers,
    /// 已转发给焦点客户端（虚拟键盘）但尚未收到物理松开的原始 keycode 集合 ——
    /// 松开时补发 release，使目标应用按自身重复连发（转发路径不合成第二层重复）。
    forwarded_keys: std::collections::HashSet<u32>,
}

/// 单个表面的输出缓冲：SHM 双缓冲（回退）+ dmabuf 双缓冲（直通）+ 模式决策。
/// 主表面 / 各浮层 / IME 候选窗各一份 —— 直通覆盖**所有 CPU 光栅化表面**（2026-09-18）。
/// 提交优先 dmabuf；不可用/失败则回退 SHM，**绝不丢帧**。
struct SurfaceOutput {
    shm: ShmBuffers,
    dmabuf: crate::dmabuf::DmabufBuffers,
    /// 是否允许尝试 dmabuf（进程级门控：合成器 global + `ETHER_DMABUF!=0` + gbm 探测）。
    allow: bool,
    /// 材质层的损伤涵盖整个前景；已确认清零的新槽可局部首写。
    sparse_clear: bool,
    last_upload_bytes: u64,
}

impl SurfaceOutput {
    /// `device` 为**进程共享**句柄（所有表面共用一个 gbm device，避免每表面一次 Mesa screen）。
    /// 探测证明可用的组合随共享 device 传递，后建的浮层/popup 表面自动继承。
    fn new(allow: bool, device: crate::dmabuf::DmabufDevice) -> Self {
        let recipe = device.recipe();
        let mut dmabuf = crate::dmabuf::DmabufBuffers::default();
        dmabuf.set_device(device);
        dmabuf.set_probe_recipe(recipe);
        Self {
            shm: ShmBuffers::default(),
            dmabuf,
            allow,
            sparse_clear: false,
            last_upload_bytes: 0,
        }
    }

    /// 灌合成器 feedback（主设备 + 格式表）；后建的表面用 `set_feedback` 补上。
    fn set_feedback(&mut self, main_device: libc::dev_t, formats: &[(u32, u64)]) {
        self.dmabuf.set_feedback(main_device, formats.to_vec());
    }

    /// 提交一帧：dmabuf 优先，失败回退 SHM。返回是否真的提交了（两槽都在合成器手里 → 跳过，false）。
    /// 每帧重画的表面下一帧自然补上；只交一次内容的图层须据此登记待补交（参 platform/layers.rs）。
    #[allow(clippy::too_many_arguments)]
    fn commit(
        &mut self,
        qh: &QueueHandle<Shell>,
        shm: Option<&wl_shm::WlShm>,
        dmabuf_state: &DmabufState,
        surface: &wl_surface::WlSurface,
        width: u32,
        height: u32,
        rgba: &[u8],
        scale: f32,
        damage: Option<kanesumi_core::Rect>,
    ) -> bool {
        use crate::dmabuf::CommitOutcome;
        self.last_upload_bytes = 0;
        if self.allow {
            match self
                .dmabuf
                .commit(qh, surface, dmabuf_state, width, height, rgba, scale, (damage, self.sparse_clear))
            {
                CommitOutcome::Committed => {
                    self.last_upload_bytes = self.dmabuf.last_upload_bytes;
                    return true;
                }
                CommitOutcome::Skipped => return false,
                CommitOutcome::Unavailable => {
                    // 单表面失败 → 该表面永久回退 SHM（其它表面不受影响）。
                    self.allow = false;
                    log::warn!("dmabuf 直通在该表面不可用 → 回退 SHM（不丢帧）");
                }
            }
        }
        match shm {
            Some(shm) => {
                let committed = commit_shm_buffers(shm, qh, surface, &mut self.shm, width, height, rgba, scale, (damage, self.sparse_clear));
                self.last_upload_bytes = self.shm.last_upload_bytes;
                committed
            }
            None => false,
        }
    }

    /// 只走 SHM 提交（xdg 的 CPU 回退用）。与 `commit` 的区别是**不尝试 dmabuf**：
    /// 2026-11-30 KDE 实测，CPU 写 dmabuf 的 xdg 窗口收不到 frame callback，主循环每
    /// 100 ms 兜底一次（约 10 fps）；tp-a5 的契约本来就是「CPU 光栅 + `commit_shm_buffers`」，
    /// 故 xdg 回退固定 SHM。layer 表面仍走 `commit` 的 dmabuf 快路径。
    fn commit_shm(
        &mut self,
        qh: &QueueHandle<Shell>,
        shm: Option<&wl_shm::WlShm>,
        surface: &wl_surface::WlSurface,
        width: u32,
        height: u32,
        rgba: &[u8],
        scale: f32,
        damage: Option<kanesumi_core::Rect>,
    ) -> bool {
        let Some(shm) = shm else { return false };
        let committed = commit_shm_buffers(
            shm,
            qh,
            surface,
            &mut self.shm,
            width,
            height,
            rgba,
            scale,
            (damage, self.sparse_clear),
        );
        self.last_upload_bytes = self.shm.last_upload_bytes;
        committed
    }

    /// `wl_buffer.release` → 标记对应槽位可复用（SHM 与 dmabuf 槽都要认）。
    fn mark_released(&mut self, buffer: &wl_buffer::WlBuffer) -> bool {
        self.shm.mark_released(buffer) || self.dmabuf.mark_released(buffer)
    }
}

/// 单个 layer-shell 表面的 SHM 缓冲（双缓冲；尺寸变化时重建 pool/buffer）。
/// SHM 缓冲状态（主表面 + 各浮层各一份）。
/// ⚠ 双缓冲：smithay 对单缓冲客户端不发 wl_buffer.release（只在 buffer 被替换时
///   释放），单缓冲复用会导致 in_flight 永不复位 → 提交一帧后冻结。双缓冲交替
///   提交不同 buffer，触发 release，动画/悬停才能持续刷新。
pub(super) struct ShmBuffers {
    pool: Option<wl_shm_pool::WlShmPool>,
    mmap: Option<memmap2::MmapMut>,
    width: u32,
    height: u32,
    /// 两个槽位的 buffer（同一 pool 的两半）。
    buffers: [Option<wl_buffer::WlBuffer>; 2],
    /// 每个槽位是否已 attach 且未收到 release。
    in_flight: [bool; 2],
    /// 下一个使用的槽位索引。
    next: usize,
    /// 槽位内容是否不可用（pool 新建/重建）→ 下次写入必须全量（否则零填充区域透明）。
    needs_full: [bool; 2],
    /// 槽位自上次写入后累积的局部损伤（物理像素）—— 该槽未写期间其它区域变化过，
    /// 下次写该槽须一并回补（buffer-age 语义，参 compositor render/damage.rs）。
    partial: [Option<Rect>; 2],
    /// 仅新建且从未写过的槽可依赖内核的零填充，不把过期槽误认为透明。
    untouched: [bool; 2],
    last_upload_bytes: u64,
}

impl ShmBuffers {
    /// `wl_buffer.release` → 标记对应槽位可复用。返回是否命中。
    fn mark_released(&mut self, buffer: &wl_buffer::WlBuffer) -> bool {
        for (i, b) in self.buffers.iter().enumerate() {
            if b.as_ref() == Some(buffer) {
                self.in_flight[i] = false;
                return true;
            }
        }
        false
    }
}

/// IME 引擎宿主的 xkbcommon 状态 —— 把 grab keymap 的 keycode 语义化为 keysym/utf8。
/// 参 CEYBOARD_SPEC §Ⅴ（合成器把按键转发给 IME，IME 据此生成 preedit/commit）。
struct ImXkb {
    /// 保持 keymap 存活（State 引用它，drop 顺序在 state 之后）。
    #[allow(dead_code)]
    keymap: xkbcommon::xkb::Keymap,
    state: xkbcommon::xkb::State,
}

impl ImXkb {
    fn from_keymap(fd: std::os::fd::OwnedFd, size: usize) -> Result<Self, String> {
        let context = xkbcommon::xkb::Context::new(xkbcommon::xkb::CONTEXT_NO_FLAGS);
        // `fd` / `size` 直接取自合成器 `zwp_input_method_keyboard_grab_v2::keymap` 事件：
        // wl_keyboard 协议契约保证 fd 是只读 mmap 用的临时文件、size 是含结尾 NUL 的
        // 字节数。`new_from_fd` 内部按 `size` 做 `map_copy_read_only`，fd 长度不足返回
        // `Err` 而非越界读；`fd` 由本函数按值接管，映射生命周期归 keymap 所有。
        // SAFETY: 满足 `new_from_fd` 的「fd 有效 + mmap 安全前提」，见上方四行。
        let keymap = unsafe {
            xkbcommon::xkb::Keymap::new_from_fd(
                &context,
                fd,
                size,
                xkbcommon::xkb::KEYMAP_FORMAT_TEXT_V1,
                xkbcommon::xkb::KEYMAP_COMPILE_NO_FLAGS,
            )
        }
        .map_err(|e| format!("keymap mmap 失败：{e}"))?
        .ok_or_else(|| "keymap 编译失败".to_string())?;
        let state = xkbcommon::xkb::State::new(&keymap);
        Ok(Self { keymap, state })
    }

    /// keycode → (keysym raw, utf8 文本)。
    fn keycode_to_sym(&self, keycode: u32) -> (u32, Option<String>) {
        let key = xkeysym::KeyCode::new(keycode + 8);
        let sym: xkeysym::Keysym = self.state.key_get_one_sym(key);
        let utf8 = self.state.key_get_utf8(key);
        let utf8 = utf8.trim_matches('\0');
        let utf8 = if utf8.is_empty() { None } else { Some(utf8.to_string()) };
        (sym.raw(), utf8)
    }

    fn update_mask(&mut self, depressed: u32, latched: u32, locked: u32, group: u32) {
        let _ = self.state.update_mask(depressed, latched, locked, 0, 0, group);
    }

    /// 该 keycode 是否可重复（xkb `key_repeats`；修饰键 / 锁定键不重复）。
    fn key_repeats(&self, keycode: u32) -> bool {
        self.keymap
            .key_repeats(xkbcommon::xkb::Keycode::new(keycode + 8))
    }
}

/// IME 候选窗 popup surface（`zwp_input_popup_surface_v2`）。合成器渲染到 Layer 6
/// Overlay 并跟随光标（Section 1 `collect_im_popup_draws`）。参 CEYBOARD_SPEC §Ⅱ/§Ⅴ。
struct ImPopupSurface {
    surface: wl_surface::WlSurface,
    /// popup surface 对象（角色标记，保持存活）。
    #[allow(dead_code)]
    popup: wayland_protocols_misc::zwp_input_method_v2::client::zwp_input_popup_surface_v2::ZwpInputPopupSurfaceV2,
    /// CPU 光栅化器（popup surface 走 SHM/dmabuf 提交；resize 复用，不重建）。与 `renderer` 二选一。
    cpu: Option<CpuRenderer>,
    /// wgpu 光栅化器（C2 一张画布：候选窗走 GPU 直出）。与 `cpu` 二选一。
    renderer: Option<SurfaceRenderer>,
    /// 输出缓冲（dmabuf 直通优先，SHM 回退）。
    out: SurfaceOutput,
    width: f32,
    height: f32,
}

impl Default for ShmBuffers {
    fn default() -> Self {
        Self {
            pool: None,
            mmap: None,
            width: 0,
            height: 0,
            buffers: [None, None],
            in_flight: [false, false],
            next: 0,
            needs_full: [true, true],
            partial: [None, None],
            untouched: [false, false],
            last_upload_bytes: 0,
        }
    }
}

/// 拖入落点（tp-b2b）：主表面或某个浮层表面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DndTarget {
    Main,
    Floating(usize),
}

/// 拖出跟手小图表面（tp-b2b）。
///
/// 协议要求图标表面在拖动期间存活；内容只在启动时交一次（静态小图，不逐帧重画）。
struct DndIconSurface {
    surface: wl_surface::WlSurface,
    /// 缓冲必须保活到合成器释放；拖动结束后随表面一起销毁。
    _out: ShmBuffers,
}

impl Drop for DndIconSurface {
    fn drop(&mut self) {
        self.surface.destroy();
    }
}

/// 浮层表面 —— 独立 wl_surface + layer-shell + CPU 光栅化（透明底）。
/// 内容由 `App::render_floating(idx)` 提供；输入按指针所在表面路由到 `floating_input`。
struct FloatingSurface {    surface: wl_surface::WlSurface,
    layer_surface: LayerSurface,
    /// CPU 光栅化器（浮层走 layer-shell → SHM/dmabuf 提交）。与 `renderer` 二选一。
    cpu: Option<CpuRenderer>,
    /// wgpu 光栅化器（G1：大面积 / 高刷新浮层走 GPU 直出）。与 `cpu` 二选一。
    renderer: Option<SurfaceRenderer>,
    width: f32,
    height: f32,
    configured: bool,
    scale: f32,
    /// 全屏浮层（四边锚定，尺寸自适应）→ 不参与高度同步（floating_height 语义对
    /// 全屏表面无效；高度 0 = 铺满，非"收起"）。Launcher overlay 即此类。
    fullscreen: bool,
    _fractional_scale: Option<WpFractionalScaleV1>,
    viewport: Option<WpViewport>,
}

#[derive(Debug, Clone)]
struct FractionalScaleData {
    surface: wl_surface::WlSurface,
}

impl Shell {
    fn new(
        app: &'static mut dyn App,
        engine: TextEngine,
        conn: &Connection,
        globals: &wayland_client::globals::GlobalList,
        qh: &QueueHandle<Self>,
        role: EtherRole,
    ) -> Result<Self, String> {
        let mut caps = crate::capabilities::Capabilities::from_globals(globals);
        let compositor_state =
            CompositorState::bind(globals, qh).map_err(|e| format!("wl_compositor 不可用：{e}"))?;
        let output_state = OutputState::new(globals, qh);
        let seat_state = SeatState::new(globals, qh);

        let cfg = app.config();
        // ether_titlebar_v1（tb-2）：只有 Ether 广告该全局；KWin / GNOME 等没有 → None，
        // 内容照常从合成器标题栏下方开始（裁定 docs/DECISIONS_2026-12-06.md §3-3）。
        let titlebar_manager =
            globals.bind::<titlebar::EtherTitlebarManagerV1, Self, ()>(qh, 1..=1, ()).ok();
        let (clipboard_tx, clipboard_rx) = std::sync::mpsc::channel();
        let (primary_tx, primary_rx) = std::sync::mpsc::channel();
        let (dnd_tx, dnd_rx) = std::sync::mpsc::channel();
        let (selection_req_tx, selection_req_rx) = std::sync::mpsc::channel();
        let (selection_data_tx, selection_data_rx) = std::sync::mpsc::channel();
        // 平台侧的按 MIME 读请求投到本侧（tp-b1b）：读由本侧向合成器发，协议不跨层。
        // last-wins：同进程只应有一个窗口壳，重复注册以后者为准。
        {
            let tx = selection_req_tx.clone();
            kanesumi_platform::selection::set_reader(move |id, selection, mime| {
                let ok = tx.send((id, selection, mime)).is_ok();
                if ok {
                    crate::wake::request();
                }
                ok
            });
        }
        let csd_policy = chrome::CsdPolicy::from_env();
        if csd_policy != chrome::CsdPolicy::Auto {
            log::info!("CSD 策略：{csd_policy:?}（外框接线在 M1.2，当前只记录）");
        }
        // 外观包在 Shell 生命周期内可能被应用改写（dg-4 设置页）；记初值供变化检测。
        let initial_appearance = app.appearance();
        let surface = compositor_state.create_surface(qh);
        let width = cfg.width;
        let height = cfg.height;

        let fractional_scale_manager = globals
            .bind::<WpFractionalScaleManagerV1, Self, ()>(qh, 1..=1, ())
            .ok();
        let viewporter = globals.bind::<WpViewporter, Self, ()>(qh, 1..=1, ()).ok();
        let presentation = globals
            .bind::<wp_presentation::WpPresentation, Self, ()>(qh, 1..=1, ())
            .ok();
        let cursor_shape_manager = globals
            .bind::<WpCursorShapeManagerV1, Self, ()>(qh, 1..=2, ())
            .ok();
        let data_device_manager = DataDeviceManagerState::bind(globals, qh).ok();
        let primary_manager = globals
            .bind::<ZwpPrimarySelectionDeviceManagerV1, Self, ()>(qh, 1..=1, ())
            .ok();
        let xdg_activation = globals
            .bind::<XdgActivationV1, Self, ()>(qh, 1..=1, ())
            .ok();
        if presentation.is_some() {
            log::info!("wp_presentation 协议已绑定");
        }
        let fractional_supported = fractional_scale_manager.is_some() && viewporter.is_some();
        let fractional_scale = fractional_supported.then(|| {
            fractional_scale_manager
                .as_ref()
                .unwrap()
                .get_fractional_scale(
                    &surface,
                    qh,
                    FractionalScaleData {
                        surface: surface.clone(),
                    },
                )
        });
        let viewport = fractional_supported
            .then(|| viewporter.as_ref().unwrap().get_viewport(&surface, qh, ()));
        if viewport.is_some() {
            surface.set_buffer_scale(1);
        }

        // 建表面：按角色分派 xdg-shell / layer-shell。
        let mut layer_shell = None;
        let mut xdg_shell = None;
        let mut window = None;
        let mut server_titlebar = None;
        let mut layer_surface = None;
        // xdg-foreign 导出的主表面（tp-b6b）：只能从 xdg_toplevel 表面导出。
        let mut xdg_exported = None;

        match role.surface_kind() {
            SurfaceKind::XdgShell => {
                let appearance = app.appearance();
                let shell =
                    XdgShell::bind(globals, qh).map_err(|e| format!("xdg_wm_base 不可用：{e}"))?;
                let win =
                    shell.create_window(surface.clone(), WindowDecorations::RequestServer, qh);
                win.set_title(cfg.title);
                win.set_app_id(cfg.app_id);
                win.set_min_size(Some((
                    cfg.min_width.round().max(1.0) as u32,
                    cfg.min_height.round().max(1.0) as u32,
                )));
                // 只有显式 `KANESUMI_CSD=client` 才申请客户端装饰；`Auto` 交给合成器
                // 决定（F1：先要 Client 会抢掉 Ether / KDE 的 SSD）。
                if chrome::requests_client_decoration(csd_policy, appearance.window.decoration) {
                    win.request_decoration_mode(Some(DecorationMode::Client));
                }
                // xdg 窗口几何必须显式给主表面尺寸：不设时合成器拿「表面树 bbox」当几何，
                // 而滚动器内容子表面比窗口大（realized 窗口前后各备一屏），bbox 会被撑到
                // 内容全长 —— SSD 边框 / 命中 / 裁剪跟着长高（2026-10-25「关于本机」窗口
                // 被撑高 70 pt）。参 xdg-shell：未设 window geometry 时取 surface tree bbox。
                win.set_window_geometry(
                    0,
                    0,
                    cfg.width.round().max(1.0) as u32,
                    cfg.height.round().max(1.0) as u32,
                );
                win.commit();
                // tb-2：应用声明延伸且合成器支持时，为这个 toplevel 建协议对象。
                // 真正 set_extended(1) 在 sync_chrome 判定为服务端装饰后发（CSD 走 tb-1）。
                if titlebar::wants_extension(
                    titlebar_manager.is_some(),
                    cfg.extends_content_into_titlebar,
                ) {
                    let manager = titlebar_manager.as_ref().expect("wants_extension 已保证");
                    server_titlebar = Some(titlebar::ServerTitlebar::new(
                        manager.get_titlebar(win.xdg_toplevel(), qh, ()),
                    ));
                }
                window = Some(win);
                xdg_shell = Some(shell);

                // 门户父窗口（tp-b6b）：经 xdg-foreign 把主表面导出，handle 到达后交给
                // 平台服务（`parent_window = "wayland:<handle>"`）。合成器不支持
                // `zxdg_exporter_v2` 时不导出 —— 门户照常可用，只是对话框不挂在本窗口上。
                match globals.bind::<ZxdgExporterV2, Self, ()>(qh, 1..=1, ()) {
                    Ok(exporter) => {
                        xdg_exported = Some(exporter.export_toplevel(&surface, qh, ()));
                    }
                    Err(e) => {
                        log::info!("门户父窗口：合成器不支持 zxdg_exporter_v2（{e}），不导出");
                    }
                }
            }
            SurfaceKind::LayerBackground => {
                // 外部布局：桌面/墙纸层表面。非窗口——无 SSD/关闭键，不受 Alt+F4。
                // 参 role.rs EtherRole::Desktop；Ether 合成器需将 Background 画在最底。
                let shell = LayerShell::bind(globals, qh)
                    .map_err(|e| format!("zwlr_layer_shell_v1 不可用：{e}"))?;
                let ls = shell.create_layer_surface(
                    qh,
                    surface.clone(),
                    Layer::Background,
                    Some(cfg.app_id),
                    None,
                );
                ls.set_anchor(Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT);
                ls.set_exclusive_zone(0);
                ls.set_size(0, 0);
                // OnDemand：桌面点中后要能收键盘（Delete / F2 / Enter / 方向键 / 重命名输入）。
                // 曾为 None —— 桌面上一切键盘操作都无效（2026-10-01 桌面审计）。
                ls.set_keyboard_interactivity(KeyboardInteractivity::OnDemand);
                ls.commit();
                layer_surface = Some(ls);
                layer_shell = Some(shell);
            }
            SurfaceKind::LayerTop | SurfaceKind::LayerBottom | SurfaceKind::LayerOverlay => {
                let shell = LayerShell::bind(globals, qh)
                    .map_err(|e| format!("zwlr_layer_shell_v1 不可用：{e}"))?;
                let layer = match role.surface_kind() {
                    SurfaceKind::LayerTop => Layer::Top,
                    SurfaceKind::LayerBottom => Layer::Bottom,
                    _ => Layer::Overlay,
                };
                let ls =
                    shell.create_layer_surface(qh, surface.clone(), layer, Some(cfg.app_id), None);
                let anchor = match role.surface_kind() {
                    SurfaceKind::LayerTop => Anchor::TOP | Anchor::LEFT | Anchor::RIGHT,
                    SurfaceKind::LayerBottom => Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT,
                    _ => Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT,
                };
                ls.set_anchor(anchor);
                match role.surface_kind() {
                    SurfaceKind::LayerTop | SurfaceKind::LayerBottom => {
                        ls.set_exclusive_zone(height as i32);
                        ls.set_size(0, height as u32);
                    }
                    _ => {
                        // Overlay 主表面（Launcher/Candidate）：四边锚定铺满。
                        // ⚠ 不用 exclusive_zone(-1) + set_size(0,0)（合成器强制 (lw,0)
                        //   时可能触发 InvalidSize「height 0 without top/bottom anchors」，
                        //   旧 Ceyboard 反复被 ProtocolError 杀）。四边锚 + 尺寸 0 = 全屏。
                        ls.set_exclusive_zone(0);
                        ls.set_size(0, 0);
                    }
                }
                // 键盘交互按角色定档（role.rs `keyboard_interactivity`）：既有角色全是
                // OnDemand（行为逐字不变），只有截图选区覆盖层是 Exclusive —— 它一映射
                // 就要收 Esc / 右键，不能等一次点击才取焦。参 docs/SCREENSHOT_DESIGN.md §Ⅱ。
                ls.set_keyboard_interactivity(match role.keyboard_interactivity() {
                    crate::role::LayerKeyboardInteractivity::None => KeyboardInteractivity::None,
                    crate::role::LayerKeyboardInteractivity::OnDemand => KeyboardInteractivity::OnDemand,
                    crate::role::LayerKeyboardInteractivity::Exclusive => KeyboardInteractivity::Exclusive,
                });
                ls.commit();
                layer_surface = Some(ls);
                layer_shell = Some(shell);
                // 子弹层（菜单 / 面板）要 xdg_wm_base：顶 / 底条一并绑定（缺失 → 弹层留在表面内）。
                if matches!(role.surface_kind(), SurfaceKind::LayerTop | SurfaceKind::LayerBottom) {
                    xdg_shell = XdgShell::bind(globals, qh)
                        .map_err(|e| log::warn!("xdg_wm_base 不可用，子弹层停用：{e}"))
                        .ok();
                }
            }
            // 锁屏表面：不经 xdg/layer 单主表面模型，由 `crate::session_lock` 外壳接管。
            // run_inner 已在建 Shell 前分流（此处仅保证枚举穷尽）。
            SurfaceKind::SessionLock => {
                return Err("锁屏角色由 session_lock 外壳处理（run_inner 已分流）".into());
            }
        }

        // wgpu 渲染器**延迟**到首个 configure 后创建（Shell::new 时 surface 尚未
        // configure，尺寸 0，Vulkan surface 会报 SURFACE_LOST_KHR —— Known Issue #8）。
        // 由 ensure_renderer() 在 WindowHandler/LayerShellHandler::configure 里触发。
        let renderer = None;

        // IME：绑定 text-input manager（合成器缺失 → None，App 降级走裸 KeyPressed，记一次日志）。
        // ⚠ range 上限须 ≤ wayland-protocols 声明的接口最大版本。smithay 0.7（Ether 合成器）
        // 仅实现 zwp_text_input_v3 v1，故请求 1..=1；写 1..=2 会触发 globals.rs panic
        // （"Maximum version (2) was higher than the proxy's maximum version (1)"）。
        let text_input_manager = globals
            .bind::<ZwpTextInputManagerV3, Self, ()>(qh, 1..=1, ())
            .map_err(|e| {
                log::warn!("zwp_text_input_manager_v3 不可用，IME 降级：{e}");
            })
            .ok();

        // IME 引擎宿主：App 声明 ime_engine_host() 时绑定 zwp_input_method_manager_v2。
        // 合成器未提供 → None，Ceyboard 退化为无键盘引擎（仅 UI 展示）。
        let input_method_manager = if app.ime_engine_host() {
            let m = globals
                .bind::<ZwpInputMethodManagerV2, Self, ()>(qh, 1..=1, ())
                .map_err(|e| {
                    log::warn!("zwp_input_method_manager_v2 不可用，引擎宿主降级：{e}");
                })
                .ok();
            if m.is_some() {
                log::info!("引擎宿主：zwp_input_method_manager_v2 已绑定");
            }
            m
        } else {
            None
        };

        // 虚拟键盘 manager：引擎宿主重放未消费按键（arrow/backspace 透传）。参 CEYBOARD_SPEC §Ⅴ。
        let vk_manager = if app.ime_engine_host() {
            let m = globals
                .bind::<ZwpVirtualKeyboardManagerV1, Self, ()>(qh, 1..=1, ())
                .map_err(|e| {
                    log::warn!("zwp_virtual_keyboard_manager_v1 不可用，按键透传降级：{e}");
                })
                .ok();
            if m.is_some() {
                log::info!("引擎宿主：zwp_virtual_keyboard_manager_v1 已绑定");
            }
            m
        } else {
            None
        };

        // wl_shm 全局（layer-shell 角色 CPU 光栅化 → wl_shm 提交）。合成器未提供 → None，
        // 退化直接 present（xdg-shell 路径不受影响）。
        let shm = globals
            .bind::<wl_shm::WlShm, Self, ()>(qh, 1..=1, ())
            .map_err(|e| {
                log::warn!("wl_shm 不可用，SHM 提交降级为直接 present：{e}");
            })
            .ok();
        // 客户端 dmabuf 全局（linux-dmabuf-feedback 主设备协商见 M5）。
        // ⚠ DMABUF 属性：非 XRGB8888（无 alpha）→ Alpha 通道读 0 → 整个 buffer 透明；
        //   bo 用带 alpha 的 fourcc（ARGB8888/ABGR8888），合成器按 alpha 合成。
        let dmabuf_state = DmabufState::new(globals, qh);
        let dmabuf_present = dmabuf_state.version().is_some();
        // dmabuf 直通**默认开**（2026-09-18 M6）：合成器提供 global 且未显式 `ETHER_DMABUF=0`，
        // 且 **崩溃安全探测** 通过（gbm 打开在部分 Mesa 上段错误 —— Debian 2026-08-19 黑屏根因，
        // 段错误无法进程内捕获 → 子进程探测，见 crate::dmabuf::probe_gbm_crash_safe）。
        // ⚠ 探测与 gbm device 都不在此处无条件执行：探测在子进程里、device 仍惰性。
        let dmabuf_opt_out = std::env::var("KANESUMI_DMABUF")
            .or_else(|_| std::env::var("ETHER_DMABUF"))
            .as_deref() == Ok("0");
        // 探测证明可用的组合（`None` = 未探测出 → 全 SHM，绝不在未验证组合上分配）。
        // ⚠ 此刻尚未收到 per-surface feedback（主设备 dev_t 异步到达）→ 传 None；
        //   「主设备节点」备选跳过，真实提交仍按已证明的组合分配。
        let dmabuf_recipe = if dmabuf_present && !dmabuf_opt_out {
            crate::dmabuf::probe_gbm_crash_safe(None)
        } else {
            None
        };
        let dmabuf_allowed = dmabuf_recipe.is_some();
        // 主动请求 per-surface dmabuf feedback（v4+）：拿主设备 dev_t + 格式表。
        // ⚠ 必须显式请求 —— 合成器只对 protocol version < 4 发 legacy format/modifier 事件，
        //   v5 global 下不请求 feedback 则一个格式事件都收不到（无法做设备/格式校验）。
        let dmabuf_feedback_obj = if dmabuf_present && dmabuf_state.version().unwrap_or(0) >= 4 {
            match dmabuf_state.get_surface_feedback(&surface, qh) {
                Ok(fb) => Some(fb),
                Err(e) => {
                    log::warn!("dmabuf feedback 请求失败（设备/格式校验降级为默认）：{e}");
                    None
                }
            }
        } else {
            None
        };
        if dmabuf_allowed {
            log::info!("dmabuf 直通启用（默认；ETHER_DMABUF=0 可回退 SHM）—— 覆盖主表面/浮层/候选窗");
        } else {
            log::info!(
                "SHM 提交路径：global={} opt_out={} probe_ok={}",
                dmabuf_present,
                dmabuf_opt_out,
                dmabuf_allowed
            );
        }

        // 浮层表面：独立 layer-shell surface（透明底控件浮层）。非 layer-shell 角色无浮层。
        let floating = match &layer_shell {
            Some(s) => app
                .floating_layers()
                .into_iter()
                .map(|spec| {
                    create_floating_surface(
                        &compositor_state,
                        s,
                        qh,
                        spec,
                        fractional_scale_manager.as_ref(),
                        viewporter.as_ref(),
                    )
                })
                .collect::<Result<Vec<_>, String>>()?,
            None => Vec::new(),
        };
        // 进程共享 gbm device 句柄（惰性：首次 dmabuf 提交才真正打开）。
        // 探测证明可用的组合存进共享 device → 所有表面（含后建浮层/popup）自动继承，
        // 无需在每个 `SurfaceOutput::new` 点重复传递。
        let dmabuf_device = crate::dmabuf::DmabufDevice::default();
        dmabuf_device.set_recipe(dmabuf_recipe);
        // 合成图层（G3-b）：wl_subcompositor + ether_composition_v1（Ether 私有，别的合成器没有 → None 回落）。
        // 绑定至 v5 线性遮罩；各请求仍按实际代理版本门控，旧合成器照常回退。
        // 合成器侧背后模糊（ac-1k）：KWin 6.7+ / labwc 等广播 `ext_background_effect_v1`；
        // 其余合成器 None → 背板能力出口回 false。是否支持 blur 由 capabilities 事件再定。
        let bg_effect = globals
            .bind::<layers::ExtBackgroundEffectManagerV1, Self, ()>(qh, 1..=1, ())
            .ok();
        if bg_effect.is_some() {
            log::info!("ext_background_effect_manager_v1 已绑定（等 capabilities 事件定 blur 位）");
        }
        let comp = layers::Composition::new(
            globals.bind::<layers::EtherCompositionManagerV1, Self, ()>(qh, 1..=5, ()).ok(),
            smithay_client_toolkit::subcompositor::SubcompositorState::bind(
                compositor_state.wl_compositor().clone(),
                globals,
                qh,
            )
            .ok(),
            bg_effect,
            compositor_state.wl_compositor().clone(),
        );
        // 合成图层能力以**实际绑定结果**为准：全局在但 bind 失败时按无管理器回落，
        // 树侧首帧前据此不建层（参 perf-1206 §做什么-1/2）。
        caps.composition_layers = comp.manager.is_some();
        let floating_out = std::iter::repeat_with(|| {
            SurfaceOutput::new(dmabuf_allowed, dmabuf_device.clone())
        })
        .take(floating.len())
        .collect();
        let main_out = SurfaceOutput::new(dmabuf_allowed, dmabuf_device.clone());

        // 全局应用菜单：App 声明了菜单树 → 安装（D-Bus 服务 + Wayland 绑定 + Registrar）。
        // 服务线程在后台跑，命令经通道回主线程每帧排干（App::on_menu_command）。
        let (appmenu, appmenu_rx) = match app.app_menu() {
            Some(tree) => {
                // 点击命令入队后立刻唤醒主循环（空闲可能一直阻塞在事件循环上）。
                let wake: Option<std::sync::Arc<dyn Fn() + Send + Sync>> =
                    Some(std::sync::Arc::new(crate::wake::request));
                let (handle, rx) = crate::appmenu::install_with_wake(
                    conn,
                    &surface,
                    tree,
                    cfg.app_id,
                    wake,
                );
                // 注入句柄：App 据此运行时更新勾选 / 结构（set_check / update_tree）。
                app.set_appmenu_handle(handle.clone());
                (Some(handle), Some(rx))
            }
            None => (None, None),
        };

        let floating_len = floating.len();
        let perf_proc = std::env::args()
            .next()
            .and_then(|a| {
                std::path::Path::new(&a)
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned())
            })
            .unwrap_or_else(|| "ether-harness".into());

        Ok(Self {
            app,
            engine,
            role,
            registry_state: RegistryState::new(globals),
            compositor_state,
            output_state,
            seat_state,
            layer_shell,
            xdg_shell,
            surface,
            window,
            layer_surface,
            xdg_exported,
            pointer: None,
            keyboard: None,
            touch: None,
            touch_points: Vec::new(),
            renderer,
            cpu: None,
            gpu: None,
            gpu_failed: false,
            gpu_kill: gpu_kill_switch(),
            dirty: true,
            floating_dirty: vec![false; floating.len()],
            floating_full: vec![true; floating.len()],
            floating_raster_size: vec![None; floating.len()],
            floating_visible_cache: vec![false; floating.len()],
            scale: 1.0,
            fractional_hint: None,
            buffer_hint: None,
            _fractional_scale_manager: fractional_scale_manager,
            _fractional_scale: fractional_scale,
            viewport,
            width,
            height,
            configured: false,
            running: true,
            frame_pending: false,
            presentation,
            frame_clock: FrameClock::default(),
            main_throttle: PacingThrottle::new(),
            floating_throttle: vec![PacingThrottle::new(); floating.len()],
            coalescer: InputCoalescer::new(),
            pointer_pos: (-1.0, -1.0),
            pointer_kind: crate::reveal::PointerKind::Mouse,
            reveal: crate::reveal::RevealMachine::new(),
            reveal_prev: kanesumi_canvas::RevealLight::OFF,
            window_active: true,
            transparency_enabled: std::env::var("KANESUMI_TRANSPARENCY").as_deref() != Ok("off"),
            pointer_buttons: 0,
            pending_damage: None,
            pending_opaque_region: None,
            applied_opaque_region: None,
            click_tracker: crate::app::ClickTracker::default(),
            ctx_menu: crate::context_menu::ContextMenuState::new(),
            text_input_manager,
            text_input: None,
            ime_enabled: false,
            ime_focus_surface: false,
            keyboard_floating: None,
            pending_keyboard_focus_loss: false,
            keyboard_popup: None,
            commit_serial: 0,
            pending_ime: PendingImeBatch::default(),
            ime_reconcile_gate: ImeReconcileGate::default(),
            ime_context_cache: None,
            input_method_manager,
            input_method: None,
            im_keyboard_grab: None,
            im_active: false,
            im_done_serial: 0,
            im_xkb: None,
            im_preedit_cache: None,
            im_modifiers: Modifiers::NONE,
            im_surrounding: None,
            im_popup: None,
            im_popup_dirty: false,
            vk_manager,
            virtual_keyboard: None,
            im_key_time: 0,
            modifiers: Modifiers::NONE,
            conn: conn.clone(),
            pending_height: None,
            floating,
            appmenu,
            appmenu_rx,
            diag_logged: false,
            diag_scale: 0.0,
            diag_configured: false,
            frame_count: 0,
            csd_policy,
            decoration_mode: None,
            appearance: initial_appearance,
            icon_source: initial_appearance.icon_source,
            last_chrome_configure: None,
            last_title_bar_insets: None,
            chrome: None,
            server_titlebar,
            window_sync: crate::window_state::WindowSync::default(),
            last_cursor: CursorKind::Default,
            data_device_manager,
            data_device: None,
            clipboard_text: None,
            clipboard_tx,
            clipboard_rx,
            copy_source: None,
            copy_owner: SelectionSource::default(),
            primary_manager,
            primary_device: None,
            primary_offer: None,
            primary_mimes: Vec::new(),
            primary_text: None,
            primary_tx,
            primary_rx,
            primary_source: None,
            primary_owner: SelectionSource::default(),
            selection_req_rx,
            selection_data_tx,
            selection_data_rx,
            dnd_source: None,
            dnd_payload: std::collections::HashMap::new(),
            dnd_tx,
            dnd_rx,
            dnd_mimes: Vec::new(),
            dnd_pos: kanesumi_core::Point::new(0.0, 0.0),
            dnd_target: None,
            dnd_data_target: None,
            dnd_selected_action: kanesumi_element::DndActions::NONE,
            dnd_ask_decided: None,
            dnd_offered: kanesumi_element::DndActions::NONE,
            dnd_icon: None,
            dnd_drop_pending: false,
            lifecycle: None,
            activation_token: None,
            activation_done: false,
            xdg_activation,
            token_request: None,
            token_out: None,
            cursor_shape_manager,
            cursor_shape_device: None,
            last_enter_serial: None,
            perf_main: crate::perf::SurfacePerf::new(),
            perf_floating: vec![crate::perf::SurfacePerf::new(); floating_len],
            perf_im_popup: crate::perf::SurfacePerf::new(),
            perf_popup: crate::perf::SurfacePerf::new(),
            gpu_log_main: crate::perf::GpuSampleQueue::new(),
            gpu_log_floating: (0..floating_len)
                .map(|_| crate::perf::GpuSampleQueue::new())
                .collect(),
            gpu_log_im_popup: crate::perf::GpuSampleQueue::new(),
            perf_flush_at: Instant::now(),
            perf_proc,
            perf_header_done: false,
            surface_created: false,
            perf_layers: std::collections::HashMap::new(),
            caps,
            system_theme: MetroTheme::ether_dark(),
            theme_fingerprint: None,
            next_theme_check: Instant::now(),
            interaction: kanesumi_core::InteractionSettings::default(),
            interaction_fingerprint: None,
            shm,
            main_out,
            floating_out,
            last_update: Instant::now(),
            scene_buf: Scene::default(),
            dmabuf: dmabuf_state,
            dmabuf_allowed,
            dmabuf_feedback: None,
            dmabuf_feedback_obj,
            dmabuf_device,
            popups: Vec::new(),
            comp,
            popups_enabled: false,
            popup_bounds_sent: None,
            seat: None,
            last_input_serial: None,
            key_repeat: crate::key_repeat::KeyRepeat::new(crate::key_repeat::RepeatConfig::default()),
            repeat_logical: Key::Escape,
            repeat_text: None,
            clock_base: Instant::now(),
            xkb_keymap: None,
            im_repeat: crate::key_repeat::RepeatConfig::default(),
            im_key_repeat: crate::key_repeat::KeyRepeat::new(crate::key_repeat::RepeatConfig::default()),
            im_repeat_logical: Key::Escape,
            im_repeat_mods: Modifiers::NONE,
            forwarded_keys: std::collections::HashSet::new(),
        })
    }

    /// 浮层表面索引（按 wl_surface 比对；PointerHandler / CompositorHandler 分发用）。
    fn floating_idx(&self, surface: &wl_surface::WlSurface) -> Option<usize> {
        self.floating.iter().position(|f| f.surface == *surface)
    }

    /// 浮层表面索引（按 layer surface 比对；LayerShellHandler configure 分发用）。
    fn floating_idx_by_layer(&self, layer: &LayerSurface) -> Option<usize> {
        self.floating.iter().position(|f| f.layer_surface == *layer)
    }

    /// 各背板目标当前表面逻辑尺寸（背板整表面区域的 resize 重算用；每帧少量条目）。
    fn backdrop_sizes(&self) -> Vec<(crate::layers::BackdropTarget, (f32, f32))> {
        use crate::layers::BackdropTarget;
        let mut sizes = vec![(BackdropTarget::Main, (self.width, self.height))];
        for (i, f) in self.floating.iter().enumerate() {
            sizes.push((BackdropTarget::Floating(i), (f.width, f.height)));
        }
        sizes.extend(self.comp.layer_backdrop_sizes());
        sizes
    }

    /// 首个输出的逻辑尺寸（全屏浮层 fallback；Ether 合成器 configure 常给高度 0）。
    fn output_logical_size(&self) -> Option<(i32, i32)> {
        self.output_state
            .outputs()
            .next()
            .and_then(|o| self.output_state.info(&o))
            .and_then(|info| info.logical_size)
    }

    /// 浮层高度同步（面板展开/收起）：App::floating_height 与当前不符 → set_size 立即
    /// 生效（高度 0 = 收起，无命中无渲染）。在渲染帧内调用（App update 后）。
    fn sync_floating_heights(&mut self) {
        for (i, f) in self.floating.iter_mut().enumerate() {
            if f.fullscreen {
                // 全屏浮层（Launcher overlay）：尺寸自适应铺满，不参与高度同步。
                continue;
            }
            let h = self.app.floating_height(i);
            if (h - f.height).abs() < 0.5 {
                continue;
            }
            // ⚠ Bottom-only 锚定浮层高度 0 非法（需上下同时锚定才可 0）→ 至少 1。
            let h = h.max(1.0);
            f.layer_surface.set_size(f.width as u32, h as u32);
            f.height = h;
            if let Some(cpu) = f.cpu.as_mut() {
                cpu.resize(f.width, h, f.scale);
            }
            if let Some(r) = f.renderer.as_mut() {
                r.resize(f.width, h, f.scale);
            }
            self.floating_dirty[i] = true; // 尺寸变化 → 呈现新高度（I-3）。
            if let Some(viewport) = f.viewport.as_ref()
                && h > 1.0
            {
                viewport
                    .set_destination(f.width.round().max(1.0) as i32, h.round().max(1.0) as i32);
            }
        }
    }

    /// 浮层渲染器惰性创建（G1）：按策略选 GPU / CPU；GPU 不可用或创建失败 → CPU。
    fn ensure_floating_renderer(&mut self, idx: usize) {
        let Some((fw, fh, fscale, surf)) = self.floating.get(idx).and_then(|f| {
            (f.cpu.is_none() && f.renderer.is_none())
                .then(|| (f.width, f.height, f.scale, f.surface.clone()))
        }) else {
            return;
        };
        let class = SurfaceClass::Floating;
        let area = ((fw * fscale).max(0.0) * (fh * fscale).max(0.0)) as u64;
        let hz = default_expected_hz(class);
        let gpu_ok = self.gpu_available();
        let one_canvas = crate::renderer_policy::one_canvas();
        let kind = choose_renderer(class, area, hz, gpu_ok, one_canvas);
        log::info!(
            "渲染器选择：浮层 #{}（{:.0}x{:.0}，scale {}）area={}px² hz={:.1} → {:?}（{}）",
            idx,
            fw,
            fh,
            fscale,
            area,
            hz,
            kind,
            crate::renderer_policy::decision_reason(class, area, hz, gpu_ok, one_canvas),
        );
        if kind == RendererKind::Gpu {
            if let Some(ctx) = self.ensure_gpu_context(&surf) {
                match SurfaceRenderer::with_context(ctx, &self.conn, &surf, fw, fh, fscale, true) {
                    Ok(mut r) => {
                        // 预热：空场景提交一次，强制管线/着色器编译（消除 G0 测得的首帧 20~40 ms 尖峰）。
                        r.render(&self.engine, &Scene::default());
                        log::info!("浮层 wgpu 渲染器已创建（{}）", r.diagnostics());
                        self.floating[idx].renderer = Some(r);
                        self.surface_created = true;
                        return;
                    }
                    Err(e) => {
                        log::warn!("浮层 wgpu 渲染器创建失败（{e:?}），回退 CPU");
                    }
                }
            } else {
                log::warn!("浮层 wgpu 共享上下文不可用，回退 CPU");
            }
        }
        let cpu = CpuRenderer::new(fw, fh, fscale);
        log::info!("浮层 CPU 光栅化器已创建（{:.0}x{:.0}）", fw, fh);
        self.floating[idx].cpu = Some(cpu);
        self.surface_created = true;
    }

    /// 渲染浮层帧：ensure 渲染器（透明底）→ App::render_floating → 光栅化 → 提交。
    /// GPU 路径消费损伤（只重画损伤矩形；无损伤不提交）；CPU 路径走 cpu_raster。
    fn render_floating_frame(&mut self, idx: usize, qh: &QueueHandle<Self>) {
        if !self.app.floating_visible(idx) {
            // 浮层隐藏：不请求下一帧 → 表面空闲（零成本）。
            return;
        }
        if self.floating.get(idx).map(|f| !f.configured).unwrap_or(true) {
            return;
        }
        let (can_render, is_timeout) = if idx < self.floating_throttle.len() {
            self.floating_throttle[idx]
                .can_render(Instant::now(), self.app.floating_needs_redraw(idx))
        } else {
            (true, false)
        };
        if !can_render {
            return;
        }
        if is_timeout {
            log::warn!("frame_cb_timeout: 浮层 {idx} 100ms 未收到 frame 回调，强制渲染");
            write_diag(
                "ether-harness-trace.log",
                &format!("frame_cb_timeout: floating {idx}\n"),
            );
        }
        self.floating_dirty[idx] = false;
        self.ensure_floating_renderer(idx);
        let (app, floating) = (&mut self.app, &mut self.floating);
        let Some(f) = floating.get_mut(idx) else {
            return;
        };
        // ⚠ 光栅器惰性创建前先同步当前 App 请求高度：面板打开时 floating_height 返回
        //   面板高，f.height 可能仍是收起值 → 光栅器用 0 高度创建 → 浮层永远不可见。
        //   全屏浮层（四边锚定）不参与：高度 0 = 铺满，按 0 同步会把它压成 1px（R1 Launcher 不出图）。
        let h = app.floating_height(idx);
        if !f.fullscreen && (h - f.height).abs() >= 0.5 {
            let h = h.max(1.0);
            f.layer_surface.set_size(f.width as u32, h as u32);
            f.height = h;
            if let Some(cpu) = f.cpu.as_mut() {
                cpu.resize(f.width, h, f.scale);
            }
            if let Some(r) = f.renderer.as_mut() {
                r.resize(f.width, h, f.scale);
            }
            if let Some(viewport) = f.viewport.as_ref()
                && h > 1.0
            {
                viewport
                    .set_destination(f.width.round().max(1.0) as i32, h.round().max(1.0) as i32);
            }
        }
        // 局部光栅：新建 / 重新显示 / 尺寸变了 → 整幅（先通知 App 整幅拼接）；否则按 App 帧损伤。
        let phys_now = if let Some(cpu) = f.cpu.as_ref() {
            Some(cpu.physical_size())
        } else {
            f.renderer.as_ref().map(|r| r.physical_size())
        };
        let full = self.floating_full[idx] || self.floating_raster_size[idx] != phys_now;
        if full {
            app.floating_full_repaint(idx);
        }
        let t_render = Instant::now();
        // 本表面缩放注入全局：应用在 paint 期光栅图标时读它出物理像素。
        set_surface_scale(f.scale);
        // 一帧分段计时（缺省关）：与主表面同口径，浮层树同样只在开关打开时取时。
        app.set_frame_phases(frame_phases_enabled());
        let scene = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            app.render_floating(&self.engine, idx, Size::new(f.width, f.height))
        }));
        let scene = match scene {
            Ok(s) => s,
            Err(_) => {
                log::error!("App::render_floating panic，跳过本帧");
                let s = f.surface.clone();
                s.frame(qh, s.clone());
                return;
            }
        };
        let render_ms = t_render.elapsed().as_secs_f32() * 1000.0;
        let s = f.surface.clone();
        let mut raster_ms = 0.0f32;
        let mut commit_ms = 0.0f32;
        let mut gpu_samples: Vec<kanesumi_render::GpuSample> = Vec::new();
        let mut draws: Option<u32> = None;
        let mut acquire_ms: Option<f32> = None;
        let mut c15_stats: Option<(bool, f32, u32)> = None;
        // dk3-perf：与主表面同口径的分段记录（GPU 由渲染器给，CPU 在外壳侧对应）。
        let mut gpu_timing: Option<crate::perf::FrameTiming> = None;
        let mut cpu_upload_bytes = 0u64;
        if let Some(cpu) = f.cpu.as_mut() {
            let (pw, ph) = cpu.physical_size();
            let t = Instant::now();
            let damage = if full { None } else { app.floating_damage(idx) };
            // 零面积 = 这一帧什么都没变：不光栅、不提交。
            if damage.is_some_and(|d| d.size.width <= 0.0 || d.size.height <= 0.0) {
                return;
            }
            cpu_upload_bytes = damage.map_or_else(
                || (pw as u64) * (ph as u64) * 4,
                |d| {
                    let sc = f.scale.max(1.0);
                    (d.size.width * sc).round().max(0.0) as u64
                        * (d.size.height * sc).round().max(0.0) as u64
                        * 4
                },
            );
            let rgba = cpu.render(&self.engine, &scene, damage);
            raster_ms = t.elapsed().as_secs_f32() * 1000.0;
            // 浮层同样走 dmabuf 直通（默认）—— 控制面板 / Launcher / 菜单等浮层一并受益。
            let scale = f.scale;
            s.frame(qh, s.clone());
            if idx < self.floating_throttle.len() {
                self.floating_throttle[idx].on_request_callback(Instant::now());
            }
            send_presentation_feedback(
                self.presentation.as_ref(),
                self.frame_clock.current_predicted_present(),
                idx + 1,
                &s,
                qh,
            );
            let t = Instant::now();
            self.floating_out[idx].commit(
                qh,
                self.shm.as_ref(),
                &self.dmabuf,
                &s,
                pw,
                ph,
                rgba,
                scale,
                damage,
            );
            commit_ms = t.elapsed().as_secs_f32() * 1000.0;
            if idx < self.floating_throttle.len() {
                self.floating_throttle[idx].on_frame_rendered();
            }
            self.floating_full[idx] = false;
            self.floating_raster_size[idx] = phys_now;
        } else if let Some(r) = f.renderer.as_mut() {
            // GPU（G1）：消费损伤 —— 全幅或只重画损伤矩形（scissor + MSAA Load 保留
            // 上一帧其余像素）；零面积 = 本帧无变化 → 不提交。
            let damage = if full { None } else { app.floating_damage(idx) };
            if damage.is_some_and(|d| d.size.width <= 0.0 || d.size.height <= 0.0) {
                self.floating_full[idx] = false;
                return;
            }
            s.frame(qh, s.clone());
            if idx < self.floating_throttle.len() {
                self.floating_throttle[idx].on_request_callback(Instant::now());
            }
            send_presentation_feedback(
                self.presentation.as_ref(),
                self.frame_clock.current_predicted_present(),
                idx + 1,
                &s,
                qh,
            );
            let t = Instant::now();
            r.render_with_damage(&self.engine, &scene, damage);
            raster_ms = t.elapsed().as_secs_f32() * 1000.0;
            gpu_timing = Some(r.take_frame_timing());
            if idx < self.floating_throttle.len() {
                self.floating_throttle[idx].on_frame_rendered();
            }
            gpu_samples = r.drain_gpu_samples();
            draws = r.last_draws();
            acquire_ms = r.take_acquire_ms();
            c15_stats = r.last_c15_stats();
            self.floating_full[idx] = false;
            self.floating_raster_size[idx] = phys_now;
        }
        if let Some(p) = self.perf_floating.get_mut(idx) {
            p.record(render_ms, raster_ms, commit_ms);
            if let Some(n) = draws {
                p.record_draws(n);
            }
            if let Some(ms) = acquire_ms {
                p.record_acquire(ms);
            }
            for sample in &gpu_samples {
                p.record_gpu_sample(sample);
            }
            if let Some((inc, dmg_pct, insts)) = c15_stats {
                p.record_c15(inc, dmg_pct, insts);
            }
        }
        if let Some(q) = self.gpu_log_floating.get_mut(idx) {
            q.push_samples(gpu_samples.iter().map(|s| s.total_ms));
        }
        crate::perf::maybe_log_gpu_passes(&format!("floating{idx}"), &gpu_samples);
        // dk3-perf：分段耗时 + 尖峰日志（浮层同样逐帧记，>8 ms 一行）。
        let cpu_path = gpu_timing.is_none();
        let mut timing = gpu_timing.unwrap_or_default();
        timing.scene_ms = render_ms;
        // 场景四段：浮层树与主树同口径（开关关着时取不到，四者保持 0）。
        if let Some(p) = self.app.take_floating_frame_phases(idx) {
            timing.measure_ms = p.measure_ms;
            timing.arrange_ms = p.arrange_ms;
            timing.paint_ms = p.paint_ms;
            timing.compose_ms = p.compose_ms;
            timing.host_prep_ms = p.host_prep_ms;
            timing.host_popup_motion_ms = p.host_popup_motion_ms;
            timing.host_frame_ms = p.host_frame_ms;
            timing.host_commit_ms = p.host_commit_ms;
            timing.host_a11y_ms = p.host_a11y_ms;
            timing.host_popup_book_ms = p.host_popup_book_ms;
            timing.host_deliver_ms = p.host_deliver_ms;
            timing.phases_on = true;
        }
        timing.tick_ms = self.app.last_floating_tick_ms(idx);
        timing.scene_cmds = scene.commands.len() as u32;
        if cpu_path {
            timing.encode_ms = raster_ms;
            timing.submit_ms = commit_ms;
            timing.upload_bytes = cpu_upload_bytes;
        }
        timing.new_surface = std::mem::take(&mut self.surface_created);
        if let Some(p) = self.perf_floating.get_mut(idx) {
            p.record_phases(&timing);
        }
        crate::perf::maybe_spike_with_gpu(
            &self.perf_proc,
            &format!("{:?}", self.role),
            &format!("floating{idx}"),
            &timing,
            self.gpu_log_floating.get_mut(idx).and_then(|q| q.take()),
        );
        // 掉帧计数：浮层本帧已提交（零面积早退分支不计）；按表面分别记避免污染间隔。参 perf.rs。
        crate::perf::pacing_present_named(
            &self.pacing_floating_name(idx),
            Instant::now(),
            self.frame_clock.current_predicted_present(),
        );
    }

    /// 浮层输入事件错误边界。事件到达即置脏（I-4）。
    fn emit_floating_input(&mut self, idx: usize, event: InputEvent) {
        let is_move = matches!(event, InputEvent::PointerMoved { .. });
        let kind = event.kind();
        let pos = event.position();
        let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.app.floating_input(idx, event);
        }));
        if let Err(payload) = ok {
            log::error!("App::floating_input panic，已隔离");
            let event_text = match pos {
                Some((x, y)) => format!("floating{idx}:{kind}@({x:.1},{y:.1})"),
                None => format!("floating{idx}:{kind}"),
            };
            report_panic(
                self.app,
                crate::errors::Phase::HandleInput,
                &event_text,
                self.frame_count,
                &*payload,
            );
        }
        // 纯指针移动：App 说浮层没变就不重画（同主表面 S1 悬停门控）。此前每次移动都整屏重画 Launcher 浮层。
        // 旧 App 的 floating_needs_redraw 默认 true，行为不变。
        if idx < self.floating_dirty.len() && (!is_move || self.app.floating_needs_redraw(idx)) {
            self.floating_dirty[idx] = true;
        }
    }

    /// 输入路由：按帧排队合并（F3），出帧前统一交付。
    fn route_input(&mut self, idx: Option<usize>, event: InputEvent) {
        self.coalescer.push(idx, event);
    }

    /// 排干累积的指针移动 / 滚动输入到 App。
    fn drain_coalesced_inputs(&mut self) {
        let events = self.coalescer.drain();
        for (target, ev) in events {
            self.route_input_immediate(target, ev);
        }
    }

    /// 立即交付单个输入事件。
    fn route_input_immediate(&mut self, idx: Option<usize>, event: InputEvent) {
        match idx {
            Some(i) => self.emit_floating_input(i, event),
            None => self.emit_input(event),
        }
    }

    /// 同步 App 请求的动态高度：layer-shell 角色下 `preferred_height` 与当前高度
    /// 不一致 → `set_size` 并立即生效（不等 configure 往返，参旧 topbar.rs `set_height`）。
    /// 合成器按 cached_state.size.h 扩大命中与渲染区域，无需等协议确认。
    fn sync_preferred_height(&mut self) {
        let Some(h) = self.app.preferred_height() else {
            return;
        };
        // ⚠ Bottom-only 锚定主表面高度 0 非法（需上下同时锚定）→ 至少 1（Dock 收起用）。
        let h = h.max(1.0);
        if (h - self.height).abs() < 0.5 {
            return;
        }
        if let Some(ls) = self.layer_surface.as_ref() {
            ls.set_size(0, h as u32);
            // 排他区域随高度同步（Dock 收起 → 工作区让出全高）。
            if self.role.surface_kind() == SurfaceKind::LayerBottom {
                ls.set_exclusive_zone(h.round() as i32);
            }
        }
        self.height = h;
        self.pending_height = Some(h);
        // layer 表面没有外框：主表面尺寸 = 内容尺寸。
        let surface = self.main_surface_size();
        if let Some(r) = self.renderer.as_mut() {
            r.resize(surface.width, surface.height, self.scale);
        }
        if let Some(cpu) = self.cpu.as_mut() {
            cpu.resize(surface.width, surface.height, self.scale);
        }
        self.dirty = true; // 尺寸变化 → 呈现新高度（I-3）。
        if let Some(viewport) = self.viewport.as_ref() {
            viewport.set_destination(
                surface.width.round().max(1.0) as i32,
                surface.height.round().max(1.0) as i32,
            );
        }
    }

    /// 逻辑尺寸（内容区：元素树排版 / 命中 / 无障碍都用它）。
    fn size(&self) -> Size {
        Size::new(self.width, self.height)
    }

    /// 主表面（整窗）逻辑尺寸：CSD 时 = configure 尺寸（含标题栏与边线），
    /// 服务端装饰 / layer 表面 = 内容尺寸。渲染器与缓冲按它出（tp-a2d §设计 1）。
    fn main_surface_size(&self) -> Size {
        self.chrome
            .as_ref()
            .map_or_else(|| self.size(), |c| c.chrome.window_size())
    }

    /// 内容坐标原点（主表面空间）。SSD / layer 表面为 (0,0)（tp-a2d §设计 4）。
    fn content_origin(&self) -> Point {
        self.chrome
            .as_ref()
            .map_or(Point::new(0.0, 0.0), |c| c.chrome.insets().content_origin())
    }

    /// 主表面坐标 → 内容坐标（指针 / 滚轮 / 拖放 / 命中）。
    fn content_point(&self, p: Point) -> Point {
        self.chrome
            .as_ref()
            .map_or(p, |c| c.chrome.window_to_content(p))
    }

    /// 内容矩形 → 主表面矩形（IME 光标 / 弹层锚点 / a11y bounds / 图层位置）。
    fn content_rect_to_window(&self, r: Rect) -> Rect {
        self.chrome
            .as_ref()
            .map_or(r, |c| c.chrome.content_rect_to_window(r))
    }

    /// Reveal 光变了且照得到 Scene 里的 Reveal 命令 → 本帧要画。
    ///
    /// 为什么要单独排帧：指针移动只推进 `RevealMachine`，不碰元素树，`dirty` 不置位；
    /// 166 ms 渐隐等光动画也不在 `App::needs_redraw` 里。旧主循环因此不出帧，光要等别的
    /// 原因刷新才跟上（2026-12-08 Ether 无头真实指针扫动：约 400 ms 一帧）。
    /// 只在照得到 Reveal 命令时排帧，没有 Reveal 命令的界面移动指针不会多画。
    fn reveal_wants_frame(&self) -> bool {
        let light = self.reveal.light();
        if light == self.reveal_prev && !self.reveal.wants_tick() {
            return false;
        }
        // 动画中光值要等 `update` 才变，用「上一帧光」与「当前光」各自的照射范围判断
        // Scene 里有没有被照到的 Reveal 命令。
        self.scene_buf.reveal_damage(&self.reveal_prev, &light).is_some()
            || self.scene_buf.reveal_damage(&light, &light).is_some()
    }

    /// Reveal 的关光条件（R0 §七）：高对比、窗口失活、透明效果关闭。
    /// 触摸由状态机自己处理（不产生悬停光），不在这里关全局。
    fn refresh_reveal_enabled(&mut self) {
        let enabled = self.transparency_enabled
            && self.window_active
            && self.app.theme().high_contrast.is_none();
        self.reveal.set_enabled(enabled);
    }

    /// S4：累积局部损坏矩形（取并集；用于菜单悬停高亮这类小区域变化）。
    fn accumulate_damage(&mut self, rect: Rect) {
        self.pending_damage = Some(match self.pending_damage {
            Some(p) => union_rect(p, rect),
            None => rect,
        });
    }

    /// S4：消费本帧损坏矩形 = pending ∪ App::damage_hint。任一为 None
    /// （App 未报局部变化 / 明确全量）→ 全量。消费后清 pending。
    fn take_damage(&mut self) -> Option<Rect> {
        let mut d = self.pending_damage.take();
        if let Some(app_d) = self.app.damage_hint() {
            let empty = app_d.size.width <= 0.0 || app_d.size.height <= 0.0;
            d = Some(match d {
                // App 报「没变」（零面积）：外壳自己的待重画区照旧，不并入原点处的空矩形。
                Some(p) if empty => p,
                Some(p) => union_rect(p, app_d),
                None => app_d,
            });
        }
        d
    }

    /// 排干全局菜单命令 → App::on_menu_command(id)。错误边界隔离（panic 不杀进程）。
    /// 服务线程在后台把点击 id 塞进通道，这里每帧非阻塞消费。
    fn drain_menu_commands(&mut self) {
        let cmds: Vec<i32> = self
            .appmenu_rx
            .as_ref()
            .map(|rx| rx.try_iter().collect())
            .unwrap_or_default();
        for id in cmds {
            let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                self.app.on_menu_command(id);
            }))
            .is_ok();
            if !ok {
                log::error!("App::on_menu_command panic，已隔离");
            }
        }
    }

    /// GPU 是否可用：kill-switch 未命中且共享上下文尚未永久失败。
    fn gpu_available(&self) -> bool {
        !self.gpu_kill && !self.gpu_failed
    }

    /// 惰性创建进程共享 wgpu 上下文；已建则复用。失败 → `gpu_failed` 永久回落 CPU 并记日志。
    /// 不检查 kill-switch（kill-switch 只门控 layer 表面；xdg 窗口的 CPU 由
    /// `KANESUMI_RENDERER=cpu` 或初始化失败回退决定）。
    fn ensure_gpu_context(
        &mut self,
        wl_surface: &wl_surface::WlSurface,
    ) -> Option<Arc<GpuContext>> {
        if self.gpu_failed {
            return None;
        }
        // 故障注入：KANESUMI_GPU_INIT_FAIL=1 模拟 wgpu 初始化失败，验证「初始化失败 →
        // 永久回落 CPU」路径（参任务书验证第 4 条）。
        if std::env::var_os("KANESUMI_GPU_INIT_FAIL").is_some_and(|v| v == "1") {
            log::error!("KANESUMI_GPU_INIT_FAIL=1：模拟 wgpu 初始化失败，永久回落 CPU 光栅");
            self.gpu_failed = true;
            return None;
        }
        if let Some(ctx) = &self.gpu {
            return Some(ctx.clone());
        }
        // 后端候选与 `Renderer::new` 一致：Vulkan 优先，GL 回退（Known Issue #8）。
        match GpuContext::new(&self.conn, wl_surface, &crate::render::render_backends()) {
            Ok(ctx) => {
                log::info!(
                    "wgpu 共享上下文已创建（format={:?}）—— 主表面/浮层共用一份 device",
                    ctx.format()
                );
                // 时间线：wgpu instance / adapter / device 就绪（怀疑的最大头）。
                crate::timeline::note_once_detail(
                    "gpu_device_ready",
                    &format!("format={:?}", ctx.format()),
                );
                self.gpu = Some(ctx.clone());
                Some(ctx)
            }
            Err(e) => {
                log::error!("wgpu 共享上下文初始化失败（{e:?}），本进程永久回落 CPU 光栅");
                self.gpu_failed = true;
                None
            }
        }
    }

    /// 确保渲染器已创建（首个 configure 后调用；surface 已配置、尺寸已知）。
    ///
    /// 按表面类型分派（G1，参 Ether docs/GPU_COMPOSITION_PLAN.md §Ⅲ）：
    /// - xdg-shell（Settings 窗口等）→ wgpu `Renderer`（直出 present，恒 GPU）。
    /// - layer-shell 主表面 → `choose_renderer` 按面积 × 刷新频率选 GPU 或 CPU；
    ///   `KANESUMI_LAYER_GPU=1` 为遗留调试开关（强制该主表面走 GPU）。
    ///
    /// wgpu 初始化失败 → 回落 CPU（layer）或退出（xdg）。
    /// xdg 窗口的 CPU 回退：与 layer 主表面同一条路径（CpuRenderer + SHM/dmabuf + damage）。
    ///
    /// 为什么不再退出：没有 GPU 的虚拟机 / 远程桌面 / 驱动坏掉的机器上，第三方应用也要能开。
    /// 成熟图形栈都保留软件回退（GTK 的 `GSK_RENDERER=cairo`、Flutter Impeller 回退旧渲染器、
    /// Qt Quick 的 software adaptation），差别只是它们做在平台层，我们做在外壳层。
    /// 诊断只写一次：`ensure_renderer` 每表面只走一次，CPU 建好后不再尝试 GPU。
    fn fallback_to_cpu(&mut self, reason: &str) {
        log::warn!("{reason}；xdg 窗口回退 CPU 光栅");
        write_diag(
            "ether-renderer-error.log",
            &format!("{reason}；已回退 CPU 光栅（xdg 窗口）\n"),
        );
        // CPU 光栅无失败模式：Vec 分配即就绪（与 layer 主表面一致）。
        let surface = self.main_surface_size();
        self.cpu = Some(CpuRenderer::new(surface.width, surface.height, self.scale));
        // CPU 局部光栅只重画 damage 区 → App 可按 damage 剔除拼接。
        self.app.set_damage_cull(true);
        crate::timeline::note_once("cpu_renderer_ready");
    }

    fn ensure_renderer(&mut self) {
        if self.renderer.is_some() || self.cpu.is_some() {
            return;
        }
        // 主表面缓冲 = 整窗（CSD 时含标题栏与边线），不是内容尺寸。
        let surface = self.main_surface_size();
        if matches!(self.role.surface_kind(), SurfaceKind::XdgShell) {
            let wl_surface = if let Some(w) = &self.window {
                w.wl_surface().clone()
            } else {
                self.surface.clone()
            };
            // 显式 CPU（KANESUMI_RENDERER=cpu）：不创建 wgpu 上下文，普通窗口直接走
            // layer 主表面同一条 CPU 路径（CpuRenderer + damage 局部重画 + SHM/dmabuf）。
            if crate::renderer_policy::forced_cpu() {
                self.fallback_to_cpu("KANESUMI_RENDERER=cpu（显式指定）");
                return;
            }
            let Some(ctx) = self.ensure_gpu_context(&wl_surface) else {
                self.fallback_to_cpu("wgpu 共享上下文不可用");
                return;
            };
            match SurfaceRenderer::with_context(
                ctx,
                &self.conn,
                &wl_surface,
                surface.width,
                surface.height,
                self.scale,
                false,
            ) {
                Ok(r) => {
                    log::info!("wgpu 渲染器已创建（{:.0}x{:.0}）", surface.width, surface.height);
                    if matches!(r, SurfaceRenderer::V2(_)) && !crate::canvas_v2::canvas_full_forced() {
                        self.app.set_damage_cull(true);
                    }
                    self.renderer = Some(r);
                    crate::timeline::note_once("renderer_ready");
                }
                Err(e) => {
                    self.fallback_to_cpu(&format!("wgpu 渲染器初始化失败：{e:?}"));
                }
            }
            return;
        }

        // layer-shell 主表面：按「面积 × 预期刷新频率」选渲染器。
        let class = SurfaceClass::LayerMain;
        let area = ((surface.width * self.scale).max(0.0) * (surface.height * self.scale).max(0.0)) as u64;
        let hz = default_expected_hz(class);
        let gpu_ok = self.gpu_available();
        let one_canvas = crate::renderer_policy::one_canvas();
        let force = std::env::var_os("KANESUMI_LAYER_GPU").is_some_and(|v| v == "1");
        let mut kind = choose_renderer(class, area, hz, gpu_ok, one_canvas);
        if force && gpu_ok {
            kind = RendererKind::Gpu;
        }
        log::info!(
            "渲染器选择：主表面（{:?}）area={}px² hz={:.1} → {:?}（{}）",
            self.role,
            area,
            hz,
            kind,
            crate::renderer_policy::decision_reason(class, area, hz, gpu_ok, one_canvas),
        );
        if kind == RendererKind::Gpu {
            let surf = self.surface.clone();
            if let Some(ctx) = self.ensure_gpu_context(&surf) {
                match SurfaceRenderer::with_context(
                    ctx,
                    &self.conn,
                    &surf,
                    surface.width,
                    surface.height,
                    self.scale,
                    false,
                ) {
                    Ok(r) => {
                        log::info!("主表面 wgpu 渲染器已创建（{}）", r.diagnostics());
                        if matches!(r, SurfaceRenderer::V2(_)) && !crate::canvas_v2::canvas_full_forced() {
                            self.app.set_damage_cull(true);
                        }
                        self.renderer = Some(r);
                        crate::timeline::note_once("renderer_ready");
                        return;
                    }
                    Err(e) => {
                        log::warn!("主表面 wgpu 渲染器创建失败（{e:?}），回退 CPU");
                    }
                }
            } else {
                log::warn!("主表面 wgpu 共享上下文不可用，回退 CPU");
            }
        }
        // CPU 光栅化。无失败模式：Vec 分配即就绪（I-1）。
        let cpu = CpuRenderer::new(surface.width, surface.height, self.scale);
        log::info!(
            "CPU 光栅化器已创建（{:.0}x{:.0}，scale {}）",
            surface.width,
            surface.height,
            self.scale,
        );
        self.cpu = Some(cpu);
        crate::timeline::note_once("cpu_renderer_ready");
        // CPU 局部光栅只重画 damage 区 → App 可按 damage 剔除拼接（wgpu 整幅直出不开）。
        self.app.set_damage_cull(true);
    }

    /// 推进步（每循环迭代；与渲染解耦，TOPBAR_RENDER_REFACTOR I-4）：
    /// update / 定时器 / 菜单命令 / IME / 尺寸同步。渲染完全由 `dirty` 驱动，
    /// 本步只推进状态并显式置位脏标记（I-3）。
    /// 语义光标：只在变化时下发（wp-cursor-shape，缺失时 SCTK 回退主题）。
    fn apply_cursor(&mut self, conn: &Connection, kind: CursorKind) {
        if self.last_cursor == kind {
            return;
        }
        self.last_cursor = kind;
        let _ = conn;
        if let (Some(device), Some(serial)) = (self.cursor_shape_device.as_ref(), self.last_enter_serial) {
            device.set_shape(serial, cursor_shape(kind));
        }
    }

    /// 剪贴板：收取异步读到的 selection 文本 / 多格式读取结果；下发 App 的写入请求。
    fn poll_clipboard(&mut self, qh: &QueueHandle<Self>) {
        while let Ok(text) = self.clipboard_rx.try_recv() {
            self.clipboard_text = Some(text.clone());
            self.app.on_clipboard_text(text);
        }
        while let Ok((id, selection, mime, result)) = self.selection_data_rx.try_recv() {
            self.app.on_selection_data(id, selection, mime, result);
        }
        while let Ok((id, selection, mime)) = self.selection_req_rx.try_recv() {
            self.start_selection_read(id, selection, mime);
        }
        // set_selection 需要最近一次输入 serial；没有就先留着请求，等用户按一下再发。
        if self.last_input_serial.is_some() {
            // 多格式数据优先：文本只是其中一种 MIME。
            if let Some(data) = self.app.take_clipboard_data() {
                self.set_clipboard(qh, data);
            } else if let Some(text) = self.app.take_clipboard_copy() {
                self.set_clipboard(qh, crate::clipboard::ClipboardData::text(text));
            }
        }
        self.poll_primary_selection(qh);
        self.poll_dnd(qh);
        self.poll_lifecycle();
        self.poll_activation_token(qh);
    }

    /// 把多格式数据设为系统选择（需要最近一次输入 serial）。
    ///
    /// 文本走 [`crate::ClipboardData::text`]：同一份 UTF-8 字节 offer 五种 MIME，
    /// 老 X11 程序（经 Xwayland）才看得到（tp-b1b 任务书 §做什么-1）。
    fn set_clipboard(&mut self, qh: &QueueHandle<Self>, data: crate::clipboard::ClipboardData) {
        let (Some(manager), Some(device), Some(serial)) = (
            self.data_device_manager.as_ref(),
            self.data_device.as_ref(),
            self.last_input_serial,
        ) else {
            return;
        };
        if data.is_empty() {
            return;
        }
        let source = manager.create_copy_paste_source(qh, data.mimes());
        source.set_selection(device, serial);
        self.clipboard_text = data.text_utf8().map(str::to_string);
        self.copy_owner.set(source.inner().id(), data);
        self.copy_source = Some(source);
    }

    /// 应用生命周期（tp-b5）：每轮取走激活 / 打开事件并交给 App。
    fn poll_lifecycle(&mut self) {
        loop {
            let event = self.lifecycle.as_ref().and_then(|h| h.try_recv());
            let Some(event) = event else { break };
            log::info!("生命周期事件：{event:?}");
            self.deliver_lifecycle(event);
        }
    }

    fn deliver_lifecycle(&mut self, event: kanesumi_platform::app::lifecycle::LifecycleEvent) {
        use kanesumi_platform::app::lifecycle::LifecycleEvent as Ev;
        match event {
            Ev::Activated { platform_data } => {
                self.adopt_activation_token(&platform_data);
                self.app.on_activate(platform_data);
            }
            Ev::Opened { uris, platform_data } => {
                self.adopt_activation_token(&platform_data);
                self.app.on_open(uris, platform_data);
            }
            Ev::ActionInvoked {
                name,
                params,
                platform_data,
            } => {
                self.adopt_activation_token(&platform_data);
                if !self.app.on_activate_action(name.clone(), params, platform_data) {
                    log::info!("ActivateAction 未处理：{name}");
                }
            }
            // NE 兜底（tp-x1）：未知事件只记诊断，不改变应用状态。
            other => log::warn!("未知生命周期事件（忽略）：{other:?}"),
        }
    }

    /// 应用主动申请令牌（tp-b5b）：`wants_activation_token` 为真时发一次请求，
    /// 结果经 `App::on_activation_token` 回到应用。
    fn poll_activation_token(&mut self, qh: &QueueHandle<Self>) {
        if let Some(token) = self.token_out.take() {
            log::info!("xdg-activation：令牌已生成（{} 字节）", token.len());
            self.app.on_activation_token(token);
        }
        if self.token_request.is_some() || !self.app.wants_activation_token() {
            return;
        }
        let (Some(manager), Some(serial), Some(seat)) = (
            self.xdg_activation.as_ref(),
            self.last_input_serial,
            self.seat.as_ref(),
        ) else {
            return;
        };
        let t = manager.get_activation_token(qh, ());
        t.set_serial(serial, seat);
        t.set_surface(&self.surface);
        t.commit();
        self.token_request = Some(t);
    }

    /// `platform_data["activation-token"]` 落到待提交槽；没有就保持现状。
    fn adopt_activation_token(&mut self, platform_data: &kanesumi_platform::app::lifecycle::PlatformData) {
        if let Some(token) = platform_data.get("activation-token") {
            self.activation_token = Some(token.clone());
            self.activation_done = false;
        }
    }

    /// 首帧提交后把 xdg-activation 令牌交给合成器（只做一次；无协议 / 无令牌则静默）。
    fn maybe_activate(&mut self, qh: &QueueHandle<Self>) {
        if self.activation_done {
            return;
        }
        let Some(token) = self.activation_token.take() else {
            self.activation_done = true;
            return;
        };
        let Some(manager) = self.xdg_activation.as_ref() else {
            log::debug!("无 xdg_activation_v1，激活令牌丢弃");
            self.activation_done = true;
            return;
        };
        let t = manager.get_activation_token(qh, ());
        t.set_surface(&self.surface);
        t.commit();
        manager.activate(token, &self.surface);
        self.activation_done = true;
        log::info!("xdg-activation：已对主表面提交激活令牌");
    }

    /// 拖放（tp-b2）：收取异步读回的拖入数据；下发 App 的拖出请求。
    fn poll_dnd(&mut self, qh: &QueueHandle<Self>) {
        while let Ok((mime, bytes)) = self.dnd_rx.try_recv() {
            match self.dnd_data_target {
                Some(DndTarget::Floating(i)) => self.app.floating_dnd_data(i, mime, bytes),
                _ => self.app.dnd_data(mime, bytes),
            }
            if self.dnd_drop_pending {
                self.dnd_drop_pending = false;
                match self.dnd_data_target.take() {
                    Some(DndTarget::Floating(i)) => self.app.floating_dnd_leave(i),
                    Some(DndTarget::Main) => self.app.dnd_leave(),
                    None => {}
                }
            }
        }
        if let Some(start) = self.app.take_drag_start() {
            match self.last_input_serial {
                Some(_) => self.start_drag(qh, start),
                // 没有 serial 就无法发 start_drag；记一次诊断，请求丢弃（下次按下会重新发起）。
                None => log::warn!("拖出请求缺少输入 serial，本次丢弃"),
            }
        }
    }

    /// 启动一次 wl_data_device 拖出（带跟手小图；数据包 MIME 全量提供）。
    fn start_drag(&mut self, qh: &QueueHandle<Self>, start: kanesumi_element::DragStart) {
        let mimes = start.data.mimes();
        if mimes.is_empty() {
            return;
        }
        if self.data_device_manager.is_none() || self.data_device.is_none() {
            log::warn!("拖出缺少 wl_data_device 绑定，本次取消");
            return;
        }
        let Some(serial) = self.last_input_serial else {
            log::warn!("拖出缺少 serial，本次取消");
            return;
        };
        // 图标先建：它要用数据包里的首个文本项做缺省内容。
        let icon = self.build_drag_icon(qh, &start);
        let (manager, device) = (
            self.data_device_manager.as_ref().expect("已检查"),
            self.data_device.as_ref().expect("已检查"),
        );
        let source = manager.create_drag_and_drop_source(
            qh,
            mimes.iter().cloned(),
            wl_dnd_action(start.data.actions),
        );
        self.dnd_payload = start.data.entries().iter().cloned().collect();
        self.dnd_offered = start.data.actions;
        source.start_drag(
            device,
            &self.surface,
            icon.as_ref().map(|i| &i.surface),
            serial,
        );
        self.dnd_source = Some(source);
        self.dnd_icon = icon;
        self.dnd_drop_pending = false;
        log::info!(
            "拖出已启动：mimes={mimes:?} actions={:?} icon={}",
            start.data.actions,
            self.dnd_icon.is_some()
        );
    }

    /// 建拖动图标表面（tp-b2b）：应用给的场景 / 文本，或按首个文本项生成缺省样式。
    /// 与 CSD 子表面同法 —— CPU 光栅 + SHM 提交；尺寸上限见 T42。
    fn build_drag_icon(
        &mut self,
        qh: &QueueHandle<Self>,
        start: &kanesumi_element::DragStart,
    ) -> Option<DndIconSurface> {
        let shm = self.shm.as_ref()?;
        let theme = self.system_theme;
        let (scene, mut size) = match &start.icon {
            Some(kanesumi_element::DragIcon::Scene { scene, size }) => (scene.clone(), *size),
            Some(kanesumi_element::DragIcon::Text(text)) => drag_icon_default(theme, Some(text)),
            // `DragIcon` 是 #[non_exhaustive]：未知变体按缺省图标处理，不 panic。
            Some(_) | None => drag_icon_default(theme, first_drag_text(&start.data)),
        };
        size = Size::new(
            size.width.clamp(1.0, DND_ICON_MAX_LOGICAL),
            size.height.clamp(1.0, DND_ICON_MAX_LOGICAL),
        );
        let mut cpu = CpuRenderer::new(size.width, size.height, self.scale);
        let rgba = cpu.render(&self.engine, &scene, None).to_vec();
        let (pw, ph) = cpu.physical_size();
        if pw == 0 || ph == 0 {
            return None;
        }
        let surface = self.compositor_state.create_surface(qh);
        let buffer_scale = self.scale.round().max(1.0) as i32;
        surface.set_buffer_scale(buffer_scale);
        let mut out = ShmBuffers::default();
        if !commit_shm_buffers(shm, qh, &surface, &mut out, pw, ph, &rgba, self.scale, (None, false)) {
            surface.destroy();
            return None;
        }
        log::debug!(
            "拖动图标已建：{:.0}x{:.0}（scale {}）",
            size.width,
            size.height,
            buffer_scale
        );
        Some(DndIconSurface { surface, _out: out })
    }

    /// 把控件接受的动作回给源（v3 的 set_actions / accept 决定最终动作与数据可读性）。
    fn apply_dnd_action(
        &self,
        offer: &DragOffer,
        accepted: kanesumi_element::DndActions,
        mimes: &[String],
    ) {
        // Ask 只问应用一次：决定后控件仍返回 ASK 时沿用已定动作，否则每次 motion 都会把
        // 协商打回 ask（源已定的 Copy / Move 被目标重新覆盖，最终无动作可完成）。
        // 归一同时保证 set_actions 的 preferred 单值且不含 Ask（tp-b2c）。
        let (mask, preferred) = normalize_dnd_actions(accepted, self.dnd_ask_decided);
        if preferred.is_empty() {
            // NONE 只拒绝：协议要求 preferred_action 恰有一位，空掩码不能发 set_actions。
            offer.accept_mime_type(offer.serial, None);
            return;
        }
        offer.set_actions(wl_dnd_action(mask), wl_dnd_action(preferred));
        if let Some(mime) = pick_drop_mime(mimes) {
            offer.accept_mime_type(offer.serial, Some(mime));
        }
    }

    /// 主选区：收取异步读到的文本；下发 App 的写入请求（Linux 中键粘贴，tp-b1）。
    fn poll_primary_selection(&mut self, qh: &QueueHandle<Self>) {
        while let Ok(text) = self.primary_rx.try_recv() {
            self.primary_text = Some(text.clone());
            self.app.on_primary_text(text);
        }
        // set_selection 需要最近一次输入 serial；没有就先留着请求，等下一次输入。
        if self.last_input_serial.is_some() {
            let data = self.app.take_primary_data().or_else(|| {
                self.app
                    .take_primary_copy()
                    .map(crate::clipboard::ClipboardData::text)
            });
            if let Some(data) = data
                && Some(&data) != self.primary_owner.data()
            {
                self.set_primary_selection(qh, data);
            }
        }
    }

    /// 把多格式数据设为主选区；文本与剪贴板同款，一次 offer 五种 MIME。
    fn set_primary_selection(
        &mut self,
        qh: &QueueHandle<Self>,
        data: crate::clipboard::ClipboardData,
    ) {
        let (Some(manager), Some(device), Some(serial)) = (
            self.primary_manager.as_ref(),
            self.primary_device.as_ref(),
            self.last_input_serial,
        ) else {
            log::warn!("主选区写入缺少 serial 或协议未绑定，本次请求丢弃");
            return;
        };
        if data.is_empty() {
            return;
        }
        let source = manager.create_source(qh, ());
        for mime in data.mimes() {
            source.offer(mime);
        }
        device.set_selection(Some(&source), serial);
        self.primary_text = data.text_utf8().map(str::to_string);
        self.primary_owner.set(source.id(), data);
        self.primary_source = Some(source);
    }

    /// 选择区按 MIME 读（tp-b1b）：向当前 offer 发 receive，后台线程读字节，下一帧回事件。
    ///
    /// 只按 **应用点名的 MIME** 读，不做隐式猜测；读到 0 字节按成功（空选择），
    /// 协议失败给原因文本，由 `on_selection_data` 交回 App。
    fn start_selection_read(&mut self, id: RequestId, selection: SelectionKind, mime: String) {
        match selection {
            SelectionKind::Clipboard => {
                let Some(offer) = self
                    .data_device
                    .as_ref()
                    .and_then(|d| d.data().selection_offer())
                else {
                    let _ = self.selection_data_tx.send((
                        id,
                        selection,
                        mime,
                        Err("剪贴板当前没有选择源".to_string()),
                    ));
                    return;
                };
                match offer.receive(mime.clone()) {
                    Ok(mut pipe) => {
                        let tx = self.selection_data_tx.clone();
                        std::thread::spawn(move || {
                            let mut bytes = Vec::new();
                            let result = pipe
                                .read_to_end(&mut bytes)
                                .map(|_| bytes)
                                .map_err(|e| format!("读取 {mime} 失败：{e}"));
                            let _ = tx.send((id, selection, mime, result));
                            crate::wake::request();
                        });
                    }
                    Err(e) => {
                        let _ = self.selection_data_tx.send((
                            id,
                            selection,
                            mime.clone(),
                            Err(format!("请求 {mime} 失败：{e}")),
                        ));
                    }
                }
            }
            SelectionKind::Primary => {
                let Some(offer) = self.primary_offer.clone() else {
                    let _ = self.selection_data_tx.send((
                        id,
                        selection,
                        mime,
                        Err("主选区当前没有选择源".to_string()),
                    ));
                    return;
                };
                let (reader, writer) = match std::io::pipe() {
                    Ok(pair) => pair,
                    Err(e) => {
                        let _ = self.selection_data_tx.send((
                            id,
                            selection,
                            mime.clone(),
                            Err(format!("主选区读管道创建失败：{e}")),
                        ));
                        return;
                    }
                };
                offer.receive(mime.clone(), writer.as_fd());
                drop(writer);
                let tx = self.selection_data_tx.clone();
                std::thread::spawn(move || {
                    let mut reader = reader;
                    let mut bytes = Vec::new();
                    let result = reader
                        .read_to_end(&mut bytes)
                        .map(|_| bytes)
                        .map_err(|e| format!("读取 {mime} 失败：{e}"));
                    let _ = tx.send((id, selection, mime, result));
                    crate::wake::request();
                });
            }
            _ => {
                let _ =
                    self.selection_data_tx
                        .send((id, selection, mime, Err("未知的选择区种类".to_string())));
            }
        }
    }

    /// 系统主选区变化：先把可用 MIME 推给 App（tp-b1b），再挑文本 mime 后台读进内存。
    fn read_primary_selection(&mut self) {
        self.app
            .on_selection_changed(SelectionKind::Primary, self.primary_mimes.clone());
        let Some(offer) = self.primary_offer.clone() else {
            return;
        };
        let Some(mime) = crate::clipboard::pick_text_mime(&self.primary_mimes) else {
            return;
        };
        let (reader, writer) = match std::io::pipe() {
            Ok(pair) => pair,
            Err(e) => {
                log::warn!("主选区读管道创建失败：{e}");
                return;
            }
        };
        offer.receive(mime, writer.as_fd());
        drop(writer);
        let tx = self.primary_tx.clone();
        std::thread::spawn(move || {
            let mut reader = reader;
            let mut text = String::new();
            if reader.read_to_string(&mut text).is_ok() && !text.is_empty() {
                let _ = tx.send(text);
            }
        });
    }

    /// 窗口属性下发（M2）：标题 / 尺寸约束 / 状态请求 / 最小化。
    /// 只在变化时调用 xdg 请求；位置与 CSS 无关，重复调用安全。
    fn sync_window_props(&mut self) {
        let Some(win) = self.window.clone() else {
            return;
        };
        let title = self.app.window_title();
        if let Some(title) = self.window_sync.take_title(title) {
            win.set_title(title.clone());
            if let Some(chrome) = self.chrome.as_mut() {
                chrome.chrome.title = title;
                chrome.mark_dirty();
            }
        }
        // 尺寸约束是**内容尺寸**语义（App 看到的是内容区）；主表面 = 整窗后要加上
        // 外框内缩，否则最小 / 最大内容尺寸会被标题栏吃掉一层（tp-a2d §设计 2）。
        let insets = self
            .chrome
            .as_ref()
            .map_or(chrome::ChromeInsets::ZERO, |c| c.chrome.insets());
        let limits = self.app.window_size_limits();
        if let Some(limits) = self.window_sync.take_limits(limits) {
            let px = |s: kanesumi_core::Size| {
                let s = chrome::window_size_from_content(s, insets);
                (
                    s.width.round().max(1.0) as u32,
                    s.height.round().max(1.0) as u32,
                )
            };
            win.set_min_size(limits.min.map(px));
            win.set_max_size(limits.max.map(px));
        }
        let request = self.app.window_state_request();
        if let Some(req) = self.window_sync.take_request(request) {
            match req {
                WindowStateRequest::Normal => {
                    win.unset_fullscreen();
                    win.unset_maximized();
                }
                WindowStateRequest::Maximized => {
                    win.unset_fullscreen();
                    win.set_maximized();
                }
                WindowStateRequest::Fullscreen => {
                    win.set_fullscreen(None);
                }
            }
        }
        if self.app.take_minimize_request() {
            win.set_minimized();
        }
    }

    fn step(&mut self, qh: &QueueHandle<Self>) {
        if !self.configured {
            return;
        }
        let now = Instant::now();
        let can_render_main = self
            .main_throttle
            .can_render(now, self.app.needs_redraw() || self.reveal_wants_frame())
            .0;
        let can_render_floating = self.floating.iter().enumerate().any(|(i, _)| {
            self.floating_throttle
                .get_mut(i)
                .map(|t| t.can_render(now, self.app.floating_needs_redraw(i)).0)
                .unwrap_or(true)
        });
        // 窗口属性 / 剪贴板不依赖出帧：空闲时也要把上一次 update 里的请求下发。
        self.sync_window_props();
        self.poll_clipboard(qh);
        // 背后模糊的「整个表面」区域随表面尺寸变化重算（显式区域不动；无材质时零成本）。
        if !self.comp.backdrops.is_empty() {
            let sizes = self.backdrop_sizes();
            self.comp.backdrops.refresh_regions(&sizes, qh);
        }
        if !can_render_main && !can_render_floating {
            return;
        }

        crate::timeline::note_once("step_start");
        // 呈现时钟采样（F3）：由 FrameClock 预测下一次呈现并计算 dt（夹在 [0, 0.05 s]），
        // 动画按这一帧将显示的时刻推进。
        let clock_dt = self.frame_clock.advance_frame(now);
        self.last_update = now;

        // 全局菜单命令（App::on_menu_command）：在 App::update 之前派发，
        // 保证菜单触发的状态变更当帧生效。
        self.drain_menu_commands();

        // 输入按帧合并（F3）：出帧前一次性将累积的指针移动 / 轴事件交付给 App。
        self.drain_coalesced_inputs();

        // 错误边界：App update panic 不杀进程（§4.1 鲁棒性）。
        let update_ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.app.advance_clock(clock_dt);
            self.app.update(clock_dt);
            // 主题变更检测（节流）：Chorus 改了 accent / scheme 后自动跟随。
            self.maybe_reload_system_theme();
        }));
        if let Err(payload) = update_ok {
            log::error!("App::update panic，跳过本迭代");
            report_panic(
                self.app,
                crate::errors::Phase::Update,
                "-",
                self.frame_count,
                &*payload,
            );
            return;
        }
        // Reveal 动画推进（Sokuou）+ 策略开关（高对比 / 失活 / 透明效果关闭）。
        self.reveal.update(clock_dt);
        self.refresh_reveal_enabled();
        // 合成图层命令（G3-b）：App 本帧推的建层 / 内容 / 动画请求。
        self.process_layer_commands(qh);
        // 右键菜单动画 tick（弹出/关闭轨道，与 App 状态解耦）。
        self.ctx_menu.update(clock_dt);

        // 窗口属性（标题 / 尺寸 / 状态 / 最小化）：与出帧解耦。
        self.sync_window_props();
        self.poll_clipboard(qh);
        // 动态高度同步：App update 后可能请求展开/收起（TopBar 面板）。
        self.sync_preferred_height();
        self.sync_floating_heights();

        // 浮层可见性翻转（Launcher 开/合）→ 置浮层脏（翻转前不可见 → 不渲染）。
        for i in 0..self.floating.len() {
            let visible = self.app.floating_visible(i);
            if visible && !self.floating_visible_cache[i] {
                self.floating_dirty[i] = true;
                // 隐藏期间缓冲内容不可信 → 重新显示的首帧整幅。
                self.floating_full[i] = true;
                // 重新显示时重置出帧节流：隐藏期间该表面不渲染、也就收不到帧回调，
                // 残留的「本周期已出帧 / 回调挂起」会把首帧硬拖到下一次回调或 100 ms 超时——
                // 实测 Launcher 覆盖层首帧因此晚 31 ms，正对上真机 `start_latency_ms=33.3`。
                if i < self.floating_throttle.len() {
                    self.floating_throttle[i] = crate::frame_clock::PacingThrottle::new();
                }
            }
            self.floating_visible_cache[i] = visible;
        }

        // App 状态可能已变（焦点/文本/光标）→ 幂等 reconcile IME（无变化零成本）。
        self.reconcile_ime();

        // App 请求关闭（文件选择器等交付结果后）→ 退出主循环（进程正常收尾）。
        if guard("should_close", || self.app.should_close()).unwrap_or(false) {
            self.running = false;
            return;
        }

        // IME 候选窗 popup 刷新（内部脏门控：im_popup_dirty）。
        self.refresh_im_popup(qh);

        // I-3 定时器/动画脏位：App 自报「内容脏」→ 置主表面 dirty。
        if self.app.needs_redraw() {
            self.dirty = true;
        }
        // 浮层同理：App 在 tick 里改了浮层树（Launcher 升起动画等）而此刻没有挂起的帧回调时，
        // 只靠回调置脏会让浮层停在上一帧（快速开合后磁贴墙卡在半途，2026-10-01 实测）。
        for i in 0..self.floating.len() {
            if self.floating_visible_cache[i] && self.app.floating_needs_redraw(i) {
                self.floating_dirty[i] = true;
            }
        }
        if self.ctx_menu.is_animating() {
            // 右键菜单开/关动画推进中 → 逐帧呈现；静态 Open 不再锁帧（S1）。
            self.dirty = true;
        }
        // Reveal：指针移动 / 光动画只改光输入、不碰元素树，必须在这里置脏才会出帧
        //（损伤只取光圈，不重建 Scene）。参 `reveal_wants_frame`。
        if self.reveal_wants_frame() {
            self.dirty = true;
        }
    }

    /// 单调秒（外壳启动为 0）——按键重复调度的时钟。
    fn now_secs(&self) -> f64 {
        self.clock_base.elapsed().as_secs_f64()
    }

    /// 主键盘重复的下次唤醒（秒，None = 无）——并入主循环超时。
    fn repeat_wake_hint(&self) -> Option<f64> {
        let now = self.now_secs();
        // 引擎路径仅在 `im_active` 时计入（失活后不应再有引擎重复 deadline）。
        let im = self
            .im_active
            .then(|| self.im_key_repeat.next_wake(now))
            .flatten();
        match (self.key_repeat.next_wake(now), im) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    }

    /// 把主循环超时再夹到「按键重复下次时刻」不晚于它（参 crate::key_repeat 缺陷 5）。
    fn clamp_wake_to_repeat(&self, timeout: Option<Duration>) -> Option<Duration> {
        match self.repeat_wake_hint() {
            Some(secs) => {
                let repeat_due = Duration::from_secs_f64(secs.max(0.0));
                Some(timeout.map_or(repeat_due, |t| t.min(repeat_due)))
            }
            None => timeout,
        }
    }

    /// 发出一次「按键激活」：`KeyPressed` + （首按下记录的多标量可读文本）`Commit`。
    /// 首次与重复走同一路径，完整可读文本不丢（任务 k-key-repeat 缺陷 3）。
    fn emit_key_activation(&mut self, key: Key, text: Option<String>, repeat: bool) {
        for ev in key_activation_events(key, text, self.modifiers, repeat, !self.ime_enabled) {
            if let Some(index) = self.keyboard_floating {
                self.emit_floating_input(index, ev);
            } else {
                self.emit_input(ev);
            }
        }
    }

    /// 到点则发一次重复（不积压；参 crate::key_repeat）。返回是否实际发出（供主循环置脏）。
    /// - 主键盘（wl_keyboard）路径 → `emit_key_activation(repeat=true)`（含多标量文本）；
    /// - 引擎路径 → 重投 `ime_engine_key`（Ceyboard 消费键自行重复），并刷新候选窗。
    fn poll_key_repeat(&mut self, qh: &QueueHandle<Self>) -> bool {
        let now = self.now_secs();
        let mut fired = false;
        if self.key_repeat.poll(now).is_some() {
            let key = self.repeat_logical;
            let text = self.repeat_text.clone();
            // 零交互排障留痕：逐次重复按下（含单调时刻，供核对间隔 1000/rate）。
            log::debug!("按键重复 fire key={key:?} t={now:.3}");
            self.emit_key_activation(key, text, true);
            fired = true;
        }
        // 引擎路径仅在引擎活跃时重复（失活后即使残留 deadline 也不再重投引擎；缺陷 1）。
        if self.im_active && self.im_key_repeat.poll(now).is_some() {
            let (key, mods) = (self.im_repeat_logical, self.im_repeat_mods);
            log::debug!("输入法按键重复 fire key={key:?} t={now:.3}");
            let _ = guard("ime_engine_key_repeat", || {
                self.app.ime_engine_key(key, mods)
            });
            if let Some(im) = self.input_method.clone() {
                self.flush_engine(&im);
            }
            self.im_popup_dirty = true;
            self.refresh_im_popup(qh);
            fired = true;
        }
        fired
    }

    /// 判定某键是否可重复：优先按 xkb `key_repeats`（修饰键 / 锁定键不重复）；
    /// keymap 未建立时回退修饰键黑名单。
    fn key_repeatable(&self, key: Key, raw_code: u32) -> bool {
        match self.xkb_keymap.as_ref() {
            Some(km) => km.key_repeats(xkbcommon::xkb::Keycode::new(raw_code + 8)),
            None => crate::key_repeat::default_repeatable(&key),
        }
    }

    /// 给所有「已转发给焦点客户端但仍在按住」的键补发虚拟键盘松开并清集合。
    ///
    /// 用途：引擎消费了新键 → 目标应用没收到新键，会继续把它以为的最后按键自重复，
    /// 与引擎重复叠成两层；必须主动松开这些转发键让应用停手（任务 k-key-repeat 缺陷 4）。
    fn release_forwarded_keys(&mut self) {
        let held: Vec<u32> = self.forwarded_keys.drain().collect();
        if let Some(vk) = self.virtual_keyboard.clone() {
            for code in held {
                vk.key(self.im_key_time, code, 0); // 释放
                self.im_key_time += 1;
            }
        }
    }

    /// 引擎消费新键时停止目标应用的重复，修饰键仍等待物理松开。
    fn release_forwarded_repeat_keys(&mut self) {
        let held = forwarded_repeat_keys(&self.forwarded_keys, |code| {
            self.im_xkb.as_ref().is_some_and(|xkb| xkb.key_repeats(code))
        });
        if let Some(vk) = self.virtual_keyboard.clone() {
            for code in held {
                self.forwarded_keys.remove(&code);
                vk.key(self.im_key_time, code, 0);
                self.im_key_time += 1;
            }
        }
    }

    /// 渲染 + 提交（dirty 驱动；I-1：CPU 缓冲恒就绪，无条件成功）。
    /// 渲染后若仍有动画（needs_redraw 语义 = 内容脏）→ 请求下一帧回调作 vsync
    /// 提示（I-2）。回调丢失绝不冻结：主循环 16ms 兜底超时继续推进。
    fn render_and_commit(&mut self, qh: &QueueHandle<Self>) {
        if !self.configured {
            return;
        }
        // dg-4 设置页可能在运行中换包；configure 不会因此重发，帧前补一次同步。
        self.sync_appearance();
        let (can_render, is_timeout) =
            self.main_throttle.can_render(Instant::now(), self.app.needs_redraw());
        if !can_render {
            return;
        }
        if is_timeout {
            log::warn!("frame_cb_timeout: 主表面 100ms 未收到 frame 回调，强制渲染");
            write_diag("ether-harness-trace.log", "frame_cb_timeout\n");
        }
        self.dirty = false;
        // 诊断：帧计数 + needs_redraw + frame_pending。落持久路径（write_diag），不用裸 /tmp。
        self.frame_count += 1;
        if self.frame_count <= 20 || self.frame_count % 30 == 0 {
            write_diag(
                "ether-harness-trace.log",
                &format!(
                    "frame #{}, needs_redraw={}, frame_pending={}\n",
                    self.frame_count,
                    self.app.needs_redraw(),
                    self.frame_pending
                ),
            );
        }
        // 首帧 / 倍率变化诊断：确认逻辑尺寸与 scale。热切换（1 ↔ 2 ↔ 1.5）后重新输出，
        // 否则只有首帧那一行（启动时倍率事件尚未到达）会一直写 scale 1，被误读成
        // 「harness 没采纳倍率」（参 reports/tp-c4.md §8 的误判、tp-a9 §1）。
        // 只在倍率变化 / 首次 configure 时追加重发，尺寸拖动不刷屏。
        let scale_changed = (self.scale - self.diag_scale).abs() > 1e-3;
        let first_configured = self.configured && !self.diag_configured;
        self.diag_configured = self.configured;
        if !self.diag_logged || scale_changed || first_configured {
            self.diag_logged = true;
            self.diag_scale = self.scale;
            let mut lines = format!(
                "harness 主表面：逻辑 {:.0}x{:.0}，scale {}，buffer 物理 {:.0}x{:.0}\n",
                self.width,
                self.height,
                self.scale,
                self.width * self.scale,
                self.height * self.scale,
            );
            if let Some(r) = self.renderer.as_ref() {
                lines.push_str(&format!("renderer: {}\n", r.diagnostics()));
            }
            write_diag("ether-kanesumi-diag.txt", &lines);
            log::info!("{}", lines.trim_end());
        }

        let target_valid = match self.renderer.as_ref() {
            Some(SurfaceRenderer::V2(r)) => r.is_target_valid(),
            Some(SurfaceRenderer::V1(_)) => false,
            None => true,
        };
        // 参 ELEMENT_TREE「compose 剔除」。CanvasV2 由 canvas_v2 的 inst_intersects 做物理损伤剔除
        // （含 1 px AA 外扩）；若在 Tree 层提前按未外扩的逻辑损伤剔除，外扩环带内的邻接图元会被
        // 丢掉，增量清除 D 后环带出现空洞，与整幅重画对拍 mismatch。非 V2（CPU / V1）保持既有语义。
        let is_v2 = matches!(self.renderer.as_ref(), Some(SurfaceRenderer::V2(_)));
        let damage_cull_active =
            damage_cull_active_for(is_v2, target_valid, crate::canvas_v2::canvas_full_forced());
        self.app.set_damage_cull(damage_cull_active);

        let size = self.size();
        // 主表面 Scene 复用缓冲（egui PaintList）：App::render_into 就地清空重建，
        // 复用 Vec 容量，不做每帧 `Scene::default()` + 逐 push 重分配。
        // `mem::take` 移动出旧缓冲（容量保留），渲染后再放回（绕过 &mut self 分裂借用）。
        let mut scene_buf = std::mem::take(&mut self.scene_buf);
        // 本表面缩放注入全局：应用在 paint 期光栅图标时读它出物理像素。
        set_surface_scale(self.scale);
        // 一帧分段计时（缺省关）：开帧前把开关交给树，出帧后按帧取回四段 —— 只在被读时才计时。
        self.app.set_frame_phases(frame_phases_enabled());
        let t_render = Instant::now();
        let scene_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.app.render_into(&self.engine, size, &mut scene_buf)
        }));
        if let Err(payload) = scene_result {
            log::error!("App::render panic，跳过本帧");
            report_panic(
                self.app,
                crate::errors::Phase::Render,
                "-",
                self.frame_count,
                &*payload,
            );
            self.scene_buf = scene_buf;
            return;
        }
        self.scene_buf = scene_buf;

        // 右键菜单叠加（主表面渲染，App 内容之上）。菜单坐标同样是内容坐标。
        if self.ctx_menu.is_visible() {
            self.ctx_menu
                .render(&self.app.theme(), &self.engine, &mut self.scene_buf);
        }
        // 主表面 = 整窗（tp-a2d）：元素树 / 菜单都按内容坐标排版，绘制前整体平移到内容原点；
        // 外框随后画在同一块主表面缓冲上（不再有子表面）。
        let content_origin = self.content_origin();
        if content_origin != Point::new(0.0, 0.0) {
            self.scene_buf.translate(content_origin);
        }
        if let Some(state) = self.chrome.as_mut() {
            let theme = self.app.theme();
            state.chrome.paint(&theme, &mut self.scene_buf);
        }
        let render_ms = t_render.elapsed().as_secs_f32() * 1000.0;
        // 只在显式诊断时记录纯 a 测试串长度，不记录任意用户文本。
        if std::env::var("KANESUMI_KEYREPEAT_TRACE").as_deref() == Ok("1") {
            for command in &self.scene_buf.commands {
                if let kanesumi_canvas::SceneCommand::Text { content, .. } = command
                    && let Some(len) = repeat_trace_len(content)
                {
                    log::debug!("keyrepeat_ascii_scene chars={len} frame={}", self.frame_count);
                }
            }
        }
        // 时间线：首帧 Scene 渲染完成（App::render_into 返回）。
        crate::timeline::note_once("first_frame_rendered");

        // 输出分派：layer-shell → CPU 光栅化 + SHM 提交；xdg-shell → wgpu 直出。
        // S4：本帧局部损坏矩形（CPU 光栅只重绘该区；GPU 直出全量，恒定消费）。
        let mut damage = self.take_damage();
        // 损伤与内容坐标同源：先加回内容原点。必须放在 Reveal 合并之前 ——
        // Scene 已在上面整体平移，`reveal_damage` 返回的是窗口坐标；旧写法在 Reveal
        // 分支里先转一次、这里又转一次，外框有内缩时 Reveal 损伤会二次平移落到错位。
        if content_origin != Point::new(0.0, 0.0) {
            damage = damage.map(|d| self.content_rect_to_window(d));
        }
        // Reveal：指针在动时，损伤 =（旧光圈 ∪ 新光圈）∩ 带 Reveal 命令的矩形。
        // 只会在 Scene 里确实有 Reveal 命令时返回；不触发布局、不重建 Scene。
        let reveal_light = self.reveal.light();
        if reveal_light != self.reveal_prev {
            if let Some(d) = self.scene_buf.reveal_damage(&self.reveal_prev, &reveal_light) {
                damage = Some(match damage {
                    Some(p) => union_rect(p, d),
                    None => d,
                });
            }
            self.reveal_prev = reveal_light;
        }
        // 外框重画（悬停 / 主题 / 配置变化）必然改动内容区之外：局部损伤覆盖不到，
        // 本帧退回整幅。
        let chrome_dirty = self.chrome.as_mut().is_some_and(|state| state.take_dirty());
        if chrome_dirty {
            damage = None;
        }
        if !target_valid {
            damage = None;
        }
        // 损伤归因（`KANESUMI_DAMAGE_TRACE=1`）：局部帧为什么退成整幅，只有这里同时看得到
        // 三个来源（外框脏 / 目标失效 / App 报的矩形）。缺省关，只在排查时开。
        if damage_trace_enabled() {
            log::info!(
                "damage_trace rect={damage:?} chrome_dirty={chrome_dirty} target_valid={target_valid} size={:.0}x{:.0}",
                size.width,
                size.height,
            );
        }
        // 零面积 = 这一帧什么都没变（元素树报告）：不光栅、不提交，也不登记 frame 回调。
        // GPU 路径同样适用：CanvasV2 对零面积损伤不 present，先登记的回调会卡在未提交状态，
        // 下一帧只能等 100 ms 超时（参 frame_clock::damage_skips_frame）。
        if crate::frame_clock::damage_skips_frame(damage, size) {
            return;
        }
        self.request_next_frame(qh);
        self.request_presentation_feedback(0, &self.surface.clone(), qh);
        // 主表面不透明区域（App 声明内容坐标）：必须在本帧 commit 之前下发；区域没变时
        // 这里零成本（比较后早退）。参 `LayerCommand::SetOpaqueRegion`。
        self.apply_main_opaque_region(content_origin, qh);
        let mut raster_ms = 0.0f32;
        let mut commit_ms = 0.0f32;
        let mut gpu_samples: Vec<kanesumi_render::GpuSample> = Vec::new();
        let mut acquire_ms: Option<f32> = None;
        let mut draws: Option<u32> = None;
        // dk3-perf：GPU 路径的分段由渲染器记（encode / submit / present / 上传），
        // CPU 路径在外壳侧按「光栅 = encode、写缓冲 = submit」对应。
        let mut gpu_timing: Option<crate::perf::FrameTiming> = None;
        let mut cpu_upload_bytes = 0u64;
        // C1.5 增量 / 损伤面积：GPU 取渲染器的实际剔除面积，CPU 按本帧 damage 矩形折算。
        // 写进逐帧日志（`inc=` / `dmg_pct=`）后，性能闸门才能按驱动段判「悬停是否仍整幅」。
        let mut c15_stats: Option<(bool, f32)> = None;
        if let Some(cpu) = self.cpu.as_mut() {
            cpu.set_reveal_light(reveal_light);
            let (pw, ph) = cpu.physical_size();
            let t = Instant::now();
            let rgba = cpu.render(&self.engine, &self.scene_buf, damage);
            raster_ms = t.elapsed().as_secs_f32() * 1000.0;
            // 上传量 = 本帧写进 SHM / dmabuf 的像素字节（损伤区；None = 整幅）。
            cpu_upload_bytes = damage.map_or_else(
                || (pw as u64) * (ph as u64) * 4,
                |d| {
                    let s = self.scale.max(1.0);
                    (d.size.width * s).round().max(0.0) as u64
                        * (d.size.height * s).round().max(0.0) as u64
                        * 4
                },
            );
            // xdg 的 CPU 回退固定 SHM（tp-a5 契约；KDE 下 CPU 写 dmabuf 会丢 frame
            // callback，主循环只能 100 ms 兜底）。layer 表面仍走 dmabuf 快路径。
            let t = Instant::now();
            if matches!(self.role.surface_kind(), SurfaceKind::XdgShell) {
                self.main_out.commit_shm(
                    qh,
                    self.shm.as_ref(),
                    &self.surface.clone(),
                    pw,
                    ph,
                    rgba,
                    self.scale,
                    damage,
                );
            } else {
                self.main_out.commit(
                    qh,
                    self.shm.as_ref(),
                    &self.dmabuf,
                    &self.surface.clone(),
                    pw,
                    ph,
                    rgba,
                    self.scale,
                    damage,
                );
            }
            commit_ms = t.elapsed().as_secs_f32() * 1000.0;
            self.main_throttle.on_frame_rendered();
        } else if let Some(r) = self.renderer.as_mut() {
            r.set_reveal_light(reveal_light);
            let t = Instant::now();
            r.render_with_damage(&self.engine, &self.scene_buf, damage);
            raster_ms = t.elapsed().as_secs_f32() * 1000.0;
            gpu_timing = Some(r.take_frame_timing());
            self.main_throttle.on_frame_rendered();
            gpu_samples = r.drain_gpu_samples();
            acquire_ms = r.take_acquire_ms();
            if let Some(n) = r.last_draws() {
                draws = Some(n);
            }
            if let Some((inc, dmg_pct, insts)) = r.last_c15_stats() {
                self.perf_main.record_c15(inc, dmg_pct, insts);
                c15_stats = Some((inc, dmg_pct));
            }
            if crate::canvas_v2::canvas_verify_enabled()
                && let SurfaceRenderer::V2(v2) = r
                && v2.should_verify()
                && let Some((bbox, px)) =
                    v2.verify_target_against_full(&self.engine, &self.scene_buf, damage)
            {
                append_canvas_verify(self.frame_count, damage, bbox, px);
            }
        }
        // 时间线：首次提交（CPU 主表面 → SHM/dmabuf；xdg → wgpu present）。
        crate::timeline::note_once("first_commit");
        self.perf_main.record(render_ms, raster_ms, commit_ms);
        if let Some(n) = draws {
            self.perf_main.record_draws(n);
        }
        if let Some(ms) = acquire_ms {
            self.perf_main.record_acquire(ms);
        }
        for sample in &gpu_samples {
            self.perf_main.record_gpu_sample(sample);
        }
        self.gpu_log_main
            .push_samples(gpu_samples.iter().map(|s| s.total_ms));
        crate::perf::maybe_log_gpu_passes("main", &gpu_samples);
        // dk3-perf：分段耗时 + 尖峰日志（>8 ms 一帧一行，含新建表面标记）。
        let cpu_path = gpu_timing.is_none();
        let mut timing = gpu_timing.unwrap_or_default();
        // 逐帧增量口径：GPU 用 CanvasV2 的实际剔除面积；CPU 用本帧 damage 矩形 ÷ 表面面积
        // （CPU 光栅只重画该区，语义一致）。都没有时留 None → 日志写 `n/a`。
        timing.inc = c15_stats.map(|(inc, _)| inc);
        timing.dmg_pct = c15_stats.map(|(_, pct)| pct).or_else(|| {
            let (w, h) = (size.width.max(1.0), size.height.max(1.0));
            match damage {
                Some(d) => Some(
                    (d.size.width.max(0.0) * d.size.height.max(0.0) / (w * h) * 100.0).min(100.0),
                ),
                None if self.cpu.is_some() => Some(100.0),
                None => None,
            }
        });
        timing.scene_ms = render_ms;
        // 场景四段（量测 / 排布 / 绘制 / 拼接）：开关关着时取不到，四者保持 0。
        // 外壳侧七段同表：K1 实测树内四段只占 0.22 ms，68 ms 的差额在这里才看得见。
        if let Some(p) = self.app.take_frame_phases() {
            timing.measure_ms = p.measure_ms;
            timing.arrange_ms = p.arrange_ms;
            timing.paint_ms = p.paint_ms;
            timing.compose_ms = p.compose_ms;
            timing.host_prep_ms = p.host_prep_ms;
            timing.host_popup_motion_ms = p.host_popup_motion_ms;
            timing.host_frame_ms = p.host_frame_ms;
            timing.host_commit_ms = p.host_commit_ms;
            timing.host_a11y_ms = p.host_a11y_ms;
            timing.host_popup_book_ms = p.host_popup_book_ms;
            timing.host_deliver_ms = p.host_deliver_ms;
            timing.phases_on = true;
        }
        timing.tick_ms = self.app.last_tick_ms();
        timing.scene_cmds = self.scene_buf.commands.len() as u32;
        if cpu_path {
            timing.encode_ms = raster_ms;
            timing.submit_ms = commit_ms;
            timing.upload_bytes = cpu_upload_bytes;
        }
        timing.new_surface = std::mem::take(&mut self.surface_created);
        self.perf_main.record_phases(&timing);
        let gpu_ms = self.gpu_log_main.take();
        crate::perf::maybe_spike_with_gpu(
            &self.perf_proc,
            &format!("{:?}", self.role),
            "main",
            &timing,
            gpu_ms,
        );
        // 掉帧计数：主表面本帧已提交（零面积早退分支不计）。参 perf.rs。
        crate::perf::pacing_present_named(
            &self.pacing_main_name(),
            Instant::now(),
            self.frame_clock.current_predicted_present(),
        );
        // 首帧提交后再交激活令牌：surface 已上屏，合成器可据此判定焦点来源。
        self.maybe_activate(qh);
    }

    /// 掉帧计数：声明主表面与各浮层的「动画进行中」状态（App::needs_redraw 语义 = 内容脏 /
    /// 动画推进中）。边沿触发：开始登记、结束落盘一行（未提交过帧则不落）。参 perf.rs。
    fn sync_pacing(&mut self) {
        let now = Instant::now();
        // 判据：本帧确实要渲染（dirty）且 App 报告动画推进中（needs_redraw）——否则 App 可能在
        // 空闲期持续报告 needs_redraw，把十几秒的空闲间隔误记成掉帧。
        let main_active = self.app.needs_redraw() && self.dirty;
        crate::perf::pacing_mark(&self.pacing_main_name(), main_active, now, now);
        for i in 0..self.floating.len() {
            let active = self.app.floating_needs_redraw(i) && self.floating_dirty[i];
            let name = self.pacing_floating_name(i);
            crate::perf::pacing_mark(&name, active, now, now);
        }
    }

    /// 主表面掉帧记录名（角色 + 表面）。
    fn pacing_main_name(&self) -> String {
        format!("{:?}:main", self.role)
    }

    /// 浮层掉帧记录名。
    fn pacing_floating_name(&self, idx: usize) -> String {
        format!("{:?}:floating{idx}", self.role)
    }

    /// 每 10s 且有新帧时把各表面三段耗时 p50/p95/max 追加到持久日志（默认开启）。
    fn maybe_flush_perf(&mut self) {
        self.flush_perf(false);
    }

    /// 刷新 perf 日志（`force = true` 用于外壳退出时无视 10s 节流落盘全部未写数据）。
    fn flush_perf(&mut self, force: bool) {
        let now = Instant::now();
        if !force && now.duration_since(self.perf_flush_at) < crate::perf::FLUSH_INTERVAL {
            return;
        }
        self.perf_flush_at = now;
        let role = format!("{:?}", self.role);
        let proc = self.perf_proc.clone();
        let mut out = String::new();
        if !self.perf_main.is_empty() {
            out.push_str(&crate::perf::format_line(&proc, &role, "main", &self.perf_main));
            self.perf_main.reset();
        }
        for i in 0..self.perf_floating.len() {
            if !self.perf_floating[i].is_empty() {
                let name = format!("floating{i}");
                out.push_str(&crate::perf::format_line(
                    &proc,
                    &role,
                    &name,
                    &self.perf_floating[i],
                ));
                self.perf_floating[i].reset();
            }
        }
        // dk3-perf：合成图层子表面（Dock 图标 / 亚克力、Launcher 背板…）。
        let mut layer_ids: Vec<u32> = self.perf_layers.keys().copied().collect();
        layer_ids.sort_unstable();
        for id in layer_ids {
            if let Some(p) = self.perf_layers.get_mut(&id)
                && !p.is_empty()
            {
                let name = format!("layer{id}");
                out.push_str(&crate::perf::format_line(&proc, &role, &name, p));
                p.reset();
            }
        }
        if !self.perf_im_popup.is_empty() {
            out.push_str(&crate::perf::format_line(
                &proc,
                &role,
                "im_popup",
                &self.perf_im_popup,
            ));
            self.perf_im_popup.reset();
        }
        if !self.perf_popup.is_empty() {
            out.push_str(&crate::perf::format_line(
                &proc,
                &role,
                "popup",
                &self.perf_popup,
            ));
            self.perf_popup.reset();
        }
        if out.is_empty() {
            return;
        }
        // 首行自证：实际 MSAA 采样数 + GPU 计时是否开启 + one_canvas=on|off（A/B 必须能从日志分辨档位）。
        if !self.perf_header_done {
            self.perf_header_done = true;
            let gpu_ok = self
                .renderer
                .as_ref()
                .map(|r| r.gpu_timing_supported())
                .or_else(|| {
                    self.floating
                        .iter()
                        .find_map(|f| f.renderer.as_ref().map(|r| r.gpu_timing_supported()))
                })
                .or_else(|| {
                    self.im_popup
                        .as_ref()
                        .and_then(|p| p.renderer.as_ref().map(|r| r.gpu_timing_supported()))
                })
                .or_else(|| {
                    self.popups
                        .iter()
                        .find_map(|p| p.renderer.as_ref().map(|r| r.gpu_timing_supported()))
                })
                .unwrap_or(false);
            let msaa = self
                .renderer
                .as_ref()
                .map(|r| r.msaa_samples())
                .or_else(|| {
                    self.floating
                        .iter()
                        .find_map(|f| f.renderer.as_ref().map(|r| r.msaa_samples()))
                })
                .or_else(|| {
                    self.im_popup
                        .as_ref()
                        .and_then(|p| p.renderer.as_ref().map(|r| r.msaa_samples()))
                })
                .or_else(|| {
                    self.popups
                        .iter()
                        .find_map(|p| p.renderer.as_ref().map(|r| r.msaa_samples()))
                });
            out.insert_str(
                0,
                &crate::perf::format_header(
                    &proc,
                    msaa,
                    gpu_ok,
                    crate::platform::canvas_v2_enabled(),
                    crate::renderer_policy::one_canvas(),
                ),
            );
        }
        if let Some(path) = crate::perf::state_log_path("ether-harness-perf.log") {
            crate::perf::write_log(&path, &out);
        }
    }

    /// 为表面请求下一次提交的 wp_presentation feedback。
    fn request_presentation_feedback(
        &self,
        surface_id: usize,
        surface: &wl_surface::WlSurface,
        qh: &QueueHandle<Self>,
    ) {
        send_presentation_feedback(
            self.presentation.as_ref(),
            self.frame_clock.current_predicted_present(),
            surface_id,
            surface,
            qh,
        );
    }

    /// 请求下一帧 callback（须在 commit 之前，与本次提交对应）。去重：一帧只注册
    /// 一个 callback，`frame_pending` 标记，`CompositorHandler::frame` 到达时清除。
    /// ⚠ 回调仅作 vsync 提示（置 dirty）；丢失不再致命（TOPBAR_RENDER_REFACTOR I-2）。
    fn request_next_frame(&mut self, qh: &QueueHandle<Self>) {
        if self.frame_pending {
            return;
        }
        let s = self.surface.clone();
        s.frame(qh, s.clone());
        self.frame_pending = true;
        self.main_throttle.on_request_callback(Instant::now());
    }

    /// 主表面输入：右键菜单优先路由（参 CONTEXT_MENU_SPEC §Ⅵ.2）→ 未消费才投给 App。
    /// - 菜单关着 + 右键**释放**（正典 §Ⅱ/§Ⅵ `WM_CONTEXTMENU`）→ `App::context_menu(x, y)`
    ///   取内容：Some → 树弹层承载（`App::open_context_popup`，`TreeHost` 实现）；旧 App
    ///   返回 false → 旧叠加渲染路径开菜单；None → 右键照常投递（App 自处理）。
    /// - 菜单开着 → 事件喂状态机（悬停/点选/LightDismiss/Esc/再右键），点选 → `on_context_command`。
    fn emit_input(&mut self, event: InputEvent) {
        // 按键计数：按键按住期间 Move 恒置脏（拖拽/滑杆拖动需逐帧回馈，不套用门控）。
        if let InputEvent::PointerPressed { .. } = &event {
            self.pointer_buttons += 1;
        }
        if let InputEvent::PointerReleased { .. } | InputEvent::PointerLeft = &event {
            self.pointer_buttons = self.pointer_buttons.saturating_sub(1);
        }

        // S1 输入门控：纯 Move 且无按键 → 路由前后比对「悬停语义签名」——
        // 菜单激活时以菜单自身签名为准；否则用 App::hover_signature（None → 旧行为）。
        let is_move = matches!(event, InputEvent::PointerMoved { .. });
        let app_sig_before = if is_move { self.app.hover_signature() } else { None };
        let menu_sig_before = self.ctx_menu.interaction_signature();
        // S4：菜单悬停旧高亮矩形（损坏区 = 旧 ∪ 新，局部重绘）。
        let menu_damage_before = if is_move && self.ctx_menu.is_visible() {
            self.ctx_menu.hovered_rects()
        } else {
            Vec::new()
        };

        let action = {
            // 仅「菜单关着 + 右键**释放**」才请求 App 内容（INTERACTION_CANON §Ⅱ/§Ⅵ，
            // Win32 `WM_CONTEXTMENU`：释放弹菜单、目标 = 按下命中项；按下照常投递）。
            // &mut app 与 &mut ctx 分开借用，逐段顺序取。
            let items = if !self.ctx_menu.is_visible() {
                if let InputEvent::PointerReleased {
                    x, y, button: PointerButton::Right, ..
                } = &event
                {
                    // 错误边界（P0-4）：App 构造菜单时 panic 不得杀掉整个客户端进程。
                    guard("context_menu", || self.app.context_menu(*x, *y)).flatten()
                } else {
                    None
                }
            } else {
                None
            };
            // 树弹层承载优先（E4 菜单族入树，n1104-e4 步骤 3）：`TreeHost` 把菜单开进
            // 元素树覆盖层，弹层表面由外壳承载 —— 矮表面（Dock / TopBar）不再被裁剪；
            // 旧 App（无树）返回 false → 退回旧叠加渲染路径（`ContextMenuState`，E5 前保留）。
            let carried = match (&event, &items) {
                (InputEvent::PointerReleased { x, y, .. }, Some(items)) => guard(
                    "open_context_popup",
                    || self.app.open_context_popup(items.clone(), *x, *y),
                )
                .unwrap_or(false),
                _ => false,
            };
            let screen = Rect::new(0.0, 0.0, self.width, self.height);
            if carried {
                ContextMenuAction::Consumed
            } else {
                self.ctx_menu
                    .route_main_event(Some(&self.engine), &event, screen, items)
            }
        };
        match action {
            ContextMenuAction::PassThrough => {
                // 未消费 → 正常投递 App（错误边界隔离）。
                // 事件种类 / 坐标先取出来（不分配）：panic 后 `event` 已被 move 走，
                // 而结构化日志的 `event` 字段要写明当时是哪种事件、在哪个位置。
                let kind = event.kind();
                let pos = event.position();
                let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    self.app.handle_input(event);
                }));
                if let Err(payload) = ok {
                    log::error!("App::handle_input panic，已隔离");
                    let event_text = match pos {
                        Some((x, y)) => format!("{kind}@({x:.1},{y:.1})"),
                        None => kind.to_string(),
                    };
                    report_panic(
                        self.app,
                        crate::errors::Phase::HandleInput,
                        &event_text,
                        self.frame_count,
                        &*payload,
                    );
                }
            }
            ContextMenuAction::Consumed => {}
            ContextMenuAction::Activate(path) => {
                let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    self.app.on_context_command(&path);
                }))
                .is_ok();
                if !ok {
                    log::error!("App::on_context_command panic，已隔离");
                }
            }
        }

        // S1 门控判定：纯 Move + 无按键时按签名决定是否置脏（I-4 兜底保留：
        // 输入独立于渲染循环，循环死亡不再导致输入失效 —— 签名无签名app fallback 置脏）。
        if is_move && self.pointer_buttons == 0 {
            let menu_active = self.ctx_menu.is_visible();
            let changed = if menu_active {
                menu_sig_before != self.ctx_menu.interaction_signature()
            } else if let Some(sig0) = app_sig_before {
                sig0 != self.app.hover_signature().unwrap_or(sig0)
            } else {
                true // App 未提供签名 → 保持旧行为（每次 Move 都重绘）。
            };
            if changed {
                self.dirty = true;
                // S4：菜单悬停变化 → 局部损坏 = 旧高亮 ∪ 新高亮（避免残影）。
                if menu_active {
                    for r in menu_damage_before {
                        self.accumulate_damage(r);
                    }
                    for r in self.ctx_menu.hovered_rects() {
                        self.accumulate_damage(r);
                    }
                }
            }
        } else {
            self.dirty = true;
        }
    }

    /// 表面焦点变化通知：`App::focus_changed`（失焦关闭弹层，错误边界隔离）。
    /// 同时关闭 harness 自持的右键菜单（失焦残留：Alt+Tab / 点击其他窗口后菜单不隐）。
    fn notify_focus_changed(&mut self, focused: bool) {
        if !focused {
            self.ctx_menu.close();
            // tp-b8 接入点：失焦即落盘应用设置（原子写，幂等；TreeHost 侧也有一份，
            // 供不经外壳 run() 的宿主使用；sync_all 幂等，重复无害）。
            kanesumi_platform::settings_store::sync_all();
        }
        let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.app.focus_changed(focused);
        }))
        .is_ok();
        if !ok {
            log::error!("App::focus_changed panic，已隔离");
        }
    }

    /// IME 幂等 reconcile（参 IME_WIRING_PLAN 阶段 D）：
    /// 期望 = `ime_focus_surface && App::ime_focus().is_some()`；与已发送状态不一致才
    /// enable/disable；上下文（周边文本/内容类型/光标矩形）有变化才重灌 + commit。
    ///
    /// 调用点：每帧 `App::update` 后 + wl_keyboard/text-input enter/leave + done 派发后。
    /// 无 text-input 对象（合成器缺 manager）→ 空操作。
    fn reconcile_ime(&mut self) {
        let Some(ti) = self.text_input.clone() else {
            return;
        };
        let focus_control = guard("ime_focus", || self.app.ime_focus())
            .flatten()
            .is_some();
        let want = self.ime_focus_surface && focus_control;

        // 使能状态翻转才发 enable/disable（幂等，避免协议流量）。
        let action = compute_ime_action(self.ime_focus_surface, focus_control, self.ime_enabled);
        if !self.ime_reconcile_gate.allows_context_update(action) {
            return;
        }
        if let Some(action) = action {
            self.ime_enabled = matches!(action, ImeAction::Enable);
            match action {
                ImeAction::Enable => ti.enable(),
                ImeAction::Disable => {
                    ti.disable();
                    ti.commit();
                    self.commit_serial += 1;
                    self.ime_context_cache = None;
                    // 失能：清除组合态（App 可能仍显示 preedit）。
                    self.emit_input(InputEvent::Preedit {
                        text: String::new(),
                        cursor_byte: None,
                    });
                    return;
                }
            }
        }

        if !want {
            return;
        }

        // 上下文无变化 → 不重灌（避免每帧 set_surrounding_text + commit）。
        let ctx = guard("ime_focus", || self.app.ime_focus())
            .flatten()
            .unwrap_or_default();
        if self.ime_context_cache.as_ref() == Some(&ctx) {
            return;
        }
        self.ime_context_cache = Some(ctx.clone());
        self.push_ime_context(&ti, &ctx);
        ti.commit();
        self.commit_serial += 1;
    }

    /// 灌 IME 上下文：周边文本（密码不外发）+ 内容类型 + 光标矩形。
    fn push_ime_context(&mut self, ti: &ZwpTextInputV3, ctx: &ImeContext) {
        if !ctx.surrounding_before.is_empty() || !ctx.surrounding_after.is_empty() {
            let text = format!("{}{}", ctx.surrounding_before, ctx.surrounding_after);
            ti.set_surrounding_text(text, ctx.cursor_byte as i32, ctx.anchor_byte as i32);
        }
        // 内容提示 → content_hint / content_purpose（阶段 E：Password 自禁候选窗）。
        let (hint, purpose) = match ctx.content_hint {
            ImeContentHint::Normal => (ContentHint::None, ContentPurpose::Normal),
            ImeContentHint::Password => (
                ContentHint::SensitiveData | ContentHint::HiddenText,
                ContentPurpose::Password,
            ),
            ImeContentHint::Digits => (ContentHint::None, ContentPurpose::Digits),
            // 未知内容提示按普通文本处理（行为不变）。
            _ => (ContentHint::None, ContentPurpose::Normal),
        };
        ti.set_content_type(hint, purpose);
        // 光标矩形：内容坐标 → 主表面坐标（IME 候选窗按主表面坐标摆放，tp-a2d §设计 3）。
        let r = self.content_rect_to_window(ctx.caret_rect);
        ti.set_cursor_rectangle(
            r.origin.x as i32,
            r.origin.y as i32,
            r.size.width as i32,
            r.size.height as i32,
        );
    }

    /// 主表面倍率来源刷新：按 `select_scale` 的优先级选值后走 `apply_scale`。
    ///
    /// 三条来源分属不同协议、到达顺序不固定（`WAYLAND_DEBUG` 实测：sway 启动时
    /// preferred_buffer_scale 与 fractional preferred_scale 同一批到达），所以统一收到
    /// 这里再挑，避免「后到的整数通告把分数倍率盖回 2」。
    fn refresh_main_scale(&mut self) {
        if let Some((scale, _)) = select_scale(self.fractional_hint, self.buffer_hint) {
            self.apply_scale(scale);
        }
    }

    /// 应用新缩放：重配渲染器物理尺寸 + buffer_scale。
    ///
    /// 无 `wp_viewport` 的表面只能经整数 `buffer_scale` 通报倍率，故其**光栅倍率必须
    /// 等于通报值**（分数向上取整）。若按 1.5 光栅却通报 2，合成器会把内容当 2 倍缩半 →
    /// 尺寸错 25% 且整体发糊（2026-11-06 E495 实机现象）。根因与修法参 docs/HIDPI_PLAN.md §Ⅰ。
    fn apply_scale(&mut self, scale: f32) {
        if scale <= 0.0 || !scale.is_finite() {
            return;
        }
        let scale = effective_raster_scale(scale, self.viewport.is_some());
        self.scale = scale;
        // 图标等应用侧预光栅资产按此缩放出物理像素（参 kanesumi-canvas scale 模块）。
        set_surface_scale(scale);
        // 缓冲按整窗尺寸（CSD 时含外框），不是内容尺寸。
        let surface = self.main_surface_size();
        if let Some(r) = self.renderer.as_mut() {
            r.resize(surface.width, surface.height, scale);
        }
        if let Some(cpu) = self.cpu.as_mut() {
            cpu.resize(surface.width, surface.height, scale);
        }
        self.dirty = true; // 缩放变化 → 呈现新尺寸（I-3）。
        if let Some(viewport) = self.viewport.as_ref() {
            viewport.set_destination(
                surface.width.round().max(1.0) as i32,
                surface.height.round().max(1.0) as i32,
            );
            self.surface.set_buffer_scale(1);
        } else {
            self.surface.set_buffer_scale(scale.round().max(1.0) as i32);
        }
    }

    fn apply_surface_scale(&mut self, surface: &wl_surface::WlSurface, scale: f32) {
        if *surface == self.surface {
            self.apply_scale(scale);
            return;
        }
        if let Some(popup) = self.im_popup.as_mut()
            && popup.surface == *surface
        {
            // 候选窗没有 wp_viewport（input-method popup 只走整数 buffer_scale），
            // 按整数倍率光栅，避免 1.5× 下候选文字被缩糊。
            let scale = effective_raster_scale(scale, false);
            popup.surface.set_buffer_scale(scale.round().max(1.0) as i32);
            if let Some(cpu) = popup.cpu.as_mut() {
                cpu.resize(popup.width, popup.height, scale);
            }
            if let Some(r) = popup.renderer.as_mut() {
                r.resize(popup.width, popup.height, scale);
            }
            self.im_popup_dirty = true;
            return;
        }
        let Some(index) = self.floating_idx(surface) else {
            return;
        };
        let floating = &mut self.floating[index];
        let scale = effective_raster_scale(scale, floating.viewport.is_some());
        floating.scale = scale;
        set_surface_scale(scale);
        if let Some(viewport) = floating.viewport.as_ref() {
            viewport.set_destination(
                floating.width.round().max(1.0) as i32,
                floating.height.round().max(1.0) as i32,
            );
            floating.surface.set_buffer_scale(1);
        } else {
            floating
                .surface
                .set_buffer_scale(scale.round().max(1.0) as i32);
        }
        if let Some(cpu) = floating.cpu.as_mut() {
            cpu.resize(floating.width, floating.height, scale);
        }
        if let Some(r) = floating.renderer.as_mut() {
            r.resize(floating.width, floating.height, scale);
        }
    }

    /// 应用新逻辑内容尺寸。
    ///
    /// `width` / `height` 是**内容区**尺寸（元素树坐标系）；主表面缓冲按整窗尺寸出
    /// （CSD 时 = 内容 + 外框内缩），所以渲染器 / viewport 一律取 [`Shell::main_surface_size`]。
    fn apply_size(&mut self, width: f32, height: f32) {
        if width > 0.0 {
            self.width = width;
        }
        if height > 0.0 {
            self.height = height;
        }
        let surface = self.main_surface_size();
        if let Some(r) = self.renderer.as_mut() {
            r.resize(surface.width, surface.height, self.scale);
        }
        if let Some(cpu) = self.cpu.as_mut() {
            cpu.resize(surface.width, surface.height, self.scale);
        }
        if let Some(viewport) = self.viewport.as_ref() {
            viewport.set_destination(
                surface.width.round().max(1.0) as i32,
                surface.height.round().max(1.0) as i32,
            );
        }
    }
}

impl Dispatch<WpFractionalScaleManagerV1, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &WpFractionalScaleManagerV1,
        _event: <WpFractionalScaleManagerV1 as Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WpFractionalScaleV1, FractionalScaleData> for Shell {
    fn event(
        state: &mut Self,
        _proxy: &WpFractionalScaleV1,
        event: <WpFractionalScaleV1 as Proxy>::Event,
        data: &FractionalScaleData,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if let FractionalScaleEvent::PreferredScale { scale } = event {
            let scale = scale as f32 / 120.0;
            if data.surface == state.surface {
                state.fractional_hint = Some(scale);
                state.refresh_main_scale();
            } else {
                state.apply_surface_scale(&data.surface, scale);
            }
        }
    }
}

impl Dispatch<WpViewporter, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &WpViewporter,
        _event: <WpViewporter as Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WpViewport, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &WpViewport,
        _event: <WpViewport as Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct PresentationFeedbackData {
    pub surface_id: usize, // 0 = main, 1.. = floating (index + 1)
    pub target: Option<Instant>,
}

fn send_presentation_feedback(
    pres: Option<&wp_presentation::WpPresentation>,
    target: Option<Instant>,
    surface_id: usize,
    surface: &wl_surface::WlSurface,
    qh: &QueueHandle<Shell>,
) {
    if let Some(pres) = pres {
        let data = PresentationFeedbackData {
            surface_id,
            target,
        };
        pres.feedback(surface, qh, data);
    }
}

impl Dispatch<wp_presentation::WpPresentation, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &wp_presentation::WpPresentation,
        _event: <wp_presentation::WpPresentation as Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wp_presentation_feedback::WpPresentationFeedback, PresentationFeedbackData> for Shell {
    fn event(
        st: &mut Self,
        _proxy: &wp_presentation_feedback::WpPresentationFeedback,
        ev: <wp_presentation_feedback::WpPresentationFeedback as Proxy>::Event,
        data: &PresentationFeedbackData,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match ev {
            wp_presentation_feedback::Event::Presented {
                tv_sec_hi,
                tv_sec_lo,
                tv_nsec,
                refresh,
                ..
            } => {
                let sec = ((tv_sec_hi as u64) << 32) | (tv_sec_lo as u64);
                let mono = std::time::Duration::new(sec, tv_nsec);
                let presented_at = st.frame_clock.mono_base().instant_of(mono);
                st.frame_clock.on_presented(presented_at, refresh);
                if refresh > 0 {
                    crate::perf::pacing_set_period(std::time::Duration::from_nanos(refresh as u64));
                }
                let err_us = if let Some(target) = data.target {
                    if presented_at >= target {
                        presented_at.duration_since(target).as_secs_f64() * 1_000_000.0
                    } else {
                        target.duration_since(presented_at).as_secs_f64() * 1_000_000.0
                    }
                } else {
                    0.0
                };
                let surface_name = if data.surface_id == 0 {
                    st.pacing_main_name()
                } else {
                    st.pacing_floating_name(data.surface_id - 1)
                };
                crate::perf::pacing_feedback(&surface_name, err_us as f32);
            }
            wp_presentation_feedback::Event::Discarded => {
                st.frame_clock.on_discarded();
            }
            _ => {}
        }
    }
}

// ── CompositorHandler ────────────────────────────────────────────────────

impl CompositorHandler for Shell {
    fn scale_factor_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        surface: &wl_surface::WlSurface,
        new_factor: i32,
    ) {
        if new_factor <= 0 {
            return;
        }
        if *surface == self.surface {
            self.buffer_hint = Some(new_factor as f32);
            self.refresh_main_scale();
            return;
        }
        if let Some(index) = self.floating_idx(surface)
            && self.floating[index].viewport.is_none()
        {
            self.apply_surface_scale(surface, new_factor as f32);
        }
    }

    fn transform_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _new_transform: wl_output::Transform,
    ) {
    }

    fn frame(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        surface: &wl_surface::WlSurface,
        _time: u32,
    ) {
        // vsync 提示（I-2 / F3 帧时钟采样与节流）：
        // - 记录回调时刻供 FrameClock 预测下一次呈现；
        // - 状态机置位 callback_received 放行下一帧，一个回调最多一帧。
        let now = Instant::now();
        if *surface == self.surface {
            self.frame_pending = false;
            self.frame_clock.on_frame_callback(now);
            self.main_throttle.on_frame_callback();
            self.dirty = self.dirty || self.app.needs_redraw() || !self.coalescer.is_empty();
        } else if let Some(idx) = self.floating_idx(surface) {
            if idx < self.floating_throttle.len() {
                self.floating_throttle[idx].on_frame_callback();
            }
            self.floating_dirty[idx] = self.floating_dirty[idx]
                || self.app.floating_needs_redraw(idx)
                || !self.coalescer.is_empty();
        }
    }

    fn surface_enter(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _output: &wl_output::WlOutput,
    ) {
    }

    fn surface_leave(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _output: &wl_output::WlOutput,
    ) {
    }
}

// ── OutputHandler ────────────────────────────────────────────────────────

impl OutputHandler for Shell {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }

    fn new_output(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
    }

    fn update_output(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
    }

    fn output_destroyed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
    }
}

// ── WindowHandler（xdg-shell）────────────────────────────────────────────

impl WindowHandler for Shell {
    fn request_close(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _window: &Window) {
        self.running = false;
    }

    fn configure(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _window: &Window,
        configure: WindowConfigure,
        _serial: u32,
    ) {
        crate::timeline::note_once("configure_enter");
        // configure 给的是**主表面（整窗）**尺寸（tp-a2c §3）；没给新尺寸（纯状态变化）时
        // 沿用当前主表面尺寸，而不是内容尺寸。
        let current = self.main_surface_size();
        let window = Size::new(
            configure
                .new_size
                .0
                .map(|v| v.get() as f32)
                .unwrap_or(current.width),
            configure
                .new_size
                .1
                .map(|v| v.get() as f32)
                .unwrap_or(current.height),
        );
        // 装饰模式：记录并在变化时写一次诊断；Auto 策略据此启用/关闭外框。
        if self.decoration_mode != Some(configure.decoration_mode) {
            self.decoration_mode = Some(configure.decoration_mode);
            let client = self
                .csd_policy
                .draws_client_chrome(configure.decoration_mode == DecorationMode::Client);
            log::info!(
                "窗口装饰模式：{:?}（策略 {:?}，{}）",
                configure.decoration_mode,
                self.csd_policy,
                if client { "绘制自绘外框" } else { "沿用服务端装饰" }
            );
        }
        // Reveal：失活关光（任务书 §三-3）。Wayland 的 xdg configure 带 activated。
        self.window_active = configure.is_activated();
        self.refresh_reveal_enabled();
        // CSD：主表面就是整窗。`sync_chrome` 按外框内缩算内容矩形、设窗口几何、
        // 按整窗尺寸重配缓冲（尺寸语义见 `chrome::content_size_from_window`）。
        self.last_chrome_configure = Some((
            window,
            configure.is_maximized(),
            configure.is_fullscreen(),
            configure.is_activated(),
            configure.decoration_mode == DecorationMode::Client,
        ));
        self.sync_chrome(
            window,
            configure.is_maximized(),
            configure.is_fullscreen(),
            configure.is_activated(),
            configure.decoration_mode == DecorationMode::Client,
        );
        if self.chrome.is_none() {
            // 服务端装饰：内容 = 主表面，偏移 0（逐像素与旧行为一致）。
            self.apply_size(window.width, window.height);
            if let Some(win) = self.window.as_ref() {
                win.set_window_geometry(
                    0,
                    0,
                    window.width.round().max(1.0) as u32,
                    window.height.round().max(1.0) as u32,
                );
            }
        }
        // 合成器回报的窗口状态（已去重）：应用据此更新自己的状态读数。
        let state = WindowState {
            maximized: configure.is_maximized(),
            fullscreen: configure.is_fullscreen(),
            activated: configure.is_activated(),
            tiled: configure.is_tiled(),
            width: self.width,
            height: self.height,
        };
        if let Some(state) = self.window_sync.take_event(state) {
            self.app.on_window_state(state);
        }
        // 首 configure：延迟创建渲染器（surface 已配置；此前 wgpu 会 SURFACE_LOST）。
        if self.renderer.is_none() && self.cpu.is_none() {
            self.ensure_renderer();
            if !self.running {
                return;
            }
        }
        if !self.configured {
            self.configured = true;
            crate::timeline::note_once("first_configure");
            // 验收开关：首 configure 后按 `KANESUMI_WINDOW_START=maximized|fullscreen`
            // 请求一次窗口状态（无法注入指针时用它验 CSD 去边线 / 全屏路径）。
            if let Ok(state) = std::env::var("KANESUMI_WINDOW_START")
                && let Some(win) = self.window.as_ref()
            {
                match state.as_str() {
                    "maximized" => win.set_maximized(),
                    "fullscreen" => win.set_fullscreen(None),
                    _ => {}
                }
            }
            // 首帧：置脏 → 主循环渲染 + commit（I-1：无条件成功）。
            self.dirty = true;
        } else {
            // 尺寸变化 → 呈现新内容（I-3）。
            self.dirty = true;
        }
    }
}

// ── LayerShellHandler（layer-shell）──────────────────────────────────────

impl LayerShellHandler for Shell {
    fn closed(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _layer: &LayerSurface) {
        self.running = false;
    }

    fn configure(
        &mut self,
        _conn: &Connection,
        qh: &QueueHandle<Self>,
        layer: &LayerSurface,
        configure: LayerSurfaceConfigure,
        _serial: u32,
    ) {
        // 浮层 surface configure。
        if let Some(idx) = self.floating_idx_by_layer(layer) {
            let (w, h) = configure.new_size;
            // 全屏浮层：合成器 configure 常给高度 0（强制 (lw,0)）→ 用输出逻辑尺寸。
            let out_size = if h == 0 { self.output_logical_size() } else { None };
            let f = &mut self.floating[idx];
            // ⚠ 固定宽度浮层（Dock 右键菜单）保持 spec.width，不用合成器强制宽度
            //   （Ether 合成器对所有 layer surface 强制 (lw,0)）→ 否则菜单被拉成全宽。
            if w > 0 && f.fullscreen {
                f.width = w as f32;
            }
            if h > 0 {
                f.height = h as f32;
            } else if f.fullscreen {
                if let Some((ow, oh)) = out_size {
                    f.width = ow as f32;
                    f.height = oh as f32;
                }
            }
            if let Some(cpu) = f.cpu.as_mut() {
                cpu.resize(f.width, f.height, f.scale);
            }
            if let Some(r) = f.renderer.as_mut() {
                r.resize(f.width, f.height, f.scale);
            }
            if let Some(viewport) = f.viewport.as_ref()
                && f.width > 0.0
                && f.height > 0.0
            {
                viewport.set_destination(
                    f.width.round().max(1.0) as i32,
                    f.height.round().max(1.0) as i32,
                );
            }
            if !f.configured {
                f.configured = true;
                // 首帧：浮层脏 → 主循环渲染 + 提交。
                self.floating_dirty[idx] = true;
                let s = f.surface.clone();
                s.frame(qh, s.clone());
            } else {
                // 尺寸变化 → 呈现新内容（I-3）。
                self.floating_dirty[idx] = true;
            }
            return;
        }
        // 主 surface configure。
        let (w, h) = configure.new_size;
        if w > 0 {
            self.width = w as f32;
        }
        // 优先已主动请求的高度（面板展开/收起无需等合成器 configure 往返，
        // 参旧 topbar.rs pending_height 模式）。
        if let Some(ph) = self.pending_height.take() {
            self.height = ph;
        } else if h > 0 {
            self.height = h as f32;
        }
        // 合成器给了新尺寸 → 窗口几何跟着主表面走（同创建时的理由）。
        if let Some(win) = self.window.as_ref() {
            win.set_window_geometry(
                0,
                0,
                self.width.round().max(1.0) as u32,
                self.height.round().max(1.0) as u32,
            );
        }
        // 首 configure：延迟创建渲染器（surface 已配置、尺寸已知）。
        if self.renderer.is_none() && self.cpu.is_none() {
            self.ensure_renderer();
            if !self.running {
                return;
            }
        }
        if let Some(r) = self.renderer.as_mut() {
            r.resize(self.width, self.height, self.scale);
        }
        if let Some(cpu) = self.cpu.as_mut() {
            cpu.resize(self.width, self.height, self.scale);
        }
        if let Some(viewport) = self.viewport.as_ref() {
            viewport.set_destination(
                self.width.round().max(1.0) as i32,
                self.height.round().max(1.0) as i32,
            );
            self.surface.set_buffer_scale(1);
        } else {
            self.surface
                .set_buffer_scale(self.scale.round().max(1.0) as i32);
        }
        // 首帧或尺寸变化：置脏 → 主循环渲染 + commit（I-1）。
        self.dirty = true;
        if !self.configured {
            self.configured = true;
            crate::timeline::note_once("first_configure");
        }
    }
}

// ── SeatHandler / PointerHandler ─────────────────────────────────────────

impl SeatHandler for Shell {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat_state
    }

    fn new_seat(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _seat: wl_seat::WlSeat) {}

    fn new_capability(
        &mut self,
        _conn: &Connection,
        qh: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if self.seat.is_none() {
            self.seat = Some(seat.clone());
        }
        if self.data_device.is_none()
            && let Some(manager) = self.data_device_manager.as_ref()
        {
            self.data_device = Some(manager.get_data_device(qh, &seat));
        }
        if self.primary_device.is_none()
            && let Some(manager) = self.primary_manager.as_ref()
        {
            self.primary_device = Some(manager.get_device(&seat, qh, ()));
        }
        if capability == Capability::Pointer && self.pointer.is_none() {
            let pointer = self
                .seat_state
                .get_pointer(qh, &seat)
                .expect("指针设备获取失败");
            if let Some(manager) = self.cursor_shape_manager.as_ref() {
                self.cursor_shape_device = Some(manager.get_pointer(&pointer, qh, GlobalData));
            }
            self.pointer = Some(pointer);
        }
        // 触摸（tp-b5）：合成器通告 Touch 能力才建 wl_touch；无触摸设备零成本。
        if capability == Capability::Touch && self.touch.is_none() {
            match self.seat_state.get_touch(qh, &seat) {
                Ok(touch) => self.touch = Some(touch),
                Err(err) => log::warn!("wl_touch 获取失败：{err:?}，触摸输入不可用"),
            }
        }
        if capability == Capability::Keyboard && self.keyboard.is_none() {
            // 绑定键盘（xkbcommon keymap）→ 表面持焦点时 KeyPressed 事件推进。
            if let Ok(keyboard) = self.seat_state.get_keyboard(qh, &seat, None) {
                self.keyboard = Some(keyboard);
            }
            // per-seat text-input 对象（合成器缺 manager 时 None，App 降级裸 KeyPressed）。
            if self.text_input.is_none()
                && let Some(manager) = self.text_input_manager.as_ref()
            {
                let ti = manager.get_text_input(&seat, qh, ());
                self.text_input = Some(ti);
            }
            // per-seat input-method 对象（引擎宿主）+ grab keyboard。
            if self.input_method.is_none()
                && let Some(manager) = self.input_method_manager.as_ref()
            {
                let im = manager.get_input_method(&seat, qh, ());
                // grab_keyboard：引擎接收合成器转发的硬件键盘。
                let grab = im.grab_keyboard(qh, ());
                self.im_keyboard_grab = Some(grab);
                self.input_method = Some(im);
            }
            // per-seat 虚拟键盘（重放未消费按键给焦点客户端）。
            if self.virtual_keyboard.is_none()
                && let Some(manager) = self.vk_manager.as_ref()
            {
                let vk = manager.create_virtual_keyboard(&seat, qh, ());
                self.virtual_keyboard = Some(vk);
            }
        }
    }

    fn remove_capability(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _seat: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if capability == Capability::Pointer
            && let Some(ptr) = self.pointer.take()
        {
            ptr.release();
        }
        if capability == Capability::Keyboard
            && let Some(kb) = self.keyboard.take()
        {
            kb.release();
        }
        if capability == Capability::Touch
            && let Some(touch) = self.touch.take()
        {
            touch.release();
            // 设备拔掉时把在按的触点按取消结算，避免元素树留着按下态。
            let ids = std::mem::take(&mut self.touch_points);
            for (id, _) in ids {
                self.route_input(None, InputEvent::TouchCancel { id: id as u32 });
            }
        }
    }

    fn remove_seat(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _seat: wl_seat::WlSeat) {
    }
}

/// 把 SCTK 的一次轴事件（含 `axis_source` / `axis_stop` / 离散步）汇成外壳 [`InputEvent`]，
/// 按顺序推入 `out`。
///
/// 分流：离散滚轮 → 旧 [`InputEvent::Scroll`]（传统 App 行为不变，元素树 `TreeHost` 等价转
/// `Wheel`/`Update` 平滑）；触控板 / 连续源 → [`InputEvent::ScrollInput`] 携带
/// [`ScrollSource`]（跟手）；`axis_stop`（手指离开）→ `ScrollInput` 的 `End` 阶段（惯性起点）。
/// 无位移且非停止时 `out` 不变（忽略）。
///
/// 注 1：同一帧可能既有位移又有 `axis_stop`——此时先推位移的 `Update` 再推 `End`，否则手指
/// 离开那一帧的最后一段跟手位移会被丢掉（参 docs/research/fix6/fix6-2.md）。
///
/// 注 2：SCTK 0.19 未暴露 `wl_pointer.axis_value120`（高精度滚轮），高精度设备只能经
/// `axis` 的 `absolute` / `discrete` 近似。本文件仅 Linux，**未在 Windows 编译**，待 Arch 验证。
fn axis_to_input(
    horizontal: &AxisScroll,
    vertical: &AxisScroll,
    source: Option<wl_pointer::AxisSource>,
    modifiers: Modifiers,
    step: f32,
    out: &mut Vec<InputEvent>,
) {
    let has_discrete = vertical.discrete != 0 || horizontal.discrete != 0;
    // `axis_source` 缺省（None）：带离散步按滚轮，否则按触控板连续。
    let scroll_source = match source {
        Some(wl_pointer::AxisSource::Finger) => ScrollSource::Finger,
        Some(wl_pointer::AxisSource::Continuous) => ScrollSource::Continuous,
        Some(_) => ScrollSource::Wheel { steps: 0.0 },
        None if has_discrete => ScrollSource::Wheel { steps: 0.0 },
        None => ScrollSource::Continuous,
    };
    let scroll_source = match scroll_source {
        ScrollSource::Wheel { .. } => ScrollSource::Wheel {
            steps: vertical.discrete as f32 + horizontal.discrete as f32,
        },
        other => other,
    };
    // 位移事件构造：离散步优先（每格 = wheel_lines × 16，正典默认 48px），否则用连续像素。
    let dy = if vertical.discrete != 0 {
        vertical.discrete as f32 * step
    } else {
        vertical.absolute as f32
    };
    let dx = if horizontal.discrete != 0 {
        horizontal.discrete as f32 * step
    } else {
        horizontal.absolute as f32
    };
    // 先补发本帧位移（若有），再补发 `End`——顺序即语义（跟手位移不能被 stop 吞掉）。
    if dx != 0.0 || dy != 0.0 {
        out.push(match scroll_source {
            ScrollSource::Wheel { .. } => InputEvent::Scroll {
                x: dx,
                y: dy,
                modifiers,
            },
            _ => InputEvent::ScrollInput(ScrollInput::new(
                dx,
                dy,
                scroll_source,
                ScrollPhase::Update,
                modifiers,
            )),
        });
    }
    if vertical.stop || horizontal.stop {
        out.push(InputEvent::ScrollInput(ScrollInput::end(
            scroll_source,
            modifiers,
        )));
    }
}

/// 语义光标 → wp-cursor-shape 形状。
fn cursor_shape(kind: CursorKind) -> CursorShape {
    match kind {
        CursorKind::Default => CursorShape::Default,
        CursorKind::Text => CursorShape::Text,
        CursorKind::Hand => CursorShape::Pointer,
        CursorKind::ResizeVertical => CursorShape::NsResize,
        CursorKind::ResizeHorizontal => CursorShape::EwResize,
        CursorKind::ResizeNwSe => CursorShape::NwseResize,
        CursorKind::ResizeNeSw => CursorShape::NeswResize,
        CursorKind::Wait => CursorShape::Wait,
        CursorKind::Help => CursorShape::Help,
    }
}

/// 外框缩放方向 → xdg_toplevel 的 resize edge。
pub(super) fn map_resize_edge(edge: crate::client_chrome::ResizeEdge) -> xdg_toplevel::ResizeEdge {
    use crate::client_chrome::ResizeEdge as E;
    match edge {
        E::Top => xdg_toplevel::ResizeEdge::Top,
        E::Bottom => xdg_toplevel::ResizeEdge::Bottom,
        E::Left => xdg_toplevel::ResizeEdge::Left,
        E::Right => xdg_toplevel::ResizeEdge::Right,
        E::TopLeft => xdg_toplevel::ResizeEdge::TopLeft,
        E::TopRight => xdg_toplevel::ResizeEdge::TopRight,
        E::BottomLeft => xdg_toplevel::ResizeEdge::BottomLeft,
        E::BottomRight => xdg_toplevel::ResizeEdge::BottomRight,
    }
}

impl PointerHandler for Shell {
    fn pointer_frame(
        &mut self,
        conn: &Connection,
        _qh: &QueueHandle<Self>,
        _pointer: &wl_pointer::WlPointer,
        events: &[PointerEvent],
    ) {
        for event in events {
            let pos = (event.position.0 as f32, event.position.1 as f32);
            if let PointerEventKind::Enter { serial } = &event.kind {
                self.last_enter_serial = Some(*serial);
            }
            if let PointerEventKind::Press { serial, .. } = &event.kind {
                self.last_input_serial = Some(*serial);
            }
            // 服务端延伸（tb-2）：title_bar() 矩形里的空白处代发 move / 最大化 / 窗口菜单。
            // 三按钮由合成器直接消费，不会走到这里。
            if event.surface == self.surface
                && self.chrome.is_none()
                && self.server_titlebar.is_some()
            {
                let serial = match &event.kind {
                    PointerEventKind::Press { serial, .. } => Some(*serial),
                    _ => None,
                };
                let window = self.window.clone();
                let seat = self.seat.clone();
                if self.server_titlebar_pointer(
                    pos,
                    &event.kind,
                    serial,
                    window.as_ref(),
                    seat.as_ref(),
                ) {
                    self.apply_cursor(conn, CursorKind::Default);
                    continue;
                }
            }
            // 主表面：外框优先（标题栏 / 按钮 / 框内缩放带，主表面空间）。
            // 外框消费掉的事件不再交给元素树；内容区继续走下面的通用分支，
            // 并在这里把坐标换算成内容坐标（tp-a2d §设计 3：换算只在 client_chrome 定义）。
            if event.surface == self.surface && self.chrome.is_some() {
                let win = kanesumi_core::Point::new(pos.0, pos.1);
                let was_over = self
                    .chrome
                    .as_ref()
                    .is_some_and(|c| c.chrome.hover().is_some());
                let serial = match &event.kind {
                    PointerEventKind::Press { serial, .. } => Some(*serial),
                    _ => None,
                };
                let window = self.window.clone();
                let seat = self.seat.clone();
                let consumed = self.chrome_pointer(
                    win,
                    &event.kind,
                    serial,
                    window.as_ref(),
                    seat.as_ref(),
                );
                let over = self
                    .chrome
                    .as_ref()
                    .is_some_and(|c| c.chrome.hover().is_some());
                // 从内容区进入外框：应用要先收到 PointerLeft（悬停高亮 / 提示窗要撤下）。
                // 只对 Motion 发：直接 Enter 到标题栏时应用本来就不持有指针。
                if over && !was_over && !matches!(event.kind, PointerEventKind::Enter { .. }) {
                    self.route_input(None, InputEvent::PointerLeft);
                }
                if consumed {
                    let kind = self
                        .chrome
                        .as_ref()
                        .map(|c| c.cursor_kind(win))
                        .unwrap_or(CursorKind::Default);
                    self.apply_cursor(conn, kind);
                    continue;
                }
            }
            // 子弹层表面：事件原样（弹层局部坐标）交给 App，App 平移回树坐标。
            if let Some(key) = self.popup_key(&event.surface) {
                let mut evs: Vec<InputEvent> = Vec::new();
                match &event.kind {
                    PointerEventKind::Enter { .. } | PointerEventKind::Motion { .. } => {
                        evs.push(InputEvent::PointerMoved { x: pos.0, y: pos.1 })
                    }
                    PointerEventKind::Leave { .. } => evs.push(InputEvent::PointerLeft),
                    PointerEventKind::Press { button, .. } => {
                        evs.push(InputEvent::PointerPressed {
                            x: pos.0,
                            y: pos.1,
                            button: map_button(*button),
                            modifiers: self.modifiers,
                        })
                    }
                    PointerEventKind::Release { button, .. } => {
                        evs.push(InputEvent::PointerReleased {
                            x: pos.0,
                            y: pos.1,
                            button: map_button(*button),
                            modifiers: self.modifiers,
                        })
                    }
                    PointerEventKind::Axis {
                        vertical,
                        horizontal,
                        source,
                        ..
                    } => {
                        let step = self.interaction.wheel_step_px();
                        axis_to_input(
                            horizontal,
                            vertical,
                            *source,
                            self.modifiers,
                            step,
                            &mut evs,
                        );
                    }
                };
                for ev in evs {
                    self.emit_popup_input(key, ev);
                }
                continue;
            }
            // 按指针所在表面路由：主表面 / 浮层。
            let target = if event.surface == self.surface {
                None
            } else {
                self.floating_idx(&event.surface)
            };
            // Reveal 的光必须和 Scene 同坐标系：Scene 在绘制前整体平移到窗口坐标，
            // 下面的 `pos` 会转成内容坐标给 App，所以这里先把窗口坐标留一份。
            let window_pos = pos;
            // 主表面坐标 → 内容坐标（按外框内缩）；浮层表面没有外框，原样。
            let pos = if event.surface == self.surface {
                let p = self.content_point(kanesumi_core::Point::new(pos.0, pos.1));
                (p.x, p.y)
            } else {
                pos
            };
            match &event.kind {
                PointerEventKind::Enter { .. } | PointerEventKind::Motion { .. } => {
                    self.pointer_pos = pos;
                    if target.is_none() {
                        self.pointer_kind = crate::reveal::PointerKind::Mouse;
                        let p = kanesumi_core::Point::new(window_pos.0, window_pos.1);
                        if matches!(event.kind, PointerEventKind::Enter { .. }) {
                            self.reveal.enter(self.pointer_kind, p);
                        } else {
                            self.reveal.move_to(p);
                        }
                    }
                    let kind = if event.surface == self.surface {
                        self.app.cursor_kind(kanesumi_core::Point::new(pos.0, pos.1))
                    } else {
                        CursorKind::Default
                    };
                    self.apply_cursor(conn, kind);
                    self.route_input(target, InputEvent::PointerMoved { x: pos.0, y: pos.1 });
                }
                PointerEventKind::Leave { .. } => {
                    self.pointer_pos = (-1.0, -1.0);
                    if target.is_none() {
                        self.reveal.leave();
                    }
                    self.apply_cursor(conn, CursorKind::Default);
                    // 离开表面复位双击跟踪（跨表面快速点击不算双击）。
                    self.click_tracker.reset();
                    self.route_input(target, InputEvent::PointerLeft);
                }
                PointerEventKind::Press { time, button, .. } => {
                    self.pointer_pos = pos;
                    if target.is_none() {
                        self.reveal
                            .set_pointer(kanesumi_core::Point::new(window_pos.0, window_pos.1));
                        self.reveal.press();
                    }
                    let button = map_button(*button);
                    self.route_input(
                        target,
                        InputEvent::PointerPressed {
                            x: pos.0,
                            y: pos.1,
                            button,
                            modifiers: self.modifiers,
                        },
                    );
                    // 双击判定：第二次快速按下追加 DoubleClick（Press 照常投递，单击语义不丢）。
                    if self.click_tracker.record(button, pos.0, pos.1, *time) {
                        self.route_input(
                            target,
                            InputEvent::DoubleClick {
                                x: pos.0,
                                y: pos.1,
                                button,
                                modifiers: self.modifiers,
                            },
                        );
                    }
                }
                PointerEventKind::Release { button, .. } => {
                    self.pointer_pos = pos;
                    if target.is_none() {
                        self.reveal
                            .set_pointer(kanesumi_core::Point::new(window_pos.0, window_pos.1));
                        self.reveal.release();
                    }
                    let button = map_button(*button);
                    self.route_input(
                        target,
                        InputEvent::PointerReleased {
                            x: pos.0,
                            y: pos.1,
                            button,
                            modifiers: self.modifiers,
                        },
                    );
                }
                PointerEventKind::Axis {
                    horizontal,
                    vertical,
                    source,
                    ..
                } => {
                    // 滚轮 / 触控板分流见 `axis_to_input`：正方向 = +y（表面坐标，下为正）。
                    let step = self.interaction.wheel_step_px();
                    let mut evs: Vec<InputEvent> = Vec::new();
                    axis_to_input(horizontal, vertical, *source, self.modifiers, step, &mut evs);
                    if !evs.is_empty() {
                        self.pointer_pos = pos;
                        for ev in evs {
                            self.route_input(target, ev);
                        }
                    }
                }
            }
        }
        // 指针事件很大一部分是纯 Move —— 脏标记由 emit_input 的 S1 门控决定
        // （签名变化才置位），此处不再无条件置脏。
    }
}

// ── TouchHandler（tp-b5）────────────────────────────────────────────────

/// 触摸路由：只接主表面的触点，坐标按同一 `content_point` 扣 `ChromeInsets`。
///
/// SCTK 0.19 的 touch 实现已经在 `frame` 处把同一帧的 down/motion/up 成批派发
/// （见 `seat::touch` 的 `process_events`），外壳无需再处理 `wl_touch.frame`。
/// 浮层 / 弹层表面的触点当前不路由（任务书只要求内容区），由 `touch_points` 过滤。
impl TouchHandler for Shell {
    fn down(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _touch: &wl_touch::WlTouch,
        serial: u32,
        _time: u32,
        surface: wl_surface::WlSurface,
        id: i32,
        position: (f64, f64),
    ) {
        if surface != self.surface {
            return;
        }
        self.last_input_serial = Some(serial);
        let p = self.content_point(Point::new(position.0 as f32, position.1 as f32));
        // Reveal 用窗口坐标（Scene 绘制前整体平移到窗口），App 输入用内容坐标。
        let window = Point::new(position.0 as f32, position.1 as f32);
        // 同一 id 重复落下（上次漏收 up/cancel）：以新位置覆盖，元素树侧会先取消旧状态。
        if let Some(slot) = self.touch_points.iter_mut().find(|(t, _)| *t == id) {
            slot.1 = p;
        } else {
            self.touch_points.push((id, p));
        }
        self.pointer_pos = (p.x, p.y);
        self.pointer_kind = crate::reveal::PointerKind::Touch;
        self.reveal.enter(self.pointer_kind, window);
        self.reveal.press();
        self.route_input(
            None,
            InputEvent::TouchDown {
                id: id as u32,
                x: p.x,
                y: p.y,
            },
        );
        self.dirty = true;
    }

    fn up(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _touch: &wl_touch::WlTouch,
        _serial: u32,
        _time: u32,
        id: i32,
    ) {
        let Some(pos) = self
            .touch_points
            .iter()
            .position(|(t, _)| *t == id)
            .map(|i| self.touch_points.remove(i).1)
        else {
            return;
        };
        self.pointer_kind = crate::reveal::PointerKind::Touch;
        self.reveal.release();
        self.route_input(
            None,
            InputEvent::TouchUp {
                id: id as u32,
                x: pos.x,
                y: pos.y,
            },
        );
        self.dirty = true;
    }

    fn motion(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _touch: &wl_touch::WlTouch,
        _time: u32,
        id: i32,
        position: (f64, f64),
    ) {
        let p = self.content_point(Point::new(position.0 as f32, position.1 as f32));
        let Some(slot) = self.touch_points.iter_mut().find(|(t, _)| *t == id) else {
            return;
        };
        slot.1 = p;
        self.pointer_pos = (p.x, p.y);
        // 触摸拖动时按下光跟着手指走（R0 的光源位置 = 指针位置）。
        self.reveal
            .move_to(Point::new(position.0 as f32, position.1 as f32));
        self.route_input(
            None,
            InputEvent::TouchMove {
                id: id as u32,
                x: p.x,
                y: p.y,
            },
        );
        self.dirty = true;
    }

    fn cancel(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _touch: &wl_touch::WlTouch,
    ) {
        // `wl_touch.cancel` 是整段语义：把本外壳在按的每个触点各结算一次。
        self.reveal.leave();
        for (id, _) in std::mem::take(&mut self.touch_points) {
            self.route_input(None, InputEvent::TouchCancel { id: id as u32 });
        }
        self.dirty = true;
    }

    /// 触点形状（椭圆轴长）：当前手势语义不用，忽略。
    fn shape(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _touch: &wl_touch::WlTouch,
        _id: i32,
        _major: f64,
        _minor: f64,
    ) {
    }

    /// 触点方向：当前手势语义不用，忽略。
    fn orientation(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _touch: &wl_touch::WlTouch,
        _id: i32,
        _orientation: f64,
    ) {
    }
}

/// 创建浮层 layer-shell surface。排他区域 -1（Neutral，不占工作区）。
fn create_floating_surface(
    compositor_state: &CompositorState,
    shell: &LayerShell,
    qh: &QueueHandle<Shell>,
    spec: FloatingLayer,
    fractional_scale_manager: Option<&WpFractionalScaleManagerV1>,
    viewporter: Option<&WpViewporter>,
) -> Result<FloatingSurface, String> {
    let layer = match spec.layer {
        LayerKind::Top => Layer::Top,
        LayerKind::Overlay => Layer::Overlay,
    };
    let anchor = match spec.anchor {
        AnchorKind::TopRight => Anchor::TOP | Anchor::RIGHT,
        AnchorKind::TopLeft => Anchor::TOP | Anchor::LEFT,
        AnchorKind::BottomCenter => Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT,
        AnchorKind::Fullscreen => Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT,
        AnchorKind::Bottom => Anchor::BOTTOM,
    };
    let surface = compositor_state.create_surface(qh);
    let fractional_supported = fractional_scale_manager.is_some() && viewporter.is_some();
    let fractional_scale = fractional_supported.then(|| {
        fractional_scale_manager.unwrap().get_fractional_scale(
            &surface,
            qh,
            FractionalScaleData {
                surface: surface.clone(),
            },
        )
    });
    let viewport = fractional_supported.then(|| viewporter.unwrap().get_viewport(&surface, qh, ()));
    if viewport.is_some() {
        surface.set_buffer_scale(1);
    }
    let ls = shell.create_layer_surface(qh, surface.clone(), layer, Some(spec.app_id), None);
    ls.set_anchor(anchor);
    // 上边距：让 Top 锚定浮层贴 TopBar 下边（不盖住 bar）。参 FloatingLayer::top_margin。
    if spec.top_margin > 0.0 {
        ls.set_margin(spec.top_margin.round() as i32, 0, 0, 0);
    }
    // ⚠ exclusive_zone 仅全屏表面（四边锚定）可用 -1；部分表面（如固定宽度右键菜单）
    //   设 -1 会触发 zwlr_layer_surface_v1 ERROR_INVALID_SURFACE_STATE（协议错误 → 客户端
    //   被杀）。非全屏浮层用 0（不占排他区域）。
    if matches!(spec.anchor, AnchorKind::Fullscreen) {
        ls.set_exclusive_zone(-1);
    } else {
        ls.set_exclusive_zone(0);
    }
    // ⚠ 高度 0 仅在「上下同时锚定」（全屏）合法；Bottom-only 浮层（右键菜单）设 0 →
    //   zwlr_layer_surface ERROR_INVALID_SURFACE_STATE。非全屏浮层初始高度至少 1。
    let init_h = if matches!(spec.anchor, AnchorKind::Fullscreen) {
        spec.height
    } else {
        spec.height.max(1.0)
    };
    ls.set_size(spec.width as u32, init_h as u32);
    ls.set_keyboard_interactivity(KeyboardInteractivity::OnDemand);
    ls.commit();
    Ok(FloatingSurface {
        surface,
        layer_surface: ls,
        cpu: None,
        renderer: None,
        width: spec.width,
        height: spec.height,
        configured: false,
        scale: 1.0,
        fullscreen: matches!(spec.anchor, AnchorKind::Fullscreen),
        _fractional_scale: fractional_scale,
        viewport,
    })
}

/// Wayland 按钮 → PointerButton。
fn map_button(button: u32) -> PointerButton {
    PointerButton::from_evdev(button)
}

// ── KeyboardHandler ────────────────────────────────────────────────────

impl KeyboardHandler for Shell {
    fn enter(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        surface: &wl_surface::WlSurface,
        _serial: u32,
        _raw: &[u32],
        _keysyms: &[Keysym],
    ) {
        self.pending_keyboard_focus_loss = false;
        self.keyboard_popup = self.popup_key(surface);
        self.keyboard_floating = self.floating_idx(surface);
        // 表面获得键盘焦点 → text-input 焦点标记 + 幂等 reconcile。
        self.ime_focus_surface = true;
        self.reconcile_ime();
        // App 通知：获焦（关闭弹层路径之外的正向通知）。
        self.notify_focus_changed(true);
        self.dirty = true;
    }

    fn leave(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        _surface: &wl_surface::WlSurface,
        _serial: u32,
    ) {
        self.keyboard_floating = None;
        self.ime_focus_surface = false;
        self.pending_ime = PendingImeBatch::default();
        // 键盘焦点离开 → 停止按键重复（任务 k-key-repeat §设计 2）。
        self.key_repeat.cancel();
        self.reconcile_ime();
        // 主动销毁的旧弹层可能先收到 leave，新弹层的 enter 要等下一批。控件已结算旧菜单，
        // 此时再通知整棵树失焦会把刚切换出的菜单也关掉。
        let popup = self.keyboard_popup.take();
        let destroyed_here = popup.is_some_and(|key| self.popups.iter().all(|p| p.key != key));
        self.pending_keyboard_focus_loss = !destroyed_here;
        self.dirty = true;
    }

    fn press_key(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        serial: u32,
        event: SctkKeyEvent,
    ) {
        self.last_input_serial = Some(serial);
        let text = event
            .utf8
            .as_deref()
            .filter(|text| text.chars().count() > 1)
            .map(str::to_owned);
        let key = map_key(event.keysym, if text.is_some() { None } else { event.utf8 });
        // 按下任何新键先停止旧的重复（含被 `focus_move` 消费的 Tab —— 旧实现把 Tab 的
        // 早退放在 `key_repeat.press` 之前，导致按 Tab 时旧键仍在重复；缺陷 2）。
        self.key_repeat.cancel();
        // Tab / Shift+Tab：框架级焦点推进（App 可选实现 `App::focus_move`）。
        // 仅在 IME 未接管键盘时抢路由 —— 否则会破坏输入法内的候选选择。
        if key == Key::Tab && !self.ime_enabled && self.keyboard_floating.is_none() {
            let backward = self.modifiers.shift;
            let consumed = guard("focus_move", || self.app.focus_move(backward)).unwrap_or(false);
            if consumed {
                self.dirty = true;
                return;
            }
        }
        // 客户端按键重复：按下可重复键 → 安排首次重复；修饰键 / CapsLock 等不重复
        // （按 xkb `key_repeats`；参 crate::key_repeat 与任务 k-key-repeat §设计 1/2）。
        let repeatable = self.key_repeatable(key, event.raw_code);
        self.repeat_logical = key;
        self.repeat_text = text.clone();
        let now = self.now_secs();
        self.key_repeat.press(event.raw_code as u64, now, repeatable);
        // 首次与重复走同一路径：KeyPressed + 多标量文本 Commit（不静默丢首字符后内容）。
        self.emit_key_activation(key, text, false);
        self.dirty = true;
    }

    fn release_key(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        _serial: u32,
        event: SctkKeyEvent,
    ) {
        // 松开当前重复键 → 立即停止（松开别的键不影响）。
        self.key_repeat.release(event.raw_code as u64);
    }

    fn update_modifiers(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        _serial: u32,
        modifiers: smithay_client_toolkit::seat::keyboard::Modifiers,
        _layout: u32,
    ) {
        // 缓存修饰键状态，注入后续输入事件（App 据此组合快捷键/范围选）。
        self.modifiers = Modifiers {
            ctrl: modifiers.ctrl,
            alt: modifiers.alt,
            shift: modifiers.shift,
            super_key: modifiers.logo,
        };
    }

    fn update_repeat_info(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        repeat: SctkRepeatInfo,
    ) {
        let cfg = match repeat {
            SctkRepeatInfo::Disable => crate::key_repeat::RepeatConfig::new(0, 0),
            SctkRepeatInfo::Repeat { rate, delay } => {
                crate::key_repeat::RepeatConfig::new(delay, rate.get())
            }
        };
        self.key_repeat.set_config(cfg);
        // 抓取对象只在创建时通知参数；同一 seat 的普通键盘还会收到运行时更新。
        if self.input_method.is_some() {
            self.im_repeat = cfg;
            self.im_key_repeat.set_config(cfg);
            let _ = guard("ime_engine_repeat_info", || {
                self.app.ime_engine_repeat_info(cfg.rate, cfg.delay_ms)
            });
        }
    }

    /// keymap 变化：另编一份供 `key_repeats` 判定可重复键（sctk 不暴露 xkb 状态）。
    fn update_keymap(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _keyboard: &wl_keyboard::WlKeyboard,
        keymap: SctkKeymap<'_>,
    ) {
        use xkbcommon::xkb;
        let ctx = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        match xkb::Keymap::new_from_string(
            &ctx,
            keymap.as_string(),
            xkb::KEYMAP_FORMAT_TEXT_V1,
            xkb::KEYMAP_COMPILE_NO_FLAGS,
        ) {
            Some(km) => self.xkb_keymap = Some(km),
            None => log::warn!("外壳 keymap 编译失败（重复判定回退黑名单）"),
        }
    }
}

/// Keysym + utf8 → 逻辑键。控制键优先（Backspace 的 utf8 是控制字符，不能当 Char）；
/// 其余可打印键走 utf8 字符（含 shift 符号 / 小键盘）。未分类透传原始 keysym。
///
/// Ctrl 组合的 utf8 是控制字符（Ctrl+F → `\u{6}`、Ctrl+Space → `\u{0}`），而 `Char`
/// 变体语义是可打印字符（参 DEV_GUIDE.md §2.6）：此时回退 keysym 的可打印字符，
/// 修饰键状态由 `Modifiers` 另行携带；不回退会使全部 Ctrl+字母 加速键（以及
/// ceyboard 的 Ctrl+Space 切换）失配（2026-10-02 l3 报告）。
///
/// 空格键**不**走具名变体：其 utf8 是 `" "`，必须落 `Char(' ')` 才能让 TextBox 与
/// 所有「Space 激活」控件照旧工作（参 `Key::Space` 注释）。PageUp/PageDown/Insert/
/// F1..F12 无 utf8，由本表语义化；F13+ 落 `Unknown`。
pub(crate) fn map_key(keysym: Keysym, utf8: Option<String>) -> Key {
    use xkeysym::key;
    match keysym.raw() {
        key::Return | key::KP_Enter => return Key::Enter,
        key::BackSpace => return Key::Backspace,
        key::Escape => return Key::Escape,
        key::Tab => return Key::Tab,
        key::Insert => return Key::Insert,
        key::Delete => return Key::Delete,
        key::Home => return Key::Home,
        key::End => return Key::End,
        key::Page_Up => return Key::PageUp,
        key::Page_Down => return Key::PageDown,
        key::Left => return Key::Left,
        key::Right => return Key::Right,
        key::Up => return Key::Up,
        key::Down => return Key::Down,
        key::F1 => return Key::F(1),
        key::F2 => return Key::F(2),
        key::F3 => return Key::F(3),
        key::F4 => return Key::F(4),
        key::F5 => return Key::F(5),
        key::F6 => return Key::F(6),
        key::F7 => return Key::F(7),
        key::F8 => return Key::F(8),
        key::F9 => return Key::F(9),
        key::F10 => return Key::F(10),
        key::F11 => return Key::F(11),
        key::F12 => return Key::F(12),
        _ => {}
    }
    if let Some(c) = utf8.and_then(|s| s.chars().next()) {
        if c.is_control()
            && let Some(printable) = keysym.key_char()
            && !printable.is_control()
        {
            return Key::Char(printable);
        }
        return Key::Char(c);
    }
    Key::Unknown(keysym.raw())
}

// ── 委派宏 ───────────────────────────────────────────────────────────────

/// 元素树动作位 ↔ Wayland 拖放动作位。
fn dnd_actions_from(wl: wayland_client::protocol::wl_data_device_manager::DndAction) -> kanesumi_element::DndActions {
    use wayland_client::protocol::wl_data_device_manager::DndAction as Wl;
    let mut out = kanesumi_element::DndActions::NONE;
    if wl.contains(Wl::Copy) {
        out = kanesumi_element::DndActions::from_bits(out.bits() | kanesumi_element::DndActions::COPY.bits());
    }
    if wl.contains(Wl::Move) {
        out = kanesumi_element::DndActions::from_bits(out.bits() | kanesumi_element::DndActions::MOVE.bits());
    }
    if wl.contains(Wl::Ask) {
        out = kanesumi_element::DndActions::from_bits(out.bits() | kanesumi_element::DndActions::ASK.bits());
    }
    out
}

fn wl_dnd_action(a: kanesumi_element::DndActions) -> wayland_client::protocol::wl_data_device_manager::DndAction {
    use wayland_client::protocol::wl_data_device_manager::DndAction as Wl;
    let mut out = Wl::None;
    if a.contains(kanesumi_element::DndActions::COPY) {
        out |= Wl::Copy;
    }
    if a.contains(kanesumi_element::DndActions::MOVE) {
        out |= Wl::Move;
    }
    if a.contains(kanesumi_element::DndActions::ASK) {
        out |= Wl::Ask;
    }
    out
}

/// 拖动图标尺寸上限（逻辑像素，临时值 T42）：应用给再大也只画这么大。
const DND_ICON_MAX_LOGICAL: f32 = 192.0;
/// 缺省图标里保留的文本字数（临时值 T42）：拖动小图只做辨识，不铺满长文本。
const DND_ICON_TEXT_CHARS: usize = 24;
/// 缺省图标高（逻辑像素）。
const DND_ICON_HEIGHT: f32 = 28.0;
/// 缺省图标内边距。
const DND_ICON_PADDING: f32 = 8.0;

/// 拖出数据包里首个文本项（缺省图标用）。
fn first_drag_text(data: &kanesumi_element::DragData) -> Option<&str> {
    let mimes = data.mimes();
    let mime = crate::clipboard::pick_text_mime(&mimes)?;
    data.get(&mime).and_then(|b| std::str::from_utf8(b).ok())
}

/// 缺省拖动图标：强调色描边的直角小矩形 + 前若干字（tp-b2b）。
/// 纯函数，便于单测；实际光栅由 `build_drag_icon` 走 CPU 路径。
fn drag_icon_default(theme: MetroTheme, text: Option<&str>) -> (Scene, Size) {
    let text: String = text
        .map(|t| t.chars().take(DND_ICON_TEXT_CHARS).collect())
        .unwrap_or_default();
    let chars = text.chars().count() as f32;
    // 7 px/字是按拉丁字面估的临时值（T42）；CJK 略窄，靠矩形留白兜住。
    let width = (DND_ICON_PADDING * 2.0 + chars * 7.0).clamp(48.0, DND_ICON_MAX_LOGICAL);
    let size = Size::new(width, DND_ICON_HEIGHT);
    let rect = Rect::new(0.5, 0.5, width - 1.0, DND_ICON_HEIGHT - 1.0);
    let mut scene = Scene::default();
    scene.fill_rect(theme.colors.surface.with_alpha(1.0), rect);
    scene.stroke_rect(theme.accent.base.with_alpha(1.0), rect, 1.5);
    if !text.is_empty() {
        let text_rect = Rect::new(
            DND_ICON_PADDING,
            0.0,
            (width - DND_ICON_PADDING * 2.0).max(1.0),
            DND_ICON_HEIGHT,
        );
        let style = TextStyle::new(14.0, DND_ICON_HEIGHT, FontWeight::Normal)
            .with_v_align(TextVAlign::Center);
        scene.label(
            text,
            text_rect,
            theme.colors.on_surface.with_alpha(1.0),
            style,
            TextAlign::Left,
        );
    }
    (scene, size)
}

/// 把一组动作收成单个（协议要求 preferred_action 只有一个位）。
fn single_dnd_action(a: kanesumi_element::DndActions) -> kanesumi_element::DndActions {
    use kanesumi_element::DndActions;
    if a.contains(DndActions::COPY) {
        DndActions::COPY
    } else if a.contains(DndActions::MOVE) {
        DndActions::MOVE
    } else {
        DndActions::NONE
    }
}

/// 目标侧动作归一（tp-b2c）：`wl_data_offer.set_actions` 的 preferred_action 必须恰有一位，
/// 且掩码与 preferred 都不得含 Ask —— Ask 只表示「交给应用再问一次」，不是可回发的落点位。
/// 返回 `(mask, preferred)`；preferred 为 NONE 时调用方不发 set_actions，只拒绝。
fn normalize_dnd_actions(
    accepted: kanesumi_element::DndActions,
    ask_decided: Option<kanesumi_element::DndActions>,
) -> (kanesumi_element::DndActions, kanesumi_element::DndActions) {
    use kanesumi_element::DndActions;
    let accepted = if accepted.contains(DndActions::ASK) {
        ask_decided.unwrap_or(accepted)
    } else {
        accepted
    };
    // 掩码与 preferred 取同一单值：目标只认这一种落点，不把多位掩码或 Ask 再发给源。
    let preferred = single_dnd_action(accepted);
    (preferred, preferred)
}

/// 拖入时优先请求的 MIME：文件 URI 列表 → UTF-8 文本 → 第一个可用的。
fn pick_drop_mime(mimes: &[String]) -> Option<String> {
    const PREFERRED: [&str; 4] = [
        "text/uri-list",
        "text/plain;charset=utf-8",
        "UTF8_STRING",
        "text/plain",
    ];
    for want in PREFERRED {
        if let Some(m) = mimes.iter().find(|m| m.eq_ignore_ascii_case(want)) {
            return Some(m.clone());
        }
    }
    mimes.first().cloned()
}

impl DataDeviceHandler for Shell {
    /// 拖动进入：主表面或浮层表面按表面分流到对应元素树（tp-b2b 起浮层不再忽略）。
    fn enter(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _device: &WlDataDevice,
        x: f64,
        y: f64,
        surface: &wl_surface::WlSurface,
    ) {
        let target = if *surface == self.surface {
            Some(DndTarget::Main)
        } else {
            self.floating_idx(surface).map(DndTarget::Floating)
        };
        let Some(target) = target else {
            log::debug!("拖入表面不是主表面 / 浮层，忽略（子弹层拖放未接线）");
            return;
        };
        let Some(offer) = self.data_device.as_ref().and_then(|d| d.data().drag_offer()) else {
            return;
        };
        let mimes = offer.with_mime_types(|m| m.to_vec());
        let actions = dnd_actions_from(offer.source_actions);
        self.dnd_mimes = mimes.clone();
        // 主表面拖入：坐标是主表面空间，换算到内容坐标再交给元素树（tp-a2d §设计 3）。
        let pos = kanesumi_core::Point::new(x as f32, y as f32);
        self.dnd_pos = match target {
            DndTarget::Main => self.content_point(pos),
            DndTarget::Floating(_) => pos,
        };
        self.dnd_target = Some(target);
        self.dnd_selected_action = kanesumi_element::DndActions::NONE;
        self.dnd_ask_decided = None;
        let accepted = match target {
            DndTarget::Main => self.app.dnd_enter(self.dnd_pos, mimes.clone(), actions),
            DndTarget::Floating(i) => {
                self.app.floating_dnd_enter(i, self.dnd_pos, mimes.clone(), actions)
            }
        };
        self.apply_dnd_action(&offer, accepted, &mimes);
    }

    fn leave(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _device: &WlDataDevice) {
        if !self.dnd_drop_pending {
            match self.dnd_target.take() {
                Some(DndTarget::Floating(i)) => self.app.floating_dnd_leave(i),
                Some(DndTarget::Main) => self.app.dnd_leave(),
                None => {}
            }
        }
        self.dnd_mimes.clear();
    }

    fn motion(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _device: &WlDataDevice,
        x: f64,
        y: f64,
    ) {
        if self.dnd_mimes.is_empty() {
            return;
        }
        let Some(offer) = self.data_device.as_ref().and_then(|d| d.data().drag_offer()) else {
            return;
        };
        let pos = kanesumi_core::Point::new(x as f32, y as f32);
        self.dnd_pos = match self.dnd_target {
            Some(DndTarget::Main) => self.content_point(pos),
            _ => pos,
        };
        let actions = dnd_actions_from(offer.source_actions);
        let accepted = match self.dnd_target {
            Some(DndTarget::Floating(i)) => {
                self.app.floating_dnd_over(i, self.dnd_pos, self.dnd_mimes.clone(), actions)
            }
            Some(DndTarget::Main) => self.app.dnd_over(self.dnd_pos, self.dnd_mimes.clone(), actions),
            None => kanesumi_element::DndActions::NONE,
        };
        self.apply_dnd_action(&offer, accepted, &self.dnd_mimes);
    }

    /// 系统选择变化：把可用 MIME 推给 App（tp-b1b），再挑文本 mime 后台读进内存。
    fn selection(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _device: &WlDataDevice) {
        let Some(offer) = self
            .data_device
            .as_ref()
            .and_then(|d| d.data().selection_offer())
        else {
            // 选择被清空（源退出 / 显式清除）→ 本地缓存同步清掉。
            self.clipboard_text = None;
            self.app
                .on_selection_changed(SelectionKind::Clipboard, Vec::new());
            return;
        };
        let mimes = offer.with_mime_types(|m| m.to_vec());
        self.app
            .on_selection_changed(SelectionKind::Clipboard, mimes.clone());
        let Some(mime) = crate::clipboard::pick_text_mime(&mimes) else {
            return;
        };
        if let Ok(mut pipe) = offer.receive(mime) {
            let tx = self.clipboard_tx.clone();
            std::thread::spawn(move || {
                let mut text = String::new();
                if pipe.read_to_string(&mut text).is_ok() && !text.is_empty() {
                    let _ = tx.send(text);
                }
            });
        }
    }

    /// 放下：问 App 要读的 MIME（带最终动作），异步读回后经 `poll_dnd` 交给同一控件。
    fn drop_performed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _device: &WlDataDevice,
    ) {
        let Some(offer) = self.data_device.as_ref().and_then(|d| d.data().drag_offer()) else {
            return;
        };
        let mimes = std::mem::take(&mut self.dnd_mimes);
        let action = self.dnd_selected_action;
        let target = self.dnd_target;
        let mime = match target {
            Some(DndTarget::Floating(i)) => self.app.floating_dnd_drop_with_action(
                i,
                self.dnd_pos,
                mimes,
                action,
            ),
            Some(DndTarget::Main) => self.app.dnd_drop_with_action(self.dnd_pos, mimes, action),
            None => None,
        };
        let Some(mime) = mime else {
            match target {
                Some(DndTarget::Floating(i)) => self.app.floating_dnd_leave(i),
                Some(DndTarget::Main) => self.app.dnd_leave(),
                None => {}
            }
            return;
        };
        match offer.receive(mime.clone()) {
            Ok(mut pipe) => {
                offer.finish();
                self.dnd_data_target = target;
                self.dnd_drop_pending = true;
                let tx = self.dnd_tx.clone();
                std::thread::spawn(move || {
                    let mut bytes = Vec::new();
                    if pipe.read_to_end(&mut bytes).is_ok() {
                        let _ = tx.send((mime, bytes));
                    }
                });
            }
            Err(e) => {
                log::warn!("拖入读取 {mime} 失败：{e}");
                match target {
                    Some(DndTarget::Floating(i)) => self.app.floating_dnd_leave(i),
                    Some(DndTarget::Main) => self.app.dnd_leave(),
                    None => {}
                }
            }
        }
    }
}

impl DataOfferHandler for Shell {
    fn source_actions(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _offer: &mut DragOffer,
        _actions: wayland_client::protocol::wl_data_device_manager::DndAction,
    ) {
    }

    fn selected_action(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        offer: &mut DragOffer,
        actions: wayland_client::protocol::wl_data_device_manager::DndAction,
    ) {
        // Ask 协商（tp-b2b）：目标选了 Ask，合成器把 ask 发回目标；按协议由目标应用
        // 决定最终动作，然后重新 set_actions + accept，协商才算完成。
        let selected = dnd_actions_from(actions);
        if selected.contains(kanesumi_element::DndActions::ASK) && self.dnd_ask_decided.is_none() {
            let allowed = dnd_actions_from(offer.source_actions);
            let decided = single_dnd_action(self.app.dnd_ask_action(allowed));
            log::info!("拖入收到 ask：允许 {allowed:?}，应用决定 {decided:?}");
            self.dnd_ask_decided = Some(decided);
            self.dnd_selected_action = decided;
            self.apply_dnd_action(offer, decided, &self.dnd_mimes.clone());
            return;
        }
        self.dnd_selected_action = selected;
        log::debug!("拖入最终动作：{selected:?}");
    }
}

impl DataSourceHandler for Shell {
    fn accept_mime(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _source: &WlDataSource,
        _mime: Option<String>,
    ) {
    }

    /// 目标应用来取数据：拖出按 MIME 回写数据包；剪贴板按 MIME 回写多格式数据。
    fn send_request(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        source: &WlDataSource,
        mime: String,
        fd: WritePipe,
    ) {
        let is_dnd = self
            .dnd_source
            .as_ref()
            .is_some_and(|s| s.inner() == source);
        if is_dnd {
            if let Some(bytes) = self.dnd_payload.get(&mime) {
                let fd = OwnedFd::from(fd);
                let mut file = std::fs::File::from(fd);
                let _ = file.write_all(bytes);
            }
            return;
        }
        // 只回本进程确实 offer 过的 MIME（文本五种 / image/png 等）。
        if let Some(bytes) = self.copy_owner.data().and_then(|d| d.get(&mime)) {
            let fd = OwnedFd::from(fd);
            let mut file = std::fs::File::from(fd);
            let _ = file.write_all(bytes);
        }
    }

    fn cancelled(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, source: &WlDataSource) {
        if self
            .dnd_source
            .as_ref()
            .is_some_and(|s| s.inner() == source)
        {
            self.dnd_source = None;
            self.dnd_payload.clear();
            self.dnd_icon = None;
            return;
        }
        // 旧 source 的 cancelled 会晚于新 source 的 set_selection 到达（tp-a8 §5.2）：
        // 只有当前 source 的取消才清数据，否则会把新内容一起清掉。
        if self.copy_owner.cancelled(&source.id()) {
            self.copy_source = None;
        }
    }

    fn dnd_dropped(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _source: &WlDataSource,
    ) {
    }

    fn dnd_finished(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        source: &WlDataSource,
    ) {
        if self
            .dnd_source
            .as_ref()
            .is_some_and(|s| s.inner() == source)
        {
            self.dnd_source = None;
            self.dnd_payload.clear();
            self.dnd_icon = None;
        }
    }

    fn action(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        source: &WlDataSource,
        action: wayland_client::protocol::wl_data_device_manager::DndAction,
    ) {
        let ours = self
            .dnd_source
            .as_ref()
            .is_some_and(|s| s.inner() == source);
        if !ours {
            return;
        }
        // 源侧只记录，不再写回 set_actions（tp-b2c）：create_drag_and_drop_source 已在
        // start_drag 之前发过唯一一次，Wayland 规定该请求只能发一次，第二次即协议错误
        // （sway 下直接断连接，拖放数据永远到不了目标）。Ask 的最终决定归目标侧
        // selected_action / apply_dnd_action。
        if action.contains(wayland_client::protocol::wl_data_device_manager::DndAction::Ask) {
            log::info!(
                "拖出收到 ask：允许 {:?}，最终动作由目标侧决定",
                self.dnd_offered
            );
        } else {
            log::debug!("拖出动作更新：{action:?}");
        }
    }
}

delegate_data_device!(Shell);

delegate_compositor!(Shell);
delegate_output!(Shell);
delegate_seat!(Shell);
delegate_pointer!(Shell);
delegate_keyboard!(Shell);
delegate_touch!(Shell);
delegate_registry!(Shell);
delegate_xdg_shell!(Shell);
delegate_xdg_window!(Shell);
smithay_client_toolkit::delegate_xdg_popup!(Shell);
delegate_layer!(Shell);
delegate_dmabuf!(Shell);
smithay_client_toolkit::delegate_subcompositor!(Shell);

impl ProvidesRegistryState for Shell {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }
    registry_handlers![OutputState, SeatState];
}

// ── 客户端 dmabuf（linux-dmabuf-v1）────
// create_immed 产出的 wl_buffer release → 合成器用毕，标记 dmabuf 槽可复用。
// 参 LINUX_DMABUF_PLAN §3 客户端端。
impl DmabufHandler for Shell {
    fn dmabuf_state(&mut self) -> &mut DmabufState {
        &mut self.dmabuf
    }

    fn dmabuf_feedback(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _proxy: &wayland_protocols::wp::linux_dmabuf::zv1::client::zwp_linux_dmabuf_feedback_v1::ZwpLinuxDmabufFeedbackV1,
        feedback: smithay_client_toolkit::dmabuf::DmabufFeedback,
    ) {
        // M5：合成器主设备 + 格式表协商（多 GPU 安全 + 免 R/B 交换的快路径）。
        // 客户端据此 ① 优先打开与主设备同 dev_t 的 DRM 节点；② 只在广告表内选 fourcc，
        // 未广告 → 回退 SHM（避免合成器导入失败导致表面不可见）。
        let dev = feedback.main_device();
        let formats: Vec<(u32, u64)> = feedback
            .format_table()
            .iter()
            .map(|f| (f.format, f.modifier))
            .collect();
        log::info!(
            "dmabuf feedback：main_device=0x{dev:x} 格式表 {} 项",
            formats.len()
        );
        self.dmabuf_feedback = Some((dev, formats.clone()));
        self.main_out.set_feedback(dev, &formats);
        for out in self.floating_out.iter_mut() {
            out.set_feedback(dev, &formats);
        }
        if let Some(popup) = self.im_popup.as_mut() {
            popup.out.set_feedback(dev, &formats);
        }
    }

    fn created(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _params: &wayland_protocols::wp::linux_dmabuf::zv1::client::zwp_linux_buffer_params_v1::ZwpLinuxBufferParamsV1,
        _buffer: wl_buffer::WlBuffer,
    ) {
        // 仅在异步 create（非 create_immed）路径触发；我们只用 create_immed，不处理。
    }

    fn failed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _params: &wayland_protocols::wp::linux_dmabuf::zv1::client::zwp_linux_buffer_params_v1::ZwpLinuxBufferParamsV1,
    ) {
        // 合成器拒绝了该缓冲（格式/修饰符/设备不匹配）→ 本进程 dmabuf 判定不可用，
        // **所有表面立即回退 SHM**（无法归属到具体 params，取保守全局降级），不丢帧。
        log::warn!("dmabuf 被合成器拒绝 → 全表面回退 SHM（ETHER_DMABUF=0 可显式回退）");
        self.dmabuf_allowed = false;
        self.main_out.dmabuf.mark_unavailable();
        for out in self.floating_out.iter_mut() {
            out.dmabuf.mark_unavailable();
        }
        if let Some(popup) = self.im_popup.as_mut() {
            popup.out.dmabuf.mark_unavailable();
        }
    }

    fn released(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        buffer: &wl_buffer::WlBuffer,
    ) {
        if self.main_out.mark_released(buffer) {
            return;
        }
        if self.comp.mark_released(buffer) {
            self.retry_pending_layers(_qh);
            return;
        }
        for out in self.floating_out.iter_mut() {
            if out.mark_released(buffer) {
                return;
            }
        }
        if self.popup_buffer_released(buffer) {
            return;
        }
        if let Some(popup) = self.im_popup.as_mut() {
            popup.out.mark_released(buffer);
        }
    }
}

// 无主用的 wl_region 事件（避免缺 Dispatch）。
impl Dispatch<ZxdgExporterV2, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &ZxdgExporterV2,
        _event: <ZxdgExporterV2 as Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        // 导出器本身没有事件（只有请求）。
    }
}

impl Dispatch<ZxdgExportedV2, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &ZxdgExportedV2,
        event: <ZxdgExportedV2 as Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        // 门户父窗口（tp-b6b）：只认 `wayland:<handle>` 形式，经平台服务的进程级默认值
        // 传给后续门户请求（外壳与 `Platform` 不在同一条调用链上，见 portal 模块注释）。
        if let XdgExportedEvent::Handle { handle } = event {
            log::info!("门户父窗口：主表面已导出（handle 长度 {}）", handle.len());
            kanesumi_platform::portal::set_default_parent_window(format!("wayland:{handle}"));
        }
    }
}

impl wayland_client::Dispatch<wayland_client::protocol::wl_region::WlRegion, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &wayland_client::protocol::wl_region::WlRegion,
        _event: wayland_client::protocol::wl_region::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

// ── IME（zwp_text_input_v3，参 IME_WIRING_PLAN 阶段 D） ────────────────────

// manager 无事件，仅保证对象存活。
impl Dispatch<ZwpTextInputManagerV3, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &ZwpTextInputManagerV3,
        _event: wayland_protocols::wp::text_input::zv3::client::zwp_text_input_manager_v3::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpTextInputV3, ()> for Shell {
    fn event(
        state: &mut Self,
        _proxy: &ZwpTextInputV3,
        event: TextInputEvent,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            // 表面获得/失去 text-input 焦点 → 幂等 reconcile。
            TextInputEvent::Enter { surface } => {
                if surface == state.surface {
                    state.ime_focus_surface = true;
                }
                state.reconcile_ime();
            }
            TextInputEvent::Leave { .. } => {
                state.ime_focus_surface = false;
                state.pending_ime = PendingImeBatch::default();
                // 协议要求 leave 时重置 preedit（清 App 组合态）。
                state.emit_input(InputEvent::Preedit {
                    text: String::new(),
                    cursor_byte: None,
                });
                state.reconcile_ime();
            }
            // done 前累积进 pending 批。
            TextInputEvent::PreeditString {
                text,
                cursor_begin,
                cursor_end,
            } => {
                state.pending_ime.preedit = text;
                state.pending_ime.cursor_begin = cursor_begin;
                state.pending_ime.cursor_end = cursor_end;
            }
            TextInputEvent::CommitString { text } => {
                state.pending_ime.commit = text;
            }
            TextInputEvent::DeleteSurroundingText {
                before_length,
                after_length,
            } => {
                state.pending_ime.delete_before = before_length;
                state.pending_ime.delete_after = after_length;
            }
            TextInputEvent::Done { serial } => {
                if std::env::var("KANESUMI_KEYREPEAT_TRACE").as_deref() == Ok("1")
                    && let Some(text) = state.pending_ime.commit.as_ref()
                    && let Some(len) = repeat_trace_len(text)
                {
                    log::debug!("keyrepeat_done serial={serial} current={} chars={len}", state.commit_serial);
                }
                let outcome = state.pending_ime.apply_done(serial, state.commit_serial);
                state.pending_ime = PendingImeBatch::default();
                for event in outcome.events {
                    state.emit_input(event);
                }
                // 文字照常应用；回灌仅在匹配 done 后做，下一次匹配会补发缓存差异。
                if state.ime_reconcile_gate.after_done(outcome.serial_matched) {
                    state.reconcile_ime();
                }
            }
            _ => {}
        }
    }
}

// ── IME 引擎宿主（zwp_input_method_v2，Ceyboard 作为引擎）。参 CEYBOARD_SPEC §Ⅴ ─────

// manager 无事件，仅保证对象存活。
impl Dispatch<ZwpInputMethodManagerV2, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &ZwpInputMethodManagerV2,
        _event: wayland_protocols_misc::zwp_input_method_v2::client::zwp_input_method_manager_v2::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpInputMethodV2, ()> for Shell {
    fn event(
        state: &mut Self,
        proxy: &ZwpInputMethodV2,
        event: ImEvent,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            // 文本字段获焦 → 引擎激活；重置组合态缓存。
            ImEvent::Activate => {
                log::info!("IME 引擎激活（文本字段获焦，im_active=true）");
                state.im_active = true;
                state.im_preedit_cache = None;
                state.emit_input(InputEvent::Preedit {
                    text: String::new(),
                    cursor_byte: None,
                });
                state.flush_engine(proxy);
            }
            // 失焦 → 引擎失活；清组合态。
            ImEvent::Deactivate => {
                log::info!("IME 引擎失活（im_active=false）");
                state.im_active = false;
                // 失活 → 取消引擎路径重复（旧实现未取消 → 失活后仍重投引擎；缺陷 1）。
                state.im_key_repeat.cancel();
                // 已转发的按住键补发松开，避免焦点切换后目标应用残留按住态（缺陷 4）。
                state.release_forwarded_keys();
                state.im_preedit_cache = None;
                state.emit_input(InputEvent::Preedit {
                    text: String::new(),
                    cursor_byte: None,
                });
            }
            // done 事件：serial 计数（commit 请求需回传该 serial）。
            ImEvent::Done => {
                state.im_done_serial += 1;
            }
            // 周边文本缓存（退格字符边界用：delete_surrounding_text 按字节，
            // CJK 字符 3 字节，须整字符删避免劈码点）。
            ImEvent::SurroundingText {
                text,
                cursor,
                anchor,
            } => {
                state.im_surrounding = Some((text, cursor, anchor));
            }
            _ => {}
        }
    }
}

/// 抓取按键是否原样放行（不经引擎）。纯函数，便于回归测试。
///
/// `im_active == false`（焦点表面 text-input 未启用）或 keymap 未建立时必须放行：
/// 合成器在 grab 有效期内可能仍转发按键（防御：门控未生效 / 旧合成器），若吞掉则整个
/// 键盘静默失效（参 docs/CEYBOARD_FIX_2026-09-18.md）。放行路径走虚拟键盘重放，
/// **绝不进入 `ime_engine_key`**，故不会触发 Shift 点按判定等引擎逻辑。
fn grab_key_passthrough(im_active: bool, has_keymap: bool) -> bool {
    !im_active || !has_keymap
}

/// 一次「按键激活」产出的事件序列：先 `KeyPressed`，若本次由 xkb 产生多标量可读文本
/// （`text.is_some()`）且未由 IME 接管（`commit_text`）再补一条 `Commit`。首次按下与后续
/// 重复都走本函数，保证「完整可读文本不丢、首次与重复一致」（任务 k-key-repeat 缺陷 3）。
/// 纯函数，便于回归。
fn key_activation_events(
    key: Key,
    text: Option<String>,
    modifiers: Modifiers,
    repeat: bool,
    commit_text: bool,
) -> Vec<InputEvent> {
    let mut events = vec![InputEvent::KeyPressed {
        key,
        modifiers,
        repeat,
    }];
    if commit_text && let Some(text) = text {
        events.push(InputEvent::Commit { text });
    }
    events
}

/// 只选择可重复的已转发键，避免提前松开仍按住的修饰键。
fn forwarded_repeat_keys(
    held: &std::collections::HashSet<u32>,
    mut repeats: impl FnMut(u32) -> bool,
) -> Vec<u32> {
    held.iter().copied().filter(|code| repeats(*code)).collect()
}

/// 诊断仅接受纯 a 测试串。
fn repeat_trace_len(text: &str) -> Option<usize> {
    (!text.is_empty() && text.bytes().all(|byte| byte == b'a')).then_some(text.len())
}

/// 一个表面的**有效光栅倍率**：有 viewport 就按真实倍率原生出图（1.5× 就按 1.5 光栅），
/// 没有 viewport 就只能按 `buffer_scale` 的整数倍率出图（1.5 → 2）。
///
/// 为什么必须区分：合成器按 `buf 尺寸 / buffer_scale` 反推逻辑尺寸。分数倍率下若按 1.5
/// 光栅却通报 2，逻辑尺寸只剩 0.75 倍 —— 错位与发糊同时出现（2026-11-06 E495）。
/// 参 docs/HIDPI_PLAN.md §Ⅰ、裁定 §148。
fn effective_raster_scale(scale: f32, has_viewport: bool) -> f32 {
    if !scale.is_finite() || scale <= 0.0 {
        return 1.0;
    }
    if has_viewport || scale <= 1.0 {
        scale
    } else {
        scale.ceil()
    }
}

/// 倍率来源，按优先级从高到低排列（参 tp-a9 §做什么 2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScaleSource {
    /// `wp_fractional_scale_v1.preferred_scale`：1/120 精度，唯一能表达 1.25 / 1.5。
    Fractional,
    /// 整数通告：`wl_surface.preferred_buffer_scale`（wl_compositor v6），或 sctk 把
    /// `wl_output.scale` + `wl_surface.enter` 合成到同一回调里的值（取已进入输出的最大 scale）。
    Integer,
}

/// 从两条协议通道里挑出本轮采用的有效倍率。
///
/// 为什么必须定优先级：sway 整数 2× 时同时发分数 240/120 与整数 2，而 1.5× 时整数通告是
/// 向上取整的 2。若按到达顺序各自生效，热切换 1 → 1.5 会先按 2 出一帧再过一帧改 1.5；
/// 分数倍率是权威值，必须压过整数通告。
/// 返回 `None` 表示尚无任何来源：维持现值，别把启动期默认的 1.0 覆盖掉已生效的倍率。
fn select_scale(fractional: Option<f32>, integer: Option<f32>) -> Option<(f32, ScaleSource)> {
    let valid = |v: f32| v.is_finite() && v > 0.0;
    for (value, source) in [
        (fractional, ScaleSource::Fractional),
        (integer, ScaleSource::Integer),
    ] {
        if let Some(v) = value.filter(|v| valid(*v)) {
            return Some((v, source));
        }
    }
    None
}

impl Dispatch<ZwpInputMethodKeyboardGrabV2, ()> for Shell {
    fn event(
        state: &mut Self,
        _proxy: &ZwpInputMethodKeyboardGrabV2,
        event: ImGrabEvent,
        _data: &(),
        _conn: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        match event {
            ImGrabEvent::Keymap { format, fd, size } => {
                // xkbcommon keymap → ImXkb（key 事件语义化）。
                use wayland_client::WEnum;
                let fmt_ok = match format {
                    WEnum::Value(f) => {
                        matches!(f, wayland_client::protocol::wl_keyboard::KeymapFormat::XkbV1)
                    }
                    _ => false,
                };
                if !fmt_ok {
                    log::warn!("input-method keymap 格式非 xkb_v1，忽略");
                    return;
                }
                // 虚拟键盘须先有 keymap 才能重放按键（协议要求）——把同一 keymap 也发过去。
                if let Some(vk) = state.virtual_keyboard.clone() {
                    use std::os::fd::AsFd;
                    if let Ok(fd_clone) = fd.try_clone() {
                        vk.keymap(1, fd_clone.as_fd(), size);
                    }
                }
                match ImXkb::from_keymap(fd, size as usize) {
                    Ok(xkb) => state.im_xkb = Some(xkb),
                    Err(e) => log::warn!("input-method keymap 建立失败：{e}"),
                }
            }
            ImGrabEvent::Key {
                key,
                state: kstate,
                ..
            } => {
                // 合成器转发的硬件按键 → 引擎。仅按下（state==Pressed）时处理。
                use wayland_client::WEnum;
                let is_pressed = matches!(
                    kstate,
                    WEnum::Value(wayland_client::protocol::wl_keyboard::KeyState::Pressed)
                );
                if !is_pressed {
                    // 松开事件：引擎激活期交给 App —— Shift 点按在**松开时**判定
                    // （按住期间无其它键、且按住 < 300 ms 才切中英，参 docs/IME_PLAN.md §Ⅱ-2）。
                    // 非激活期与按下同样门控，不介入（IME1）。松开不重放：按下时已随键透传。
                    // 引擎路径重复：松开当前重复键即停（任务 k-key-repeat §设计 2）。
                    state.im_key_repeat.release(key as u64);
                    if !grab_key_passthrough(state.im_active, state.im_xkb.is_some())
                        && let Some(xkb) = state.im_xkb.as_ref()
                    {
                        let (sym, utf8) = xkb.keycode_to_sym(key);
                        let logical = map_key(xkeysym::Keysym::new(sym), utf8);
                        let _ = guard("ime_engine_key_release", || {
                            state.app.ime_engine_key_release(logical, state.im_modifiers)
                        });
                    }
                    // 转发过按下的键 → 物理松开时补发虚拟键盘 release（目标应用据此自行重复；
                    // 转发路径不合成重复，保证同刻只有一层在重复）。参任务 k-key-repeat §设计 6。
                    if state.forwarded_keys.remove(&key)
                        && let Some(vk) = state.virtual_keyboard.clone()
                    {
                        vk.key(state.im_key_time, key, 0); // 释放
                        state.im_key_time += 1;
                    }
                    return;
                }
                // ⚠ 引擎不可用（文本字段未聚焦 / keymap 未建立）时**绝不吞键**：直接经虚拟
                // 键盘重放给焦点客户端。旧实现在此 `return`，而合成器在 grab 有效期内**始终**
                // 把按键转发给 IME（smithay `active_text_input_serial_or_default` 恒回调）→
                // IME 一失活整个键盘静默失效（2026-09-18 Ceyboard 故障复盘发现）。
                // 安全性：本事件只可能来自 grab（客户端此时收不到原始按键），故重放不会重复投递。
                if grab_key_passthrough(state.im_active, state.im_xkb.is_some()) {
                    // 零交互排障留痕：非激活期按键只应来自「门控未生效 / 旧合成器」，
                    // 记录证明放行而非吞键（参 docs/IME_PLAN.md §Ⅲ IME1）。
                    log::debug!("IME 抓取按键 key={key} im_active={} → 放行", state.im_active);
                    if let Some(vk) = state.virtual_keyboard.clone() {
                        // 只转发按下；物理松开到达时补发 release（目标应用自行重复）。
                        vk.key(state.im_key_time, key, 1); // 按下
                        state.forwarded_keys.insert(key);
                    }
                    state.im_key_time += 1;
                    return;
                }
                let Some(xkb) = state.im_xkb.as_ref() else {
                    return;
                };
                let (sym, utf8) = xkb.keycode_to_sym(key);
                let logical = map_key(xkeysym::Keysym::new(sym), utf8);
                log::debug!("IME 抓取按键 key={key} im_active=true → 引擎");
                // 引擎处理按键 → 更新 preedit/commit，随即 flush 上屏。
                // 返回 false = 引擎未消费 → 经虚拟键盘重放给焦点客户端（fcitx5 同款
                // 透传：arrow/backspace/Home 等导航键须到焦点应用）。
                let consumed = guard("ime_engine_key", || {
                    state.app.ime_engine_key(logical, state.im_modifiers)
                })
                .unwrap_or(false);
                if let Some(im) = state.input_method.clone() {
                    state.flush_engine(&im);
                }
                // 客户端重复：**引擎消费**的键由本客户端（Ceyboard 侧）自行重复 —— 稍后按
                // 抓取 `repeat_info` 重投 `ime_engine_key`；未消费的键经虚拟键盘转发、由
                // 目标应用自重复（不在转发路径合成重复，保证同刻只有一层在重复）。
                if consumed {
                    // 引擎消费新键 → 之前转发的按住键必须收到松开（否则目标应用仍以为它是
                    // 最后按键而继续自重复，与引擎重复叠成两层；任务 k-key-repeat 缺陷 4）。
                    state.release_forwarded_repeat_keys();
                    let repeatable = state
                        .im_xkb
                        .as_ref()
                        .map(|x| x.key_repeats(key))
                        .unwrap_or(true);
                    let now = state.now_secs();
                    state.im_repeat_logical = logical;
                    state.im_repeat_mods = state.im_modifiers;
                    state.im_key_repeat.press(key as u64, now, repeatable);
                } else {
                    state.im_key_repeat.cancel();
                }
                if !consumed
                    && let Some(vk) = state.virtual_keyboard.clone()
                {
                    // 只转发按下；物理松开到达时补发 release（目标应用据此自行重复）。
                    vk.key(state.im_key_time, key, 1); // 按下
                    state.forwarded_keys.insert(key);
                }
                state.im_key_time += 1;
                // 候选窗 popup 刷新（key 即时置脏，下一帧 refresh 提交）。
                state.im_popup_dirty = true;
                state.refresh_im_popup(qh);
            }
            ImGrabEvent::Modifiers {
                mods_depressed,
                mods_latched,
                mods_locked,
                group,
                ..
            } => {
                if let Some(xkb) = state.im_xkb.as_mut() {
                    xkb.update_mask(mods_depressed, mods_latched, mods_locked, group);
                }
                state.im_modifiers = Modifiers {
                    ctrl: mods_depressed & 4 != 0,   // Control_L = 0x04
                    alt: mods_depressed & 8 != 0,    // Alt_L = 0x08
                    shift: mods_depressed & 1 != 0,  // Shift_L = 0x01
                    super_key: mods_depressed & 64 != 0, // Super_L = 0x40
                };
                // 同步修饰键到虚拟键盘（重放的组合键如 Ctrl+C 须带修饰状态）。
                if let Some(vk) = state.virtual_keyboard.clone() {
                    vk.modifiers(mods_depressed, mods_latched, mods_locked, group);
                }
            }
            ImGrabEvent::RepeatInfo { rate, delay } => {
                // 抓取键盘的重复参数（与 wl_keyboard.repeat_info 同义）：传给引擎宿主
                // （Ceyboard 消费键自重复）；rate/delay 负数按 0 处理（协议禁止但防御）。
                let cfg = crate::key_repeat::RepeatConfig::new(
                    delay.max(0) as u32,
                    rate.max(0) as u32,
                );
                state.im_repeat = cfg;
                state.im_key_repeat.set_config(cfg);
                let _ = guard("ime_engine_repeat_info", || {
                    state
                        .app
                        .ime_engine_repeat_info(cfg.rate, cfg.delay_ms)
                });
            }
            _ => {}
        }
    }
}

// popup surface：接收 text_input_rectangle（光标矩形提示）。无请求需处理。
impl Dispatch<ZwpInputPopupSurfaceV2, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &ZwpInputPopupSurfaceV2,
        _event: wayland_protocols_misc::zwp_input_method_v2::client::zwp_input_popup_surface_v2::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

// 虚拟键盘 manager / 对象：无事件需处理，仅保证存活。
impl Dispatch<ZwpVirtualKeyboardManagerV1, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &ZwpVirtualKeyboardManagerV1,
        _event: wayland_protocols_misc::zwp_virtual_keyboard_v1::client::zwp_virtual_keyboard_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpVirtualKeyboardV1, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &ZwpVirtualKeyboardV1,
        _event: wayland_protocols_misc::zwp_virtual_keyboard_v1::client::zwp_virtual_keyboard_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Shell {
    /// 主动绑定引擎宿主：遍历已有 seat，创建 input-method 对象 + grab keyboard + 虚拟键盘。
    /// 幂等（input_method.is_none 才建）。用于绕过 new_capability 竞态（ceyboard 连接时
    /// seat keyboard 能力可能已就绪，能力事件不触发 → grab 未建立 → 键收不到）。
    fn ensure_ime_engine(&mut self, qh: &QueueHandle<Self>) {
        if self.input_method.is_some() && self.virtual_keyboard.is_some() {
            return;
        }
        for seat in self.seat_state.seats() {
            if self.input_method.is_none()
                && let Some(manager) = self.input_method_manager.as_ref()
            {
                let im = manager.get_input_method(&seat, qh, ());
                let grab = im.grab_keyboard(qh, ());
                self.im_keyboard_grab = Some(grab);
                self.input_method = Some(im);
            }
            if self.virtual_keyboard.is_none()
                && let Some(manager) = self.vk_manager.as_ref()
            {
                let vk = manager.create_virtual_keyboard(&seat, qh, ());
                self.virtual_keyboard = Some(vk);
            }
            if self.input_method.is_some() && self.virtual_keyboard.is_some() {
                break;
            }
        }
    }

    /// 引擎宿主 flush：把 App 引擎的 preedit / commit / delete 通过 input-method-v2 上屏。
    /// 幂等：preedit 无变化不重发 set_preedit_string（避免光标抖动）。
    fn flush_engine(&mut self, im: &ZwpInputMethodV2) {
        // 1. 待提交文本（选词/空格/回车）。
        let mut committed = false;
        loop {
            let Some(text) = guard("ime_engine_take_commit", || self.app.ime_engine_take_commit())
                .flatten()
            else {
                break;
            };
            im.commit_string(text);
            committed = true;
        }
        // 2. 待删除周边文本（退格）。double-buffered → 须 commit 才生效。
        //    App 以「字符数」请求（before=1 = 删光标前一字符）；协议按字节，
        //    CJK 字符 3 字节，据周边文本缓存换算字节数（整字符删，不劈码点）。
        let Some((before_chars, after_chars)) =
            guard("ime_engine_take_delete", || self.app.ime_engine_take_delete())
        else {
            return;
        };
        if before_chars > 0 || after_chars > 0 {
            let before_bytes = self.chars_to_bytes_before(before_chars);
            let after_bytes = self.chars_to_bytes_after(after_chars);
            im.delete_surrounding_text(before_bytes, after_bytes);
            committed = true;
        }
        // 3. 组合态 preedit（变化才发）。double-buffered → 变化时 commit 才生效。
        let Some((preedit, cursor_byte)) =
            guard("ime_engine_preedit", || self.app.ime_engine_preedit())
        else {
            return;
        };
        let cursor = cursor_byte.map(|c| c as i32).unwrap_or(-1);
        if self.im_preedit_cache.as_deref() != Some(preedit.as_str()) {
            im.set_preedit_string(preedit.clone(), cursor, cursor);
            self.im_preedit_cache = Some(preedit);
            committed = true;
        }
        // 4. 提交（serial = 已收到 done 数）。
        if committed {
            im.commit(self.im_done_serial);
        }
    }

    /// 光标前 `n` 字符 → 字节数（据周边文本缓存）。缺缓存时退化为 n 字节。
    fn chars_to_bytes_before(&self, n: u32) -> u32 {
        let Some((text, cursor, _anchor)) = self.im_surrounding.as_ref() else {
            return n;
        };
        // 夹到字符边界：客户端给的光标可能是字节偏移且落在多字节字符中间（P0-4）。
        let cursor = floor_char_boundary(text, (*cursor as usize).min(text.len()));
        let prefix = &text[..cursor];
        let n = (n as usize).min(prefix.chars().count());
        // 取前缀最后 n 字符的字节长度。
        let chars: Vec<char> = prefix.chars().collect();
        let len = chars.len();
        chars[len - n..].iter().map(|c| c.len_utf8()).sum::<usize>() as u32
    }

    /// 光标后 `n` 字符 → 字节数。
    fn chars_to_bytes_after(&self, n: u32) -> u32 {
        let Some((text, cursor, _anchor)) = self.im_surrounding.as_ref() else {
            return n;
        };
        let cursor = floor_char_boundary(text, (*cursor as usize).min(text.len()));
        let suffix = &text[cursor..];
        let n = (n as usize).min(suffix.chars().count());
        suffix.chars().take(n).map(|c| c.len_utf8()).sum::<usize>() as u32
    }

    /// 候选窗 popup surface 每帧刷新：按引擎状态建/调整 surface，渲染候选窗 Scene 提交。
    /// 合成器把 `zwp_input_popup_surface_v2` 渲染到 Layer 6 Overlay（跟随光标）。
    fn refresh_im_popup(&mut self, qh: &QueueHandle<Self>) {
        let Some((pw, ph)) = guard("ime_engine_popup_size", || self.app.ime_engine_popup_size())
        else {
            return;
        };
        let active = self.im_active && pw > 0.0 && ph > 0.0;
        let has_input_method = self.input_method.is_some();

        // 引擎失活 / 无 popup 内容 → 释放 popup surface。
        if !active || !has_input_method {
            if let Some(popup) = self.im_popup.take() {
                // popup surface 无独立 destroy；wl_surface 销毁即消失。
                popup.surface.destroy();
                // 此分支不会再调绘制入口，释放事件本身必须撤下候选的无障碍视图。
                let _ = guard("ime_engine_popup_hidden", || self.app.ime_engine_popup_hidden());
                log::info!("IME 候选窗 popup 已释放");
            }
            return;
        }

        // 尺寸变化或首次 → 重建 popup surface（wl_surface 尺寸由 SHM buffer 决定）。
        // ⚠ CPU 光栅器不复建（resize 复用），避免候选内容变化时 surface 重建闪烁。
        let size_changed = self
            .im_popup
            .as_ref()
            .map(|p| (p.width - pw).abs() > 0.5 || (p.height - ph).abs() > 0.5)
            .unwrap_or(true);
        if size_changed && self.im_popup.is_some() {
            // 仅更新记录尺寸，不 destroy/recreate（surface 尺寸由 SHM buffer 驱动，
            // CPU 光栅器 resize 即可）。
            if let Some(p) = self.im_popup.as_mut() {
                p.width = pw;
                p.height = ph;
            }
            // 自证候选面**最终**逻辑尺寸：验收取 ROI 必须用它（× scale 得物理），
            // 不得用创建时尺寸 —— 候选数变化会 resize。参 docs/research/c2/policy.md。
            log::info!(
                "IME 候选窗 popup 尺寸更新：{pw:.0}×{ph:.0} scale={} → 物理 {:.0}×{:.0}",
                self.scale,
                pw * self.scale,
                ph * self.scale
            );
            self.im_popup_dirty = true; // 尺寸变化须重渲染提交。
        }
        if self.im_popup.is_none() {
            let Some(im) = self.input_method.clone() else {
                return;
            };
            let surface = self.compositor_state.create_surface(qh);
            // SHM buffer 按合成器 scale 渲染（物理像素），须声明 buffer_scale 让合成器
            // 按 1x 逻辑缩放 —— 缺失则 HiDPI 下候选窗错位/模糊。
            surface.set_buffer_scale(self.scale.round().max(1.0) as i32);
            let popup = im.get_input_popup_surface(&surface, qh, ());
            log::info!("IME 候选窗 popup 创建：{pw:.0}×{ph:.0} scale={}", self.scale);
            let mut out =
                SurfaceOutput::new(self.dmabuf_allowed, self.dmabuf_device.clone());
            if let Some((dev, formats)) = self.dmabuf_feedback.clone() {
                out.set_feedback(dev, &formats);
            }
            self.im_popup = Some(ImPopupSurface {
                surface: surface.clone(),
                popup,
                cpu: None,
                renderer: None,
                out,
                width: pw,
                height: ph,
            });
            self.im_popup_dirty = true; // 新 surface 首帧须渲染。
        }

        let needs_init = self
            .im_popup
            .as_ref()
            .map(|p| p.cpu.is_none() && p.renderer.is_none())
            .unwrap_or(false);
        if needs_init {
            let surf = self.im_popup.as_ref().unwrap().surface.clone();
            let class = SurfaceClass::ImePopup;
            let area = ((pw * self.scale).max(0.0) * (ph * self.scale).max(0.0)) as u64;
            let hz = default_expected_hz(class);
            let gpu_ok = self.gpu_available();
            let one_canvas = crate::renderer_policy::one_canvas();
            let kind =
                crate::renderer_policy::choose_ime_popup_renderer(area, hz, gpu_ok, one_canvas);
            let reason = if one_canvas {
                crate::renderer_policy::decision_reason(class, area, hz, gpu_ok, one_canvas)
            } else {
                "KANESUMI_ONE_CANVAS 关闭，保留候选窗恒 CPU 接线".to_string()
            };
            log::info!(
                "渲染器选择：候选窗（{:.0}x{:.0}，scale {}）area={}px² hz={:.1} → {:?}（{}）",
                pw,
                ph,
                self.scale,
                area,
                hz,
                kind,
                reason,
            );
            if kind == RendererKind::Gpu {
                if let Some(ctx) = self.ensure_gpu_context(&surf) {
                    match SurfaceRenderer::with_context(
                        ctx,
                        &self.conn,
                        &surf,
                        pw,
                        ph,
                        self.scale,
                        true,
                    ) {
                        Ok(mut r) => {
                            // 预热：空场景提交一次，强制管线/着色器编译。
                            r.render(&self.engine, &Scene::default());
                            log::info!("候选窗 wgpu 渲染器已创建（{}）", r.diagnostics());
                            if let Some(p) = self.im_popup.as_mut() {
                                p.renderer = Some(r);
                            }
                        }
                        Err(e) => {
                            log::warn!("候选窗 wgpu 渲染器创建失败（{e:?}），回退 CPU");
                            if let Some(p) = self.im_popup.as_mut() {
                                p.cpu = Some(CpuRenderer::new(pw, ph, self.scale));
                            }
                        }
                    }
                } else {
                    log::warn!("候选窗 wgpu 共享上下文不可用，回退 CPU");
                    if let Some(p) = self.im_popup.as_mut() {
                        p.cpu = Some(CpuRenderer::new(pw, ph, self.scale));
                    }
                }
            } else if let Some(p) = self.im_popup.as_mut() {
                p.cpu = Some(CpuRenderer::new(pw, ph, self.scale));
            }
        } else if size_changed {
            // 尺寸变化：resize 复用（避免重建闪烁）。
            if let Some(p) = self.im_popup.as_mut() {
                if let Some(cpu) = p.cpu.as_mut() {
                    cpu.resize(pw, ph, self.scale);
                }
                if let Some(r) = p.renderer.as_mut() {
                    r.resize(pw, ph, self.scale);
                }
            }
        }
        // 候选窗内容仅在 dirty（key 变化 / 尺寸变化 / 首次）时渲染提交——
        // 每帧无条件 SHM 提交会致候选窗闪烁。
        if !self.im_popup_dirty {
            return;
        }
        self.im_popup_dirty = false;
        let t_render = Instant::now();
        // 候选窗 Scene（App 引擎驱动）。
        let scene = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.app.ime_engine_popup_scene(&self.engine)
        }));
        let scene = match scene {
            Ok(s) => s,
            Err(_) => {
                log::error!("App::ime_engine_popup_scene panic，跳过本帧");
                return;
            }
        };
        let render_ms = t_render.elapsed().as_secs_f32() * 1000.0;
        let mut raster_ms = 0.0f32;
        let mut commit_ms = 0.0f32;
        let mut gpu_samples: Vec<kanesumi_render::GpuSample> = Vec::new();
        let mut draws = None;
        let mut acquire_ms = None;
        let mut c15_stats = None;
        // dk3-perf：候选窗同样逐帧记分段（打字时每键一帧，尖峰要能归段）。
        let mut gpu_timing: Option<crate::perf::FrameTiming> = None;
        let mut cpu_upload_bytes = 0u64;

        if let Some(im_popup) = self.im_popup.as_mut() {
            if let Some(cpu) = im_popup.cpu.as_mut() {
                let (srw, srh) = cpu.physical_size();
                let t = Instant::now();
                let rgba = cpu.render(&self.engine, &scene, None);
                raster_ms = t.elapsed().as_secs_f32() * 1000.0;
                cpu_upload_bytes = (srw as u64) * (srh as u64) * 4;
                // 候选窗同样走 dmabuf 直通（打字时每键一提交 → 收益最直接的表面）。
                let t = Instant::now();
                let surface = im_popup.surface.clone();
                im_popup.out.commit(
                    qh,
                    self.shm.as_ref(),
                    &self.dmabuf,
                    &surface,
                    srw,
                    srh,
                    rgba,
                    self.scale,
                    None,
                );
                commit_ms = t.elapsed().as_secs_f32() * 1000.0;
            } else if let Some(r) = im_popup.renderer.as_mut() {
                let t = Instant::now();
                r.render_with_damage(&self.engine, &scene, None);
                raster_ms = t.elapsed().as_secs_f32() * 1000.0;
                gpu_timing = Some(r.take_frame_timing());
                gpu_samples = r.drain_gpu_samples();
                draws = r.last_draws();
                acquire_ms = r.take_acquire_ms();
                c15_stats = r.last_c15_stats();
            }
        }

        self.perf_im_popup.record(render_ms, raster_ms, commit_ms);
        if let Some(n) = draws {
            self.perf_im_popup.record_draws(n);
        }
        if let Some(ms) = acquire_ms {
            self.perf_im_popup.record_acquire(ms);
        }
        for sample in &gpu_samples {
            self.perf_im_popup.record_gpu_sample(sample);
        }
        self.gpu_log_im_popup
            .push_samples(gpu_samples.iter().map(|s| s.total_ms));
        crate::perf::maybe_log_gpu_passes("im_popup", &gpu_samples);
        if let Some((inc, dmg_pct, insts)) = c15_stats {
            self.perf_im_popup.record_c15(inc, dmg_pct, insts);
        }
        // dk3-perf：分段耗时 + 尖峰日志。
        let cpu_path = gpu_timing.is_none();
        let mut timing = gpu_timing.unwrap_or_default();
        timing.scene_ms = render_ms;
        timing.scene_cmds = scene.commands.len() as u32;
        if cpu_path {
            timing.encode_ms = raster_ms;
            timing.submit_ms = commit_ms;
            timing.upload_bytes = cpu_upload_bytes;
        }
        timing.new_surface = std::mem::take(&mut self.surface_created);
        self.perf_im_popup.record_phases(&timing);
        let gpu_ms = self.gpu_log_im_popup.take();
        crate::perf::maybe_spike_with_gpu(
            &self.perf_proc,
            &format!("{:?}", self.role),
            "im_popup",
            &timing,
            gpu_ms,
        );
        crate::perf::pacing_present_named(
            &format!("{:?}:im_popup", self.role),
            Instant::now(),
            self.frame_clock.current_predicted_present(),
        );
    }
}

// ── SHM 提交（Ether 合成器 dmabuf 不可见 → 离屏读回 wl_shm 提交）─────────────

/// 创建可共享内存文件（/dev/shm 优先，回退 /tmp）供 wl_shm pool 使用。参 settings/topbar.rs。
///
/// 失败返回 `None` 而非 panic（2026-09-22 审计 P0-4）：`/dev/shm` 满或权限异常时，
/// 旧实现的 `unwrap()` 会直接杀死整个客户端进程。正确行为是**丢帧 + 落盘诊断**。
fn shm_open(size: usize) -> Option<std::fs::File> {
    let name = format!("ether-kanesumi-{}", std::process::id());
    let base = if std::path::Path::new("/dev/shm").exists() {
        "/dev/shm"
    } else {
        "/tmp"
    };
    let path = format!("{}/{}", base, name);
    let file = match std::fs::File::options()
        .read(true)
        .write(true)
        .create(true)
        .open(&path)
    {
        Ok(f) => f,
        Err(e) => {
            log::error!("shm_open 打开 {path} 失败: {e}");
            return None;
        }
    };
    std::fs::remove_file(&path).ok();
    if let Err(e) = file.set_len(size as u64) {
        log::error!("shm_open set_len({size}) 失败（{base} 是否已满？）: {e}");
        return None;
    }
    Some(file)
}

/// 用渲染读回的像素更新 SHM 表面（RGBA→BGRA R/B 交换；单缓冲复用；尺寸变化重建）。
/// wl_shm Argb8888 = 内存 [B,G,R,A]（little-endian），与 Bgra8UnormSrgb readback 一致。
#[allow(clippy::too_many_arguments)]
/// 两矩形并集（外接框）。S4 损坏矩形累积用。
fn union_rect(a: Rect, b: Rect) -> Rect {
    let x0 = a.origin.x.min(b.origin.x);
    let y0 = a.origin.y.min(b.origin.y);
    let x1 = a.right().max(b.right());
    let y1 = a.bottom().max(b.bottom());
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

/// 计算本槽位需写入区（物理像素）：全量帧 / 槽位内容不可用（新建）→ 全量（None）；
/// 局部帧 → 本帧 damage ∪ 自上次写该槽后的累积损伤（buffer-age 回补）。
/// 纯函数，单测覆盖回补逻辑。
fn compute_write_region(
    fresh_pool: bool,
    needs_full: bool,
    damage: Option<Rect>,
    partial: Option<Rect>,
) -> Option<Rect> {
    if fresh_pool || needs_full || damage.is_none() {
        None
    } else {
        let d = damage.unwrap();
        Some(match partial {
            Some(p) => union_rect(p, d),
            None => d,
        })
    }
}

/// 逐帧损伤归因开关（`KANESUMI_DAMAGE_TRACE=1`）：记录本帧损伤矩形与「退成整幅」的原因
/// （外框脏 / 目标失效）。缺省关。
fn damage_trace_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("KANESUMI_DAMAGE_TRACE").as_deref() == Ok("1"))
}

/// 主表面是否开启元素树损伤剔除（`App::set_damage_cull`）。
///
/// 参 ELEMENT_TREE「compose 剔除」。CanvasV2 恒为 `false`：其损伤剔除在 `canvas_v2` 内按
/// **物理**损伤 `damage_phys_rect`（含 1 px AA 外扩）经 `inst_intersects` 完成；若在 Tree 层
/// 提前按**未外扩**的逻辑损伤剔除，外扩环带内的邻接图元会被丢掉 —— 增量清除 D 后该环带
/// 出现空洞，与整幅重画对拍 mismatch（参报告 §三.1、§七）。
/// 非 V2（CPU / V1）路径不涉及外扩，保持既有语义 `target_valid && !canvas_full_forced()` 不变。
fn damage_cull_active_for(is_v2: bool, target_valid: bool, full_forced: bool) -> bool {
    if is_v2 {
        false
    } else {
        target_valid && !full_forced
    }
}

fn sparse_write_region(fresh: bool, full: bool, untouched: bool, sparse: bool, damage: Option<Rect>, partial: Option<Rect>) -> Option<Rect> {
    // 只有从未写过的零槽才跳过全量初始化；损伤已涵盖本帧全部前景。
    let clear = sparse && untouched && damage.is_some();
    compute_write_region(fresh && !clear, full && !clear, damage, partial)
}

pub(super) fn commit_shm_buffers(
    shm: &wl_shm::WlShm,
    qh: &QueueHandle<Shell>,
    surface: &wl_surface::WlSurface,
    state: &mut ShmBuffers,
    width: u32,
    height: u32,
    bgra: &[u8],
    scale: f32,
    damage: (Option<Rect>, bool),
) -> bool {
    use std::os::fd::AsFd;
    let (damage, sparse) = damage;
    state.last_upload_bytes = 0;

    let expected = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(4);
    if bgra.len() < expected || width == 0 || height == 0 {
        return false;
    }
    // 尺寸变化或 pool 未建 → 重建（pool 大小 = 2×expected，容纳双缓冲）。
    let fresh_pool = state.pool.is_none() || state.width != width || state.height != height;
    if fresh_pool {
        // 先建新 pool 所需的 shm 文件，**成功后再拆旧的**：失败时保持旧 pool 原样并丢帧，
        // 下一帧再试（2026-09-22 审计 P0-4 —— 旧实现 unwrap 直接杀进程）。
        let Some(fd) = shm_open(expected * 2) else {
            write_diag(
                "ether-shm-error.log",
                "shm_open 失败：无法为 wl_shm 建立共享内存池（/dev/shm 是否已满？）\n",
            );
            return false;
        };
        state.pool.take().map(|p| p.destroy());
        for b in state.buffers.iter_mut() {
            b.take().map(|b| b.destroy());
        }
        state.mmap = None;
        state.in_flight = [false, false];
        state.next = 0;
        state.needs_full = [true, true];
        state.untouched = [true, true];
        state.partial = [None, None];
        // `fd` 由 `shm_open(expected * 2)` 新建并 `set_len` 到恰好 `expected * 2` 字节
        // （`map_mut` 映射整个文件长度）；文件创建后立即 unlink，只有本进程持有句柄，
        // 映射期间无其它写者。`MmapMut` 不取得文件所有权，`fd` 在此后交给
        // `create_pool`（`as_fd` 只借用）仍保持打开，映射有效。
        // SAFETY: 文件长度 = 映射长度、创建后无外部写者，满足 `map_mut` 的安全性契约。
        let mmap = unsafe { memmap2::MmapMut::map_mut(&fd) }.ok();
        let pool = shm.create_pool(fd.as_fd(), (expected * 2) as i32, qh, ());
        for i in 0..2 {
            let buf = pool.create_buffer(
                (i * expected) as i32,
                width as i32,
                height as i32,
                (width * 4) as i32,
                wl_shm::Format::Argb8888,
                qh,
                (),
            );
            state.buffers[i] = Some(buf);
        }
        state.pool = Some(pool);
        state.mmap = mmap;
        state.width = width;
        state.height = height;
    }
    // 找一个空闲槽位（优先 next，其次另一个；双缓冲都飞则跳过本帧）。
    let idx = if !state.in_flight[state.next] {
        state.next
    } else if !state.in_flight[1 - state.next] {
        1 - state.next
    } else {
        return false;
    };
    // 本槽位需写入区（物理像素）：
    // - 全量帧 / 槽位内容不可用（新建）→ 整面；
    // - 局部帧 → 本帧 damage ∪ 自上次写该槽后的累积损伤（buffer-age 回补：
    //   该槽可能两帧未写，其间其它区域变化过 —— 与合成器侧 damage 上传区间对齐）。
    // 参 compositor render/damage.rs 的 age 回补同款思路。
    let write_region = sparse_write_region(fresh_pool, state.needs_full[idx], state.untouched[idx], sparse, damage, state.partial[idx]);
    // 物理拷贝区（与下方 damage_buffer 发送区间一致 —— 合成器只上传该区，
    // mmap 须恰好写完该区，槽位经 partial 累积回补保持与 CpuRenderer buf 同步）。
    let (cx0, cy0, cw, ch) = match write_region {
        Some(d) => {
            let x0 = (d.origin.x * scale).floor().clamp(0.0, width as f32) as u32;
            let y0 = (d.origin.y * scale).floor().clamp(0.0, height as f32) as u32;
            let x1 = (d.right() * scale).ceil().clamp(0.0, width as f32) as u32;
            let y1 = (d.bottom() * scale).ceil().clamp(0.0, height as f32) as u32;
            (x0, y0, (x1 - x0).max(0), (y1 - y0).max(0))
        }
        None => (0, 0, width, height),
    };
    // 局部拷贝 + R/B 交换：只写写入区行（其余像素保留槽位上帧内容）。
    if let Some(mmap) = state.mmap.as_mut() {
        let base = idx * expected;
        let row_bytes = cw as usize * 4;
        for py in cy0..cy0 + ch {
            let src_start = (py * width + cx0) as usize * 4;
            let dst_start = base + src_start;
            if src_start + row_bytes > bgra.len() || dst_start + row_bytes > mmap.len() {
                break;
            }
            crate::pixel_copy::rgba_to_bgra(
                &mut mmap[dst_start..dst_start + row_bytes],
                &bgra[src_start..src_start + row_bytes],
            );
        }
    }
    // 槽位状态更新（buffer-age 回补登记）。
    state.needs_full[idx] = false;
    state.untouched[idx] = false;
    state.partial[idx] = None;
    match damage {
        Some(d) => {
            // 另一槽未写期间本帧损伤发生 → 累积，下次写该槽时回补。
            if state.needs_full[1 - idx] {
                state.partial[1 - idx] = None;
            } else {
                state.partial[1 - idx] = Some(match state.partial[1 - idx] {
                    Some(p) => union_rect(p, d),
                    None => d,
                });
            }
        }
        None => {
            // 全量帧：另一槽内容相对当前帧整体过期。
            state.needs_full[1 - idx] = true;
            state.partial[1 - idx] = None;
        }
    }
    if let Some(buf) = state.buffers[idx].as_ref() {
        surface.attach(Some(buf), 0, 0);
        // damage：与 mmap 写入区一致（合成器只上传该区）；None = 全量。
        // 不报 damage 时 KWin 等合成器可能不重绘表面。
        if surface.version() >= 4 {
            surface.damage_buffer(cx0 as i32, cy0 as i32, cw as i32, ch as i32);
        } else if let Some(d) = write_region {
            // 旧协议 damage 用表面坐标（逻辑）；未提供 scale 换算时四舍五入。
            surface.damage(
                d.origin.x.round() as i32,
                d.origin.y.round() as i32,
                d.size.width.round() as i32,
                d.size.height.round() as i32,
            );
        } else {
            surface.damage(0, 0, width as i32, height as i32);
        }
        surface.commit();
        state.in_flight[idx] = true;
        state.next = 1 - idx;
        state.last_upload_bytes = cw as u64 * ch as u64 * 4;
    }
    true
}

// ── SHM 相关空事件处理（wl_shm / pool / buffer，无事件需处理）──────────────

impl Dispatch<wl_shm::WlShm, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &wl_shm::WlShm,
        _event: wl_shm::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_shm_pool::WlShmPool, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &wl_shm_pool::WlShmPool,
        _event: wl_shm_pool::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_buffer::WlBuffer, ()> for Shell {
    fn event(
        state: &mut Self,
        proxy: &wl_buffer::WlBuffer,
        event: wl_buffer::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        // release：合成器用完了该缓冲 → 标记可复用（避免重复 attach 同缓冲触发 EBUSY）。
        if let wl_buffer::Event::Release = event {
            // 主表面 / 各浮层 / IME 候选窗 —— 每份输出缓冲（SHM 或 dmabuf 槽）都要认领，
            // 否则双缓冲耗尽后该表面冻结（dmabuf 槽同样靠 release 复位 in_flight）。
            if state.main_out.mark_released(proxy) {
                return;
            }
            if state.comp.mark_released(proxy) {
                state.retry_pending_layers(_qh);
                return;
            }
            for slot in &mut state.floating_out {
                if slot.mark_released(proxy) {
                    return;
                }
            }
            if state.popup_buffer_released(proxy) {
                return;
            }
            if let Some(popup) = state.im_popup.as_mut() {
                popup.out.mark_released(proxy);
            }
        }
    }
}

impl Dispatch<XdgActivationV1, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &XdgActivationV1,
        _event: <XdgActivationV1 as Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<XdgActivationTokenV1, ()> for Shell {
    fn event(
        state: &mut Self,
        proxy: &XdgActivationTokenV1,
        event: <XdgActivationTokenV1 as Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if let XdgActivationTokenEvent::Done { token } = event {
            // 只收自己发出的那次请求；应用主动取消后迟到的令牌直接丢弃。
            if state.token_request.as_ref().is_some_and(|t| t == proxy) {
                state.token_request = None;
                state.token_out = Some(token);
            }
        }
    }
}

impl Dispatch<ZwpPrimarySelectionDeviceManagerV1, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &ZwpPrimarySelectionDeviceManagerV1,
        _event: <ZwpPrimarySelectionDeviceManagerV1 as Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpPrimarySelectionDeviceV1, ()> for Shell {
    wayland_client::event_created_child!(Shell, ZwpPrimarySelectionDeviceV1, [
        wayland_protocols::wp::primary_selection::zv1::client::zwp_primary_selection_device_v1::EVT_DATA_OFFER_OPCODE
            => (ZwpPrimarySelectionOfferV1, ()),
    ]);

    fn event(
        state: &mut Self,
        _proxy: &ZwpPrimarySelectionDeviceV1,
        event: <ZwpPrimarySelectionDeviceV1 as Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            PrimaryDeviceEvent::DataOffer { offer } => {
                state.primary_mimes.clear();
                state.primary_offer = Some(offer);
            }
            PrimaryDeviceEvent::Selection { id } => match id {
                Some(offer) => {
                    state.primary_offer = Some(offer);
                    state.read_primary_selection();
                }
                None => {
                    // 主选区被清空（源退出）→ 本地缓存同步清掉；不清别的应用的选择。
                    state.primary_offer = None;
                    state.primary_mimes.clear();
                    state.primary_text = None;
                    state.app.on_primary_text(String::new());
                    state
                        .app
                        .on_selection_changed(SelectionKind::Primary, Vec::new());
                }
            },
            _ => {}
        }
    }
}

impl Dispatch<ZwpPrimarySelectionOfferV1, ()> for Shell {
    fn event(
        state: &mut Self,
        _proxy: &ZwpPrimarySelectionOfferV1,
        event: <ZwpPrimarySelectionOfferV1 as Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        if let PrimaryOfferEvent::Offer { mime_type } = event {
            state.primary_mimes.push(mime_type);
        }
    }
}

impl Dispatch<ZwpPrimarySelectionSourceV1, ()> for Shell {
    fn event(
        state: &mut Self,
        _proxy: &ZwpPrimarySelectionSourceV1,
        event: <ZwpPrimarySelectionSourceV1 as Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            PrimarySourceEvent::Send { mime_type, fd } => {
                // 与剪贴板同款：按 offer 过的 MIME 回写原始字节（文本五种 / image/png）。
                if let Some(bytes) = state
                    .primary_owner
                    .data()
                    .and_then(|d| d.get(&mime_type))
                {
                    let mut file = std::fs::File::from(fd);
                    let _ = file.write_all(bytes);
                }
            }
            // 只有当前 source 的取消才清（旧 source 的取消会晚到，tp-a8 §5.2）。
            PrimarySourceEvent::Cancelled if state.primary_owner.cancelled(&_proxy.id()) => {
                state.primary_source = None;
            }
            _ => {}
        }
    }
}

impl Dispatch<WpCursorShapeManagerV1, ()> for Shell {
    fn event(
        _state: &mut Self,
        _proxy: &WpCursorShapeManagerV1,
        _event: <WpCursorShapeManagerV1 as Proxy>::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 拖放动作归一（tp-b2c）：`set_actions` 的掩码与 preferred 都不得含 Ask，
    /// 且 preferred 必须恰好一位；Ask 的最终决定由 `ask_decided` 提供。
    #[test]
    fn dnd_actions_normalized_without_ask_and_single_preferred() {
        use kanesumi_element::DndActions;

        // Copy|Ask → 掩码 Copy、preferred Copy。
        let (mask, preferred) =
            normalize_dnd_actions(DndActions::COPY | DndActions::ASK, None);
        assert_eq!(mask, DndActions::COPY);
        assert_eq!(preferred, DndActions::COPY);

        // Ask 单独 → NONE，调用方据此不发 set_actions，只拒绝 MIME。
        let (mask, preferred) = normalize_dnd_actions(DndActions::ASK, None);
        assert_eq!(mask, DndActions::NONE);
        assert_eq!(preferred, DndActions::NONE);

        // Move|Copy → 单选其一，掩码与 preferred 一致。
        let (mask, preferred) =
            normalize_dnd_actions(DndActions::MOVE | DndActions::COPY, None);
        assert_eq!(mask, preferred);
        assert_eq!(preferred, DndActions::COPY);

        // Ask 已决定时沿用决定，不再回问。
        let (_, preferred) =
            normalize_dnd_actions(DndActions::COPY | DndActions::ASK, Some(DndActions::MOVE));
        assert_eq!(preferred, DndActions::MOVE);

        // 任意输入组合：结果永不含 Ask，preferred 永远只有一位，两者一致。
        let all = DndActions::COPY | DndActions::MOVE | DndActions::ASK;
        let inputs = [
            DndActions::NONE,
            DndActions::COPY,
            DndActions::MOVE,
            DndActions::ASK,
            DndActions::COPY | DndActions::ASK,
            all,
        ];
        let decisions = [
            None,
            Some(DndActions::COPY),
            Some(DndActions::MOVE),
            Some(DndActions::NONE),
        ];
        for input in inputs {
            for decided in decisions {
                let (mask, preferred) = normalize_dnd_actions(input, decided);
                assert!(
                    !mask.contains(DndActions::ASK),
                    "{input:?}/{decided:?}: 掩码含 Ask"
                );
                assert!(
                    !preferred.contains(DndActions::ASK),
                    "{input:?}/{decided:?}: preferred 含 Ask"
                );
                assert_eq!(mask, preferred, "{input:?}/{decided:?}: 掩码与 preferred 不一致");
                let bits = preferred.bits();
                assert!(
                    bits == 0 || bits.is_power_of_two(),
                    "{input:?}/{decided:?}: preferred 不是单值"
                );
            }
        }
    }

    /// 有效光栅倍率：有 viewport 走真实倍率，没有就向上取整（协议只能报整数）。
    /// 参 docs/HIDPI_PLAN.md §Ⅰ、裁定 §148。
    #[test]
    fn raster_scale_matches_buffer_scale_without_viewport() {
        assert_eq!(effective_raster_scale(1.5, true), 1.5, "有 viewport 原生 1.5×");
        assert_eq!(effective_raster_scale(1.5, false), 2.0, "无 viewport 必须按 2 光栅");
        assert_eq!(effective_raster_scale(2.0, false), 2.0);
        assert_eq!(effective_raster_scale(1.0, false), 1.0);
        assert_eq!(effective_raster_scale(1.25, false), 2.0);
        // 坏值不得放大缓冲。
        assert_eq!(effective_raster_scale(0.0, true), 1.0);
        assert_eq!(effective_raster_scale(f32::NAN, true), 1.0);
    }

    /// 整数倍率来源：`preferred_buffer_scale` 与 `wl_output.scale` + `enter` 走同一通道
    /// （sctk 把后者合成为同一回调），都必须能单独生效（tp-a9 §做什么 2）。
    #[test]
    fn integer_scale_from_either_output_or_surface_is_adopted() {
        // 只有 output scale：老合成器没有 wl_compositor v6，sctk 由已进入输出的最大 scale 合成。
        assert_eq!(
            select_scale(None, Some(2.0)),
            Some((2.0, ScaleSource::Integer))
        );
        // wl_compositor v6 的 preferred_buffer_scale：数值直接来自表面通告。
        assert_eq!(
            select_scale(None, Some(3.0)),
            Some((3.0, ScaleSource::Integer))
        );
    }

    /// 分数协议压过整数通告（sway 在整数 2× 下两者都发 2；1.5× 下整数是向上取整的 2）。
    #[test]
    fn fractional_scale_beats_integer_announcement() {
        assert_eq!(
            select_scale(Some(1.5), Some(2.0)),
            Some((1.5, ScaleSource::Fractional))
        );
        assert_eq!(
            select_scale(Some(2.0), Some(2.0)),
            Some((2.0, ScaleSource::Fractional))
        );
        // 全无来源 → None：维持现值，不回落到 1.0。
        assert_eq!(select_scale(None, None), None);
        // 坏值不参与（0 / NaN / 负数）。
        assert_eq!(select_scale(Some(f32::NAN), Some(0.0)), None);
        assert_eq!(select_scale(Some(-1.5), None), None);
    }

    /// 倍率热切换：同一会话里 1 → 2 → 1.5 → 1，每次都必须选到新值。
    ///
    /// 序列取自无头 sway 的 `WAYLAND_DEBUG`：分数协议始终在，整数通告在 1.5× 时是
    /// 向上取整的 2。若选择逻辑按到达顺序生效，1.5 会先按 2 出一帧缓冲。
    #[test]
    fn scale_source_follows_hot_switch_sequence() {
        let frames = [(1.0_f32, 1.0_f32), (2.0, 2.0), (1.5, 2.0), (1.0, 1.0)];
        let seen: Vec<f32> = frames
            .iter()
            .map(|(frac, int)| {
                select_scale(Some(*frac), Some(*int))
                    .expect("热切换后必须有来源")
                    .0
            })
            .collect();
        assert_eq!(seen, vec![1.0, 2.0, 1.5, 1.0]);
    }

    // ── 选择源生命周期（tp-a8 §5.2）：旧 source 的 cancelled 不得清新内容 ──

    /// 主选区：A 写入 → B 写入新文本 → 投递 A 的 cancelled，读回必须仍是 B 的文本。
    ///
    /// 原缺陷：`ZwpPrimarySelectionSourceV1` 的 `Cancelled` 无条件清数据；合成器在新
    /// `set_selection` 之后才发旧 source 的 `cancelled`，于是紧接着的 `send` 写 0 字节
    ///（tp-a8 报告 §5.2 的 WAYLAND_DEBUG）。
    #[test]
    fn stale_primary_source_cancelled_keeps_second_write() {
        let mut owner = SelectionSource::default();
        owner.set(1u64, "第一次写入".to_string()); // source A
        owner.set(2u64, "第二次写入".to_string()); // source B（当前）
        assert!(!owner.cancelled(&1), "旧 source 的 cancelled 必须被忽略");
        assert_eq!(
            owner.data().map(String::as_str),
            Some("第二次写入"),
            "旧 source 的取消不得清掉 B 的文本"
        );
        assert!(owner.cancelled(&2), "当前 source 的 cancelled 才允许清");
        assert_eq!(owner.data(), None);
    }

    /// 普通剪贴板：同款路径（`wl_data_source` 的 `cancelled` 原先只比了拖放源）。
    #[test]
    fn stale_clipboard_source_cancelled_keeps_new_payload() {
        let png = vec![0x89, b'P', b'N', b'G'];
        let mut owner = SelectionSource::default();
        owner.set(10u64, crate::clipboard::ClipboardData::text("旧内容"));
        owner.set(11u64, crate::clipboard::ClipboardData::image_png(png.clone()));
        assert!(!owner.cancelled(&10), "旧剪贴板 source 的取消必须被忽略");
        assert_eq!(
            owner.data().and_then(|d| d.get("image/png")),
            Some(png.as_slice()),
            "读回必须仍是新 source 的数据"
        );
        assert!(owner.cancelled(&11), "当前剪贴板 source 的取消才允许清");
        assert_eq!(owner.data(), None);
    }

    #[test]
    fn sparse_initial_write_uses_zeroes_but_never_trusts_an_old_slot() {        let damage = Some(r(10.0, 20.0, 30.0, 40.0));
        assert_eq!(sparse_write_region(true, true, true, true, damage, None), damage);
        assert_eq!(sparse_write_region(false, true, false, true, damage, None), None,
            "已写过且整体过期的槽仍必须全量回补");
        assert_eq!(sparse_write_region(true, true, true, false, damage, None), None,
            "普通表面不得跳过原有全量初始化");
        let history = Some(r(80.0, 20.0, 10.0, 40.0));
        assert_eq!(sparse_write_region(false, false, false, true, damage, history), Some(r(10.0, 20.0, 80.0, 40.0)),
            "已写过的槽继续累计 buffer-age 损伤");
    }

    fn r(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::new(x, y, w, h)
    }

    // ── 拖放收尾（tp-b2b）：Ask 动作位、图标上限与缺省样式 ──

    #[test]
    fn dnd_action_bits_roundtrip_includes_ask() {
        use wayland_client::protocol::wl_data_device_manager::DndAction as Wl;
        let all = kanesumi_element::DndActions::COPY
            | kanesumi_element::DndActions::MOVE
            | kanesumi_element::DndActions::ASK;
        assert_eq!(all.bits(), 0b111, "三个动作位都要保留");
        assert!(dnd_actions_from(Wl::Ask).contains(kanesumi_element::DndActions::ASK));
        assert_eq!(wl_dnd_action(kanesumi_element::DndActions::ASK), Wl::Ask);
        let round = dnd_actions_from(wl_dnd_action(all));
        assert_eq!(round, all, "动作位经协议往返不得丢失");
    }

    #[test]
    fn drag_icon_default_truncates_text_and_uses_accent_stroke() {
        use kanesumi_canvas::scene::SceneCommand;
        let theme = MetroTheme::ether_dark();
        let long = "长".repeat(100);
        let (scene, size) = drag_icon_default(theme, Some(&long));
        assert!(size.width <= DND_ICON_MAX_LOGICAL, "宽度必须受 T42 上限约束");
        assert!(size.height <= DND_ICON_MAX_LOGICAL);
        let text = scene
            .commands
            .iter()
            .find_map(|c| match c {
                SceneCommand::Text { content, .. } => Some(content.clone()),
                _ => None,
            })
            .expect("缺省图标必须画出首个文本项");
        assert_eq!(text.chars().count(), DND_ICON_TEXT_CHARS, "只留前若干字");
        let stroke = scene.commands.iter().find_map(|c| match c {
            SceneCommand::StrokeRect { color, .. } => Some(*color),
            _ => None,
        });
        assert_eq!(stroke, Some(theme.accent.base.with_alpha(1.0)), "描边用强调色");
    }

    #[test]
    fn drop_mime_prefers_uri_list() {
        let mimes = vec![
            "text/plain".to_string(),
            "text/uri-list".to_string(),
            "image/png".to_string(),
        ];
        assert_eq!(pick_drop_mime(&mimes).as_deref(), Some("text/uri-list"));
    }

    /// 局部帧 + 无历史 → 写区 = 本帧 damage。
    #[test]
    fn write_region_plain_damage() {
        let d = Some(r(10.0, 0.0, 40.0, 10.0));
        assert_eq!(compute_write_region(false, false, d, None), d);
    }

    /// 局部帧 + 槽位累积损伤（buffer-age 回补）→ 写区 = 两区并集。
    #[test]
    fn write_region_backfills_partial() {
        let d = Some(r(10.0, 0.0, 40.0, 10.0));
        let p = Some(r(200.0, 5.0, 8.0, 8.0));
        let out = compute_write_region(false, false, d, p).unwrap();
        assert_eq!(out, r(10.0, 0.0, 198.0, 13.0)); // 并集外接框
    }

    /// 槽位内容不可用（新建 pool）→ 全量。
    #[test]
    fn write_region_fresh_pool_is_full() {
        let d = Some(r(10.0, 0.0, 40.0, 10.0));
        assert_eq!(compute_write_region(true, false, d, None), None);
    }

    /// 槽位标记全量过期 → 全量。
    #[test]
    fn write_region_needs_full_is_full() {
        let d = Some(r(10.0, 0.0, 40.0, 10.0));
        assert_eq!(compute_write_region(false, true, d, None), None);
    }

    /// 全量帧（damage None）→ 全量，忽略历史。
    #[test]
    fn write_region_full_frame_is_full() {
        assert_eq!(compute_write_region(false, false, None, Some(r(0.0, 0.0, 8.0, 8.0))), None);
    }

    /// 主表面 Tree 损伤剔除开关：V2 一律关闭（改由 canvas_v2 物理剔除 + 1 px AA 外扩承担）。
    #[test]
    fn damage_cull_v2_disabled() {
        assert!(!damage_cull_active_for(true, true, false), "V2 目标有效也必须关闭 Tree 剔除");
        assert!(!damage_cull_active_for(true, false, false), "V2 目标失效同样关闭");
        assert!(!damage_cull_active_for(true, true, true), "V2 强制整幅同样关闭");
        assert!(!damage_cull_active_for(true, false, true), "V2 强制整幅且失效同样关闭");
    }

    /// 非 V2（CPU / V1）路径保持既有语义 `target_valid && !canvas_full_forced()`，不受本任务影响。
    #[test]
    fn damage_cull_non_v2_unchanged() {
        // CPU 路径（target_valid = true）：仅强制整幅开关能关闭。
        assert!(damage_cull_active_for(false, true, false), "CPU 局部帧应开启 Tree 剔除");
        assert!(!damage_cull_active_for(false, true, true), "CPU 强制整幅应关闭 Tree 剔除");
        // V1 路径（target_valid = false）：恒关闭，与整幅开关无关。
        assert!(!damage_cull_active_for(false, false, false), "V1 恒关闭 Tree 剔除");
        assert!(!damage_cull_active_for(false, false, true), "V1 恒关闭 Tree 剔除");
    }

    /// 具名键映射：PageUp/PageDown（含 Prior/Next 别名）、Insert、F1..F12。
    #[test]
    fn map_key_named_keys() {
        use xkeysym::key;
        assert_eq!(map_key(Keysym::new(key::Page_Up), None), Key::PageUp);
        assert_eq!(map_key(Keysym::new(key::Prior), None), Key::PageUp);
        assert_eq!(map_key(Keysym::new(key::Page_Down), None), Key::PageDown);
        assert_eq!(map_key(Keysym::new(key::Next), None), Key::PageDown);
        assert_eq!(map_key(Keysym::new(key::Insert), None), Key::Insert);
        assert_eq!(map_key(Keysym::new(key::F1), None), Key::F(1));
        assert_eq!(map_key(Keysym::new(key::F2), None), Key::F(2));
        assert_eq!(map_key(Keysym::new(key::F5), None), Key::F(5));
        assert_eq!(map_key(Keysym::new(key::F12), None), Key::F(12));
        // F13+ 未纳入具名表 → 透传原始 keysym。
        assert_eq!(map_key(Keysym::new(key::F13), None), Key::Unknown(key::F13));
    }

    /// 空格键保留可打印字符路径（TextBox 与所有 Space 激活控件按 `Char(' ')` 识别）。
    #[test]
    fn map_key_space_is_printable_char() {
        use xkeysym::key;
        assert_eq!(
            map_key(Keysym::new(key::space), Some(" ".to_string())),
            Key::Char(' ')
        );
        // 无 utf8（合成 / 特殊路径）时落 Unknown，不误发具名 Space 破坏文本输入。
        assert_eq!(
            map_key(Keysym::new(key::space), None),
            Key::Unknown(key::space)
        );
    }

    /// Ctrl 组合：xkb 的 utf8 是控制字符（Ctrl+F → `\u{6}`、Ctrl+Space → `\u{0}`），
    /// 不得进 `Char`（其语义是可打印字符，参 DEV_GUIDE.md §2.6）——回退 keysym 的
    /// 可打印字符，ctrl 由 `Modifiers` 携带（2026-10-02 l3 报告：全部 Ctrl+字母
    /// 加速键因此失配）。
    #[test]
    fn map_key_ctrl_combo_falls_back_to_printable_keysym() {
        use xkeysym::key;
        // Ctrl+F：utf8 \u{6}（ACK）→ 加速键按 Char('f') + ctrl 匹配。
        assert_eq!(
            map_key(Keysym::new(key::f), Some("\u{6}".to_string())),
            Key::Char('f')
        );
        // Ctrl+Space（ceyboard 切中英）：utf8 \u{0} → Char(' ')。
        assert_eq!(
            map_key(Keysym::new(key::space), Some("\u{0}".to_string())),
            Key::Char(' ')
        );
        // 无 Ctrl 的可打印 utf8 照旧原样，不走回退。
        assert_eq!(
            map_key(Keysym::new(key::f), Some("f".to_string())),
            Key::Char('f')
        );
        // Backspace 仍由具名表接住（utf8 \u{8} 是控制字符），不受回退影响。
        assert_eq!(
            map_key(Keysym::new(key::BackSpace), Some("\u{8}".to_string())),
            Key::Backspace
        );
    }

    /// IME 未激活（文本字段未聚焦）时，抓取按键一律原样放行——不进引擎，
    /// 因此不会触发 Shift 点按判定等引擎逻辑。参 docs/IME_PLAN.md §Ⅲ IME1。
    #[test]
    fn grab_key_passthrough_when_ime_inactive() {
        assert!(grab_key_passthrough(false, true));
        assert!(grab_key_passthrough(false, false));
    }

    /// IME 激活且 keymap 就绪 → 交引擎处理。
    #[test]
    fn grab_key_goes_to_engine_when_ime_active() {
        assert!(!grab_key_passthrough(true, true));
    }

    /// keymap 未建立（无 xkb 可用）→ 无论激活与否都放行，绝不吞键。
    #[test]
    fn grab_key_passthrough_without_keymap() {
        assert!(grab_key_passthrough(true, false));
    }

    /// 轴事件 → 输入事件的分流（纯函数层）：断言四种组合的输出序列。
    ///
    /// 参 docs/research/fix6/fix6-2.md：手指离开那一帧若同时带位移，位移必须先于 `End` 发出。
    fn axis_events(
        horizontal: &AxisScroll,
        vertical: &AxisScroll,
        source: Option<wl_pointer::AxisSource>,
    ) -> Vec<InputEvent> {
        let mut out = Vec::new();
        axis_to_input(horizontal, vertical, source, Modifiers::NONE, 48.0, &mut out);
        out
    }

    /// 仅连续位移（无 stop）→ 一个 `Update`，携带该帧像素增量。
    #[test]
    fn axis_input_delta_only_yields_update() {
        let v = AxisScroll {
            absolute: 12.5,
            ..Default::default()
        };
        let out = axis_events(&AxisScroll::default(), &v, Some(wl_pointer::AxisSource::Finger));
        assert_eq!(
            out,
            vec![InputEvent::ScrollInput(ScrollInput::new(
                0.0,
                12.5,
                ScrollSource::Finger,
                ScrollPhase::Update,
                Modifiers::NONE,
            ))]
        );
    }

    /// 仅 stop（无位移）→ 只一个 `End`，且不产生空 `Update`。
    #[test]
    fn axis_input_stop_only_yields_end() {
        let v = AxisScroll {
            stop: true,
            ..Default::default()
        };
        let out = axis_events(&AxisScroll::default(), &v, Some(wl_pointer::AxisSource::Finger));
        assert_eq!(
            out,
            vec![InputEvent::ScrollInput(ScrollInput::end(
                ScrollSource::Finger,
                Modifiers::NONE,
            ))]
        );
    }

    /// 位移 + stop（同一帧）→ 先 `Update`（带该帧位移）后 `End`，位移不丢。
    #[test]
    fn axis_input_delta_then_stop_keeps_delta() {
        let v = AxisScroll {
            absolute: 7.0,
            stop: true,
            ..Default::default()
        };
        let h = AxisScroll {
            absolute: -3.0,
            ..Default::default()
        };
        let out = axis_events(&h, &v, Some(wl_pointer::AxisSource::Continuous));
        assert_eq!(
            out,
            vec![
                InputEvent::ScrollInput(ScrollInput::new(
                    -3.0,
                    7.0,
                    ScrollSource::Continuous,
                    ScrollPhase::Update,
                    Modifiers::NONE,
                )),
                InputEvent::ScrollInput(ScrollInput::end(
                    ScrollSource::Continuous,
                    Modifiers::NONE,
                )),
            ]
        );
    }

    /// 既无位移也无 stop → 空序列（忽略该事件）。
    #[test]
    fn axis_input_empty_yields_nothing() {
        let out = axis_events(&AxisScroll::default(), &AxisScroll::default(), None);
        assert!(out.is_empty(), "无位移无 stop 不应产生任何事件");
    }

    /// 离散滚轮带 stop → 位移走旧 `Scroll`（传统 App 语义不变），随后照发 `End`。
    #[test]
    fn axis_input_wheel_discrete_then_stop_keeps_scroll() {
        let v = AxisScroll {
            discrete: 2,
            stop: true,
            ..Default::default()
        };
        let out = axis_events(&AxisScroll::default(), &v, None);
        assert_eq!(
            out,
            vec![
                InputEvent::Scroll {
                    x: 0.0,
                    y: 96.0,
                    modifiers: Modifiers::NONE,
                },
                InputEvent::ScrollInput(ScrollInput::end(
                    ScrollSource::Wheel { steps: 2.0 },
                    Modifiers::NONE,
                )),
            ]
        );
    }

    /// 重复路径也要带上首次按下记录的多标量可读文本（缺陷 3：完整文本不丢、首次与重复一致）。
    #[test]
    fn key_activation_repeat_keeps_multi_scalar_text() {
        let evs = key_activation_events(
            Key::Unknown(0x0100_0000),
            Some("ab".to_string()),
            Modifiers::NONE,
            true,
            true,
        );
        assert_eq!(evs.len(), 2, "KeyPressed + Commit");
        assert!(matches!(evs[0], InputEvent::KeyPressed { repeat: true, .. }));
        assert!(matches!(&evs[1], InputEvent::Commit { text } if text == "ab"));
    }

    /// IME 接管键盘时不额外 `Commit`（文本由引擎产出），且单标量无文本只发 `KeyPressed`。
    #[test]
    fn key_activation_commit_rules() {
        let ime = key_activation_events(
            Key::Unknown(1),
            Some("ab".to_string()),
            Modifiers::NONE,
            false,
            false,
        );
        assert_eq!(ime.len(), 1, "IME 路径不补 Commit");
        let single =
            key_activation_events(Key::Char('a'), None, Modifiers::NONE, false, true);
        assert_eq!(single.len(), 1, "单标量无多标量文本 → 只有 KeyPressed");
    }

    #[test]
    fn consumed_key_stops_forwarded_repeat_but_keeps_modifiers() {
        let held = std::collections::HashSet::from([14, 29, 42]);
        let release = forwarded_repeat_keys(&held, |code| code == 14);
        assert_eq!(release, vec![14], "只停止退格，Ctrl/Shift 等物理松开");
        assert_eq!(held.len(), 3, "选择函数不更改按住集合");
    }

    #[test]
    fn repeat_trace_counts_complete_test_text_only() {
        assert_eq!(repeat_trace_len(&"a".repeat(43)), Some(43));
        assert_eq!(repeat_trace_len(""), None);
        assert_eq!(repeat_trace_len("private"), None);
        assert_eq!(repeat_trace_len("a中文"), None);
    }

    /// A3.1-r2 回归测试：主字面与字体栈**只由字体链决定**，KANESUMI_FONT_INDEX /
    /// fonts-v1.idx（含有效索引）不得改变二者。真机像素回归（off/on diff=3703，
    /// 主字面被索引首条目选成 Bold）据此封死。单函数顺序执行避免并行 env 竞争；
    /// 夹具用 A3.0 写侧 write_index 构造「会把主字面带歪」的有效索引。
    /// 索引缺失/损坏同样断言链语义不变（完全回退 = 结果与无索引时逐项相同）。
    #[test]
    fn font_index_env_gate_and_fallbacks() {
        use kanesumi_canvas::font_index::{write_index, DirFpSpec, IndexEntrySpec};

        let tmp = std::env::temp_dir().join(format!(
            "kmi-fontidx-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(tmp.join("kanesumi")).unwrap();
        std::fs::create_dir_all(tmp.join("fonts")).unwrap();
        let decoy = tmp.join("fonts/Decoy-Bold.ttf");
        std::fs::write(&decoy, b"decoy: must never be picked as primary").unwrap();
        let idx_path = tmp.join("kanesumi/fonts-v1.idx");
        let decoy_str = decoy.to_string_lossy().into_owned();
        let dir_str = tmp.join("fonts").to_string_lossy().into_owned();

        // 有效索引夹具：条目序=目录扫描序（回归场景实况），第一条=诱饵 Bold。
        let write_idx = || {
            let entry = IndexEntrySpec {
                path: decoy_str.as_str(),
                family: "Decoy",
                collection_index: 0,
                weight: 700,
                slant: 0,
                flags: 0,
                ttc_faces: 0,
                coverage: &[(0x41, 0x5A)],
                wght_min: 700.0,
                wght_max: 700.0,
                mtime_ns: 0,
            };
            let bytes = [b"decoy: must never be picked as primary".as_slice()];
            let dirfps = [DirFpSpec { path: dir_str.as_str(), mtime_ns: 0, ino: 0 }];
            write_index(&[entry], &bytes, &dirfps, 0, 0, 0)
        };

        let saved = (
            std::env::var("KANESUMI_FONT_INDEX").ok(),
            std::env::var("XDG_RUNTIME_DIR").ok(),
            std::env::var("KANESUMI_TEST_FONT").ok(),
        );
        // 测试专用，本函数内六处环境改动同此依据：用例在单线程内先存旧值、末尾恢复。
        // **并发前提不成立**：`cargo test` 默认多线程，同进程的
        // `context_menu::tests::engine` 会读 `env::var("KANESUMI_TEST_FONT")`，与这里的
        // set/remove 并发即 libc environ 数据竞争。属已知疑点，见 docs/UNSAFE_AUDIT.md
        // §疑点-1（建议加进程级 env 锁，本卡只记录不改逻辑）。
        // SAFETY: 单线程内改动并在函数末尾恢复；libc 级并发前提未满足，已记疑点。
        unsafe { std::env::remove_var("KANESUMI_TEST_FONT") };
        // SAFETY: 同上；`XDG_RUNTIME_DIR` 无同键并发读者，但 libc 级竞争同疑点-1。
        unsafe { std::env::set_var("XDG_RUNTIME_DIR", &tmp) };
        let baseline_primary = system_font_chain().first().cloned()
            .expect("本机须有回退链字体（DejaVu 等）");
        let baseline_stack: Vec<_> = extra_sources(&baseline_primary.path)
            .into_iter()
            .map(|s| (s.path, s.collection_tag))
            .collect();

        // 场景：env 关 / env 开+索引缺失 / env 开+索引损坏 / env 开+索引有效。
        // 全部断言：主字面与 extra_sources 栈与无索引基线逐项相同（索引零影响）。
        let cases: [(&str, Option<Vec<u8>>); 4] = [
            ("env 关 + 索引在场", None),
            ("env 开 + 索引缺失", None),
            ("env 开 + 索引损坏", Some(b"\x00garbage-not-an-index\xff".to_vec())),
            ("env 开 + 索引有效", Some(write_idx())),
        ];
        for (name, idx_bytes) in cases {
            match idx_bytes {
                Some(b) => std::fs::write(&idx_path, b).unwrap(),
                None => { let _ = std::fs::remove_file(&idx_path); }
            }
            // SAFETY: 同上；仍在同一测试函数、同一线程内，键只被本测试读取。
            unsafe { std::env::set_var("KANESUMI_FONT_INDEX", "1") };
            let primary = find_font_source().expect("主字面必须存在");
            assert_eq!(primary.path, baseline_primary.path, "{name}: 主字面被索引改变");
            let stack: Vec<_> = extra_sources(&primary.path)
                .into_iter()
                .map(|s| (s.path, s.collection_tag))
                .collect();
            assert_eq!(stack, baseline_stack, "{name}: 字体栈被索引改变");
            // env 关与 env 开必须同一主字面、同一栈。
            // SAFETY: 同上。
            unsafe { std::env::remove_var("KANESUMI_FONT_INDEX") };
            assert_eq!(find_font_source().map(|s| s.path), Some(primary.path.clone()),
                "{name}: env 关与开结果不同");
            // SAFETY: 同上；下一轮循环开头会再设，保持「索引开」的分支状态。
            unsafe { std::env::set_var("KANESUMI_FONT_INDEX", "1") };
        }

        // SAFETY: 同上；这是收尾恢复段，把三个键还原为进入用例时的值。
        unsafe {
            std::env::remove_var("KANESUMI_FONT_INDEX");
            if let Some(v) = saved.0 { std::env::set_var("KANESUMI_FONT_INDEX", v); }
            if let Some(v) = saved.1 {
                std::env::set_var("XDG_RUNTIME_DIR", v);
            } else {
                std::env::remove_var("XDG_RUNTIME_DIR");
            }
            if let Some(v) = saved.2 { std::env::set_var("KANESUMI_TEST_FONT", v); }
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }
}

