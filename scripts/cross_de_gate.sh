#!/bin/bash
# cross_de_gate.sh —— tp-a7 跨桌面验收门：合成器 × 渲染路径 × 倍率的截图与帧耗时。
#
# 设计要点（为什么这么做，见 docs/third_party/reports/tp-a7.md）：
# - 每个合成器都在**无头**模式里跑（sway `WLR_BACKENDS=headless`、KWin `--virtual`、
#   weston x11 后端挂在 Xvfb 上、gnome-shell `--headless`）。不碰 DRM、不碰 seat、
#   不碰在用会话；应用进程一律 `env -i`，只给本案例自己的 HOME / XDG_* / WAYLAND_DISPLAY
#   —— 否则会继承在用 Plasma 会话的 WAYLAND_DISPLAY 与 D-Bus，把窗口开进用户桌面。
# - 剧本每步各起一次应用，用 gallery 既有实拍钩子（`KANESUMI_GALLERY_THEME` /
#   `KANESUMI_DEMO_STATE` / `KANESUMI_GALLERY_WINDOW`）落到目标状态。
# - 「悬停关闭键」在**四个无头跑法里都做不到**，一律登记 skipped 并逐条写原因：本机没有
#   可用且不需要 root 的指针注入口（weston x11 后端收不到 XTEST、swaymsg seat cursor 到不了
#   客户端、KWin --virtual 与 gnome-shell --headless 无注入口）。真会话步骤见报告 §3.4。
# - 帧负载（滚动长列表）由 gallery 的 `KANESUMI_GALLERY_DRIVE=scroll` 自行注入同一串滚轮
#   事件，四个合成器输入源一致，p95 才可比。
#
# 用法：bash scripts/cross_de_gate.sh <输出目录> [--app <二进制>] [--only a,b]
#         [--renderers gpu,cpu] [--scales 1,2] [--no-shots] [--no-perf] [--perf-secs N]
#
# 应用二进制的解析顺序：`--app` > `$CARGO_TARGET_DIR/release/kanesumi-gallery` >
# `<仓根>/target/release/kanesumi-gallery`。**用独立 target 时必须 `export CARGO_TARGET_DIR=…`
# 或给 `--app`**，否则会以「应用不存在」退出 2（本仓各道都用独立 target，这是最常见的跑错）。
set -uo pipefail

SELF=$(readlink -f "$0")
ROOT=$(cd "$(dirname "$SELF")/.." && pwd)
SHOT_HELPER="$ROOT/scripts/cross_de_shot.py"

OUTDIR=""
APP=""
ONLY="sway,weston,kwin,mutter"
RENDERERS="gpu,cpu"
SCALES="1,2"
DO_SHOTS=1
DO_PERF=1
PERF_SECS=12
PHYS_W1=1100
PHYS_H1=700

usage() { sed -n '/^# 设计要点/,/^set -uo pipefail/p' "$SELF" | grep '^#' | sed 's/^# \{0,1\}//'; }
log() { printf '[gate] %s\n' "$*"; }
need() { command -v "$1" >/dev/null 2>&1 || { log "缺少命令 $1（本书不再装系统包）"; return 1; }; }
phys_w() { if [ "$1" = "2" ]; then echo $((PHYS_W1 * 2)); else echo "$PHYS_W1"; fi; }
phys_h() { if [ "$1" = "2" ]; then echo $((PHYS_H1 * 2)); else echo "$PHYS_H1"; fi; }
mf() { printf '%s\n' "$1" >> "$OUTDIR/manifest.jsonl"; }

# ── 案例环境 ────────────────────────────────────────────────────────────────
case_init() { # $1=casedir $2=scale
  CASEDIR=$1
  SCALE=$2
  rm -rf "$CASEDIR"
  mkdir -p "$CASEDIR/home" "$CASEDIR/rt" "$CASEDIR/tmp" "$CASEDIR/shots"
  chmod 700 "$CASEDIR/rt"
  export CASE_HOME="$CASEDIR/home"
  export CASE_RT="$CASEDIR/rt"
  export CASE_CFG="$CASEDIR/home/.config"
  export CASE_STATE="$CASEDIR/home/.local/state"
  mkdir -p "$CASE_CFG/org.ether.gallery" "$CASE_STATE"
  seed_settings 960 600
  COMP_PID=""
  XVFB_PID=""
  APP_PID=""
  WD=""
  XDG_DISPLAY=""
  SWAYSOCK=""
}

