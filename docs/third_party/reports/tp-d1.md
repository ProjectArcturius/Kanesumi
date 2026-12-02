基于 tp/d2（未合入）。

# tp-d1：发布清单（manifest、MSRV、Sokuou、dry-run）

环境：Arch Linux，`rustc 1.95.0 / cargo 1.95.0`（rustup 只有 stable 一个工具链），
`CARGO_TARGET_DIR=/home/rain/kt/target-l4c`。本阶段**不占名、不上传**，只跑 dry-run。

**结论一句话**：10 个发布 crate 的清单已补全、gallery / cli / render / structure 已挡上传（后两个为用户
2026-12-02 拍板不发布）、Sokuou 已从 git 依赖改为 registry 版本 + 根 `[patch.crates-io]`；本机
**4 个 crate（core / i18n / platform / appmenu）dry-run 全流程（打包 + verify 编译）通过**，其余卡在两处
**与清单无关**的前置：Sokuou 未上架（anim 及其下游）与 crates.io 首次发布的顺序约束（依赖还没上架）；
MSRV 按静态证据写 `1.88`，**未用旧工具链实测**。另发现 **canvas 有一个真打包缺陷**（`include_str!`
指向包外资产），依赖到位后也会 verify 失败。

## 一、验收（命令原样 + 退出码 + 汇总行）

### 1. `cargo check --workspace`

```text
$ cargo check --workspace
warning: `kanesumi-harness` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.07s
EXIT=0
```

唯一告警是**既有**的 `kanesumi-platform/src/lib.rs:200 UNSUPPORTED_REASON is never used`（非 Linux 分支的
死代码），与本书无关，未顺手修（参任务书「范围外只报告」）。

### 2. `cargo publish --workspace --dry-run --exclude kanesumi-gallery --exclude kanesumi-cli`

```text
$ cargo publish --workspace --dry-run --exclude kanesumi-gallery --exclude kanesumi-cli
    Updating crates.io index
   Packaging kanesumi-core v0.1.0 (/home/rain/kt/l4c/kanesumi-core)
warning: ignoring test `scroll_tracker_golden` as `tests/scroll_tracker_golden.rs` is not included in the published package
warning: ignoring test `scroll_tracker_review` as `tests/scroll_tracker_review.rs` is not included in the published package
    Packaged 21 files, 224.8KiB (68.2KiB compressed)
   Packaging kanesumi-anim v0.1.0 (/home/rain/kt/l4c/kanesumi-anim)
warning: ignoring test `tokens_match_assets` as `tests/tokens_match_assets.rs` is not included in the published package
    Updating crates.io index
error: failed to prepare local package for uploading

Caused by:
  no matching package named `sokuou` found
  location searched: crates.io index
  required by package `kanesumi-anim v0.1.0 (/home/rain/kt/l4c/kanesumi-anim)`
EXIT=101
```

本机 cargo **支持** `--workspace` 发布（1.95.0 已有该选项），不需要退化成手工按依赖序跑。
但 `--workspace` 遇第一个失败即中止，全貌要用下面的逐 crate 结果。

### 3. 逐 crate：`cargo publish --dry-run -p <crate>`

| crate | 退出码 | 结果 |
|---|---|---|
| `kanesumi-core` | 0 | ✅ 打包 21 文件 224.8KiB（68.2KiB 压缩）+ verify 编译通过 |
| `kanesumi-i18n` | 0 | ✅ 打包 11 文件 31.6KiB（10.8KiB）+ verify 通过 |
| `kanesumi-platform` | 0 | ✅ 打包 21 文件 201.0KiB（55.3KiB）+ verify 通过 |
| `kanesumi-appmenu` | 0 | ✅ 打包 11 文件 66.0KiB（19.8KiB）+ verify 通过 |
| `kanesumi-anim` | 101 | ❌ `no matching package named sokuou`——Sokuou 未上架（预期阻塞，见 §四） |
| `kanesumi-canvas` | 101 | ❌ `no matching package named kanesumi-core`——首次发布顺序（另有真缺陷，见 §五-B1） |
| `kanesumi-render` | 101 | ❌ `kanesumi-canvas` 未上架 |
| `kanesumi-element` | 101 | ❌ `kanesumi-anim` 未上架（Sokuou 下游） |
| `kanesumi-a11y` | 101 | ❌ `kanesumi-core` 未上架 |
| `kanesumi-structure` | 101 | ❌ `kanesumi-canvas` 未上架 |
| `kanesumi-controls` | 101 | ❌ `kanesumi-anim` 未上架（Sokuou 下游） |
| `kanesumi-harness` | 101 | ❌ `kanesumi-a11y` 未上架（Sokuou 下游） |

