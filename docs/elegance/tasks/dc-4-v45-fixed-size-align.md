# dc-4 · V45：固定尺寸控件补 `default_align`

上位：`docs/VISUAL_ISSUES.md` V45。分支 `oc/dc-4`。前置：无。

## 现象

`MetroPersonPicture` / `MetroCalendarView` / `MetroAnimatedIcon` 的 `Widget` 实现都没有覆写
`default_align`，Auto 按 Stretch 解析：放进 532 宽示例卡内容列时分别被拉成 **532×96 / 532×318 /
532×16**（自然 96×96 / 280×318 / 16×16）。PersonPicture 角标按 rect 右缘定位，跑到 532 宽节点右端、
离头像圆很远；CalendarView 日格仍按 40 px 画在左侧，头部导航按 rect/7 定位、与日格列错开；
AnimatedIcon 的 chevron 落在整行中心。三个页面目前用 `LayoutProps` 定宽规避。

## 做什么

1. 三个控件的 `Widget` 实现补 `default_align` = **Center**（水平居中、竖直按原语义），
   自然尺寸不变；与 XCG `PersonPicturePage`（`Height=300`、`VerticalAlignment=Top`）的观感一致。
2. 回归测试（每组一条，放各自模块）：
   - 532 宽内容列、**不加** `LayoutProps` 定宽时，三控件 arrange 后的 rect 宽 = 自然宽；
   - PersonPicture 角标圆心仍落在头像圆缘上（不是节点右缘）；
   - CalendarView 头部导航与日格列同一组 x；
   - AnimatedIcon 的 chevron 在自身 16×16 内居中。
3. 页面侧：若定宽 `LayoutProps` 只是为绕这个缺陷，删掉并重拍截图；若还有别的用途，保留并在报告
   写明理由。删不删都以「532 宽列下不变形」为准。

## 验收

- `cargo test -p kanesumi-controls`
- `cargo test -p kanesumi-gallery`
- `cargo clippy --workspace --all-targets` 告警数不高于 163
- 快照（960×630 @2×，亮/暗）：`person-picture`、`calendar-view`、`animated-icon`
- 报告 `docs/elegance/reports/dc-4.md`：改前 / 改后 rect 数字、角标与日格坐标、页面定宽去留的理由。

## 禁止

- 不顺手改 V44 / V36 等其它对齐或视口缺陷。
- 不动三个控件之外的默认对齐；不改既有断言来「过」。
