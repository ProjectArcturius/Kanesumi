//! 系统字体只读映射（runtime 轨 A1，裁定 §246：unsafe 只放 harness）。
//!
//! 读取器供 [`kanesumi_canvas::text::TextEngine::load_stack_with`] 使用：仅当
//! `canonicalize` 后路径位于系统字体目录（`/usr/share/fonts/` 或
//! `/usr/local/share/fonts/`，fontconfig 缺省扫描的两处）之下、普通文件、
//! 属主 uid 0、组与其他用户无写位时，用 `memmap2::Mmap` 只读映射；其余一律回退
//! `std::fs::read`（用户目录字体、符号链接逃逸、权限不符、映射失败）。
//! 缺省开启（裁定 §250；原 §121-3 缺省关），`KANESUMI_FONT_MMAP=0` 关闭。每次读取向
//! `~/.local/state/ether/kanesumi-font.log` 追加一行自证：进程名、字体路径、
//! `mmap|read`、字节数（零交互排障口径，参 AGENTS.md 铁律 3）。

use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use kanesumi_canvas::text::FontBytes;

/// 系统字体目录（映射白名单前缀）。fontconfig 缺省同时扫描 `/usr/share/fonts`
/// 与 `/usr/local/share/fonts`（fonts.conf 并列登记），管理员手动安装的字体落在
/// 后者（云 Pod 即装在 `/usr/local/share/fonts/s`）——漏掉它，同属 root 只读的
/// 系统字体整文件走堆副本（02 夜 7 heaptrack 的 39.6 MB 即此）。
const SYSTEM_FONT_DIRS: [&str; 2] = ["/usr/share/fonts/", "/usr/local/share/fonts/"];

/// 映射资格（纯函数，单测锁定）。`canon` 已 `canonicalize`——符号链接逃逸
/// （链到系统字体目录之外）在这里天然落选，无需单独判链接。
///
/// 规则防的是「文件内容被无特权进程改写」：uid 0 属主 + 组/他无写位 → 普通进程
/// 无法原地改写已验证的 inode（读取器以已打开句柄 fstat 定资格，替换目录项只换
/// 名不换 inode，见 read_font_bytes_traced 内的不变式注释）。目录级白名单限定
/// 管理员域；用户目录（~/.local/share/fonts 等）即使文件碰巧 root 属主也不开。
fn mmap_eligible(canon: &Path, is_file: bool, uid: u32, mode: u32) -> bool {
    SYSTEM_FONT_DIRS.iter().any(|d| canon.starts_with(*d))
        && is_file
        && uid == 0
        && (mode & 0o022) == 0
}

/// 开关语义（裁定 §250，2026-11-01 真机 DRM 验证后翻为缺省开）：未设或非 `0` 即映射，
/// `KANESUMI_FONT_MMAP=0` 回退 `fs::read`。纯函数供单测钉住。
fn mmap_switch_from(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_none_or(|v| v != "0")
}

fn mmap_enabled() -> bool {
    mmap_switch_from(std::env::var_os("KANESUMI_FONT_MMAP").as_deref())
}

/// 回退读取：整文件进堆。与旧 `load_stack` 逐字节同源。
fn read_fallback(path: &Path) -> io::Result<FontBytes> {
    Ok(Arc::new(std::fs::read(path)?))
}

/// 读取并标注来源：`(句柄, 是否映射)`。`enabled` 注入便于单测（真进程读环境变量）。
fn read_font_bytes_traced(path: &Path, enabled: bool) -> io::Result<(FontBytes, bool)> {
    if enabled
        && let Ok(canon) = path.canonicalize()
        && let Ok(file) = std::fs::File::open(&canon)
        && let Ok(meta) = file.metadata()
        && mmap_eligible(&canon, meta.is_file(), meta.uid(), meta.mode())
    {
        // 用已打开句柄的属性证明资格，避免路径检查与打开对应不同文件。
        // 不变式：映射对象是 root 拥有、组/其他无写位的系统字体白名单目录下普通文件，
        // 普通进程无法原地改写；Debian 字体包升级走「写临时文件 + rename() 原子替换」，
        // rename 只换目录项，旧 inode 与既有只读映射不受影响。
        // SAFETY: 映射对象符合 `mmap_eligible`，且映射生命周期内文件内容不会被改写，
        // 故只读映射安全。
        match unsafe { memmap2::Mmap::map(&file) } {
            Ok(mmap) => return Ok((Arc::new(mmap), true)),
            Err(e) => {
                log::warn!("字体映射失败，回退 fs::read：{}（{e}）", canon.display());
            }
        }
    }
    read_fallback(path).map(|handle| (handle, false))
}

