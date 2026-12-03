#!/bin/bash
# run_all.sh —— tp-a8 实机补验清单：把「代码已合、实机欠」的项一次跑到能判读。
#
# 用法：bash scripts/field/run_all.sh <持久输出目录> [--app <二进制>] [--only a2-sway,b1,b2]
#
# 每项一个函数、独立判定，结果逐行写 <输出目录>/results.tsv，末尾打印汇总表并给退出码
# （0 = 没有 ❌；⚠️ / skip 不算失败，逐条写明原因）。
#
# 纪律（与 tp-a7 同一条，见 docs/third_party/reports/tp-a7.md §1）：
# - 合成器一律**无头**起（sway `WLR_BACKENDS=headless`、KWin `--virtual`、weston 挂 Xvfb、
#   gnome-shell `--headless`）；不碰 DRM、不碰 seat、不向在用的 Plasma 会话注入任何东西。
# - 应用进程一律 `env -i`，只给本案例自己的 HOME / XDG_* / WAYLAND_DISPLAY。
# - 注入只用 `scripts/field/wl_inject.py`（zwlr_virtual_pointer / org_kde_kwin_fake_input），
#   只连本案例的 socket。**不许**用 ydotool：它走 uinput，会打到真实会话。
# - 应用二进制解析：`--app` > `$CARGO_TARGET_DIR/release/kanesumi-gallery` > `<仓根>/target/...`。
#
# 本机输出目录（报告里的 <OUT>）：~/.local/state/kanesumi/tp-a8/field
set -uo pipefail

SELF=$(readlink -f "$0")
ROOT=$(cd "$(dirname "$SELF")/../.." && pwd)
FIELD="$ROOT/scripts/field"
INJ="$FIELD/wl_inject.py"
GTK="$FIELD/gtk_probe.py"
SHOT="$ROOT/scripts/cross_de_shot.py"   # tp-a7 的截图后端，KWin / Xvfb 直接复用

OUTDIR=""
APP=""
ONLY="a2-sway,a2-kwin,a2-weston,a2-mutter,b1,b2"

export GDK_BACKEND=wayland
export GSK_RENDERER=cairo       # GTK4 探针窗口不需要 Vulkan；cairo 免掉 llvmpipe 的 Vk 告警

log() { printf '[field] %s\n' "$*"; }
need() { command -v "$1" >/dev/null 2>&1 || { log "缺少命令 $1"; return 1; }; }

# ── 结果登记 ────────────────────────────────────────────────────────────────
record() { # item compositor status detail
  printf '%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$4" >> "$OUTDIR/results.tsv"
  log "$1 [$2] $3 —— $4"
}

# ── 应用 / 案例目录 ─────────────────────────────────────────────────────────
seed_gallery_settings() { # dir w h
  mkdir -p "$1/.config/org.ether.gallery" "$1/.local/state"
  printf 'window.width = %s.0\nwindow.height = %s.0\n' "$2" "$3" \
    > "$1/.config/org.ether.gallery/settings.toml"
}

case_dir() { # name -> echo dir
  local d="$OUTDIR/cases/$1"
  rm -rf "$d"; mkdir -p "$d/compositor" "$d/shots" "$d/home" "$d/rt"
  chmod 700 "$d/rt"
  seed_gallery_settings "$d/home" 960 600
  printf '%s\n' "$d"
}

gallery_start() { # casedir wayland_display extra_env...
  local d=$1 wd=$2; shift 2
  env -i \
    PATH=/usr/local/bin:/usr/bin:/bin \
    HOME="$d/home" XDG_RUNTIME_DIR="$d/rt" \
    XDG_CONFIG_HOME="$d/home/.config" XDG_CONFIG_DIRS=/etc/xdg \
    XDG_STATE_HOME="$d/home/.local/state" \
    LANG=C.UTF-8 LC_ALL=C.UTF-8 \
    WAYLAND_DISPLAY="$wd" \
    KANESUMI_CSD=client \
    KANESUMI_GALLERY_PAGE="${GALLERY_PAGE:-input}" \
    RUST_LOG=warn \
    "$@" \
    setsid "$APP" >> "$d/app.log" 2>&1 &
  GALLERY_PID=$!
  disown "$GALLERY_PID" 2>/dev/null
}

gallery_stop() {
  if [ -n "${GALLERY_PID:-}" ]; then
    kill -9 "$GALLERY_PID" 2>/dev/null
    wait "$GALLERY_PID" 2>/dev/null
    GALLERY_PID=""
  fi
}

