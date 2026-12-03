/*
 * qt_ref.cpp —— 文字栅格对拍的 Qt6 参照程序（tp-c4，只用于对拍，不进产品）。
 *
 * 为什么是 QLabel 而不是 QTextEdit：对拍要的是「同一段文字 + 同一 pt 字号」的最小
 * 控件路径。这里用 QLabel + QFont(pointSizeF) 固定 Noto Sans CJK SC，窗口交给
 * 合成器铺满；--settings 打印 Qt/QFont 与 fontconfig 实际匹配到的字体参数。
 *
 * 用法：
 *   qt_ref              → 打开全屏文字页
 *   qt_ref --settings   → 打印设置（需要 wayland/xcb 显示；含 fontconfig 实际值）
 */

#include <QApplication>
#include <QFont>
#include <QFontDatabase>
#include <QFontInfo>
#include <QLabel>
#include <QPalette>
#include <QScreen>
#include <QVBoxLayout>
#include <QWidget>
#include <QtGlobal>

#include <fontconfig/fontconfig.h>

#include <cmath>
#include <cstdio>
#include <cstring>

static const char *ZH = "跨桌面字体栅格质量对拍";
static const char *EN = "Quick brown fox jumps over 13 lazy dogs.";
static const double SIZES_PT[] = {9.0, 10.5, 12.0, 15.0, 20.0};

static const char *hintstyle_name(int v) {
    switch (v) {
    case FC_HINT_NONE: return "none";
    case FC_HINT_SLIGHT: return "slight";
    case FC_HINT_MEDIUM: return "medium";
    case FC_HINT_FULL: return "full";
    default: return "?";
    }
}

static const char *rgba_name(int v) {
    switch (v) {
    case FC_RGBA_NONE: return "none";
    case FC_RGBA_RGB: return "rgb";
    case FC_RGBA_BGR: return "bgr";
    case FC_RGBA_VRGB: return "vrgb";
    case FC_RGBA_VBGR: return "vbgr";
    default: return "?";
    }
}

static const char *lcd_name(int v) {
    switch (v) {
    case FC_LCD_NONE: return "none";
    case FC_LCD_DEFAULT: return "default";
    case FC_LCD_LIGHT: return "light";
    case FC_LCD_LEGACY: return "legacy";
    default: return "?";
    }
}

/* fontconfig 匹配链：Qt 在 Linux 上经 FreeType + fontconfig 取字体，
 * 这里打印的 pattern 就是它拿到的同一族参数（Qt 用 FcFontMatch 的顺序一致）。 */
static void print_fontconfig(const char *family, double pt) {
    FcPattern *pat = FcPatternCreate();
    FcPatternAddString(pat, FC_FAMILY, (const FcChar8 *)family);
    FcPatternAddDouble(pat, FC_SIZE, pt);
    FcConfigSubstitute(nullptr, pat, FcMatchPattern);
    FcDefaultSubstitute(pat);
    FcResult result;
    FcPattern *match = FcFontMatch(nullptr, pat, &result);
    if (!match) {
        std::printf("fontconfig.match=unknown\n");
        FcPatternDestroy(pat);
        return;
    }
    FcChar8 *file = nullptr, *fam = nullptr, *style = nullptr;
    FcPatternGetString(match, FC_FILE, 0, &file);
    FcPatternGetString(match, FC_FAMILY, 0, &fam);
    FcPatternGetString(match, FC_STYLE, 0, &style);
    int hint = -1, rgba = -1, lcd = -1, antialias = -1;
    double dpi = 0.0, size = 0.0;
    FcPatternGetInteger(match, FC_HINT_STYLE, 0, &hint);
    FcPatternGetInteger(match, FC_RGBA, 0, &rgba);
    FcPatternGetInteger(match, FC_LCD_FILTER, 0, &lcd);
    FcPatternGetBool(match, FC_ANTIALIAS, 0, &antialias);
    FcPatternGetDouble(match, FC_DPI, 0, &dpi);
    FcPatternGetDouble(match, FC_SIZE, 0, &size);
    std::printf("fontconfig.family=%s\n", fam ? (const char *)fam : "?");
    std::printf("fontconfig.style=%s\n", style ? (const char *)style : "?");
    std::printf("fontconfig.file=%s\n", file ? (const char *)file : "?");
    std::printf("fontconfig.size=%.2f\n", size);
    std::printf("fontconfig.dpi=%.2f\n", dpi);
    std::printf("fontconfig.antialias=%d\n", antialias);
    std::printf("fontconfig.hintstyle=%s\n", hintstyle_name(hint));
    std::printf("fontconfig.rgba=%s\n", rgba_name(rgba));
    std::printf("fontconfig.lcdfilter=%s\n", lcd_name(lcd));
    FcPatternDestroy(match);
    FcPatternDestroy(pat);
}

