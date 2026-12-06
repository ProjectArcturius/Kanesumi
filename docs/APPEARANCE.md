# 外观层 · 设计契约（2026-12-04 立）

> 上位：`docs/DEFAULT_ELEGANCE_PLAN.md` §三、`docs/COMPOSITION.md` §强制契约、
> `docs/third_party/ARCHITECTURE.md` §3。本文定义「控件怎么长」与「窗口怎么长」的边界。
> 结论改动要用户点头；实现按本文与 `docs/elegance/tasks/de-ap1-appearance.md` 执行。

## 〇、问题（2026-12-04 实证）

WinUI 2 在 Win10 与 Win11 上是两套控件样式，Kanesumi Gallery 的图标又在不同 Arch 会话下
一张脸变一次。两件事同一个根因：**外观从环境里临时拼，而不是从一份可声明的契约里取**。

- WinUI 2 的 `ControlsResourcesVersion`（`Version1` / `Version2`）是**应用级资源字典**，
  系统只决定默认值。所以正确模型不是「操作系统全包」，而是「平台给默认 + 应用可覆盖」。
- Gallery 图标方框（2026-12-04）：`~/.config/kdeglobals` 声明 `We10X-special-dark`，
  该主题未安装；`IconLookup` 盲信声明名，落到 `hicolor`，所有 `Symbol` 失去 `*-symbolic`。
  同一份二进制在另一台机器上又正常 —— 外观不可复现，截图与验收就没有意义。

## 一、三层模型

| 层 | 内容 | 谁拥有 | 可否跨平台变化 |
|---|---|---|---|
| **语义 / 行为** | 状态机、量测、命中、焦点、无障碍、动效时间语义 | `kanesumi-element` / `kanesumi-controls` | **否** |
| **外观包 `AppearancePack`** | 语义色角色、字级、间距 / 密度、控件几何（圆角 / 描边 / 高度）、图标来源 | 本文 + 各外观包数据 | 是 |
| **窗口外观 `WindowAppearance`** | 装饰模式、标题栏、标题按钮、边框、窗口圆角、背景材质 | 本文 + 宿主适配 | 是 |
| **宿主适配 `PlatformAppearance`** | 读桌面 / portal / Windows 版本，产出默认外观包 | `kanesumi-platform` | — |

三层的硬边界：

1. **行为不随外观变**。外观包只提供数据与模板，不得改变控件的量测契约、命中语义或事件。
2. **窗口外观独立于控件外观**。Linux 上装饰可能归 KWin / Mutter，控件仍是 Kanesumi 的；
   Windows 上 WinUI 两者都画。把两者塞进一个 `MetroTheme` 会导致「换桌面就换控件」。
3. **高对比是契约，不是皮肤**。任何外观包在高对比下都必须退回实色与系统 8 色，
   参 `Kanesumi 设计正典 §Ⅵ`；这是无障碍门，不是可选主题。

与现有类型的关系：

- `MetroTheme` 仍是渲染器消费的**已解析快照**（颜色 + 排版 + tokens + 指示）。
- `kanesumi-platform::settings::Appearance` 仍是**运行时偏好**解析（深浅 / 强调色 / 对比 /
  减少动效），五级优先；本文不改它。
- `AppearancePack` 是**结构外观**，与偏好正交：同一个包可以跑深浅与高对比。
- `SsdChromeMetrics` / `ClientChrome` / `ChromeInsets` 是窗口外观的现有消费者；
  第一阶段由 `WindowAppearance` 派生 `SsdChromeMetrics`，不重写 CSD 几何。

## 二、类型

### 2.1 `AppearanceId`

```rust
pub enum AppearanceId { Win10, Win11, Adwaita, Breeze }
```

- `Win10`：Kanesumi 主线，直角 Win10 / UWP 语言。
- `Win11`：可选包，圆角 + Mica；只学其可取处，不抢主线。
- `Adwaita` / `Breeze`：宿主桌面外观；第一阶段只改变**装饰模式与图标来源**，
  控件几何仍按 Kanesumi 的 Win10 口径，完整的 Adwaita / Breeze 控件模板另立任务。

`AppearanceId::parse` 接受 `win10` / `win11` / `adwaita` / `gnome` / `breeze` / `kde`。

### 2.2 `WindowAppearance`

```rust
pub struct WindowAppearance {
    pub decoration: DecorationMode, // Client | Server
    pub backdrop: Backdrop,         // Solid | Acrylic | Mica
    pub titlebar_h: f32,
    pub caption_w: f32,
    pub caption_h: f32,
    pub title_pad_left: f32,
    pub corner_radius: CornerRadius,
    pub border: f32,                // 逻辑 pt；0 = 无自绘边线
}
```

| 字段 | Win10（定夺） | Win11（参考，待实机） | Adwaita / Breeze |
|---|---:|---:|---:|
| `decoration` | Client | Client | Server |
| `backdrop` | Acrylic | Mica | Solid |
| `titlebar_h` | 28 | 32 | 0（宿主画） |
| `caption_w × caption_h` | 44 × 28 | 46 × 32 | 0 × 0 |
| `title_pad_left` | 12 | 16 | 0 |
| `corner_radius` | Square | Rounded(8) | Square（宿主定） |
| `border` | 1 | 0 | 0 |

