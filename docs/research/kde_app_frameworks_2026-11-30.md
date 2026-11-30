# KDE 静态审计：应用框架与桌面机制（2026-11-30）

> 范围：静态读 KDE 源码与文档（GitHub `KDE/*` 镜像，REUSE SPDX），**不运行 KDE 组件、不改 Ether**。
> Kanesumi 因「要用来写应用」，本轮先落一块（tp-b9：KConfig 语义）。
> 本报告不是法务意见；许可以各仓 `LICENSES/` 与逐文件 SPDX 为准。

## 〇 结论

1. **KDE 最值得抄的不是控件，是应用基础设施**：KConfig（设置分层 / 合并落盘 / 变更通知）、
   KJob（进度 / 取消 / 失败）、KDBusService（单实例 / 激活）、KXmlGui（动作模型）、
   Kirigami 的 `Page` / `PlaceholderMessage` / `InlineMessage` / `FormCard`、KFormat（人类可读格式）。
2. **KDE 与微软 MIT 不同，代码不能直接粘进 Apache-2.0 的 Ether / Kanesumi。**
   KDE 框架多为 `LGPL-2.x-or-later`，KWin / Plasma 为 `GPL-2.0-or-later`；
   可抄的是**语义与状态机**，实现必须自己写（或按 LGPL 动态链接，但对 Rust 桌面无意义）。
3. **Ether 侧**真正值得后续抄的是 KWin / Plasma 的机制：窗口规则、效果 / 脚本、panel / containment、
   KGlobalAccel、KStatusNotifierItem、KScreen / PowerDevil；本轮只列候选，不动 Ether。
4. **本轮 Kanesumi 落地**：`settings_store` 补上 KConfig 的第一组语义——系统默认层、
   `revert_to_default`、**合并落盘**（不覆盖外部进程的修改）、`reload_if_changed`。
   其余按 §五立卡。

## 一、许可与「可抄」边界（先看这个）

| 项目 | 许可（已核 SPDX 示例） | 我们能做什么 |
|---|---|---|
| `KDE/kconfig` | `LGPL-2.0-or-later`（`src/core/kconfig.h`） | 重实现语义；不粘贴代码 |
| `KDE/kcoreaddons`（KJob / KFormat） | `LGPL-2.0-or-later`（`src/lib/jobs/kjob.h`） | 同上 |
| `KDE/kdbusaddons`（KDBusService） | `LGPL-2.1-only OR LGPL-3.0-only OR LicenseRef-KDE-Accepted-LGPL` | 同上 |
| `KDE/kirigami` | `LGPL-2.0-or-later`（`src/controls/Page.qml`） | 同上 |
| `KDE/kglobalaccel` | `LGPL-2.0-or-later`（`src/kglobalaccel.cpp`） | 同上 |
| `KDE/kwin` | `GPL-2.0-or-later`（`src/main.cpp`） | 只读机制，不复制 |
| `KDE/plasma-workspace` | `GPL-2.0-or-later`（`shell/panelview.cpp`） | 只读机制，不复制 |
| `KDE/breeze-icons` | `LGPL-2.1`（`COPYING.LIB`） | 资产不抄（Ether 有 `ether-theme`） |
| `KDE/websites-hig-kde-org` | 仓库内**未见 LICENSE** | 只链不复述；引用前另核 |

**判据**：Apache-2.0 与 LGPL-2.x 不能合成一个可再许可的衍生作品；要么独立进程 / 动态库边界，
要么重写。KDE 的实现适合当**规格**读：状态、顺序、失败语义、默认值来源——这些是我们要的。

## 二、Kanesumi（写应用）缺口矩阵

