# ac-1k · KWin 系亚克力路径（`ext_background_effect_v1` 客户端绑定）

上位：`docs/elegance/tasks/ac-1-acrylic-brush.md` §二 / §三-2；分支 `oc/ac-1k`
（worktree `/tmp/opencode/kanesumi-kwin`）。**状态：绑定、capabilities 时序、区域生命周期
与真机视觉验证均已完成（Plasma 6.8.3 / KWin 6.8.3）。**

## 一、对任务书的更正：用 `ext_background_effect_v1`，不用 `org_kde_kwin_blur`

任务书要求接 `org_kde_kwin_blur`。上一提交（`fa24db7`）按此实现后实测发现：

- 本机 Plasma **6.8.3** 的 `wayland-info` **不再广播** `org_kde_kwin_blur_manager`，
  只有 `ext_background_effect_manager_v1`（name 57, v1）；
- 上游 KWin 在 2026-02-13 移除 kde blur 协议（KDE/kwin commit `7f9e0aa1`），
  由 `ext-background-effect-v1` 取代。

因此本提交**删除** `kanesumi-harness/protocol/org-kde-kwin-blur.xml` 与 `kwin_blur_proto`，
改用 `wayland-protocols` 0.32（已开 `staging` feature）自带的
`wayland_protocols::ext::background_effect::v1::client` 接口，不另收 XML、不新增依赖。

## 二、交付

| 文件 | 改动 |
|---|---|
| `kanesumi-harness/src/platform/backdrop.rs` | 每表面 `ext_background_effect_surface_v1` 生命周期、capabilities 汇总、区域换算与 resize 刷新 |
| `kanesumi-harness/src/platform/layers.rs` | `Composition::new` 接收 manager + `wl_compositor`；manager / surface 的 `Dispatch`；`SetBackdrop` 附带表面逻辑尺寸 |
| `kanesumi-harness/src/platform.rs` | 绑定 `ext_background_effect_manager_v1`；启动探测多等 capabilities；每轮重算整表面区域 |
| `kanesumi-harness/src/capabilities.rs` | `Capabilities::kwin_blur` → **`background_effect`**（字段改名，调用方与测试同步；仓内无其他调用方） |
| `kanesumi-harness/src/session_lock.rs` | 仅为泛型约束的 `Dispatch` 实现；锁屏不绑该全局，材质一律 Wallpaper |
| `kanesumi-harness/protocol/org-kde-kwin-blur.xml` | **删除**（见 §一） |

## 三、capabilities 时序

1. `Shell::new` 绑定 manager（`1..=1`）。绑定那一刻**不知道**是否支持 blur。
2. `Backdrops::bg.blur` 初值 `None`：探测阶段按不可用回报 false。
3. 启动探测循环在等 ether `availability` 之外，也等 `bg_pending()`（capabilities 未到），
   最多 100 ms；本机实测事件紧跟绑定到达（`capabilities(1)`）。
4. 事件处理器按原始 u32 取位（bitfield 未来位不影响 blur 位判断），调用
   `set_bg_capabilities`：
   - blur 位从无到有：为已有 Behind 目标重建对象并回报 `available: true`；没有目标时先向
     `Main` 发一次可用事件，让启动时拿到 false 的应用重试（Gallery 依赖这条才肯下发材质）。
   - blur 位撤销：销毁每表面的效果对象、回报不可用，但**保留材质与表面列表**；位恢复时
     直接重建对象，应用不必重发材质。
   - 位不变：不产生事件。

## 四、生命周期与区域

1. **建对象**：`Backdrops::set` 收到 `source == Behind` 且无 `ether_backdrop_v1`、blur 位为真时，
   对目标每个表面 `get_background_effect`，`set_blur_region` 后提交表面。
2. **区域语义（与 `org_kde_kwin_blur` 不同）**：ext 协议里 **null 区域表示撤销效果**，
   不是「整个表面」。所以：
   - `material.region: Some(r)` → 按表面局部逻辑坐标四舍五入成 `wl_region` 矩形；
   - `material.region: None`（当前 Gallery 侧栏的用法）→ 用**表面逻辑尺寸**造 `(0,0,w,h)`
     覆盖整个表面；两者都拿不到时不下发（宁可无模糊，不画错）；
   - 表面尺寸随 configure / 图层 `SetRect` 变化时，`Shell::step` 每轮用
     `Backdrops::refresh_regions` 重算「整表面」区域（显式区域与尺寸无关，不动）。
3. **撤销 / 销毁**：材质撤销、目标重建、图层 `Destroy`、`Shell` 退出都 `effect.destroy()`
   （协议是 destructor `destroy`，不是 `release`）；效果区域在下次提交时移除。
4. **不双写**：`ether_backdrop_v1` v5 在场时只走 Ether，不建 ext 对象。