# ── sway：本清单的自动化主力 ───────────────────────────────────────────────
sway_start() { # casedir w h [conf_extra]
  local d=$1 w=${2:-1100} h=${3:-700}
  local extra=${4:-}
  cat > "$d/compositor/sway.conf" <<EOF
output HEADLESS-1 resolution ${w}x${h}
for_window [app_id="org.ether.gallery"] floating enable, resize set 960 600, move position 70 40
for_window [title="Kanesumi Field Probe*"] floating enable, resize set 320 150, move position 760 480
for_window [title="Kanesumi Field Probe (dnd)"] floating enable, resize set 520 260, move position 820 320
$extra
EOF
  env -i PATH=/usr/local/bin:/usr/bin:/bin HOME="$d/home" \
    XDG_RUNTIME_DIR="$d/rt" WLR_BACKENDS=headless WLR_RENDERER=pixman \
    WLR_LIBINPUT_NO_DEVICES=1 \
    setsid timeout 600 sway -c "$d/compositor/sway.conf" > "$d/compositor/sway.log" 2>&1 &
  SWAY_PID=$!
  disown "$SWAY_PID" 2>/dev/null
  local n=0
  while [ ! -S "$d/rt/wayland-1" ] && [ "$n" -lt 60 ]; do sleep 0.1; n=$((n + 1)); done
  [ -S "$d/rt/wayland-1" ] || return 1
  SWAY_RT="$d/rt"
  SWAY_WD=wayland-1
  SWAY_EXTENT="${w}x${h}"
  SWAYSOCK=$(ls "$d/rt"/sway-ipc.*.sock 2>/dev/null | head -1)
  export SWAYSOCK
  return 0
}

sway_stop() {
  [ -n "${SWAY_PID:-}" ] && kill -9 -"$SWAY_PID" 2>/dev/null
  SWAY_PID=""
}

# swaymsg 的 IPC 里拿窗口几何："x y w h"，找不到返回空。
win_geo() { # 找 gallery；先按 app_id，再退 title
  env -i PATH=/usr/bin:/bin XDG_RUNTIME_DIR="$SWAY_RT" SWAYSOCK="$SWAYSOCK" \
    swaymsg -t get_tree 2>/dev/null | python3 -c '
import json, sys
try:
    t = json.load(sys.stdin)
except Exception:
    sys.exit(0)
out = []
def walk(n):
    if n.get("app_id") == "org.ether.gallery" or "Kanesumi Gallery" in (n.get("name") or ""):
        out.append(n["rect"])
    for c in n.get("nodes", []) + n.get("floating_nodes", []):
        walk(c)
walk(t)
if out:
    r = out[0]
    print(r["x"], r["y"], r["width"], r["height"])
'
}

probe_geo() { # 找 GTK 探针窗口
  env -i PATH=/usr/bin:/bin XDG_RUNTIME_DIR="$SWAY_RT" SWAYSOCK="$SWAYSOCK" \
    swaymsg -t get_tree 2>/dev/null | python3 -c '
import json, sys
try:
    t = json.load(sys.stdin)
except Exception:
    sys.exit(0)
out = []
def walk(n):
    if "Kanesumi Field Probe" in (n.get("name") or ""):
        out.append(n["rect"])
    for c in n.get("nodes", []) + n.get("floating_nodes", []):
        walk(c)
walk(t)
if out:
    r = out[0]
    print(r["x"], r["y"], r["width"], r["height"])
'
}

inj() { python3 "$INJ" --socket "$SWAY_WD" --runtime-dir "$SWAY_RT" --extent "$SWAY_EXTENT" "$@" 2>>"$CASE/compositor/inject.log"; }

shot_sway() { env -i PATH=/usr/bin:/bin WAYLAND_DISPLAY="$SWAY_WD" XDG_RUNTIME_DIR="$SWAY_RT" \
  grim -o HEADLESS-1 "$1" 2>>"$CASE/compositor/shot.log"; }

# 剪贴板 / 主选区读取：直接问合成器（独立的 wl-clipboard 客户端）。
clip_get() { env -i PATH=/usr/bin:/bin WAYLAND_DISPLAY="$SWAY_WD" XDG_RUNTIME_DIR="$SWAY_RT" wl-paste 2>&1; }
primary_get() { env -i PATH=/usr/bin:/bin WAYLAND_DISPLAY="$SWAY_WD" XDG_RUNTIME_DIR="$SWAY_RT" wl-paste --primary 2>&1; }

# 无头 sway 在没有任何输入设备时 seat capabilities=0：没有键盘焦点，客户端收不到
# selection（GTK4 读剪贴板恒为空，实测）。挂一个常驻虚拟键盘把 seat 撑起来。
kbd_hold() { # secs
  setsid python3 "$INJ" --socket "$SWAY_WD" --runtime-dir "$SWAY_RT" --extent "$SWAY_EXTENT" hold "$1" \
    >/dev/null 2>&1 &
  KBD_PID=$!
  disown "$KBD_PID" 2>/dev/null
  sleep 0.8
}

