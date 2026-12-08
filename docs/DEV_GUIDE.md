# Kanesumi 开发者文档（DEV_GUIDE）

> 面向在 Kanesumi 上**开发应用**与**扩展控件库**的开发者。工程指引/构建命令见
> `CLAUDE.md`；设计语言正典见 Ether monorepo 仓根 `KANESUMI_DESIGN.md`；
> 控件规格见 `docs/CONTROL_SPEC.md`。本文档回答「怎么写、怎么跑、怎么调」。

---

## 一、这是什么

**Kanesumi（矩隅）**是 Ether 扇区的**原生应用 Runtime**（Rust SDK）。它把
「设计语言 tokens + 控件库 + 布局引擎 + 渲染管线 + 进程外壳」打包成一条
`App trait`：应用只描述**状态与绘制命令**，外壳负责 Wayland 连接、输入、
逐帧驱动与渲染。

一个 Kanesumi 应用 = 一个实现 **`TreeApp`** 的 Rust 结构体 + 一个 `TreeHost`。
新应用与迁移应用**一律走元素树**（§二，推荐写法）；旧手写几何的 `App` 接口仅维护存量
（见文末「附：旧 App 接口」）。

```
┌──────────────────────── 应用层（你的代码）────────────────────────┐
│  App trait 实现：状态 → App::render() → Scene 命令                 │
└──────────────────────────────┬───────────────────────────────────┘
                               │ Scene + TextEngine + MetroTheme
┌──────────────────────────────▼───────────────────────────────────┐
│  kanesumi-harness（进程外壳）                                      │
│  sctk Wayland 客户端 · ETHER_ROLE 分派 · 输入/IME · AppMenu · 渲染  │
└──────────────────────────────┬───────────────────────────────────┘
                               │ wgpu 离屏 → 读回 → wl_shm 提交
┌──────────────────────────────▼───────────────────────────────────┐
│  合成器（Ether / Plasma）—— 标准 Wayland 协议                      │
└──────────────────────────────────────────────────────────────────┘
```

---

## 二、元素树应用（推荐写法）

Ether 已规定**新应用 / 迁移应用一律走元素树**（参 Ether `docs/SYSTEM_APPS_PLAN.md` §Ⅰ）。
元素树是框架持有的保留树：应用只建树、挂控件、响应动作；命中 / 焦点 / 悬停 / 损伤 / IME
上下文全部由树负责。参照实现（先读这三个，照抄结构）：
`kanesumi-gallery/examples/tree_minimal.rs`（最小）、`tree_demo.rs`（表单 + 弹层对话）、
`virtual_list.rs`（虚拟化长列表）。

### 2.1 最小 TreeApp

下面这段与 `kanesumi-gallery/examples/tree_minimal.rs` 的 `TreeApp` 实现逐行同源：

```rust
use kanesumi_controls::{ButtonClicked, MetroButton};
use kanesumi_core::{MetroTheme, ThemeColor};
use kanesumi_harness::element::widgets::{Border, Label, Stack};
use kanesumi_harness::element::{Action, Insets, Tree, WidgetId};
use kanesumi_harness::{AppConfig, EtherRole, TreeApp};

struct Counter {
    config: AppConfig,
    theme: MetroTheme,
    value: u32,
    label: Option<WidgetId>,
}

impl TreeApp for Counter {
    fn config(&self) -> &AppConfig {
        &self.config
    }

    fn theme(&self) -> MetroTheme {
        self.theme
    }

    fn build(&mut self, tree: &mut Tree) {
        let page = tree.insert(
            tree.root(),
            Border::new()
                .background(ThemeColor::Background)
                .padding(Insets::all(24.0)),
        );
        let col = tree.insert(page, Stack::column().with_spacing(12.0));
        tree.insert(
            col,
            Label::new("最小元素树应用").style(self.theme.typography.title),
        );
        self.label = Some(tree.insert(
            col,
            Label::new(format!("计数：{}", self.value)).color(ThemeColor::OnSurfaceVariant),
        ));
        tree.insert(col, MetroButton::accent("加一"));
    }

    fn on_action(&mut self, tree: &mut Tree, _from: WidgetId, action: Action) {
        if action.is::<ButtonClicked>() {
            self.value += 1;
            if let Some(id) = self.label {
                tree.edit::<Label, _>(id, |l, _| l.text = format!("计数：{}", self.value));
            }
        }
    }
}
```

外壳接线（完整含 `--snapshot` 见示例文件）：

```rust
fn main() {
    let app = Counter { /* config / theme / value / label，见示例构造 */ };
    let mut host = kanesumi_harness::TreeHost::new(app);
    host.enable_platform(); // 跟随系统外观；不调则只用应用自己的 theme()（见 2.3）
    kanesumi_harness::platform::run(Box::leak(Box::new(host)));
}
```

### 2.3 跟随系统外观（深色 / 强调色 / 减少动效）

`host.enable_platform()` 一次接上平台服务：启动时读**全量**外观，之后订阅门户变化。
取值按五级优先级（`docs/third_party/ARCHITECTURE.md` §3），**逐项**记来源，没人给时才用默认：

1. 显式覆盖 `KANESUMI_COLOR_SCHEME`（`dark`/`light`）、`KANESUMI_ACCENT`（`RRGGBB`）、
   `KANESUMI_REDUCED_MOTION`（`0`/`1`）、`KANESUMI_CONTRAST`（`high`/`normal`）；
2. 应用固定值（应用主动不跟随系统时自己在 `theme()` 里定，不调 `enable_platform`）；
3. xdg-desktop-portal `org.freedesktop.appearance`：`color-scheme`、`accent-color`、`contrast`、
   `reduced-motion`（`0` = 无偏好，**不等于**浅色）；
4. Ether 配置 `~/.config/ether/theme.toml`（只在 Ether 上读）；
5. Kanesumi 默认（浅色 + 暮蓝）。

主题变化由 `TreeHost` 自己推进树与 `on_theme`，应用不必轮询；「减少动效」落到
`kanesumi_anim::motion::duration(base)`（开关打开时时长归零、一步到终值）。
诊断：`PlatformEvent::AppearanceInvalidated` 只表示「变了，请重读」，全量值走
`PlatformEvent::AppearanceChanged` —— 增量无法区分「清空」与「未变」。

运行：`cargo run -p kanesumi-gallery --example tree_minimal`（Ether 会话内任意支持
xdg-shell 的合成器），或 `-- --snapshot out.png 1` 出 PNG。

### 2.2 TreeApp 钩子职责

| 钩子 | 何时用 |
|---|---|
| `config()` | 必填：返回 `AppConfig`（app_id / 标题 / 角色 / 逻辑尺寸）。 |
| `theme()` | 初始主题（默认 `MetroTheme::ether_dark()`）。之后系统主题由 `TreeHost` 直接推给树。 |
| `build(tree)` | 启动时建树一次：把页面挂到 `tree.root()` 下。 |
| `on_action(tree, from, action)` | 控件动作回调（`action.is::<T>()` / `downcast_ref`）；用 `tree.edit::<T>(id, ..)` 改控件。 |
| `tick(tree, dt)` | 非控件状态（时钟 / 后台任务结果）每帧写回树。 |
| `on_key(tree, key, mods)` | 应用级快捷键，**仅当没有任何控件**处理该键时到达（XAML `KeyboardAccelerator`）。 |
| `on_theme(theme)` | 系统主题变更通知；树已自行重排重画，仅当 App 自持颜色时才需要处理。 |
| `font_path()` | 指定字体路径（默认系统查找，不得静默回退）。 |
| `app_menu()` / `on_menu_command()` | 全局应用菜单（§5.5）。 |
| `floating_layers()` / `build_floating()` | 独立 layer 表面（Launcher / 面板），每层一棵独立树。 |

**定时器与重绘**：控件在 `paint` / `event` 里经 `ctx.request_timer(secs)` 申请低频唤醒
（光标闪烁、延时提示），`TreeHost` 驱动 `Tree::tick_timers`，等待期不占帧（`Tree::next_timer`
供外壳安排唤醒）。`Widget::paint_after` 是控件绘制阶段，在本节点子内容之后追加命令
（滚动条叠在内容上、焦点环等），由树统一拼接。

**工具提示**：给任意元素挂一行提示文字即可，显隐与计时由框架负责（不抢焦点、不吃输入）：
`tree.set_tooltip(id, "全屏 (F11)")`（空串 / `clear_tooltip` 清除）。指针静止或键盘焦点
停留满 500 ms 显示（再现 100 ms、5 s 消失、离开 / 按下即消失，常量在
`kanesumi_core::interaction`；参 `CONTROL_SPEC.md` §48）——应用不要自己开提示弹层。

