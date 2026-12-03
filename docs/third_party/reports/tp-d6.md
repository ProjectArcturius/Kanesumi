# tp-d6：0.1.0 发布收口（文档 + 最终 dry-run + 上传清单，不上传）

两段完成。第一段（文档）基于 `main` `55bacf9`、检出 `/home/rain/kt/l4b`；第二段（最终 dry-run、上传清单、
运行时包）基于 `main` `47054e8`（含 tp-g2b）、检出 `/home/rain/kt/l4c`，分支同为 `tp/d6`。
两段都未推送。第二段的 `CARGO_TARGET_DIR=/home/rain/kt/target-l4c`，日志在
`~/.local/state/kanesumi/tp-d6b/`。

**结论**：`cargo publish --workspace --dry-run` 在最终代码上 **EXIT=0**（11 个 crate 全部打包、从临时
registry 解包并 verify 通过），MSRV 1.88 复跑 **EXIT=0**，`api_surface` 与闭包检查全过；11 个 crate 的
体积差异逐条归因到 d1-final 之后合入的书。`docs/RELEASE_0.1.0.md` 的「待填」已全部填实，含 11 条
按依赖序的上传命令、等待与检查、yank 语义与 tag 步骤。`kanesumi-runtime` 重新打出并通过 `tar -tf`
清单核对；`namcap` 已跑（两条 W、`PKGBUILD` 一条 `$startdir` E），运行时包经用户批准
`pacman -U` 装入本机。未发布、未打 tag、未推送。

## 一、第一段：改动文件

| 文件 | 改动 |
|---|---|
| `README.md` | 整篇重写为第三方可见的框架 README |
| `CHANGELOG.md` | 新建，仅 0.1.0 一节 |
| `docs/RELEASE_0.1.0.md` | 新建骨架（上传顺序 / 发布前验收 / tag / 运行时包 / 出错处理），数字待第二段 |
| `docs/DEV_GUIDE.md` | 只改「发布 / 模板」一段：名单由十个改十一个（含 render），指向 README / CHANGELOG / RELEASE |
| `docs/third_party/reports/tp-d6.md` | 本报告 |

范围外未改（第一段时）：`docs/GETTING_STARTED.md` §三 仍写「render / structure 不发布」。该处已由
main 上的 `3fd82a8` 补正，本分支不再有这一差异。

## 二、豁免与缺口的出处对账

### README / CHANGELOG 的八条豁免

两处编号、现状与「0.2 打算」均照 `docs/API_STABILITY.md` §五-2（第 105–123 行，表体第 113–120 行）：

| 编号 | `docs/API_STABILITY.md` 行 | README | CHANGELOG |
|---|---:|---|---|
| F8 | 113 | ✓ | ✓ |
| F9 | 114 | ✓ | ✓ |
| F13 | 115 | ✓ | ✓ |
| F16 | 116 | ✓ | ✓ |
| F17 | 117 | ✓ | ✓ |
| F18 | 118 | ✓ | ✓ |
| F25 | 119 | ✓ | ✓ |
| F28 | 120 | ✓ | ✓ |

同时按 §五-2 写明机械项 F3 / F4 / F15 / F19 / F20 / F21 / F23 / F24 / F26 已在 tp-x3 清零；
`render` 写成「上架但无 semver 承诺」，未把豁免或实现 crate 说成已稳定。

### CHANGELOG 的已知缺口

| CHANGELOG 条目 | 出处 |
|---|---|
| 1× 20 pt 墨量 0.788 / 0.824；1× 9 pt 对 GTK 差异 12.2–18.2%（hinting / 相位） | `STATE_KANESUMI_2026-12-03.md` 第 110–111 行（§四「文字检查的两处已知缺口」）；数字同 `tp-c4b.md` |
| mutter 无无头截图通道 | STATE 12-03 第 98 行（§三-2）、第 102–103 行（§四「a8 实机缺陷」）；`tp-a7.md` §3.4 |
| Qt Widgets / Quick 缺可执行 Gallery，只有 GTK4 / Kirigami 对照 | STATE 12-03 第 113 行（§四「控件面缺口」） |
| 多窗口定向激活未做、令牌申请未端到端 | STATE 12-03 第 121 行（§四「b5b 尾巴」） |
| 只有 `wl_output.scale` 的老合成器未实跑；1.25 / 1.75 未截图 | STATE 12-03 第 106 行（§四「harness 整数输出倍率」余项） |
| GTK4 二次写主选区读回为空的修复合入后未复跑 | STATE 12-03 第 102–103 行（§四「a8 实机缺陷」） |
| `kanesumi-runtime` 未装包、deb 未跑 D-Bus；11 crate 未上传 | STATE 12-03 第 118 行与第 119–120 行（§四「发布闭环」「发布未闭环」） |
| Ether 侧 DnD 图标、launcher transcript 主题隔离 | STATE 12-03 第 122–124 行（§四「Ether 侧」） |

