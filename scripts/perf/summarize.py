#!/usr/bin/env python3
"""pf-1 / pf-5 性能汇总：把 ether-harness-frames.log 按驱动段切成 p50/p95/p99/max。

只读 harness 已有的日志格式；gallery 只往 frames 日志追加 `# drive=<段> begin/end`
标记行（以及导航点选 / 静置统计），不改 harness 的写日志代码。pf-5 起 harness 在逐帧
行尾追加 `gpu=`（只追加，既有字段不动）。

用法：
    python3 scripts/perf/summarize.py FRAMES [--pacing PACING] [--out SUMMARY]
    python3 scripts/perf/summarize.py FRAMES --judge pf1 [--headless]
    python3 scripts/perf/summarize.py --self-test

度量口径：
  - total = 帧日志的 total_ms（含 tick / 等缓冲 / present）。
  - cpu   = scene + encode + submit（判门用的「每帧 CPU」；不含 tick / present）。
  - gpu   = 帧日志行尾的 `gpu=`（毫秒）。GPU 时间戳异步回读，写入的是**回读到样本的那一帧**；
    实测滞后 1 个已渲染帧（第 N 行 = 第 N-1 帧的提交，首帧 n/a）。无该字段 / `n/a` → 未量。
  - 漏帧率 = total_ms > 1000/hz 的帧占比；hz 取 pacing 日志里的最大值。
  - dmg_pct 中位数 = 帧日志有 dmg_pct= 才量，否则「未量」。
  - 静置段（idle）：帧数取标记行之间的帧行数（与驱动同一份日志事实）；CPU 占比取
    `idle end` 标记行的 `cpu_pct=`（线程 schedstat 纳秒和 ÷ 墙钟；读不到时退回
    `/proc/self/stat` 的 tick 口径）。
  - 判门（--judge pf1）：按 pf-1 硬指标表逐项输出 ✅ / ❌ / ⚠️未量；任一 ❌ → 退出 1。
    `--headless` 时摘要首行标明「headless，不作真机结论」。

旧日志（无 `gpu=` / 无 idle 段）照常出表，对应项写「未量」。
"""

from __future__ import annotations

import argparse
import math
import re
import statistics
import sys
from pathlib import Path

METRICS = ("total", "scene", "encode", "submit", "gpu", "cpu")
KV_RE = re.compile(r"([A-Za-z_][A-Za-z0-9_]*)=([^\s]+)")
MARKER_RE = re.compile(r"^#\s*drive=(\S+)(?:\s+(.*))?$")
HZ_RE = re.compile(r"\bhz=([0-9]+(?:\.[0-9]+)?)")

# ── pf-1 硬指标（唯一阈值源）────────────────────────────────────────────────
# 参 docs/elegance/tasks/pf-1-perf-gate.md §硬指标。改阈值只改这里；
# 刷新率不写死：漏帧阈值由 pacing 实测 hz 换算（`1000/hz`）。
PF1 = {
    # 悬停 / 滚动 / 导航转场：每帧 CPU（scene+encode+submit）p99。
    "cpu_p99_ms": 4.0,
    # 同上：GPU p99（逐帧行尾 `gpu=`）。
    "gpu_p99_ms": 4.0,
    # 同上：漏帧率（total_ms > 1000/hz 的帧占比，%）。
    "drop_pct": 1.0,
    # 悬停：dmg_pct 中位数（%）。
    "hover_dmg_pct": 10.0,
    # 点侧栏 → 新页首帧 total（毫秒，取 13 次点选中的最大值）。
    "nav_first_ms": 8.3,
    # 非 Ether 合成器上 CPU 光栅的整页 layer* 子表面出现次数。
    "layer_frames": 0,
    # 静置 10 s：出帧数。
    "idle_frames": 0,
    # 静置 10 s：CPU 占比（%）。驱动优先用线程 schedstat 的纳秒和（判门不建在
    # USER_HZ=100 的 0.1% 量化步长上）；读不到时退回 /proc/self/stat，那一档的
    # 1 tick（0.10%）算「采样粒度内为 0」（与 pf-1 报告 §静置实测同口径）。
    "idle_cpu_pct": 0.1,
}

# 判门覆盖的交互段：pf-1 表里「悬停 / 滚动 / 导航转场」三行逐段判。
JUDGED_SEGMENTS = ("scroll", "hover", "nav")


def number(token: str | None) -> float | None:
    """日志数值：`n/a` 与 `a/b/c` 三元组取第一项；解析不了返回 None。"""
    if token is None:
        return None
    first = token.split("/", 1)[0].strip()
    if first in ("", "n/a", "na", "-"):
        return None
    try:
        return float(first)
    except ValueError:
        return None


def percentile(values: list[float], p: float) -> float | None:
    """线性插值分位数（numpy 默认口径）；单样本 = 自身。"""
    if not values:
        return None
    ordered = sorted(values)
    if len(ordered) == 1:
        return ordered[0]
    rank = (len(ordered) - 1) * p
    lo = math.floor(rank)
    hi = math.ceil(rank)
    if lo == hi:
        return ordered[lo]
    frac = rank - lo
    return ordered[lo] * (1.0 - frac) + ordered[hi] * frac


def quartet(values: list[float]) -> dict[str, float] | None:
    if not values:
        return None
    return {
        "p50": percentile(values, 0.50),
        "p95": percentile(values, 0.95),
        "p99": percentile(values, 0.99),
        "max": max(values),
    }