kbd_stop() { [ -n "${KBD_PID:-}" ] && kill -9 "$KBD_PID" 2>/dev/null; KBD_PID=""; }

# 等 GTK 窗口映射出来（它有 1.2 s 的选择稳定期，窗口出现时机也不固定）。
wait_probe_geo() { # 最多 ~9 秒；成功时把几何写进 PGEO
  local i
  for i in $(seq 1 30); do
    PGEO=$(probe_geo)
    [ -n "$PGEO" ] && return 0
    sleep 0.3
  done
  PGEO=""
  return 1
}

# 轮询剪贴板直到出现期望文本（GTK 侧拿到 serial 后可能需要重试一次 set）。
wait_clip_text() { # needle [tries]
  local needle=$1 tries=${2:-15} i v
  for i in $(seq 1 "$tries"); do
    v=$(clip_get)
    case "$v" in *"$needle"*) CLIP_TEXT=$v; return 0 ;; esac
    sleep 0.4
  done
  CLIP_TEXT=$v
  return 1
}

# GTK4 参照应用：必须 env -i，只给它自己的 socket。
gtk() { # casedir args...
  local d=$1; shift
  env -i PATH=/usr/bin:/bin HOME="$d/home" XDG_RUNTIME_DIR="$d/rt" \
    WAYLAND_DISPLAY="$SWAY_WD" GSK_RENDERER=cairo \
    setsid python3 "$GTK" "$@" >> "$d/probe.log" 2>&1 &
  GTK_PID=$!
  disown "$GTK_PID" 2>/dev/null
}

gtk_stop() { [ -n "${GTK_PID:-}" ] && kill -9 "$GTK_PID" 2>/dev/null; GTK_PID=""; }

# gallery 文本框中心的**合成器全局坐标**。外框几何：边线 1、标题栏 28；
# 内容区里 Input 页文本框 = 内容原点 + (PAD 16, CTRL_Y0 166)，高 60。
# 这些常量来自 kanesumi-gallery/src/app.rs 与 client_chrome.rs，改动时会在这里对不上。
textbox_point() { # x y w h -> "px py"
  printf '%s %s\n' "$(($1 + 1 + 16 + 120))" "$(($2 + 28 + 166 + 30))"
}

# 图像差异比（0..1）：用 Pillow；不是「同为 PNG」就算过，而是真的比较了像素。
diff_ratio() { # a.png b.png
  python3 - "$1" "$2" <<'EOF' 2>/dev/null || echo 1.0
import sys
from PIL import Image, ImageChops
a = Image.open(sys.argv[1]).convert("RGB")
b = Image.open(sys.argv[2]).convert("RGB")
if a.size != b.size:
    print(1.0); sys.exit()
d = ImageChops.difference(a, b)
px = d.getdata()
changed = sum(1 for p in px if max(p) > 8)
print(round(changed / (a.size[0] * a.size[1]), 4))
EOF
}

