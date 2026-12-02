# tp-d1：发布清单（manifest、MSRV、Sokuou、dry-run）

公共规矩见 `README.md`；分支与独占见 `BRANCHES.md`（L4 第 3 张，分支 `tp/d1`）。Linux。成书来源 `LATER.md` tp-d1。
**本阶段不占名、不上传**（架构 §7）：只做 dry-run。依赖 tp-d4 第一轮完成；最终 dry-run 等 tp-d4-final 清零。

## 为什么

14 个 crate 都是 `0.1.0`，没有 `description` / `repository` / `rust-version`；互相之间是 path 依赖；
`kanesumi-anim` 以 git 依赖引 Sokuou——crates.io 不接受 git 依赖，Sokuou 不先发布，依赖 anim 的 crate 全部发不了。

## 做什么

1. 发布名单内（架构 §7，以 tp-d4 结论为准）每个 crate 的 `Cargo.toml` 补：`description`、`repository`、`readme`、
   `keywords`（≤ 5）、`categories`（取 crates.io 合法分类）、`rust-version`。gallery、cli 加 `publish = false`。
2. **MSRV**：用 `cargo +<版本> check` 二分找最低能编过的版本（let-chains 决定下限），写进 `rust-version` 与报告。
   本机装不了别的工具链就写明，用 `cargo msrv` 一类工具前先问用户（新工具）。
3. crate 间 path 依赖加 `version = "0.1.0"`（与 path 并存）。
4. **Sokuou**：本仓只改 `kanesumi-anim` 的依赖写法为 `version` + 本地 `[patch]` 指向（开发时仍用 git / 本地检出）。
   Sokuou 自己的发布准备不在本仓做——报告里列出 Sokuou 需要做什么，交用户决定。
5. 排除大资源：各 crate `include` / `exclude` 让打包体积合理；报告贴每个 crate `cargo package --list` 的行数与体积。

## 允许改动

各 crate 的 `Cargo.toml`、根 `Cargo.toml`、各 crate 新增 `README.md`（三五行即可）、`docs/third_party/reports/tp-d1.md`。

## 验收

```text
cargo check --workspace
cargo publish --workspace --dry-run --exclude kanesumi-gallery --exclude kanesumi-cli
```

- 第二条若本机 cargo 不支持 `--workspace` 发布，改为按依赖序逐个 `cargo package -p <crate>`，并写明。
- 被 Sokuou 卡住的 crate 单独列出（预期：anim 及其下游），其余必须全部通过。
- Ether 侧消费不坏：报告写明是否在 Ether 主仓 `[patch]` 下编过（在 Linux 跑；没跑写「未运行」）。
