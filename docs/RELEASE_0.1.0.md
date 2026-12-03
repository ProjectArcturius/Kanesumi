# Kanesumi 0.1.0 首发上传清单（草稿，未执行）

> **状态：第一段骨架（tp-d6），数字待第二段。** 第二段在 `tp-g2b` 合入后的 `main` 上重跑
> `cargo publish --workspace --dry-run` 与 MSRV，把结果填进 §三 的空格；在那之前本页任何
> 「通过」都不作数。
>
> 依据：`docs/THIRD_PARTY_PLAN.md` §〇-4 第 19 条（首发保持 `0.1.0`）、
> `docs/API_STABILITY.md` §五-2（八条结构化豁免）、`docs/third_party/reports/tp-d1-final.md`
> （整链 dry-run 已通过一次）。**本页只写命令，不执行。`cargo publish` 只在用户明确下令后执行。**

## 一、前提与禁项

- 版本保持 `0.1.0`；不改公共 API、不动 `docs/API_SURFACE.txt`。
- 11 个 crate 名称 2026-12-03 查得 crates.io **HTTP 404（未占）**，本轮不占名。
- `kanesumi-structure` / `kanesumi-gallery` / `kanesumi-cli` 是 `publish = false`，不在名单。
- `kanesumi-render` 上架但**无 semver 承诺**，harness 以 `=0.1.0` 精确钉住；发布顺序不能把它排到
  harness 之后。
- `crates.io` 的版本**不能删除，只能 yank**。内容有错时发 `0.1.1` 修正，不要指望重传 `0.1.0`。

## 二、上传顺序（按依赖；实际以 `cargo tree` 复核）

| # | crate | 说明 |
|---:|---|---|
| 1 | `kanesumi-core` | 无 workspace 依赖 |
| 2 | `kanesumi-i18n` | 无 workspace 依赖 |
| 3 | `kanesumi-anim` | 依赖 registry 上的 `sokuou = "1.0"` |
| 4 | `kanesumi-canvas` | 依赖 core |
| 5 | `kanesumi-render` | 依赖 core / canvas；实现 crate，无 semver 承诺 |
| 6 | `kanesumi-element` | 依赖 core / canvas / anim |
| 7 | `kanesumi-a11y` | 依赖 core / element |
| 8 | `kanesumi-appmenu` | 无 workspace 依赖 |
| 9 | `kanesumi-platform` | 依赖 appmenu / canvas |
| 10 | `kanesumi-controls` | 依赖 core / canvas / anim / element / i18n / platform（可选） |
| 11 | `kanesumi-harness` | 依赖 core / canvas / render(=0.1.0) / anim / controls / platform / element / appmenu / a11y（可选） |

每个 crate 的单个上传步骤：

```bash
cargo publish -p <crate>
# 等索引可见再发下一个：
cargo search <crate> --limit 1
```

索引有延迟；`cargo search` 还查不到时不要硬发下一个，先等 1–2 分钟再查。
若下一步报 `no matching package named <前序 crate> found`，就是前序还没进索引，不是清单缺项。
上传失败时先看错误：名称冲突 / 所有者 / 分类属服务端校验，dry-run 覆盖不到。

## 三、发布前验收（第二段在最终 `main` 上重跑，逐项填）

```bash
# 1. 整链 dry-run（照 tp-d1-final 原样参数）
cargo publish --workspace --dry-run --exclude kanesumi-gallery --exclude kanesumi-cli

# 2. MSRV（照 tp-d1-final §4）
cargo +1.88.0 check --workspace --offline

# 3. 接口闸门（公共面必须零变化）
cargo test -p kanesumi-element --test api_surface

# 4. 发布闭包：不能有包内清单指向未发布 crate
for c in <11 个 crate>; do cargo tree -p $c -e normal --offline | grep -cE 'kanesumi-(structure|gallery|cli)'; done
```

| 项 | 结果 | 与 tp-d1-final 对照 |
|---|---|---|
| dry-run 11 个 crate `EXIT` | 待填 | d1-final 为 0（11 条 Uploading / aborting dry run） |
| MSRV `cargo +1.88.0 check` | 待填 | d1-final 为 0 |
| `api_surface` | 待填 | 快照 `docs/API_SURFACE.txt` 零差异 |
| 发布闭包计数 | 待填 | 全 0 |
| 逐 crate 打包体积 | 待填 | d1-final §二 表 |

## 四、上传之后

```bash
# 全部 11 个 crate 可见后打 tag（由用户下令后执行；本轮不推）
git tag -a v0.1.0 -m "Kanesumi 0.1.0"
git push origin v0.1.0
```

- tag 打在真正上传所用的那个提交上；先确认该提交已合入 `main` 并推送。
- 打 tag 后不允许移动 / 改写该 tag。

## 五、运行时包 `kanesumi-runtime`

```bash
cd packaging/kanesumi-runtime
makepkg -f
tar -tf kanesumi-runtime-0.1.0-1-any.pkg.tar.zst | head
namcap kanesumi-runtime-0.1.0-1-any.pkg.tar.zst
```

- `makepkg` / `tar -tf` / `namcap` 属构建与验包，可直接做。
- `sudo pacman -U kanesumi-runtime-0.1.0-1-any.pkg.tar.zst` **必须先问用户**；不批就记 ❌ 未做，
  只交构建与清单结果。
- deb 配方（`packaging/kanesumi-runtime/debian/`）尚未在 dpkg 环境实跑；本轮如仍无 dpkg 工具，
  照实记 ❌。

## 六、出错处理

| 情形 | 处理 |
|---|---|
| 前序 crate 未进索引 | 等 1–2 分钟再 `cargo search`；不要连发 |
| 名字被占 / 所有者不对 | 停手，报告给用户；不改 crate 名自行绕过 |
| 上传内容有误（已上架） | `cargo yank --version 0.1.0 -p <crate>`，再发 `0.1.1`；版本不能删除 |
| 上传中途失败 | 已成功的 crate 保留；从失败那个继续，不重传已成功的版本 |
| tag 打错 | 未推送前可删本地 tag；已推送后不改写历史，另发修正说明 |

## 七、本次未做

- 未 `cargo publish`、未占名、未打 tag、未推送。
- 未在第二段重跑 dry-run / MSRV；§三 全为「待填」。
- 未装运行时包（需用户批准）。
