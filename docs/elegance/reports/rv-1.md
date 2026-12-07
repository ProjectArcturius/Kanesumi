# rv-1 · 12-06 复核三处缺陷（交付）

上位：`docs/elegance/tasks/rv-1-review-fixes-1206.md`；复核见
`docs/STATE_KANESUMI_2026-12-06.md` §七。分支 `oc/rv-1`，三个独立提交：

| 卡 | 提交 | 文件 | 改动量 |
|---|---|---|---|
| R1 | `985fc5e` | `kanesumi-harness/src/platform/titlebar.rs` | +191 / −39 |
| R2 | `b98c069` | `kanesumi-harness/src/platform/layers.rs` | +64 / −13 |
| R3 | `8816e19` | `kanesumi-controls/src/symbol.rs` | +164 / −23 |

三项各带回归测试；R1 / R2 的判定抽成了纯函数（不依赖 Wayland 对象即可单测）。

## 一、R1 服务端标题栏：松键配对先于命中（tb-2）

**缺陷**：`Shell::server_titlebar_pointer` 先判「在拖动区且非交互元素」，不在就
`return false`，之后才处理 `Release` / `Leave` 配对。在拖动区按下、移出后松开时
`Release` 不被消费，应用收到半截手势；`Leave` 在区外也清不掉 `pressed` /
`last_caption_down`。另外没有检查 `insets.extended`：绑定后到 `set_extended(1)`
生效前合成器先发的那次 insets（`extended=false`）也会让内容区顶部
`insets.height` 高的条被当成拖动区拦截。

**改法**：把判定抽成纯函数 `caption_decision(insets, over, interactive, kind, pressed)`
→ `CaptionDecision { consume, pressed, caption_press, reset_double_click }`。顺序改为
「延伸态 → 配对（Release / Leave）→ 命中 → 按下」；`insets.extended == false` 时整段
不拦截并清掉遗留按下态。`Shell` 侧只保留双击 / 拖动 / 窗口菜单这些副作用。

**新测试**（`kanesumi-harness/src/platform/titlebar.rs`）：

| 测试 | 锁住的缺陷 |
|---|---|
| `platform::titlebar::tests::release_outside_caption_still_pairs_with_consumed_press` | 拖动区按下 → 区外松开仍被消费 |
| `platform::titlebar::tests::not_extended_insets_do_not_intercept_top_strip` | `extended=false` 时顶部条不拦截 |
| `platform::titlebar::tests::leave_clears_pointer_state_even_outside_caption` | 区外 Leave 清 `pressed` 与双击历史 |
| `platform::titlebar::tests::interactive_element_inside_title_bar_is_passed_through` | 交互元素仍原样交给应用（非回归） |

**红绿实录**。旧函数没有测试缝，先把旧控制流**原样**抽成纯函数（命中在前、不查
`extended`），测试对旧语义跑：

```text
$ cargo test -p kanesumi-harness --lib platform::titlebar -- --test-threads=1
test ...::release_outside_caption_still_pairs_with_consumed_press ... FAILED
test ...::not_extended_insets_do_not_intercept_top_strip ... FAILED
test ...::leave_clears_pointer_state_even_outside_caption ... FAILED
test result: FAILED. 5 passed; 3 failed; 0 ignored; 0 measured; 326 filtered out
```

失败断言：区外松开 `consume` 为 false；`extended=false` 时按下仍被消费；Leave 后
`pressed` 仍为 `Some(272)`。改成新顺序后：

```text
$ cargo test -p kanesumi-harness --lib platform::titlebar -- --test-threads=1
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 326 filtered out
```

## 二、R2 不透明区域取整可能外扩 1 px（pf-3）

**缺陷**：`apply_main_opaque_region` 对起点与宽高各自 `round()`。小数坐标时声明区
可能比真实不透明区大 1 px（`x=0.4, w=10.6` → 声明 `0,0 11×11`），函数注释自己写明
「声明大于实际会把半透明处当不透明画」。

**改法**：抽纯函数 `opaque_region_rect(content_origin, region) -> Option<(x, y, w, h)>`；
起点 `ceil`、终点 `floor`，宽高由二者相减；结果 ≤ 0 时返回 `None`，调用方撤销声明
（不再创建空 `wl_region`）。

**新测试**（`kanesumi-harness/src/platform/layers.rs`）：

| 测试 | 锁住的缺陷 |
|---|---|
| `platform::layers::tests::opaque_region_never_declares_partial_edge_pixels` | `x=0.4, w=10.6` 不得覆盖 `[0, 0.4)`、不得越过真实右缘 |
| `platform::layers::tests::opaque_region_integer_coords_unchanged` | 整数坐标结果不变（`(11,22,30,40)`） |
| `platform::layers::tests::opaque_region_without_area_is_none` | 零 / 负面积与不足一格 → `None` |

**红绿实录**（同样先把旧的 `round` 语义原样抽成纯函数）：

