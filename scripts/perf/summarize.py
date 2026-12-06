#!/usr/bin/env python3
"""pf-1 性能汇总：把 ether-harness-frames.log 按驱动段切成 p50/p95/p99/max。

只读 harness 已有的日志格式；gallery 只往 frames 日志追加 `# drive=<段> begin/end`
标记行（以及导航点选标记），不改 harness 的写日志代码。

用法：
    python3 scripts/perf/summarize.py FRAMES [--pacing PACING] [--out SUMMARY]
    python3 scripts/perf/summarize.py --self-test

度量口径：
  - total = 帧日志的 total_ms（含 tick / 等缓冲 / present）。
  - cpu   = scene + encode + submit（判门用的「每帧 CPU」；不含 tick / present）。
  - gpu   = 帧日志有 gpu=/gpu_ms= 才量；当前 harness 的 frames 行没有该字段时写「未量」。
  - 漏帧率 = total_ms > 1000/hz 的帧占比；hz 取 pacing 日志里的最大值。
  - dmg_pct 中位数 = 帧日志有 dmg_pct= 才量，否则「未量」。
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
    """驱动标记行 → begin / end / click；其它 `# drive=` 诊断行忽略。"""
    match = MARKER_RE.match(line)
    if not match:
        return None
    name = match.group(1)
    rest = (match.group(2) or "").strip()
    tokens = rest.split()
    if tokens and tokens[0] in ("begin", "end"):
        return {"kind": tokens[0], "name": name}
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


def render_summary(result: dict, frames_path: str, pacing_path: str) -> str:
    stats = [segment_stats(segment, result["threshold"]) for segment in result["segments"]]
    hz = result["hz"]
    lines = [
        "# Kanesumi Gallery 性能闸门摘要",
        "",
        f"- 帧日志：`{frames_path}`",
        f"- pacing：`{pacing_path}`",
        f"- 帧数：{len(result['frames'])}（驱动段内 {sum(s['n'] for s in stats)}）",
        f"- 刷新率：{hz:.1f} Hz（pacing 最大值）" if hz else "- 刷新率：未量（pacing 无 hz）",
        f"- 漏帧阈值：{result['threshold']:.2f} ms" if result["threshold"] else "- 漏帧阈值：未量",
        "",
        "## 驱动段",
        "",
        "每格为 p50/p95/p99/max（毫秒）；CPU = scene + encode + submit。",
        "",
        "| 段 | 帧数 | total | scene | encode | submit | cpu | gpu | 漏帧率 | dmg_pct 中位数 |",
        "|---|---:|---|---|---|---|---|---|---|---:|",
    ]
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
            "- 漏帧率 = `total_ms > 1000/hz` 的帧占比；hz 取 pacing 日志最大值（多行取最大）。",
            "- CPU = `scene + encode + submit`，不含 `tick` / 等缓冲 / `present`。",
            "- 当前 harness 的 frames 行没有 `gpu=` / `dmg_pct=` 字段时，对应列写「未量」；"
            "汇总器不编数，也没有改 harness 的日志格式。",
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
    parser.add_argument("--require", help="逗号分隔的必需段名；缺段返回 2")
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
    text = render_summary(result, str(frames_path), str(pacing_path))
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
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
