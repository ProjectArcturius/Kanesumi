# tp-d6（第一段）：0.1.0 发布收口 · 对外文档

基于 `main` `55bacf9` 的 `tp/d6`，独立检出 `/home/rain/kt/l4b`。本段只做文档，未运行第二段的
dry-run / MSRV / 装包验收；`CARGO_TARGET_DIR=/home/rain/kt/target-l4b` 本轮未用到（无编译校验需求）。

**结论**：仓根 `README.md` 已按「Linux Wayland 上的 Rust 界面框架」重写，列出 11 个发布 crate 的分工、
模板入口、运行时包、按 a7 结论写的平台支持（无头结果统一写成「无头模式下」），并把 0.1.0 的八条
**已知豁免**写成「豁免，不是稳定承诺」；`CHANGELOG.md` 新建，只含 0.1.0 一节（能力分组 + 照抄的
豁免表 + 带出处的已知缺口）；11 个发布 crate 的 `readme` 字段全部指向存在的 `README.md`，无需改动；
`docs/RELEASE_0.1.0.md` 起了骨架，数字标「待填」。未改版本号、公共 API、`API_SURFACE.txt`，
未 `cargo publish`、未打 tag、未推送。

## 一、改动文件

| 文件 | 改动 |
|---|---|
| `README.md` | 整篇重写为第三方可见的框架 README |
| `CHANGELOG.md` | 新建，仅 0.1.0 一节 |
| `docs/RELEASE_0.1.0.md` | 新建骨架（上传顺序 / 发布前验收 / tag / 运行时包 / 出错处理），数字待第二段 |
| `docs/DEV_GUIDE.md` | 只改「发布 / 模板」一段：名单由十个改十一个（含 render），指向 README / CHANGELOG / RELEASE |
| `docs/third_party/reports/tp-d6.md` | 本报告 |

范围外未改：`docs/GETTING_STARTED.md` §三 仍写「render / structure 不发布」——与 tp-d5 / d1-final 的
11 crate 口径不符，但不在本卡允许改动内，留给调度者补一行。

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

## 四、验收命令（本段实际执行的）

```text
$ git grep -n 'readme' -- '*/Cargo.toml' + 逐文件存在性检查（见 §三）          EXIT=0
$ README 相对链接存在性检查（模板 / docs / CHANGELOG / LICENSE / PKGBUILD）    EXIT=0，无 MISSING
$ grep -oE '`(docs|packaging|templates)/[^`]+`' README.md CHANGELOG.md docs/RELEASE_0.1.0.md
  并逐个 test -e                                                              EXIT=0，无 MISSING
```

未运行（第二段）：`cargo publish --workspace --dry-run …`、`cargo +1.88.0 check --workspace`、
`api_surface`、`makepkg`、`tar -tf`、`namcap`、`pacman -U`。

## 五、四态

- ✅ **实测通过**：11 个发布 crate 的 `readme` 字段与文件一致性；README / CHANGELOG / RELEASE 中
  文内相对链接存在性；豁免编号与 `API_STABILITY.md` §五-2 逐条对应；缺口逐条对到 STATE 12-03 §四。
- ⚠️ **只写未跑**：`docs/RELEASE_0.1.0.md` 的全链 dry-run / MSRV / 打包体积对照表，全部标「待填」；
  平台徽章类数字（帧耗时）取自 a7 报告，未在本段重测。
- ❌ **没做**：`cargo publish`、打 tag、推送、装运行时包、`API_SURFACE.txt` 变更（也不该有）。
- 🚫 **已知不做**：不改版本号、不改公共 API、不改 `GETTING_STARTED.md`（范围外，见 §一）。

## 六、第二段待办（等 tp-g2b 合入后）

1. 在 `main`（含 g2b）上重跑 `cargo publish --workspace --dry-run --exclude kanesumi-gallery --exclude kanesumi-cli`，
   记录退出码与 11 条 Packaging / Uploading / Verifying 汇总。
2. 重跑 `cargo +1.88.0 check --workspace --offline` 与 `api_surface`，填 `RELEASE_0.1.0.md` §三。
3. 逐 crate 体积与 d1-final §二 对照；有差异就写清原因（新增代码 / 依赖 / 剪枝 `Cargo.lock`）。
4. `kanesumi-runtime`：`makepkg -f` + `tar -tf` + `namcap`；`pacman -U` 先问用户，不批记 ❌。
5. 若 g2b 带来高对比实现，README 的「能力概览」与 CHANGELOG 0.1.0 需补一行；同时复核 README
   中「真会话尚未全部跑完」的表述是否仍成立（a8b 结果）。
6. 顺带由调度者补 `docs/GETTING_STARTED.md` §三 的 `render` 发布口径（本卡范围外）。

## 七、边界

- 未触碰 `docs/STATE_*`、`docs/ROADMAP_*`、`tasks/README.md`、`BRANCHES.md`、`docs/API_SURFACE.txt`。
- 未推送；分支只在本机 `tp/d6`。
- 未清理任何人的 worktree；本段未产生临时文件。
