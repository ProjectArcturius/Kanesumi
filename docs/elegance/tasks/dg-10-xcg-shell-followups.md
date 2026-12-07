# dg-10 · Gallery 外壳收尾：内容起点、排序、右栏（dg-9 遗留）

上位：Ether `docs/DECISIONS_2026-12-06.md` §4；真机采样 `docs/research/xcg_1.1.1.0/SAMPLING_2026-12-07.md` §二；
dg-9 报告 `docs/elegance/reports/dg-9.md` §5.2。截图 `~/.local/state/kanesumi/xcg-1110-20261207/`（动手前逐张看）。
分支 `oc/dg-10`。前置：dg-9 已合入。

## 一、内容起点（dg-9 §5.2-1）

现状：外壳沿用 `MetroNavigationView` 的 Header Margin，内容区从 pane 右缘 +56、窗口顶 +44 起，
All controls 横幅上方空 84、左侧空 80（截图 `~/.local/state/kanesumi/dg-9/wide/all-controls-light-2x.png`）。

XCG 1.1.1.0 真机（逻辑像素，`L-wide-*.uia.tsv`）：
- All controls / What's New：横幅贴 pane 右缘与窗口顶（延伸进标题栏），页标题压在横幅左上（x 14~18、y ≈ 4）。
- 分类页、控件页：页标题左 24（距 pane 右缘）、顶 ≈ 25；正文（`svPanel`）从 y ≈ 88 起，左 24。
- 窄档：pane 隐藏，返回 + 汉堡在左上并排，页标题同一行 x ≈ 104；正文从 y ≈ 53 起，左 ≈ 14。

做法：只改 Gallery 外壳给内容区的原点与页头位置，**页面正文的相对布局不变**（控件页正文、示例、
选项列与源码块全部原样平移）。若需要改 `MetroNavigationView` 的公开行为（例如 Header Margin 可配置），
只能加可选 API、缺省值不变（v1 正典不动），并同步 `api_surface` 与 `docs/CONTROL_SPEC.md`。

## 二、All controls 排序

现状按中文标题码位排序（上、下、亚、信…），没有意义。改为按**英文控件名**（XCG 原名，即目录 slug
对应的英文标题）字母序，与真机一致；What's New 与分类页同样按英文名排序。

## 三、控件页右栏（宽档）

XCG 宽档（≥ 1008）控件页右侧 280 宽右栏，与例列间隔 20：
- 「Documentation」小标题（Subtitle 级）+ 链接（控件文档 / 设计指南；链接只发事件，**不在 Gallery 里打开外部程序**，
  没有对应文档的控件不显示该段）；
- 「Related controls」小标题 + 相关控件行（图标 + 强调色链接，行高 ≈ 37），点击在 Gallery 内导航。
  相关关系取 XCG `ControlInfoData.json` 的 `RelatedControls`（`~/.local/state/kanesumi/xcg-1110-20261207/ControlInfoData.json`），
  本仓没有该页的项不显示。
中、窄档右栏隐藏（与真机一致）。

## 四、零碎

1. footer「Settings」在 zh-CN 下未翻译：走 i18n，四种语言文件同步。
2. 窄档卡片拉满可用宽（真机 ≈ 558 × 120），宽 / 中档保持 345 × 140。

## 五、验收

- `cargo test -p kanesumi-gallery`
- `cargo test -p kanesumi-controls`
- `cargo test -p kanesumi-element --test api_surface`
- `cargo clippy --workspace --all-targets` 告警数不高于 163
- 截图（1387×992 / 887×992 / 587×992，2×，亮 / 暗）：All controls、Commanding、Button 控件页，落
  `~/.local/state/kanesumi/dg-10/`，与 XCG 同名截图并排写进报告，**由调度者亲自看图**。
- 平移不变性：Button 控件页正文区（页头以下）改前 / 改后裁剪对齐后逐像素一致，写进报告。
- 报告 `docs/elegance/reports/dg-10.md`。

## 六、禁止

- 不改控件页正文内容与示例数；不改 v1 正典取值；不新增依赖；`Rect::new` 不得新增；不删测试、不放宽断言。
