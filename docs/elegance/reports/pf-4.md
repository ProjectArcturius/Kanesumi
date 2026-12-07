# pf-4 · 导航新页首帧（交付）

上位：`docs/elegance/reports/pf-real-1206.md`（12-06 真机判门）。分支 `oc/pf-4`，前置无（pf-1~3 已合入）。
用户裁定 2026-12-06：一律 release 量与判；性能做到极致。

## 一、结论

1. **导航首帧的 scene 段基本清零**（headless，同机同闸门 `gate.sh`）：
   nav 段 scene p50/p99/max **6.37 / 151.37 / 164.08 → 0.17 / 0.23 / 0.23 ms**。
   13 次导航首帧的 scene 从 0.77~164.08 ms 降到 **0.11~0.23 ms**。
2. **定性推翻了两处猜测，两处都对上了实测**：
   - **paint 不是文字**：76~99% 的单节点耗时是 `SymbolIcon`——`Symbol` 首次绘制要查
     freedesktop 主题，`hicolor` 的 `Directories` 有 **649 个子目录**，一次「主题里没有」的
     miss 要 stat ~2600 次，实测 **25~49.5 ms/枚**（`icon_trace` 原始行见 §三）。
   - **arrange 不是整树重排**：是**新页文字的首排**。`Label` / `SummaryText` 的量测走
     `layout_with_spacing_weighted`，换行逐折行点量前缀（O(n²) 次塑形），冷缓存一段 30 字
     说明 **1.1~1.5 ms**；一页 12 张卡就是 7 ms 量级（§三 的 arrange 表）。
     排布遍历本身实测 **≈0.1 ms**（改后同一棵树、同一组 arrange 调用）。
3. **改法两件，各自对上表里的一项**：
   - 图标：`kanesumi-platform` 加**主题目录索引**（一次 readdir 换掉每次查找的数百次 stat），
     并把 `theme()` 的主题名解析结果缓存（原实现每次查找都读一遍 `kdeglobals`）；
     Gallery 在**首帧后**起后台线程把目录卡 / 分类 / 侧栏用到的图标按真实缩放预热。
   - 文字：Gallery 用**与控件逐字相同的实参**（同一函数、同一宽度来源）先把卡片与页头文字
     排一遍，塑形缓存热了之后真实首帧同一调用 **1.4 ms → 0.02 ms**（实测 100×）。
4. **视觉终态不变**：13 个分类页在 1536×960 @2x 下离屏 CPU 光栅（20 帧稳态）改前 / 改后
   **sha256 全部相同**（§六 给 13 个哈希）。
5. **真机未跑**：本机全程 headless（sway + GL llvmpipe 软件路径），judge 由调度者在 t14p 做。
   headless 的 `submit` 恒在 17~24 ms（软件光栅），13 次首帧 total 仍 >8.3 ms **完全由它造成**，
   与 scene 无关；真机 12-06 的 submit 是 ≤2.4 ms。

## 二、环境与口径

- 机器：Intel Core Ultra 5 225H（Arrow Lake iGPU），Arch Linux，14 核 / 30 GiB。
- 合成器：`gate.sh --headless` 的隔离 sway，3072×1920 @ scale 2；客户端回落 **GL llvmpipe**。
- 全流程 release；改前与改后**同一台机器、同一闸门、同一驱动段**（`scroll,hover,nav,popup`）。
- 改前基线：`main` = `2c6207c`，`bash scripts/perf/gate.sh pf-4-before --headless`
  → `~/.local/state/kanesumi/perf/2026-12-07-pf-4-before/`。
- 改后：`bash scripts/perf/gate.sh pf-4 --headless`
  → `~/.local/state/kanesumi/perf/2026-12-07-pf-4/`（另有 `pf-4-rep` 复跑一次看方差）。
- 逐节点定性：`pf-4-before-trace` / `pf-4-trace2`（改前代码 + 只加诊断），
  `pf-4-trace`（改后）。三份原始日志都在同目录，报告里每个数字都标了取自哪一份。
