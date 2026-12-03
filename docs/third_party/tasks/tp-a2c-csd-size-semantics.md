# tp-a2c：CSD 尺寸语义与连续缩放（tp-a8 §5.1 缺陷）

公共规矩见 `README.md`；分支 `tp/a2c`，自 `origin/main` 拉出。Linux。**新增公共项：无。**

## 为什么

`reports/tp-a8.md` §5.1 在 sway 无头实测到两件事：

1. 请求缩放 `+60/+40`，常见结果 `+58/+11`——恰好少 `2×border` 与 `titlebar + border`；
   `swaymsg -t get_tree` 报窗口 `rect = 960×600`，但 `window_geometry = 958×571`。
2. 先拖标题栏再拖右下角，窗口偶发坍缩到 `1018×611` / `4×29` / `2×29` / `1×1`。

现象与「把 configure 的窗口几何当成内容尺寸，再把内容尺寸回设成窗口几何」一致，但**必须先量测定性**，
不得直接改常数。参 `tp-a2` 任务书 §设计 3（窗口几何含标题栏与边线）。

## 做什么

1. 复现：用 `scripts/field/run_all.sh <OUT> --only a2-sway`（sway 无头、虚拟指针）跑
   `a2-resize` 与 `a2-resize-after-drag`，先记录修复前数字与 `swaymsg -t get_tree` 的
   `rect` / `window_geometry`。
2. 定性：查清 `WindowConfigure::new_size` 在本项目 sctk 版本里到底是窗口几何还是内容尺寸，
   用一次带日志的实跑或上游源码坐实；把结论写进报告，不靠猜。
3. 修：让「configure → 内容尺寸 → `set_window_geometry`」在 CSD 开 / 关两条路径上闭合；
   连续缩放不累积缺口、不坍缩。不要靠给请求加偏移量掩盖。
4. 回归：纯函数单测锁住「窗口几何 ↔ 内容尺寸」往返，以及连续两次缩放后的尺寸；
   实跑再跑一遍 `--only a2-sway`，两项应转 ✅ 或给出仍然失败的量测证据。

## 允许改动

`kanesumi-harness/src/platform/csd.rs`、`kanesumi-harness/src/platform/chrome.rs`、
`kanesumi-harness/src/client_chrome.rs`、`kanesumi-harness/src/platform.rs`（仅 configure /
窗口几何 / 缩放传递）、`docs/third_party/reports/tp-a2c.md`。

不改 `scripts/**`（L3 独占）、不改 `docs/API_SURFACE.txt`、不动 STATE / ROADMAP / BRANCHES。

## 验收

```text
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo clippy -p kanesumi-harness --all-targets
bash scripts/field/run_all.sh ~/.local/state/kanesumi/tp-a2c --only a2-sway
```

报告必须贴：修复前后 `a2-resize` / `a2-resize-after-drag` 的原始数字、`get_tree` 的
`rect` 与 `window_geometry`、新增单测名、截图路径。截图由调度者亲自看。
若三次仍无法定性，停手交报告，写清量测到了什么、卡在哪。
