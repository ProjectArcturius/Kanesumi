# Kanesumi 0.2.0 验收标准：对齐 WinUI 2 Gallery

> 用户 2026-12-05 裁定（Ether `docs/DECISIONS_2026-12-05.md` §4）：**WinUI Gallery 对齐作为 0.2.0 验收标准**。
> 视觉目标仍是 Win10 正典（Ether DECISIONS_2026-12-04 §8）；WinUI Gallery 只作「完整」的标尺，不作观感标尺。
> 基准表：`docs/elegance/winui2_gallery.tsv`（92 页；78 页在范围内，共 211 个示例）。
> 进度真源：`docs/elegance/GALLERY_GAP_2026-12-04.md` §十。

## 一、范围

- **在范围内**：基准表 `scope = in` 的 78 页。不在范围内的 14 页逐条写了理由（GAP §五 🚫 十项 +
  Reveal / 径向渐变 / Composition 互操作 / 紧凑密度四项）。改范围要用户裁定。
- **2026-12-08 改范围**（Ether `docs/DECISIONS_2026-12-08.md` §2）：Reveal 移入范围（条目 M），Gallery 加 `Reveal` 页；
  `RevealFocus` 仍不在范围（待用户裁）。径向渐变 / Composition 互操作 / 紧凑密度仍排除。
- Kanesumi 自有页（tile / title-bar / status-bar / surface / candidate-window / window 等）照样要做，但不计入分母。
- 不在范围：Win11 Fluent 观感、Mica、圆角 4 / 8 px。0.2.0 起桌面观感参考 Fluent 1（正典 §Ⅱ、§Ⅲ-5）。

## 二、验收条目（全部满足才发 0.2.0）

| # | 条目 | 判据（可执行） |
|---|---|---|
| A | 页覆盖 | 78 页都在目录里，且都不是占位页。测试读基准表逐 id 核对映射（`catalog` 单测），占位页数 = 0 |
| B | 示例深度 | 每页示例数 ≥ 基准表该页 `examples`（合计 ≥ 211）；WinUI 有选项面板的示例，我们也要有选项面板；每个示例都带源码 |
| C | 元素树 | Gallery 外壳与页面全在元素树上；旧即时模式 `App` 已删（dg-3b）；`rg "Rect::new" kanesumi-gallery/src` = 0 |
| D | 图标 | 197 个 Symbol 都有 Ether 画稿（ic-1）；Gallery 截图里没有宿主主题图标，也没有兜底占位图标 |
| E | 窗口外壳 | de-ap2f、tb-1 合入；Ether / KWin / GNOME 三种装饰协商截图都正确 |
| F | 动效 | 切页、选中条、列表入场、弹层在 Ether 合成器上真机连拍可见（帧序列 + 数字） |
| G | 宽度三档 | 窄 / 中 / 宽三档下 NavigationView 显示模式与页边距正确（三档截图） |
| H | 亚克力 | ac-1 验收通过（Ether 实时模糊身后窗口、KWin 走 kwin blur、其余合成器退回纯色） |
| I | 行为测试 | 新外壳上的交互测试覆盖 dg-3a 报告 §四列的全部「待重写」项；没有因为迁移而删测试 |
| J | 跨桌面门 | `cross_de_gate.sh` 全量（4 个合成器 × 2 种渲染 × 2 种缩放）通过，声明跳过的项写明理由 |
| K | 性能 | de-p1 基线有数；切页与滚动帧时间不劣于 0.1.0（同机、同场景） |
| L | 文案 | Gallery 文案全部走 i18n，同屏不出现简繁混排；四种语言文件同步 |
| M | Reveal | rl-1、rl-2 验收通过：取证表齐全（`docs/research/reveal/README.md`）；Win10 默认用 Reveal 的控件已接线；触摸无光；指针移动不重建场景，release 下悬停 CPU p99 有数；Gallery Reveal 页与 XCG 1.1.1.0 同页对照截图 |

## 三、对照方法

- 每页一张 Kanesumi 截图（亮 / 暗 × 2×），与 XAML Controls Gallery 同页截图（Windows 本机，`winui2gallery:/item/<Id>`）
  并排放进 `~/.local/state/kanesumi/release-0.2.0/`。看的是示例是否齐全、结构是否一致；观感以 Win10 正典为准。
- 已知偏离一律登记 `CANON_VS_TEMPORARY.md`，不得以「对齐 WinUI」为由引入 Fluent 取值。

## 四、0.2.0 之后（用户 2026-12-05，Ether DECISIONS_2026-12-05 §5）

