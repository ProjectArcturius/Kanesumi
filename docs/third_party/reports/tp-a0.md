# tp-a0：Ether 耦合点普查报告（2026-11-28）

> 检出：Windows 主检出 `shared/kanesumi/`，分支 `tp/a0`（自 main `0e2ad57`），行号以本分支为准。
> 对照基线：Ether 仓 `docs/research/consolidation_2026-11/kanesumi_census.md`（c1119，2026-11-19）。
> 口径：生产代码 = `src/` 与 `tests/`、`examples/` 之外的全部 `.rs`；`#[cfg(test)]` 段内的命中单独标注。
> 每格「现状」凡未在 GNOME/KDE 真机实测的，均按代码语义推断，标注（推断）。

## 类别 1 · 环境变量

| 编号 | 位置 | 是什么 | 在 GNOME/KDE 上的现状（推断） | 建议处理 | 归哪张任务 |
|---|---|---|---|---|---|
| A1-1 | kanesumi-harness/src/role.rs:102 | `ETHER_ROLE` 读系统角色（未设/非法 → Browser 普通窗口） | 无此变量 → 普通 xdg 窗口，已有退化 | 保留（Ether 外壳专用，架构 §2 现行行为） | tp-a6（并入 Capabilities 诊断） |
| A1-2 | kanesumi-harness/src/system_theme.rs:58 | `ETHER_THEME_CONFIG` 覆盖 theme.toml 路径（:245 为测试） | 文件不存在 → 默认主题，已有退化 | 改走来源优先级（架构 §3：加 `KANESUMI_` 新名别名） | tp-a4 |
| A1-3 | kanesumi-harness/src/input_config.rs:16 | `ETHER_INPUT_CONFIG` 覆盖 input.toml 路径 | 缺文件走内置默认 | 改走来源优先级（§3 别名） | tp-a6 |
| A1-4 | kanesumi-harness/src/dmabuf.rs:911-914 | `ETHER_DMABUF_PROBE/_RECIPE/_MAIN_DEV/_FAULT` 父→子探测子进程传参 | 进程内部机制，与桌面无关 | 保留（机制无关 Ether；前缀改 `KANESUMI_` 记 tp-a6 名单） | tp-a6 |
| A1-5 | kanesumi-harness/src/platform.rs:1554 | `ETHER_DMABUF=0` 关 dmabuf 直通 | 合成器无 global 时 `dmabuf_present=false` 已退化 | 保留（调参开关；别名记 tp-a6） | tp-a6 |
| A1-6 | kanesumi-harness/src/perf.rs:509-510 | `ETHER_REFRESH_HZ` / `ETHER_HEADLESS_HZ` 帧率覆盖 | 缺省 60 Hz，不依赖 Ether | 保留（调参/无头测试开关；别名记 tp-a6） | tp-a6 |
| A1-7 | kanesumi-canvas/src/decode.rs:291 | `ETHER_DECODE_CACHE_MB` 解码缓存上限 | 缺省 64 MiB | 保留（调参开关；别名记 tp-a6） | tp-a6 |
| A1-8 | kanesumi-i18n/src/lib.rs:59 | `ETHER_I18N_DIR` 语言资源目录列表 | 缺省仅 `/usr/share/ether/i18n`（Ether deb 安装） | 改走来源优先级（§3 加别名）；系统目录定稿需裁定 | tp-a6 / tp-d2 |
| A1-9 | 全仓（聚合，代表点见下） | `KANESUMI_*` 自家诊断/测试开关约 50 个名字、130 余处 | 与桌面无关 | 保留（已是自家命名空间） | 无（保留现状） |
| A1-10 | kanesumi-canvas/src/text.rs:2459；kanesumi-harness/src/platform/font_mmap.rs:90 | `XDG_STATE_HOME` 诊断根，现拼 `ether/` 子目录 | 标准 XDG 目录，两桌面均设 | 改诊断路径（架构 §3：非 Ether 写 `$XDG_STATE_HOME/kanesumi/<app_id>/`） | tp-a6 |
| A1-11 | kanesumi-harness/src/platform.rs:286；kanesumi-canvas/src/text.rs:2286；kanesumi-harness/src/dmabuf.rs:716,976 | `XDG_RUNTIME_DIR`：会话诊断副本、字体索引 `kanesumi/fonts-v1.idx`、探测缓存 `ether-dmabuf-probe` | 标准目录 | 保留（目录本身合规）；`ether-dmabuf-probe` 缓存名随 tp-a6 改 | tp-a6 |

