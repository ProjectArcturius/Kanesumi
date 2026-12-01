//! 设计 token 对拍：Rust 常量必须等于 Kanesumi-assets 生成的真源。
//!
//! 参 `docs/ASSET_UNIFICATION_PLAN.md` 与资产仓 `docs/TOKENS.md`。
//! submodule 未初始化时 `include!` 直接编译失败——有意为之：宁可编不过，也不要静默漂移。

#[allow(dead_code)]
mod generated {
    include!("../../assets/kanesumi-assets/generated/rust/tokens_generated.rs");
}

use kanesumi_anim::easings::{CURVE_EASE_OUT_CUBIC, CURVE_UWP_CLOSE, CURVE_UWP_OPEN};
use kanesumi_anim::presets::*;

fn ms(value: u32) -> f64 {
    f64::from(value) / 1000.0
}

fn close(actual: f64, expected: f64, name: &str) {
    assert!(
        (actual - expected).abs() < 1e-12,
        "{name}: Rust {actual} != token {expected}"
    );
}

#[test]
fn motion_durations_match_assets() {
    close(METRO_STANDARD_DURATION, ms(generated::DURATION_STANDARD_MS), "standard");
    close(DURATION_SHEET_APPEAR, ms(generated::DURATION_SHEET_APPEAR_MS), "sheetAppear");
    close(DURATION_SHEET_DISMISS, ms(generated::DURATION_SHEET_DISMISS_MS), "sheetDismiss");
    close(DURATION_QUICK_SWITCH, ms(generated::DURATION_QUICK_SWITCH_MS), "quickSwitch");
    close(DURATION_COVER_FADE, ms(generated::DURATION_COVER_FADE_MS), "coverFade");
    close(
        DURATION_COLOR_TRANSITION,
        ms(generated::DURATION_COLOR_TRANSITION_MS),
        "colorTransition",
    );
    close(DURATION_TOGGLE_FLIP, ms(generated::DURATION_TOGGLE_FLIP_MS), "toggleFlip");
    close(DURATION_INDETERMINATE, ms(generated::DURATION_INDETERMINATE_MS), "indeterminate");
    close(DURATION_OVERLAY_OPEN, ms(generated::DURATION_OVERLAY_OPEN_MS), "overlayOpen");
    close(DURATION_OVERLAY_CLOSE, ms(generated::DURATION_OVERLAY_CLOSE_MS), "overlayClose");
    close(DURATION_DIALOG_ENTER, ms(generated::DURATION_DIALOG_ENTER_MS), "dialogEnter");
    close(DURATION_DIALOG_FADE_IN, ms(generated::DURATION_DIALOG_FADE_IN_MS), "dialogFadeIn");
    close(DURATION_DIALOG_FADE_OUT, ms(generated::DURATION_DIALOG_FADE_OUT_MS), "dialogFadeOut");
    close(DURATION_EXPANDER_EXPAND, ms(generated::DURATION_EXPANDER_EXPAND_MS), "expanderExpand");
    close(
        DURATION_EXPANDER_COLLAPSE,
        ms(generated::DURATION_EXPANDER_COLLAPSE_MS),
        "expanderCollapse",
    );
    close(DURATION_EXPANDER_CHEVRON, ms(generated::DURATION_EXPANDER_CHEVRON_MS), "expanderChevron");
}

#[test]
fn easing_curves_match_assets() {
    assert_eq!(CURVE_UWP_OPEN, generated::CURVE_UWP_OPEN, "uwpOpen");
    assert_eq!(CURVE_UWP_CLOSE, generated::CURVE_UWP_CLOSE, "uwpClose");
    assert_eq!(CURVE_EASE_OUT_CUBIC, generated::CURVE_EASE_OUT_CUBIC, "easeOutCubic");
}