seed_settings() { printf 'window.width = %s.0\nwindow.height = %s.0\n' "$1" "$2" > "$CASE_CFG/org.ether.gallery/settings.toml"; }

# 应用进程：清环境，只留本案例的会话变量。额外变量以 KEY=VAL 传入。
launch_app() {
  env -i \
    PATH=/usr/local/bin:/usr/bin:/bin \
    HOME="$CASE_HOME" \
    XDG_RUNTIME_DIR="$CASE_RT" \
    XDG_CONFIG_HOME="$CASE_CFG" \
    XDG_CONFIG_DIRS=/etc/xdg \
    XDG_STATE_HOME="$CASE_STATE" \
    LANG=C.UTF-8 LC_ALL=C.UTF-8 \
    WAYLAND_DISPLAY="$WD" \
    ${XDG_DISPLAY:+DISPLAY=$XDG_DISPLAY} \
    ${DBUS_SESSION_BUS_ADDRESS:+DBUS_SESSION_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS} \
    KANESUMI_RENDERER="$RENDERER" \
    RUST_LOG=info \
    "$@" \
    "$APP" >> "$CASEDIR/app.log" 2>&1 &
  APP_PID=$!
}

app_alive() { kill -0 "$APP_PID" 2>/dev/null; }

wait_app_gone() { # $1=最长秒数
  local n=0
  while app_alive && [ "$n" -lt $(($1 * 10)) ]; do sleep 0.1; n=$((n + 1)); done
  ! app_alive
}

kill_app() {
  if [ -n "${APP_PID:-}" ]; then
    kill -9 "$APP_PID" 2>/dev/null
    wait "$APP_PID" 2>/dev/null
  fi
  APP_PID=""
}

# ── weston：x11 后端挂 Xvfb —— 四家里唯一给**客户端自绘外框**（有 ✕）的无头跑法 ─────
start_weston() {
  need Xvfb || return 1
  need weston || return 1
  local pw ph
  pw=$(phys_w "$SCALE"); ph=$(phys_h "$SCALE")
  Xvfb ":$XDISP" -screen 0 "${pw}x${ph}x24" -nolisten tcp > "$CASEDIR/xvfb.log" 2>&1 &
  XVFB_PID=$!
  sleep 1
  XDG_DISPLAY=":$XDISP"
  setsid env DISPLAY=":$XDISP" XDG_RUNTIME_DIR="$CASE_RT" HOME="$CASE_HOME" \
    timeout 900 weston --backend=x11 --width="$pw" --height="$ph" \
    --scale="$SCALE" --socket=wl-weston --idle-time=0 > "$CASEDIR/compositor.log" 2>&1 &
  COMP_PID=$!
  WD=wl-weston
  local n=0
  while [ ! -S "$CASE_RT/$WD" ] && [ "$n" -lt 60 ]; do sleep 0.1; n=$((n + 1)); done
  [ -S "$CASE_RT/$WD" ]
}

# 截图走 Xvfb 整屏抓图：weston-screenshooter 在 x11 后端 + llvmpipe 上拿到的是全黑帧
# （EGL 无 DRI3，`failed to initialize allocator`），已实测；Pillow 的 X11 抓图拿到的是
# weston 窗口的真实内容。见报告 §3。
shot_weston() {
  timeout 20 python3 "$SHOT_HELPER" pillow ":$XDISP" "$1" >>"$CASEDIR/shot.log" 2>&1
}

# ── sway：WLR headless；grim 截图；无头下无可用指针注入口 ─────────────────────
start_sway() {
  need sway || return 1
  local pw ph
  pw=$(phys_w "$SCALE"); ph=$(phys_h "$SCALE")
  cat > "$CASEDIR/sway.conf" <<EOF
output HEADLESS-1 resolution ${pw}x${ph}
output HEADLESS-1 scale $SCALE
for_window [app_id="org.ether.gallery"] floating enable, resize set 960 600, move position 70 40
EOF
  setsid env -i PATH=/usr/local/bin:/usr/bin:/bin HOME="$CASE_HOME" \
    XDG_RUNTIME_DIR="$CASE_RT" WLR_BACKENDS=headless WLR_RENDERER=pixman \
    WLR_LIBINPUT_NO_DEVICES=1 sway -c "$CASEDIR/sway.conf" > "$CASEDIR/compositor.log" 2>&1 &
  COMP_PID=$!
  local n=0
  while [ ! -S "$CASE_RT/wayland-1" ] && [ "$n" -lt 60 ]; do sleep 0.1; n=$((n + 1)); done
  WD=wayland-1
  SWAYSOCK=$(ls "$CASE_RT"/sway-ipc.*.sock 2>/dev/null | head -1)
  export SWAYSOCK
  [ -S "$CASE_RT/$WD" ]
}

