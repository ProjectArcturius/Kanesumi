# dc-5 · V39 / V40 / V41：三处控件缺陷

上位：`docs/VISUAL_ISSUES.md` V39–V41。分支 `oc/dc-5`。三项互相独立，**分三个提交**，
每项带一个能抓住原缺陷的回归测试。

## V41 InfoBar：元素树路径的 Action 没有事件（🟠）

`kanesumi-controls/src/info_bar.rs` 的 `Widget::event` 只处理关闭键（`el.close` + `InfoBarClosed`），
`InfoBarClick::Action` 只在旧 `handle_click` 路径存在；页面摆的「查看更新 / 重试」点了没反应。

改法：元素树事件路径补 Action 分支，派发与关闭同型的动作（如 `InfoBarAction`，带按钮索引 /
动作标识），`handle_click` 保持向后兼容。Gallery 的 `info-bar` 页把操作键接到一个可见结果
（同页状态行或 `command_result`），并加交互测试：点击后状态改变、关闭仍只发关闭。

## V39 Expander：收起态内容子树排进零高槽（🟡）

`expander.rs` 的 `arrange` 把内容子树排进 `Rect::new(..., 0.0)` 的零高槽，但子树自身的
padding / spacing 仍生效：带 16 px 内边距的内容在 `assert_contained()` 里被判越出父矩形。
视觉无异常，元素树几何契约被破坏。

改法：收起态不把内容子树按原坐标排（或按 0 尺寸跳过 / 折叠），使 `assert_contained()` 在
「收起 + 内容 Border padding 16」下通过；展开态几何与像素不变。测试：收起态 assert_contained、
展开态内容宽高、切换两次后仍是同一结果。

## V40 InfoBadge：Icon 态尺寸不合 §14（🟡）

`info_badge.rs` 的 `measure()` 统一用文本行高（14 + 上下 Padding 4+4）得 19×22，而 §14 规定
Icon 12×8 / 9×9、MaxHeight 16；绘制也按 11 px 文字画字形。

改法：Icon 态按 §14 的图标尺寸量测与绘制（12×8 / 9×9，高度 ≤ 16），数值态与文本态尺寸不变。
测试：Icon 态 measure 高度 ≤ 16、宽按图标；数值态与现有断言一致；两态并排时基线不跳。

## 验收

- `cargo test -p kanesumi-controls`
- `cargo test -p kanesumi-gallery`
- `cargo clippy --workspace --all-targets` 告警数不高于 163
- 快照（960×630 @2×，亮/暗）：`expander`、`info-badge`、`info-bar`；InfoBar 交互后状态另存一张
- 报告 `docs/elegance/reports/dc-5.md`：三项的「改前跑红 / 改后跑绿」实录、尺寸数字、交互轨迹。

## 禁止

- 不改既有测试断言求绿；不顺手修 V42 / V43；不新增依赖。
