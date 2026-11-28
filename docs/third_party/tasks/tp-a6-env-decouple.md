# tp-a6：按普查落实解耦，提供 `Capabilities`

公共规矩见 `README.md`。依赖 tp-a0 合入（以其报告的总表为输入）。Linux。与 a2 / a3 / b1 / b3 错开派（都改 `platform.rs`）。

## 为什么

tp-a0 列出了 Kanesumi 里所有 Ether 耦合点并给了处理建议。本书把「改走能力探测 / 改走来源优先级 /
改诊断路径」三类落实，让 Kanesumi 应用在没有 Ether 的桌面上不读 Ether 配置、不写 Ether 目录、不依赖 Ether 行为。

## 契约

1. **`Capabilities`**（架构 §2）：harness 在注册表初始化后汇总一次，只读结构，`#[non_exhaustive]`，
   字段为布尔或 `Option<版本>`。最少包含：`server_decorations`、`ether`（有 Ether 私有全局）、`composition_layers`、
   `backdrop`、`fractional_scale`、`viewporter`、`cursor_shape`、`data_device`、`primary_selection`、
   `xdg_activation`、`layer_shell`、`text_input_v3`。应用经 `TreeApp` 新增的默认方法 `on_capabilities(&caps)` 拿到
   （首帧前调用一次）。portal 能力由 `kanesumi-platform` 另报，不塞进这里。
2. **环境变量**：凡 tp-a0 标「保留」的 `ETHER_*` 不动；需要对第三方公开的开关加 `KANESUMI_*` 新名，旧名作别名，
   新名优先。别名关系写进 `docs/DEV_GUIDE.md` 环境变量表。
3. **诊断路径**：按架构 §3——探测到 Ether 时仍写 `~/.local/state/ether/`（日志名不变，Ether 的排障脚本依赖它）；
   否则写 `$XDG_STATE_HOME/kanesumi/<app_id>/`。收成一个函数，`perf.rs`、`write_diag` 等调用点都走它。
4. **Ether 配置读取**：`theme.toml`、`input.toml` 等只在 `caps.ether` 为真时读；tp-a4 留的临时判据在此收回。
   **注意顺序**：注册表初始化之前就读配置的地方（若有）要改成初始化之后读，或先用默认、拿到能力后再应用；
   报告里逐个列出这类调用点。
5. tp-a0 标「需要调度者裁定」的条目：**不动**，原样转进报告。

## 允许改动

tp-a0 总表里归本书的那些 `路径:行` 所在文件；`kanesumi-harness/src/{app.rs,tree_host.rs,platform.rs}`；
`docs/DEV_GUIDE.md`；`docs/API_SURFACE.txt`；`docs/CANON_VS_TEMPORARY.md`。

## 验收

```text
cargo test --workspace
cargo clippy --workspace --all-targets
cargo test -p kanesumi-element --test api_surface
```

另写一个脚本 `scripts/no_ether_env_check.sh`：在 **HOME 指向空临时目录（放在持久路径下，不用 /tmp）** 且没有 Ether 合成器的环境
（weston 或 sway 嵌套）里跑 gallery 10 秒，退出后断言：空 HOME 下没有生成 `.local/state/ether/` 与 `.config/ether/`，
生成了 `.local/state/kanesumi/<app_id>/`。脚本输出与退出码贴进报告。
报告逐行对照 tp-a0 总表，写每条的处理结果（已改 / 保留 / 转裁定）。