```text
$ cargo test -p kanesumi-harness --lib platform::layers -- --test-threads=1
---- opaque_region_never_declares_partial_edge_pixels stdout ----
不得覆盖 [0, 0.4)：(0, 0, 11, 11)
test result: FAILED. 8 passed; 1 failed; 0 ignored; 0 measured; 328 filtered out
```

改为向内取整后：

```text
$ cargo test -p kanesumi-harness --lib platform::layers -- --test-threads=1
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 328 filtered out
```

核对：旧代码出 `(0, 0, 11, 11)`，正好是外扩 1 px 的形态；新代码出 `(1, 1, 10, 10)`
（0.4 起、10.6 宽的整像素内收结果）。

## 三、R3 切回宿主图标会清掉推送的主题名（ic-1a / de-ap2f）

**缺陷**（两处）：

1. `set_icon_source(IconSource::HostTheme)` 无条件调
   `IconLookup::set_theme(None)`，会把外壳 / portal 推送的主题名一并清掉
   （portal 订阅接上后，设置页换外观包即会冲掉）。
2. `NamedTheme` 只改 `IconLookup` 的主题，`Symbol` 位图缓存键只有
   「Symbol / 物理像素 / 是否自带优先」，宿主 ↔ 具名、具名 a ↔ b 会命中旧位图。

**改法**：新增 `PUSHED_BY_SOURCE`（只记本路径推过的名字）与纯判定
`plan_theme_push(source, pushed_by_source) -> ThemePush::{Keep, Clear, Set}`：
宿主来源且本路径没推过 → `Keep`（不动别人的推送）；推过 → 才 `Clear`。
`apply_theme_push` 把动作落到注入的 sink（生产是 `push_icon_theme`：
`theme-icons` 开时调 `IconLookup::set_theme`，关时只记账），并返回主题身份是否真的
变化；`set_icon_source` 在变化时清 `Symbol` 位图缓存（缓存改为模块级
`icon_cache()`，`icon_for` 共用）。

**新测试**（`kanesumi-controls/src/symbol.rs`）：

| 测试 | 锁住的缺陷 |
|---|---|
| `symbol::tests::host_switch_keeps_theme_pushed_by_others` | 别的推送方设的主题名，切宿主时一个 `set_theme` 都不能发；本路径推过的才撤销 |
| `symbol::tests::set_icon_source_remembers_only_its_own_named_theme` | 公开入口的记账：`Bundled` 不动主题、`NamedTheme` 记住、`HostTheme` 清掉自己的记录 |
| `symbol::tests::named_theme_switch_does_not_reuse_cached_bitmap` | `NamedTheme(a) → NamedTheme(b)` 的位图 `Arc` 不同（不复用 a 的位图） |

**红绿实录**（旧语义：`HostTheme` 一律 `Clear`、换主题不清缓存）：

```text
$ cargo test -p kanesumi-controls --lib symbol::tests -- --test-threads=1
test ...::host_switch_keeps_theme_pushed_by_others ... FAILED
test ...::named_theme_switch_does_not_reuse_cached_bitmap ... FAILED
test result: FAILED. 8 passed; 3 failed; 1 ignored; 0 measured; 1163 filtered out
```

第三条失败是既有陈旧断言（见 §四-2），不是 R3 引入。失败信息：
`切回宿主清掉了外壳 / portal 推送的主题名：[None]`、`换主题后命中了上一个主题的位图`。
修复后：

```text
$ cargo test -p kanesumi-controls --lib symbol::tests -- --test-threads=1
test ...::host_switch_keeps_theme_pushed_by_others ... ok
test ...::named_theme_switch_does_not_reuse_cached_bitmap ... ok
test ...::set_icon_source_remembers_only_its_own_named_theme ... ok
test result: FAILED. 10 passed; 1 failed; 1 ignored; 0 measured; 1163 filtered out
```

仍未绿的那条即 §四-2 的既有失败。

**验证层级**：默认特性下 `kanesumi-platform` 不参与编译，`IconLookup` 里的主题名
本身无法在 controls 单测里读回。本卡用「记录 sink」锁住决策层（不发 `set_theme(None)`），
`Arc` 指针锁住缓存不复用；**「真主题名仍留在 IconLookup」这件事没有端到端验证**，
需要 `--features theme-icons` + 外壳 / portal 推送的真机环境。

## 四、验收

三条命令均按任务书原文执行（日志在 `.oc/out/rv-1/`，未入库）。

### 1. `cargo test -p kanesumi-harness -- --test-threads=1`

exit 0。lib 336 passed / 0 failed / 1 ignored；集成目标另 1 + 3 + 2 passed，全 0 failed。

### 2. `cargo test -p kanesumi-controls`

exit 101：**1173 passed / 1 failed / 1 ignored**。唯一失败是
`symbol::tests::button_with_symbol_measures_icon_plus_text`，**既有陈旧断言，非本卡引入**：

