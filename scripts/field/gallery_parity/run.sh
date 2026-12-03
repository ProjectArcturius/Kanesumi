#!/usr/bin/env bash
# gallery_parity/run.sh —— tp-e1：在无头 sway 里逐个启动第三方参照 Gallery 并截图。
#
# 用法：bash scripts/field/gallery_parity/run.sh <持久输出目录>
#
# 为什么这么跑（承 tp-a7 §1 定型的跑法）：
# - 合成器一律**无头**起（sway WLR_BACKENDS=headless + pixman），不碰用户正在用的 Plasma 会话。
# - 每个应用进程 `env -i`，只给自己的 HOME / XDG_RUNTIME_DIR / WAYLAND_DISPLAY；
#   绝不继承 $WAYLAND_DISPLAY，否则截图会落进用户桌面。
# - 输出目录是持久路径（默认调用方传 ~/.local/state/kanesumi/tp-e1），重启不丢。
#
# 覆盖范围：
#   gtk4-demo            每个示例单独一次 `--run=<示例>`，一页一张图。
#   gtk4-widget-factory  三页 GtkStack，按页点头部切换后截图。
#   kirigami gallery     先用搜索框过滤到单个页面，再点进页面截图。
#   Qt6 Widgets / Quick Controls Gallery —— 本机没有预编译可执行文件，只写缺口说明，不算失败。
set -u

OUT=${1:?用法：bash scripts/field/gallery_parity/run.sh <持久输出目录> [--only <节>]}
ONLY=""
if [ "${2:-}" = "--only" ]; then ONLY=${3:-}; fi
# 未知 --only 必须报错：静默当成「什么都不跑」会让人以为门跑过且通过。
case "$ONLY" in
  ""|gtk4-demo|widget-factory|kirigami) ;;
  *) echo "未知 --only：$ONLY（可用：gtk4-demo / widget-factory / kirigami）" >&2; exit 2 ;;
esac
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)
INJ=$ROOT/scripts/field/wl_inject.py
LOG=$OUT/logs
mkdir -p "$OUT" "$LOG"
MANIFEST=$OUT/manifest.tsv
: > "$MANIFEST"
FAIL=0
NOTE=$OUT/not-covered.txt
: > "$NOTE"

SWAY_PID=""; APP_PID=""
SWAY_RT=""; SWAY_WD=""; SWAYSOCK=""; SWAY_W=0; SWAY_H=0

# ── 合成器 ───────────────────────────────────────────────────────────────────
sway_start() { # dir w h
  local d=$1 w=$2 h=$3 n=0
  rm -rf "$d/rt" "$d/home" "$d/comp"
  mkdir -p "$d/rt" "$d/home" "$d/comp"
  cat > "$d/comp/sway.conf" <<EOF
output HEADLESS-1 resolution ${w}x${h}
EOF
  env -i PATH=/usr/local/bin:/usr/bin:/bin HOME="$d/home" XDG_RUNTIME_DIR="$d/rt" \
    WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
    setsid timeout 3600 sway -c "$d/comp/sway.conf" > "$d/comp/sway.log" 2>&1 &
  SWAY_PID=$!
  while [ ! -S "$d/rt/wayland-1" ] && [ "$n" -lt 100 ]; do sleep 0.1; n=$((n + 1)); done
  [ -S "$d/rt/wayland-1" ] || return 1
  SWAY_RT=$d/rt; SWAY_WD=wayland-1; SWAY_W=$w; SWAY_H=$h
  SWAYSOCK=$(ls "$d/rt"/sway-ipc.*.sock 2>/dev/null | head -1)
}

sway_stop() {
  app_stop
  [ -n "$SWAY_PID" ] && kill -9 -"$SWAY_PID" 2>/dev/null
  SWAY_PID=""
  sleep 0.4
}

shot() { # png
  env -i PATH=/usr/bin:/bin WAYLAND_DISPLAY="$SWAY_WD" XDG_RUNTIME_DIR="$SWAY_RT" \
    grim "$1" 2>>"$LOG/grim.log"
}

inj() {
  python3 "$INJ" --socket "$SWAY_WD" --runtime-dir "$SWAY_RT" \
    --extent "${SWAY_W}x${SWAY_H}" "$@" >>"$LOG/inject.log" 2>&1
}