- **导航段的口径要点**：入场转场是**图层动画**（合成器推进，动画期间树不重画、不量测，
  参 `kanesumi-element/src/transitions.rs` 文件头），所以「点侧栏 → 新页首帧」在 frames 日志里
  就是**一次点击一帧**；nav 段 14 帧 = 13 次点击 + 1 次返回。scene 的 p99 因此≈最大值。

## 三、第 1 步：慢节点表（改前）

### 3.1 paint：全部是 `SymbolIcon`（`pf-4-before-trace`，逐节点 ≥1 ms）

| # | 页 | scene_paint | 慢节点 | 矩形 | ms | 性质 |
|---:|---|---:|---|---|---:|---|
| 1 | basic-input | 147.49 | SymbolIcon | 1076,351 32×32 | 37.39 | 图标 |
| | | | SymbolIcon | 412,567 32×32 | 36.82 | 图标 |
| | | | SymbolIcon | 1076,243 32×32 | 30.25 | 图标 |
| | | | SymbolIcon | 744,351 32×32 | 26.70 | 图标 |
| | | | SymbolIcon | 412,351 32×32 | 14.85 | 图标 |
| 3 | date-time | 25.18 | SymbolIcon | 412,243 32×32 | 24.91 | 图标 |
| 4 | dialogs-flyouts | 45.59 | SymbolIcon | 412,243 32×32 | 30.44 | 图标 |
| | | | SymbolIcon | 412,243 32×32 | 24.91 | 图标 |
| | | | SymbolIcon | 1076,243 32×32 | 14.68 | 图标 |
| 5 | layout | 61.45 | SymbolIcon | 412,243 32×32 | 30.75 | 图标 |
| | | | SymbolIcon | 1076,243 32×32 | 30.52 | 图标 |
| | | | SymbolIcon | 1076,243 32×32 | 14.68 | 图标 |
| 7 | motion | 24.89 | SymbolIcon | 744,243 32×32 | 12.65 | 图标 |
| | | | SymbolIcon | 1076,243 32×32 | 11.91 | 图标 |

节点路径（`paint_trace` 的 `path=`）：`/Stack[0]/GridView[4]/ListViewItem[n]/Stack[0]/Border[0]/Stack[0]/?[0]`
——即**分类页目录卡左上角那枚 32pt 图标**。没有文字节点 ≥1 ms，没有容器 ≥1 ms。

`icon_trace` 归因（同一份日志的 66 行里取 5 条最慢）：

```
symbol=CalendarDay px=16 prefer_bundle=false source=bundle ok=true ms=49.53
symbol=FontColor   px=16 ...                  source=bundle ok=true ms=40.71
symbol=CalendarDay px=32 ...                  source=bundle ok=true ms=37.68
symbol=FontColor   px=32 ...                  source=bundle ok=true ms=37.41
symbol=TwoPage     px=64 ...                  source=bundle ok=true ms=37.38
```

读法：`source=bundle` 表示**主题查找 miss 之后**才落到自带图——这 25~49 ms 花在
「主题里没有，于是把 649 个子目录 × base × 2 扩展名逐个 stat」上，与光栅化无关。
`prefer_bundle=false` 是因为外壳 `platform.rs` 按外观包把图标来源设成 `HostTheme`
（覆盖了 Gallery 自己的 `Bundled` 钉法）；**这一条本轮不动**（见 §八-3）。

### 3.2 arrange：全部是新页文字的首排（`pf-4-trace2`，逐节点 ≥0.15 ms）

| 页 | scene_arrange | 慢节点 | 类型 | sum ms | n | 占总 arrange |
|---|---:|---|---|---:|---:|---:|
| basic-input | 14.92 | SummaryText | 文字（卡片说明） | 11.74 | 12 | 79% |
| | | Stack | 容器 | 1.81 | 1 | 12% |
| collections | 6.08 | SummaryText | 文字 | 5.41 | 7 | 89% |
| date-time | 1.27 | SummaryText | 文字 | 0.91 | 2 | 72% |
| dialogs-flyouts | 7.36 | SummaryText | 文字 | 6.76 | 3 | 92% |
| | | Label | 文字（区段标题） | 4.69 | 1 | — |
| layout | 2.37 | SummaryText | 文字 | 1.82 | 3 | — |
| | | Label | 文字 | 4.69 | 1 | — |
| motion | 5.76 | SummaryText | 文字 | 5.13 | 3 | 89% |
| navigation | 9.78 | SummaryText | 文字 | 8.93 | 6 | 91% |