| 机制 | KDE 源 | Kanesumi 现状（2026-11-30） | 判定 |
|---|---|---|---|
| **KConfig 默认层 / `revertToDefault` / 合并落盘** | `kconfig` `DESIGN`、`src/core/kconfig*.h` | `settings_store` 只有用户文件 + 调用处缺省；`sync` 整文件覆盖；无外部重读 | **本轮已落（tp-b9）** |
| KConfig 不可变键（`[$i]`） | `kconfig` `DESIGN` | 无 | 后续（企业 / 系统锁定场景） |
| KConfig 本地化条目 | `kconfig` `DESIGN` | 不需要（i18n 在 `kanesumi-i18n`，职责分开） | 不抄 |
| KConfigSkeleton（类型化设置项） | `src/gui/kconfigskeleton.h` | 无；`get_*(key, default)` 手写 | 后续（低优先） |
| KConfigWatcher（变更通知） | `src/core/kconfigwatcher.h` | 同进程有 `SettingStored`；外部改动靠 `reload_if_changed`（mtime） | 本轮补外部重读；线程级 watcher 后续 |
| KDBusService（Unique / Multiple / 激活） | `kdbusaddons` `src/kdbusservice.h` | tp-b5 已立项未做 | 按队列 |
| KJob（start / percent / suspend / kill / result） | `kcoreaddons` `src/lib/jobs/kjob.h` | 无通用后台任务 / 进度 / 取消 | **下一张卡（高）** |
| KXmlGui（动作 / 快捷键 / 菜单合并） | `kxmlgui` | 有 `Action` + appmenu；无动作合并 / 快捷键编辑 | 参考，按需 |
| Kirigami `Page`（actions / header / footer / FAB） | `kirigami` `src/controls/Page.qml` | 有 `MetroShell` / `AppBar` / `Scaffold` + 元素树；无统一 Page 抽象 | 立卡（中） |
| Kirigami `PlaceholderMessage`（空态） | `.../PlaceholderMessage.qml` | 无（全仓 grep 无） | 立卡（小） |
| Kirigami `InlineMessage`（信息条） | `.../InlineMessage.qml` | 有 `MetroInfoBar`（四级 / 动作 / 关闭） | 已有，不重复 |
| Kirigami `OverlaySheet` | `.../OverlaySheet.qml` | 有 dialog / popup；无 sheet | 按设计需要 |
| `FormCard` / `SettingsCard` | `kirigami-addons` `src/formcard/FormCard.qml` | 有 `form.rs` + `panel_row.rs` | 已有近似；先对照 |
| `AboutPage` | `kirigami-addons` `src/formcard/AboutPage.qml` | 无 | 立卡（小） |
| KFormat（字节 / 时长 / 相对时间） | `kcoreaddons` `src/lib/util/kformat.h` | 无统一格式化 | 立卡（小） |
| KIO（文件 / trash / remote） | `kio` | tp-b6 portal 文件选择；无 KIO 级 | 按队列 |
| KNotification / KStatusNotifierItem | `knotifications` / `kstatusnotifieritem` | tp-b7 通知客户端；托盘无 | 按队列 / Ether |
| KWallet（密钥） | `kwallet` | 无；Linux 有 portal `Secret` | 暂缓 |
| HIG（命令 / 内容 / 导航 / 无障碍） | `websites-hig-kde-org` | 无应用 HIG 文档（有设计正典） | 参考，不复制文本 |

## 三、本轮落地：tp-b9（KConfig 语义第一块）

**问题**：tp-b8 的 `settings_store` 只读用户文件；`sync()` 把整份内存文档写回，
外部进程在两次落盘之间改的键会被覆盖；也没有「系统默认层」——每个应用把默认值写死在
`get_*(key, default)` 里，DE 无法下发默认。

**落点**（`kanesumi-platform/src/settings_store/mod.rs`）：

- **系统默认层**：`$XDG_CONFIG_DIRS/<app_id>/settings.toml`（缺省 `/etc/xdg`），只读；
  取值顺序 **用户文件 → 系统默认 → 调用处缺省**，逐项回落。默认值不落进用户文件。
- `revert_to_default(key)`：删用户覆盖，回落到系统默认 / 调用处缺省。
- **合并落盘**：`sync()` 先重读磁盘，只把本进程 `pending` 里的键（写 / 删）合并上去；
  外部进程对其他键的修改、注释与未知键不丢；本进程改过的键以内存为准。
- `reload()` / `reload_if_changed()`：外部改动可被发现；有未落盘改动时返回 `SkippedDirty`，
  不静默丢用户输入。后者用 mtime + 长度的指纹，不读盘就能判断「没变」。
- `open_in(app_id, user_dir, defaults_file)`：测试 / 便携模式，不读环境变量。

**与 KConfig 的对照（差异是刻意的）**：

| KConfig | 本实现 | 为什么 |
|---|---|---|
| 默认值以 `[$d]` 合进同一文件 | 独立只读默认文件 | 用户文件只留用户改过的键，注释与归因清楚；不用教用户认 `[$d]` |
| 不可变键 `[$i]` | 未做 | 企业锁定场景，当前无消费者；立后续卡 |
| `KConfigWatcher` 依赖写方 `Notify` | mtime 指纹 + 显式 `reload_if_changed` | 不新增依赖（inotify crate），对任意写方都有效；代价是调用方要在节流点调用 |
| 多目录默认值合并 | 取 `$XDG_CONFIG_DIRS` 里**第一个存在**的文件 | 与 KDE 的常见用法一致；多目录逐键合并留待有需求 |
| 本地化条目 | 不做 | 文案在 `kanesumi-i18n`，设置文件不存译文 |

**应用侧用法**：

```rust
let store = SettingsStore::open("org.example.app")?;
let dark = store.get_bool("ui.dark", false); // 用户 → /etc/xdg/... → false
store.revert_to_default("ui.dark");          // 删用户覆盖（内存）
store.sync()?;                               // 只合并本进程改过的键
if let ReloadOutcome::Reloaded { changed_keys } = store.reload_if_changed()? {
    // 窗口重新获得焦点时调用；changed_keys 可用于局部刷新
}
```

