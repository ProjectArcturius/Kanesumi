# tp-a10 拼写检查 · 交件报告

分支 `tp/a10`（基于 `main` `4b8089c`）。结论：`MetroTextBox` / `MetroTextEditor` 已可按控件开启拼写检查，默认关；真实 en_US hunspell 词典下错词下划线出图正确，全部验收命令通过。

## 一、验收命令与结果

| 命令（原样） | 退出码 | 汇总行 |
|---|---|---|
| `CARGO_TARGET_DIR=/home/rain/kt/target-l2e cargo test -p kanesumi-controls` | 0 | `test result: ok. 1098 passed; 0 failed`（lib，另 16 组集成测试全过） |
| `CARGO_TARGET_DIR=/home/rain/kt/target-l2e cargo test -p kanesumi-canvas` | 0 | `test result: ok. 154 passed; 0 failed`（lib，另 4 组集成测试全过） |
| `CARGO_TARGET_DIR=/home/rain/kt/target-l2e cargo run -q -p kanesumi-element --example api_surface > docs/API_SURFACE.txt` | 0 | 快照新增 42 行，全部为 spellcheck 公共项 |
| `CARGO_TARGET_DIR=/home/rain/kt/target-l2e cargo test -p kanesumi-element --test api_surface` | 0 | `test result: ok. 1 passed; 0 failed` |
| `CARGO_TARGET_DIR=/home/rain/kt/target-l2e cargo clippy -p kanesumi-controls -p kanesumi-canvas --all-targets` | 0 | 无 `error`；日志中 `spellcheck` 零告警（其余为既有告警） |

日志：`~/.local/state/kanesumi/tp-a10/logs/`（`test-controls.log`、`test-canvas.log`、`api_surface_test.log`、`clippy.log`）。

出图命令（环境门控，避免每次测试写用户目录）：

```text
KANESUMI_TP_A10_SHOTS=1 CARGO_TARGET_DIR=/home/rain/kt/target-l2e \
  cargo test -p kanesumi-controls --test spellcheck_visual -- --nocapture
```

退出码 0，输出：

```text
spellcheck 词典来源：真实词典 /home/rain/.local/state/kanesumi/tp-a10/hunspell
spellcheck 词典加载：90.209355ms；整段检查：91.15µs
```

耗时是 **debug 构建**：en_US 词典（dic 551 KiB）加载约 90–100 ms，整段 43 字符检查约 90 µs。加载只在首次真正检查时发生一次；之后按词缓存。

## 二、改动文件

- `kanesumi-controls/src/spellcheck.rs`（新增）：词典发现、分词、错词区间、去抖会话、控件开关。
- `kanesumi-controls/src/text_box.rs`：`with_spellcheck` / `with_spell_checker`、去抖 tick、错误色下划线。
- `kanesumi-controls/src/text_editor.rs`：同上，多行按视觉行切分区间。
- `kanesumi-controls/src/lib.rs`：导出 `spellcheck` 模块与公共项。
- `kanesumi-controls/Cargo.toml` + `Cargo.lock`：新增 `spellbook = "0.4.2"`（`cargo info` 报 MSRV 1.70，低于本仓 1.88）。
- `kanesumi-controls/tests/fixtures/hunspell/`（新增）：最小 aff/dic 夹具。
- `kanesumi-controls/tests/spellcheck_visual.rs`（新增）：开 / 关出图，自带 stored-deflate PNG 编码，不新增依赖。
- `docs/API_SURFACE.txt`：重新生成，新增 42 行。
- 本报告。

未改 `text_field.rs`、文本编辑核心、Scene 图元；下划线复用现有 `FillRect`（1px 实线），颜色取 `theme.status.critical`。

## 三、新增公共项清单

