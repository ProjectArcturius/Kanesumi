# 入门：从模板到一个能安装的 Kanesumi 应用

面向第一次用 Kanesumi 写应用的人。按顺序做完，你得到的是一个**只依赖已发布 crate**、
在 KWin / GNOME / sway / weston 上都能起窗口的小应用，并带 `.desktop` 入口文件。

> 本文每条命令都在 2026-12-03 的 Arch Linux（rustc 1.95.0）上真跑过，命令、退出码与关键输出
> 记在 §十。**没跑过的命令在正文里直接标「未运行」**，不要当成已验证。
> 元素树写法与控件语义的权威文档是 `docs/DEV_GUIDE.md`；本文只讲「怎么起步」。

## 一、环境

- Linux Wayland 会话（KWin / GNOME / sway / weston 任一；Ether 也是 Kanesumi 的消费方）。
- Rust ≥ 1.88（Kanesumi 全链的 MSRV，参 `docs/third_party/reports/tp-d1.md` §三）。
- CJK 字体（例 `noto-fonts-cjk`）；应用经系统字体查找取字面，找不到会明确报错，不静默乱码。
- 运行库：`libwayland-client`、`libxkbcommon`、`libgbm`（与 `ldd` 输出一致，见 §十）。

```bash
rustc --version          # 实测：rustc 1.95.0
```

## 二、复制模板

模板在 Kanesumi 仓的 `templates/kanesumi-app/`。**复制到仓外**再用，这样才是在验证
「第三方项目只靠已发布 crate 能编过」：

```bash
cp -r <Kanesumi 检出>/templates/kanesumi-app ~/kt/tpl-test/
cd ~/kt/tpl-test/kanesumi-app
```

目录内容：

| 路径 | 说明 |
|---|---|
| `src/main.rs` | 完整应用：`TreeApp`、两页导航、表单、列表、系统通知，另带两条无合成器测试 |
| `Cargo.toml` | 只依赖发布名单内的 crate；`[patch.crates-io]` 指回本仓路径 |
| `packaging/*.desktop` / `*.service` | `kanesumi entry` 生成的入口文件 |
| `README.md` | 换应用时要改哪三处 |

## 三、依赖：发布名单与 `[patch.crates-io]`

`Cargo.toml` 里应用只写四条 registry 依赖：

```toml
[dependencies]
kanesumi-harness = "0.1"     # 外壳 + TreeApp + 元素树
kanesumi-controls = "0.1"    # 控件（按钮 / 输入框 / 列表 / form 页面语法）
kanesumi-core = "0.1"        # 主题令牌与基础类型
kanesumi-platform = "0.1"    # 与窗口无关的平台服务
```

其余 crate（canvas / element / anim / a11y / i18n / appmenu）经这四条传递引入。
发布名单是 **core / i18n / anim / canvas / render / element / a11y / controls / platform / harness /
appmenu** 共 11 个；`render` 是「上架但无 semver 承诺」的实现 crate，应用经 harness 使用。
`structure` 不发布（grid 求解器已并入 `element`），`gallery` / `cli` 是 `publish = false`。

**这些 crate 已于 2026-12-03 发布到 crates.io（`0.1.0`）**，新工程直接写 `"0.1"` 即可。
仓内模板仍用 patch 把 registry 依赖指到本地检出，方便在未发布改动上开发；复制到仓外后
只改这四行路径：

```bash
sed -i 's#path = "../../kanesumi-#path = "/绝对路径/Kanesumi/kanesumi-#' Cargo.toml
```

上架之后整段 `[patch.crates-io]` 删掉即可，应用代码与依赖声明都不用动。

## 四、构建与运行

```bash
cargo build --release
# 实测：Finished `release` in 39.65s（冷构建，14 核），二进制约 21.3 MiB（22 374 312 B）
./target/release/kanesumi-app-template
```

窗口是 720×700，首页是「新建条目」表单。没有 Wayland 会话时退出码 1 并给出原因：

```text
kanesumi-harness 异常退出: Wayland 连接失败（确认 WAYLAND_DISPLAY）：Could not find wayland compositor
```

无合成器测试（翻页 / 列表增删 / 输入回写 / 保存）也在模板里：

```bash
cargo test --release
# test result: ok. 2 passed; 0 failed; 0 ignored
```

## 五、代码导读

### 5.1 `TreeApp`

应用的唯一入口是 `TreeApp`（参 `DEV_GUIDE.md` §二）：

```rust
impl TreeApp for TemplateApp {
    fn config(&self) -> &AppConfig { &self.config }
    fn build(&mut self, tree: &mut Tree) { /* 建一次树 */ }
    fn on_action(&mut self, tree: &mut Tree, from: WidgetId, action: Action) { /* 控件动作 */ }
}
```

