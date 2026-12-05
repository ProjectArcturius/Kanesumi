// kanesumi-element —— 框架持有的保留元素树。参 docs/ELEMENT_TREE.md。
//
// 对应 XAML 的 UIElement / FrameworkElement 层：布局（带缓存与失效）、绘制缓存与损伤、
// 命中与路由事件、指针捕获、焦点与 Tab 顺序、覆盖层（PopupRoot）、视觉状态。
// 控件只实现 `Widget`（量测 / 排列 / 自绘 / 事件），「在哪、点没点到、谁有焦点、
// 哪里要重画」全部由本 crate 负责 —— 这是 Kanesumi 自绘路线必须自己提供的那一层。
//
// 纯逻辑、跨平台、不依赖 harness：外壳由 harness 的 `TreeHost` 接入（参 ELEMENT_TREE §Ⅷ）。

#[cfg(test)]
mod alloc_budget;

pub mod access;
pub mod action;
pub mod clipboard;
pub mod diagnostics;
pub mod drag;
pub mod event;
pub mod id;
pub mod ime;
pub mod interaction;
pub mod layer;
pub mod layout;
pub mod placement;
pub mod props;
pub mod scroll;
pub mod scene_identity;
/// 测试设施（夹具 / 驱动器）：应用代码不应依赖，发布面按内部处理（tp-x2 / F14）。
#[doc(hidden)]
pub mod testing;
pub mod transitions;
pub mod tree;
pub mod visual_state;
pub mod width_states;
pub mod widget;
pub mod widgets;

pub use diagnostics::{STRICT_ENV, set_strict_for_test, strict};
pub use action::{
    ActionConflict, ActionEntry, ActionError, ActionId, ActionRegistry, Keyspec, KeyspecError,
    parse_keyspec, render_keyspec,
};
pub use access::{
    AccessNode, AccessViolation, AccessViolationKind, check_access_contract, check_bounds_hit,
    check_disabled_state, check_focusable_named,
};
pub use clipboard::{ClipboardWrite, PrimarySelectionWrite};
pub use drag::{DndActions, DragData, DragIcon, DragStart};
pub use event::{Event, Key, Modifiers, PointerButton, ScrollInput, ScrollPhase, ScrollSource};
pub use id::WidgetId;
pub use ime::{ImeContentHint, ImeContext};
pub use layer::{LayerAnimSpec, LayerClipSpec, LayerInsets, LayerOp, ScrollerRequest, ScrollerSnapshot};
pub use placement::{
    OutputArea, Placement, PlacementRequest, PopupSide, output_for_anchor, place, place_on_outputs,
};
pub use scroll::ScrollKinetics;
pub use scene_identity::SceneCommandKey;
pub use tree::{composed_scroll_enabled, set_composed_scroll_enabled};
pub use props::{Align, FocusGroupAxis, FocusGroupSpec, Insets, LayoutProps, LayoutRole};
pub use transitions::{
    Edge, LayerOutcome, STAGGER_MAX_ITEMS, Transition, TransitionHandle, TransitionParams,
    VisualAnim, visual_at_ms,
};
pub use tree::{
    Action, EditCtx, FrameOutput, FramePhases, PopupDismissed, PopupMotion, PopupMotionPlan,
    PopupSpec, Tree,
};
pub use visual_state::VisualState;
pub use width_states::WidthStates;
pub use widget::{
    AccessInfo, AccessItem, AccessRole, ArrangeCtx, ControlStates, EventCtx, MeasureCtx, PaintCtx, RealizeCtx,
    UpdateCtx, Widget,
};