A1-9 聚合口径与代表点：`KANESUMI_TEST_FONT`（45 处，全在 `#[cfg(button.rs:465)` 式测试段内，如 kanesumi-controls/src/button.rs:467）；
生产路径生效的开关：`KANESUMI_FRAME_PHASES`（kanesumi-harness/src/platform.rs:107）、`KANESUMI_STRICT`（kanesumi-harness/src/strict.rs:29、kanesumi-element/src/diagnostics.rs:23、kanesumi-controls/src/style.rs:276）、
`KANESUMI_GPU_BACKEND`（kanesumi-harness/src/render.rs:415）、`KANESUMI_MSAA`（kanesumi-harness/src/render.rs:280）、`KANESUMI_GPU`（kanesumi-harness/src/renderer_policy.rs:153）、`KANESUMI_ONE_CANVAS`（kanesumi-harness/src/renderer_policy.rs:180）、
`KANESUMI_NO_GPU_PRELOAD`（kanesumi-harness/src/platform.rs:510）、`KANESUMI_GPU_INIT_FAIL`（kanesumi-harness/src/platform.rs:2257）、`KANESUMI_LAYER_GPU`（kanesumi-harness/src/platform.rs:2350）、
`KANESUMI_ERROR_LOG`（kanesumi-harness/src/errors.rs:24）、`KANESUMI_FRAME_TRACE`（kanesumi-harness/src/perf.rs:401）、`KANESUMI_FONT_INDEX`（kanesumi-canvas/src/text.rs:2262,2446）、
`KANESUMI_TEXT_DIAG`（kanesumi-canvas/src/text.rs:2446）、`KANESUMI_FONT_MMAP`（kanesumi-harness/src/platform/font_mmap.rs:46）、`KANESUMI_IMAGE_CENSUS`/`KANESUMI_GLYPH_CENSUS`（kanesumi-canvas/src/census.rs:30,86）、
`KANESUMI_CANVAS`（kanesumi-harness/src/platform.rs:92）、`KANESUMI_CANVAS_FULL`/`KANESUMI_CANVAS_VERIFY`（kanesumi-render/src/canvas_v2.rs:97,2586,104）、`KANESUMI_PRESENT`（kanesumi-render/src/util.rs:42）、
`KANESUMI_POPUP_FULL`（kanesumi-harness/src/platform/popups.rs:928）、`KANESUMI_NO_SCROLLER`（kanesumi-harness/src/tree_host.rs:458）、`KANESUMI_KEYREPEAT_TRACE`（kanesumi-harness/src/platform.rs:2719,4540）、
`KANESUMI_BLESS`（kanesumi-harness/src/testing.rs:32）、`KANESUMI_STRICT`（kanesumi-element）、`KANESUMI_TRANSCRIPT`（kanesumi-element/src/interaction.rs:285、kanesumi-controls/src/list_view.rs:434）、
`KANESUMI_SCROLL_METER`/`KANESUMI_SCROLL_TRACE`（kanesumi-controls/src/lib.rs:68、kanesumi-element/src/scroll.rs:349）、`KANESUMI_TEST_FONT` 之外 canvas 测试专用（`KANESUMI_TEST_VF` text.rs:3083、`KANESUMI_LIGATURE_FONT` text.rs:3438、
`KANESUMI_LOAD_COST_CSV/_RUN` text.rs:4061-4062、`KANESUMI_IDCAND_CSV/_RUN` text.rs:4323-4324、`KANESUMI_GLYPH_SCALE_CHILD` tests）、gallery 演示（`KANESUMI_DEMO_STATE` app.rs:470、`KANESUMI_GALLERY_SCROLL_SNAPSHOT` app.rs:3185）。

## 类别 2 · 文件路径