`main` 里两行：建 `TreeHost`、接平台服务、跑主循环：

```rust
let mut host = kanesumi_harness::TreeHost::new(TemplateApp::new());
host.enable_platform();          // 系统外观 + 平台服务（没有会话总线会自动退化）
kanesumi_harness::platform::run(Box::leak(Box::new(host)));
```

### 5.2 两页导航

两页都建好，切页只改容器的 `visible`（XAML `Collapsed` 语义）：树结构、控件身份、焦点顺序
都不重建。导航按钮用 `from` 区分是谁被点了：

```rust
tree.update_props(page_id, |p| p.visible = i == self.page);
```

### 5.3 表单

设置页 / 表单页用 `kanesumi_controls::form` 的语义块，不写坐标（参 `DEV_GUIDE.md` §二·五）：

```rust
let mut f = Form::new(parent);
f.page_title(tree, "新建条目");
f.labeled(tree, "条目文字", MetroTextBox::with_placeholder("…"), Some("说明"));
f.toggle(tree, "保存时发系统通知", self.notify_on_save, Some("说明"));
f.section(tree, "动作", false);
```

输入框内容经 `TextChanged` 回到应用状态，开关经 `SwitchToggled`，按钮经 `ButtonClicked`。
**每次动作后不要重建整棵树**：`tree.edit` 改控件、`tree.update_props` 改布局属性。

### 5.4 列表

```rust
let list = tree.insert_with(block, MetroList::new(rows), LayoutProps { height: Some(200.0), .. });
// 数据变了：
tree.edit::<MetroList, _>(list, |l, _| l.rows = rows.clone());
```

选中行经 `ListSelectionChanged(usize)` 回来；滚动、键盘导航、type-ahead 都在控件里。

### 5.5 平台服务

平台服务是**请求 / 事件**模型：发请求得 `RequestId`，结果经 `PlatformEvent` 回到
`TreeApp::on_platform_event`（参 `DEV_GUIDE.md` §5.7）。模板启动时查一次通知服务能力，
按钮再发一条真实通知：

```rust
self.caps_request = Some(platform.notification_capabilities());
let id = platform.notify(Notification::new("标题").with_body("正文"));
```

**服务不可用是正常结果**：`PlatformEvent::RequestFailed { error }` 里 `Unavailable` 表示这台
桌面没有该服务（没有会话总线、没有 portal、没有通知守护进程），应用只改状态行，不 panic、
不弹错窗。模板把结果写在窗口底部的「平台服务」一行。

## 六、单实例

```rust
AppConfig::new(APP_ID, "标题", EtherRole::Browser, 720.0, 700.0).with_single_instance()
```

- 首实例以 `app_id` 占会话总线名并导出 `org.freedesktop.Application`；
- 第二个实例把参数转成 `Open` / `Activate` 后**以 0 退出**，不建第二个窗口；
- 会话总线不可用 → 退化为「不单实例」，写一行诊断，应用照常起窗口。

实测：第二个进程 `SECOND_EXIT=0`，耗时 4 ms；首实例日志出现 `生命周期事件：Activated`。

## 七、窗口尺寸与长页面

元素树**目前没有滚动容器控件**（`MetroScrollView` 只服务旧 `App` 与 `MetroList` 内部）。
按 `form` 的约定：内容高于窗口时不要硬塞进定高 `Stack`，否则布局压缩会让每行文字被裁掉下半。
模板因此把两页都控制在 720×700 内（列表高 200）。要写长设置页，现阶段的可行做法是分页或
缩短内容，等元素树的滚动容器落地。

## 八、入口文件、运行时包与打包

### 8.1 `.desktop` / `.service`

用同一检出的 `kanesumi` 工具链生成（工具只写指定目录，不碰系统路径）：

```bash
cargo run -p kanesumi-cli -- entry org.example.kanesumi.template \
    --exec kanesumi-app-template --name "Kanesumi 应用模板" --dir packaging
desktop-file-validate packaging/org.example.kanesumi.template.desktop
```

生成的是 `DBusActivatable=true` 的桌面文件（`Exec` 仍保留作无总线回退）与
`org.example.kanesumi.template.service`。装到
`~/.local/share/applications/` 与 `~/.local/share/dbus-1/services/` 后生效（**未运行**：会改
当前用户桌面环境，需自行确认）。

### 8.2 运行时资源包 `kanesumi-runtime`

语言包与 `VERSION` 由系统包提供（`/usr/share/kanesumi/i18n/…`），应用包自己不带。
Arch 配方在 `packaging/kanesumi-runtime/PKGBUILD`（tp-d2 已实打并核对清单）：

```bash
cd packaging/kanesumi-runtime && makepkg -f        # 未在本轮重跑
sudo pacman -U kanesumi-runtime-0.1.0-1-any.pkg.tar.zst   # 未运行：装系统包需用户授权
```

