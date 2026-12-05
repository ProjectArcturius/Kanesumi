// width_states.rs —— 窗口宽度档 → 数据的小表。
//
// 对应 XAML `VisualStateManager` 里 `AdaptiveTrigger` + `VisualState.Setters` 的数据化写法：
// 应用把「每档的边距 / 列数 / 面板模式」写进 [`WidthStates`]，在
// `TreeApp::on_width_class` 里一次 `tree.edit` 应用。不做通用的字符串属性路径 setter ——
// Kanesumi 没有 XAML 的属性系统，仿造只会多一套隐式语义（参 dv-1 任务书）。

use kanesumi_core::sizes::WidthClass;

/// 三档宽度对应的数据。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct WidthStates<T> {
    /// `w < 641`。
    pub minimal: T,
    /// `641 ≤ w < 1008`。
    pub compact: T,
    /// `w ≥ 1008`。
    pub expanded: T,
}

impl<T> WidthStates<T> {
    pub fn new(minimal: T, compact: T, expanded: T) -> Self {
        Self {
            minimal,
            compact,
            expanded,
        }
    }

    /// 按档取数据。
    pub fn get(&self, class: WidthClass) -> &T {
        match class {
            WidthClass::Minimal => &self.minimal,
            WidthClass::Compact => &self.compact,
            WidthClass::Expanded => &self.expanded,
        }
    }

    /// 按档改数据（应用在 `on_width_class` 里通常只读，写入口留给测试与热更新）。
    pub fn get_mut(&mut self, class: WidthClass) -> &mut T {
        match class {
            WidthClass::Minimal => &mut self.minimal,
            WidthClass::Compact => &mut self.compact,
            WidthClass::Expanded => &mut self.expanded,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn width_states_lookup() {
        let states = WidthStates::new(12.0, 24.0, 56.0);
        assert_eq!(*states.get(WidthClass::Minimal), 12.0);
        assert_eq!(*states.get(WidthClass::Compact), 24.0);
        assert_eq!(*states.get(WidthClass::Expanded), 56.0);

        let mut states = states;
        *states.get_mut(WidthClass::Compact) = 32.0;
        assert_eq!(*states.get(WidthClass::Compact), 32.0);
    }
}
