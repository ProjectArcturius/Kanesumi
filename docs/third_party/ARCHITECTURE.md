# Kanesumi 第三方框架架构（2026-11-28 立）

> 上位：`docs/THIRD_PARTY_PLAN.md`（目标、用户裁定、路线 P0~P3）。本文定**怎么分层、怎么探测环境、
> 怎么取设置、线程怎么走、失败怎么表现**，任务书（`tasks/`）只引用本文的节号，不重写规则。
> 现状证据：Ether 仓 `docs/research/consolidation_2026-11/kanesumi_census.md`（下称「普查」，编号 A1~I4）。

## §1 分层与 crate 归属

判据沿用 Ether `docs/PLATFORM_MAP.md` §Ⅳ，但平台服务层改归 Kanesumi（`THIRD_PARTY_PLAN.md` §〇-4）：

| 层 | crate | 放什么 | 参照 |
|---|---|---|---|
| 设计令牌 / 动画 / 画布 / 文本 / 元素树 / 控件 | `kanesumi-core` `-anim` `-canvas` `-render` `-element` `-controls` `-structure` `-a11y` `-i18n` | 不变 | Qt GUI + Widgets、WinUI XAML |
| 窗口壳（每个窗口都要、与 Wayland 协议绑死） | `kanesumi-harness` | 外框（CSD）、窗口状态、剪贴板 / 拖放协议端、光标形状、text-input、xdg-activation 令牌 | Qt QPA 平台插件 |
| **平台服务**（与窗口无关、与 freedesktop / portal 约定有关） | **`kanesumi-platform`（新建）** | 设置来源、portal 客户端、图标主题查找、通知客户端、应用生命周期（D-Bus 激活）、应用设置持久化 | KF6、WinRT `Windows.Storage` / `ApplicationData` / `Launcher` |
| 全局菜单 | `kanesumi-appmenu` | 不变 | dbusmenu |

`kanesumi-platform` 不依赖 harness；harness 依赖它（主题、图标要在出首帧前就绪）。
`kanesumi-gallery`、`kanesumi-cli` 不发布到 crates.io（§7）。

## §2 环境探测：按能力，不按桌面名

- 一律以 **Wayland 全局对象**与 **D-Bus 服务是否存在**判定能力，不读 `XDG_CURRENT_DESKTOP`、不猜桌面名。
- harness 启动时汇总为一份只读的 `Capabilities`（服务端装饰、`ether_composition_v1`、背板、
  fractional-scale、cursor-shape、data-device、primary-selection、xdg-activation、layer-shell、
  text-input-v3、portal 各接口）。应用可读，用于自己的降级判断。
- 「在 Ether 上」= 注册表里有 Ether 私有全局，不是看环境变量。Ether 专有能力缺失时**静默退化且写一次诊断**，
  不报错、不退出。
- 系统角色（`ETHER_ROLE`）只给 Ether 自己的外壳进程；未设 = 普通 xdg 窗口（现行行为，保留）。

## §3 设置与主题的来源优先级

同一项设置按下列顺序取第一个有值的来源，**每项都写清来源**，便于诊断：

1. 显式覆盖：环境变量 `KANESUMI_*`（新名）；已有的 `ETHER_*` 变量保留为别名，不改名、不删。
2. 应用代码里的固定值（应用主动不跟随系统）。
3. **xdg-desktop-portal `org.freedesktop.portal.Settings`**：`org.freedesktop.appearance` 的
   `color-scheme`、`accent-color`、`contrast`，以及「减少动效」。减少动效的键名随 portal 版本不同，
   以 tp-a4 核对的规范原文为准；规范里没有时退到 GNOME 后端暴露的 `org.gnome.desktop.interface`
   `enable-animations`。订阅 `SettingChanged`，运行中切换。
4. Ether 配置（`~/.config/ether/theme.toml` 等）——**仅当探测到 Ether**（§2）时读，别的桌面上不碰。
5. Kanesumi 默认值（默认浅色 + 暮蓝 `#2D6FE0`，与 Ether 默认一致）。

Kanesumi 自身的配置目录为 `$XDG_CONFIG_HOME/kanesumi/`，诊断日志为 `$XDG_STATE_HOME/kanesumi/<app_id>/`
（缺省 `~/.local/state/…`，**不写 tmpfs**）。在 Ether 上运行时，现有 `~/.local/state/ether/` 下的日志名保留不动。