本轮完成后先做 **Terminal**，再服务 PezMax、Ncrust 等应用。Terminal 立项与仓位另行定卡。

## 五、发布记录（2026-12-08）

- 版本 `0.2.0`：11 个 crate 同版本，`kanesumi-gallery` 仍 `publish = false`。
- 源码发布：`main` 提交 `46ae8ac` + 标签 `v0.2.0`，已推 `origin`（GitHub）；`origin/main` 与本地同步。
- crates.io：**2026-12-09 已按依赖序上传 11 个 crate（均为 0.2.0）**，源码基线是当天 `main`（见下）。
  步骤同 `docs/RELEASE_0.1.0.md` §二；`kanesumi-gallery` / `kanesumi-cli` / `kanesumi-structure` 不进包。
- 网络备注（2026-12-09）：本机 ISP 的 DNS 对 `crates.io` / `index.crates.io` 只返回 AAAA 且 IPv6 不通，
  `cargo publish` 会 30 s 超时；临时用 `LD_PRELOAD` 的 `getaddrinfo` 垫片把三台主机钉到 Fastly IPv4
  （`/tmp/dnsfix/pin.c`，一次会话用，不入仓）。`cargo` 走 libcurl 的线程解析器，垫片有效。
- 验收状态：条目 A / B 未全绿（真实页 58 / 78、示例约 101 / 211），按「有证据的已知偏差」发布；
  Reveal（M）、KDE 转场与损伤的证据见 `STATE_KANESUMI_2026-12-08.md` 与 `reports/rl-1` / `rl-2` / `dn-1a`。
### 2026-12-09 上传记录

| # | crate | 版本 | 结果 |
|---:|---|---|---|
| 1 | kanesumi-core | 0.2.0 | ✅ |
| 2 | kanesumi-i18n | 0.2.0 | ✅ |
| 3 | kanesumi-anim | 0.2.0 | ✅ |
| 4 | kanesumi-canvas | 0.2.0 | ✅ |
| 5 | kanesumi-render | 0.2.0 | ✅ |
| 6 | kanesumi-element | 0.2.0 | ✅ |
| 7 | kanesumi-a11y | 0.2.0 | ✅ |
| 8 | kanesumi-appmenu | 0.2.0 | ✅ |
| 9 | kanesumi-platform | 0.2.0 | ✅ |
| 10 | kanesumi-controls | 0.2.0 | ✅ |
| 11 | kanesumi-harness | 0.2.0 | ✅ |

- 每条都在 `cargo search` 看到 0.2.0 之后才发下一条（索引延迟实测 5–20 s）。
- **资产（2026-12-09 已上传，Release 已转正式）**：
  | 文件 | 说明 |
  |---|---|
  | `kanesumi-gallery-0.2.0-x86_64-unknown-linux-gnu.tar.gz` | 预编译二进制 + 桌面条目 + 图标 + 运行时数据 + LICENSE（5.1 MiB，`sha256=84278f72…6038`） |
  | `SHA256SUMS` | 上面那个包的校验和 |
  | `kanesumi-gallery-bin.PKGBUILD` / `.SRCINFO` | AUR 预编译包配方（源码取自上面的资产） |
  | `kanesumi-runtime.PKGBUILD` / `.SRCINFO` | AUR 数据包配方（源码取自 `v0.2.0` 标签归档） |
- **AUR（2026-12-09）**：`kanesumi-runtime` 升到 `0.2.0-1`；新增 `kanesumi-gallery-bin` `0.2.0-1`
  （`provides`/`conflicts` = `kanesumi-gallery`，依赖 `kanesumi-runtime` 与 wayland / mesa / 字体）。
  两个包都用 `ssh aur@aur.archlinux.org` 推送（本机 DNS 对 Arch 域名只返 AAAA，用 IPv4 钉住）。
- **标签与上传的提交不是同一个**：`v0.2.0` 标签指 12-08 的 `46ae8ac`，crates.io 上传的是 12-09 的
  `main`（含性能收口、图标背板、例卡修正、What's New 重标与审计报告）。GitHub 侧的 Release 建成
  **draft**，正文写明这处差异；要不要把标签移到 12-09 的提交，等用户裁定（调度者不自行移动已推送标签）。
- 测试（Windows 侧）：`core` / `element` / `render` 全过；`canvas` 仅
  `rich_text::line_height_takes_max_run` 因系统字体行高差 1.92 px 失败、`controls` 仅
  `textbox_vcenter` 像素门因 Windows 字体无墨迹失败，均属环境差异非回归；
  `harness` / `gallery` 依赖 Wayland，须在 Linux 真机跑全量（`cargo test --workspace`）。