# dg-6 · Gallery 外壳改照 XAML Controls Gallery 1.1.1.0

上位：Ether `docs/DECISIONS_2026-12-06.md` §4；目录与外壳的同版本源码核对见
`docs/research/xcg_1.1.1.0/README.md`（源：`microsoft/WinUI-Gallery dcab2d0`，其 `Package.appxmanifest`
标注 `Version="1.1.1.0"`）。分支 `oc/dg-6`。前置：pf-4 已合入（`shell.rs` / `catalog.rs` 交叉）。

本卡只改**外壳、分类与首页**，控件页版式不动（裁定 §4 第 3 条）。

## 一、目录

1. **加 Media 分类**，插在字母序 `Layout` 与 `Menus and Toolbars` 之间；把 `person-picture` 从
   `BasicInput` 迁到 `Media`（1.1.1.0 的 `ControlInfoData.json` 如此）。
2. **新增 `image` 页**：1.1.1.0 的 `ImagePage.xaml` 有 4 个 `ControlExample`，逐条对齐：
   本地文件基本图、按渲染尺寸解码、Stretch 四值（选项面板）、NineGrid 九宫格。
   九宫格若现有 `kanesumi_element::widgets::image::Image` 不支持：在框架层加 XAML 同名能力
   （`NineGrid` 的 `LeftWidth/TopHeight/RightWidth/BottomHeight` 语义），Gallery 只调用；
   新增 API 同步 `api_surface` 快照与 `docs/CONTROL_SPEC.md` 对应节。
3. 分类仍是 13 个（含本卡新增的 Media；`Kanesumi` 自留分类照旧排最后，不计 0.2.0 分母）。

## 二、侧栏

1. 顶部加 **What's New（= 首页）** 与 **All controls** 两项，后接一条分隔线；其余分类照字母序。
   这是 1.1.1.0 `NavigationRootPage.xaml.cs::AddNavigationMenuItems` 的顺序。
2. 选中态：What's New 与 `PageId::Home` 同页同选中；All controls 选中态照现有；Settings 仍在 footer。
3. 返回键语义不变（有栈才可退），分类项仍是「分类页」，不是可展开子项。

## 三、首页

1. **250 逻辑 px 的横幅**，跨满内容宽，下方 24 px 间距；内容用元素树拼贴（4~6 张控件示例卡 +
   分类符号），不用位图资产 —— 仓库没有授权过首页照片，真要原版照片另开资产卡（见 §六）。
2. 横幅下接页头（标题 / 摘要 / `All controls` 链接），再按 **New → Updated → Preview** 三段各给
   卡片网格；某段无项就不出该段（与 1.1.1.0 的空集合一致），三段都空时只留页头。
3. 页头字号与 1.1.1.0 的 `HeaderTextBlockStyle` 对数（24 pt），摘要与链接基线照现有 `PageHeader`。

## 四、验收

- `cargo test -p kanesumi-gallery`
- `cargo test -p kanesumi-element`（新增 NineGrid 时）与 `cargo test -p kanesumi-element --test api_surface`
- `cargo clippy --workspace --all-targets` 告警数不高于 163
- `! rg -q 'Rect::new' kanesumi-gallery/src`（元素树）
- 截图（960×630，1×/2×，亮/暗）：首页（含横幅与三段）、侧栏展开态、Media 分类页、image 页四例。
  截图落 `~/.local/state/kanesumi/dg-6/`，报告里逐张说明，**由调度者亲自看图**。
- 报告 `docs/elegance/reports/dg-6.md`：与 1.1.1.0 目录表的逐项对应、偏差与理由、截图清单。

## 五、Sound 页（本卡不做，单独裁定）

1.1.1.0 的 Media 里还有 `Sound`（基准表 3 例，scope=in）。它演示 `ElementSoundPlayer` 的系统提示音，
需要音频输出能力；本仓没有音频栈，新增依赖需用户授权。**本卡只把 Media 分类建起来，Sound 项：
- 若用户裁定「移出 0.2.0 范围」→ 从基准表删项并写明理由；
- 若裁定「要做」→ 另立音频卡（后端、音量、静音开关、与 `Kanesumi` 主题的关系），本卡不塞。

## 六、待裁（不阻塞本卡主体）

1. 首页横幅：元素树拼贴（本卡做法）还是另做一张 Win10 风格位图？后者的资产来源与授权需用户定。
2. NineGrid 是框架能力还是只做页面示例？（建议框架能力，但会动 `kanesumi-element` 的公开 API。）
3. Sound 的处置见 §五。

## 七、禁止

- 不改控件页版式、不改已有页面示例数。
- 不以「对齐 WinUI」引入 Fluent 取值（圆角 4/8、Mica、Reveal 高光）；观感仍以 Win10 正典为准。
- 不新增依赖；不删测试、不放宽断言。
