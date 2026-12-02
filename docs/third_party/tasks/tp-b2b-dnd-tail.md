# tp-b2b：拖放收尾（拖动图标、ask、浮层目标）

公共规矩见 `README.md`；分支与独占见 `BRANCHES.md`（L1 第 3 张，分支 `tp/b2b`）。Linux。**可能新增公共项。**
依赖 tp-b1b（uri-list 解析复用）。

## 为什么

`reports/tp-b2.md` §未做：拖动时没有跟手的小图（`start_drag` 传 `None`），用户看不出在拖什么；
`ask` 动作没实现（按住修饰键拖到文件管理器时应弹「复制 / 移动」）；浮层 / 子弹层收不到拖入。

## 做什么

1. **拖动图标**：`start_drag` 带一个图标子表面。内容由应用提供（元素树里给一个小场景或图元，大小上限登记临时值），
   未提供时用缺省：一块带强调色描边的小矩形 + 首个文本项的前若干字。CPU 光栅即可，与 CSD 子表面同法。
2. **ask**：源端支持 `Ask`，目标端选择 `Ask` 时把决定交给应用（新事件或现有 Drop 事件加字段，`#[non_exhaustive]`）。
3. **浮层目标**：layer / floating 表面收到 `enter` 时按表面分流到对应元素树，不再忽略。
4. 拖入优先请求 `text/uri-list`，用 tp-b1b 的解析结果。

## 允许改动

`kanesumi-harness/src/platform.rs`（拖放部分）、`kanesumi-harness/src/platform/popups.rs`、`kanesumi-harness/src/tree_host.rs`；
`kanesumi-element`（拖放事件）；`kanesumi-gallery/src/app.rs`（演示）。

## 验收

```text
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo test -p kanesumi-element --lib
cargo test -p kanesumi-element --test api_surface
cargo clippy -p kanesumi-harness -p kanesumi-element --all-targets
```

- 无头实跑：Gallery 应用内拖放时截一张拖动中的图（图标可见）；`WAYLAND_DEBUG=1` 摘录里能看到 `start_drag` 带 icon 表面。
- 与外部文件管理器互拖归 tp-a8（L3），本书不做。
