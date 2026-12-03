#!/usr/bin/env python3
"""gtk_probe.py —— 一个最小的 **GTK4 参照应用**（tp-a8 剪贴板 / 主选区 / 拖放对拍用）。

为什么用 PyGObject 现写而不是拿 gtk4-demo：gtk4-demo 的控件位置不固定、拖放演示要点按钮，
脚本没法稳定驱动；本文件只做三件可控的事，全部走 GDK 的 Wayland 后端，是货真价实的
「另一个 GTK4 客户端」：

- `clipboard-set <文本>` / `primary-set <文本>`：成为剪贴板 / 主选区所有者，保持 N 秒
  （Wayland 的选择是客户端侧所有权，进程退出数据就没了）。
- `clipboard-get` / `primary-get`：异步读一次并打印，退出码 0 = 读到。
- `dnd`：一个窗口，左半是拖放源（提供 `text/uri-list` + `text/plain`），右半是拖放目标
  （打印收到的事件到 stdout 与 `--log` 文件）。

**必须**用 `env -i` + 显式 `WAYLAND_DISPLAY` 起，只连门自己的无头合成器；不带参数连
`$WAYLAND_DISPLAY` 会把窗口开进在用的桌面会话（tp-a7 报告 §1 的同一条纪律）。
"""

import argparse
import os
import sys

import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Gdk", "4.0")
from gi.repository import Gdk, Gio, GLib, GObject, Gtk  # noqa: E402


def log_line(path, line):
    print(line, flush=True)
    if path:
        with open(path, "a", encoding="utf-8") as f:
            f.write(line + "\n")


