基于 tp/d2（未合入）。

# tp-d1：发布清单（manifest、MSRV、Sokuou、dry-run）

环境：Arch Linux，`rustc 1.95.0 / cargo 1.95.0`（rustup 只有 stable 一个工具链），
`CARGO_TARGET_DIR=/home/rain/kt/target-l4c`。本阶段**不占名、不上传**，只跑 dry-run。

**结论一句话**：10 个发布 crate 的清单已补全、4 个不发布的已挡上传（gallery / cli / render /
structure）、Sokuou **1.0.0 已上架**且 `kanesumi-anim` 已切到 registry 依赖（根 `[patch.crates-io]` 已删）；
本机 **5 个 crate（core / i18n / anim / platform / appmenu）dry-run 全流程（打包 + verify 编译）通过**，
`--workspace` 发布停在 `kanesumi-element → kanesumi-structure`（B3 结构收敛，已知阻塞）；
MSRV 用 **1.88.0 实测通过**。仍剩两处未清：canvas 的包外资产缺陷（B1）与 Ether 侧 patch 键改造（B2）。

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
> 同日 Sokuou 1.0.0 上架后，`anim` 一行也已过时：它现在**通过**（打包 + verify 编译），见 §一-7。

### 4. 包体积（`cargo package --list` 行数 + 打包产物）

| crate | 文件数 | 原始体积 | `.crate` 压缩体积 |
|---|---|---|---|
| core | 21 | 223 KiB | 68 KiB |
| i18n | 11 | 24 KiB | 11 KiB |
| anim | 11 | 30 KiB | 11 KiB（Sokuou 1.0.0 上架后实测 31.8/11.3 KiB） |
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

### 7. Sokuou 1.0.0 上架后的复跑（2026-12-02）

```text
$ cargo check --workspace
warning: `kanesumi-harness` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
EXIT=0

$ cargo +1.88.0 check --workspace
warning: `kanesumi-harness` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.39s
EXIT=0

$ cargo publish --dry-run -p kanesumi-anim
    Updating crates.io index
   Packaging kanesumi-anim v0.1.0 (/home/rain/kt/l4c/kanesumi-anim)
warning: ignoring test `tokens_match_assets` as `tests/tokens_match_assets.rs` is not included in the published package
    Packaged 11 files, 31.8KiB (11.3KiB compressed)
   Verifying kanesumi-anim v0.1.0 (/home/rain/kt/target-l4c/package/kanesumi-anim-0.1.0)
   Compiling sokuou v1.0.0
   Compiling kanesumi-anim v0.1.0 (/home/rain/kt/target-l4c/package/kanesumi-anim-0.1.0)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.91s
   Uploading kanesumi-anim v0.1.0 (/home/rain/kt/l4c/kanesumi-anim)
warning: aborting upload due to dry run
EXIT=0

$ cargo publish --workspace --dry-run --exclude kanesumi-gallery --exclude kanesumi-cli
   Packaging kanesumi-core v0.1.0 (/home/rain/kt/l4c/kanesumi-core)
    Packaged 21 files, 224.8KiB (68.2KiB compressed)
   Packaging kanesumi-anim v0.1.0 (/home/rain/kt/l4c/kanesumi-anim)
    Packaged 11 files, 31.8KiB (11.3KiB compressed)
   Packaging kanesumi-canvas v0.1.0 (/home/rain/kt/l4c/kanesumi-canvas)
    Packaged 23 files, 492.0KiB (142.3KiB compressed)
   Packaging kanesumi-element v0.1.0 (/home/rain/kt/l4c/kanesumi-element)
error: failed to prepare local package for uploading

Caused by:
  no matching package named `kanesumi-structure` found
  location searched: crates.io index
  required by package `kanesumi-element v0.1.0 (/home/rain/kt/l4c/kanesumi-element)`
EXIT=101
```

停点与预期一致：`element` 仍依赖已标 `publish = false` 的 `kanesumi-structure`（B3），**与 Sokuou 无关**。
另外要注意 `--workspace` 模式**只打包、不做 verify 编译**（本节输出里没有任何 `Verifying`），所以
canvas 的 B1 在这个命令里看不见，要等 `core` 真正上架后用 `-p kanesumi-canvas` 才会暴露。

## 二、改了什么

- 根 `Cargo.toml`：Sokuou 1.0.0 上架后**删掉** `[patch.crates-io] sokuou = { git = … }`，改为注释说明
  「独立检出直接走 registry，Ether 侧用 path patch」。这样本仓与外部消费者的依赖路径一致。
- `kanesumi-anim/Cargo.toml`：`sokuou = { version = "0.1" }` → `{ version = "1.0" }`；`Cargo.lock` 的
  sokuou 相应变为 `1.0.0 (registry+…crates.io-index)`。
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

## 三、MSRV：1.88.0 实测通过