shot_sway() { timeout 20 env WAYLAND_DISPLAY="$WD" XDG_RUNTIME_DIR="$CASE_RT" grim -o HEADLESS-1 "$1"; }

# ── KWin：--virtual 无头；ScreenShot2 截图；--virtual 无指针注入口 ─────────────
start_kwin() {
  need kwin_wayland || return 1
  local pw ph
  pw=$(phys_w "$SCALE"); ph=$(phys_h "$SCALE")
  setsid env -i PATH=/usr/local/bin:/usr/bin:/bin HOME="$CASE_HOME" XDG_RUNTIME_DIR="$CASE_RT" \
    XDG_CONFIG_HOME="$CASE_CFG" ${DBUS_SESSION_BUS_ADDRESS:+DBUS_SESSION_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS} \
    timeout 900 kwin_wayland --virtual --width "$pw" --height "$ph" --scale "$SCALE" \
    --socket wl-kwin --no-lockscreen > "$CASEDIR/compositor.log" 2>&1 &
  COMP_PID=$!
  WD=wl-kwin
  local n=0
  while [ ! -S "$CASE_RT/$WD" ] && [ "$n" -lt 80 ]; do sleep 0.1; n=$((n + 1)); done
  [ -S "$CASE_RT/$WD" ]
}

shot_kwin() { timeout 30 python3 "$SHOT_HELPER" kwin "$1" >>"$CASEDIR/shot.log" 2>&1; }

# ── mutter / gnome-shell：--headless；无无头截图通道（见报告 §3）────────────────
start_mutter() {
  need gnome-shell || return 1
  local pw ph
  pw=$(phys_w "$SCALE"); ph=$(phys_h "$SCALE")
  setsid env -i PATH=/usr/local/bin:/usr/bin:/bin HOME="$CASE_HOME" XDG_RUNTIME_DIR="$CASE_RT" \
    XDG_CONFIG_HOME="$CASE_CFG" ${DBUS_SESSION_BUS_ADDRESS:+DBUS_SESSION_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS} \
    timeout 900 gnome-shell --headless --virtual-monitor "${pw}x${ph}" --no-x11 \
    > "$CASEDIR/compositor.log" 2>&1 &
  COMP_PID=$!
  local n=0
  while [ ! -S "$CASE_RT/wayland-0" ] && [ "$n" -lt 150 ]; do sleep 0.1; n=$((n + 1)); done
  WD=wayland-0
  [ -S "$CASE_RT/$WD" ]
}

stop_compositor() {
  # 合成器以 setsid 起（自成进程组）：按组杀，才不会留下孤儿合成器占着 socket / CPU。
  if [ -n "${COMP_PID:-}" ]; then
    kill -9 -"$COMP_PID" 2>/dev/null || kill -9 "$COMP_PID" 2>/dev/null
    wait "$COMP_PID" 2>/dev/null
  fi
  [ -n "${XVFB_PID:-}" ] && kill -9 "$XVFB_PID" 2>/dev/null
  COMP_PID=""; XVFB_PID=""
}

start_compositor() {
  case "$COMP" in
    weston) start_weston ;;
    sway) start_sway ;;
    kwin) start_kwin ;;
    mutter) start_mutter ;;
    *) return 1 ;;
  esac
}

shot() {
  case "$COMP" in
    weston) shot_weston "$1" ;;
    sway) shot_sway "$1" ;;
    kwin) shot_kwin "$1" ;;
    *) return 1 ;;
  esac
}

# ── 剧本 ────────────────────────────────────────────────────────────────────
STEPS="01-first-screen 02-theme-light 03-theme-dark 04-dropdown 05-hover-close 06-maximized 07-resize-800x600"

