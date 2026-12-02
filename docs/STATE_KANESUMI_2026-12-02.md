# Kanesumi 第三方可用化 · 状态（2026-12-02）

> 上位：`docs/THIRD_PARTY_PLAN.md`（P0–P3）、`docs/ROADMAP_ACTIVE_2026-12-01.md`（M1–M5 与剩余计划）。
> 本文只记「今天把哪些判据变成了事实」，细则见各任务报告 `docs/third_party/reports/`。

## 一、总判据

| 档 | 含义 | 现状 |
|---|---|---|
| A · Ether 内可用 | 控件 + 构图 + 动画 + 单行文本 | 基本达成 |
| B · 第三方单机可用 | A + P0 脱离 Ether + P1 标准对接 + P2 多行文本 | **未达成** |
| C · 可发布 | B + 跨桌面门 + P3 发布工程 | **未达成** |

## 二、今日合入（均在 `origin/main`）

| 提交 | 内容 | 证据 / 边界 |
|---|---|---|
| `4b4bbfa` | 语义光标：`CursorKind`、Gallery 内容区 I 形光标 | 已合入；CSD 边线映射与实机截图见 `8c44951` |
| `9293519` | 系统剪贴板协议端：`wl_data_device` 文本双向读写、App 钩子 | 实机 `wl-copy` / `wl-paste` 与 Gallery 双向验证 |
| `b3cc3de` + `ad9b8d0` | 富文本：`SceneCommand::RichText`、`layout_rich_text`、`MetroRichTextBlock`、三渲染后端 | CPU 出图并看图；GPU v1 / CanvasV2 只到编译 |
| `11e3e82` | 系统通知客户端：发 / 关 / 能力 / 动作与关闭信号筛选 | Plasma 真机走通 Shown → Close → ClosedByCall |
| `0b3abf6` | 门户文件选择 / 保存 / 打开 URI | 单测与假后端；真机弹窗未跑；取消与父窗口导出未接 |
| `d3a28c3` | 文本框剪贴板：Ctrl+C/X/V、Shift+Insert、密码框禁复制 | 控件 + 宿主端到端用例 |

## 三、门（本轮实测）

| 命令 | 结果 |
|---|---|
| `cargo test -p kanesumi-canvas --lib` | 143 passed |
| `cargo test -p kanesumi-render --lib` | 55 passed |
| `cargo test -p kanesumi-controls --lib` | 1072 passed |
| `cargo test -p kanesumi-element --lib` | 146 passed |
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 274 passed / 1 failed（既有 `font_mmap`） |
| `cargo test -p kanesumi-platform --lib` | 49 passed / 1 ignored（集成测试串行 15 passed） |
| `cargo test -p kanesumi-gallery --lib` | 49 passed |
| `cargo test -p kanesumi-element --test api_surface` | 1 passed |
| `cargo clippy`（本轮改动的 crate，`--all-targets`） | 本次新增行无告警 |

视觉证据：富文本 `~/.local/state/kanesumi-rich-text.png`；通知真机事件见 `reports/tp-b7.md`。

## 四、P0–P3 现状

- **P0 脱离 Ether**：a0/a1/a2/a3/a4/a5/a6 已合入；b3 光标已合入。剩 a2 的拖动 / 缩放系统级注入
  实拍、GNOME/weston 实机、分数缩放取整；a7 跨桌面门未开工。
- **P1 标准对接**：b0/b3/b4/b8/b9 完成；b1 文本剪贴板与主选区完成（2026-12-02），图片 / `text/uri-list` 未做；b2 拖放完成（应用内协议闭环，外部实拖待补）；b5 生命周期完成（单实例 / D-Bus 激活 / 打开文件 / xdg-activation）；
  b6 门户文件选择 / 打开 URI 完成（取消、父窗口导出、真机弹窗待补）；b7 通知完成；b2 拖放、b5 生命周期未做。
- **P2 文本**：多行编辑、只读可选文字、富文本展示完成；斜体 / 删除线 / 高亮 / 行内代码、跨 run 选区、
  与 GTK/Qt 的像素对拍、c4 栅格化调研未做。
- **P3 发布**：未开工（14 crate 仍 0.1.0、无 MSRV、Sokuou 为未钉 git 依赖、无 runtime 包 / 模板）。

## 五、剩余计划（顺序）

1. ~~b1 主选区~~：✅ 2026-12-02（`zwp_primary_selection_v1` 读写、选中即写、中键粘贴；
   与 `wl-copy`/`wl-paste --primary` 双向实跑）。图片 / `text/uri-list` 另列。
2. ~~b2 拖放~~：✅ 2026-12-02（`wl_data_device` 源/目标、4 px 阈值、`DragEnter/Over/Drop` +
   `DropData`；Gallery 应用内经协议拖放实跑）。外部文件管理器实拖、拖动图标、`ask` 动作待补。
3. ~~b5 生命周期~~：✅ 2026-12-02（双开同 app_id 第二实例退出 0、首实例收 Open；
   `gdbus ... Activate` 实跑；`XDG_ACTIVATION_TOKEN` 首帧后提交）。
4. a7 跨桌面门：mutter / KWin / weston / sway 脚本 + 截图 + 帧耗时。
5. P3 发布：公共面冻结、Sokuou 钉版本、MSRV、模板、`kanesumi-runtime`。

## 六、已知缺口与风险

- 门户交互请求在平台服务线程上阻塞，文件选择期间其他平台请求排队；`cancel(id)` 未接。
- 剪贴板写出只有 `text/plain;charset=utf-8`；`UTF8_STRING` / `text/plain` 兼容、图片、uri-list 未做。
- 富文本下划线几何为临时值（`CANON_VS_TEMPORARY` T32）；斜体等未做。
- `settings_store` 集成测试并行时会被环境变量串行锁毒化，串行即全绿（既有问题）。
- 本轮未使用 t14p / e495 真机；跨桌面门与部分实机验收仍欠。

## 七、环境

- Arch Linux / rustc 1.95.0 / cargo 1.95.0；Plasma 会话（`org.freedesktop.Notifications` 为 plasmashell）。
- Ether 主仓指针：`d3a28c3`（Ether `c7e95aef`）。
