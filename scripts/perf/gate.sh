#!/usr/bin/env bash
# gate.sh —— pf-1 性能闸门：release 构建 → 全屏启动 → 五段驱动（含静置）→ 汇总 → 可选判门。
#
# 用法：
#   bash scripts/perf/gate.sh <标签> [--headless] [--judge] [--duration 秒]
#
# 产物目录固定为 `~/.local/state/kanesumi/perf/<日期>-<标签>/`：summary.md 与原始
# frames / pacing / perf / spike / app / compositor 日志同目录。
#
# 驱动段缺省 `scroll,hover,nav,popup,idle`（idle = 驱动结束后静置 10 s，pf-5）。
# `--judge` 把 `--judge pf1` 透传给汇总器：任一硬指标 ❌ → 本脚本退出码 1（摘要照写）。
#
# `--headless` 用独立的 HOME / XDG_RUNTIME_DIR / XDG_CONFIG_HOME / XDG_STATE_HOME
# 起 sway headless；应用进程 `env -i`，因此绝不会连当前用户的 wayland-1。不带参数时
# 直接连当前会话（调度者 t14p 真机用），只把诊断状态根改到本次产物目录。
# headless 下摘要首行会标明「headless，不作真机结论」（判门表照出）。
#
# 驱动同步不靠 sleep：应用按帧时钟推进，驱动结束 +1.5 s 自己退出 0；脚本只用
# `timeout` 兜底，启动阶段只等合成器 socket 出现。静置段按单调时钟计时。
set -euo pipefail

SELF=$(readlink -f "$0")
ROOT=$(cd "$(dirname "$SELF")/../.." && pwd)
SUMMARIZE="$ROOT/scripts/perf/summarize.py"

LABEL=""
HEADLESS=0
JUDGE=0
DURATION="${KANESUMI_GALLERY_DRIVE_SECS:-2.5}"
APP_TIMEOUT="${GATE_APP_TIMEOUT:-180}"
COMP_TIMEOUT="${GATE_COMP_TIMEOUT:-240}"
SEGMENTS="scroll,hover,nav,popup,idle"
# 静置段目标就是 0 帧：只要求标记存在，不要求帧（--require 只管有帧的段）。
REQUIRE="scroll,hover,nav,popup"
REQUIRE_SEGMENT="idle"

usage() {
    sed -n '/^# 用法：/,/^set -euo pipefail/p' "$SELF" | grep '^#' | sed 's/^# \{0,1\}//'
}

log() { printf '[gate] %s\n' "$*"; }
die() { printf '[gate] 错误：%s\n' "$*" >&2; exit 1; }

while [ $# -gt 0 ]; do
    case "$1" in
        --headless) HEADLESS=1; shift ;;
        --judge) JUDGE=1; shift ;;
        --duration)
            [ $# -ge 2 ] || die "--duration 需要秒数"
            DURATION=$2
            shift 2
            ;;
        -h|--help) usage; exit 0 ;;
        -*) die "未知参数 $1" ;;
        *)
            [ -z "$LABEL" ] || die "只能给一个标签"
            LABEL=$1
            shift
            ;;
    esac
done

[ -n "$LABEL" ] || { usage; die "缺少标签"; }
case "$LABEL" in
    *[!A-Za-z0-9._-]*) die "标签只能含字母、数字、点、下划线、连字符" ;;
esac
[ -n "${HOME:-}" ] || die "HOME 未设置"