| 公共项 | 谁消费 / 怎么用 | 失败怎么表现 |
|---|---|---|
| `SpellChecker::from_files / from_dir / system` | 应用自带词典或读系统词典；`system()` 读 `/usr/share/hunspell`，按 `LC_MESSAGES` → `LANG` → `en_US` 回落 | 返回 `SpellUnavailable { reason, searched }`，不 panic |
| `SpellChecker::check_word / issues / language` | 自定义检查或诊断 | 纯查询，无失败路径 |
| `SpellSession` + `with_checker / from_result / tick / force / issues / remaining_secs / unavailable` | 需要自己控制去抖的宿主 | 词典缺失时 `issues` 为空、`unavailable` 有值 |
| `SpellCheck` + `set_enabled / set_checker / set_session / tick / force / needs_check` | 控件内部复用；第三方可单独用 | 禁用时 `tick` 直接返回，不建会话 |
| `SpellIssue { start, end }` | 错词字符下标（与 `TextField` 同口径） | — |
| `SpellUnavailable { reason, searched }` | 诊断 / 提示装词典 | — |
| `HUNSPELL_DIR`、`SPELLCHECK_DEBOUNCE_SECS`、`system_language()` | 诊断与测试 | — |
| `MetroTextBox / MetroTextEditor` 的 `with_spellcheck`、`with_spell_checker`、`set_spell_checker`、`spellcheck_enabled`、`spellcheck_issues`、`spellcheck_unavailable`、`refresh_spellcheck` | 应用按控件开启、注入词典、读区间 | 默认关；词典缺失时输入不受影响，`spellcheck_unavailable()` 给出原因 |

`SpellIssue` / `SpellUnavailable` 标 `#[non_exhaustive]`；其余结构字段私有，后续加字段不破坏构造。

## 四、行为与边界

- 分词只认拉丁字母（ASCII + Latin-1/Extended），CJK、数字、符号跳过；`中文测试` 与 `中文 hello 中文` 均不误报。
- 文本变更后先清旧区间，再等 150 ms 检查；区间按字符下标重建，缓存只按词对错，不缓存区间，因此不会把上一个词的下标套到新文本。
- 去抖期间用续帧推进 `dt`（不是稀疏 timer），保证真实 150 ms 内最多跑一次；检查完即停止续帧。
- 密码掩码与 IME 组合态期间不画拼写下划线。
- 禁用时 `SpellCheck` 不建会话、不读文件系统；`needs_check` 先判 `enabled`。
- 多行编辑框按视觉行 `partition_point` 截取与本行相交的区间，避免大文本逐行扫全部错词。

## 五、四态

**✅ 实测通过**

- 词典缺失返回 `Unavailable`（`from_dir` 指向无词典目录）。
- 英文错词命中：`teh` / `recieve` / `speling`。
- 正确词不报；中文不误报。
- 禁用零开销（不建会话）；去抖 150 ms；缓存不串词（`teh` → `the` → `teh`）。
- `MetroTextBox` 开关下划线命令断言；`MetroTextEditor` 去抖后场景命令断言。
- 真实 en_US 词典出图：开 / 关各一张，已亲自看图确认三处错误色下划线，关闭图无下划线。
- controls / canvas / api_surface / clippy 四条验收命令全过。

**⚠️ 只编译或没测**

- `SpellChecker::system()` 的**真实系统安装路径**未验证：本机没有 `/usr/share/hunspell`（未装 hunspell 词典包，按规矩没有擅自装系统包）。出图用的是从 LibreOffice/dictionaries 下载到 `~/.local/state/kanesumi/tp-a10/hunspell/` 的 en_US.aff/.dic，经 `from_files` 加载。系统发现逻辑只覆盖了「缺失 → Unavailable」分支。
- 多行编辑框只有场景命令断言，没有单独出图。
- 耗时是 debug 构建；release 未测。

**❌ 没做**

- 右键建议菜单、自动更正、多语言混合分词（任务书明确不做）。

**🚫 已知不做**

- 不新增 Scene 图元、不改文本编辑核心、不引入 `spellbook` 之外的依赖。

## 六、截图

- 开：`~/.local/state/kanesumi/tp-a10/spellcheck_on.png`
- 关：`~/.local/state/kanesumi/tp-a10/spellcheck_off.png`

同一句 `this is a teh test with recieve and speling`；开图在 `teh` / `recieve` / `speling` 下画 1px 错误色下划线，关图无下划线。