`rust-version = "1.88"`，**已在 1.88.0 上实测**（工具链为 rsproxy 源安装的
`1.88.0-x86_64-unknown-linux-gnu`，路径不同时等价写法是 `rustup run 1.88.0 cargo check --workspace`）：

```text
$ rustup run 1.88.0 rustc --version
rustc 1.88.0 (6b00bc388 2025-06-23)

$ cargo +1.88.0 check --workspace
warning: `kanesumi-harness` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.39s
EXIT=0
```

唯一告警仍是既有死代码（`UNSUPPORTED_REASON` / appmenu 的未使用项），无错误、无新增告警。

1.88 就是下界的直接原因（可复核）：

1. 全部 crate 都是 `edition = "2024"`，rustc 最低 1.85.0。
2. 代码使用 **let-chains**（`if … && let …`）：`rg '&& let '` 命中 **44 个文件、94 处**
   （如 `kanesumi-render/src/util.rs:209`、`kanesumi-platform/src/lib.rs:405`），该语法在 **1.88.0** 稳定。
3. `Cargo.lock` 338 个依赖里带 `rust-version` 的 180 个，最高 **1.87**（zbus 5.19 / accesskit 0.25 /
   accesskit_unix 0.24 一族），低于 1.88，不抬高下限。

1.87 及更早按定义编不过（edition 2024 下限 1.85 + 缺 let-chains），没有逐个去试，也不需要。

## 四、Sokuou：已上架 1.0.0（2026-12-02）

- crates.io：`sokuou` 1.0.0 已发布（`GET https://crates.io/api/v1/crates/sokuou` → `max_version = 1.0.0`）。
  Sokuou 仓 `main` = `aa46393`，tag `v1.0.0`。
- 本仓改动（与本报告同一 commit）：`kanesumi-anim` 依赖 `version = "0.1"` → `version = "1.0"`；根
  `Cargo.toml` 的 `[patch.crates-io]` **整段删除**（独立检出直接走 registry，与外部消费者同一条路径，
  避免「本地靠 patch、发布靠 registry」两套真相）；`Cargo.lock` 的 sokuou 变为 `1.0.0`（registry）。
- 证据：`cargo publish --dry-run -p kanesumi-anim` 打包 11 文件 31.8KiB（11.3KiB 压缩），verify 阶段
  实际编译 `sokuou v1.0.0` 后 `Finished`，`EXIT=0`；`cargo tree -p kanesumi-anim` 显示 `sokuou v1.0.0`。
- Ether monorepo 侧仍要在主仓根用 `[patch.crates-io] sokuou = { path = "shared/sokuou" }` 指本地
  submodule（旧的 `[patch."https://github.com/GuitaristRin/Sokuou"]` 对 registry 依赖无效）。见 §五 B2。
- 后续语义：`kanesumi-anim` 直接重导出 sokuou 类型（tp-d4 F22），**sokuou 1.x 的 semver 就是 anim 的
  semver**；sokuou 出 2.0 时 anim 要同步升版并复核重导出面。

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

**B2（跨仓改动，未运行）**：Sokuou 1.0.0 上架后本仓已删 `[patch.crates-io]`、直接吃 registry。
Ether 主仓根 `Cargo.toml` 的 `[patch."https://github.com/GuitaristRin/Sokuou"]` **键失效**（依赖源已是
registry），须改为 `[patch.crates-io] sokuou = { path = "shared/sokuou" }`（或 `[patch.crates-io]` 下的
同类条目），才能把 Ether 侧收敛到本地 submodule。Ether 侧未编译验证：**未运行**（本检出没有 Ether 主仓
源码，且改主仓不在本书范围）。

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

- ✅ 实测通过：`cargo check --workspace`（0）、`cargo +1.88.0 check --workspace`（0）、
  core / i18n / **anim** / platform / appmenu 的 `cargo publish --dry-run -p`（含 verify 编译）、
  `api_surface` 闸门、12 个 crate 的 `cargo package --list` 与体积统计、canvas 包外资产缺陷的独立复现。
- ⚠️ 只验证到「打包 + 清单规范」：`canvas` / `element` / `a11y` / `controls` / `harness` 的 verify 编译
  没跑（前序依赖未上架或 B3 结构未收敛，解析即失败）。
- ⚠️ `--workspace` 发布会**只打包、不 verify**，所以它不能替代逐 crate `-p` 的 verify 结论。
- ❌ 未做：真正的 `cargo publish`（本阶段不占名）；Sokuou 1.0.0 的发布动作本身（已完成于 Sokuou 仓，
  本报告只记录结果）；Ether 主仓 `[patch]` 改造与编译验证（B2）；「`grid` 并入 element、删 structure
  依赖」与「render 内部化后解 controls 的 dev 依赖」（B3，改产品代码，另立任务）；canvas 包外资产
  （B1，另立任务）；把 `tests/**` 打进包（体积换透明度，当前选择是排除，附带 `ignoring test` 警告）。
