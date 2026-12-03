# Kanesumi 0.1.0 首发上传清单（已执行）

> **状态：已按本清单发布（2026-12-03，用户明令）。** 11 个 crate 按依赖序上传 crates.io 成功，
> 全部 `0.1.0`；GitHub draft release `v0.1.0` 已建，附运行时包。上传日志
> `~/.local/state/kanesumi/publish-0.1.0/`。draft 未发布前 tag 不存在，正式 tag 由用户点发布时创建。
>
> 依据：`docs/THIRD_PARTY_PLAN.md` §〇-4 第 19 条（首发保持 `0.1.0`）、
> `docs/API_STABILITY.md` §五-2（八条结构化豁免）、`docs/third_party/reports/tp-d1-final.md`
> （整链 dry-run 第一次通过）。环境：Arch Linux，rustc / cargo 1.95.0，
> `CARGO_TARGET_DIR=/home/rain/kt/target-l4c`；原始日志在 `~/.local/state/kanesumi/tp-d6b/`。
> 本页只写命令，不执行；`cargo publish` 只在用户明确下令后执行。

## 一、前提与禁项

- 版本保持 `0.1.0`；不改公共 API、不动 `docs/API_SURFACE.txt`。
- 11 个 crate 名称 2026-12-03 查得 crates.io **HTTP 404（未占）**，本轮不占名。
- `kanesumi-structure` / `kanesumi-gallery` / `kanesumi-cli` 是 `publish = false`，不在名单。
- `kanesumi-render` 上架但**无 semver 承诺**，harness 以 `=0.1.0` 精确钉住；发布顺序不能把它排到
  harness 之后。
- `crates.io` 的版本**不能删除，只能 yank**。内容有错时发 `0.1.1` 修正，不要指望重传 `0.1.0`。

## 二、上传顺序（按依赖；实际以 `cargo tree` 复核）

| # | crate | 说明 |
|---:|---|---|
| 1 | `kanesumi-core` | 无 workspace 依赖 |
| 2 | `kanesumi-i18n` | 无 workspace 依赖 |
| 3 | `kanesumi-anim` | 依赖 registry 上的 `sokuou = "1.0"` |
| 4 | `kanesumi-canvas` | 依赖 core |
| 5 | `kanesumi-render` | 依赖 core / canvas；实现 crate，无 semver 承诺 |
| 6 | `kanesumi-element` | 依赖 core / canvas / anim |
| 7 | `kanesumi-a11y` | 依赖 core / element |
| 8 | `kanesumi-appmenu` | 无 workspace 依赖 |
| 9 | `kanesumi-platform` | 依赖 appmenu / canvas |
| 10 | `kanesumi-controls` | 依赖 core / canvas / anim / element / i18n / platform（可选） |
| 11 | `kanesumi-harness` | 依赖 core / canvas / render(=0.1.0) / anim / controls / platform / element / appmenu / a11y（可选） |

每个 crate 的单个上传步骤（严格按上表顺序；每条 `cargo search` 查到再发下一个）：

```bash
# 1. core
cargo publish -p kanesumi-core
cargo search kanesumi-core --limit 1

# 2. i18n
cargo publish -p kanesumi-i18n
cargo search kanesumi-i18n --limit 1

# 3. anim（依赖 registry 上的 sokuou 1.0）
cargo publish -p kanesumi-anim
cargo search kanesumi-anim --limit 1

# 4. canvas
cargo publish -p kanesumi-canvas
cargo search kanesumi-canvas --limit 1

# 5. render（实现 crate，无 semver 承诺）
cargo publish -p kanesumi-render
cargo search kanesumi-render --limit 1

# 6. element
cargo publish -p kanesumi-element
cargo search kanesumi-element --limit 1

# 7. a11y
cargo publish -p kanesumi-a11y
cargo search kanesumi-a11y --limit 1

# 8. appmenu
cargo publish -p kanesumi-appmenu
cargo search kanesumi-appmenu --limit 1

# 9. platform
cargo publish -p kanesumi-platform
cargo search kanesumi-platform --limit 1

# 10. controls
cargo publish -p kanesumi-controls
cargo search kanesumi-controls --limit 1

# 11. harness（最后；render 以 =0.1.0 钉住）
cargo publish -p kanesumi-harness
cargo search kanesumi-harness --limit 1
```

