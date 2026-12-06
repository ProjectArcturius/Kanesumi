# ic-1a · Symbol 全量自带 Ether 风格图（Kanesumi 侧）—— 交付报告

> 上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §八；Ether `docs/DECISIONS_2026-12-04.md` §8。
> 分支 `oc/ic-1a`。本报告只写实测结果；没跑过的一律标「未验证」。

## 结论

`Symbol` 197/197 全部有 Ether 画稿。`BUNDLED` 表 170 个 freedesktop 文件名（同一画稿被多个
Symbol 复用时只存一份），`symbol_icons/` 共 63,514 字节。`symbol_coverage.tsv` 的 missing 为 0。
Gallery 缺省 `IconSource::Bundled`，`KANESUMI_GALLERY_ICON_SOURCE=host` 可切回宿主。

五条验收命令全部 exit 0；工作区 2631 个测试通过、0 失败；Breeze 与 Adwaita 下各拍亮 / 暗
2× 截图，两组 PNG 的 SHA-256 分别相同。

## 一、改动

| 文件 | 改动 |
|---|---|
| `scripts/sync_symbol_icons.py` | 新增：解析 `symbol.rs` 的 197 行表 → 按候选顺序在 ether-theme `icons/ether/` 找画稿（`ALIASES` 递归解析）→ 逐字节复制 → 排序重写 `BUNDLED` → 更新文件头提交号 → 写覆盖 TSV。 |
| `kanesumi-controls/src/symbol.rs` | 头注释改写真源与同步方式；`BUNDLED` 扩到 170 项；新增 `set_icon_source` / `icon_source`，缓存键加入来源偏好；新增覆盖率 / 字节一致 / 来源顺序测试。 |
| `kanesumi-controls/src/symbol_icons/` | 170 个 SVG（28 个旧兜底 + 142 个新增）。 |
| `docs/elegance/symbol_coverage.tsv` | 197 行：Symbol / 首个命中（missing 时为首个候选） / ether 或 missing。 |
| `kanesumi-gallery/src/env.rs` | `KANESUMI_GALLERY_ICON_SOURCE`：缺省 / `bundled` → Bundled，`host` → HostTheme，未知值 warn 后仍 Bundled；带解析测试。 |
| `kanesumi-gallery/src/shell.rs` | `GalleryV2::new` 在图标预热线程启动前钉来源；缺省 Bundled。 |
| `docs/API_SURFACE.txt` | `+2` 行：`icon_source` / `set_icon_source`。 |

没有在本仓画或改 SVG；没有新增依赖。

## 二、同步与覆盖

- 首次同步（ether-theme `36951f5`）：90 个 Symbol / 80 个文件名，35,715 字节。
- 四批补齐后（ether-theme `22ed653`）：197 个 Symbol / 170 个文件名，63,514 字节。
  `symbol.rs` 文件头记录的正是 `22ed653`。
- 脚本幂等：对同一份 ether-theme 连跑两次，`symbol.rs`、TSV、170 个 SVG 的合并 SHA-256 不变；
  验收中的 `python3 scripts/sync_symbol_icons.py … && git diff --exit-code` exit 0。
- `bundle_is_byte_identical_to_theme`（`#[ignore]`，用 `KANESUMI_ETHER_THEME` 指定真源）：
  170 个文件名逐个解析 `ALIASES` 后与 `icons/ether/<画稿>.svg` 比对，1 passed。
- ether-theme 四批提交：`92dccaf`（b）、`ab29a9e`（c）、`30fa0c8`（d）、`22ed653`（e）；
  每批 `build.py check` exit 0，报告在该仓 `docs/reports/ic-1b.md` ~ `ic-1e.md`。

## 三、运行时来源

`set_icon_source(IconSource::Bundled)` 设进程级原子偏好；`icon_for` 的缓存键为
`(Symbol, 物理像素, 是否自带优先)`。因此：