**动画写法（新入口）**：用 `UpdateCtx::animate(&mut anim)`（`anim: kanesumi_anim::Animation`，
即 `Progress` / `MetroAnim` / `SpringAnim`）推进 —— 框架按**真实时钟**求值、未到稳态**自动登记
下一帧**，因此**不再需要手动 `ctx.request_anim_frame()`**；推进后调 `ctx.invalidate_paint()`
重画（动画只动视觉属性，不得触发量测）。`VisualState::tick` 已迁移到该入口，交互控件的
hover/press 过渡无需各自处理。低频唤醒仍用 `ctx.request_timer(secs)`（等待期不占帧）。
参 `ELEMENT_TREE.md` §Ⅴ-bis（帧调度）/ §Ⅴ.1。

### 2.3 布局与容器

- **`LayoutProps`**（框架级属性）：`margin / width / height / min / max / h_align / v_align /
  grow / shrink / visible`。子矩形一律被框架夹紧进父槽位，「按钮飞出窗口」在结构上不可能
  （参 `ELEMENT_TREE.md` §Ⅳ.2、§Ⅳ.3）。`grow` 只对 `Stack` 父有效（吃掉剩余主轴）。
- **`Stack::row()` / `Stack::column()`**：唯一的一维布局容器，`with_spacing` 设间距。
- **`MetroScrollView`**：放不下就有滚动。子节点以视口宽、无界高量测，框架的容器裁剪同时
  约束绘制与命中（画不到、也点不到视口外的子节点）；滚轮与「焦点进入视口外后代时自动
  bring-into-view」内建。

  ```rust
  let sv = tree.insert(col, MetroScrollView::default());
  tree.insert(sv, Stack::column());   // 内容挂在滚动容器下
  ```

- **`ItemsRepeater`**：长列表虚拟化（Librarian 一个目录几千项、Launcher 全部应用几百项）。
  容器在 `measure` 前经 `Widget::realize` 按有效视口向 `ItemFactory` 要行、回收离开视口的行——
  **子节点是数据在视口内的投影，不是全量数据**（参 `ELEMENT_TREE.md` §Ⅳ-bis）。应用侧只需：

  ```rust
  let factory = SampleFactory { data };
  tree.insert_with(
      col,
      ItemsRepeater::stack(56.0, factory),
      LayoutProps { grow: 1.0, ..LayoutProps::default() },
  );
  ```

  容器自己实现 realize 钩子；钩子签名如下（框架机制，应用一般不必直接实现）：

  ```rust
  pub trait Widget {
      fn realize(&mut self, _ctx: &mut RealizeCtx) {}
      fn wants_realize(&self) -> bool { false }
  }
  ```

  完整示例见 `kanesumi-gallery/examples/virtual_list.rs`（一万行）。
- **`Grid`**（二维排布）：轨道 `Fixed` / `Auto` / `Star`，子节点的单元用**附着属性**
  `LayoutProps::in_cell(行, 列)`（XAML `Grid.Row/Column`；跨度再链 `.spanning(r, c)`），
  应用不写任何行列坐标。设置页那种「标签一列、控件一列」的表单直接这么写：

  ```rust
  use kanesumi_harness::element::widgets::Grid;
  use kanesumi_harness::element::LayoutProps;

  // 左列标签宽 140 固定，右列吃满剩余；行数不用声明，内容几行就几行。
  let form = tree.insert(col, Grid::form(140.0).with_gap(8.0, 16.0));
  tree.insert_with(form, Label::new("设备名称"), LayoutProps::in_cell(0, 0));
  tree.insert_with(form, MetroTextBox::new(), LayoutProps::in_cell(0, 1));
  tree.insert_with(form, Label::new("蓝牙"), LayoutProps::in_cell(1, 0));
  tree.insert_with(form, MetroCheckBox::new("启用蓝牙"), LayoutProps::in_cell(1, 1));
  ```

  三条语义要先知道：① 量测期 `Star` 只按内容贡献、排布期才瓜分真实空间，所以放进 `Stack`
  不会抢满整行；② 子节点落在声明轨道之外时按**隐式 `Auto` 轨道**补出（CSS 网格语义），
  不会叠在同一格；③ 空白处不命中，与 `Stack` 一致。
  完整可跑的样子见 `kanesumi-gallery/examples/grid_form.rs`（一张设置页，全页零手写坐标，
  `--snapshot out.png 1` 可出图）。等宽方格（键盘区 / 磁贴墙）仍用
  `kanesumi-structure::UniformGrid`；参 `CONTROL_SPEC.md` §33。

### 2.4 颜色只用 `ThemeColor` 令牌
元素树页面**禁止写颜色字面量**：`Border::background` / `Label::color` 接受 `impl Into<Brush>`，
主题色一律写 `ThemeColor::*`（`Brush` 在**绘制时**按当前主题解析，主题一换自然跟随）：

```rust
tree.insert(col, Label::new("标题").style(self.theme.typography.title));
tree.insert(
    col,
    Label::new("副标题").color(ThemeColor::OnSurfaceVariant),
);
```

只有真正不随主题变的颜色（品牌色、图片底板）才用字面量 `Color`。为什么：字面量会把
「深 ↔ 浅、换 accent」切主题时的旧值冻进树里，出现「深字压深底」。参 `Brush` 文件头说明
（`kanesumi-core/src/brush.rs`）。

### 2.5 弹层（overlay / xdg_popup）

下拉菜单、选择器浮层、TeachingTip、对话框都是**覆盖层**节点：`tree.open_popup` 把整棵子树挂到
`overlay`（内容之后绘制、之前命中），位置按触发器 `rect` 用 `place_popup` 算；LightDismiss /
模态由 `PopupSpec` 声明。关闭经 `tree.close_popup(id)`，锚点控件会收到 `PopupDismissed` 动作。

```rust
let panel = tree.open_popup(
    Border::new()
        .background(ThemeColor::Surface)
        .stroke(ThemeColor::Divider, 1.0)
        .padding(Insets::all(20.0)),
    PopupSpec { modal: true, ..PopupSpec::default() },
);
// 在 panel 下挂内容；关闭：tree.close_popup(panel)
```

控件层 `MenuFlyout::open(ctx, items, keyboard)` / `open_at` 就是这样把菜单挂上覆盖层的
（`kanesumi-controls/src/menu_flyout.rs`）。

**顶栏 / Dock 上的菜单**（30px 矮表面放不下菜单）：由外壳在该表面之外开一个 `xdg_popup`
（父 = layer 表面，经 `get_popup`）承载，点外部按合成器 `popup_done` 关闭。完整验收见
`kanesumi-gallery/examples/popup_demo.rs`，协议细节参 Ether `docs/POPUP_PLAN.md`
与 `ELEMENT_TREE.md` §Ⅴ.2。

### 2.6 内容槽（控件里放任意元素）

控件**不是只能吃字符串**：往按钮这类控件节点下挂子节点，子节点就是它的内容（对应 XAML
`Button.Content` 为任意元素时的语义）。图标 + 文字的按钮因此不需要自造控件：

```rust
let share = tree.insert(col, MetroButton::new("分享设备设置")); // label 仍是读屏名字
let row = tree.insert(share, Stack::row().with_spacing(6.0));
tree.insert_with(row, Image::svg(icon_path).size(16.0, 16.0), LayoutProps { v_align: Align::Center, ..LayoutProps::default() });
tree.insert_with(row, Label::new("分享"), LayoutProps { v_align: Align::Center, ..LayoutProps::default() });
```

弹层类内容的推荐写法是 `show_modal_with`（开 + 定位 + 填内容一次写完）；手里已有弹层 id 时用 `ctx.insert_child(id, w)` / `ctx.insert_child_with(id, w, props)` —— **不要**为放一个控件回到外壳层拿 `host.parts_mut()`，那等于把树的可变引用漏给应用代码。

三条规则先知道：

1. **有子节点时标签不再绘制**，但 `label` 仍是**无障碍名字**（否则图标按钮在读屏里是无名按钮）；
2. 内容排进控件内边距之内的矩形（按钮 `8,5,8,6`），由控件自己的 `arrange` 决定 —— 应用只写布局属性；
3. **点击内容 = 点击控件**：事件从命中节点冒泡到祖先，按钮照常发 `ButtonClicked`。

内容槽目前实装在 `MetroButton`、`MetroCheckBox`（勾选框右侧那一列吃内容）与 `MetroDialog`（标题之下、按钮行之上的内容区，盒体高度随内容自适应）：
`kanesumi-controls/src/button.rs` / `check_box.rs` 的「内容槽」一节。其他控件按同一套路推广
（`measure` 按子节点量测 → `arrange` 排进内容列 → `paint` 只画 chrome、标签让位但保留为
无障碍名字）。样板见 `kanesumi-gallery/examples/grid_form.rs` 的「分享」按钮。

#### 对话框的两区：内容区与命令区

对话框按子节点的**布局角色**分区，应用只填 `DialogButtons`，按钮由框架插成真节点：

```rust
let mut dlg = MetroDialog::new("重命名", "");
dlg.buttons.primary = Some("确定".into());
dlg.buttons.close = Some("取消".into());
dlg.buttons.default_button = DialogDefaultButton::Primary;
dlg.show_modal_with(ctx, |ctx, popup| {
    // 归位到内容区（role 默认 Normal，与 Content 同义；分区只看 Commands）
    ctx.insert_child(popup, MetroTextBox::with_placeholder("新名称"));
});
```

