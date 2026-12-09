# STATE · Kanesumi 2026-12-09

> 交接快照。上一份 `STATE_KANESUMI_2026-12-08.md`。今天一个会话做完四件事：性能收口、
> 品牌图标、Gallery 对齐审计、0.2.0 上架（crates.io + draft release）。

## 一、今天的提交（`main`，已推 `origin`）

| 提交 | 内容 |
|---|---|
| `bddbaa2` | `perf(element)`：`PaintCtx::damage` 让控件声明本帧重画范围；侧栏行内悬停 20.56 % → 0.3 % |
| `9c2ad25` | `perf(harness)`：`App::idle_poll` 事件驱动空闲 + 全局菜单点击唤醒；静置 CPU 0.128 % → 0.01 % |
| `2b09547` | `fix(branding)`：品牌标识加白色纯色背板（T95），暗色任务栏 / 深色 README 上可辨 |
| `aa1af5c` | `fix(gallery)`：例卡铺纸色底、选项列改灰底 + 淡描边，与真机一致（影响全部 77 页观感） |
| `c35257c` | `fix(gallery)`：What's New 按真机 `IsNew` 11 项重标；卡片图标去重；更正错误注释 |

## 二、性能（release，120 Hz，`scripts/perf/gate.sh`）

| # | 指标 | 12-08 | 今天 | 目标 |
|---:|---|---:|---:|---:|
| 1 | 滚动 CPU p99 | 0.55 ms | 0.65 ms | ≤ 4 ms |
| 3 | 导航 CPU p99 | 2.75 ms | 1.16 ms | ≤ 4 ms |
| 10 | 悬停 `dmg_pct` 中位数 | 2.24 %（12-08 基线） / 20.56 %（12-09 改动前） | **2.63 %** | < 10 % |
| 11 | 点侧栏 → 新页首帧 | 2.99 ms | 4.25 ms | ≤ 8.3 ms |
| 13 | 静置 10 s 出帧 | 0 | 0 | 0 |
| 14 | 静置 10 s CPU | 0.20 % | **0.01 %** | ≤ 0.1 % |

- **仍未过门的两项都是 GPU p99**：悬停 4.07 ms、导航转场 8.63 ms（阈值 4.0）。成因已定位：
  导航段每帧要重画整块内容（79 % 损伤、1337 条场景命令，`all-controls` 这类 78 卡页），
  与 12-08 的 3.23 ms 差异里还夹着同机噪声（同一场景 12-09 两次跑分别 9.5 / 8.6，唯 rest 相近）。
  p50 3.87 ms、漏帧率 0 %；真要压下去得给切页转场做「离屏纹理 + 缩放上屏」，属新卡。
- 详细数字：`~/.local/state/kanesumi/perf/2026-12-09-2026-12-09-pf7/summary.md`。

## 三、审计（`docs/elegance/reports/audit-2026-12-09.md`）

- 大件几何全部对上：横幅 250 / 页边距 24 / 卡 345×140 / 间距 20 / 列数 2-2-1 / 侧栏 320-48 /
  页头带 88 / 标题 24-32 / 右栏 280-20；截图像素反算核对。
- 已修 5 项（上表），登记 8 项未对齐；最影响观感的一条是「例卡与选项列底互换」，已修。
- 覆盖：基准页 57 / 79、目录 77 项全有真实页、示例标记 208（基准 216）。
- 仍未确证的一条：真机 1.1.1.0 的**逐页示例数**没有落盘采样，只能拿 1.2.26 基准近似。

## 四、发布（0.2.0）

- crates.io：11 个 crate 按依赖序上传，版本 0.2.0，`kanesumi-gallery` 不进包；
  记录写进 `docs/RELEASE_0.2.0.md` §五。
- GitHub：`v0.2.0` 标签是 12-08 的 `46ae8ac`；今天的 **draft release** 建在同一标签上，
  正文写明「crates.io 0.2.0 的源码提交是 `<今天 HEAD>`，与 12-08 标签相差 5 个提交」。
  **要不要把标签移到今天 HEAD，需要用户裁定**（不得自行移动已推送标签）。
- 已知缺口照 `RELEASE_0.2.0.md` §二 的 A / B 条列写，不用「已对齐」措辞。

## 五、下一步（按优先级）

1. **GPU 转场**：切页转场改「离屏纹理 + 缩放上屏」，把导航 GPU p99 从 8.6 压到 4 ms 以内；
   顺带把 1337 条场景命令的整页重画变成一次采样。
2. **页头文档链接**（审计 §四-1）：37 页现在没有任何文档链接，真机在页头给两条。
3. **补 22 页**：CommandBar（`dn-1b` 计划内）→ ListBox / RadioButton / ToolTip / ScrollViewer →
   DatePicker / TimePicker / FlipView / PullToRefresh / RichEditBox；动效四页另立域。
4. **源码条等宽字**（审计 §四-3）：`typography` 加 mono 令牌 + 字体族回落。
5. **右栏 7 条数据**（审计 §四-2）：需要真机文档 URI，不能编。

## 收尾：0.2.1 与 Android 首轮

- 0.2.1 已发：11 个 crate 全部上架、标签 `v0.2.1` 已推、AUR `kanesumi-runtime` 升 `0.2.1-1`
  （归档 `sha256=32b96be7…f515`，`makepkg -o` 验过）。记录见 `docs/RELEASE_0.2.1.md`。
- `kanesumi-gallery-bin` 仍停 0.2.0：0.2.1 无 Release 资产可指，等下次正式 Release。
- Android 扇区（`Kanesumi-sec-a`，`84f9c9a`）：`MetroSwitch` On 态滑块改恒白；新增 `MetroExpander`
  与 `MetroInfoBar`（后者按 WinUI 2 `InfoBar_themeresources_v1.xaml` 的淡底取值重写，第一版满色色带
  已废）。Pixel_8 模拟器（1080×2400@420dpi）浅 / 暗两套截图验收，`assemble apiCheck` 通过。
