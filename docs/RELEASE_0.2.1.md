# 0.2.1 发布记录（2026-12-09）

0.2.0 之后的补丁版。**代码面只有两处转场修复**，其余是版本号进位；发布目的是让 crates.io 与
`main` 对齐——0.2.0 的包上传于 12-09 上午，不含当天的两个热修（`3eab41e` / `b8de021`）。
0.2.0 的正文与资产记录见 `docs/RELEASE_0.2.0.md`，本文件只记增量。

## 一、变更

| 提交 | 内容 |
|---|---|
| `3eab41e` | `fix(render)`：转场缩放时 `PushClip` 的矩形跟着缩放走，文字不再被拦腰切断（GPU + CPU 两条路径）。 |
| `b8de021` | `fix(render)`：`encode_image` 也吃转场缩放与缩放后剔除，图标不再与文字错位。 |

判据：`kanesumi-render` 的 `clip_follows_transition_scale`（CPU 侧非对称裁剪 + 0.5 缩放，
旧行为会在判据行留下半幅），以及隔离 sway 里 1536×960 逐帧复核钻取动画（卡片底 / 图标 / 标题 /
说明四者同步缩放，静置帧与改前逐像素一致）。

## 二、发布动作

- 版本：11 个可发布 crate 全部 `0.2.1`（`kanesumi-gallery` / `kanesumi-cli` / `kanesumi-structure`
  仍 `publish = false`），按依赖序上传，全部 ✅（core → i18n → anim → canvas → render → element →
  a11y → appmenu → platform → controls → harness，每条等到稀疏索引可见才发下一条）。
- 标签：`v0.2.1` 打在 `main` 当前提交上（0.2.0 那次标签停在 12-08 的旧提交，此处不再追改，
  已推送的标签不动）。
- 标签归档校验：`v0.2.1.tar.gz` 的 `sha256=32b96be7…f515`，AUR 侧 `makepkg -o` 已通过。
- AUR：`kanesumi-runtime` 升 `0.2.1-1`（数据来自标签归档，AUR 提交 `10373c7`，SRCINFO 已重出）；`kanesumi-gallery-bin` 仍指 0.2.0 的
  预编译资产——0.2.1 没有对应的 Release 资产可指，等下一次正式 Release 一并更新，不属于本轮的
  「保证做完」项（用户 2026-12-09 明确把 Release 排除在本轮之外）。

## 三、网络备注

本机 ISP 的 DNS 对 `crates.io` / `index.crates.io` / `static.crates.io` 只返回不可达的 AAAA，
`cargo publish` 会卡在更新索引。沿用 0.2.0 的做法：`LD_PRELOAD` 的 `getaddrinfo` 垫片把三台主机
钉到 Fastly IPv4（`/tmp/dnsfix/pin.c`，一次会话用，不入仓）。索引可见性用
`https://index.crates.io/<前缀>/<crate>` 判定（crates.io 的 JSON API 对脚本 UA 返回 403）。