| 角色 | 谁排 | 排到哪 |
|---|---|---|
| `Normal` / `Content` | 对话框 | 标题之下、按钮行之上的内容区（宽度 = 盒宽 − 48，高度随内容） |
| `Commands` | 对话框 | 右下按钮行：从右缘往左紧排，每个 130×32、间距 2（`Close` 恒最右） |

- 按钮**不要自己插**：`show_modal*` 已按 `DialogButtons` 插好（`MetroDialogButton`，槽位身份随
  action `DialogResult(slot)` 报回来）。自己再插一份就会多出按钮。
- 要在命令区放**自定义**控件（例如「记住我的选择」勾选框），插入时写
  `LayoutProps::default().in_role(LayoutRole::Commands)`；命令区按声明序**左→右**排、也按这个序进 Tab。
- 激活（点击 / Enter / Space）由按钮自己发 `DialogResult` 并关闭弹层；`Esc` 由对话框本体发
  `DialogResult(Close)`。应用只需在 `on_action` 里按 `DialogButton` 分支。
- 键盘：打开即聚焦默认按钮，`←/→` 在命令区里循环移动（挪的是框架焦点，不另记「当前按钮」）。

### 2.7 键盘

外壳把 wl_keyboard 经 xkbcommon 语义化后的 keysym 映射为 `Key`（`platform::map_key`）。
应用与控件匹配**语义键**，不再比原始码。全表：

| `Key` | 来源 / 说明 |
|---|---|
| `Char(char)` | 可打印字符，含空格 `' '`、Shift 符号、小键盘。 |
| `Enter` | Return / KP_Enter。 |
| `Backspace` / `Delete` | 退格 / 删除。 |
| `Escape` | Esc（弹层关闭也由框架处理）。 |
| `Tab` | 框架级焦点遍历；控件**不要**消费（`ELEMENT_MIGRATION.md` §3）。 |
| `Space` | 语义化空格（合成事件 / 无 IME 组字）；外壳对可打印空格仍投 `Char(' ')`，TextBox 与所有「Space 激活」控件按 `Char(' ')` 识别。 |
| `Insert` | X11 `0xff63`。 |
| `Home` / `End` | 行首 / 行尾。 |
| `PageUp` / `PageDown` | 翻页（CalendarView 换月即用它）。 |
| `Left` / `Right` / `Up` / `Down` | 方向键。 |
| `F(1..=12)` | 功能键 F1..F12（重命名 F2 / 刷新 F5）；F13+ 落 `Unknown`。 |
| `Unknown(u32)` | 未分类，透传原始 keysym。 |

### 2.7 测试与验收

控件与页面用 `kanesumi_element::testing::TestHarness` 做**无窗口**交互测试（注入指针 / 按键 /
IME 提交，断言树状态与动作）：

```rust
use kanesumi_element::testing::TestHarness;

let mut h = TestHarness::new(400.0, 300.0);
let id = h.tree.insert_with(h.root(), MetroButton::new("确定"), /* LayoutProps */);
h.frame();
h.click(id);                       // 命中 / 按下 / 释放 / 出一帧
assert!(h.take::<ButtonClicked>().iter().any(|(w, _)| *w == id));
h.key(Key::F(5));                  // 语义键直接注入
```

视觉核对用 `kanesumi_harness::snapshot::render_png`（**跨平台**，不开窗，走真实 CPU
光栅器，产 PNG）：

```rust
let (w, h) = kanesumi_harness::snapshot::render_png(
    &mut host, &engine, Size::new(420.0, 300.0), 1.0 /* scale */, 3 /* frames */,
    std::path::Path::new("out.png"),
)?;
```

`tree_minimal.rs` / `tree_demo.rs` / `virtual_list.rs` 都带 `--snapshot` 子命令，照抄即可。

### 2.8 禁止事项

| 禁止 | 改用 |
|---|---|
| 手算 `Rect::new` 几何做命中测试 | 把控件挂进树，命中由框架按布局产物判定（`tree.hit` / 事件路由）。 |
| 渲染期读指针坐标判悬停 | `ctx.state().hovered` / `Event::PointerEnter` / `PointerLeave`。 |
| 写死颜色字面量 | `ThemeColor` 令牌（`Brush`），绘制时按当前主题解析。 |
| 诊断写 `/tmp` 套接字 / tmpfs | 持久路径 `~/.local/state/`。 |
| 每帧重建整棵树 / 重算布局 | `build` 建树一次，动作里 `tree.edit` 改状态；布局只算脏子树。 |
| 控件消费 `Key::Tab` / `Key::Escape` | 留给框架焦点遍历与弹层关闭。 |

---

## 二·四、`kanesumi` 工具链：从空目录到 deb

```bash
cargo run -p kanesumi-cli -- new myapp      # 或安装后直接 kanesumi new myapp
cd myapp
kanesumi run                                # 开发循环（cargo run）
kanesumi package                            # 出 deb 到 dist/
```

| 子命令 | 作用 |
|---|---|
| `new <名字> [--app-id <反域名>] [--dir <目录>] [--template blank\|settings]` | 建项目：`Kanesumi.toml` + `Cargo.toml` + `src/main.rs`。`blank` 是最小骨架；`settings` 直接给一页设置页（页标题 / 分区 / 滑杆行 / 开关行 / 链接行 / 按钮行 / 说明），两块模板都实测可编译 |
| `check` | 只校验项目文件并打印解析结果 |
| `build [--release]` | `cargo build` |
| `run` | `cargo run` |
| `package [--no-build] [--out <目录>]` | 构建 + 打 deb |

**`Kanesumi.toml` 一个文件两头用**：`[package]` 段管 deb（包名 / 版本 / 修订号 / 架构 / 维护者 /
apt 依赖），其余段（`[identity]` `[role]` `[entry]` `[capabilities]` `[presentation]`）原样成为
安装后的 `/usr/share/ether/manifests/<app_id>.toml`（schema 参 `docs/PACKAGING_PLAN.md` §三）。

产物布局（`dist/<app_id>_<版本>-<修订>_<架构>.deb`）：

```
usr/bin/<entry.binary>
usr/share/ether/manifests/<app_id>.toml
usr/share/applications/<app_id>.desktop
usr/share/icons/hicolor/scalable/apps/<图标>.svg    # 有 assets/<图标>.svg 才带
```

**打包不需要 `dpkg-deb`**：deb 就是 ar + tar + gzip，工具链自己写（`kanesumi-cli/src/deb.rs`），
所以 Windows 开发机也能出包；已用真机 `dpkg-deb -I/-c` 验证过 control 与数据树。

**发布状态与第三方模板**：发布名单是 core / i18n / anim / canvas / render / element / a11y /
controls / platform / harness / appmenu 十一个 crate（`render` 是实现 crate，上架但不承诺稳定；
`structure` 不发布、`gallery` / `cli` 是 `publish = false`，参 `docs/third_party/reports/tp-d1-final.md`）。
截至 2026-12-03 尚未上传 crates.io，所以 `new` 生成的 `Cargo.toml` 仍写 git 依赖，
本仓内开发改成 `path = "../../..."`。对外定位、11 个 crate 的分工与 0.1.0 稳定性口径见仓根
`README.md`（豁免清单同步在 `docs/API_STABILITY.md` §五-2），逐版本能力与已知缺口见 `CHANGELOG.md`；
真实上传步骤见 `docs/RELEASE_0.1.0.md`（只写命令，未执行）。
完整的第三方起步路径（仓外模板、发布名单依赖 + `[patch.crates-io]` 模拟已发布、`.desktop` /
`.service` 生成、运行时包、三个桌面上的验收）见 **`docs/GETTING_STARTED.md`**；
模板在 `templates/kanesumi-app/`。

## 二·五、写一个设置页（页面语法 `form`）

设置页 / 偏好页 / 表单页的结构是高度重复的：**分区标题 → 一行一个设置项 → 标签在上、控件在中、
说明在下**。这套结构不再由各应用自己画，走 `kanesumi_controls::form`（规格参 `CONTROL_SPEC.md` §49）。