## §4 线程与异步

- UI 线程单线程；元素树、控件只在 UI 线程。公共 API **不暴露 async 运行时**（便于将来投影成 C ABI）。
- 平台服务在后台线程跑（zbus 5 阻塞 API，进程内共享一条会话总线连接），结果经通道送回，
  再调 `kanesumi_harness::wake::request()` 唤醒主循环。
- 请求形态统一为「发请求得句柄、结果以事件回来」：`platform.open_file(opts) -> RequestId`，
  完成时应用收到 `PlatformEvent::FileChosen { id, result }`。这同时满足 `API_STABILITY.md` 2026-11-28 节的投影规则。
- 订阅型数据（主题、减少动效、剪贴板内容变化）以事件推送；不让应用轮询。

## §5 失败语义

- 每个服务都有明确的「不可用」结果（`Unavailable { reason }`），**不 panic、不阻塞 UI 线程、不静默返回空成功**。
- 超时：D-Bus 调用缺省 25 秒上限（zbus 缺省）；带用户交互的 portal 请求（文件选择）不设上限，但可取消。
- 退化路径必须可观测：首次退化写一行诊断（§3 路径），之后同类不重复刷屏。

## §6 公共接口规矩

照 `docs/API_STABILITY.md` 全部条款，另加：

- 每张任务书交件时列出**新增的公共项清单**，并逐条说明「谁消费、怎么用、失败怎么表现」。
- 可扩展枚举、事件结构从第一天标 `#[non_exhaustive]`；带字段的配置结构给 `Default` + 链式构造。
- 新公共契约必须能写成「句柄 + 属性 + 事件」（2026-11-28 新规）。
- 闸门：`cargo test -p kanesumi-element --test api_surface`；需要扩表面时按 §四 重新生成并逐行复核。
  新 crate `kanesumi-platform` 建好后要并入闸门扫描（任务 tp-b0）。

## §7 发布

- crates.io 发布这些：core、anim、canvas、element、controls、a11y、i18n、harness、
  appmenu、platform，以及 Sokuou。
- **render：发布 · 实现 crate**（用户 2026-12-03 裁定，修正 12-02 的「不发布」字面）：
  harness 对 render 是正式依赖并把 `canvas_v2` 类型重导出到公共面，render 不上架 harness
  就发不出去。文档写明「实现 crate，不面向应用，无 semver 承诺」，harness 以 `=0.1.0`
  精确钉版本；Ether 裁定 §132 的「独立 kanesumi-render」保持不变。参 `THIRD_PARTY_PLAN.md` §〇-2 第 10 条。
- **structure：不发布**（`Cargo.toml` 已 `publish = false`）。二维网格求解器已并入
  `kanesumi-element`，structure 只做重导出；gallery / cli 也不发布。名单以 `Cargo.toml` 为准；
  参 `reports/tp-d4-final.md` F2、`reports/tp-d5.md`。
- 运行时资源包 `kanesumi-runtime`（AUR + deb）只装数据，内容由 tp-d2 按普查定稿。
- **本阶段不占名、不上传**（用户 2026-11-28：先把产品造出来）；发布任务只做 `cargo publish --dry-run`。

## §8 验收环境

- **Windows**：只跑跨平台 crate 的 `cargo test -p`，产物固定在 `D:/kanesumi-target`，每轮结束清理。
  需要先按用户选择放行权限（见 `tasks/README.md` §环境）。
- **Linux（t14p，双系统）**：一切 Wayland / D-Bus 相关的编译与验收。t14p 是 ThinkPad T14p Gen 3
  （IP 10.175.209.247），Arch 在 `nvme0n1p3`、Debian 在 `nvme0n1p4`；当前工作区在 Arch，直接本机执行，
  `ssh ether` 别名只在别的机器上需要。需要 Debian 侧验收时切分区 / 挂载后再跑，不要把两个系统当成同一个
  包管理器。先 `export PATH=$HOME/.cargo/bin:$PATH`。
- **跨桌面**：KWin、mutter、weston、sway 的无头或嵌套运行由 tp-a7 定型；装软件包前先问用户。
  真会话截图（GNOME / KDE 各一次）由用户补拍，工人不得声称「真机通过」。