| 编号 | 位置 | 是什么 | 在 GNOME/KDE 上的现状（推断） | 建议处理 | 归哪张任务 |
|---|---|---|---|---|---|
| B2-1 | kanesumi-harness/src/system_theme.rs:59 | `~/.config/ether/theme.toml`（主题 + 背板参数） | 不存在 → 默认主题；第三方不该读 Ether 配置 | 改走来源优先级（§3-4：仅探测到 Ether 才读） | tp-a4 |
| B2-2 | kanesumi-harness/src/input_config.rs:20 | `~/.config/ether/input.toml` | 同上，缺省退化 | 改走来源优先级（§3-4） | tp-a6 |
| B2-3 | kanesumi-harness/src/platform.rs:282-286 | 诊断主路径 `~/.local/state/ether/<name>` + `$XDG_RUNTIME_DIR` 会话副本（无则 /tmp） | 与桌面无关 | 改诊断路径（§3：kanesumi/<app_id>/） | tp-a6 |
| B2-4 | kanesumi-harness/src/perf.rs:470；kanesumi-canvas/src/decode.rs:646 | perf 日志 `~/.local/state/ether/ether-harness-perf.log`（1 MiB 轮转） | — | 改诊断路径 | tp-a6 |
| B2-5 | kanesumi-harness/src/errors.rs:98；kanesumi-canvas/src/census.rs:46,92；kanesumi-canvas/src/text.rs:2460；kanesumi-harness/src/platform/font_mmap.rs:106 | `ether/` 子目录下的 kanesumi-errors.log、image-census.log、glyph-census.log、kanesumi-text.log、kanesumi-font.log | — | 改诊断路径 | tp-a6 |
| B2-6 | kanesumi-harness/src/dmabuf.rs:700-701,976 | `dmabuf-probe.log` + `$XDG_RUNTIME_DIR/ether-dmabuf-probe` 会话级探测缓存 | — | 改诊断路径（缓存名一并改） | tp-a6 |
| B2-7 | kanesumi-render/src/canvas_v2.rs:89-90 | wgpu 管线缓存 `~/.cache/ether/wgpu/` | — | 改诊断路径（缓存目录改 kanesumi 命名） | tp-a6 |
| B2-8 | kanesumi-i18n/src/lib.rs:21；kanesumi-cli/src/main.rs:534,548；kanesumi-cli/src/project.rs:127 | `/usr/share/ether/i18n`；deb 布局 `usr/share/ether/manifests`、`usr/share/applications`、`usr/share/icons/hicolor` | deb 布局本身通用，`ether/` 命名是 Ether 包 | 需要调度者裁定（第三方资源包根路径，D 波定稿） | tp-d2 |
| B2-9 | kanesumi-canvas/src/text.rs:2522-2535,2544-2600 | 字体固定候选链 14 条（`/usr/share/fonts`、`/usr/local/share/fonts`）+ Windows 固定 5 条 + Linux `fc-match` 四族兜底 | Debian/Fedora 命中 noto/dejavu；无 fontconfig 的极简环境链变短（仍有固定链） | 保留（两级兜底已存在） | tp-d2（资源包再兜一层） |
| B2-10 | 全仓（零命中，检索命令见 §命令） | `XDG_CONFIG_HOME` / `XDG_DATA_HOME` 生产代码零命中——路径全部 `$HOME/.config/...` 硬拼 | 用户自定义 XDG 目录时读不到 | 改走来源优先级时一并修正（先 XDG 再 HOME） | tp-a6 |

## 类别 3 · D-Bus

| 编号 | 位置 | 是什么 | 在 GNOME/KDE 上的现状（推断） | 建议处理 | 归哪张任务 |
|---|---|---|---|---|---|
| C3-1 | kanesumi-appmenu/src/install.rs:16,23,39 | 全局菜单安装：zbus blocking 连接 + request_name(app_id) + `com.canonical.dbusmenu`；失败不致命 | mutter 无 org_kde_kwin_appmenu → 菜单不可用但应用正常（已有退化） | 保留（失败路径已有） | 无（保留） |
| C3-2 | kanesumi-appmenu/src/dbusmenu.rs:289,309 | dbusmenu 接口导出（MENUBAR_OBJECT_PATH） | 同上 | 保留 | 无（保留） |
| C3-3 | kanesumi-appmenu/src/wayland.rs:88 | `org_kde_kwin_appmenu_manager` 全局绑定（≤v1） | 仅 KWin/Ether；GNOME 无 → inert | 保留（已有退化） | 无（保留） |
| C3-4 | kanesumi-controls/src/notification.rs:2 | 注释点名 `org.freedesktop.Notifications`（仅文档，客户端未实现；卡片/栈模型已有） | KDE/GNOME 均提供该服务 | 新增客户端实现 | tp-b7 |
| C3-5 | kanesumi-harness/src/tree_host.rs:1953,2026,2095,2176,2251,2380,2417,2578,2652；kanesumi-harness/src/testing.rs:955,1049；kanesumi-harness/src/errors.rs:310,325,348,351；kanesumi-controls/src/navigation/dock_rail.rs:1443,1511,1571 | `org.ether.test` / `org.ether.settings` / `org.ether.launcher` / `org.ether.librarian` —— 全部在 `#[cfg(test)]` 段或测试输入构造 | — | 保留（测试 app_id，不进生产路径） | 无（保留） |
| C3-6 | kanesumi-gallery/src/app.rs:335；kanesumi-cli/src/toml_lite.rs:280,288 | `org.ether.gallery`（gallery 的 app_id，兼作菜单 request_name 候选）；`org.ether.demo` 示例 manifest | gallery/cli 不发布 | 保留 | 无（保留） |
| C3-7 | 全仓（零命中） | `org.freedesktop.portal.*`（Settings/FileChooser/OpenURI）、portal 客户端调用 —— 生产代码无 | portal 是第三方桌面标准服务，缺失这些能力 | 新增（A/B 波） | tp-a4 / tp-b6 |

