#!/bin/bash
# run.sh —— tp-c4 文字栅格化质量对拍（Kanesumi / GTK4 / Qt6）。
#
# 用法：bash scripts/field/raster_compare/run.sh <持久输出目录>
# 输出一律落在 <持久输出目录>（默认建议 ~/.local/state/kanesumi/tp-c4/<日期>），不写 /tmp。
#
# 纪律（与 tp-a7 / tp-a8 同一套，参 docs/third_party/reports/tp-a7.md §1）：
# - 合成器一律无头（sway `WLR_BACKENDS=headless`），不碰 DRM / seat，不向在用 Plasma 会话注入。
# - 应用进程 `env -i`，只给本案例自己的 HOME / XDG_* / WAYLAND_DISPLAY。
# - 1× 与 2× 各起一次同一个合成器；每个倍率下三方跑在同一个 sway 会话里。
#
# 依赖（本机已装，缺了就直接失败并说明，不装包）：
#   gcc / g++、gtk4 + pangocairo 开发文件、Qt6Widgets + fontconfig 开发文件、
#   sway、grim、python3 + numpy + Pillow、cargo（Kanesumi 参照程序的 path 依赖）。
set -euo pipefail

if [ $# -ne 1 ]; then
  echo "用法：bash scripts/field/raster_compare/run.sh <持久输出目录>" >&2
  exit 2
fi

mkdir -p "$1"
OUT=$(cd "$1" && pwd)
HERE=$(cd "$(dirname "$(readlink -f "$0")")" && pwd)
BIN="$OUT/build"
LOG="$OUT/logs"
SHOTS="$OUT/shots"
SETTINGS="$OUT/settings"

mkdir -p "$BIN" "$LOG" "$SHOTS" "$SETTINGS"
rm -f "$SHOTS"/*.png "$LOG"/*.log 2>/dev/null || true
rm -rf "$OUT/crops" "$OUT/compare" "$OUT/run" 2>/dev/null || true

need() { command -v "$1" >/dev/null 2>&1 || { echo "[c4] 缺少命令：$1" >&2; exit 2; }; }
for c in gcc g++ sway grim swaymsg python3 cargo; do need "$c"; done
pkg-config --exists gtk4 pangocairo || { echo "[c4] 缺 gtk4 / pangocairo 开发文件" >&2; exit 2; }
pkg-config --exists Qt6Widgets fontconfig || { echo "[c4] 缺 Qt6Widgets / fontconfig 开发文件" >&2; exit 2; }
python3 -c 'import numpy, PIL' 2>/dev/null || { echo "[c4] 缺 python3 numpy / Pillow" >&2; exit 2; }

# ── 版本与系统设置（一次性） ────────────────────────────────────────────────
{
  echo "date=$(date -Is)"
  echo "kernel=$(uname -sr)"
  echo "gtk4=$(pkg-config --modversion gtk4)"
  echo "pango=$(pkg-config --modversion pango)"
  echo "cairo=$(pkg-config --modversion cairo)"
  echo "freetype=$(pkg-config --modversion freetype2)"
  echo "fontconfig=$(pkg-config --modversion fontconfig)"
  echo "qt6widgets=$(pkg-config --modversion Qt6Widgets)"
  echo "sway=$(sway --version | head -1)"
  echo "grim=$(pacman -Q grim 2>/dev/null || echo unknown)"
  echo "rustc=$(rustc --version)"
  echo "python=$(python3 --version)"
} > "$SETTINGS/versions.txt" 2>&1

{
  echo "# fc-match -v 'Noto Sans CJK SC'"
  fc-match -v "Noto Sans CJK SC"
  echo
  echo "# fc-match -v 'Noto Sans'"
  fc-match -v "Noto Sans"
  echo
  echo "# fc-list | grep -i 'Noto Sans CJK SC'"
  fc-list | grep -i "Noto Sans CJK SC" | sort | head -20
} > "$SETTINGS/fontconfig.txt" 2>&1 || true

# ── 参照程序构建 ────────────────────────────────────────────────────────────
echo "[c4] 构建 GTK4 / Qt6 参照程序"
gcc -O2 "$HERE/gtk_ref.c" -o "$BIN/gtk_ref" $(pkg-config --cflags --libs gtk4 pangocairo)
g++ -std=c++17 -O2 -fPIC "$HERE/qt_ref.cpp" -o "$BIN/qt_ref" \
    $(pkg-config --cflags --libs Qt6Widgets fontconfig)

echo "[c4] 构建 Kanesumi 参照程序"
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
  export CARGO_TARGET_DIR="$OUT/cargo-target"
fi
export CARGO_INCREMENTAL=0
cargo build --release --manifest-path "$HERE/kanesumi_ref/Cargo.toml" \
  >> "$LOG/cargo-build.log" 2>&1
KREF="$CARGO_TARGET_DIR/release/raster-kanesumi-ref"
[ -x "$KREF" ] || { echo "[c4] Kanesumi 参照程序未产出：$KREF" >&2; exit 2; }

# ── 合成器 ──────────────────────────────────────────────────────────────────
W1=1000
H1=760

cleanup() {
  [ -n "${APP_PID:-}" ] && kill -9 "$APP_PID" 2>/dev/null || true
  [ -n "${SWAY_PID:-}" ] && kill -9 -"$SWAY_PID" 2>/dev/null || true
  [ -n "${SWAY_RT:-}" ] && rm -f "$SWAY_RT"/wayland-* "$SWAY_RT"/sway-ipc.* 2>/dev/null || true
}
trap cleanup EXIT

start_sway() { # scale
  local scale=$1
  local dir="$OUT/run/${scale}x"
  mkdir -p "$dir/home" "$dir/rt"
  chmod 700 "$dir/rt"
  local rw=$((W1 * scale)) rh=$((H1 * scale))
  cat > "$dir/sway.conf" <<EOF
output HEADLESS-1 resolution ${rw}x${rh}
output HEADLESS-1 scale ${scale}
default_border none
focus_follows_mouse no
for_window [title="raster-gtk"] fullscreen enable
for_window [title="raster-qt"] fullscreen enable
for_window [title="raster-kanesumi"] fullscreen enable
EOF
  env -i PATH=/usr/local/bin:/usr/bin:/bin HOME="$dir/home" \
    XDG_RUNTIME_DIR="$dir/rt" WLR_BACKENDS=headless WLR_RENDERER=pixman \
    WLR_LIBINPUT_NO_DEVICES=1 \
    setsid sway -c "$dir/sway.conf" > "$LOG/sway-${scale}x.log" 2>&1 &
  SWAY_PID=$!
  disown "$SWAY_PID" 2>/dev/null || true
  local n=0
  while [ ! -S "$dir/rt/wayland-1" ] && [ "$n" -lt 80 ]; do sleep 0.1; n=$((n + 1)); done
  if [ ! -S "$dir/rt/wayland-1" ]; then
    echo "[c4] sway 未起来（${scale}x），见 $LOG/sway-${scale}x.log" >&2
    exit 2
  fi
  SWAY_RT="$dir/rt"
  SWAY_WD=wayland-1
  SWAY_HOME="$dir/home"
  SWAYSOCK=$(ls "$SWAY_RT"/sway-ipc.*.sock 2>/dev/null | head -1)
  export SWAYSOCK
}

swaymsg_q() {
  env -i PATH=/usr/bin:/bin XDG_RUNTIME_DIR="$SWAY_RT" SWAYSOCK="$SWAYSOCK" \
    swaymsg -t get_tree 2>/dev/null
}

stop_sway() {
  [ -n "${SWAY_PID:-}" ] && kill -9 -"$SWAY_PID" 2>/dev/null || true
  SWAY_PID=""
  sleep 0.3
}

app_env() { # cmd...
  env -i \
    PATH=/usr/local/bin:/usr/bin:/bin \
    HOME="$SWAY_HOME" XDG_RUNTIME_DIR="$SWAY_RT" \
    XDG_CONFIG_HOME="$SWAY_HOME/.config" XDG_CONFIG_DIRS=/etc/xdg \
    XDG_DATA_HOME="$SWAY_HOME/.local/share" XDG_DATA_DIRS=/usr/local/share:/usr/share \
    XDG_STATE_HOME="$SWAY_HOME/.local/state" \
    LANG=C.UTF-8 LC_ALL=C.UTF-8 \
    WAYLAND_DISPLAY="$SWAY_WD" \
    "$@"
}

wait_window() { # title
  local title=$1 i
  for i in $(seq 1 60); do
    if swaymsg_q | grep -q "\"name\": \"$title\""; then return 0; fi
    sleep 0.15
  done
  echo "[c4] 窗口未出现：$title" >&2
  return 1
}

shoot_case() { # scale shotname window title cmd...
  local scale=$1 shot=$2 title=$3
  shift 3
  echo "[c4] ${scale}x · ${shot}"
  app_env "$@" > "$LOG/${shot}-${scale}x.log" 2>&1 &
  APP_PID=$!
  disown "$APP_PID" 2>/dev/null || true
  wait_window "$title"
  # 规则已经 fullscreen；显式再请求一次，避免窗口先映射后规则没命中。
  env -i PATH=/usr/bin:/bin XDG_RUNTIME_DIR="$SWAY_RT" SWAYSOCK="$SWAYSOCK" \
    swaymsg fullscreen enable >/dev/null 2>&1 || true
  sleep 1.5
  env -i PATH=/usr/bin:/bin WAYLAND_DISPLAY="$SWAY_WD" XDG_RUNTIME_DIR="$SWAY_RT" \
    grim -o HEADLESS-1 "$SHOTS/${shot}-${scale}x.png" 2>> "$LOG/grim.log"
  kill -9 "$APP_PID" 2>/dev/null || true
  wait "$APP_PID" 2>/dev/null || true
  APP_PID=""
  sleep 0.3
}

shoot_one() { # scale name cmd...
  local scale=$1 name=$2
  shift 2
  shoot_case "$scale" "$name" "raster-$name" "$@"
}

capture_settings() { # scale
  local scale=$1 dir="$SETTINGS/${scale}x"
  mkdir -p "$dir"
  app_env env GDK_BACKEND=wayland GSK_RENDERER=cairo \
    "$BIN/gtk_ref" --settings > "$dir/gtk.txt" 2>&1 || true
  app_env env QT_QPA_PLATFORM=wayland \
    "$BIN/qt_ref" --settings > "$dir/qt.txt" 2>&1 || true
  app_env env KANESUMI_RENDERER=cpu \
    "$KREF" --settings > "$dir/kanesumi.txt" 2>&1 || true
  # 同一合成器会话里实际拿到的倍率（Qt 侧读 QScreen；GTK 侧由 gdk 后端确认）。
  env -i PATH=/usr/bin:/bin XDG_RUNTIME_DIR="$SWAY_RT" SWAYSOCK="$SWAYSOCK" \
    swaymsg -t get_outputs > "$dir/sway-outputs.json" 2>&1 || true
}

for scale in 1 2; do
  start_sway "$scale"
  capture_settings "$scale"
  shoot_one "$scale" gtk env GDK_BACKEND=wayland GSK_RENDERER=cairo "$BIN/gtk_ref"
  shoot_one "$scale" qt env QT_QPA_PLATFORM=wayland "$BIN/qt_ref"
  shoot_one "$scale" kanesumi env KANESUMI_RENDERER=cpu "$KREF"

  # 辅助对照（只在 1× 做）：把 fontconfig 的 hintstyle 强制成 hintnone，看
  # 「GTK/Qt 关掉 hinting 后能靠 Kanesumi 多近」。用来把差异归因到 hinting 还是
  # 覆盖率/gamma —— 用户要选的就是 hinting 开关，必须有这条对照数据。
  if [ "$scale" = 1 ]; then
    mkdir -p "$SWAY_HOME/.config/fontconfig"
    cat > "$SWAY_HOME/.config/fontconfig/fonts.conf" <<'EOF'
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
<fontconfig>
  <match target="pattern">
    <edit name="hintstyle" mode="assign"><const>hintnone</const></edit>
  </match>
</fontconfig>
EOF
    shoot_case 1 gtk-nohint raster-gtk env GDK_BACKEND=wayland GSK_RENDERER=cairo "$BIN/gtk_ref"
    shoot_case 1 qt-nohint raster-qt env QT_QPA_PLATFORM=wayland "$BIN/qt_ref"
    rm -f "$SWAY_HOME/.config/fontconfig/fonts.conf"
  fi
  if [ "$scale" = 2 ]; then
    # 已实测：无头 sway scale=2 时 harness 只按 scale=1 光栅（日志「scale 1」，截图
    # 2×2 块逐字节相同），合成器把 1× 缓冲放大 2×。产品侧修不修不属本书，故 2× 的
    # Kanesumi 数据改用**同一引擎的离屏快照**（`snapshot` 按 scale 光栅），屏幕图保留为
    # `kanesumi-screen-2x.png` 作为该缺陷的证据。
    mv "$SHOTS/kanesumi-2x.png" "$SHOTS/kanesumi-screen-2x.png" 2>/dev/null || true
    app_env "$KREF" --snapshot "$SHOTS/kanesumi-2x.png" 2 >> "$LOG/kanesumi-snap-2x.log" 2>&1
  fi
  stop_sway
done

# 1× 的离屏快照：用来核对「屏幕 1× 与快照同一墨量」（报告里的代理有效性证据）。
app_env "$KREF" --snapshot "$SHOTS/kanesumi-snap-1x.png" 1 >> "$LOG/kanesumi-snap-1x.log" 2>&1 || true

echo "[c4] 判读"
python3 "$HERE/analyze.py" "$OUT"
echo "[c4] 完成：$OUT"