（该次运行自身比 §五 的基线慢（basic-input arrange 14.92 vs 7.37），是同一份代码在不同
时段的抖动；本表只用来看**归因比例**，绝对数以 §五 的官方闸门为准。）

**「是否整树重排」的答案**：不是。三条证据：

1. 排布耗时的**大头是文字量测**，随「本页卡片数 × 说明长度」变（basic-input 12 张卡 →
   11.74 ms；scrolling 2 张卡 → 0.87 ms），而整树结构（外壳 + 一个页）每次都一样——若是整树
   重排，各页应该近似常数。
2. 改后预热命中同一棵树、同一组 arrange 调用（141 次），arrange 只剩 **0.11 ms**，
   即「遍历 + 几何」本身 ≈0.1 ms；改前的 7.37 ms 里 ≥7 ms 是文字塑形。
3. `arrange_node` 在「矩形没变且没排布失效」时**直接返回、不下钻**（`tree.rs` 的
   `arrange_node_inner` 开头），所以旧页 / 外壳不会跟着新页重排；`MetroFrame` 导航时
   旧页是 `clear_children` 移除的，树里只剩新页。真正随页面增长的是**新页自己的首次量测**。

## 四、改法（每一条对应表里的一项）

| 表里的大头 | 改法 | 代码 |
|---|---|---|
| 25~49.5 ms/枚的主题 miss 扫描 | 主题目录索引：一次 readdir 建「图标基名 → (子目录, base, 扩展名)」表，查找退化为哈希 + 少量 `is_file`；索引不完整（有目录读不了）时 miss 退回原 stat 路径 | `kanesumi-platform/src/icons/lookup.rs:133`（`DirIndex`）、`:192`（`lookup_icon_indexed`）、`:338`（`lookup_in_theme`） |
| 每次查找重读 `kdeglobals` 解析主题名 | 主题名解析结果进缓存，`set_theme` / 目录 mtime 代际变化时失效 | `kanesumi-platform/src/icons/mod.rs:56`、`:211` |
| 首帧现查现光栅图标 | 首帧后起后台线程，按**真实表面缩放**把目录卡 / 分类 / 侧栏的 Symbol 预热（缩放变化再补一次） | `kanesumi-gallery/src/prefetch.rs:49`（`spawn_icons`）、`shell.rs:492`（`start_prefetch`） |
| 1.1~1.5 ms/段的冷排版（O(n²) 前缀塑形） | 同一组实参先排一遍：卡片标题 / 说明（定宽，与窗口无关）+ 页头标题 / 说明（按布局后的内容宽；宽度变化且上一次跑完后补一次） | `kanesumi-gallery/src/cards.rs:180`、`page.rs:362`、`prefetch.rs:27` |
| 卡片文字列宽度必须与预热同源 | 抽出 `text_width`（含徽标宽度）/ `category_text_width`，卡片与预热共用 | `kanesumi-gallery/src/cards.rs:150`、`:166` |

为什么**没有**动图标来源（`Bundled` / `HostTheme` 的优先序）：把 `Bundled` 提回优先会换成
自带 SVG，**像素会变**（违反「不改视觉终态」）。本轮只降成本，不改取图顺序，
§六 的逐像素一致可证。

为什么**没有**做「首帧先出已就绪部分、其余按帧分批」：入场转场是图层动画，图的正是**首帧那一份
内容**；分批会让转场期间少画内容，属于「转场期间观感变化」，本轮不取。

## 五、改前 / 改后数字（同机同闸门）

### 5.1 导航段（`gate.sh` 汇总行，60 Hz 软件路径）

