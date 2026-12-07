# STATE · Kanesumi 2026-12-07

> 交接快照。取最新一份；上一份是 `STATE_KANESUMI_2026-12-06.md`。
> 今日全部合入已推送：Kanesumi `d90f7c6`、Ether `ceb74f47`（子模块指针指向 Kanesumi `d90f7c6`）。

## 一、今日合入

| 卡 | 合入 | 验收（调度者复跑） |
|---|---|---|
| rv-1 | `ba0883a` | harness 336、controls exit 0、clippy 163；三处缺陷各有新单测（标题栏配对 / 不透明区内收 / 主题名与缓存） |
| （跨卡修复） | `63071a5` | controls 陈旧断言：ic-1a 后 `Play` 自带图生效，旧「退化为纯文字」断言让 `main` 常红 |
| pf-4 | `b6eccc5` | element / harness / gallery 全过；`gate.sh pf-4` exit 0：nav scene p99 **151.37 → 0.23 ms**，13 页截图逐字节一致；真机未判 |
| pf-5 | `17c819d` + `148358f` | harness 331、gallery、`summarize --self-test` 全过；`--judge` headless 3 ✅ / 11 ❌、退出码与表一致；api_surface 快照补 `GpuSampleQueue` |
| dg-6 | `d90f7c6` | gallery 120+36、element 177、api_surface、clippy 163；home / image / media / wide-nav 截图已亲看 |

- **dg-6 内容**：目录加 Media（Image 页四例：本地文件 / 按渲染尺寸解码 / Stretch 四值 / NineGrid），
  PersonPicture 迁入 Media；侧栏顶部 What's New / All controls + 分隔线；首页 250 px 元素树横幅 +
  New / Updated / Preview 三段；首页页头 24 pt。框架层新增 `Image.nine_grid`（`NineGrid` 四边）。
- **Cross-card 修复**：`63071a5`（controls 断言）、`148358f`（api_surface 快照）都不是工人自述能覆盖的，
  是合并后门才暴露的。

## 二、XCG 1.1.1.0 对照（更正 12-06 记录）

按裁定 §4 用同版本源码核对（`docs/research/xcg_1.1.1.0/`，源 `WinUI-Gallery dcab2d0`，
`Package.appxmanifest` 标注 `Version="1.1.1.0"`）：

- 1.1.1.0 实际是 **13 个分类**（Menus and Toolbars / Collections / Date and Time / Basic Input /
  Status and Info / Dialogs and Flyouts / Scrolling / Layout / Navigation / Media / Styles / Text /
  Motion），侧栏按组标题字母序，What's New / All controls 置顶 + 分隔线，Settings 在 footer。
- 12-06 §八 记的「Commanding / Collections / Data Input / Indicators / Layout controls / Navigation /
  Rich Content / Styles / Text controls」在仓史零命中；**首页有 250 px 视差横幅**，不是「无横幅」。
- dg-6 按更正后的表落地；横幅取元素树拼贴（A 案），位图方案待裁。

## 三、发现与遗留

1. **`Rect::new` 闸门基线红**：全 `kanesumi-gallery/src` 19 处 —— `demo.rs` 7（dg-3b 明确保留给
   `hc_pages` 与非 Linux smoke）、`drive.rs` 1（兜底）、`shell.rs` 11（1 处生产布局 + 10 处测试）。
   0.2.0 判据 C 写的是 `rg = 0`，dg-6 新增 0。要么清理生产那几处并把判据收窄到「页面 + 测试除外」，
   要么保留判据另立清理卡；改判据要用户点头。
2. **Sound 页**（Media 组，基准 3 例、scope=in）未做：需要音频栈，本仓没有。待裁定移出 0.2.0
   或另立音频卡；dg-6 只在 Media 里建了 Image / PersonPicture。
3. **静置 CPU 判读**：pf-5 改为线程 schedstat 纳秒和（不再被 USER_HZ=100 的 0.1% 量化放大），
   headless 实测 0.113%，仍超 pf-1 的 0.1% —— 地板来自 harness `IDLE_MAX = 50 ms`。
   是放宽判据（推荐 ≤ 1 tick 算 0）还是动唤醒上限，待裁。
4. **真机判门未跑**：pf-4 的 `p99 ≤ 4 ms`、pf-5 的 GPU 行、13 次首帧 ≤ 8.3 ms 都只能在真会话判；
   本机（t14p，KDE Wayland）可跑，但会全屏抢焦点约 40 s，等用户点头。
5. **0.2.0 的 A 项（78 页全覆盖）仍差库控件**：目录 65 个控件里 7 个没有独立页
   （`dropdown-menu` / `frame` / `scroll-view` / `text-block` / `title-bar` / `surface` /
   `candidate-window`），另有基准表里的页依赖 GAP §五 `dn-*` 的库控件。进度真源仍是
   `docs/elegance/GALLERY_GAP_2026-12-04.md` §十。
6. **12-06 §六 的七项待裁全部仍挂着**（V34 / V39–V41 / V44–V45 / 弹层池化 / 七枚弱图标 /
   目录图标语义 / 卡片尺寸 T86），未动。

## 四、下一批候选（未派）

1. **真机判门**（pf-4 / pf-5），需要用户许可占用当前会话。
2. **V45（PersonPicture 角标右上并出圆）** 单开 dc 卡，影响所有宿主；随后 V41 → V39/V40 → V34。
3. **0.2.0 页覆盖**：按 GAP §五 `dn-*` 排库控件缺口，或先把 7 个无页控件补页。
4. **`Rect::new` 判据收窄 / 清理**（见 §三-1）。

## 五、清理

- 已删工作树 `~/kt/{pf-4,pf-5,rv-1,dg-6}` 与 `oc/*` 分支（均已合入）。
- 已删构建目录 `~/kt/targets/{pf-4,pf-5,rv-1,dg-6,main-gate}`；磁盘 110 G 可用。
- `ad.py status --all` 无 running；本轮工人均只提交未推送（守规）。
