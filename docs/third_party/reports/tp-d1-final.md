# tp-d1-final：发布清单正式轮（dry-run 整链通过）

基于 `main` `64e50b2`（含 tp-x3 / tp-d5 / tp-a2d / tp-c4b）拉出的 `tp/d1-final`。独立检出
`/home/rain/kt/l4h`，`CARGO_TARGET_DIR=/home/rain/kt/target-l4h`，Arch Linux，`rustc 1.95.0 /
cargo 1.95.0`，另有 `1.88.0` 工具链。日志与逐 crate 清单在 `~/.local/state/kanesumi/tp-d1-final/`。

**结论**：`cargo publish --workspace --dry-run --exclude kanesumi-gallery --exclude kanesumi-cli`
**首次整链通过（EXIT=0）**——11 个 crate（10 个发布 + render）逐个打包、从临时 registry 解包后
verify 编译全部成功，没有任何 crate 再被 Sokuou 卡住；Ether 主仓全 workspace 只读复检 280 个包
`EXIT=0`。清单字段（description / repository / readme / keywords / categories / rust-version）、
`path` 依赖的 `version`、render 的发布标记均已核对齐全；**本轮没有改任何 `Cargo.toml`、源码或锁文件，
只新增本报告**。

## 一、验收命令（原样 + 退出码 + 汇总行）

### 1. `cargo check --workspace`

```text
$ CARGO_TARGET_DIR=/home/rain/kt/target-l4h cargo check --workspace --offline
warning: `kanesumi-harness` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 28.91s
EXIT=0
```

唯一告警仍是既有的 `Shell` 字段未读（`layer_shell` / `appmenu`），与发布无关。

### 2. 发布验收：`cargo publish --workspace --dry-run …`

```text
$ CARGO_TARGET_DIR=/home/rain/kt/target-l4h cargo publish --workspace --dry-run \
    --exclude kanesumi-gallery --exclude kanesumi-cli
    Updating crates.io index
   Packaging kanesumi-core v0.1.0 (/home/rain/kt/l4h/kanesumi-core)
    Packaged 21 files, 226.1KiB (68.6KiB compressed)
   ...
   Verifying kanesumi-core v0.1.0 (/home/rain/kt/l4h/kanesumi-core)
   Compiling kanesumi-core v0.1.0 (/home/rain/kt/target-l4h/package/kanesumi-core-0.1.0)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 50.03s
   ...
   Verifying kanesumi-harness v0.1.0 (/home/rain/kt/l4h/kanesumi-harness)
   Compiling kanesumi-render v0.1.0
   Compiling kanesumi-harness v0.1.0 (/home/rain/kt/target-l4h/package/kanesumi-harness-0.1.0)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 36s
   Uploading kanesumi-core v0.1.0 (/home/rain/kt/l4h/kanesumi-core)
warning: aborting upload due to dry run
   …（共 11 条 Uploading，11 条 aborting upload due to dry run）
EXIT=0
```

本机 cargo 1.95 **支持** `--workspace` 发布，不需要退化成手工按依赖序跑。它比第一轮多走了一步关键
验证：cargo 把本次打出的 11 个包放进 `target-l4h/package/tmp-registry`，verify 阶段从那里
`Unpacking kanesumi-core v0.1.0 (registry …/tmp-registry)` 解析前序 crate，而不是去 crates.io 找
还没上架的包。因此这条命令对「首发整链」的证明力等同于按依赖序真发布：
`structure / gallery / cli` 没有出现在 Packaging 列表（`publish = false` 被静默跳过，匹配计数 0）。

### 3. 逐 crate `-p` 的边界（说明为什么以第 2 条为准）

```text
$ cargo publish --dry-run -p kanesumi-core
   Compiling kanesumi-core v0.1.0 (/home/rain/kt/target-l4h/package/kanesumi-core-0.1.0)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.63s
   Uploading kanesumi-core v0.1.0 (/home/rain/kt/l4h/kanesumi-core)
warning: aborting upload due to dry run
EXIT=0

$ cargo publish --dry-run -p kanesumi-element
error: failed to prepare local package for uploading
Caused by:
  no matching package named `kanesumi-anim` found
  location searched: crates.io index
  required by package `kanesumi-element v0.1.0 (/home/rain/kt/l4h/kanesumi-element)`
EXIT=101
```

单 crate `-p` 无法看到 workspace 内的兄弟包，除 `core / i18n / anim / platform / appmenu`
（依赖全在外部 registry）外都会停在「前序未上架」。这正是首发的顺序约束，不是清单缺项；
逐 crate 的 verify 结论以第 2 条里的 `Verifying … Finished` 为准。

### 4. MSRV 复跑（清单里写着 `rust-version = "1.88"`）

```text
$ CARGO_TARGET_DIR=/home/rain/kt/target-l4h cargo +1.88.0 check --workspace --offline
warning: `kanesumi-harness` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.06s
EXIT=0
```

## 二、11 个 crate：体积表 + 逐 crate dry-run 状态

