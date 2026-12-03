# tp-e1：拿现成的 Gallery 对照元件完整性

公共规矩见 `README.md`；分支 `tp/e1`，自 `origin/main` 拉出。L3 跨桌面道。Linux（t14p）。**不改产品代码。**
依据：`THIRD_PARTY_PLAN.md` §〇-3 第 16 条（用户 2026-12-03 同意装演示包）。

## 为什么

`docs/CONTROL_MATRIX.md` 是按 `CONTROL_SPEC.md`（UWP / WinUI 规格）逐章对照的，回答的是「规格里有的做了没有」，
回答不了「Qt / GTK 应用开发者伸手要的控件，Kanesumi 有没有」。Kanesumi 要站到 Qt / GTK 的位置，
需要一份按它们的现成 Gallery 逐控件比对的清单，作为控件面收口的依据。

## 装包（已获批，范围仅限下面这些）

用户批的是三组演示程序：GTK4 的 `gtk4-demo` / `gtk4-widget-factory`，Qt6 的 Widgets Gallery 与 Quick Controls Gallery，
以及 `kirigami-gallery`。**2026-12-03 更正：t14p 是双系统**（Arch 在 `nvme0n1p3`，Debian 在 `nvme0n1p4`）。当前会话在 Arch，
用 LATER 里的 Arch 包名 `gtk4-demos` / `qt6-examples` / `kirigami-gallery`；Debian 侧对应包名（`gtk-4-examples`
一类）本次不切分区验证。

1. 先用 `apt-cache search` / `apt-cache show` 查出 Debian 上对应的包名（预期是 `gtk-4-examples` 一类），把查询输出贴进报告。
2. 只装能提供上面这些程序的包。Debian 上没有对应包的，**不从源码编、不加第三方源**，报告里写明缺哪个，转第 4 步用文档补。
3. 装了哪些包、各自装了多少依赖（`apt-get -s install` 的统计行），写进报告，附卸载命令。

## 做什么

1. 在无头 sway 里逐个启动参照 Gallery（照 tp-a7 定型的跑法），每个页面截一张图，存到
   `~/.local/state/kanesumi/tp-e1/<gallery>/<页面>.png`。
2. 逐控件列表：参照 Gallery 里出现的每个控件一行，列「GTK4 / Qt Widgets / Qt Quick / Kirigami 各叫什么」
   「Kanesumi 对应什么（模块 + 类型名，没有就写缺）」「行为差异」。Kanesumi 一侧以 `kanesumi-controls/src/` 与
   `kanesumi-element` 的 widgets 为准，必要时跑 `kanesumi-gallery` 或 `examples/` 下的示例截图对照。
3. 每一行给一个结论：**有** / **缺** / **行为不同** / **故意不做**（与 Kanesumi 设计正典冲突，比如 Fluent 大圆角、
   渐变、阴影，引用 `KANESUMI_DESIGN.md` 的条目）。
4. 汇总：按「缺」的控件对第三方的重要度排序（以「三个以上参照 Gallery 都有」为高），每个缺口给一句建议的落点
   （新控件 / 现有控件加能力 / 不做）。**只给建议，不立书。**

## 不做什么

- 不改产品代码、不改 gallery。
- 不把「行为不同」直接判成缺陷：只记录差异，是否要改由调度者对照正典决定。
- 不装本书范围以外的包；需要额外工具（比如截图注入）先停下问。

## 允许改动

`docs/third_party/reports/tp-e1.md`（主产物）、`docs/third_party/reports/tp-e1/`（截图索引、CSV 可选）、
`scripts/field/gallery_parity/`（新增：启动与截图脚本）。

## 验收

```text
bash scripts/field/gallery_parity/run.sh ~/.local/state/kanesumi/tp-e1    # 退出码 0，重跑产出同一组截图文件名
```

报告：装包记录与卸载命令；逐控件表；按重要度排序的缺口清单；截图路径。工人在报告里写清哪些页面**亲自看过**。