**性质判定**：除 `anim` 外，其余失败信息都是「crates.io 索引里没有这个 workspace 依赖」，
即 `path` + `version` 已正确规范化，只等前序 crate 真正上架。**这不是清单缺项，是首发的顺序约束。**
被 Sokuou 直接或间接卡住的是 `anim / element / controls / harness`（`element` 与 `controls` 直接依赖
`anim`，`a11y → element`，`harness → anim / a11y / controls`）；`render` 只经 `canvas → core` 卡住，
与 Sokuou 无关。

> 2026-12-02 追加：用户拍板 `render` / `structure` **不发布**，两处已加 `publish = false`（见 §二）。
> 上表 `render` / `structure` 两行是拍板前的记录，保留作证据；现在对这两个 crate 跑 dry-run 会直接得到
> ``error: `kanesumi-render` cannot be published.``（`EXIT=101`，属预期，不是回归）。`--workspace` 发布会
> 静默跳过 `publish = false` 的成员。

### 4. 包体积（`cargo package --list` 行数 + 打包产物）

| crate | 文件数 | 原始体积 | `.crate` 压缩体积 |
|---|---|---|---|
| core | 21 | 223 KiB | 68 KiB |
| i18n | 11 | 24 KiB | 11 KiB |
| anim | 11 | 30 KiB | 未产出（解析失败） |
| canvas | 23 | 476 KiB | 未产出 |
| render | 14 | 269 KiB | 未产出 |
| element | 33 | 560 KiB | 未产出 |
| a11y | 7 | 18 KiB | 未产出 |
| structure | 10 | 48 KiB | 未产出 |
| controls | 90 | 2.12 MiB | 未产出 |
| platform | 21 | 179 KiB | 55 KiB |
| harness | 43 | 1.12 MiB | 未产出 |
| appmenu | 11 | 40 KiB | 20 KiB |

体积范围：**11 KiB – 68 KiB 压缩（已产出的 4 个）**；未产出的 8 个按原始体积推断最大的是
`controls`（2.12 MiB 原始，全部是 `src/`，90 个文件）与 `harness`（1.12 MiB）。控制手段是 `include`
白名单：每个 crate 只带 `src/**` + `Cargo.toml` + `README.md`，另有三个必须随包的目录：
`i18n/i18n/**`（`domain!` 宏 `include_str!` 编译期嵌入）、`harness/protocol/**` 与
`appmenu/protocol/**`（`wayland_scanner` 编译期读 XML）。`tests/**`、`examples/**`、`testdata/**` 不进包，
因此 `cargo publish` 会为被排除的集成测试打印 `ignoring test …` 警告（无害，属预期）。

### 5. 公共面闸门

```text
$ cargo test -p kanesumi-element --test api_surface
test public_api_surface_matches_snapshot ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
EXIT=0
```

**新增公共项清单：无。** 本书只改清单元数据与 README，公共签名零变化，快照不需要重生成。

### 6. 追加决定（render / structure 不发布）后的复跑

```text
$ cargo check --workspace
warning: `kanesumi-harness` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.10s
EXIT=0

$ cargo test -p kanesumi-element --test api_surface
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
EXIT=0

$ cargo publish --dry-run -p kanesumi-core
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.42s
   Uploading kanesumi-core v0.1.0 (/home/rain/kt/l4c/kanesumi-core)
warning: aborting upload due to dry run
EXIT=0
```

三条与拍板前一致，**无回归**；`cargo publish --workspace --dry-run --exclude kanesumi-gallery
--exclude kanesumi-cli` 也复跑过一次，仍在 `anim` 的 `no matching package named sokuou` 处中止
（`EXIT=101`，与 §一-2 相同）。

## 二、改了什么

- 根 `Cargo.toml`：`kanesumi-anim` 的 Sokuou 依赖注释重写，并新增
  `[patch.crates-io] sokuou = { git = "https://github.com/GuitaristRin/Sokuou" }`。
  开发构建仍走上游 git 检出，发布清单里只留 registry 版本。
- 12 个发布 crate（core / i18n / anim / canvas / render / element / a11y / structure / controls /
  platform / harness / appmenu）的 `Cargo.toml`：补 `repository` / `readme` / `keywords`（≤5）/
  `categories`（crates.io 合法分类）/ `rust-version = "1.88"` / `include` 白名单；crate 间 `path` 依赖
  全部补 `version = "0.1.0"`（含 dev-dependencies：controls → render、a11y → element/canvas）。