| 段 | 帧数 | total p50/p95/p99/max | scene p50/p95/p99/max | cpu p99 |
|---|---:|---|---|---:|
| 改前 nav | 14 | 37.86/132.40/183.89/196.76 | **6.37/100.52/151.37/164.08** | 176.03 |
| 改后 nav | 14 | 32.03/32.61/32.85/32.91 | **0.17/0.23/0.23/0.23** | 24.76 |
| 改后 nav（复跑） | 14 | 31.73/32.39/32.44/32.45 | 0.14/0.18/0.21/0.22 | 24.77 |

改后 nav 的 cpu p99 24.76 ms = **submit 23.98（llvmpipe 软件光栅）+ scene 0.23 + encode 1.82**；
真机 12-06 的 submit 是 ≤2.4 ms，scene 与 encode 才是本轮动到的两项。

### 5.2 13 次「点侧栏 → 新页首帧」逐页（scene 段，ms）

| # | 目标页 | 改前 scene | 改后 scene | 改前 arrange | 改后 arrange | 改前 paint | 改后 paint |
|---:|---|---:|---:|---:|---:|---:|---:|
| 1 | basic-input | 164.08 | **0.20** | 7.37 | 0.11 | 156.50 | 0.04 |
| 2 | collections | 4.01 | **0.23** | 3.00 | 0.12 | 0.97 | 0.05 |
| 3 | date-time | 25.26 | **0.18** | 1.04 | 0.07 | 24.19 | 0.04 |
| 4 | dialogs-flyouts | 39.52 | **0.12** | 1.70 | 0.06 | 37.79 | 0.03 |
| 5 | layout | 66.29 | **0.11** | 1.91 | 0.06 | 64.34 | 0.03 |
| 6 | menus-toolbars | 3.33 | **0.22** | 3.25 | 0.11 | 0.04 | 0.05 |
| 7 | motion | 33.61 | **0.18** | 2.28 | 0.09 | 31.28 | 0.04 |
| 8 | navigation | 9.10 | **0.23** | 3.83 | 0.12 | 5.22 | 0.05 |
| 9 | scrolling | 0.77 | **0.15** | 0.73 | 0.07 | 0.02 | 0.04 |
| 10 | status-info | 5.84 | **0.12** | 1.21 | 0.06 | 4.59 | 0.03 |
| 11 | styles | 1.53 | **0.16** | 1.14 | 0.08 | 0.37 | 0.04 |
| 12 | text | 4.33 | **0.16** | 2.96 | 0.08 | 1.33 | 0.04 |
| 13 | kanesumi | 6.89 | **0.21** | 2.09 | 0.10 | 4.61 | 0.05 |

`measure` 改前改后都是 0.00（页的新子树是在 arrange 阶段被 `measure_child` 量到的，
所以「量测成本」体现在 arrange 里；参 §三-2）。

### 5.3 图标查找本身（`icon_trace`，进程内全部缓存 miss）

| | 次数 | 合计 ms | p50 | max |
|---|---:|---:|---:|---:|
| 改前（`pf-4-before-trace`） | 66 | **619.9** | 0.35 | **49.53** |
| 改后（`pf-4-trace`） | 96 | **12.8** | 0.06 | 5.96（首次建索引那一次） |

预热后的导航帧里，图标只剩「缩放正确的那一档」在页首帧现取（改后 `pf-4` 首帧 paint 0.02~0.05 ms）。

### 5.4 其余三段（没有回归）

| 段 | 改前 scene p99 | 改后 scene p99 | 说明 |
|---|---:|---:|---|
| scroll | 0.14 | 0.15 | 持平 |
| hover | 0.05 | 0.05 | 持平 |
| popup | 1.32 | 1.31 | 持平 |

scroll 的 `submit` p99 在三次改后跑里是 32.08 / 31.52 / 17.86，改前两次是 19.98 / 17.86——
属 llvmpipe 软件路径抖动（同一份代码复跑能回到 17.86），不是本轮改动带来的趋势。

## 六、13 页截图逐像素比对

测法：**离屏 CPU 光栅**（`cargo run --release -p kanesumi-gallery --example offscreen_pages`），
1536×960 逻辑 @2x（产物 3072×1920），每页 20 帧（转场 / 动画已到稳态），
主题固定 `light`（理由同 pf-3 §四：Gallery 自持暗色与外壳推送不一致的既有问题，与本卡无关）。
改前用 `main`（`2c6207c`）；改后用本分支，同一条命令。

