# tp-d4：公共面冻结评审（只读，出问题清单）

公共规矩见 `README.md`；分支与独占见 `BRANCHES.md`（L4 第 1 张，分支 `tp/d4`；冻结时第二轮用 `tp/d4-final`）。
**Windows 可做，只读代码与文档，不跑 cargo。不改产品代码。** 成书来源 `LATER.md` tp-d4。

## 为什么

发布到 crates.io 以后公共项改名 / 删除就是破坏性变更。架构 §6 与 `API_STABILITY.md` 定了规矩
（`non_exhaustive`、`Default` + 链式构造、2026-11-28「句柄 + 属性 + 事件」可投影），但至今没有逐 crate 过一遍。

## 做什么

1. 以 `docs/API_SURFACE.txt` 为清单，逐 crate、逐公共项检查：
   - 可扩展枚举 / 事件结构是否 `#[non_exhaustive]`；带字段配置结构是否有 `Default` + 链式构造；
   - 是否能写成「句柄 + 属性 + 事件」（`API_STABILITY.md` 2026-11-28 条）；不能的列出原因；
   - 是否泄漏内部类型（公共签名里出现 `pub(crate)` 类型、第三方 crate 类型、`Ether` 专有名词）；
   - 命名是否与同 crate 惯例一致（`Metro*` 保留，不提改名）。
2. 逐 crate 给结论：**发布 / 内部化（不发布或降为 `#[doc(hidden)]`）/ 合并进别的 crate**。
   发布名单起点见架构 §7。
3. 问题清单每条写：crate、项、问题、建议、**归哪一道修**（L1 / L2 / 新开书），以及是否破坏性。
4. `API_STABILITY.md` §五「还会动的区域」逐条标：已收敛 / 仍在动 / 建议冻结前收敛。

## 允许改动

`docs/third_party/reports/tp-d4.md`（第二轮写 `tp-d4-final.md`）。

## 验收

报告本身：问题清单表 + 逐 crate 结论表 + §五 对照表。每条都要有 `文件:行` 出处，没有出处的不算。
**第二轮（d4-final）**在 L1、L2 全部合入后跑：只核对第一轮清单是否修完、有无新增问题；
清单清零（或剩余项经用户豁免）才允许进 tp-d1 的 dry-run。
