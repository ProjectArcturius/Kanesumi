# tp-d2：运行时资源包 `kanesumi-runtime`

公共规矩见 `README.md`；分支与独占见 `BRANCHES.md`（L4 第 2 张，分支 `tp/d2`）。
配方与清单 Windows 可写；`kanesumi-i18n` 改动的测试与打包实跑在 Linux。成书来源 `LATER.md` tp-d2。

## 前置裁定（派工时填写；空着就停下问用户）

- 运行时资源根路径：`____`（候选 `/usr/share/kanesumi/`；Ether 现用 `/usr/share/ether/`，普查 B2-8 / E5-5 待裁定）。

## 为什么

架构 §7：第三方应用静态链接 crate，共享数据（语言包、默认主题资源、字体依赖声明）由一个只装数据的包提供。
现在 `kanesumi-i18n` 缺省只找 `/usr/share/ether/i18n`（普查 A1-8 / B2-8 / E5-5），装在 GNOME / KDE 上找不到，只能落内置四语言兜底。

## 做什么

1. **定内容清单**：按 `reports/tp-a0.md` 类别 2、5 逐行决定进包 / 不进包 / 留在 crate 内置，写成表。
   字体只**声明依赖**（Noto Sans / Noto Sans CJK），不打包字体文件。
2. **查找顺序**：`kanesumi-i18n` 改为：环境变量覆盖 → 裁定的运行时根 → `/usr/share/ether/i18n`（Ether 兼容）→ 内置兜底。
   照架构 §3 的来源优先级写，补单测。只改 i18n，不碰 canvas 的字体链（普查 B2-9 结论为保留）。
3. **版本校验**：包内放 `VERSION`（与 crate 版本对应规则写进报告）；应用启动时版本不匹配只写诊断、照常运行。
4. **配方**：`packaging/kanesumi-runtime/PKGBUILD` 与 `packaging/kanesumi-runtime/debian/`（control / install / rules / changelog）。
   不上传、不建仓库。

## 允许改动

`kanesumi-i18n/src/lib.rs`、`packaging/kanesumi-runtime/`（新增）、`docs/third_party/reports/tp-d2.md`、`docs/CANON_VS_TEMPORARY.md`（T70–T79 段）。

## 验收

```text
cargo test -p kanesumi-i18n
cargo clippy -p kanesumi-i18n --all-targets
cd packaging/kanesumi-runtime && makepkg -f      # Arch 机器；不在 Arch 上写「未运行」
dpkg-buildpackage -us -uc -b                     # Debian 机器；同上
```

- 打出的包用 `tar -tf` / `dpkg -c` 列出内容贴进报告，与第 1 条清单逐行一致。
- 装包后（先问用户）不设任何环境变量启动 Gallery，日志显示语言包从运行时根加载。
