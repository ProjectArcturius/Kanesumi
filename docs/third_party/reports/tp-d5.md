# tp-d5：发布结构收敛（B1 / B3 / render 上架）

基于 `main` `0c6a68b`（tp-x3 已合入），分支 `tp/d5`。Linux（Arch），`rustc 1.95.0 / cargo 1.95.0`，
独立 `CARGO_TARGET_DIR=/home/rain/kt/target-l4g`，全程离线优先（`--offline`）。产物日志在
`~/.local/state/kanesumi/tp-d5/`。

**结论**：canvas 的 16 枚 glyph 已随包发布并逐字节钉在真源上；二维网格求解器并入 element 后
element / harness 的 `cargo tree` 里 structure 计数均为 0；render 去掉 `publish = false` 并以
`=0.1.0` 被 harness 钉住；11 个 crate 的包清单自成闭包、无包外路径，canvas 独立包复现通过。

## 一、做了什么

1. **B1**：`kanesumi-canvas/assets/glyphs/` 放入 16 枚 SVG（真源 `assets/kanesumi-assets/glyphs` 的
   逐字节副本）；`icons.rs` 的 `include_str!` 改为 `../assets/glyphs/…`；`include` 白名单加
   `assets/glyphs/**`。新增 `scripts/sync_canvas_glyphs.sh`（无参复制、`--check` 只比对）与
   `tests/glyph_assets.rs::published_glyphs_match_asset_source`（子模块缺失时打印原因并跳过；
   不一致时报出 `scripts/sync_canvas_glyphs.sh`）。枚举 ↔ 文件的双向断言改为对发布副本检查，
   使发布包解包后也能跑通。
2. **B3-a**：`GridLength` / `GridChild` / `MetroGrid` / `AdaptiveColumns` / `adaptive_columns`
   连同单元测试搬进 `kanesumi-element/src/layout.rs`；element 删除对 structure 的依赖；
   `kanesumi-structure/src/grid.rs` 从 element 重导出这些项，`UniformGrid` / `TileWall` 留在
   structure（gallery 用），gallery 源码未改；structure 新增对 element 的依赖（方向
   structure → element，无环）。
   - 任务书依据的 d1 §五称 element 只用 `adaptive_columns`，实际 `props.rs` 还用了 `GridChild`、
     `widgets/grid.rs` 用了 `GridLength` / `MetroGrid`。只搬 `adaptive_columns` 无法删依赖，故按
     「只限搬 grid 求解器」把 element 实际消费的求解器整体搬走。
3. **B3-b**：`kanesumi-harness` 删除未使用的 `kanesumi-structure` 依赖；`kanesumi-render` 去掉
   `publish = false`，README 与 `src/lib.rs` 开头写明「实现 crate：供 kanesumi-harness 使用，
   不面向应用，无 semver 承诺；应用请经 harness 使用」；harness 对 render 改为
   `version = "=0.1.0"`；controls 的 render dev 依赖未动。
4. **文档**：`ARCHITECTURE.md` §7 发布名单（render：发布·实现 crate；structure：不发布）与
   `API_STABILITY.md` §二（render 上架但不进快照 / 闸门，structure 仍不发布）同步；
   `docs/API_SURFACE.txt` 重新生成。

新增公共项清单（都是**搬家**，签名未变）：`kanesumi-element::layout` 下的
`AdaptiveColumns`（`columns` / `cell_width`）、`GridChild`（4 个 pub 字段、`at` / `with_span`）、
`GridLength`（`Fixed` / `Auto` / `Star`、`star` / `auto`）、`MetroGrid`（3 个 pub 字段、
`new` / `with_gap` / `resolve` / `child_rect`）、`adaptive_columns`。快照只增 20 行，无删除行。

## 二、验收（命令原样 + 退出码 + 汇总）

### 1. `cargo check --workspace`

```text
$ cargo check --workspace
warning: `kanesumi-harness` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.71s
EXIT=0
```

唯一告警是既有的 harness `Shell` 字段未读（`layer_shell` / `appmenu`），非本轮引入。

### 2. canvas / element / structure 测试