## 类别 4 · Wayland 协议绑定

| 编号 | 位置 | 是什么（必需性） | 在 GNOME/KDE 上的现状（推断） | 建议处理 | 归哪张任务 |
|---|---|---|---|---|---|
| D4-1 | kanesumi-harness/src/platform.rs:1345 | wl_compositor —— 必需，缺失报错退出 | 全桌面必有 | 保留 | 无（保留） |
| D4-2 | kanesumi-harness/src/platform.rs:1385,1390 | xdg_wm_base —— Browser 角色必需；`WindowDecorations::RequestServer` 无 CSD 后备 | mutter 不提供 SSD → 窗口无标题栏、不能拖动缩放 | 改走能力探测（§2）+ CSD 外框 | tp-a1 / tp-a2 |
| D4-3 | kanesumi-harness/src/platform.rs:1405 | zwlr_layer_shell_v1 —— layer 角色必需（role 门控，Browser 不 bind） | GNOME 无 wlr-layer-shell；Ether 外壳角色专用 | 保留（角色门控即退化） | 无（保留） |
| D4-4 | kanesumi-harness/src/session_lock.rs:225 | ext_session_lock_manager_v1 —— SessionLock 角色必需 | mutter/KWin 新版支持；无则报错（锁屏专用） | 保留（角色门控） | 无（保留） |
| D4-5 | kanesumi-harness/src/platform.rs:1351,1353 | wp_fractional_scale_manager_v1 + wp_viewporter —— 可选（二者齐才启用） | KDE/mutter 均支持 | 保留（缺失退化 buffer_scale=1） | 无（保留） |
| D4-6 | kanesumi-harness/src/platform.rs:1355 | wp_presentation —— 可选 | KDE/mutter 均支持 | 保留 | 无（保留） |
| D4-7 | kanesumi-harness/src/platform.rs:1498 | zwp_text_input_manager_v3 —— 可选（缺失 → IME 降级裸键） | KDE/mutter 均支持 text-input-v3 | 保留 | 无（保留） |
| D4-8 | kanesumi-harness/src/platform.rs:1508,1524 | zwp_input_method_manager_v2 + zwp_virtual_keyboard_manager_v1 —— ime_engine_host 门控可选 | 桌面合成器一般无 IMv2 | 保留（缺失 → 引擎宿主降级，已有退化） | 无（保留） |
| D4-9 | kanesumi-harness/src/platform.rs:1540 | wl_shm —— 可选（缺失 → 直接 present） | 全桌面必有 | 保留 | 无（保留） |
| D4-10 | kanesumi-harness/src/platform.rs:1547-1556 | linux-dmabuf（DmabufState 版本探测 + `ETHER_DMABUF=0` 关 + 子进程崩溃安全探测） | mutter/KWin 支持 dmabuf-feedback | 保留（已是按能力探测 + SHM 退化） | 无（保留） |
| D4-11 | kanesumi-harness/src/platform.rs:1615；kanesumi-harness/src/session_lock.rs:215；kanesumi-harness/src/platform/backdrop.rs:6-7 | `ether_composition_manager_v1` + `ether_backdrop_v1` —— Ether 私有，缺失 → None 回落（跳终值 / 客户端自算背板） | 仅 Ether 有 | 改走能力探测（现状已按 global 探测，补 Capabilities 汇总） | tp-a6 |
| D4-12 | kanesumi-appmenu/src/wayland.rs:88 | org_kde_kwin_appmenu_manager —— 可选 | 仅 KWin/Ether | 保留 | 无（保留） |
| D4-13 | kanesumi-harness/src/platform.rs:1347-1348,1618 | wl_seat/wl_output（SeatState/OutputState 自动）、wl_subcompositor —— 自动/可选 | 全桌面必有 | 保留 | 无（保留） |
| D4-14 | 全仓（零命中） | cursor-shape-v1、wl_data_device、primary-selection-unstable-v1、xdg-activation-v1 —— 生产代码无绑定 | KDE/mutter 均提供（data-device 必有） | 新增（B 波） | tp-b1 / tp-b2 / tp-b3 |

