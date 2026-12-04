// DirectWrite 文字浓度探针：按 fw1 六行表（Ether docs/research/fw1/ramp.py ROWS）用 Direct2D + DirectWrite
// 在 192 DPI（2×）、灰度抗锯齿、系统默认渲染参数下出图 —— 即 UWP XAML TextBlock 的文字渲染路径。
// 输出与 Kanesumi `fw1_ramp` 同名同格式：<out>/<font>-<polarity>/row_{i}_{name}.png。
// 用法：dotnet run -- <out_dir>
using System.IO.Compression;
using System.Numerics;
using Vortice.DCommon;
using Vortice.Direct2D1;
using Vortice.DirectWrite;
using Vortice.DXGI;
using Vortice.Mathematics;
using Vortice.WIC;

var outDir = args.Length > 0 ? args[0] : "out";
// 第二参数 = DPI（默认 192 = 2×；96 = 1× 对照）。
var dpiArg = args.Length > 1 ? float.Parse(args[1]) : 192f;

// (行名, DIP 字号, Noto 字重, 雅黑 UI 字重, 文本)。与 ramp.py ROWS 一致。
var rows = new (string Name, float Size, FontWeight Noto, FontWeight Yahei, string Text)[]
{
    ("header", 34, FontWeight.Light, FontWeight.Light, "欢迎使用 Ether"),
    ("title", 28, FontWeight.Light, FontWeight.Light, "输入法"),
    ("subtitle", 20, FontWeight.Normal, FontWeight.Normal, "中英切换"),
    ("base", 15, FontWeight.ExtraBold, FontWeight.Bold, "时间和语言"),
    ("body", 14, FontWeight.Normal, FontWeight.Normal, "为每个应用记住中英状态 Ceyboard 1.2 MB"),
    ("caption", 12, FontWeight.Normal, FontWeight.Normal, "终端、全屏应用与游戏默认英文。选中 1 项，共 11 项"),
};
var fonts = new (string Key, string Family, bool Noto)[]
{
    ("noto", "Noto Sans SC", true),
    ("yahei", "Microsoft YaHei UI", false),
};
// 浅：#1A1A1A on #FFFFFF（fw1 同色）；深：#FFFFFF on #000000（dark_ink 同色）。
var polarities = new (string Key, Color4 Fg, Color4 Bg)[]
{
    ("light", new Color4(0x1A / 255f, 0x1A / 255f, 0x1A / 255f, 1f), new Color4(1f, 1f, 1f, 1f)),
    ("dark", new Color4(1f, 1f, 1f, 1f), new Color4(0f, 0f, 0f, 1f)),
};

var Dpi = dpiArg;
const float Pad = 8f;

using var wic = new IWICImagingFactory();
using var d2d = D2D1.D2D1CreateFactory<ID2D1Factory>();
using var dw = DWrite.DWriteCreateFactory<IDWriteFactory>();

