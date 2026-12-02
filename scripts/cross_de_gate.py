#!/usr/bin/env python3
"""cross_de_gate.py —— tp-a7 跨桌面门的判门器。

读 `cross_de_gate.sh` 写的 `manifest.jsonl` 与各案例的 perf 日志，逐条判：

1. **截图**：剧本每一步都要有截图（六个必需步 + 深色前后对照的第二步）；
   声明的 `skipped` 逐条打印原因，不静默放过。
2. **退出码**：任一应用进程异常退出（含超时 124）即失败。
3. **帧耗时**：每个 perf 案例必须产出 `ether-harness-perf.log` 的 `surface=main` 行。
4. **阈值**：`<输出目录>/ether-baseline.json` 的 `frame_p95_ms`（同机 Ether 基线）存在时，
   该案例 frame p95 超过 2 倍即失败；不存在时该项显式 `skipped: Ether 基线未测`，不编数。

退出码：0 = 通过（可能含已声明的跳过）；1 = 有失败；2 = 用法/输入错误。
`--strict` 把「已声明的跳过」（含合成器 unavailable）也算失败 —— 给「一步不缺」的读法用。
"""
import json
import os
import sys

REQUIRED_STEPS = [
    "01-first-screen",
    "03-theme-dark",
    "04-dropdown",
    "05-hover-close",
    "06-maximized",
    "07-resize-800x600",
]
OPTIONAL_STEPS = ["02-theme-light"]
COMPOSITORS = ["sway", "weston", "kwin", "mutter"]
THRESHOLD_FACTOR = 2.0


def png_ok(path):
    try:
        with open(path, "rb") as f:
            head = f.read(8)
        return head == b"\x89PNG\r\n\x1a\n" and os.path.getsize(path) > 2048
    except OSError:
        return False


def triples(value):
    """`p50/p95/max` → (p50, p95, max)；缺值给 None。"""
    if not value or value == "n/a":
        return None
    parts = value.split("/")
    if len(parts) != 3:
        return None
    try:
        return tuple(float(p) for p in parts)
    except ValueError:
        return None


def parse_perf(log_path):
    """取最后一条 `surface=main` 的 perf 行（每 10 秒一行，最后一行覆盖尾部窗口）。"""
    if not os.path.exists(log_path):
        return None
    fields = {}
    header = {}
    with open(log_path, encoding="utf-8", errors="replace") as f:
        for line in f:
            line = line.strip()
            if line.startswith("#"):
                for token in line.split():
                    if "=" in token:
                        k, v = token.split("=", 1)
                        header[k] = v
                continue
            if "surface=main" in line and "frames=" in line:
                fields = {}
                for token in line.split():
                    if "=" in token:
                        k, v = token.split("=", 1)
                        fields[k] = v
    if not fields:
        return None
    return {
        "frames": int(fields.get("frames", 0) or 0),
        "render": triples(fields.get("render", "")),
        "raster": triples(fields.get("raster", "")),
        "commit": triples(fields.get("commit", "")),
        "frame": triples(fields.get("frame", "")),
        "present": triples(fields.get("present", "")),
        "gpu": fields.get("gpu", "n/a"),
        "msaa": header.get("msaa", "n/a"),
    }


def parse_pacing(path):
    """pacing 日志：逐帧一行，累计 drops 与最大帧间隔（有 wp_presentation 才有样本）。"""
    if not os.path.exists(path):
        return None
    drops = 0
    max_interval = 0.0
    lines = 0
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            if "drops=" not in line:
                continue
            lines += 1
            for token in line.split():
                if token.startswith("drops="):
                    try:
                        drops += int(token.split("=", 1)[1])
                    except ValueError:
                        pass
                elif token.startswith("max_interval_ms="):
                    try:
                        max_interval = max(max_interval, float(token.split("=", 1)[1]))
                    except ValueError:
                        pass
    if not lines:
        return None
    return {"drops": drops, "max_interval_ms": max_interval, "samples": lines}


