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
| dg-3a | `oc/dg-3a` | 1bf9e1e | 27 个迁移页、默认翻新外壳、4/5 钩子 |
| dg-3a2 | `oc/dg-3a2` | 6f89e0c | 报告 §四 34 条行为测试在新外壳重写；4 处改写见 `reports/dg-3a2.md` |
| dg-3b | `oc/dg-3b` | 5c2c2e9 | 删旧 `App` / 旧外壳 / `LEGACY` 开关；编辑器补 Ctrl+C/X/V |
| vi-1 | `oc/vi-1` | 1fd6377 | 简繁混排根因、Expander 线形箭头、选项面板顶端对齐 |
| ac-1 | `oc/ac-1g` + `oc/ac-1k` | `d511b9d` | Ether behind 实时取样、KWin ext blur、HostBackdrop tint、Gallery 删壁纸烘焙；t14p 真机项待验 |

细则与偏离见各卡报告（`docs/elegance/reports/`）与 `GALLERY_GAP_2026-12-04.md` §十。

验证：每张卡单独跑过 `cargo test --workspace` 与 clippy；集成后重跑同样两项均通过
（`--test-threads=1`，target `~/kt/targets/integration1205`）。`API_SURFACE.txt` 已按集成分支重新生成。

## 二、边界与未收口

- Gallery 只剩元素树外壳 `GalleryV2`（dg-3b 删旧 `App`）；dc-1/2/3 的效果可在控件页看到。
  dv-1 / dm-1 的独立示例仍在（`width_states_demo` / `frame_demo`）。
- dm-1 的转场只在支持 `ether_composition_v1` 的合成器（Ether）上可见；sway / weston 直接到终值。
- dm-1 的简化：返回不播旧页离场；转场打在 frame 节点（不是页根），理由见报告。
- dc-2 只覆盖 `MetroSelectorFlyout`；Gallery 手绘「菜单」触发器随 dg-3 退役。
- 侧栏亚克力：Ether `behind` 或 KWin `ext_background_effect` 实时模糊窗口背后，客户端画 80% tint；
  能力不可用回 fallback 纯色。配方见 `docs/ACRYLIC_RECIPE.md`。in-app 亚克力与颗粒未做。
- **已知问题**：2026-12-05 真机全屏 Gallery 体感很差——12-06 复核主因是跑的 debug 构建
  （release 对 debug：新字形帧 3 ms 对 507 ms）；另修一处 frame 回调停顿。图层 CPU 回退与
  KWin 整窗模糊的 release 代价未测。见 `docs/elegance/reports/perf-1206.md`。
- 命令条在 Gallery 是页内条（T85）：浮层弹层会吞掉「点文本清选区」的那次点击。
- de-a3 / de-a3b 的 NavigationView 尚未进 Gallery 页（dg-1 建骨架后补）；截图由
  `kanesumi-gallery/examples/nav_pane_demo.rs` 与 `tests/nav_hierarchy_snapshot.rs` 生成。
  Top 模式的 Settings / 搜索槽 / 子项浮层未做；箭头旋转过渡与返回键原字形登记 T83 / T82。

## 三、下一批

1. **ac-1 真机性能（优先）**：12-06 已定位主因（debug 构建）并修 frame 回调停顿；剩余项见
   `reports/perf-1206.md` §三（图层 CPU 回退、整窗模糊区域、增量重画、冷启动、滚动驱动）；
   t14p 的 2× 重算、移动连拍、锁屏、Settings 左窗格随后；in-app 亚克力另拆卡；
2. ic-1 Symbol 补画（4 批），de-ap2f、tb-1 与之并行；
3. dg-5 分批补页（基准 `winui2_gallery.tsv`：78 页 / 211 个示例），缺的库控件（GAP §五 dn-*）穿插。

0.2.0 之后：先做 Terminal，再服务 PezMax、Ncrust 等（Ether DECISIONS_2026-12-05 §5）。
