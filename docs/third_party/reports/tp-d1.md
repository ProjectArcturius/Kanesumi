基于 tp/d2（未合入）。

# tp-d1：发布清单（manifest、MSRV、Sokuou、dry-run）

环境：Arch Linux，`rustc 1.95.0 / cargo 1.95.0`（rustup 只有 stable 一个工具链），
`CARGO_TARGET_DIR=/home/rain/kt/target-l4c`。本阶段**不占名、不上传**，只跑 dry-run。

**结论一句话**：12 个发布 crate 的清单已补全、gallery / cli 已挡上传、Sokuou 已从 git 依赖改为
registry 版本 + 根 `[patch.crates-io]`；本机 **4 个 crate（core / i18n / platform / appmenu）dry-run
全流程（打包 + verify 编译）通过**，其余 8 个卡在两处**与清单无关**的前置：Sokuou 未上架
（anim 及其下游）与 crates.io 首次发布的顺序约束（依赖还没上架）；MSRV 按静态证据写 `1.88`，
**未用旧工具链实测**。另发现 **canvas 有一个真打包缺陷**（`include_str!` 指向包外资产），
依赖到位后也会 verify 失败。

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

**性质判定**：除 `anim` 外，其余 7 个的失败信息都是「crates.io 索引里没有这个 workspace 依赖」，
即 `path` + `version` 已正确规范化，只等前序 crate 真正上架。**这不是清单缺项，是首发的顺序约束。**
被 Sokuou 直接或间接卡住的是 `anim / element / controls / harness`（`element` 与 `controls` 直接依赖
`anim`，`a11y → element`，`harness → anim / a11y / controls`）；`render` 只经 `canvas → core` 卡住，
与 Sokuou 无关。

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

## 二、改了什么

- 根 `Cargo.toml`：`kanesumi-anim` 的 Sokuou 依赖注释重写，并新增
  `[patch.crates-io] sokuou = { git = "https://github.com/GuitaristRin/Sokuou" }`。
  开发构建仍走上游 git 检出，发布清单里只留 registry 版本。
- 12 个发布 crate（core / i18n / anim / canvas / render / element / a11y / structure / controls /
  platform / harness / appmenu）的 `Cargo.toml`：补 `repository` / `readme` / `keywords`（≤5）/
  `categories`（crates.io 合法分类）/ `rust-version = "1.88"` / `include` 白名单；crate 间 `path` 依赖
  全部补 `version = "0.1.0"`（含 dev-dependencies：controls → render、a11y → element/canvas）。
- `kanesumi-gallery`、`kanesumi-cli`：`publish = false`（cli 还占 `kanesumi` 二进制名，误传会挡名）。
- 12 个 crate 各新增 3–5 行 `README.md`（render 原有长 README，保留不动）。
- 报告本文件。

发布名单按 `ARCHITECTURE.md` §7 实现（12 个发布、gallery / cli 不发布）。**tp-d4 的两个待拍板项照旧悬置**：
F2（`render` 建议内部化）与「`structure` 并入 element」——我没有替用户决定，因此这两个 crate 仍按 §7
补了元数据、**没有**加 `publish = false`；用户若拍板不发布，各加一行即可。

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

## 四、Sokuou：需要做什么（交用户决定，本仓未改 Sokuou）

现状：`sokuou` 在 crates.io **不存在**（`GET https://crates.io/api/v1/crates/sokuou` → 404）；
`kanesumi-anim` 已改为 `sokuou = { version = "0.1" }`，本仓构建靠根 `[patch.crates-io]` 指向上游 git。
crates.io 拒绝 git 依赖，所以 **Sokuou 不先上架，anim / element / controls / harness 永远过不了 dry-run**。

要在 Sokuou 仓（`GuitaristRin/Sokuou`，本地 `shared/sokuou`）做的事：

1. 补 `rust-version` 与 `include` 白名单（当前有 description / license / repository / readme /
   keywords(5) / categories，缺这两项与 `publish` 控制；license = MIT 且仓内有 `LICENSE`）。
2. 决定是否**占名 `sokuou` 0.1.0**（任务书要求本阶段不占名，这一项必须用户拍板）。
3. 上架后 `kanesumi-anim` 的 `version = "0.1"` 才能解析；若 Sokuou 首发版本改号（如 0.2），
   本仓要同步改一行依赖。
4. 首版后保持 0.1.x 语义（`sokuou` 已是 Kanesumi 的兼容责任，参 tp-d4 F22）。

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

## 六、未做 / 未验证

- ✅ 实测通过：`cargo check --workspace`（0）、core / i18n / platform / appmenu 的
  `cargo publish --dry-run -p`（含 verify 编译）、`api_surface` 闸门、12 个 crate 的
  `cargo package --list` 与体积统计、canvas 包外资产缺陷的独立复现。
- ⚠️ 只验证到「打包 + 清单规范」：8 个 crate 的 verify 编译没跑（依赖未上架，解析即失败）。
- ⚠️ MSRV 未实测（只有 1.95.0；需用户批准装 1.88.0）。
- ❌ 未做：真正的 `cargo publish`（本阶段不占名）；Sokuou 仓的任何改动；Ether 主仓 `[patch]` 改造与
  编译验证；`render` / `structure` 的发布取舍（等用户拍板）；把 `tests/**` 打进包（体积换透明度，
  当前选择是排除，附带 `ignoring test` 警告）。
