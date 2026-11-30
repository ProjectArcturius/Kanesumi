# tp-a6：按普查解耦并提供 `Capabilities`（2026-11-30）

> 分支 `tp/a6`（自 main `d4cc1d1`，已含 a4/b9/a5 的合并）。Linux x86_64（Arch）实测。
> 输入：`docs/third_party/reports/tp-a0.md` 的 56 行普查；逐行结果见 §5。
> 许可：只读 KDE/微软源码的语义，未复制代码；本件没有引入新依赖。

## 1. 结论

Kanesumi 第一次能**按能力**而不是按桌面名判断环境：外壳启动时汇总一份只读
`Capabilities`（`ether` 由 `ether_composition_manager_v1` 判定），在首帧前交给
`TreeApp::on_capabilities`；`theme.toml` / `input.toml` 只在 `caps.ether` 为真时读。
诊断根随能力切换：Ether 仍写 `~/.local/state/ether/`，其他桌面写
`$XDG_STATE_HOME/kanesumi/<app_id>/`。空 HOME + labwc headless 跑 gallery 10 秒的脚本通过。

## 2. 做了什么

- **Capabilities**：新增 `kanesumi_harness::capabilities::Capabilities`
  （`#[non_exhaustive]`，12 个布尔）：`server_decorations` / `ether` / `composition_layers` /
  `backdrop` / `fractional_scale` / `viewporter` / `cursor_shape` / `data_device` /
  `primary_selection` / `xdg_activation` / `layer_shell` / `text_input_v3`。
  `Shell::new` 从已完成的全局表汇总；`App::on_capabilities` / `TreeApp::on_capabilities`
  在首帧前调用一次，`TreeHost` 转发并记住 `ether` 供 `apply_appearance` 用。
- **配置门控**：`system_theme::appearance_with(portal, ether)`；`ether=false` 不读 `theme.toml`，
  `input_config` 用默认值，主题/输入的 mtime 轮询也停。tp-a4 的临时判据 T31 标记收回。
- **环境变量别名**：`KANESUMI_THEME_CONFIG` / `_INPUT_CONFIG` / `_REFRESH_HZ` / `_HEADLESS_HZ` /
  `_DECODE_CACHE_MB` / `_DMABUF` / `_I18N_DIR` 优先于旧 `ETHER_*`；`ETHER_ROLE` 保留（外壳专用）。
  配置路径补 `XDG_CONFIG_HOME`，不再硬拼 `$HOME/.config`。
- **诊断根**：`kanesumi_harness::state::dir()` 统一读 `KANESUMI_STATE_DIR`（启动时按能力设置），
  回退 Ether 旧路径；`write_diag`、`perf`、`errors`、`timeline`、字体自证、dmabuf 探测、
  canvas 的 census / 解码 / 文本日志全部走它。wgpu 管线缓存改 `~/.cache/kanesumi/wgpu`，
  dmabuf 会话缓存改 `kanesumi-dmabuf-probe`。
- **时间线顺序**：`timeline::ensure_started` 移到能力探测之后；`timeline::start` 的
  `main_entry` 延迟到第一次 `note` 才写，避免应用在 `main` 提前 start 时写进 Ether 旧路径。

## 3. 验收命令与结果

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `cargo test --workspace --no-fail-fast` | 1 | 除既有 `font_mmap`（缺 Noto CJK 旧路径）外全绿：element 1037、canvas 146、controls 133、gallery 42、platform 32+18+15、harness 257+1 等 |
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 1 | 257 passed / 1 failed（同上字体）/ 1 ignored |
| `cargo test -p kanesumi-element --test api_surface` | 0 | 1 passed（快照纯新增：`Capabilities`、`appearance_with`） |
| `cargo clippy --workspace --all-targets` | 0 | 0 error；本卡新增行无告警（既有 deprecated/loop/unwrap 不计） |
| `scripts/no_ether_env_check.sh` | 0 | **PASS**：空 HOME 下无 `.local/state/ether`、无 `.config/ether`，生成 `.local/state/kanesumi/org.ether.gallery/` |

脚本实际输出（节选）：

```text
workdir: ~/.local/state/kanesumi-a6-check/run-...
state dirs:
.local/state
.local/state/kanesumi
.local/state/kanesumi/org.ether.gallery
结果：PASS（空 HOME 下无 ether 目录，诊断在 kanesumi/org.ether.gallery）
```

环境：`labwc`（`WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1`），
`KANESUMI_RENDERER=cpu`，`HOME` 指向空目录，10 秒。

## 4. 新增公共项

| 公共项 | 谁消费、怎么用 | 失败 / 边界 |
|---|---|---|
| `capabilities::Capabilities`（`#[non_exhaustive]`） | `TreeApp::on_capabilities` 首帧前一次；布尔字段对应 Wayland 全局 | 只表示「有没有」；`server_decorations` 不表示实际协商到的模式 |
| `App::on_capabilities` / `TreeApp::on_capabilities` | 旧/新两套 App 模型都能收；默认空实现 | 未实现 = 行为同旧版 |
| `system_theme::appearance_with(portal, ether)` | 外壳按 `caps.ether` 取外观；`appearance(portal)` 保留旧语义 | `ether=false` 不读 `theme.toml` |
| `KANESUMI_STATE_DIR`（内部约定，不是公开 API） | 各 crate 的诊断路径统一读它；外壳启动时设置 | 应用不应依赖；未设时回退 Ether 旧路径 |

## 5. tp-a0 普查逐行结果

`✅ 已改` / `➖ 保留` / `⚠️ 部分` / `⏭ 转卡或裁定`。

