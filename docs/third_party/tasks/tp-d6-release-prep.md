# tp-d6：0.1.0 发布收口（文档 + 最终 dry-run + 上传清单，不上传）

公共规矩见 `README.md`；分支 `tp/d6`，L4。依据：`THIRD_PARTY_PLAN.md` §〇-4 第 19 条（首发保持 `0.1.0`）、
`API_STABILITY.md` §五-2（「0.1.0 的发布说明与 README 必须按此写，不得把『已豁免』讲成『已稳定』」）、
`reports/tp-d1-final.md`（整链 dry-run 已通过一次）。

## 为什么

d1-final 证明了 11 个 crate 能整链打包，但发版还缺三样：对外文档（仓根 `README.md` 没有按豁免清单写，也没有 CHANGELOG）、
在**最终代码**上的 dry-run（之后又合了第三轮九张书和 g2b）、一份照着就能执行的上传步骤。`kanesumi-runtime` 也一直没有装包验证。

## 做什么

分两段。第一段可以和 tp-g2b 并行；第二段等 g2b 合入后在 `main` 上做。

**第一段 · 文档**
1. 仓根 `README.md`：定位（Linux 上的 Rust 界面框架）、11 个发布 crate 一句话分工、最小示例（指向 `docs/GETTING_STARTED.md`
   与 d3 模板，不另写一份）、运行时包、平台支持（按 a7 / a8b 结论写，无头结果写成「无头模式下」）、稳定性承诺。
2. 新建 `CHANGELOG.md`，只写 `0.1.0` 一节：能力分组列表 + **已知豁免**（照抄 `API_STABILITY.md` §五-2 的编号与「0.2 打算」）+
   **已知缺口**（STATE 12-03 §四：1× 20 pt 文字墨量、hinting、mutter 截图、Qt 对照、多窗口定向激活等，逐条带出处）。
3. 各发布 crate 的 `Cargo.toml` `readme` 字段若指向不存在的文件，补文件或改指仓根 README，写进报告。

**第二段 · 最终 dry-run 与上传清单（g2b 合入后）**
4. 在 `main` 上重跑 d1-final 的发布验收命令与 MSRV 复跑，结果与 d1-final 逐 crate 对照。
5. 写 `docs/RELEASE_0.1.0.md`：按依赖序列出 11 个 `cargo publish -p <crate>` 命令、每步之间的等待与检查
   （`cargo search` / crates.io 索引可见）、出错时的处理（crates.io 版本**不能删除，只能 yank**）、发布后打 tag 的命令。
   **只写，不执行。**
6. 运行时包：`makepkg` 重新构建 `kanesumi-runtime`，`tar -tf` / `namcap` 验包。**`pacman -U` 装包要先问用户**；
   用户不批就只交构建与验包结果，装包项标 ❌ 未做。

## 不做什么

- **不 `cargo publish`、不打 tag、不推送。** 真发布由用户明确下令后，调度者照 `RELEASE_0.1.0.md` 执行。
- 不改版本号（保持 `0.1.0`）、不改公共 API、不动 `API_SURFACE.txt`。
- README 与 CHANGELOG 不写「实现了 xx 功能」式自夸，不把豁免或缺口写成已完成。

## 允许改动

`README.md`、`CHANGELOG.md`、`docs/RELEASE_0.1.0.md`、各 crate `Cargo.toml` 的 `readme` 字段（仅第 3 条）、
`docs/DEV_GUIDE.md` 的「发布 / 模板」小节、`docs/third_party/reports/tp-d6.md`。

## 验收

```text
# 第二段，在 g2b 合入后的 main 上：
cargo publish --workspace --dry-run --exclude kanesumi-gallery --exclude kanesumi-cli   # 照 d1-final 原样参数
cargo +1.88.0 check --workspace --offline                                              # MSRV，照 d1-final §4
(cd packaging/kanesumi-runtime && makepkg -f && tar -tf kanesumi-runtime-0.1.0-1-any.pkg.tar.zst | head)
```

报告 `docs/third_party/reports/tp-d6.md`：命令原样 + 退出码 + 汇总行、与 d1-final 的对照表、README / CHANGELOG 的豁免与缺口
各自对到 `API_STABILITY.md` / STATE 的哪一行、装包是否获批。