def fmt(t):
    if not t:
        return "n/a"
    return f"{t[0]:.2f}/{t[1]:.2f}/{t[2]:.2f}"


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    outdir = os.path.abspath(argv[1])
    strict = "--strict" in argv[2:]
    manifest = os.path.join(outdir, "manifest.jsonl")
    if not os.path.exists(manifest):
        print(f"缺少清单 {manifest}（先跑 cross_de_gate.sh）")
        return 2

    entries = []
    with open(manifest, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            try:
                entries.append(json.loads(line))
            except json.JSONDecodeError:
                print(f"清单行不是 JSON，跳过：{line[:120]}")
    if not entries:
        print("清单为空")
        return 2

    def latest(kind, keyfields):
        """同一案例重复跑时后者覆盖前者（清单是追加写的，最后一次才是现状）。"""
        out = {}
        for e in entries:
            if e.get("kind") != kind:
                continue
            key = tuple(e.get(f) for f in keyfields)
            out[key] = e
        return list(out.values())

    header = next((e for e in entries if e.get("kind") == "header"), {})
    cases = latest("case", ("compositor", "renderer", "scale", "mode"))
    shots = latest("shot", ("compositor", "renderer", "scale", "step"))
    skips = [e for e in latest("step", ("compositor", "step")) if e.get("status") == "skipped"]
    perfs = latest("perf", ("compositor", "renderer", "scale"))

    failures, warned = [], []

    print("=" * 96)
    print("tp-a7 跨桌面门 · 判门")
    print(f"输出目录：{outdir}")
    print(f"应用：{header.get('app', '?')}    清单：{len(entries)} 条")
    print("=" * 96)

    # ── 1. 合成器可用性 ────────────────────────────────────────────────────
    print("\n[1] 合成器案例")
    comp_state = {}
    for comp in COMPOSITORS:
        rows = [c for c in cases if c.get("compositor") == comp]
        if not rows:
            comp_state[comp] = "未跑"
            print(f"  {comp:<8} 未跑（本次 --only 未包含）")
            continue
        bad = [r for r in rows if r.get("status") == "failed"]
        unavail = [r for r in rows if r.get("status") == "unavailable"]
        if bad:
            comp_state[comp] = "失败"
            failures.append(f"{comp}：{len(bad)} 个案例失败（{bad[0].get('reason', '')}）")
            print(f"  {comp:<8} 失败：{bad[0].get('reason', '')}")
        elif unavail and len(unavail) == len(rows):
            comp_state[comp] = "不可用"
            print(f"  {comp:<8} 不可用：{unavail[0].get('reason', '')}")
            if strict:
                failures.append(f"{comp}：不可用（--strict）")
        else:
            comp_state[comp] = "ok"
            print(f"  {comp:<8} ok（{len(rows)} 个案例）")

    # ── 2. 截图矩阵 ────────────────────────────────────────────────────────
    shots_unavailable = {
        c.get("compositor"): c.get("reason", "无头截图通道不可用")
        for c in cases
        if c.get("mode") == "shots" and c.get("status") == "unavailable"
    }
    print("\n[2] 剧本截图（ok=有图 / --=已声明跳过 / 缺=应有却没有）")
    steps = REQUIRED_STEPS + OPTIONAL_STEPS
    print("  " + "合成器".ljust(10) + "".join(f"{s.split('-')[0]} " for s in steps))
    skip_notes = []
    for comp in COMPOSITORS:
        if comp_state.get(comp) in ("未跑", None):
            continue
        line = f"  {comp:<10}"
        for step in steps:
            shot = next((s for s in shots if s.get("compositor") == comp and s.get("step") == step), None)
            skip = next((s for s in skips if s.get("compositor") == comp and s.get("step") == step), None)
            if shot and shot.get("status") == "ok" and png_ok(shot.get("path", "")):
                line += "ok "
            elif comp in shots_unavailable:
                line += "-- "
                if step == REQUIRED_STEPS[0]:
                    skip_notes.append(f"{comp} 全部步骤 skipped：{shots_unavailable[comp]}")
                    if strict:
                        failures.append(f"{comp}：截图通道不可用（--strict）")
            elif skip:
                line += "-- "
                if step in REQUIRED_STEPS:
                    skip_notes.append(f"{comp} {step} skipped：{skip.get('reason', '')}")
                    if strict:
                        failures.append(f"{comp} {step}：已声明跳过（--strict 视为失败）")
            else:
                line += "缺 "
                if step in REQUIRED_STEPS:
                    reason = (shot or {}).get("reason", "清单里没有该步")
                    failures.append(f"{comp} {step}：缺截图（{reason}）")
        print(line)
    for note in skip_notes:
        print(f"     - {note}")

    # ── 3. 帧耗时 ──────────────────────────────────────────────────────────
    print("\n[3] 帧耗时（ms，p50/p95/max；滚动长列表 10 秒窗口）")
    base_path = os.path.join(outdir, "ether-baseline.json")
    baseline = None
    if os.path.exists(base_path):
        try:
            baseline = json.load(open(base_path, encoding="utf-8")).get("frame_p95_ms")
        except (OSError, json.JSONDecodeError):
            baseline = None
    env_base = os.environ.get("ETHER_FRAME_P95_MS")
    if baseline is None and env_base:
        baseline = float(env_base)

    if not perfs:
        warned.append("本次没有 perf 案例（--no-perf）：未测帧耗时")
        print("  未跑帧耗时")
    else:
        head = "  合成器   渲染  倍率 frames  render            raster            commit            frame            呈现 掉帧  退出"
        print(head)
        seen = set()
        for p in sorted(perfs, key=lambda e: (e.get("compositor", ""), e.get("renderer", ""), e.get("scale", 0))):
            comp = p.get("compositor")
            key = (comp, p.get("renderer"), p.get("scale"))
            seen.add((comp, p.get("renderer")))
            stats = parse_perf(p.get("log", ""))
            pace = parse_pacing(p.get("pacing", ""))
            exit_code = p.get("exit")
            if exit_code != 0:
                failures.append(f"{comp} {p.get('renderer')} {p.get('scale')}x：应用退出码 {exit_code}")
            if not stats:
                failures.append(f"{comp} {p.get('renderer')} {p.get('scale')}x：没有 perf 行（应用未出帧或日志缺失）")
                print(f"  {comp:<8} {p.get('renderer', '?'):<5} {p.get('scale')}x  —— 无 perf 数据（退出码 {exit_code}）")
                continue
            p95 = stats["frame"][1] if stats["frame"] else None
            pace_str = f"{pace['drops']}" if pace else "n/a"
            print(
                f"  {comp:<8} {p.get('renderer', '?'):<5} {p.get('scale')}x {stats['frames']:>6}  "
                f"{fmt(stats['render']):<17} {fmt(stats['raster']):<17} {fmt(stats['commit']):<17} "
                f"{fmt(stats['frame']):<17} {p.get('presentation', '?'):<4} {pace_str:<4} {exit_code}"
            )
            if p95 is not None and baseline:
                limit = float(baseline) * THRESHOLD_FACTOR
                if p95 > limit:
                    failures.append(
                        f"{comp} {p.get('renderer')} {p.get('scale')}x：frame p95 {p95:.2f} ms > "
                        f"{THRESHOLD_FACTOR:g} × Ether 基线 {float(baseline):.2f} ms"
                    )

    if baseline:
        print(f"  阈值：frame p95 ≤ {THRESHOLD_FACTOR:g} × Ether 基线 {float(baseline):.2f} ms = "
              f"{float(baseline) * THRESHOLD_FACTOR:.2f} ms")
    else:
        print("  阈值：skipped —— Ether 基线未测（本机没有可比对 Ether 会话；见报告 §6）")
        print("        提供方式：<输出目录>/ether-baseline.json 的 {\"frame_p95_ms\": N}")

    # ── 4. 结论 ────────────────────────────────────────────────────────────
    print("\n[4] 结论")
    for w in warned:
        print(f"  ! {w}")
    if failures:
        for f in failures:
            print(f"  ✗ {f}")
        print(f"\n判门失败：{len(failures)} 项")
    else:
        print("  ✓ 通过（含上面逐条列出的已声明跳过项）")
    report = {
        "outdir": outdir,
        "strict": strict,
        "compositors": comp_state,
        "failures": failures,
        "warnings": warned,
        "baseline_frame_p95_ms": baseline,
        "pass": not failures,
    }
    with open(os.path.join(outdir, "gate_report.json"), "w", encoding="utf-8") as f:
        json.dump(report, f, ensure_ascii=False, indent=2)
    return 0 if not failures else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