- `kanesumi-gallery`、`kanesumi-cli`：`publish = false`（cli 还占 `kanesumi` 二进制名，误传会挡名）。
- `kanesumi-render`、`kanesumi-structure`：**用户 2026-12-02 拍板不发布**，各加 `publish = false`，紧邻处
  用中文注释写清依据（render：外壳内部实现，harness 已包装 `CpuRenderer` / `CanvasV2`，参 tp-d4 F2；
  structure：先把 `grid` 并入 element，其余不发、随后删本 crate，参 tp-d4 §三结论）。
- 12 个 crate 各新增 3–5 行 `README.md`（render 原有长 README，保留不动）。
- 报告本文件。

发布名单最终为 **10 个发布**（core / i18n / anim / canvas / element / a11y / controls / platform /
harness / appmenu）+ **4 个 `publish = false`**（gallery / cli / render / structure）。这与
`ARCHITECTURE.md` §7 列的 12 个不同（少了 render 与 structure），差异已由用户拍板；§7 正文不在本书
可改范围，**文档与清单的这处不一致留给用户合并时同步**。

## 三、MSRV

`rust-version = "1.88"` **是按静态证据写的，没有用旧工具链实测**（本机只有 stable 1.95.0，
任务书禁止自行装工具链）。

依据（三条都是可复核的事实，不是猜数）：

1. 全部 crate 都是 `edition = "2024"`，rustc 最低 1.85.0。
2. 代码使用 **let-chains**（`if … && let …`）：`rg '&& let '` 命中 **44 个文件、94 处**
   （如 `kanesumi-render/src/util.rs:209`、`kanesumi-platform/src/lib.rs:405`），该语法在 **1.88.0** 稳定。
3. `Cargo.lock` 338 个包里 180 个带 `rust-version`，最高是 **1.87**（zbus 5.19 / accesskit 0.25 /
   accesskit_unix 0.24 一族），低于 1.88，不抬高下限。

**建议测法**（需用户批准装工具链）：

```text
rustup toolchain install 1.88.0
cargo +1.88.0 check --workspace
cargo +1.88.0 check -p <失败 crate>        # 若整体失败，按 crate 二分定位
```

残余风险：未逐条核对「1.89+ 才稳定的 std API」。抽查了 `as_chunks` / `next_chunk` / `extract_if` /
`pop_if` / `insert_entry` 均未使用；`is_multiple_of` 只出现 1 处（`kanesumi-render/src/canvas_v2.rs:1956`，
1.87 稳定）。

## 四、Sokuou：1.0.0 上架（用户 2026-12-02 已定；本仓未改 Sokuou）

现状：`sokuou` 在 crates.io **不存在**（`GET https://crates.io/api/v1/crates/sokuou` → 404）；
Sokuou 仓当前版本仍是 `0.1.0`；本机**没有 crates.io 凭据**。用户已定 Sokuou 以 **1.0.0** 上架。

**本分支为什么不改 `kanesumi-anim` 的 `sokuou = { version = "0.1" }`**：根 `[patch.crates-io]` 指向的 git
检出还是 0.1.0，依赖写 1.0 会因 patch 版本不匹配让全仓 `cargo check` 失败。故先保持 0.1，等上游真发
1.0.0 再动一行。

**Sokuou 1.0.0 上架后，Kanesumi 侧只改这一处**：

1. `kanesumi-anim/Cargo.toml`：`sokuou = { version = "0.1" }` → `sokuou = { version = "1.0" }`。
2. 核对根 `Cargo.toml` 的 `[patch.crates-io] sokuou = { git = … }` 指向的 git 版本已到 1.0.0；
   否则 patch 提供的 0.1.0 与 `version = "1.0"` 不匹配，构建直接报解析失败。
3. 若不再需要 patch（例如上游 tag 即 registry 版本、本地开发可直接用 crates.io 依赖），可把 patch 整段删掉；
   但 Ether monorepo 侧仍需要在主仓根 `[patch.crates-io]` 指向本地 submodule，所以别在 Ether 场景下删。

**Sokuou 仓（`GuitaristRin/Sokuou`，本地 `shared/sokuou`）侧要做的事**：

1. `Cargo.toml` 版本 `0.1.0` → `1.0.0`（crate 的 `[lib] path = "mod.rs"` 布局本身合法，不用动）。
2. 补 `rust-version` 与 `include` 白名单（当前有 description / license(MIT) / repository / homepage /
   readme / keywords(5) / categories；仓内有 `LICENSE` 与 `README.md`，确认 `cargo package --list` 带进包）。
