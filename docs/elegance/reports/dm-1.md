# dm-1 · MetroFrame 页面宿主与导航转场（交付）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §八 第 5 条。任务书 `tasks/dm-1-frame-navigation.md`。
分支 `oc/dm-1`。

## API（`kanesumi_controls::frame`，根导出）

```rust
pub trait PageFactory<K> {
    fn build(&mut self, key: &K, tree: &mut Tree, host: WidgetId) -> WidgetId;
    fn title(&self, key: &K) -> String { String::new() }   // a11y 页标题
}
pub struct MetroFrame<K> { … }   // Widget：单页宿主，页铺满
pub enum NavigationTransition { Entrance, DrillIn, Suppress, SlideFromRight, SlideFromLeft }
pub struct FrameNavigated { pub key_index: usize, pub back: bool }
pub fn navigate<K: Clone + PartialEq + 'static>(tree, frame, key: K, transition);
pub fn go_back<K: Clone + PartialEq + 'static>(tree, frame);
```

`MetroFrame` 方法：`current() -> Option<&K>`、`can_go_back()`、`back_stack() -> &[(K, NavigationTransition, f32)]`。
返回栈条目存 `(键, 进入该页时的转场, 离开时的滚动位置)`。页根或其第一个子节点是
`MetroScrollView` 时，返回自动恢复 `offset`。

`go_back` 需要 `::<K>`（键只存在于泛型里，无法从 `WidgetId` 反推）；`navigate` 由 `key` 推断。

## 转场映射

| `NavigationTransition` | 前进 | 返回 |
|---|---|---|
| `Entrance`（缺省） | `Transition::Entrance { stagger: false }` | 同左 |
| `DrillIn` | `Transition::DrillIn` | `Transition::Content` |
| `Suppress` | 无 | 无 |
| `SlideFromRight` | `PopIn { edge: Right }` | `PopIn { edge: Left }` |
| `SlideFromLeft` | `PopIn { edge: Left }` | `PopIn { edge: Right }` |

参数一律 `TransitionParams::for_transition`；Slide 只把 `offset` 改成页宽 1/8（临时值）。

## 简化与偏离（需调度者知悉）

1. **转场打在 frame 节点，不是每次新建的页根。** 任务书 §3 写「新页 `Transition::…`」，但转场库
   的中断接续依赖**同一个** `WidgetId` 的图层；页根每次 `clear_children` + 重建都会换 id，
   快速连点只能从 0 重播。frame 是稳定节点，改打 frame 后 §5 的「从当前呈现值接续」才成立
   （单测 `rapid_navigation_continues_from_current_visual` 验的是同一节点上的第二次动画）。
2. **返回时旧页立即移除、不播离场**（任务书 §4 已许可的简化）。
3. `MetroFrame::paint` 画一条**全透明**矩形：内容就绪门控以「节点是否产出绘制命令」为准，
   纯容器不画东西会永远停在门控里（页根本身也可能无绘制）。透明命令不改观感。
4. `AccessRole` 新增 `Page`，AT-SPI 映射为 `Role::Region`；`Tree` 新增公开 `emit_action`
   供框架在事件之外发 `FrameNavigated`。

## 测试

`cargo test -p kanesumi-controls --lib frame` → 20 passed（含 5 条新测）：

- `navigate_keeps_single_page_subtree`（10 次导航后只有一页、节点数恒定）
- `back_restores_previous_key_and_scroll`
- `entrance_plays_layer_transition`（`Animate` 命令在 frame 上；Suppress 无动画）
- `rapid_navigation_continues_from_current_visual`
- `can_go_back_false_on_first_page`

全量 / clippy / API 快照：

```
cargo test --workspace -- --test-threads=1      全部 ok，0 failed
cargo clippy --workspace --all-targets          EXIT=0
cargo run -q -p kanesumi-element --example api_surface > docs/API_SURFACE.txt
cargo test -p kanesumi-element --test api_surface   ok（+14 行）
```

## 示例与截图

`kanesumi-gallery/examples/frame_demo.rs`：三页互跳（按钮）+ Esc / Backspace 返回。
离屏快照 `~/.local/state/kanesumi/dm-1/frame.png`（2×，1280×840）已亲自看过，首屏渲染正常。

首屏用 `Suppress`：离屏快照器不合成图层表面，首屏若播 Entrance 会得空白图；真实会话里
第一页通常也不需要入场。**转场只在支持 `ether_composition_v1` 的合成器（Ether）上可见**；
sway / weston 按 `layers.rs` 的降级路径直接到终值。验证方法：在 Ether 会话运行
`cargo run -p kanesumi-gallery --example frame_demo`，点「下一页」看页面入场（DrillIn /
Slide 依次），Esc 返回。
