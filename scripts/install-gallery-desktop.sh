#!/usr/bin/env bash
# install-gallery-desktop.sh —— 给 Kanesumi Gallery 装 desktop 条目与应用图标（用户级，缺省 ~/.local/share）。
#
# 为什么要装：桌面按 app_id 找 `<app_id>.desktop` 取名字与图标。Gallery 的 app_id 是 `org.ether.gallery`，
# 之前没有条目，Ether 按名字末段「gallery」退而匹配到 KDE 的 Kirigami Gallery，标题栏显示成
# 「Kirigami Gallery」、图标也是别人的（2026-12-08 Ether 无头截图）。
# 图标即 README 的「矩隅」（assets/branding/kanesumi.svg，用户 2026-12-08 指定），不另存副本。
#
# 用法：scripts/install-gallery-desktop.sh [数据目录]      # 缺省 ${XDG_DATA_HOME:-~/.local/share}
#       scripts/install-gallery-desktop.sh --uninstall [数据目录]
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
uninstall=0
if [[ "${1:-}" == "--uninstall" ]]; then
  uninstall=1
  shift
fi
data="${1:-${XDG_DATA_HOME:-$HOME/.local/share}}"
app_id="org.ether.gallery"
desktop_dst="$data/applications/$app_id.desktop"
icon_dst="$data/icons/hicolor/scalable/apps/$app_id.svg"

if (( uninstall )); then
  rm -f "$desktop_dst" "$icon_dst"
  echo "已移除：$desktop_dst、$icon_dst"
else
  install -Dm644 "$root/kanesumi-gallery/packaging/$app_id.desktop" "$desktop_dst"
  install -Dm644 "$root/assets/branding/kanesumi.svg" "$icon_dst"
  echo "已安装：$desktop_dst"
  echo "已安装：$icon_dst"
fi

# 缓存刷新只是加速，失败不影响结果（KDE 与 Ether 都会直接扫目录）。
command -v update-desktop-database >/dev/null && update-desktop-database -q "$data/applications" 2>/dev/null || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t "$data/icons/hicolor" 2>/dev/null || true
command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true