# ── 应用 ─────────────────────────────────────────────────────────────────────
app_start() { # dir cmd...
  local d=$1; shift
  env -i PATH=/usr/bin:/bin HOME="$d/home" XDG_RUNTIME_DIR="$d/rt" \
    WAYLAND_DISPLAY="$SWAY_WD" \
    GSK_RENDERER=cairo QT_QPA_PLATFORM=wayland QT_QUICK_BACKEND=software \
    setsid timeout 300 "$@" >>"$d/app.log" 2>&1 &
  APP_PID=$!
  local n=0
  while [ "$n" -lt 100 ]; do
    env -i PATH=/usr/bin:/bin XDG_RUNTIME_DIR="$SWAY_RT" SWAYSOCK="$SWAYSOCK" \
      swaymsg -t get_tree 2>/dev/null | grep -q '"app_id": "' && return 0
    sleep 0.1; n=$((n + 1))
  done
  return 1
}

app_stop() {
  [ -n "$APP_PID" ] && kill -9 -"$APP_PID" 2>/dev/null
  APP_PID=""
  sleep 0.4
}

record() { # gallery page png
  printf '%s\t%s\t%s\n' "$1" "$2" "$3" >> "$MANIFEST"
}

# ── gtk4-demo：每个示例一次进程 ──────────────────────────────────────────────
gal_gtk4_demo() {
  local d=$OUT/gtk4-demo pages i=0 total
  rm -rf "$d/shots"; mkdir -p "$d/shots"
  sway_start "$d" 1400 900 || { echo "gtk4-demo: sway 未启动" >> "$NOTE"; return 1; }

  env -i PATH=/usr/bin:/bin HOME="$d/home" XDG_RUNTIME_DIR="$d/rt" \
    WAYLAND_DISPLAY="$SWAY_WD" GSK_RENDERER=cairo \
    timeout 60 gtk4-demo --list > "$d/examples.txt" 2>>"$LOG/gtk4-demo-list.log"
  if [ ! -s "$d/examples.txt" ]; then
    echo "gtk4-demo: --list 无输出" >> "$NOTE"; sway_stop; return 1
  fi

  app_start "$d" gtk4-demo; sleep 3
  shot "$d/shots/_overview.png" || FAIL=1
  record gtk4-demo _overview "$d/shots/_overview.png"
  app_stop

  total=$(grep -c . "$d/examples.txt")
  while read -r name; do
    [ -n "$name" ] || continue
    i=$((i + 1))
    app_start "$d" gtk4-demo "--run=$name" || true
    sleep 2.2
    if shot "$d/shots/$name.png"; then
      record gtk4-demo "$name" "$d/shots/$name.png"
    else
      FAIL=1; echo "gtk4-demo: $name 截图失败" >> "$NOTE"
    fi
    app_stop
  done < "$d/examples.txt"
  echo "gtk4-demo: $i/$total 页" >> "$LOG/progress.log"
  sway_stop
}

# ── gtk4-widget-factory：三页 GtkStack ───────────────────────────────────────
gal_widget_factory() {
  local d=$OUT/gtk4-widget-factory pages=(1 2 3) p x
  rm -rf "$d/shots"; mkdir -p "$d/shots"
  sway_start "$d" 1800 1400 || { echo "gtk4-widget-factory: sway 未启动" >> "$NOTE"; return 1; }
  app_start "$d" gtk4-widget-factory || { echo "gtk4-widget-factory: 无窗口" >> "$NOTE"; sway_stop; return 1; }
  sleep 3
  for p in "${pages[@]}"; do
    if [ "$p" != 1 ]; then
      # 头部 GtkStackSwitcher：三格居中，1800 宽时各格约 168px，中心 x = 720 + 200*(p-1)
      x=$((720 + 200 * (p - 1)))
      inj click "$x" 51; sleep 1.5
    fi
    if shot "$d/shots/page$p.png"; then
      record gtk4-widget-factory "page$p" "$d/shots/page$p.png"
    else
      FAIL=1; echo "gtk4-widget-factory: page$p 截图失败" >> "$NOTE"
    fi
  done
  app_stop; sway_stop
}

