# tp-a2：自绘外框接线（2026-11-28）

> 分支 `tp/a2`（自 main `21666fb`）。三条门验收在 e495（Debian 13 · rustc 1.95.0）全绿；**weston 实机验收待用户**（机器未装 weston，任务书明令先问），通过前不合 main。

## 结论

`kanesumi-harness/src/platform/chrome.rs`（新增，约 480 行）把 tp-a1 的平台无关外框模型接上 Wayland：四块子表面（顶 = 标题栏 + 上热区、左 / 右 / 下含边线与热区）`place_below` + `set_sync`，整框 Scene 按块 translate + push_clip 后交 CPU 光栅走 `commit_shm_buffers`；`ChromeRequest` → `xdg_toplevel.move / resize / set_maximized / unset_maximized / set_minimized / show_window_menu`，Close 与 `request_close` 同一开关；xdg-decoration 的 `decoration_mode` 双向切（Client 启用、Server/None 关闭并恢复现状几何）。`platform.rs` 只留六个调用点。

## 验收命令与结果（e495 真机）

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `cargo clippy -p kanesumi-harness --all-targets` | 0 | chrome.rs 零告警；既有告警全在未触碰文件 |
| `cargo test -p kanesumi-harness --lib` | 0 | **250 passed**（默认线程；`errors::*` 五条在并行下有既有互踩问题，单线程恒绿，见范围外发现②） |
| `cargo test -p kanesumi-element --test api_surface` | 0 | 1 passed（接口闸门无新增公共项，任务书要求） |

## 设计落地要点（任务书逐条对账）

- **§1 模式切换**：`chrome_on_configure` 按 `configure.decoration_mode` 启停；创建仍 `WindowDecorations::RequestServer`，首 configure 决定，之后双向可切；服务端装饰路径几何 / 最小尺寸恢复与现状逐字一致。
- **§2 表面结构**：四块不重叠切法——顶条带占满整宽（含左右角热区），左右条带含各自边线，底条带含底边线；并集 = extent − 内容区。主表面坐标系零改动（元素树 / 弹层 / IME / 无障碍不动）。
- **§3 窗口几何**：`set_window_geometry` 改发 `layout().geometry`（含标题栏与边线，原点可为负）。sctk 0.19 包装层收 u32，负原点走 `win.xdg_surface()` 原生代理（协议允许负值）。
- **§4 尺寸换算**：configure 给几何尺寸，内容 = 几何 − 标题栏 − 边线；最小尺寸在启停时以内容下限 + 外框占用重发（`chrome_apply_min_size`）。
- **§5 输入**：`pointer_frame` 在弹层分流后、主表面路由前分流外框表面；块表面坐标 + 块原点 = 框架空间。Move / Resize 用本次按下 serial（`last_input_serial` 在事件循环开头已记录）。
- **§6 状态同步**：`WindowState::MAXIMIZED / FULLSCREEN / ACTIVATED` 写回；`TILED_*` 视同最大化去边线（sctk 预置组合常量 `TILED`），磁贴边缘语义未单独实现（缺口，见四态）。标题取 `AppConfig.title`，运行时改标题归 tp-a3。
- **§7 缩放**：块倍率随主表面（整数 `buffer_scale`，非整数向上取整通报，与 layers.rs 同款规则）；倍率变化整幅重传。
- **§8 光标**：未做（归 tp-b3），悬停边线光标不变是已知缺口。

## 实现取舍（报告义务）

1. **CPU 光栅整帧全量**：外框面积小，块级光栅每帧全量（不逐块算 damage）；悬停 / 状态变化才置脏，静止帧零工作。chrome-only 脏帧目前与主表面同帧整窗重绘（性能缺口，实机画像后再优化为跳过主表面渲染）。
2. **零面积块清空旧缓冲**：最大化翻转时左右下条带退化为零——attach(None) 清掉旧 buffer，不留残边。
3. **倍率通报规则本地复制**：layers.rs 的 `subsurface_raster_scale` 为其模块私有，任务书允许改动清单不含 layers.rs，故 chrome.rs 内置同款 4 行实现并注明。
4. **滚动事件在外框上吞掉**（无语义）；侧键 / 未识别按钮不产生命中语义（ChromePointer 只有三键）。

## 范围外发现（守则：不顺手修，留调度者定夺）

1. **`font_mmap::eligible_system_font_maps` 与 poppler-data 符号链接判定不一致**：遍历用未解析路径判白名单，mapper 用 canonicalize 后路径——`/usr/share/fonts/cmap/Identity-H`（poppler-data 的符号链接）被遍历选中、被 mapper 正确拒映射，测试失败。e495 已临时把两个符号链接实体化（内容 / 属主不变）规避；根因修复归 font_mmap（不在本任务改动清单）。
2. **`errors.rs` 五条测试并行互踩**：共享一份状态目录日志，断言精确行数——默认线程下偶发失败，`--test-threads=1` 恒绿。既有缺陷，与本任务无关。
3. **Linux 下 `UnsupportedBackend` / `UNSUPPORTED_REASON` / `ensure_conn` 死代码告警**：非 Linux 兜底项未加 `#[cfg(not(target_os = "linux"))]` 门，Linux 编译恒有 4 条告警。小加固，随下次触碰 platform 相关任务顺带。

## 四态

- ✅ 实测通过：上表三条门（e495）；250 条 harness 测试含既有 platform.rs 全部单测。
- ⚠️ 只编译或没测：**weston 实机验收**（标题栏可见 / 拖动 / 四边四角缩放 / 双击最大化 / 三按钮 / 右键菜单）与「Ether 会话无双标题栏」确认——等用户定 weston 安装与验收方式，届时补报告。
- ❌ 没做：无。
- 🚫 已知不做：边线悬停光标（tp-b3）、磁贴边缘语义、标题运行时改写（tp-a3）、chrome-only 脏帧的整窗重绘优化。