## 类别 5 · 资源查找

| 编号 | 位置 | 是什么 | 在 GNOME/KDE 上的现状（推断） | 建议处理 | 归哪张任务 |
|---|---|---|---|---|---|
| E5-1 | kanesumi-canvas/src/text.rs:2522-2535,2544-2600 | 字体发现：固定链 + fc-match + Windows 固定路径（同 B2-9） | 依赖发行版字体包路径 | 保留 | tp-d2 |
| E5-2 | kanesumi-canvas/src/text.rs:2280-2286 | 字体索引缓存 `$XDG_RUNTIME_DIR/kanesumi/fonts-v1.idx`（未设即不建索引） | 无索引 → 每进程建索引，正确性不受影响 | 保留（已是 kanesumi 命名） | 无（保留） |
| E5-3 | 全仓（零命中：hicolor / icon_theme / XDG_DATA_DIRS 仅 cli 打包路径命中） | freedesktop 图标主题查找缺失（与 Ether 普查 E3 一致）；图标全靠内置字形表与显式路径 | KDE/GNOME 有 hicolor 主题可查 | 新增 | tp-b4 |
| E5-4 | kanesumi-harness/src/system_theme.rs:70-76；kanesumi-canvas/src/acrylic.rs | 壁纸与背板参数来自 theme.toml（`Backdrop.wallpaper: Option`） | 第三方无 Ether 壁纸 → None（acrylic 退化纯色） | 改走来源优先级（§3-4：仅 Ether 读） | tp-a4 |
| E5-5 | kanesumi-i18n/src/lib.rs:21,59 | 语言包 `/usr/share/ether/i18n` + `ETHER_I18N_DIR` | 目录不存在 → 内置四语言兜底（已有退化） | 需要调度者裁定（kanesumi 运行时包路径） | tp-d2 |

## 类别 6 · 行为假设（只在 Ether 上成立）

| 编号 | 位置 | 是什么 | 在 GNOME/KDE 上的现状（推断） | 建议处理 | 归哪张任务 |
|---|---|---|---|---|---|
| F6-1 | kanesumi-harness/src/platform.rs:1390 | 合成器会画 SSD（RequestServer only，无 CSD 后备） | mutter：无标题栏、无法拖动/缩放 | 改走能力探测 | tp-a1 / tp-a2 |
| F6-2 | kanesumi-harness/src/platform.rs:1385-1414（toplevel 无 set_maximized/set_fullscreen；与 Ether 普查 D10 一致） | 最大化/全屏由 Ether 合成器状态机执行，客户端无请求 API | 第三方下窗口无法请求最大化 | 新增窗口状态 API | tp-a3 |
| F6-3 | kanesumi-harness/src/role.rs:102-115 | `ETHER_ROLE` 驱动 layer-shell 表面拓扑（TopBar/Dock/Launcher/锁屏） | 未设 = Browser 普通窗口，已有退化 | 保留（架构 §2 现行行为） | 无（保留） |
| F6-4 | kanesumi-harness/src/layers.rs:15,187 | 动画由合成器 ether_composition_v1 推进；缺失 → Animate 立即跳终值 | 仅 Ether 有 | 保留（已有退化；探测并入 Capabilities） | tp-a6 |
| F6-5 | kanesumi-harness/src/platform/backdrop.rs:6-7 | Ether 背板协议（模糊/着色由合成器做）；缺失 → 客户端自算 acrylic | 仅 Ether 有 | 保留（已有退化） | 无（保留） |
| F6-6 | kanesumi-canvas/src/text.rs:2576 | Linux 兜底调 `fc-match` 外部进程 | Debian/Fedora 有 fontconfig；极简环境无 → 兜底链少一路 | 保留（固定链仍在） | tp-d2 |
| F6-7 | kanesumi-appmenu/src/install.rs:16 | TopBar 承载全局菜单（app_id 即 D-Bus 服务名候选；失败不致命） | GNOME 无此协议 → 菜单不可用 | 保留（失败已有退化） | 无（保留） |
| F6-8 | kanesumi-harness/src/platform.rs:270-286 | 诊断主路径持久（`~/.local/state/ether/`），XDG_RUNTIME_DIR 仅会话副本 | 与桌面无关 | 改诊断路径（§3） | tp-a6 |
| F6-9 | kanesumi-harness/src/platform.rs:1547-1556；kanesumi-harness/src/dmabuf.rs:908 | gbm/EGL 惰性 + 子进程崩溃安全探测（2026-08-19 教训已落实） | mutter/KWin 支持 dmabuf | 保留（已是能力探测 + 退化） | 无（保留） |