DATE=$(date +%F)
PERF_ROOT="$HOME/.local/state/kanesumi/perf"
RUN="$PERF_ROOT/${DATE}-${LABEL}"
case "$RUN" in
    "$HOME"/.local/state/kanesumi/perf/*) ;;
    *) die "产物路径越界：$RUN" ;;
esac

log "产物目录：$RUN"
mkdir -p "$RUN"
rm -rf -- "$RUN/state" "$RUN/home" "$RUN/config" "$RUN/rt"
rm -f -- "$RUN"/summary.md "$RUN"/app.log "$RUN"/compositor.log \
    "$RUN"/build.log "$RUN"/meta.txt "$RUN"/summarize.log
mkdir -p "$RUN/state" "$RUN/home" "$RUN/config" "$RUN/rt"
chmod 700 "$RUN/rt"

APP_PID=""
SWAY_PID=""
cleanup() {
    if [ -n "${APP_PID:-}" ] && kill -0 "$APP_PID" 2>/dev/null; then
        kill -TERM -- "-$APP_PID" 2>/dev/null || kill -TERM "$APP_PID" 2>/dev/null || true
        wait "$APP_PID" 2>/dev/null || true
    fi
    APP_PID=""
    if [ -n "${SWAY_PID:-}" ] && kill -0 "$SWAY_PID" 2>/dev/null; then
        kill -TERM -- "-$SWAY_PID" 2>/dev/null || kill -TERM "$SWAY_PID" 2>/dev/null || true
        wait "$SWAY_PID" 2>/dev/null || true
    fi
    SWAY_PID=""
}
trap cleanup EXIT
trap 'cleanup; exit 130' INT TERM

log "release 构建"
if ! ( cd "$ROOT" && cargo build --release -p kanesumi-gallery ) >"$RUN/build.log" 2>&1; then
    tail -n 60 "$RUN/build.log" >&2 || true
    die "release 构建失败（见 $RUN/build.log）"
fi

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
case "$TARGET_DIR" in
    /*) ;;
    *) TARGET_DIR="$ROOT/$TARGET_DIR" ;;
esac
APP="$TARGET_DIR/release/kanesumi-gallery"
[ -x "$APP" ] || die "release 二进制不存在：$APP"
log "应用：$APP"

{
    printf 'label=%s\n' "$LABEL"
    printf 'date=%s\n' "$DATE"
    printf 'headless=%s\n' "$HEADLESS"
    printf 'duration=%s\n' "$DURATION"
    printf 'segments=%s\n' "$SEGMENTS"
    printf 'judge=%s\n' "$JUDGE"
    printf 'git=%s\n' "$(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || echo unknown)"
    printf 'app=%s\n' "$APP"
    printf 'build=%s\n' "$(date -Is)"
} >"$RUN/meta.txt"

if [ "$HEADLESS" = 1 ]; then
    SWAY_CONF="$RUN/sway.conf"
    cat >"$SWAY_CONF" <<'EOF'
output HEADLESS-1 resolution 3072x1920
output HEADLESS-1 scale 2
output HEADLESS-1 bg #000000 solid_color
default_border none
hide_edge_borders both
focus_follows_mouse no
EOF
    log "启动隔离 sway headless（3072x1920 @ scale 2）"
    setsid env -i \
        PATH=/usr/local/bin:/usr/bin:/bin \
        HOME="$RUN/home" \
        XDG_RUNTIME_DIR="$RUN/rt" \
        XDG_CONFIG_HOME="$RUN/config" \
        WLR_BACKENDS=headless \
        WLR_RENDERER=pixman \
        WLR_LIBINPUT_NO_DEVICES=1 \
        timeout "$COMP_TIMEOUT" sway -c "$SWAY_CONF" \
        >"$RUN/compositor.log" 2>&1 &
    SWAY_PID=$!
    WD=""
    for _ in $(seq 1 100); do
        for sock in "$RUN/rt"/wayland-*; do
            if [ -S "$sock" ]; then
                WD=$(basename "$sock")
                break 2
            fi
        done
        sleep 0.1
    done
    if [ -z "$WD" ]; then
        tail -n 40 "$RUN/compositor.log" >&2 || true
        die "隔离合成器未就绪（见 $RUN/compositor.log）"
    fi
    RT="$RUN/rt"
    APP_HOME="$RUN/home"
    APP_CONFIG="$RUN/config"
    APP_STATE="$RUN/state"
    printf 'compositor=sway-headless\n' >>"$RUN/meta.txt"
    printf 'wayland=%s/%s\n' "$RT" "$WD" >>"$RUN/meta.txt"
    printf 'dbus=isolated-none\n' >>"$RUN/meta.txt"
else
    [ -n "${WAYLAND_DISPLAY:-}" ] || die "当前会话没有 WAYLAND_DISPLAY；真机请在 Wayland 会话里运行"
    WD="$WAYLAND_DISPLAY"
    RT="${XDG_RUNTIME_DIR:-}"
    APP_HOME="$HOME"
    APP_CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}"
    APP_STATE="$RUN/state"
    if [ -n "$RT" ] && [ ! -S "$RT/$WD" ]; then
        die "当前会话的 Wayland socket 不存在：$RT/$WD"
    fi
    printf 'compositor=current-session\n' >>"$RUN/meta.txt"
    printf 'wayland=%s\n' "$WD" >>"$RUN/meta.txt"
    printf 'dbus=inherited\n' >>"$RUN/meta.txt"
fi
log "驱动：${SEGMENTS}（scroll ${DURATION}s；idle 静置 10 s）"

APP_ENV=(
    KANESUMI_GALLERY_DRIVE="$SEGMENTS"
    KANESUMI_GALLERY_DRIVE_SECS="$DURATION"
    KANESUMI_GALLERY_WINDOW=fullscreen
    KANESUMI_FRAME_TRACE=1
    KANESUMI_FRAME_PHASES=1
    RUST_LOG=info
)
# 诊断开关按需透传：headless 用 `env -i` 起应用，外层环境变量不会自动进子进程。
# 排查首帧 / 交互尖峰时用 `KANESUMI_PAINT_TRACE=1 bash scripts/perf/gate.sh …`。
# `KANESUMI_LAYOUT_TRACE` / `KANESUMI_ICON_TRACE` 同理（pf-4 的逐节点量测）；
# `KANESUMI_GPU_PASSES` 写 GPU 分段日志（pf-6 的 target / 上屏拆段）。
for _var in KANESUMI_PAINT_TRACE KANESUMI_DAMAGE_TRACE KANESUMI_LAYOUT_TRACE KANESUMI_ICON_TRACE KANESUMI_GPU_PASSES; do
    _val="${!_var:-}"
    if [ -n "$_val" ]; then
        APP_ENV+=("$_var=$_val")
    fi
done

set +e
if [ "$HEADLESS" = 1 ]; then
    setsid env -i \
        PATH=/usr/local/bin:/usr/bin:/bin \
        HOME="$APP_HOME" \
        XDG_RUNTIME_DIR="$RT" \
        XDG_CONFIG_HOME="$APP_CONFIG" \
        XDG_STATE_HOME="$APP_STATE" \
        LANG=C.UTF-8 LC_ALL=C.UTF-8 \
        WAYLAND_DISPLAY="$WD" \
        "${APP_ENV[@]}" \
        timeout --signal=TERM --kill-after=5 "$APP_TIMEOUT" "$APP" \
        >>"$RUN/app.log" 2>&1 &
else
    setsid env \
        XDG_STATE_HOME="$APP_STATE" \
        "${APP_ENV[@]}" \
        timeout --signal=TERM --kill-after=5 "$APP_TIMEOUT" "$APP" \
        >>"$RUN/app.log" 2>&1 &
fi
APP_PID=$!
wait "$APP_PID"
APP_RC=$?
APP_PID=""
set -e

if [ "$APP_RC" -ne 0 ]; then
    tail -n 80 "$RUN/app.log" >&2 || true
    die "应用退出码 $APP_RC（期望 0；见 $RUN/app.log）"
fi
printf 'app_rc=%s\n' "$APP_RC" >>"$RUN/meta.txt"
SURFACE_LINE=$(grep 'harness 主表面：逻辑' "$RUN/app.log" | tail -1 || true)
if [ -n "$SURFACE_LINE" ]; then
    printf 'main_surface=%s\n' "$SURFACE_LINE" >>"$RUN/meta.txt"
fi

copy_state_log() {
    local name=$1
    local src
    src=$(find "$APP_STATE" -name "$name" -print -quit 2>/dev/null || true)
    if [ -n "$src" ] && [ -f "$src" ]; then
        cp -f "$src" "$RUN/$name"
        return 0
    fi
    return 1
}

copy_state_log ether-harness-frames.log || die "没有 frames 日志（应用没出帧？见 $RUN/app.log）"
copy_state_log ether-harness-pacing.log || die "没有 pacing 日志，漏帧率无法判"
copy_state_log ether-harness-perf.log || true
copy_state_log ether-harness-spike.log || true
copy_state_log ether-harness-gpu-passes.log || true
copy_state_log ether-harness-trace.log || true
copy_state_log launch-timeline.log || true

FRAMES_BYTES=$(stat -c %s "$RUN/ether-harness-frames.log")
printf 'frames_bytes=%s\n' "$FRAMES_BYTES" >>"$RUN/meta.txt"
if [ "$FRAMES_BYTES" -ge 1000000 ]; then
    log "警告：frames 日志 $FRAMES_BYTES 字节，harness 可能在 1 MB 处整文件重写"
fi

log "汇总"
SUM_ARGS=(
    "$RUN/ether-harness-frames.log"
    --pacing "$RUN/ether-harness-pacing.log"
    --out "$RUN/summary.md"
    --require "$REQUIRE"
    --require-segment "$REQUIRE_SEGMENT"
)
if [ "$HEADLESS" = 1 ]; then
    SUM_ARGS+=(--headless)
fi
if [ "$JUDGE" = 1 ]; then
    SUM_ARGS+=(--judge pf1)
fi
set +e
python3 "$SUMMARIZE" "${SUM_ARGS[@]}" >"$RUN/summarize.log" 2>&1
SUM_RC=$?
set -e
cat "$RUN/summarize.log" || true
# 0 = 成功（含「部分未量」）；1 = 判门有 ❌（摘要已写，照样收尾）；2 = 汇总 / 缺段错误。
if [ "$SUM_RC" -ne 0 ] && [ "$SUM_RC" -ne 1 ]; then
    die "汇总失败或缺驱动段（退出码 $SUM_RC；见 $RUN/summarize.log）"
fi
[ -s "$RUN/summary.md" ] || die "summary.md 为空"

{
    printf '\n## 运行环境\n\n'
    printf -- '- 模式：%s\n' "$([ "$HEADLESS" = 1 ] && echo headless || echo current-session)"
    printf -- '- 合成器：%s\n' "$([ "$HEADLESS" = 1 ] && echo 'sway headless 3072x1920@scale2' || echo 'current session')"
    printf -- '- 驱动：%s（scroll %ss；idle 静置 10 s）\n' "$SEGMENTS" "$DURATION"
    printf -- '- 判门：%s\n' "$([ "$JUDGE" = 1 ] && echo 'pf1（--judge）' || echo '未开（--judge 关闭）')"
    printf -- '- 应用：`%s`\n' "$APP"
    printf -- '- git：%s\n' "$(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || echo unknown)"
    printf -- '- frames 原始日志：%s 字节\n' "$FRAMES_BYTES"
    printf -- '- 应用退出码：%s\n' "$APP_RC"
} >>"$RUN/summary.md"

if [ "$SUM_RC" -eq 1 ]; then
    log "判门未通过：❌ 项见 $RUN/summary.md（退出码 1）"
    exit 1
fi
log "完成：$RUN/summary.md"
exit 0