```rust
use kanesumi_controls::form::{self, Form};
use kanesumi_controls::FormLinkClicked;

impl TreeApp for SettingsPage {
    fn build(&mut self, tree: &mut Tree) {
        // 内容列：普通 Stack，宽度策略由外层决定（设计宽 form::COL_WIDTH）。
        let col = tree.insert_with(
            tree.root(),
            Stack::column(),
            LayoutProps { width: Some(form::COL_WIDTH), ..LayoutProps::default() },
        );

        let mut f = Form::new(col);
        f.page_title(tree, "显示");
        f.section(tree, "亮度", true);                       // 首节：上距 4
        f.slider(tree, "屏幕亮度", "60%", 0.6, 0.0, 1.0, Some(0.01), None);
        f.toggle(tree, "自动亮度", self.auto, Some("随环境光调整"));
        f.section(tree, "夜间模式", false);                   // 其后各节：上距 36
        f.toggle(tree, "定时开启", self.schedule, None);
        f.note(tree, "夜间模式在日落后自动生效。");
        f.section(tree, "更多", false);
        f.link(tree, "声音设置", "sound");                    // 投 FormLinkClicked{target:"sound"}
        f.button(tree, "重置显示设置", Some("只影响本页，不影响其他页面。"));
    }

    fn on_action(&mut self, tree: &mut Tree, _from: WidgetId, action: Action) {
        if let Some(link) = action.downcast_ref::<FormLinkClicked>() {
            self.navigate(&link.target);                     // 跳转键 → 应用自己的路由
            tree.request_full_repaint();                     // 整页换内容：全幅重绘
        }
    }
}
```

「相关设置」栏（右栏 / 窄窗时移到内容列下方）：

```rust
form::related(
    tree,
    col,
    &[("相关设置", &[("声音", "sound"), ("电源", "power")])],
    Some(form::RELATED_WIDTH),   // None = 随内容列宽拉伸
);
```

### 从 settings 的私有 `grammar` 迁过来（逐项对照）

| 旧（`settings/src/window/grammar.rs`） | 新（`kanesumi_controls::form`） |
|---|---|
| `grammar::Col::new(parent)` | `Form::new(parent)` |
| `col.nested(parent)` | `form.nested(parent)` |
| `grammar::page_title(tree, &mut col, t)` | `form.page_title(tree, t)` |
| `grammar::section(tree, &mut col, t, first)` | `form.section(tree, t, first)` |
| `grammar::toggle_item(tree, &mut col, l, on, desc)` | `form.toggle(tree, l, on, desc)` |
| `grammar::toggle_item_desc(…)` | `form.toggle_desc(…)` |
| `grammar::button_item(tree, &mut col, desc, l)` | `form.button(tree, l, desc)` |
| `grammar::labeled(tree, &mut col, l, ctrl, desc)` | `form.labeled(tree, l, ctrl, desc)` |
| `grammar::info_item(…)` | `form.info_item(…)` |
| `grammar::note(tree, &mut col, t)` | `form.note(tree, t)` |
| `grammar::link(tree, &mut col, t, NavTarget)` | `form.link(tree, t, "键")` → `FormLinkClicked` |
| `grammar::slider_item(…)` | `form.slider(…)` |
| `grammar::row_block(tree, &mut col, mb)` | `form.row_block(tree, mb)` |
| `grammar::related(tree, parent, sections, w)` | `form::related(tree, parent, sections, w)` |
| `grammar::ToggleSwitch`（自绘开关，142 行） | 删除 → `MetroSwitch`（`form::toggle` 内部就是它） |
| `grammar::GrammarButton`（自绘按钮，60 行） | 删除 → `MetroButton` |
| `grammar::GrammarLink`（自绘链接，48 行） | 删除 → `MetroFormLink` |
| `s_ptitle / s_section / s_label` | `form::s_page_title / s_section / s_label` |
| `c_btn / c_stroke`（字面色） | `ThemeColor::{ControlFill, ControlStroke}` |
| `c_ink / c_accent` | `ThemeColor::{OnSurface, Primary}` |
| `Col` 的 CSS 外边距折叠 | 内建，页面不用管 |
| `NavTarget` 枚举 | 应用侧把字符串键映射到自己的枚举（`FormLinkClicked{target}`） |
| `raster_icon`（图标光栅） | 仍留应用侧（`ether-assets`），`form` 不收图标 |

迁移演练见 `kanesumi-gallery/examples/form_theme_page.rs`——它把 settings 的「个性化 · 主题」页
按上表原样搬了一遍，页面逻辑（读写 `theme.toml` 的 `dock_autohide`、深浅单选、两枚相关设置链接）
一字未改。
### 迁移注意：控件身份也被按类型查

settings 除了调 `grammar::` 的辅助函数，还会**按类型**取回它自绘的控件：

```rust
tree.edit::<grammar::ToggleSwitch, _>(sw, |s, _| s.checked = enabled);   // 刷新路径
tree.get::<grammar::GrammarButton>(*id)                                   // 命中/动作分派
```

所以这几个辅助函数的迁移不能只改调用点——`toggle_item` 一旦改成库里的 `MetroSwitch`，
上面这些 `get::<…ToggleSwitch>()` 会静默返回 `None`，表现为「开关状态不再跟随服务变化」。
正确顺序是：先把刷新路径改成 `SwitchToggled` 动作驱动（不再按类型查），再换控件。
`section` / `note` / `info_item` / `labeled` / `slider_item` / `row_block` 不产出被查回的控件，
可以安全机械替换。
必须知道的四条：

1. **不要自己加下外边距**。`form` 按 CSS 外边距折叠规则为每个块落**上**外边距；自己再加下外边距
   会得到「两倍间距」。
2. **尺寸与颜色不要自己写**。间距来自 `kanesumi_core::sizes::FORM_*`，颜色只用 `ThemeColor` 令牌。
3. **开关 / 按钮 / 滑杆是库控件**，`form` 只是把它们摆进页面 —— 不要另写一套自绘开关。
4. **需要「左标题右控件」时停下**：当前语法是左对齐单列（裁定 `DECISIONS_2026-10-05.md` §110），
   要那种排布得先加显式布局变体，不要在页面里手算几何。

### 密集列表（文件 / 连接 / 任务表）用 `table`，不要用 `list_item`

一屏几十行、横向多列、可选中可拖动的列表（librarian 的文件列表就是样板）与设置页的一行
不同形：设置页是「标签在上、控件在下」，密集列表是**横向多列 + 行内交互**。硬套
`Form::list_item` 会丢掉逐列命中、展开三角与拖拽判定，故单列一层
（规格参 `CONTROL_SPEC.md` §51）：

```rust
use kanesumi_controls::table::{Column, ColumnAlign, ColumnSet, ColumnWidth};
use kanesumi_controls::{MetroTableHeader, MetroTableRow, TableRowClicked};

fn columns() -> ColumnSet {
    ColumnSet::new([
        Column::new("名称", ColumnWidth::Star),
        Column::new("修改日期", ColumnWidth::Px(180.0)),
        Column::new("大小", ColumnWidth::Px(90.0)).align(ColumnAlign::End),
        Column::new("类型", ColumnWidth::Px(140.0)),
    ])
}

fn build(&mut self, tree: &mut Tree) {
    let list = tree.insert(root, Stack::column());
    tree.insert(list, MetroTableHeader::new(columns()).with_sort(self.sort.0, self.sort.1));
    for (i, e) in self.entries.iter().enumerate() {
        let row = MetroTableRow::new(i, columns(), [&e.name, &e.modified, &e.size, &e.kind])
            .with_indent(e.depth)                 // 树形缩进，每层 20
            .with_selected(self.selection == i);
        let row = match &e.icon { Some(icon) => row.with_icon(icon.clone()), None => row };
        tree.insert(list, row);
    }
}

// 动作带回行号与列号，按身份路由；三角 / 拖动 / 右键各自独立，不会顺带改选择。
fn on_action(&mut self, .., action: Action) {
    if let Some(c) = action.downcast_ref::<TableRowClicked>() { self.select(c.index); }
}
```

三条硬规矩：

1. **列几何只从 `column_rects` 来**。表头与行共用同一份 `ColumnSet`，所以列边界永远一致；
   应用不要再自己算一份 `Cols`（librarian 现状就是算两遍，列宽一改得两处同改）。
2. **容器的事归容器**：键盘上下移动选中、左右展开、隔行条纹、列宽拖拽、滚动虚拟化都不在行内。
3. **`ColumnWidth::Fit` 还没实现**（要容器前置量测后统一下发宽度），当前用 `Px` 与 `Star`。

已经自绘的虚拟化列表（如 librarian）**不要**为了用控件把行改成子节点：行内还有原地改名、条纹、
框选，改成节点会与虚拟化打架。这类容器调 `paint_row(scene, theme, rect, &RowLook { … })` 拿同一套
行外观、`column_at(columns, rect, x)` 判列号，其余交互照旧（规格 `CONTROL_SPEC.md` §51）。

参照页：`cargo run -p kanesumi-gallery --example table_rows -- --snapshot out.png 2`（`--light` 出浅色）。

## 三、核心概念

### 3.1 状态驱动渲染管线

```
state → progress → resolved spatial state → render → Scene
```

- **无保留视觉树、无 timeline**：每帧 `App::render` 从当前状态产出完整 `Scene`。
- 动画由 **Sokuou** 的 `Progress`/`MetroAnim`/`SpringAnim` 驱动，只动**视觉属性**
  （位移/缩放/透明），绝不触发布局（`docs/COMPOSITION.md`）。元素树控件经
  `ctx.animate(&mut anim)` 统一入口推进（真实时钟 + 自动续帧，参 `ELEMENT_TREE.md` §Ⅴ-bis）。