版本依据：`docs/THIRD_PARTY_PLAN.md` §〇-4 第 19 条（第 74–75 行），README / CHANGELOG / RELEASE 均保持
`0.1.0`，没有出现 0.9 / 1.0 的说法。

### 平台支持的出处

- 四合成器无头结论、截图通道、帧耗时：`tp-a7.md` §1 第 12–30 行、§3 第 60–67 行。
- 「mutter 无无头截图」：`tp-a7.md` §3.4（第 118 行起）。
- 真会话项（GNOME / KDE CSD / SSD、拖动缩放、悬停关闭键、portal 父窗口、文件管理器实拖）：
  `tp-a8.md` §1 第 5 项与 `scripts/field/MANUAL.md` 的描述；README 明写「本轮尚未全部跑完」。
- GPU 失败退 CPU：`tp-a5.md`；整数 2× 与老合成器余项：STATE 12-03 第 104–106 行。

## 三、`readme` 字段检查（任务第 3 条）

对 11 个发布 crate 逐个读 `Cargo.toml` 的 `readme` 并检查文件存在：

```text
kanesumi-core: readme=README.md OK (5 lines)
kanesumi-i18n: readme=README.md OK (5 lines)
kanesumi-anim: readme=README.md OK (5 lines)
kanesumi-canvas: readme=README.md OK (5 lines)
kanesumi-render: readme=README.md OK (46 lines)
kanesumi-element: readme=README.md OK (5 lines)
kanesumi-a11y: readme=README.md OK (5 lines)
kanesumi-appmenu: readme=README.md OK (5 lines)
kanesumi-platform: readme=README.md OK (5 lines)
kanesumi-controls: readme=README.md OK (5 lines)
kanesumi-harness: readme=README.md OK (5 lines)
EXIT=0
```

全部存在且都被各自 `include = [..., "README.md"]` 收进包（d1-final 已实证 11 个包能打包）；
**没有需要补文件或改指仓根 README 的 crate**。`structure` / `gallery` / `cli` 是 `publish = false`，
不在检查范围。

## 四、第一段实际执行的验收命令