3. 凭据：`cargo login` 需要 crates.io token（本机没有，属用户操作）。
4. `cargo publish --dry-run` 先验证，再 `cargo publish` 真发 1.0.0。
5. 发完打 tag（如 `v1.0.0`），并把 Kanesumi 侧的 `version = "1.0"` 一行改动合进来。
6. 1.0.0 之后的兼容责任：Kanesumi 的 `kanesumi-anim` 直接重导出 sokuou 类型（tp-d4 F22），
   sokuou 的 semver 就是 anim 的 semver。

## 五、阻塞与 Ether 侧影响

**B1（真缺陷，本书不能修）**：`kanesumi-canvas/src/icons.rs:110-136` 在**库代码**里
`include_str!("../../assets/kanesumi-assets/glyphs/*.svg")`，资产在 crate 目录外（workspace 的
`assets/` 子模块）。`include` 白名单带不进包外文件，包内也没有 `../assets`。实证：把 canvas 的
`src/` + 清单复制成独立包（去掉 path）后 `cargo check`：

```text
error: couldn't read `src/../../assets/kanesumi-assets/glyphs/chevron-down.svg`: No such file or directory
   --> src/icons.rs:110:17
EXIT=101
```

即：即使依赖全部上架，canvas（及其下游 render / element / structure / controls / harness）仍会在
verify 阶段失败。修法二选一——把 glyph SVG 复制进 `kanesumi-canvas/assets/` 并改为 crate 内相对路径，
或改成构建期从 `kanesumi-assets` 生成到 `OUT_DIR`；两者都要改产品代码 / 资产同步策略，超出本书
「只改 Cargo.toml 与 README」的范围，需另立任务（建议与 tp-d4-final 同批）。

**B2（跨仓改动，未运行）**：`kanesumi-anim` 的 sokuou 源从 git 变成 registry 后，Ether 主仓根
`Cargo.toml` 的 `[patch."https://github.com/GuitaristRin/Sokuou"]` **键失效**，须改为
`[patch.crates-io] sokuou = { path = "shared/sokuou" }`（或 `[patch.crates-io]` 下的同类条目）。
Ether 侧未编译验证：**未运行**（本检出没有 Ether 主仓源码，且改主仓不在本书范围）。

**B3（用户拍板带来的已知阻塞，非回归）**：`render` 与 `structure` 加 `publish = false` 后，
`controls` / `harness` / `element` **在「render 内部化、structure 并入 element」完成之前仍不可发布**：

- `kanesumi-element` 的 `[dependencies]` 里还有 `kanesumi-structure = { path = …, version = "0.1.0" }`
  （只为 `grid::adaptive_columns`）。structure 不上架，element 打包时就解析不到这个依赖 →
  element、以及依赖 element 的 `a11y` / `controls` / `harness` 全部卡住。
- `kanesumi-controls` 的 `[dev-dependencies]` 还有 `kanesumi-render`（离屏像素门用）。dev-dependency
  也进包清单的解析，render 不上架同样解析失败。
- 解法就是用户已定的两条：把 `grid` 并入 `kanesumi-element` 并删掉 structure 依赖；把 render 的
  内部实现通过 harness 暴露（`CpuRenderer` / `CanvasV2` 的包装已存在），controls 的 dev 依赖改为
  harness 或内置夹具。两条都改产品代码，不在本书范围。

## 六、未做 / 未验证

- ✅ 实测通过：`cargo check --workspace`（0）、core / i18n / platform / appmenu 的
  `cargo publish --dry-run -p`（含 verify 编译）、`api_surface` 闸门、12 个 crate 的
  `cargo package --list` 与体积统计、canvas 包外资产缺陷的独立复现。
- ⚠️ 只验证到「打包 + 清单规范」：6 个发布 crate（anim / canvas / element / a11y / controls / harness）的
  verify 编译没跑（依赖未上架，解析即失败）。
- ⚠️ MSRV 未实测（只有 1.95.0；需用户批准装 1.88.0）。
- ❌ 未做：真正的 `cargo publish`（本阶段不占名）；Sokuou 仓的任何改动（1.0.0 上架与 `cargo login` 都是
  用户/Sokuou 仓的事）；Ether 主仓 `[patch]` 改造与编译验证；「`grid` 并入 element、删 structure 依赖」与
  「render 内部化后解 controls 的 dev 依赖」（B3，改产品代码，另立任务）；把 `tests/**` 打进包（体积换
  透明度，当前选择是排除，附带 `ignoring test` 警告）。