- 合成器时钟（frame callback）驱动 `App::advance_clock(real_dt)`（动画真实时钟，未限幅）+
  `App::update(dt)`（非动画逻辑，限幅 ≤50ms）→ 重渲染；待处理失效或进行中动画时，
  外壳走 16ms 快档而非 50ms 空闲档。

### 3.2 Scene 命令模型（kanesumi-canvas）

`Scene` 是渲染命令的**无状态描述**，外壳负责光栅化：

| 命令 | 说明 |
|---|---|
| `fill_rect` / `fill_rounded_rect` | 纯色填充（含 `CornerRadius::Square/Slight/Capsule`）|
| `stroke_rect` / `stroke_rounded_rect` | 描边 |
| `text` / `text_with_options` | 文本（对齐 / 换行 / max_lines / 省略）|
| `image` | 位图（`rasterize_svg` → `Icon`，可 tint）|
| `push_clip` / `pop_clip` | 成对裁剪栈（禁止裸 clip，见 COMPOSITION）|
| `fill_arc` | 圆环/扇形（进度指示）|

绘制与命中必须消费**同一布局产物**（`LayoutRect`），禁止另行计算坐标。

### 3.3 TextEngine（排版唯一真源）

- 外壳加载字体后注入 `App::render(&TextEngine, size)`。
- 字体**不得静默回退**（SD §IX）：`font_path()` 指定或系统查找，缺失即错误。
- 文本度量（`metrics`/`advance`）以 `TextEngine` 为准；BiDi + OpenType shaping
  由引擎处理，应用只提供逻辑字符串与显式溢出策略。

### 3.4 主题与 tokens（kanesumi-core）

| 类型 | 职责 |
|---|---|
| `MetroTheme` | 聚合 `MetroColors` + `MetroTypography` + `Tokens` + `MetroIndication` |
| `MetroColors` | 纯色板：`background/surface/surface_variant/divider/primary/on_*` |
| `MetroTypography` | `header/subheader/title/subtitle/base/body/caption/label` 等样式（字重参 §112） |
| `Tokens` | 圆角/间距/字体族 |
| `MetroIndication` | 悬停/按压 tint、禁用透明度、焦点描边 |

控件一律读 `theme.colors.*`，**禁止硬编码颜色**；强调色由系统统一管理（应用不得
自建强调色体系，参 ENCS §X）。

### 3.5 布局：Measure/Arrange（kanesumi-canvas/layout.rs）

- `Constraints` → `LaidTree`：两遍布局引擎（约束传递 → 分配）。`LayoutLeaf` 产出
  `LayoutRect` 供绘制与命中。
- `kanesumi-structure`：`Navigation`（页栈 + 过渡进度）、`ShellLayout`（AppBar /
  内容区划分）、`MetroShell`/`MetroScaffold`。
- 契约：逻辑像素、宽度断点、内容内在尺寸、显式溢出。窗口缩放/折叠时全部重算。

### 3.6 控件契约（kanesumi-controls）

每个控件 = 持有状态的 `struct` + 两个方法：

```rust
pub fn render(&self, theme: &MetroTheme, engine: &TextEngine, rect: Rect, scene: &mut Scene);
pub fn hit_test(&self, rect: Rect, pos: Point) -> bool;   // 或 track/thumb 命中
```

- **状态驱动**：应用层改控件状态（`set_checked`/`set_value`/`set_state`），控件把
  状态解析为 Scene 命令；动画内部用 Sokuou `Progress`。
- **无隐藏控件**：reconciler 逻辑组件不产生额外原生控件。
- 行为规格以 `docs/CONTROL_SPEC.md` 为准（Metro/UWP 时代规格，35 控件全量，
  验收见 `CONTROL_MATRIX.md`）。

### 3.7 声明式 DSL + 增量渲染（kanesumi-controls/decl.rs + retained.rs）

> 这是元素树之前的声明式层（`Decl` + `RetainedScene`），仅存量 gallery 页面在用；
> **新应用改用元素树**（§二），它的逐节点命令缓存已覆盖同样的增量渲染目标。

- `view!` 宏：Rust 声明式语法糖 → `Decl` 元素树（编译期检查）。
- `render_decl`：元素树 → 布局展开 → 现有控件渲染 → `Scene` + 命中表 `DeclHit`。
- `diff_decl`：两帧树按路径 diff → `DeclChange`；`RetainedScene` 据此只重建变化
  元素命令段（为合成器「保留视觉树 + damage 重绘」打基础）。

---

## 四、Crate 地图

```
kanesumi-core        （无依赖）tokens/主题/MetroText/指示/几何原语
    ├── kanesumi-anim      dep: sokuou —— 动画预设（弹簧 5 + 时长驱动 6）
    ├── kanesumi-canvas    dep: core —— Scene 命令 + TextEngine + Icon + Measure/Arrange
    ├── kanesumi-structure dep: core+canvas —— Navigation 状态机 + 壳布局 + Grid/TileWall
    ├── kanesumi-controls  dep: core+canvas+anim —— 35 控件 + decl DSL + retained
    ├── kanesumi-platform  （独立）平台服务层：设置/portal/图标/通知/生命周期的请求-事件层
    ├── kanesumi-harness   dep: 全部（platform 亦依赖之）—— TreeApp/App trait + 角色解析 + Linux Wayland+wgpu 外壳
    ├── kanesumi-appmenu   （Linux-gated）全局应用菜单：dbusmenu 服务 + kwin appmenu 绑定
    ├── kanesumi-gallery   —— 控件 Gallery 应用（daily driver / 测试载体）
    └── kanesumi-calculator —— 首个狗粮应用（键盘输入层验证）
```

依赖方向严格单向：`core ← canvas ← controls/harness/gallery`。

---

## 五、harness 外壳（Linux）

### 5.1 角色模型（`ETHER_ROLE` + `EtherRole`）

| 角色 | 表面类型 | 用途 | 例 |
|---|---|---|---|
| `Browser` | xdg-shell（Layer 2）| 普通窗口（默认）| Settings / Librarian |
| `Desktop` | xdg-shell（Layer 1，无 SSD）| 桌面投影 | Librarian 桌面模式 |
| `TopBar` | layer-shell TOP | 常驻顶栏 | Settings TopBar |
| `Dock` | layer-shell BOTTOM | 底部定位线 | Launcher |
| `Launcher` | layer-shell OVERLAY | 全屏浮层 | Launcher |
| `Candidate` | layer-shell OVERLAY（跟随光标）| IME 候选窗 | Ceyboard |

合成器按 `app_id`（`org.ether.*`）应用策略；角色经 `ETHER_ROLE` 环境变量分派
（`EtherRole::from_str`）。一个进程只开一个角色（ENCS 归属边界）。

### 5.2 渲染路径（重要）

**wgpu 离屏 → 读回 → wl_shm 提交**（`platform.rs` 全角色 `shm_output=true`）：

1. `App::render` 产出 `Scene`
2. `Renderer` 以 wgpu 光栅化到**离屏纹理**（`Bgra8UnormSrgb`，非 sRGB 会双伽马）
3. `copy_texture_to_buffer` 读回 BGRA（`bytes_per_row` 需 256 对齐）
4. 写 `wl_shm` 缓冲（Argb8888 = 内存 BGRA）→ `attach + commit`

原因：**Ether 合成器对 layer-shell 的 wgpu dmabuf buffer 渲染不可见**（
`ETHER_RENDER_LESSONS.md` 验证矩阵）。SHM 是唯一可靠路径。合成器提供 `wl_shm` 时
走此路径；缺失时回退直接 present。

### 5.3 输入

- `InputEvent`：`PointerMoved/Pressed/Released/Left`、`Scroll{x,y}`、
  `DoubleClick`（正典 §Ⅱ：500 ms / 4×4 px 容差框，即 ±2 px；常量在 `kanesumi-core::interaction`）、`Key`/`Modifiers`。
- 命中测试：元素树应用由**树**按布局产物判定（§二）；旧 `App` 才由应用自己
  `hit_test`（控件 + 消费布局产物）。外壳只转发事件。
- 文本输入：`key_to_text_input` 把键盘事件映射为 `TextInputKey`（Backspace/Enter/
  方向键等），TextBox/PasswordBox 消费。

### 5.4 IME（输入法）

`App` 实现 `ime_focus()` 返回 `Some(ImeContext)` = 有文本输入焦点 → 外壳启用
`zwp_text_input_v3` 灌周边文本/光标矩形；`PendingImeBatch` 交付 preedit/commit。
引擎宿主（Ceyboard 场景）走 `zwp_input_method_v2` + 候选窗 popup surface。
细节见 `IME_WIRING_PLAN.md` + `CEYBOARD_SPEC.md`。

### 5.5 AppMenu（全局应用菜单）

