# dc-4 · V45：固定尺寸控件补 `default_align`（交付）

上位：`docs/VISUAL_ISSUES.md` V45。任务书 `docs/elegance/tasks/dc-4-v45-fixed-size-align.md`。
分支 `oc/dc-4`。

## 结论

三个控件的 `Widget` 实现补了 `default_align = (Align::Center, Align::Stretch)`：横向按自然宽
居中、不再被父列拉满；纵向按任务书「竖直按原语义」保留旧的 `Stretch`（V45 只报横向拉伸，
且列内槽高 = 量测高，纵向在两处页面都不产生差异）。532 宽列探针从改前的
532×96 / 532×318 / 532×16 收到 96×96 / 280×318 / 16×16，位置横向居中；角标、日格列、
chevron 三组几何断言全绿。

## 变更

| 文件 | 改动 |
|---|---|
| `kanesumi-controls/src/person_picture.rs` | `default_align` + `default_align_keeps_natural_size_and_badge_on_circle` |
| `kanesumi-controls/src/calendar_view.rs` | `default_align` + `default_align_keeps_natural_width_and_nav_columns_aligned` |
| `kanesumi-controls/src/animated_icon.rs` | `default_align` + `default_align_keeps_icon_16_and_centers_chevron` |
| `kanesumi-gallery/src/pages/person_picture.rs` | 删 `sized()`；basic / initials 不再定宽；sizes 三档保留 |
| `kanesumi-gallery/src/pages/calendar_view.rs` | 删 `sized()` 与 `LayoutProps`；三例均用自然尺寸 |
| `kanesumi-gallery/src/pages/animated_icon.rs` | 未改；32 / 24 / 16·24·32 是示例尺寸，非 V45 规避，理由见「页面定宽去留」 |

机制：`LayoutProps` 默认 `h_align = Auto`，框架在 arrange 时取 `Widget::default_align()`
（`kanesumi-element/src/tree.rs:2187`）。本卡未改框架，也未动三个控件之外的默认对齐。

## 532 宽内容列探针（回归测试，不加 `LayoutProps` 定宽）

改前取自 HEAD 上先写的回归测试失败输出；改后取自同一测试通过后的 `h.rect()`。

| 控件 | 改前 rect | 改后 rect |
|---|---|---|
| `MetroPersonPicture` | 532×96 @ (0, 0) | 96×96 @ (218, 0) |
| `MetroCalendarView` | 532×318 @ (0, 0) | 280×318 @ (126, 0) |
| `MetroAnimatedIcon` | 532×16 @ (0, 0) | 16×16 @ (258, 0) |

## 页面 960×630（`GalleryV2` 全壳实测）

内容列宽由父容器决定（960 窗）：person-picture 卡 532、calendar-view 卡 572、animated-icon 卡 532。
改前是 HEAD 上用 `LayoutProps` 定宽规避的状态（与 `dg-5d` 报告同值）；改后是本卡删/留定宽后的实测。

| 页 | 内容列宽 | 改前 rect | 改后 rect |
|---|---|---|---|
| person-picture basic | 532 | 96×96 @ (140, 264.192) | 96×96 @ (358, 264.192) |
| calendar-view basic | 572 | 280×318 @ (140, 264.192) | 280×318 @ (286, 264.192) |
| animated-icon basic | 532 | 32×32 @ (140, 264.192) | 32×32 @ (390, 264.192) |

说明：V45 写的「532 宽内容列」对应 person / animated 页与本卡探针；calendar 页在 960 下
实测内容列是 572（与 532 探针不同），所以报告同时给探针（532）与页面（572）两组数，
避免把 532 当成三页统一槽宽。

## 角标 / 日格 / chevron 坐标

### PersonPicture 角标（§16 Badge 50%、Margin `0,-4,-4,0`）

- 532 探针改前：头像圆 (0,0,96,96)；角标 (488,-4,48,48)，圆心 (512,20)，离头像圆心
  (48,48) 约 465 px —— 落在 532 节点右缘。
- 532 探针改后：头像圆 (218,0,96,96)；角标 (270,-4,48,48)，圆心 (294,20)；角标右缘 318 =
  头像圆右缘 314 + 4，上缘 -4 = 头像圆上缘 -4；圆心距头像圆心 28√2 ≈ 39.6 px < 半径 48
  （角标本就与头像圆重叠，这是 Margin 的既定构造，不是「圆心恰在圆周上」）。
- 页面改后：头像圆 (358,264.192,96,96)；角标 (410,260.192,48,48)，圆心 (434,284.192)。
  角标顶部 4 px 被内容列裁剪（页面像素里角标填充从 2× y=529 开始，即逻辑 264.5）——这是
  父容器 `clips_children` 的既有行为（`kanesumi-element/src/tree.rs:2427`），本卡未改。

### CalendarView 头部导航与日格列

- 532 探针改前：rect (0,0,532,318)，`nav = 532/7 = 76`；上月 (380,0,76,40)、下月
  (456,0,76,40)；日格列 5 / 6 的 x = 200 / 240 —— 与导航错位。
- 532 探针改后：rect (126,0,280,318)，`nav = 40`；上月 (326,0,40,40)、下月 (366,0,40,40)，
  与日格列 5 / 6 的 x 326 / 366 逐值相等（日格 y = 78 起）。
