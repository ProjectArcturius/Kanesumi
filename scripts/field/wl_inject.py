#!/usr/bin/env python3
"""wl_inject.py —— 向**门自己起的**无头合成器注入指针 / 键盘事件（tp-a8 实机补验用）。

为什么手写 Wayland 线协议、不引依赖（参 docs/third_party/reports/tp-a8.md §二）：
- 任务书不许新增依赖、不许装系统包。本机没有 wtype / ydotool 可用（ydotool 要 root 的
  ydotoold 与 /dev/uinput，会碰到在用的会话），也没有 wlr-protocols 的 XML 与客户端。
- 只用两条**测试专用**协议：`zwlr_virtual_pointer_v1`（sway / wlroots）与
  `org_kde_kwin_fake_input`（KWin）。两者都是合成器自己广告的接口，事件只落到本脚本连上的
  那一台无头合成器里，不会进入用户的 Plasma 会话。
- 线协议只用到「注册表 + 十几个请求」，手写比引 wayland-scanner 生成 C 更省事，也不必编译。

硬约束（与 run_all.sh 一致）：只连 `--socket` 指定的 Wayland socket，绝不连
`$WAYLAND_DISPLAY`（那会是在用会话）；脚本自己 `env -i` 起合成器时也一样。

用法：
  wl_inject.py --socket <名> [--runtime-dir <目录>] move <x> <y>
  wl_inject.py ... click <x> <y> [--button left|middle|right]
  wl_inject.py ... drag <x1> <y1> <x2> <y2> [--steps N] [--hold S]
  wl_inject.py ... type <文本>
  wl_inject.py ... key <ctrl+c|Return|Tab|...>
坐标是合成器全局坐标（逻辑像素）。退出码：0 成功，2 环境/协议不支持，3 协议错误。
"""

import argparse
import ctypes
import errno
import os
import socket
import struct
import sys
import time

# ── Wayland 线协议 ────────────────────────────────────────────────────────────

WL_DISPLAY = 1

# wl_display 请求：0 sync(new_id) / 1 get_registry(new_id)
# wl_registry 请求：0 bind(name, interface, version, new_id)
# 各测试协议请求的 opcode 逐条抄自协议 XML（见报告 §二 的来源说明）：
WLR_POINTER_MANAGER = {  # zwlr_virtual_pointer_manager_v1 v2
    "create_virtual_pointer": 0,      # (seat, new_id)
}
WLR_POINTER = {  # zwlr_virtual_pointer_v1 v2
    "motion": 0,                       # (time, dx, dy) fixed
    "motion_absolute": 1,              # (time, x, y, x_extent, y_extent)
    "button": 2,                       # (time, button, state)
    "axis": 3,                         # (time, axis, value)
    "frame": 4,
}
WLR_KEYBOARD_MANAGER = {"create_virtual_keyboard": 0}  # (seat, new_id)
WLR_KEYBOARD = {
    "keymap": 0,     # (format, fd, size)
    "key": 1,        # (time, key, state)
    "modifiers": 2,  # (depressed, latched, locked, group)
}
KDE_FAKE_INPUT = {  # org_kde_kwin_fake_input v5，按 XML 顺序
    "authenticate": 0,           # (application, reason)
    "pointer_motion": 1,         # (dx, dy) fixed
    "button": 2,                 # (button, state)
    "axis": 3,                   # (axis, value)
    "touch_down": 4,
    "touch_motion": 5,
    "touch_up": 6,
    "touch_cancel": 7,
    "touch_frame": 8,
    "pointer_motion_absolute": 9,  # (x, y) fixed
    "keyboard_key": 10,            # (keycode, state)
    "destroy": 11,
}

