# tp-a8：实机补验清单（把「代码已合、实机欠」一次跑完）

公共规矩见 `README.md`；分支与独占见 `BRANCHES.md`（L3 第 2 张，分支 `tp/a8`）。Linux。**不改产品代码。**
依赖 tp-a7（复用其合成器跑法与截图办法）。要装 GTK / Qt 参照应用时**先问用户**。

## 为什么

多张书的报告里都写着「实机未跑」：a2 拖动 / 缩放没有系统级实测、GNOME 和 weston 没跑；b1 / b2 与 GTK 应用互通没跑；
b6 真机弹窗没跑。（b5 无总线环境由 tp-b5b 自己实跑，本书不重复。）分散补会让用户反复切会话（工作台铁律 4），本书一次收齐。

## 做什么

1. **能无头 / 嵌套做的，写成脚本** `scripts/field/run_all.sh <持久输出目录>`，每项一个函数、每项独立判定：
   - a2：在 mutter / KWin / weston / sway 下用 `KANESUMI_CSD=client` 起 Gallery，经合成器的测试 / 脚本接口
     （或 `ydotool` / `wtype` 一类，先问用户装不装）注入拖动标题栏与拖边缩放，前后截图 + 读窗口几何。
   - b1：Gallery ↔ 一个 GTK4 应用（`gtk4-demo` 等）复制粘贴文本，双向；主选区双向。
   - b2：从 GTK 文件管理器（如 nautilus）拖文件到 Gallery，Gallery 收到 uri-list；反向拖文本。
   做不到自动注入的项不硬凑，转第 2 条。
2. **只能在真会话里做的，写成一页清单** `scripts/field/MANUAL.md`：用户进 GNOME / KDE **各一次**，
   照清单跑一个脚本（自动截图、自动写日志到 `~/.local/state/kanesumi-field/`），不需要中途回传。
   涵盖：b6 真机文件选择框是否挂在窗口上、真会话下 CSD / SSD 外观、拖放互通。
3. 发现的问题**不修**：写进报告，标明归哪一道（L1 / L2）和建议的书。

## 允许改动

`scripts/field/`（新增）、`docs/third_party/reports/tp-a8.md`、`docs/CANON_VS_TEMPORARY.md`（T60–T69 段）。

## 验收

```text
bash scripts/field/run_all.sh <持久输出目录>
```

报告附：逐项 ✅ / ⚠️ / ❌ 表（项 × 合成器）、全部截图路径、`MANUAL.md` 交给用户的那一页。
工人不得写「在 GNOME 上正常」——无头结果写「在 mutter 无头 / 嵌套模式下」，真会话项等用户跑完再回填。
