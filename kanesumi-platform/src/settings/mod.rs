//! settings —— 系统设置的来源与优先级（任务书 tp-a4，规则见 `docs/third_party/ARCHITECTURE.md` §3）。
//!
//! 同一项设置按**五级**取第一个有值的来源，并且**逐项**记录来源：显式覆盖（`KANESUMI_*` 环境变量）
//! → 应用固定值 → 门户（xdg-desktop-portal `org.freedesktop.portal.Settings`）→ Ether 配置
//! （仅探测到 Ether 时）→ Kanesumi 默认值。
//!
//! 本模块只做**纯策略**（输入已读到的值，输出取值与来源），不碰 D-Bus、不碰文件：读端在
//! `linux_backend`（门户）与 harness（Ether 的 `theme.toml`），这样每一级都能用假输入单测，
//! 且 platform 不反向依赖 harness（架构 §1）。
//!
//! 语义要点：
//! - 门户的 `0`（无偏好）**不是**一个值，要落到下一级，不能当成「浅色」；
//! - 强调色超界（任一通道不在 `[0,1]`）视为未设置（门户规范原文：out-of-range → unset）；
//! - 返回值的每一项都带来源，诊断与报告要能用它回答「这个主题是哪一级给的」。

pub mod env;
pub mod portal;

use std::fmt;

/// 取值来源。可扩展枚举（架构 §6）：将来加「应用内设置界面」等来源不破坏匹配。
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingSource {
    /// 一级：显式覆盖（环境变量）。
    Override,
    /// 二级：应用代码里的固定值（应用主动不跟随系统）。
    App,
    /// 三级：xdg-desktop-portal `org.freedesktop.appearance`。
    Portal,
    /// 四级：Ether 配置（只在探测到 Ether 时读）。
    Ether,
    /// 五级：Kanesumi 默认值。
    Default,
}

impl SettingSource {
    /// 诊断用短名（写日志、写报告与测试断言共用一份，避免各处拼字符串）。
    pub fn as_str(self) -> &'static str {
        match self {
            SettingSource::Override => "override",
            SettingSource::App => "app",
            SettingSource::Portal => "portal",
            SettingSource::Ether => "ether",
            SettingSource::Default => "default",
        }
    }
}

impl fmt::Display for SettingSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 配色偏好。**没有**「无偏好」这个值：门户的 `0` 在解析时就落成 `None`（见 [`portal`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ColorSchemePreference {
    Dark,
    Light,
}

/// 对比度偏好。高对比本阶段只读出上报，不改配色（参任务书 tp-a4「高对比」条）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ContrastPreference {
    Normal,
    High,
}

/// 强调色（sRGB，通道 `0..=1`，与门户规范同空间）。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct AccentColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl AccentColor {
    /// 从门户的 `(ddd)` 取值构造；任一通道非有限或超出 `[0,1]` → `None`（视为未设置）。
    pub fn from_srgb(r: f64, g: f64, b: f64) -> Option<Self> {
        let ok = |v: f64| v.is_finite() && (0.0..=1.0).contains(&v);
        (ok(r) && ok(g) && ok(b)).then_some(Self {
            r: r as f32,
            g: g as f32,
            b: b as f32,
        })
    }

    /// 8 位十六进制（诊断用）。
    pub fn to_hex(self) -> u32 {
        let c = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
        (c(self.r) << 16) | (c(self.g) << 8) | c(self.b)
    }
}

/// 一份**原始读值**：`None` = 该来源对这项没有偏好 / 没设置（要落到下一级）。
///
/// 门户与 Ether 配置都归一到这个形状，因此优先级逻辑只有一份。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[non_exhaustive]
pub struct AppearanceValues {
    pub color_scheme: Option<ColorSchemePreference>,
    pub accent: Option<AccentColor>,
    pub contrast: Option<ContrastPreference>,
    pub reduced_motion: Option<bool>,
}

impl AppearanceValues {
    /// 链式置配色偏好（`#[non_exhaustive]` 后外部不能再写字面量）。
    pub fn with_color_scheme(mut self, scheme: ColorSchemePreference) -> Self {
        self.color_scheme = Some(scheme);
        self
    }

    /// 链式置强调色。
    pub fn with_accent(mut self, accent: impl Into<Option<AccentColor>>) -> Self {
        self.accent = accent.into();
        self
    }