- 页面改后：rect (286,264.192,280,318)；上月 (486,264.192,40,40)、下月 (526,264.192,40,40)；
  日格列 5 / 6 的 x = 486 / 526，日格顶 y = 342.192。快照里 12-18 的选中填充 2× 包围盒
  (894,847)–(970,922) = 逻辑 (447,423.5)–(485,461)，正在第 4 列（x 446 起）的 38×38 内缩格。

### AnimatedIcon chevron

- 532 探针改前：rect 532×16；chevron 包围盒 x 106.4–425.6（宽 319.2）、中心 x = 266。
- 532 探针改后：rect 16×16 @ x 258；chevron 包围盒 x 261.2–270.8（宽 9.6 = 0.6×16）、
  y 3.2–12.8，中心 (266,8) = 自身 rect 中心。
- 页面改后：icon (390,264.192,32,32)；快照 chevron 2× 包围盒 (793,541)–(831,580) =
  逻辑 (396.5,270.5)–(415.5,290)，中心 (406,280.25)，即自身 32×32 的中心。

## 页面定宽去留

- `person-picture` basic / initials：**删**。96 就是自然尺寸，`with_width/height(96)` 只是绕横向
  拉伸；删后由控件默认 Center 摆放。`sizes` 三档 **保留** 96/64/40 —— 三档尺寸本身是示例内容
  （§16「尺寸变化维持方形」），没有别的 API 能表达。
- `calendar-view`：**全删**。280×318 是 §45 固有尺寸，`with_width(280)+with_height(318)` 与自然值
  完全相同，纯属规避。
- `animated-icon`：**全保留**。basic 的 32×32 是 `dg-5d` 页面规格写明的「32 px 图标」（自然 16），
  directions 的 24×24、sizes 的 16/24/32 也都是示例要展示的尺寸；删掉会把示例变成 16×16，
  改的是页面内容而非 V45 缺陷。保留后它们在各自槽内按默认 Center 居中，仍是「532 宽列下不变形」。

页面删定宽后，basic 示例按控件默认横向居中（x = 358 / 286 / 390）。若将来 Gallery 想让示例
贴左，应在页面显式给 `h_align(Start)`（应用本地值覆盖默认样式），而不是重新用定宽绕。

## 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p kanesumi-controls` | exit 0；lib 1177 passed / 0 failed / 1 ignored，全部集成 target 0 failed |
| `cargo test -p kanesumi-gallery` | exit 0；lib 120 passed / 0 failed，集成 18 + 17 + 1 passed / 0 failed |
| `cargo clippy --workspace --all-targets` | exit 0；`^warning:` 163 行（基线 163），改动文件 0 条告警（输出重定向到文件统计，见下） |
| 离屏快照命令（960×630 @2×，light/dark） | exit 0；6 张 PNG，均 1920×1260 |

clippy 首次运行因本 worktree 的 `assets/kanesumi-assets` 子模块未初始化而报
`couldn't read …/tokens_generated.rs`（exit 101）；按 `.gitmodules` 执行
`git submodule update --init assets/kanesumi-assets` 检出固定提交 `b05370d` 后复跑通过。
这不是代码改动。

同一命令的长输出直接接会话管道时，rustc 在前台 / 后台共复跑 4 次都报
`error: Resource temporarily unavailable (os error 11)`（exit 101；日志里 0 条代码 error，
告警只输出到一半）。把**同一条** `cargo clippy --workspace --all-targets` 的 stdout/stderr
重定向到文件后多次 exit 0、163 告警。这是执行环境的输出通道问题，不是代码或告警数问题。

快照像素断言（PIL，不贴图）：

- 三页 6 张均非空白：unique colors 439–611。
- person：头像圆填充 2× 包围盒 (716,529)–(908,720) = 逻辑 358–454 × 264.5–360；旧位置
  (280,528)–(472,720) 纯 `surface` 单色（unique=1）。
- animated：chevron 2× 包围盒 (793,541)–(831,580)（见「角标 / 日格 / chevron 坐标」）；旧位置
  (280,528)–(344,592) 单色。
- calendar：上月 / 下月箭头在 2× (972,528)–(1052,608) / (1052,528)–(1132,608) 内各有 82 个
  非底色像素；旧头部左侧 (280,528)–(572,608) 单色（日历已从 x=140 移到 286）。

产物：`~/.local/state/kanesumi/dc-4/` 下 `person-picture` / `calendar-view` / `animated-icon`
各 `-light-2x.png` 与 `-dark-2x.png`。

## 还没做的 / 没验证的

- **没看人眼**：模型不能读图，只做了像素断言；居中后的整体观感（尤其三个 basic 示例从贴左
  变成居中）需要你看 6 张 PNG 判断。
- **纵向对齐是解释**：任务书「竖直按原语义」按「保留旧 `Stretch`」实现；若原意是两轴都
  `Center`，改 `default_align` 第二项即可（三处一行），本卡未擅自扩大。
- **角标顶部 4 px 被父容器裁掉**：既有 `clips_children` 行为，改前改后一样；不在 V45 范围，
  未修。像素上角标可见起点是逻辑 y=264.5（本应 260.192）。
- 没有金图基线：快照是本次运行产物，没有与未来版本逐像素对比的基线。

## 需要你做的

1. 看 6 张快照，确认 basic 示例居中是可接受的新默认（`~/.local/state/kanesumi/dc-4/`）。
2. 确认纵向保留 `Stretch` 的解释；若要两轴 Center，说一声改三处。
