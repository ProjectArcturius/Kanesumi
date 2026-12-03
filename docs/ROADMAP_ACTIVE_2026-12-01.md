# Kanesumi 收口计划（2026-12-01 立）

> 依据：`docs/THIRD_PARTY_PLAN.md` 的 P0–P3 路线与 `docs/third_party/tasks/` 任务书。
> 本页只定顺序、当前切片与验收口径；细则仍以任务书为准，冲突时任务书优先。
> 2026-12-01 用户裁定（`DECISIONS_2026-12-01.md` §2）：未指定策略时窗口装饰**跟随原桌面**
> （xdg-decoration 协商），自绘 CSD 保留为 `KANESUMI_CSD=client` 显式选项。
> 执行身份：调度者（用户 2026-11-11 常设授权，可直接推 main），不是派工工人。

## 完成判据（DoD）

| 档 | 含义 | 现状 |
|---|---|---|
| A · Ether 内可用 | 现有控件 + 构图 + 动画 + 单行文本 | 基本达成（本页之外的收尾） |
| B · 第三方单机可用 | A + P0 脱离 Ether + P1 标准对接 + P2 多行文本 | 未达成 |
| C · 可发布 | B + 跨桌面门 + P3 发布工程 | 未达成 |

## 里程碑

### M1 · 自绘外框接线（tp-a2，P0-①）

**为什么先做**：mutter 不给服务端装饰，没有 CSD 的窗口在那里没有标题栏、拖不动，是 B 档的硬门。

| 切片 | 内容 | 验收 |
|---|---|---|
| 1.1 策略与状态 | ✅ `KANESUMI_CSD=auto/client/off`；configure 装饰模式记录；内容尺寸纯函数 + 单测 | `cargo test -p kanesumi-harness` |
| 1.2 外框表面 | ✅ 顶 / 底 / 左 / 右四块子表面（`place_below`、`set_desync`），CPU 光栅分段绘制；窗口几何含外框 | `csd2.png`（KDE 强制 CSD）、`csd-max.png`（最大化） |
| 1.3 输入与请求 | ✅ 指针按表面分流；`Move` / `Resize` / `ToggleMaximize` / `Minimize` / `Close` / `WindowMenu` 已映射；⚠️ 拖动 / 缩放尚未做系统级注入实拍 | 代码 + `client_chrome` 单测；真机手测待补 |
| 1.4 回归 | ✅ 服务端装饰无第二标题栏（`ssd-after-csd.png`）；✅ 最大化去边线（`csd-max.png`）；✅ 分数缩放走 viewporter（tp-a2b，1.5× 无头） | KDE 对照；GNOME/weston 归 M5 |

**风险**：subcompositor 缺失、与现有滚动内容子表面共存、分数缩放取整、输入 serial 选择。

### M2 · 窗口状态 API（tp-a3，P0-②）✅

标题 / 最小尺寸 / 最大尺寸 / 最大化 / 全屏 / 最小化 的属性 + 事件；服务端装饰与 CSD 两条路径一致；Gallery 加「Window」页四个操作与状态读数。
验收：`window_state` 去重单测、Gallery 按钮请求单测、实拍默认态 / 最大化（App 请求路径）/ 全屏。

### M3 · 文本能力（P2）

1. ✅ 多行编辑框 `MetroTextEditor`：显式/软换行、纵向滚动、上下键视觉行、Home/End、
   鼠标点选/拖动、选区、IME 组合态、撤销、滚动条；Gallery `Editor` 页 + 实拍。
2. ✅ 只读文字 `MetroSelectableText`：换行/滚动/拖动选区/Shift 扩选/Ctrl+A/Ctrl+C
   （元素树发 `CopyRequested`，宿主落剪贴板）；Gallery Editor 页下半实拍。
3. ✅ 富文本片段（2026-12-02）：`SceneCommand::RichText` + `layout_rich_text` + `MetroRichTextBlock`；
   多 run 字号 / 字重 / 颜色 / 链接，链接下划线、点击动作、跨 run 换行与 `max_lines` 省略。
   斜体 / 删除线 / 背景高亮 / 行内代码 ✅（tp-c3b），跨 run 选区与链接键盘焦点 ✅（tp-c3c，缺省关）。
   ⚠️ 与 GTK/Qt 的像素对拍见 tp-c4：字形偏淡，根因是线性光混合，修复待定。