## 条目计数与检索命令

计数：类别 1 环境变量 11 行（含 1 聚合行，聚合覆盖 130 余处命中）；类别 2 文件路径 10 行；类别 3 D-Bus 7 行；类别 4 Wayland 14 行；类别 5 资源 5 行；类别 6 行为假设 9 行。合计 56 行。

实际跑过的检索命令（rg 原样，在 Kanesumi 仓根执行，`-g '!target' -g '!tests' -g '!examples'` 略写为 G）：

- 类别 1：`rg -o -n '"ETHER_[A-Z0-9_]*"' -g '*.rs' G | sort | uniq -c`；`rg -o -n '"KANESUMI_[A-Z0-9_]*"' -g '*.rs' G | sort | uniq -c`；`rg -o -n '"XDG_[A-Z0-9_]*"' -g '*.rs' G | sort | uniq -c`
- 类别 2：`rg -n 'config/ether|state/ether|[/"]ether[/"]|\.config|\.local|/usr/share|/usr/local' -g '*.rs' G`；`rg -n 'XDG_CONFIG_HOME|XDG_STATE_HOME|XDG_DATA_HOME|XDG_RUNTIME_DIR|XDG_SESSION' -g '*.rs' G`
- 类别 3：`rg -o -n 'org\.[a-z]+\.[a-zA-Z]+' -g '*.rs' G | sort | uniq -c`；`rg -l 'zbus|dbus' -g '*.rs' G`
- 类别 4：`rg -n 'globals\.bind|\.bind::<|interface::<' -g '*.rs' G`；`rg -n 'ext_session_lock_manager_v1 不可用' -g '*.rs' G`
- 类别 5：`rg -n -i 'fonts/|icons/|wallpaper|fontconfig|\.ttf|\.otf' -g '*.rs' G`；`rg -c 'hicolor|icon_theme|XDG_DATA_DIRS' -g '*.rs' G`（仅 cli 命中）
- 类别 6 零命中组（逐条，均 0）：`rg -c 'cursor_shape|wp_cursor|CursorShape' -g '*.rs'`＝0；`rg -c 'wl_data_device|data_control|DataDevice' -g '*.rs'`＝0；`rg -c 'primary_selection' -g '*.rs'`＝0；`rg -c 'xdg_activation' -g '*.rs'`＝0；`rg -c 'screencopy' -g '*.rs'`＝0；`rg -c 'XDG_CONFIG_HOME' -g '*.rs'`＝0；`rg -c 'org\.freedesktop\.portal' -g '*.rs'`＝0（含于类别 3 扫描）

## 与 Ether 仓普查（c1119）的出入

1. 行号漂移：c1119 行号以 2026-11-19 检出为准；本表按当前 main 重标（如 platform.rs 的 bind 块、system_theme.rs:58）。
2. 结论一致项：B7 拖放、B8 剪贴板、E3 图标主题、E9 光标形状在 Kanesumi 侧均确认为零命中，与 c1119 相同。
3. 本件新增（c1119 按能力判，未单列）：`ETHER_HEADLESS_HZ`、`ETHER_DMABUF=0` 与 `ETHER_DMABUF_PROBE*` 四个探测传参、`ETHER_I18N_DIR`、wgpu 管线缓存 `~/.cache/ether/wgpu/`（canvas_v2.rs:90）、`XDG_CONFIG_HOME` 零读这一事实（B2-10）。
4. c1119 H2 表述「appmenu/a11y 内部用 zbus」复核：a11y 走 `accesskit_unix`（kanesumi-a11y/src/atspi.rs:16），zbus 在其内部；harness 生产代码的 zbus 用户只有 appmenu（kanesumi-appmenu/src/install.rs:23）。表述成立，归属细化。
5. c1119 D2 说「没有第二个 xdg_toplevel」——现 main 上仍是单一主表面 + 浮层（platform.rs:1385 起），一致。