/// 字体读取器（供 `TextEngine::load_stack_with` 的 `read` 参数）：按资格规则
/// mmap 或回退 `fs::read`，并向自证日志追加一行。
pub fn read_font_bytes(path: &Path) -> io::Result<FontBytes> {
    let (handle, mapped) = read_font_bytes_traced(path, mmap_enabled())?;
    let len = handle.as_ref().as_ref().len();
    write_self_report(path, mapped, len);
    Ok(handle)
}

/// 自证日志：一行一字体，`<进程名> <路径> <mmap|read> <字节数>`。写失败静默
///（日志是排障辅助，不该打断字体加载）。
fn write_self_report(path: &Path, mapped: bool, len: usize) {
    let dir = match std::env::var_os("KANESUMI_STATE_DIR") {
        Some(d) => PathBuf::from(d),
        None => match std::env::var_os("XDG_STATE_HOME") {
            Some(d) if !d.is_empty() => PathBuf::from(d).join("ether"),
            _ => PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join(".local/state/ether"),
        },
    };
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let proc_name = std::fs::read_to_string("/proc/self/comm").unwrap_or_default();
    let line = format!(
        "{} {} {} {}\n",
        proc_name.trim_end(),
        path.display(),
        if mapped { "mmap" } else { "read" },
        len,
    );
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("kanesumi-font.log"))
        .and_then(|mut f| std::io::Write::write_all(&mut f, line.as_bytes()));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 生产缺省（裁定 §250）：未设 / 任意非 `0` 值即映射，只有 `0` 回退读取。
    #[test]
    fn mmap_switch_default_on_semantics() {
        use std::ffi::OsStr;
        assert!(mmap_switch_from(None), "未设必须开");
        assert!(mmap_switch_from(Some(OsStr::new("1"))));
        assert!(!mmap_switch_from(Some(OsStr::new("0"))), "=0 必须关");
    }

    /// 真实映射与堆字节分别进入排版器，锁定载体变化不会改变塑形或光栅输出。
    #[test]
    fn mapped_and_heap_font_produce_identical_glyphs() {
        use kanesumi_canvas::text::{FontSource, TextEngine};
        let source = FontSource {
            path: PathBuf::from("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"),
            collection_tag: Some("SC"),
        };
        let heap = TextEngine::load_stack_with(&source, &[], &|path| {
            let (bytes, mapped) = read_font_bytes_traced(path, false)?;
            assert!(!mapped);
            Ok(bytes)
        })
        .unwrap();
        let mapped = TextEngine::load_stack_with(&source, &[], &|path| {
            let (bytes, mapped) = read_font_bytes_traced(path, true)?;
            assert!(mapped, "本测试必须实际使用系统字体映射");
            Ok(bytes)
        })
        .unwrap();
        assert_eq!(heap.identity(), mapped.identity());
        for size in [12.0, 18.0, 24.0] {
            let left = heap.shape_line("Ether 字体映射 123，。", size, 0.0);
            let right = mapped.shape_line("Ether 字体映射 123，。", size, 0.0);
            assert!(!left.is_empty());
            assert_eq!(left, right);
            for glyph in left {
                assert_eq!(
                    heap.rasterize_glyph(glyph.font_id, glyph.glyph_id, size),
                    mapped.rasterize_glyph(glyph.font_id, glyph.glyph_id, size),
                );
            }
        }
    }

    fn fs_read_reader(path: &Path) -> io::Result<FontBytes> {
        read_fallback(path)
    }

    /// 资格四则（任务书 §2-4 的前三条回退在此纯函数层锁定）。
    #[test]
    fn mmap_eligibility_rules() {
        // /home 之下 → 不映射。
        assert!(!mmap_eligible(
            Path::new("/home/u/font.ttf"),
            true,
            0,
            0o444
        ));
        // 非属主 uid 0 → 不映射。
        assert!(!mmap_eligible(
            Path::new("/usr/share/fonts/a.ttf"),
            true,
            1000,
            0o444
        ));
        // 组可写 → 不映射。
        assert!(!mmap_eligible(
            Path::new("/usr/share/fonts/a.ttf"),
            true,
            0,
            0o664
        ));
        // 其他用户可写 → 不映射。
        assert!(!mmap_eligible(
            Path::new("/usr/share/fonts/a.ttf"),
            true,
            0,
            0o642
        ));
        // 目录（非普通文件）→ 不映射。
        assert!(!mmap_eligible(
            Path::new("/usr/share/fonts/noto"),
            false,
            0,
            0o755
        ));
        // 符合条件（root、只读、系统目录普通文件）→ 映射。
        assert!(mmap_eligible(
            Path::new("/usr/share/fonts/noto/a.ttc"),
            true,
            0,
            0o644
        ));
    }

    /// 临时字体文件的回退路径：来源 read、字节与 `fs::read` 一致。
    #[test]
    fn fallback_reads_identical_bytes() {
        // pid 限定唯一目录：共享 /tmp 下固定名会被其他 uid 的运行残留挡住（EACCES 假红）。
        let dir = std::env::temp_dir()
            .join(format!("kanesumi-font-mmap-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("fallback.ttf");
        let payload: Vec<u8> = (0..=255u8).cycle().take(4096).collect();
        std::fs::write(&path, &payload).unwrap();
        // enabled=true 也必须回退：路径在 /usr/share/fonts 之外（canonicalize 逃逸）。
        let (handle, mapped) = read_font_bytes_traced(&path, true).unwrap();
        assert!(!mapped, "/home 式临时路径不得映射");
        assert_eq!(handle.as_ref().as_ref(), payload.as_slice());
        // 另一入口：字符串路径引用同一文件。
        let (handle2, mapped2) = read_font_bytes_traced(&path, false).unwrap();
        assert!(!mapped2);
        assert_eq!(handle2.as_ref().as_ref(), payload.as_slice());
        let _ = fs_read_reader(&path);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 指向 /usr/share/fonts 之外的符号链接：canonicalize 解析到白名单外 → 回退。
    #[cfg(target_os = "linux")]
    #[test]
    fn symlink_escape_falls_back() {
        // pid 限定唯一目录：跨 uid 残留不再挡路；用例结束即清理。
        let dir = std::env::temp_dir()
            .join(format!("kanesumi-font-mmap-symlink-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let target = dir.join("real.ttf");
        std::fs::write(&target, b"otf-bytes").unwrap();
        let link = dir.join("link.ttf");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let (handle, mapped) = read_font_bytes_traced(&link, true).unwrap();
        assert!(!mapped, "指向系统目录之外的符号链接不得映射");
        assert_eq!(handle.as_ref().as_ref(), b"otf-bytes");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 符合资格的真实系统字体：mmap 生效、字节与 `fs::read` 一致。
    /// 判门环境（Debian + Noto CJK）必有此类文件；缺文件即失败——判门环境不符。
    #[cfg(target_os = "linux")]
    #[test]
    fn eligible_system_font_maps() {
        let dir = match std::fs::read_dir("/usr/share/fonts") {
            Ok(d) => d,
            Err(e) => panic!("/usr/share/fonts 不可读，判门环境不符：{e}"),
        };
        let mut found = None;
        let mut stack = vec![dir];
        while let Some(rd) = stack.pop() {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    if let Ok(sub) = std::fs::read_dir(&p) {
                        stack.push(sub);
                    }
                } else if let Ok(meta) = std::fs::metadata(&p) {
                    use std::os::unix::fs::MetadataExt;
                    if mmap_eligible(&p, meta.is_file(), meta.uid(), meta.mode()) {
                        found = Some(p);
                        break;
                    }
                }
            }
            if found.is_some() {
                break;
            }
        }
        let path = found.expect("本机 /usr/share/fonts 下无 root 只读字体，判门环境不符");
        let expected = std::fs::read(&path).unwrap();
        let (handle, mapped) = read_font_bytes_traced(&path, true).unwrap();
        assert!(mapped, "符合资格的系统字体应 mmap：{}", path.display());
        assert_eq!(
            handle.as_ref().as_ref(),
            expected.as_slice(),
            "映射字节须与读文件一致"
        );
        // 关闭开关：同一路径回退 read（缺省行为未变）。
        let (_, mapped_off) = read_font_bytes_traced(&path, false).unwrap();
        assert!(!mapped_off, "KANESUMI_FONT_MMAP 关闭时必须回退 fs::read");
    }

    /// /usr/local/share/fonts 前缀（02 夜 7 云 Pod 场景）：root 只读普通文件必须
    /// 映射，属主 / 写位 / 目录语义照旧把关。600 与 644 同判：资格只看组/他写位，
    /// root-only 读位不改变资格（打不开在 File::open 处已回退）。
    #[test]
    fn mmap_eligibility_local_fonts_prefix() {
        // 云 Pod 部署形态：/usr/local/share/fonts/s 下思源黑体，root 644 → 映射。
        assert!(mmap_eligible(
            Path::new("/usr/local/share/fonts/s/SourceHanSansSC-Regular.otf"),
            true,
            0,
            0o644
        ));
        // 600：仅 root 可读写，组/他无写位 → 资格不变。
        assert!(mmap_eligible(
            Path::new("/usr/local/share/fonts/s/SourceHanSansSC-Bold.otf"),
            true,
            0,
            0o600
        ));
        // /usr/share/fonts 下 600 同判（既有用例只锁了 644）。
        assert!(mmap_eligible(
            Path::new("/usr/share/fonts/opentype/noto/a.ttc"),
            true,
            0,
            0o600
        ));
        // 非 root 属主（属主可原地改写）→ 不映射。
        assert!(!mmap_eligible(
            Path::new("/usr/local/share/fonts/s/x.otf"),
            true,
            1000,
            0o644
        ));
        // 组 / 他可写 → 不映射（权限判在文件上，与所在目录无关）。
        assert!(!mmap_eligible(
            Path::new("/usr/local/share/fonts/s/x.otf"),
            true,
            0,
            0o664
        ));
        assert!(!mmap_eligible(
            Path::new("/usr/local/share/fonts/s/x.otf"),
            true,
            0,
            0o642
        ));
    }

    /// 用户字体目录（~/.local/share/fonts、~/.fonts）永不映射：目录级白名单是
    /// 「管理员域」语义，不是属主语义——文件碰巧 root 属主也不开。
    #[test]
    fn mmap_eligibility_user_dirs_never_map() {
        for p in ["/home/u/.local/share/fonts/x.ttf", "/home/u/.fonts/x.ttf"] {
            assert!(!mmap_eligible(Path::new(p), true, 1000, 0o644));
            assert!(!mmap_eligible(Path::new(p), true, 0, 0o644));
        }
    }

    /// 真机对照：/usr/local/share/fonts 下若装有 root 只读字体（云 Pod 部署形态、
    /// 手动装思源黑体的机器），必须实际 mmap 且字节与 fs::read 一致。该目录存在
    /// 与否随部署而定（判门机可能没有），不存在则跳过——白名单分支已由纯函数
    /// 用例锁定，这里只验证真实映射通路。
    #[cfg(target_os = "linux")]
    #[test]
    fn eligible_local_font_maps_when_present() {
        let dir = match std::fs::read_dir("/usr/local/share/fonts") {
            Ok(d) => d,
            Err(e) => {
                eprintln!("跳过：/usr/local/share/fonts 不可读（{e}），本机无该部署形态");
                return;
            }
        };
        let mut found = None;
        let mut stack = vec![dir];
        while let Some(rd) = stack.pop() {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    if let Ok(sub) = std::fs::read_dir(&p) {
                        stack.push(sub);
                    }
                } else if let Ok(meta) = std::fs::metadata(&p) {
                    use std::os::unix::fs::MetadataExt;
                    if mmap_eligible(&p, meta.is_file(), meta.uid(), meta.mode()) {
                        found = Some(p);
                        break;
                    }
                }
            }
            if found.is_some() {
                break;
            }
        }
        let Some(path) = found else {
            eprintln!("跳过：/usr/local/share/fonts 在场但无 root 只读字体，本机为其他部署形态");
            return;
        };
        let expected = std::fs::read(&path).unwrap();
        let (handle, mapped) = read_font_bytes_traced(&path, true).unwrap();
        assert!(mapped, "符合资格的本地字体应 mmap：{}", path.display());
        assert_eq!(
            handle.as_ref().as_ref(),
            expected.as_slice(),
            "映射字节须与读文件一致"
        );
    }
}
