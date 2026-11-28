# tp-b3：光标形状

公共规矩见 `README.md`。依赖 tp-a2（外框边线要用缩放光标）。Linux。**新增公共项。**

## 为什么

普查 E9：Kanesumi 不设光标形状。文本框上没有 I 形光标，链接上没有手形，边线上没有缩放箭头——
这是「看起来奇怪」最直观的来源之一。参照：Qt `QWidget::setCursor`、WinUI `UIElement.ProtectedCursor`。

## 契约

- **元素属性** `cursor: Option<CursorShape>`；`CursorShape` 为 `#[non_exhaustive]` 枚举，变体按
  `wp_cursor_shape_device_v1` 的 shape 名一一对应（`Default`、`Text`、`Pointer`、`Move`、`Grab`、`Grabbing`、
  `NotAllowed`、`Wait`、`Progress`、`Crosshair`、八个方向的 resize 等；以协议 XML 原文为准，报告贴协议版本）。
- **解析规则**：指针所在的悬停链上，**最深**的、设了 `cursor` 的节点胜出；都没设 → `Default`。
  只在结果变化时下发，不每次移动都下发。
- **控件缺省**：`TextField` / `TextBox` / `PasswordBox` 编辑区 → `Text`；禁用的控件不设。
  其余控件是否设手形，照 Win10 惯例：**普通按钮不设手形**（Win10 按钮是箭头），超链接按钮设 `Pointer`。
  先读 `kanesumi-controls` 里有没有超链接类控件，没有就不加。
- **外框**：tp-a2 的边线 / 角按 `ChromeHit::Edge` 映射到对应 resize 形状；标题栏 `Default`。
- **退化**：合成器没有 cursor-shape 时，用 Xcursor 主题（`XCURSOR_THEME` / `XCURSOR_SIZE`，缺省 `default` / 24）
  经 sctk 的主题指针（依赖树里已有 `wayland-cursor`，不新增依赖；若需开启 sctk 的 feature，写进报告请求确认）。
  形状名到 Xcursor 名的对照表写在代码里并注出处（freedesktop cursor spec / CSS cursor 名）。
- 倍率：Xcursor 退化路径要按表面倍率取对应尺寸，不放大位图。

## 允许改动

`kanesumi-element`（属性与悬停链解析）、`kanesumi-controls`（文本类控件缺省）、`kanesumi-harness/src/platform.rs`
与新增 `platform/cursor.rs`、`platform/chrome.rs`、`kanesumi-gallery`、`docs/API_SURFACE.txt`。

## 验收

```text
cargo test --workspace
cargo clippy --workspace --all-targets
cargo test -p kanesumi-element --test api_surface
```

单测：最深节点胜出；结果不变不下发；文本框缺省 `Text`；`ChromeHit::Edge` 八方向映射。
实机：Ether（有 cursor-shape）与 weston（看其是否支持；不支持正好验退化）各验一次：文本框、边线四角、标题栏。
光标是硬件平面时截图拍不到（Ether 已知限制，参 Ether 记忆「headless 看不到硬件光标」），以协议日志
（`WAYLAND_DEBUG=1` 中 `set_shape` / `set_cursor` 行）为证据。
