# tp-a2b：自绘外框跟随分数缩放

公共规矩见 `README.md`；分支与独占见 `BRANCHES.md`（L1 第 5 张，分支 `tp/a2b`）。Linux。不新增公共项。

## 为什么

ROADMAP M1 §1.4：主表面已走 `wp_fractional_scale_v1` + viewporter，但 CSD 四块子表面
（`kanesumi-harness/src/platform/csd.rs`）用整数 `buffer_scale` 上取整。150% 下外框按 2× 画再被合成器缩小，
边线发虚、与内容像素不对齐。

## 做什么

1. CSD 子表面与主表面用同一缩放：有 fractional-scale 时按分数倍率出缓冲区，经 viewporter 设目标尺寸；
   没有时保持整数 `buffer_scale`。
2. 外框几何（边宽、标题栏高、按钮位置）在分数倍率下取整到设备像素，保证与内容区边缘无缝、无一像素漏缝。
3. 倍率变化（拖到另一块屏）时外框与内容同帧更新。

## 允许改动

`kanesumi-harness/src/platform/csd.rs`、`kanesumi-harness/src/platform/chrome.rs`、`kanesumi-harness/src/client_chrome.rs`、
`kanesumi-harness/src/platform.rs`（仅缩放传递）。

## 验收

```text
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo clippy -p kanesumi-harness --all-targets
```

- 单测：1.25 / 1.5 / 1.75 / 2.0 下外框各段缓冲区尺寸与内容区拼接无缝（纯函数断言）。
- 截图：在支持分数缩放的合成器（KWin 或 sway 无头均可，`KANESUMI_CSD=client`）下 1.5× 出一张，
  放大到像素级看外框与内容交界，报告贴截图路径与裁切放大图。**调度者亲自看图。**