# ── 项 1：a2 自绘外框 · 拖动 / 缩放（sway，真实注入）──────────────────────
item_a2_sway() {
  CASE=$(case_dir a2-sway); local d=$CASE
  sway_start "$d" 1100 700 || { record a2-csd sway fail "sway 无头未启动（见 compositor/sway.log）"; return; }
  gallery_start "$d" wayland-1; sleep 3.5
  local geo0; geo0=$(win_geo)
  if [ -z "$geo0" ]; then
    record a2-csd sway fail "gallery 未映射出窗口（app.log 见案例目录）"
    gallery_stop; sway_stop; return
  fi
  read -r gx gy gw gh <<<"$geo0"
  shot_sway "$d/shots/01-before-drag.png"

  # ① 拖标题栏：tp-a2d 整窗化后标题栏在窗口盒内（顶 + 14 是标题栏中部），
  # 右移 120、下移 80。
  inj drag $((gx + 150)) $((gy + 14)) $((gx + 270)) $((gy + 94)) >/dev/null 2>&1
  sleep 0.8
  local geo1; geo1=$(win_geo); read -r dx1 dy1 dw1 dh1 <<<"$geo1"
  shot_sway "$d/shots/02-after-drag.png"
  local drag_dx=$((dx1 - gx)) drag_dy=$((dy1 - gy))

  # ② 缩放单独测：**重启应用**取干净初态，避免上一步拖动留下的状态污染。
  gallery_stop; sleep 0.8
  gallery_start "$d" wayland-1; sleep 3.5
  local geo2; geo2=$(win_geo); read -r rx ry rw rh <<<"$geo2"
  # 缩放热区在框内 8 pt：右下角取 (右−3, 下−3)，仍是 +60/+40 的拖动。
  inj drag $((rx + rw - 3)) $((ry + rh - 3)) $((rx + rw + 57)) $((ry + rh + 37)) >/dev/null 2>&1
  sleep 1.0
  local geo3; geo3=$(win_geo); read -r ex ey ew eh <<<"$geo3"
  shot_sway "$d/shots/03-after-resize.png"
  local rz_dw=$((ew - rw)) rz_dh=$((eh - rh))

  # ③ 组合序列（先在标题栏上拖一次，再拖右下角）——实测会被上一步污染，单独登记。
  gallery_stop; sleep 0.8
  gallery_start "$d" wayland-1; sleep 3.5
  # 整窗化后标题栏在盒内：窗口移到 (70,40) 后，标题栏中部是 (220,54)。
  inj drag 220 54 340 134 >/dev/null 2>&1
  sleep 0.6
  env -i PATH=/usr/bin:/bin XDG_RUNTIME_DIR="$SWAY_RT" SWAYSOCK="$SWAYSOCK" \
    swaymsg '[app_id="org.ether.gallery"] move position 70 40' >/dev/null 2>&1
  sleep 0.4
  inj click 300 300 >/dev/null 2>&1
  sleep 0.3
  # 右下角热区在框内：960×600 的右下取 (1027,637)，拖 +60/+40。
  inj drag 1027 637 1087 677 >/dev/null 2>&1
  sleep 1.0
  local geo4; geo4=$(win_geo); read -r cx cy cw ch <<<"$geo4"
  shot_sway "$d/shots/04-resize-after-drag.png"

  printf 'drag: %s -> %s (dx=%s dy=%s)\nresize: %s -> %s (dw=%s dh=%s)\nresize_after_drag: %s\n' \
    "$geo0" "$geo1" "$drag_dx" "$drag_dy" "$geo2" "$geo3" "$rz_dw" "$rz_dh" "$geo4" \
    > "$d/geometry.txt"

  if [ "$drag_dx" -ge 110 ] && [ "$drag_dy" -ge 70 ]; then
    record a2-drag sway ok "标题栏拖动生效：($gx,$gy) → ($dx1,$dy1)"
  else
    record a2-drag sway fail "标题栏拖动无效果：($gx,$gy) → ($dx1,$dy1)"
  fi

  # 期望 960x600 → 1020x640；容差：宽 ≥ +50、高 ≥ +30。
  if [ "$rz_dw" -ge 50 ] && [ "$rz_dh" -ge 30 ]; then
    record a2-resize sway ok "右下角缩放生效：${rw}x${rh} → ${ew}x${eh}"
  else
    record a2-resize sway fail "右下角缩放异常：${rw}x${rh} → ${ew}x${eh}（期望 +60/+40）"
  fi

  # 组合序列：只登记事实，不替 L1 定性（参报告 §观察）。
  if [ "$cw" -lt 900 ] || [ "$ch" -lt 500 ]; then
    record a2-resize-after-drag sway fail "先拖标题栏再拖右下角会坍缩：960x600 → ${cw}x${ch}"
  elif [ $((cw - 960)) -ge 50 ] && [ $((ch - 600)) -ge 30 ]; then
    record a2-resize-after-drag sway ok "拖动后再缩放：${cw}x${ch}"
  else
    record a2-resize-after-drag sway warn "拖动后再缩放只到位一半：${cw}x${ch}（请求 +60/+40，实得 $((cw - 960))/$((ch - 600))）"
  fi

  gallery_stop; sway_stop
}

# ── 项 2：a2 自绘外框（weston，CSD 必走自绘；指针注入不可用）──────────────
item_a2_weston() {
  CASE=$(case_dir a2-weston); local d=$CASE
  need Xvfb || { record a2-csd weston skip "本机没有 Xvfb"; return; }
  need weston || { record a2-csd weston skip "本机没有 weston"; return; }
  Xvfb :93 -screen 0 1100x700x24 -nolisten tcp > "$d/compositor/xvfb.log" 2>&1 &
  XVFB_PID=$!
  disown "$XVFB_PID" 2>/dev/null
  sleep 1
  setsid env -i PATH=/usr/local/bin:/usr/bin:/bin HOME="$d/home" XDG_RUNTIME_DIR="$d/rt" \
    DISPLAY=:93 timeout 300 weston --backend=x11 --width=1100 --height=700 --scale=1 \
    --socket=wl-weston --idle-time=0 > "$d/compositor/weston.log" 2>&1 &
  local n=0
  while [ ! -S "$d/rt/wl-weston" ] && [ "$n" -lt 80 ]; do sleep 0.1; n=$((n + 1)); done
  if [ ! -S "$d/rt/wl-weston" ]; then
    record a2-csd weston skip "weston 未启动（见 compositor/weston.log）"
    kill -9 "$XVFB_PID" 2>/dev/null; return
  fi
  gallery_start "$d" wl-weston; sleep 4
  # 截图走 Xvfb 整屏抓图：weston x11 后端 + llvmpipe 下 weston-screenshooter 是全黑（tp-a7 §3.2）。
  timeout 20 python3 "$SHOT" pillow :93 "$d/shots/01-csd-weston.png" >> "$d/compositor/shot.log" 2>&1
  if [ -s "$d/shots/01-csd-weston.png" ]; then
    record a2-csd weston warn "CSD 已由客户端自绘（截图见 shots/01-csd-weston.png）；拖动 / 缩放无法自动注入（XTEST 到不了 weston，tp-a7 §3.2 已实测），留 MANUAL"
  else
    record a2-csd weston fail "截图失败（见 compositor/shot.log）"
  fi
  gallery_stop
  kill -9 "$XVFB_PID" 2>/dev/null
  for p in $(pgrep -f 'wl[-]weston' 2>/dev/null); do kill -9 "$p" 2>/dev/null; done
}