- 缺省 `HostTheme`：宿主优先、自带兜底，保持 de-a4 行为；
- `Bundled`：自带优先、宿主兜底（用于 Gallery 钉一致性）；
- 切回宿主不会命中旧的自带缓存。

`NamedTheme` 仍由 `IconLookup` 的环境解析，本层只统一读回 `HostTheme`（没有另存主题名）。

## 四、验收（原样命令，逐条执行）

| # | 命令 | 结果 |
|---|---|---|
| 1 | `python3 scripts/sync_symbol_icons.py /home/rain/projects/Arcturius/Ether/assets/ether-theme` | exit 0；`ether 197，missing 0；自带 170 枚，72998 字节`（脚本按 Symbol 累加；目录去重后 63,514 字节） |
| 2 | `git diff --exit-code` | exit 0 |
| 3 | `cargo test -p kanesumi-controls --features theme-icons --lib symbol -- --test-threads=1` | 15 passed；0 failed；1 ignored |
| 4 | `cargo test --workspace -- --test-threads=1` | **2631 passed；0 failed；8 ignored；80 suites；exit 0** |
| 5 | `cargo clippy --workspace --all-targets` | exit 0；167 条告警输出（含重复汇总行） |

新增测试：

- `bundled_covers_every_ether_drawn_symbol`：读 TSV，每个标 ether 的 Symbol 都断言候选名在
  `BUNDLED`、`icon_from_bundle` 可光栅；并断言 Bundled 偏好生效。
- `bundle_is_byte_identical_to_theme`：见 §二，默认 ignored。
- `every_symbol_has_a_design`：收紧为 **197/197** 都有自带图；缺图立即红。
- `icon_source_switches_bundled_preference` / Gallery `icon_source_defaults_to_bundled_and_host_opts_out`。

环境说明：本 worktree 的 `assets/kanesumi-assets` 初始为空（submodule 未 init），工作区测试
第一次因缺 `tokens_generated.rs` 编译失败。测试前从同机 `~/kt/de-a5/assets/kanesumi-assets`
（`b05370d`，与父仓 gitlink 相同）本地克隆补齐；**没有改父仓指针、没有提交子模块内容**，
补齐后工作区测试 exit 0。

## 五、体积

| 指标 | 基线 `6107e25` | 当前 | 增量 |
|---|---:|---:|---:|
| `symbol_icons/` SVG 数 | 28 | 170 | +142 |
| SVG 实际字节 | 13,305 | 63,514 | +50,209 |
| `BUNDLED` 项 | 28 | 170 | +142 |
| `kanesumi-controls` debug rlib | 30,564,252 | 30,786,080 | **+221,828（+0.73%）** |

rlib 量法：基线用 `git archive 6107e25` 解到 `.oc/out/ic-1a/baseline`，当前用工作树；
两边 `CARGO_TARGET_DIR` 独立、`CARGO_INCREMENTAL=0`、同一 debug profile、同一
`cargo build -p kanesumi-controls --features theme-icons`。两侧 crate metadata hash 相同
（`7f762af5`），但源路径不同，debug 信息中的路径长度可能带来少量非代码差异，**这个增量
不是逐字节可归因**。

## 六、截图

产物（1920×1440 = 960×720 逻辑 @2×，headless sway，`grim`）：

- `docs/elegance/reports/ic-1a/gallery-dark-2x.png`
- `docs/elegance/reports/ic-1a/gallery-light-2x.png`

宿主主题对照（同一帧，仅 `~/.config/kdeglobals [Icons] Theme` 不同）：

| 组 | Breeze SHA-256 | Adwaita SHA-256 |
|---|---|---|
| 暗 | `13f23734cb1e5eb2151243543d031a169265cca9b84382ca3e346b7cb37764ae` | 同左 |
| 亮 | `cbca8e474079052efd907a0e630966b24616a031f720b365754302a1f73fa666` | 同左 |

