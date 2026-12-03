# tp-a10：拼写检查

公共规矩见 `README.md`；分支 `tp/a10`。L2 文本道（c4b 已合入）。依据：`LATER.md`「已裁定、待成书」。

## 为什么

单行 / 多行输入框没有拼写检查，第三方笔记 / 邮件类应用要自己做。用户裁定用 **spellbook** 接系统
hunspell 词典，默认关、按控件开启。本仓此前没有拼写层。

## 做什么

1. 在 `kanesumi-controls` 新增 `spellcheck` 模块：封装 `spellbook` + hunspell 词典（按 `LANG` /
   `LC_MESSAGES` 选 `/usr/share/hunspell/<lang>.dic`，缺失回落 en_US；词典缺失时返回明确 `Unavailable`，
   不 panic、不影响输入）。
2. 给 `MetroTextBox` / `MetroTextField`（以及多行编辑器若已有）加 `with_spellcheck(bool)`，**默认关**；
   开启后返回 / 绘制拼写错误区间的下划线。下划线用现有 Scene 图元（直线 / 折线），不新增 Scene 命令；
   视觉走主题错误色令牌，不写死色值。
3. 检查是增量 / 去抖的：文本变更后最多每 150 ms 跑一次，不阻塞每帧输入；结果按词边界缓存。
4. 单测：词典缺失降级、英文错词命中、正确词不报、中文不误报、禁用时零开销、增量缓存不串词。
5. 报告给出真实词典下的截图（开 / 关各一张）与耗时；没有词典就写「协议层与单测通过，真机未测」。

## 不做什么

- 不做右键建议菜单 / 自动更正 / 多语言混合分词。
- 不改文本编辑核心、不做 hinting / 亚像素。
- 不新增除 `spellbook` 外的依赖；版本必须能在 MSRV 1.88 编过。

## 允许改动

`kanesumi-controls/src/{text_box.rs,text_field.rs,text_editor.rs,spellcheck.rs,*}`、
`kanesumi-controls/Cargo.toml`、`kanesumi-controls/tests/**`、`kanesumi-canvas/src/scene.rs`（只用现有图元，
必要时补一个不改变语义的辅助）、`docs/API_SURFACE.txt`、`docs/third_party/reports/tp-a10.md`。

## 验收

```text
cargo test -p kanesumi-controls
cargo test -p kanesumi-canvas
cargo run -p kanesumi-element --example api_surface
cargo clippy -p kanesumi-controls -p kanesumi-canvas --all-targets
```

报告 `docs/third_party/reports/tp-a10.md`：结论、命令原样 + 退出码、截图路径、耗时、四态。本分支提交，不推送。