static void print_settings() {
    QFont f(QString::fromUtf8("Noto Sans CJK SC"));
    f.setPointSizeF(9.0);
    QFontInfo info(f);
    std::printf("qt.family_requested=Noto Sans CJK SC\n");
    std::printf("qt.family_resolved=%s\n", info.family().toUtf8().constData());
    std::printf("qt.point_size_f=%.2f\n", f.pointSizeF());
    std::printf("qt.pixel_size=%d\n", info.pixelSize());
    std::printf("qt.hinting_preference=%d\n", static_cast<int>(f.hintingPreference()));
    std::printf("qt.style_strategy=0x%x\n", static_cast<unsigned>(f.styleStrategy()));
    std::printf("qt.weight=%d\n", static_cast<int>(f.weight()));
    QScreen *screen = QGuiApplication::primaryScreen();
    if (screen) {
        std::printf("qt.device_pixel_ratio=%.3f\n", screen->devicePixelRatio());
        std::printf("qt.logical_dpi=%.3f\n", screen->logicalDotsPerInch());
        std::printf("qt.physical_dpi=%.3f\n", screen->physicalDotsPerInch());
    }
    std::printf("qt.platform=%s\n", QGuiApplication::platformName().toUtf8().constData());
    std::printf("qt.has_noto_cjk=%d\n",
                QFontDatabase::families().contains(QString::fromUtf8("Noto Sans CJK SC")));
    print_fontconfig("Noto Sans CJK SC", 9.0);
}

static QWidget *make_window() {
    QWidget *win = new QWidget;
    win->setWindowTitle(QStringLiteral("raster-qt"));
    win->setAutoFillBackground(true);
    QPalette pal = win->palette();
    pal.setColor(QPalette::Window, Qt::white);
    win->setPalette(pal);
    win->setStyleSheet(QStringLiteral("QLabel { color: #000000; background: transparent; }"));

    QVBoxLayout *layout = new QVBoxLayout(win);
    layout->setContentsMargins(48, 48, 48, 48);
    layout->setSpacing(36);

    for (double pt : SIZES_PT) {
        for (const char *text : {ZH, EN}) {
            QLabel *label = new QLabel(QString::fromUtf8(text));
            QFont font(QString::fromUtf8("Noto Sans CJK SC"));
            font.setPointSizeF(pt);
            font.setWeight(QFont::Normal);
            font.setHintingPreference(QFont::PreferDefaultHinting);
            label->setFont(font);
            label->setAlignment(Qt::AlignLeft | Qt::AlignVCenter);
            label->setTextInteractionFlags(Qt::NoTextInteraction);
            layout->addWidget(label);
        }
    }
    win->resize(1000, 760);
    return win;
}

int main(int argc, char **argv) {
    QApplication app(argc, argv);
    QApplication::setApplicationName(QStringLiteral("raster-qt"));
    QApplication::setDesktopFileName(QStringLiteral("raster-qt"));

    if (argc > 1 && std::strcmp(argv[1], "--settings") == 0) {
        print_settings();
        return 0;
    }

    QWidget *win = make_window();
    win->show();
    return app.exec();
}
