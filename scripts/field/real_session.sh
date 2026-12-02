#!/bin/bash
# real_session.sh —— 真会话（GNOME / KDE）里一次跑完的实机清单，自动截图与落日志。
#
# 为什么要这一页：`run_all.sh` 只能在**无头**合成器里跑。真会话里没有可用的注入通道
# （GNOME/KDE Wayland 不给你合成器级指针注入，ydotool 要 root 的 uinput），所以「拖动 /
# 缩放 / 悬停 / 对话框挂在窗口上」这些只能由鼠标+键盘**按提示做一下**，脚本负责在正确时刻
# 自动截图、自动记账。用户全程不敲命令、不回传任何东西。
#
# 用法（在 GNOME 或 KDE 的**会话终端**里，整段粘贴一次）：
#   bash scripts/field/real_session.sh
#   # 应用不在 PATH 时：bash scripts/field/real_session.sh --app /path/to/kanesumi-gallery
#
# 产物：~/.local/state/kanesumi-field/<日期>-<桌面>/  ——  截图 + env.txt + steps.log + SUMMARY.txt
# 依据：docs/third_party/tasks/tp-a8-field-checklist.md §做什么 2、docs/third_party/reports/tp-a8.md。
set -uo pipefail

SELF=$(readlink -f "$0")
ROOT=$(cd "$(dirname "$SELF")/../.." && pwd)
APP=""

while [ $# -gt 0 ]; do
  case "$1" in
    --app) APP=$2; shift 2 ;;
    -h|--help) sed -n '2,20p' "$SELF" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "未知参数 $1" >&2; exit 2 ;;
  esac
done

[ -n "$APP" ] || APP=$(command -v kanesumi-gallery || true)
if [ -z "$APP" ] || [ ! -x "$APP" ]; then
  echo "找不到 kanesumi-gallery；用 --app 给出二进制路径（先 cargo build --release -p kanesumi-gallery）" >&2
  exit 2
fi
APP=$(readlink -f "$APP")

DE=${XDG_CURRENT_DESKTOP:-unknown}
TYPE=${XDG_SESSION_TYPE:-unknown}
STAMP=$(date +%Y%m%d-%H%M%S)
OUT="$HOME/.local/state/kanesumi-field/$STAMP-$DE"
mkdir -p "$OUT"
LOG="$OUT/steps.log"

say() { printf '%s\n' "$*" | tee -a "$LOG"; }
shot() { # name
  local f="$OUT/$1.png"
  case "$DE" in
    *GNOME*|*Unity*) gnome-screenshot -f "$f" 2>>"$LOG" || true ;;
    *KDE*|*Plasma*) spectacle -b -n -o "$f" 2>>"$LOG" || true ;;
    *) if command -v grim >/dev/null 2>&1; then grim "$f" 2>>"$LOG" || true; fi ;;
  esac
  if [ ! -s "$f" ]; then
    # 最后退路：X11 会话下的 ImageMagick import。
    command -v import >/dev/null 2>&1 && import -window root "$f" 2>>"$LOG" || true
  fi
  [ -s "$f" ] && say "截图 $f" || say "截图失败：$1（本桌面的截图命令不可用）"
}

run_gallery() { # seconds extra_env...
  local secs=$1; shift
  env KANESUMI_GALLERY_PAGE="${PAGE:-input}" "$@" "$APP" >>"$LOG" 2>&1 &
  GALLERY_PID=$!
  sleep "$secs"
  kill -9 "$GALLERY_PID" 2>/dev/null
  wait "$GALLERY_PID" 2>/dev/null
  GALLERY_PID=""
}

{
  echo "desktop=$DE"
  echo "session_type=$TYPE"
  echo "app=$APP"
  echo "date=$STAMP"
  command -v gnome-shell >/dev/null 2>&1 && gnome-shell --version 2>/dev/null
  command -v plasmashell >/dev/null 2>&1 && plasmashell --version 2>/dev/null
} > "$OUT/env.txt"

say "==== Kanesumi 真机验收 · $DE / $TYPE ===="
say "产物目录：$OUT"
say "接下来脚本每步会自己截图；提示里出现「请动手」时，在窗口上做一下即可，不需要回传任何东西。"

# ① 缺省外观（不设 KANESUMI_CSD）：服务端装饰时应该是「只有系统标题栏，没有第二个」。
say ""
say "① 缺省外观：窗口起来后 6 秒自动截图。"
run_gallery 6
shot 01-default-decorations

# ② 强制客户端自绘外框：看 CSD 与系统装饰有没有叠加成两条标题栏。
say ""
say "② 客户端自绘外框（KANESUMI_CSD=client）：6 秒后自动截图。"
run_gallery 6 KANESUMI_CSD=client
shot 02-client-side-decorations

# ③ 拖动 / 缩放：这 20 秒里请手动拖标题栏、再拖右下角缩放。
say ""
say "③ 【请动手】接下来 20 秒：先拖动标题栏，再拖右下角缩放。结束时自动截图。"
PAGE=input run_gallery 20 KANESUMI_CSD=client
shot 03-after-drag-resize

