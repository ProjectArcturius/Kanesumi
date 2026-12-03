#!/usr/bin/env python3
"""cross_de_shot.py —— tp-a7 跨桌面门的截图后端。

三种合成器各有一条路：
- `weston`：`weston-screenshooter`（合成器自带接口，在输出目录里落 PNG）；
- `sway`：`grim`（wlr-screencopy，外部命令，由 cross_de_gate.sh 直接调）；
- `kwin`：`org.kde.KWin.ScreenShot2` D-Bus（fd 传原始像素，本脚本解码成 PNG）；
- `mutter`：无通道（gnome-shell 的 `ScreenshotArea` 拒绝非 shell 调用者，见报告 §3）。

用法：
    cross_de_shot.py kwin <out.png>
    cross_de_shot.py pillow <display> <out.png>     # Xvfb 整屏抓图（嵌套合成器兜底）
    cross_de_shot.py wcheck <file>                  # 极小的完整性检查：PNG 头 + 非空
"""
import os
import struct
import sys


def shot_pillow(display, path):
    from PIL import ImageGrab
    img = ImageGrab.grab(xdisplay=display)
    img.save(path)
    print(f"{path} {img.size[0]}x{img.size[1]}")


def shot_kwin(path):
    import dbus
    from dbus.mainloop.glib import DBusGMainLoop
    from PIL import Image

    DBusGMainLoop(set_as_default=True)
    bus = dbus.SessionBus()
    obj = bus.get_object("org.kde.KWin.ScreenShot2", "/org/kde/KWin/ScreenShot2")
    iface = dbus.Interface(obj, "org.kde.KWin.ScreenShot2")
    r, w = os.pipe()
    options = dbus.Dictionary(
        {
            "include-cursor": dbus.Boolean(False),
            "native-resolution": dbus.Boolean(True),
        },
        signature="sv",
    )
    results = iface.CaptureWorkspace(options, dbus.types.UnixFd(w))
    os.close(w)
    meta = {str(k): v for k, v in results.items()}
    raw = b""
    while True:
        chunk = os.read(r, 1 << 20)
        if not chunk:
            break
        raw += chunk
    os.close(r)
    w_px = int(meta.get("width", 0))
    h_px = int(meta.get("height", 0))
    stride = int(meta.get("stride", 0))
    fmt = int(meta.get("format", 0))
    if not raw or not w_px or not h_px or stride < w_px * 4:
        raise SystemExit(f"KWin 截图数据异常：meta={meta} bytes={len(raw)}")
    data = b"".join(raw[y * stride:y * stride + w_px * 4] for y in range(h_px))
    if fmt in (16, 17, 6):        # Format_RGBX8888 / RGBA8888 / RGBA8888_Premultiplied
        img = Image.frombytes("RGBA", (w_px, h_px), data)
    elif fmt in (4, 5):           # Format_ARGB32 / ARGB32_Premultiplied（内存 B,G,R,A）
        img = Image.frombytes("RGBA", (w_px, h_px), data)
        b, g, r2, a = img.split()
        img = Image.merge("RGBA", (r2, g, b, a))
    else:
        raise SystemExit(f"未知 QImage 格式 {fmt}")
    img.save(path)
    print(f"{path} {w_px}x{h_px}")


def redcheck(path):
    """关闭键悬停态是 error_fill 红底；统计红色像素，够多即认为命中了热区。"""
    from PIL import Image
    im = Image.open(path).convert("RGB")
    n = 0
    px = im.load()
    for y in range(0, im.size[1], 2):
        for x in range(0, im.size[0], 2):
            r, g, b = px[x, y]
            if r > 140 and r - g > 50 and r - b > 50:
                n += 1
                if n >= 30:
                    return True
    return False


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    cmd = sys.argv[1]
    if cmd == "kwin":
        shot_kwin(sys.argv[2])
    elif cmd == "pillow":
        shot_pillow(sys.argv[2], sys.argv[3])
    elif cmd == "redcheck":
        raise SystemExit(0 if redcheck(sys.argv[2]) else 1)
    elif cmd == "wcheck":
        with open(sys.argv[2], "rb") as f:
            head = f.read(8)
        ok = head == b"\x89PNG\r\n\x1a\n" and os.path.getsize(sys.argv[2]) > 2048
        print(f"{sys.argv[2]} {'ok' if ok else 'bad'}")
        raise SystemExit(0 if ok else 1)
    else:
        raise SystemExit(f"未知子命令 {cmd}")


if __name__ == "__main__":
    main()
