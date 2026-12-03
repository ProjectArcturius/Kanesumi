// drag.rs —— 拖放的数据包与动作（tp-b2）。
//
// 控件不认识 Wayland：拖出时把 `mime → bytes` 放进 `DragData`，宿主取走后经
// `wl_data_device.start_drag` 提供；拖入时控件只看到 MIME 列表与动作，按需
// `EventCtx::request_drop(mime)`，数据由宿主异步读回并以 `Event::DropData` 送到同一控件。
// 应用内拖放同样走协议，不做进程内捷径（参 docs/third_party/tasks/tp-b2-dnd.md）。

/// 拖放动作位（对应 `wl_data_device_manager.dnd_action` 的 Copy / Move / Ask）。
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct DndActions(u8);

impl std::fmt::Debug for DndActions {
    // 派生 Debug 会写成 `DndActions(5)`，落进 App 状态行后不可读；按位名输出。
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0 == 0 {
            return f.write_str("NONE");
        }
        let mut first = true;
        for (bit, name) in [
            (Self::COPY, "COPY"),
            (Self::MOVE, "MOVE"),
            (Self::ASK, "ASK"),
        ] {
            if self.contains(bit) {
                if !first {
                    f.write_str("|")?;
                }
                f.write_str(name)?;
                first = false;
            }
        }
        Ok(())
    }
}

impl DndActions {
    pub const NONE: Self = Self(0);
    pub const COPY: Self = Self(1);
    pub const MOVE: Self = Self(2);
    pub const COPY_OR_MOVE: Self = Self(3);
    /// 交给应用决定（tp-b2b）：目标选中它时合成器向源发 `ask`，由源应用在
    /// `App::dnd_ask_action` 里答 Copy / Move。
    pub const ASK: Self = Self(4);

    pub fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn bits(self) -> u8 {
        self.0
    }

    pub fn from_bits(bits: u8) -> Self {
        Self(bits & 0b111)
    }
}

impl std::ops::BitOr for DndActions {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self::from_bits(self.0 | rhs.0)
    }
}

/// 拖出数据包：MIME → 字节 + 允许的动作。至少一条才能启动拖动。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct DragData {
    entries: Vec<(String, Vec<u8>)>,
    pub actions: DndActions,
}

impl DragData {
    pub fn new(actions: DndActions) -> Self {
        Self { entries: Vec::new(), actions }
    }

    pub fn set_actions(&mut self, actions: DndActions) {
        self.actions = actions;
    }

    pub fn set(&mut self, mime: impl Into<String>, bytes: impl Into<Vec<u8>>) {
        let mime = mime.into();
        let bytes = bytes.into();
        if let Some(slot) = self.entries.iter_mut().find(|(m, _)| *m == mime) {
            slot.1 = bytes;
        } else {
            self.entries.push((mime, bytes));
        }
    }

    pub fn get(&self, mime: &str) -> Option<&[u8]> {
        self.entries.iter().find(|(m, _)| m == mime).map(|(_, b)| b.as_slice())
    }

    pub fn mimes(&self) -> Vec<String> {
        self.entries.iter().map(|(m, _)| m.clone()).collect()
    }

    pub fn entries(&self) -> &[(String, Vec<u8>)] {
        &self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// 拖动时跟手小图的内容（tp-b2b）。
///
/// 应用可在 `DragStarting` 里经 `EventCtx::set_drag_icon` 提供；不提供时外壳用缺省样式
/// （强调色描边小矩形 + 首个文本项前若干字）。尺寸上限是外壳侧的临时值（T42）。
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
pub enum DragIcon {
    /// 应用自绘的小场景（逻辑坐标从左上 0,0 起）与请求尺寸；外壳按上限裁剪。
    Scene {
        scene: kanesumi_canvas::Scene,
        size: kanesumi_core::Size,
    },
    /// 纯文本；外壳按缺省样式（描边矩形 + 文本）绘制。
    Text(String),
}

/// 宿主取走的拖出请求（数据包 + 可选跟手小图）。
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct DragStart {
    pub data: DragData,
    /// 跟手小图；`None` = 外壳缺省样式。参 `DragIcon`。
    pub icon: Option<DragIcon>,
}

impl DragStart {
    pub fn new(data: DragData) -> Self {
        Self { data, icon: None }
    }

    pub fn with_icon(mut self, icon: DragIcon) -> Self {
        self.icon = Some(icon);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ask_bit_survives_bit_ops() {
        let all = DndActions::COPY | DndActions::MOVE | DndActions::ASK;
        assert_eq!(all.bits(), 0b111);
        assert!(all.contains(DndActions::ASK));
        assert_eq!(DndActions::from_bits(0b1111), all, "高位按已知三位截断");
    }

    #[test]
    fn drag_start_defaults_to_no_icon() {
        let start = DragStart::new(DragData::new(DndActions::COPY));
        assert!(start.icon.is_none(), "未提供图标时交给外壳缺省样式");
    }
}