# ── 项 3：a2 自绘外框（KWin，fake_input 注入 + ScreenShot2）────────────────
item_a2_kwin_internal() {
  local d=$CASE
  need kwin_wayland || { record a2-csd kwin skip "本机没有 kwin_wayland"; return; }
  setsid env -i PATH=/usr/local/bin:/usr/bin:/bin HOME="$d/home" XDG_RUNTIME_DIR="$d/rt" \
    XDG_CONFIG_HOME="$d/home/.config" \
    ${DBUS_SESSION_BUS_ADDRESS:+DBUS_SESSION_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS} \
    timeout 180 kwin_wayland --virtual --width 1100 --height 700 --scale 1 \
    --socket wl-kwin --no-lockscreen > "$d/compositor/kwin.log" 2>&1 &
  local n=0
  while [ ! -S "$d/rt/wl-kwin" ] && [ "$n" -lt 100 ]; do sleep 0.1; n=$((n + 1)); done
  [ -S "$d/rt/wl-kwin" ] || { record a2-csd kwin skip "KWin --virtual 未启动（见 compositor/kwin.log）"; return; }
  gallery_start "$d" wl-kwin; sleep 4.5
  SWAY_RT="$d/rt"; SWAY_WD=wl-kwin; SWAY_EXTENT=1100x700   # 注入器只认这两个变量名
  shot_kwin "$d/shots/01-before-drag.png"
  # KWin 没有窗口几何查询通道：用 fake_input 绝对移动 + 按下拖标题栏，靠截图差异判定。
  inj drag 220 58 340 138 >/dev/null 2>&1
  sleep 1
  shot_kwin "$d/shots/02-after-drag.png"
  local ratio; ratio=$(diff_ratio "$d/shots/01-before-drag.png" "$d/shots/02-after-drag.png")
  if [ -s "$d/shots/01-before-drag.png" ] && [ -s "$d/shots/02-after-drag.png" ]; then
    if python3 -c "import sys; sys.exit(0 if $ratio > 0.01 else 1)"; then
      record a2-drag kwin warn "截图出现位移（差异 $ratio），但 KWin --virtual 无窗口几何通道；判定留 MANUAL"
    else
      record a2-drag kwin warn "截图未见位移（差异 $ratio）；fake_input 是否被授权无法确认（无 portal），留 MANUAL"
    fi
  else
    record a2-drag kwin skip "ScreenShot2 截图失败（见 compositor/shot.log）"
  fi
  gallery_stop
  for p in $(pgrep -f 'kwin[_]wayland.*wl[-]kwin' 2>/dev/null); do kill -9 "$p" 2>/dev/null; done
}

