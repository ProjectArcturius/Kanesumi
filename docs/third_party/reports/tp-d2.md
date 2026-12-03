# tp-d2：运行时资源包 `kanesumi-runtime`

基于 tp/d4（未合入）。分支 `tp/d2`，工作现场 `/home/rain/kt/l4b`。

**结论一句话**：`kanesumi-i18n` 已改成「环境变量 → `/usr/share/kanesumi/i18n` → `/usr/share/ether/i18n` →
内置」四级查找，包内 `VERSION` 主次版本不匹配只写诊断；`kanesumi-runtime` 的 Arch 包已实打出并通过
`tar -tf` 清单核对，deb 配方已写但本机无 dpkg 工具，**未运行**。

## 一、改动文件

| 文件 | 改动 |
|---|---|
| `kanesumi-i18n/src/lib.rs` | 新增 `RUNTIME_ROOT` / `RUNTIME_DIR`；`default_dirs` 改为四级顺序；私有 `version_diag_at`（VERSION 校验）；4 个新单测 |
| `packaging/kanesumi-runtime/PKGBUILD` | 新增：只装数据的 Arch 配方；`pkgver` 与 crate 版本不一致即失败 |
| `packaging/kanesumi-runtime/.gitignore` | 新增：排除 `src/`、`pkg/`、`*.pkg.tar.*` |
| `packaging/kanesumi-runtime/debian/{control,install,rules,changelog,copyright,source/format}` | 新增：deb 配方（未实跑） |
| `docs/third_party/reports/tp-d2.md` | 本报告 |
| `docs/CANON_VS_TEMPORARY.md` | 只追加 L4 段 T70–T74 |

## 二、内容清单（任务书第 1 条，按 tp-a0 类别 2、5 逐行）

| 普查编号 | 内容 | 决定 | 理由 |
|---|---|---|---|
| A1-8 | `ETHER_I18N_DIR` 环境变量 | **不进包** | 属查找顺序；`KANESUMI_I18N_DIR` 优先、旧名保留为别名 |
| B2-8 | `/usr/share/ether/i18n` | **进包（换根）** | 语言包装到 `/usr/share/kanesumi/i18n`；Ether 根降为兼容层 |
| B2-8 | cli 的 deb 布局（manifests / applications / icons） | **不进包** | 属于应用包与 cli，不属运行时数据；且 cli 不发布 |
| B2-9 / E5-1 | 字体固定候选链（Noto / DejaVu） | **不进包、只声明依赖** | 字体文件归发行版；Arch `noto-fonts` + `noto-fonts-cjk`，deb `fonts-noto-core` + `fonts-noto-cjk` |
| E5-2 | 字体索引缓存 `$XDG_RUNTIME_DIR/kanesumi/fonts-v1.idx` | **不进包** | 运行时缓存，安装包不该带 |
| E5-3 | freedesktop 图标主题查找 | **不进包** | 由 tp-b4 的图标查找负责；本包不复制系统图标 |
| E5-4 | 壁纸 / 背板参数（Ether `theme.toml`） | **不进包** | 属 Ether 主题，按架构 §3 只在探测到 Ether 时读 |
| E5-5 | 语言包目录 | **进包** | 本任务主项，见 B2-8 |
| — | `common.ftl` × 4 语言 | **进包** | 四个 1.0 语言的运行时覆盖层；内置资源仍是兜底 |
| — | `VERSION` | **进包** | 版本标记，供应用启动时诊断 |

字体只声明依赖、包内零字体文件，符合任务书第 1 条。

## 三、查找顺序与版本校验

`default_dirs()` 现在返回（高 → 低）：

1. `KANESUMI_I18N_DIR`（未设时读 `ETHER_I18N_DIR`，可多个目录）；
2. `/usr/share/kanesumi/i18n`；
3. `/usr/share/ether/i18n`（Ether 兼容）；
4. crate 内置四语言资源（不在目录列表里，由 `Catalog` 兜底）。

目录不要求存在：读不到就自然落到下一级。版本校验只读 `/usr/share/kanesumi/VERSION`，
与 `kanesumi-i18n` 的 `major.minor` 比较；不一致时 `log::warn!` 一行，**资源照常加载**。
校验放在全局目录初始化处（首次取文案时），不在每次查询里重复读盘。

## 四、验收命令（原样 + 退出码 + 汇总行）