class Probe(Gtk.Application):
    def __init__(self, argv_mode, **opts):
        super().__init__(application_id="org.kanesumi.fieldprobe")
        self.mode = argv_mode
        self.opts = opts
        self.exit_code = 1

    # ── 生命周期 ──
    def do_activate(self):
        win = None
        # 选择是「焦点后才有」的：窗口刚映射时 wl_data_device.selection 还没到，
        # 立刻读写会拿到空选择（实测 `read_text_async` 直接报 empty）。固定等 1.2 s。
        settle_ms = 1200
        if self.mode in ("clipboard-set", "primary-set"):
            win = self._make_window("Kanesumi Field Probe (selection owner)")
            self._set_tries = 0
            GLib.timeout_add(settle_ms, self._set_selection_then_hold)
            GLib.timeout_add_seconds(int(self.opts.get("hold", 8)), self._quit)
        elif self.mode in ("clipboard-get", "primary-get"):
            win = self._make_window("Kanesumi Field Probe (reader)")
            GLib.timeout_add(settle_ms, self._read_selection)
            GLib.timeout_add_seconds(int(self.opts.get("timeout", 4)), self._quit)
        elif self.mode == "dnd":
            self._build_dnd()
            return
        if win is not None:
            win.present()

    def _make_window(self, title):
        win = Gtk.ApplicationWindow(application=self)
        win.set_title(title)
        win.set_default_size(320, 120)
        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8)
        box.append(Gtk.Label(label=self.mode))
        win.set_child(box)
        return win

    def _quit(self):
        self.exit_code = 0
        self.quit()
        return GLib.SOURCE_REMOVE

    # ── 选择 ──
    def _clipboard(self, primary):
        d = Gdk.Display.get_default()
        return d.get_primary_clipboard() if primary else d.get_clipboard()

    def _set_selection_then_hold(self):
        # wlroots 会拒收「客户端从未见过的 serial」的 set_selection（源码
        # wlr_data_device.c:147 `serial was never given to client`）。GTK 在没有收到任何
        # 输入事件时传 serial 0，于是 set() 返回 FALSE。门里会在窗口出现后注入一次点击，
        # 这里就每秒重试，直到成功或超时。
        ok = self._set_selection()
        if ok:
            # 成功可能是本地假象：set() 失败而 is_local() 仍为 true 时按成功记，
            # 但合成器那边还没换主。门里的点击补上 serial 后再 set 几次才真正接管，
            # 否则 wl-paste 会一直读到旧所有者（tp-a8b §6.2 的抖动）。
            self._set_ok = getattr(self, "_set_ok", 0) + 1
            if self.mode == "primary-set" and self._set_ok < 4:
                return GLib.SOURCE_CONTINUE
            return GLib.SOURCE_REMOVE
        if self._set_tries >= int(self.opts.get("timeout", 6)):
            log_line(self.opts.get("log"), "SET|giveup")
            return GLib.SOURCE_REMOVE
        self._set_tries += 1
        return GLib.SOURCE_CONTINUE

    def _set_selection(self):
        primary = self.mode == "primary-set"
        text = self.opts["text"]
        cb = self._clipboard(primary)
        ok = cb.set(text)
        # GTK4 的 set() 在 Wayland 上即使拿到所有权也可能返回 FALSE（实测 wl-paste 已能读到、
        # 返回值却是 false）；用 is_local() 复核，避免把成功记成失败、把门里的「已成功」当 noise。
        if not ok and cb.is_local():
            ok = True
        if ok:
            log_line(self.opts.get("log"),
                     f"SET|{'primary' if primary else 'clipboard'}|ok|{text}")
        return ok

    def _read_selection(self):
        primary = self.mode == "primary-get"
        cb = self._clipboard(primary)

        def done(source, res, _user):
            try:
                text = source.read_text_finish(res)
            except GLib.Error as e:
                log_line(self.opts.get("log"), f"GET|{'primary' if primary else 'clipboard'}|error|{e.message}")
                self._quit()
                return
            log_line(self.opts.get("log"), f"GET|{'primary' if primary else 'clipboard'}|ok|{text}")
            self._quit()

        cb.read_text_async(None, done, None)

    # ── 拖放 ──
    def _build_dnd(self):
        win = Gtk.ApplicationWindow(application=self)
        win.set_title("Kanesumi Field Probe (dnd)")
        win.set_default_size(520, 260)
        row = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=12)
        row.set_margin_top(12)
        row.set_margin_bottom(12)
        row.set_margin_start(12)
        row.set_margin_end(12)

        uri = self.opts.get("uri") or "file:///tmp/kanesumi-field.txt"
        text = self.opts.get("text") or "GTK4 拖出文本"
        log = self.opts.get("log")

        # 源：按下拖动即提供 uri-list（优先）与纯文本。
        src = Gtk.Label(label="DRAG ME\n(uri-list)")
        src.set_size_request(220, 220)
        src.add_css_class("card")
        drag_src = Gtk.DragSource.new()
        drag_src.set_actions(Gdk.DragAction.COPY)

        def prepare(_src, _x, _y):
            payload = (uri + "\r\n").encode()
            providers = [
                Gdk.ContentProvider.new_for_bytes("text/uri-list", GLib.Bytes.new(payload)),
                Gdk.ContentProvider.new_for_bytes("text/plain;charset=utf-8", GLib.Bytes.new(text.encode())),
            ]
            log_line(log, f"DRAG-START|text/uri-list|{uri}")
            return Gdk.ContentProvider.new_union(providers)

        drag_src.connect("prepare", prepare)
        src.add_controller(drag_src)

        # 目标：纯文本与文件列表都收，收到即打印。
        sink = Gtk.Label(label="DROP HERE")
        sink.set_size_request(220, 220)
        sink.add_css_class("card")

        def make_target(gtype):
            t = Gtk.DropTarget.new(gtype, Gdk.DragAction.COPY)
            t.connect("drop", on_drop)
            return t

        def on_drop(_t, value, _x, _y):
            if isinstance(value, Gdk.FileList):
                files = [f.get_uri() for f in value.get_files()]
                log_line(log, "DROP|GdkFileList|" + ",".join(files))
            else:
                log_line(log, f"DROP|{type(value).__name__}|{value}")
            return True

        sink.add_controller(make_target(GObject.TYPE_STRING))
        try:
            sink.add_controller(make_target(Gdk.FileList))
        except Exception as e:  # 老版本 GTK 没有 FileList 时只留纯文本目标
            log_line(log, f"DROP-TARGET-FileList-unavailable|{e}")

        row.append(src)
        row.append(sink)
        win.set_child(row)
        win.present()
        GLib.timeout_add_seconds(int(self.opts.get("hold", 60)), self._quit)


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("mode", choices=[
        "clipboard-set", "clipboard-get", "primary-set", "primary-get", "dnd"])
    ap.add_argument("text", nargs="?", default="")
    ap.add_argument("--hold", type=int, default=8)
    ap.add_argument("--timeout", type=int, default=4)
    ap.add_argument("--log", default="")
    ap.add_argument("--uri", default="")
    ap.add_argument("--text-value", dest="text_value", default="",
                    help="源卡拖出的文本（dnd 模式）；也用作 clipboard/primary 的内容")
    args = ap.parse_args(argv)
    app = Probe(args.mode, **{
        "text": args.text_value or args.text or f"GTK4 文本 {os.getpid()}",
        "hold": args.hold,
        "timeout": args.timeout,
        "log": args.log,
        "uri": args.uri,
    })
    rc = app.run([])
    return 0 if (rc == 0 and app.exit_code == 0) else (app.exit_code or 1)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