```text
$ cargo test -p kanesumi-canvas -p kanesumi-element -p kanesumi-structure -- --test-threads=1
...
test result: ok. 154 passed; 0 failed; ...
test result: ok. 56 passed; 0 failed; ...
test result: ok. 155 passed; 0 failed; ...
（合计 21 个 test target，505 passed / 0 failed / 1 ignored）
EXIT=0
```

### 3. structure 依赖计数

```text
$ cargo tree -p kanesumi-element -e normal | grep -c kanesumi-structure
0
$ cargo tree -p kanesumi-harness -e normal | grep -c kanesumi-structure
0
（两条 cargo tree 本身退出码 0）
```

### 4. canvas 包内 glyph 计数

```text
$ cargo package -p kanesumi-canvas --list
EXIT=0
glyph_count=16      （= GlyphName::ALL 的 16 枚）
files=39
```

### 5. 11 个 crate 的 `cargo package --list` 体积表

11 个 = 发布名单 10 个 + render。逐条退出码均为 0；每条清单均无 `../`（无包外路径）。

| crate | 文件数 | 原始体积 | 体积 |
|---|---:|---:|---:|
| kanesumi-core | 21 | 230037 B | 225 KiB |
| kanesumi-i18n | 11 | 24838 B | 25 KiB |
| kanesumi-anim | 11 | 30912 B | 31 KiB |
| kanesumi-canvas | 39 | 535525 B | 523 KiB |
| kanesumi-render | 14 | 288345 B | 282 KiB |
| kanesumi-element | 34 | 601854 B | 588 KiB |
| kanesumi-a11y | 7 | 18587 B | 19 KiB |
| kanesumi-controls | 91 | 2242713 B | 2.2 MiB |
| kanesumi-platform | 22 | 226686 B | 222 KiB |
| kanesumi-harness | 43 | 1237926 B | 1.2 MiB |
| kanesumi-appmenu | 11 | 41206 B | 41 KiB |

依赖闭包另查：11 个 crate 各跑 `cargo tree -p <crate> -e normal`，对
`kanesumi-(structure|gallery|cli)` 的匹配数全部为 0（没有一个发布 crate 依赖不发布的 crate）。

### 6. API 表面闸门

```text
$ cargo test -p kanesumi-element --test api_surface
running 1 test
test result: ok. 1 passed; 0 failed; ...
EXIT=0

$ cargo run -q -p kanesumi-element --example api_surface > /tmp/api.txt
$ diff docs/API_SURFACE.txt /tmp/api.txt
DIFF_EXIT=0
```

快照 diff：+20 行（element 侧的 `AdaptiveColumns` / `GridChild` / `GridLength` / `MetroGrid` 及其
字段 / 方法 / `adaptive_columns`），0 删除行。

### 7. clippy

```text
$ cargo clippy --workspace --all-targets
EXIT=0
warning_lines=143
```

与 `main` `0c6a68b`（同一 target 前缀、同机离线）逐 target 的
「`crate` (target) generated N warnings」汇总**逐行相同**（diff 退出码 0）；改动文件零告警。

### 8. Ether 六包

Ether 主仓不动（不改子模块指针、不写用户检出）：把 Ether 工作区只读复制到
`/home/rain/kt/ether-d5`，`shared/kanesumi` 软链到本分支 `/home/rain/kt/l4g`，然后：

```text
$ cargo check -p ether -p ether-settings -p ether-launcher -p ether-librarian -p ether-ceyboard -p ether-sysstate --offline
   Compiling ether-ceyboard v0.1.0 (...)
    Checking ether-sysstate v0.1.0 (...)
    Checking ether-librarian v0.1.0 (...)
    Checking ether-launcher v0.1.0 (...)
    Checking ether-settings v0.1.0 (...)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 34.91s
EXIT=0
```

（输出里 `ether` 本体是 `Compiling ether v0.1.0 (compositor)`；ceyboard 的
「libime feature 未启用」是 Ether 侧既有构建提示，非编译错误。）

## 三、独立包复现（第 5 步）