- 该测试的 `#[cfg(not(feature = "theme-icons"))]` 分支仍断言
  `with_symbol(Symbol::Play)` 退化为纯文字；ic-1a（`477c234`）把 197 枚 Symbol
  全部补上自带图后，`Play`（`media-playback-start`）即使不开主题查找也有自带图，
  宽度 74 ≠ 52。
- 既有条件与断言在 `8e4efbe` 就存在（`git show 8e4efbe:kanesumi-controls/src/symbol.rs`
  同时含 BUNDLED 条目与该断言）。把本工作树的 `symbol.rs` 临时换回 `main` 版
  （`git stash push -- kanesumi-controls/src/symbol.rs`）后同一条仍以相同宽度失败。
- `cargo test --workspace` 看不到它：`kanesumi-gallery` 以
  `features = ["theme-icons"]` 依赖 controls，特性统一后跑的是另一分支；ic-1a 报告
  只跑了 `-p kanesumi-controls --features theme-icons` 与 `--workspace`，所以漏过。
- 任务书禁止「改既有测试断言」，本卡未改。建议（需授权）把该分支改为
  `assert!(with_icon.width > plain.width, "自带图兜底");` —— 这不是弱化，是把前提
  改回 ic-1a 之后的实际契约。**已本地临时验证**：只改这一处后
  `cargo test -p kanesumi-controls` exit 0（1174 passed / 0 failed / 1 ignored，
  集成目标全绿），随后已还原、未提交（日志 `controls-proposed-fix.log`）。
- **调度者补记（12-07 合入前）**：这条已被单独修掉（Kanesumi `63071a5`
  `fix(controls): 图标来源测试改断言到内置图全覆盖后的契约`），Accepted 前提与上面建议一致。
  变基到含该修复的 `main` 后，本卡验收第 2 条 exit 0；本卡自身没有动这条断言。

### 3. `cargo clippy --workspace --all-targets`

exit 0；`grep -c '^warning:'` = **163**（含 28 条 `generated N warnings` 汇总行），
与复核基线 163 相同，无新增。首次执行曾 exit 101：本工作树的
`assets/kanesumi-assets` 子模块未初始化，`kanesumi-anim` 的
`tokens_generated.rs` include 失败；`git submodule update --init assets/kanesumi-assets`
（取回记录的 `b05370d`）后复跑即上述结果。属环境，不涉及仓内容。

**补充回归**（不在验收三条内，但能证明改动没有殃及其它 crate）：

```text
$ cargo test --workspace --no-fail-fast
exit 0；80 个测试目标：2739 passed / 0 failed / 8 ignored
```

这里 controls 走的是 `theme-icons` 统一后的分支，所以 §四-2 的陈旧断言不出现；
它反证了该失败只在「单独跑默认特性」时暴露。

## 五、还没做的 / 没验证的

- **真机 Wayland 交互未验**：R1 的「拖动区按下 → 区外松开」「首帧 extended=false
  不拦截」、R2 的不透明区实际渲染，都只有纯函数单测；需要 Ether 合成器会话里
  实际拖窗 / 观察首帧 / 采样半透明边缘。单测锁的是判定与取整，不等于合成器行为。
- **R3 的「IconLookup 里主题名仍在」未端到端验证**（见 §三末）：默认特性下没有
  `kanesumi-platform`；需 `--features theme-icons` 且外壳 / portal 真推送。
- 可选项 `platform/chrome.rs` 的 `wants_client_chrome` /
  `requests_client_decoration` 无用参数清理**未做**（任务书标可选，避免扩大范围）。
- 未改任何既有测试断言、未新增依赖、未 push。

## 六、范围外发现

1. §四-2 的陈旧断言（controls 单独跑红、workspace 绿），建议单开测试修复卡。
2. 仓内 `cargo fmt --check` 本就不全绿（如 `kanesumi-a11y` 示例）；本卡只保证新增
   代码自身 rustfmt-clean，没有顺手格式化整仓。R2 首次提交曾因整文件 rustfmt 产生
   无关改动，已重做提交，最终 R2 只含 64 / 13 行本卡改动。
3. `assets/kanesumi-assets` 子模块在新建工作树里缺省未初始化（见 §四-3）。
4. 工作树起点是 `2c6207c`；开工期间本地 `main` 前进到 `748abd3`（仅新增
   `docs/research/xcg_1.1.1.0/` 两份文档，10:40:53）。本分支未自行 rebase，
   `git diff main` 会把这两份文档显示为「删除」——不是 rv-1 的改动，合入前按惯例 rebase 即可。

## 七、需要你做的

1. 裁定 §四-2 的陈旧断言：授权我改那一行，或接受该 pre-existing 红并单开卡。
2. 在 Ether 合成器会话做 §五 的真机验证（拖窗 / 首帧 / 不透明区）。
3. 审阅三个提交并决定合入与推送（工人不推送）。