`App::app_menu()` 返回 `MenuTree` → `install()` 自动完成：
D-Bus 服务挂载 + `com.canonical.AppMenu.Registrar` 注册 + `org_kde_kwin_appmenu`
set_address + 点击路由（`on_menu_command`）。独立 crate `kanesumi-appmenu`
不经 harness 也可被 eframe 应用使用。

### 5.6 浮层（floating layers）

`floating_layers()` 声明独立 layer-shell 表面（固定宽度浮层/右键菜单）：
`floating_visible/render_floating/floating_input/floating_height`。右键菜单状态机
封装在 `ContextMenuState`（`docs/CONTEXT_MENU_SPEC.md`）。

### 5.7 平台服务（kanesumi-platform）：请求、事件、不可用

与窗口无关的平台服务（设置来源、portal、图标主题、通知、应用生命周期、应用设置持久化）
独立成 crate `kanesumi-platform`（分层与规矩参 `docs/third_party/ARCHITECTURE.md` §1/§4/§5；
`kanesumi-harness::platform` 重导出）。应用侧规矩三条：

1. **请求-事件**：发请求得 `RequestId`，结果以 `PlatformEvent` 回来。`TreeHost` 每轮
   `update` 开头 `poll_events()` 并按到达顺序交给 `TreeApp::on_platform_event`；
   订阅型数据（主题变化、减少动效）走同一队列，应用不轮询。
2. **拿句柄**：外壳建好 `Platform`（waker = `wake::request`）后经 `TreeHost::set_platform`
   推给 App（`TreeApp::set_platform`，与 `set_appmenu_handle` 同款推送模式）——
   App 把句柄存进自己的字段，在回调里发请求。
3. **不可用是正常结果**：失败一律 `PlatformEvent::RequestFailed { error }`
   （`Unavailable` / `Cancelled` / `Failed`）；非 Linux 平台一切 D-Bus 服务立刻
   `Unavailable { reason: "unsupported platform" }`。应用据此降级 UI，不 panic、不弹错窗。

另有两块不走上请求-事件队列的同步服务：`icons::IconLookup`（freedesktop 图标主题查找，
参 `docs/third_party/reports/tp-b4.md`）与 `settings_store::SettingsStore`（应用自己的
设置持久化，QSettings 级：`section.key`、默认值由调用处给、只写用户改过的键、原子落盘；
外壳在退出与失焦时统一 `sync_all`，参 `docs/third_party/reports/tp-b8.md`）。

tp-b9 起，`SettingsStore` 多了 KConfig 式的三层语义（参 `docs/third_party/reports/tp-b9.md`）：

- **系统默认层**：`$XDG_CONFIG_DIRS/<app_id>/settings.toml`（缺省 `/etc/xdg`）只读；
  取值顺序 **用户文件 → 系统默认 → 调用处缺省**，逐项回落，默认值不写进用户文件。
- `revert_to_default(key)`：删用户覆盖，回落到系统默认；`is_overridden(key)` 判断是否被用户覆盖。
- **合并落盘**：`sync()` 先重读磁盘，只写本进程改过的键；外部进程对其他键的修改、注释与
  未知键不丢。本进程改过的键以内存为准（后写者胜）。
- **外部改动**：在节流点（如窗口重新获得焦点）调 `reload_if_changed()`；
  `Reloaded { changed_keys }` 按 key 局部刷新，`SkippedDirty` 表示有未落盘改动、未重读，
  `Unchanged` 表示指纹没变、没读盘。

```rust
let store = SettingsStore::open("org.example.app")?;
let dark = store.get_bool("ui.dark", false); // 用户 → /etc/xdg/... → false
store.revert_to_default("ui.dark");
store.sync()?;
if let ReloadOutcome::Reloaded { changed_keys } = store.reload_if_changed()? {
    // 只刷新变了的键
}
```

### 5.8 渲染器与诊断环境变量

渲染器策略是「GPU 优先、失败回落 CPU」，应用不用参与；以下开关只用于诊断、弱机部署与验收：

| 变量 | 值 | 作用 |
|---|---|---|
| `KANESUMI_RENDERER` | `cpu` | 普通窗口也强制 CPU 光栅（跳过 wgpu；便于在有 GPU 的机器上验 CPU 路径）。其他值 / 未设 = 自动。 |
| `KANESUMI_GPU_BACKEND` | `vulkan` / `gl` | 只试该后端；未设 = Vulkan 优先、GL 回退。 |
| `KANESUMI_GPU_INIT_FAIL` | `1` | 故障注入：模拟 wgpu 初始化失败，验证回落与诊断。 |
| `KANESUMI_GPU` | `0` | layer 表面的 GPU kill-switch（普通窗口不受影响）。 |
| `KANESUMI_ONE_CANVAS` | `1` | 小表面（控制面板 / 菜单 / 候选窗）也走同一张 GPU 画布。 |
| `KANESUMI_LAYER_GPU` | `1` | 遗留调试：强制 layer 主表面走 GPU。 |
| `KANESUMI_CSD` | `client` / `off` | 自绘外框策略：`client` 强制请求客户端装饰（KDE 等可协商），`off` 永不启用，未设 = 按合成器。 |
| `KANESUMI_WINDOW_START` | `maximized` / `fullscreen` | 首 configure 后请求一次窗口状态，用于无法注入指针时验收 CSD 去边线 / 全屏路径。 |

回落时写一次 `~/.local/state/ether/ether-renderer-error.log`（连同运行时目录一份）；
CPU 路径按 damage 局部重画，不整幅重传。

### 5.9 窗口状态 API（第三方应用）

元素树应用（`TreeApp`）与旧 `App` 都提供同名默认方法，不实现即保持旧行为：

```rust
fn window_title(&self) -> Option<String>;              // None = 用 AppConfig.title
fn window_size_limits(&self) -> Option<WindowSizeLimits>; // None = 不改
fn window_state_request(&self) -> Option<WindowStateRequest>; // Normal / Maximized / Fullscreen
fn take_minimize_request(&mut self) -> bool;            // 一次性；xdg 无「取消最小化」
fn on_window_state(&mut self, state: WindowState);      // 合成器 configure 回报，已去重
```

- 请求只在**变化时下发一次**；状态事件以合成器回报为准（请求可能被拒）。
- 服务端装饰与自绘 CSD 两条路径都生效；CSD 下尺寸约束自动加回外框。
- Gallery `Window` 页可实拍：最大化 / 还原、全屏 / 退出、最小化与状态读数。
- 诊断开关：`KANESUMI_WINDOW_START=maximized|fullscreen`（壳层直发）、
  `KANESUMI_GALLERY_WINDOW=maximized|fullscreen`（走 App 请求路径）。

### 5.10 系统剪贴板（文本）

元素树应用与旧 `App` 同名默认方法：

```rust
fn clipboard_text(&self) -> Option<String>;          // 最近一次系统选择文本（异步缓存）
fn on_clipboard_text(&mut self, text: String);       // selection 变化回调
fn take_clipboard_copy(&mut self) -> Option<String>; // 请求写入系统剪贴板（取走一次）
```

- 走 `wl_data_device`，优先 `text/plain;charset=utf-8`；selection 在后台线程读取，下一帧回灌。
- 写入需要最近一次输入事件的 serial；没有输入时请求会保留到用户下一次按键 / 点击。
- 控件侧：`MetroTextBox` / `MetroPasswordBox` 支持 Ctrl+C / Ctrl+X / Ctrl+V 与 Shift+Insert；
  密码框禁止复制 / 剪切。控件发 `kanesumi_element::ClipboardWrite`，`TreeHost` 拦截后经
  `take_clipboard_copy` 交给外壳写入；粘贴读 `EventCtx::clipboard_text()`，宿主经
  `Tree::set_clipboard_text` 注入。`MetroSelectableText` 的 `CopyRequested` 也由宿主统一落剪贴板。
- 目前只有文本（不含图片 / 富文本 / 拖放）。主选区见下。

**主选区（Linux 中键粘贴）**：

```rust
fn primary_text(&self) -> Option<String>;          // 最近一次主选区文本
fn on_primary_text(&mut self, text: String);       // 主选区变化回调
fn take_primary_copy(&mut self) -> Option<String>; // 请求写入主选区（取走一次）
```

- 走 `zwp_primary_selection_device_manager_v1`（协议缺失时静默退化为无主选区）。
- 控件侧：`MetroTextBox` / `MetroTextEditor` / `MetroSelectableText` 选中即写主选区
  （发 `PrimarySelectionWrite`，`TreeHost` 拦截）；`MetroTextBox`（含密码框）中键在指针处
  粘贴主选区。密码框禁止写主选区。
- 写出同样需要输入 serial；读取在后台线程，下一帧经 `on_primary_text` 回灌。

### 5.11 拖放（tp-b2）

控件声明能力（默认 false，零开销）：

```rust
fn can_drag(&self) -> bool;   // 按住后移动超过 DRAG_THRESHOLD_PX 可拖出
fn allow_drop(&self) -> bool; // 可接收拖入
```

事件（元素树命中后直接投给控件，不冒泡）：

