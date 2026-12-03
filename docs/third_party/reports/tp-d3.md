# tp-d3：第三方应用模板 + 入门指南（2026-12-03）

> 分支 `tp/d3`，自 `origin/main` `349d4e9`。依赖 tp-d1 / tp-d2（`783cac4` 合入）与 tp-a7（`b55bb3f` 合入）已在 main。
> 机器：Arch Linux x86_64，rustc/cargo 1.95.0，14 核；独立 target `/home/rain/kt/target-l4d`。
> **本机有一个正在使用的 Plasma Wayland 会话**：全程未接管 DRM / seat、未向在用会话注入输入；
> 合成器与应用一律 `env -i` + 独立 `HOME` / `XDG_RUNTIME_DIR` / `WAYLAND_DISPLAY`。
> 截图与日志写在持久路径 `~/.local/state/kanesumi/tp-d3/`。

## 一、结论

**模板在仓外冷编通过（模板自身零告警，依赖里有 3 条既有告警；二进制约 21.3 MiB），在 sway / weston / KWin 三个合成器上各出首屏图，
判门器退出码 0；两条无合成器测试覆盖翻页 / 列表增删 / 输入回写 / 保存；单实例第二进程 4 ms 退出 0。**
但「只靠已发布 crate」这一层仍是**模拟**：Kanesumi 的 10 个 crate 尚未上传 crates.io，模板用
`[patch.crates-io]` 指回本仓路径；运行时包安装、deb 打包未运行（前者需用户授权）。

## 二、验收命令（原样 + 退出码 + 汇总行）

命令 1（任务书验收写法，`<bin>` = `kanesumi-app-template`）：

```text
$ cd ~/kt/tpl-test/kanesumi-app && cargo build --release
    Finished `release` profile [optimized] target(s) in 39.65s
EXIT=0
```

冷构建（模板自带 `target/` 为空，320 个依赖全部现编）。最终源（加了两条测试之后）的增量重建
0.8–0.9 s，最终二进制 22 374 312 B；仓外 `target/` 与独立 target 两份产物哈希一致
（`sha256 352af8c6…`）。

命令 2（任务书验收写法；实跑时补了三个参数，理由见下）：

```text
$ env -u DBUS_SESSION_BUS_ADDRESS bash scripts/cross_de_gate.sh \
    ~/.local/state/kanesumi/tp-d3/gate \
    --app ~/kt/tpl-test/kanesumi-app/target/release/kanesumi-app-template \
    --only sway,weston,kwin --no-perf
[gate] 完成；判门：python3 scripts/cross_de_gate.py …
EXIT=0（用时 91 s）
```

- `--only sway,weston,kwin`：任务书要求三个合成器；mutter 无无头截图通道（tp-a7 §3.4）。
- `--no-perf`：帧耗时场景要应用认 `KANESUMI_GALLERY_DRIVE`，第三方模板不认；不关会得到
  「无 perf 行 → 失败」，与被测对象无关。
- `env -u DBUS_SESSION_BUS_ADDRESS`：**门自身会把调用者的 `DBUS_SESSION_BUS_ADDRESS` 传进
  sway / weston 案例**（见 §七-1）；不清掉时应用会连进在用的 Plasma 会话。这是本书最危险的坑，
  已在报告第一节列出。

命令 3（判门）：

```text
$ python3 scripts/cross_de_gate.py ~/.local/state/kanesumi/tp-d3/gate
[1] 合成器案例    sway ok / weston ok / kwin ok（各 1 个 shots 案例）
[2] 剧本截图      三家 01/03/04/06/07/02 ok，05 悬停关闭键 skipped（无指针注入口，逐条打印原因）
[3] 帧耗时        未跑（--no-perf）
[4] 结论          ✓ 通过（含上面逐条列出的已声明跳过项）
EXIT=0
```

命令 4（模板自带的交互测试，仓外）：

```text
$ cd ~/kt/tpl-test/kanesumi-app && cargo test --release
test tests::nav_switches_pages_and_list_edits ... ok
test tests::typing_then_save_appends_entry ... ok
test result: ok. 2 passed; 0 failed; 0 ignored
EXIT=0
```

