# dc-6 · V34：ListView / GridView 的 Entrance 首帧空白

上位：`docs/VISUAL_ISSUES.md` V34。分支 `oc/dc-6`。前置：无。

## 现象

ListView / GridView 的 Entrance 与 realize 在**增量合成**路径下丢首批项：项壳在 realize 里插入并
播放 Entrance，但 damage 不含新壳；离屏快照 20 帧后卡片仍是空白（节点级 `painted` 有 6 条文字命令，
合成 Scene 里没有它们）。`with_entrance(false)` 后同页首帧出现 6 行、8050 个深色像素（list）与
3011 个（grid）。Gallery 页面目前以公开开关 `with_entrance(false)` 规避。

## 做什么

1. **先定位再改**：用 `KANESUMI_DAMAGE_TRACE=1` / `KANESUMI_PAINT_TRACE=1` 抓一次首帧，确认是
   「realize 插入新壳时未登记损坏」还是「登记了但被后续重排覆盖」，把证据写进报告。
2. 修 `kanesumi-controls/src/list_view_control.rs` 的 realize / invalidate 路径，使新壳进入首帧
   损坏区；Entrance 动画本身不缩短、不跳过。
3. 回归测试：离屏渲染 20 帧、**Entrance 开启**，断言首批项在 Scene 中可见（文字命令数 /
   像素计数），并与 `with_entrance(false)` 的终态逐像素一致。
4. 修好后把 `list-view` / `grid-view` 页面的 `with_entrance(false)` 去掉（恢复默认入场），
   两页截图重拍；若去掉后视觉终态有差，停下写报告。

## 验收

- `cargo test -p kanesumi-controls`
- `cargo test -p kanesumi-gallery`
- `cargo clippy --workspace --all-targets` 告警数不高于 163
- 快照（960×630 @2×，亮/暗）：`list-view`、`grid-view`（Entrance 开启、取 20 帧后的稳态）
- 报告 `docs/elegance/reports/dc-6.md`：损坏追踪证据、根因、回归测试的红绿、终态像素对比。

## 禁止

- 不以关闭 / 缩短 Entrance、减少项数、降低内容求绿。
- 不改既有断言；不动 `table` / `swipe-control` 等其它列表控件。