step_env() {
  case "$1" in
    02-theme-light) printf 'KANESUMI_GALLERY_THEME=light' ;;
    03-theme-dark) printf 'KANESUMI_GALLERY_THEME=dark' ;;
    04-dropdown) printf 'KANESUMI_DEMO_STATE=dropdown' ;;
    06-maximized) printf 'KANESUMI_GALLERY_WINDOW=maximized' ;;
    *) printf '' ;;
  esac
}

step_skip_reason() { # 返回 0 = 该步在本合成器跳过，并打印原因
  [ "$1" = "05-hover-close" ] || return 1
  case "$COMP" in
    weston) echo "XTEST 注入对 weston x11 后端无效（后端取 raw 事件）；实测移动/点击均不到客户端" ;;
    sway) echo "sway headless 无指针设备；swaymsg seat cursor 注入实测不到客户端" ;;
    kwin) echo "KWin --virtual 无指针注入口（无 X11 宿主窗口，也无 fake-input 客户端）" ;;
    mutter) echo "gnome-shell --headless 无指针注入口" ;;
    *) echo "无头环境无可用指针注入口" ;;
  esac
}

# 各合成器对「最大化 / 缩放」能接受的原生手段不同：sway 的 floating 窗口不认 xdg maximize，
# 用铺满瓦片表达最大化；800×600 用 `resize set` 做**真实**尺寸变更（其余合成器改设置存档重启，
# 因为无头模式下没有统一的窗口 resize 注入口）。
post_launch() { # $1=step
  [ "$COMP" = "sway" ] || return 0
  case "$1" in
    06-maximized) timeout 10 swaymsg '[app_id="org.ether.gallery"] floating disable' >/dev/null 2>&1 ;;
    07-resize-800x600) timeout 10 swaymsg '[app_id="org.ether.gallery"] floating enable, resize set 800 600' >/dev/null 2>&1 ;;
  esac
  sleep 0.8
}

# 合成器是否提供 wp_presentation：连不上（wayland-info 无输出）记 unknown，别把「探针失败」
# 写成「协议不存在」。判据只看全局表里有没有这个 interface。
probe_presentation() {
  local out i
  for i in 1 2 3; do
    out=$(timeout 10 env -i PATH=/usr/local/bin:/usr/bin:/bin WAYLAND_DISPLAY="$WD" \
      XDG_RUNTIME_DIR="$CASE_RT" wayland-info 2>/dev/null)
    if [ -n "$out" ]; then
      case "$out" in
        *"interface: 'wp_presentation'"*) echo yes ;;
        *) echo no ;;
      esac
      return
    fi
    sleep 1
  done
  echo unknown
}