def parse_frame(line: str) -> dict | None:
    """一行逐帧日志 → 记录；不是帧行返回 None。"""
    if not line.startswith("t=") or " proc=" not in line or " surface=" not in line:
        return None
    fields = dict(KV_RE.findall(line))
    t = number(fields.get("t"))
    if t is None:
        return None
    total = number(fields.get("total_ms"))
    if total is None:
        pieces = [
            number(fields.get(key))
            for key in ("tick", "scene", "encode", "acquire", "submit", "present")
        ]
        if all(piece is not None for piece in pieces):
            total = sum(piece for piece in pieces if piece is not None)
    scene = number(fields.get("scene"))
    encode = number(fields.get("encode"))
    submit = number(fields.get("submit"))
    gpu = number(fields.get("gpu_ms")) if "gpu_ms" in fields else number(fields.get("gpu"))
    cpu = (
        scene + encode + submit
        if scene is not None and encode is not None and submit is not None
        else None
    )
    return {
        "t": t,
        "proc": fields.get("proc", "?"),
        "surface": fields.get("surface", "?"),
        "total": total,
        "scene": scene,
        "encode": encode,
        "submit": submit,
        "gpu": gpu,
        "cpu": cpu,
        "dmg": number(fields.get("dmg_pct")),
        "line": line.rstrip("\n"),
    }


def parse_marker(line: str) -> dict | None:
    """驱动标记行 → begin / end / click；其它 `# drive=` 诊断行忽略。

    `end` 行尾可带统计（静置段 `idle end frames=… cpu_pct=…`），解析进 `fields`，
    不改 begin/end 的既有语义。
    """
    match = MARKER_RE.match(line)
    if not match:
        return None
    name = match.group(1)
    rest = (match.group(2) or "").strip()
    tokens = rest.split()
    if tokens and tokens[0] in ("begin", "end"):
        marker = {"kind": tokens[0], "name": name}
        if tokens[0] == "end" and len(tokens) > 1:
            fields = dict(KV_RE.findall(" ".join(tokens[1:])))
            if fields:
                marker["fields"] = fields
        return marker
    if tokens and tokens[0].startswith("click="):
        raw_index = tokens[0].split("=", 1)[1]
        try:
            index = int(raw_index)
        except ValueError:
            index = 0
        page = next(
            (token.split("=", 1)[1] for token in tokens if token.startswith("page=")),
            "?",
        )
        return {"kind": "click", "name": name, "index": index, "page": page}
    return None


def analyze(frames_text: str, pacing_text: str = "") -> dict:
    """按文件顺序切段；帧行归属最近的未闭合段。"""
    segments: list[dict] = []
    all_frames: list[dict] = []
    clicks: list[dict] = []
    current: dict | None = None
    pending_click: dict | None = None

    for line in frames_text.splitlines():
        marker = parse_marker(line)
        if marker:
            if marker["kind"] == "begin":
                if current is not None:
                    current.setdefault("warnings", []).append("begin 未配对，强制收段")
                    segments.append(current)
                current = {"name": marker["name"], "frames": [], "warnings": []}
            elif marker["kind"] == "end":
                if current is not None and current["name"] == marker["name"]:
                    if marker.get("fields"):
                        current["stats"] = marker["fields"]
                    segments.append(current)
                    current = None
                elif current is not None:
                    current.setdefault("warnings", []).append(
                        f"end={marker['name']} 与当前段 {current['name']} 不匹配"
                    )
            else:
                pending_click = {
                    "name": marker["name"],
                    "index": marker["index"],
                    "page": marker["page"],
                }
            continue

        frame = parse_frame(line)
        if frame is None:
            continue
        all_frames.append(frame)
        if current is not None:
            current["frames"].append(frame)
        if pending_click is not None:
            clicks.append({**pending_click, "frame": frame})
            pending_click = None

    if current is not None:
        current.setdefault("warnings", []).append("日志结束时段未闭合")
        segments.append(current)

    hz_values = [
        float(value)
        for value in HZ_RE.findall(pacing_text)
        if float(value) > 0.0
    ]
    hz = max(hz_values) if hz_values else None
    threshold = 1000.0 / hz if hz else None

    surfaces: dict[str, list[dict]] = {}
    for frame in all_frames:
        surfaces.setdefault(frame["surface"], []).append(frame)

    return {
        "segments": segments,
        "frames": all_frames,
        "clicks": clicks,
        "hz": hz,
        "threshold": threshold,
        "surfaces": surfaces,
    }


def segment_stats(segment: dict, threshold: float | None) -> dict:
    frames = segment["frames"]
    quartets = {}
    for metric in METRICS:
        values = [f[metric] for f in frames if f[metric] is not None]
        quartets[metric] = quartet(values)
    totals = [f["total"] for f in frames if f["total"] is not None]
    drops = None
    dropped = 0
    if threshold is not None and totals:
        dropped = sum(1 for value in totals if value > threshold)
        drops = dropped / len(totals)
    dmg = [f["dmg"] for f in frames if f["dmg"] is not None]
    return {
        "name": segment["name"],
        "n": len(frames),
        "quartets": quartets,
        "drop": drops,
        "dropped": dropped,
        "drop_total": len(totals),
        "dmg_median": statistics.median(dmg) if dmg else None,
        "first_total": next(
            (f["total"] for f in frames if f["total"] is not None), None
        ),
        "stats": segment.get("stats", {}),
        "warnings": segment.get("warnings", []),
    }


def surface_rows(frames: dict[str, list[dict]]) -> list[dict]:
    rows = []
    for name, items in frames.items():
        rows.append(
            {
                "surface": name,
                "n": len(items),
                "encode": quartet([f["encode"] for f in items if f["encode"] is not None]),
                "submit": quartet([f["submit"] for f in items if f["submit"] is not None]),
                "total": quartet([f["total"] for f in items if f["total"] is not None]),
                "layer": name.startswith("layer"),
            }
        )
    rows.sort(key=lambda row: (-row["n"], row["surface"]))
    return rows


