# tp-d5：发布结构收敛（B1 / B3 / render 上架）

公共规矩见 `README.md`；分支 `tp/d5`。L4 道，**接在 tp-x3 之后**：x3 已合入 → 从 `origin/main` 拉；
没合入 → 从 `tp/x3` 拉，并在报告第一行写明。Linux。依据：`THIRD_PARTY_PLAN.md` §〇-2 第 10 条，
`reports/tp-d1.md` §五 B1 / B3。

## 为什么

d1 dry-run 被三处结构问题挡住，问题都在 manifest 和资产，不在 API：

- **B1**：`kanesumi-canvas/src/icons.rs:110-136` 用 `include_str!("../../assets/kanesumi-assets/glyphs/*.svg")`
  引用 crate 目录外的资产，打出来的包里没有这些文件，verify 阶段必然失败（d1 §五 已独立复现）。
- **B3-a**：`kanesumi-element/Cargo.toml:21` 依赖不发布的 `kanesumi-structure`，只用到了 `grid::adaptive_columns`
  （`kanesumi-element/src/widgets/adaptive.rs:22`）。
- **B3-b（d1 漏记，12-03 调度者核实）**：`kanesumi-harness/Cargo.toml:19` 对 `kanesumi-render` 是正式依赖，
  `harness/src/canvas_v2.rs:8` 和 `lib.rs:53-58` 还重导出了 render 的类型；`harness/Cargo.toml:21` 依赖
  `kanesumi-structure`，但源码里没有用到。用户 12-03 裁定 render 改为上架、不承诺稳定。

## 做什么

1. **B1**：把 `icons.rs` 引用的 glyph SVG 复制到 `kanesumi-canvas/assets/glyphs/`，`include_str!` 改成 crate 内
   相对路径，`Cargo.toml` 的 `include` 带上 `assets/glyphs/**`。真源仍是 `assets/kanesumi-assets`：加一条测试，
   逐字节比对 crate 内副本与子模块文件；子模块不存在（比如从 crates.io 解包后编译）时测试跳过并打印原因，
   不能失败。比对不一致时，测试要报出该跑哪条同步命令。同步命令写成脚本 `scripts/sync_canvas_glyphs.sh`。
2. **B3-a**：把 `adaptive_columns` 与 `AdaptiveColumns`（连同它们的单元测试）搬进 `kanesumi-element`
   （放在 `widgets/adaptive.rs` 旁边或 `layout` 模块里，可见性按现有用法定），删掉 element 对 structure 的依赖。
   `kanesumi-structure/src/grid.rs` 里原来的定义改成从 element 重导出，gallery 不用改源码
   （structure 因此新增对 element 的依赖；方向是 structure → element，不会成环）。
3. **B3-b**：删掉 harness 对 structure 的依赖。render 去掉 `publish = false`；README 和 `lib.rs` 的 crate 级文档
   开头写明「实现 crate：供 kanesumi-harness 使用，不面向应用，无 semver 承诺；应用请经 harness 使用」。
   harness 对 render 的依赖改成 `version = "=0.1.0"`。controls 对 render 的 dev 依赖不变（render 上架后能解析）。
4. 同步 `docs/third_party/ARCHITECTURE.md` §7 的发布名单（render：发布·实现 crate；structure：不发布），
   以及 `docs/API_STABILITY.md` 的 crate 表。
5. 按 d1 §五 的方法复跑 canvas 独立包复现（把 `src/` + 清单复制成独立包、去掉 path 后 `cargo check`），
   这次应该通过。

## 不做什么

- 不真正 `cargo publish`，也不开正式的 d1 dry-run 轮（那是本书合入后的下一步）。
- 不改任何 API 形态，不动 x3 已收的可见性。
- 不删 structure crate，不改 gallery 源码。

## 允许改动

`kanesumi-canvas/{Cargo.toml,src/icons.rs,assets/glyphs/**,tests/**}`、`kanesumi-element/{Cargo.toml,src/**}`（只限搬 grid 求解器）、
`kanesumi-structure/{Cargo.toml,src/grid.rs}`、`kanesumi-harness/Cargo.toml`、`kanesumi-render/{Cargo.toml,README.md,src/lib.rs}`、
`scripts/sync_canvas_glyphs.sh`、`docs/third_party/ARCHITECTURE.md`、`docs/API_STABILITY.md`、`docs/API_SURFACE.txt`、
`docs/third_party/reports/tp-d5.md`。

## 验收

```text
cargo check --workspace
cargo test -p kanesumi-canvas -p kanesumi-element -p kanesumi-structure -- --test-threads=1
cargo tree -p kanesumi-element -e normal | grep -c kanesumi-structure     # 期望 0
cargo tree -p kanesumi-harness -e normal | grep -c kanesumi-structure     # 期望 0
cargo package -p kanesumi-canvas --list | grep -c 'assets/glyphs/'         # 期望 = glyph 数
# 发布名单 10 + render 共 11 个 crate：逐个 cargo package --list，确认没有路径指向不发布的 crate
cargo run -p kanesumi-element --example api_surface                        # 与 docs/API_SURFACE.txt 一致
cargo clippy --workspace --all-targets
# Ether 主仓
cargo check -p ether -p ether-settings -p ether-launcher -p ether-librarian -p ether-ceyboard -p ether-sysstate
```

报告：第 5 步的独立包复现给出命令与退出码原样；11 个 crate 的 `cargo package --list` 体积表；四态分开写。
