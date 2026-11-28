# tp-b4：freedesktop 图标主题查找

公共规矩见 `README.md`。依赖 tp-b0。Windows 可做（用夹具目录测），主题名来源的 portal 部分在 Linux 验。**新增公共项。**

## 为什么

普查 E3：Kanesumi 不认图标主题，只有内置字形；第三方应用要显示文件类型、应用图标、系统图标，
在 GNOME 上应该是 Adwaita、在 KDE 上是 Breeze、在 Ether 上是 Ether 图标包。参照 Qt `QIcon::fromTheme`、
GTK `GtkIconTheme`。

## 契约

- 位置：`kanesumi-platform::icons`。纯查找（返回文件路径与类型），**光栅化仍走 `kanesumi-canvas/src/icon.rs`**，不复制。
- API：`IconLookup::find(name, size_pt, scale) -> Option<IconFile { path, kind: Svg | Png, nominal_size, scale }>`；
  名字回退链按规范（`a-b-c` → `a-b` → `a`）；可选 `prefer_symbolic`。
- 算法严格照 freedesktop **Icon Theme Specification** 的 `FindIcon` / `LookupIcon` / `DirectoryMatchesSize` /
  `DirectorySizeDistance` 伪代码（报告贴规范版本），含 `Inherits` 链、`hicolor` 兜底、`/usr/share/pixmaps` 最后兜底、
  `Scale` 目录、`Threshold` / `Scalable` / `Fixed` 三种类型。
- 搜索路径：`$XDG_DATA_HOME/icons`、`$XDG_DATA_DIRS/*/icons`、`~/.icons`，顺序照规范。
- **主题名来源**（架构 §3）：覆盖变量 `KANESUMI_ICON_THEME` → portal（GNOME 在 `org.gnome.desktop.interface`
  `icon-theme`；KDE 读 `kdeglobals` `[Icons] Theme` 是否经 portal 暴露由工人核对，不能经 portal 就读文件，报告写明）→
  探测到 Ether 时 `Ether` → `hicolor`。
- 缓存：`index.theme` 解析结果与目录列表按主题缓存；查询结果 LRU 缓存（容量写成常量并登记临时值）。
  不做 inotify 监听（主题切换由设置事件触发清缓存）。

## 做什么

1. 实现查找与 `index.theme` 解析（手写，INI 子集；不新增依赖）。2. 夹具：`kanesumi-platform/tests/fixtures/icons/`
   造三层主题（子主题 Inherits 父主题 Inherits hicolor），覆盖各目录类型、Scale 目录、缺图回退。
3. 元素树侧：给图片类控件加一种来源「图标名」，内部调用本查找（先读 `kanesumi-controls` 里图片 / 图标控件的现状，选一个最小落点，报告写明）。

## 允许改动

`kanesumi-platform/src/icons/`、其测试与夹具；`kanesumi-controls` 中选定的那一个图片 / 图标控件；`docs/API_SURFACE.txt`；`docs/CANON_VS_TEMPORARY.md`。

## 验收

```text
CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-platform icons
CARGO_TARGET_DIR=D:/kanesumi-target cargo test -p kanesumi-element --test api_surface
```

单测逐条对应规范伪代码的分支（报告给一张「规范分支 → 测试名」对照表）。
Linux 实机：在装有 Adwaita 与 Breeze 的机器上查 `folder`、`text-x-generic`、`document-save` 三个名字 × 16 / 32 / 48 × 1 / 2 倍，
输出路径表贴进报告（机器上没有这些主题就写明，不装）。