`cargo package -p <crate> --list` 逐条 `EXIT=0`；体积取 `cargo publish` 自报的打包 / 压缩值
（**含 cargo 1.95 默认塞进包的剪枝 `Cargo.lock`**，这也是各包体积比源文件总和多出几 KB～80 KB 的原因）。

| crate | 文件数 | 打包体积 | 压缩体积 | verify 编译 | 累计耗时 |
|---|---:|---:|---:|---|---:|
| kanesumi-core | 21 | 226.1 KiB | 68.6 KiB | ✅ | 50.03s |
| kanesumi-anim | 11 | 31.8 KiB | 11.3 KiB | ✅ | 50.18s |
| kanesumi-canvas | 39 | 539.0 KiB | 156.1 KiB | ✅ | 1m 01s |
| kanesumi-element | 34 | 604.2 KiB | 168.8 KiB | ✅ | 1m 07s |
| kanesumi-a11y | 7 | 61.7 KiB | 20.1 KiB | ✅ | 1m 15s |
| kanesumi-appmenu | 11 | 66.1 KiB | 19.8 KiB | ✅ | 1m 29s |
| kanesumi-i18n | 11 | 31.8 KiB | 10.9 KiB | ✅ | 1m 32s |
| kanesumi-platform | 22 | 243.7 KiB | 66.8 KiB | ✅ | 1m 40s |
| kanesumi-render | 14 | 323.9 KiB | 88.4 KiB | ✅ | 1m 59s |
| kanesumi-controls | 91 | 2.2 MiB | 557.1 KiB | ✅ | 2m 07s |
| kanesumi-harness | 43 | 1.3 MiB | 372.0 KiB | ✅ | 2m 36s |

绝对体积仍在可接受区间（最大 `controls` 557 KiB 压缩、`harness` 372 KiB 压缩），无需再加
`exclude` 瘦身。随包的必要数据都在：canvas 16 枚 `assets/glyphs/*.svg`、i18n 4 份
`i18n/*/common.ftl`、harness `protocol/ether-composition-v1.xml`、appmenu `protocol/appmenu.xml`。

**发布闭包**（任务书 §做什么 5 / 第 2 项）：

```text
$ for c in <11 个 crate>; do cargo tree -p $c -e normal --offline | grep -cE 'kanesumi-(structure|gallery|cli)'; done
全部 0
$ grep -l 'kanesumi-structure\|kanesumi-gallery\|kanesumi-cli' target-l4h/package/*/Cargo.toml
NONE_REFERENCED
$ grep -rn 'path *= *"\.\.' target-l4h/package/*/Cargo.toml
NO_OUTSIDE_PATH_IN_PACKAGED_MANIFESTS
```

即：包内清单是 `version` 闭包，没有一条 `path` 指向未发布 crate，也没有包外路径；解包后 verify
能编译就是这两点的直接证据。harness 的 `kanesumi-render` 在包内保持 `version = "=0.1.0"`（精确钉住）。

## 三、清单字段核对

11 个发布的 crate 逐个读 `Cargo.toml`：`description` / `repository` / `readme` / `keywords`
（4–5 个，≤5）/ `categories` / `rust-version = "1.88"` **全部齐全**，各自 `README.md` 都在
（10 个 5 行，render 46 行且写明「实现 crate，不面向应用，无 semver 承诺」）。

- `publish = false`：`gallery` / `cli` / `structure`（结构项按 12-02 裁定）；`render` **没有**
  `publish = false`，本轮也确有 `Uploading kanesumi-render`，与 12-03 裁定第 10 条一致。
- `categories` 用 crates.io `/api/v1/categories`（58 个顶层 + `os` 子类）逐个核对，用到的
  `gui / graphics / text-processing / rendering / os::linux-apis / accessibility /
  internationalization / localization` **都是合法 slug**（`os::linux-apis` 属 `os` 子类）。
- 名字可用性：11 个名字在 crates.io 均为 **HTTP 404（未占）**。本轮只查不占，没做任何上传。
- `path` 依赖是否都带 `version`：正常依赖全部带；只有 `kanesumi-a11y` 的两条 **dev** 依赖
  （`kanesumi-element` / `kanesumi-canvas`）是纯 `path`。这是 cargo 允许的写法，打包时会被剥离——
  实测 `target-l4h/package/kanesumi-a11y-0.1.0/Cargo.toml` 的 `[dev-dependencies]` 只剩
  `async-io / atspi / zbus`，两条 path dev 依赖已消失，dry-run 也通过。**未改**（无缺陷，改它只会
  多一处与 x3 / d5 无关的清单变动）。

## 四、Sokuou 现状

- `kanesumi-anim` 的依赖是 `sokuou = { version = "1.0" }`（registry），`Cargo.lock` 里
  `sokuou v1.0.0 (registry+…crates.io-index, checksum …)`；根 `Cargo.toml` **没有任何
  `[patch]`**，本仓检出与外部消费者走同一条 registry 路径。