```bash
KANESUMI_SNAPSHOT_DIR=.oc/out/pf-4/{before,after} KANESUMI_SNAPSHOT_SCALES=2 \
KANESUMI_SNAPSHOT_THEMES=light KANESUMI_SNAPSHOT_SIZE=1536x960 \
KANESUMI_SNAPSHOT_PAGES=basic-input,collections,date-time,dialogs-flyouts,layout,menus-toolbars,motion,navigation,scrolling,status-info,styles,text,kanesumi \
cargo run --release -p kanesumi-gallery --example offscreen_pages
```

| 页 | sha256（改前 = 改后） |
|---|---|
| basic-input | `c3b43936ea65973ae5ec0add0363a99a0f71d18e005f150b00da1ab3d4dca5e5` |
| collections | `dc0931af610a46c82e6106f75af7cf8f03e859fd65c7e3cb5732a33306698c2a` |
| date-time | `07d81978b501ffcf58ba6b51f1cd2ead6795ac022ac27f3d3c92ebc3775b2f6e` |
| dialogs-flyouts | `5a3f688100ab68015307f97df9051c541f4e406e7b3ddaf0bcb6fbc8a609dfb9` |
| layout | `7e1911d6671b6b43d59398458d2b0f5010cdd9b7f0b11c2d66c96c27411cb8a0` |
| menus-toolbars | `5d5bd2504735a2adf5d3b1b9a6f5f631a96df4e5f1ec0d72321e63bf66a1f9dd` |
| motion | `4d3be4aa281af4fc6496d2b7fc4babf98345fcd240d99dc60d649ddbef2e2d7f` |
| navigation | `d38dd8d5c6f1a20e6a88d5b646cc7bc7566b6e28ffc9f438d0ff8a01f75cfeb7` |
| scrolling | `d87853812284a51adbc3e31311dfc3c8e86ac8cd9dbdd6c3ca5de24ca00533dc` |
| status-info | `42dbdc47ca969544dae3371d50172e6e87608bce233babeb20a12fc7d1f1941f` |
| styles | `099efa3785a2ce63f2f2923781c20871905b28f2c2920cf57b853e80383a21a9` |
| text | `c58f39766201400623fb897c3ef14ca5a3c062fa6a3a32444105322fa361dcda` |
| kanesumi | `489ff07182cf5033bec8a27e54802164a4f166f26cb4c8a945f9a2b7479d18db` |

**13/13 逐字节相同**：

```bash
(cd .oc/out/pf-4/before && sha256sum *.png) > /tmp/before.sha
(cd .oc/out/pf-4/after  && sha256sum *.png) > /tmp/after.sha
diff /tmp/before.sha /tmp/after.sha && echo IDENTICAL   # → IDENTICAL（无差异行）
```
PNG 未入库（本卡裁定：截图入库 ≤3 张，这里 0 张——逐像素判据是哈希，产物在
`.oc/out/pf-4/{before,after}/`，可用上面的命令复现）。

## 七、改动清单