shot_kwin() { env -i PATH=/usr/bin:/bin XDG_RUNTIME_DIR="$SWAY_RT" \
  DBUS_SESSION_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS" \
  python3 "$SHOT" kwin "$1" >> "$CASE/compositor/shot.log" 2>&1; }

# ── 项 4：a2 自绘外框（mutter 无头：只证「能起、不崩」）────────────────────
item_a2_mutter_internal() {
  local d=$CASE
  need gnome-shell || { record a2-csd mutter skip "本机没有 gnome-shell"; return; }
  setsid env -i PATH=/usr/local/bin:/usr/bin:/bin HOME="$d/home" XDG_RUNTIME_DIR="$d/rt" \
    XDG_CONFIG_HOME="$d/home/.config" \
    ${DBUS_SESSION_BUS_ADDRESS:+DBUS_SESSION_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS} \
    timeout 120 gnome-shell --headless --virtual-monitor 1100x700 --no-x11 \
    > "$d/compositor/mutter.log" 2>&1 &
  local n=0
  while [ ! -S "$d/rt/wayland-0" ] && [ "$n" -lt 150 ]; do sleep 0.1; n=$((n + 1)); done
  [ -S "$d/rt/wayland-0" ] || { record a2-csd mutter skip "gnome-shell --headless 未启动（见 compositor/mutter.log）"; return; }
  gallery_start "$d" wayland-0; sleep 5
  if kill -0 "$GALLERY_PID" 2>/dev/null; then
    record a2-csd mutter warn "mutter 无头 / 嵌套模式下应用启动不崩；无无头截图通道（tp-a7 §3.4 三条理由），CSD 外观与拖动留 MANUAL"
  else
    record a2-csd mutter fail "应用在 mutter 无头下启动即退出（见 app.log）"
  fi
  gallery_stop
  for p in $(pgrep -f 'gnome[-]shell --headless' 2>/dev/null); do kill -9 "$p" 2>/dev/null; done
}

# ── 项 5：b1 剪贴板 / 主选区与 GTK4 双向 ─────────────────────────────────
item_b1() {
  CASE=$(case_dir b1); local d=$CASE
  sway_start "$d" 1100 700 || { record b1-clipboard sway fail "sway 无头未启动"; return; }
  gallery_start "$d" wayland-1; sleep 3.5
  kbd_hold 180
  local geo; geo=$(win_geo); read -r gx gy gw gh <<<"$geo"
  local tb_x tb_y; read -r tb_x tb_y <<<"$(textbox_point "$gx" "$gy")"

  # ① GTK4 写剪贴板（它要收到一次真实输入事件才有 serial，先点一下它的窗口）。
  gtk "$d" clipboard-set "GTK外部文本A" --hold 150 --timeout 90 --log "$d/probe-events.log"
  local external="" try
  for try in 1 2 3 4 5 6; do
    if wait_probe_geo; then
      read -r px py pw ph <<<"$PGEO"
      inj click $((px + 60)) $((py + 40))
    fi
    if wait_clip_text 'GTK外部文本A' 5; then
      external=$CLIP_TEXT
      break
    fi
    external=$CLIP_TEXT
  done
  printf '%s' "$external" | grep -q 'GTK外部文本A' \
    && record b1-gtk-to-system sway ok "GTK4 写剪贴板成功（wl-paste 读到）" \
    || record b1-gtk-to-system sway fail "GTK4 写剪贴板失败（wl-paste 读到：$external）"

  # ② Gallery → 主选区（第一次选中即写；此后再写会踩 harness 的 cancelled 缺陷，见 ④）。
  inj click "$tb_x" "$tb_y"; sleep 0.4
  inj key ctrl+a; sleep 0.9
  local prim_first; prim_first=$(primary_get)
  printf '%s' "$prim_first" | grep -q 'Kanesumi' \
    && record b1-primary-out sway ok "Gallery 选中 → 外部读到主选区：$prim_first" \
    || record b1-primary-out sway fail "Gallery 首次选中未写主选区（读到 [$prim_first]）"

  # ③ GTK4 → Gallery 粘贴。追加 Q 再复制：读回必须带 Q，才能证明剪贴板是 Gallery 写的。
  inj key ctrl+v; sleep 0.8
  inj type Q; sleep 0.3
  shot_sway "$d/shots/b1-paste-into-gallery.png"
  inj key ctrl+a; sleep 0.4
  inj key ctrl+c; sleep 0.8
  local roundtrip; roundtrip=$(clip_get)
  printf '%s' "$roundtrip" | grep -q 'GTK外部文本A.*Q' \
    && record b1-paste-into-gallery sway ok "GTK4 → Gallery 粘贴生效（读回 Gallery 复制的内容）：$roundtrip" \
    || record b1-paste-into-gallery sway fail "读回不是 Gallery 的粘贴结果：[$roundtrip]"

  # ④ 第二次写主选区：实测读回为空 —— harness 的 Cancelled 分支没有校验 source 身份，
  #    旧 source 的 cancelled 会清掉新 source 的文本（platform.rs 的 ZwpPrimarySelectionSourceV1
  #    Dispatch）。这里只登记事实与复现路径，不修（归 L1）。
  sleep 0.6
  local prim_second; prim_second=$(primary_get)
  if [ "$prim_second" = "$roundtrip" ]; then
    record b1-primary-second-write sway ok "第二次写主选区读回正常：$prim_second"
  else
    record b1-primary-second-write sway fail "第二次写主选区读回为空/不一致（clip=[$roundtrip] primary=[$prim_second]）；疑 harness Cancelled 未校验 source 身份"
  fi

  # ⑤ 外部写主选区 → Gallery 中键粘贴。
  gtk "$d" primary-set "外部主选区B" --hold 80 --timeout 60 --log "$d/probe-primary.log"
  # 先等探针自己 SET 成功再轮询：GTK 启动、连接 compositor、拿 serial 的耗时不固定，
  # 固定 5×0.8 s 常在这之前读回 Gallery 自己的源，会把正常路径误判成失败。
  # 参 reports/tp-a8b.md §6.2（2 过 / 5 败的抖动来自时序，不是产品回归）。
  local waited=0
  while (( waited < 60 )) && ! grep -q 'SET|primary|ok' "$d/probe-primary.log" 2>/dev/null; do
    sleep 0.5
    waited=$((waited + 1))
  done
  local prim_ext="" try2
  for try2 in 1 2 3 4 5 6 7 8 9 10; do
    if wait_probe_geo; then
      read -r px py pw ph <<<"$PGEO"
      inj click $((px + 60)) $((py + 40))
    fi
    prim_ext=$(primary_get)
    printf '%s' "$prim_ext" | grep -q '外部主选区B' && break
    sleep 1.0
  done
  inj click "$tb_x" "$tb_y"; sleep 1.8   # 取回键盘焦点：焦点回来时合成器才会重发主选区
  inj click "$tb_x" "$tb_y" --button middle; sleep 0.9
  inj key ctrl+a; sleep 0.4
  inj key ctrl+c; sleep 0.8
  local after_middle; after_middle=$(clip_get)
  local set_note="探针未 SET"
  grep -q 'SET|primary|ok' "$d/probe-primary.log" 2>/dev/null && set_note="探针已 SET"
  printf '%s' "$after_middle" | grep -q '外部主选区B' \
    && record b1-primary-into-gallery sway ok "外部主选区（$prim_ext）→ Gallery 中键粘贴，读回：$after_middle" \
    || record b1-primary-into-gallery sway fail "中键粘贴未读到外部主选区（$set_note；主选区当前 [$prim_ext]，读回 [$after_middle]）"

  [ -f "$d/probe-events.log" ] && cp "$d/probe-events.log" "$d/probe-notes.log"
  gtk_stop; kbd_stop; gallery_stop; sway_stop
}

# ── 项 6：b2 拖放与 GTK4 双向 ────────────────────────────────────────────
item_b2() {
  CASE=$(case_dir b2); local d=$CASE
  sway_start "$d" 1400 900 "for_window [app_id=\"org.ether.gallery\"] floating enable, resize set 800 500, move position 40 40" \
    || { record b2-dnd sway fail "sway 无头未启动"; return; }
  gallery_start "$d" wayland-1; sleep 3.5
  kbd_hold 120
  local geo; geo=$(win_geo); read -r gx gy gw gh <<<"$geo"
  local tb_x tb_y; read -r tb_x tb_y <<<"$(textbox_point "$gx" "$gy")"

  # GTK 探针（源 + 目标同窗）：源在左半、目标在右半。
  gtk "$d" dnd --uri "file:///tmp/kanesumi-field.txt" --text-value "GTK拖出文本" \
    --hold 90 --log "$d/probe-events.log"
  if ! wait_probe_geo; then
    record b2-dnd sway fail "GTK4 探针窗口未出现"
    gtk_stop; kbd_stop; gallery_stop; sway_stop; return
  fi
  read -r px py pw ph <<<"$PGEO"
  sleep 0.6
  # 目标区域取探针窗口右半（520 宽 → 右卡中心 x ≈ px+400）。
  local sink_x=$((px + 400)) sink_y=$((py + 110))
  local drop_x=$((gx + 200)) drop_y=$((gy + 400))
  shot_sway "$d/shots/01-before.png"

  # ① GTK4 → Gallery：从源卡拖到 Gallery 内容区。
  inj drag $((px + 60)) $((py + 110)) "$drop_x" "$drop_y" --hold 0.15 >/dev/null 2>&1
  sleep 1.0
  shot_sway "$d/shots/02-gtk-to-gallery.png"
  # 状态行文字机器读不出（没有 OCR），单独裁下整个 gallery 窗口给人和模型看。
  python3 - "$d/shots/02-gtk-to-gallery.png" "$d/shots/02-gallery-window.png" "$gx" "$gy" "$((gx + gw))" "$((gy + gh))" <<'EOF2' 2>/dev/null
import sys
from PIL import Image
src, out, x0, y0, x1, y1 = sys.argv[1], sys.argv[2], *map(int, sys.argv[3:7])
Image.open(src).crop((x0, y0, x1, y1)).save(out)
EOF2
  local r; r=$(diff_ratio "$d/shots/01-before.png" "$d/shots/02-gtk-to-gallery.png")
  if python3 -c "import sys; sys.exit(0 if $r > 0.001 else 1)"; then
    record b2-gtk-to-gallery sway warn "拖放后画面有变化（差异 $r）；Gallery 状态行文字「拖入 text/uri-list: …」需人眼确认（截图见 shots/02）"
  else
    record b2-gtk-to-gallery sway fail "拖放后画面无变化（差异 $r）"
  fi

  # ② Gallery → GTK4：从文本框拖出纯文本，落到探针右卡，探针把收到的数据写进日志。
  inj drag "$tb_x" "$tb_y" "$sink_x" "$sink_y" --hold 0.15 >/dev/null 2>&1
  sleep 1.2
  shot_sway "$d/shots/03-gallery-to-gtk.png"
  if grep -q 'DROP|' "$d/probe-events.log" 2>/dev/null; then
    record b2-gallery-to-gtk sway ok "Gallery 拖出文本被 GTK4 目标收到：$(grep -m1 'DROP|' "$d/probe-events.log" | cut -c1-100)"
  else
    record b2-gallery-to-gtk sway fail "GTK4 目标未收到任何 DROP（见 probe.log）"
  fi

  gtk_stop; kbd_stop; gallery_stop; sway_stop
}

# ── 调度 ────────────────────────────────────────────────────────────────────
run_one() {
  case "$1" in
    a2-sway) item_a2_sway ;;
    a2-weston) item_a2_weston ;;
    b1) item_b1 ;;
    b2) item_b2 ;;
    a2-kwin)
      CASE=$(case_dir a2-kwin)
      export CASE
      timeout 200 dbus-run-session -- "$SELF" --internal a2-kwin "$OUTDIR" "$APP" \
        </dev/null >> "$OUTDIR/run_all.log" 2>&1
      [ -n "${CASE:-}" ] && [ -f "$CASE/compositor/kwin.log" ] && true
      ;;
    a2-mutter)
      CASE=$(case_dir a2-mutter)
      export CASE
      timeout 160 dbus-run-session -- "$SELF" --internal a2-mutter "$OUTDIR" "$APP" \
        </dev/null >> "$OUTDIR/run_all.log" 2>&1
      ;;
    *) log "未知项 $1" ;;
  esac
}

