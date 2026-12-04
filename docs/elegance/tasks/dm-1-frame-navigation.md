# dm-1 · MetroFrame：页面宿主 + 导航转场（Frame / NavigationTransitionInfo 对应物）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §八「完整性判据」第 5 条。分支 `oc/dm-1`。可立即派。
dg-1 改为依赖本卡（用 `MetroFrame`，不在 Gallery 里自写 frame.rs）。

## 现状

转场库 `kanesumi-element/src/transitions.rs`（Entrance / Content / DrillIn / DrillOut / Reposition / PopIn / PopOut，图层驱动、
动画期间不重画）已实现，但除 `kanesumi-gallery/examples/transition_demo.rs` 外**零调用**。没有框架级的页面宿主：
每个应用自己切页、切页瞬间跳变。WinUI 的 `Frame.Navigate(type, param, NavigationTransitionInfo)` 自带入场转场与返回栈。

## 要做的事（`kanesumi-controls/src/frame.rs`，新文件）

1. `MetroFrame`：容器 Widget，只有一个子页。由应用提供页工厂：
   ```rust
   pub trait PageFactory<K> { fn build(&mut self, key: &K, tree: &mut Tree, host: WidgetId) -> WidgetId; }
   ```
   API：`navigate(tree, frame_id, key: K, transition: NavigationTransition)`、`go_back(tree, frame_id)`、
   `can_go_back()`、`back_stack() -> &[K]`、`current() -> Option<&K>`。返回栈存 `(K, NavigationTransition, 滚动位置)`。
2. 按需建页：`navigate` 时 `Tree::clear_children(host)` 再用工厂建新页（`tree.rs` L1064 `insert` / L1190 `clear_children`），
   **不预建、不缓存旧页子树**。若新页根下第一层是 `MetroScrollView`，返回时恢复其滚动位置。
3. `NavigationTransition`（照 WinUI 名字）：
   | 变体 | WinUI | 行为 |
   |---|---|---|
   | `Entrance`（缺省） | `EntranceNavigationTransitionInfo` | 新页 `Transition::Entrance { stagger: false }` |
   | `DrillIn` | `DrillInNavigationTransitionInfo` | 新页 `Transition::DrillIn` |
   | `Suppress` | `SuppressNavigationTransitionInfo` | 无动画 |
   | `SlideFromRight` / `SlideFromLeft` | `SlideNavigationTransitionInfo` | 新页 `Transition::PopIn { edge }`，位移改为页宽的 1/8（WinUI 实测量级，登记临时值） |
   参数一律 `TransitionParams::for_transition`（`docs/ANIMATION_SPEC.md` §Ⅴ「转场缺省值」），**不自定时长曲线**。
4. 返回：新页播放「该条目前进时所用转场」的同类入场（`DrillIn` 条目返回时用 `Transition::Content`，Slide 方向取反）；
   旧页立即移除、不播离场。这是简化：WinUI 返回时旧页有离场动画，Kanesumi 图层模型下保留旧页子树代价大，报告写明。
5. 快速连点：转场未完时再导航，新转场从当前呈现值接续（转场库已支持中断接续），树里始终只有一个页。
6. 动作：`FrameNavigated { key_index, back: bool }`（供应用同步 NavigationView 选中项与返回键可用态）。
7. a11y：页根节点 `AccessInfo` role = 页面、name = 应用给的页标题（工厂返回时设置）。

## 测试（新增，放 `tree_tests`）

- `navigate_keeps_single_page_subtree`：连续导航 10 次后宿主下只有 1 个子树（数节点）。
- `back_restores_previous_key_and_scroll`。
- `entrance_plays_layer_transition`：导航后测试驱动里能看到对新页根的 Entrance 图层命令；`Suppress` 时没有。
- `rapid_navigation_continues_from_current_visual`。
- `can_go_back_false_on_first_page`。

## 验收（原样执行，exit 0）

```bash
export CARGO_TARGET_DIR=~/kt/targets/dm-1 CARGO_INCREMENTAL=0
cargo test -p kanesumi-controls --lib frame -- --test-threads=1
cargo test --workspace -- --test-threads=1
cargo clippy --workspace --all-targets
cargo run -q -p kanesumi-element --example api_surface > docs/API_SURFACE.txt && cargo test -p kanesumi-element --test api_surface
```

示例 `kanesumi-gallery/examples/frame_demo.rs`：三页互跳 + 返回。在 Ether 合成器不可用的 sway 上，图层动画按协议降级为
「直接到终值」（`layers.rs` 注释）——报告注明本卡的动画只在支持 `ether_composition_v1` 的合成器上可见，并说明怎么验。

## 禁止

- 不新增动画原语、不改 `kanesumi-anim` 与转场参数常量；不改 Gallery（dg-1 的事）；不新增依赖；不推送。

## 交件

`docs/elegance/reports/dm-1.md`：API、转场映射表、简化说明、测试汇总行。
