#!/usr/bin/env bash
# tp-a6 验收：空 HOME + 无 Ether 合成器的桌面上跑 gallery 10 秒，
# 断言不产生 Ether 的配置/状态目录，且诊断落在 kanesumi/<app_id>/。
#
# 用法：
#   cargo build -p kanesumi-gallery
#   scripts/no_ether_env_check.sh
# 可选：KANESUMI_GALLERY_BIN=/path/to/kanesumi-gallery
#       KANESUMI_A6_ROOT=/persistent/dir（缺省 $HOME/.local/state/kanesumi-a6-check）
set -euo pipefail

REPO=$(cd "$(dirname "$0")/.." && pwd)
BIN=${KANESUMI_GALLERY_BIN:-$REPO/target/debug/kanesumi-gallery}
if [ ! -x "$BIN" ]; then
    echo "缺少 gallery 二进制：$BIN（先 cargo build -p kanesumi-gallery）" >&2
    exit 2
fi
if ! command -v labwc >/dev/null 2>&1; then
    echo "缺 labwc（本脚本用 wlroots headless 后端；weston/sway 亦可替换）" >&2
    exit 2
fi

ROOT=${KANESUMI_A6_ROOT:-$HOME/.local/state/kanesumi-a6-check}
WORK=$ROOT/run-$(date +%s)-$$
HOME_DIR=$WORK/home
RT=$WORK/runtime
mkdir -p "$HOME_DIR" "$RT"
chmod 700 "$RT"

unset KANESUMI_STATE_DIR KANESUMI_THEME_CONFIG KANESUMI_INPUT_CONFIG ETHER_ROLE
export HOME=$HOME_DIR
export XDG_RUNTIME_DIR=$RT
export KANESUMI_RENDERER=cpu

WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
    labwc >"$WORK/labwc.log" 2>&1 &
LAB=$!
cleanup() {
    kill "$APP" 2>/dev/null || true
    kill "$LAB" 2>/dev/null || true
    wait "$APP" 2>/dev/null || true
    wait "$LAB" 2>/dev/null || true
}
trap cleanup EXIT

for _ in $(seq 1 50); do
    [ -S "$RT/wayland-0" ] && break
    sleep 0.1
done
if [ ! -S "$RT/wayland-0" ]; then
    echo "labwc 没起来（$RT/wayland-0 不存在）" >&2
    cat "$WORK/labwc.log" >&2 || true
    exit 2
fi
export WAYLAND_DISPLAY=wayland-0

"$BIN" >"$WORK/gallery.log" 2>&1 &
APP=$!
sleep 10

FAIL=0
if [ -d "$HOME_DIR/.local/state/ether" ]; then
    echo "FAIL: 生成了 $HOME_DIR/.local/state/ether" >&2
    FAIL=1
fi
if [ -d "$HOME_DIR/.config/ether" ]; then
    echo "FAIL: 生成了 $HOME_DIR/.config/ether" >&2
    FAIL=1
fi
if [ ! -d "$HOME_DIR/.local/state/kanesumi/org.ether.gallery" ]; then
    echo "FAIL: 没有生成 kanesumi/org.ether.gallery 诊断目录" >&2
    FAIL=1
fi

echo "workdir: $WORK"
echo "state dirs:"
find "$HOME_DIR/.local/state" -maxdepth 3 -type d 2>/dev/null | sed "s|$HOME_DIR/||" || true
if [ "$FAIL" -ne 0 ]; then
    echo "结果：FAIL" >&2
    exit 1
fi
echo "结果：PASS（空 HOME 下无 ether 目录，诊断在 kanesumi/org.ether.gallery）"