## 五、能力出口（语义不变）

| 条件 | 结果 |
|---|---|
| `ether_backdrop_v1` 可用（服务端 availability） | 沿用原逻辑 |
| 无 Ether 背板 + ext manager 在 + capabilities blur 位已置 | 探测阶段 `true`（应用切 Compositor 画法） |
| 同上 + 材质 `source == Behind` | `true`，合成器负责模糊 |
| 无 Ether 背板 + 材质 `source == Wallpaper` | `false`，保持壁纸回退 |
| capabilities 未到 / blur 位为 0 / 两者都没有 | `false` |

`Capabilities::background_effect` 只表示全局在，不代表 blur 位；blur 位以事件为准。

## 六、门

```
cargo test -p kanesumi-harness --lib -- --test-threads=1
  → test result: ok. 307 passed; 0 failed; 1 ignored
（新增 / 更新：bg_capability_requires_the_blur_bit、
  bg_blur_is_the_backdrop_outlet_only_for_behind（含 capabilities 未到 = false）、
  blur_region_rounds_to_whole_pixels_and_uses_size_for_whole_surface、
  background_effect_global_is_its_own_capability）
cargo clippy -p kanesumi-harness --all-targets
  → 无 error；改动文件无新增告警（全仓既有告警未动）
cargo check -p kanesumi-gallery
  → 通过（仅既有告警）
```

## 七、运行时验证（本机 KWin 6.8.3 / Plasma 6.8.3，2026-12-05）

证据保存在 `~/.local/state/kanesumi/ac-1k/`：

1. **协议往返**（`wayland-debug.txt`，`WAYLAND_DEBUG=1` 跑 Gallery）：
   ```
   -> wl_registry.bind(57, "ext_background_effect_manager_v1", 1)
   ext_background_effect_manager_v1#41.capabilities(1)
   -> ext_background_effect_manager_v1#41.get_background_effect(..., wl_surface#20)
   -> wl_region#67.add(0, 0, 960, 720)
   -> ext_background_effect_surface_v1#66.set_blur_region(wl_region#67)
   -> wl_surface#20.commit()
   ```
   harness 日志同一路径有 `capabilities = 0x1`（blur 位）。
2. **视觉**（`st-blur-small.png`）：全屏 Gallery 压在一张高对比竖条纹测试图上（mpv 全屏），
   侧栏窗格内条纹被糊成连续渐变（红→绿→蓝→白顺序与身后条纹一致、无硬边），
   而客户端表面之外的条带（窗口装饰区）仍是硬边条纹。即模糊由 KWin 按窗格区域完成，
   客户端只画 2% 颗粒。窗格在条纹图上随横向位置变色，也排除了「窗格画的是壁纸」。
3. 另附 `ab-compare.png`：窗格压在 Konsole 文字上时，文字变成均匀暗色雾面（不透明窗格
   不会跟踪身后内容、也不会是这个颜色）。

## 八、未验证项 / 风险

1. **KWin 模糊特效是否开启，客户端探测不到**：全局与 blur 位都可能在特效关闭时仍存在；
   此时 KWin 静默不模糊，客户端仍报 `available: true`（任务书已接受，报告保留）。
   本次为验证 blur 曾临时 `unloadEffect blur`，之后已 `loadEffect blur` 复原（`isEffectLoaded`
   确认为 true，`kwinrc` 未改）；该关闭态的合成结果（KWin 6.8 回退显示壁纸）**不作为验收依据**。
2. **模糊半径 / 算法由合成器策略决定**：ext 协议没有半径参数，客户端材质里的 `blur`
   数值在这条路径上不生效（Ether 协议才有）。视觉取决于 KWin 的模糊设置。
3. **不着色**：ext 协议只模糊；tint / 颗粒由应用按 Compositor 画法自绘（Gallery 在当前
   检出上只画 2% 颗粒，tint 由主会话的主题 / NavigationView 工作补）。
4. HiDPI：区域按表面局部逻辑坐标下发（本机 2× buffer、1.5× 输出实测正常），未覆盖
   分数缩放 + 非整数窗口尺寸的组合。
5. 子表面：`BackdropTarget::Layer` 的 Behind 材质会给子表面建 effect 对象；KWin 对子表面
   区域的生效情况未单独验证（当前没有调用方对图层下发 Behind）。

## 九、后续

1. 主会话合入主题 / NavigationView 窗格背景后，Gallery 侧栏会得到与 Win10 设置一致的
   tint；本卡只负责「合成器模糊 + 能力出口」。
2. 真机（其他 KWin 版本 / labwc 等）先 `wayland-info | grep background_effect` 确认全局，
   开/关系统模糊特效各看一次；关特效时应呈窗格 tint + 身后内容（不模糊），不是纯色。
