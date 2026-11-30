import gi
gi.require_version("Gtk", "4.0")
from gi.repository import Gtk, GLib, Gio

class App(Gtk.Application):
    def __init__(self):
        super().__init__(application_id="dev.kanesumi.gtkcmp")

    def do_activate(self):
        win = Gtk.ApplicationWindow(application=self, title="GTK4 组件参照")
        win.set_default_size(960, 600)

        header = Gtk.HeaderBar()
        win.set_titlebar(header)
        header.set_title_widget(Gtk.Label(label="收件箱 — GTK4 参照"))

        root = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
        win.set_child(root)

        paned = Gtk.Paned(orientation=Gtk.Orientation.HORIZONTAL)
        paned.set_vexpand(True)
        root.append(paned)

        # 侧栏
        side = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=4)
        side.set_size_request(220, -1)
        side.set_margin_top(8); side.set_margin_bottom(8)
        side.set_margin_start(8); side.set_margin_end(8)
        lb = Gtk.ListBox()
        lb.add_css_class("navigation-sidebar")
        for name, badge in [("收件箱", "12"), ("已加星", ""), ("草稿", "3"), ("已发送", ""), ("归档", "")]:
            row = Gtk.ListBoxRow()
            box = Gtk.Box(spacing=8)
            box.append(Gtk.Label(label=name, xalign=0, hexpand=True))
            if badge:
                b = Gtk.Label(label=badge)
                b.add_css_class("dim-label")
                box.append(b)
            row.set_child(box)
            lb.append(row)
        lb.select_row(lb.get_row_at_index(0))
        side.append(lb)
        paned.set_start_child(side)

        # 主区
        main = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12)
        main.set_margin_top(16); main.set_margin_bottom(16)
        main.set_margin_start(16); main.set_margin_end(16)

        search = Gtk.SearchEntry()
        search.set_placeholder_text("搜索邮件…")
        main.append(search)

        group = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8)
        group.add_css_class("card")
        group.set_margin_top(4)

        row1 = Gtk.Box(spacing=12)
        row1.append(Gtk.Label(label="通知", xalign=0, hexpand=True))
        sw = Gtk.Switch()
        sw.set_active(True)
        row1.append(sw)
        group.append(row1)

        row2 = Gtk.Box(spacing=12)
        row2.append(Gtk.Label(label="同步频率", xalign=0, hexpand=True))
        combo = Gtk.DropDown.new_from_strings(["每 5 分钟", "每 15 分钟", "手动"])
        combo.set_selected(1)
        row2.append(combo)
        group.append(row2)

        row3 = Gtk.Box(spacing=12)
        row3.append(Gtk.Label(label="字号", xalign=0, hexpand=True))
        slider = Gtk.Scale.new_with_range(Gtk.Orientation.HORIZONTAL, 8, 24, 1)
        slider.set_value(15)
        slider.set_size_request(220, -1)
        row3.append(slider)
        group.append(row3)

        main.append(group)

        actions = Gtk.Box(spacing=8)
        b1 = Gtk.Button(label="标记已读")
        b2 = Gtk.Button(label="归档")
        b3 = Gtk.Button(label="回复")
        b3.add_css_class("suggested-action")
        actions.append(b1); actions.append(b2)
        spacer = Gtk.Box(); spacer.set_hexpand(True)
        actions.append(spacer); actions.append(b3)
        main.append(actions)

        listbox = Gtk.ListBox()
        listbox.add_css_class("boxed-list")
        for subj, who, when in [
            ("季度账单已生成", "财务", "09:12"),
            ("周末团建安排", "人事", "昨天"),
            ("Kanesumi 渲染评审", "设计", "周一"),
            ("构建失败告警", "CI", "周一"),
        ]:
            row = Gtk.ListBoxRow()
            box = Gtk.Box(spacing=10)
            box.append(Gtk.CheckButton())
            v = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=2)
            t = Gtk.Label(label=subj, xalign=0)
            t.add_css_class("heading")
            v.append(t)
            v.append(Gtk.Label(label=who, xalign=0))
            box.append(v)
            w = Gtk.Label(label=when, xalign=1)
            w.add_css_class("dim-label")
            box.append(w)
            row.set_child(box)
            listbox.append(row)
        scroll = Gtk.ScrolledWindow()
        scroll.set_child(listbox)
        scroll.set_vexpand(True)
        main.append(scroll)

        prog = Gtk.ProgressBar()
        prog.set_fraction(0.42)
        main.append(prog)

        status = Gtk.Box(spacing=12)
        status.append(Gtk.Label(label="4 封未读 · 上次同步 09:14", xalign=0, hexpand=True))
        status.append(Gtk.Button(label="立即同步"))
        main.append(status)

        paned.set_end_child(main)
        win.present()

        GLib.timeout_add(1800, self.quit)

app = App()
app.run([])