环境：`export CARGO_TARGET_DIR=/home/rain/kt/target-l4b CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=5`。

```text
$ cargo test -p kanesumi-i18n
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
EXIT=0
```

```text
$ cargo clippy -p kanesumi-i18n --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.15s
EXIT=0（零告警）
```

```text
$ cd packaging/kanesumi-runtime && makepkg -f
==> 製作完成：kanesumi-runtime 0.1.0-1
EXIT=0
```

```text
$ dpkg-buildpackage -us -uc -b
未运行：本机 Arch Linux，无 dpkg-buildpackage / debhelper
```

## 五、包内容（`tar -tf` 原样）

产物：`packaging/kanesumi-runtime/kanesumi-runtime-0.1.0-1-any.pkg.tar.zst`

```text
.BUILDINFO
.MTREE
.PKGINFO
usr/
usr/share/
usr/share/kanesumi/
usr/share/kanesumi/i18n/
usr/share/kanesumi/i18n/en-US/
usr/share/kanesumi/i18n/en-US/common.ftl
usr/share/kanesumi/i18n/ja-JP/
usr/share/kanesumi/i18n/ja-JP/common.ftl
usr/share/kanesumi/i18n/zh-CN/
usr/share/kanesumi/i18n/zh-CN/common.ftl
usr/share/kanesumi/i18n/zh-TW/
usr/share/kanesumi/i18n/zh-TW/common.ftl
usr/share/kanesumi/VERSION
usr/share/licenses/
usr/share/licenses/kanesumi-runtime/
usr/share/licenses/kanesumi-runtime/LICENSE
```

与第二节清单逐行对照：语言包 4 条、`VERSION` 1 条、许可证 1 条，全部命中；无字体文件、
无图标、无缓存。`VERSION` 内容实测为 `0.1.0`（`tar -xOf … usr/share/kanesumi/VERSION`）。

deb 侧清单（`debian/install`，未实跑）与之等价：
`usr/share/kanesumi/VERSION`、`usr/share/kanesumi/i18n/{en-US,ja-JP,zh-CN,zh-TW}/common.ftl`。

## 六、未做 / 未验证

- ✅ `cargo test` / `cargo clippy` / `makepkg -f` / `tar -tf`：实测通过。
- ⚠️ 版本校验只测了函数级（`version_diag_at` 三例），没有安装真包后启动 Gallery 的日志验证。
- ❌ `dpkg-buildpackage`：未运行。Debian 上跑法：
  ```bash
  cd packaging/kanesumi-runtime
  dpkg-buildpackage -us -uc -b        # 需要 debhelper-compat (= 13)
  dpkg -c ../kanesumi-runtime_0.1.0_all.deb
  ```
- ❌ 装包后不设环境变量启动 Gallery、确认日志「从运行时根加载」：未运行，需用户批准
  `pacman -U` 后才能做；本轮不自行装包。
- ⚠️ 查找顺序的「真根」不可写，测试用临时目录模拟四级链；真实 `/usr/share/kanesumi` 命中待装包后验证。
- ❌ 未上传 AUR、未建仓库（任务书明确不做）。

## 七、新增公共项清单

| 项 | 谁消费 | 怎么用 | 失败怎么表现 |
|---|---|---|---|
| `kanesumi_i18n::RUNTIME_ROOT` | 打包 / 诊断侧 | 拼资源根路径 | 只是常量 |
| `kanesumi_i18n::RUNTIME_DIR` | 应用与测试 | 传 `default_dirs` / `Catalog` | 目录不存在则落下一级 |
| `SYSTEM_DIR` 语义变更 | 现有 Ether 集成 | 仍是常量，但降为兼容层 | 无 Ether 目录则跳过 |

`version_diag_at` / `dirs_from` / `major_minor` 均为私有，未扩大公共面；未改 `API_SURFACE.txt`。

## 八、边界与阻塞

- 只改任务书允许的路径；未动 `STATE` / `ROADMAP` / `BRANCHES` / `tasks/README`，未新增依赖。
- 阻塞点：本机无 Debian 打包工具链、装包需用户批准；两项都已按「未运行」划界，不写成通过。
- 版本对应规则：Arch `pkgver` 与 deb changelog 版本即包版本，且 Arch 构建时校验其等于
  `kanesumi-i18n` 的 crate 版本；`VERSION` 由构建生成，不另存真值。校验粒度见
  `CANON_VS_TEMPORARY.md` T71。