- dry-run 的 verify 阶段实际 `Compiling sokuou v1.0.0` 后 `Finished`，证明依赖链成立；crates.io
  上 `sokuou` 目前只有 `1.0.0` 一个版本。
- **仍被 Sokuou 卡住的 crate：无**。`anim` 及其下游 `element / controls / harness` 全部通过 verify。
- 本仓唯一残留的 `[patch.crates-io]` 在 `templates/kanesumi-app/Cargo.toml`，是模板给外部复制者
  用的本地开发 patch（把 4 条 registry 依赖指回仓内路径），不是框架发布路径，符合 tp-d3；真正上架后
  由模板使用者删除。
- 交出去的 Sokuou 侧事项（不在本仓做，也不改 Sokuou 仓）：`anim` 直接重导出 sokuou 类型
  （tp-d4 F22），**sokuou 的 semver 就是 anim 的 semver**，sokuou 出 2.0 时 anim 必须同步升大版并
  复核重导出面；Sokuou 仓自身若要补 `description / rust-version / README` 等元数据，属它的发布准备。

## 五、Ether 侧消费（不改主仓、不动指针）

把 Ether 工作区只读复制到 `/home/rain/kt/ether-d1`（`rsync` 排除 `.git/`、`target/`、`docs/`、
`shared/kanesumi/`，共 65 MB），`shared/kanesumi` 符号链接到本分支 `/home/rain/kt/l4h`；
Ether 主仓与子模块指针未动（`git status` 仍只有用户原有的 ` M shared/kanesumi`）。

```text
$ cd /home/rain/kt/ether-d1
$ CARGO_TARGET_DIR=/home/rain/kt/target-l4h-ether cargo check --workspace --offline
    Checking kanesumi-core v0.1.0 (/home/rain/kt/ether-d1/shared/kanesumi/kanesumi-core)
    …（10 个 kanesumi 包全部 path 编过）
    Checking ether-launcher v0.1.0 (/home/rain/kt/ether-d1/launcher)
    …
warning: `ether` (bin "ether") generated 28 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 38.83s
EXIT=0
```

- 280 个包编过，覆盖 Ether 全部 workspace 成员（`ether`、launcher、settings、librarian、ceyboard、
  sysstate、chorus、repository、portal、apps/*、security/uniauth、shared/*）与 10 个 kanesumi crate。
- `[patch.crates-io] sokuou = { path = "shared/sokuou" }` 生效：`cargo tree` 显示
  `sokuou v1.0.0 (/home/rain/kt/ether-d1/shared/sokuou)`，即 B2 的 patch 键改造在 Ether 主仓已经正确。
- Ether 侧此前那批 non_exhaustive 适配（`eea73ae9` / `b9d591d5`）已覆盖 x3 的改动，本轮**没有**
  第一轮 x3 报告里的 51 处编译缺口。

## 六、四态

- ✅ **实测通过**：`cargo check --workspace`；`cargo publish --workspace --dry-run` 11 个 crate
  打包 + tmp-registry 解包 + verify 编译，EXIT=0；`cargo +1.88.0 check --workspace`；11 个 crate
  的 `cargo package --list`（无包外路径）；发布闭包对 structure / gallery / cli 全 0；包内清单
  无引用未发布 crate；字段 / 分类 / 名字可用性核对；Ether 全 workspace 只读编译。
- ⚠️ **dry-run 不等于真 publish**：dry-run 不做 crates.io 服务端校验（分类合法性、名字冲突、
  所有者），本轮用公开 API 前置排除了分类与名字两项；真实首发必须按依赖序上传
  （core → i18n → anim → canvas → render → element → a11y → appmenu → platform → controls → harness）。
  `--workspace` 的 verify 走 cargo 1.95 的 `tmp-registry`，不是从 crates.io 拉前序 crate。
- ❌ **没做**：真正的 `cargo publish` / 占名 / 上传；Sokuou 仓的任何改动；Ether 主仓与子模块指针
  改动；GPU / 真机渲染验收（本轮不涉界面）。
- 🚫 **已知不做**：结构项豁免（F8 / F9 / F13 / F16 / F17 / F18 / F25 / F28）一项未动，仍登记在
  `API_STABILITY.md`。

## 七、边界

- 改动文件：只有本报告。`git status` 除本报告外干净；`Cargo.toml`、源码、测试、`Cargo.lock`
  与 `docs/API_SURFACE.txt` 均未动（公共面零变化，无需重跑 api_surface）。
- 临时产物：`/home/rain/kt/ether-d1`（65 MB 只读副本）、`/home/rain/kt/target-l4h{,-188,-ether}`
  三个独立 target 目录，均可随时删除；除外未在用户现场留文件。
- 范围外、未修：包内会带一份剪枝 `Cargo.lock`（cargo 1.95 默认，最大 82 KB / harness），当前体积
  无压力，若日后要压可 `exclude`；`kanesumi-a11y` 两条 dev path 依赖无 `version`（打包时剥离，
  已实证，见 §三）。
- 未推送、未 force-push、未清理他人 worktree。