    /// 链式置对比度偏好。
    pub fn with_contrast(mut self, contrast: ContrastPreference) -> Self {
        self.contrast = Some(contrast);
        self
    }

    /// 链式置「减少动效」。
    pub fn with_reduced_motion(mut self, on: bool) -> Self {
        self.reduced_motion = Some(on);
        self
    }

    /// 空值（该来源对四项都没有偏好）。
    pub const NONE: Self = Self {
        color_scheme: None,
        accent: None,
        contrast: None,
        reduced_motion: None,
    };

    /// 逐项按 `self`（高优先）与 `next`（低优先）合成：前者有值就不取后者。
    fn or(self, next: Self) -> Self {
        Self {
            color_scheme: self.color_scheme.or(next.color_scheme),
            accent: self.accent.or(next.accent),
            contrast: self.contrast.or(next.contrast),
            reduced_motion: self.reduced_motion.or(next.reduced_motion),
        }
    }
}

/// 单项最终取值与来源。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Sourced<T> {
    /// `None` = 五级都无值（这一项没有可用的系统偏好）。
    pub value: Option<T>,
    /// 值来自哪一级；`value` 为 `None` 时是 [`SettingSource::Default`]（查过、都没给）。
    pub source: SettingSource,
}

/// 解析输入：各级读值。`portal` / `ether` 为 `None` = 该级不可用（未连门户 / 不在 Ether 上）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[non_exhaustive]
pub struct AppearanceInputs {
    pub overrides: AppearanceValues,
    pub app: AppearanceValues,
    pub portal: Option<AppearanceValues>,
    pub ether: Option<AppearanceValues>,
}

impl AppearanceInputs {
    /// 逐级输入的构造（`#[non_exhaustive]` 后外部不能再写字面量）。
    pub fn new(
        overrides: AppearanceValues,
        app: AppearanceValues,
        portal: Option<AppearanceValues>,
        ether: Option<AppearanceValues>,
    ) -> Self {
        Self {
            overrides,
            app,
            portal,
            ether,
        }
    }
}

/// 解析结果：逐项取值 + 来源。
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Appearance {
    pub color_scheme: Sourced<ColorSchemePreference>,
    pub accent: Sourced<AccentColor>,
    pub contrast: Sourced<ContrastPreference>,
    pub reduced_motion: Sourced<bool>,
}

impl Appearance {
    /// 逐级取值：第一级有值即停，并记下是哪一级给的（架构 §3「逐项取值并记录来源」）。
    pub fn resolve(inputs: &AppearanceInputs) -> Self {
        Self {
            color_scheme: pick(inputs, |v| v.color_scheme),
            accent: pick(inputs, |v| v.accent),
            contrast: pick(inputs, |v| v.contrast),
            reduced_motion: pick(inputs, |v| v.reduced_motion),
        }
    }
}

/// 单项逐级取值。不可用的级（`None`）跳过，有值即停。
fn pick<T: Copy>(
    inputs: &AppearanceInputs,
    get: fn(AppearanceValues) -> Option<T>,
) -> Sourced<T> {
    let levels = [
        (SettingSource::Override, Some(inputs.overrides)),
        (SettingSource::App, Some(inputs.app)),
        (SettingSource::Portal, inputs.portal),
        (SettingSource::Ether, inputs.ether),
    ];
    for (source, values) in levels {
        let Some(values) = values else { continue };
        if let Some(value) = get(values) {
            return Sourced { value: Some(value), source };
        }
    }
    Sourced { value: None, source: SettingSource::Default }
}

