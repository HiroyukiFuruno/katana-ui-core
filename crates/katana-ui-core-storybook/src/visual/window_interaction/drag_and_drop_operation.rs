use super::StorybookWindowState;

use super::drag_and_drop_contract::{
    drag_data, drag_event_name, drag_source, drop_target, source_node_id, target_point, target_rect,
};

use crate::visual::dedicated_drag_and_drop;

use crate::visual::preview_detail;

use katana_ui_core::event::DragEvent;

use katana_ui_core::interaction::drag_and_drop::{
    AutoScrollEngine, AutoScrollPolicy, DndPoint, DndRect, DropEffect, DropTarget,
    KeyboardDragContext, KeyboardDragKey, KeyboardDragState,
};

const AUTOSCROLL_VIEWPORT_WIDTH: f32 = 320.0;

const AUTOSCROLL_VIEWPORT_HEIGHT: f32 = 200.0;

const AUTOSCROLL_EDGE_POINTER_X: f32 = 8.0;

const AUTOSCROLL_EDGE_POINTER_Y: f32 = 8.0;

const RESIZE_TARGET_WIDTH_DELTA: f32 = 20.0;

const RESIZE_TARGET_HEIGHT_DELTA: f32 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::visual) enum DragAndDropAction {
    StartPointer,
    DropPointer,
    KeyboardCancel,
    HoverTarget,
    FocusSource,
    KeyboardDrop,
    ScrollEdge,
    ResizeTarget,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(in crate::visual) struct DragAndDropScreenState {
    dragging: bool,
    committed: bool,
    keyboard_cancelled: bool,
    focused: bool,
    hovered: bool,
    scroll_requested: bool,
    resized: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::visual) struct DragAndDropUpdate {
    pub(in crate::visual) action: &'static str,
    pub(in crate::visual) event: &'static str,
    pub(in crate::visual) state: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;
    use katana_ui_core::render_model::UiNodeId;

    #[test]
    fn drag_options_and_pointer_drop_report_unknown_and_rejected_boundaries() {
        let mut state = DragAndDropScreenState::default();
        let unknown = state.apply_option("unknown");
        assert_eq!("drag_option_unknown", unknown.action);

        let rejected = state.drop_pointer_drag_on(&DropTarget::new(UiNodeId::new("reject")));
        assert_eq!("drag_drop_reject", rejected.action);
        assert!(!state.is_dragging());
        assert!(!state.committed());
    }
}

#[path = "drag_and_drop_operation/keyboard_drop.rs"]
mod keyboard_drop;
pub(super) use keyboard_drop::operation_at;

#[path = "drag_and_drop_operation/drag_pointer_apply.rs"]
mod drag_pointer_apply;
