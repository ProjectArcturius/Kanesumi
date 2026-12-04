# DirectWrite 基准 vs Kanesumi 2× 六行墨量对比（2026-12-04，裁定 Ether DECISIONS_2026-12-04 §1）。
# 墨量口径与 Ether docs/research/fw1/tune_compare.py 的 measure_ours 相同：
# 近黑像素（luma<70）定行带，上下扩 4，横向取非白（<250）紧包围盒，盒内 (255−luma)/255 均值。
# 深色底（浅字）先反相再量，与 dark_ink_2026-12-04 同口径。
# 用法：python3 dw_compare.py <dw_root> <kanesumi_light_dir> [kanesumi_dark_dir]
import json
import pathlib
import sys

import numpy as np
from PIL import Image

ROWS = ["header", "title", "subtitle", "base", "body", "caption"]


def luma(img, invert):
    a = np.asarray(img.convert("RGB")).astype(np.float32)
    lum = 0.299 * a[:, :, 0] + 0.587 * a[:, :, 1] + 0.114 * a[:, :, 2]
    return 255.0 - lum if invert else lum


def bands(mask, gap=6):
    ys = np.where(mask.any(axis=1))[0]
    if len(ys) == 0:
        return []
    out, start, prev = [], ys[0], ys[0]
    for y in ys[1:]:
        if y - prev > gap:
            out.append((start, prev))
            start = y
        prev = y
    out.append((start, prev))
    return out


def ink(path, invert):
    lum = luma(Image.open(path), invert)
    bs = bands(lum < 70.0)
    y0, y1 = bs[0][0], bs[-1][1]
    yy0, yy1 = max(0, y0 - 4), min(lum.shape[0] - 1, y1 + 4)
    xs = np.where((lum[yy0 : yy1 + 1, :] < 250.0).any(axis=0))[0]
    region = lum[yy0 : yy1 + 1, int(xs.min()) : int(xs.max()) + 1]
    return float(((255.0 - region) / 255.0).mean())


def series(d, invert):
    d = pathlib.Path(d)
    return [ink(d / f"row_{i}_{n}.png", invert) for i, n in enumerate(ROWS)]


dw = pathlib.Path(sys.argv[1])
k_light = sys.argv[2]
k_dark = sys.argv[3] if len(sys.argv) > 3 else None
res = {
    "dw_noto_light": series(dw / "noto-light", False),
    "dw_yahei_light": series(dw / "yahei-light", False),
    "dw_noto_dark": series(dw / "noto-dark", True),
    "dw_yahei_dark": series(dw / "yahei-dark", True),
    "k_light": series(k_light, False),
}
if k_dark:
    res["k_dark"] = series(k_dark, True)

print(f"{'行':<9}{'DW Noto':>9}{'DW 雅黑':>9}{'K 当前':>9}{'K/DWNoto':>10}{'K/DW雅黑':>10}{'雅黑/Noto':>10}")
for i, n in enumerate(ROWS):
    a, b, k = res["dw_noto_light"][i], res["dw_yahei_light"][i], res["k_light"][i]
    print(f"{n:<9}{a:>9.4f}{b:>9.4f}{k:>9.4f}{k / a:>10.3f}{k / b:>10.3f}{b / a:>10.3f}")
if k_dark:
    print("深色（反相后）")
    for i, n in enumerate(ROWS):
        a, b, k = res["dw_noto_dark"][i], res["dw_yahei_dark"][i], res["k_dark"][i]
        print(f"{n:<9}{a:>9.4f}{b:>9.4f}{k:>9.4f}{k / a:>10.3f}{k / b:>10.3f}{b / a:>10.3f}")
print(json.dumps(res))