命令 5（入口文件，仓内）：

```text
$ CARGO_TARGET_DIR=/home/rain/kt/target-l4d cargo run --release -p kanesumi-cli -- \
    entry org.example.kanesumi.template --exec kanesumi-app-template \
    --name "Kanesumi 应用模板" --dir templates/kanesumi-app/packaging
已生成 templates/kanesumi-app/packaging/org.example.kanesumi.template.desktop
已生成 templates/kanesumi-app/packaging/org.example.kanesumi.template.service
EXIT=0
$ desktop-file-validate templates/kanesumi-app/packaging/org.example.kanesumi.template.desktop
EXIT=0（无输出）
```

命令 6（公共面闸门）：

```text
$ CARGO_TARGET_DIR=/home/rain/kt/target-l4d cargo test --release -p kanesumi-element --test api_surface
test result: ok. 1 passed; 0 failed; 0 ignored
EXIT=0
```

命令 7（模板 clippy，仓外）：

```text
$ cd ~/kt/tpl-test/kanesumi-app && CARGO_TARGET_DIR=/home/rain/kt/target-l4d \
    cargo clippy --release --all-targets
warning: struct `UnsupportedBackend` is never constructed
warning: constant `UNSUPPORTED_REASON` is never used
warning: fields `layer_shell` and `appmenu` are never read
EXIT=0
```

三条告警都来自依赖（`kanesumi-platform` 非 Linux 分支死代码、`kanesumi-harness` 未读字段，
与 tp-d1 / prior 报告同源），**模板自身零告警**。

## 三、改动文件与新增公共项

| 文件 | 性质 |
|---|---|
| `templates/kanesumi-app/src/main.rs` | 新增：`TreeApp` + 两页导航 + `form` 表单 + `MetroList` + 系统通知；含 2 条无合成器测试 |
| `templates/kanesumi-app/Cargo.toml` | 新增：4 条发布名单依赖 + `[patch.crates-io]` 指回本仓 + 空 `[workspace]` |
| `templates/kanesumi-app/README.md`、`.gitignore` | 新增 |
| `templates/kanesumi-app/packaging/org.example.kanesumi.template.desktop` | 新增：`kanesumi entry` 生成（`DBusActivatable=true`） |
| `templates/kanesumi-app/packaging/org.example.kanesumi.template.service` | 新增：同上 |
| `docs/GETTING_STARTED.md` | 新增：从复制模板到三个桌面验收 |
| `docs/DEV_GUIDE.md` | 只改 §二·四「当前限制」一段 → 改为发布状态 + 指向本指南 |
| `docs/third_party/reports/tp-d3.md` | 本报告 |

**新增公共项：无。** 模板只消费现有 API；`docs/API_SURFACE.txt` 未变（命令 6 通过）。
未改 `scripts/**`、`STATE` / `ROADMAP` / `BRANCHES` / `tasks/README`。

## 四、三个合成器的首屏截图

输出根：`~/.local/state/kanesumi/tp-d3/gate/cases/`

| 合成器 | 路径 | 看图结论 |
|---|---|---|
| sway | `sway-gpu-1x-shots/shots/01-first-screen.png` | 服务端装饰（sway 蓝条）；浅色主题（无 portal → 默认浅色）；表单页完整 |
| weston | `weston-gpu-1x-shots/shots/01-first-screen.png` | **客户端自绘外框**（`− □ ✕`）；浅色；文字无裁切 |
| KWin | `kwin-gpu-1x-shots/shots/01-first-screen.png` | Breeze 服务端装饰；**深色**（私总线上的 portal 报到 Dark）；表单页完整 |

补充（不属任务书要求的三个合成器，但为核对第二页与列表）：

- 列表页静态图：`~/.local/state/kanesumi/tp-d3/list-page/cases/kwin-gpu-1x-shots/shots/01-first-screen.png`
  —— 由**临时把初始页改成 1 的仓外副本**跑出（未提交，跑完已还原并重建）；列表两行、增删按钮、
  状态行「当前页：列表」都在图里。