验收：单测 + 离屏快照 + 与 GTK/Qt 同字号同字体的像素对拍数字。

### M4 · 标准对接（P1）

剪贴板 ✅（文本五种 MIME / uri-list / 图片、主选区、选择事件；tp-b1b）、应用内 / 跨应用拖放 ✅
（图标 / Ask / 浮层，tp-b2b；Ether 侧图标合成待补）、`wp-cursor-shape-v1` ✅、单实例与 `xdg-activation` ✅、
portal ✅（取消 / 父窗口导出，tp-b6b）、通知客户端 ✅（tp-b7）。
每项单测 + 与一个 GTK 应用的实机转录（复制粘贴 / 拖放）。

### 剩余执行计划（2026-12-02）

| 顺序 | 项 | 交付 | 验收 | 状态 |
|---|---|---|---|---|
| 1 | b1 控件侧 | TextBox / PasswordBox 的 Ctrl+C/X/V、Shift+Insert；元素树剪贴板动作；`TreeHost` 拦截写入 | 单测 + Gallery 实机复制粘贴 | ✅ 2026-12-02（实机手测待补） |
| 2 | b1 主选区 | `zwp_primary_selection_v1` 读写、选中即写、中键粘贴 | 与 GTK 应用互转 | ✅ 2026-12-02（图片 / uri-list 待补） |
| 3 | b2 拖放 | 应用内 + 跨应用 `wl_data_device`、拖拽光标 | 与 GTK 应用互拖 | ✅ 2026-12-02（应用内协议闭环；外部文件管理器实拖待补） |
| 4 | b5 生命周期 | 单实例、D-Bus 激活、打开文件、`xdg-activation` | 双开同一应用 / 文件关联 | ✅ 2026-12-02（双开与 gdbus Activate 实跑） |
| 5 | a7 跨桌面门 | mutter / KWin / weston / sway 脚本 + 截图 + 帧耗时 | 四合成器各一次 | ✅ 2026-12-03（mutter 无无头截图通道；a8 实机补验另有 3 项 ❌） |
| 6 | P3 发布 | 公共面冻结、Sokuou 钉版本、MSRV、第三方模板、`kanesumi-runtime` | 仓外新项目三 DE 跑起来 | ⚠️ d1 / d2 / d3 / d4 已交；d3 模板三 DE 通过，但 crate 未上架、冻结清单未清零 |

### M5 · 跨桌面门与发布

`tp-a7`：KWin / mutter / weston / sway 的无头或嵌套跑法、`scripts/cross_de_gate.*`、帧耗时对照。
P3：逐 crate 冻结公共面、Sokuou 钉版本、MSRV、第三方模板 + 入门文档、`kanesumi-runtime` 配方。
出口：仓外新项目只靠已发布 crate 在三个 DE 上跑起来。

## 估时（单人全职）

| 里程碑 | 估时 |
|---|---|
| M1 | 4–6 天 |
| M2 | 2–3 天 |
| M3 | 4–6 天 |
| M4 | 6–8 天 |
| M5 | 4–6 天 |
| **合计** | **3–4 周**，不含跨 DE 实机翻车返工 |

## 每步规矩

- 只在 Kanesumi 仓改；Ether 只抬子模块指针与记 STATE。
- 每步：`cargo test`（相关包）→ `api_surface` → `clippy`，界面改动亲自看图。
- 临时值登记 `CANON_VS_TEMPORARY.md`；默认行为变化必须有用户裁定。
- 同一错误三次修不好：停手写报告。

## 当前切片（1.1）

- 解析 `KANESUMI_CSD`；记录 configure 的装饰模式；用纯函数算「窗口几何 − 外框 = 内容尺寸」。
- 不改默认外观：`auto` 下是否启用仍由合成器 configure 决定，1.1 只记录、不绘制。