internal_case() { # comp renderer scale mode
  COMP=$1; RENDERER=$2; SCALE=$3; MODE=$4
  CASEDIR="$OUTDIR/cases/$COMP-$RENDERER-${SCALE}x-$MODE"
  XDISP=$((90 + SCALE))
  case_init "$CASEDIR" "$SCALE"
  cd "$ROOT" || exit 1
  trap 'kill_app; stop_compositor' EXIT INT TERM
  : > "$CASEDIR/app.log"

  if ! start_compositor; then
    mf "{\"kind\":\"case\",\"compositor\":\"$COMP\",\"renderer\":\"$RENDERER\",\"scale\":$SCALE,\"mode\":\"$MODE\",\"status\":\"unavailable\",\"reason\":\"合成器未能启动（见 compositor.log）\"}"
    log "$COMP $RENDERER ${SCALE}x $MODE：unavailable"
    return 0
  fi
  # 呈现时钟：合成器是否提供 wp_presentation（协议在场才谈得上呈现间隔 / 掉帧）。
  local pres
  pres=$(probe_presentation)
  mf "{\"kind\":\"case\",\"compositor\":\"$COMP\",\"renderer\":\"$RENDERER\",\"scale\":$SCALE,\"mode\":\"$MODE\",\"status\":\"ok\",\"presentation\":\"$pres\"}"
  log "$COMP $RENDERER ${SCALE}x $MODE：合成器就绪（WAYLAND_DISPLAY=$WD，wp_presentation=$pres）"

  if [ "$MODE" = "shots" ] && [ "$COMP" = "mutter" ]; then
    # gnome-shell 的 ScreenshotArea 拒绝非 shell 调用者（AccessDenied），mutter 本体又没有
    # 截图接口 —— 这条通道在本机不存在，整例记 unavailable，让 judge 逐条打印原因。
    mf "{\"kind\":\"case\",\"compositor\":\"$COMP\",\"renderer\":\"$RENDERER\",\"scale\":$SCALE,\"mode\":\"shots\",\"status\":\"unavailable\",\"reason\":\"gnome-shell --headless 的 ScreenshotArea 拒绝非 shell 调用者；无其他无头截图通道\"}"
  elif [ "$MODE" = "shots" ]; then
    local step envs rc why
    for step in $STEPS; do
      if [ "$step" = "07-resize-800x600" ]; then seed_settings 800 600; else seed_settings 960 600; fi
      envs=$(step_env "$step")
      echo "=== $step ===" >> "$CASEDIR/app.log"
      # shellcheck disable=SC2086
      launch_app $envs
      sleep 3
      if ! app_alive; then
        mf "{\"kind\":\"shot\",\"compositor\":\"$COMP\",\"renderer\":\"$RENDERER\",\"scale\":$SCALE,\"step\":\"$step\",\"status\":\"missing\",\"reason\":\"应用启动后退出\"}"
        kill_app
        continue
      fi
      if why=$(step_skip_reason "$step"); then
        mf "{\"kind\":\"step\",\"compositor\":\"$COMP\",\"step\":\"$step\",\"status\":\"skipped\",\"reason\":\"$why\"}"
        kill_app
        continue
      fi
      post_launch "$step"
      [ "$step" = "06-maximized" ] && sleep 1
      sleep 1
      shot "$CASEDIR/shots/$step.png"; rc=$?
      kill_app
      if [ $rc -eq 0 ] && [ -s "$CASEDIR/shots/$step.png" ]; then
        mf "{\"kind\":\"shot\",\"compositor\":\"$COMP\",\"renderer\":\"$RENDERER\",\"scale\":$SCALE,\"step\":\"$step\",\"path\":\"$CASEDIR/shots/$step.png\",\"status\":\"ok\"}"
      else
        mf "{\"kind\":\"shot\",\"compositor\":\"$COMP\",\"renderer\":\"$RENDERER\",\"scale\":$SCALE,\"step\":\"$step\",\"status\":\"missing\",\"reason\":\"截图命令失败或产物为空\"}"
      fi
    done
  fi

  if [ "$MODE" = "perf" ]; then
    seed_settings 960 600
    local t0 t1 rc perf pacing pres
    t0=$(date +%s)
    launch_app KANESUMI_GALLERY_PAGE=input KANESUMI_GALLERY_DRIVE=scroll \
      KANESUMI_GALLERY_DRIVE_SECS="$PERF_SECS" KANESUMI_FRAME_PHASES=1
    if wait_app_gone $((PERF_SECS + 12)); then
      wait "$APP_PID"; rc=$?
    else
      rc=124
      [ -n "${APP_PID:-}" ] && kill -9 "$APP_PID" 2>/dev/null
    fi
    APP_PID=""
    t1=$(date +%s)
    perf="$CASE_STATE/kanesumi/org.ether.gallery/ether-harness-perf.log"
    [ -f "$perf" ] && cp "$perf" "$CASEDIR/ether-harness-perf.log"
    pacing="$CASE_STATE/kanesumi/org.ether.gallery/ether-harness-pacing.log"
    [ -f "$pacing" ] && cp "$pacing" "$CASEDIR/ether-harness-pacing.log"
    pres=$(probe_presentation)
    mf "{\"kind\":\"perf\",\"compositor\":\"$COMP\",\"renderer\":\"$RENDERER\",\"scale\":$SCALE,\"log\":\"$CASEDIR/ether-harness-perf.log\",\"pacing\":\"$CASEDIR/ether-harness-pacing.log\",\"app_log\":\"$CASEDIR/app.log\",\"exit\":$rc,\"seconds\":$((t1 - t0)),\"presentation\":\"$pres\"}"
    log "$COMP $RENDERER ${SCALE}x perf：退出码 $rc，用时 $((t1 - t0))s，wp_presentation=$pres"
  fi

  kill_app
  stop_compositor
  return 0
}

