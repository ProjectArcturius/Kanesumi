/*
 * gtk_ref.c —— 文字栅格对拍的 GTK4 参照程序（tp-c4，只用于对拍，不进产品）。
 *
 * 为什么用 GTK4 + Pango/Cairo 而不是 gtk4-demo：对拍要求三方渲染**同一段文字、
 * 同一字号、同一字面、纯黑白底**。这里用 GtkLabel + GtkCssProvider 固定
 * font-family / font-size(pt) / 前景 / 背景，窗口交给合成器铺满，截整屏即可。
 *
 * 用法：
 *   gtk_ref              → 打开全屏文字页（由合成器负责 fullscreen）
 *   gtk_ref --settings   → 打印 GTK / Pango / Cairo 实际生效的字体设置（不建窗口）
 *
 * 字体：Noto Sans CJK SC（拉丁也走该字面的拉丁字形，与 Kanesumi 默认字体链一致）。
 */

#include <gtk/gtk.h>
#include <gdk/wayland/gdkwayland.h>
#include <pango/pangocairo.h>
#include <cairo.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>

static const char *ZH = "跨桌面字体栅格质量对拍";
static const char *EN = "Quick brown fox jumps over 13 lazy dogs.";

static const double SIZES_PT[] = {9.0, 10.5, 12.0, 15.0, 20.0};

/* 字体与颜色都写死在 CSS：对拍不能靠桌面主题的缺省值。 */
static const char *CSS =
    "window, window.background, box { background-color: #ffffff; }"
    "label { color: #000000; font-family: \"Noto Sans CJK SC\"; }"
    ".sz90  { font-size: 9pt; }"
    ".sz105 { font-size: 10.5pt; }"
    ".sz120 { font-size: 12pt; }"
    ".sz150 { font-size: 15pt; }"
    ".sz200 { font-size: 20pt; }";

static const char *antialias_name(cairo_antialias_t v) {
    switch (v) {
    case CAIRO_ANTIALIAS_DEFAULT: return "default";
    case CAIRO_ANTIALIAS_NONE: return "none";
    case CAIRO_ANTIALIAS_GRAY: return "gray";
    case CAIRO_ANTIALIAS_SUBPIXEL: return "subpixel";
    case CAIRO_ANTIALIAS_FAST: return "fast";
    case CAIRO_ANTIALIAS_GOOD: return "good";
    case CAIRO_ANTIALIAS_BEST: return "best";
    default: return "?";
    }
}

static const char *hint_style_name(cairo_hint_style_t v) {
    switch (v) {
    case CAIRO_HINT_STYLE_DEFAULT: return "default";
    case CAIRO_HINT_STYLE_NONE: return "none";
    case CAIRO_HINT_STYLE_SLIGHT: return "slight";
    case CAIRO_HINT_STYLE_MEDIUM: return "medium";
    case CAIRO_HINT_STYLE_FULL: return "full";
    default: return "?";
    }
}

static const char *subpixel_name(cairo_subpixel_order_t v) {
    switch (v) {
    case CAIRO_SUBPIXEL_ORDER_DEFAULT: return "default";
    case CAIRO_SUBPIXEL_ORDER_RGB: return "rgb";
    case CAIRO_SUBPIXEL_ORDER_BGR: return "bgr";
    case CAIRO_SUBPIXEL_ORDER_VRGB: return "vrgb";
    case CAIRO_SUBPIXEL_ORDER_VBGR: return "vbgr";
    default: return "?";
    }
}

/* GTK4 的 GtkSettings 暴露 xft-* 属性；它决定 GSK 文本节点在 Cairo 后端上的
 * Pango/Cairo 字形参数。取不到的项打印 unknown，不猜。 */
