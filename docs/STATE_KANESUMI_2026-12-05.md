# Kanesumi 状态（2026-12-05）

> 上位：`docs/DEFAULT_ELEGANCE_PLAN.md`、`docs/elegance/GALLERY_GAP_2026-12-04.md`。
> 前一份：`STATE_KANESUMI_2026-12-03.md`。

## 一、今日完成（默认即优雅第一批五卡）

| 卡 | 分支 | 合入 | 内容 |
|---|---|---|---|
| dc-1 | `oc/dc-1` | `02cc1fa` | 关态开关滑块按 UWP 取 BaseMediumHigh，亮色下可见 |
| dc-2 | `oc/dc-2` | `625a7b5` | `MetroSelectorFlyout` 触发器 2 px 边框 + 四态底色 |
| dc-3 | `oc/dc-3` | `d956458` | 亮色 `background #FFFFFF` / `surface #F2F2F2` / `divider #CCCCCC` |
| dv-1 | `oc/dv-1` | `72da25a` | 641 / 1008 断点、`WidthClass`、`WidthStates`、`on_width_class` |
| dm-1 | `oc/dm-1` | `e99cd18` | `MetroFrame` 页面宿主、返回栈、五种导航转场 |
| dm-2 | `oc/dm-2` | `41598b4` | 导航指示条两段动画、ListView 首次入场；弹层机制核实 |
| de-a2 | `oc/de-a2` | `3b51e98` | 单行文字光学中线；单行控件统一高 32 |
| de-a3 | `oc/de-a3` | `5c7172d` | NavigationView：Auto 三档、ItemHeader/Separator、PaneSearch、Settings |
| de-a3b | `oc/de-a3b` | `3bf993e` | 两级子项、Compact 浮层、返回键、Symbol 图标 |
| dg-1 | `oc/dg-1` | `b5d8706` | Gallery V2 骨架：目录表 + NavigationView + MetroFrame |
| de-a2b | `oc/de-a2b` | `fe88102` | 12 个控件单行居中文字改走 `scene.label` + 静态闸门 |
| acrylic | `oc/acrylic` | `3b43b9c` | 真亚克力：饱和 / 亮度层 / 颗粒 + Gallery 背板两条路径 |
| dg-2 | `oc/dg-2` | 915fbb3 | 控件页范式 PageBuilder/ExampleBuilder + Button 样板 |
| dg-3a | `oc/dg-3a` | 1bf9e1e | 27 个迁移页、默认翻新外壳、4/5 钩子；行为测试待补 |

细则与偏离见各卡报告（`docs/elegance/reports/`）与 `GALLERY_GAP_2026-12-04.md` §十。

验证：每张卡单独跑过 `cargo test --workspace` 与 clippy；集成后重跑同样两项均通过
（`--test-threads=1`，target `~/kt/targets/integration1205`）。`API_SURFACE.txt` 已按集成分支重新生成。

## 二、边界与未收口

- Gallery 仍是旧即时模式 `App`，dc-1/2/3 的效果可在「控件」页看到；dv-1 / dm-1 目前只有独立示例
  （`width_states_demo` / `frame_demo`）。Gallery 重建是 dg-1~dg-5。
- dm-1 的转场只在支持 `ether_composition_v1` 的合成器（Ether）上可见；sway / weston 直接到终值。
- dm-1 的简化：返回不播旧页离场；转场打在 frame 节点（不是页根），理由见报告。
- dc-2 只覆盖 `MetroSelectorFlyout`；Gallery 手绘「菜单」触发器随 dg-3 退役。
- Gallery V2 已翻缺省（dg-3a）；`KANESUMI_GALLERY_LEGACY=1` 回旧 App。
  V2 侧栏真亚克力：合成器背板可用时实时模糊，否则客户端烘焙壁纸；旧 `gallery_acrylic`
  假亚克力只在旧外壳里，随 dg-3 退役。配方见 `docs/ACRYLIC_RECIPE.md`。
- de-a3 / de-a3b 的 NavigationView 尚未进 Gallery 页（dg-1 建骨架后补）；截图由
  `kanesumi-gallery/examples/nav_pane_demo.rs` 与 `tests/nav_hierarchy_snapshot.rs` 生成。
  Top 模式的 Settings / 搜索槽 / 子项浮层未做；箭头旋转过渡与返回键原字形登记 T83 / T82。

## 三、下一批

1. dg-3a 补行为测试（报告 §四）→ dg-3b 删旧代码；
2. ac-1 亚克力（`tasks/ac-1-acrylic-brush.md`）；vi-1 截图三处小问题可并行；
3. ic-1 Symbol 补画（4 批），de-ap2f、tb-1 与之并行；
4. dg-5 分批补页（基准 `winui2_gallery.tsv`：78 页 / 211 个示例），缺的库控件（GAP §五 dn-*）穿插。

0.2.0 之后：先做 Terminal，再服务 PezMax、Ncrust 等（Ether DECISIONS_2026-12-05 §5）。
