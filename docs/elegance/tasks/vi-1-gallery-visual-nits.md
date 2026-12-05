# vi-1 · Gallery 截图三处小问题

> 上位：2026-12-05 调度者看 `~/.local/state/kanesumi/dg-3/` 截图发现，用户同意合成一张小卡（Ether DECISIONS_2026-12-05 §3）。
> 依赖：dg-3a 已合入。可与 ac-1 并行（不碰同一批文件）。

## 一、问题与要求

1. **同屏简繁混排**：`toggle-switch-light-2x.png` 里开关的关态文字是「關閉」（zh-TW 的 `common-off`），
   但同一页其他文字都是简体。先查清根因再修，可能的原因有两种：截图时的语言环境被协商成 zh-TW，
   或者 Gallery 页面文字写死了简体、没走 i18n。修法按根因定：
   - 页面文字写死 → 改走 `kanesumi_i18n::tr`，四个语言文件同步加键；
   - 语言协商有误 → 修协商逻辑并补回归测试。
   不得改 zh-TW 的译文来凑一致。
2. **源代码展开条的箭头过大**：现在是约 12 pt 的实心三角，比 WinUI 的线形小箭头大得多。尺寸和字形从一手源取
   （先查 `docs/CONTROL_SPEC.md` Expander 章节，没有再查 microsoft-ui-xaml Expander 模板），报告里写明 `文件:行号`；
   调度者没核实过具体值，不得凭印象填。走 Symbol / 图标管线，不手画三角。`VISUAL_ISSUES.md` 对应条目改成已修。
3. **示例选项面板没有顶端对齐**：Button 页「禁用按钮」复选框在选项面板里上下居中；WinUI 的 `ControlExample`
   选项区是顶端对齐、带内边距。改 `ExampleBuilder`（所有页一起生效），不逐页修。

## 二、验收

- 根因写进报告，附命令输出。
- 截图：toggle-switch、button 两页，亮 / 暗 × 1× / 2×，修前修后并排；调度者看图。
- `cargo test -p kanesumi-gallery --lib`、`-p kanesumi-i18n` 通过；clippy 0 告警。

## 三、禁止

- 不改金图来过测试（金图变化由调度者审差异图后更新）；不碰 ac-1 涉及的文件。
