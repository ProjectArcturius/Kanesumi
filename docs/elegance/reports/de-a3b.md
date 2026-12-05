# de-a3b · NavigationView 层级项、返回键与 Symbol 图标（交付）

上位：`docs/elegance/GALLERY_GAP_2026-12-04.md` §三 D3；任务书
`docs/elegance/tasks/de-a3b-navigation-hierarchy.md`。分支 `oc/de-a3b`。

## 一、做了什么

1. **两级子项**：`NavigationViewItem` 新增 `expanded: bool`（默认 false）与 `symbol`。
   子项只在「pane 展开 + 父项 expanded」时占行；缩进 **31**、行高 40；点父项只展开 / 收起，
   不改选中、不发动作。`with_children` / `with_expanded` 链式构造。
2. **路径语义**：`NavPath { top, child }`（只支持两级）与 `NavigationPathInvoked(NavPath)`。
   顶层项被点仍发 `NavigationItemInvoked(usize)`；子项被点只发新动作。选中仍存
   `selected: Option<Vec<usize>>`（`[top]` 或 `[top, child]`）。
3. **展开箭头**：12 px、距右缘 12；收起 `ChevronDown`、展开 `ChevronUp`（出处见下表）。
4. **指示条**：子项可见时画在子项行；子项选中而父项收起时回落到父项行（最近可见祖先）。
5. **Compact 子项浮层**：LeftCompact 图标栏下点父项，在父项右侧弹出 `MetroDropdownMenu`
   承载的子项浮层，点子项发路径动作并关浮层（点外 / Esc 由弹层框架关闭）。
6. **返回键**：`with_back_button(true)` 显示 40×40 返回键（排在汉堡键**上方**），
   `set_back_enabled(false)` = 禁用色 + 不命中；点击发 `NavigationBackRequested`。
7. **Symbol 图标**：`with_symbol(label, Symbol)` 走 `symbol.rs` 取图链，16 px；取不到回退文本 `icon`。
8. **键盘**：↑/↓ 跨层遍历可见项，→ 展开父项，← 子项回父项 / 父项收起，Enter / Space 激活。

## 二、数值出处

| 项 | 值 | 出处 |
|---|---|---|
| 每层缩进 | 31 | `NavigationViewItemBase.h:61` `c_itemIndentation`；`NavigationViewItem.cpp:845` |
| 项最小高 | 40 | `NavigationView_rs1_themeresources_v1.xaml:248` |
| 展开箭头字形 / 字号 | `E70D` / 12 | 同文件 L286–287 |
| 箭头角度 | 收起 0°、展开 180° | 同文件 L654 / L660（动画 L568–574，未做，见 T83） |
| 箭头距右缘 | 12 | 同文件 `NavigationViewItemExpandChevronMargin` 语义（本实现取右缘 12） |
| 汉堡键 / 返回键 | 40×40 | 同文件 L240–241；`NavigationBackButton_rs1_themeresources_v1.xaml` |
| 返回键图标 / 字号 | `E72B` / 16 | `NavigationBackButton_rs1_themeresources_v1.xaml`（图标用 L0 ChevronLeft 代，见 T82） |
| 子项选中指示条归属 | 最近可见祖先 | `NavigationView.cpp` L2492 / L2514 |

## 三、取舍与偏离

- **点父项只展开**（任务书指定）：WinUI 默认 `SelectsOnInvoked=true` 会同时选中父项；
  Gallery 与多数应用需要「点父项只展开」，本书取只展开，选中留给子项。
- **返回键排在汉堡键上方**：WinUI 模板把两者放在同一 `ButtonHolderGrid` 叠放；48 宽图标栏里
  左右并排会溢出，任务书允许「左侧 / 上方」，取上方。返回键出现时汉堡键下移 40。
- **箭头旋转动画**未做：`Scene` 无旋转变换，改为两端状态切换（登记 T83）。
- **返回键图标**用 L0 `ChevronLeft` 代 `E72B`（登记 T82）。
- **展开箭头方向**按一手源 0° / 180°：收起朝下、展开朝上；与 tree_view 既有「右 / 下」不同。

## 四、新增测试

| 测试 | 钉住的契约 |
|---|---|
| `children_hidden_until_expanded` | 未展开不占行；展开后 y 依次 +40、x 缩进 31 |
| `click_parent_toggles_expand_not_selection` | 点父项只展开 / 收起，不改选中、不发动作 |
| `child_invoke_emits_path` | 第 2 个父项的第 1 个子项 → `NavigationPathInvoked`，不发 `NavigationItemInvoked` |
| `indicator_moves_to_parent_when_collapsed` | 子项选中：展开时指示条在子项行，收起后落父项行 |
| `compact_parent_opens_flyout` | 图标栏下点父项弹浮层，点子项发路径动作 |
| `back_button_emits_request` / `back_button_disabled_not_hit` | 可用发动作、禁用不命中；汉堡键下移 |
| `keyboard_right_expands_left_collapses` | → 展开、↓ 进子项、← 回父项、再 ← 收起 |
| `symbol_icon_resolves` | `with_symbol` 画出 16×16 图像图标 |
| gallery `nav_hierarchy_snapshot` | 两级 + 展开 + 选中子项，亮色 2× 出图 |

## 五、旧测试变动（断言未改）

- `access_items_include_children_when_pane_expanded` 的夹具父项补 `expanded: true`：
  子项现在由父项展开态控制（de-a3b 契约），不再随 pane 展开自动铺开；原断言不变。
- 其余既有测试通过；金样未动。

## 六、验收

```
cargo test -p kanesumi-controls --lib navigation_view -- --test-threads=1   ok（45 tests）
cargo test --workspace -- --test-threads=1                                  ok
cargo clippy --workspace --all-targets                                      0 error
cargo run -p kanesumi-element --example api_surface                         API_SURFACE.txt 已重生成
```

## 七、截图

`~/.local/state/kanesumi/de-a3b/nav-hierarchy-light-2x.png`（亮色 2×，900×600）。

内容：两级导航；父项「分类」展开；选中子项「按钮」（蓝色 3×16 指示条 + Subtle 底）；
父项右侧展开箭头朝上；`Symbol` 图标（Home / List / Setting）出图正常。已亲自看图确认。

## 八、四态

- ✅ 实测通过：上述测试、clippy、截图（看过）。
- ⚠️ 只是逻辑 / 离屏验证：Compact flyout 的点外关闭与真实指针路由未在 Wayland 会话手测。
- ❌ 没做：任意深度级联；箭头旋转过渡。
- 🚫 已知不做：Top 模式下的子项浮层 / 返回键（WinUI 走 overflow，另卡）。