# ── 调度 ────────────────────────────────────────────────────────────────────
run_case_wrapped() { # comp renderer scale mode
  local comp=$1 renderer=$2 scale=$3 mode=$4 secs
  if [ "$mode" = "shots" ]; then secs=120; else secs=$((PERF_SECS + 40)); fi
  export CROSSDE_OUTDIR="$OUTDIR" CROSSDE_APP="$APP" CROSSDE_PERF_SECS="$PERF_SECS"
  case "$comp" in
    kwin|mutter)
      timeout "$secs" dbus-run-session -- "$SELF" --internal-case "$comp" "$renderer" "$scale" "$mode" \
        >>"$OUTDIR/gate.log" 2>&1
      ;;
    *)
      # sway / weston 不需要 bus，但应用会继承调用者的 DBUS_SESSION_BUS_ADDRESS，
      # 连进用户真实的通知 / 门户服务（tp-d3 实测）。统一套一条私有总线隔离。
      timeout "$secs" dbus-run-session -- "$SELF" --internal-case "$comp" "$renderer" "$scale" "$mode" \
        >>"$OUTDIR/gate.log" 2>&1
      ;;
  esac
  local rc=$?
  if [ $rc -ne 0 ]; then
    mf "{\"kind\":\"case\",\"compositor\":\"$comp\",\"renderer\":\"$renderer\",\"scale\":$scale,\"mode\":\"$mode\",\"status\":\"failed\",\"reason\":\"内部案例退出码 $rc\"}"
    log "$comp $renderer ${scale}x $mode：内部案例退出码 $rc（见 gate.log）"
  fi
}

main() {
  OUTDIR=$(readlink -f "$OUTDIR")
  mkdir -p "$OUTDIR"
  : > "$OUTDIR/manifest.jsonl"
  log "输出目录 $OUTDIR"
  log "应用 $APP"
  printf '{"kind":"header","app":"%s","start":%s,"perf_secs":%s}\n' \
    "$APP" "$(date +%s)" "$PERF_SECS" >> "$OUTDIR/manifest.jsonl"
  local comp renderer scale
  for comp in $(echo "$ONLY" | tr ',' ' '); do
    if [ "$DO_SHOTS" = 1 ]; then run_case_wrapped "$comp" gpu 1 shots; fi
    if [ "$DO_PERF" = 1 ]; then
      for renderer in $(echo "$RENDERERS" | tr ',' ' '); do
        for scale in $(echo "$SCALES" | tr ',' ' '); do
          run_case_wrapped "$comp" "$renderer" "$scale" perf
        done
      done
    fi
  done
  log "完成；判门：python3 scripts/cross_de_gate.py $OUTDIR"
}

parse_args() {
  while [ $# -gt 0 ]; do
    case "$1" in
      --app) APP=${2:?--app 需要路径}; shift 2 ;;
      --only) ONLY=$2; shift 2 ;;
      --renderers) RENDERERS=$2; shift 2 ;;
      --scales) SCALES=$2; shift 2 ;;
      --no-shots) DO_SHOTS=0; shift ;;
      --no-perf) DO_PERF=0; shift ;;
      --perf-secs) PERF_SECS=$2; shift 2 ;;
      -h|--help) usage; exit 0 ;;
      *) if [ -z "$OUTDIR" ]; then OUTDIR=$1; else echo "未知参数 $1" >&2; exit 2; fi; shift ;;
    esac
  done
}

if [ "${1:-}" = "--internal-case" ]; then
  shift
  OUTDIR=${CROSSDE_OUTDIR:?内部调用缺少 CROSSDE_OUTDIR}
  APP=${CROSSDE_APP:?内部调用缺少 CROSSDE_APP}
  PERF_SECS=${CROSSDE_PERF_SECS:-12}
  internal_case "$@"
  exit $?
fi

parse_args "$@"

if [ -z "$OUTDIR" ]; then usage; exit 2; fi
case "$OUTDIR" in /tmp/*|/var/tmp/*) echo "拒绝写 tmpfs：$OUTDIR（用持久路径）" >&2; exit 2 ;; esac
if [ -z "$APP" ]; then
  TARGET=${CARGO_TARGET_DIR:-$ROOT/target}
  APP=$TARGET/release/kanesumi-gallery
fi
if [ ! -x "$APP" ]; then
  echo "应用不存在：$APP" >&2
  echo "先构建：CARGO_TARGET_DIR=... cargo build --release -p kanesumi-gallery" >&2
  echo "独立 target 时必须 export CARGO_TARGET_DIR=... 或给 --app <二进制>" >&2
  exit 2
fi
APP=$(readlink -f "$APP")

main