```rust
Event::DragStarting { pos }                  // ctx.begin_drag(actions) + ctx.set_drag_data(mime, bytes)
Event::DragEnter { pos, mimes, actions }     // ctx.accept_drop(DndActions::COPY)
Event::DragOver { pos, actions }
Event::DragLeave
Event::Drop { pos, mimes }                   // ctx.request_drop(mime)
Event::DropData { mime, bytes }              // 宿主异步读回，送到同一控件
```

- 应用内拖放同样走 `wl_data_device`，不做进程内捷径；阈值取自
  `kanesumi_core::interaction::DRAG_THRESHOLD_PX`（4 px）。
- 旧 `App` / `TreeHost` 通道：`take_drag_start` / `dnd_enter` / `dnd_over` / `dnd_leave` /
  `dnd_drop` / `dnd_data` 均有默认实现；`TreeHost` 自动转给元素树。
- 当前只接主表面；浮层 / 子弹层的拖入、拖动图标、`ask` 动作未做。

### 5.12 应用生命周期（tp-b5）

```rust
let config = AppConfig::new("org.example.app", "示例", EtherRole::Browser, 960.0, 600.0)
    .with_single_instance();   // 缺省 false；Ether 现有应用行为不变
```

```rust
fn on_activate(&mut self, platform_data: PlatformData);          // 另一进程 Activate
fn on_open(&mut self, uris: Vec<String>, platform_data: PlatformData); // Open / 首启文件参数
```

- 首实例以 `app_id` 占会话总线名并导出 `org.freedesktop.Application`（`Activate` / `Open` /
  `ActivateAction`，对象路径 `/org/freedesktop/Application`，签名照 Desktop Entry Specification）。
  第二个实例把参数转成 `Open(uris)` / `Activate` 后**以 0 退出**，不建窗口；相对路径转绝对
  `file://` URI。
- 会话总线不可用 → 退化为不单实例，写一次诊断。
- `XDG_ACTIVATION_TOKEN` 启动时读取并清除；首帧提交后经 `xdg_activation_v1.activate`
  对主表面提交。`platform_data["activation-token"]` 同样处理。
- `ActivateAction(name, params, platform_data)` 到 `App::on_activate_action` / `TreeApp::on_activate_action`：
  返回 `true` 表示已处理，`false` 由外壳记日志丢弃。参数支持字符串 / 布尔 / 整数（`ActionParam`）。
- 主动申请激活令牌：`wants_activation_token()` 返回 `true` 时，外壳用最近一次输入 serial 向
  `xdg_activation_v1` 申请，结果经 `on_activation_token(token)` 回来；应用把它写进被拉起进程的
  `XDG_ACTIVATION_TOKEN`，或交给 `OpenUriOptions::with_activation_token`（`open_uri` 也会自动
  采用当前环境里已有的令牌）。
- 打包侧：`kanesumi entry <app_id> --exec <可执行文件> [--name <显示名>] [--dir <目录>]` 生成
  `<app_id>.desktop`（`DBusActivatable=true`）与 `<app_id>.service`；工具只写指定目录，装到
  `~/.local/share/applications` 与 `~/.local/share/dbus-1/services` 由打包 / 用户完成。

### 5.13 系统通知（tp-b7）

```rust
let id = platform.notify(
    Notification::new("标题").with_body("正文").with_action("open", "打开"),
);
platform.watch_notifications();      // 先订阅，动作 / 关闭才收得到
platform.notification_capabilities();
platform.close_notification(server_id);
```

- 事件：`NotificationShown` / `NotificationCapabilities` / `NotificationAction` /
  `NotificationClosed` / `NotificationWatchStarted` / `RequestSucceeded`。
- 正文默认纯文本；服务端声明 `body-markup` 时自动转义 `<` `>` `&`，需要富文本时显式
  `with_body_markup()`。
- 只转发本进程发出的 `server_id`；`desktop-entry` 缺省用 `app_name`。
- 手动验收：`cargo run -p kanesumi-gallery --example notify`（会真的弹通知；收到 Shown 后
  自动关闭并等 Closed）。

### 5.12 文件选择与打开 URI（tp-b6）

```rust
let id = platform.open_file(
    FileDialogOptions::new()
        .with_title("选择文件")
        .with_filter(FileFilter::new("图片").with_glob("*.png")),
);
let id = platform.save_file(FileDialogOptions::new().with_suggested_name("note.txt"));
let id = platform.open_uri("https://example.com", OpenUriOptions::new());
```

- 事件：`FileChosen { id, result: Result<Vec<String>, PlatformError> }`、
  `UriOpened { id, result }`；用户取消 → `Err(Cancelled)`，无门户 → `Err(Unavailable)`。
- 走 `org.freedesktop.portal.FileChooser` / `OpenURI` 的 `Request.Response` 信号；
  先订阅再调用，避免丢信号。`open_uri` 在门户不可用时退到 `xdg-open`（参数单独传）。
- 已知限制：带交互的请求会阻塞平台服务线程到用户应答；`cancel(id)` 与 xdg-foreign
  父窗口导出尚未接，`parent_window` 需调用方自己给（缺省空串）。
- 手动验收：`cargo run -p kanesumi-gallery --example portal -- open|save|uri <url>`。

### 5.9 Ether 旧环境变量别名

第三方桌面上不保证有 Ether 的配置；下表旧名仍然生效，但新代码优先读 `KANESUMI_*` 新名。
`ETHER_ROLE` 是 Ether 外壳专用角色开关，不设别名。

| 旧名（Ether） | 新名（Kanesumi） | 用途 |
|---|---|---|
| `ETHER_THEME_CONFIG` | `KANESUMI_THEME_CONFIG` | 覆盖 `theme.toml` 路径（仅在 `Capabilities.ether` 为真时读） |
| `ETHER_INPUT_CONFIG` | `KANESUMI_INPUT_CONFIG` | 覆盖 `input.toml` 路径（同上） |
| `ETHER_REFRESH_HZ` | `KANESUMI_REFRESH_HZ` | 帧率覆盖 |
| `ETHER_HEADLESS_HZ` | `KANESUMI_HEADLESS_HZ` | 无头帧率覆盖 |
| `ETHER_DECODE_CACHE_MB` | `KANESUMI_DECODE_CACHE_MB` | 图像解码缓存上限 |
| `ETHER_DMABUF` | `KANESUMI_DMABUF` | `0` = 回退 SHM |
| `ETHER_I18N_DIR` | `KANESUMI_I18N_DIR` | 语言资源目录覆盖 |

诊断根：在 Ether 上仍是 `~/.local/state/ether/`；其他桌面写
`$XDG_STATE_HOME/kanesumi/<app_id>/`（`KANESUMI_STATE_DIR` 是外壳内部约定，应用不要依赖）。
配置项 `theme.toml` / `input.toml` 只在 `Capabilities.ether` 为真时读。

应用另外可在首帧前经 `TreeApp::on_capabilities` 取得 `Capabilities`：
`ether` / `composition_layers` / `backdrop` / `server_decorations` / `fractional_scale` /
`viewporter` / `cursor_shape` / `data_device` / `primary_selection` / `xdg_activation` /
`layer_shell` / `text_input_v3`。字段只增不改（`#[non_exhaustive]`）。

---

## 六、新增一个控件

1. **查规格**：读 `docs/CONTROL_SPEC.md` 对应章节（尺寸/视觉状态表/动画时长/主题色值）；
   对照 `Kanesumi-sec-a` 同名 `.kt` 与 `microsoft-ui-xaml` 的 C++ 实现。
2. **建文件**：`kanesumi-controls/src/<name>.rs`，导出 `struct Metro<Name>` +
   `render(theme, engine, rect, scene)` + `hit_test`。
3. **状态驱动**：控件状态字段 + 动画用 `kanesumi-anim`（消费 sokuou），不新建动画原语。
4. **颜色/字体**：一律 `theme.colors.*` / `theme.typography.*`，禁止硬编码。
5. **测试**：纯逻辑状态切换单测 + `Metro<Name>` 渲染不越界测试（参照
   `kanesumi-gallery/src/app.rs` 的交互测试模式）。
6. **验收**：在 `CONTROL_MATRIX.md` 登记功能对照。
7. **Gallery 演示**：在 `kanesumi-gallery` 加一页，作为 daily driver 验证。

---

## 七、测试

| 层级 | 载体 | 覆盖 |
|---|---|---|
| 单元测试 | 各 crate `#[cfg(test)]` | 布局不越界 / 控件状态机 / 纯逻辑 |
| App 接口测试 | `App::handle_input/render` 直接驱动 | 交互状态切换（gallery 9 个交互测试）|
| 集成 | Gallery + 真实合成器 | 渲染 / 输入 / 浮层 / IME |

三层测试阶梯（参 Ether monorepo `PLAN.md` §4.4）：

| 环境 | 用途 |
|---|---|
| Plasma（或任意合成器）| 日常开发：控件/动画/布局/主题/tokens |
| Ether 嵌套 winit 模式 | `org.ether.*` 策略、SSD、层序、排他区 |
| TTY/DRM 会话 | 真实性能、damage 收益 |