BTN = {"left": 0x110, "right": 0x111, "middle": 0x112}
STATE = {"released": 0, "pressed": 1}
# UWP 无关：只有测试要用的几个键。keycode 是 Linux evdev code（xkb keycode - 8）。
KEYS = {
    "a": 30, "b": 48, "c": 46, "d": 32, "e": 18, "f": 33, "g": 34, "h": 35,
    "i": 23, "j": 36, "k": 37, "l": 38, "m": 50, "n": 49, "o": 24, "p": 25,
    "q": 16, "r": 19, "s": 31, "t": 20, "u": 22, "v": 47, "w": 17, "x": 45,
    "y": 21, "z": 44, "space": 57, "Return": 28, "Tab": 15, "BackSpace": 14,
    "Delete": 111, "Home": 102, "End": 107, "ctrl": 29, "shift": 42,
}
MODS = {"shift": 1, "ctrl": 4}


def _pad4(n):
    return (n + 3) & ~3


class Wire:
    """最小的 Wayland 客户端：发请求、读事件，只实现本脚本要用的部分。"""

    def __init__(self, socket_name, runtime_dir):
        path = os.path.join(runtime_dir, socket_name)
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        try:
            self.sock.connect(path)
        except OSError as e:
            raise SystemExit(f"connect({path}) 失败：{e}")
        self.sock.settimeout(2.0)
        self.next_id = 2
        self.registry = None
        self.globals = {}
        self.done = 0
        self.error = None
        self.buf = b""

    # —— 发送 ——
    def alloc(self):
        i = self.next_id
        self.next_id += 1
        return i

    def send(self, obj, opcode, payload, fds=None):
        size = 8 + len(payload)
        self.sock.sendall(struct.pack("<II", obj, (size << 16) | opcode) + payload)
        if fds:
            # fd 只能随 sendmsg 发；本脚本只有 keymap 一条消息带 fd，单独走 send_fd。
            raise AssertionError("用 send_fd")

    def send_fd(self, obj, opcode, payload, fd):
        size = 8 + len(payload)
        head = struct.pack("<II", obj, (size << 16) | opcode) + payload
        self.sock.sendmsg([head], [(socket.SOL_SOCKET, socket.SCM_RIGHTS, struct.pack("<i", fd))])

    def flush(self):
        pass  # 直接 sendall，不需要额外 flush

    # —— 编解码 ——
    @staticmethod
    def u32(v):
        return struct.pack("<I", v & 0xFFFFFFFF)

    @staticmethod
    def fixed(v):
        return struct.pack("<i", int(round(v * 256)))

    @staticmethod
    def string(s):
        b = s.encode() + b"\0"
        return struct.pack("<I", len(b)) + b + b"\0" * (_pad4(len(b)) - len(b))

    # —— 接收 ——
    def _pump(self, deadline):
        while time.time() < deadline:
            if self.error:
                raise SystemExit(self.error)
            if self.done:
                return
            try:
                data = self.sock.recv(65536)
            except socket.timeout:
                continue
            if not data:
                raise SystemExit("合成器关闭了连接")
            self.buf += data
            self._dispatch()

    def _dispatch(self):
        while len(self.buf) >= 8:
            obj, word = struct.unpack_from("<II", self.buf, 0)
            size = word >> 16
            opcode = word & 0xFFFF
            if size < 8 or len(self.buf) < size:
                return
            body = self.buf[8:size]
            self.buf = self.buf[size:]
            self._event(obj, opcode, body)

    def _event(self, obj, opcode, body):
        if obj == WL_DISPLAY:
            if opcode == 0:  # error
                code, = struct.unpack_from("<I", body, 0)
                msg = body[8:-1].decode("utf-8", "replace")
                self.error = f"wayland 协议错误 {code}: {msg}"
            return
        if obj == self.registry and self.registry is not None:
            if opcode == 0:  # global(name, interface, version)
                name, = struct.unpack_from("<I", body, 0)
                n, = struct.unpack_from("<I", body, 4)
                iface = body[8:8 + n - 1].decode()
                ver, = struct.unpack_from("<I", body, 8 + _pad4(n))
                self.globals[iface] = (name, ver)
            return
        if opcode == 0 and obj != self.registry:
            # wl_callback.done(serial)
            self.done += 1

    def roundtrip(self):
        cb = self.alloc()
        self.done = 0
        self.send(WL_DISPLAY, 0, self.u32(cb))
        self._pump(time.time() + 5.0)
        if not self.done:
            raise SystemExit("roundtrip 超时（合成器无响应）")

    def bind(self, iface, version=None):
        if iface not in self.globals:
            return None, None
        name, ver = self.globals[iface]
        v = min(ver, version) if version else ver
        oid = self.alloc()
        self.send(self.registry, 0, self.u32(name) + self.string(iface) + self.u32(v) + self.u32(oid))
        return oid, v