```text
$ git grep -n 'readme' -- '*/Cargo.toml' + 逐文件存在性检查（见 §三）          EXIT=0
$ README 相对链接存在性检查（模板 / docs / CHANGELOG / LICENSE / PKGBUILD）    EXIT=0，无 MISSING
$ grep -oE '`(docs|packaging|templates)/[^`]+`' README.md CHANGELOG.md docs/RELEASE_0.1.0.md
  并逐个 test -e                                                              EXIT=0，无 MISSING
```

第一段未运行 dry-run / MSRV / `api_surface` / `makepkg` / 装包；第二段已补齐，见 §六。

## 五、第一段四态

- ✅ **实测通过**：11 个发布 crate 的 `readme` 字段与文件一致性；README / CHANGELOG / RELEASE 中
  文内相对链接存在性；豁免编号与 `API_STABILITY.md` §五-2 逐条对应；缺口逐条对到 STATE 12-03 §四。
- ⚠️ **只写未跑**：`docs/RELEASE_0.1.0.md` 的全链 dry-run / MSRV / 打包体积对照表，全部标「待填」；
  平台徽章类数字（帧耗时）取自 a7 报告，未在本段重测。
- ❌ **没做**：`cargo publish`、打 tag、推送、装运行时包、`API_SURFACE.txt` 变更（也不该有）。
- 🚫 **已知不做**：不改版本号、不改公共 API、不改 `GETTING_STARTED.md`（范围外，见 §一）。

## 六、第二段：最终 dry-run、上传清单与运行时包

环境：Arch Linux x86_64，rustc / cargo 1.95.0，另有 1.88.0 工具链；检出 `/home/rain/kt/l4c`，
分支 `tp/d6`，`CARGO_TARGET_DIR=/home/rain/kt/target-l4c`。原始日志在 `~/.local/state/kanesumi/tp-d6b/`。

### 6.1 验收命令（原样 + 退出码 + 汇总行）

| 命令 | 退出码 | 汇总 |
|---|---|---|
| `cargo publish --workspace --dry-run --exclude kanesumi-gallery --exclude kanesumi-cli` | **0** | 11 条 `Packaging` / `Verifying` / `Uploading`，11 条 `aborting upload due to dry run`；末行 `Finished dev profile … in 4m 58s` |
| `cargo +1.88.0 check --workspace --offline` | **0** | `Finished dev profile … in 28.93s`；harness 1 条既有 `dead_code` |
| `cargo test -p kanesumi-element --test api_surface --offline` | **0** | `1 passed; 0 failed`，与 `docs/API_SURFACE.txt`（5074 行）一致 |
| 闭包：11 个 crate 的 `cargo tree -e normal \| grep -cE 'kanesumi-(structure\|gallery\|cli)'` | **0** | 11 行全 0 |
| `makepkg -f`（`packaging/kanesumi-runtime`） | **0** | 产出 `kanesumi-runtime-0.1.0-1-any.pkg.tar.zst`（20 410 B） |
| `tar -tf kanesumi-runtime-0.1.0-1-any.pkg.tar.zst` | **0** | 11 个条目，含 `VERSION`、四语言 `common.ftl`、`LICENSE`，无字体文件 |
| `namcap …` | **0** | 两条 W（`noto-fonts` / `noto-fonts-cjk` 可能不必需）；`namcap PKGBUILD` 一条 E：`File referenced in $startdir`（配方按设计仓内构建） |
| `sudo pacman -U …` | **0** | 用户批准后装入：`kanesumi-runtime 0.1.0-1`，安装后 11.37 KiB；文件在 `/usr/share/kanesumi/{VERSION,i18n,licenses}` |
| deb 配方 | **❌ 未运行** | 本机无 dpkg 工具 |

网络状况：crates.io 索引出现多次 `spurious network error … Timeout`，cargo 自动重试后继续，最终 EXIT=0；
没有任何一步以「网络不可达」失败。

### 6.2 与 tp-d1-final 逐 crate 对照

| crate | d1-final 文件 / 打包 / 压缩 | 本轮 | 差异归因 |
|---|---|---|---|
| core | 21 / 226.1 KiB / 68.6 KiB | 22 / 244.9 KiB / 74.2 KiB | +`src/high_contrast.rs`（g2b） |
| anim | 11 / 31.8 / 11.3 | 11 / 31.8 / 11.3 | 无改动 |
| canvas | 39 / 539.0 / 156.1 | 39 / 539.0 / 156.1 | 无改动 |
| element | 34 / 604.2 / 168.8 | 35 / 654.5 / 182.4 | +`src/action.rs`（b3） |
| a11y | 7 / 61.7 / 20.1 | 7 / 67.9 / 22.1 | 源文件扩写（g1），无新文件 |
| appmenu | 11 / 66.1 / 19.8 | 11 / 66.1 / 19.8 | 无改动 |
| i18n | 11 / 31.8 / 10.9 | 16 / 78.1 / 25.0 | +`src/format/{mod,glibc/*}` 五件（g5） |
| platform | 22 / 243.7 / 66.8 | 24 / 330.0 / 88.8 | +`src/tray/{mod,linux}.rs`（d12） |
| render | 14 / 323.9 / 88.4 | 14 / 323.9 / 88.3 | 源码无改动；0.1 KiB 来自剪枝 `Cargo.lock` |
| controls | 91 / 2.2 MiB / 557.1 | 93 / 2.3 MiB / 583.5 | +`src/hc.rs`（g2b）、`src/spellcheck.rs`（a10） |
| harness | 43 / 1.3 MiB / 372.0 | 43 / 1.3 MiB / 379.2 | 源文件扩写（g2b 系统主题、b2c 拖放归一） |

顺序与跳过项同 d1-final：11 个 crate 全部出现，`structure` / `gallery` / `cli` 因 `publish = false` 静默跳过。
包内清单没有 `path = ".."`，也没有引用未发布 crate（`grep` 无命中）。

### 6.3 告警与观察

- harness 1 条 `layer_shell` / `appmenu` 未读，d1-final 同一条，存量。
- platform verify 时 2 条 `UnsupportedBackend` / `UNSUPPORTED_REASON` 未使用：Linux 下非 Linux 兜底分支
  缺 `cfg` 门的老问题，不是本轮引入，未修（范围外）。
- 57 条 `ignoring test / example … not included in the published package`，是 `include` 白名单的正常提示。
- `Cargo.lock` 里 `async-executor v1.14.0` / `pin-project-lite v0.2.17` 已被 yank，cargo 只警告不改锁；
  留给后续依赖升级。
- `docs/API_SURFACE.txt` 相对第一段的 26 行增量来自 main 上的 tp-g2b，不是本段改动；闸门实测通过。

### 6.4 `docs/RELEASE_0.1.0.md` 填实

- 状态由「骨架 / 待填」改为「已实测，未上传」。
- §二 给出 11 个 crate 的逐条 `cargo publish -p …` 命令，每条后接 `cargo search … --limit 1`；
  另给 crates.io API 的可见性检查。
- §三 填入 dry-run / MSRV / `api_surface` / 闭包 / 体积对照的真实结果，并单列告警与网络情况。
- §五 填入 `makepkg` / `tar -tf` 的结果与 `.PKGINFO` 核对；`namcap` / `pacman -U` / deb 记 ❌。
- §六 保留 yank 语义（版本不能删除，只能 yank 后发 0.1.1）与中途失败处理。
- §四 的 tag 命令保留为「用户下令后执行」，本轮未打 tag、未推送。

### 6.5 运行时包清单

`.PKGINFO`：`pkgver = 0.1.0-1`、`arch = any`、`license = Apache-2.0`、
`depend = noto-fonts` / `noto-fonts-cjk`、两条 `optdepend`（`xdg-desktop-portal` 与 `-gtk`）。
包内只有 `usr/share/kanesumi/VERSION`、四语言 `common.ftl` 与 `LICENSE`，符合「只装数据」的配方。
装包体积 11 645 B，压缩包 20 410 B。

## 六-2、tp-b2c 合入后复跑（`55ce556`）

整链 `cargo publish --workspace --dry-run` 与 `cargo +1.88.0 check --workspace --offline` 均 EXIT=0；
11 个 crate 全过。逐 crate 体积只有 `harness` 压缩体积 378.2 → 379.2 KiB（b2c 的拖放归一与单测），
其余一致。日志 `~/.local/state/kanesumi/d6-final/{publish,msrv}.log`。真发布仍未执行。

## 七、最终四态

- ✅ **实测通过**：最终代码上的 11 crate 整链 dry-run（EXIT=0）；MSRV 1.88；`api_surface`；
  发布闭包全 0；包内清单无包外路径 / 无未发布引用；11 crate 体积与 d1-final 逐条对照并归因；
  `makepkg -f` 与 `tar -tf`；运行时包 `.PKGINFO` 与配方一致；RELEASE 清单 11 条命令与 yank / tag 语义。
- ⚠️ **受限或未验证**：platform 两条 `dead_code` 是存量问题；crates.io 索引多次
  超时后重试成功；dry-run 仍不覆盖 crates.io 服务端校验（分类 / 所有者 / 名字冲突）；
  `namcap PKGBUILD` 的 `$startdir` E 是仓内构建配方的已知限制（上传 AUR 前须改 tarball source）。
- ❌ **没做**：`cargo publish`、占名、打 tag、推送、deb 在 dpkg 环境实跑。
- 🚫 **已知不做 / 不改**：不改版本号（保持 `0.1.0`）、不改公共 API、不动 `API_SURFACE.txt`；
  范围外的 platform `cfg` 告警与 yanked 依赖不顺手修。

## 八、边界（两段合并）

- 本分支改动：`README.md`、`CHANGELOG.md`、`docs/RELEASE_0.1.0.md`、`docs/DEV_GUIDE.md`（发布段）、
  `docs/third_party/reports/tp-d6.md`。第二段在 g2b 合入后给 README / CHANGELOG 补了高对比能力与
  真会话截图缺口各一条。
- 未触碰 `docs/STATE_*`、`docs/ROADMAP_*`、`tasks/README.md`、`BRANCHES.md`、`docs/API_SURFACE.txt`。
- 未推送；分支只在本机 `tp/d6`。
- 临时 / 生成物：`~/.local/state/kanesumi/tp-d6b/` 下的日志；`packaging/kanesumi-runtime/` 下的
  `makepkg` 工作目录与 `kanesumi-runtime-0.1.0-1-any.pkg.tar.zst`（均在 `.gitignore` 内，保留供验包）。
  未清理任何人的 worktree。