def fmt_quartet(value: dict | None) -> str:
    if value is None:
        return "未量"
    return (
        f"{value['p50']:.2f}/{value['p95']:.2f}/"
        f"{value['p99']:.2f}/{value['max']:.2f}"
    )


def fmt_amount(value: float | None) -> str:
    return "未量" if value is None else f"{value:.2f}"


def fmt_drop(stats: dict) -> str:
    if stats["drop"] is None:
        return "未量"
    return f"{stats['drop'] * 100:.2f}% ({stats['dropped']}/{stats['drop_total']})"


def fmt_with_unit(value: str | None, unit: str) -> str:
    """标记行里的已格式化数值 + 单位；缺失 / n/a → `n/a`。"""
    if value in (None, "", "n/a"):
        return "n/a"
    return f"{value} {unit}"


def measured(value: float | None, unit: str = "ms") -> str:
    return "未量" if value is None else f"{value:.2f} {unit}"


def judge_pf1(result: dict, stats: list[dict]) -> tuple[list[dict], int]:
    """按 pf-1 硬指标表逐项判门 → (rows, 退出码)。

    退出码：任一 ❌ → 1；只有 ✅ / ⚠️未量 → 0（未量不冒充达标，也不判失败）。
    """
    by_name: dict[str, dict] = {}
    for item in stats:
        by_name[item["name"]] = item  # 同名多段取最后一段：一次闸门每段只有一段。

    rows: list[dict] = []

    def add(metric: str, target: str, value: str, status: str, note: str = "") -> None:
        rows.append(
            {
                "metric": metric,
                "target": target,
                "measured": value,
                "status": status,
                "note": note,
            }
        )

    def verdict(ok: bool | None) -> str:
        if ok is None:
            return "⚠️未量"
        return "✅" if ok else "❌"

    labels = {"scroll": "滚动", "hover": "悬停", "nav": "导航转场"}

    # 每帧 CPU / GPU p99（三场景逐段）。
    for name in JUDGED_SEGMENTS:
        seg = by_name.get(name)
        cpu = None
        if seg and seg["quartets"]["cpu"]:
            cpu = seg["quartets"]["cpu"]["p99"]
        add(
            f"{labels[name]} 每帧 CPU p99",
            f"≤ {PF1['cpu_p99_ms']:.1f} ms",
            measured(cpu),
            verdict(None if cpu is None else cpu <= PF1["cpu_p99_ms"]),
            "" if cpu is not None else "该段没有 CPU 样本（segment 缺失或字段不全）",
        )
    for name in JUDGED_SEGMENTS:
        seg = by_name.get(name)
        gpu = None
        if seg and seg["quartets"]["gpu"]:
            gpu = seg["quartets"]["gpu"]["p99"]
        add(
            f"{labels[name]} GPU p99",
            f"≤ {PF1['gpu_p99_ms']:.1f} ms",
            measured(gpu),
            verdict(None if gpu is None else gpu <= PF1["gpu_p99_ms"]),
            "" if gpu is not None else "无 `gpu=` 样本（无时间戳查询能力 / GPU 路径未跑）",
        )

    # 漏帧率（阈值由 pacing 实测 hz 换算）。
    drop_note = (
        f"阈值 {result['threshold']:.2f} ms / {result['hz']:.1f} Hz 实测"
        if result["threshold"] and result["hz"]
        else "pacing 无 hz，无法换算阈值"
    )
    for name in JUDGED_SEGMENTS:
        seg = by_name.get(name)
        drop = seg["drop"] * 100.0 if seg and seg["drop"] is not None else None
        add(
            f"{labels[name]} 漏帧率",
            f"< {PF1['drop_pct']:.0f}%",
            "未量" if drop is None else f"{drop:.2f}%",
            verdict(None if drop is None else drop < PF1["drop_pct"]),
            drop_note,
        )

    # 悬停 dmg_pct 中位数。
    hover = by_name.get("hover")
    dmg = hover["dmg_median"] if hover else None
    add(
        "悬停 dmg_pct 中位数",
        f"< {PF1['hover_dmg_pct']:.0f}%",
        measured(dmg, "%"),
        verdict(None if dmg is None else dmg < PF1["hover_dmg_pct"]),
        "" if dmg is not None else "该段没有 dmg_pct 样本",
    )

    # 点侧栏 → 新页首帧 total（取各次点选的最大值；任一次超标即 ❌）。
    clicks = result["clicks"]
    totals = [
        click["frame"]["total"]
        for click in clicks
        if click["frame"]["total"] is not None
    ]
    if not totals:
        add(
            "点侧栏 → 新页首帧 total",
            f"≤ {PF1['nav_first_ms']:.1f} ms",
            "未量",
            "⚠️未量",
            "日志里没有 `# drive=nav click=` 标记或首帧无 total",
        )
    else:
        worst = max(totals)
        passed = sum(1 for value in totals if value <= PF1["nav_first_ms"])
        add(
            "点侧栏 → 新页首帧 total",
            f"≤ {PF1['nav_first_ms']:.1f} ms",
            measured(worst),
            verdict(worst <= PF1["nav_first_ms"]),
            f"{len(totals)} 次点选中最大；达标 {passed}/{len(totals)}",
        )

    # 非 Ether 合成器上的 CPU 光栅整页 layer* 子表面。
    layer_rows = [row for row in surface_rows(result["surfaces"]) if row["layer"]]
    layer_frames = sum(row["n"] for row in layer_rows)
    add(
        "CPU 光栅 layer* 子表面",
        f"{PF1['layer_frames']} 次",
        f"{layer_frames} 帧 / {len(layer_rows)} 个表面",
        verdict(layer_frames <= PF1["layer_frames"]),
        "layer* 表面 = CPU 光栅路径" if layer_frames else "未出现",
    )

    # 静置 10 s：出帧数 / CPU。
    idle = by_name.get("idle")
    if idle is None:
        add(
            "静置 10 s 出帧数",
            f"{PF1['idle_frames']} 帧",
            "未量",
            "⚠️未量",
            "日志里没有 idle 段（旧日志 / 闸门未跑 idle）",
        )
        add(
            "静置 10 s CPU",
            f"≤ {PF1['idle_cpu_pct']:.1f}%",
            "未量",
            "⚠️未量",
            "日志里没有 idle 段",
        )
    else:
        driver_frames = idle["stats"].get("frames")
        if driver_frames is None:
            note = "驱动未记 frames"
        elif driver_frames == str(idle["n"]):
            note = "驱动自记一致"
        else:
            note = f"驱动自记 frames={driver_frames}，与日志不一致"
        add(
            "静置 10 s 出帧数",
            f"{PF1['idle_frames']} 帧",
            f"{idle['n']} 帧（日志）",
            verdict(idle["n"] <= PF1["idle_frames"]),
            note,
        )
        cpu_pct = number(idle["stats"].get("cpu_pct"))
        add(
            "静置 10 s CPU",
            f"≤ {PF1['idle_cpu_pct']:.1f}%",
            measured(cpu_pct, "%"),
            verdict(None if cpu_pct is None else cpu_pct <= PF1["idle_cpu_pct"]),
            (
                "pf-1 目标 0%；CPU 取线程 schedstat 纳秒和（读不到时退回 /proc/self/stat，"
                "USER_HZ=100 的 1 tick=0.1% 只是回退口径）"
                if cpu_pct is not None
                else "idle end 缺 cpu_pct（段未闭合 / 旧日志）"
            ),
        )

    failed = any(row["status"] == "❌" for row in rows)
    return rows, (1 if failed else 0)