没装运行时包时应用照常运行，文案回落 crate 内置的四语言资源；`kanesumi-i18n` 会在读不到
`/usr/share/kanesumi/VERSION` 时静默走下一级（参 `tp-d2.md` §三）。

### 8.3 deb

`kanesumi package` 出 deb 需要项目根有 `Kanesumi.toml`（`kanesumi new` 会生成）。本模板是
最小的 `cargo` 工程，没有放 `Kanesumi.toml`；要出 deb 时先 `kanesumi new` 一个项目再把
`src/` 与依赖搬过去，或在项目根补一份。**未运行**。

## 九、在三个桌面上验收

用 L3 的跨桌面门（`scripts/cross_de_gate.sh`，参 `docs/third_party/reports/tp-a7.md`）。
它用 `env -i` 起应用、每个案例独立 `HOME` / `XDG_RUNTIME_DIR` / `WAYLAND_DISPLAY`，
不碰在用会话；`--app` 换成你的二进制：

```bash
# 关键：清掉调用者的会话总线，避免无障碍的案例连进你在用的桌面
unset DBUS_SESSION_BUS_ADDRESS
bash scripts/cross_de_gate.sh ~/.local/state/kanesumi/tp-d3/gate \
    --app ~/kt/tpl-test/kanesumi-app/target/release/kanesumi-app-template \
    --only sway,weston,kwin --no-perf
python3 scripts/cross_de_gate.py ~/.local/state/kanesumi/tp-d3/gate
```

- `--only`：mutter 没有无头截图通道（tp-a7 §3.4），本机用 KWin 代 GNOME 侧。
- `--no-perf`：帧耗时场景要应用自己认 `KANESUMI_GALLERY_DRIVE`，第三方应用不认，跑 perf
  只会得到「无 perf 行」的失败，没有意义。
- `05-hover-close` 一步在无头下必然 skipped（没有指针注入口），判门器会逐条打印原因。

实测三个合成器都出了首屏图，判门退出码 0（截图路径见 `docs/third_party/reports/tp-d3.md` §四）。

## 十、实跑记录（2026-12-03）

| 命令 | 退出码 | 关键输出 |
|---|---|---|
| `rustc --version` | 0 | `rustc 1.95.0` |
| `cp -r …/templates/kanesumi-app ~/kt/tpl-test/` | 0 | 复制 6 个文件 |
| `sed -i` 改 `[patch]` 路径 | 0 | 四条 `path = "/home/rain/kt/l4d/…"` |
| `cargo build --release`（仓外，冷） | 0 | `Finished release in 39.65s`，二进制 22 374 312 B |
| `cargo test --release` | 0 | `2 passed; 0 failed` |
| `./target/release/kanesumi-app-template`（无 WAYLAND_DISPLAY） | 1 | `Wayland 连接失败（确认 WAYLAND_DISPLAY）` |
| `cargo run -p kanesumi-cli -- entry …` | 0 | 生成 `.desktop` + `.service` |
| `desktop-file-validate …desktop` | 0 | 无输出 |
| `cross_de_gate.sh --app … --only sway,weston,kwin --no-perf` | 0 | `[gate] 完成`；3 案例全 ok |
| `python3 scripts/cross_de_gate.py …` | 0 | `✓ 通过（含上面逐条列出的已声明跳过项）` |
| 单实例：第二个进程 | 0 | `SECOND_EXIT=0 ELAPSED_MS=4`，首实例 `Activated` |
| `makepkg -f`（运行时包） | 未运行 | 本轮未重跑；tp-d2 已实打 |
| `sudo pacman -U …`（装运行时包） | 未运行 | 装系统包需用户授权 |
| 装 `.desktop` 到 `~/.local/share/…` | 未运行 | 会改当前用户桌面 |

## 十一、常见坑

1. **文字被裁掉下半**：长页面塞进定高 `Stack` 被压缩。见 §七。
2. **`no matching package named kanesumi-harness`**：没写 `[patch.crates-io]`，或路径不对。
   路径是相对 `Cargo.toml` 的，复制到仓外后必须改。
3. **窗口开进了正在用的桌面**：验证时 `env -i` + 独立 `HOME` / `XDG_RUNTIME_DIR`，
   并清掉 `DBUS_SESSION_BUS_ADDRESS`；否则会连到用户会话的通知 / 单实例服务。
4. **通知发不出去**：先看状态行。没有会话总线 → `Unavailable`；有总线但没有通知守护进程
   → 也一样退化。这是正常路径，不要当崩溃处理。
5. **`cargo build` 把整个 Kanesumi 工作区拉进来**：模板 `Cargo.toml` 末尾的空 `[workspace]`
   就是为了让它独立构建，别删。
