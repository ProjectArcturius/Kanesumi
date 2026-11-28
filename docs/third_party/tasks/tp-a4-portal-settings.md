# tp-a4：portal 外观设置与设置来源优先级

公共规矩见 `README.md`。依赖 tp-b0（`kanesumi-platform` 骨架）。解析与优先级部分 Windows 可测，D-Bus 部分 Linux。

## 为什么

主题现在只读 `~/.config/ether/theme.toml`（`kanesumi-harness/src/system_theme.rs:56`），别的桌面上永远是默认主题，
用户切深色、换强调色，Kanesumi 应用不跟。标准来源是 xdg-desktop-portal 的 `org.freedesktop.portal.Settings`。

## 契约

- 来源优先级照架构 §3 五级，**逐项**取值并记录来源（`SettingSource` 枚举：`Override` / `App` / `Portal` /
  `Ether` / `Default`，`#[non_exhaustive]`）。
- portal 键（以工人核对的 xdg-desktop-portal 规范原文为准，报告里贴规范版本与链接或本机 XML 路径）：
  `org.freedesktop.appearance` 的 `color-scheme`（0 无偏好 / 1 深 / 2 浅）、`accent-color`（`(ddd)` sRGB 0~1，
  超界视为无值）、`contrast`（0 / 1）；减少动效按架构 §3 的规定查。
- 无偏好（0）= 落到下一级，不等于浅色。
- 订阅 `SettingChanged`，运行中切换主题；经 `wake::request()` 唤醒主循环，主题变更走现有 `set_theme` / `on_theme` 通道。
- Ether 配置（第 4 级）只在探测到 Ether 时读。探测函数在 tp-a6 之前尚不存在：本书先用
  「`theme.toml` 存在 **且** 注册表里有 `ether_composition_v1`」作临时判据，登记进 `CANON_VS_TEMPORARY`，tp-a6 收回。
- portal 不存在 / 调用失败：落到下一级，写一次诊断（架构 §5），不阻塞首帧超过 100 ms（首帧前同步读一次，
  超时即先用下一级，稍后结果到了再切）。
- 高对比（`contrast = 1`）本书只读出并上报，不改配色（高对比配色是普查 G2 的独立工作，写进报告待办）。
- 减少动效：读出后交给 `kanesumi-anim` 一个全局开关（只增不改；开关语义：过渡时长取 0、直接到终值），
  具体接入点先读 `kanesumi-anim` 现有全局设置方式再定，报告写明。

## 允许改动

`kanesumi-platform/src/settings/`（新建）、`kanesumi-harness/src/system_theme.rs`、`kanesumi-harness/src/platform.rs`
（只改主题读取调用点）、`kanesumi-anim`（仅减少动效开关）、`docs/API_SURFACE.txt`、`docs/CANON_VS_TEMPORARY.md`。
允许依赖：`zbus`（工作区已有 5.x，同版本）。

## 验收

```text
cargo test -p kanesumi-platform
cargo test -p kanesumi-harness
cargo test -p kanesumi-anim
cargo clippy -p kanesumi-platform -p kanesumi-harness -p kanesumi-anim --all-targets
cargo test -p kanesumi-element --test api_surface
```

单测必须覆盖：五级优先级每一级生效；`color-scheme = 0` 落级；`accent-color` 超界；portal 不可用；
运行中 `SettingChanged` 切换（用假后端，不连真总线）。
实机：在有 portal 的会话里用 `gdbus call … org.freedesktop.portal.Settings.ReadOne` 读出值，与应用日志里记录的来源与取值对照，
贴进报告。GNOME / KDE 上的切换效果归 tp-a7。
