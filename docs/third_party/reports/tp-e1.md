# tp-e1：用成熟图形栈的组件参照对照 Kanesumi（首轮）

> 状态：GTK4 / Qt Quick Controls / Kirigami Gallery 三栈都跑过。
> 方法：后半程用户授权 sudo，装了 `gtk4-demos` / `qt6-examples` / `kirigami-gallery`；
> 仍保留自搭的同构邮件窗（GTK4 PyGObject、Qt Quick `qml6`）作为逐控件对照，
> Kirigami 直接用官方 gallery。全部在**同一个 KDE 深色会话**里实拍。

## 参照物与实拍

复现脚本：`docs/third_party/refs/gtk_mail_ref.py`（PyGObject，`python3` 直接跑）、
`docs/third_party/refs/qt_mail_ref.qml`（`qml6` 跑）。

| 参照 | 入口 | 实拍 |
|---|---|---|
| GTK4 4.24（Adwaita 深色） | `/tmp/opencode/gtk_gallery.py`（PyGObject） | `~/.local/state/kanesumi-live/ref-gtk4.png` |
| Qt Quick Controls 6.12（Basic 深色） | `/tmp/opencode/qt_gallery.qml`（`qml6`） | `~/.local/state/kanesumi-live/ref-qtquick.png` |
| Kirigami Gallery（KF6 6.32） | `kirigami2gallery` | `~/.local/state/kanesumi-live/ref-kirigami.png` |
| Kanesumi Gallery | `KANESUMI_GALLERY_PAGE=controls` | `~/.local/state/kanesumi-live/page-controls3.png` |

三个窗口内容同构：侧栏或页签 + 搜索框 + 设置行（开关 / 下拉 / 滑块）+ 动作按钮 +
两行邮件列表 + 进度条 + 底部状态行。

## 对照结论

| 项 | GTK4 | Qt Quick | Kanesumi 现状 | 判定 |
|---|---|---|---|---|
| 两行列表（标题 + 说明 + 右侧时间） | 56 px，标题 15 粗、说明 13 弱化 | 56 px，同构 | `ListRowMeta::subtitle` + `MetroList::two_line` 已补 | ✅ 本轮补齐 |
| 列表行内边距 / 文字层级 | 12 px，标题/说明 15/13 | 同 | 12 px，15/13 | ✅ 一致 |
| 行高 | 56（两行）/ 38（单行） | 56 | 56（两行）/ 40（单行） | ✅ |
| 控件高度 | 按钮 48、输入 48 | 48 | 按钮 38、输入 32/60 | ⚠ 密度差异：Kanesumi 走 WinUI 紧凑档，保留 |
| 开关 | 44×24 胶囊 | 40×22 | 40×20 | ✅ 同量级 |
| 滑块 | 8 px 轨 + 20 拇指 | 4 px 轨 + 20 拇指 | 2 px 轨 + 20 拇指 | ⚠ 轨道偏细，办公场景可读性弱 |
| 页签 | —（用侧栏） | 48 高、等宽、顶部 2 px 强调条 | TabRow 新增 AppTab：等宽、14 px 居中、指示条可顶/底/无 | ✅ |
| 输入框 | 48 高、4 px 圆角、1 px 描边、前置图标 | 同构（搜索框带放大镜） | 32/60 高、直角、无前置图标槽 | ⚠ 缺前置图标槽；圆角属正典选择，待定 |
| 分组容器 | 卡片 / `boxed-list` 1 px 描边 | Frame 1 px 描边 | 本轮 Gallery 已用 1 px 描边分组卡 | ✅ |
| 焦点环 | 全控件可见 | 全控件可见 | 框架统一画（`focus_visual` 默认 true，鼠标点击不显示、键盘才显示）；TextBox / NumberBox 自绘 2 px 聚焦边框 | ✅ 已有（首轮误判为缺失，复核后更正） |
| 工具栏 / 状态栏 | HeaderBar + 底部状态行 | ToolBar + 底部行 | `MetroStatusBar`：32 高、左文本 + 右状态项 | ✅ |
| 进度条 | 4 px | 4 px | 4 px | ✅ |
| 按压 / 悬停反馈 | 全控件 | 全控件 | 大多数有；List 行选中 + 悬停并存 | ✅ |
| 圆角 | 4–8 px | 4 px | 直角（正典） | ⏸ 设计选择，不擅自改 |