| 文件 | 内容 |
|---|---|
| `kanesumi-platform/src/icons/lookup.rs` | `DirIndex`（目录索引）、`lookup_icon_indexed`（同语义索引查找）、`lookup_in_theme`（有完整索引走索引，否则 / 不完整时退回 stat）、`ThemeSource`（把两个 getter 打包，避免超参数告警）；3 个单测：夹具上索引 vs stat 逐字段一致、miss 返回 None、本机真实 `hicolor` 上再对拍一次。 |
| `kanesumi-platform/src/icons/mod.rs` | 索引缓存 `load_index`（建表在锁外）、主题名解析缓存 `resolved`（`set_theme` / mtime 代际变化失效）、`find_icon` 传 `ThemeSource`。 |
| `kanesumi-gallery/src/prefetch.rs` | 新增：`spawn_icons(scale)` / `spawn_text(engine, theme, content_width)`；线程失败只 warn（预热是优化，不是正确性）。 |
| `kanesumi-gallery/src/shell.rs` | `after_layout` 里 `start_prefetch`：按表面缩放预热图标（变化即补）、按内容宽预热文字（宽度变化且上一次跑完后补）；`TreeApp::prewarm` 仍只汇合首帧必需的侧栏图标。 |
| `kanesumi-gallery/src/cards.rs` | `text_width` / `category_text_width` 抽出（卡片与预热同源）、`prewarm_text`（卡片 + 分类标题）、单测「预热不改变排版结果」。 |
| `kanesumi-gallery/src/page.rs` | `prewarm_text`（13 个分类页的标题 / 说明，按内容宽）。 |
| `kanesumi-element/src/tree.rs` | `KANESUMI_LAYOUT_TRACE=<ms 门限>`：逐节点**自身**布局耗时（栈式扣子节点、`path` 级的 id / 类型 / 矩形 / total / child）；`paint_trace` 补 `t=`（Unix ms）与 `path=`。 |
| `kanesumi-controls/src/symbol.rs` | `KANESUMI_ICON_TRACE=1`：缓存 miss 的每次图标查找报 symbol / px / 来源 / 成败 / ms / `t=`。 |
| `scripts/perf/gate.sh` | 诊断开关按需透传（headless 用 `env -i`，外层环境变量不会自动进子进程）。 |

诊断开关**缺省全关**：关着时每节点多一次 `OnceLock` 读，不取时钟（与既有 `paint_trace` 同款）。

## 八、还没做的 / 没验证的

1. **真机未跑**（最重要）：本机是 headless + llvmpipe，`submit` 恒 17~24 ms，13 次首帧 total
   仍 >8.3 ms。真机判门要调度者在 t14p 用 `bash scripts/perf/gate.sh <标签>`（不带 `--headless`）。
   **推测**（未验证）：scene 0.1~0.3 + encode 0.3~1.9 + submit ≤2.4 → total 约 3~5 ms，
   13 次应全部 ≤8.3；nav 段 p99 是否 ≤4 取决于 encode+submit 的真机值。
2. **预热覆盖面的边界**：文字预热只覆盖「卡片文字（定宽）+ 按当前内容宽的页头标题 / 说明」。
   窗口换宽度后、预热线程跑完前就点进某页时，该页页头说明可能付一次冷排版（实测约 0.6 ms/段，
   真机量级）。卡片文字定宽，不受窗口影响。**未做**每次 resize 都重排全部页。
3. **图标来源优先序未动**（既有行为）：`kanesumi-harness/src/platform.rs` 的
   `set_icon_source(app.appearance().icon_source)` 在 `run()` 入口把 Gallery 自己钉的
   `Bundled` 改成 `HostTheme`（`AppearancePack::win10().icon_source`）。本轮**保留**该行为
   （改它会换图、像素会变），只在 `icon_trace` 里把它记录下来。谁对谁错需要拍板。
4. **目录索引的失效粒度**：沿用既有口径（base 目录 mtime 代际变化即整体重建）。主题内新增 /
   删除单个图标文件不会让索引失效，要等下一次代际变化；`lookup_icon_indexed` 仍做 `is_file()`
   校验，因此不会画出不存在的文件，但「新加的图标查不到」会持续到重建（重启即恢复）。
5. **索引内存**：`hicolor` 全表（约 649 目录）的名字 → 位置表常驻，本机实测进程 RSS 增量未单独量。
   **未量**。
6. **`SummaryText` 不走 `layout_box` 缓存**：它直接调 `layout_with_spacing_weighted`，
   所以整段排版结果没有进 `layout_cache`（只有塑形缓存受益）。本轮没改它的缓存层次，
   只做了预热；改成 `layout_box` 是另一个改动面（`max_height / overflow` 语义要对齐）。
7. **`popup` / `scroll` 段的 submit 抖动**：llvmpipe 软件路径上复跑差异可达 1.7×
   （17.86~35.30）。本轮只对 scene 段负责，submit 的方差没有单独归因。