def render_judge(rows: list[dict], result: dict) -> list[str]:
    """判门表（Markdown 行）。阈值来源与退出码规则写在表头 / 表尾。"""
    lines = ["", "## 判门（pf-1 硬指标）", ""]
    if result["hz"]:
        lines.append(
            f"- 刷新率：{result['hz']:.1f} Hz（pacing 实测）→ 漏帧阈值 "
            f"{1000.0 / result['hz']:.2f} ms（不写死 120 Hz）"
        )
    else:
        lines.append("- 刷新率：未量（pacing 无 hz）→ 漏帧率无法判")
    lines.extend(
        [
            f"- 阈值来源：`docs/elegance/tasks/pf-1-perf-gate.md` §硬指标（脚本内 `PF1` 一处）",
            "",
            "| # | 指标 | 目标 | 实测 | 结论 |",
            "|---:|---|---|---|---|",
        ]
    )
    for index, row in enumerate(rows, 1):
        detail = row["measured"]
        if row["note"]:
            detail = f"{detail}（{row['note']}）"
        lines.append(
            f"| {index} | {row['metric']} | {row['target']} | {detail} | {row['status']} |"
        )
    ok = sum(1 for row in rows if row["status"] == "✅")
    bad = sum(1 for row in rows if row["status"] == "❌")
    unknown = sum(1 for row in rows if row["status"] == "⚠️未量")
    if bad:
        verdict = "不通过"
    elif unknown:
        # 未量不是达标：既不算失败（退出码 0），也不冒充通过。
        verdict = "部分未量（不作达标结论）"
    else:
        verdict = "通过"
    lines.extend(
        [
            "",
            f"**判门结果：{verdict}** — ✅ {ok} / ❌ {bad} / ⚠️未量 {unknown}；"
            f"任一 ❌ 退出码非 0（本次退出码 {1 if bad else 0}）。",
        ]
    )
    return lines


def render_idle(stats: list[dict]) -> list[str]:
    """静置段实测表（帧数 / CPU / 落定）。旧日志没有该段 → 未量。"""
    idle = next((item for item in stats if item["name"] == "idle"), None)
    lines = ["", "## 静置段（idle）", ""]
    if idle is None:
        lines.append(
            "未量（日志里没有 `# drive=idle begin` 标记；旧日志 / 闸门未跑 idle 段）"
        )
        return lines
    fields = idle["stats"]
    lines.extend(
        [
            "| 帧数（日志） | 驱动自记 frames | 墙钟 | CPU 时间 | CPU 占比 | busy tick | 落定 | 到上限 |",
            "|---:|---:|---:|---:|---:|---:|---:|---:|",
            "| {frames} | {driver} | {wall} | {cpu} | {pct} | {busy} | {settle} | {cap} |".format(
                frames=idle["n"],
                driver=fields.get("frames", "n/a"),
                wall=fmt_with_unit(fields.get("wall_ms"), "ms"),
                cpu=fmt_with_unit(fields.get("cpu_ms"), "ms"),
                pct=fmt_with_unit(fields.get("cpu_pct"), "%"),
                busy=fields.get("busy", "n/a"),
                settle=fmt_with_unit(fields.get("settle_ms"), "ms"),
                cap=fields.get("settle_cap", "n/a"),
            ),
        ]
    )
    notes: list[str] = []
    driver_frames = fields.get("frames")
    if driver_frames and driver_frames != "n/a" and driver_frames != str(idle["n"]):
        notes.append(
            f"驱动自记 frames={driver_frames} 与日志行数 {idle['n']} 不一致（以日志为准）"
        )
    busy = fields.get("busy")
    if busy not in (None, "n/a", "0"):
        notes.append(f"静置窗口内有 {busy} 次出帧请求（动画未完全静止，判读需留意）")
    if fields.get("settle_cap") == "1":
        notes.append("落定期到上限才开测（进入静置时动画未静止）")
    if notes:
        lines.extend(["", "告警："])
        lines.extend(f"- {note}" for note in notes)
    return lines

