#!/usr/bin/env python3
"""analyze.py —— tp-c4 文字栅格对拍的判读器。

输入：run.sh 产出的 <OUT>/shots/{gtk,qt,kanesumi}-{1x,2x}.png（纯白底 + 纯黑字）。
输出：<OUT>/metrics.json、histograms.csv、summary.txt、crops/、compare/。

口径（报告里必须与这里一致）：
- 每一行文字独立处理：先按行投影找到 10 条墨迹带（5 字号 × 中/英），
  再按列投影取得该渲染器的**墨迹包围盒**，按包围盒**左上角对齐**后比较。
  「像素差」= 任一 RGB 通道绝对差 > 8 的像素；占比分母是两图并集的矩形面积，
  另给一个以「任一方墨迹像素」为分母的数，便于看差异是否只在边缘。
- 灰度直方图只统计墨迹像素（灰度 < 245），16 个等宽 bin。
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

SIZES_PT = [9.0, 10.5, 12.0, 15.0, 20.0]
SCRIPTS = ["zh", "en"]
RENDERERS = ["kanesumi", "gtk", "qt"]
SCALES = {"1x": 1, "2x": 2}
EXPECTED_SIZE = {"1x": (1000, 760), "2x": (2000, 1520)}
BAND_THRESHOLD = 245      # 低于它算墨迹
DIFF_THRESHOLD = 8        # 通道差超过它算「不同像素」
LARGE_THRESHOLD = 64      # 明显差异（不是 AA 边缘的 1–2 级噪声）
MIN_BAND_HEIGHT = 3
MIN_BAND_INK = 20
HIST_BINS = 16
ALIGN_RADIUS = 3          # 整数平移配准搜索半径（px）
ALIGN_MARGIN = ALIGN_RADIUS


def die(msg: str) -> None:
    print(f"[analyze] 失败：{msg}", file=sys.stderr)
    raise SystemExit(2)


def find_bands(gray: np.ndarray) -> list[tuple[int, int]]:
    """按行投影找墨迹带；连续空白 >= 4 px 才算断行。"""
    ink_rows = (gray < BAND_THRESHOLD).sum(axis=1)
    bands: list[list[int]] = []
    start = None
    last_ink = None
    for y, count in enumerate(ink_rows):
        if count >= 1:
            if start is None:
                start = y
            last_ink = y
        elif start is not None and last_ink is not None and y - last_ink >= 4:
            bands.append([start, last_ink + 1])
            start = None
            last_ink = None
    if start is not None and last_ink is not None:
        bands.append([start, last_ink + 1])
    out = []
    for y0, y1 in bands:
        h = y1 - y0
        ink = int((gray[y0:y1] < BAND_THRESHOLD).sum())
        if h >= MIN_BAND_HEIGHT and ink >= MIN_BAND_INK:
            out.append((y0, y1))
    return out


def tight_crop(rgb: np.ndarray, y0: int, y1: int) -> np.ndarray:
    band = rgb[y0:y1]
    gray = band.mean(axis=2)
    cols = np.where((gray < BAND_THRESHOLD).sum(axis=0) >= 1)[0]
    rows = np.where((gray < BAND_THRESHOLD).sum(axis=1) >= 1)[0]
    if cols.size == 0 or rows.size == 0:
        die(f"空墨迹带 y={y0}..{y1}")
    x0, x1 = int(cols[0]), int(cols[-1]) + 1
    ry0, ry1 = int(rows[0]), int(rows[-1]) + 1
    return band[ry0:ry1, x0:x1]


def pad_union(crops: dict[str, np.ndarray]) -> tuple[int, int]:
    w = max(c.shape[1] for c in crops.values())
    h = max(c.shape[0] for c in crops.values())
    return w, h


def pad_with_margin(crop: np.ndarray, w: int, h: int) -> np.ndarray:
    m = ALIGN_MARGIN
    out = np.full((h + 2 * m, w + 2 * m, 3), 255, dtype=np.uint8)
    out[m : m + crop.shape[0], m : m + crop.shape[1]] = crop
    return out


def ink_mass(crop: np.ndarray) -> int:
    """墨量 = Σ(255 − 灰度)；与裁切框大小无关，用来比「同样的字画得有多黑」。"""
    gray = crop.mean(axis=2)
    return int((255.0 - gray).clip(0).sum())


def ink_mask(rgb: np.ndarray) -> np.ndarray:
    return rgb.mean(axis=2) < BAND_THRESHOLD


def shift_image(img: np.ndarray, dy: int, dx: int) -> np.ndarray:
    h, w = img.shape[:2]
    out = np.full_like(img, 255)
    ys0, ys1 = max(0, dy), min(h, h + dy)
    xs0, xs1 = max(0, dx), min(w, w + dx)
    out[ys0:ys1, xs0:xs1] = img[ys0 - dy : ys1 - dy, xs0 - dx : xs1 - dx]
    return out


def register(a: np.ndarray, b: np.ndarray) -> tuple[int, int, np.ndarray]:
    """整数平移配准：在 ±ALIGN_RADIUS 内找使墨迹平均绝对差最小的 (dy, dx)。

    为什么要配准：三方的基线 / 步进相位不同（hinting 把字形吸附到像素，未 hinting
    的保持小数位置），直接按包围盒左上比会把「半个像素的相位差」算成字形差。
    配准后的残差才是笔形 / 覆盖率差异；平移量本身也写进报告，它是可读的差异来源。
    """
    best = None
    for dy in range(-ALIGN_RADIUS, ALIGN_RADIUS + 1):
        for dx in range(-ALIGN_RADIUS, ALIGN_RADIUS + 1):
            shifted = shift_image(b, dy, dx)
            diff = np.abs(a.astype(np.int16) - shifted.astype(np.int16)).max(axis=2)
            union = ink_mask(a) | ink_mask(shifted)
            score = float(diff[union].mean()) if union.any() else 0.0
            if best is None or score < best[0]:
                best = (score, dy, dx, shifted)
    assert best is not None
    return best[1], best[2], best[3]


def pair_diff(a: np.ndarray, b: np.ndarray) -> dict:
    """a/b 已 pad 到同一尺寸（含配准边距）；返回配准后的通道差 / 占比。"""
    rect_w = a.shape[1] - 2 * ALIGN_MARGIN
    rect_h = a.shape[0] - 2 * ALIGN_MARGIN
    dy, dx, b_shifted = register(a, b)

    def core(img: np.ndarray) -> np.ndarray:
        return img[ALIGN_MARGIN : ALIGN_MARGIN + rect_h, ALIGN_MARGIN : ALIGN_MARGIN + rect_w]

    ca, cb = core(a), core(b_shifted)
    diff = np.abs(ca.astype(np.int16) - cb.astype(np.int16)).max(axis=2)
    changed = diff > DIFF_THRESHOLD
    large = diff > LARGE_THRESHOLD
    union_ink = ink_mask(ca) | ink_mask(cb)
    rect = diff.size
    ink_n = max(int(union_ink.sum()), 1)
    return {
        "align_shift": [dy, dx],
        "changed_px": int(changed.sum()),
        "large_changed_px": int(large.sum()),
        "rect_px": int(rect),
        "union_ink_px": int(union_ink.sum()),
        "ratio_rect": round(float(changed.sum()) / rect, 6),
        "ratio_ink": round(float(changed.sum()) / ink_n, 6),
        "large_ratio_rect": round(float(large.sum()) / rect, 6),
        "large_ratio_ink": round(float(large.sum()) / ink_n, 6),
        "max_channel_diff": int(diff.max()),
        "mean_abs_diff_ink": round(float(diff[union_ink].mean()), 3)
        if union_ink.any()
        else 0.0,
    }


def histogram(rgb: np.ndarray) -> list[float]:
    """墨迹像素灰度直方图（16 bin，百分比，按 0→255 排序）。"""
    gray = rgb.mean(axis=2)
    vals = gray[gray < BAND_THRESHOLD]
    if vals.size == 0:
        return [0.0] * HIST_BINS
    hist, _ = np.histogram(vals, bins=HIST_BINS, range=(0, 256))
    return [round(float(v) / vals.size * 100.0, 2) for v in hist]


def annotate_composite(crops: dict[str, np.ndarray], scale: int, out: Path) -> None:
    """三方并排、各自 4× 最近邻放大，供人眼判读。"""
    factor = 4
    zoomed = {
        k: Image.fromarray(v).resize(
            (v.shape[1] * factor, v.shape[0] * factor), Image.Resampling.NEAREST
        )
        for k, v in crops.items()
    }
    label_h = 18
    gap = 12
    width = sum(im.width for im in zoomed.values()) + gap * (len(zoomed) - 1)
    height = max(im.height for im in zoomed.values()) + label_h
    canvas = Image.new("RGB", (width, height), "white")
    draw = ImageDraw.Draw(canvas)
    try:
        font = ImageFont.truetype("/usr/share/fonts/noto/NotoSans-Regular.ttf", 12)
    except OSError:
        font = ImageFont.load_default()
    x = 0
    for name in RENDERERS:
        im = zoomed[name]
        canvas.paste(im, (x, label_h))
        draw.text((x + 2, 2), f"{name} ({scale}x, 400%)", fill="black", font=font)
        x += im.width + gap
    out.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(out)


def main() -> None:
    if len(sys.argv) != 2:
        die("用法：analyze.py <输出目录>")
    out = Path(sys.argv[1])
    shots = out / "shots"
    records: list[dict] = []
    hist_rows: list[list] = []
    band_report: dict[str, int] = {}
    scale_probe: dict[str, float] = {}

    # 2× 轮的 scale 缺陷证据：kanesumi-screen-2x.png 若是 1× 缓冲被合成器放大，
    # 每个 2×2 块内的 4 个像素完全相同。0.0 表示真 2× 光栅，1.0 表示整幅都是放大。
    screen2x = shots / "kanesumi-screen-2x.png"
    if screen2x.exists():
        arr = np.asarray(Image.open(screen2x).convert("RGB"))
        h2 = arr.shape[0] // 2 * 2
        w2 = arr.shape[1] // 2 * 2
        blocks = arr[:h2, :w2].reshape(h2 // 2, 2, w2 // 2, 2, 3)
        # (block_row, i, block_col, j, c) → 按块取 2×2 四像素，不能直接 reshape。
        blocks = blocks.transpose(0, 2, 1, 3, 4)
        flat = blocks.reshape(-1, 4, 3).astype(np.int16)
        equal = (flat.max(axis=1) == flat.min(axis=1)).all(axis=1)
        scale_probe["kanesumi-screen-2x.uniform_2x2_blocks"] = round(
            float(equal.mean()), 6
        )
        # 文字带内更干净：整幅可能混进合成器背景的 1 px 过渡，文字带里的块同率才是
        # 「1× 缓冲被放大」的直接证据。
        text_uniform = []
        for y0, y1 in find_bands(arr.mean(axis=2)):
            band = arr[y0:y1]
            bh, bw = band.shape[0] // 2 * 2, band.shape[1] // 2 * 2
            if bh == 0 or bw == 0:
                continue
            b = band[:bh, :bw].reshape(bh // 2, 2, bw // 2, 2, 3)
            b = b.transpose(0, 2, 1, 3, 4)
            f = b.reshape(-1, 4, 3).astype(np.int16)
            text_uniform.append(float(((f.max(axis=1) == f.min(axis=1)).all(axis=1)).mean()))
        if text_uniform:
            scale_probe["kanesumi-screen-2x.text_bands_uniform_min"] = round(
                min(text_uniform), 6
            )

    for scale_key in SCALES:
        imgs: dict[str, np.ndarray] = {}
        for name in RENDERERS:
            path = shots / f"{name}-{scale_key}.png"
            if not path.exists():
                die(f"缺少截图 {path}")
            im = Image.open(path).convert("RGB")
            if im.size != EXPECTED_SIZE[scale_key]:
                die(
                    f"{path.name} 尺寸 {im.size} 与预期 {EXPECTED_SIZE[scale_key]} 不符"
                    f"（合成器倍率没生效？）"
                )
            imgs[name] = np.asarray(im)
        # 全屏 App 必须覆盖整屏：四角应当是白底，否则说明截图混进了桌面。
        for name, arr in imgs.items():
            corners = [arr[2, 2], arr[2, -3], arr[-3, 2], arr[-3, -3]]
            if any(int(c.mean()) < 240 for c in corners):
                die(f"{name}-{scale_key}.png 角上不是白底，全屏未生效")

        per_image: dict[str, list[tuple[int, int]]] = {}
        for name, arr in imgs.items():
            gray = arr.mean(axis=2)
            bands = find_bands(gray)
            band_report[f"{name}-{scale_key}"] = len(bands)
            if len(bands) != len(SIZES_PT) * len(SCRIPTS):
                die(
                    f"{name}-{scale_key} 检出 {len(bands)} 条文字带，"
                    f"预期 {len(SIZES_PT) * len(SCRIPTS)} 条；行距或字号异常"
                )
            per_image[name] = bands

        for i in range(len(SIZES_PT) * len(SCRIPTS)):
            pt = SIZES_PT[i // 2]
            script = SCRIPTS[i % 2]
            crops = {
                name: tight_crop(imgs[name], *per_image[name][i]) for name in RENDERERS
            }
            w, h = pad_union(crops)
            padded = {name: pad_with_margin(c, w, h) for name, c in crops.items()}

            # 保存每方紧裁图，报告可复核。
            for name in RENDERERS:
                crop_dir = out / "crops" / scale_key
                crop_dir.mkdir(parents=True, exist_ok=True)
                Image.fromarray(crops[name]).save(
                    crop_dir / f"{i:02d}-{pt:g}pt-{script}-{name}.png"
                )

            hist = {}
            for name in RENDERERS:
                hist[name] = histogram(padded[name])
                hist_rows.append(
                    [scale_key, i, pt, script, name, *hist[name]]
                )

            pairs = {}
            for a, b in [("kanesumi", "gtk"), ("kanesumi", "qt"), ("gtk", "qt")]:
                pairs[f"{a}_vs_{b}"] = pair_diff(padded[a], padded[b])

            records.append(
                {
                    "scale": scale_key,
                    "line": i,
                    "pt": pt,
                    "script": script,
                    "crop_px": {"w": w, "h": h},
                    "ink_px": {n: int(ink_mask(crops[n]).sum()) for n in RENDERERS},
                    "ink_mass": {n: ink_mass(crops[n]) for n in RENDERERS},
                    "pairs": pairs,
                    "histogram": hist,
                }
            )

            if pt <= 10.5:
                annotate_composite(
                    crops,
                    SCALES[scale_key],
                    out / "compare" / f"zoom-{pt:g}pt-{script}-{scale_key}.png",
                )

    with (out / "histograms.csv").open("w", encoding="utf-8") as f:
        header = ["scale", "line", "pt", "script", "renderer"] + [
            f"bin{i:02d}" for i in range(HIST_BINS)
        ]
        f.write(",".join(header) + "\n")
        for row in hist_rows:
            f.write(",".join(str(v) for v in row) + "\n")

    # 辅助对照：GTK/Qt 在 hintstyle=none 下与 Kanesumi 的距离（只在 1×）。
    aux_names = ["gtk-nohint", "qt-nohint"]
    aux_records: list[dict] = []
    if all((shots / f"{n}-1x.png").exists() for n in aux_names) and (
        shots / "kanesumi-1x.png"
    ).exists():
        base = np.asarray(Image.open(shots / "kanesumi-1x.png").convert("RGB"))
        base_bands = find_bands(base.mean(axis=2))
        if len(base_bands) == len(SIZES_PT) * len(SCRIPTS):
            aux_imgs = {}
            for n in aux_names:
                arr = np.asarray(Image.open(shots / f"{n}-1x.png").convert("RGB"))
                bands = find_bands(arr.mean(axis=2))
                if len(bands) != len(SIZES_PT) * len(SCRIPTS):
                    die(f"{n}-1x 检出 {len(bands)} 条文字带，预期 10 条")
                aux_imgs[n] = (arr, bands)
            for i in range(len(SIZES_PT) * len(SCRIPTS)):
                pt = SIZES_PT[i // 2]
                script = SCRIPTS[i % 2]
                crops = {"kanesumi": tight_crop(base, *base_bands[i])}
                for n in aux_names:
                    arr, bands = aux_imgs[n]
                    crops[n] = tight_crop(arr, *bands[i])
                w, h = pad_union(crops)
                padded = {n: pad_with_margin(c, w, h) for n, c in crops.items()}
                pairs = {
                    f"kanesumi_vs_{n}": pair_diff(padded["kanesumi"], padded[n])
                    for n in aux_names
                }
                aux_records.append(
                    {
                        "scale": "1x",
                        "line": i,
                        "pt": pt,
                        "script": script,
                        "variant": "hintnone",
                        "crop_px": {"w": w, "h": h},
                        "ink_mass": {n: ink_mass(crops[n]) for n in crops},
                        "pairs": pairs,
                    }
                )

    (out / "metrics.json").write_text(
        json.dumps(
            {
                "band_counts": band_report,
                "scale_probe": scale_probe,
                "kanesumi_2x_source": "offscreen-snapshot"
                if (shots / "kanesumi-screen-2x.png").exists()
                else "compositor",
                "lines": records,
                "aux_hintnone": aux_records,
            },
            ensure_ascii=False,
            indent=2,
        ),
        encoding="utf-8",
    )

    # 汇总表：按字号把中/英两行合并，取最大值（更保守）。
    lines: list[str] = []
    lines.append("# tp-c4 文字栅格对拍汇总（自动生成）")
    lines.append("")
    lines.append(
        "对齐口径：每行先按墨迹包围盒左上裁切，再在 ±"
        f"{ALIGN_RADIUS}px 内做整数平移配准（最小化墨迹平均绝对差）；"
        f"「差异」= 任一 RGB 通道差 > {DIFF_THRESHOLD}，「显著差异」= > {LARGE_THRESHOLD}；"
        "占比分母 = 并集矩形面积。"
    )
    lines.append("")
    if "kanesumi-screen-2x.uniform_2x2_blocks" in scale_probe:
        lines.append(
            "2× 说明：屏幕图 `kanesumi-screen-2x.png` 的 2×2 块完全相同的比例 = "
            f"{scale_probe['kanesumi-screen-2x.uniform_2x2_blocks']:.2%}"
            "（1.0 = 1× 缓冲被合成器放大）；因此 2× 的 Kanesumi 数据改用同一引擎的"
            "离屏快照 `kanesumi-2x.png`，屏幕图只作缺陷证据。"
        )
        lines.append("")
    lines.append(
        "| 倍率 | 字号 pt | 行 | 对比 | 平移 dy,dx | 差异占比 | 占墨迹比 | 显著差异占比 "
        "| 最大通道差 | 墨量 K/G/Q |"
    )
    lines.append("|---|---|---|---|---|---|---|---|---|---|")
    for r in records:
        for pair, d in r["pairs"].items():
            lines.append(
                "| {scale} | {pt:g} | {script} | {pair} | {dy},{dx} | {ratio_rect:.4%} | "
                "{ratio_ink:.4%} | {large:.4%} | {max_channel_diff} | {k}/{g}/{q} |".format(
                    scale=r["scale"],
                    pt=r["pt"],
                    script=r["script"],
                    pair=pair.replace("_vs_", " vs "),
                    dy=d["align_shift"][0],
                    dx=d["align_shift"][1],
                    ratio_rect=d["ratio_rect"],
                    ratio_ink=d["ratio_ink"],
                    large=d["large_ratio_rect"],
                    max_channel_diff=d["max_channel_diff"],
                    k=r["ink_mass"]["kanesumi"],
                    g=r["ink_mass"]["gtk"],
                    q=r["ink_mass"]["qt"],
                )
            )
    if aux_records:
        lines.append("")
        lines.append("## 辅助对照（1×，fontconfig hintstyle=none）")
        lines.append("")
        lines.append("| 字号 pt | 行 | 对比 | 平移 dy,dx | 差异占比 | 显著差异占比 | 最大通道差 | 墨量 K/对照 |")
        lines.append("|---|---|---|---|---|---|---|---|")
        for r in aux_records:
            for pair, d in r["pairs"].items():
                other = pair.replace("kanesumi_vs_", "")
                lines.append(
                    "| {pt:g} | {script} | {pair} | {dy},{dx} | {rect:.4%} | {large:.4%} | "
                    "{mx} | {k}/{o} |".format(
                        pt=r["pt"],
                        script=r["script"],
                        pair=pair.replace("_vs_", " vs "),
                        dy=d["align_shift"][0],
                        dx=d["align_shift"][1],
                        rect=d["ratio_rect"],
                        large=d["large_ratio_rect"],
                        mx=d["max_channel_diff"],
                        k=r["ink_mass"]["kanesumi"],
                        o=r["ink_mass"][other],
                    )
                )

    (out / "summary.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("[analyze] 完成；metrics.json / histograms.csv / summary.txt 已写出")


if __name__ == "__main__":
    main()