# ── kirigami gallery：每页重开一次进程，避免上一页的抽屉 / 浮层残留 ──────
# 条目格式「搜索词:文件名:首张卡片中心 x,y」。
# 首屏是卡片墙（搜索框居中在 x≈640），过滤后点卡片进页；有的词命中两张卡片，
# 卡片墙两列时左卡中心 x≈449、右卡 x≈681（2026-12-03 1280×900 实拍量得）。
KIRI_PAGES=(
  "Badge:badge:547,230" "Buttons:buttons:547,230" "Chips:chips:547,230"
  "Selection Controls:selection_controls:547,230" "Drawers:drawers:547,230"
  "Dialogs:dialogs:547,230" "Overlay Sheets:overlay_sheets:547,230"
  "Progress Bar:progress_bar:547,230" "Slider:slider:547,230"
  "Tab Bar:tab_bar:449,215" "Navigation Tab Bar:navigation_tab_bar:547,230"
  "Text Field:text_field:547,230" "Form Layout:form_layout:547,230"
  "Cards Layout:cards_layout:547,230"
  "List View with Cards:list_view_with_cards:547,230"
  "Inline Messages:inline_messages:547,230"
  "Multiple Columns:multiple_columns:547,230" "Misc. Widgets:misc_widgets:547,230"
  "List View:list_view:681,215" "Non Scrollable Page:non_scrollable_page:547,230"
  "Action Tool Bar:action_tool_bar:547,230" "Colors:colors:547,230"
  "Color Sets:color_sets:547,230" "Metrics:metrics:547,230" "Layers:layers:547,230"
)

gal_kirigami() {
  local d=$OUT/kirigami entry needle file xy first=1
  rm -rf "$d/shots"; mkdir -p "$d/shots"
  sway_start "$d" 1280 900 || { echo "kirigami: sway 未启动" >> "$NOTE"; return 1; }

  for entry in "${KIRI_PAGES[@]}"; do
    needle=${entry%%:*}; rest=${entry#*:}; file=${rest%%:*}; xy=${rest##*:}
    app_start "$d" kirigami2gallery || { echo "kirigami: $needle 无窗口" >> "$NOTE"; continue; }
    sleep 7
    if [ "$first" = 1 ]; then
      shot "$d/shots/_overview.png" || FAIL=1
      record kirigami _overview "$d/shots/_overview.png"
      first=0
    fi
    inj click 640 96; inj type "$needle"; sleep 0.9
    inj click "${xy%,*}" "${xy#*,}"; sleep 2.2
    if shot "$d/shots/$file.png"; then
      record kirigami "$file" "$d/shots/$file.png"
    else
      FAIL=1; echo "kirigami: $needle 截图失败" >> "$NOTE"
    fi
    app_stop
  done
  sway_stop
}

# ── Qt6：本机只有 qt6-examples 的源码与文档，没有 Gallery 可执行文件 ─────────
check_qt() {
  local found=0 b
  for b in widgetgallery quickgallery quickcontrols2gallery; do
    command -v "$b" >/dev/null 2>&1 && found=1
  done
  [ "$found" = 1 ] && return 0
  cat >> "$NOTE" <<'EOT'
Qt6 Widgets Gallery / Quick Controls Gallery：本机 qt6-examples 只装了示例源码与文档
（/usr/share/doc/qt6/examples/...），没有预编译 Gallery 可执行文件，本脚本不装包、不编源码，
故 Qt 侧**未截图**。报告里 Qt 名称按 Qt 文档列，标为「文档推断」。
EOT
  return 0
}

# ── 主流程 ───────────────────────────────────────────────────────────────────
echo "== tp-e1 gallery parity → $OUT"
if [ -z "$ONLY" ] || [ "$ONLY" = gtk4-demo ]; then gal_gtk4_demo || FAIL=1; fi
if [ -z "$ONLY" ] || [ "$ONLY" = widget-factory ]; then gal_widget_factory || FAIL=1; fi
if [ -z "$ONLY" ] || [ "$ONLY" = kirigami ]; then gal_kirigami || FAIL=1; fi
check_qt

echo "== 截图清单 $MANIFEST"
cut -f1,2 "$MANIFEST" | sort | uniq -c | head -20
echo "== 未覆盖项 $NOTE"
[ -s "$NOTE" ] && cat "$NOTE"
[ "$FAIL" = 0 ] && echo "== 退出 0" || echo "== 有截图失败，退出 1"
exit "$FAIL"