### 类别 1 · 环境变量
| 编号 | 结果 |
|---|---|
| A1-1 | ➖ `ETHER_ROLE` 保留（外壳角色开关） |
| A1-2 | ✅ `KANESUMI_THEME_CONFIG` 别名 + `caps.ether` 门控 + XDG |
| A1-3 | ✅ `KANESUMI_INPUT_CONFIG` 别名 + 门控 + XDG |
| A1-4 | ➖ 探针子进程 `ETHER_DMABUF_PROBE*` 未改名（父子重执行协议，避免半改） |
| A1-5 | ✅ `KANESUMI_DMABUF` 别名 |
| A1-6 | ✅ `KANESUMI_REFRESH_HZ` / `KANESUMI_HEADLESS_HZ` 别名 |
| A1-7 | ✅ `KANESUMI_DECODE_CACHE_MB` 别名 |
| A1-8 | ⚠️ `KANESUMI_I18N_DIR` 别名；系统目录 `/usr/share/ether/i18n` 转 D2 裁定 |
| A1-9 | ➖ 既有 `KANESUMI_*` 全部保留 |
| A1-10 | ✅ 诊断根统一到 `state::dir()`（XDG_STATE_HOME） |
| A1-11 | ✅ 运行时目录保留；dmabuf 缓存名改 `kanesumi-dmabuf-probe`，字体索引已是 `kanesumi/` |

### 类别 2 · 文件路径
| 编号 | 结果 |
|---|---|
| B2-1 | ✅ `theme.toml` 只在 `caps.ether` 时读 |
| B2-2 | ✅ `input.toml` 同上 |
| B2-3 | ✅ 主诊断路径 |
| B2-4 | ✅ perf 日志 |
| B2-5 | ✅ errors / census / text / font 日志 |
| B2-6 | ✅ dmabuf 探测日志 + 会话缓存名 |
| B2-7 | ✅ wgpu 管线缓存 → `~/.cache/kanesumi/wgpu` |
| B2-8 | ⏭ deb 布局 `/usr/share/ether/*` → D2 裁定 |
| B2-9 | ➖ 字体固定链保留 |
| B2-10 | ⚠️ 配置路径补 XDG_CONFIG_HOME；XDG_DATA_HOME 生产代码仍无命中 |

### 类别 3 · D-Bus
| 编号 | 结果 |
|---|---|
| C3-1..C3-6 | ➖ 全部保留（失败路径已有退化；测试 app_id 不进生产） |
| C3-7 | ⏭ portal 由 tp-a4 / tp-b6 负责 |

### 类别 4 · Wayland 协议绑定
| 编号 | 结果 |
|---|---|
| D4-1 | ➖ `wl_compositor` 必需 |
| D4-2 | ⚠️ `server_decorations` 已进 Capabilities；CSD 后备仍在 a1/a2 |
| D4-3..D4-10 | ➖ 角色门控 / 可选，已有退化 |
| D4-11 | ✅ `composition_layers` / `backdrop` 进 Capabilities |
| D4-12..D4-13 | ➖ appmenu / seat / output / subcompositor 保留 |
| D4-14 | ✅ `cursor_shape` / `data_device` / `primary_selection` / `xdg_activation` 已进能力表（绑定仍由 b1/b2/b3 做） |

### 类别 5 · 资源查找
| 编号 | 结果 |
|---|---|
| E5-1 | ➖ 字体链保留 |
| E5-2 | ➖ `kanesumi/fonts-v1.idx` 保留 |
| E5-3 | ⏭ 图标主题由 tp-b4 做 |
| E5-4 | ✅ 壁纸/背板只在 `caps.ether` 时读 |
| E5-5 | ⏭ 语言包系统目录 → D2 裁定 |

### 类别 6 · 行为假设
| 编号 | 结果 |
|---|---|
| F6-1 | ⏭ CSD 后备 a1/a2 |
| F6-2 | ⏭ 窗口状态 API a3 |
| F6-3 | ➖ `ETHER_ROLE` 角色模型保留 |
| F6-4 | ➖ 合成动画缺失跳终值；能力已汇总 |
| F6-5 | ➖ 背板缺失客户端自算；能力已汇总 |
| F6-6 | ➖ `fc-match` 兜底保留 |
| F6-7 | ➖ appmenu 失败退化保留 |
| F6-8 | ✅ 诊断主路径 |
| F6-9 | ➖ gbm/EGL 惰性探测保留 |

## 6. 未做 / 边界

- ⚠️ **Ether 路径未在真 Ether 合成器上复测**：本机没有 Ether 会话；代码路径是
  `caps.ether = true` → `state::set(..., true)` → 旧 `ether/`，逻辑简单但未实测。
- ⚠️ `server_decorations` 只回答「有 `zxdg_decoration_manager_v1`」，不回答协商到的
  server/client 模式；真正的 CSD 后备仍归 a1/a2。
- ⚠️ A1-4 的 `ETHER_DMABUF_PROBE*` 内部父子协议未改名（半改会让子进程按旧键读不到）。
- ⚠️ `timeline::start` 的 `main_entry` 改为第一次 `note` 时补写；若应用 start 后从不 note，
  该行不落盘（此前会立刻落）。这是为了不在能力探测前写 Ether 旧路径。
- ⏭ D2 裁定项（系统 i18n / deb 布局）与 a1/a2/a3/b1/b2/b3 项按 §5 转卡，未在本卡动。

## 7. 范围外

- `cargo test --workspace` 的唯一失败仍是既有 `font_mmap` 字体路径；`errors.rs` 并行竞态在
  单线程下消失，均未修。
- 本卡未改 Ether 主仓或子模块指针。