索引有延迟；`cargo search` 还查不到时不要硬发下一个，先等 1–2 分钟再查。也可以直接看
`https://crates.io/api/v1/crates/<crate>` 的 HTTP 状态与 `max_version`。
若下一步报 `no matching package named <前序 crate> found`，就是前序还没进索引，不是清单缺项。
上传失败时先看错误：名称冲突 / 所有者 / 分类属服务端校验，dry-run 覆盖不到。

## 三、发布前验收（2026-12-03 在 `main` `47054e8` 实测）

```bash
# 1. 整链 dry-run（照 tp-d1-final 原样参数）
cargo publish --workspace --dry-run --exclude kanesumi-gallery --exclude kanesumi-cli

# 2. MSRV（照 tp-d1-final §4）
cargo +1.88.0 check --workspace --offline

# 3. 接口闸门（公共面必须零变化）
cargo test -p kanesumi-element --test api_surface

# 4. 发布闭包：不能有包内清单指向未发布 crate
for c in core i18n anim canvas render element a11y appmenu platform controls harness; do
  cargo tree -p kanesumi-$c -e normal --offline | grep -cE 'kanesumi-(structure|gallery|cli)'
done
```

| 项 | 结果 | 与 tp-d1-final 对照 |
|---|---|---|
| dry-run 11 个 crate `EXIT` | **0**：11 条 `Packaging` / `Verifying` / `Uploading`，11 条 `aborting upload due to dry run` | 同为 0；同样 11 个 crate、同样跳过 gallery / cli / structure |
| MSRV `cargo +1.88.0 check` | **0**，`Finished dev profile in 28.93s` | 同为 0（d1-final 19.06s） |
| `api_surface` | **1 passed; 0 failed**，与 `docs/API_SURFACE.txt`（5074 行）一致 | d1-final 未重跑；本轮实测零差异 |
| 发布闭包计数 | 11 行全 **0**，`EXIT=0` | 同为全 0 |
| 逐 crate 打包体积 | 见 §三-2；差异均可归因到 d1-final 之后合入的书 | d1-final §二 表 |

原始日志（持久路径）：`~/.local/state/kanesumi/tp-d6b/` 下的 `publish-dry-run.log`、
`msrv-1.88.log`、`api-surface.log`、`closure.log`、`makepkg.log`、`tar-tf.log`。

### 三-1 汇总行

```text
# dry-run（最后一行；前面 11 组 Packaging/Verifying 逐 crate 见日志）
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4m 58s
EXIT=0

# MSRV
warning: `kanesumi-harness` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 28.93s
EXIT=0

# api_surface
test public_api_surface_matches_snapshot ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
EXIT=0
```

### 三-2 逐 crate 体积对照

体积取 `cargo publish` 自报的打包 / 压缩值（含 cargo 1.95 默认塞进包的剪枝 `Cargo.lock`）。

