# vi-1 · Gallery 截图三处小问题

上位：`docs/elegance/tasks/vi-1-gallery-visual-nits.md`；调度者看 `~/.local/state/kanesumi/dg-3/` 发现。
分支 `oc/vi-1`。

## 一、同屏简繁混排

**根因（实测）**：本机 `LANG=zh_TW.UTF-8`。`kanesumi-i18n` 的回落链是
`zh-TW → en-US → zh-CN`；`common` 域四种语言齐全，开关默认状态文字取自 `common-on/off`
→「關閉」；而 Gallery 域的 `zh-TW` / `en-US` / `ja-JP` 三个文件是空的（dg-1 只写 zh-CN 源），
页面文字全部落到内置 zh-CN → 简体。两个域译文完整度不同，同一屏就混了。

命令输出（修前）：

```
$ locale | head -1
LANG=zh_TW.UTF-8
$ grep -c "=" kanesumi-gallery/i18n/*/gallery.ftl
…/en-US/gallery.ftl 0
…/ja-JP/gallery.ftl 0
…/zh-CN/gallery.ftl 185
…/zh-TW/gallery.ftl 0
```

**修法**：开关的状态文字改从 **gallery 域**取（新增 `switch-state-on/off`），与页内其他文案同源；
没有去改 zh-TW 的 `common-off` 译文。修后 zh-TW 系统上整页简体（源语言）一致。

**遗留（0.2.0 L 项）**：Gallery 三个非源语言文件仍为空 → 非 zh-CN 系统整页回落简体。
Full 翻译属 0.2.0 验收条目 L，单独做；本卡只保证「同屏不混」。

## 二、源代码展开条箭头过大

- 一手源：`docs/CONTROL_SPEC.md:565`（数据源 `microsoft-ui-xaml/dev/Expander/Expander_themeresources.xaml`）
  —— Chevron 按钮 **32×32**、`glyph 12`。
- 旧实现：32 px 按钮内画 `w = 32×0.4`、`h = 32×0.25` 的实心三角 = 26×16，视觉远大于 12 px 字形。
- 修法：`kanesumi-canvas/src/glyph.rs` 新增 `expander_chevron`（12×12 字形框、两段有宽度折线，
  即 MDL2 `E70D` 的线形轮廓）；`MetroExpander::render_header` 改为在 chevron 按钮中心画 12×12 字形。
  旧 `chevron_triangle` 保留（公开 API，现有几何单测仍在），但不再参与绘制。
- 单测：字形四点不出 12×12 框；Expander 头部绘制由 1 个三角形改为 4 个（两段折线）。

## 三、选项面板顶端对齐

**根因**：`ExampleBuilder::output()` 在选项列里先插入一个**空 Label**，它仍占一行高；
选项（复选框）排在其后，看起来像在面板里上下居中。
**修法**：`output()` 生成的 Label 初值不可见（`LayoutProps.visible = false`），
页面写第一段输出文字时再 `update_props(visible = true)`。改在 `ExampleBuilder`，所有页生效；
当前唯一调用方 Button 页在首次计数时显示输出行。

## 四、验收

| 项 | 结果 |
|---|---|
| `cargo test -p kanesumi-gallery --lib` | ✅ 21 passed（新增 `option_controls_start_at_panel_top`） |
| `cargo test -p kanesumi-i18n` | ✅ |
| `cargo test -p kanesumi-controls --lib expander` | ✅ 26 passed |
| 截图 | `~/.local/state/kanesumi/vi-1/`：toggle-switch、button，亮/暗 × 1×/2×，已亲自看 |
| clippy | ✅ 0 error |

截图结论：开关状态文字为「关」（简体，与页面一致）；源代码箭头为 12 px 线形；
Button 页「禁用按钮」复选框贴选项面板顶（上内边距 16）而非居中。
