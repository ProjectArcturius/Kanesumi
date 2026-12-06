# pf-3 · 模糊区域、增量重画与冷启动

上位：`docs/elegance/reports/perf-1206.md` §三-2/3/4。分支 `oc/pf-3`。**前置：pf-1 合入**（用它的闸门出改前 / 改后数字）。
用户裁定 2026-12-06：一律 release；需要强效优化。

## 做什么

1. **模糊只给侧栏**：Gallery 现在 `BackdropMaterial::new(.., None)`（`kanesumi-gallery/src/shell.rs` `take_layer_commands`），
   KWin 对整窗做模糊，且主表面背景整片透明。改为：
   - 背板区域 = NavigationView pane 的实际矩形（随 Auto 三档 / 展开收窄 / 窗口尺寸更新；区域没变不重发）；
   - 主表面声明 `wl_surface.set_opaque_region` = 不透明内容区（内容区背景不透明时），让合成器跳过其后的合成；
   - 只透明真正需要透出的 pane 区域，其余背景照常不透明。
   如需 harness 新 API（例如 `LayerCommand` 带区域、或主表面不透明区域声明），照 WinUI 命名加在 harness，Gallery 只调用。
2. **增量重画**：12-06 所有采样窗口 `dmg_pct` 都是 100%。用 pf-1 的 `hover` 段确认；若悬停仍整幅，查清是谁把损伤扩成整幅
   （候选：外框 `chrome_dirty`、背板 / 透明背景、`target_valid`、`present=copy`、元素树 damage 上报），修到悬停 `dmg_pct` 中位数 < 10%。
3. **冷启动**：release 首帧 55~60 ms（scene 24 / encode 16 / submit 15），第 2 帧 submit 11~12 ms。拆清每段的来源
   （图标光栅、字形、管线、首帧上传、交换链），能挪出首帧路径的挪走（预热放后台线程或延到首帧之后），目标首帧 total ≤ 16 ms。

## 禁止

- 不改视觉结果：改前改后各出一张同页 2x 截图，逐像素一致（亚克力区域在无头会话里以 fallback 纯色比）。
- 不改既有测试断言；不新增依赖；不关检查求绿。

## 验收

- `cargo test -p kanesumi-harness -- --test-threads=1`
- `cargo test -p kanesumi-gallery`
- `bash scripts/perf/gate.sh pf-3 --headless` 退出 0
- 报告 `docs/elegance/reports/pf-3.md`：三项各自的改前 / 改后数字（同一闸门、同一机器），截图对比结果