| crate | d1-final 文件 / 打包 / 压缩 | 本轮文件 / 打包 / 压缩 | 差异归因（d1-final 之后合入） |
|---|---|---|---|
| kanesumi-core | 21 / 226.1 KiB / 68.6 KiB | 22 / 244.9 KiB / 74.2 KiB | +`src/high_contrast.rs`（tp-g2b） |
| kanesumi-anim | 11 / 31.8 KiB / 11.3 KiB | 11 / 31.8 KiB / 11.3 KiB | 无改动 |
| kanesumi-canvas | 39 / 539.0 KiB / 156.1 KiB | 39 / 539.0 KiB / 156.1 KiB | 无改动 |
| kanesumi-element | 34 / 604.2 KiB / 168.8 KiB | 35 / 654.5 KiB / 182.4 KiB | +`src/action.rs`（tp-b3） |
| kanesumi-a11y | 7 / 61.7 KiB / 20.1 KiB | 7 / 67.9 KiB / 22.1 KiB | 源文件扩写（tp-g1 动作回灌），无新文件 |
| kanesumi-appmenu | 11 / 66.1 KiB / 19.8 KiB | 11 / 66.1 KiB / 19.8 KiB | 无改动 |
| kanesumi-i18n | 11 / 31.8 KiB / 10.9 KiB | 16 / 78.1 KiB / 25.0 KiB | +`src/format/{mod.rs,glibc/*.rs}` 五件（tp-g5） |
| kanesumi-platform | 22 / 243.7 KiB / 66.8 KiB | 24 / 330.0 KiB / 88.8 KiB | +`src/tray/{mod,linux}.rs`（tp-d12） |
| kanesumi-render | 14 / 323.9 KiB / 88.4 KiB | 14 / 323.9 KiB / 88.3 KiB | 源码自 d1-final 无改动；0.1 KiB 差异应为随包剪枝 `Cargo.lock` 变化所致（推断） |
| kanesumi-controls | 91 / 2.2 MiB / 557.1 KiB | 93 / 2.3 MiB / 583.5 KiB | +`src/hc.rs`（tp-g2b）、`src/spellcheck.rs`（tp-a10） |
| kanesumi-harness | 43 / 1.3 MiB / 372.0 KiB | 43 / 1.3 MiB / 379.2 KiB | 源文件扩写（tp-g2b 系统主题等），无新文件 |

绝对体积仍可接受（最大 controls 583.5 KiB、harness 379.2 KiB 压缩），无需加 `exclude` 瘦身。

> **tp-b2c 合入后复跑（`55ce556`）**：整链 dry-run 与 MSRV 1.88 均 EXIT=0，11 个 crate 全过；
> 逐 crate 体积只有 `harness` 压缩体积 378.2 → 379.2 KiB，其余与上表一致。日志
> `~/.local/state/kanesumi/d6-final/`。
11 个包内清单都只写 `version` 依赖：`grep -rn 'path *= *"\.\.' $CARGO_TARGET_DIR/package/*/Cargo.toml`
无命中；也没有任何包引用 `kanesumi-structure` / `gallery` / `cli`。

### 三-3 本轮观察到的告警

- **编译告警**：harness 1 条（`Shell` 的 `layer_shell` / `appmenu` 字段未读，d1-final 同一条，
  既有存量）；platform 在 verify 时 2 条（`UnsupportedBackend` 未构造、`UNSUPPORTED_REASON` 未使用，
  是 Linux 下非 Linux 兜底分支缺 `cfg` 门的老问题）。两条都不是错误，本轮不修。
- **cargo 打包提示**：57 条 `ignoring test / example … not included in the published package`，
  是 `include` 白名单刻意不收测试与示例后的正常提示，不是失败。
- **网络**：crates.io 索引访问出现多次 `spurious network error … Timeout was reached`，cargo 自动重试后
  全部继续；最终 `EXIT=0`。若真发布时持续超时，按 §六「前序 crate 未进索引」处理，不要连发。
- **锁文件**：`Cargo.lock` 中 `async-executor v1.14.0`、`pin-project-lite v0.2.17` 已被 crates.io yank，
  cargo 只提示不改锁；不影响本次打包与 verify，留给后续依赖升级处理。

## 四、上传之后

```bash
# 全部 11 个 crate 可见后打 tag（由用户下令后执行；本轮不推）
git tag -a v0.1.0 -m "Kanesumi 0.1.0"
git push origin v0.1.0
```

- tag 打在真正上传所用的那个提交上；先确认该提交已合入 `main` 并推送。
- 打 tag 后不允许移动 / 改写该 tag。

## 五、运行时包 `kanesumi-runtime`

