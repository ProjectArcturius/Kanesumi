# tp-a2d：CSD 主表面整窗化

公共规矩见 `README.md`；分支 `tp/a2d`。L1 平台道，**接在 tp-a9 之后**（规矩同 `BRANCHES.md` §二）。Linux。
依据：`THIRD_PARTY_PLAN.md` §〇-2 第 7 条（用户 2026-12-03 批准）。**本书改写 `tp-a2-csd-wire.md`「做什么 2」
（外框画在主表面之外的子表面上）**，以本书为准。

## 为什么

tp-a2c 实测（`reports/tp-a2c.md` §3.2–3.3）：wlroots 会把窗口几何裁到表面树范围内，再按**主表面尺寸**记账，
所以「外框在主表面外、几何含外框」在 sway 上不可能闭合，只能让几何 = 主表面框。代价是 28 px 标题栏落在
窗口盒上方：贴屏幕上沿的浮动窗口，以及保留 CSD 的合成器上最大化的窗口，标题栏会被裁掉；合成器的放置、
吸附和平铺也都没把标题栏算进去。彻底的解法是主表面就是整窗。

## 设计

1. **主表面 = 整窗**：缓冲区尺寸 = configure 尺寸（含标题栏与边线）；`set_window_geometry(0, 0, W, H)`，
   可见阴影 / 缩放热区如果在框外，按规范放在几何外，但要先实测 sway / mutter / KWin 的记账是否仍然闭合
   （a2c §3.3 的控制变量法），不闭合就把热区收进框内。
2. **内容区 = 整窗按外框内缩**：`ChromeLayout` 给出内容矩形（原点 = 左边线宽、标题栏高）。元素树按内容尺寸排版，
   在内容原点处绘制。外框（标题栏、边线、按钮）在同一主表面上绘制，**不再用子表面**；a2 / a2b 的四块子表面、
   以及它们的 viewporter 分数倍率分支删掉，主表面现有的整数 / 分数缩放路径直接覆盖外框。
3. **坐标换算统一走一处**：主表面坐标 ↔ 内容坐标的偏移只在 `client_chrome` / `platform/chrome.rs` 定义一次，
   下列消费方一律调用它，不许各自硬编码 28：
   - 指针 / 触摸 / 滚轮命中（先判外框热区，再减偏移交给元素树）；
   - IME `set_cursor_rectangle`；
   - xdg_popup 定位锚点（弹层、菜单、下拉）；
   - 无障碍坐标（`kanesumi-a11y` 快照里的 bounds）；
   - 合成图层（`layers.rs`）的子表面位置；
   - 拖放落点、`show_window_menu` 坐标、`move` / `resize` 的起点判定。
4. **SSD 路径不变**：服务端装饰时外框尺寸为 0，偏移为 0，行为和现在逐像素一致。
5. **最大化 / 全屏 / 平铺状态**：照 xdg `states` 去边线（最大化去边线、保留标题栏；全屏外框全去），
   内容区随之重算；不靠合成器裁剪。

## 做什么

按上面的设计实现，并在 `kanesumi-harness` 加单元测试：坐标换算往返一致；SSD 时偏移为 0；
最大化 / 全屏状态下的内容矩形；IME 光标矩形与弹层锚点带上偏移。L3 现成的 `scripts/field/run_all.sh`
**只读用**；a2-drag 的按下点（12-03 调度者改成「窗口盒顶 − 14」）在整窗化后应该改回盒内，
这个脚本改动写进报告 §需要调度者决定，由调度者改，本书不改 `scripts/field/`。

## 不做什么

- 不动元素树、控件、主题。
- 不做窗口阴影（Kanesumi 设计「无阴影」）。
- 不改 configure 的语义结论（仍然是 configure = 几何 = 主表面）。

## 允许改动

`kanesumi-harness/src/{platform.rs,platform/**,client_chrome.rs,tree_host.rs,app.rs,layers.rs}`、
`kanesumi-a11y/src/**`（仅坐标偏移）、`docs/API_SURFACE.txt`、`docs/third_party/reports/tp-a2d.md`。

## 验收

```text
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo test -p kanesumi-a11y
cargo clippy -p kanesumi-harness --all-targets
bash scripts/field/run_all.sh ~/.local/state/kanesumi/tp-a2d --only a2-sway --app <本次构建的 kanesumi-gallery>
# 另跑 a7 四合成器门里的 CSD 案例（mutter / KWin 保留 CSD 的那几项），给出截图路径
```

必须出图并亲自看：sway 浮动窗口贴上沿、最大化、全屏三种状态下标题栏完整可见；弹层与 IME 候选窗位置正确
（用 gallery 的下拉框和输入框）；1× 和 1.5× 各一组。报告给出 `get_tree` 的 rect / window_rect / geometry 三项，
以及拖动、缩放前后的 configure 次数（对照 a2c 的 28 次）；四态分开写。