def render_summary(
    result: dict,
    frames_path: str,
    pacing_path: str,
    headless: bool = False,
    judge_rows: list[dict] | None = None,
) -> str:
    stats = [segment_stats(segment, result["threshold"]) for segment in result["segments"]]
    hz = result["hz"]
    lines = []
    if headless:
        # 首行必须是这句：headless 的合成器 / 光栅路径与真机不同，数字只用于回归。
        lines.extend(
            [
                "> **headless，不作真机结论**（隔离 sway + 软件光栅；数值仅用于回归与判门管线自检）",
                "",
            ]
        )
    lines.extend(
        [
            "# Kanesumi Gallery 性能闸门摘要",
            "",
            f"- 帧日志：`{frames_path}`",
            f"- pacing：`{pacing_path}`",
            f"- 帧数：{len(result['frames'])}（驱动段内 {sum(s['n'] for s in stats)}）",
            f"- 刷新率：{hz:.1f} Hz（pacing 最大值）" if hz else "- 刷新率：未量（pacing 无 hz）",
            f"- 漏帧阈值：{result['threshold']:.2f} ms" if result["threshold"] else "- 漏帧阈值：未量",
        ]
    )
    if judge_rows is not None:
        lines.extend(render_judge(judge_rows, result))
    lines.extend(
        [
            "",
            "## 驱动段",
            "",
            "每格为 p50/p95/p99/max（毫秒）；CPU = scene + encode + submit。",
            "",
            "| 段 | 帧数 | total | scene | encode | submit | cpu | gpu | 漏帧率 | dmg_pct 中位数 |",
            "|---|---:|---|---|---|---|---|---|---|---:|",
        ]
    )
    for item in stats:
        q = item["quartets"]
        lines.append(
            "| {name} | {n} | {total} | {scene} | {encode} | {submit} | {cpu} | "
            "{gpu} | {drop} | {dmg} |".format(
                name=item["name"],
                n=item["n"],
                total=fmt_quartet(q["total"]),
                scene=fmt_quartet(q["scene"]),
                encode=fmt_quartet(q["encode"]),
                submit=fmt_quartet(q["submit"]),
                cpu=fmt_quartet(q["cpu"]),
                gpu=fmt_quartet(q["gpu"]),
                drop=fmt_drop(item),
                dmg=fmt_amount(item["dmg_median"]),
            )
        )
    warnings = [w for item in stats for w in item["warnings"]]
    if warnings:
        lines.extend(["", "驱动段告警："])
        lines.extend(f"- {warning}" for warning in warnings)

    lines.extend(render_idle(stats))

    surfaces = surface_rows(result["surfaces"])
    layer_rows = [row for row in surfaces if row["layer"]]
    layer_frames = sum(row["n"] for row in layer_rows)
    lines.extend(
        [
            "",
            "## 表面",
            "",
            f"- `layer*` 子表面：{layer_frames} 帧 / {len(layer_rows)} 个表面"
            + ("（CPU 光栅路径的 encode 即光栅耗时）" if layer_frames else "（未出现）"),
            "",
            "| 表面 | 帧数 | encode p50/p99 | submit p50/p99 | total p50/p99 | 类型 |",
            "|---|---:|---|---|---|---|",
        ]
    )
    for row in surfaces:
        enc = row["encode"]
        sub = row["submit"]
        tot = row["total"]
        lines.append(
            "| {surface} | {n} | {encode} | {submit} | {total} | {kind} |".format(
                surface=row["surface"],
                n=row["n"],
                encode="未量" if enc is None else f"{enc['p50']:.2f}/{enc['p99']:.2f}",
                submit="未量" if sub is None else f"{sub['p50']:.2f}/{sub['p99']:.2f}",
                total="未量" if tot is None else f"{tot['p50']:.2f}/{tot['p99']:.2f}",
                kind="layer*" if row["layer"] else "主/弹层/浮层",
            )
        )

    lines.extend(["", "## 导航点选 → 首帧", ""])
    if not result["clicks"]:
        lines.append("未量（日志里没有 `# drive=nav click=` 标记）")
    else:
        lines.extend(
            [
                "| # | 目标页 | total | cpu | scene | encode | submit |",
                "|---:|---|---|---|---|---|---|",
            ]
        )
        for click in sorted(result["clicks"], key=lambda item: item["index"]):
            frame = click["frame"]
            lines.append(
                "| {index} | {page} | {total} | {cpu} | {scene} | {encode} | {submit} |".format(
                    index=click["index"],
                    page=click["page"],
                    total=fmt_amount(frame["total"]),
                    cpu=fmt_amount(frame["cpu"]),
                    scene=fmt_amount(frame["scene"]),
                    encode=fmt_amount(frame["encode"]),
                    submit=fmt_amount(frame["submit"]),
                )
            )

    lines.extend(
        [
            "",
            "## 口径",
            "",
            "- 漏帧率 = `total_ms > 1000/hz` 的帧占比；hz 取 pacing 日志最大值（多行取最大），不写死 120。",
            "- CPU = `scene + encode + submit`，不含 `tick` / 等缓冲 / `present`。",
            "- GPU = 帧行尾 `gpu=`。时间戳异步回读：写入的是**回读到该样本的那一帧**；"
            "实测滞后 1 个已渲染帧（第 N 行 ≈ 第 N-1 帧的提交；`GpuTimer::end` 先自增帧号再回读 "
            "`frame-2`），段边界最多错开 1 帧。无该字段 / `n/a` → 未量。",
            "- 静置段：帧数取 `# drive=idle begin` 与 `end` 之间的帧行数；CPU 占比取 `idle end` 的 "
            "`cpu_pct=`（线程 schedstat 纳秒和 ÷ 墙钟；读不到时退回 `/proc/self/stat`，USER_HZ=100）。",
            "- 旧日志（无 `gpu=` / 无 `dmg_pct=` / 无 idle 段）照常出表，对应列写「未量」；"
            "汇总器不编数。",
        ]
    )
    return "\n".join(lines) + "\n"