# ── 两条注入后端 ──────────────────────────────────────────────────────────────


class Injector:
    def __init__(self, socket_name, runtime_dir):
        self.w = Wire(socket_name, runtime_dir)
        self.w.registry = self.w.alloc()
        self.w.send(WL_DISPLAY, 1, self.w.u32(self.w.registry))
        self.w.roundtrip()
        self.globals = dict(self.w.globals)
        self.seat = None
        if "wl_seat" in self.globals:
            self.seat = self.w.bind("wl_seat", 1)[0]
        self.mode = None        # 指针后端："wlr" / "kde"
        self.kb_mode = None     # 键盘后端："wlr" / "kde"
        self.ptr = None
        self.kb = None

    # —— 指针后端 ——
    def use_wlr_pointer(self):
        mgr = self.w.bind("zwlr_virtual_pointer_manager_v1", 2)[0]
        if not mgr:
            return False
        ptr = self.w.alloc()
        w = self.w
        seat = self.seat or 0
        w.send(mgr, WLR_POINTER_MANAGER["create_virtual_pointer"],
               w.u32(seat) + w.u32(ptr))
        self.ptr = ptr
        self.mode = "wlr"
        return True

    def use_kde_fake_input(self, app="kanesumi-field", reason="tp-a8 无头验收"):
        fi = self.w.bind("org_kde_kwin_fake_input", 5)[0]
        if not fi:
            return False
        w = self.w
        w.send(fi, KDE_FAKE_INPUT["authenticate"], w.string(app) + w.string(reason))
        time.sleep(0.3)
        self.ptr = fi
        self.mode = "kde"
        return True

    def pointer_mode(self):
        if self.mode:
            return self.mode
        if "zwlr_virtual_pointer_manager_v1" in self.globals and self.use_wlr_pointer():
            return "wlr"
        if "org_kde_kwin_fake_input" in self.globals and self.use_kde_fake_input():
            return "kde"
        return None

    def _frame(self):
        if self.mode == "wlr":
            self.w.send(self.ptr, WLR_POINTER["frame"], b"")

    def move(self, x, y, extent=(4096, 4096)):
        if self.pointer_mode() == "wlr":
            w = self.w
            w.send(self.ptr, WLR_POINTER["motion_absolute"],
                   w.u32(int(time.monotonic() * 1000)) + w.u32(int(x)) + w.u32(int(y))
                   + w.u32(extent[0]) + w.u32(extent[1]))
            self._frame()
        elif self.mode == "kde":
            w = self.w
            w.send(self.ptr, KDE_FAKE_INPUT["pointer_motion_absolute"], w.fixed(x) + w.fixed(y))
        else:
            raise SystemExit("没有可用的指针注入口")

    def button(self, which, pressed):
        if not self.pointer_mode():
            raise SystemExit("没有可用的指针注入口")
        if self.mode == "wlr":
            w = self.w
            w.send(self.ptr, WLR_POINTER["button"],
                   w.u32(int(time.monotonic() * 1000)) + w.u32(BTN[which]) + w.u32(1 if pressed else 0))
            self._frame()
        else:
            w = self.w
            w.send(self.ptr, KDE_FAKE_INPUT["button"], w.u32(BTN[which]) + w.u32(1 if pressed else 0))

    # —— 键盘后端（只有 wlr 有；KWin 的 keyboard_key 也能用）——
    def keyboard_mode(self):
        if self.kb_mode:
            return self.kb_mode
        if "zwp_virtual_keyboard_manager_v1" in self.globals and self.seat:
            mgr = self.w.bind("zwp_virtual_keyboard_manager_v1", 1)[0]
            kb = self.w.alloc()
            self.w.send(mgr, WLR_KEYBOARD_MANAGER["create_virtual_keyboard"],
                        self.w.u32(self.seat) + self.w.u32(kb))
            self.kb = kb
            self.kb_mode = "wlr"
            self._send_keymap()
            return self.kb_mode
        if self.mode == "kde":
            self.kb = self.ptr  # fake_input 自带 keyboard_key
            self.kb_mode = "kde"
            return "kde"
        return None

    def _send_keymap(self):
        s = xkb_keymap_text()
        fd = os.memfd_create("kanesumi-keymap", 0)
        os.write(fd, s)
        os.lseek(fd, 0, os.SEEK_SET)
        w = self.w
        # keymap(format=1 XKB_V1, fd, size)；size 含结尾 NUL。
        w.send_fd(self.kb, WLR_KEYBOARD["keymap"], w.u32(1) + w.u32(len(s)), fd)
        os.close(fd)
        # wlroots 在 keymap 生效前会丢键：实测 0.1s 时 "clipboard" 丢了 l/i，放宽到 0.5s。
        time.sleep(0.5)

    def key(self, name, pressed):
        if not self.keyboard_mode():
            raise SystemExit("没有可用的键盘注入口")
        code = KEYS[name]
        if self.kb_mode == "wlr":
            w = self.w
            w.send(self.kb, WLR_KEYBOARD["key"],
                   w.u32(int(time.monotonic() * 1000)) + w.u32(code) + w.u32(1 if pressed else 0))
        else:
            w = self.w
            w.send(self.kb, KDE_FAKE_INPUT["keyboard_key"], w.u32(code) + w.u32(1 if pressed else 0))

    def modifiers(self, depressed):
        # 先确保虚拟键盘已建：否则这条修饰键请求会被静默丢掉（实测 Gallery 收不到 Ctrl）。
        if self.kb_mode is None and self.mode is None:
            self.keyboard_mode()
        if self.kb_mode == "wlr" and self.kb:
            w = self.w
            w.send(self.kb, WLR_KEYBOARD["modifiers"],
                   w.u32(depressed) + w.u32(0) + w.u32(0) + w.u32(0))

    def settle(self, secs=0.12):
        time.sleep(secs)