即 **Breeze 与 Adwaita 的整帧 PNG 逐字节相同**；亮 / 暗两帧不同。截图命令在
`.oc/out/ic-1a/capture.sh`（未入库），另两张 Adwaita 原图在 `.oc/out/ic-1a/capture/shots/`。
截图时 Gallery 固定 `KANESUMI_GALLERY_ICON_SOURCE=bundled`；暗色还需要
`KANESUMI_COLOR_SCHEME=dark`，否则页内容会跟系统浅色外观（见 §八）。

## 七、四态

### 已验证（说得出测法）

- 197/197 覆盖与 0 missing：TSV + `bundled_covers_every_ether_drawn_symbol` + `every_symbol_has_a_design`。
- 170 个文件与 ether-theme 字节一致：`bundle_is_byte_identical_to_theme`（手动 1 passed）。
- 同步幂等：连跑哈希不变；验收 `git diff --exit-code` exit 0。
- 来源偏好：`icon_source_switches_bundled_preference`（Bundled / HostTheme / NamedTheme 映射 +
  `pick_with_source` 顺序）；Gallery env 解析测试。
- Gallery 截图：Breeze / Adwaita 整帧 SHA-256 相同；亮 / 暗不同。
- 全工作区 2631 tests、clippy exit 0。

### 推测（还没验证）

- rlib +221,828 B 的可比性：两侧 target dir 与源路径不同，见 §五；代码与资源增量方向可信，
  精确归因未验证。
- Gallery `KANESUMI_GALLERY_ICON_SOURCE=host` 的实际画面：只验证了 env 解析与来源顺序单元测试，
  没有在 Breeze / Adwaita 下各拍一张 host 模式截图。

### 无法替你验证（只能由你判断）

- 107 枚新画稿的审美与 16pt 可辨性。每批 16/24/32 接触表已生成并逐图看过
  （`tools/icons/out/symbols_{b,c,d,e}_preview.png` 与 `preview.html`）；§Ⅹ-3 中标了
  `format-text-underline`、`folder-sync`、`system-switch-user`、`edit-comment`、
  `document-encrypted`、`media-playlist-repeat-song`、`view-calendar-week` 等「勉强」项，
  是否接受要人眼裁定。
- Gallery 单页中 197 枚同时出现的整体观感：截图首页只展示侧栏 13 个分类 Symbol，
  不是 197 枚网格。

## 八、未做 / 范围外发现

- 没有推送任一远端；Kanesumi 与 ether-theme 的提交都留在本地分支。
- Gallery 页内容跟随**系统外观**（`TreeHost::apply_appearance`），而侧栏 / 页面构造用
  `KANESUMI_GALLERY_THEME`；截图必须同时给 `KANESUMI_COLOR_SCHEME` 才能让两者一致。
  这是既有接线，不在本卡改。
- `cargo clippy` 的 shell.rs `clone_on_copy` 两条（当前 327 / 339 行）来自 `b5d8706`，
  本卡没有改这两行；`symbol.rs` / `env.rs` 无 clippy 告警。
- 每批 ether-theme 产物仍有「清单外画稿」提示：这些是 Symbol 应用字形，不在系统图标
  `inventory.py` 的 208 项目录里；`build.py check` 仍 exit 0。
- 预览图 `symbols_*_preview.png` 在 ether-theme `tools/icons/out/`，是构建产物，未入库。

## 九、需要你做的

1. 复核 §七「无法替你验证」列出的 7 枚弱项，尤其是 `format-text-underline` 与 `folder-sync`。
2. 审阅后由调度者决定是否推送 / 合入；本班不推送。
3. 若要补 host 模式截图，设 `KANESUMI_GALLERY_ICON_SOURCE=host` 重跑 capture 脚本即可。

下一步：调度者审阅 `cf01451` 与 ether-theme 四个提交，合入后按 `docs/REPO_MAP.md` 的流程
bump Ether 侧子模块指针。