def check_required(result: dict, required: list[str]) -> list[str]:
    present = {
        segment["name"]
        for segment in result["segments"]
        if segment.get("frames")
    }
    return [name for name in required if name not in present]


def check_required_segments(result: dict, required: list[str]) -> list[str]:
    """只要求段标记存在（begin/end 均可），不要求有帧 —— 静置段的目标就是 0 帧。"""
    present = {segment["name"] for segment in result["segments"]}
    return [name for name in required if name not in present]


SAMPLE_FRAMES = """# kanesumi-harness proc=kanesumi-gallery t=1 msaa=1 gpu=ts canvas=2 one_canvas=on
t=900 proc=kanesumi-gallery role=Browser surface=main total_ms=999.00 tick=0.00 scene=99.00 encode=0.00 acquire=0.00 submit=0.00 present=0.00
t=901 proc=kanesumi-gallery role=Browser surface=layer7 total_ms=2.00 tick=0.00 scene=0.00 encode=3.00 acquire=0.00 submit=1.00 present=0.00
t=902 proc=kanesumi-gallery role=Browser surface=layer7 total_ms=2.00 tick=0.00 scene=0.00 encode=5.00 acquire=0.00 submit=1.00 present=0.00
# drive=scroll begin
t=1000 proc=kanesumi-gallery role=Browser surface=main total_ms=9.00 tick=0.00 scene=1.00 encode=2.00 acquire=0.00 submit=3.00 present=0.00 gpu=1.0 dmg_pct=4.0
t=1010 proc=kanesumi-gallery role=Browser surface=main total_ms=11.00 tick=0.00 scene=1.00 encode=2.00 acquire=0.00 submit=3.00 present=0.00 gpu=2.0 dmg_pct=6.0
t=1020 proc=kanesumi-gallery role=Browser surface=main total_ms=12.00 tick=0.00 scene=1.00 encode=2.00 acquire=0.00 submit=3.00 present=0.00 gpu=3.0 dmg_pct=8.0
t=1030 proc=kanesumi-gallery role=Browser surface=main total_ms=5.00 tick=0.00 scene=1.00 encode=2.00 acquire=0.00 submit=3.00 present=0.00 gpu=4.0 dmg_pct=10.0
# drive=scroll end
# drive=nav begin
# drive=nav click=1 page=button
t=1040 proc=kanesumi-gallery role=Browser surface=main total_ms=5.00 tick=0.00 scene=1.00 encode=1.00 acquire=0.00 submit=1.00 present=0.00 gpu=1.0 dmg_pct=2.0
# drive=nav end
"""
SAMPLE_PACING = """t=1 name="Browser:main" start_latency_ms=1.0 frames=4 drops=2 max_interval_ms=20.0 hitch_ms=0.0 hitch_ratio=0.0 sample_err_us=n/a hz=100.0 fb=0.00 cv=0.000 phase_int=n/a
"""

# pf-5 判门达标样本：120 Hz、三段 CPU/GPU 都低、悬停 dmg 5%、导航首帧 5 ms、
# 无 layer*、静置 0 帧 / 0.100%。逐行字段与 harness 的 spike_line 一致（gpu= 在行尾）。
FRAME_LINE = (
    "t={t} proc=kanesumi-gallery role=Browser surface=main total_ms={total:.2f} tick=0.10 "
    "scene={scene:.2f} encode=0.10 acquire=0.00 submit=0.10 present=0.10 cmds=10 up_bytes=0 "
    "up_images=0 up_glyphs=0 new_surface=0 inc=1 dmg_pct={dmg:.2f} content_ms=0.00 rows=0 "
    "scene_measure=0.00 scene_arrange=0.00 scene_paint=0.00 scene_compose=0.00 host_phases=off "
    "host_popup_motion=0.00 host_prep=0.00 host_frame=0.00 host_commit=0.00 host_a11y=0.00 "
    "host_popup_book=0.00 host_deliver=0.00 gpu={gpu}"
)
SAMPLE_JUDGE_FRAMES = "\n".join(
    [
        "# kanesumi-harness proc=kanesumi-gallery t=1 msaa=1 gpu=ts canvas=2 one_canvas=on",
        "# drive=scroll begin",
        FRAME_LINE.format(t=1000, total=1.0, scene=0.5, dmg=8.0, gpu="0.9"),
        FRAME_LINE.format(t=1010, total=1.0, scene=0.5, dmg=8.0, gpu="1.0"),
        FRAME_LINE.format(t=1020, total=1.0, scene=0.5, dmg=8.0, gpu="1.1"),
        "# drive=scroll end",
        "# drive=hover begin",
        FRAME_LINE.format(t=1030, total=1.0, scene=0.5, dmg=5.0, gpu="1.2"),
        FRAME_LINE.format(t=1040, total=1.0, scene=0.5, dmg=5.0, gpu="1.2"),
        FRAME_LINE.format(t=1050, total=1.0, scene=0.5, dmg=5.0, gpu="1.3"),
        "# drive=hover end",
        "# drive=nav begin",
        "# drive=nav click=1 page=button",
        FRAME_LINE.format(t=1060, total=5.0, scene=1.0, dmg=100.0, gpu="1.5"),
        FRAME_LINE.format(t=1070, total=1.0, scene=0.5, dmg=100.0, gpu="1.5"),
        "# drive=nav end",
        "# drive=idle begin",
        "# drive=idle end frames=0 wall_ms=10002 cpu_ms=10.00 cpu_pct=0.100 busy=0 settle_ms=500 settle_cap=0",
        "",
    ]
)
SAMPLE_JUDGE_PACING = 't=1 hz=120.0\n'