> ⚠ 不烘焙 KWin 特定假设（视 vsync/frame 为通用 Wayland），否则进 Ether 必露馅。

---

## 八、调试与常见坑

### 日志
- 各二进制 `env_logger`：`RUST_LOG=debug cargo run`
- Ether 会话日志：`~/.cache/ether-session/session.log`

### 渲染不可见排查（Ether 下）
1. 进程存活？`pgrep -af <app>`
2. 崩溃原因？`grep -iE "panic|wgpu|Adapter" session.log`
3. layer surface 被合成器收集？`ETHER_LAYER_DEBUG=1` 重启合成器 →
   `~/.cache/ether-session/../ether-layer-draws.log`（每行 `elements=N`，N=1 有 buffer）
4. 结论惯例：**先看 buffer 类型**（SHM ✓ / dmabuf ✗），再谈配置。详见
   `ETHER_RENDER_LESSONS.md`。

### 常见坑
| 坑 | 解法 |
|---|---|
| wgpu 离屏纹理 format 不匹配 → panic | 必须 `Bgra8UnormSrgb`（与 pipeline 一致）|
| `copy_texture_to_buffer` Validation Error | `bytes_per_row` 256 对齐，读回跳过 padding |
| wgpu 22 错误默认 fatal → 进程崩 | 看 session.log 的 panic 定位 |
| 层表面被合成器强制拉成全宽 | 固定宽度浮层处理见 platform.rs 注释 |
| 文本不渲染 / 字体异常 | 走 `TextEngine` 度量，禁裸 `fontdue` 调用 |

---

## 八·五、API 命名（.NET 手感对照）

写新 API 时照下面这张表；与 `.NET Framework Design Guidelines` 的命名条款逐条对应，
理由见 `docs/research/2026-11-07_library_and_dotnet_style.md` §Ⅲ。

| 场景 | 该这么写 | 别这么写 | 出处 |
|---|---|---|---|
| 动作型方法（有副作用） | 动词短语：`insert_child` / `scroll_into_view` | `child_insert` | 方法用动词 |
| 取值型查询（可能查不到） | `try_item(path) -> Option<&Item>` | `item_by_path` | `Try*` 模式 |
| 取值型查询（必成功） | 名词短语，且**廉价无副作用**：`content_height()` | 名词短语但每次分配（名字像属性、代价像方法） | 属性须廉价 |
| 布尔查询 | `is_open` / `has_children` / `can_go_back` | `overflowing()` | 肯定式 + `Is/Has/Can` |
| 集合属性 | 复数名词：`items` / `rows()`（返回借用或迭代器） | 每次 `Vec` 分配却叫 `visible_rows` | 集合用复数，重活叫 `compute_*` |
| 事件 / 结果 | 动词过去式表示已发生：`ExpanderToggled` / `SliderValueChanged` | `ToggleExpander` | 事件用时态 |
| 缩写 | 不用：`message` / `pane_width` | `msg` / `pw`（公共 API） | 不用缩写 |

两条硬规矩：**属性名必须保证调用廉价**（重活就叫 `compute_*` 或返回迭代器）；
**布尔量用肯定式**（`is_empty` 而不是 `not_empty`）。

### 既有 API 的改名流程（不许就地改名）

改名 = 破坏下游。统一走「**新增 → 标废弃 → 下一个周期删**」：

```rust
/// 页签总宽超出可用宽 → 需要横向滚动与翻页按钮。
pub fn has_overflow(&self, engine: &TextEngine, rect: Rect) -> bool { /* 真实实现 */ }

/// 旧名（`has_*` 约定之前）。保留一个周期供下游迁移，之后删除。
#[deprecated(note = "改用 has_overflow：布尔查询统一 is_/has_/can_ 前缀")]
pub fn overflowing(&self, engine: &TextEngine, rect: Rect) -> bool {
    self.has_overflow(engine, rect)
}
```

三条配套要求：

1. **旧名转发到新名**，不复制实现 —— 两份实现迟早不一致。
2. **本仓内的调用点全部改到新名**，否则 `cargo build` 天天飘 deprecation 警告，人就会
   学会忽略警告（真警告也就失效了）。
3. **加一条兼容层测试**（`kanesumi-controls/tests/deprecated_names.rs`）：断言旧名与新名
   同一结果。`#[deprecated]` 只发警告不改行为，没有测试挡着，「留一个周期」就会悄悄变成
   「旧名坏了没人知道」。

已收敛的旧名（2026-11-07）：`overflowing` → `has_overflow`、`visible_rows` →
`compute_visible_rows`、`path_at` → `try_path_at`（`MetroDropdownMenu` / `MetroContextMenu`）。## 九、设计铁律速查
1. **Kanesumi Design，而非 Win11 Fluent**——轻盈短促 0.25s、Quadratic/EaseOut；桌面参考
   Fluent 1（Win10 1709–21H2），Win11 Fluent 仅作反面教材（Ether 正典 §Ⅱ、§Ⅲ-5）。
2. **Sokuou 动画唯一真源**——禁止自造动画原语。
3. **状态驱动渲染**——`state → progress → resolved → render`。
4. **动画只动视觉属性，不动布局**——绝不触发 Measure/Arrange。
5. **无隐藏控件**——reconciler 逻辑组件不产生额外原生控件。
6. **纯色无渐变**（光照与亚克力除外）——直角或极轻微圆角；`Capsule` 仅限全圆角形态（Switch 轨道等）。
7. **字体不得静默回退**、**单一渲染权威**、**进度驱动不时间轴**。

---

## 附：旧 App 接口（仅维护存量）

> 旧手写几何的 `App` trait：应用自己算坐标、自己做命中、自己 `render` 出 `Scene`。
> **新代码不要用**；存量应用迁移到 §二 的元素树。保留的原因：`TreeHost` 正是把 `TreeApp`
> 接成这个 `App` 接口，故外壳主循环零改动、新旧应用可并存。

```rust
// 最小旧式 Kanesumi 应用（仅存量维护参考）
use kanesumi_canvas::text::TextEngine;
use kanesumi_canvas::{Scene, TextAlign};
use kanesumi_core::{MetroTheme, Rect};
use kanesumi_harness::app::{App, AppConfig, InputEvent};
use kanesumi_harness::role::EtherRole;

const CONFIG: AppConfig = AppConfig::new(
    "org.ether.hello",      // app_id：合成器按此应用策略（桌面/Layer2/层位）
    "Hello Kanesumi",
    EtherRole::Browser,     // 角色决定表面类型与层策略
    480.0, 320.0,
);

struct HelloApp { theme: MetroTheme }

impl App for HelloApp {
    fn config(&self) -> &AppConfig { &CONFIG }
    fn theme(&self) -> MetroTheme { self.theme }

    fn handle_input(&mut self, _event: InputEvent) {
        // 指针/键盘事件（Moved/Pressed/Released/Scroll/DoubleClick/Key…）
    }

    fn render(&mut self, engine: &TextEngine, size: kanesumi_core::Size) -> Scene {
        let mut scene = Scene::default();
        scene.fill_rect(self.theme.colors.background, Rect::new(0.0, 0.0, size.width, size.height));
        scene.text("你好，Kanesumi".to_string(),
            Rect::new(40.0, 40.0, 400.0, 30.0),
            self.theme.colors.on_surface, self.theme.typography.title,
            TextAlign::Left);
        scene
    }
}

pub fn run() -> ! {
    let app = Box::leak(Box::new(HelloApp { theme: MetroTheme::ether_dark() }));
    kanesumi_harness::platform::run(app)
}
```

新旧对照：

| 关注点 | 旧 `App` 接口 | 元素树（§二）|
|---|---|---|
| 布局 | 应用手算矩形 | `LayoutProps` + `Stack` |
| 命中 | 应用 `hit_test` | 框架按布局产物 |
| 焦点 | `FocusRing` / 手动登记 | 树序派生 |
| 输入 | `handle_input` 自行分派 | `on_action` 动作回调 |
| 损伤 | 应用 `damage_hint` | 树自动产出 |
| 渲染 | `render` 每帧产 `Scene` | 树逐节点缓存 + 拼接 |

控件仍可以 `render(theme, engine, rect, scene)` / `hit_test` 直驱（参 §3.6）；
`InputEvent` / `Key` / `Modifiers` 由 `kanesumi_harness::app` 重导出。

---

## 附：术语（Kanesumi Design 定名）

- **`Metro*` 标识符**（MetroText/MetroTheme/MetroIndication/MetroShell…）是代码/组件名，
  **保留不重命名**。
- 写文档/注释用「Kanesumi 风格 / Kanesumi 铁律 / Kanesumi 控件库」，不写「Metro 风格」。
- 缓动族称「UWP 缓动」（`UwpEasing`）；「Metro 时代」仅作历史指称。
- 注释中文 Vintage Words 风格，`参 <doc> §<chapter>` 交叉引用。