## 本轮据此落地的改动

- `MetroList` 两行行高 56 + `ListRowMeta::subtitle`；Gallery Controls 页换成 6 条邮件式两行数据。
- Gallery Controls / Input 两页两列分组卡、Design Tokens 页颜色 / 文字层级两卡（上一轮已交）。

## Kirigami Gallery 观察

- 卡片网格：两列等宽、16 px 间距、4 px 圆角、卡底彩色 + 左下角白色标签；顶部搜索框居中、右侧动作按钮。
- 卡片本身是「示例缩略图」，不是控件列表；信息密度低于 Kanesumi Gallery 的控件页。
- 与 Kanesumi 的差异集中在圆角与彩色卡底（正典选择），控件语义上没有新增缺口。

## 本轮据此补的第二件

- `MetroSplitView`：两 pane + 可拖拽分隔条，`panes()` 纯函数、最小宽度优先、双击复位、
  方向键微调（8 px / Shift 32 px）、分隔条独占命中。办公 / 浏览器侧栏刚需，
  GTK `GtkPaned`、Qt `QSplitter` 同语义。Gallery Structure 页改成真实两栏演示
  （`page-structure2.png`）。

## 本轮据此补的第三件

- `MetroTextBox::with_leading_icon`：前置图标槽（16 px 图标 + 8 px 间隔，内容与光标整体右移 24 px），
  Gallery Input 页搜索框已用放大镜演示（`page-input4.png`）。

## 本轮据此补的第四、五件

- `MetroTabRow::with_app_tabs(indicator)`：应用页签形态，等宽铺满、14 px 正文居中、
  指示条可顶 / 可底 / 可无；Pivot 行为不变。Gallery Controls 页导航卡换成应用页签，
  顶部 nav 仍是 Pivot，两形态同页对照。
- `MetroStatusBar`：左状态文本 + 右侧次要项，32 高、surface 底 + 顶缘 1 px 分隔，只读不参与命中。
  Structure 页两栏下方接状态条（`page-structure3.png`）。

## 动态 / 静态验收（2026-12-01）

| 路径 | 证据 | 结果 |
|---|---|---|
| GPU（Vulkan / Intel ARL，CanvasV2） | `RUST_LOG=info` 实跑 + 实拍 `live-gpu-dialog.png` / `live-gpu-dropdown.png` | ✅ 对话框 / 菜单 / 阴影 / 列表正常 |
| CPU（`KANESUMI_RENDERER=cpu`，SHM） | 日志「xdg 窗口回退 CPU 光栅」+ 实拍 `live-cpu-anim1.png` | ✅ 与 GPU 同画面 |
| 动画 | 动画页相隔 0.4 s 连拍，帧差非空（进度条带 + 圆环） | ✅ |
| 离屏静态 | `cargo run --release -p kanesumi-gallery --example offscreen_pages`，6 页 × 1×/2× 共 12 张到 `~/.local/state/kanesumi-static/` | ✅ 两次重跑 md5 全一致（幂等） |
| 亮色 | `KANESUMI_GALLERY_THEME=light` 实拍菜单 / 对话框；离屏 `KANESUMI_SNAPSHOT_THEMES=dark,light` 全页出图 | ✅ 阴影、分隔、白 60% 遮罩均正常 |

修完动画验收才发现两个真问题：动画页的 `ProgressRing` 构造时不是不确定态（标签写着不确定、实际画不出弧）；
Gallery 的 `needs_redraw` 没把不确定进度动画算进去，导致只动第一帧就冻住。两处都已修并带回归用例。

亮色验收又抓到一个：磁贴基调色写成 `0xFF_RRGGBB`，而 `Color::from_hex` 的 8 位形态是
**RRGGBBAA**，实际得到 alpha≈23% —— 暗色下像「深配色」，亮色下洗成粉彩、白字不可读。
已改成 6 位不透明写法并加 alpha=1 的回归断言。

## 待办

1. 滑块轨道 2 → 4 px 的取舍，与正典一起定。
2. 圆角策略（正典直角 vs GTK/Qt 4–8 px）待用户拍板。
