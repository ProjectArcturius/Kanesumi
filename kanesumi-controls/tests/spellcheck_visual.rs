//! spellcheck_visual.rs —— tp-a10 出图（开 / 关各一张）。
//!
//! 只在 `KANESUMI_TP_A10_SHOTS=1` 时运行，避免每次 `cargo test -p kanesumi-controls`
//! 都写用户状态目录。词典优先取 `KANESUMI_TP_A10_DICT`（缺省
//! `~/.local/state/kanesumi/tp-a10/hunspell`）下的 `en_US.aff/.dic`；没有真实词典时
//! 退回测试夹具，只用于冒烟，不冒充真机结果。
//!
//! 产物：`~/.local/state/kanesumi/tp-a10/spellcheck_on.png` 与 `spellcheck_off.png`。

use std::path::{Path, PathBuf};

use kanesumi_canvas::Scene;
use kanesumi_controls::text_box::MetroTextBox;
use kanesumi_controls::{SpellChecker, SpellIssue};
use kanesumi_core::{MetroTheme, Rect};
use kanesumi_element::testing::test_engine;
use kanesumi_render::{CanvasV2, GpuContext};

const TEXT: &str = "this is a teh test with recieve and speling";
const CANVAS_W: f32 = 480.0;
const CANVAS_H: f32 = 64.0;
const SCALE: f32 = 2.0;

fn state_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".local/state/kanesumi/tp-a10")
}

fn load_checker() -> (SpellChecker, String, std::time::Duration) {
    let started = std::time::Instant::now();
    let dir = std::env::var_os("KANESUMI_TP_A10_DICT")
        .map(PathBuf::from)
        .unwrap_or_else(|| state_dir().join("hunspell"));
    if dir.join("en_US.aff").is_file() && dir.join("en_US.dic").is_file() {
        let checker = SpellChecker::from_files(dir.join("en_US.aff"), dir.join("en_US.dic"))
            .expect("真实词典应能加载");
        return (
            checker,
            format!("真实词典 {}", dir.display()),
            started.elapsed(),
        );
    }
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/hunspell");
    let checker = SpellChecker::from_files(
        fixture.join("kanesumi_test.aff"),
        fixture.join("kanesumi_test.dic"),
    )
    .expect("夹具词典应能加载");
    (
        checker,
        "夹具词典（真实词典缺失）".to_string(),
        started.elapsed(),
    )
}

fn render(textbox: &mut MetroTextBox, out: &Path) {
    let theme = MetroTheme::ether_dark();
    let engine = test_engine();
    let mut scene = Scene::default();
    scene.fill_rect(
        theme.colors.background,
        Rect::new(0.0, 0.0, CANVAS_W, CANVAS_H),
    );
    textbox.render(
        &theme,
        &engine,
        Rect::new(12.0, 14.0, 456.0, 36.0),
        &mut scene,
    );

    let ctx = GpuContext::headless().expect("无头 GPU 不可用：出图必须在真实像素上完成");
    let mut canvas = CanvasV2::offscreen(ctx, CANVAS_W, CANVAS_H, SCALE).expect("创建离屏画布失败");
    canvas.render(&engine, &scene);
    let bytes = canvas.read_back();
    let pw = (CANVAS_W * SCALE).round() as u32;
    let ph = (CANVAS_H * SCALE).round() as u32;
    std::fs::write(out, encode_png(pw, ph, &bytes)).expect("写 PNG 失败");
}

#[test]
fn spellcheck_screenshots() {
    if std::env::var_os("KANESUMI_TP_A10_SHOTS").is_none() {
        return;
    }
    let (checker, source, load_time) = load_checker();
    let out_dir = state_dir();
    std::fs::create_dir_all(&out_dir).expect("创建出图目录失败");

    let check_started = std::time::Instant::now();
    let _ = checker.issues(TEXT);
    let check_time = check_started.elapsed();
    let mut on = MetroTextBox::new()
        .with_text(TEXT)
        .with_spell_checker(checker);
    assert!(on.refresh_spellcheck());
    assert_eq!(
        on.spellcheck_issues(),
        &[
            SpellIssue::new(10, 13),
            SpellIssue::new(24, 31),
            SpellIssue::new(36, 43),
        ],
        "真实词典下应命中 teh / recieve / speling"
    );
    let on_path = out_dir.join("spellcheck_on.png");
    render(&mut on, &on_path);

    let mut off = MetroTextBox::new().with_text(TEXT);
    assert!(!off.refresh_spellcheck());
    let off_path = out_dir.join("spellcheck_off.png");
    render(&mut off, &off_path);

    eprintln!("spellcheck 词典来源：{source}");
    eprintln!("spellcheck 词典加载：{load_time:?}；整段检查：{check_time:?}");
    eprintln!(
        "spellcheck 出图：{} / {}",
        on_path.display(),
        off_path.display()
    );
}

// ── 最小 PNG 编码（stored deflate，无新依赖；只给验收出图用）───────────────

fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    assert_eq!(
        rgba.len(),
        (width * height * 4) as usize,
        "像素缓冲尺寸不符"
    );
    let mut raw = Vec::with_capacity((width * height * 4 + height) as usize);
    for y in 0..height {
        raw.push(0); // filter = None
        let start = (y * width * 4) as usize;
        raw.extend_from_slice(&rgba[start..start + (width * 4) as usize]);
    }

    let mut zlib = vec![0x78, 0x01];
    let mut pos = 0;
    while pos < raw.len() {
        let len = (raw.len() - pos).min(65535);
        let final_block = pos + len == raw.len();
        zlib.push(if final_block { 1 } else { 0 });
        zlib.extend_from_slice(&(len as u16).to_le_bytes());
        zlib.extend_from_slice(&(!(len as u16)).to_le_bytes());
        zlib.extend_from_slice(&raw[pos..pos + len]);
        pos += len;
    }
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    push_chunk(&mut png, b"IHDR", &ihdr);
    push_chunk(&mut png, b"IDAT", &zlib);
    push_chunk(&mut png, b"IEND", &[]);
    png
}

fn push_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc = Crc32::new();
    crc.update(kind);
    crc.update(data);
    out.extend_from_slice(&crc.finish().to_be_bytes());
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

struct Crc32(u32);

impl Crc32 {
    fn new() -> Self {
        Self(0xFFFF_FFFF)
    }
    fn update(&mut self, data: &[u8]) {
        for &byte in data {
            let mut c = (self.0 ^ byte as u32) & 0xFF;
            for _ in 0..8 {
                c = if c & 1 != 0 {
                    0xEDB8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                };
            }
            self.0 = (self.0 >> 8) ^ c;
        }
    }
    fn finish(self) -> u32 {
        self.0 ^ 0xFFFF_FFFF
    }
}