**证据**（Arch Linux，2026-11-30）：

```text
cargo test -p kanesumi-platform
  lib: 14 passed; icons: 18 passed; settings_store: 15 passed
cargo test -p kanesumi-element --test api_surface
  1 passed（快照纯新增 7 行）
cargo clippy -p kanesumi-platform --all-targets
  本卡新增行 0 告警（既有 UnsupportedBackend / linux_backend 未使用告警不计）
```

新增测试覆盖：默认层逐项回落、用户覆盖、`revert_to_default`、合并落盘保留外部键与注释、
本进程键后写者胜、`reload_if_changed` 报告变更、脏时跳过、未变时安静。

## 四、Ether（桌面）候选清单（本轮不动）

只列机制与可抄点；「现状」据 Ether `docs/` 的既有记录，实施前仍需逐项核对。

| 机制 | KDE 源 | Ether 现状（据 docs） | 可抄什么 | 判定 |
|---|---|---|---|---|
| 窗口规则（按 app / 标题 / 类型匹配，动作：位置 / 层 / 焦点 / 装饰） | `KDE/kwin` | 未见「窗口规则」（grep 0） | 规则匹配模型、动作集合、持久化与冲突顺序 | 候选 P1 |
| 效果 / 脚本（插件式 effect、脚本 API） | `KDE/kwin` | 有部分动画 / 模糊，未见插件式 effect | effect 生命周期、脚本绑定面 | 候选 P2 |
| Panel / Containment / Widget 模型 | `KDE/plasma-workspace` | topbar / dock / tile wall 自研 | 布局持久化、插件发现、配置 UI | 参考 |
| KRunner（query → 多 provider 排序） | `KDE/krunner` | `fill_census` 已做功能对照 | provider 接口与排序，不重复普查 | 已普查 |
| KGlobalAccel（全局快捷键注册 / 冲突 / 默认绑定） | `KDE/kglobalaccel` | 媒体键已识别；**可配置绑定未实现**（`DECISIONS_2026-10-04.md` §Ⅰ 第 76–77 条） | 注册表、冲突解析、默认值 | 候选 P1 |
| KStatusNotifierItem（托盘） | `KDE/kstatusnotifieritem` | `2026-10-01_wiring_inventory.md` 已梳理，未见实现 | 协议端、菜单、激活 | 候选 P2 |
| KScreen（显示配置 / 热插拔持久化） | `KDE/kscreen` | 有 `DISPLAY_PLAN.md` | 配置模型与回滚 | 参考 |
| PowerDevil（抑制锁 / 策略） | `KDE/powerdevil` | 有电源页 + `ether-sysstate` | 抑制锁语义、策略优先级 | 参考 |
| KDecoration（服务端装饰插件） | `KDE/kdecoration` | Ether 走 CSD（tp-a1/a2） | 不适用 | 拒绝 |
| Breeze / Breeze 图标 | `KDE/breeze` / `breeze-icons` | 有 `assets/ether-theme` 正典 | 不抄资产 | 拒绝 |
| KWallet（密钥库） | `KDE/kwallet` | 无；Linux 有 portal `Secret` | 暂缓（portal 优先） | 暂缓 |

## 五、下一步（按 ROI）

1. **tp-b10 · KJob 级后台任务**（高）：`Platform::spawn_job(label, work)` + `JobHandle::cancel`
   + `PlatformEvent::{JobProgress, JobFinished}`；语义照 KJob 的 start / percent / cancel / result，
   实现自己写。应用侧不用再手搓线程与进度。
2. **tp-b11 · PlaceholderMessage + AboutPage**（小，可见）：空态与关于页是每个应用的固定件；
   照 Kirigami 的语义（图标 / 标题 / 说明 / 一个动作）用 Kanesumi 令牌重画，出截图验收。
3. **tp-b5 · KDBusService 级单实例 / 激活**（已立项）：照 Unique / Multiple、activateRequested、
   退出码与「先注册再解析命令行」的顺序；实现走 zbus，不复用 KDE 代码。
4. **KConfig 第二批**（低）：`[$i]` 不可变、KConfigSkeleton 式类型化设置项、运行时默认层重读。
5. **Ether**：把 §四 的 P1（窗口规则、KGlobalAccel）并入 Ether 计划；本轮不改。

## 六、边界

- 只做静态阅读：未运行 KDE 组件、未在 Plasma 会话里做行为探针、未改 Ether。
- 未逐文件通读 KDE；许可以各仓 `LICENSES/` 与文件头 SPDX 为准，HIG 文档许可未确认。
- 未做法务审查；LGPL 动态链接方案在本项目（Rust 自绘、无 Qt 依赖）不具可行性，故只取语义。
- tp-b9 的未做项：不可变键、类型化 schema、inotify/线程级 watcher、多目录默认值逐键合并、
  Windows 默认层（当前 `None`）。