summary() {
  local f="$OUTDIR/results.tsv"
  printf '\n===== 汇总 =====\n'
  printf '%-24s %-8s %-6s %s\n' 项 合成器 状态 说明
  while IFS=$'\t' read -r i c s t; do
    printf '%-24s %-8s %-6s %s\n' "$i" "$c" "$s" "$t"
  done < "$f"
  local bad; bad=$(awk -F'\t' '$3=="fail"' "$f" | wc -l)
  local warn; warn=$(awk -F'\t' '$3=="warn" || $3=="skip"' "$f" | wc -l)
  printf '\n❌ %s 项 / ⚠️ %s 项；产物目录 %s\n' "$bad" "$warn" "$OUTDIR"
  [ "$bad" -eq 0 ]
}

main() {
  OUTDIR=$(readlink -f "$OUTDIR")
  mkdir -p "$OUTDIR"
  : > "$OUTDIR/results.tsv"
  command -v python3 >/dev/null || { echo "需要 python3"; exit 2; }
  [ -x "$APP" ] || {
    echo "应用不存在：$APP" >&2
    echo "先构建：CARGO_TARGET_DIR=... cargo build --release -p kanesumi-gallery" >&2
    exit 2
  }
  log "输出目录 $OUTDIR"
  log "应用 $APP"
  local i
  for i in $(echo "$ONLY" | tr ',' ' '); do run_one "$i"; done
  summary
}