static void print_settings(void) {
    GtkSettings *s = gtk_settings_get_default();
    if (!s) {
        printf("gtk: settings unavailable\n");
        return;
    }
    gboolean antialias = FALSE, hinting = FALSE;
    gint hintstyle = -1, rgba = -1, dpi = -1;
    gchar *font_name = NULL;
    guint fc_timestamp = 0;
    g_object_get(s,
                 "gtk-xft-antialias", &antialias,
                 "gtk-xft-hinting", &hinting,
                 "gtk-xft-hintstyle", &hintstyle,
                 "gtk-xft-rgba", &rgba,
                 "gtk-xft-dpi", &dpi,
                 "gtk-font-name", &font_name,
                 "gtk-fontconfig-timestamp", &fc_timestamp,
                 NULL);
    printf("gtk.gtk-xft-antialias=%d\n", antialias);
    printf("gtk.gtk-xft-hinting=%d\n", hinting);
    printf("gtk.gtk-xft-hintstyle=%d\n", hintstyle);
    printf("gtk.gtk-xft-rgba=%d\n", rgba);
    printf("gtk.gtk-xft-dpi=%d\n", dpi);
    printf("gtk.gtk-font-name=%s\n", font_name ? font_name : "(null)");
    printf("gtk.gtk-fontconfig-timestamp=%u\n", fc_timestamp);
    g_free(font_name);

    /* PangoCairo 的实际 font options：GTK4 的 Cairo 渲染路径消费同一组值。
     * Pango 1.56 没有 font_map 级 getter，从 PangoContext 取（与 Cairo 渲染同源）。 */
    PangoFontMap *map = pango_cairo_font_map_get_default();
    if (PANGO_IS_CAIRO_FONT_MAP(map)) {
        double resolution = pango_cairo_font_map_get_resolution(PANGO_CAIRO_FONT_MAP(map));
        printf("pango_cairo.resolution=%.2f\n", resolution);
        PangoContext *pctx = pango_font_map_create_context(map);
        const cairo_font_options_t *opts = pango_cairo_context_get_font_options(pctx);
        if (opts) {
            printf("pango_cairo.antialias=%s\n", antialias_name(cairo_font_options_get_antialias(opts)));
            printf("pango_cairo.hint_style=%s\n", hint_style_name(cairo_font_options_get_hint_style(opts)));
            printf("pango_cairo.hint_metrics=%d\n", cairo_font_options_get_hint_metrics(opts));
            printf("pango_cairo.subpixel_order=%s\n", subpixel_name(cairo_font_options_get_subpixel_order(opts)));
        } else {
            printf("pango_cairo.font_options=unknown\n");
        }
        g_object_unref(pctx);
    } else {
        printf("pango_cairo.font_options=unknown\n");
    }
    GdkDisplay *display = gdk_display_get_default();
    printf("gdk.backend=%s\n",
           display && GDK_IS_WAYLAND_DISPLAY(display) ? "wayland" : "other");
}

static GtkWidget *make_label(const char *text, double pt) {
    GtkWidget *label = gtk_label_new(text);
    gtk_label_set_xalign(GTK_LABEL(label), 0.0f);
    gtk_label_set_ellipsize(GTK_LABEL(label), PANGO_ELLIPSIZE_NONE);
    gtk_widget_set_halign(label, GTK_ALIGN_START);
    char cls[16];
    /* CSS 类只承载字号；font-family 与颜色在全局规则里统一。 */
    snprintf(cls, sizeof cls, "sz%d", (int)(pt * 10));
    gtk_widget_add_css_class(label, cls);
    return label;
}

static void activate(GtkApplication *app, gpointer user_data) {
    (void)user_data;
    GtkCssProvider *provider = gtk_css_provider_new();
    gtk_css_provider_load_from_string(provider, CSS);
    gtk_style_context_add_provider_for_display(gdk_display_get_default(),
                                               GTK_STYLE_PROVIDER(provider),
                                               GTK_STYLE_PROVIDER_PRIORITY_APPLICATION);

    GtkWidget *win = gtk_application_window_new(app);
    gtk_window_set_title(GTK_WINDOW(win), "raster-gtk");
    gtk_window_set_default_size(GTK_WINDOW(win), 1000, 760);

    GtkWidget *box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 36);
    gtk_widget_set_margin_start(box, 48);
    gtk_widget_set_margin_end(box, 48);
    gtk_widget_set_margin_top(box, 48);
    gtk_widget_set_margin_bottom(box, 48);

    for (size_t i = 0; i < sizeof SIZES_PT / sizeof SIZES_PT[0]; i++) {
        gtk_box_append(GTK_BOX(box), make_label(ZH, SIZES_PT[i]));
        gtk_box_append(GTK_BOX(box), make_label(EN, SIZES_PT[i]));
    }
    gtk_window_set_child(GTK_WINDOW(win), box);
    gtk_window_present(GTK_WINDOW(win));
}

int main(int argc, char **argv) {
    bool settings_only = (argc > 1 && strcmp(argv[1], "--settings") == 0);

    if (settings_only) {
        /* 需要 display 才能建 GtkSettings；gtk_init 只连我们自己的无头合成器。 */
        gtk_init();
        print_settings();
        return 0;
    }

    GtkApplication *app = gtk_application_new("org.kanesumi.raster.gtk",
                                              G_APPLICATION_DEFAULT_FLAGS);
    g_signal_connect(app, "activate", G_CALLBACK(activate), NULL);
    int status = g_application_run(G_APPLICATION(app), 1, (char *[]){(char *)"gtk_ref"});
    g_object_unref(app);
    return status;
}
