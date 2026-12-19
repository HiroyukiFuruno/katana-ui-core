use super::{
    AUTOSCROLL_EDGE_POINTER_X, AUTOSCROLL_EDGE_POINTER_Y, AUTOSCROLL_VIEWPORT_HEIGHT,
    AUTOSCROLL_VIEWPORT_WIDTH, AutoScrollEngine, AutoScrollPolicy, DndPoint, DndRect,
    DragAndDropAction, DragAndDropScreenState, DragAndDropUpdate, DragEvent, DropEffect,
    DropTarget, KeyboardDragContext, KeyboardDragKey, KeyboardDragState, drag_data,
    drag_event_name, drag_source, drop_target, source_node_id, target_point, target_rect,
};

impl DragAndDropScreenState {
    pub(in crate::visual) fn apply_action(
        &mut self,
        action: DragAndDropAction,
    ) -> DragAndDropUpdate {
        match action {
            DragAndDropAction::StartPointer => self.start_pointer_drag(),
            DragAndDropAction::DropPointer => self.drop_pointer_drag(),
            DragAndDropAction::KeyboardCancel => self.cancel_keyboard_drag(),
            DragAndDropAction::HoverTarget => self.hover_target(),
            DragAndDropAction::FocusSource => self.focus_source(),
            DragAndDropAction::KeyboardDrop => self.keyboard_drop(),
            DragAndDropAction::ScrollEdge => self.scroll_edge(),
            DragAndDropAction::ResizeTarget => self.resize_target(),
        }
    }

    pub(in crate::visual) fn apply_option(&mut self, setting: &str) -> DragAndDropUpdate {
        self.dragging = true;
        self.committed = false;
        self.keyboard_cancelled = false;
        match setting {
            "drag.accept_policy" => DragAndDropUpdate::new(
                "drag_accept_policy_option",
                "drag_accept_changed",
                "drag.accept_policy=move",
            ),
            "drag.keyboard_draggable" => DragAndDropUpdate::new(
                "drag_keyboard_option",
                "drag_keyboard_changed",
                "drag.keyboard_draggable=true",
            ),
            "drag.drop_indicator" => DragAndDropUpdate::new(
                "drag_indicator_option",
                "drag_indicator_changed",
                "drag.drop_indicator=after",
            ),
            "drag.autoscroll" => DragAndDropUpdate::new(
                "drag_autoscroll_option",
                "drag_autoscroll_changed",
                "drag.autoscroll=edge",
            ),
            _ => DragAndDropUpdate::new(
                "drag_option_unknown",
                "drag_option_ignored",
                "dragging=true",
            ),
        }
    }

    pub(in crate::visual) const fn is_dragging(&self) -> bool {
        self.dragging
    }

    pub(in crate::visual) const fn committed(&self) -> bool {
        self.committed
    }

    pub(in crate::visual) const fn focused(&self) -> bool {
        self.focused
    }

    pub(in crate::visual) const fn hovered(&self) -> bool {
        self.hovered
    }

    pub(in crate::visual) const fn scroll_requested(&self) -> bool {
        self.scroll_requested
    }

    pub(in crate::visual) const fn resized(&self) -> bool {
        self.resized
    }

    pub(super) fn start_pointer_drag(&mut self) -> DragAndDropUpdate {
        self.dragging = true;
        self.committed = false;
        self.keyboard_cancelled = false;
        let event = DragEvent::DragStart {
            source: source_node_id(),
            data: drag_data(),
        };
        DragAndDropUpdate::new("drag_start", drag_event_name(&event), "dragging=true")
    }

    pub(super) fn drop_pointer_drag(&mut self) -> DragAndDropUpdate {
        self.drop_pointer_drag_on(&drop_target())
    }

    pub(super) fn drop_pointer_drag_on(&mut self, target: &DropTarget) -> DragAndDropUpdate {
        let source = drag_source(false);
        let acceptance = target.accept(&source.payload, target_point(), target_rect());
        if acceptance.effect() == DropEffect::None {
            self.dragging = false;
            self.committed = false;
            return DragAndDropUpdate::new("drag_drop_reject", "drag_rejected", "committed=false");
        }
        self.dragging = false;
        self.committed = true;
        self.keyboard_cancelled = false;
        DragAndDropUpdate::new("drop", "drag_end(committed=true)", "committed=true")
    }

    pub(super) fn cancel_keyboard_drag(&mut self) -> DragAndDropUpdate {
        let source = drag_source(true);
        let started = KeyboardDragState::idle().handle_key(
            KeyboardDragKey::Space,
            KeyboardDragContext::focused_source(source),
        );
        let cancelled = started.state.handle_key(
            KeyboardDragKey::Escape,
            KeyboardDragContext::empty(source_node_id()),
        );
        self.dragging = false;
        self.committed = false;
        self.keyboard_cancelled = !cancelled.events.is_empty();
        DragAndDropUpdate::new(
            "drag_keyboard_cancel",
            "drag_end(committed=false)",
            "committed=false",
        )
    }

    pub(super) fn hover_target(&mut self) -> DragAndDropUpdate {
        let acceptance = drop_target().accept(&drag_data(), target_point(), target_rect());
        assert_ne!(DropEffect::None, acceptance.effect());
        self.hovered = true;
        DragAndDropUpdate::new("drag_hover_target", "drag_enter", "hover=target")
    }

    pub(super) fn focus_source(&mut self) -> DragAndDropUpdate {
        assert!(drag_source(true).keyboard_draggable);
        self.focused = true;
        DragAndDropUpdate::new("drag_focus_source", "focus", "focus=source")
    }

    pub(super) fn scroll_edge(&mut self) -> DragAndDropUpdate {
        let request = AutoScrollEngine::request(
            &AutoScrollPolicy::default(),
            DndRect::new(
                0.0,
                0.0,
                AUTOSCROLL_VIEWPORT_WIDTH,
                AUTOSCROLL_VIEWPORT_HEIGHT,
            ),
            DndPoint::new(AUTOSCROLL_EDGE_POINTER_X, AUTOSCROLL_EDGE_POINTER_Y),
            2,
        );
        assert!(request.is_some());
        self.scroll_requested = true;
        DragAndDropUpdate::new(
            "drag_autoscroll",
            "drag_autoscroll_requested",
            "scroll=edge",
        )
    }
}