def xkb_keymap_text():
    """用 libxkbcommon 生成缺省 US 键位表文本（虚拟键盘要求先上传 keymap）。"""
    lib = ctypes.CDLL("libxkbcommon.so.0")
    lib.xkb_context_new.restype = ctypes.c_void_p
    lib.xkb_keymap_new_from_names.restype = ctypes.c_void_p
    lib.xkb_keymap_new_from_names.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_uint]
    lib.xkb_keymap_get_as_string.restype = ctypes.c_void_p
    lib.xkb_keymap_get_as_string.argtypes = [ctypes.c_void_p, ctypes.c_int]
    ctx = lib.xkb_context_new(0)
    km = lib.xkb_keymap_new_from_names(ctx, None, 0)
    if not km:
        raise SystemExit("libxkbcommon 生成键位表失败")
    p = lib.xkb_keymap_get_as_string(km, 1)  # XKB_KEYMAP_FORMAT_TEXT_V1
    return ctypes.string_at(p)


# ── 动作 ──────────────────────────────────────────────────────────────────────


def do_type(inj, text):
    for ch in text:
        if ch == " ":
            inj.key("space", True); inj.settle(0.05)
            inj.key("space", False); inj.settle(0.05)
            continue
        low = ch.lower()
        if low not in KEYS:
            raise SystemExit(f"注入不支持的字符：{ch!r}")
        shift = ch.isupper() or ch in '!@#$%^&*()_+{}|:"<>?~'
        if shift:
            inj.modifiers(MODS["shift"])
        inj.key(low, True)
        inj.settle(0.05)
        inj.key(low, False)
        if shift:
            inj.modifiers(0)
        inj.settle(0.05)


PLAIN_KEYS = {
    "Return": "Return", "Tab": "Tab", "BackSpace": "BackSpace",
    "space": "space", "Home": "Home", "End": "End", "Delete": "Delete",
}