```bash
cd packaging/kanesumi-runtime
makepkg -f
tar -tf kanesumi-runtime-0.1.0-1-any.pkg.tar.zst | head
namcap kanesumi-runtime-0.1.0-1-any.pkg.tar.zst
sudo pacman -U kanesumi-runtime-0.1.0-1-any.pkg.tar.zst   # 必须先问用户
```

本段实测（2026-12-03，同一检出）：

| 命令 | 退出码 | 结果 |
|---|---|---|
| `makepkg -f` | **0** | 产出 `kanesumi-runtime-0.1.0-1-any.pkg.tar.zst`（20 410 B），装包体积 11 645 B |
| `tar -tf …` | **0** | 11 个条目：`.PKGINFO` / `.BUILDINFO` / `.MTREE`、`VERSION`、四语言 `common.ftl`、`LICENSE`；无字体文件 |
| `namcap …` | **0** | 两条 W（`noto-fonts` / `noto-fonts-cjk` 可能不必需）；`namcap PKGBUILD` 另有一条 E（见下） |
| `sudo pacman -U …` | **0** | 用户批准后装入本机：`kanesumi-runtime 0.1.0-1`，安装后 11.37 KiB |

`namcap PKGBUILD` 的 E 是 `File referenced in $startdir`：本配方按设计从源码树取资源（真源唯一，
不在 packaging 下另存副本），只能在仓内构建；上传 AUR 前须改成整仓 tarball 的 `source`，否则
namcap 的该条不会消失。这是配方注释里已写明的已知限制，不是本轮漏改。

`tar -xOf … .PKGINFO` 核对：`pkgver = 0.1.0-1`、`arch = any`、`license = Apache-2.0`、
`depend = noto-fonts / noto-fonts-cjk`、两条 `optdepend`（xdg-desktop-portal 及其 gtk 后端）与配方一致。

- deb 配方（`packaging/kanesumi-runtime/debian/`）尚未在 dpkg 环境实跑；本机无 dpkg 工具，
  照实记 ❌。

## 六、出错处理

| 情形 | 处理 |
|---|---|
| 前序 crate 未进索引 | 等 1–2 分钟再 `cargo search`；不要连发 |
| 名字被占 / 所有者不对 | 停手，报告给用户；不改 crate 名自行绕过 |
| 上传内容有误（已上架） | `cargo yank --version 0.1.0 -p <crate>`，再发 `0.1.1`；版本不能删除 |
| 上传中途失败 | 已成功的 crate 保留；从失败那个继续，不重传已成功的版本 |
| tag 打错 | 未推送前可删本地 tag；已推送后不改写历史，另发修正说明 |

## 七、执行结果（2026-12-03）

- **11 / 11 已上传**，版本全部 `0.1.0`，核对接口均 200：
  `core` / `i18n` / `anim` / `canvas` / `render` / `element` / `a11y` / `appmenu` / `platform` /
  `controls` / `harness`。
- 上传途中遇到两次 crates.io 侧限制，均按本页「出错处理」重试后成功：
  新 crate 频率限制（429，`core` 之后的第 6 个起）；索引 `config.json` 下载失败（网络，重试 30 秒）。
  已成功的 crate 未重传。
- 运行时包：AUR `kanesumi-runtime` 已发布 `0.1.0-1`（<https://aur.archlinux.org/packages/kanesumi-runtime>），
  以 v0.1.0 整仓 tarball 为 source；本机 Arch 配方已构建并经用户批准 `pacman -U` 实装（11.37 KiB）；
  Debian 包在无 `dpkg-deb` 环境下用 `ar` / `tar` 组装，control 与文件清单已核对，未做 dpkg 安装验证。
- GitHub：draft release `v0.1.0` 已建，附 `kanesumi-runtime-0.1.0-1-any.pkg.tar.zst`、
  `kanesumi-runtime_0.1.0_all.deb`、`SHA256SUMS` 与两张横幅。**未点发布、未创建正式 tag。**
- 未改版本号、公共 API、`docs/API_SURFACE.txt`。