- KWin 长跑 30 s（`~/.local/state/kanesumi/tp-d3/kwin-long/shots/t30.png`）：验证平台服务请求在
  私总线上最终停在哪一行（见 §七-3）。

看图发现并已修的两处（都不是框架缺陷，是模板自己的布局）：

1. 初版窗口 720×640、内容约 800 px：`form` 文档早就写着「长页面塞进定高 Stack 会被压缩，
   表现为每行文字被裁掉下半」—— 截图里 `保存时发系统通知` / `动作` / 按钮文字只有上半截。
   改为 720×700 并压缩表单（两个按钮同一行、去掉第二条说明），文字完整。
2. 初版「平台服务」行没限制长度，`Unavailable` 的总线地址把文字顶到窗口边缘被硬切；
   改为显示前 40 字（加省略号），完整原因仍在诊断日志里。

## 五、编译耗时与体积

| 项 | 值 |
|---|---|
| 仓外冷构建（`cargo build --release`，14 核） | **39.65 s**（cargo 自报；加测试前的那次冷构建，测试不参与 build） |
| 增量重建（只改 `src/main.rs`） | 0.8–0.9 s |
| 二进制 | 22 374 312 B（约 21.3 MiB） |
| 动态依赖 | `libxkbcommon` / `libgbm` / `libwayland-client` / `libdrm` 等（`ldd`） |
| 门用时（3 合成器 × 1 shots 案例） | 91–94 s（跑过三次） |

## 六、指南每一条命令的实跑记录

`docs/GETTING_STARTED.md` §十 与本节同源；下面只列差异与证据位置。

| 指南命令 | 实跑 |
|---|---|
| `rustc --version` | ✅ `rustc 1.95.0` |
| `cp -r <检出>/templates/kanesumi-app ~/kt/tpl-test/` | ✅ 6 个文件 |
| `sed -i` 改 `[patch]` 路径 | ✅ 四条绝对路径；随后冷编通过 |
| `cargo build --release` | ✅ 39.65 s |
| `./target/release/kanesumi-app-template`（无 `WAYLAND_DISPLAY`） | ✅ 退出码 1，`Wayland 连接失败（确认 WAYLAND_DISPLAY）` |
| `cargo test --release` | ✅ 2 passed |
| `cargo run -p kanesumi-cli -- entry …` | ✅ 实跑时加了 `CARGO_TARGET_DIR=/home/rain/kt/target-l4d`（本仓各道用独立 target 的规矩），命令其余部分原样 |
| `desktop-file-validate …` | ✅ 0 |
| `cross_de_gate.sh … --app …` | ✅ 0（含 `--only/--no-perf/env -u`，见 §二） |
| `python3 scripts/cross_de_gate.py …` | ✅ 0 |
| 单实例（指南 §六 的描述） | ✅ 第二个进程 `SECOND_EXIT=0 ELAPSED_MS=4`；首实例日志 `生命周期事件：Activated` |
| `makepkg -f` / `sudo pacman -U …` | ❌ 未运行（见 §八） |
| 装 `.desktop` 到 `~/.local/share/…` | ❌ 未运行（会改当前用户桌面，需用户自己确认） |

单实例实跑环境：`dbus-run-session` + sway 无头（`WLR_BACKENDS=headless`），两个进程同一
`HOME` / `XDG_RUNTIME_DIR` / 私总线；脚本在 `/home/rain/kt/tpl-test/single-instance.sh`（仓外，不提交）。

## 七、范围外发现（只记录，未改）

1. **跨桌面门会把调用者的会话总线传进 sway / weston 案例**（`scripts/cross_de_gate.sh`
   `launch_app`：`${DBUS_SESSION_BUS_ADDRESS:+…}`）。本机调用者的总线是 Plasma 会话，
   第一次跑时应用直接连上了用户的通知服务（截图状态行「通知可用（能力 13 项）」即为证据）。
   KWin / mutter 外面套了 `dbus-run-session`，不受影响。建议 L3：所有案例统一套私总线，
   或不把调用者的总线传进去。脚本由 L3 独占，本书未改。