# 旧格式：无 gpu=、无 idle 段、无 dmg_pct（pf-1 之前的日志）。汇总照常，判门项写「未量」。
SAMPLE_LEGACY_FRAMES = """# kanesumi-harness proc=kanesumi-gallery t=1 msaa=n/a gpu=n/a canvas=1 one_canvas=off
# drive=scroll begin
t=1000 proc=kanesumi-gallery role=Browser surface=main total_ms=5.00 tick=0.50 scene=1.00 encode=1.00 acquire=0.00 submit=1.00 present=1.50
t=1010 proc=kanesumi-gallery role=Browser surface=main total_ms=6.00 tick=0.50 scene=1.00 encode=1.00 acquire=0.00 submit=1.00 present=2.50
# drive=scroll end
"""


def self_test() -> int:
    failures: list[str] = []

    def check(condition: bool, message: str) -> None:
        if not condition:
            failures.append(message)

    check(abs((percentile([1.0, 2.0, 3.0, 4.0], 0.50) or 0.0) - 2.5) < 1e-9, "p50")
    check(abs((percentile([1.0, 2.0, 3.0, 4.0], 0.95) or 0.0) - 3.85) < 1e-9, "p95")
    check(abs((percentile([1.0, 2.0, 3.0, 4.0], 0.99) or 0.0) - 3.97) < 1e-9, "p99")
    check(percentile([], 0.99) is None, "空样本应为 None")
    check(parse_frame("not a frame") is None, "非帧行不应被解析")
    check(parse_marker("# drive=scroll begin") == {"kind": "begin", "name": "scroll"}, "begin")
    check(parse_marker("# drive=scroll end") == {"kind": "end", "name": "scroll"}, "end")
    click_marker = parse_marker("# drive=nav click=1 page=button")
    check(click_marker is not None and click_marker["kind"] == "click", "click")

    result = analyze(SAMPLE_FRAMES, SAMPLE_PACING)
    check([s["name"] for s in result["segments"]] == ["scroll", "nav"], "段顺序")
    scroll = segment_stats(result["segments"][0], result["threshold"])
    check(scroll["n"] == 4, f"scroll 帧数 {scroll['n']}")
    check(abs((scroll["drop"] or 0.0) - 0.5) < 1e-9, f"漏帧率 {scroll['drop']}")
    check(scroll["dropped"] == 2 and scroll["drop_total"] == 4, "漏帧计数")
    check(scroll["dmg_median"] == 7.0, f"dmg 中位数 {scroll['dmg_median']}")
    gpu = scroll["quartets"]["gpu"]
    check(gpu is not None and abs(gpu["p50"] - 2.5) < 1e-9, "gpu p50")
    total = scroll["quartets"]["total"]
    check(total is not None and total["max"] == 12.0, "total max")

    layer_rows = [row for row in surface_rows(result["surfaces"]) if row["layer"]]
    check(len(layer_rows) == 1 and layer_rows[0]["n"] == 2, "layer* 表面")
    check(len(result["clicks"]) == 1, "导航点选首帧")
    check(result["clicks"][0]["frame"]["total"] == 5.0, "点选首帧 total")
    check(check_required(result, ["scroll", "nav"]) == [], "required 全在")
    check(check_required(result, ["scroll", "popup"]) == ["popup"], "缺段")
    text = render_summary(result, "frames.log", "pacing.log")
    check("| scroll | 4 |" in text, "summary scroll 行")
    check("layer7" in text and "导航点选" in text, "summary 表面/点选")

    # ── pf-5：gpu= / idle 段 / 判门 / 旧格式兼容 ──────────────────────────
    idle_marker = parse_marker(
        "# drive=idle end frames=0 wall_ms=10002 cpu_ms=10.00 cpu_pct=0.100 busy=0"
    )
    check(
        idle_marker is not None
        and idle_marker.get("fields", {}).get("cpu_pct") == "0.100",
        "idle end 行尾统计",
    )

    judged = analyze(SAMPLE_JUDGE_FRAMES, SAMPLE_JUDGE_PACING)
    check(
        [s["name"] for s in judged["segments"]] == ["scroll", "hover", "nav", "idle"],
        "判门样本段顺序",
    )
    judged_stats = [
        segment_stats(segment, judged["threshold"]) for segment in judged["segments"]
    ]
    idle_stats = next((s for s in judged_stats if s["name"] == "idle"), None)
    check(idle_stats is not None and idle_stats["n"] == 0, "idle 零帧")
    check(
        idle_stats is not None and idle_stats["stats"].get("cpu_pct") == "0.100",
        "idle cpu_pct 进统计",
    )
    rows, rc = judge_pf1(judged, judged_stats)
    check(rc == 0, f"达标样本应退出 0：{rc}")
    check(len(rows) == 14, f"判门行数 {len(rows)}")
    check(all(row["status"] != "❌" for row in rows), f"达标样本不应有 ❌：{rows}")
    check(all(row["status"] != "⚠️未量" for row in rows), f"达标样本不应有未量：{rows}")
    judged_text = render_summary(
        judged, "frames.log", "pacing.log", headless=True, judge_rows=rows
    )
    check(
        judged_text.startswith("> **headless，不作真机结论**"),
        "headless 必须写摘要首行",
    )
    check("## 判门（pf-1 硬指标）" in judged_text, "摘要含判门表")
    check("判门结果：通过" in judged_text, "判门通过标记")
    check("静置段（idle）" in judged_text and "0.100 %" in judged_text, "静置表")
    check("| scroll | 3 |" in judged_text, "gpu= 行进入段统计")

    # 不达标样本：滚动 CPU p99 抬高 + 静置段混入一帧。
    fail_text = SAMPLE_JUDGE_FRAMES.replace("scene=0.50", "scene=6.00", 1)
    fail_text = fail_text.replace(
        "# drive=idle begin\n",
        "# drive=idle begin\n"
        + FRAME_LINE.format(t=1080, total=1.0, scene=0.5, dmg=100.0, gpu="n/a")
        + "\n",
    )
    failed = analyze(fail_text, SAMPLE_JUDGE_PACING)
    failed_stats = [
        segment_stats(segment, failed["threshold"]) for segment in failed["segments"]
    ]
    failed_rows, failed_rc = judge_pf1(failed, failed_stats)
    check(failed_rc == 1, f"不达标样本应退出 1：{failed_rc}")
    check(
        sum(1 for row in failed_rows if row["status"] == "❌") >= 2,
        f"应至少两行 ❌（CPU + 静置）：{failed_rows}",
    )
    check(
        "判门结果：不通过" in render_summary(failed, "f", "p", judge_rows=failed_rows),
        "不通过标记",
    )

    # 旧格式（无 gpu= / 无 idle / 无 dmg_pct）照常出表，对应项未量。
    legacy = analyze(SAMPLE_LEGACY_FRAMES, "")
    legacy_stats = [segment_stats(segment, legacy["threshold"]) for segment in legacy["segments"]]
    check(legacy_stats[0]["n"] == 2, "旧格式帧数")
    check(legacy_stats[0]["quartets"]["gpu"] is None, "旧格式 gpu 未量")
    check(legacy_stats[0]["dmg_median"] is None, "旧格式 dmg 未量")
    legacy_rows, legacy_rc = judge_pf1(legacy, legacy_stats)
    check(legacy_rc == 0, f"未量不是失败：{legacy_rc}")
    check(any(row["status"] == "⚠️未量" for row in legacy_rows), "旧格式应有未量项")
    legacy_text = render_summary(legacy, "frames.log", "pacing.log")
    check("静置段（idle）" in legacy_text and "未量" in legacy_text, "旧格式照常出表")
    check(check_required_segments(legacy, ["idle"]) == ["idle"], "旧格式缺 idle 段")
    check(check_required_segments(judged, ["idle"]) == [], "有 idle 段标记")
    check(check_required(judged, ["scroll", "hover", "nav"]) == [], "判门样本段都有帧")
    check(check_required(judged, ["idle"]) == ["idle"], "idle 0 帧不算 --require 的帧")

    if failures:
        print("self-test FAILED:", file=sys.stderr)
        for failure in failures:
            print(f"- {failure}", file=sys.stderr)
        return 1
    print("self-test: ok")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="按驱动段汇总 Gallery frames 日志")
    parser.add_argument("frames", nargs="?", help="ether-harness-frames.log")
    parser.add_argument("--pacing", help="ether-harness-pacing.log（取 hz）")
    parser.add_argument("--out", help="写入 summary.md")
    parser.add_argument("--require", help="逗号分隔的必需段名（必须有帧）；缺段返回 2")
    parser.add_argument(
        "--require-segment",
        help="逗号分隔的必需段名（只要求标记存在，0 帧也算）；缺段返回 2",
    )
    parser.add_argument(
        "--judge",
        choices=["pf1"],
        help="按 pf-1 硬指标表判门；任一 ❌ 退出 1（阈值见脚本内 PF1）",
    )
    parser.add_argument(
        "--headless",
        action="store_true",
        help="摘要首行标注「headless，不作真机结论」",
    )
    parser.add_argument("--self-test", action="store_true", help="跑内置样本断言")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()
    if not args.frames:
        parser.error("需要 frames 日志路径（或 --self-test）")

    frames_path = Path(args.frames)
    if not frames_path.is_file():
        print(f"summarize: 帧日志不存在：{frames_path}", file=sys.stderr)
        return 2
    pacing_path = Path(args.pacing) if args.pacing else frames_path.with_name(
        "ether-harness-pacing.log"
    )
    pacing_text = pacing_path.read_text(encoding="utf-8") if pacing_path.is_file() else ""
    result = analyze(frames_path.read_text(encoding="utf-8"), pacing_text)
    stats = [segment_stats(segment, result["threshold"]) for segment in result["segments"]]
    judge_rows = None
    judge_rc = 0
    if args.judge:
        judge_rows, judge_rc = judge_pf1(result, stats)
    text = render_summary(
        result,
        str(frames_path),
        str(pacing_path),
        headless=args.headless,
        judge_rows=judge_rows,
    )
    if args.out:
        out = Path(args.out)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(text, encoding="utf-8")
    sys.stdout.write(text)

    if args.require:
        required = [name.strip() for name in args.require.split(",") if name.strip()]
        missing = check_required(result, required)
        if missing:
            print(
                "summarize: 驱动段没有帧：" + ",".join(missing),
                file=sys.stderr,
            )
            return 2
    if args.require_segment:
        required = [name.strip() for name in args.require_segment.split(",") if name.strip()]
        missing = check_required_segments(result, required)
        if missing:
            print(
                "summarize: 缺少驱动段标记：" + ",".join(missing),
                file=sys.stderr,
            )
            return 2
    return judge_rc


if __name__ == "__main__":
    raise SystemExit(main())