```text
$ rm -rf /tmp/opencode/canvas-standalone && mkdir -p /tmp/opencode/canvas-standalone
$ cp -a kanesumi-canvas/src kanesumi-canvas/assets /tmp/opencode/canvas-standalone/
$ cp kanesumi-canvas/Cargo.toml kanesumi-canvas/README.md /tmp/opencode/canvas-standalone/
$ sed -i 's#kanesumi-core = { path = "../kanesumi-core", version = "0.1.0" }#kanesumi-core = { version = "0.1.0" }#' /tmp/opencode/canvas-standalone/Cargo.toml
$ cd /tmp/opencode/canvas-standalone
$ CARGO_TARGET_DIR=/home/rain/kt/target-l4g cargo check --offline
error: no matching package named `kanesumi-core` found
location searched: crates.io index
required by package `kanesumi-canvas v0.1.0 (/tmp/opencode/canvas-standalone)`
EXIT=101
```

字面的「去掉 path」只能停在这里：`kanesumi-core` 尚未上架，依赖解析先失败；**不再是 d1 的
`couldn't read src/../../assets/.../glyph.svg`**。为验证 B1 本身，追加一条只模拟「core 已上架」的
临时 patch（不属于包清单，也不进仓）后重跑：

```text
$ CARGO_TARGET_DIR=/home/rain/kt/target-l4g cargo check --offline \
    --config 'patch.crates-io.kanesumi-core.path="/home/rain/kt/l4g/kanesumi-core"'
    Locking 66 packages to latest Rust 1.88 compatible versions
    Checking kanesumi-canvas v0.1.0 (/tmp/opencode/canvas-standalone)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.22s
EXIT=0
```

即：去掉 workspace 后，只靠包内 `src/` + `assets/glyphs/` + 清单，canvas 能编译通过。

另外两条 B1 负向验证（真源/repo 内）：

```text
# 子模块目录临时改名后单跑该测试：打印「跳过」原因，test result: ok. 1 passed（EXIT=0），还原目录。
# 给副本 check.svg 追加一个换行后再跑：FAILED，消息为
#   check.svg 与真源不一致（副本是手改过的？），跑：scripts/sync_canvas_glyphs.sh
# 还原后 scripts/sync_canvas_glyphs.sh --check 输出 OK。
```

## 四、四态

- ✅ **实测通过**：`cargo check --workspace`；canvas / element / structure 测试（505 passed，0 failed）；
  element / harness 的 structure 计数 0；canvas 包内 glyph 16 枚；11 crate `--list` 与体积；发布
  闭包无 structure/gallery/cli；api_surface 一致；clippy 与 main 逐 target 相同；Ether 六包
  `cargo check`；canvas 独立包（加 core patch）编译；glyph 比对测试的跳过与失败两条路径。
- ⚠️ **只验证到「打包 + 编译」**：`cargo package --list` 只列清单；没有跑 `cargo publish --dry-run`
  的 verify（任务书「不做什么」明确本轮不开 d1 dry-run）。`cargo package`（非 `--no-verify`）在本机
  仍会因 `kanesumi-core` 未上架而停在解析，属首发顺序。
- ❌ **没做**：真正 `cargo publish` / 占名；不改 API 形态、不动 x3 可见性、不删 structure、不改
  gallery 源码（均按任务书）。
- 🚫 **已知不做**：Ether 侧真正的子模块指针升级由调度者在合入后做；本报告只用只读副本验证。

## 五、边界与范围外发现（未修）

- 允许改动范围内：上述 4 个 crate 的清单 / 源码 / 测试、`scripts/sync_canvas_glyphs.sh`、
  `ARCHITECTURE.md`、`API_STABILITY.md`、`API_SURFACE.txt`、本报告。
- 必要连带：`Cargo.lock` 随依赖方向更新（element 去 structure、structure 增 element、harness 去
  structure）；`kanesumi-canvas/tests/glyph_assets.rs` 的枚举 ↔ 文件断言改为指向发布副本（配套 B1，
  不是放宽断言）。
- 范围外、未动：`kanesumi-element/tests/api_surface_scan.rs` 的注释仍写「render 不发布 / publish =
  false」，与现裁定不符；`scripts/verify.sh` 仍以子模块存在为前提（B1 后开发构建其实已不需要它）。
  两处都留待调度者决定是否另立小改。
- 未推送、未 force-push、未清理他人 worktree；本分支提交 4 个（B1、B3-a、B3-b、发布文档），报告单独
  一次提交。
