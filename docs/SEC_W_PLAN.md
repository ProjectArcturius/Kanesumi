# sec-w（Windows 扇区）规划（2026-12-01 立，用户裁定）

> 上位：本仓 `docs/ASSET_UNIFICATION_PLAN.md`、Ether 仓 `docs/PLAN.md` §6.2。
> 现有实现：本地 `Kanesumi-xaml`（UWP + WinUI2），规格在其 `Ncrust/windows/docs/KANESUMI_XAML.md`。

## §Ⅰ 定位

sec-w 是 **改良的 WinUI 2/3 薄皮**，不是 Windows 上的自绘框架。Linux 上主仓用 wgpu 自绘是因为
没有 WinUI 可用；Windows 上再自绘一遍是班门弄斧。sec-w 只做：

- 设计 token 与资源字典（颜色、排版、动效、缓动）；
- 平台控件的资源键级覆盖；
- 平台没有对应物时的少量自定义控件。

交互、键盘、虚拟化、UIA、IME 一律交给 WinUI。

## §Ⅱ 目标观感：Win10，不是 Win11

- `XamlControlsResources ControlsResourcesVersion="Version1"`（Win10 / Groove 一代直角样式）。
- 圆角全局归零；无 Mica / Reveal / 亚克力 / 阴影。
- 图标用 Segoe MDL2（显式 `FontFamily`，避免 Win11 的 Segoe Fluent Icons 码点差异）。
- 强调色跟随系统；明暗三模式（系统 / 深 / 浅）。

## §Ⅲ 已定取舍（用户 2026-12-01）

1. 起点框架 = **UWP + WinUI2 Version1**。WinUI3 宿主暂缓：它没有 Version1 开关，Win10 直角要覆盖模板硬做，风险高。
2. 仓 = **`Kanesumi-xaml` 扶正为 `ProjectArcturius/kanesumi-sec-w`**，保留历史，不另起一套。
3. 资产 = 消费 `Kanesumi-assets` 的 `generated/xaml/`，不手抄 token。

## §Ⅳ 分期

| 期 | 内容 | 门 |
|---|---|---|
| W0 | 建仓正名、挂资产子模块、引入 `generated/xaml/` | 资源字典可合并、token 与资产仓一致 |
| W1 | Color / Typography / Motion / Easing 全走生成物 | 深/浅 × 两强调色截图对拍 |
| W2 | 控件覆盖：Button / IconButton / ListRow / Divider / TextField / Switch / ProgressRing / LyricsPanel / NavigationView | `ResourceAudit.ps1` 零未定义键 |
| W3 | 平台：标题栏、DPI、直角焦点、高对比、UIA LiveRegion | `Contrast.ps1` 达标 |
| W4 | 试点：`Ncrust.Windows` 切到 sec-w，删内联副本 | Win10 真机 + Win11 真机各确认一次“直角 Win10 观感” |

平台控件优先；能用原生控件的只做资源覆盖，不重写模板。具体的 M1 / M2 控件对照见
`Ncrust/windows/docs/KANESUMI_XAML.md`，那份表继续有效，本文件不重复。

## §Ⅴ 非目标

- 不与 Android 逐像素对齐；桌面布局与视觉可明显不同。
- 不在有平台控件时自绘替代品。
- 不做 Win11 圆角 / Mica / Reveal。
- 不打包字体 / 图标（跟随系统）。
- 不依赖 Ether；不要求 Ether 私有协议或配置。

## §Ⅵ 风险

- WinUI2 / UWP 已被微软冻结，WinUI3 无 Version1。本仓接受此取舍，以 Win10 保真度为先；
  若日后必须进 WinUI3 桌面应用，另立宿主并把资源字典保持可移植。
- Win10 已停止支持，但目标用户仍可能停留在 Win10 观感；若用户裁定转向 Win11 视觉，需重开本节。
