# tp-b5：触摸事件 API

公共规矩见 `README.md`；分支 `tp/b5`。L1 平台道（接在 tp-g1 之后）。依据：`LATER.md`「已裁定、待成书」。

## 为什么

外壳目前只处理指针 / 滚轮 / 键盘；Wayland 的 `wl_touch` 没接，触摸屏与触摸板的多指手势到不了元素树。
第三方应用在平板上只能拿到鼠标模拟事件，无法区分「点按」「长按」「拖动」。

## 做什么

1. 在 `kanesumi-harness/src/platform.rs` 注册 `wl_touch`，处理 down / up / motion / cancel / frame：
   以主表面坐标（a2d 后为整窗坐标）投给内容区，扣 `ChromeInsets` 后交给 `TreeHost`。
2. 在 `kanesumi-element` 的事件枚举中补触摸语义：`TouchDown { id, point }`、`TouchMove`、`TouchUp`、
   `TouchCancel`，并派生「点按 / 长按 / 拖动」三种高层语义（阈值用现有 interaction 配置，不拍新值）。
3. 与指针路径共用命中与焦点路由；触摸不产生悬停；长按不触发右键菜单，除非任务书另有说明。
4. 单测：down/up = 点按；超过长按阈值 = 长按；移动超过阈值 = 拖动；cancel 清状态；多指 id 不串。
5. 报告给出无头环境能测到哪一步；真实触摸屏未测就如实写。

## 不做什么

- 不实现捏合 / 旋转手势（可后补）。
- 不改指针 / 滚轮 / 键盘路径的行为。
- 不新增依赖。

## 允许改动

`kanesumi-harness/src/platform.rs`、`kanesumi-harness/src/platform/**`、`kanesumi-harness/src/tree_host.rs`、
`kanesumi-element/src/event.rs`、`kanesumi-element/src/interaction.rs`、`kanesumi-element/src/tree.rs`、
`docs/API_SURFACE.txt`、`docs/third_party/reports/tp-b5.md`。

## 验收

```text
cargo test -p kanesumi-element
cargo test -p kanesumi-harness --lib -- --test-threads=1
cargo run -p kanesumi-element --example api_surface
cargo clippy -p kanesumi-element -p kanesumi-harness --all-targets
```

报告 `docs/third_party/reports/tp-b5.md`：结论、命令原样 + 退出码、手势判定表、四态。本分支提交，不推送。
