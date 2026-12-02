# tp-d3：第三方应用模板 + 入门指南

公共规矩见 `README.md`；分支与独占见 `BRANCHES.md`（L4 第 4 张，分支 `tp/d3`）。Linux。成书来源 `LATER.md` tp-d3。
依赖 tp-d1、tp-d2 合入，以及 L3 的 tp-a7 合入（用其合成器跑法）。

## 为什么

THIRD_PARTY_PLAN P3 出口：「一个仓外新项目只靠已发布 crate + 运行时包能编过并在三个 DE 上跑起来」。
这是 C 档（可发布）的最终判据。

## 做什么

1. **模板** `templates/kanesumi-app/`：一个完整的小应用（TreeApp + 导航两页 + 表单 + 列表 + 一项平台服务调用，
   例如打开文件或通知），`Cargo.toml` 只依赖发布名单内的 crate，用 `[patch.crates-io]` 指向本仓路径模拟「已发布」。
   附 `.desktop`（用 tp-b5b 的生成命令产出）。
2. **仓外实跑**：把模板复制到仓外目录（例 `~/kt/tpl-test/`），只改 `[patch]` 路径，编过；
   装 `kanesumi-runtime` 后在 KWin / mutter / weston（或 sway）三个合成器下用 tp-a7 的办法各跑一次，截首屏。
3. **入门指南** `docs/GETTING_STARTED.md`：从 `cargo new` 到在三个桌面跑起来，覆盖 TreeApp、控件、平台服务、
   单实例、打包（运行时包依赖、`.desktop`）。每条命令都在第 2 步里真跑过；没跑过的不写。
4. `docs/DEV_GUIDE.md` 的「发布 / 模板」小节改为指向本指南。

## 允许改动

`templates/kanesumi-app/`（新增）、`docs/GETTING_STARTED.md`（新增）、`docs/DEV_GUIDE.md`（发布 / 模板小节）、`docs/third_party/reports/tp-d3.md`。

## 验收

```text
cd ~/kt/tpl-test/kanesumi-app && cargo build --release
bash scripts/cross_de_gate.sh <持久输出目录> --app ~/kt/tpl-test/kanesumi-app/target/release/<bin>
```

`--app` 参数由 tp-a7 提供；本书**不改** `scripts/cross_de_gate.*`（L3 独占），脚本缺什么写进报告交 L3。
报告附：三个合成器首屏截图路径、编译耗时与二进制体积、指南里每条命令的实跑记录。**调度者亲自看图。**
