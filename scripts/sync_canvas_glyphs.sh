#!/usr/bin/env bash
# sync_canvas_glyphs.sh —— 把控件底纹图形的真源复制进 kanesumi-canvas 的发布副本。
#
# 为什么需要它：`kanesumi-canvas/src/icons.rs` 在库代码里 `include_str!` 读 SVG，而真源
# `assets/kanesumi-assets/glyphs/` 在 crate 目录外（submodule）—— 发布包按清单带不进包外
# 文件，verify 阶段必然失败（tp-d1 §五 B1）。故 crate 内保留一份副本供打包，真源仍是
# `assets/kanesumi-assets`；本脚本是两者唯一的同步入口（tp-d5 / B1）。
#
# 用法：scripts/sync_canvas_glyphs.sh [--check]
#   （无参数）复制真源到副本；
#   --check   只比对不写盘，不一致时打印该跑哪条命令并返回 1。
#
# 参 docs/third_party/tasks/tp-d5-publish-structure.md「做什么 1」。

set -euo pipefail
cd "$(dirname "$0")/.."

SRC="assets/kanesumi-assets/glyphs"
DST="kanesumi-canvas/assets/glyphs"
SYNC_CMD="scripts/sync_canvas_glyphs.sh"

if [ ! -d "$SRC" ]; then
  echo "缺 $SRC（控件底纹图形真源）：先跑 git submodule update --init --recursive" >&2
  exit 1
fi

if [ "${1:-}" = "--check" ]; then
  if diff -r "$SRC" "$DST" >/dev/null 2>&1; then
    echo "OK：$DST 与真源 $SRC 一致"
    exit 0
  fi
  echo "副本与真源不一致，跑：$SYNC_CMD" >&2
  diff -r "$SRC" "$DST" >&2 || true
  exit 1
fi

if [ "${1:-}" != "" ]; then
  echo "未知参数：$1（只接受 --check）" >&2
  exit 2
fi

mkdir -p "$DST"
# 只同步 .svg：真源目录里若出现说明文件，不进发布副本。
for svg in "$SRC"/*.svg; do
  cp -f "$svg" "$DST/"
done
# 真源删掉的文件也要从副本删掉，否则枚举 ↔ 文件的双向断言会漂移。
for old in "$DST"/*.svg; do
  [ -e "$old" ] || continue
  base="$(basename "$old")"
  if [ ! -f "$SRC/$base" ]; then
    rm -f "$old"
  fi
done
echo "已同步 $(ls "$DST"/*.svg | wc -l) 个 SVG：$SRC → $DST"
