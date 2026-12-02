// drag.rs —— 拖放的数据包与动作（tp-b2）。
//
// 控件不认识 Wayland：拖出时把 `mime → bytes` 放进 `DragData`，宿主取走后经
// `wl_data_device.start_drag` 提供；拖入时控件只看到 MIME 列表与动作，按需
// `EventCtx::request_drop(mime)`，数据由宿主异步读回并以 `Event::DropData` 送到同一控件。
// 应用内拖放同样走协议，不做进程内捷径（参 docs/third_party/tasks/tp-b2-dnd.md）。

/// 拖放动作位（对应 `wl_data_device_manager.dnd_action` 的 Copy / Move）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DndActions(u8);

impl DndActions {
    pub const NONE: Self = Self(0);
    pub const COPY: Self = Self(1);
    pub const MOVE: Self = Self(2);
    pub const COPY_OR_MOVE: Self = Self(3);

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
        Self(bits & 0b11)
    }
}

/// 拖出数据包：MIME → 字节 + 允许的动作。至少一条才能启动拖动。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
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

/// 宿主取走的拖出请求（数据包 + 起始控件）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DragStart {
    pub data: DragData,
}
