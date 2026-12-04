# WinUI 2 Gallery 对照取图（2026-12-04）

用途：`docs/elegance/GALLERY_GAP_2026-12-04.md` 的对照证据。

- 对照物：Windows 本机 `Microsoft.XAMLControlsGallery` 1.2.26.0（窗口标题「WinUI 2 Gallery」，SDK 2.8），
  深色、Windows 缩放 125%（AppliedDPI 120）。窗口 1440×945 物理像素 = 1152×756 逻辑像素。
- **视觉是 Version2（Win11 Fluent）资源**：只比结构、尺寸、间距；Win10 颜色 / 圆角 / 边框以 Windows SDK
  10.0.26100 `generic.xaml` / `themeresources.xaml` 为准。
- 换算：本目录图的像素 ÷ 1.25 = 逻辑像素；Kanesumi 2× 图的像素 ÷ 2。

## 复现

```powershell
# 首次：启动 Gallery、摆窗口、截首页
powershell -ExecutionPolicy Bypass -File winui2_gallery_capture.ps1 -out winui-home.png -launch
# 跳到某控件页再截（协议 winui2gallery:/item/<控件名>）
Start-Process 'winui2gallery:/item/Button'; Start-Sleep 4
powershell -ExecutionPolicy Bypass -File winui2_gallery_capture.ps1 -out winui-Button.png
```

脚本用 `CopyFromScreen` 截前台窗口区域，取图时窗口不要被遮挡。

## Kanesumi 侧

t14p Arch `~/.local/state/kanesumi/cmp-20261204/`：gallery-win10 工作树（含当天 codex 的未提交改动）
离屏渲染的 9 页亮色 2×，命令：

```bash
cd ~/kt/gallery-win10 && CARGO_TARGET_DIR=~/kt/targets/gallery-win10 \
KANESUMI_SNAPSHOT_DIR=~/.local/state/kanesumi/cmp-20261204 KANESUMI_SNAPSHOT_SCALES=2 \
KANESUMI_SNAPSHOT_THEMES=light KANESUMI_SNAPSHOT_SIZE=960x630 \
cargo run -q -p kanesumi-gallery --example offscreen_pages
```
