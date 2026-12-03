# tp-g5 + tp-d2b：区域格式与运行时资源接线

公共规矩见 `README.md`；分支 `tp/g5`。L5 平台服务道（接在 tp-d12 之后；两书同分支，先 g5 后 d2b）。
依据：`LATER.md`「已裁定、待成书」、`THIRD_PARTY_PLAN.md` §〇-3 第 11 / 13 条。

## 为什么

`kanesumi-i18n` 只做文案，日期 / 时间 / 数字 / 货币仍由各应用自己拼格式串；不同 locale 的
分隔符、月名、12/24 小时制都不一致。用户裁定先做 **glibc locale 子集**，接口留 `RegionalFormat` trait，
以后可换 ICU4X。d2b 另补 portal 运行时 Recommends 与 `$XDG_DATA_DIRS` 的 i18n 搜索路径（F27）。

## 做什么

1. 在 `kanesumi-i18n` 新增 `format` 模块：
   - `RegionalFormat` trait：`date` / `time` / `date_time` / `number` / `currency`；
   - glibc 子集后端：从 `/usr/share/i18n/locales/<locale>` 读 `LC_TIME` / `LC_NUMERIC` / `LC_MONETARY`
     的 `d_fmt` / `t_fmt` / `d_tstamp` / `decimal_point` / `thousands_sep` / `currency_symbol` 等键，
     只支持这些指令；解析失败回落 `C` 与内置 en-US 表；
   - locale 名归一（`zh_CN.UTF-8` / `zh-CN` / `C` / `POSIX`）。
2. 测试用 `tests/fixtures/locales/` 下的最小 glibc 片段，覆盖 zh-CN / en-US / ja-JP / de-DE 的
   日期、12/24 小时、小数与千分位；测试不得依赖机器上装了哪些 locale。
3. **d2b**：
   - `kanesumi-i18n` 的 `default_dirs()` 加 `$XDG_DATA_DIRS` 下的 `kanesumi/i18n`（保持现有优先级：
     显式环境变量 > XDG > `/usr/share/kanesumi/i18n` > `/usr/share/ether/i18n` > 内置）；
   - `packaging/kanesumi-runtime/debian/control` 把 portal 后端列为 `Recommends`；
     PKGBUILD 同步 `optdepends`（若已有对应项则不重复）。
4. 报告列出 glibc 指令支持表与不支持项；d2b 给出改后的搜索顺序与打包字段。

## 不做什么

- 不引入 ICU4X / chrono / time 等新依赖，不做时区换算（时区仍由调用方给 `OffsetDateTime` 一类值）。
- 不改现有 Fluent 文案查找与 `UiLocale` 语义。
- 不动打包版本号。

## 允许改动

`kanesumi-i18n/src/**`、`kanesumi-i18n/tests/**`、`kanesumi-i18n/Cargo.toml`、
`packaging/kanesumi-runtime/{PKGBUILD,debian/control}`、`docs/API_SURFACE.txt`、
`docs/third_party/reports/tp-g5.md`。

## 验收

```text
cargo test -p kanesumi-i18n
cargo run -p kanesumi-element --example api_surface
cargo clippy -p kanesumi-i18n --all-targets
```

报告 `docs/third_party/reports/tp-g5.md`：结论、命令原样 + 退出码、locale 对照表、四态。本分支提交，不推送。
