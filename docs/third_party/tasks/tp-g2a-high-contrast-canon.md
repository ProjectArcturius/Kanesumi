# tp-g2a：高对比一手源取证 + 正典节草案

Windows 侧任务，**只读、只写文档，不跑 cargo**（Ether `CLAUDE.md` 的 Windows 禁编译指令）。不开分支，直接在 `main`
提交文档。依据：`THIRD_PARTY_PLAN.md` §〇-3 第 12 条（用户 2026-12-03：照搬 UWP 高对比模型，正典先行）。

## 为什么

用户定了「8 个系统色 + 控件状态映射」的 UWP 模型，并要求先写正典再改代码。数值和映射必须来自一手源，
不能凭印象：Kanesumi 吃过「百分比抄错」的亏（`ROADMAP.md` §Ⅴ-6 / -9）。

## 做什么

1. **取一手源**：按 `docs/UWP_PRIMARY_SOURCES.md` 的路径，在本机 Windows SDK 的主题字典里找 `HighContrast` ThemeDictionary
   （UWP OS 字典 `generic.xaml` / `themeresources.xaml`），以及 WinUI 2.x 字典里的 HighContrast 段。
   记录文件路径、行号、SDK 版本。
2. **8 个系统色**：`SystemColorWindowTextColor`、`SystemColorWindowColor`、`SystemColorHotlightColor`、
   `SystemColorGrayTextColor`、`SystemColorHighlightColor`、`SystemColorHighlightTextColor`、
   `SystemColorButtonTextColor`、`SystemColorButtonFaceColor`。高对比下它们取自用户选的系统主题，不在字典里写死：
   默认值取 Windows「高对比黑」主题。主题文件位置（`%WINDIR%\Resources\Ease of Access Themes\hcblack.theme`
   或注册表）以本机实际查到的为准，记录出处。
3. **控件状态映射**：从字典里抽出 Kanesumi 已有控件（以 `docs/CONTROL_MATRIX.md` 为清单）的 HighContrast 笔刷：
   各视觉状态（Normal / PointerOver / Pressed / Disabled / Selected / Focused）分别映射到 8 色里的哪一个，做成一张表。
   字典里没有的控件写「未在一手源中」，不补。
4. **结构差异**：记录高对比下 UWP 的结构性变化，比如去掉半透明和亚克力、边框强制 1 / 2 px、焦点框加粗，
   每条附出处。
5. **写正典节草案**：在 Ether 主仓 `docs/KANESUMI_DESIGN.md` 末尾新增一节「高对比」，状态标为**草案，待用户过目**；
   正文只写规则和表，取证细节放到本仓 `docs/research/high_contrast/README.md`，正典里写 `参` 引用。
   启用方式写明：portal `org.freedesktop.appearance` 的 `contrast` 键（1 = 高对比）。

## 不做什么

- 不改代码、不登记临时值（实现书 tp-g2b 再登记）。
- 不发明 UWP 没有的高对比规则；Kanesumi 与 UWP 的控件不一一对应时，列出差异，留给用户裁定。

## 产物

本仓 `docs/research/high_contrast/README.md`（取证：路径、行号、原文片段、8 色默认值、状态映射全表）；
Ether 主仓 `docs/KANESUMI_DESIGN.md` 新增节（草案）。两个仓各自提交，Ether 主仓同时更新 `shared/kanesumi` 子模块指针。

## 验收

取证文档里每个数值都有 `文件:行号`；随机抽三条，由调度者在本机复查原文一致。正典节经用户过目后，tp-g2b 才成书。