2. **元素树没有滚动容器**：`kanesumi-controls/src/form.rs` 抬头要求「内容高于窗口时由调用方
   放进 `MetroScrollView`」，但后者只能通过旧 `App` 或列表内部使用，元素树里没有对应控件。
   结果是第三方写长表单只能分页或缩内容（模板即如此）。这是 P3 前值得补的一件。
3. **私总线上的通知能力请求会永久挂起**：本机
   `/usr/share/dbus-1/services/org.kde.plasma.Notifications.service` 的 `Exec` 是
   `plasma_waitforname org.freedesktop.Notifications`（等名字，自己不去占名）。在
   `dbus-run-session` 的私总线上，激活它之后 `GetCapabilities` 等不到应答；平台服务线程是
   串行的（`kanesumi-platform/src/lib.rs` 服务循环），于是后续请求一起被挡住。模板状态行停在
   「平台服务：查询通知能力…」——诚实但不好看。环境问题，不属本书。
4. **`docs/DEV_GUIDE.md` §二·五 的示例调用了 `tree.invalidate()`**，当前 `Tree` 没有无参
   `invalidate`（只有 `invalidate_measure / arrange / paint`，且都带 `WidgetId`）。照抄示例
   会编译失败。本书只许改「发布 / 模板」小节，未动该处。
5. **发布形态仍是模拟**：crates.io 上还没有这 10 个 crate，`[patch.crates-io]` 是拿本仓路径
   顶替 registry。真正的 P3 出口（只靠已发布 crate + 运行时包）要等上架，而 `canvas` 的包外
   资产（tp-d1 B1）与 `element → structure` 依赖（B3）仍挡着 harness / controls 的可发布。

## 八、四态

**✅ 实测通过**

- 仓外冷编（39.65 s，EXIT 0）与增量重建；二进制 22 374 312 B。
- 模板自带的 2 条无合成器测试（翻页、列表增删、输入回写、保存清空）。
- sway / weston / KWin 三个合成器首屏截图，三张都亲自看过（表单完整、装饰形态各异）；
  判门退出码 0。
- 单实例：第二进程 4 ms 退出 0，首实例收到 `Activated`。
- 无 `WAYLAND_DISPLAY` 时退出码 1 + 明确报错，不静默。
- `kanesumi entry` 生成 `.desktop` / `.service`，`desktop-file-validate` 退出码 0。
- 平台服务不可用路径：无总线时状态行写「通知不可用（不可用：会话总线连接失败…）」，应用仍可用。
- `api_surface` 闸门 1 passed（未新增公共项）。

**⚠️ 只编译或没测**

- 「只依赖已发布 crate」是 patch 模拟，不是真的从 crates.io 解析。
- 系统通知的**投递**（`NotificationShown`）没测：无头环境没有可用指针注入口，点不到「单独发一条
  通知」；只验证了启动时的能力查询（真实总线成功 / 无总线失败两条路径）。
- 门的 02–07 步截图只是「同一次首屏」的重复（模板不认 gallery 的实拍钩子），只能证明每一步都能
  起窗口，不能当「切主题 / 下拉 / 最大化」的验收。
- 列表页截图来自临时改初始页的副本（未提交）；交互本身由单测覆盖。
- GNOME / mutter 未跑（无无头截图通道）；真桌面（KWin 会话里手动启动）未跑。

**❌ 没做**

- 装 `kanesumi-runtime` 后启动（需用户授权 `pacman -U`）。
- `makepkg -f` 重跑与 deb 打包（`Kanesumi.toml` 没放进模板；`dpkg-buildpackage` 本机没有）。
- 装 `.desktop` / `.service` 到 `~/.local/share`（会改当前用户桌面）。

**🚫 已知不做 / 限制**

- 元素树没有滚动容器，模板把内容控制在 720×700（指南 §七 写明）。
- 模板不做多窗口、不做自绘标题栏、不做应用设置持久化（这些在 `DEV_GUIDE.md` 各自有专节）。
