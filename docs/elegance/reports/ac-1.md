# ac-1 · 亚克力：窗口背后实时模糊（HostBackdrop）

上位：`docs/elegance/tasks/ac-1-acrylic-brush.md`；用户 2026-12-05「需要真的亚克力」。
分支：`oc/ac-1`（Kanesumi 客户端）、`oc/ac-1b`（Ether 合成器）、`oc/ac-1k`（KWin 系）。
**状态：Ether / KWin 两条 HostBackdrop 路径与 Gallery 接线已完成；t14p 2× 性能与锁屏截图待真机。**

## 一、最终形态

```
合成器：壁纸 + 桌面 + 其他窗口 → 模糊该表面身后内容（Ether behind / KWin ext-background-effect）
客户端：80% ChromeAltHigh tint + 前景控件；能力不可用 → fallback 纯色
```

- tint 由客户端画，两条合成器路径观感一致，也避免协议没有 tint 时变透明。
- 客户端不再预渲染壁纸（旧 `acrylic_pane` 已删），窗口背后有别的窗口时能看到变化。

## 二、Kanesumi（`oc/ac-1` / `oc/ac-1g`）

| 提交 | 内容 |
|---|---|
| `677cbef` | `MetroTheme::host_backdrop_brush()`：tint ChromeAltHigh、opacity 0.8、fallback ChromeMedium（深浅两套，单测） |
| `553728d` | Gallery 删 `acrylic_pane` 与壁纸解码；侧栏只画 tint / fallback；新增 Acrylic 页色块示例 |
| `c18a5f9` | 测试钉住 `source = Behind` 且 `tint_opacity = 0`（tint 不在协议里重复） |

`BackdropMaterial.source`（Wallpaper / Behind）与 `set_source` 在 ac-1 前半已落地
（`4343907`），本次继续沿用。

## 三、Ether 合成器 B 段（`oc/ac-1b`）

| 提交 | 内容 |
|---|---|
| `c4b074e5` | behind 源：取样框外扩 3σ → 已录前缀离屏纹理 → 1/4 降采样 + 盒式模糊 + tint → 表面下方元素；普通 xdg 窗口接入（`push_window_content`）；锁屏强制 wallpaper |
| `23267829` | 实现说明与验收证据 `docs/research/backdrop_m3/B_BRANCH_2026-12-05.md` |
| `ef8cc95b` | 修子模块 API 变更导致的既有编译错（`text_rect_with_valign` 多一个 `engine` 参数） |

证据（本机 headless GPU，scale 1）：

- `cargo test -p ether --bin ether` 597 passed；clippy 无 error。
- 身后红层 + 前景 behind：窗格内 `(254,0,0)`；同场景 wallpaper 源 `(22,50,103)`。
- 模糊：红块边缘约 50 px 平滑过渡；截图 `~/.local/state/ether-headless/ac1b-blur/shot.png`。
- 静止：`ETHER_BACKDROP_STATS=1` 第二个 60 帧窗口 `recompute=0 reuse=60`。
- 普通窗口：单 Gallery 边距是模糊壁纸；叠第二个 Gallery 后采样从 `(17,22,34)` → `(72,76,87)`。
- 截图已亲自看：`ac1b-behind/`、`ac1b-window3/two.png`（两窗各自的导航栏在窗外直接可见，
  重叠区的窗格是身后内容的模糊结果）。

## 四、KWin 系（`oc/ac-1k`）

任务书要求 `org_kde_kwin_blur`；实测 KWin 6.8.3 已于 2026-02-13 移除该协议
（commit `7f9e0aa1`），只广播 `ext_background_effect_manager_v1`。因此改用
`wayland-protocols` 自带的 `ext-background-effect-v1`（staging），**更正任务书**。

- capabilities 时序：blur 位到达前报不可用；位到达后补发可用，应用才下发 Behind。
- 每表面 `get_background_effect` + `set_blur_region` + commit；`region: None` 用表面逻辑尺寸
  造整表面区域，resize 每轮刷新；撤销 / 销毁用 `destroy`；与 Ether 背板互斥。
- 真机（本机 Plasma 6.8.3 / KWin 6.8.3）证据：`~/.local/state/kanesumi/ac-1k/`
  `wayland-debug.txt`（bind → capabilities(1) → get_background_effect → set_blur_region → commit）、
  `st-blur-small.png`（全屏 Gallery 压在竖条纹上，侧栏糊成连续渐变、装饰区仍硬边）。
- 详见 `reports/ac-1k.md`。

## 五、门

| 门 | 结果 |
|---|---|
| Kanesumi `cargo test --workspace -- --test-threads=1` | ✅ 全绿（API 快照已随新导出重生成） |
| Kanesumi `cargo clippy --workspace --all-targets` | ✅ 0 error |
| Ether `cargo test -p ether --bin ether` | ✅ 597 passed |
| Ether `cargo clippy -p ether --all-targets` | ✅ 0 error |
| harness `cargo test -p kanesumi-harness --lib` | ✅ 307 passed / 1 ignored |
| Gallery 截图 | `~/.local/state/kanesumi/ac-1/`（acrylic / home 亮暗 2×），已看 |

## 六、仍未验证 / 后续

0. **真机性能（用户 2026-12-05 实跑反馈：很差）**。全屏 Gallery（KWin 6.8.3，`ext_background_effect`
   全表面模糊）下体感卡顿；**尚未量测**，明天第一项：分别量 Gallery 自绘帧时间、KWin 模糊开销、
   侧栏区域每帧是否重复提交 / 重画，再决定优化方向（限制 region 到侧栏、降低重绘、KWin 侧放大 region 成本等）。
   在此之前不把 ac-1 当作可发布状态。
1. **t14p 真机**（无 SSH 通道，本会话未跑）：2× 下重算 < 2 ms、身后窗口移动连拍、
   锁屏不透出窗口内容、Settings 左窗格形态。
2. KWin 无法探测「模糊特效是否开启」；关闭时呈 tint + 不模糊背景（任务书已接受）。
3. in-app 亚克力（浮层压在本窗口内容上）按任务书可拆卡，**本卡未做**。
4. 颗粒（Win10 2% noise）未做；tint 语义是 sRGB 直接混合，未与 Win10 逐像素对拍。
5. Ether behind 缓存为全局 8 张（非每输出 8 张），多背板同屏时可能提前淘汰。

## 七、四态

- ✅ Ether behind、KWin ext blur、主题画刷、Gallery 侧栏与 Acrylic 页。
- ⚠️ t14p 性能 / 锁屏 / Settings 形态未实测；KWin 特效开关不可探测。
- ❌ in-app 亚克力、颗粒。
- 🚫 不改 `ether_backdrop_v1` 协议；不把壁纸烘焙重新引入。
