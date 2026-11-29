//! motion —— 全局「减少动效」开关（任务书 tp-a4）。
//!
//! 系统偏好（门户 `org.freedesktop.appearance` `reduced-motion`，或一级覆盖
//! `KANESUMI_REDUCED_MOTION`）由外壳读一次后推进来；动画消费方按 [`duration`] 取时长。
//!
//! 语义（任务书原文：「过渡时长取 0、直接到终值」）：开关打开时时长归零，调用方因此
//! 一步到位；**不改变**缓动曲线与目标值，只改变时长 —— 关掉开关就恢复原样，不需要
//! 记忆任何中间状态。
//!
//! 为什么是进程级原子量而不是传参：动画时长常量散落在控件与结构层（`DURATION_*`），
//! 一路传参会改十几个公共签名；而「减少动效」是整进程一个值，进程级开关最省且不会漏。
//! 元素树侧的推进点接入属另一张卡（本卡只到开关为止，见报告）。

use std::sync::atomic::{AtomicBool, Ordering};

static REDUCED: AtomicBool = AtomicBool::new(false);

/// 设置是否减少动效。外壳读到系统偏好后调用；测试可直接调用。
pub fn set_reduced_motion(on: bool) {
    REDUCED.store(on, Ordering::Relaxed);
}

/// 当前是否减少动效（缺省 `false`：跟随完整动效）。
pub fn reduced_motion() -> bool {
    REDUCED.load(Ordering::Relaxed)
}

/// 按当前开关换算时长：减少动效时返回 `0.0`（一步到终值），否则原样返回。
///
/// 调用方写法：`let d = motion::duration(DURATION_TOGGLE_FLIP);` —— 只改时长，不改曲线。
pub fn duration(base: f64) -> f64 {
    if reduced_motion() { 0.0 } else { base }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 开关是进程级状态：本组用例串行，避免互相看到对方的开关值。
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn with_reduced<T>(on: bool, f: impl FnOnce() -> T) -> T {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_reduced_motion(on);
        let out = f();
        set_reduced_motion(false);
        out
    }

    #[test]
    fn default_is_full_motion() {
        with_reduced(false, || {
            assert!(!reduced_motion());
            assert_eq!(duration(0.25), 0.25);
        });
    }

    #[test]
    fn reduced_motion_zeroes_durations() {
        with_reduced(true, || {
            assert!(reduced_motion());
            assert_eq!(duration(0.25), 0.0, "过渡时长归零 = 一步到终值");
            assert_eq!(duration(2.0), 0.0);
        });
    }

    #[test]
    fn switching_back_restores_durations() {
        with_reduced(true, || {
            assert_eq!(duration(0.15), 0.0);
        });
        assert_eq!(duration(0.15), 0.15, "关掉开关即恢复原时长，无需记忆中间态");
    }
}
