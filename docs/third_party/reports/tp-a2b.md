# tp-a2b：自绘外框跟随分数缩放（2026-12-03）

> 分支 `tp/a2b`，自 `origin/main` `1514073`。任务书 `docs/third_party/tasks/tp-a2b-csd-fractional.md`。

## 1. 结论

有 `wp_viewporter` 且倍率非整数时，四块外框子表面按分数倍率出缓冲区（`set_buffer_scale(1)` +
`set_destination(逻辑尺寸)`）；外框各块边界吸附到设备像素网格，相邻边共用同一条边。无 viewporter
时仍退回整数 `set_buffer_scale`。1.5× 无头实测走分数路径，截图见 §3。

## 2. 验收命令与结果

| 命令（原样） | 退出码 | 汇总行 |
|---|---|---|
| `cargo test -p kanesumi-harness --lib -- --test-threads=1` | 0 | 288 passed / 1 ignored |
| `cargo clippy -p kanesumi-harness --all-targets` | 0 | 本次新增行无告警 |

新增单测 `strips_snap_to_device_pixels_at_fractional_scales`：1.25 / 1.5 / 1.75 / 2.0 下四块边界都落在
设备像素（`v × scale` 为整数），顶 / 底同 x 范围、左 / 右同 y 范围，且分别贴住内容区四边。

## 3. 实跑与截图

```text
size 1100x700
output set main 1100x700 scale 1.5
spawn …/kanesumi-gallery
→ 输出已修改：#0 main 物理 1650×1050 scale 1.500（整数通告 2）
→ harness 主表面：逻辑 957x571，scale 1.5，buffer 物理 1436x856
→ 外框子表面：scale 1.500，走 viewporter 分数倍率
```

截图（`~/.local/state/ether/tp-a2b-csd-2026-12-03/`）：

- `scale15.png`：1650×1050 全屏。
- `corner-zoom.png`：左上角 3× 最近邻放大，标题栏 / 内容交界无漏缝。
- `corner-br-zoom.png`：右下角 4× 放大，底边线与右边线连续。

## 4. 改动

| 文件 | 改动 |
|---|---|
| `kanesumi-harness/src/platform.rs` | `_viewporter` 改为可用的 `viewporter`（CSD 建目标尺寸用） |
| `kanesumi-harness/src/platform/csd.rs` | `ChromeStrip` 带分数 `scale` + `WpViewport`；物理尺寸按分数倍率；`strip_rects` 吸附设备像素；销毁顺序补 viewport |

无新增公共项。

## 5. 四态

- ✅ **实测通过**：1.5× 无头出图，日志确认走 viewporter；四档倍率的边界吸附单测。
- ⚠️ **只编译或没测**：1.25 / 1.75 只有纯函数断言，没有真合成器截图；倍率热切换（拖到另一块屏）
  没有实跑，只依赖 configure 后 `sync_chrome` 重建路径。
- ❌ **没做**：mutter / KWin 真机 1.5× 截图（本机在用的 Plasma 会话未碰；无头只覆盖 Ether 合成器）。
- 🚫 **已知限制**：`set_window_geometry` 按协议只能给整数，窗口几何与子表面目标尺寸在最外层
  取整点可能差不到 1 px。