impl AppearanceValues {
    /// 把四级输入合成一份（供「先取到已有值、后台结果到了再补」的用法：后到的低优先级
    /// 值只填空，不覆盖已经在用的高优先级值）。
    pub fn layered(high: Self, low: Option<Self>) -> Self {
        match low {
            Some(low) => high.or(low),
            None => high,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ColorSchemePreference::{Dark, Light};
    use ContrastPreference::High;
    use SettingSource::{App, Default, Ether, Override, Portal};

    fn dark() -> AppearanceValues {
        AppearanceValues { color_scheme: Some(Dark), ..AppearanceValues::NONE }
    }

    fn light() -> AppearanceValues {
        AppearanceValues { color_scheme: Some(Light), ..AppearanceValues::NONE }
    }

    /// 每一级单独生效 —— 五条，一条一级（任务书验收点）。
    #[test]
    fn each_level_wins_alone() {
        let cases = [
            (
                AppearanceInputs { overrides: dark(), ..AppearanceInputs::default() },
                Override,
                Dark,
            ),
            (AppearanceInputs { app: dark(), ..AppearanceInputs::default() }, App, Dark),
            (
                AppearanceInputs { portal: Some(dark()), ..AppearanceInputs::default() },
                Portal,
                Dark,
            ),
            (
                AppearanceInputs { ether: Some(dark()), ..AppearanceInputs::default() },
                Ether,
                Dark,
            ),
        ];
        for (inputs, source, expected) in cases {
            let a = Appearance::resolve(&inputs);
            assert_eq!(a.color_scheme.source, source, "来源应记为 {source}");
            assert_eq!(a.color_scheme.value, Some(expected));
        }
        // 五级都不给 → 默认级、无值（由 harness 落到 Kanesumi 默认主题）。
        let a = Appearance::resolve(&AppearanceInputs::default());
        assert_eq!(a.color_scheme.source, Default);
        assert_eq!(a.color_scheme.value, None);
    }

    /// 高优先级的「无偏好」不遮挡低优先级的真值（门户 0 = 没意见）。
    #[test]
    fn no_preference_falls_through_to_next_level() {
        let inputs = AppearanceInputs {
            overrides: AppearanceValues::NONE,
            app: AppearanceValues::NONE,
            portal: Some(AppearanceValues::NONE),
            ether: Some(light()),
        };
        let a = Appearance::resolve(&inputs);
        assert_eq!(a.color_scheme.value, Some(Light));
        assert_eq!(a.color_scheme.source, Ether, "门户无偏好时应落到 Ether");
    }

    /// 逐项独立取值：配色来自门户、强调色来自 Ether，互不牵连。
    #[test]
    fn items_resolve_independently() {
        let inputs = AppearanceInputs {
            portal: Some(AppearanceValues {
                color_scheme: Some(Dark),
                ..AppearanceValues::NONE
            }),
            ether: Some(AppearanceValues {
                accent: AccentColor::from_srgb(0.0, 0.54, 0.48),
                ..AppearanceValues::NONE
            }),
            ..AppearanceInputs::default()
        };
        let a = Appearance::resolve(&inputs);
        assert_eq!((a.color_scheme.source, a.color_scheme.value), (Portal, Some(Dark)));
        assert_eq!(a.accent.source, Ether);
        assert_eq!(
            a.accent.value.map(|c| c.to_hex()),
            AccentColor::from_srgb(0.0, 0.54, 0.48).map(|c| c.to_hex()),
            "强调色按通道原值保留，不做二次取整"
        );
        assert_eq!(a.contrast.source, Default);
    }

    #[test]
    fn higher_level_beats_lower_for_same_item() {
        let inputs = AppearanceInputs {
            overrides: dark(),
            app: light(),
            portal: Some(light()),
            ether: Some(light()),
        };
        let a = Appearance::resolve(&inputs);
        assert_eq!(a.color_scheme.value, Some(Dark));
        assert_eq!(a.color_scheme.source, Override);
    }

    /// 门户不可用（未连上 / 调用失败）等价于该级缺席，不改变其余各级的选择。
    #[test]
    fn unavailable_portal_is_absent_level() {
        let inputs = AppearanceInputs {
            portal: None,
            ether: Some(AppearanceValues { contrast: Some(High), ..AppearanceValues::NONE }),
            ..AppearanceInputs::default()
        };
        let a = Appearance::resolve(&inputs);
        assert_eq!(a.contrast.value, Some(High));
        assert_eq!(a.contrast.source, Ether);
    }

    #[test]
    fn layered_keeps_high_priority_and_fills_gaps() {
        let merged = AppearanceValues::layered(dark(), Some(AppearanceValues {
            color_scheme: Some(Light),
            reduced_motion: Some(true),
            ..AppearanceValues::NONE
        }));
        assert_eq!(merged.color_scheme, Some(Dark), "已有值不被低优先级覆盖");
        assert_eq!(merged.reduced_motion, Some(true), "空项由低优先级补上");
    }
}