parse_args() {
  while [ $# -gt 0 ]; do
    case "$1" in
      --app) APP=$2; shift 2 ;;
      --only) ONLY=$2; shift 2 ;;
      -h|--help) sed -n '2,20p' "$SELF" | sed 's/^# \{0,1\}//'; exit 0 ;;
      *) if [ -z "$OUTDIR" ]; then OUTDIR=$1; else echo "未知参数 $1" >&2; exit 2; fi; shift ;;
    esac
  done
}

# 内层调用：dbus-run-session 里跑 KWin / mutter，拿到会话总线。
if [ "${1:-}" = "--internal" ]; then
  item=$2; OUTDIR=$3; APP=$4
  CASE=${CASE:?内部调用缺少 CASE}
  mkdir -p "$OUTDIR"
  case "$item" in
    a2-kwin) item_a2_kwin_internal ;;
    a2-mutter) item_a2_mutter_internal ;;
  esac
  exit 0
fi

parse_args "$@"
[ -n "$OUTDIR" ] || { sed -n '2,20p' "$SELF" | sed 's/^# \{0,1\}//'; exit 2; }
case "$OUTDIR" in /tmp/*|/var/tmp/*) echo "拒绝写 tmpfs：$OUTDIR（用持久路径）" >&2; exit 2 ;; esac
if [ -z "$APP" ]; then
  TARGET=${CARGO_TARGET_DIR:-$ROOT/target}
  APP=$TARGET/release/kanesumi-gallery
fi
APP=$(readlink -f "$APP" 2>/dev/null || echo "$APP")
main