8. **`KANESUMI_LAYOUT_TRACE=0` 有可观开销**（每节点两次取时 + 一次写日志）：`pf-4-trace`
   那次 scroll scene p99 0.76 vs 不开口径 0.15。只用于定性，不要拿它的绝对值当性能数。

## 九、范围外发现

1. **`cargo test -p kanesumi-controls` 单 crate 跑有一个既有失败**：
   `symbol::tests::button_with_symbol_measures_icon_plus_text`（`symbol.rs:915`）。
   该用例在 `#[cfg(not(feature = "theme-icons"))]` 分支断言「没开 feature 就退化为纯文字」，
   但自带图（`BUNDLED`）查找并不需要该 feature，于是拿到图标、宽度 74≠52。
   整个 workspace 跑时 harness 打开了 `theme-icons`，走另一条分支所以不红。
   **已核对：改前代码（`git stash` 后）同样失败**，与本卡无关，未修。
2. **主题名解析每次查 `kdeglobals`**（本轮已缓存，但缓存粒度是「进程内 + 代际」）：
   KDE 设置里换图标主题后，若不触发 `set_theme` / mtime 变化，进程内不会感知。
3. **`prefer_bundle=false` 时的来源统计**：`icon_trace` 的 `source=` 只记「谁给的图」，
   不记「主题里尝试了几个候选名」。要拆到候选名粒度需要再改 `IconLookup`。

## 十、验收记录

| 命令 | 结果 |
|---|---|
| `cargo test -p kanesumi-element` | **EXIT=0**；173 + 1 + 2 + 2 + 5 + 2 + 1 + 4 + 11 + 12 + 11 + 63 passed，0 failed（1 doctest ignored）。 |
| `cargo test -p kanesumi-harness -- --test-threads=1` | **EXIT=0**；329 passed / 0 failed / 1 ignored + 集成 1 / 3 / 2 全过。 |
| `cargo test -p kanesumi-gallery` | **EXIT=0**；lib 107（含本卡新增 `prewarm_text_does_not_change_layout`）+ behavior_controls 18 + behavior_input 17 + nav 1。 |
| `bash scripts/perf/gate.sh pf-4 --headless` | **EXIT=0**；167 帧（驱动段内 156），四段 `scroll 88 / hover 7 / nav 14 / popup 48`。产物 `~/.local/state/kanesumi/perf/2026-12-07-pf-4/summary.md`。 |
| （加跑）`cargo test -p kanesumi-platform -p kanesumi-canvas` | **EXIT=0**；platform 86 + 19 + 15 + 1，canvas 全套通过（索引 3 个新单测在内）。 |
| （加跑）`cargo clippy -p kanesumi-platform -p kanesumi-element -p kanesumi-gallery -p kanesumi-controls --all-targets` | 改动文件**无新增告警**（既有告警仍在，未顺手修）。 |
| 改前基线（同一闸门，`main` = `2c6207c`） | `bash scripts/perf/gate.sh pf-4-before --headless` **EXIT=0**，产物 `2026-12-07-pf-4-before/summary.md`。 |

## 十一、需要你做的

1. **t14p 真机判门**：`bash scripts/perf/gate.sh t14p-pf4`（120 Hz、KWin 会话），看三件事：
   nav 段 scene p99 是否也到 0.2 ms 量级、13 次首帧 total 是否全部 ≤8.3、nav 段 cpu p99 是否 ≤4。
2. **拍板图标来源**（§八-3）：外壳按外观包把 Gallery 的 `Bundled` 覆盖成 `HostTheme` 是否是本意。
   若确认该走 `Bundled`，那是**换图**的改动，要单独开卡 + 重拍截图基线。
3. 若真机首帧仍差一点，下一步的候选（按 §五 的拆段）：`encode`（首帧字形上传，
   12-06 真机 1.9 ms 上限）与 `submit`（整幅提交），都不在「预热」能挪走的范围。

下一步：先在 t14p 跑真门并把 summary 回填 §五 的同一张表；若 nav cpu p99 仍 >4，
按 §五-1 的拆段决定是动 encode（首帧字形上传）还是 submit。