foreach (var font in fonts)
{
    foreach (var pol in polarities)
    {
        var dir = Path.Combine(outDir, $"{font.Key}-{pol.Key}");
        Directory.CreateDirectory(dir);
        for (var i = 0; i < rows.Length; i++)
        {
            var row = rows[i];
            var weight = font.Noto ? row.Noto : row.Yahei;
            using var fmt = dw.CreateTextFormat(font.Family, null, weight, FontStyle.Normal, FontStretch.Normal, row.Size, "zh-cn");
            using var layout = dw.CreateTextLayout(row.Text, fmt, 4000f, 1000f);
            if (font.Noto)
            {
                // 本机 NotoSansSC-VF 的命名实例只有 100/300/350/400/500/700/900，按字重匹配时 800 会落到 900。
                // 直接设 wght 轴值，与 Kanesumi / Chrome 的连续实例化同口径，只比渲染器。
                using var l4 = layout.QueryInterface<IDWriteTextLayout4>();
                var axes = new[] { new FontAxisValue { AxisTag = FontAxisTag.Weight, Value = (float)(int)weight } };
                l4.SetFontAxisValues(axes, (uint)axes.Length, new TextRange { StartPosition = 0, Length = (uint)row.Text.Length });
            }
            var m = layout.Metrics;
            var pw = (int)Math.Ceiling((m.WidthIncludingTrailingWhitespace + Pad * 2) * Dpi / 96f);
            var ph = (int)Math.Ceiling((m.Height + Pad * 2) * Dpi / 96f);
            using var bmp = wic.CreateBitmap((uint)pw, (uint)ph, Vortice.WIC.PixelFormat.Format32bppPBGRA, BitmapCreateCacheOption.CacheOnLoad);
            var props = new RenderTargetProperties(
                RenderTargetType.Default,
                new Vortice.DCommon.PixelFormat(Format.B8G8R8A8_UNorm, Vortice.DCommon.AlphaMode.Premultiplied),
                Dpi, Dpi, RenderTargetUsage.None, FeatureLevel.Default);
            using (var rt = d2d.CreateWicBitmapRenderTarget(bmp, props))
            {
                // UWP XAML 的文字一律灰度抗锯齿（不走 ClearType）。
                rt.TextAntialiasMode = Vortice.Direct2D1.TextAntialiasMode.Grayscale;
                rt.BeginDraw();
                rt.Clear(pol.Bg);
                using var brush = rt.CreateSolidColorBrush(pol.Fg);
                rt.DrawTextLayout(new Vector2(Pad, Pad), layout, brush, DrawTextOptions.None);
                rt.EndDraw();
            }
            var stride = pw * 4;
            var buf = new byte[stride * ph];
            bmp.CopyPixels((uint)stride, buf);
            var path = Path.Combine(dir, $"row_{i}_{row.Name}.png");
            Png.WriteBgraAsRgb(path, pw, ph, buf);
            Console.WriteLine($"{path} {pw}x{ph} weight={(int)weight}");
        }
    }
}

static class Png
{
    // 最小 PNG 编码（RGB 8 位、无滤波）；底色不透明，丢弃 alpha。
    public static void WriteBgraAsRgb(string path, int w, int h, byte[] bgra)
    {
        using var raw = new MemoryStream();
        for (var y = 0; y < h; y++)
        {
            raw.WriteByte(0);
            for (var x = 0; x < w; x++)
            {
                var o = (y * w + x) * 4;
                raw.WriteByte(bgra[o + 2]);
                raw.WriteByte(bgra[o + 1]);
                raw.WriteByte(bgra[o]);
            }
        }
        using var z = new MemoryStream();
        using (var zs = new ZLibStream(z, CompressionLevel.Optimal, true)) { raw.Position = 0; raw.CopyTo(zs); }
        using var f = File.Create(path);
        f.Write(new byte[] { 0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A });
        var ihdr = new byte[13];
        BE(ihdr, 0, (uint)w); BE(ihdr, 4, (uint)h);
        ihdr[8] = 8; ihdr[9] = 2; ihdr[10] = 0; ihdr[11] = 0; ihdr[12] = 0;
        Chunk(f, "IHDR", ihdr);
        Chunk(f, "IDAT", z.ToArray());
        Chunk(f, "IEND", Array.Empty<byte>());
    }

    static void BE(byte[] b, int o, uint v) { b[o] = (byte)(v >> 24); b[o + 1] = (byte)(v >> 16); b[o + 2] = (byte)(v >> 8); b[o + 3] = (byte)v; }

    static void Chunk(Stream s, string type, byte[] data)
    {
        var len = new byte[4]; BE(len, 0, (uint)data.Length); s.Write(len);
        var td = new byte[4 + data.Length];
        System.Text.Encoding.ASCII.GetBytes(type).CopyTo(td, 0);
        data.CopyTo(td, 4);
        s.Write(td);
        var crc = new byte[4]; BE(crc, 0, Crc(td)); s.Write(crc);
    }

    static readonly uint[] Table = Enumerable.Range(0, 256).Select(n =>
    {
        var c = (uint)n;
        for (var k = 0; k < 8; k++) c = (c & 1) != 0 ? 0xEDB88320u ^ (c >> 1) : c >> 1;
        return c;
    }).ToArray();

    static uint Crc(byte[] d)
    {
        var c = 0xFFFFFFFFu;
        foreach (var b in d) c = Table[(c ^ b) & 0xFF] ^ (c >> 8);
        return c ^ 0xFFFFFFFFu;
    }
}