# ④ 剪贴板：先用 GTK4 探针把一段外部文本写进剪贴板，请你在文本框里 Ctrl+V 粘贴，
#    再 Ctrl+A、Ctrl+C 复制；脚本最后用一个独立 GTK4 客户端读回来。
say ""
say "④ 【请动手】接下来 25 秒："
say "   - 点窗口里的文本框，按 Ctrl+V（应粘贴出「GTK4真机会话文本」）"
say "   - 再按 Ctrl+A、Ctrl+C"
if [ -x "$ROOT/target/release/kanesumi-gallery" ] || command -v python3 >/dev/null; then
  python3 "$ROOT/scripts/field/gtk_probe.py" clipboard-set "GTK4真机会话文本" --hold 30 \
    --timeout 30 --log "$OUT/gtk-clipboard-set.log" >>"$LOG" 2>&1 &
  GTK_SET_PID=$!
  sleep 1.5
fi
PAGE=input run_gallery 25 KANESUMI_CSD=client
shot 04-clipboard-pasted
python3 "$ROOT/scripts/field/gtk_probe.py" clipboard-get --timeout 6 \
  --log "$OUT/gtk-clipboard-get.log" >>"$LOG" 2>&1 || true
kill -9 "${GTK_SET_PID:-0}" 2>/dev/null || true
if grep -q 'ok|GTK4真机会话文本' "$OUT/gtk-clipboard-get.log" 2>/dev/null; then
  say "剪贴板：GTK4 读回到「GTK4真机会话文本」——Gallery 的复制可信。"
else
  say "剪贴板：GTK4 没读回预期文本（见 gtk-clipboard-get.log），请对照 04 截图人工判断。"
fi

# ⑤ 主选区：提示选中文本框内容，脚本用 GTK4 客户端读主选区。
say ""
say "⑤ 【请动手】接下来 15 秒：在文本框里选中一段文字（拖选或 Ctrl+A），脚本随后读主选区。"
PAGE=input run_gallery 15 KANESUMI_CSD=client
python3 "$ROOT/scripts/field/gtk_probe.py" primary-get --timeout 6 \
  --log "$OUT/gtk-primary-get.log" >>"$LOG" 2>&1 || true
say "主选区读取结果见 $OUT/gtk-primary-get.log（GET|primary|ok|<文本> 表示可读）。"

# ⑥ 拖放互通：请从文件管理器拖一个文件到 Gallery 窗口里（uri-list 真机路径）。
say ""
say "⑥ 【请动手】接下来 20 秒：从文件管理器（Nautilus / Dolphin）拖一个文件到 Gallery 窗口里，"
say "   松开后窗口底部状态行应出现「拖入 text/uri-list: file:///…」。结束时自动截图。"
PAGE=input run_gallery 20 KANESUMI_CSD=client
shot 05-file-drop

# ⑦ portal 文件选择框：只在这个二进制存在时才试（需要另建 example）。
PORTAL_BIN="$ROOT/target/release/examples/portal"
if [ -x "$PORTAL_BIN" ]; then
  say ""
  say "⑦ portal 文件选择框：4 秒后自动截图；看到对话框后按 Esc 关闭即可。"
  "$PORTAL_BIN" open >>"$LOG" 2>&1 &
  PORTAL_PID=$!
  sleep 4
  shot 06-portal-file-chooser
  sleep 4
  kill -9 "$PORTAL_PID" 2>/dev/null
else
  say ""
  say "⑦ portal 文件选择框：未找到 $PORTAL_BIN（先 cargo build --release -p kanesumi-gallery --examples），本步跳过。"
fi

cat > "$OUT/SUMMARY.txt" <<EOF
Kanesumi 真机验收产物（$DE / $TYPE，$STAMP）

01-default-decorations.png      缺省外观（服务端装饰）：只应有一条系统标题栏。
02-client-side-decorations.png  KANESUMI_CSD=client：应看到 Kanesumi 自绘标题栏（− □ ✕），
                                且**没有**第二条系统标题栏叠在上面。
03-after-drag-resize.png        手动拖动 / 缩放之后：窗口位置与尺寸应真的变了，
                                标题栏与内容不脱节。
04-clipboard-pasted.png         剪贴板：文本框里应出现「GTK4真机会话文本」。
05-file-drop.png                拖放互通：从文件管理器拖文件进来后，底部状态行应显示
                                「拖入 text/uri-list: file:///…」。
06-portal-file-chooser.png      portal 文件选择框（若已构建示例）：对话框应**挂在窗口上**
                                （有父窗口），而不是孤立在屏幕中央。

对照结论写进 docs/third_party/reports/tp-a8.md 的「真会话回填」表。
EOF

say ""
say "完成。把 $OUT 交给维护者即可（不需要再跑任何命令）。"
exit 0