def do_key(inj, combo):
    """支持 `ctrl+c` / `ctrl+a` / `shift+Tab` / 单键名。"""
    parts = combo.split("+")
    mods = 0
    for m in parts[:-1]:
        mods |= MODS[m.lower()]
    base = parts[-1]
    name = PLAIN_KEYS.get(base, base if base in KEYS else base.lower())
    if name not in KEYS:
        raise SystemExit(f"不认识的键：{combo}")
    if mods:
        inj.modifiers(mods)
        # sway/wlroots 对「改修饰键 + 同一批按键」有竞态：不给一小段间隔时客户端
        # 收到的 key 事件仍带旧修饰键（实测 Gallery 把 Ctrl+V 当普通字符 v 插入）。
        inj.settle(0.12)
    inj.key(name, True)
    inj.settle(0.03)
    inj.key(name, False)
    if mods:
        inj.modifiers(0)
    inj.settle(0.05)


def main(argv):
    ap = argparse.ArgumentParser(description="向门自己起的无头合成器注入指针 / 键盘")
    ap.add_argument("--socket", required=True, help="Wayland socket 名（不读 $WAYLAND_DISPLAY）")
    ap.add_argument("--runtime-dir", default=os.environ.get("XDG_RUNTIME_DIR", ""),
                    help="socket 所在目录，缺省 $XDG_RUNTIME_DIR")
    ap.add_argument("--extent", default="4096x4096", help="motion_absolute 的坐标范围（合成器输出尺寸）")
    sub = ap.add_subparsers(dest="cmd", required=True)

    p = sub.add_parser("move")
    p.add_argument("x", type=float); p.add_argument("y", type=float)
    p = sub.add_parser("click")
    p.add_argument("x", type=float); p.add_argument("y", type=float)
    p.add_argument("--button", default="left", choices=sorted(BTN))
    p = sub.add_parser("drag")
    p.add_argument("x1", type=float); p.add_argument("y1", type=float)
    p.add_argument("x2", type=float); p.add_argument("y2", type=float)
    p.add_argument("--steps", type=int, default=12)
    p.add_argument("--button", default="left", choices=sorted(BTN))
    p.add_argument("--hold", type=float, default=0.05, help="按下后到开始移动的停顿")
    p = sub.add_parser("type")
    p.add_argument("text")
    p = sub.add_parser("key")
    p.add_argument("combo")
    p = sub.add_parser("hold", help="保持虚拟键盘（及指针）连接 N 秒；seat 有键盘，客户端才收 selection / 有焦点")
    p.add_argument("secs", type=float)

    a = ap.parse_args(argv)
    ext = tuple(int(v) for v in a.extent.split("x"))
    inj = Injector(a.socket, a.runtime_dir)

    if a.cmd == "move":
        inj.move(a.x, a.y, ext)
    elif a.cmd == "click":
        inj.move(a.x, a.y, ext); inj.settle()
        inj.button(a.button, True); inj.settle(0.06)
        inj.button(a.button, False)
    elif a.cmd == "drag":
        inj.move(a.x1, a.y1, ext); inj.settle()
        inj.button(a.button, True); inj.settle(a.hold)
        for i in range(1, a.steps + 1):
            t = i / a.steps
            inj.move(a.x1 + (a.x2 - a.x1) * t, a.y1 + (a.y2 - a.y1) * t, ext)
            inj.settle(0.03)
        inj.settle(0.15)
        inj.button(a.button, False)
    elif a.cmd == "type":
        do_type(inj, a.text)
    elif a.cmd == "key":
        do_key(inj, a.combo)
    elif a.cmd == "hold":
        # 无头 sway 在没有任何输入设备时 seat capabilities=0：没有键盘就没有焦点，
        # 也就收不到 wl_data_device.selection（实测 GTK4 读剪贴板恒为「空」）。
        # 这里挂一个虚拟键盘把 seat 撑起来，等调用方完成其他步骤。
        inj.keyboard_mode()
        time.sleep(a.secs)
    inj.settle(0.15)
    # 收尾时读一次，把协议错误（例如 fake_input 未授权）报出来。
    try:
        inj.w._pump(time.time() + 0.02)
    except SystemExit:
        raise
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
