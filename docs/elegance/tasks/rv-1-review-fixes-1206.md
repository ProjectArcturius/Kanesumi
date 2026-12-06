# rv-1 · 12-06 复核发现的三处缺陷

上位：调度者 12-06 晚间独立复核（`d97df9d..8e4efbe`），见 `docs/STATE_KANESUMI_2026-12-06.md` §七。分支 `oc/rv-1`。
三项互相独立，可分三个提交；每项带一个能抓住原缺陷的回归测试。

## R1 服务端标题栏：松键配对在命中判定之后（tb-2）

`kanesumi-harness/src/platform/titlebar.rs` `Shell::server_titlebar_pointer`：

- 先判「是否在拖动区且非交互元素」，不在就 `return false`，之后才处理 `Release` / `Leave` 的配对。
  在拖动区按下、移出后松开 → `Release` 不被消费，应用收到半截手势（与字段注释「应用不会收到半截手势」矛盾）；
  `Leave` 同理可能清不掉 `pressed` / `last_caption_down`。
- 未检查 `insets.extended`：绑定后到 `set_extended(1)` 生效前，合成器先发的那次 insets（extended=false）也会让
  内容区顶部 `insets.height` 高的条被当成拖动区拦截。

改法：配对（`Release` 与 `pressed` 匹配、`Leave` 清状态）放在命中判定之前；`insets.extended == false` 时整段不拦截。
把判定抽成纯函数（输入：insets、命中结果、事件种类、pressed → 输出：是否消费 / 新 pressed），用单测锁住：
拖动区按下 → 区外松开仍被消费；extended=false 时顶部条不拦截；Leave 后状态清空。

## R2 不透明区域取整可能外扩 1 px（pf-3）

`kanesumi-harness/src/platform/layers.rs` `apply_main_opaque_region`：起点与宽高各自 `round()`，小数坐标时声明区
可能比实际不透明区大 1 px —— 函数注释自己写明「声明大于实际会把半透明处当不透明画」。

改法：向内收（起点 `ceil`、终点 `floor`，宽高由二者相减；≤ 0 时撤销声明）。抽纯函数单测：`x=0.4,w=10.6` 不得覆盖
`[0, 0.4)`；整数坐标结果不变；零 / 负面积返回 None。

## R3 切回宿主图标会清掉推送的主题名（ic-1a / de-ap2f）

`kanesumi-controls/src/symbol.rs` `set_icon_source`：`IconSource::HostTheme` 分支调
`IconLookup::set_theme(None)`，会把外壳 / portal 推送的主题名一并清掉（目前尚无其他推送方，潜伏；portal 订阅接上后，
设置页换外观包即会冲掉）。另：`NamedTheme` 只改 `IconLookup` 的主题，`Symbol` 缓存键只含「是否自带优先」，
宿主主题 ↔ 具名主题切换会命中旧位图（目前无外观包用 `NamedTheme`）。

改法：只撤销本路径自己设过的具名主题（记住「上次由 set_icon_source 推的名字」，切回宿主时仅在它非空时清）；
主题名变化时清 `Symbol` 缓存或把主题身份并入缓存键。单测：先推一个主题名 → `set_icon_source(HostTheme)` → 名字仍在；
`NamedTheme(a)` → `NamedTheme(b)` 不复用 a 的位图。

## 顺带（可选，同一提交里不做别的）

`platform/chrome.rs` 的 `wants_client_chrome` / `requests_client_decoration` 留着不用的 `_decoration` 参数：
若删，调用点与测试同步改参数，**断言不变**。

## 禁止

- 不改其他行为；不改既有测试断言；不新增依赖。

## 验收

- `cargo test -p kanesumi-harness -- --test-threads=1`
- `cargo test -p kanesumi-controls`
- `cargo clippy --workspace --all-targets` 告警数不高于 163
- 报告 `docs/elegance/reports/rv-1.md`：每项新测试名，及「改前跑红 / 改后跑绿」的实录。