- Win10 值来自 Ether `compositor/src/config.rs` 与 `docs/CONTROL_SPEC.md §56`，已是本仓口径。
- Win11 值来自 WinUI 3 默认标题栏 / 圆角资源，**参考**；真机量到后改这里并登记。
- `Server` 模式下 `titlebar_h = 0`：客户端不画标题栏，`ChromeInsets` 归零，装饰由合成器负责。

### 2.3 `AppearancePack`

```rust
pub struct AppearancePack {
    pub id: AppearanceId,
    pub window: WindowAppearance,
    pub icon_source: IconSource,
    pub control_radius_px: u16,
    pub density: Density, // Default | Compact
}
```

- `control_radius_px`：控件统一圆角。Win10 = 0；Win11 = 4（参考）。
- `density`：`Compact` 只缩间距与行高，不改字号；第一阶段先落字段，消费方随后接。
- `AppearancePack::apply(theme)`：把 `control_radius_px` 应用到 `MetroTheme`，不改颜色。
- `AppearancePack::theme_for(scheme, accent)`：`apply(MetroTheme::for_scheme(..))`。

### 2.4 `IconSource`

```rust
pub enum IconSource {
    HostTheme,                 // freedesktop 主题；平台保证失效回退
    NamedTheme(&'static str),  // 钉住主题名（截图 / CI）
    Bundled,                   // 自带单色字形；缺名回落宿主
}
```

- **宿主主题**是应用运行时的正确默认；`IconLookup` 已负责「声明主题失效 → 本机回退」。
- **截图与 CI 必须钉 `NamedTheme` 或 `Bundled`**，不得读 ambient 会话。
- `Bundled` 的导航图标真源仍在 `Kanesumi-assets` / `ether-theme`，本仓不新画 L1 图标；
  de-ap3 已接 controls 自带的 28 枚（源自 ether-theme），其余缺失名回落宿主（不画占位图）。

## 三、宿主适配与优先级

`kanesumi-platform::appearance` 只做两件事：

1. `detect()`：`KANESUMI_APPEARANCE` 覆盖 > `XDG_CURRENT_DESKTOP` / `DESKTOP_SESSION`
   （KDE / Plasma → Breeze，GNOME / Unity / Pantheon → Adwaita）> `Win10` 兜底。
2. `pack(id)`：返回该 id 的外观包。

最终外观 = **`AppearancePack` × `settings::Appearance`**：

- 包给结构与几何；偏好给深浅、强调色、对比、减少动效。
- 应用显式覆盖（Gallery / 截图 / CI）最高；其次用户配置；再次宿主检测；最后 Kanesumi 兜底。
- 高对比时：所有包强制 `Backdrop::Solid`，颜色走 `MetroTheme::high_contrast`。

## 四、确定性

- 截图、离屏样张与 CI 必须同时钉 `KANESUMI_APPEARANCE` 与 `KANESUMI_ICON_THEME`
  （或 `IconSource::NamedTheme`），并把两个值写进产物旁注。
- 任何「随机器而变」的样张都不算验收样张。Gallery 的默认包是 `Win10`，图标来源是宿主主题；
  它的样张命令必须显式给主题名。
- 诊断与样张落盘到 `~/.local/state/`，不写 tmpfs。

## 五、迁移顺序

1. **de-ap1（本卡）**：类型、四个包、`detect()`、`SsdChromeMetrics::from_window`、
   Gallery 钉 Win10；不动控件模板、不动资产真源、不改 CSD 几何。
2. **de-ap2（已接）**：`App::appearance` → `ClientChrome`；`Server` 包在 `Auto` 下不画 CSD；
   截图旁注（`appearance` / `icon_theme` / `csd`）与稳定帧。`IconSource::Bundled` 接资产
   另立 de-ap2b。`Backdrop` / `corner_radius` / `border` 的消费归 de-ap3。
3. **de-ap3（已接外框 / 背板 / 图标来源）**：`border`、`Backdrop`、`IconSource` 进入
   外壳与 Gallery；Win11 的 32 / 0 边线 / Mica 可切换；`Bundled` 接自带 28 枚。
   窗口 `corner_radius` 的圆角裁剪与 Adwaita / Breeze 控件模板留 de-ap3b；Win11 Mica
   真机标定待 Windows 实机。
4. **de-ap4（待立）**：密度（Compact）与断点（NavigationView 641 / 1008）进入外观包。

## 六、验收

- `cargo test --workspace -- --test-threads=1` 全绿。
- `cargo clippy --workspace --all-targets` 无新增告警。
- 四个包的几何断言：Win10 28 / 44×28 / Square / Acrylic；Win11 32 / 46×32 / Rounded(8) / Mica；
  Adwaita / Breeze `Server` 且标题栏几何归零。
- 宿主探测纯函数覆盖 KDE / GNOME / 未知 / 覆盖变量。
- Gallery 在 Win10 包下与改动前逐像素一致（本卡不引入视觉回归）。
- 截图旁注含 `appearance`、`icon_theme`、`csd` 三个值。

## 七、未决

- Win11 标题栏 / 圆角 / Mica 的实机数值与降级路径（无 Mica 时退什么）。
- Adwaita / Breeze 的控件模板是否真的要做，还是只借宿主装饰、控件保持 Kanesumi。
- 打印、媒体、多窗口的窗口外观；本卡不碰。
