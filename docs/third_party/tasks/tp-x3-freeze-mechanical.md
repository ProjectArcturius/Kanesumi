# tp-x3：冻结前机械项清零 + 豁免登记

公共规矩见 `README.md`；分支 `tp/x3`，自 `origin/main` 拉出。Linux。依据：`THIRD_PARTY_PLAN.md` §〇-2 第 8、9 条
（用户 2026-12-03 裁定），清单原文见 `reports/tp-d4-final.md` §二。

## 为什么

用户裁定冻结口径为「机械项清零，结构项豁免到 0.2」。x1 / x2 之后剩下的机械项都是属性级、可见性级或
扫描器级的改动，零设计争议，不清零就不能开 d1 dry-run。

## 做什么

1. **扫描器覆盖（F3 / F4）**：`kanesumi-element/tests/api_surface_scan.rs` 的 `CRATES` 补上 `kanesumi-anim`、
   `kanesumi-i18n`、`kanesumi-appmenu`、`kanesumi-a11y`（若已在就跳过），也就是发布名单上的 10 个 crate 全部覆盖；
   扫描项补上 `pub type`、`pub const`、`pub static`、`pub use`（记录重导出路径）、`#[macro_export]` 宏，
   以及公开结构体的 `pub` 字段。识别 `#[non_exhaustive]` 与 `#[doc(hidden)]`，写进快照行尾标注
   （例 `[NE]`、`[hidden]`），让 x1 那种「属性改了、快照 diff 却为空」的情况不再发生。
2. **临时值收回（F15）**：`reports/tp-d4-final.md` F15 列出的 `pub const`（T26 / T27 / T30 等）改成
   `pub(crate)`；外部确实要用的，改为经主题 / 令牌访问器读取。`dropdown_menu.rs:36` 的重复导出删掉一处。
   先 `rg` 一遍 Ether 主仓的引用，用到的在报告里列出，并给出替代写法。
3. **内部模块（F19 / F23）**：`kanesumi-platform` 的 `toml_lite`，以及 `kanesumi-canvas` 的 `census`、`font_index`，
   改为 `pub(crate)`；跨 crate 有内部消费方、改不了的，改成 `#[doc(hidden)]` 并加注释「内部模块，不属公共契约」。
4. **NE 补齐（F20 / F21 / F26）**：发布 crate 里所有公开枚举加 `#[non_exhaustive]`，所有带 `pub` 字段、
   调用方会构造的配置结构加 `#[non_exhaustive]`，同时补 `Default` 或构造函数（重点：`TextLayoutOptions`、
   `LayoutProps`、`MenuItem`、`AppConfig`）。纯输出结构只加 NE。仓内和 Ether 的结构体字面量构造
   改成 `..Default::default()` 或构造函数。**例外**：值语义的小枚举（`CornerRadius`、`FontWeight`、
   `TextVAlign` 这类）如果确定是闭集，可以不加，但要在报告里逐个写明理由。
5. **F24 分层**：`kanesumi-controls/Cargo.toml` 的 `kanesumi-platform` 依赖改成 `optional = true`，
   挂在 feature `theme-icons` 后面，默认关闭；`with_theme_icon` 与 `tests/icon_theme_source.rs` 用
   `#[cfg(feature = "theme-icons")]` 门控。harness 或 gallery 需要时显式打开。
6. **豁免登记**：`docs/API_STABILITY.md` 新增一节「0.1.0 已知豁免（用户 2026-12-03 裁定）」，逐条列
   F8 / F9 / F13 / F16 / F17 / F18 / F25 / F28，每条写一句「0.2 打算怎么改」，内容取自 d4-final 的建议列。
7. 重新生成 `docs/API_SURFACE.txt`。扫描口径变了，diff 会很大：报告里给出按 crate 统计的新增行数，
   以及 NE 与 hidden 标注的计数。

## 不做什么

- 豁免项一律不动：不改 `Action` 形态，不删 `App` trait，不改控件名字，不合并重名类型，不改主题构造子名字。
- 不做 B1 / B3（那是 tp-d5），不改 `Cargo.toml` 的版本和元数据（只改 controls 的 feature 一处）。
- 不改任何运行行为。

## 允许改动

各发布 crate 的 `src/`（只限可见性、属性、`Default` 与构造函数）；`kanesumi-controls/Cargo.toml`；
`kanesumi-element/tests/api_surface_scan.rs` 和 `examples/api_surface.rs`；`docs/API_SURFACE.txt`；
`docs/API_STABILITY.md`；Ether 主仓里因 NE 或可见性变化要跟着改的调用点（只改构造写法）；
`docs/third_party/reports/tp-x3.md`。

## 验收

```text
cargo check --workspace
cargo test --workspace -- --test-threads=1
cargo test -p kanesumi-controls --features theme-icons --test icon_theme_source
cargo check -p kanesumi-controls --no-default-features      # 依赖树里不再出现 kanesumi-platform
cargo tree -p kanesumi-controls -e normal | grep -c kanesumi-platform   # 期望 0
cargo run -p kanesumi-element --example api_surface        # 与 docs/API_SURFACE.txt 逐字节一致
cargo clippy --workspace --all-targets                      # 无新增告警
# Ether 主仓
cargo check -p ether -p ether-settings -p ether-launcher -p ether-librarian -p ether-ceyboard -p ether-sysstate
```

报告按 F 编号逐条写「改了什么 / `文件:行`」；第 4 步不加 NE 的例外逐个给理由；四态分开写。
