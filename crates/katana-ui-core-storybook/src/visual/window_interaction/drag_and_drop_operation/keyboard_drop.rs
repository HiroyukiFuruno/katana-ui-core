use super::{
    DndRect, DragAndDropAction, DragAndDropScreenState, DragAndDropUpdate, DragEvent, DropEffect,
    KeyboardDragContext, KeyboardDragKey, KeyboardDragState, RESIZE_TARGET_HEIGHT_DELTA,
    RESIZE_TARGET_WIDTH_DELTA, StorybookWindowState, dedicated_drag_and_drop, drag_data,
    drag_source, drop_target, preview_detail, target_point, target_rect,
};

impl DragAndDropScreenState {
    pub(super) fn keyboard_drop(&mut self) -> DragAndDropUpdate {
        let source = drag_source(true);
        let target = super::super::drag_and_drop_contract::drop_target();
        let focus = katana_ui_core::interaction::drag_and_drop::KeyboardDropTargetFocus::new(
            target,
            target_rect(),
            target_point(),
        );
        let picked_up = KeyboardDragState::idle().handle_key(
            KeyboardDragKey::Space,
            KeyboardDragContext::focused_source(source),
        );
        let moved = picked_up.state.handle_key(
            KeyboardDragKey::ArrowRight,
            KeyboardDragContext::focused_target(focus.clone()),
        );
        let dropped = moved.state.handle_key(
            KeyboardDragKey::Space,
            KeyboardDragContext::focused_target(focus),
        );
        assert!(dropped.events.iter().any(|event| {
            matches!(
                event,
                DragEvent::DragEnd {
                    committed: true,
                    ..
                }
            )
        }));
        self.dragging = false;
        self.committed = true;
        DragAndDropUpdate::new(
            "drag_keyboard_drop",
            "drag_end(committed=true)",
            "keyboard=drop",
        )
    }

    pub(super) fn resize_target(&mut self) -> DragAndDropUpdate {
        let base = target_rect();
        let resized = DndRect::new(
            base.x,
            base.y,
            base.width + RESIZE_TARGET_WIDTH_DELTA,
            base.height + RESIZE_TARGET_HEIGHT_DELTA,
        );
        let acceptance = drop_target().accept(&drag_data(), target_point(), resized);
        assert_ne!(DropEffect::None, acceptance.effect());
        self.resized = true;
        DragAndDropUpdate::new("drag_resize_target", "drag_target_resized", "resize=target")
    }
}

impl DragAndDropUpdate {
    pub(super) const fn new(
        action: &'static str,
        event: &'static str,
        state: &'static str,
    ) -> Self {
        Self {
            action,
            event,
            state,
        }
    }
}

pub(in super::super) fn operation_at(
    state: &StorybookWindowState,
    x: usize,
    y: usize,
) -> Option<DragAndDropAction> {
    if state.selected_page != "drag-and-drop" {
        return None;
    }
    let base = preview_detail::component_action_hit_rect(state.selected_page);
    dedicated_drag_and_drop::action_at(base.x, base.y, x, y)
}
