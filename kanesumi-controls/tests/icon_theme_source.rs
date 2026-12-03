#![cfg(feature = "theme-icons")]

// icon_theme_source.rs —— MetroIconButton::with_theme_icon 的图标名来源（tp-b4）。
//
// 夹具复用 kanesumi-platform/tests/fixtures/home（hicolor scalable 里有一枚 vector.svg）；
// 环境变量在本测试文件内改并还原（单独的测试进程，无并发读者）。

use std::path::PathBuf;

struct EnvGuard {
    saved: Vec<(&'static str, Option<std::ffi::OsString>)>,
}

impl EnvGuard {
    fn new() -> Self {
        let home = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../kanesumi-platform/tests/fixtures/home");
        let mut saved = Vec::new();
        let mut set = |key: &'static str, value: &std::path::Path| unsafe {
            saved.push((key, std::env::var_os(key)));
            // SAFETY: 本测试进程内只有本测试读写这几个键，进程级串行（cargo 测试同文件串行）。
            std::env::set_var(key, value);
        };
        set("HOME", &home);
        set("XDG_DATA_HOME", &home.join("share"));
        // SAFETY: 同上。
        unsafe { std::env::remove_var("KANESUMI_ICON_THEME") };
        saved.push(("KANESUMI_ICON_THEME", std::env::var_os("KANESUMI_ICON_THEME")));
        IconLookup::set_theme(Some("hicolor".into()));
        Self { saved }
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        for (key, value) in &self.saved {
            unsafe {
                match value {
                    Some(v) => std::env::set_var(key, v),
                    None => std::env::remove_var(key),
                }
            }
        }
        IconLookup::set_theme(None);
        IconLookup::clear_cache();
    }
}

#[test]
fn theme_icon_name_resolves_into_bitmap() {
    let _e = EnvGuard::new();
    let btn = MetroIconButton::with_theme_icon("vector", 48.0, 1.0, "演示");
    let btn = btn.expect("hicolor scalable 的 vector.svg 应命中并光栅化");
    assert!(btn.icon_bitmap.is_some(), "图标名来源应产出位图");
    assert_eq!(btn.label, "演示");
}

#[test]
fn missing_theme_icon_is_none_not_placeholder() {
    let _e = EnvGuard::new();
    assert!(
        MetroIconButton::with_theme_icon("no-such-icon-xyz", 48.0, 1.0, "").is_none(),
        "查不到的名字返回 None，不造占位位图"
    );
}

use kanesumi_controls::MetroIconButton;
use kanesumi_platform::icons::IconLookup;
